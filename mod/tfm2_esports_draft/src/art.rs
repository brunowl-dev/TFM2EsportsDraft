//! Arte dos campeões instalada pelo jogador: qualquer mod ligado com a pasta `BanPickIllust`, que é a
//! convenção usada pelo Ban/Pick View Plus. Sem arte, o cartão fica com o campeão desenhado pelo jogo.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Instant;

use crate::focus::{self, Focus};
use crate::log_line;

const FOLDER: &str = "BanPickIllust";

/// Pacotes cujos rostos foram medidos (o segundo é o primeiro mais 9 campeões); em outro, a pose é outra.
const MEASURED: [&str; 2] = ["asset/Pixel_Base_Game_Illustration/", "asset/pixel_illustrations_complete/"];
/// Onde fica o rosto, em % da largura da imagem.
const FACES: &str = "
alchemist 64 amazon 62 android 70 archer 46 astrologer 47 bard 47 barrier_mage 61 barrier_magician 61 beastman 71 berserker 43 beserker 43
bombardier 31 bomber 39 boomerang 41 boomerang_hunter 41 candygel 64 cavalry_knight 49 cf_sun_mage 43 chef 37 circus_blade 61 clown 70
construct 56 crossbowman 39 dancer 73 dark_mage 62 demon 32 dokkaebi 53 druid 44 dual_blader 64 enchantress 55 executioner 52 exorcist 67
ferryman 38 fighter 61 fireblade 62 gambler 56 ghost 66 ghostrabbit 49 gladiator 46 guardian_spirit 65 gunner 44 hammerer 50 harpooner 28
harpy 60 hellion 40 hitman 20 hunter 24 hypnotist 71 ice_mage 64 illusionist 58 inquisitor 49 jiangshi 43 knight 64 lancer 49
lightning_mage 56 longear 58 magic_knight 57 mistguide 56 monk 54 necromancer 48 nightmare 56 ninja 66 nullifier 52 ogre 67 oni 51 panda 24
plague_doctor 57 planemage 55 poison_dart_hunter 39 pole_warrior 40 priest 39 prisoner 54 pyromancer 60 pythoness 56 sand_mage 63
shadowmancer 57 shield_bearer 43 siege_breaker 67 soldier 39 spellbreaker 45 spirit_caller 57 squirrel 44 strongman 55 swordman 64
swordsman 64 tale 66 taoist 72 vampire 62 voidling 54 voodoo_shaman 52 werewolf 75 whip_master 56 white_mage 53 wind_mage 41 witness 52
clockmaker 58 enchanter 55 goblin 42 gorgon 42 mimic 52 octopus_general 58 scarecrow 56 skeleton 62 witch 52";

/// Proporção das artes medidas: 1140x696.
const USUAL: f32 = 1140.0 / 696.0;

/// Rostos achados nas artes que não estão na tabela: caminho no jogo -> onde está.
static FOUND: Mutex<Option<HashMap<String, Focus>>> = Mutex::new(None);

/// Onde fica o rosto: medido por nós, achado pelo `focus` ou, enquanto ele não termina, no meio.
pub fn face(source: &str) -> Focus {
    let found = || FOUND.lock().unwrap_or_else(|e| e.into_inner()).as_ref()?.get(source).copied();
    let x = measured(source);
    x.map(|x| Focus { x, y: None, aspect: USUAL }).or_else(found).unwrap_or(Focus { x: 0.5, y: None, aspect: USUAL })
}

fn measured(source: &str) -> Option<f32> {
    let champ = MEASURED.iter().any(|p| source.starts_with(p)).then(|| source.rsplit('/').next())??;
    let mut words = FACES.split_whitespace();
    words.find(|w| w.eq_ignore_ascii_case(champ))?;
    Some(words.next()?.parse::<f32>().ok()? / 100.0)
}

/// Procura os rostos em segundo plano: são uns 20 ms por arte, e o draft demora bem mais que isso para abrir.
fn search(files: Vec<(String, PathBuf)>) {
    std::thread::spawn(move || {
        let (t0, total) = (Instant::now(), files.len());
        let mut found = 0;
        for (source, path) in files {
            let Some(focus) = std::fs::read(&path).ok().and_then(|png| focus::find(&png)) else { continue };
            found += 1;
            FOUND.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(source, focus);
        }
        log_line(&format!("rostos: {found} de {total} artes em {} ms", t0.elapsed().as_millis()));
    });
}

/// Nome do campeão em minúsculas -> caminho da imagem no jogo.
pub type Art = HashMap<String, String>;

