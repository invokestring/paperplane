import csv
from pathlib import Path
from statistics import median
import subprocess


ROOT = Path(__file__).resolve().parent
VERSIONS = ('1.1.1', '1.2.0')
CREAM, MUTED, GOLD, PREVIOUS = '#f2efe8', '#b9b5aa', '#f5b54a', '#a8a397'


def medians(case, version, count, groups):
    with (ROOT / f'{case}-{version}.csv').open(encoding='utf-8') as file:
        samples = {key: [] for key in groups}
        for key, size, elapsed in csv.reader(file):
            if int(size) == count:
                samples[int(key)].append(int(elapsed))
    if any(len(times) != 5 or min(times) <= 0 for times in samples.values()):
        raise ValueError(f'Expected five positive durations per group: {case} {version}')
    return {key: median(times) / 1e6 for key, times in samples.items()}


def chart(ru):
    def tr(en, russian):
        return russian if ru else en

    def number(value, decimals):
        result = f'{value:.{decimals}f}'
        return result.replace('.', ',') if ru else result

    unit = tr('ms', 'мс')
    parts = [
        '<svg xmlns="http://www.w3.org/2000/svg" width="1680" height="1336">',
        '<rect width="1680" height="1336" rx="24" fill="#100f0d"/>',
        '<g font-family="Space Grotesk, Noto Sans, sans-serif">',
        '<path d="M60 79 127 57 85 89ZM95 94 127 57 115 115Z" fill="#f6f4ee"/>',
        f'<path d="M85 89 127 57 88 113 95 94Z" fill="{GOLD}"/>',
    ]

    def text(x, y, label, size, color=CREAM, weight=500, anchor='start'):
        parts.append(f'<text x="{x}" y="{y}" font-size="{size}" font-weight="{weight}" '
                     f'text-anchor="{anchor}" fill="{color}">{label}</text>')

    text(158, 107, tr('Update processing', 'Обработка обновлений'), 61, weight=700)
    for i, (version, color) in enumerate(zip(VERSIONS, (PREVIOUS, GOLD))):
        x = 1195 + i * 233
        parts.append(f'<rect x="{x}" y="72" width="47" height="24" rx="12" fill="{color}"/>')
        text(x + 65, 98, 'v' + version, 37, weight=600)

    def panel(top, case, count, title, labels, limit, decimals):
        data = [medians(case, version, count, labels) for version in VERSIONS]
        height = 133 + len(labels) * 157
        parts.append(f'<rect x="57" y="{top}" width="1566" height="{height}" rx="42" '
                     'fill="#171613" stroke="#302e29" stroke-width="2"/>')
        text(110, top + 76, title, 44, weight=700)
        text(1568, top + 74, f'0–{limit} {unit}', 34, MUTED, anchor='end')
        for i, (key, label) in enumerate(labels.items()):
            y = top + 185 + i * 157
            parts.append(f'<path d="M110 {y - 78}H1568" stroke="#302e29" stroke-width="2"/>')
            before, after = (values[key] for values in data)
            text(110, y - 6, label, 37, weight=600)
            text(110, y + 44, number(before / after, 2) + '×', 40, GOLD, 700)
            for offset, duration, color in [(-26, before, PREVIOUS), (26, after, GOLD)]:
                width = 870 * duration / limit
                if width > 870:
                    raise ValueError('Increase the axis limit for this measurement')
                parts.append(f'<rect x="433" y="{y + offset - 13}" width="870" height="26" rx="13" fill="#32302a"/>')
                parts.append(f'<rect x="433" y="{y + offset - 13}" width="{width:.3f}" height="26" rx="13" fill="{color}"/>')
                text(1568, y + offset + 13, f'{number(duration, decimals)} {unit}', 37,
                     GOLD if offset > 0 else CREAM, 600, 'end')

    panel(166, 'batch', 100000,
          tr('100,000 messages · JSON to handler', '100 000 сообщений · от JSON до обработчика'),
          {1: tr('1 route', '1 маршрут'), 100: tr('100 routes', '100 маршрутов')}, 1500, 1)
    panel(647, 'backlog', 4000,
          tr('4,000 queued updates · already parsed', '4 000 событий в очереди · без разбора JSON'),
          {1: tr('1 chat', '1 чат'), 4: tr('4 chats', '4 чата'), 256: tr('256 chats', '256 чатов')}, 150, 2)
    text(60, 1305, tr('Median of 5 runs · Offline · Lower is better',
                      'Медиана 5 прогонов · Без сети · Меньше — лучше'), 30, MUTED)
    text(1620, 1305, 'Ryzen 7 5700X · Linux · Rust 1.101.0', 30, MUTED, anchor='end')
    return '\n'.join([*parts, '</g></svg>'])


if __name__ == '__main__':
    for suffix in ('', '.ru'):
        subprocess.run(['rsvg-convert', '--output', ROOT / f'dispatch{suffix}.png'],
                       input=chart(bool(suffix)).encode(), check=True)
