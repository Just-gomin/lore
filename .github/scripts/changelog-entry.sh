#!/usr/bin/env bash
# CHANGELOG.md에서 한 버전의 항목 본문을 표준 출력으로 냅니다. 릴리스 워크플로가 릴리스 노트로 씁니다.
# 항목은 "## <버전>" 줄 다음부터 다음 "## " 줄 앞까지입니다. 항목이 없거나 비어 있으면 실패합니다.
#
# 사용법: changelog-entry.sh <버전> [CHANGELOG 파일]
set -euo pipefail

version="${1:?버전을 넘기세요. 예: changelog-entry.sh 0.10.0}"
file="${2:-CHANGELOG.md}"

if [ ! -f "${file}" ]; then
  echo "${file}이 없습니다." >&2
  exit 1
fi

# 코드블록 안의 "## "는 제목으로 보지 않습니다. 앞뒤 빈 줄은 뺍니다.
entry="$(awk -v heading="## ${version}" '
  /^```/ { fence = !fence }
  !fence && /^## / {
    if (found) exit
    line = $0
    sub(/[[:space:]]+$/, "", line)
    if (line == heading) { found = 1; next }
  }
  found && (started || /[^[:space:]]/) { started = 1; print }
' "${file}")"

if [ -z "${entry}" ]; then
  echo "${file}에 '## ${version}' 항목이 없거나 비어 있습니다. 버전 PR에서 항목을 쓴 뒤 태그를 올리세요." >&2
  exit 1
fi

printf '%s\n' "${entry}"
