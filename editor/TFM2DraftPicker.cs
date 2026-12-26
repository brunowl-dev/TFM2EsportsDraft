// TFM2 Esports Draft: escolha do visual do pick e ban (pt/en/ko/zh). Código escrito pelo Claude (IA).
// Compila com o csc do .NET Framework 4 que já vem no Windows (ver build.bat): C# 5, sem $"" nem ?.
// Grava theme=<id>, pixel=0|1 (fonte 8-bit) e local=0|1 (idioma da liga) em %APPDATA%\TFM2EsportsDraft\config.ini; o mod lê a cada draft novo.

using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Drawing.Text;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text;
using System.Windows.Forms;

namespace TFM2DraftPicker
{
    static class Config
    {
        public static readonly string Dir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "TFM2EsportsDraft");
        static string FilePath { get { return Path.Combine(Dir, "config.ini"); } }

        static string Read(string key)
        {
            if (!File.Exists(FilePath)) return "";
            foreach (string line in File.ReadAllLines(FilePath))
            {
                int i = line.IndexOf('=');
                if (i > 0 && line.Substring(0, i).Trim() == key) return line.Substring(i + 1).Trim();
            }
            return "";
        }

        static void Write(string theme, bool pixel, bool local)
        {
            Directory.CreateDirectory(Dir);
            File.WriteAllText(FilePath, "theme=" + theme + "\r\npixel=" + (pixel ? "1" : "0") + "\r\nlocal=" + (local ? "1" : "0") + "\r\n", new UTF8Encoding(false));
        }

