// O que a prévia grande mostra além do visual: dois times do save (logos e cores), as artes instaladas e a maestria.
// Os times e as escolhas são de exemplo. Sem save ou sem arte, o que falta fica de fora.

using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.IO;
using System.Linq;
using System.Text.RegularExpressions;

namespace TFM2DraftPicker
{
    class Sample : IDisposable
    {
        /// Lado da logo no placar, como em logos.rs.
        const int Side = 80;
        // Campeão e onde está o rosto, em % da largura da arte: valores de FACES, em art.rs.
        static readonly string[][] PickNames = { new[] { "knight 64", "ninja 66", "ice_mage 64", "archer 46" }, new[] { "gladiator 46", "nightmare 56" } };
        static readonly string[][] BanNames = { new[] { "gunner 44", "monk 54", "vampire 62", "druid 44", "hunter 24" }, new[] { "astrologer 47", "lancer 49", "priest 39", "bard 47", "oni 51" } };

        public readonly Bitmap[][] Picks, Bans;
        public readonly Bitmap[] Logos = new Bitmap[2], White = new Bitmap[2];
        public readonly Color?[] Colors = new Color?[2];
        public readonly string[] Tags = { "GEN", "T1" };

        /// `mod` = pasta deste programa.
        public Sample(string mod)
        {
            string art = ArtFolder(mod);
            Picks = PickNames.Select(side => side.Select(c => Crop(art, c, 160, 250, 1)).ToArray()).ToArray();
            Bans = BanNames.Select(side => side.Select(c => Crop(art, c, 54, 54, 1)).ToArray()).ToArray();
            LoadTeams();
        }

        /// Gen.G e T1 (pedido do autor), como nos cartões. Save sem um deles: outro time no lugar. De novo a cada troca de cor.
        public void LoadTeams()
        {
            Dictionary<string, string> chosen = TeamColors.Chosen();
            string[][] all = TeamColors.Teams().Where(t => t.Length > 2 && t[2] != "").ToArray();
            string[] usual = { "Gen.G", "T1" };
            var others = new Queue<string[]>(all.Where(t => !usual.Contains(t[0])));
            string[][] teams = usual.Select(name => all.FirstOrDefault(t => t[0] == name) ?? (others.Count > 0 ? others.Dequeue() : null)).ToArray();
            for (int s = 0; s < teams.Length; s++)
            {
                if (teams[s] == null) continue;
                Free(Logos[s]);
                Free(White[s]);
                string color = chosen.ContainsKey(teams[s][0]) ? chosen[teams[s][0]] : teams[s][1];
                // shortcut: não troca uma de duas cores parecidas, como o mod faz (`choose`, em logos.rs); portar se confundir alguém.
                Colors[s] = TeamColors.IsColor(color) ? ColorTranslator.FromHtml(color) : (Color?)null;
                Tags[s] = Tag(teams[s][0]);
                Logos[s] = TeamColors.ReadLogo(teams[s][2], Side);
                White[s] = Logos[s] == null ? null : Whiten(Logos[s]);
            }
        }

        static string Tag(string name)
        {
            string[] words = name.Split(new[] { ' ', '.' }, StringSplitOptions.RemoveEmptyEntries);
            if (words[0].Length <= 5) return words[0].ToUpperInvariant();
            return words.Length > 1 ? string.Concat(words.Select(w => w.Substring(0, 1))).ToUpperInvariant() : name.Substring(0, 3).ToUpperInvariant();
        }

        /// A pasta BanPickIllust de um mod ligado, instalado à mão ou pelo Workshop. null = nenhuma.
        static string ArtFolder(string mod)
        {
            try
            {
                string up = Path.GetDirectoryName(mod), steam = up;
                while (steam != null && !Path.GetFileName(steam).Equals("steamapps", StringComparison.OrdinalIgnoreCase)) steam = Path.GetDirectoryName(steam);
                if (steam == null) return null;
                string game = Path.Combine(steam, "common", "Teamfight Manager2"), list = Path.Combine(game, "config", "game", "mods.json");
                if (!File.Exists(list)) return null;
                string enabled = Regex.Match(File.ReadAllText(list), "\"enabled_mods\"\\s*:\\s*\\[(.*?)\\]", RegexOptions.Singleline).Groups[1].Value;
                return new[] { Path.Combine(game, "mods"), Path.Combine(steam, "workshop", "content", "3009300") }
                    .Where(Directory.Exists).SelectMany(Directory.GetDirectories)
                    .Where(d => Directory.Exists(Path.Combine(d, "BanPickIllust")) && File.Exists(Path.Combine(d, "mod.mod_info")))
                    .Where(d => Regex.Matches(File.ReadAllText(Path.Combine(d, "mod.mod_info")), "\"mod_id\"\\s*:\\s*(\"[^\"]+\")").Cast<Match>().Any(m => enabled.Contains(m.Groups[1].Value)))
                    .Select(d => Path.Combine(d, "BanPickIllust"))
                    .OrderByDescending(d => Directory.GetFiles(d, "*.png").Length).FirstOrDefault();
            }
            catch (IOException) { return null; }
            catch (UnauthorizedAccessException) { return null; }
        }

