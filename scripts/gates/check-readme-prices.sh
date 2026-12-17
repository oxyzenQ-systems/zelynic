#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zyntralium is a Linux eBPF tool; no other OS is supported.
#
# ZYNTRALIUM README PRICE-ECHO GATE (night-master-hardening-1, section 26)
#
# The one-home law, enforced: every tier price lives in
# COMMERCIAL_LICENSE.md and nowhere else. The README once echoed
# live figures (the Professional entry price, the Business price,
# the grandfathered figures, the retired Individual price) — a
# 70 KB prose file with a drift disclaimer is exactly where a
# price goes stale on the next move, so the figures were cut from
# the README (the pointer to the matrix stays) and this gate holds
# the cut: any tier figure re-echoed into README.md reds the push.
#
# The denylist is the tier-figure family, current AND retired (a
# retired figure re-echoed is the same drift class). An external
# comparison price (a competitor's $30) is not a zyntralium tier
# figure and passes.
#
# Usage: bash scripts/gates/check-readme-prices.sh

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"

# shellcheck source=scripts/lib/ux_palette.sh
. "$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)/lib/ux_palette.sh"

TARGET="README.md"

# Whole-figure matches; the retired-price arm anchors its end so a
# $999-class figure can never match it.
# shellcheck disable=SC2016 # the $ anchors and literal figures must never expand
PATTERN='(\$99([^0-9.]|$)|\$1,899|\$2,499|\$5,199|\$9,999|\$49,999|\$110,199|\$149,999|\$249,999)'

VIOLATIONS=0
while IFS= read -r match; do
	[ -n "$match" ] || continue
	echo -e "${RED}PRICE ECHO in ${TARGET} (the tier matrix in COMMERCIAL_LICENSE.md is the one home for figures): ${match}${NC}"
	VIOLATIONS=$((VIOLATIONS + 1))
done < <(grep -nE "$PATTERN" "$TARGET" || true)

if [ "$VIOLATIONS" -eq 0 ]; then
	echo "OK: ${TARGET} carries no tier-price echo (COMMERCIAL_LICENSE.md is the one home for figures)"
	exit 0
fi
echo -e "${RED}FAIL: ${VIOLATIONS} tier-price echo(es) in ${TARGET} — move the figure's story to the pointer, keep the number in the matrix${NC}"
exit 1
