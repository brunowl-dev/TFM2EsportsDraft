// Visuais criados pelo jogador. Ficam em %APPDATA%\TFM2EsportsDraft\custom.tsv, no formato do themes.tsv, com a logo ao
// lado; a imagem que o jogo lê vai para a pasta do mod.

using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;
using System.Windows.Forms;

namespace TFM2DraftPicker
{
    /// Um visual do jogador: a linha da tabela e a logo, já no tamanho da tela. Logo null = o jogo mostra as espadas.
    class CustomTheme
    {
        const string Prefix = "user_";
        /// Lado da logo na tela.
        const int Box = 64;

        public Dictionary<string, string> Row;
        public Bitmap Logo;

        public string Id { get { return Row["id"]; } }
        public static string DefaultName { get { return PickerForm.L("MEU VISUAL", "MY LOOK", "내 디자인", "我的外观"); } }
        static string TablePath { get { return Path.Combine(Config.Dir, "custom.tsv"); } }
        string LogoPath { get { return Path.Combine(Config.Dir, Id + ".png"); } }
        string GamePath(string ui) { return Path.Combine(ui, "logo_" + Id + ".png"); }

        public static List<CustomTheme> LoadAll(string[] keys, ICollection<string> fonts)
        {
            var all = new List<CustomTheme>();
            if (!File.Exists(TablePath)) return all;
            foreach (string line in File.ReadAllLines(TablePath).Skip(1))
            {
                string[] v = line.Split('\t');
                if (v.Length != keys.Length || !Regex.IsMatch(v[0], "^" + Prefix + "[0-9]{1,9}$")) continue;
                var t = new CustomTheme { Row = keys.Zip(v, (k, x) => new { k, x }).ToDictionary(p => p.k, p => p.x) };
                if (!t.IsValid(fonts)) continue;
                t.Logo = Read(t.LogoPath);
                all.Add(t);
            }
            return all;
        }

        bool IsValid(ICollection<string> fonts)
        {
            return fonts.Contains(Row["font"]) && fonts.Contains(Row["title"]) && Regex.IsMatch(Row["size"], "^[0-9]{1,2}$") && Regex.IsMatch(Row["fade"], @"^[0-9.]{1,5}$")
                && (Row["line"] == "side" || IsColor("line", 6)) && IsColor("sep_b", 8) && IsColor("sep_r", 8)
                && new[] { "blue", "red", "card_b0", "card_b1", "card_r0", "card_r1", "panel0", "panel1", "ban_b", "ban_r" }.All(k => IsColor(k, 6));
        }

        bool IsColor(string key, int digits) { return Regex.IsMatch(Row[key], "^#[0-9a-fA-F]{" + digits + "}$"); }

        /// Uma logo perdida ou estragada não pode impedir o programa de abrir.
        static Bitmap Read(string path)
        {
            try { return File.Exists(path) ? new Bitmap(PickerForm.ReadImage(path)) : null; }
            catch (ArgumentException) { return null; }
        }

        /// A primeira linha diz ao mod onde estão as logos.
        public static void SaveTable(IEnumerable<CustomTheme> all, string[] keys, string ui)
        {
            var lines = new[] { ui }.Concat(all.Select(t => string.Join("\t", keys.Select(k => t.Row[k]))));
            File.WriteAllText(TablePath, string.Join("\r\n", lines) + "\r\n", new UTF8Encoding(false));
        }

        public static string NewId(IEnumerable<CustomTheme> all)
        {
            return Prefix + (all.Select(t => int.Parse(t.Id.Substring(Prefix.Length))).DefaultIfEmpty(0).Max() + 1);
        }

        public void SaveLogo() { Write(LogoPath); }
        public void WriteLogo(string ui) { Write(GamePath(ui)); }

        void Write(string path)
        {
            if (Logo == null) { File.Delete(path); return; }
            using (var m = new MemoryStream())
            {
                Logo.Save(m, ImageFormat.Png);
                File.WriteAllBytes(path, m.ToArray());
            }
        }

        public void Delete(string ui) { File.Delete(LogoPath); File.Delete(GamePath(ui)); }

        static double[] Rgb(string h) { return new[] { 1, 3, 5 }.Select(i => (double)Convert.ToInt32(h.Substring(i, 2), 16)).ToArray(); }
        static string Hex(IEnumerable<double> c) { return "#" + string.Concat(c.Select(v => ((int)Math.Round(v)).ToString("x2"))); }
        static double Light(double[] c) { return 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]; }
        static string Darker(string h, double k) { return Hex(Rgb(h).Select(v => v * k)); }

