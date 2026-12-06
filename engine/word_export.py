"""Strict presentation MathML -> editable Word OMML. Unsupported structures fail closed."""
import argparse
import json
import xml.etree.ElementTree as ET
import zipfile
from pathlib import Path

M='http://schemas.openxmlformats.org/officeDocument/2006/math'
W='http://schemas.openxmlformats.org/wordprocessingml/2006/main'
ML='http://www.w3.org/1998/Math/MathML'
ET.register_namespace('m',M); ET.register_namespace('w',W)

def el(name,*children):
    e=ET.Element('{'+M+'}'+name); e.extend(children); return e

def run(text):
    t=el('t'); t.text=text; t.set('{http://www.w3.org/XML/1998/namespace}space','preserve'); return el('r',t)

def convert(n,depth=0):
    if depth>64: raise ValueError('MathML слишком глубоко вложен')
    tag=n.tag.split('}')[-1]
    if n.tag not in (tag,'{'+ML+'}'+tag): raise ValueError('Неизвестное пространство имён')
    kids=list(n)
    def child(i):return convert(kids[i],depth+1)
    def slot(name,i):return el(name,*child(i))
    def count(k):
        if len(kids)!=k:raise ValueError('Некорректная структура '+tag)
    if tag in ('math','mrow','mstyle'):
        if tag=='mstyle' and 'mathvariant' in n.attrib:raise ValueError('Специальный стиль пока не поддерживается')
        return [x for k in kids for x in convert(k,depth+1)]
    if tag=='semantics':
        if not kids:raise ValueError('Пустая формула')
        return child(0)
    if tag in ('mi','mn','mo','mtext','ms'):
        count(0)
        variant=n.get('mathvariant')
        if variant not in (None,'normal','italic','bold','bold-italic'):raise ValueError('Специальный математический шрифт пока не поддерживается')
        r=run(n.text or '')
        if variant:
            sty=el('sty');sty.set('{'+M+'}val',{'normal':'p','italic':'i','bold':'b','bold-italic':'bi'}[variant]);r.insert(0,el('rPr',sty))
        return [r]
    if tag=='mspace':return [run(' ')]
    if tag=='mfrac':
        count(2)
        if n.get('linethickness') not in (None,'1','1px','medium'):raise ValueError('Нестандартная дробь не поддерживается')
        return [el('f',slot('num',0),slot('den',1))]
    if tag in ('msup','msub','msubsup'):
        count(3 if tag=='msubsup' else 2)
        names={'msup':('sSup','sup'),'msub':('sSub','sub'),'msubsup':('sSubSup','sub')}
        outer,sub=names[tag]; args=[slot('e',0),slot(sub,1)]
        if tag=='msubsup':args.append(slot('sup',2))
        return [el(outer,*args)]
    if tag in ('msqrt','mroot'):
        prop=el('radPr'); deg=el('deg')
        if tag=='mroot':count(2);deg=slot('deg',1); base=slot('e',0)
        else:
            hide=el('degHide');hide.set('{'+M+'}val','1');prop.append(hide)
            base=el('e',*[x for k in kids for x in convert(k,depth+1)])
        return [el('rad',prop,deg,base)]
    if tag in ('munder','mover','munderover'):
        count(3 if tag=='munderover' else 2)
        if n.get('accent')=='true' or n.get('accentunder')=='true':raise ValueError('Акцент пока не поддерживается')
        if tag=='munder':return [el('limLow',slot('e',0),slot('lim',1))]
        if tag=='mover':return [el('limUpp',slot('e',0),slot('lim',1))]
        return [el('limUpp',el('e',el('limLow',slot('e',0),slot('lim',1))),slot('lim',2))]
    if tag=='mfenced':
        if n.get('separators',',') not in (',',''):raise ValueError('Нестандартный разделитель')
        out=[run(n.get('open','('))]
        for i,k in enumerate(kids):
            if i and n.get('separators',','):out.append(run(','))
            out.extend(convert(k,depth+1))
        return out+[run(n.get('close',')'))]
    if tag=='mtable':
        rows=[]; width=None
        for r in kids:
            if r.tag.split('}')[-1]!='mtr':raise ValueError('Неподдерживаемая строка матрицы')
            if width is None:width=len(r)
            if len(r)!=width or not width:raise ValueError('Непрямоугольная матрица')
            cells=[]
            for c in r:
                if c.tag.split('}')[-1]!='mtd' or c.get('rowspan','1')!='1' or c.get('columnspan','1')!='1':raise ValueError('Неподдерживаемая ячейка')
                cells.append(el('e',*[x for k in c for x in convert(k,depth+1)]))
            rows.append(el('mr',*cells))
        if not rows:raise ValueError('Пустая матрица')
        return [el('m',*rows)]
    raise ValueError('Экспорт пока не поддерживает '+tag)

def make_docx(formulas, destination):
    if not isinstance(formulas,list) or not 1<=len(formulas)<=100:raise ValueError('Нужно от 1 до 100 формул')
    doc=ET.Element('{'+W+'}document');body=ET.SubElement(doc,'{'+W+'}body')
    for text in formulas:
        if not isinstance(text,str) or len(text)>500000 or '<!' in text:raise ValueError('Недопустимый MathML')
        root=ET.fromstring(text)
        if root.tag not in ('math','{'+ML+'}math'):raise ValueError('Ожидается MathML')
        math=convert(root)
        if not math:raise ValueError('Пустая формула')
        p=ET.SubElement(body,'{'+W+'}p');p.append(el('oMathPara',el('oMath',*math)))
    ET.SubElement(body,'{'+W+'}sectPr')
    with zipfile.ZipFile(destination,'x',zipfile.ZIP_DEFLATED) as z:
        z.writestr('[Content_Types].xml','''<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>''')
        z.writestr('_rels/.rels','''<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>''')
        z.writestr('word/document.xml',ET.tostring(doc,encoding='utf-8',xml_declaration=True))

if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('--input',type=Path,required=True);p.add_argument('--output',type=Path,required=True);p.add_argument('--reply',type=Path,required=True);a=p.parse_args()
    try:make_docx(json.loads(a.input.read_text(encoding='utf-8')),a.output);reply={'ok':True}
    except Exception as e:reply={'error':str(e)[:1000]}
    a.reply.write_text(json.dumps(reply,ensure_ascii=True),encoding='utf-8')
