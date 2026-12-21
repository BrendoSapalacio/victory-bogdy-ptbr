// SPDX-License-Identifier: GPL-3.0-or-later
// V3.0 dependencies panel (topic T6). A separate file so that the pages' own script stays untouched:
// app.js calls renderDeps() after "Analyse my PC". It reads `deps_report` (nothing is installed by reading),
// shows one line per dependency, an install button only where the launcher can fix it by itself, and a
// button to the official page where it cannot (AMD's driver, Windows' Media Feature Pack).
// Runs after app.js: it uses its globals (invoke, el, t, fill, lang, STRINGS, toast, ask, errText, $).

Object.assign(STRINGS.es, {
  'dep.title': 'Dependencias de este PC',
  'dep.intro': 'Lo que el juego y el launcher necesitan. Lo que el launcher puede instalar solo lleva el botón «Instalar» (descarga de Microsoft o de la web del proyecto, con firma o SHA-256 comprobados). Lo demás solo se indica.',
  'dep.install': 'Instalar', 'dep.installing': 'Instalando…', 'dep.installed': 'Instalado', 'dep.official': 'Abrir la página oficial', 'dep.failed': 'No se pudo instalar: ',
  'dep.vc': 'Visual C++ x64', 'dep.vc.ok': 'Instalado y al día.', 'dep.vc.warn': 'Es anterior a {detail}: el launcher puede actualizarlo (pide permiso a Windows).', 'dep.vc.missing': 'Falta. El launcher lo descarga de Microsoft y lo instala en silencio (pide permiso a Windows).',
  'dep.webview2': 'WebView2', 'dep.webview2.ok': 'Instalado (lo usa la ventana del launcher).', 'dep.webview2.missing': 'Falta. El launcher lo descarga de Microsoft y lo instala.',
  'dep.pwsh': 'PowerShell 7', 'dep.pwsh.ok': 'Encontrado ({detail}). Los scripts del juego lo usan.', 'dep.pwsh.missing': 'Falta. El launcher baja una copia portátil verificada por SHA-256 (no toca tu PATH).',
  'dep.driver': 'Driver de AMD', 'dep.driver.ok': 'Al día para tu tarjeta.', 'dep.driver.info': 'Funciona. Recomendado: Adrenalin 26.12.1 o posterior (driver {detail} o más).', 'dep.driver.warn': 'Demasiado antiguo para tu tarjeta (afecta al ritmo de la generación de fotogramas). Recomendado: {detail} o más, de la página oficial de AMD (AMD no permite instalarlo desde otro programa).', 'dep.driver.unknown': 'No se pudo leer la versión del driver.',
  'dep.mf': 'Media Foundation y XAudio2', 'dep.mf.ok': 'Presentes en Windows.', 'dep.mf.warn': 'Faltan {detail} (Windows N/KN sin el Media Feature Pack): el vídeo y el audio locales del juego pueden fallar. Se añade desde Windows (Características opcionales).',
  'dep.bundled': 'Librerías del juego (D3D12, FSR, XeSS, SDL3)', 'dep.bundled.ok': 'Verificadas por SHA-256.', 'dep.bundled.missing': 'No coinciden o faltan: {detail}. El launcher las repone verificadas.',
  'dep.lossless': 'Lossless Scaling', 'dep.lossless.ok': 'No instalado.', 'dep.lossless.info': 'Instalado. Si lo usas a la vez que la generación de fotogramas del juego, se duplica: elige una sola. (Solo se avisa; el launcher nunca lo instala ni lo cambia.)', 'dep.lossless.warn': 'Está en marcha. Con la generación de fotogramas del juego a la vez se duplica la latencia: cierra una de las dos.',
  'dep.afmf': 'AFMF (generación de fotogramas del driver)', 'dep.afmf.ok': 'Apagado.', 'dep.afmf.info': 'Estado no legible desde aquí (sin confirmar). Si lo tienes activo en Adrenalin a la vez que la generación de fotogramas del juego, apaga una de las dos.', 'dep.afmf.warn': 'Activo en el driver. Con la generación de fotogramas del juego a la vez se duplica: apaga una de las dos en Adrenalin.',
  'dep.restart': 'Reinicio pendiente', 'dep.restart.warn': 'Un instalador de Microsoft pide reiniciar Windows para terminar. Reinicia antes de jugar.',
  'dep.tool': 'Herramienta', 'dep.tool.ok': 'Instalada.', 'dep.tool.missing': 'Falta {detail}: instálala con el gestor de paquetes de tu distribución.',
  'dep.proton': 'Proton', 'dep.proton.ok': 'Encontrado.', 'dep.proton.missing': 'No se encuentra ({detail}). Descomprime GE-Proton en ~/.local/share/Steam/compatibilitytools.d o instala Proton Experimental desde Steam.', 'dep.proton.unknown': 'No se pudo comprobar.',
  'dep.vkd3d': 'vkd3d-proton (Direct3D 12 sobre Vulkan)', 'dep.vkd3d.ok': 'Incluido en el Proton elegido.', 'dep.vkd3d.unknown': 'No se encontró en la carpeta de ese Proton (la disposición varía entre builds; sin confirmar). Si el juego no arranca, usa un GE-Proton reciente.',
  'dep.avx2': 'Procesador con AVX2', 'dep.avx2.ok': 'Sí.', 'dep.avx2.missing': 'No: el motor necesita AVX2.', 'dep.avx2.unknown': 'No se pudo leer.',
  'dep.compiler': 'Compilador de shaders de Microsoft', 'dep.compiler.ok': 'Presente.', 'dep.compiler.missing': 'Falta. El launcher lo descarga con linux/setup.sh --install-compiler (necesita curl, cabextract y sha256sum; comprobado por SHA-256).',
  'dep.offline': 'Sin conexión: lo que falta y se descarga necesita internet una vez.',
});
Object.assign(STRINGS.en, {
  'dep.title': 'Dependencies of this PC',
  'dep.intro': 'What the game and the launcher need. What the launcher can install by itself has an "Install" button (a download from Microsoft or the project web, signature or SHA-256 checked). The rest is only said.',
  'dep.install': 'Install', 'dep.installing': 'Installing…', 'dep.installed': 'Installed', 'dep.official': 'Open the official page', 'dep.failed': 'Could not install: ',
  'dep.vc': 'Visual C++ x64', 'dep.vc.ok': 'Installed and up to date.', 'dep.vc.warn': 'Older than {detail}: the launcher can update it (Windows asks for permission).', 'dep.vc.missing': 'Missing. The launcher downloads it from Microsoft and installs it silently (Windows asks for permission).',
  'dep.webview2': 'WebView2', 'dep.webview2.ok': 'Installed (the launcher window uses it).', 'dep.webview2.missing': 'Missing. The launcher downloads it from Microsoft and installs it.',
  'dep.pwsh': 'PowerShell 7', 'dep.pwsh.ok': 'Found ({detail}). The game scripts use it.', 'dep.pwsh.missing': 'Missing. The launcher fetches a portable copy checked by SHA-256 (it does not touch your PATH).',
  'dep.driver': 'AMD driver', 'dep.driver.ok': 'Up to date for your card.', 'dep.driver.info': 'It works. Recommended: Adrenalin 26.12.1 or later (driver {detail} or newer).', 'dep.driver.warn': 'Too old for your card (it affects frame generation pacing). Recommended: {detail} or newer, from AMD\'s official page (AMD does not allow installing it from another program).', 'dep.driver.unknown': 'The driver version could not be read.',
  'dep.mf': 'Media Foundation and XAudio2', 'dep.mf.ok': 'Present in Windows.', 'dep.mf.warn': '{detail} missing (Windows N/KN without the Media Feature Pack): the game\'s local video and audio may fail. Add it from Windows (Optional features).',
  'dep.bundled': 'Game libraries (D3D12, FSR, XeSS, SDL3)', 'dep.bundled.ok': 'Verified by SHA-256.', 'dep.bundled.missing': 'Do not match or are missing: {detail}. The launcher restores them, verified.',
  'dep.lossless': 'Lossless Scaling', 'dep.lossless.ok': 'Not installed.', 'dep.lossless.info': 'Installed. Used together with the game\'s frame generation, it doubles up: use only one. (Only said; the launcher never installs or changes it.)', 'dep.lossless.warn': 'It is running. Together with the game\'s frame generation it doubles the latency: close one of them.',
  'dep.afmf': 'AFMF (the driver\'s frame generation)', 'dep.afmf.ok': 'Off.', 'dep.afmf.info': 'State not readable from here (unconfirmed). If it is on in Adrenalin together with the game\'s frame generation, turn one of them off.', 'dep.afmf.warn': 'On in the driver. Together with the game\'s frame generation it doubles up: turn one of them off in Adrenalin.',
  'dep.restart': 'Restart pending', 'dep.restart.warn': 'A Microsoft installer asks for a Windows restart to finish. Restart before playing.',
  'dep.tool': 'Tool', 'dep.tool.ok': 'Installed.', 'dep.tool.missing': '{detail} is missing: install it with your distribution\'s package manager.',
  'dep.proton': 'Proton', 'dep.proton.ok': 'Found.', 'dep.proton.missing': 'Not found ({detail}). Unpack GE-Proton into ~/.local/share/Steam/compatibilitytools.d or install Proton Experimental from Steam.', 'dep.proton.unknown': 'Could not be checked.',
  'dep.vkd3d': 'vkd3d-proton (Direct3D 12 on Vulkan)', 'dep.vkd3d.ok': 'Included in the chosen Proton.', 'dep.vkd3d.unknown': "Not found in that Proton's folder (the layout differs between builds; unconfirmed). If the game does not start, use a recent GE-Proton.",
  'dep.avx2': 'Processor with AVX2', 'dep.avx2.ok': 'Yes.', 'dep.avx2.missing': 'No: the engine needs AVX2.', 'dep.avx2.unknown': 'Could not be read.',
  'dep.compiler': 'Microsoft shader compiler', 'dep.compiler.ok': 'Present.', 'dep.compiler.missing': 'Missing. The launcher fetches it with linux/setup.sh --install-compiler (needs curl, cabextract and sha256sum; checked by SHA-256).',
  'dep.offline': 'Offline: what is missing and downloadable needs the internet once.',
});