        /// Os textos do jogo são claros: o fundo não pode ser.
        static string Limit(string h, double max)
        {
            double light = Light(Rgb(h));
            return light > max ? Darker(h, max / light) : h;
        }

        /// As outras cores saem das que o jogador escolhe.
        public void Derive()
        {
            Row["panel1"] = Limit(Row["panel1"], 85);
            Row["panel0"] = Darker(Row["panel1"], 0.5);
            foreach (var s in new[] { new { k = "b", team = Row["blue"] }, new { k = "r", team = Row["red"] } })
            {
                Row["card_" + s.k + "1"] = Limit(Row["card_" + s.k + "1"], 100);
                Row["card_" + s.k + "0"] = Darker(Row["card_" + s.k + "1"], 0.45);
                Row["sep_" + s.k] = s.team + "70";
                Row["ban_" + s.k] = Darker(s.team, 0.6);
            }
            Row["line"] = "side";
            // Tamanho que preenche o cartão em cada fonte.
            bool vertical = Row["icon"] == "side";
            Row["size"] = Row["font"] == "encode_expanded" ? (vertical ? "20" : "15") : Row["font"] == "barlow" ? (vertical ? "25" : "18") : vertical ? "32" : "24";
            Row["title"] = Row["font"];
        }

        /// Lê uma logo: tira o fundo liso e as bordas vazias e encaixa no quadro. null = não sobrou nada.
        public static Bitmap Import(string path)
        {
            using (Image source = PickerForm.ReadImage(path))
            using (Bitmap b = Resize(source, new RectangleF(0, 0, source.Width, source.Height), Math.Min(1f, 400f / Math.Max(source.Width, source.Height)), 0))
            {
                RemoveBackground(b);
                int x0 = b.Width, y0 = b.Height, x1 = 0, y1 = 0;
                for (int y = 0; y < b.Height; y++)
                    for (int x = 0; x < b.Width; x++)
                        if (b.GetPixel(x, y).A > 30) { x0 = Math.Min(x0, x); y0 = Math.Min(y0, y); x1 = Math.Max(x1, x + 1); y1 = Math.Max(y1, y + 1); }
                if (x1 <= x0) return null;
                var r = new RectangleF(x0, y0, x1 - x0, y1 - y0);
                return Resize(b, r, Math.Min(Box / r.Width, Box / r.Height), Box);
            }
        }

        /// box = lado do quadro em que a figura fica centralizada; 0 = sem quadro.
        static Bitmap Resize(Image source, RectangleF r, float k, int box)
        {
            float w = Math.Max(1, r.Width * k), h = Math.Max(1, r.Height * k);
            var b = new Bitmap(box > 0 ? box : (int)w, box > 0 ? box : (int)h, PixelFormat.Format32bppArgb);
            using (var g = Graphics.FromImage(b))
            using (var wrap = new ImageAttributes())
            {
                // Sem isto a borda da imagem fica meio transparente e o fundo não é reconhecido.
                wrap.SetWrapMode(WrapMode.TileFlipXY);
                g.InterpolationMode = InterpolationMode.HighQualityBicubic;
                g.PixelOffsetMode = PixelOffsetMode.HighQuality;
                float x = box > 0 ? (box - w) / 2 : 0, y = box > 0 ? (box - h) / 2 : 0;
                if (box == 0) { w = b.Width; h = b.Height; }
                g.DrawImage(source, new[] { new PointF(x, y), new PointF(x + w, y), new PointF(x, y + h) }, r, GraphicsUnit.Pixel, wrap);
            }
            return b;
        }

        static bool Near(Color a, Color b) { return Math.Abs(a.R - b.R) + Math.Abs(a.G - b.G) + Math.Abs(a.B - b.B) < 60; }