        /// `part` = quanto da altura da arte aparece, com o rosto no meio.
        static Bitmap Crop(string folder, string champ, int w, int h, float part)
        {
            string[] c = champ.Split(' ');
            string path = folder == null ? null : Path.Combine(folder, c[0] + ".png");
            if (path == null || !File.Exists(path)) return null;
            try
            {
                using (Image full = PickerForm.ReadImage(path))
                {
                    float height = full.Height * part, width = Math.Min(full.Width, height * w / h);
                    float x = Math.Max(0, Math.Min(full.Width - width, full.Width * int.Parse(c[1]) / 100f - width / 2));
                    var b = new Bitmap(w, h);
                    using (Graphics g = Graphics.FromImage(b))
                    {
                        g.InterpolationMode = InterpolationMode.HighQualityBicubic;
                        g.DrawImage(full, new RectangleF(0, 0, w, h), new RectangleF(x, part < 1 ? full.Height * 0.05f : 0, width, height), GraphicsUnit.Pixel);
                    }
                    return b;
                }
            }
            catch (IOException) { return null; }
            catch (ArgumentException) { return null; }
        }

        /// Como `whiten`, em logos.rs: a parte escura vira transparência, e uma imagem com fundo é invertida.
        static Bitmap Whiten(Bitmap logo)
        {
            int n = logo.Width * logo.Height;
            Color[] px = Enumerable.Range(0, n).Select(i => logo.GetPixel(i % logo.Width, i / logo.Width)).ToArray();
            float[] light = px.Select(c => (0.299f * c.R + 0.587f * c.G + 0.114f * c.B) / 255).ToArray();
            float? cut = Contrast(Enumerable.Range(0, n).Where(i => px[i].A > 204).Select(i => light[i]).ToArray());
            float[] kept = Enumerable.Range(0, n).Select(i => px[i].A / 255f * (cut == null ? 1 : Math.Max(0, Math.Min(1, (light[i] - cut.Value + 0.08f) / 0.16f)))).ToArray();
            int[] inside = Enumerable.Range(0, n).Where(i => px[i].A > 0).ToArray();
            if (inside.Length > 0)
            {
                int left = inside.Min(i => i % logo.Width), right = inside.Max(i => i % logo.Width), top = inside[0] / logo.Width, bottom = inside.Last() / logo.Width;
                // Um pixel para dentro: a borda da imagem reduzida é meio transparente.
                Func<int, int, bool> full = (x, y) => kept[y * logo.Width + x] > 0.9f;
                bool box = right - left > 2 && bottom - top > 2 && full(left + 1, top + 1) && full(right - 1, top + 1) && full(left + 1, bottom - 1) && full(right - 1, bottom - 1);
                Func<int, bool> within = i => i % logo.Width > left && i % logo.Width < right && i / logo.Width > top && i / logo.Width < bottom;
                float[] other = kept.Select((v, i) => within(i) ? 1 - v : 0).ToArray();
                if (box && other.Sum() > inside.Length * 0.02f) kept = other;
            }
            var b = new Bitmap(logo.Width, logo.Height);
            for (int i = 0; i < n; i++) b.SetPixel(i % logo.Width, i / logo.Width, Color.FromArgb((int)(kept[i] * 255), Color.White));
            return b;
        }

        /// Brilho que melhor separa o claro do escuro (Otsu). null = a logo não tem os dois.
        static float? Contrast(float[] lights)
        {
            const int N = 64;
            var bins = new float[N];
            foreach (float l in lights) bins[Math.Min(N - 1, (int)(l * N))]++;
            float total = lights.Length, sum = bins.Select((v, i) => v * i).Sum(), n = 0, s = 0, best = 0;
            float? cut = null;
            for (int i = 0; i < N; i++)
            {
                n += bins[i];
                s += i * bins[i];
                if (n == 0 || n >= total) continue;
                float dark = s / n, light = (sum - s) / (total - n), gap = light - dark, score = n * (total - n) * gap * gap;
                if (score <= best) continue;
                best = score;
                cut = gap > 0.25f * N && n / total >= 0.05f && n / total < 0.9f ? (dark + light + 1) / 2 / N : (float?)null;
            }
            return cut;
        }

        static void Free(IDisposable d) { if (d != null) d.Dispose(); }

        public void Dispose()
        {
            foreach (Bitmap b in Picks.Concat(Bans).SelectMany(a => a).Concat(Logos).Concat(White)) Free(b);
        }
    }
}