Object.assign(STRINGS.pt, {
  'dep.title': 'Dependências deste PC',
  'dep.intro': 'Requisitos do jogo e do launcher. Os itens que o launcher consegue instalar automaticamente têm o botão “Instalar” (download da Microsoft ou do site do projeto, com assinatura ou SHA-256 verificados). Os demais são apenas informativos.',
  'dep.install': 'Instalar', 'dep.installing': 'Instalando…', 'dep.installed': 'Instalado', 'dep.official': 'Abrir página oficial', 'dep.failed': 'Não foi possível instalar: ',
  'dep.vc': 'Visual C++ x64', 'dep.vc.ok': 'Instalado e atualizado.', 'dep.vc.warn': 'A versão é anterior a {detail}: o launcher pode atualizá-la (o Windows solicitará permissão).', 'dep.vc.missing': 'Não encontrado. O launcher baixa o instalador da Microsoft e o instala silenciosamente (o Windows solicitará permissão).',
  'dep.webview2': 'WebView2', 'dep.webview2.ok': 'Instalado (utilizado pela janela do launcher).', 'dep.webview2.missing': 'Não encontrado. O launcher baixa o instalador da Microsoft e faz a instalação.',
  'dep.pwsh': 'PowerShell 7', 'dep.pwsh.ok': 'Encontrado ({detail}). Utilizado pelos scripts do jogo.', 'dep.pwsh.missing': 'Não encontrado. O launcher baixa uma cópia portátil verificada por SHA-256 (sem alterar o PATH).',
  'dep.driver': 'Driver AMD', 'dep.driver.ok': 'Atualizado para sua placa.', 'dep.driver.info': 'Está funcionando. Recomendado: Adrenalin 26.12.1 ou mais recente (driver {detail} ou superior).', 'dep.driver.warn': 'Muito antigo para sua placa (pode afetar a regularidade da geração de quadros). Recomendado: {detail} ou superior, disponível na página oficial da AMD. A AMD não permite instalar o driver por outro programa.', 'dep.driver.unknown': 'Não foi possível identificar a versão do driver.',
  'dep.mf': 'Media Foundation e XAudio2', 'dep.mf.ok': 'Disponíveis no Windows.', 'dep.mf.warn': 'Faltam {detail} (Windows N/KN sem o Media Feature Pack). O vídeo e o áudio locais do jogo podem apresentar falhas. Adicione o recurso pelo Windows (Recursos opcionais).',
  'dep.bundled': 'Bibliotecas do jogo (D3D12, FSR, XeSS, SDL3)', 'dep.bundled.ok': 'Verificadas por SHA-256.', 'dep.bundled.missing': 'Não correspondem ao esperado ou estão ausentes: {detail}. O launcher irá restaurá-las com verificação.',
  'dep.lossless': 'Lossless Scaling', 'dep.lossless.ok': 'Não instalado.', 'dep.lossless.info': 'Instalado. Se utilizado junto com a geração de quadros do jogo, haverá sobreposição. Escolha apenas um. (Apenas informativo: o launcher nunca instala nem modifica esse programa.)', 'dep.lossless.warn': 'Está em execução. Junto com a geração de quadros do jogo, aumenta a latência. Feche um dos dois.',
  'dep.afmf': 'AFMF (geração de quadros do driver)', 'dep.afmf.ok': 'Desativado.', 'dep.afmf.info': 'Não foi possível verificar o estado. Se estiver ativado no Adrenalin junto com a geração de quadros do jogo, desative um dos dois.', 'dep.afmf.warn': 'Ativado no driver. Junto com a geração de quadros do jogo, causa sobreposição. Desative um dos dois no Adrenalin.',
  'dep.restart': 'Reinicialização pendente', 'dep.restart.warn': 'Um instalador da Microsoft solicitou a reinicialização do Windows para concluir a instalação. Reinicie antes de jogar.',
  'dep.tool': 'Ferramenta', 'dep.tool.ok': 'Instalada.', 'dep.tool.missing': '{detail} não foi encontrada. Instale-a pelo gerenciador de pacotes da sua distribuição.',
  'dep.proton': 'Proton', 'dep.proton.ok': 'Encontrado.', 'dep.proton.missing': 'Não encontrado ({detail}). Extraia o GE-Proton em ~/.local/share/Steam/compatibilitytools.d ou instale o Proton Experimental pela Steam.', 'dep.proton.unknown': 'Não foi possível verificar.',
  'dep.vkd3d': 'vkd3d-proton (Direct3D 12 sobre Vulkan)', 'dep.vkd3d.ok': 'Incluído na versão do Proton selecionada.', 'dep.vkd3d.unknown': 'Não encontrado na pasta dessa versão do Proton (a estrutura varia entre versões; não foi possível confirmar). Se o jogo não iniciar, use uma versão recente do GE-Proton.',
  'dep.avx2': 'Processador com AVX2', 'dep.avx2.ok': 'Sim.', 'dep.avx2.missing': 'Não: o mecanismo do jogo exige AVX2.', 'dep.avx2.unknown': 'Não foi possível verificar.',
  'dep.compiler': 'Compilador de shaders da Microsoft', 'dep.compiler.ok': 'Disponível.', 'dep.compiler.missing': 'Não encontrado. O launcher pode baixá-lo com linux/setup.sh --install-compiler (requer curl, cabextract e sha256sum; arquivo verificado por SHA-256).',
  'dep.offline': 'Sem conexão: os componentes ausentes que precisam ser baixados exigem acesso à internet pelo menos uma vez.',
});


