# fonts/subset.sh
#!/bin/bash
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

MONOFONT="RobotoMono-Medium.ttf"
REGULARFONT="Roboto-Medium.ttf"

pyftsubset "$SCRIPT_DIR/source/${MONOFONT}" \
  --text="abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.,-= " \
  --output-file="$SCRIPT_DIR/subset/RobotoMono-Addresses.ttf"

# --text="0123456789abcdefABCDEFx " \
#  --no-hinting \
#  --layout-features="" \

pyftsubset "$SCRIPT_DIR/source/${REGULARFONT}" \
  --unicodes="U+0020-007E" \
  --text="×‹›" \
  --output-file="$SCRIPT_DIR/subset/Roboto-UI.ttf"

# python3 -c "
# from fontTools.ttLib import TTFont
# orig = TTFont('crates/hito_ui/res/fonts/source/Roboto-Medium.ttf')
# sub  = TTFont('crates/hito_ui/res/fonts/subset/Roboto-UI.ttf')
# print('MISSING:', set(orig.keys()) - set(sub.keys()))
# print('EXTRA:  ', set(sub.keys()) - set(orig.keys()))
# "

python3 << EOF
from fontTools.ttLib import TTFont

for path, new_name in [
    ('${SCRIPT_DIR}/subset/Roboto-UI.ttf', 'HitoUI'),
    ('${SCRIPT_DIR}/subset/RobotoMono-Addresses.ttf', 'HitoMono'),
]:
    f = TTFont(path)
    for record in f['name'].names:
        val = record.toUnicode()
        if 'Roboto' in val:
            new_val = val.replace('Roboto Mono', 'HitoMono').replace('Roboto', new_name)
            record.string = new_val.encode(record.getEncoding())
    f.save(path)
    print(f"Renamed {path} -> {new_name}")
EOF

python3 -c "
from fontTools.ttLib import TTFont
for path in ['${SCRIPT_DIR}/subset/Roboto-UI.ttf', '${SCRIPT_DIR}/subset/RobotoMono-Addresses.ttf']:
    f = TTFont(path)
    cmap = f.getBestCmap()
    print(path)
    print('  space (0x20):', 0x20 in cmap)
    print('  notdef:', '.notdef' in f.getGlyphOrder())
"
