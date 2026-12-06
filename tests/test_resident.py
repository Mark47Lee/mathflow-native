import importlib.util,pathlib,tempfile,unittest
from PIL import Image
from types import SimpleNamespace
spec=importlib.util.spec_from_file_location('worker',pathlib.Path(__file__).resolve().parents[1]/'engine'/'recognize.py');w=importlib.util.module_from_spec(spec);spec.loader.exec_module(w)
class Resident(unittest.TestCase):
    def test_reuse_and_switch(self):
        calls=[]
        def factory(**kw):
            calls.append(kw['model_name']);return SimpleNamespace(predict=lambda **kw:[SimpleNamespace(json={'rec_formula':'x^2'})])
        with tempfile.TemporaryDirectory() as d:
            p=pathlib.Path(d)/'formula.png';Image.new('RGB',(20,20),'white').save(p);r=w.ResidentModel(factory)
            a=r.run(p,w.MODELS[0]);b=r.run(p,w.MODELS[0]);self.assertEqual(a['latex'],b['latex']);self.assertEqual(b['load_seconds'],0);self.assertEqual(len(calls),1)
            r.run(p,w.MODELS[-1]);self.assertEqual(len(calls),2)
    def test_file_protocol(self):
        import json, threading, time
        from unittest.mock import patch
        with tempfile.TemporaryDirectory() as d:
            folder=pathlib.Path(d);calls=[]
            def factory(**kw):
                calls.append(kw['model_name']);return SimpleNamespace(predict=lambda **kw:[SimpleNamespace(json={'rec_formula':'x'})])
            original=w.ResidentModel
            with patch.object(w,'ResidentModel',lambda: original(factory)):
                Image.new('RGB',(10,10),'white').save(folder/'formula.png')
                (folder/'request.json').write_text(json.dumps({'model':w.MODELS[0]}))
                thread=threading.Thread(target=w.serve,args=(folder,.7));thread.start()
                try:
                    for i in range(2):
                        end=time.monotonic()+3
                        while not (folder/'reply.json').exists() and time.monotonic()<end:time.sleep(.02)
                        reply=json.loads((folder/'reply.json').read_text());self.assertEqual(reply['result']['latex'],'x');(folder/'reply.json').unlink()
                        if i==0:
                            (folder/'request.tmp').write_text(json.dumps({'model':w.MODELS[0]}));(folder/'request.tmp').replace(folder/'request.json')
                    self.assertEqual(len(calls),1)
                finally:thread.join(3)
                self.assertFalse(thread.is_alive())
    def test_five_models(self):self.assertEqual(len(set(w.MODELS)),5)
if __name__=='__main__':unittest.main()
