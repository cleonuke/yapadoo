import json,os
OUT=os.path.join(os.path.dirname(os.path.abspath(__file__)),'screens','')
M='#cdb8ff'
L=dict(page='#ffffff',panel='#f4f4f3',ink='#171717',soft='#646464',line='#e3e3e1',edge='#8b8b89',tint='#e6e6e4',desk='#b9c0c4',bar='#f4f4f3',winline='#a4abaf',key='#ffffff',keyb='#c9ccce',recv='#ececea',pill='#000000',pillB='#3a3a3a',accent='#2b1259',accentT='#ffffff',focus='#8a63e6',group='#fafafa',seg='#ffffff',dim='#d2d2d0',red='#b3261e')
D=dict(page='#000000',panel='#0f0f0f',ink='#f3f3f3',soft='#a3a3a3',line='#232323',edge='#707070',tint='#262626',desk='#000000',bar='#0f0f0f',winline='#303030',key='#1b1b1b',keyb='#383838',recv='#1b1b1b',pill='#000000',pillB='#5c5c5c',accent='#cdb8ff',accentT='#2b1259',focus='#a88bf5',group='#0f0f0f',seg='#4a4a4a',dim='#3d3d3d',red='#ff8a80')
HEAD="""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>%s</title>
<script src="./support.js"></script>
</head>
<body>
<x-dc>
<helmet>
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Hind+Siliguri:wght@400;500;600&display=swap">
<style>
body{margin:0;font-family:-apple-system,BlinkMacSystemFont,'Segoe UI Variable Text','Segoe UI','Hind Siliguri',sans-serif}
a{color:$ink}a:hover{color:$soft}
button,input{font-family:inherit}button{cursor:pointer}
.mi{display:flex;gap:8px;width:100%%;box-sizing:border-box;text-align:left;font-size:14px;height:30px;align-items:center;padding:0 10px;border:0;border-radius:5px;background:transparent;color:$ink;text-decoration:none}.mi:hover{background:$accent;color:$accentT}.mi:hover span{color:$accentT!important}.wi{display:flex;gap:10px;width:100%%;box-sizing:border-box;text-align:left;font-size:14px;height:34px;align-items:center;padding:0 10px;border:0;border-radius:4px;background:transparent;color:$ink;text-decoration:none}.wi:hover{background:$tint;color:$ink}
button:disabled{opacity:.4;cursor:default}
button:focus-visible,input:focus-visible,a:focus-visible{outline:3px solid $focus;outline-offset:2px}
@keyframes yap{0%%,100%%{transform:scaleY(.55)}25%%{transform:scaleY(1)}50%%{transform:scaleY(.7)}75%%{transform:scaleY(1.05)}}
@keyframes wait{0%%,100%%{opacity:1}50%%{opacity:.4}}
@media (prefers-reduced-motion: reduce){*{animation:none!important}}
</style>
</helmet>
"""
def oo(w,st='open',c=M):
    """The smiling y. Its mouth moves while it listens; its eyes close while it types."""
    h=w*.62
    eye=lambda x,a:(f'<rect x="{x-42}" y="98" width="84" height="26" rx="13"></rect>' if st=='shut' else f'<circle cx="{x}" cy="110" r="42"></circle>')
    mv='transform-origin:256px 190px;animation:yap .95s ease-in-out infinite;' if st=='talk' else ''
    return f'<svg width="{h:g}" height="{h*1.16:g}" viewBox="84 60 344 400" fill="{c}" aria-hidden="true" style="flex:none;display:block;overflow:visible">{eye(136,0)}{eye(376,1)}<path d="M94 190H178A78 78 0 0 0 334 190H418V290A162 162 0 0 1 256 452V352A162 162 0 0 1 94 190Z" style="{mv}"></path></svg>'
def IF(k,b,ph='false'): return '<sc-if value="{{%s}}" hint-placeholder-val="{{ %s }}">%s</sc-if>'%(k,ph,b)
def btn(t,click='',x=''): return f'<button type="button" {click} style="font-size:14px;font-weight:500;height:32px;padding:0 14px;border-radius:7px;border:0;background:$accent;color:$accentT;flex:none;{x}">{t}</button>'
def quiet(t,click='',x=''): return f'<button type="button" {click} style="font-size:14px;height:30px;padding:0 11px;border-radius:7px;border:1px solid $edge;background:transparent;color:$ink;flex:none;{x}">{t}</button>'
def plain(t,click='',x=''): return f'<button type="button" {click} style="font-size:14px;height:32px;padding:0 4px;border:0;background:transparent;color:$soft;flex:none;{x}">{t}</button>'
def keycap(t,x='',click=''): return f'<button type="button" {click} style="font-size:13px;height:32px;padding:0 12px;border-radius:6px;border:1px solid $edge;border-bottom-width:3px;background:$key;color:$ink;flex:none;{x}">{t}</button>'
LIGHTS='<span aria-hidden="true" style="display:flex;gap:8px;flex:none">'+''.join(f'<span style="width:12px;height:12px;border-radius:6px;background:{c}"></span>' for c in('#ff5f57','#febc2e','#28c840'))+'</span>'
def bar(t): return f'<div style="height:40px;box-sizing:border-box;border-bottom:1px solid $line;display:flex;align-items:center;padding:0 14px;flex:none">{LIGHTS}<span style="flex-grow:1;text-align:center;font-size:14px;font-weight:500;padding-right:52px">{t}</span></div>'
TICK='<path d="M3 7.5l3 3 5.500-6.500" stroke="$accentT" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"></path>'
HOLD='onPointerDown="{{down}}" onPointerUp="{{up}}" onPointerLeave="{{up}}" onKeyDown="{{kd}}" onKeyUp="{{ku}}"'
def pill(inner,x=''): return f'<div role="status" style="display:inline-flex;align-items:center;gap:12px;height:38px;box-sizing:border-box;padding:0 16px;border-radius:19px;background:$pill;border:1px solid $pillB;color:#f3f3f3;font-size:14px;white-space:nowrap;{x}">{inner}</div>'
def msg(t,act=''): return pill(f'<span>{t}</span>'+(f'<button type="button" style="font-size:14px;font-weight:600;border:0;background:transparent;color:{M};padding:0;height:36px">{act}</button>' if act else ''))
boards={}
JSS={}
def save(n,t,w,h,x,y,body,js='class Component extends DCLogic { renderVals() { return {}; } }',inter=True):
    global LAST
    LAST=body;JSS[n]=js
    for dark,tok in((0,L),(1,D)):
        s=HEAD%(t+(', dark' if dark else ''))+body+'\n</x-dc>\n<script type="text/x-dc" data-dc-script data-props=\'{"$preview":{"width":%d,"height":%d}}\'>\n%s\n</script>\n</body>\n</html>\n'%(w,h,js.replace("look: 'Match my system'","look: 'Dark'") if dark else js)
        if dark: s=s.replace('Settings.dc.html"','SettingsDark.dc.html"').replace('Home.dc.html"','HomeDark.dc.html"')
        for k in sorted(tok,key=len,reverse=True): s=s.replace('$'+k,tok[k])
        f=n+('Dark' if dark else '')+'.dc.html';open(OUT+f,'w').write(s)
        boards[f]=dict(x=x,y=y+dark*2700,w=w,h=h,title=t+(' (dark)' if dark else ''),**({'is_interactive':True} if inter else {}))

# ================= interaction logic
HOLDJS='''
  down() {
    if (this.state.phase === 'on') return;
    clearTimeout(this.t); this.at = Date.now(); this.setState({ phase: 'on' });
  }
  flash(phase) { clearTimeout(this.t); this.setState({ phase }); this.t = setTimeout(() => this.setState({ phase: 'off' }), 2600); }
  up(done) {
    if (this.state.phase !== 'on') return;
    if (Date.now() - this.at < 400) { this.flash('short'); return; }
    this.setState({ phase: 'end' });
    this.t = setTimeout(() => { this.setState({ phase: 'off' }); done(); }, 420);
  }
  componentWillUnmount() { clearTimeout(this.t); clearInterval(this.p); }
  hold(done) {
    const key = (e) => e.key === ' ' || e.key === 'Enter';
    return { down: () => this.down(), up: () => this.up(done),
      kd: (e) => { if (e.key === 'Escape' && this.state.phase === 'on') { this.flash('stop'); return; } if (key(e)) { e.preventDefault(); if (!e.repeat) this.down(); } }, ku: (e) => { if (key(e)) this.up(done); } };
  }'''
LANGS="[['English','English',32,'en'],['Bangla','বাংলা',34,'bn'],['Arabic','العربية',30,'ar'],['Chinese','中文',36,'zh'],['French','Français',31,'fr'],['German','Deutsch',31,'fr'],['Hindi','हिन्दी',30,'hi'],['Indonesian','Bahasa Indonesia',30,'id'],['Japanese','日本語',37,'ja'],['Korean','한국어',36,'ko'],['Portuguese','Português',31,'es'],['Spanish','Español',31,'es'],['Tamil','தமிழ்',37,'ta'],['Turkish','Türkçe',30,'tr'],['Urdu','اردو',30,'hi'],['Vietnamese','Tiếng Việt',35,'vi']]"
CHECK=lambda k:f'<svg width="13" height="13" viewBox="0 0 14 14" fill="none" aria-hidden="true" style="flex:none;opacity:{{{{{k}}}}}"><path d="M2.500 7.500l3 3 6-7" stroke="currentColor" stroke-width="1.800" stroke-linecap="round" stroke-linejoin="round"></path></svg>'
LISTEN=lambda:pill(oo(42,'talk'),'height:44px;border-radius:22px;padding:0 20px')
FINISH=lambda:pill(f'<span style="display:block;animation:wait 1s ease-in-out infinite">{oo(42,"shut")}</span>','height:44px;border-radius:22px;padding:0 20px')

