"""One local formula per process. No evaluation; only image -> LaTeX."""
import argparse
import json
import sys
from pathlib import Path
from time import perf_counter, sleep
from contextlib import redirect_stdout

MODELS = ('PP-FormulaNet_plus-M', 'PP-FormulaNet_plus-S', 'PP-FormulaNet-S', 'PP-FormulaNet_plus-L', 'UniMERNet')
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


class ResidentModel:
    def __init__(self, factory=None):
        self.factory=factory; self.model=None; self.name=None
    def run(self, source, name):
        if name not in MODELS: raise ValueError('Неизвестная модель.')
        target=source.with_name('normalized.png'); normalize_image(source,target)
        started=perf_counter(); load=0.0
        if self.name!=name or self.model is None:
            self.model=None; self.name=None
            if self.factory is None:
                from paddleocr import FormulaRecognition
                self.factory=FormulaRecognition
            self.model=self.factory(model_name=name,device='cpu',cpu_threads=4)
            self.name=name;load=perf_counter()-started
        started=perf_counter()
        latex=extract_latex(next(iter(self.model.predict(input=str(target),batch_size=1))))
        return {'latex':latex,'model':name,'load_seconds':round(load,3),'inference_seconds':round(perf_counter()-started,3)}

def serve(folder, idle_seconds=120):
    resident=ResidentModel(); last=perf_counter(); request=folder/'request.json'
    while perf_counter()-last < idle_seconds:
        if not request.is_file():sleep(.1);continue
        try:
            job=json.loads(request.read_text(encoding='utf-8'));request.unlink()
            with redirect_stdout(sys.stderr):result=resident.run(folder/'formula.png',job['model'])
            reply={'result':result}
        except Exception as exc:reply={'error':f'{type(exc).__name__}: {exc}'[:2000]}
        partial=folder/'reply.tmp';partial.write_text(json.dumps(reply,ensure_ascii=True),encoding='utf-8');partial.replace(folder/'reply.json');last=perf_counter()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--input', type=Path)
    parser.add_argument('--serve', type=Path)
    parser.add_argument('--idle-seconds', type=int, default=120)
    parser.add_argument('--output', type=Path)
    parser.add_argument('--model', choices=MODELS)
    args = parser.parse_args()
    if args.serve is not None:
        serve(args.serve, max(5,min(600,args.idle_seconds)));return
    if not all((args.input,args.output,args.model)):parser.error("input, output and model required")
    try:
        with redirect_stdout(sys.stderr):
            result = recognize(args.input, args.model)
        reply = {'result': result}
    except Exception as exc:
        reply = {'error': f'{type(exc).__name__}: {exc}'[:2000]}
    args.output.write_text(json.dumps(reply, ensure_ascii=True), encoding='utf-8')


if __name__ == '__main__':
    main()