Object.assign(STRINGS.pt, {
  'dep.title': 'Dependências deste PC',
  'dep.intro': 'Requisitos do jogo e do launcher. Os itens que o launcher consegue instalar automaticamente têm o botão “Instalar” (download da Microsoft ou do site do projeto, com assinatura ou SHA-256 verificados). Os demais são apenas informativos.',
  'dep.install': 'Instalar', 'dep.installing': 'Instalando…', 'dep.installed': 'Instalado', 'dep.official': 'Abrir página oficial', 'dep.failed': 'Não foi possível instalar: ',
  'dep.vc': 'Visual C++ x64', 'dep.vc.ok': 'Instalado e atualizado.', 'dep.vc.warn': 'A versão é anterior a {detail}: o launcher pode atualizá-la (o Windows solicitará permissão).', 'dep.vc.missing': 'Não encontrado. O launcher baixa o instalador da Microsoft e o instala (o Windows solicitará permissão).',
  'dep.webview2': 'WebView2', 'dep.webview2.ok': 'Instalado (utilizado pela janela do launcher).', 'dep.webview2.missing': 'Não encontrado. O launcher baixa o instalador da Microsoft e faz a instalação.',
  'dep.pwsh': 'PowerShell 7', 'dep.pwsh.ok': 'Encontrado ({detail}). Utilizado pelos scripts do jogo.', 'dep.pwsh.missing': 'Não encontrado. O launcher baixa uma cópia portátil verificada por SHA-256 (sem alterar o PATH).',
  'dep.driver': 'Driver AMD', 'dep.driver.ok': 'Atualizado para sua placa.', 'dep.driver.info': 'Está funcionando. Recomendado: Adrenalin 26.12.1 ou mais recente (driver {detail} ou superior).', 'dep.driver.warn': 'Muito antigo para sua placa (pode afetar a regularidade da geração de quadros). Recomendado: {detail} ou superior, disponível na página oficial da AMD. A AMD não permite instalar o driver por outro programa.', 'dep.driver.unknown': 'Não foi possível identificar a versão do driver.',
  'dep.mf': 'Media Foundation e XAudio2', 'dep.mf.ok': 'Disponíveis no Windows.', 'dep.mf.warn': 'Faltam {detail} (Windows N/KN sem o Media Feature Pack). O vídeo e o áudio locais do jogo podem apresentar falhas. Adicione o recurso pelo Windows (Recursos opcionais).',
  'dep.bundled': 'Bibliotecas do jogo (D3D12, FSR, XeSS, SDL3)', 'dep.bundled.ok': 'Verificadas por SHA-256.', 'dep.bundled.missing': 'Não correspondem ao esperado ou estão ausentes: {detail}. O launcher irá restaurá-las com verificação.',
  'dep.lossless': 'Lossless Scaling', 'dep.lossless.ok': 'Não instalado.', 'dep.lossless.info': 'Instalado. Se utilizado junto com a geração de quadros do jogo, haverá sobreposição. Escolha apenas um. (Apenas informativo: o launcher nunca instala nem modifica esse programa.)', 'dep.lossless.warn': 'Está em execução. Junto com a geração de quadros do jogo, aumenta a latência. Feche um dos dois.',
  'dep.afmf': 'AFMF (geração de quadros do driver)', 'dep.afmf.ok': 'Desativado.', 'dep.afmf.info': 'Não foi possível verificar o estado. Se estiver ativado no Adrenalin junto com a geração de quadros do jogo, desative um dos dois.', 'dep.afmf.warn': 'Ativado no driver. Junto com a geração de quadros do jogo, causa sobreposição. Desative um dos dois no Adrenalin.',
  'dep.restart': 'Reinicialização pendente', 'dep.restart.warn': 'Um instalador da Microsoft solicitou a reinicialização do Windows para concluir a instalação. Reinicie antes de jogar.',
  'dep.tool': 'Ferramenta', 'dep.tool.ok': 'Instalada.', 'dep.tool.missing': '{detail} não foi encontrada. Instale-a pelo gerenciador de pacotes da sua distribuição.',
  'dep.proton': 'Proton', 'dep.proton.ok': 'Encontrado.', 'dep.proton.missing': 'Não encontrado ({detail}). Extraia o GE-Proton em ~/.local/share/Steam/compatibilitytools.d ou instale o Proton Experimental pela Steam.', 'dep.proton.unknown': 'Não foi possível verificar.',
  'dep.vkd3d': 'vkd3d-proton (Direct3D 12 sobre Vulkan)', 'dep.vkd3d.ok': 'Incluído na versão do Proton selecionada.', 'dep.vkd3d.unknown': 'Não encontrado na pasta dessa versão do Proton (a estrutura varia entre versões; não foi possível confirmar). Se o jogo não iniciar, use uma versão recente do GE-Proton.',
  'dep.avx2': 'Processador com AVX2', 'dep.avx2.ok': 'Sim.', 'dep.avx2.missing': 'Não: o mecanismo do jogo exige AVX2.', 'dep.avx2.unknown': 'Não foi possível verificar.',
  'dep.compiler': 'Compilador de shaders da Microsoft', 'dep.compiler.ok': 'Disponível.', 'dep.compiler.missing': 'Não encontrado. O launcher pode baixá-lo com linux/setup.sh --install-compiler (requer curl, cabextract e sha256sum; arquivo verificado por SHA-256).',
  'dep.offline': 'Sem conexão: os componentes ausentes que precisam ser baixados exigem acesso à internet pelo menos uma vez.'
});