# ---- dictating
mi=lambda k,t:f'<button type="button" role="menuitemradio" aria-checked="{{{{{k}On}}}}" onClick="{{{{{k}}}}}" class="mi">{CHECK(k+"T")}<span>{t}</span></button>'
sep='<div style="height:1px;background:$line;margin:5px 10px"></div>'
kbd=lambda t:f'<span style="margin-left:auto;color:$soft">{t}</span>'
blank='<span style="width:13px;flex:none"></span>'
menu=mi('au','Detect Language')+mi('en','English Only')+mi('bn','বাংলা Only')+sep+f'<button type="button" class="mi" disabled="{{{{noLast}}}}" onClick="{{{{copy}}}}">{blank}<span>{{{{copyT}}}}</span></button>'+sep+f'<a href="Home.dc.html" class="mi">{blank}<span>Open Yapadoo</span></a><a href="Settings.dc.html" class="mi">{blank}<span>Settings…</span>{kbd("⌘ ,")}</a><button type="button" class="mi" onClick="{{{{toggle}}}}">{blank}<span>Quit Yapadoo</span>{kbd("⌘ Q")}</button>'
field=lambda a,b:f'<div style="display:flex;gap:10px;height:38px;align-items:center;margin:0 22px;border-bottom:1px solid $line;font-size:14px"><span style="color:$soft">{a}</span><span>{b}</span></div>'
save('Main','Dictating',1280,760,0,0,f"""<div style="width:1280px;height:760px;box-sizing:border-box;background:$desk;color:$ink;position:relative;overflow:hidden">
<div style="height:30px;background:$bar;display:flex;justify-content:flex-end;align-items:center;padding:0 16px;gap:14px;font-size:13px"><button type="button" aria-label="Yapadoo menu" aria-haspopup="menu" aria-expanded="{{{{menu}}}}" onClick="{{{{toggle}}}}" style="height:28px;min-width:32px;border:0;padding:0 8px;border-radius:5px;background:{{{{menuBg}}}}">{oo(26,'open','$ink')}</button><span>Thu 31 Dec  7:40 PM</span></div>
{IF('menu',f'<div role="menu" aria-label="Yapadoo" style="position:absolute;top:34px;right:96px;width:232px;box-sizing:border-box;background:$panel;border:1px solid $winline;border-radius:9px;padding:5px;z-index:3">{menu}</div>')}
<div style="position:absolute;left:290px;top:92px;width:700px;height:470px;box-sizing:border-box;background:$page;border:1px solid $winline;border-radius:11px;overflow:hidden">
{bar('New Message')}{field('To','Nadia Rahman')}{field('Subject','Moving our call')}
<div style="padding:20px 22px;font-size:16px;line-height:1.6"><p style="margin:0 0 10px">Hi Nadia,</p><p style="margin:0">{{{{typed}}}}<span aria-hidden="true" style="display:inline-block;width:1.5px;height:19px;background:$ink;vertical-align:-4px;margin-left:1px"></span></p></div></div>
<div style="position:absolute;left:0;right:0;bottom:92px;height:44px;display:flex;justify-content:center;align-items:center">
{IF('on',f'<div aria-label="Listening">{LISTEN()}</div>')}{IF('end',f'<div aria-label="Typing your words">{FINISH()}</div>')}{IF('short',msg('Keep holding while you talk'))}{IF('stop',msg('Canceled, nothing typed'))}{IF('lvl',pill(oo(34,'open')+'<span>You’re a Big Yapper now</span>'))}</div>
<div style="position:absolute;left:0;right:0;bottom:0;height:72px;background:$bar;border-top:1px solid $winline;display:flex;align-items:center;justify-content:center;gap:16px;font-size:14px">
<button type="button" {HOLD} aria-label="{{{{holdT}}}}" style="font-size:14px;width:116px;height:44px;border-radius:7px;border:1px solid $edge;border-bottom-width:{{{{keyB}}}};transform:translateY({{{{keyY}}}});background:$key;color:$ink;touch-action:none;user-select:none;text-align:right;padding:0 12px">⌥ option</button><span style="width:270px">{{{{holdT}}}}</span>{IF('has',plain('Undo','onClick="{{undo}}"'))}
</div></div>""",'''class Component extends DCLogic {
  state = { said: [], phase: 'off', n: 0, menu: false, lang: 'au', copied: false };'''+HOLDJS+'''
  renderVals() {
    const s = this.state;
    const say = { en: ['Can we move the call to Thursday at three?', 'I will send the notes tonight.'], bn: ['বিষয়টি নিয়ে কাল কথা বলি।', 'আমি আজ রাতে নোটগুলো পাঠাব।'] };
    const lines = s.lang === 'au' ? [say.en[0], say.bn[0], say.en[1], say.bn[1]] : say[s.lang];
    const pick = (lang) => () => this.setState({ lang, menu: false, n: 0 });
    const on = s.phase === 'on';
    return { ...this.hold(() => { const second = s.said.length === 1; this.setState((p) => ({ n: p.n + 1, copied: false, said: [...p.said, lines[p.n % lines.length]] })); if (second) this.flash('lvl'); }), lvl: s.phase === 'lvl',
      typed: s.said.join(' '), on, end: s.phase === 'end', short: s.phase === 'short', stop: s.phase === 'stop', holdT: on ? 'Let go to type it, or press esc to cancel' : 'Hold to talk',
      undo: () => this.setState({ said: s.said.slice(0, -1) }), has: !!s.said.length, keyY: on ? '2px' : '0', keyB: on ? '1px' : '3px',
      menu: s.menu, toggle: () => this.setState({ menu: !s.menu, copied: false }), menuBg: s.menu ? '$tint' : 'transparent',
      noLast: !s.said.length, copyT: s.copied ? 'Copied' : 'Copy Last Dictation', copy: () => this.setState({ copied: true }),
      au: pick('au'), en: pick('en'), bn: pick('bn'), auOn: s.lang === 'au', enOn: s.lang === 'en', bnOn: s.lang === 'bn', auT: s.lang === 'au' ? 1 : 0, enT: s.lang === 'en' ? 1 : 0, bnT: s.lang === 'bn' ? 1 : 0 };
  }
}''')

# ---- first run
H='font-size:22px;font-weight:600;line-height:1.25;margin:0'
P='font-size:14px;line-height:1.5;color:$soft;margin:4px 0 0'
foot=lambda n,a,b:f'<div style="height:60px;box-sizing:border-box;border-top:1px solid $line;display:grid;grid-template-columns:1fr auto 1fr;align-items:center;padding:0 28px;flex:none;font-size:14px"><span>{a}</span><span style="color:$soft">Step {n} of 3</span><span style="display:flex;justify-content:flex-end">{b}</span></div>'
back=quiet('Back','onClick="{{back}}"')
BOX='<span style="width:16px;height:16px;border-radius:4px;border:1px solid {{l.bd}};background:{{l.bg}};flex:none;display:block"><svg width="16" height="16" viewBox="0 0 14 14" fill="none" aria-hidden="true" style="display:block;opacity:{{l.tick}}">'+TICK+'</svg></span>'
perm=lambda a,b,k,c:f'<div style="display:flex;justify-content:space-between;align-items:center;gap:24px;min-height:68px;border-bottom:1px solid $line"><div><div style="font-size:15px;font-weight:500">{a}</div><div style="font-size:14px;color:$soft">{b}</div></div>{IF(k+"No",quiet(c,"onClick=\"{{"+k+"}}\""),"true")}{IF(k+"Yes","<span role=\"status\" style=\"font-size:14px;display:flex;gap:6px;align-items:center\">"+CHECK("one")+"On</span>")}</div>'
SEARCH='width:180px;font-size:14px;height:32px;box-sizing:border-box;border:1px solid $edge;border-radius:7px;padding:0 10px;background:transparent;color:$ink'
save('FirstRun','First run',760,560,1360,0,f"""<div style="width:760px;height:560px;box-sizing:border-box;background:$page;color:$ink;overflow:hidden;display:flex;flex-direction:column">{bar('Set Up Yapadoo')}
{IF('s1',f'''<div style="flex-grow:1;padding:24px 28px 0;box-sizing:border-box;min-height:0;display:flex;flex-direction:column"><div style="display:flex;justify-content:space-between;align-items:flex-start;gap:24px"><div><h1 style="{H}">Which languages do you speak?</h1><p style="{P}">Picked from your computer’s settings. Only these are downloaded.</p></div><input type="search" aria-label="Search languages" placeholder="Search" value="{{{{q}}}}" onChange="{{{{search}}}}" style="{SEARCH}"></div>
<div role="group" aria-label="Languages" style="display:grid;grid-template-columns:1fr 1fr;column-gap:36px;margin-top:18px;align-content:start"><sc-for list="{{{{langs}}}}" as="l" hint-placeholder-count="16"><button type="button" role="checkbox" aria-checked="{{{{l.on}}}}" onClick="{{{{l.pick}}}}" style="display:flex;align-items:center;gap:11px;height:41px;padding:0;border:0;border-bottom:1px solid $line;background:transparent;color:$ink;text-align:left">{BOX}<span style="font-size:15px;flex-grow:1">{{{{l.native}}}}</span><span style="font-size:13px;color:$soft">{{{{l.name}}}}</span></button></sc-for></div>{IF('none',f'<p style="{P}">No match. Check the spelling, or try the English name.</p>')}</div>'''+foot(1,'<span style="color:$soft">{{summary}}</span>',btn('Download','disabled="{{cant}}" onClick="{{start}}"')),'true')}
{IF('s2',f'''<div style="flex-grow:1;padding:24px 28px 0"><h1 style="{H}">Let Yapadoo hear and type</h1><p style="{P}">Your voice never leaves this computer.</p><div style="height:14px"></div>'''+perm('Microphone','Hears you only while you hold the key','mic','Turn On…')+perm('Accessibility','Puts your words in the app you’re using','acc','Open System Settings…')+'<div style="margin-top:28px;font-size:14px;color:$soft">{{dl}}</div><div role="progressbar" aria-label="Language download" aria-valuenow="{{now}}" style="height:4px;border-radius:2px;background:$line;margin-top:8px;overflow:hidden"><div style="height:4px;width:{{pct}};background:$accent"></div></div></div>'+foot(2,back,btn('Continue','disabled="{{wait}}" onClick="{{next}}"')))}
{IF('s3',f'''<div style="flex-grow:1;padding:24px 28px 0"><h1 style="{H}">Hold {{{{keyName}}}} and talk</h1><p style="{P}">{{{{tip}}}}</p><div style="margin-top:20px;border:1px solid $edge;border-radius:7px;height:150px;box-sizing:border-box;padding:12px 14px;font-size:16px;color:{{{{helloC}}}}">{{{{hello}}}}</div><div style="height:44px;margin-top:26px;display:flex;justify-content:center">{IF('on',LISTEN())}{IF('end',FINISH())}{IF('ask',keycap('⌥ Hold to talk','width:150px;height:40px;font-size:14px;touch-action:none;user-select:none',HOLD+' disabled="{{busy}}"'),'true')}</div>'''+'<button type="button" role="checkbox" aria-checked="{{keepH}}" onClick="{{keepHGo}}" style="display:flex;align-items:center;gap:10px;border:0;background:transparent;color:$ink;font-size:14px;height:32px;padding:0;margin-top:14px">'+BOX.replace('{{l.bd}}','{{hBd}}').replace('{{l.bg}}','{{hBg}}').replace('{{l.tick}}','{{hTick}}')+'Save my dictations on this computer, so I can find them later</button></div>'+foot(3,back,btn('Done','disabled="{{notSaid}}" onClick="{{restart}}"')))}
</div>""",'''class Component extends DCLogic {
  state = { step: 1, q: '', on: { English: true, Bangla: true }, keepH: true, mic: false, acc: false, said: false, pct: 0, phase: 'off' };'''+HOLDJS+'''
  renderVals() {
    const s = this.state;
    const all = '''+LANGS+''';
    const mine = all.filter((l) => s.on[l[0]]);
    const packs = {}; mine.forEach((l) => { packs[l[3]] = l[2]; });
    const mb = Object.values(packs).reduce((a, b) => a + b, mine.length > 1 ? 4 : 0);
    const q = s.q.trim().toLowerCase();
    const shown = all.filter((l) => (l[0] + ' ' + l[1]).toLowerCase().includes(q));
    const ready = s.pct >= 100;
    return { ...this.hold(() => this.setState({ said: true })), one: 1, keepH: s.keepH, keepHGo: () => this.setState({ keepH: !s.keepH }), hBg: s.keepH ? '$accent' : 'transparent', hBd: s.keepH ? '$accent' : '$edge', hTick: s.keepH ? 1 : 0,
      s1: s.step === 1, s2: s.step === 2, s3: s.step === 3, q: s.q, none: !shown.length, search: (e) => this.setState({ q: e.target.value }),
      langs: shown.map((l) => ({ native: l[1], name: l[0] === l[1] ? '' : l[0], on: !!s.on[l[0]], tick: s.on[l[0]] ? 1 : 0, bg: s.on[l[0]] ? '$accent' : 'transparent', bd: s.on[l[0]] ? '$accent' : '$edge', pick: () => this.setState({ on: { ...s.on, [l[0]]: !s.on[l[0]] } }) })),
      cant: !mine.length, summary: mine.length ? mine.length + (mine.length > 1 ? ' languages, ' : ' language, ') + mb + ' MB' : 'Choose at least one',
      start: () => { clearInterval(this.p); this.setState({ step: 2, pct: 0 }); this.p = setInterval(() => this.setState((x) => { if (x.pct >= 96) clearInterval(this.p); return { pct: Math.min(100, x.pct + 4) }; }), 160); },
      pct: s.pct + '%', now: s.pct, dl: ready ? 'Languages ready' : 'Downloading languages, ' + Math.round(mb * s.pct / 100) + ' of ' + mb + ' MB',
      next: () => this.setState({ step: 3 }), back: () => this.setState({ step: s.step - 1, said: false }), restart: () => this.setState({ step: 1, said: false }),
      mic: () => this.setState({ mic: true }), acc: () => this.setState({ acc: true }), micNo: !s.mic, micYes: s.mic, accNo: !s.acc, accYes: s.acc, wait: !(s.mic && s.acc),
      on: s.phase === 'on', end: s.phase === 'end', ask: s.phase !== 'on' && s.phase !== 'end', busy: !ready, notSaid: !s.said, keyName: 'Right Option', helloC: s.said ? '$ink' : '$soft',
      tip: !ready ? 'Ready as soon as your languages finish downloading.' : s.phase === 'short' ? 'Keep holding while you talk, then let go.' : s.said ? 'That works in any app. You can change the key in Settings.' : 'Let go when you’re finished, and your words appear.',
      hello: s.said ? 'Hello, this is my first dictation.' : 'Say anything' };
  }
}''')

