// TFM2 Esports Draft: escolha do visual do pick e ban (pt/en/ko/zh). Código escrito pelo Claude (IA).
// Compila com o csc do .NET Framework 4 que já vem no Windows (ver build.bat): C# 5, sem $"" nem ?.
// Grava theme=<id>, pixel=0|1 (fonte 8-bit), local=0|1 (idioma da liga), mastery=0|1 (maestria sobre a arte), white=0|1 (logos brancas), score=white|team|sides (placar) e teams=choice|sides|league (cores dos times) em %APPDATA%\TFM2EsportsDraft\config.ini; o mod lê a cada draft novo.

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

        /// Troca uma linha e mantém as outras.
        static void Set(string key, string value)
        {
            Directory.CreateDirectory(Dir);
            string[] old = File.Exists(FilePath) ? File.ReadAllLines(FilePath) : new string[0];
            var kept = old.Where(l => l.Contains("=") && l.Split('=')[0].Trim() != key);
            File.WriteAllLines(FilePath, kept.Concat(new[] { key + "=" + value }).ToArray(), new UTF8Encoding(false));
        }

        public static string Theme { get { return Read("theme"); } set { Set("theme", value); } }
        /// Fonte 8-bit por cima de qualquer visual.
        public static bool Pixel { get { return Read("pixel") == "1"; } set { Set("pixel", value ? "1" : "0"); } }
        /// LCK em coreano, LPL em chinês e CBLOL em português.
        public static bool Local { get { return Read("local") == "1"; } set { Set("local", value ? "1" : "0"); } }
        /// Tira a maestria de cima da arte de quem já escolheu.
        public static bool HideMastery { get { return Read("mastery") == "0"; } set { Set("mastery", value ? "0" : "1"); } }
        /// Logos dos times em branco. Na v0.15.0 era teams=white: como `white_logos`, em theme.rs.
        public static bool WhiteLogos { get { return Read("white") == "1" || (string.IsNullOrEmpty(Read("white")) && Read("teams") == "white"); } set { Set("white", value ? "1" : "0"); } }
        /// O placar da série: 0 = branco, 1 = a cor de cada time, 2 = azul e vermelho.
        static readonly string[] ScoreModes = { "white", "team", "sides" };
        public static int Score { get { return Math.Max(0, Array.IndexOf(ScoreModes, Read("score"))); } set { Set("score", ScoreModes[value]); } }
        /// Os times: 0 = as cores que o jogador escolher, 1 = sempre azul e vermelho, 2 = as cores da transmissão.
        static readonly string[] TeamModes = { "choice", "sides", "league" };
        public static int Teams { get { return Math.Max(0, Array.IndexOf(TeamModes, Read("teams"))); } set { Set("teams", TeamModes[value]); } }
    }

    /// Um visual, desenhado com as cores e fontes da tabela do mod, nas medidas do board.rs (tela de 1920).
    class ThemeCard : Control
    {
        readonly float zoom;
        readonly Sample sample; // só na prévia grande
        public readonly Dictionary<string, string> Theme;
        public bool Selected;
        public static bool Pixel, Local, WhiteLogos, HideMastery, League;
        /// Azul e vermelho em qualquer visual, menos no padrão, que já é assim, e nos do jogador: como `sided`, em theme.rs. null = as cores do visual.
        public static Color[] Sides;
        /// Ver Config.Score, e o azul e o vermelho dele.
        public static int Score;
        public static Color[] ScoreSides;
        readonly Dictionary<string, FontFamily> fonts;
        readonly Image logo; // null no visual padrão

        public ThemeCard(Dictionary<string, string> theme, Dictionary<string, FontFamily> fonts, Image logo, Sample sample = null)
        {
            Theme = theme;
            this.fonts = fonts;
            this.logo = logo;
            this.sample = sample;
            zoom = sample == null ? 0.4f : 0.8f;
            Size = new Size((int)(1920 * zoom) + 12, (int)(315 * zoom) + (sample == null ? 34 : 12));
            DoubleBuffered = true;
            AccessibleName = theme["label"];
            AccessibleRole = sample == null ? AccessibleRole.RadioButton : AccessibleRole.Graphic;
            TabStop = sample == null;
            SetStyle(ControlStyles.Selectable, TabStop);
            if (TabStop) Cursor = Cursors.Hand;
        }

        /// Transmissões com as cores dos times: TEAM_COLORS, em theme.rs.
        static readonly string[] TeamDyed = { "lec", "lcs", "lcp", "cblol" };

        Color ScoreColor(int s)
        {
            return Score == 0 ? Color.FromArgb(244, 244, 244) : Score == 2 ? ScoreSides[s] : sample.Colors[s] ?? ColorTranslator.FromHtml(Theme[s == 0 ? "blue" : "red"]);
        }

        /// A cor de cada time na prévia, ou a do lado.
        Color TeamColor(int s)
        {
            string h = Theme[s == 0 ? "blue" : "red"];
            return Sides != null ? Sides[s] : (League ? null : sample.Colors[s]) ?? ColorTranslator.FromHtml(h);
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
            int s = key == "blue" || key.Contains("_b") ? 0 : key == "red" || key.Contains("_r") ? 1 : -1;
            bool card = key.StartsWith("card"), ban = key.StartsWith("ban"), lec = Theme["id"] == "lec";
            bool dyed = Sides != null ? Theme["id"] != "broadcast" && !Theme["id"].StartsWith("user_") : !League && sample != null && TeamDyed.Contains(Theme["id"]);
            if (dyed && s >= 0 && (card ? lec : !(ban && lec)))
            {
                // Como `dyed` e `soft`, em theme.rs.
                Color c = sample != null ? TeamColor(s) : Sides[s];
                bool light = c.R > 140 && c.G > 140 && c.B > 140;
                float k = card ? (key.EndsWith("0") ? 0.6f : 0.5f) - (light ? 0.2f : 0) : ban ? (light ? 0.6f : 0.85f) : 1;
                return Color.FromArgb(alpha, (int)(c.R * k), (int)(c.G * k), (int)(c.B * k));
            }
            return Color.FromArgb(alpha, Convert.ToInt32(h.Substring(1, 2), 16), Convert.ToInt32(h.Substring(3, 2), 16), Convert.ToInt32(h.Substring(5, 2), 16));
        }

        static Color Mix(Color a, Color b, float k)
        {
            return Color.FromArgb((int)(a.R + (b.R - a.R) * k), (int)(a.G + (b.G - a.G) * k), (int)(a.B + (b.B - a.B) * k));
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
            string id = Theme["id"], name = id == "cblol" || id == "lcs" ? "glow_edge_red" : id == "lec" ? "glow_corner_red" : id == "lcp" ? "dust" : id == "msi" ? "cracks" : id == "lck" ? "nebula" : null;
            if (name != null) Tinted(g, name, name.StartsWith("glow") ? C("red") : Color.White, new Rectangle(800, (int)top, 320, 250));
        }

        /// A arte no cartão, escurecida do lado do nome.
        static void Art(Graphics g, Image art, float x, float top, int s, bool tall)
        {
            g.DrawImage(art, x, top, 160, 250);
            Color dark = Color.FromArgb(216, 0, 0, 0);
            if (!tall) { Gradient(g, Color.Transparent, dark, x, top + 90, 160, 160); return; }
            using (var b = new LinearGradientBrush(new RectangleF(x - 1, top, 162, 250), s == 0 ? dark : Color.Transparent, s == 0 ? Color.Transparent : dark, LinearGradientMode.Horizontal))
                g.FillRectangle(b, x, top, 160, 250);
        }

        /// O que o jogo põe nos cartões dos saves, nos lugares de `hold_slots` (board.rs): os campeões preferidos e, em quem já escolheu, o bônus.
        void Mastery(Graphics g, float x, float top, bool done)
        {
            if (done && HideMastery) return;
            for (int i = 0; i < 4; i++)
            {
                Fill(g, Color.FromArgb(22, 23, 33), x + 18 + i * 32, top + 8, 28, 28);
                using (var b = new SolidBrush(Color.FromArgb(150, 160, 190))) g.FillEllipse(b, x + 25 + i * 32, top + 15, 14, 14);
            }
            if (!done) return;
            Fill(g, Color.FromArgb(29, 31, 44), x + 46, top + 42, 30, 30);
            using (var b = new SolidBrush(Color.Gold)) g.FillPolygon(b, new[] { new PointF(x + 61, top + 47), new PointF(x + 71, top + 57), new PointF(x + 61, top + 67), new PointF(x + 51, top + 57) });
            Write(g, "+8%", Font.FontFamily, 16, Color.White, x + 76, top + 42, 50, 30, StringAlignment.Near);
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            var g = e.Graphics;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.TextRenderingHint = TextRenderingHint.AntiAliasGridFit;
            g.Clear(Selected ? Color.FromArgb(36, 62, 58) : Color.FromArgb(29, 31, 44));
            if (sample == null) using (var b = new SolidBrush(Color.White)) g.DrawString(Theme["label"], Font, b, 8, 5);

            g.TranslateTransform(6, sample == null ? 28 : 6);
            g.ScaleTransform(zoom, zoom);
            g.InterpolationMode = InterpolationMode.HighQualityBicubic;
            const float top = 64;
            string[] side = { "b", "r" }, color = { "blue", "red" }, tags = sample == null ? new[] { "GEN", "T1" } : sample.Tags;
            string[][] names = { new[] { "Kiin", "Canyon", "Chovy", "Ruler", "Duro" }, new[] { "Doran", "Oner", "Faker", "Peyz", "Keria" } };
            Color white = Color.WhiteSmoke;
            Gradient(g, C("panel0"), C("panel1"), 800, top, 320, 250);
            Backdrop(g, top);
            for (int s = 0; s < 2; s++)
            {
                Color team = C(color[s]);
                float strip = 5 * 58 + 4;
                Fill(g, C("card_" + side[s] + "0", 232), s == 0 ? 0 : 1920 - strip, 0, strip, 61);
                // Como em card_source (board.rs): água e fogo na LEC e os cartões do centro na cor do placar.
                var row = new Rectangle(s == 0 ? 0 : 1120, (int)top, 800, 250);
                Gradient(g, C("card_" + side[s] + "0"), C("card_" + side[s] + "1"), row.X, row.Y, row.Width, row.Height);
                if (Theme["id"] == "lec")
                {
                    // Como `flow`, em theme.rs.
                    bool warm = team.R > team.B + 60;
                    Tinted(g, "smoke_" + color[s], Color.FromArgb(128, Mix(team, warm ? Color.FromArgb(106, 8, 8) : Color.Black, 0.7f)), row);
                    Tinted(g, "fog_" + color[s], Color.FromArgb(102, Mix(team, warm ? Color.FromArgb(255, 208, 48) : Color.White, 0.45f)), row);
                }
                float fade = float.Parse(Theme["fade"], CultureInfo.InvariantCulture);
                if (fade > 0) Tinted(g, "fade_" + color[s], C("panel1", (int)(255 * Math.Min(1, fade))), row);
                bool tall = Theme["icon"] == "side";
                for (int i = 0; i < 5; i++)
                {
                    float x = i * 160 + (s == 0 ? 0 : 1120), ban = s == 0 ? 4 + 58 * i : 1862 - 58 * i;
                    // Exemplo: o vermelho escolhe agora, no terceiro cartão.
                    if (s == 1 && i == 2)
                    {
                        if (tall) Tinted(g, "vignette", Color.FromArgb(217, team), new Rectangle((int)x, (int)top, 160, 250));
                        else Gradient(g, Color.FromArgb(30, team), Color.FromArgb(200, team), x, top, 160, 250);
                    }
                    Bitmap art = sample != null && i < sample.Picks[s].Length ? sample.Picks[s][i] : null;
                    if (art != null) Art(g, art, x, top, s, tall);
                    Fill(g, C("sep_" + side[s]), s == 0 ? x + 158 : x, tall ? top : top + 10, 2, tall ? 250 : 230);
                    if (Theme["id"] == "cblol") Fill(g, C("sep_" + side[s]), x, top + 248, 160, 2);
                    if (sample != null) Mastery(g, x, top, i < sample.Picks[s].Length);
                    if (art == null) using (var p = new Pen(Color.FromArgb(110, 255, 255, 255), 5))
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
                    if (sample != null && sample.Bans[s][i] != null) g.DrawImage(sample.Bans[s][i], ban, 4, 54, 54);
                    using (var p = new Pen(Color.FromArgb(170, 255, 255, 255), 3)) g.DrawLine(p, ban + 14, 18, ban + 40, 44);
                }
                Bitmap emblem = sample == null ? null : WhiteLogos ? sample.White[s] : sample.Logos[s];
                if (emblem != null) g.DrawImage(emblem, s == 0 ? 830 : 1010, top + 44, 80, 80);
                else using (var b = new SolidBrush(Color.FromArgb(WhiteLogos ? 255 : 70, 255, 255, 255))) g.FillEllipse(b, s == 0 ? 830 : 1014, top + 44, 76, 76);
                // Sigla longa, letra menor: como `set_tag`, em board.rs.
                int letters = tags[s].Length, fits = Theme["title"] == "encode_expanded" ? 4 : 6;
                Write(g, tags[s], "title", 42f * fits / Math.Max(fits, letters), letters <= 3 ? 32 : letters == 4 ? 24 : 16, white, s == 0 ? 778 : 962, top + 134, 180, 52);
            }
            // 2 a 1, em série de cinco: como `sets_source`, em board.rs.
            if (sample != null) for (int s = 0; s < 2; s++)
            {
                int wins = 2 - s;
                if (Theme["id"] == "lck") { Write(g, wins.ToString(), "title", 30, 24, ScoreColor(s), s == 0 ? 828 : 1012, top + 176, 80, 30); continue; }
                for (int i = 0; i < 3; i++)
                {
                    float x = (s == 0 ? 868 : 1052) - 43 + i * 30;
                    if (i < wins) Fill(g, ScoreColor(s), x, top + 14, 26, 16);
                    else using (var p = new Pen(Color.FromArgb(244, 244, 244), 2)) g.DrawRectangle(p, x + 1, top + 15, 24, 14);
                }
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
        readonly Panel stage = new Panel { Dock = DockStyle.Top, Height = 310 };
        Sample sample;
        ThemeCard live;
        /// Visual que a prévia mostra, na ordem de `cards`. Não muda o que está em uso.
        readonly ComboBox shown = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList, FlatStyle = FlatStyle.Flat, Width = 230, Margin = new Padding(3, 5, 12, 3), MaxDropDownItems = 20, BackColor = Color.FromArgb(44, 47, 66), ForeColor = Color.White };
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

            // Em cima, os visuais; embaixo, o que vale para todos.
            var top = new FlowLayoutPanel { Dock = DockStyle.Top, Height = 92, Padding = new Padding(9, 6, 0, 0) };
            Button create = MakeButton(L("Criar visual", "Create look", "디자인 만들기", "创建外观"), 170);
            edit = MakeButton(L("Editar", "Edit", "편집", "编辑"), 110);
            delete = MakeButton(L("Excluir", "Delete", "삭제", "删除"), 110);
            create.Click += delegate { Edit(null); };
            edit.Click += delegate { Edit(SelectedCustom()); };
            delete.Click += delegate { Delete(SelectedCustom()); };
            Label hint = Caption(L("Clique em um visual. Tudo aqui vale a partir do próximo pick e ban, sem reiniciar o jogo.",
                "Click a look. Everything here applies from the next ban/pick on, with no need to restart the game.",
                "디자인을 클릭하세요. 모든 설정은 다음 밴픽부터 적용되며 게임을 다시 시작할 필요가 없습니다.",
                "点击一个外观。所有设置从下一次 BP 开始生效，无需重启游戏。"));
            hint.ForeColor = Color.Silver;
            top.Controls.AddRange(new Control[] { create, edit, delete, hint });
            top.SetFlowBreak(hint, true);

            var mode = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList, FlatStyle = FlatStyle.Flat, Width = 230, Margin = new Padding(3, 6, 3, 3), BackColor = Color.FromArgb(44, 47, 66), ForeColor = Color.White };
            mode.AccessibleName = L("Times", "Teams", "팀", "队伍");
            mode.Items.AddRange(new object[] {
                L("Você escolhe as cores", "Your choice", "직접 선택", "自定义颜色"),
                L("Sempre azul e vermelho", "Always blue-red", "항상 파랑-빨강", "始终蓝红"),
                L("Cores da liga", "League colors", "리그 색상", "赛区配色") });
            Button teams = MakeButton(L("Cores dos times", "Team colors", "팀 색상", "队伍颜色"), 150);
            teams.Click += delegate { Try(() => { using (var f = new TeamColors()) f.ShowDialog(this); sample.LoadTeams(); Redraw(); }); };
            Action apply = () =>
            {
                // Com azul e vermelho, ou com as cores da liga, as escolhidas não contam.
                teams.Enabled = mode.SelectedIndex == 0;
                ThemeCard.League = mode.SelectedIndex == 2;
                ThemeCard.Sides = mode.SelectedIndex != 1 ? null : new[] { "blue", "red" }.Select(k => ColorTranslator.FromHtml(builtIn[0][k])).ToArray();
                Redraw();
            };
            int saved = mode.SelectedIndex = Config.Teams;
            apply();
            mode.SelectedIndexChanged += delegate
            {
                if (mode.SelectedIndex == saved) return;
                if (Try(() => Config.Teams = mode.SelectedIndex)) saved = mode.SelectedIndex;
                else mode.SelectedIndex = saved;
                apply();
            };
            var score = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList, FlatStyle = FlatStyle.Flat, Width = 150, Margin = new Padding(3, 6, 3, 3), BackColor = Color.FromArgb(44, 47, 66), ForeColor = Color.White };
            score.AccessibleName = L("Placar", "Score", "세트 스코어", "比分");
            score.Items.AddRange(new object[] { L("Branco", "White", "흰색", "白色"), L("Cor do time", "Team color", "팀 색상", "队伍颜色"), L("Azul e vermelho", "Blue and red", "파랑-빨강", "蓝红") });
            ThemeCard.ScoreSides = new[] { "blue", "red" }.Select(k => ColorTranslator.FromHtml(builtIn[0][k])).ToArray();
            score.SelectedIndex = ThemeCard.Score = Config.Score;
            score.SelectedIndexChanged += delegate
            {
                if (score.SelectedIndex == ThemeCard.Score) return;
                if (Try(() => Config.Score = score.SelectedIndex)) ThemeCard.Score = score.SelectedIndex;
                else score.SelectedIndex = ThemeCard.Score;
                Redraw();
            };
            ThemeCard.Pixel = Config.Pixel;
            ThemeCard.Local = Config.Local;
            ThemeCard.WhiteLogos = Config.WhiteLogos;
            ThemeCard.HideMastery = Config.HideMastery;
            top.Controls.AddRange(new Control[] {
                Caption(mode.AccessibleName + ":"), mode, teams, Caption(score.AccessibleName + ":"), score,
                Option(L("Logos brancas", "White logos", "흰색 로고", "白色徽标"), ThemeCard.WhiteLogos, on => Config.WhiteLogos = ThemeCard.WhiteLogos = on),
                Option(L("Fonte 8-bit", "8-bit font", "8비트 글꼴", "8 位像素字体"), ThemeCard.Pixel, on => Config.Pixel = ThemeCard.Pixel = on),
                Option(L("Idioma da liga (LCK, LPL, CBLOL)", "League's language (LCK, LPL, CBLOL)", "리그 언어 (LCK, LPL, CBLOL)", "赛区语言 (LCK, LPL, CBLOL)"), ThemeCard.Local, on => Config.Local = ThemeCard.Local = on),
                Option(L("Esconder maestria", "Hide champion mastery", "챔피언 숙련도 숨기기", "隐藏英雄熟练度"), ThemeCard.HideMastery, on => Config.HideMastery = ThemeCard.HideMastery = on) });
            var bottom = new Panel { Dock = DockStyle.Bottom, Height = 34 };
            bottom.Controls.Add(status);
            // O que ocupa o resto da janela entra primeiro.
            Controls.AddRange(new Control[] { list, stage, top, bottom });
            sample = new Sample(mod);
            shown.AccessibleName = L("Prévia", "Preview", "미리보기", "预览");
            shown.SelectedIndexChanged += delegate { if (shown.SelectedIndex >= 0) Show(cards[shown.SelectedIndex].Theme); };
            var strip = new FlowLayoutPanel { Dock = DockStyle.Top, Height = 38, Padding = new Padding(9, 0, 0, 0) };
            Label note = Caption(L("Só para olhar: para usar um visual, clique nele abaixo. Times e escolhas de exemplo.", "Just a look: to use one, click it below. Sample teams and picks.",
                "보기 전용입니다. 사용하려면 아래에서 클릭하세요. 팀과 픽은 예시입니다.", "仅供查看：点击下方的外观即可使用。队伍与选择仅为示例。"));
            note.ForeColor = Color.Silver;
            strip.Controls.AddRange(new Control[] { Caption(shown.AccessibleName + ":"), shown, note });
            stage.Controls.Add(strip);

            custom = CustomTheme.LoadAll(keys, Choices);
            // Uma atualização do mod pode apagar as logos do jogador, ou mudar a pasta.
            if (custom.Count > 0) Try(() => { foreach (var t in custom) t.WriteLogo(ui); CustomTheme.SaveTable(custom, keys, ui); });
            Fill();
            Rectangle area = Screen.PrimaryScreen.WorkingArea;
            ClientSize = new Size(Math.Min(1594 + SystemInformation.VerticalScrollBarWidth, area.Width - 20), Math.Min(top.Height + stage.Height + 34 + (cards.Count + 1) / 2 * 168, area.Height - 60));
        }

        void Redraw()
        {
            foreach (var c in cards) c.Invalidate();
            if (live != null) live.Invalidate();
        }

        static Label Caption(string text) { return new Label { AutoSize = true, Margin = new Padding(3, 9, 3, 0), Text = text }; }

        /// Caixa que grava na hora. Se não der, volta ao que era.
        CheckBox Option(string text, bool on, Action<bool> save)
        {
            var box = new CheckBox { AutoSize = true, Margin = new Padding(16, 8, 0, 0), Text = text, Checked = on };
            box.CheckedChanged += delegate
            {
                if (box.Checked == on) return;
                if (Try(() => save(box.Checked))) on = box.Checked;
                else { box.Checked = on; Try(() => save(on)); }
                Redraw();
            };
            return box;
        }

        public static Button MakeButton(string text, int width)
        {
            var b = new Button { Text = text, Size = new Size(width, 30), FlatStyle = FlatStyle.Flat, BackColor = Color.FromArgb(44, 47, 66), ForeColor = Color.White };
            b.FlatAppearance.BorderColor = Color.FromArgb(96, 100, 128);
            return b;
        }

        Image BuiltInLogo(Dictionary<string, string> t)
        {
            string logo = Path.Combine(ui, "logo_" + t["id"] + ".png");
            return File.Exists(logo) ? ReadImage(logo) : null;
        }

        ThemeCard BuiltIn(Dictionary<string, string> t) { return new ThemeCard(t, fonts, BuiltInLogo(t)); }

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

        /// Na prévia grande.
        void Show(Dictionary<string, string> theme)
        {
            if (live != null) live.Dispose();
            CustomTheme own = custom.FirstOrDefault(t => t.Row == theme);
            live = new ThemeCard(theme, fonts, own != null ? own.Logo : BuiltInLogo(theme), sample) { Location = new Point(12, 38) };
            stage.Controls.Add(live);
        }

        void Mark(ThemeCard picked)
        {
            foreach (var c in cards) { c.Selected = c == picked; c.Invalidate(); }
            shown.Items.Clear();
            shown.Items.AddRange(cards.Select(c => (object)c.Theme["label"]).ToArray());
            shown.SelectedIndex = cards.IndexOf(picked);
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