        public static string Theme { get { return Read("theme"); } set { Write(value, Pixel, Local); } }
        /// Fonte 8-bit por cima de qualquer visual.
        public static bool Pixel { get { return Read("pixel") == "1"; } set { Write(Theme, value, Local); } }
        /// LCK em coreano, LPL em chinês e CBLOL em português.
        public static bool Local { get { return Read("local") == "1"; } set { Write(Theme, Pixel, value); } }
    }

    /// Um visual, desenhado com as cores e fontes da tabela do mod, nas medidas do board.rs (tela de 1920).
    class ThemeCard : Control
    {
        const float Zoom = 0.4f;
        public readonly Dictionary<string, string> Theme;
        public bool Selected;
        public static bool Pixel, Local;
        readonly Dictionary<string, FontFamily> fonts;
        readonly Image logo; // null no visual padrão

        public ThemeCard(Dictionary<string, string> theme, Dictionary<string, FontFamily> fonts, Image logo)
        {
            Theme = theme;
            this.fonts = fonts;
            this.logo = logo;
            Size = new Size(768 + 12, 126 + 34);
            DoubleBuffered = true;
            Cursor = Cursors.Hand;
            TabStop = true;
            AccessibleRole = AccessibleRole.RadioButton;
            AccessibleName = theme["label"];
        }

        protected override void OnGotFocus(EventArgs e) { base.OnGotFocus(e); Invalidate(); }
        protected override void OnLostFocus(EventArgs e) { base.OnLostFocus(e); Invalidate(); }
        protected override void OnKeyDown(KeyEventArgs e)
        {
            base.OnKeyDown(e);
            if (e.KeyCode == Keys.Space || e.KeyCode == Keys.Enter) OnClick(EventArgs.Empty);
        }

        Color C(string key, int alpha = 255)
        {
            string h = Theme[key];
            if (h.Length == 9) alpha = Convert.ToInt32(h.Substring(7, 2), 16);
            return Color.FromArgb(alpha, Convert.ToInt32(h.Substring(1, 2), 16), Convert.ToInt32(h.Substring(3, 2), 16), Convert.ToInt32(h.Substring(5, 2), 16));
        }

        static void Fill(Graphics g, Color c, float x, float y, float w, float h)
        {
            using (var b = new SolidBrush(c)) g.FillRectangle(b, x, y, w, h);
        }

        static void Gradient(Graphics g, Color top, Color bottom, float x, float y, float w, float h)
        {
            // Um pixel a mais: na borda o GDI+ repete a primeira cor.
            using (var b = new LinearGradientBrush(new RectangleF(x, y - 1, w, h + 2), top, bottom, LinearGradientMode.Vertical)) g.FillRectangle(b, x, y, w, h);
        }

        void Write(Graphics g, string s, string font, float size, float pixelSize, Color c, float x, float y, float w, float h, StringAlignment align = StringAlignment.Center)
        {
            Write(g, s, fonts[Pixel ? "press_start" : Theme[font]], Pixel ? pixelSize : size, c, x, y, w, h, align);
        }

        /// O nome da fase, no idioma da liga se a opção estiver ligada: ver lang.rs.
        void Phase(Graphics g, Color c, float x, float y, float w, float h)
        {
            string id = Local ? Theme["id"] : "";
            if (id == "lck" || id == "lpl")
                using (var f = new FontFamily(id == "lck" ? "Malgun Gothic" : "Microsoft YaHei")) Write(g, id == "lck" ? "선택 단계" : "选择阶段", f, 24, c, x, y, w, h, StringAlignment.Center);
            else Write(g, id == "cblol" ? "FASE DE PICKS" : "PICK PHASE", "title", 24, 16, c, x, y, w, h);
        }

        static void Write(Graphics g, string s, FontFamily family, float size, Color c, float x, float y, float w, float h, StringAlignment align)
        {
            FontStyle style = new[] { FontStyle.Regular, FontStyle.Bold }.First(family.IsStyleAvailable);
            using (var f = new Font(family, size, style, GraphicsUnit.Pixel))
            using (var b = new SolidBrush(c))
            using (var sf = new StringFormat(StringFormatFlags.NoWrap) { Alignment = align, LineAlignment = StringAlignment.Center })
                g.DrawString(s, f, b, new RectangleF(x, y, w, h), sf);
        }

        /// Pasta das imagens do mod.
        public static string Ui;

        /// Uma imagem do mod, na cor `c`. As de duas cores já vêm pintadas: branco.
        static void Tinted(Graphics g, string name, Color c, Rectangle to)
        {
            if (!File.Exists(Path.Combine(Ui, name + ".png"))) return;
            var tint = new ColorMatrix { Matrix00 = c.R / 255f, Matrix11 = c.G / 255f, Matrix22 = c.B / 255f, Matrix33 = c.A / 255f };
            using (Image image = PickerForm.ReadImage(Path.Combine(Ui, name + ".png")))
            using (var a = new ImageAttributes())
            {
                a.SetColorMatrix(tint);
                a.SetWrapMode(WrapMode.TileFlipXY); // sem isto, as bordas esticadas somem
                g.DrawImage(image, to, 0, 0, image.Width, image.Height, GraphicsUnit.Pixel, a);
            }
        }

        /// O fundo do placar de cada transmissão, como em theme.rs (BACKDROPS), com a vez do vermelho.
        void Backdrop(Graphics g, float top)
        {
            string id = Theme["id"], name = id == "cblol" || id == "lcs" ? "glow_edge_red" : id == "lec" ? "glow_corner_red" : id == "lcp" ? "dust" : id == "msi" ? "cracks" : null;
            if (name != null) Tinted(g, name, name.StartsWith("glow") ? C("red") : Color.White, new Rectangle(800, (int)top, 320, 250));
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            var g = e.Graphics;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.TextRenderingHint = TextRenderingHint.AntiAliasGridFit;
            g.Clear(Selected ? Color.FromArgb(36, 62, 58) : Color.FromArgb(29, 31, 44));
            using (var b = new SolidBrush(Color.White)) g.DrawString(Theme["label"], Font, b, 8, 5);

            g.TranslateTransform(6, 28);
            g.ScaleTransform(Zoom, Zoom);
            const float top = 64;
            string[] side = { "b", "r" }, color = { "blue", "red" }, tags = { "GEN", "T1" };
            string[][] names = { new[] { "Kiin", "Canyon", "Chovy", "Ruler", "Duro" }, new[] { "Doran", "Oner", "Faker", "Peyz", "Keria" } };
            Color white = Color.WhiteSmoke;
            Gradient(g, C("panel0"), C("panel1"), 800, top, 320, 250);
            Backdrop(g, top);
            for (int s = 0; s < 2; s++)
            {
                Color team = C(color[s]);
                float strip = 5 * 58 + 4;
                Fill(g, C("card_" + side[s] + "0", 232), s == 0 ? 0 : 1920 - strip, 0, strip, 61);
                // Como em card_source (board.rs): névoa na LEC e os cartões do centro na cor do placar.
                var row = new Rectangle(s == 0 ? 0 : 1120, (int)top, 800, 250);
                Gradient(g, C("card_" + side[s] + "0"), C("card_" + side[s] + "1"), row.X, row.Y, row.Width, row.Height);
                if (Theme["id"] == "lec") Tinted(g, "fog", Color.FromArgb(40, Color.White), row);
                float fade = float.Parse(Theme["fade"], CultureInfo.InvariantCulture);
                if (fade > 0) Tinted(g, "fade_" + color[s], C("panel1", (int)(255 * Math.Min(1, fade))), row);
                bool tall = Theme["icon"] == "side";
                for (int i = 0; i < 5; i++)
                {
                    float x = i * 160 + (s == 0 ? 0 : 1120), ban = s == 0 ? 4 + 58 * i : 1862 - 58 * i;
                    // Exemplo: o vermelho escolhe agora, no terceiro cartão.
                    if (s == 1 && i == 2) Gradient(g, Color.FromArgb(30, team), Color.FromArgb(200, team), x, top, 160, 250);
                    Fill(g, C("sep_" + side[s]), s == 0 ? x + 158 : x, tall ? top : top + 10, 2, tall ? 250 : 230);
                    if (Theme["id"] == "cblol") Fill(g, C("sep_" + side[s]), x, top + 248, 160, 2);
                    using (var p = new Pen(Color.FromArgb(110, 255, 255, 255), 5))
                        g.DrawRectangle(p, x + (Theme["icon"] != "side" ? 64 : s == 0 ? 46 : 82), top + (Theme["icon"] == "side" ? 198 : Theme["icon"] == "low" ? 130 : 88) + 4, 32, 32);
                    string name = Theme["upper"] == "1" ? names[s][i].ToUpperInvariant() : names[s][i];
                    if (Theme["icon"] == "side")
                    {
                        // Em pé, de baixo para cima.
                        GraphicsState state = g.Save();
                        g.TranslateTransform(x + (s == 0 ? 2 : 118), top + 244);
                        g.RotateTransform(-90);
                        Write(g, name, "font", float.Parse(Theme["size"], CultureInfo.InvariantCulture) * 1.1f, 16, white, 0, 0, 180, 40, StringAlignment.Near);
                        g.Restore(state);
                    }
                    else Write(g, name, "font", float.Parse(Theme["size"], CultureInfo.InvariantCulture) * 1.2f, 16, white, x - 20, top + 178, 200, 36);
                    Fill(g, C("ban_" + side[s]), ban, 4, 54, 54);
                    using (var p = new Pen(Color.FromArgb(170, 255, 255, 255), 3)) g.DrawLine(p, ban + 14, 18, ban + 40, 44);
                }
                using (var b = new SolidBrush(Color.FromArgb(70, 255, 255, 255))) g.FillEllipse(b, s == 0 ? 830 : 1014, top + 44, 76, 76);
                Write(g, tags[s], "title", 42, 32, white, s == 0 ? 778 : 962, top + 134, 180, 52);
            }
            if (logo != null) g.DrawImage(logo, 928, top + 52, 64, 64);
            Fill(g, Color.FromArgb(50, 255, 255, 255), 830, top + 204, 260, 2);
            Phase(g, C("red"), 820, top + 208, 280, 34);
            Fill(g, Theme["line"] == "side" ? C("red") : C("line"), 300, top - 6, 1320, 6);
            g.ResetTransform();

            if (Selected || Focused)
                using (var p = new Pen(Selected ? Color.FromArgb(70, 220, 150) : Color.White, Selected ? 3 : 1))
                    g.DrawRectangle(p, 1, 1, Width - 3, Height - 3);
        }
    }

    public class PickerForm : Form
    {
        readonly List<ThemeCard> cards = new List<ThemeCard>();
        readonly Panel list = new Panel { Dock = DockStyle.Fill, AutoScroll = true };
        readonly Button edit, delete;
        readonly string ui;
        readonly string[] keys;
        readonly List<Dictionary<string, string>> builtIn = new List<Dictionary<string, string>>();
        readonly Dictionary<string, FontFamily> fonts = new Dictionary<string, FontFamily>();
        List<CustomTheme> custom;
        readonly Label status = new Label { AutoSize = true, Location = new Point(12, 7) };
        readonly List<PrivateFontCollection> loaded = new List<PrivateFontCollection>(); // vivas enquanto a janela existir

        /// As que servem para criar um visual: a 8-bit é a opção da janela, para todos.
        ICollection<string> Choices { get { return fonts.Keys.Where(f => f != "press_start" && f != "fusion_pixel_12").ToArray(); } }

        public static string L(string pt, string en, string ko, string zh)
        {
            switch (CultureInfo.CurrentUICulture.TwoLetterISOLanguageName)
            {
                case "pt": return pt;
                case "ko": return ko;
                case "zh": return zh;
                default: return en;
            }
        }

        /// Pela memória: Image.FromFile travaria o arquivo enquanto a janela estivesse aberta.
        public static Image ReadImage(string path) { return Image.FromStream(new MemoryStream(File.ReadAllBytes(path))); }

        public PickerForm()
        {
            Text = "TFM2 Esports Draft";
            BackColor = Color.FromArgb(18, 19, 28);
            ForeColor = Color.White;
            Font = new Font("Segoe UI", 10);
            FormBorderStyle = FormBorderStyle.FixedSingle;
            MaximizeBox = false;
            StartPosition = FormStartPosition.CenterScreen;

            string mod = Path.GetDirectoryName(Assembly.GetExecutingAssembly().Location);
            ui = ThemeCard.Ui = Path.Combine(mod, "ui");
            foreach (string file in Directory.GetFiles(Path.Combine(mod, "font"), "*.ttf").Where(f => !f.EndsWith("_vertical.ttf")))
            {
                var c = new PrivateFontCollection();
                c.AddFontFile(file);
                loaded.Add(c);
                fonts[Path.GetFileNameWithoutExtension(file)] = c.Families[0];
            }
            string[][] rows;
            using (var r = new StreamReader(Assembly.GetExecutingAssembly().GetManifestResourceStream("themes.tsv")))
                rows = r.ReadToEnd().Split(new[] { '\r', '\n' }, StringSplitOptions.RemoveEmptyEntries).Select(l => l.Split('\t')).ToArray();

            keys = rows[0];
            foreach (string[] row in rows.Skip(1))
            {
                var theme = keys.Zip(row, (k, v) => new { k, v }).ToDictionary(p => p.k, p => p.v);
                if (theme["id"] == "broadcast") theme["label"] = L("PADRÃO", "DEFAULT", "기본", "默认");
                builtIn.Add(theme);
            }

            var top = new Panel { Dock = DockStyle.Top, Height = 48 };
            Button create = MakeButton(L("Criar visual", "Create look", "디자인 만들기", "创建外观"), 170);
            edit = MakeButton(L("Editar", "Edit", "편집", "编辑"), 110);
            delete = MakeButton(L("Excluir", "Delete", "삭제", "删除"), 110);
            create.Location = new Point(12, 9);
            edit.Location = new Point(190, 9);
            delete.Location = new Point(308, 9);
            create.Click += delegate { Edit(null); };
            edit.Click += delegate { Edit(SelectedCustom()); };
            delete.Click += delegate { Delete(SelectedCustom()); };
            Button teams = MakeButton(L("Cores dos times", "Team colors", "팀 색상", "队伍颜色"), 150);
            teams.Location = new Point(426, 9);
            teams.Click += delegate { Try(() => { using (var f = new TeamColors()) f.ShowDialog(this); }); };
            top.Controls.AddRange(new Control[] { create, edit, delete, teams });
            ThemeCard.Pixel = Config.Pixel;
            var pixel = new CheckBox { AutoSize = true, Location = new Point(592, 13), Text = L("Fonte 8-bit", "8-bit font", "8비트 글꼴", "8 位像素字体"), Checked = ThemeCard.Pixel };
            pixel.CheckedChanged += delegate
            {
                if (pixel.Checked == ThemeCard.Pixel) return;
                if (Try(() => Config.Pixel = pixel.Checked)) ThemeCard.Pixel = pixel.Checked;
                else pixel.Checked = ThemeCard.Pixel;
                foreach (var c in cards) c.Invalidate();
            };
            top.Controls.Add(pixel);
            ThemeCard.Local = Config.Local;
            var local = new CheckBox { AutoSize = true, Location = new Point(706, 13), Text = L("Idioma da liga (LCK, LPL, CBLOL)", "League's language (LCK, LPL, CBLOL)", "리그 언어 (LCK, LPL, CBLOL)", "赛区语言 (LCK, LPL, CBLOL)"), Checked = ThemeCard.Local };
            local.CheckedChanged += delegate
            {
                if (local.Checked == ThemeCard.Local) return;
                if (Try(() => Config.Local = local.Checked)) ThemeCard.Local = local.Checked;
                else local.Checked = ThemeCard.Local;
                foreach (var c in cards) c.Invalidate();
            };
            top.Controls.Add(local);
            top.Controls.Add(new Label
            {
                AutoSize = true,
                Location = new Point(980, 14),
                Text = L("Clique em um visual. Ele vale a partir do próximo pick e ban, sem reiniciar o jogo.",
                    "Click a look. It applies from the next ban/pick on, with no need to restart the game.",
                    "디자인을 클릭하세요. 다음 밴픽부터 적용되며 게임을 다시 시작할 필요가 없습니다.",
                    "点击一个外观。下一次 BP 开始生效，无需重启游戏。")
            });
            var bottom = new Panel { Dock = DockStyle.Bottom, Height = 34 };
            bottom.Controls.Add(status);
            // O que ocupa o resto da janela entra primeiro.
            Controls.AddRange(new Control[] { list, top, bottom });

            custom = CustomTheme.LoadAll(keys, Choices);
            // Uma atualização do mod pode apagar as logos do jogador, ou mudar a pasta.
            if (custom.Count > 0) Try(() => { foreach (var t in custom) t.WriteLogo(ui); CustomTheme.SaveTable(custom, keys, ui); });
            Fill();
            Rectangle area = Screen.PrimaryScreen.WorkingArea;
            ClientSize = new Size(Math.Min(1594 + SystemInformation.VerticalScrollBarWidth, area.Width - 20), Math.Min(82 + (cards.Count + 1) / 2 * 168, area.Height - 60));
        }

        public static Button MakeButton(string text, int width)
        {
            var b = new Button { Text = text, Size = new Size(width, 30), FlatStyle = FlatStyle.Flat, BackColor = Color.FromArgb(44, 47, 66), ForeColor = Color.White };
            b.FlatAppearance.BorderColor = Color.FromArgb(96, 100, 128);
            return b;
        }

        ThemeCard BuiltIn(Dictionary<string, string> t)
        {
            string logo = Path.Combine(ui, "logo_" + t["id"] + ".png");
            return new ThemeCard(t, fonts, File.Exists(logo) ? ReadImage(logo) : null);
        }

        ThemeCard Custom(CustomTheme t) { return new ThemeCard(t.Row, fonts, t.Logo); }

        /// Os do jogador primeiro. Sem escolha, ou com id desconhecido, o mod usa o primeiro dos dele.
        void Fill()
        {
            foreach (var c in cards) c.Dispose();
            cards.Clear();
            cards.AddRange(custom.Select(Custom));
            cards.AddRange(builtIn.Select(BuiltIn));
            for (int i = 0; i < cards.Count; i++)
            {
                ThemeCard card = cards[i];
                card.Location = new Point(12 + i % 2 * 790, i / 2 * 168 + list.AutoScrollPosition.Y);
                card.Click += delegate { Pick(card); };
                list.Controls.Add(card);
            }
            Mark(cards.FirstOrDefault(c => c.Theme["id"] == Config.Theme) ?? cards[custom.Count]);
        }

        CustomTheme SelectedCustom()
        {
            ThemeCard card = cards.First(c => c.Selected);
            return custom.FirstOrDefault(t => t.Row == card.Theme);
        }

        /// null = novo, a partir do visual em uso.
        void Edit(CustomTheme old)
        {
            var row = new Dictionary<string, string>(cards.First(c => c.Selected).Theme);
            if (old == null) { row["id"] = CustomTheme.NewId(custom); row["label"] = CustomTheme.DefaultName; }
            var draft = new CustomTheme { Row = row, Logo = old == null ? null : old.Logo };
            using (var f = new ThemeEditor(draft, Custom, Choices))
                if (f.ShowDialog(this) == DialogResult.OK) Save(old, draft);
        }

        void Save(CustomTheme old, CustomTheme draft)
        {
            List<CustomTheme> next = old == null ? custom.Concat(new[] { draft }).ToList() : custom.Select(t => t == old ? draft : t).ToList();
            bool saved = Try(() =>
            {
                Directory.CreateDirectory(Config.Dir);
                draft.SaveLogo();
                draft.WriteLogo(ui);
                CustomTheme.SaveTable(next, keys, ui);
                Config.Theme = draft.Id;
            });
            if (!saved) return;
            custom = next;
            Fill();
            if (draft.Logo != null && (old == null || old.Logo != draft.Logo))
                status.Text += L("  |  Reinicie o jogo para a logo aparecer.", "  |  Restart the game to see the logo.", "  |  로고는 게임을 다시 시작하면 나타납니다.", "  |  重启游戏后显示徽标。");
        }

        void Delete(CustomTheme t)
        {
            string ask = L("Excluir este visual? Não dá para desfazer.", "Delete this look? This cannot be undone.", "이 디자인을 삭제할까요? 되돌릴 수 없습니다.", "删除该外观？此操作无法撤销。");
            if (MessageBox.Show(this, ask + "\n\n" + t.Row["label"], Text, MessageBoxButtons.YesNo, MessageBoxIcon.Warning, MessageBoxDefaultButton.Button2) == DialogResult.Yes) Remove(t);
        }

        void Remove(CustomTheme t)
        {
            List<CustomTheme> next = custom.Where(c => c != t).ToList();
            // A tabela primeiro: se apagar a logo falhar, sobra só um arquivo sem uso.
            if (!Try(() => { Config.Theme = builtIn[0]["id"]; CustomTheme.SaveTable(next, keys, ui); })) return;
            custom = next;
            Fill();
            Try(() => t.Delete(ui));
        }

        void Mark(ThemeCard picked)
        {
            foreach (var c in cards) { c.Selected = c == picked; c.Invalidate(); }
            status.Text = L("Visual em uso: ", "Current look: ", "현재 디자인: ", "当前外观：") + picked.Theme["label"];
            edit.Enabled = delete.Enabled = SelectedCustom() != null;
        }

        void Pick(ThemeCard card)
        {
            if (Try(() => Config.Theme = card.Theme["id"])) Mark(card);
        }

        bool Try(Action action)
        {
            try { action(); return true; }
            catch (IOException ex) { Fail(ex); }
            catch (UnauthorizedAccessException ex) { Fail(ex); }
            return false;
        }

        void Fail(Exception ex) { MessageBox.Show(this, ex.Message, Text, MessageBoxButtons.OK, MessageBoxIcon.Error); }

        [STAThread]
        static void Main()
        {
            Application.EnableVisualStyles();
            try { Application.Run(new PickerForm()); }
            catch (IOException)
            {
                MessageBox.Show(L("Deixe este programa na pasta do mod, junto da pasta font.", "Keep this program in the mod's folder, next to the font folder.",
                    "이 프로그램을 모드 폴더에 font 폴더와 함께 두세요.", "请将本程序放在模组文件夹内，与 font 文件夹在一起。"), "TFM2 Esports Draft");
            }
        }
    }
}