# ---- settings
def row(a,b,c,last=False): return f'<div style="display:flex;justify-content:space-between;align-items:center;gap:20px;min-height:{52 if b else 44}px;box-sizing:border-box;padding:5px 0;margin:0 14px;{"" if last else "border-bottom:1px solid $line"}"><div style="min-width:0"><div style="font-size:14px;line-height:1.4">{a}</div>'+(f'<div style="font-size:13px;color:$soft;line-height:1.4">{b}</div>' if b else '')+f'</div>{c}</div>'
grp=lambda x,mt=0:f'<div style="background:$group;border:1px solid $line;border-radius:10px;margin-top:{mt}px">{x}</div>'
cap=lambda t:f'<p style="font-size:13px;line-height:1.45;color:$soft;margin:8px 14px 0">{t}</p>'
sw=lambda k,label:f'<button type="button" role="switch" aria-checked="{{{{{k}}}}}" aria-label="{label}" onClick="{{{{{k}Go}}}}" disabled="{{{{{k}Off}}}}" style="width:38px;height:32px;border:0;background:transparent;padding:0;flex:none"><span style="display:flex;justify-content:{{{{{k}Side}}}};box-sizing:border-box;width:38px;height:22px;border-radius:11px;padding:2px;background:{{{{{k}Bg}}}}"><span style="width:18px;height:18px;border-radius:9px;background:$page;display:block"></span></span></button>'
I=lambda d:f'<path d="{d}"></path>'
# ================= levels, stats, history (shared by every desktop)
YP='<circle cx="136" cy="110" r="42"></circle><circle cx="376" cy="110" r="42"></circle><path d="M94 190H178A78 78 0 0 0 334 190H418V290A162 162 0 0 1 256 452V352A162 162 0 0 1 94 190Z"></path>'
def meter(h,base='$tint',fill='$accent'):
    """The y fills from the tail up; full means the next level."""
    v=lambda c,x='':f'<svg width="{h*.86:g}" height="{h}" viewBox="84 60 344 400" fill="{c}" aria-hidden="true" style="display:block;{x}">{YP}</svg>'
    return f'<div role="img" aria-label="{{{{aria}}}}" style="position:relative;width:{h*.86:g}px;height:{h}px;flex:none">{v(base)}{v(fill,"position:absolute;left:0;top:0;clip-path:{{clip}}")}</div>'
TC=lambda t:' '.join(w[:1].upper()+w[1:] for w in t.split(' '))
SUB=lambda t,x='':f'<div style="display:flex;justify-content:space-between;align-items:center;margin:20px 0 8px"><h2 style="font-size:14px;font-weight:600;margin:0">{t}</h2>{x}</div>'
def progress(T):
    stat='<sc-for list="{{stats}}" as="z" hint-placeholder-count="3"><div style="padding:12px 14px;flex:1 1 0;min-width:0"><div style="font-size:20px;font-weight:600;line-height:1.3">{{z.n}}</div><div style="font-size:13px;line-height:1.35;color:$soft">{{z.t}}</div></div></sc-for>'
    words='<sc-for list="{{top}}" as="z" hint-placeholder-count="6"><div style="display:flex;justify-content:space-between;align-items:center;height:36px;border-bottom:1px solid $line;font-size:14px"><span>{{z.w}}</span><span style="color:$soft">{{z.c}}</span></div></sc-for>'
    return IF('lv',f'<div style="display:flex;align-items:center;gap:24px;margin:4px 0 20px">{meter(104)}<div style="flex-grow:1;min-width:0"><div style="font-size:13px;color:$soft">Level {{{{level}}}}</div><div style="font-size:28px;font-weight:600;line-height:1.2">{{{{rank}}}}</div><div style="font-size:14px;color:$soft;margin-top:4px">{{{{left}}}}</div></div><div style="display:flex;flex-direction:column;gap:8px;align-items:stretch">{quiet("Share…","onClick=\"{{share}}\"")}{quiet(T("All levels"),"onClick=\"{{levels}}\"")}</div></div>','true')+grp('<div style="display:flex">'+stat+'</div>')+SUB('Most used words')+IF('hasTop',grp('<div style="display:grid;grid-template-columns:1fr 1fr;column-gap:32px;padding:0 14px;margin-bottom:-1px">'+words+'</div>')+cap('Common words like “the” and “and” are left out. Time saved is an estimate that assumes you type 40 words a minute.'),'true')+IF('noTop','<p style="font-size:14px;line-height:1.5;color:$soft;margin:0">{{topT}}</p>')
def history(T):
    return grp(row('Save my history','Everything you dictate, only on this computer.',sw('keep','Save my history'),True))+IF('hist',f'<div style="display:flex;align-items:center;gap:12px;margin:16px 0 4px"><input type="search" aria-label="Search history" placeholder="Search" value="{{{{hq}}}}" onChange="{{{{hfind}}}}" style="{SEARCH}"><span role="status" style="font-size:13px;color:$soft;flex-grow:1">{{{{hcount}}}}</span>{IF("undoH",plain("Undo","onClick=\"{{undel}}\"","color:$ink;font-weight:500"))}{quiet(T("Clear history")+"…","onClick=\"{{ask}}\"")}</div>'+'<sc-for list="{{past}}" as="p" hint-placeholder-count="5">'+'<div>'+IF('p.head','<h2 style="font-size:13px;font-weight:600;margin:14px 0 2px">{{p.day}}</h2>')+'<div style="display:flex;justify-content:space-between;align-items:center;gap:16px;min-height:50px;border-bottom:1px solid $line"><div style="min-width:0"><div style="font-size:14px;line-height:1.4">{{p.text}}</div><div style="font-size:13px;color:$soft">{{p.at}}</div></div><div style="display:flex;gap:10px;flex:none;align-items:center">'+plain('Delete','onClick="{{p.del}}" aria-label="{{p.delT}}"')+quiet('{{p.copyT}}','onClick="{{p.copy}}"','min-width:70px')+'</div></div></div></sc-for>'+IF('miss','<p style="font-size:14px;color:$soft;margin:24px 0 0">No dictations match your search.</p>'),'true')+IF('empty','<p style="font-size:14px;line-height:1.5;color:$soft;text-align:center;margin:64px 40px 0">{{emptyT}}</p>')
def modal(k,label,w,x,bs,role='dialog'): return IF(k,f'<div style="position:absolute;inset:0;background:rgba(0,0,0,.4);display:flex;justify-content:center;align-items:center;z-index:5"><div role="{role}" aria-label="{label}" style="width:{w}px;box-sizing:border-box;background:$page;border:1px solid $winline;border-radius:11px;padding:20px">{x}<div style="display:flex;justify-content:flex-end;gap:8px;margin-top:18px">{bs}</div></div></div>')
MH='font-size:15px;font-weight:600;margin:0 0 4px';MP='font-size:14px;line-height:1.45;color:$soft;margin:0'
def modals(T,flip=False):
    """flip: Windows puts the action first and Cancel last."""
    o=lambda *b:''.join(b[::-1] if flip else b)
    cn=quiet('Cancel','onClick="{{close}}"','height:32px');red='height:32px;color:$red;border-color:$red'
    card=f'<div style="background:#cdb8ff;color:#2b1259;border-radius:10px;padding:20px;display:flex;gap:18px;align-items:center;margin:12px 0">{oo(118,"open","#2b1259")}<div style="min-width:0"><div style="font-size:26px;font-weight:600;line-height:1.2">{{{{rank}}}}</div><div style="font-size:14px;margin-top:2px">{{{{total}}}} words, spoken</div>'+IF('incl','<div style="font-size:14px;margin-top:10px">{{mine3}}</div>','true')+'</div></div>'
    tick=lambda:BOX.replace('{{l.bd}}','{{inBd}}').replace('{{l.bg}}','{{inBg}}').replace('{{l.tick}}','{{inTick}}')
    share=f'<h2 style="{MH}">Share your level</h2>{card}'+IF('hasTop',f'<button type="button" role="checkbox" aria-checked="{{{{incl}}}}" onClick="{{{{inclGo}}}}" style="display:flex;align-items:center;gap:10px;border:0;background:transparent;color:$ink;font-size:14px;height:32px;padding:0">{tick()}Include my most used words</button>','true')
    lv=f'<h2 style="{MH}">All levels</h2><div style="margin-top:8px"><sc-for list="{{{{all}}}}" as="z" hint-placeholder-count="10"><div style="display:flex;align-items:center;gap:10px;height:32px;border-bottom:1px solid $line;font-size:14px;color:{{{{z.c}}}};font-weight:{{{{z.w}}}}"><span style="width:20px">{{{{z.i}}}}</span><span style="flex-grow:1">{{{{z.name}}}}</span><span>{{{{z.at}}}}</span></div></sc-for></div>'
    return (modal('shareOn','Share your level',380,share,o(cn,btn('{{shareT}}','onClick="{{copyImg}}"')))
      +modal('levelsOn','All levels',340,lv,btn('Done','onClick="{{close}}"'))
      +modal('alClear','Clear history?',380,f'<h2 style="{MH}">{T("Clear your history?")}</h2><p style="{MP}">This deletes every saved dictation and your most used words. You can’t undo it. Your level stays.</p>',o(cn,quiet(T('Clear history'),'onClick="{{wipe}}"',red)),'alertdialog')
      +modal('alOff','Turn off history?',400,f'<h2 style="{MH}">{T("Turn off history?")}</h2><p style="{MP}">New dictations won’t be saved. What should happen to the ones you already have?</p>',o(cn,quiet(T('Delete them'),'onClick="{{offWipe}}"',red),btn(T('Keep them'),'onClick="{{offKeep}}"')),'alertdialog'))
