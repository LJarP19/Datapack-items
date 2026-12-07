"""Build an installable VSIX from the bundled extension and its Mcdoc schema."""
import io
import json
from pathlib import Path
import tarfile
from xml.sax.saxutils import escape, quoteattr
import zipfile

ROOT = Path(__file__).resolve().parent
package = json.loads((ROOT / 'package.json').read_text(encoding='utf8'))
version = package['version']
display = escape(package['displayName'])
description = escape(package['description'])
manifest = f'''<?xml version="1.0" encoding="utf-8"?>
<PackageManifest Version="2.0.0" xmlns="http://schemas.microsoft.com/developer/vsx-schema/2011">
  <Metadata>
    <Identity Language="en-US" Id={quoteattr(package['name'])} Version={quoteattr(version)} Publisher={quoteattr(package['publisher'])}/>
    <DisplayName>{display}</DisplayName>
    <Description xml:space="preserve">{description}</Description>
    <Properties><Property Id="Microsoft.VisualStudio.Code.Engine" Value={quoteattr(package['engines']['vscode'])}/></Properties>
  </Metadata>
  <Installation><InstallationTarget Id="Microsoft.VisualStudio.Code"/></Installation>
  <Dependencies/>
  <Assets>
    <Asset Type="Microsoft.VisualStudio.Code.Manifest" Path="extension/package.json" Addressable="true"/>
    <Asset Type="Microsoft.VisualStudio.Services.Content.Details" Path="extension/README.md" Addressable="true"/>
  </Assets>
</PackageManifest>'''
content_types = '''<?xml version="1.0" encoding="utf-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="vsixmanifest" ContentType="text/xml"/>
<Default Extension="json" ContentType="application/json"/>
<Default Extension="md" ContentType="text/markdown"/>
<Default Extension="js" ContentType="application/javascript"/>
<Default Extension="tgz" ContentType="application/gzip"/>
<Default Extension="txt" ContentType="text/plain"/>
</Types>'''

schema = (ROOT / 'datapack_items.mcdoc').read_bytes()
buffer = io.BytesIO()
with tarfile.open(fileobj=buffer, mode='w:gz') as tar:
    entry = tarfile.TarInfo('datapack_items.mcdoc')
    entry.size = len(schema)
    tar.addfile(entry, io.BytesIO(schema))

# Spyglass loads its archive relative to the extension root.
target = ROOT / 'dist' / f'datapack-items-spyglass-{version}.vsix'
with zipfile.ZipFile(target, 'w', zipfile.ZIP_DEFLATED) as archive:
    archive.writestr('extension.vsixmanifest', manifest)
    archive.writestr('[Content_Types].xml', content_types)
    archive.writestr('extension/datapack-items-mcdoc.tgz', buffer.getvalue())
    for name in ('package.json', 'README.md', 'item.schema.json', 'extension.js.LEGAL.txt', 'dist/extension.js'):
        archive.write(ROOT / name, 'extension/' + name)
print(target)
