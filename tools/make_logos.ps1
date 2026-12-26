# Simbolo de cada liga em branco, em um quadro de 64x64: ui\logo_<id>.png, o tamanho em que aparece na tela.
# Origem: referencias\simbolos\<id>.png (static.lolesports.com), fora do git.
# powershell -ExecutionPolicy Bypass -File tools\make_logos.ps1
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing, PresentationCore, WindowsBase
Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @'
using System; using System.Drawing; using System.Drawing.Drawing2D; using System.Drawing.Imaging;
public static class Logo {
  public static Bitmap Make(Bitmap src, float part, int box) {
    int x0 = src.Width, y0 = src.Height, x1 = 0, y1 = 0;
    for (int y = 0; y < (int)(src.Height * part); y++) for (int x = 0; x < src.Width; x++)
      if (src.GetPixel(x, y).A > 40) { x0 = Math.Min(x0, x); y0 = Math.Min(y0, y); x1 = Math.Max(x1, x + 1); y1 = Math.Max(y1, y + 1); }
    float k = Math.Min((float)box / (x1 - x0), (float)box / (y1 - y0)), w = (x1 - x0) * k, h = (y1 - y0) * k;
    var b = new Bitmap(box, box, PixelFormat.Format32bppArgb);
    using (var g = Graphics.FromImage(b)) {
      g.InterpolationMode = InterpolationMode.HighQualityBicubic; g.PixelOffsetMode = PixelOffsetMode.HighQuality;
      g.DrawImage(src, new RectangleF((box - w) / 2, (box - h) / 2, w, h), new RectangleF(x0, y0, x1 - x0, y1 - y0), GraphicsUnit.Pixel);
    }
    for (int y = 0; y < box; y++) for (int x = 0; x < box; x++) b.SetPixel(x, y, Color.FromArgb(b.GetPixel(x, y).A, 255, 255, 255));
    return b;
  }
}
'@
$root = Split-Path $PSScriptRoot -Parent
foreach ($file in Get-ChildItem "$root\referencias\simbolos\*.png") {
  # O decodificador do WPF le tambem WebP (o lcs.png e um).
  $in = [IO.File]::OpenRead($file.FullName)
  $enc = New-Object Windows.Media.Imaging.PngBitmapEncoder
  $enc.Frames.Add([Windows.Media.Imaging.BitmapDecoder]::Create($in, 'PreservePixelFormat', 'OnLoad').Frames[0])
  $mem = New-Object IO.MemoryStream
  $enc.Save($mem); $in.Close()
  # O arquivo da LCK tem o nome embaixo da asa: vai so a asa.
  $part = if ($file.BaseName -eq 'lck') { 0.58 } else { 1 }
  $logo = [Logo]::Make([Drawing.Bitmap][Drawing.Image]::FromStream($mem), $part, 64)
  $logo.Save("$root\mod\tfm2_esports_draft\ui\logo_$($file.BaseName).png")
  $file.BaseName
}