LEVELS="[['Whisper',0],['Murmur',100],['Small Talk',1000],['Chatty',5000],['Yapper',10000],['Big Yapper',25000],['Storyteller',50000],['Nonstop',100000],['Unmuted',250000],['Yapadoo',500000]]"
PROGSTATE="""lv: true, words12: 12480, share: false, lvls: false, incl: true, imgOk: false, hq: '', undoP: null, past: [
      { d: 'Today', text: 'Can we move the call to Thursday at three?', at: '7:40 PM, English' }, { d: 'Today', text: 'বিষয়টি নিয়ে কাল কথা বলি।', at: '7:38 PM, বাংলা' },
      { d: 'Yesterday', text: 'The meeting notes are ready, please have a look.', at: '4:12 PM, English' }, { d: 'Yesterday', text: 'আমি আজ রাতে নোটগুলো পাঠাব।', at: '11:05 AM, বাংলা' },
      { d: 'Tuesday', text: 'Remind me to send the invoice on Friday.', at: '9:26 AM, English' }]"""
PROGJS="""
    const L = """+LEVELS+""", num = (n) => n.toLocaleString('en-US'), tw = s.words12;
    const li = L.reduce((a, l, i) => (tw >= l[1] ? i : a), 0), nx = L[li + 1], part = nx ? (tw - L[li][1]) / (nx[1] - L[li][1]) : 1;
    const topW = s.past.length ? [['meeting', 84], ['notes', 71], ['আজ', 63], ['Thursday', 58], ['কাল', 52], ['send', 47]] : [];
    const seen = s.past.filter((p) => (p.text + ' ' + p.at + ' ' + p.d).toLowerCase().includes(s.hq.trim().toLowerCase()));
    const saved = Math.round(tw / 40 - tw / 150);
    const prog = { f: s.tab === 'Progress', level: li + 1, rank: L[li][0], total: num(tw), left: nx ? num(tw) + ' words, ' + num(nx[1] - tw) + ' to ' + nx[0] : num(tw) + ' words, the top level', clip: 'inset(' + Math.round(100 - part * 100) + '% 0 0 0)', aria: 'Level ' + (li + 1) + ', ' + Math.round(part * 100) + ' percent of the way to the next one',
      stats: [{ n: '1,940', t: 'words this week' }, { n: Math.floor(saved / 60) + ' h ' + (saved % 60) + ' min', t: 'estimated time saved' }, { n: '612', t: 'words on your best day' }],
      top: topW.map(([w, c]) => ({ w, c })), hasTop: !!topW.length, noTop: !topW.length, topT: s.keep ? 'They show up here after a few dictations.' : 'These come from your history, which is off.', mine3: 'Says “' + topW.slice(0, 3).map((x) => x[0]).join('”, “') + '” a lot',
      shareOn: s.share, share: () => this.setState({ share: true, imgOk: false }), levelsOn: s.lvls, levels: () => this.setState({ lvls: true }), incl: s.incl && !!topW.length, inclGo: () => this.setState({ incl: !s.incl, imgOk: false }), inBg: s.incl ? '$accent' : 'transparent', inBd: s.incl ? '$accent' : '$edge', inTick: s.incl ? 1 : 0, shareT: s.imgOk ? 'Copied' : 'Copy Image', copyImg: () => this.setState({ imgOk: true }),
      all: L.map(([name, at], i) => ({ i: i + 1, name, at: num(at) + (i ? ' words' : ''), c: i <= li ? '$ink' : '$soft', w: i === li ? 600 : 400 })),
      hq: s.hq, hfind: (e) => this.setState({ hq: e.target.value, undoP: null }), hcount: s.undoP ? 'Deleted' : s.hq.trim() ? seen.length + ' found' : '1,284 dictations'.replace('1,284', num(1279 + s.past.length)), undoH: !!s.undoP, undel: () => this.setState({ past: s.undoP, undoP: null }),
      hist: !!s.past.length, miss: !!s.past.length && !seen.length, empty: !s.past.length, emptyT: s.keep ? 'Nothing yet. Your next dictation shows up here.' : 'History is off. Your words are typed and then forgotten. Only the word count is kept, for your level.',
      past: seen.map((p, i) => ({ text: p.text, day: p.d, at: p.at, head: !i || seen[i - 1].d !== p.d, delT: 'Delete ' + p.text, del: () => this.setState({ undoP: s.past, past: s.past.filter((x) => x !== p) }), copyT: s.copied === p.text ? 'Copied' : 'Copy', copy: () => { clearTimeout(this.t); this.setState({ copied: p.text }); this.t = setTimeout(() => this.setState({ copied: -1 }), 1500); } })),
      alClear: s.alert === 'clear', alOff: s.alert === 'off', ask: () => this.setState({ alert: 'clear' }), wipe: () => this.setState({ past: [], undoP: null, hq: '', alert: false }), offKeep: () => this.setState({ keep: false, alert: false }), offWipe: () => this.setState({ keep: false, past: [], undoP: null, hq: '', alert: false }),
      keepGo: () => this.setState(s.keep && s.past.length ? { alert: 'off' } : { keep: !s.keep }) };"""