const DEP_ICON = { ok: '✓', info: 'ℹ', warn: '⚠', missing: '✖', unknown: '?' };
let depsBusy = false;

// The text for a line, or '' when the language has none for that state.
function depText(d) {
  const key = `dep.${d.code}.${d.state}`;
  const text = STRINGS[lang][key] ?? STRINGS.es[key];
  return text ? fill(text, { detail: d.detail ?? '', version: d.version ?? '' }) : '';
}

async function renderDeps() {
  const anchor = $('#pc-checks'); if (!anchor || depsBusy) return;
  depsBusy = true;
  try {
    let box = $('#pc-deps');
    if (!box) { box = el('div', 'rec'); box.id = 'pc-deps'; anchor.after(box); }
    let report;
    try { report = await invoke('deps_report', { tag: ($('#play-version') && $('#play-version').value) || '' }); }
    catch { box.replaceChildren(); return; }
    box.replaceChildren(el('b', '', t('dep.title')), el('p', 'muted small', t('dep.intro')));
    let offlineHint = false;
    for (const d of report.deps) {
      const row = el('div', `item ${d.state === 'ok' || d.state === 'info' ? (d.state === 'ok' ? 'ok' : '') : 'warn'}`);
      const name = STRINGS[lang][`dep.${d.code}`] ?? STRINGS.es[`dep.${d.code}`] ?? d.code;
      row.append(el('b', '', `${DEP_ICON[d.state] ?? '?'} ${name}${d.version ? ` · ${d.version}` : ''}`));
      const text = depText(d); if (text) row.append(el('p', '', text));
      const actions = el('div', ''); actions.style.display = 'flex'; actions.style.gap = '8px'; actions.style.marginTop = '6px';
      if (d.auto && d.state !== 'ok') {
        offlineHint = true;
        const go = el('button', 'ghost', t('dep.install'));
        go.onclick = async () => {
          go.disabled = true; go.textContent = t('dep.installing');
          try { await invoke('deps_install', { code: d.code, tag: ($('#play-version') && $('#play-version').value) || '' }); toast(t('dep.installed'), 'ok'); }
          catch (e) { toast(t('dep.failed') + errText(e), 'err', 9000); }
          depsBusy = false; renderDeps();
        };
        actions.append(go);
      }
      if (d.link && d.state !== 'ok') {
        const open = el('button', 'ghost', t('dep.official'));
        open.onclick = () => invoke('open_link', { which: d.link }).catch((e) => toast(errText(e), 'err'));
        actions.append(open);
      }
      if (actions.childElementCount) row.append(actions);
      box.append(row);
    }
    if (offlineHint) box.append(el('p', 'muted small', t('dep.offline')));
  } finally { depsBusy = false; }
}
