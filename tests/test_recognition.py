import importlib.util
import json
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from PIL import Image

spec = importlib.util.spec_from_file_location('native_recognize', Path(__file__).resolve().parents[1]/'engine'/'recognize.py')
worker = importlib.util.module_from_spec(spec)
spec.loader.exec_module(worker)

class RecognitionTests(unittest.TestCase):
    def test_transparency_preserved_on_white(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder)/'source.png'; target = Path(folder)/'output.png'
            img = Image.new('RGBA',(20,20),(0,0,0,0)); img.putpixel((3,4),(0,0,0,255)); img.save(path)
            worker.normalize_image(path,target)
            with Image.open(target) as result:
                self.assertEqual(result.mode,'RGB'); self.assertEqual(result.getpixel((0,0)),(255,255,255)); self.assertEqual(result.getpixel((3,4)),(0,0,0))
    def test_reject_non_png(self):
        with tempfile.TemporaryDirectory() as folder:
            path=Path(folder)/'bad.jpg'; Image.new('RGB',(3,3)).save(path)
            with self.assertRaises(ValueError): worker.normalize_image(path,path.with_name('out.png'))
    def test_pixel_limit(self):
        from unittest.mock import patch
        with tempfile.TemporaryDirectory() as folder:
            path=Path(folder)/'large.png'; Image.new('RGB',(10,10)).save(path)
            with patch.object(worker,'MAX_PIXELS',99), self.assertRaises(ValueError): worker.normalize_image(path,path.with_name('out.png'))
    def test_result_formats(self):
        latex=r'\frac{2x+x^2}{x^2-3}'
        nested={'res':{'rec_formula':latex}}
        for value in [nested,json.dumps(nested),lambda:nested,{'rec_formula':latex}]:
            self.assertEqual(worker.extract_latex(SimpleNamespace(json=value)),latex)
    def test_reject_invalid_results(self):
        for value in ['', '   ', None, 12, 'x'*100001]:
            with self.assertRaises(ValueError): worker.extract_latex(SimpleNamespace(json={'res':{'rec_formula':value}}))
    def test_unknown_model(self):
        with self.assertRaises(ValueError): worker.recognize(Path('unused'), 'unknown')
    def test_mock_inference_preserves_latex(self):
        latex=r'\frac{x^2-1}{x-1}'
        def factory(**kwargs):
            self.assertEqual(kwargs,{'model_name':'PP-FormulaNet_plus-M','device':'cpu','cpu_threads':4})
            def predict(input,batch_size):
                self.assertEqual(batch_size,1)
                with Image.open(input) as img:self.assertEqual(img.mode,'RGB')
                return [SimpleNamespace(json={'res':{'rec_formula':latex}})]
            return SimpleNamespace(predict=predict)
        with tempfile.TemporaryDirectory() as folder:
            path=Path(folder)/'source.png';Image.new('RGB',(20,20),'white').save(path)
            reply=worker.recognize(path,'PP-FormulaNet_plus-M',factory)
            self.assertEqual(reply['latex'],latex);self.assertEqual(reply['model'],'PP-FormulaNet_plus-M');self.assertGreaterEqual(reply['load_seconds'],0);self.assertGreaterEqual(reply['inference_seconds'],0)

if __name__=='__main__': unittest.main()