ICONS=''.join(IF(f't.i{n}','<svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.300" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" style="flex:none">'+f'<path d="{d}"></path></svg>') for n,d in enumerate(['M2 5h7M13 5h1M2 11h1M7 11h7M11 3v4M5 9v4', 'M8 2a6 6 0 1 0 0 12A6 6 0 0 0 8 2zM2 8h12M8 2c4 4 4 8 0 12M8 2c-4 4-4 8 0 12', 'M2 4h12v8H2zM5 7h.01M8 7h.01M11 7h.01M5.500 9.500h5', 'M3 4h10M3 8h10M3 12h6', 'M8 2a6 6 0 1 0 0 12A6 6 0 0 0 8 2zM8 5v3.300l2 1.500', 'M3 13V9M8 13V3M13 13V6']))
save('Settings','Settings',760,500,0,860,f"""<div style="width:760px;height:500px;box-sizing:border-box;background:$page;color:$ink;overflow:hidden;display:flex;position:relative">
<nav aria-label="Settings" style="width:184px;box-sizing:border-box;background:$panel;border-right:1px solid $line;padding:14px 10px;display:flex;flex-direction:column;gap:2px;flex:none"><div style="padding:0 4px 20px">{LIGHTS}</div>
<sc-for list="{{{{tabs}}}}" as="t" hint-placeholder-count="5"><button type="button" onClick="{{{{t.go}}}}" aria-current="{{{{t.cur}}}}" style="display:flex;align-items:center;gap:9px;text-align:left;font-size:14px;height:32px;padding:0 10px;border:0;border-radius:6px;margin-top:{{{{t.mt}}}};background:{{{{t.bg}}}};color:$ink">{ICONS}{{{{t.name}}}}</button></sc-for></nav>
<div style="flex-grow:1;min-width:0;padding:22px 26px;box-sizing:border-box;overflow-y:auto;scrollbar-width:thin;scrollbar-color:$edge transparent"><h1 style="font-size:17px;font-weight:600;line-height:1.3;margin:0 0 16px">{{{{tab}}}}</h1>
{IF('a',grp(row('Open at login','',sw('login','Open at login'))+row('Show in menu bar','',sw('bar','Show in menu bar'))+row('Play a sound when listening starts and stops','',sw('snd','Play sounds'))+row('Levels','Level up as you dictate more words',sw('lv','Levels'),True))+grp(row('Appearance','','<div role="radiogroup" aria-label="Appearance" style="display:flex;gap:2px;padding:2px;border-radius:7px;background:$tint"><sc-for list="{{looks}}" as="k" hint-placeholder-count="3"><button type="button" role="radio" aria-checked="{{k.on}}" onClick="{{k.pick}}" style="font-size:13px;height:28px;padding:0 13px;border:0;border-radius:5px;background:{{k.bg}};color:$ink">{{k.name}}</button></sc-for></div>',True),16),'true')}
{IF('b',grp('<sc-for list="{{langs}}" as="l" hint-placeholder-count="2"><div style="display:flex;justify-content:space-between;align-items:center;gap:20px;min-height:52px;box-sizing:border-box;margin:0 14px;border-bottom:1px solid $line"><div><div style="font-size:14px;line-height:1.4">{{l.native}}</div><div style="font-size:13px;color:$soft;line-height:1.4">{{l.sub}}</div></div>'+quiet('Remove','onClick="{{l.drop}}" disabled="{{l.only}}"')+'</div></sc-for>'+row('Detect which one I’m speaking','{{detNote}}',sw('det','Detect language'),True))+'<div style="display:flex;justify-content:flex-end;align-items:center;gap:12px;margin-top:14px">'+IF('gone','<span role="status" style="font-size:13px;color:$soft">{{goneT}}</span>'+plain('Undo','onClick="{{undo}}"','color:$ink;font-weight:500'))+quiet('Add Language…','onClick="{{open}}"')+'</div>')}
{IF('c',grp('<div role="radiogroup" aria-label="How to talk"><sc-for list="{{modes}}" as="m" hint-placeholder-count="2"><button type="button" role="radio" aria-checked="{{m.on}}" onClick="{{m.pick}}" style="display:flex;align-items:center;gap:10px;width:100%;height:44px;padding:0 14px;border:0;background:transparent;color:$ink;text-align:left;font-size:14px"><span style="width:16px;height:16px;box-sizing:border-box;border-radius:8px;border:{{m.ring}};flex:none"></span>{{m.name}}</button></sc-for></div>')+grp('<sc-for list="{{keys}}" as="y" hint-placeholder-count="3"><div style="display:flex;justify-content:space-between;align-items:center;gap:20px;min-height:46px;margin:0 14px;border-bottom:1px solid $line;font-size:14px"><span>{{y.name}}</span>'+keycap('{{y.key}}','min-width:120px','onClick="{{y.rec}}" onKeyDown="{{y.press}}" onBlur="{{y.blur}}" aria-label="{{y.label}}"')+'</div></sc-for>'+row('Cancel while talking','','<span style="font-size:14px;color:$soft">esc</span>',True),16)+cap('A language’s own key skips detection, which helps with short phrases. Press Delete to clear a key.'))}
{IF('d','<p style="font-size:14px;line-height:1.45;color:$soft;margin:-8px 0 14px">Names and terms Yapadoo should listen for.</p>'+IF('some',grp('<sc-for list="{{words}}" as="w" hint-placeholder-count="2"><div style="display:flex;justify-content:space-between;align-items:center;min-height:42px;margin:0 14px;border-bottom:{{w.line}};font-size:14px">{{w.word}}'+plain('Remove','onClick="{{w.drop}}" aria-label="{{w.label}}"')+'</div></sc-for>'),'true')+'<div style="display:flex;gap:8px;margin-top:14px"><input type="text" aria-label="New word" placeholder="New word" value="{{draft}}" onChange="{{type}}" onKeyDown="{{enter}}" style="'+SEARCH.replace('width:180px','flex-grow:1;min-width:0')+'">'+btn('Add','onClick="{{add}}" disabled="{{noDraft}}"')+'</div>')}
{IF('e',history(TC))}
{IF('f',progress(TC))}
</div>
{IF('sheet','<div style="position:absolute;inset:0;background:rgba(0,0,0,.35);display:flex;justify-content:center;align-items:flex-start;padding-top:40px"><div role="dialog" aria-label="Add a language" style="width:400px;box-sizing:border-box;background:$page;border:1px solid $winline;border-radius:11px;padding:18px 20px"><h2 style="font-size:15px;font-weight:600;margin:0 0 10px">Add a language</h2><div style="height:262px;overflow-y:auto;scrollbar-width:thin;scrollbar-color:$edge transparent"><sc-for list="{{more}}" as="l" hint-placeholder-count="8"><button type="button" role="checkbox" aria-checked="{{l.on}}" onClick="{{l.pick}}" style="display:flex;align-items:center;gap:11px;width:100%;height:38px;padding:0 10px 0 0;border:0;border-bottom:1px solid $line;background:transparent;color:$ink;text-align:left">'+BOX+'<span style="font-size:14px;flex-grow:1">{{l.native}}</span><span style="font-size:13px;color:$soft">{{l.sub}}</span></button></sc-for></div><div style="display:flex;justify-content:flex-end;gap:8px;margin-top:16px">'+quiet('Cancel','onClick="{{close}}"','height:32px')+btn('{{addT}}','onClick="{{addL}}" disabled="{{noPick}}"')+'</div></div></div>')}
{modals(lambda t:' '.join(w[:1].upper()+w[1:] for w in t.split(' ')))}
</div>""",'''class Component extends DCLogic {
  state = { tab: 'General', login: true, bar: true, snd: true, det: true, keep: true, look: 'Match my system', mine: ['English', 'Bangla'], gone: null, sheet: false, alert: false, pick: {}, mode: 0, rec: -1,
    keys: ['⌥ Right Option', '', ''], words: ['Nadia', 'Yapadoo'], draft: '', copied: -1, '''+PROGSTATE+''' };
  componentWillUnmount() { clearTimeout(this.t); }
  renderVals() {
    const s = this.state, is = (t) => s.tab === t, set = (o) => () => this.setState(o);
    const all = '''+LANGS+''', of = (n) => all.find((l) => l[0] === n);
    const ord = ['General', 'Languages', 'Keys', 'Words', 'History', 'Progress'], names = ['Progress', 'History', 'Words', 'General', 'Languages', 'Keys'];'''+PROGJS+'''
    const sw = (k, off) => ({ [k]: !off && s[k], [k + 'Off']: !!off, [k + 'Go']: () => this.setState({ [k]: !s[k] }), [k + 'Side']: !off && s[k] ? 'flex-end' : 'flex-start', [k + 'Bg']: !off && s[k] ? '$accent' : '$edge' });
    const one = s.mine.length < 2, line = (i, n) => (i === n - 1 ? '0' : '1px solid $line');
    const picked = Object.keys(s.pick).filter((k) => s.pick[k]);
    const setKey = (i, v) => this.setState({ rec: -1, keys: s.keys.map((k, j) => (j === i ? v : k)) });
    const add = () => { const w = s.draft.trim(); if (w && !s.words.includes(w)) this.setState({ words: [...s.words, w], draft: '' }); };
    return { tab: s.tab, ...sw('login'), ...sw('bar'), ...sw('snd'), ...sw('keep'), ...sw('lv'), ...prog, ...sw('det', one),
      tabs: names.map((name) => [name, ord.indexOf(name)]).map(([name, i]) => ({ name, mt: i === 0 ? '14px' : '0', i5: i === 5, i0: i === 0, i1: i === 1, i2: i === 2, i3: i === 3, i4: i === 4, cur: is(name) ? 'page' : undefined, bg: is(name) ? '$tint' : 'transparent', go: set({ tab: name, gone: null, rec: -1 }) })),
      a: is('General'), b: is('Languages'), c: is('Keys'), d: is('Words'), e: is('History'),
      looks: [['Match my system', 'System'], ['Light', 'Light'], ['Dark', 'Dark']].map(([v, name]) => ({ name, on: s.look === v, bg: s.look === v ? '$seg' : 'transparent', pick: set({ look: v }) })),
      langs: s.mine.map((n) => { const l = of(n); return { native: l[1], sub: (l[0] === l[1] ? '' : l[0] + ', ') + l[2] + ' MB', only: one, drop: set({ mine: s.mine.filter((x) => x !== n), gone: { n, was: s.mine } }) }; }),
      detNote: one ? 'Needs two or more languages' : 'Best with two seconds of speech or more', gone: !!s.gone, goneT: s.gone ? s.gone.n + ' removed' : '', undo: () => this.setState({ mine: s.gone.was, gone: null }),
      sheet: s.sheet, open: set({ sheet: true, pick: {}, gone: null }), close: set({ sheet: false, alert: false, share: false, lvls: false }), noPick: !picked.length, addT: picked.length ? 'Download ' + picked.reduce((a, n) => a + of(n)[2], 0) + ' MB' : 'Download',
      addL: set({ sheet: false, mine: [...s.mine, ...picked] }), more: all.filter((l) => !s.mine.includes(l[0])).map((l) => ({ native: l[1], sub: l[0] === l[1] ? l[2] + ' MB' : l[0] + ', ' + l[2] + ' MB', on: !!s.pick[l[0]], tick: s.pick[l[0]] ? 1 : 0, bg: s.pick[l[0]] ? '$accent' : 'transparent', bd: s.pick[l[0]] ? '$accent' : '$edge', pick: () => this.setState({ pick: { ...s.pick, [l[0]]: !s.pick[l[0]] } }) })),
      modes: ['Hold the key while I talk', 'Press once to start, again to stop'].map((name, i) => ({ name, on: s.mode === i, ring: s.mode === i ? '5px solid $accent' : '1px solid $edge', pick: set({ mode: i }) })),
      keys: ['Talk', 'Talk in English', 'Talk in বাংলা'].map((name, i) => ({ name, key: s.rec === i ? 'Press a key' : s.keys[i] || 'Set Key', label: name + ', ' + (s.keys[i] || 'no key set'), rec: set({ rec: i }), blur: () => { if (s.rec === i) this.setState({ rec: -1 }); },
        press: (e) => { if (s.rec !== i || e.key === 'Tab') return; e.preventDefault(); if (e.key === 'Escape') this.setState({ rec: -1 }); else if (e.key === 'Backspace' || e.key === 'Delete') setKey(i, i ? '' : '⌥ Right Option'); else setKey(i, (e.code || e.key).replace(/([a-z])([A-Z])/g, '$1 $2').replace('Key ', '')); } })),
      some: !!s.words.length, words: s.words.map((word, i) => ({ word, label: 'Remove ' + word, line: line(i, s.words.length), drop: set({ words: s.words.filter((x) => x !== word) }) })), draft: s.draft, noDraft: !s.draft.trim(), type: (e) => this.setState({ draft: e.target.value }), add, enter: (e) => { if (e.key === 'Enter') add(); },};
  }
}''')

JS_S=JSS['Settings']
openAt=lambda j,t:j.replace("tab: 'General', login",f"tab: '{t}', login")
save('Home','Levels and stats',760,500,0,1800,LAST,openAt(JS_S,'Progress'))
save('History','History',760,500,840,1800,LAST,openAt(JS_S,'History'))

# ---- icon states
st=lambda a,b:f'<div style="display:grid;grid-template-columns:210px 1fr;align-items:center;height:54px;border-bottom:1px solid $line;font-size:14px"><span style="color:$soft">{a}</span><span>{b}</span></div>'
save('BarStates','Listening icon and messages',760,650,840,860,f"""<div style="width:760px;height:650px;box-sizing:border-box;background:$page;color:$ink;padding:30px 36px"><h1 style="{H};margin-bottom:12px">Listening icon and messages</h1>
{st('While you talk',LISTEN())}{st('Typing your words',FINISH())}{st('Canceled with esc',msg('Canceled, nothing typed'))}{st('New level',pill(oo(34,'open')+'<span>You’re a Big Yapper now</span>'))}{st('No speech',msg('Didn’t hear anything'))}{st('Microphone blocked',msg('Microphone is off for Yapadoo','Turn On…'))}{st('No text box selected',msg('No text box to type in','Copy Text'))}{st('Download interrupted',msg('বাংলা download stopped','Try Again'))}{st('Wrong language detected',msg('Typed in English','Redo in বাংলা'))}
</div>""",inter=False)

