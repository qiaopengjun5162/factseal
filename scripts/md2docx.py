#!/usr/bin/env python3
"""极简 Markdown -> .docx（纯标准库 zip+OOXML，零依赖）。用法: md2docx.py in.md out.docx"""
import sys, zipfile

def esc(s):
    return s.replace("&","&amp;").replace("<","&lt;").replace(">","&gt;").replace('"',"&quot;")
def clean(s):
    return s.replace("**","").replace("`","")
def para(text, bold=False, sz=21, color=None, mono=False, indent=False, italic=False):
    rpr="<w:rPr>"
    if mono: rpr+='<w:rFonts w:ascii="Consolas" w:hAnsi="Consolas"/>'
    if bold: rpr+="<w:b/>"
    if italic: rpr+="<w:i/>"
    rpr+='<w:sz w:val="%d"/>'%sz
    if color: rpr+='<w:color w:val="%s"/>'%color
    rpr+="</w:rPr>"
    ppr='<w:pPr><w:ind w:left="420"/></w:pPr>' if indent else ""
    return '<w:p>%s<w:r>%s<w:t xml:space="preserve">%s</w:t></w:r></w:p>'%(ppr,rpr,esc(text))

def main(inp,out):
    md=open(inp,encoding="utf-8").read()
    body=[]; in_code=False; buf=[]
    for raw in md.splitlines():
        line=raw.rstrip("\n")
        if line.strip().startswith("```"):
            if not in_code: in_code=True; buf=[]
            else:
                in_code=False
                for c in buf: body.append(para(c,mono=True,sz=18,color="555555"))
                buf=[]
            continue
        if in_code: buf.append(line); continue
        if line.startswith("### "): body.append(para(clean(line[4:]),bold=True,sz=24,color="2E5496"))
        elif line.startswith("## "): body.append(para(clean(line[3:]),bold=True,sz=28,color="1F4E79"))
        elif line.startswith("# "): body.append(para(clean(line[2:]),bold=True,sz=40,color="1F3864"))
        elif line.startswith("> "): body.append(para(clean(line[2:]),italic=True,sz=20,color="666666"))
        elif line.strip()=="": continue
        elif line.lstrip().startswith("- "): body.append(para("• "+clean(line.lstrip()[2:]),sz=21,indent=True))
        else: body.append(para(clean(line),sz=21))
    doc=('<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
     '<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>'
     +''.join(body)+
     '<w:sectPr><w:pgSz w:w="11906" w:h="16838"/></w:sectPr></w:body></w:document>')
    ct=('<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
     '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">'
     '<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>'
     '<Default Extension="xml" ContentType="application/xml"/>'
     '<Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>')
    rels=('<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
     '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
     '<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>')
    with zipfile.ZipFile(out,"w",zipfile.ZIP_DEFLATED) as z:
        z.writestr("[Content_Types].xml",ct); z.writestr("_rels/.rels",rels); z.writestr("word/document.xml",doc)
    print("wrote",out,"paras",len(body))

if __name__=="__main__":
    main(sys.argv[1], sys.argv[2])
