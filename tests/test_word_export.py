import importlib.util, pathlib, tempfile, unittest, zipfile, xml.etree.ElementTree as ET
spec=importlib.util.spec_from_file_location('word_export',pathlib.Path(__file__).resolve().parents[1]/'engine'/'word_export.py'); w=importlib.util.module_from_spec(spec);spec.loader.exec_module(w)
class WordTests(unittest.TestCase):
    def test_package_and_structures(self):
        with tempfile.TemporaryDirectory() as d:
            p=pathlib.Path(d)/'a.docx';w.make_docx(['<math><mfrac><msup><mi>x</mi><mn>2</mn></msup><msqrt><mi>y</mi></msqrt></mfrac></math>','<math><mi>α</mi><mo>&lt;</mo><mn>3</mn></math>'],p)
            with zipfile.ZipFile(p) as z:
                self.assertIsNone(z.testzip());self.assertIn('_rels/.rels',z.namelist());root=ET.fromstring(z.read('word/document.xml'));ns={'m':w.M,'w':w.W}
                self.assertEqual(len(root.findall('.//m:oMath',ns)),2);self.assertEqual(len(root.findall('.//m:f',ns)),1);self.assertEqual(len(root.findall('.//m:sSup',ns)),1);self.assertEqual(len(root.findall('.//m:rad',ns)),1);self.assertIn('<',[n.text for n in root.findall('.//m:t',ns)])
    def test_matrix(self):
        x=w.convert(ET.fromstring('<math><mtable><mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr></mtable></math>'))[0];self.assertEqual(x.tag,'{'+w.M+'}m');self.assertEqual(len(x[0]),2)
    def test_reject_unsupported(self):
        with tempfile.TemporaryDirectory() as d:
            p=pathlib.Path(d)/'bad.docx'
            for f in ['<math><merror/></math>','<math><mfrac><mi>x</mi></mfrac></math>','<!DOCTYPE math><math/>','<math/>']:
                with self.assertRaises(ValueError):w.make_docx([f],p)
                self.assertFalse(p.exists())
    def test_escaping_and_no_overwrite(self):
        with tempfile.TemporaryDirectory() as d:
            p=pathlib.Path(d)/'a.docx';w.make_docx(['<math><mtext>A &amp; B</mtext></math>'],p)
            with self.assertRaises(FileExistsError):w.make_docx(['<math><mi>y</mi></math>'],p)
if __name__=='__main__':unittest.main()