# ---- android
kr=lambda ks,p=0:'<div style="display:flex;gap:5px;padding:0 %dpx">'%p+''.join(f'<span style="flex:{f} 1 0;height:42px;border-radius:5px;background:$key;display:flex;align-items:center;justify-content:center;font-size:{17 if len(k)<2 else 13}px">{k}</span>' for k,f in ks)+'</div>'
one=lambda s:[(c,1) for c in s]
kb=kr(one('qwertyuiop'))+kr(one('asdfghjkl'),18)+kr([('⇧',1.5)]+one('zxcvbnm')+[('⌫',1.5)])+kr([('?123',1.5),(',',1),('English',5),('.',1),('↵',1.5)])
save('Android','Android',390,844,1680,860,f"""<div style="width:390px;height:844px;box-sizing:border-box;background:$page;color:$ink;display:flex;flex-direction:column;position:relative">
<div style="height:36px;display:flex;align-items:center;justify-content:space-between;padding:0 22px;font-size:13px;font-weight:500"><span>7:40</span><svg width="22" height="11" viewBox="0 0 22 11" fill="none" aria-hidden="true"><rect x=".5" y=".5" width="18" height="10" rx="2.500" stroke="$ink"></rect><rect x="2" y="2" width="12" height="7" rx="1" fill="$ink"></rect><path d="M20.500 4v3" stroke="$ink" stroke-width="1.500"></path></svg></div>
<div style="height:54px;border-bottom:1px solid $line;display:flex;align-items:center;gap:14px;padding:0 18px;font-size:17px;font-weight:500"><svg width="18" height="18" viewBox="0 0 18 18" fill="none" aria-hidden="true"><path d="M16 9H3m6-6L3 9l6 6" stroke="$ink" stroke-width="1.600"></path></svg>Nadia</div>
<div style="padding:18px;flex-grow:1;font-size:16px;line-height:1.4;display:flex;flex-direction:column;justify-content:flex-end;align-items:flex-start;padding-bottom:26px"><div style="background:$recv;border-radius:16px 16px 16px 4px;padding:9px 14px;max-width:250px">Are we still on for Wednesday?</div></div>
<div style="padding:0 12px 10px"><div style="border:1px solid $edge;border-radius:22px;min-height:44px;box-sizing:border-box;padding:10px 16px;font-size:16px;line-height:1.4;color:{{{{ink}}}}">{{{{box}}}}</div></div>
<div style="background:$panel;border-top:1px solid $line;padding:8px 6px 22px;display:flex;flex-direction:column;gap:8px"><div style="display:flex;justify-content:space-between;align-items:center;padding:0 6px;height:52px"><div style="font-size:15px;color:$soft">{IF('side',plain('{{sideT}}','onClick="{{sideGo}}"','height:48px;min-width:48px;padding:0 10px;font-size:15px;color:$ink'),'true')}</div><div style="display:flex;align-items:center;gap:12px;font-size:14px;color:$soft"><span>{{{{hint}}}}</span><button type="button" onClick="{{{{tap}}}}" aria-label="{{{{label}}}}" style="width:84px;height:48px;border-radius:24px;border:1px solid $pillB;background:$pill;padding:0;display:flex;align-items:center;justify-content:center">{IF('on',oo(48,'talk'),'true')}{IF('off',oo(48,'open','#f3f3f3'))}</button></div></div>{kb}</div>
</div>""",'''class Component extends DCLogic {
  state = { on: true, said: false };
  renderVals() {
    const s = this.state;
    return { on: s.on, off: !s.on, ink: s.said ? '$ink' : '$soft', box: s.said ? 'বিষয়টি নিয়ে কাল কথা বলি।' : 'Message', hint: s.on ? 'Tap to finish' : 'Tap to talk',
      side: s.on || s.said, sideT: s.on ? 'Cancel' : 'Undo', sideGo: () => this.setState(s.on ? { on: false } : { said: false }),
      label: s.on ? 'Finish and type' : 'Talk', tap: () => this.setState(s.on ? { on: false, said: true } : { on: true }) };
  }
}''')

tabA=lambda k,t:f'<button type="button" onClick="{{{{{k}}}}}" aria-current="{{{{{k}Cur}}}}" style="flex:1 1 0;height:56px;border:0;background:transparent;color:{{{{{k}C}}}};font-size:14px;font-weight:{{{{{k}W}}}}">{t}</button>'
ay=lambda x:x.replace('font-size:13px','font-size:14px').replace('height:30px;padding:0 11px','height:44px;padding:0 14px').replace('height:32px;padding:0 4px','height:48px;padding:0 6px')
save('AndroidApp','Android levels and history',390,844,2110,860,f"""<div style="width:390px;height:844px;box-sizing:border-box;background:$page;color:$ink;display:flex;flex-direction:column;position:relative">
<div style="height:36px;display:flex;align-items:center;padding:0 22px;font-size:13px;font-weight:500">7:40</div>
<div style="flex-grow:1;min-height:0;overflow-y:auto;scrollbar-width:none;padding:8px 20px 20px">
{IF('f',f'<h1 style="font-size:24px;font-weight:600;margin:0 0 20px">Progress</h1><div style="display:flex;align-items:center;gap:20px">{meter(116)}<div><div style="font-size:14px;color:$soft">Level {{{{level}}}}</div><div style="font-size:30px;font-weight:600;line-height:1.2">{{{{rank}}}}</div><div style="font-size:14px;line-height:1.45;color:$soft;margin-top:4px">{{{{left}}}}</div></div></div><div style="display:flex;gap:10px;margin:20px 0">'+ay(quiet('Share…','onClick="{{share}}"'))+ay(quiet('All levels','onClick="{{levels}}"'))+'</div>'+grp('<sc-for list="{{stats}}" as="z" hint-placeholder-count="3"><div style="display:flex;justify-content:space-between;align-items:center;gap:18px;min-height:52px;padding:6px 14px;border-bottom:1px solid $line"><span style="font-size:14px;line-height:1.35;color:$soft">{{z.t}}</span><span style="font-size:17px;font-weight:600;white-space:nowrap">{{z.n}}</span></div></sc-for>')+SUB('Most used words')+'<sc-for list="{{top}}" as="z" hint-placeholder-count="6"><div style="display:flex;justify-content:space-between;align-items:center;height:44px;border-bottom:1px solid $line;font-size:15px"><span>{{z.w}}</span><span style="color:$soft">{{z.c}}</span></div></sc-for>'+IF('noTop','<p style="font-size:14px;line-height:1.5;color:$soft;margin:0">{{topT}}</p>'),'true')}
{IF('e','<h1 style="font-size:24px;font-weight:600;margin:0 0 16px">History</h1>'+ay(history(str)).replace('this computer','this phone').replace('width:180px','width:100%').replace('margin:16px 0 4px','margin:16px 0 4px;flex-wrap:wrap').replace('width:38px;height:32px','width:48px;height:48px'))}
</div><nav aria-label="Yapadoo" style="border-top:1px solid $line;display:flex;padding:0 12px 14px;flex:none">{tabA('goF','Progress')}{tabA('goE','History')}</nav>{ay(modals(str)).replace('width:400px','width:350px').replace('width:380px','width:350px')}</div>""",'''class Component extends DCLogic {
  state = { tab: 'Progress', keep: true, alert: false, copied: -1, '''+PROGSTATE+''' };
  componentWillUnmount() { clearTimeout(this.t); }
  renderVals() {
    const s = this.state;'''+PROGJS.replace('Copy Image','Copy image')+'''
    const t = (k, name) => ({ [k]: () => this.setState({ tab: name }), [k + 'Cur']: s.tab === name ? 'page' : undefined, [k + 'C']: s.tab === name ? '$ink' : '$soft', [k + 'W']: s.tab === name ? 600 : 400 });
    return { ...prog, ...t('goF', 'Progress'), ...t('goE', 'History'), e: s.tab === 'History', keep: s.keep, keepOff: false, keepSide: s.keep ? 'flex-end' : 'flex-start', keepBg: s.keep ? '$accent' : '$edge', close: () => this.setState({ alert: false, share: false, lvls: false }) };
  }
}''')

# ================= Windows 11 and Linux (GNOME)
OS={
 'Win':dict(name='Windows',x=2840,r=4,br=4,key='Ctrl + Win',only='only',set='Settings',quit='Exit',copyLast='Copy last dictation',done='Copied',cn='Cancel',font="'Segoe UI Variable Text','Segoe UI','Hind Siliguri',sans-serif"),
 'Lin':dict(name='Linux',x=5240,r=12,br=9,key='Ctrl + Shift + Space',only='Only',set='Settings',quit='Quit',copyLast='Copy Last Dictation',done='Copied',cn='Cancel',font="'Adwaita Sans','Inter','Cantarell','Hind Siliguri',sans-serif")}
CAP='<span aria-hidden="true" style="display:flex;height:100%">'+''.join(f'<span style="width:46px;display:flex;align-items:center;justify-content:center"><svg width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="currentColor"><path d="{d}"></path></svg></span>' for d in('M0 5h10','M.5 .5h9v9h-9z','M0 0l10 10M10 0L0 10'))+'</span>'
XCL='<span aria-hidden="true" style="width:24px;height:24px;border-radius:12px;background:$tint;display:flex;align-items:center;justify-content:center;flex:none"><svg width="8" height="8" viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-width="1.600"><path d="M0 0l10 10M10 0L0 10"></path></svg></span>'
def win(o,body,js,n,title,w,h,x,y,inter=True):
    """save() with this system's font first."""
    global HEAD
    old=HEAD;HEAD=HEAD.replace("-apple-system,BlinkMacSystemFont,'Segoe UI Variable Text','Segoe UI','Hind Siliguri',sans-serif",OS[o]['font']).replace('family=Hind+Siliguri','family=Inter:wght@400;500;600&family=Hind+Siliguri')
    assert HEAD!=old
    save(o+n,f"{title} ({OS[o]['name']})",w,h,OS[o]['x']+x,y,body,js,inter);HEAD=old
