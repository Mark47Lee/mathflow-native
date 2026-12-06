"""One local formula per process. No evaluation; only image -> LaTeX."""
import argparse
import json
import sys
from pathlib import Path
from time import perf_counter
from contextlib import redirect_stdout

MODELS = ('PP-FormulaNet_plus-M', 'PP-FormulaNet_plus-S', 'PP-FormulaNet-S')
MAX_PIXELS = 12_000_000
MAX_LATEX = 100_000


def normalize_image(source, target):
    from PIL import Image
    with Image.open(source) as img:
        if img.format != 'PNG' or img.width * img.height > MAX_PIXELS:
            raise ValueError('Ожидается PNG размером не более 12 мегапикселей.')
        rgba = img.convert('RGBA')
        white = Image.new('RGBA', rgba.size, 'white')
        white.alpha_composite(rgba)
        white.convert('RGB').save(target, format='PNG')


def extract_latex(result):
    data = result.json
    if callable(data):
        data = data()
    if isinstance(data, str):
        data = json.loads(data)
    latex = data.get('res', data).get('rec_formula')
    if not isinstance(latex, str) or not latex.strip() or len(latex) > MAX_LATEX:
        raise ValueError('Модель не вернула допустимый LaTeX.')
    return latex


def recognize(source, model_name, factory=None):
    if model_name not in MODELS:
        raise ValueError('Неизвестная модель.')
    normalized = source.with_name('normalized.png')
    normalize_image(source, normalized)
    started = perf_counter()
    if factory is None:
        from paddleocr import FormulaRecognition
        factory = FormulaRecognition
    model = factory(model_name=model_name, device='cpu', cpu_threads=4)
    loaded = perf_counter()
    latex = extract_latex(next(iter(model.predict(input=str(normalized), batch_size=1))))
    return {'latex': latex, 'model': model_name,
            'load_seconds': round(loaded - started, 3),
            'inference_seconds': round(perf_counter() - loaded, 3)}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--input', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--model', choices=MODELS, required=True)
    args = parser.parse_args()
    try:
        with redirect_stdout(sys.stderr):
            result = recognize(args.input, args.model)
        reply = {'result': result}
    except Exception as exc:
        reply = {'error': f'{type(exc).__name__}: {exc}'[:2000]}
    args.output.write_text(json.dumps(reply, ensure_ascii=True), encoding='utf-8')


if __name__ == '__main__':
    main()