/// Lê do disco quais artes existem. O jogo só conhece as imagens dos mods ligados.
pub fn find() -> Art {
    let Some(game) = std::env::current_exe().ok().and_then(|p| p.parent().map(PathBuf::from)) else {
        return Art::new();
    };
    let files = find_in(&game);
    let unknown: Vec<_> = files.values().filter(|(source, _)| measured(source).is_none()).cloned().collect();
    if !unknown.is_empty() {
        search(unknown);
    }
    files.into_iter().map(|(champ, (source, _))| (champ, source)).collect()
}

/// Campeão -> caminho no jogo e no disco.
fn find_in(game: &Path) -> HashMap<String, (String, PathBuf)> {
    let enabled = enabled_mods(&std::fs::read_to_string(game.join("config/game/mods.json")).unwrap_or_default());
    // <steamapps>/common/<jogo> -> <steamapps>/workshop/content/<id do jogo>
    let workshop = game.join("../../workshop/content/3009300");
    let mut by_mod = HashMap::new();
    for dir in [workshop, game.join("mods")].iter().flat_map(|d| subdirs(d)) {
        if let Some(id) = std::fs::read_to_string(dir.join("mod.mod_info")).ok().and_then(|t| mod_id(&t)) {
            by_mod.insert(id, dir);
        }
    }
    let mut art = HashMap::new();
    // Na ordem da lista do jogo: com dois mods de arte, vale o último.
    for id in enabled {
        let Some(dir) = by_mod.get(&id) else { continue };
        for file in std::fs::read_dir(dir.join(FOLDER)).into_iter().flatten().flatten() {
            let path = file.path();
            if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")) {
                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    art.insert(stem.to_lowercase(), (format!("asset/{id}/{FOLDER}/{stem}"), path.clone()));
                }
            }
        }
    }
    art
}

fn subdirs(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect()
}

/// Textos da lista `enabled_mods`. Os ids não têm aspas nem colchetes.
fn enabled_mods(json: &str) -> Vec<String> {
    let list = json.split_once("\"enabled_mods\"").and_then(|(_, r)| r.split_once('[')).and_then(|(_, r)| r.split_once(']'));
    list.map_or(Vec::new(), |(l, _)| l.split('"').skip(1).step_by(2).map(String::from).collect())
}

fn mod_id(info: &str) -> Option<String> {
    // O mesmo campo aparece em `dependencies`: ali o id é sempre de outro mod.
    let own = match info.split_once("\"dependencies\"") {
        Some((before, after)) => format!("{before}{}", after.split_once(']').map_or("", |(_, r)| r)),
        None => info.to_string(),
    };
    let value = own.split_once("\"mod_id\"")?.1.split_once(':')?.1;
    value.split('"').nth(1).map(String::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Na instalação de verdade: `cargo test -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn lists_installed_art() {
        let art = find_in(Path::new(r"C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2"));
        println!("{} artes, archer = {:?}", art.len(), art.get("archer"));
        assert!(!art.is_empty());
    }

    #[test]
    fn knows_faces_only_of_the_measured_pack() {
        assert_eq!(face("asset/Pixel_Base_Game_Illustration/BanPickIllust/Panda").x, 0.24);
        assert_eq!(face("asset/Pixel_Base_Game_Illustration/BanPickIllust/novo").x, 0.5);
        assert_eq!(face("asset/pixel_illustrations_complete/BanPickIllust/goblin").x, 0.42);
        assert_eq!(face("asset/Outro/BanPickIllust/panda").x, 0.5);
        assert!(FACES.split_whitespace().skip(1).step_by(2).all(|n| n.parse::<u8>().is_ok_and(|n| n < 100)));
    }

    #[test]
    fn reads_only_enabled_mods() {
        let json = r#"{"enabled_mods":["a","b c"],"known_workshop_mods":["d"]}"#;
        assert_eq!(enabled_mods(json), ["a", "b c"]);
        assert!(enabled_mods(r#"{"enabled_mods":[]}"#).is_empty());
        assert!(enabled_mods("").is_empty());
    }

    #[test]
    fn mod_id_is_not_a_dependency() {
        let info = r#"{"dependencies": [{"mod_id": "base", "version": "1"}], "mod_id": "Art_Pack"}"#;
        assert_eq!(mod_id(info).as_deref(), Some("Art_Pack"));
        assert_eq!(mod_id(r#"{"mod_id": "x", "dependencies": []}"#).as_deref(), Some("x"));
    }
}
