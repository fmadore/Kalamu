#![allow(clippy::unwrap_used)]

use super::*;

#[test]
fn a_saved_web_article_keeps_its_text_and_table_and_drops_menus() {
    let page = br#"<!doctype html>
<html lang="fr">
<head>
  <meta charset="utf-8">
  <title>Les mosqu&eacute;es de Bobo-Dioulasso | Revue d'Histoire</title>
  <style>.nav { color: red; }</style>
  <script>console.log("menu tracking");</script>
</head>
<body>
  <header class="site-header">
    <nav><a href="/">Accueil</a> <a href="/archives">Archives</a> <a href="/contact">Contact</a></nav>
  </header>
  <div class="cookie-banner"><p>Nous utilisons des cookies pour mesurer l'audience.</p></div>
  <aside class="sidebar"><h2>Articles r&eacute;cents</h2><ul><li><a href="/1">Autre texte</a></li></ul></aside>
  <main>
    <article>
      <h1>Les mosqu&eacute;es de Bobo-Dioulasso</h1>
      <p>Construite en 1880, la grande mosqu&eacute;e de Dioulassoba rassemble les fid&egrave;les &laquo;&nbsp;de toute la r&eacute;gion&nbsp;&raquo;.</p>
      <blockquote><p>On ne vend pas la terre, on la garde pour ceux qui viennent.</p></blockquote>
      <figure><img src="mosquee.jpg" alt="Mosqu&eacute;e"><figcaption>Photographie de 1957.</figcaption></figure>
      <img src="pixel.gif" width="1" height="1" alt="">
      <table>
        <tr><th>Ann&eacute;e</th><th>Quartier</th></tr>
        <tr><td>1880</td><td>Dioulassoba</td></tr>
      </table>
    </article>
    <section class="related"><p>&Agrave; lire aussi</p></section>
  </main>
  <footer><p>&copy; 2026 Revue d'Histoire &mdash; Mentions l&eacute;gales</p></footer>
</body>
</html>"#;

    let read = read_web_page(page).unwrap();
    let text = read.text();
    assert!(text.contains("Les mosquées de Bobo-Dioulasso"));
    assert!(text.contains("Construite en 1880"));
    assert!(text.contains("«\u{00A0}de toute la région\u{00A0}»"));
    assert!(text.contains("On ne vend pas la terre"));
    assert!(text.contains("Photographie de 1957."));
    assert!(text.contains("Année\tQuartier\n1880\tDioulassoba"));
    assert!(!text.contains("Accueil"));
    assert!(!text.contains("cookies"));
    assert!(!text.contains("Articles récents"));
    assert!(!text.contains("Mentions légales"));
    assert!(!text.contains("menu tracking"));
    // 1 real picture counted; 1x1 tracking pixel ignored.
    assert_eq!(read.unread.pictures, 1);
    assert_eq!(read.unread.comments, 0);
}

#[test]
fn a_legacy_windows_1252_html_page_decodes_accents_and_prepends_title() {
    let page = b"<html><head><meta http-equiv=\"Content-Type\" content=\"text/html; charset=windows-1252\"><title>Bulletin de S\xe9gou | Archives</title></head><body><div class=\"nav-top\"><a href=\"/\">Home</a></div><div class=\"content\"><p>Le p\xe8lerinage de 1957 a r\xe9uni des notables de S\xe9gou, Kankan et Bobo-Dioulasso, selon les archives conserv\xe9es \xe0 Bamako.</p><p>L\x92\x9cuvre demeure cit\xe9e.</p></div></body></html>";
    let read = read_web_page(page).unwrap();
    let text = read.text();
    assert!(text.starts_with("Bulletin de Ségou\n"));
    assert!(text.contains("Le pèlerinage de 1957"));
    assert!(text.contains("L’œuvre demeure citée."));
    assert!(!text.contains("Home"));
}

#[test]
fn binary_or_empty_files_are_refused_as_html() {
    assert!(read_web_page(b"").is_err());
    assert!(read_web_page(b"%PDF-1.7\n...").is_err());
    assert!(read_web_page(b"<html><body><nav><a href='/'>Menu</a></nav></body></html>").is_err());
}

#[test]
fn numeric_and_c1_html_entities_decode_cleanly() {
    let page = br#"<html><body><article><p>L&#146;imam &mdash; caf&#233; &#x201C;Kankan&#x201D; &amp; fils</p></article></body></html>"#;
    let read = read_web_page(page).unwrap();
    assert_eq!(read.text(), "L’imam — café “Kankan” & fils");
}
