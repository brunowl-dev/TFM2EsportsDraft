// TFM2 Esports Draft: escolha do visual do pick e ban (pt/en/ko/zh). Código escrito pelo Claude (IA).
// Compila com o csc do .NET Framework 4 que já vem no Windows (ver build.bat): C# 5, sem $"" nem ?.
// Grava theme=<id> em %APPDATA%\TFM2EsportsDraft\config.ini; o mod lê a cada draft novo.

using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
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
        static readonly string Dir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "TFM2EsportsDraft");
        static string FilePath { get { return Path.Combine(Dir, "config.ini"); } }

        public static string Theme
        {
            get
            {
                if (!File.Exists(FilePath)) return "";
                foreach (string line in File.ReadAllLines(FilePath))
                {
                    int i = line.IndexOf('=');
                    if (i > 0 && line.Substring(0, i).Trim() == "theme") return line.Substring(i + 1).Trim();
                }
                return "";
            }
            set { Directory.CreateDirectory(Dir); File.WriteAllText(FilePath, "theme=" + value + "\r\n", new UTF8Encoding(false)); }
        }
    }

    /// Um visual, desenhado com as cores e fontes da tabela do mod, nas medidas do board.rs (tela de 1920).
    class ThemeCard : Control
    {
        const float Zoom = 0.4f;
        public readonly Dictionary<string, string> Theme;
        public bool Selected;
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

        void Write(Graphics g, string s, string font, float size, Color c, float x, float y, float w, float h)
        {
            FontFamily family = fonts[Theme[font]];
            FontStyle style = new[] { FontStyle.Regular, FontStyle.Bold }.First(family.IsStyleAvailable);
            using (var f = new Font(family, size, style, GraphicsUnit.Pixel))
            using (var b = new SolidBrush(c))
            using (var sf = new StringFormat(StringFormatFlags.NoWrap) { Alignment = StringAlignment.Center, LineAlignment = StringAlignment.Center })
                g.DrawString(s, f, b, new RectangleF(x, y, w, h), sf);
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
            for (int s = 0; s < 2; s++)
            {
                Color team = C(color[s]);
                float strip = 5 * 58 + 4;
                Fill(g, C("card_" + side[s] + "0", 232), s == 0 ? 0 : 1920 - strip, 0, strip, 61);
                for (int i = 0; i < 5; i++)
                {
                    float x = i * 160 + (s == 0 ? 0 : 1120), ban = s == 0 ? 4 + 58 * i : 1862 - 58 * i;
                    float near = (s == 0 ? i : 4 - i) / 4f * float.Parse(Theme["fade"], CultureInfo.InvariantCulture);
                    Gradient(g, Mix(C("card_" + side[s] + "0"), C("panel1"), near), Mix(C("card_" + side[s] + "1"), C("panel1"), near), x, top, 160.5f, 250);
                    // Exemplo: o vermelho escolhe agora, no terceiro cartão.
                    if (s == 1 && i == 2) Gradient(g, Color.FromArgb(30, team), Color.FromArgb(200, team), x, top, 160, 250);
                    Fill(g, C("sep_" + side[s]), s == 0 ? x + 158 : x, top + 10, 2, 230);
                    using (var p = new Pen(Color.FromArgb(110, 255, 255, 255), 5))
                        g.DrawRectangle(p, x + 64, top + (Theme["icon"] == "low" ? 130 : 88) + 4, 32, 32);
                    string name = Theme["upper"] == "1" ? names[s][i].ToUpperInvariant() : names[s][i];
                    Write(g, name, "font", float.Parse(Theme["size"], CultureInfo.InvariantCulture) * 1.2f, white, x - 20, top + 178, 200, 36);
                    Fill(g, C("ban_" + side[s]), ban, 4, 54, 54);
                    using (var p = new Pen(Color.FromArgb(170, 255, 255, 255), 3)) g.DrawLine(p, ban + 14, 18, ban + 40, 44);
                }
                using (var b = new SolidBrush(Color.FromArgb(70, 255, 255, 255))) g.FillEllipse(b, s == 0 ? 830 : 1014, top + 44, 76, 76);
                Write(g, tags[s], "title", 42, white, s == 0 ? 778 : 962, top + 134, 180, 52);
            }
            if (logo != null) g.DrawImage(logo, 928, top + 126, 64, 64);
            Fill(g, Color.FromArgb(50, 255, 255, 255), 830, top + 204, 260, 2);
            Write(g, "PICK PHASE", "title", 24, C("red"), 820, top + 208, 280, 34);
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
        readonly Label status = new Label { AutoSize = true, Location = new Point(12, 7) };
        readonly List<PrivateFontCollection> loaded = new List<PrivateFontCollection>(); // vivas enquanto a janela existir

        static string L(string pt, string en, string ko, string zh)
        {
            switch (CultureInfo.CurrentUICulture.TwoLetterISOLanguageName)
            {
                case "pt": return pt;
                case "ko": return ko;
                case "zh": return zh;
                default: return en;
            }
        }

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
            var fonts = new Dictionary<string, FontFamily>();
            foreach (string file in Directory.GetFiles(Path.Combine(mod, "font"), "*.ttf"))
            {
                var c = new PrivateFontCollection();
                c.AddFontFile(file);
                loaded.Add(c);
                fonts[Path.GetFileNameWithoutExtension(file)] = c.Families[0];
            }
            string[][] rows;
            using (var r = new StreamReader(Assembly.GetExecutingAssembly().GetManifestResourceStream("themes.tsv")))
                rows = r.ReadToEnd().Split(new[] { '\r', '\n' }, StringSplitOptions.RemoveEmptyEntries).Select(l => l.Split('\t')).ToArray();

            var list = new Panel { Dock = DockStyle.Fill, AutoScroll = true };
            foreach (string[] row in rows.Skip(1))
            {
                var theme = rows[0].Zip(row, (k, v) => new { k, v }).ToDictionary(p => p.k, p => p.v);
                if (theme["id"] == "broadcast") theme["label"] = L("PADRÃO", "DEFAULT", "기본", "默认");
                int i = cards.Count;
                string logo = Path.Combine(mod, "ui", "logo_" + theme["id"] + ".png");
                var card = new ThemeCard(theme, fonts, File.Exists(logo) ? Image.FromFile(logo) : null) { Location = new Point(12 + i % 2 * 790, i / 2 * 168) };
                card.Click += delegate { Pick(card); };
                cards.Add(card);
                list.Controls.Add(card);
            }

            var top = new Panel { Dock = DockStyle.Top, Height = 40 };
            top.Controls.Add(new Label
            {
                AutoSize = true,
                Location = new Point(12, 10),
                Text = L("Clique em um visual. Ele vale a partir do próximo pick e ban, sem reiniciar o jogo.",
                    "Click a look. It applies from the next ban/pick on, with no need to restart the game.",
                    "디자인을 클릭하세요. 다음 밴픽부터 적용되며 게임을 다시 시작할 필요가 없습니다.",
                    "点击一个外观。下一次 BP 开始生效，无需重启游戏。")
            });
            var bottom = new Panel { Dock = DockStyle.Bottom, Height = 34 };
            bottom.Controls.Add(status);
            // O que ocupa o resto da janela entra primeiro.
            Controls.AddRange(new Control[] { list, top, bottom });

            // Sem escolha, ou com id desconhecido, o mod usa o primeiro.
            Mark(cards.FirstOrDefault(c => c.Theme["id"] == Config.Theme) ?? cards[0]);
            Rectangle area = Screen.PrimaryScreen.WorkingArea;
            ClientSize = new Size(Math.Min(1594 + SystemInformation.VerticalScrollBarWidth, area.Width - 20), Math.Min(74 + (cards.Count + 1) / 2 * 168, area.Height - 60));
        }

        void Mark(ThemeCard picked)
        {
            foreach (var c in cards) { c.Selected = c == picked; c.Invalidate(); }
            status.Text = L("Visual em uso: ", "Current look: ", "현재 디자인: ", "当前外观：") + picked.Theme["label"];
        }

        void Pick(ThemeCard card)
        {
            try { Config.Theme = card.Theme["id"]; Mark(card); }
            catch (IOException ex) { Fail(ex); }
            catch (UnauthorizedAccessException ex) { Fail(ex); }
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
