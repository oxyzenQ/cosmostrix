#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: UNIX-only (Linux, macOS, BSD) - cosmostrix is a terminal tool,
# and this script rides only POSIX curl/python3.
#
# THE LANE EXPIRY (night-independent-8): the owner's ask, verbatim -
# a lane pull request nobody approves must not sit open for weeks.
# The ship resolves the healthy shapes (a green required check merges
# by auto-merge, a red one closes by the watchdog), but a lane whose
# required check never concludes - the approval-required state whose
# approval was refused, an arming that never fired, a watchdog that
# died - had no seat owning it before the next Sunday supersede: an
# unapproved lane lingered up to a week. This pass owns the day
# scale: the never-linger law now holds day-by-day, not week-by-week.
#
# The one rule: an open lane pull request older than the expiry TTL
# (LANE_EXPIRY_SEC, default 86400 - one day, the owner's number) is
# expired debris. The pass closes it with an explanatory comment; the
# branch sweep riding the same workflow run
# (scripts/ci/lane-janitor.sh, right after this pass) deletes its
# head branch. Three guards keep the rule from biting a live lane:
#   - the lane-prefix guard: only the chore/deps-weekly- family is
#     judged - a human pull request is never touched, whatever its
#     age (the AXP1 lane family is one-shot: born by the Sunday sweep,
#     resolved by the ship, superseded by the next sweep);
#   - the draft guard: a draft is the owner's parking brake - the
#     pass reports it and never closes it;
#   - the TTL clock: the pull request's creation time is the lane's
#     birth. A healthy lane resolves in minutes to hours, so a lane
#     older than a day is always a dark state, never a slow one -
#     expired is expired, and the next Sunday sweep recreates the
#     lane fresh (the supersede pass owns that recreation, this pass
#     owns the close).
#
# Zero secrets, zero checkout content: the pass rides the job token
# alone (pull-requests:write closes, issues:write leaves the
# explanatory comment) through the REST API - it judges pull
# requests, not trees.
#
# Usage:
#   scripts/ci/lane-expiry.sh
#
# Environment:
#   GITHUB_TOKEN       the Actions job token (pull-requests:write and
#                      issues:write are granted by the calling
#                      workflow)
#   GITHUB_REPOSITORY  the 'owner/name' repository
#   LANE_EXPIRY_SEC    optional TTL override in seconds (default
#                      86400 - one day)
#   PAGE_LIMIT         optional enumeration page cap (default 5)
#
# Exit codes: 0 the pass concluded (pull requests closed or nothing
# to do); 1 the pass cannot run (the enumeration was refused - the
# never-linger law is dark, CALL OWNER); 2 usage.

set -Eeuo pipefail