        /// Apaga, a partir das bordas, a cor dos quatro cantos, se for a mesma. Fotos e imagens já transparentes ficam como estão.
        static void RemoveBackground(Bitmap b)
        {
            int w = b.Width, h = b.Height;
            Color back = b.GetPixel(0, 0);
            if (new[] { back, b.GetPixel(w - 1, 0), b.GetPixel(0, h - 1), b.GetPixel(w - 1, h - 1) }.Any(c => c.A < 250 || !Near(c, back))) return;
            var todo = new Stack<Point>();
            for (int x = 0; x < w; x++) { todo.Push(new Point(x, 0)); todo.Push(new Point(x, h - 1)); }
            for (int y = 0; y < h; y++) { todo.Push(new Point(0, y)); todo.Push(new Point(w - 1, y)); }
            while (todo.Count > 0)
            {
                Point p = todo.Pop();
                if (p.X < 0 || p.Y < 0 || p.X >= w || p.Y >= h) continue;
                Color c = b.GetPixel(p.X, p.Y);
                if (c.A == 0 || !Near(c, back)) continue;
                b.SetPixel(p.X, p.Y, Color.Transparent);
                todo.Push(new Point(p.X + 1, p.Y)); todo.Push(new Point(p.X - 1, p.Y));
                todo.Push(new Point(p.X, p.Y + 1)); todo.Push(new Point(p.X, p.Y - 1));
            }
        }
    }

    /// Janela de criar e editar, com o visual desenhado a cada mudança.
    class ThemeEditor : Form
    {
        readonly CustomTheme theme;
        readonly Func<CustomTheme, ThemeCard> preview;
        readonly TextBox name = new TextBox { MaxLength = 24, Size = new Size(200, 28) };
        ThemeCard card;

        public ThemeEditor(CustomTheme theme, Func<CustomTheme, ThemeCard> preview, IEnumerable<string> fonts)
        {
            this.theme = theme;
            this.preview = preview;
            Text = PickerForm.L("Seu visual", "Your look", "내 디자인", "我的外观");
            BackColor = Color.FromArgb(18, 19, 28);
            ForeColor = Color.White;
            Font = new Font("Segoe UI", 10);
            FormBorderStyle = FormBorderStyle.FixedDialog;
            MaximizeBox = MinimizeBox = ShowInTaskbar = false;
            StartPosition = FormStartPosition.CenterParent;
            ClientSize = new Size(804, 412);

            name.Text = theme.Row["label"];
            name.TextChanged += delegate { ReadName(); Redraw(); };
            int x = 12;
            Field(ref x, 184, PickerForm.L("Nome", "Name", "이름", "名称"), name);
            var font = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList, Size = new Size(170, 28) };
            string[] files = fonts.OrderBy(f => f).ToArray();
            // "barlow_condensed" aparece como "Barlow Condensed".
            font.Items.AddRange(files.Select(f => (object)Regex.Replace(f, "(^|_)(.)", m => (m.Index > 0 ? " " : "") + m.Groups[2].Value.ToUpperInvariant())).ToArray());
            font.SelectedIndex = Array.IndexOf(files, theme.Row["font"]);
            font.SelectedIndexChanged += delegate { theme.Row["font"] = files[font.SelectedIndex]; Redraw(); };
            Field(ref x, 184, PickerForm.L("Fonte", "Font", "글꼴", "字体"), font);
            var layout = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList, Size = new Size(180, 28) };
            string[] places = { "center", "low", "side" };
            layout.Items.AddRange(new object[]
            {
                PickerForm.L("Deitado, rota no meio", "Flat, role centered", "가로, 포지션 중앙", "横排，位置居中"),
                PickerForm.L("Deitado, rota embaixo", "Flat, role at bottom", "가로, 포지션 아래", "横排，位置靠下"),
                PickerForm.L("Em pé", "Vertical", "세로", "竖排")
            });
            layout.SelectedIndex = Math.Max(0, Array.IndexOf(places, theme.Row["icon"]));
            layout.SelectedIndexChanged += delegate { theme.Row["icon"] = places[layout.SelectedIndex]; Redraw(); };
            Field(ref x, 184, PickerForm.L("Nome do jogador", "Player name", "선수 이름", "选手名字"), layout);
            LogoField(ref x, 184, PickerForm.L("Logo do meio", "Middle logo", "가운데 로고", "中间徽标"));

            x = 12;
            ColorField(ref x, 252, PickerForm.L("Lado azul", "Blue side", "블루 진영", "蓝色方"), "blue");
            ColorField(ref x, 252, PickerForm.L("Lado vermelho", "Red side", "레드 진영", "红色方"), "red");
            ColorField(ref x, 252, PickerForm.L("Cartões azuis", "Blue cards", "블루 카드", "蓝方卡片"), "card_b1");
            ColorField(ref x, 252, PickerForm.L("Cartões vermelhos", "Red cards", "레드 카드", "红方卡片"), "card_r1");
            ColorField(ref x, 252, PickerForm.L("Meio", "Middle", "가운데", "中间"), "panel1");

            x = 12;
            Check(ref x, PickerForm.L("Nomes em maiúsculas", "Uppercase names", "이름 대문자", "名字大写"), "upper", "1", "0");
            Check(ref x, PickerForm.L("Listras nos cartões", "Striped cards", "카드 줄무늬", "卡片条纹"), "tex", "1", "0");

            Controls.Add(new Label
            {
                AutoSize = true, Location = new Point(276, 374), ForeColor = Color.FromArgb(255, 200, 110),
                Text = PickerForm.L("Logo nova só aparece depois de reiniciar o jogo.", "A new logo only shows after restarting the game.",
                    "새 로고는 게임을 다시 시작해야 나타납니다.", "新徽标需重启游戏后才会显示。")
            });
            Button save = PickerForm.MakeButton(PickerForm.L("Salvar", "Save", "저장", "保存"), 120), cancel = PickerForm.MakeButton(PickerForm.L("Cancelar", "Cancel", "취소", "取消"), 120);
            save.Location = new Point(12, 368);
            cancel.Location = new Point(140, 368);
            save.DialogResult = DialogResult.OK;
            cancel.DialogResult = DialogResult.Cancel;
            Controls.Add(save);
            Controls.Add(cancel);
            AcceptButton = save;
            CancelButton = cancel;
            Redraw();
        }

        void ReadName()
        {
            string s = Regex.Replace(name.Text, @"[\p{C}\s]+", " ").Trim();
            theme.Row["label"] = s == "" ? CustomTheme.DefaultName : s;
        }

        void Field(ref int x, int y, string label, Control c)
        {
            Controls.Add(new Label { Text = label, AutoSize = true, Location = new Point(x, y) });
            c.Location = new Point(x, y + 24);
            c.AccessibleName = label;
            Controls.Add(c);
            x += c.Width + 14;
        }

        void Check(ref int x, string label, string key, string on, string off)
        {
            var c = new CheckBox { Text = label, AutoSize = true, Location = new Point(x, 326), Checked = theme.Row[key] == on };
            c.CheckedChanged += delegate { theme.Row[key] = c.Checked ? on : off; Redraw(); };
            Controls.Add(c);
            x += c.PreferredSize.Width + 24;
        }

        void ColorField(ref int x, int y, string label, string key)
        {
            Button b = PickerForm.MakeButton("", 142);
            Func<Color> now = () => ColorTranslator.FromHtml(theme.Row[key]);
            b.BackColor = now();
            b.Click += delegate
            {
                using (var d = new ColorDialog { Color = now(), FullOpen = true })
                {
                    if (d.ShowDialog(this) != DialogResult.OK) return;
                    theme.Row[key] = string.Format("#{0:x2}{1:x2}{2:x2}", d.Color.R, d.Color.G, d.Color.B);
                }
                Redraw();
                b.BackColor = now();
            };
            Field(ref x, y, label, b);
        }

        void LogoField(ref int x, int y, string label)
        {
            string choose = PickerForm.L("Escolher...", "Choose...", "선택...", "选择..."), change = PickerForm.L("Trocar...", "Change...", "변경...", "更换...");
            Button b = PickerForm.MakeButton(theme.Logo == null ? choose : change, 120), clear = PickerForm.MakeButton("X", 32);
            clear.Enabled = theme.Logo != null;
            Action<Bitmap> use = image =>
            {
                theme.Logo = image;
                b.Text = image == null ? choose : change;
                clear.Enabled = image != null;
                Redraw();
            };
            b.Click += delegate
            {
                using (var d = new OpenFileDialog { Filter = "PNG, JPG, BMP, GIF|*.png;*.jpg;*.jpeg;*.bmp;*.gif" })
                {
                    if (d.ShowDialog(this) != DialogResult.OK) return;
                    Bitmap image = null;
                    try { image = CustomTheme.Import(d.FileName); }
                    catch (ArgumentException) { } // não é uma imagem que o Windows conheça
                    catch (IOException) { }
                    catch (UnauthorizedAccessException) { }
                    if (image != null) { use(image); return; }
                    MessageBox.Show(this, PickerForm.L("Não consegui usar essa imagem. Tente um PNG ou JPG com a logo.", "This image cannot be used. Try a PNG or JPG with the logo.",
                        "이 이미지를 사용할 수 없습니다. 로고가 있는 PNG 또는 JPG를 선택하세요.", "无法使用该图片，请选择带有徽标的 PNG 或 JPG。"), Text, MessageBoxButtons.OK, MessageBoxIcon.Warning);
                }
            };
            clear.Click += delegate { use(null); };
            Field(ref x, y, label, b);
            clear.Location = new Point(x - 10, y + 24);
            clear.AccessibleName = PickerForm.L("Remover logo", "Remove logo", "로고 제거", "移除徽标");
            Controls.Add(clear);
        }

        void Redraw()
        {
            theme.Derive();
            ThemeCard old = card;
            card = preview(theme);
            card.Location = new Point(12, 12);
            card.TabStop = false;
            card.Cursor = Cursors.Default;
            Controls.Add(card);
            if (old != null) old.Dispose();
        }
    }
}