for o,S in OS.items():
    W=o=='Win';R=7;K=S['key']
    T=(lambda t:t) if W else (lambda t:' '.join(w[:1].upper()+w[1:] if w not in('to','a','in','of') else w for w in t.split(' ')))
    b1=btn
    b2=quiet
    inp=f'font-size:14px;height:32px;box-sizing:border-box;border:1px solid $edge;border-radius:7px;padding:0 10px;background:transparent;color:$ink;'
    chrome=lambda t,icon=True:(f'<div style="height:32px;display:flex;align-items:center;justify-content:space-between;font-size:12px;flex:none"><span style="display:flex;align-items:center;gap:10px;padding-left:16px">{oo(22,"open","$ink") if icon else ""}{t}</span>{CAP}</div>' if W else
      f'<div style="height:46px;display:grid;grid-template-columns:1fr auto 1fr;align-items:center;padding:0 11px;font-size:14px;font-weight:600;flex:none"><span></span><span>{t}</span><span style="display:flex;justify-content:flex-end">{XCL}</span></div>')
    card=lambda x,mt=0:f'<div style="background:$group;border:1px solid $line;border-radius:10px;overflow:hidden;margin-top:{mt}px">{x}</div>'
    RS='display:flex;justify-content:space-between;align-items:center;gap:20px;box-sizing:border-box;padding:5px 0;margin:0 14px;border-bottom:1px solid $line;'
    LOOP=RS
    def rw(a,b,c,last=False,loop=False): return f'<div style="{LOOP if loop else RS}{"border-bottom:0;" if last else ""}min-height:{52 if b else 44}px"><div style="min-width:0"><div style="font-size:14px;line-height:1.4">{a}</div>'+(f'<div style="font-size:13px;color:$soft;line-height:1.4">{b}</div>' if b else '')+f'</div>{c}</div>'
    tg=sw
    fix=lambda j:j.replace("'Right Option'",f"'{K}'").replace('⌥ Right Option',K).replace("'Copy Last Dictation'",f"'{S['copyLast']}'").replace("'Set Key'",f"'{T('Set key')}'").replace('press esc to cancel','press Esc to cancel')

    # -- dictating
    it=lambda k,t:f'<button type="button" role="menuitemradio" aria-checked="{{{{{k}On}}}}" onClick="{{{{{k}}}}}" class="wi">{CHECK(k+"T")}<span>{t}</span></button>'
    hr='<div style="height:1px;background:$line;margin:4px 0"></div>'
    mn=it('au',T('Detect language'))+it('en','English '+S['only'])+it('bn','বাংলা '+S['only'])+hr+f'<button type="button" class="wi" disabled="{{{{noLast}}}}" onClick="{{{{copy}}}}">{blank}<span>{{{{copyT}}}}</span></button>'+hr+f'<a href="{o}Home.dc.html" class="wi">{blank}<span>{T("Open yapadoo").replace("yapadoo","Yapadoo")}</span></a><a href="{o}Settings.dc.html" class="wi">{blank}<span>{S["set"]}</span></a><button type="button" class="wi" onClick="{{{{toggle}}}}">{blank}<span>{S["quit"]}</span></button>'
    tray=f'<button type="button" aria-label="Yapadoo menu" aria-haspopup="menu" aria-expanded="{{{{menu}}}}" onClick="{{{{toggle}}}}" style="height:32px;width:32px;border:0;padding:0;display:flex;align-items:center;justify-content:center;border-radius:4px;background:{{{{menuBg}}}}">{oo(26,"open","$ink")}</button>'
    sig='<svg width="40" height="16" viewBox="0 0 40 16" fill="none" stroke="$ink" stroke-width="1.300" stroke-linecap="round" aria-hidden="true"><path d="M1 6.500a9 9 0 0 1 13 0M3.500 9.200a5.500 5.500 0 0 1 8 0M7.500 12.300h.01M23 6v4h2.500l3.500 3V3l-3.500 3zM32 5.500a4 4 0 0 1 0 5M34.500 3.500a7 7 0 0 1 0 9"></path></svg>'
    app=lambda c,on=False:f'<span style="width:40px;height:40px;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:4px;border-radius:4px;background:{"$tint" if on else "transparent"}">{c}</span>'
    if W:
        logo='<svg width="22" height="22" viewBox="0 0 22 22" fill="$ink" aria-hidden="true"><path d="M1 1h9.500v9.500H1zM11.500 1H21v9.500h-9.500zM1 11.500h9.500V21H1zM11.500 11.500H21V21h-9.500z"></path></svg>'
        srch='<svg width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="$ink" stroke-width="1.600" stroke-linecap="round" aria-hidden="true"><circle cx="8.500" cy="8.500" r="5.500"></circle><path d="M13 13l4.500 4.500"></path></svg>'
        mail='<svg width="22" height="22" viewBox="0 0 22 22" fill="none" stroke="$ink" stroke-width="1.500" stroke-linejoin="round" aria-hidden="true"><path d="M2 4.500h18v13H2zM2 5l9 7 9-7"></path></svg>'
        shell=f'<div style="position:absolute;left:0;right:0;bottom:72px;height:48px;background:$bar;border-top:1px solid $winline;display:flex;align-items:center;justify-content:center;gap:4px">{app(logo)}{app(srch)}{app(mail,True)}<div style="position:absolute;right:14px;display:flex;align-items:center;gap:10px">{tray}{sig}<span style="font-size:12px;line-height:1.35;text-align:right">7:40 PM<br>12/31/2026</span></div></div>'
        menupos='right:104px;bottom:126px;width:210px';pb=140
    else:
        shell=f'<div style="height:32px;background:$bar;display:grid;grid-template-columns:1fr auto 1fr;align-items:center;padding:0 14px;font-size:13px;font-weight:600"><span aria-hidden="true" style="display:flex;gap:6px;align-items:center"><span style="width:28px;height:8px;border-radius:4px;background:$ink"></span><span style="width:8px;height:8px;border-radius:4px;background:$edge"></span></span><span>Dec 31  19:40</span><span style="display:flex;justify-content:flex-end;align-items:center;gap:8px">{tray}{sig}</span></div>'
        menupos='right:20px;top:38px;width:230px';pb=92
    CTRL=lambda t,w:f'<button type="button" {HOLD} aria-label="{{{{holdT}}}}" style="font-size:14px;min-width:{w}px;height:44px;border-radius:7px;border:1px solid $edge;border-bottom-width:{{{{keyB}}}};transform:translateY({{{{keyY}}}});background:$key;color:$ink;touch-action:none;user-select:none;padding:0 16px">{t}</button>'
    win(o,f"""<div style="width:1280px;height:760px;box-sizing:border-box;background:$desk;color:$ink;position:relative;overflow:hidden">{shell}
{IF('menu',f'<div role="menu" aria-label="Yapadoo" style="position:absolute;{menupos};box-sizing:border-box;background:$panel;border:1px solid $winline;border-radius:{8 if W else 12}px;padding:{4 if W else 6}px;z-index:3">{mn}</div>')}
<div style="position:absolute;left:290px;top:{60 if W else 82}px;width:700px;height:{450 if W else 480}px;box-sizing:border-box;background:$page;border:1px solid $winline;border-radius:{8 if W else 13}px;overflow:hidden">
{chrome(T('New message'),False)}{field('To','Nadia Rahman')}{field('Subject','Moving our call')}
<div style="padding:20px 22px;font-size:16px;line-height:1.6"><p style="margin:0 0 10px">Hi Nadia,</p><p style="margin:0">{{{{typed}}}}<span aria-hidden="true" style="display:inline-block;width:1.5px;height:19px;background:$ink;vertical-align:-4px;margin-left:1px"></span></p></div></div>
<div style="position:absolute;left:0;right:0;bottom:{pb}px;height:44px;display:flex;justify-content:center;align-items:center">
{IF('on',f'<div aria-label="Listening">{LISTEN()}</div>')}{IF('end',f'<div aria-label="Typing your words">{FINISH()}</div>')}{IF('short',msg('Keep holding while you talk'))}{IF('stop',msg('Canceled, nothing typed'))}{IF('lvl',pill(oo(34,'open')+'<span>You’re a Big Yapper now</span>'))}</div>
<div style="position:absolute;left:0;right:0;bottom:0;height:72px;background:$bar;border-top:1px solid $winline;display:flex;align-items:center;justify-content:center;gap:16px;font-size:14px">{CTRL(K,116)}<span style="width:280px">{{{{holdT}}}}</span>{IF('has',plain('Undo','onClick="{{undo}}"'))}</div></div>""",fix(JSS['Main']),'Main','Dictating',1280,760,0,0)

    # -- first run
    ft=lambda n,a,b:f'<div style="height:60px;border-top:1px solid $line;box-sizing:border-box;display:grid;grid-template-columns:1fr auto 1fr;align-items:center;padding:0 28px;flex:none;font-size:14px"><span>{a}</span><span style="color:$soft">Step {n} of 3</span><span style="display:flex;justify-content:flex-end">{b}</span></div>'
    bk=b2('Back','onClick="{{back}}"');H1=H
    act=lambda k,t:IF(k+'No',b2(t,'onClick="{{%s}}"'%k),'true')+IF(k+'Yes',f'<span role="status" style="font-size:14px;display:flex;gap:6px;align-items:center">{CHECK("one")}On</span>')
    if W: h2,p2,prm='Let Yapadoo hear you','Your voice never leaves this computer.',rw('Microphone','Hears you only while you hold the keys',act('mic','Turn on…'))
    else: h2,p2,prm='Two questions from your system','Your desktop asks these itself. Your voice never leaves this computer.',rw(f'Use {K} everywhere','So you can talk in any app',act('mic','Choose…'))+rw('Type in other apps','Optional. Without it, Yapadoo copies your words for you to paste.',act('acc','Turn On…'),True)
    js=fix(JSS['FirstRun']).replace('wait: !(s.mic && s.acc)','wait: !s.mic').replace('You can change the key in Settings.','You can change the keys in Settings.')
    win(o,f"""<div style="width:760px;height:560px;box-sizing:border-box;background:$page;color:$ink;overflow:hidden;display:flex;flex-direction:column">{chrome(T('Set up Yapadoo'))}
{IF('s1',f'''<div style="flex-grow:1;padding:24px 28px 0;box-sizing:border-box;min-height:0;display:flex;flex-direction:column"><div style="display:flex;justify-content:space-between;align-items:flex-start;gap:24px"><div><h1 style="{H1}">Which languages do you speak?</h1><p style="{P}">Picked from your computer’s settings. Only these are downloaded.</p></div><input type="search" aria-label="Search languages" placeholder="Search" value="{{{{q}}}}" onChange="{{{{search}}}}" style="{inp}width:180px"></div>
<div role="group" aria-label="Languages" style="display:grid;grid-template-columns:1fr 1fr;column-gap:36px;margin-top:14px;align-content:start"><sc-for list="{{{{langs}}}}" as="l" hint-placeholder-count="16"><button type="button" role="checkbox" aria-checked="{{{{l.on}}}}" onClick="{{{{l.pick}}}}" style="display:flex;align-items:center;gap:11px;height:40px;padding:0;border:0;border-bottom:1px solid $line;background:transparent;color:$ink;text-align:left">{BOX}<span style="font-size:14px;flex-grow:1">{{{{l.native}}}}</span><span style="font-size:12px;color:$soft">{{{{l.name}}}}</span></button></sc-for></div>{IF('none',f'<p style="{P}">No match. Check the spelling, or try the English name.</p>')}</div>'''+ft(1,'<span style="color:$soft">{{summary}}</span>',b1('Download','disabled="{{cant}}" onClick="{{start}}"')),'true')}
{IF('s2',f'''<div style="flex-grow:1;padding:24px 28px 0"><h1 style="{H1}">{h2}</h1><p style="{P}">{p2}</p>'''+card(prm,18)+'<div style="margin-top:28px;font-size:14px;color:$soft">{{dl}}</div><div role="progressbar" aria-label="Language download" aria-valuenow="{{now}}" style="height:4px;border-radius:2px;background:$line;margin-top:8px;overflow:hidden"><div style="height:4px;width:{{pct}};background:$accent"></div></div></div>'+ft(2,bk,b1('Continue','disabled="{{wait}}" onClick="{{next}}"')))}
{IF('s3',f'''<div style="flex-grow:1;padding:24px 28px 0"><h1 style="{H1}">Hold {{{{keyName}}}} and talk</h1><p style="{P}">{{{{tip}}}}</p><div style="margin-top:20px;border:1px solid $edge;border-radius:{R}px;height:150px;box-sizing:border-box;padding:12px 14px;font-size:16px;color:{{{{helloC}}}}">{{{{hello}}}}</div><div style="height:44px;margin-top:26px;display:flex;justify-content:center">{IF('on',LISTEN())}{IF('end',FINISH())}{IF('ask',keycap('Hold to talk','width:150px;height:40px;font-size:14px;touch-action:none;user-select:none',HOLD+' disabled="{{busy}}"'),'true')}</div>'''+'<button type="button" role="checkbox" aria-checked="{{keepH}}" onClick="{{keepHGo}}" style="display:flex;align-items:center;gap:10px;border:0;background:transparent;color:$ink;font-size:14px;height:32px;padding:0;margin-top:14px">'+BOX.replace('{{l.bd}}','{{hBd}}').replace('{{l.bg}}','{{hBg}}').replace('{{l.tick}}','{{hTick}}')+'Save my dictations on this computer, so I can find them later</button></div>'+ft(3,bk,b1('Done','disabled="{{notSaid}}" onClick="{{restart}}"')))}
</div>""",js,'FirstRun','First run',760,560,1360,0)

    # -- settings
    tabs=f'<sc-for list="{{{{tabs}}}}" as="t" hint-placeholder-count="5"><button type="button" onClick="{{{{t.go}}}}" aria-current="{{{{t.cur}}}}" style="position:relative;display:flex;align-items:center;gap:9px;text-align:left;font-size:14px;height:32px;padding:0 10px;border:0;border-radius:6px;margin-top:{{{{t.mt}}}};background:{{{{t.bg}}}};color:$ink">'+ICONS+'{{t.name}}</button></sc-for>'
    combo=f'<div style="position:relative;flex:none">{b2("{{look}}"+chr(32)+"<svg width=10 height=6 viewBox=\"0 0 10 6\" fill=none stroke=currentColor aria-hidden=true style=\"margin-left:10px\"><path d=\"M1 1l4 4 4-4\"></path></svg>","aria-haspopup=\"listbox\" aria-expanded=\"{{combo}}\" aria-label=\"Appearance\" onClick=\"{{drop}}\"","min-width:170px;display:flex;align-items:center;justify-content:space-between")}'+IF('combo',f'<div role="listbox" aria-label="Appearance" style="position:absolute;right:0;top:38px;width:190px;background:$panel;border:1px solid $winline;border-radius:{8 if W else 12}px;padding:4px;z-index:3"><sc-for list="{{{{looks}}}}" as="k" hint-placeholder-count="3"><button type="button" role="option" aria-selected="{{{{k.on}}}}" onClick="{{{{k.pick}}}}" class="wi" style="background:{{{{k.bg}}}}">{{{{k.name}}}}</button></sc-for></div>')+'</div>'
    loginT,trayT,trayD=('Start with Windows','Show in the taskbar corner','') if W else ('Start when I log in','Show in the top bar','GNOME needs the AppIndicator extension for this')
    dlg=lambda a,b,c,w,first,second:(f'<div style="position:absolute;inset:0;background:rgba(0,0,0,.4);display:flex;justify-content:center;align-items:center"><div role="{a}" aria-label="{b}" style="width:{w}px;background:$page;border:1px solid $winline;border-radius:11px;overflow:hidden"><div style="padding:22px 24px 18px">{c}</div><div style="display:grid;grid-template-columns:1fr 1fr;gap:8px;padding:0 24px 22px">{first+second if W else second+first}</div></div></div>')
    h2s='font-size:15px;font-weight:600;margin:0 0 8px'
    jset=fix(JSS['Settings']).replace("sheet: false, alert: false, pick","sheet: false, alert: false, combo: false, pick",1).replace("[k + 'Go']:","[k + 'T']: !off && s[k] ? 'On' : 'Off', [k + 'Go']:").replace("bg: is(name) ? '$tint' : 'transparent', go:","bg: is(name) ? '$tint' : 'transparent', bar: is(name) ? '$accent' : 'transparent', go:").replace("looks: [['Match my system', 'System']",f"look: {{ 'Match my system': '{'Use system setting' if W else 'Follow System'}' }}[s.look] || s.look, combo: s.combo, drop: () => this.setState({{ combo: !s.combo }}), looks: [['Match my system', '{'Use system setting' if W else 'Follow System'}']").replace("pick: set({ look: v })","pick: set({ look: v, combo: false })").replace("? '$seg'","? '$tint'").replace("go: set({ tab: name,","go: set({ combo: false, tab: name,")
    assert jset.count('combo')>=6 and "bar: is(name)" in jset
    body=f"""{IF('a',card(rw(loginT,'',tg('login',loginT))+rw(trayT,trayD,tg('bar',trayT))+rw('Play a sound when listening starts and stops','',tg('snd','Play sounds'))+rw('Levels','Level up as you dictate more words',tg('lv','Levels'),True))+f'<div style="position:relative;z-index:2;margin-top:16px;background:$group;border:1px solid $line;border-radius:10px">'+rw('Appearance','',combo,W)+('' if W else rw('Quit Yapadoo','Stops listening until you open it again',b2('Quit'),True))+'</div>','true')}
{IF('b',card('<sc-for list="{{langs}}" as="l" hint-placeholder-count="2">'+rw('{{l.native}}','{{l.sub}}',b2('Remove','onClick="{{l.drop}}" disabled="{{l.only}}"'),loop=True)+'</sc-for>'+rw('Detect which one I’m speaking','{{detNote}}',tg('det','Detect language'),True))+'<div style="display:flex;justify-content:flex-end;align-items:center;gap:12px;margin-top:14px">'+IF('gone','<span role="status" style="font-size:13px;color:$soft">{{goneT}}</span>'+plain('Undo','onClick="{{undo}}"','color:$ink;font-weight:500'))+b2(T('Add language')+'…','onClick="{{open}}"')+'</div>')}
{IF('c',card(f'<div role="radiogroup" aria-label="How to talk" style=""><sc-for list="{{{{modes}}}}" as="m" hint-placeholder-count="2"><button type="button" role="radio" aria-checked="{{{{m.on}}}}" onClick="{{{{m.pick}}}}" style="display:flex;align-items:center;gap:10px;width:100%;height:42px;padding:0 14px;border:0;background:transparent;color:$ink;text-align:left;font-size:14px"><span style="width:18px;height:18px;box-sizing:border-box;border-radius:9px;border:{{{{m.ring}}}};flex:none"></span>{{{{m.name}}}}</button></sc-for></div>')+card('<sc-for list="{{keys}}" as="y" hint-placeholder-count="3">'+rw('{{y.name}}','',b2('{{y.key}}','onClick="{{y.rec}}" onKeyDown="{{y.press}}" onBlur="{{y.blur}}" aria-label="{{y.label}}"','min-width:120px'),loop=True)+'</sc-for>'+rw('Cancel while talking','','<span style="font-size:14px;color:$soft">Esc</span>',True),16)+cap('A language’s own keys skip detection, which helps with short phrases. Press Delete to clear them.'+('' if W else ' Your desktop asks you to confirm any change.')))}
{IF('d','<p style="font-size:14px;line-height:1.45;color:$soft;margin:-6px 0 14px">Names and terms Yapadoo should listen for.</p>'+IF('some',card('<sc-for list="{{words}}" as="w" hint-placeholder-count="2">'+rw('{{w.word}}','',plain('Remove','onClick="{{w.drop}}" aria-label="{{w.label}}"'),loop=True).replace('border-bottom:1px solid $line','border-bottom:{{w.line}}')+'</sc-for>'),'true')+f'<div style="display:flex;gap:8px;margin-top:14px"><input type="text" aria-label="New word" placeholder="New word" value="{{{{draft}}}}" onChange="{{{{type}}}}" onKeyDown="{{{{enter}}}}" style="{inp}flex-grow:1;min-width:0">'+b1('Add','onClick="{{add}}" disabled="{{noDraft}}"')+'</div>')}
{IF('e',history(T))}
{IF('f',progress(T))}"""
    sheet=IF('sheet',dlg('dialog','Add a language',f'<h2 style="{h2s}">Add a language</h2><div style="height:236px;overflow-y:auto;scrollbar-width:thin;scrollbar-color:$edge transparent"><sc-for list="{{{{more}}}}" as="l" hint-placeholder-count="8"><button type="button" role="checkbox" aria-checked="{{{{l.on}}}}" onClick="{{{{l.pick}}}}" style="display:flex;align-items:center;gap:11px;width:100%;height:38px;padding:0 10px 0 0;border:0;border-bottom:1px solid $line;background:transparent;color:$ink;text-align:left">{BOX}<span style="font-size:14px;flex-grow:1">{{{{l.native}}}}</span><span style="font-size:12px;color:$soft">{{{{l.sub}}}}</span></button></sc-for></div>',420,b1('{{addT}}','onClick="{{addL}}" disabled="{{noPick}}"'),b2('Cancel','onClick="{{close}}"')))
    al=modals(T,W)
    scroll='overflow-y:auto;scrollbar-width:thin;scrollbar-color:$edge transparent'
    inner=f'{chrome("Yapadoo")}<div style="display:flex;flex-grow:1;min-height:0;border-top:1px solid $line"><nav aria-label="Settings" style="width:184px;box-sizing:border-box;background:$panel;border-right:1px solid $line;padding:14px 10px;display:flex;flex-direction:column;gap:2px;flex:none">{tabs}</nav><div style="flex-grow:1;min-width:0;padding:22px 26px;box-sizing:border-box;{scroll}"><h1 style="font-size:17px;font-weight:600;line-height:1.3;margin:0 0 16px">{{{{tab}}}}</h1>{body}</div></div>'
    win(o,f'<div style="width:760px;height:532px;box-sizing:border-box;background:$page;color:$ink;overflow:hidden;display:flex;flex-direction:column;position:relative">{inner}{sheet}{al}</div>',jset,'Settings','Settings',760,532,0,860)
    if W: jset=jset.replace('Copy Image','Copy image')
    B2=LAST
    win(o,B2,openAt(jset,'Progress'),'Home','Levels and stats',760,532,0,1800)
    win(o,B2,openAt(jset,'History'),'History','History',760,532,840,1800)

    # -- messages
    own=st('App run as administrator',msg('Windows blocks typing in this app',T('Copy text'))) if W else st('Typing not allowed',msg('Copied, press Ctrl + V to paste'))+st('Shortcut turned off',msg(f'{K} is off for Yapadoo','Choose…'))
    win(o,f"""<div style="width:760px;height:710px;box-sizing:border-box;background:$page;color:$ink;padding:30px 36px"><h1 style="{H};margin-bottom:12px">Listening icon and messages</h1>
{st('While you talk',LISTEN())}{st('Typing your words',FINISH())}{st('Canceled with Esc',msg('Canceled, nothing typed'))}{st('New level',pill(oo(34,'open')+'<span>You’re a Big Yapper now</span>'))}{st('No speech',msg('Didn’t hear anything'))}{st('Microphone blocked' if W else 'No microphone',msg('Microphone is off for Yapadoo' if W else 'No microphone found',T('Turn on…') if W else 'Sound Settings'))}{st('No text box selected',msg('No text box to type in',T('Copy text')))}{st('Download interrupted',msg('বাংলা download stopped',T('Try again')))}{st('Wrong language detected',msg('Typed in English','Redo in বাংলা'))}{own}
</div>""",'class Component extends DCLogic { renderVals() { return {}; } }','States','Listening icon and messages',760,710,840,860,False)
order=[n+d+'.dc.html' for d in('','Dark') for n in('Main','FirstRun','Settings','BarStates','Android','Home','History','AndroidApp','WinMain','WinFirstRun','WinSettings','WinStates','WinHome','WinHistory','LinMain','LinFirstRun','LinSettings','LinStates','LinHome','LinHistory')]
json.dump({"v":3,"createdOnFiles":{"v":1,"at":"2026-12-31T19:36:00Z"},"title":"Yapadoo app design","launch":{"view":"canvas"},"pages":[],"boards":{k:boards[k] for k in order},"order":order,
 "notes":{f'{k}{d}':{"x":x,"y":y,"text":f"{t}, {m}","kind":"title1","maxW":2120} for k,x,t in(("mac",0,"Mac and Android"),("win",2840,"Windows"),("lin",5240,"Linux")) for d,y,m in(("light",-300,"light"),("dark",2436,"dark"))},"designSystems":[]},open(OUT+'canvas.json','w'),indent=1)