if [[ $# -gt 0 ]]; then
	echo "error: this script takes no arguments" >&2
	exit 2
fi

: "${GITHUB_TOKEN:?GITHUB_TOKEN must be set}"
: "${GITHUB_REPOSITORY:?GITHUB_REPOSITORY must be set}"

API="https://api.github.com/repos/${GITHUB_REPOSITORY}"
# The lane prefix the ship passes (--head, ship-dependency-lane.sh)
# and the janitor sweeps: the same spelling, the same family, one
# definition each side.
LANE_PREFIX="chore/deps-weekly-"
LANE_EXPIRY_SEC="${LANE_EXPIRY_SEC:-86400}"
PAGE_LIMIT="${PAGE_LIMIT:-5}"
[[ "$LANE_EXPIRY_SEC" =~ ^[0-9]+$ ]] || LANE_EXPIRY_SEC=86400
[[ "$PAGE_LIMIT" =~ ^[0-9]+$ ]] || PAGE_LIMIT=5

api() { # api <method> <path> [json-data]
	local method="$1" path="$2" data="${3:-}"
	local args=(
		-sS --fail-with-body --retry 5 --retry-delay 5
		-X "$method"
		-H "Authorization: Bearer ${GITHUB_TOKEN}"
		-H "Accept: application/vnd.github+json"
	)
	if [[ -n "$data" ]]; then
		args+=(-H "Content-Type: application/json" -d "$data")
	fi
	curl "${args[@]}" "${API}${path}"
}

json_value() { # json_value <python-expression> - reads JSON on stdin
	python3 -c "
import json, sys
try:
    data = json.load(sys.stdin)
    print($1)
except Exception:
    pass
" 2>/dev/null
}

lane_prs="$(mktemp)"
trap 'rm -f "$lane_prs"' EXIT

echo "== The lane pull requests (${LANE_PREFIX}*, expiry TTL ${LANE_EXPIRY_SEC}s) =="
page=1
while ((page <= PAGE_LIMIT)); do
	page_json="$(api GET "/pulls?state=open&per_page=100&page=${page}")" ||
		{
			echo "::error::the open pull request enumeration was refused - the never-linger law is dark. CALL OWNER"
			exit 1
		}
	printf '%s' "$page_json" |
		python3 -c '
import json, sys
for pr in json.load(sys.stdin):
    if pr["head"]["ref"].startswith("chore/deps-weekly-"):
        print(pr["number"], pr["head"]["ref"], pr["draft"], pr["created_at"])
' >>"$lane_prs"
	n="$(printf '%s' "$page_json" | json_value 'len(data)')"
	[ "${n:-0}" -lt 100 ] && break
	page=$((page + 1))
done
echo "lane pull requests: $(wc -l <"$lane_prs")"

echo "== The pass (an open lane pull request older than ${LANE_EXPIRY_SEC}s is expired debris) =="
expired=0
kept=0
refused=0
while read -r pr_number pr_head pr_draft pr_created; do
	[ -n "$pr_number" ] || continue
	if [[ "$pr_draft" == "True" ]]; then
		echo "keep pull request #${pr_number} (${pr_head} - a draft is the owner's parking brake)"
		kept=$((kept + 1))
		continue
	fi
	# The TTL clock: the pull request's creation time is the lane's
	# birth; a clock that cannot be read never closes anything
	# (fail-closed hygiene: never expire what cannot be proven old).
	age="$(python3 -c '
import datetime, sys
try:
    created = datetime.datetime.fromisoformat(
        sys.argv[1].replace("Z", "+00:00"))
    print(int((datetime.datetime.now(datetime.timezone.utc) - created).total_seconds()))
except Exception:
    pass
' "$pr_created" 2>/dev/null)"
	if [ -z "$age" ]; then
		echo "keep pull request #${pr_number} (the creation clock could not be read - never expire what cannot be proven old)"
		kept=$((kept + 1))
		continue
	fi
	if ((age < LANE_EXPIRY_SEC)); then
		echo "keep pull request #${pr_number} (age ${age}s < TTL ${LANE_EXPIRY_SEC}s - the lane is still inside its day)"
		kept=$((kept + 1))
		continue
	fi
	echo "expire pull request #${pr_number} (${pr_head}, age ${age}s >= TTL ${LANE_EXPIRY_SEC}s)"
	comment_json="$(python3 -c '
import json, sys
print(json.dumps({
    "body": (
        "The lane expired: open for {age}s, past the {ttl}s expiry TTL,"
        " with no green merge and no red close. The never-linger law"
        " (night-independent-8) closes expired lanes so nothing waits on"
        " an approval indefinitely. The head branch is swept by the lane"
        " janitor in the same pass. The next Sunday sweep recreates the"
        " lane fresh; to ship this exact lane instead, reopen this pull"
        " request and re-dispatch the maintenance workflow."
    ).format(age=sys.argv[1], ttl=sys.argv[2]),
}))
' "$age" "$LANE_EXPIRY_SEC")"
	if api POST "/issues/${pr_number}/comments" "$comment_json" >/dev/null 2>&1; then
		echo "  left the expiry comment"
	else
		echo "::warning::the expiry comment on pull request #${pr_number} was refused - the close below still rides"
		refused=$((refused + 1))
	fi
	if api PATCH "/pulls/${pr_number}" '{"state":"closed"}' >/dev/null 2>&1; then
		echo "  closed pull request #${pr_number} - the branch sweep deletes ${pr_head} in the same run"
		expired=$((expired + 1))
	else
		echo "::warning::closing pull request #${pr_number} was refused - it stays and the next pass retries"
		refused=$((refused + 1))
	fi
done <"$lane_prs"

echo "== The lane expiry pass concluded: ${expired} expired, ${kept} kept, ${refused} refused =="
exit 0
