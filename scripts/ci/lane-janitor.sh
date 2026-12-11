#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: UNIX-only (Linux, macOS, BSD) - cosmostrix is a terminal tool,
# and this script rides only POSIX curl/python3.
#
# THE LANE JANITOR (night-independent-4, the merged-lane linger
# fix): GitHub's "Automatically delete head branches" setting never
# fires for a merge the job token performs - the GITHUB_TOKEN is an
# app installation token, and the setting honors user and
# merge-queue merges only (proven live on the sibling estate: zejtron
# lane pull request #8, merged by github-actions[bot] on 2026-12-10,
# left its lane branch standing). The ship deletes the lane branch
# with its own hand when its watchdog observes the merge inside the
# ship run; a lane whose required check outlives the watchdog window
# merges hours later, with no workflow left alive to clean up - so
# this janitor owns every lane branch no open pull request claims.
#
# The one rule: a lane branch no open pull request claims is debris.
# One rule covers all three linger shapes - merged (the auto-delete
# gap), closed (a red lane, an expired lane, or a superseded pass
# whose delete was refused), and orphaned (a push whose pull request
# step died before opening). Two guards keep the rule from ever
# biting a live ship:
#   - the open-pull guard: a branch an OPEN pull request claims is
#     never touched, whatever its prefix;
#   - the tip-age guard: a lane branch whose tip commit is younger
#     than MIN_TIP_AGE_SEC (default 5400, 90 minutes) is skipped -
#     a sweep that pushed its branch seconds ago and has not opened
#     its pull request yet must never lose the branch to this
#     janitor riding the same 03:00 UTC clock hour.
#
# Zero secrets, zero checkout content: the janitor rides the job
# token alone (contents:write deletes the branch,
# pull-requests:read enumerates the open pull requests) through the
# REST API - it judges branches, not trees.
#
# Usage:
#   scripts/ci/lane-janitor.sh
#
# Environment:
#   GITHUB_TOKEN       the Actions job token (contents:write and
#                      pull-requests:read are granted by the calling
#                      workflow)
#   GITHUB_REPOSITORY  the 'owner/name' repository
#   MIN_TIP_AGE_SEC    optional tip-age guard override (default 5400)
#   PAGE_LIMIT         optional enumeration page cap (default 5)
#
# Exit codes: 0 the pass concluded (debris deleted or nothing to
# do); 1 the janitor cannot run (the enumeration was refused - the
# never-linger law is dark, CALL OWNER); 2 usage.

set -Eeuo pipefail

if [[ $# -gt 0 ]]; then
	echo "error: this script takes no arguments" >&2
	exit 2
fi

: "${GITHUB_TOKEN:?GITHUB_TOKEN must be set}"
: "${GITHUB_REPOSITORY:?GITHUB_REPOSITORY must be set}"

API="https://api.github.com/repos/${GITHUB_REPOSITORY}"
# The lane prefix the ship passes (--head, ship-dependency-lane.sh):
# the same spelling, the same family, one definition each side.
LANE_PREFIX="chore/deps-weekly-"
MIN_TIP_AGE_SEC="${MIN_TIP_AGE_SEC:-5400}"
PAGE_LIMIT="${PAGE_LIMIT:-5}"
[[ "$MIN_TIP_AGE_SEC" =~ ^[0-9]+$ ]] || MIN_TIP_AGE_SEC=5400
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

open_heads="$(mktemp)"
lane_tips="$(mktemp)"
trap 'rm -f "$open_heads" "$lane_tips"' EXIT

echo "== The open-pull guard (heads a live pull request claims) =="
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
    print(pr["head"]["ref"])
' >>"$open_heads"
	n="$(printf '%s' "$page_json" | json_value 'len(data)')"
	[ "${n:-0}" -lt 100 ] && break
	page=$((page + 1))
done
sort -u -o "$open_heads" "$open_heads"
echo "open pull request heads: $(wc -l <"$open_heads")"

echo "== The lane branches (${LANE_PREFIX}*) =="
page=1
while ((page <= PAGE_LIMIT)); do
	page_json="$(api GET "/branches?per_page=100&page=${page}")" ||
		{
			echo "::error::the branch enumeration was refused - the never-linger law is dark. CALL OWNER"
			exit 1
		}
	printf '%s' "$page_json" |
		python3 -c '
import json, sys
for branch in json.load(sys.stdin):
    if branch["name"].startswith("chore/deps-weekly-"):
        print(branch["name"], branch["commit"]["sha"])
' >>"$lane_tips"
	n="$(printf '%s' "$page_json" | json_value 'len(data)')"
	[ "${n:-0}" -lt 100 ] && break
	page=$((page + 1))
done
echo "lane branches: $(wc -l <"$lane_tips")"

echo "== The pass (a lane branch no open pull request claims is debris) =="
deleted=0
kept=0
refused=0
while read -r branch tip; do
	[ -n "$branch" ] || continue
	if grep -qxF "$branch" "$open_heads"; then
		echo "keep ${branch} (an open pull request claims it)"
		kept=$((kept + 1))
		continue
	fi
	# The tip-age guard reads the commit the branch points at; a
	# commit that cannot be aged is never deleted (fail-closed
	# hygiene: never destroy what cannot be proven old).
	age_json="$(api GET "/commits/${tip}")" || age_json=""
	age="$(printf '%s' "$age_json" | python3 -c '
import datetime, json, sys
try:
    committed = datetime.datetime.fromisoformat(
        json.load(sys.stdin)["commit"]["committer"]["date"].replace("Z", "+00:00"))
    print(int((datetime.datetime.now(datetime.timezone.utc) - committed).total_seconds()))
except Exception:
    pass
' 2>/dev/null)"
	if [ -z "$age" ]; then
		echo "keep ${branch} (the tip commit could not be aged - never delete what cannot be proven old)"
		kept=$((kept + 1))
		continue
	fi
	if ((age < MIN_TIP_AGE_SEC)); then
		echo "keep ${branch} (tip age ${age}s - a ship may still be mid-flight)"
		kept=$((kept + 1))
		continue
	fi
	# The deletion rides the git refs endpoint (the nested-name
	# law): the REST branches endpoint does not resolve a nested
	# branch name in its deletion path - a raw nested name and
	# its URL-encoded form both answer 404 there, while the GET
	# shape coincidentally tolerates raw slashes (proven live on
	# the sibling estate by the janitor's first dispatched pass,
	# zejtron run 48813091625, 2026-12-11, both lane branches
	# refused). The git refs endpoint owns the hierarchy: DELETE
	# /git/refs/heads/<name> resolves every nested shape and
	# answers 204 (proven on the sibling repository the same
	# hour).
	if api DELETE "/git/refs/heads/${branch}" >/dev/null 2>&1; then
		echo "deleted ${branch} (${age}s old, no open pull request claims it)"
		deleted=$((deleted + 1))
	else
		echo "::warning::deleting ${branch} was refused - the branch stays and the next pass retries"
		refused=$((refused + 1))
	fi
done <"$lane_tips"

echo "== The lane janitor pass concluded: ${deleted} deleted, ${kept} kept, ${refused} refused =="
exit 0
