#!/usr/bin/env bash
# Выкладывает папку game из последнего коммита main в ветку gh-pages.
# Добавляет только для сайта: .nojekyll и обложку, которую показывают мессенджеры рядом со ссылкой.
set -euo pipefail
cd "$(dirname "$0")/.."
URL="https://seitek2002.github.io/ne-vpuskay/"
T="Не впускай"
D="Хоррор про лифт в браузере. Спуститесь с 50-го этажа и не впустите чудовищ."

META="<meta name=\"description\" content=\"$D\"><meta property=\"og:type\" content=\"website\"><meta property=\"og:title\" content=\"$T\"><meta property=\"og:description\" content=\"$D\"><meta property=\"og:url\" content=\"$URL\"><meta property=\"og:image\" content=\"${URL}cover.jpg\"><meta property=\"og:image:width\" content=\"1200\"><meta property=\"og:image:height\" content=\"630\"><meta name=\"twitter:card\" content=\"summary_large_image\">"

page=$(git show main:game/index.html | awk -v m="$META" '{print} /<title>/{print m}' | git hash-object -w --stdin)
empty=$(git hash-object -w --stdin </dev/null)
cover=$(git rev-parse main:docs/img/cover.jpg)
tree=$({ git ls-tree main:game | grep -v $'\tindex.html$'
  printf '100644 blob %s\tindex.html\n' "$page"
  printf '100644 blob %s\tcover.jpg\n' "$cover"
  printf '100644 blob %s\t.nojekyll\n' "$empty"; } | git mktree)
parent=$(git rev-parse -q --verify refs/heads/gh-pages || true)
commit=$(git commit-tree "$tree" ${parent:+-p "$parent"} -m "Страница игры из $(git rev-parse --short main)")
git update-ref refs/heads/gh-pages "$commit"
git push origin gh-pages
echo "Готово: $URL (обновляется через минуту-две)"
