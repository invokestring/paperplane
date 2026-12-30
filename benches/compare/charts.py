import json
from math import ceil
from pathlib import Path
from statistics import median


ROOT = Path(__file__).resolve().parent
CASES = {
    "text": ("Text message", "Текстовое сообщение"),
    "photo": ("Photo metadata", "Метаданные фото"),
    "callback_query": ("Callback query", "Нажатие кнопки"),
}
MODELS = {"paperplane": "paperplane", "teloxide": "teloxide-core", "aiogram": "aiogram"}
TRACK = 772


def chart(title, size, times, limit, *, russian):
    unit, byte_unit = ("мкс", "Б") if russian else ("µs", "B")
    description = (
        "Микросекунды на один Update. Меньше — лучше."
        if russian else "Microseconds per update. Lower is better."
    )
    values = {key: f"{times[key]:.3f}" for key in MODELS}
    if russian:
        values = {key: value.replace(".", ",") for key, value in values.items()}
    parts = [
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1680 692" width="1680" height="692" role="img" aria-labelledby="title desc">',
        f'  <title id="title">{title} · {size} {byte_unit}</title>',
        f'  <desc id="desc">{description} '
        + '; '.join(f'{label}: {values[key]}' for key, label in MODELS.items()) + '</desc>',
        '  <rect width="1680" height="692" rx="24" fill="#100f0d"/>',
        '  <g font-family="Space Grotesk, Inter, Arial, sans-serif" fill="#f2efe8">',
        '    <path d="M60 79 127 57 85 89ZM95 94 127 57 115 115Z" fill="#f6f4ee"/>',
        '    <path d="M85 89 127 57 88 113 95 94Z" fill="#f5b54a"/>',
        f'    <text x="158" y="107" font-size="60" font-weight="bold" letter-spacing="-2">{title}</text>',
        '    <rect x="1192" y="48" width="423" height="74" rx="37" fill="none" stroke="#403e38" stroke-width="2"/>',
        '    <path d="M1223 85l9-9 9 9-9 9Z" fill="#f5b54a"/>',
        f'    <text x="1420" y="96" text-anchor="middle" font-size="32" font-family="JetBrains Mono, monospace">{size} {byte_unit} · 0–{limit} {unit}</text>',
        '    <rect x="57" y="170" width="1566" height="464" rx="46" fill="#171613" stroke="#302e29" stroke-width="2"/>',
        '    <path d="M112 328H1568M112 476H1568" stroke="#2b2924" stroke-width="2"/>',
    ]
    for row, (model, label) in enumerate(MODELS.items()):
        y = 254 + row * 148
        width = times[model] * TRACK / limit
        parts.extend([
            f'    <text x="112" y="{y + 16}" font-family="JetBrains Mono, monospace" font-size="47" letter-spacing="-1.6">{label}</text>',
            f'    <rect x="535" y="{y - 14}" width="{TRACK}" height="28" rx="14" fill="#32302a"/>',
            f'    <rect x="535" y="{y - 14}" width="{width:.3f}" height="28" rx="14" fill="#f5b54a"/>',
            f'    <text x="1568" y="{y + 17}" text-anchor="end" font-size="44" font-weight="600" letter-spacing="-1.6">{values[model]} {unit}</text>',
        ])
    return '\n'.join([*parts, '  </g>', '</svg>', ''])


def main():
    report = json.loads((ROOT / 'results.json').read_text(encoding='utf-8'))
    times = {
        case: {
            name: median(data['batch_ns'][name]) / report['iterations_per_batch'] / 1000
            for name in MODELS
        }
        for case, data in report['cases'].items()
    }
    limit = 3 * ceil(max(max(row.values()) for row in times.values()) / 3)
    for case, (english, russian) in CASES.items():
        for suffix, title in (("", english), (".ru", russian)):
            svg = chart(title, report['cases'][case]['bytes'], times[case], limit, russian=bool(suffix))
            (ROOT / f'{case}{suffix}.svg').write_text(svg, encoding='utf-8', newline='\n')


if __name__ == '__main__':
    main()
