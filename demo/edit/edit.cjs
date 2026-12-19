// node demo/edit/edit.cjs [footage folder] [--force]
// Safe to run during normal desktop use. Only file inputs, never gdigrab.
const path = require('node:path');
const fs = require('node:fs');
const {execFileSync} = require('node:child_process');
const {createHash} = require('node:crypto');
const titles = require('./titles.cjs');
const root = path.resolve(process.argv.slice(2).find(x => !x.startsWith('--')) || 'D:/PinGleamFootage');
const out = path.join(root,'edit');
const work = path.join(out,'work');
const review = path.join(out,'review');
const force = process.argv.includes('--force');
for (const folder of [out, work, review, path.join(out,'stills'), path.join(out,'loops')])
  fs.mkdirSync(folder,{recursive:true});
const fps = 30;
const files = {A1:'A1-take2', A2:'A2-take2', B1:'B1-take3', B2:'B2-take3', B3:'B3-take2',
  D1:'D1-take3', D2:'D2-take2', E1:'E1-take4', E2:'E2-take1',
  local:'C1-screen-take3', capture:'C1-capture-take3', share:'C2-screen-take2', receiver:'C2-receiver-take2'};
const input = key => path.join(root,files[key]+(key === 'receiver' ? '.webm' : '.mp4'));
const stat = file => fs.statSync(file);
const ff = (...args) => execFileSync('ffmpeg',['-y','-nostdin','-hide_banner','-loglevel','error',
  '-filter_complex_threads','3',...args.map(String)], {stdio:'inherit',windowsHide:true});
const probe = file => JSON.parse(execFileSync('ffprobe',['-v','error','-show_streams','-show_format',
  '-of','json',file],{windowsHide:true}));
// Framing is measured on the approved 2560x1600 sources. x,y,w,h in pixels.
// Keep locked crops during pointer motion and cut closer on the next action.
const board = [416,346,1728,972], pick = [352,286,1888,1062], notes = [126,308,1760,990];
const flyout = [1836,1158,656,368], editor = [1460,488,640,360];
const phone = [458,118,1032,1360], phoneBoard = [1458,322,680,896];
const text = {A1:'Notes keep falling behind your slides.', A2:'Pick any window.', B1:'Fade it.',
  B2:'Click right through it.', B3:'Hold to peek.', D1:'It remembers your apps.',
  D2:'Your shortcuts.', E2:'One shortcut puts everything back.'};
function clip(src, at, span, duration, box=board, caption=text[src], extra={}) {
  return {src,at,span,duration,box,caption,...extra};
}
// Source slide changes at 5.867/9.817 vs 5.850/9.833 (C1) and
// 5.883/9.833 vs 6.038/10.000 (C2). Match on the first change.
function comparison(meeting, at, span, duration, graphic=false) {
  return {split:meeting?'meeting':'recording', at, span, duration, graphic,
    src:meeting?'share':'local', other:meeting?'receiver':'capture',
    offset:meeting ? .16 : -.01667, label:meeting?'What the meeting sees':'What the recording sees'};
}
const end = {end:true,duration:3};
const trailer = [
  clip('A1',2.6,5.7,4.8,notes),
  clip('A2',1.95,7,5.8,pick),
  clip('B1',3.5,5.2,4.5),
  clip('B2',1.7,7,5.6),
  comparison(false,4.4,6.6,6.6),
  comparison(true,7.35,5.4,5.4),
  clip('B3',2.45,4,3.8),
  clip('D1',2.95,7,5.8),
  // Between the tray tooltip fading out and the flyout closing on click.
  clip('D2',7.34,.67,1.7,flyout,text.D2,{top:true}),
  clip('D2',9.6,3.18,2.9,editor,text.D2,{top:true}),
  clip('D2',16.9,2.4,2.2,[1916,1248,496,278],null),
  clip('E2',2.45,3.3,3.3),end
];
const short = [
  clip('A1',2.6,3,3,phone,'Your notes fall behind<br>the slides.'),
  clip('A2',2.08,6.1,5,phone,'Pin any open window.'),
  clip('B1',4.16,2.85,2.4,phoneBoard),
  clip('B2',3.75,4.55,3.6,phone),
  comparison(false,3.35,9,9),
  clip('B3',2.6,3.5,2.4,phone),
  clip('E2',3.1,2.1,1.6,phone,'Unpin everything.'),end
];
const loops = {
  pick:[clip('A2',1.95,7.45,7.4,pick,null)],
  'opacity-click-through':[clip('B1',3.65,4,3.5,board,null),clip('B2',1.9,6.6,5.7,board,null)],
  'off-record':[comparison(false,3.9,7.9,7.9,true)],
  peek:[clip('B3',1.25,6.4,6.4,board,null)]
};
// Clean, uncaptioned Store source images except for the two genuine comparison labels.
const stills = [
  clip('A2',5.96,0,0,pick,null),
  clip('B1',6.55,0,0,board,null),
  clip('B2',5.95,0,0,board,null),
  comparison(false,7,0,0,true),
  clip('D1',4.45,0,0,board,null),
  clip('D2',12.54,0,0,[314,288,1920,1080],null),
  clip('E1',9.7,0,0,flyout,null)
];
const jobs=[], products=[];
function schedule(name, list, vertical=false, still=false) {
  const w = vertical?1080:1920, h = vertical?1920:1080;
  const frames = list.map((part,i)=>{
    const job = {...part,w,h,vertical,still,frames:Math.round(part.duration*fps)};
    const stamp = [job.src, job.other].filter(Boolean).map(s=>[input(s),stat(input(s)).mtimeMs]);
    const key = createHash('sha256').update(JSON.stringify([job,stamp,version])).digest('hex').slice(0,16);
    job.png = path.join(work,key+'-title.png');
    job.file = path.join(work,key+(still?'.png':'.mp4'));
    jobs.push(job);
    return job;
  });
  products.push({name,list:frames,w,h,still,loop:name.startsWith('loops/')});
}
const version = [__filename,require.resolve('./titles.cjs'),path.join(__dirname,'../../brand/final/icon.svg'),
  ...['syne','plus-jakarta-sans'].map(f=>path.join(__dirname,'../../site/fonts/'+f+'-latin.woff2'))]
  .map(f=>stat(f).mtimeMs);
schedule('trailer-16x9',trailer);
schedule('short-9x16',short,true);
for(const [name,list] of Object.entries(loops)) schedule('loops/'+name,list);
for(const part of stills) schedule('stills/'+(part.split?'C1-split':part.src),[part],false,true);

const encode = ['-an','-c:v','libx264','-threads','6','-profile:v','high','-preset','veryfast','-crf','15',
  '-pix_fmt','yuv420p','-video_track_timescale','30000','-movflags','+faststart'];
function render(job) {
  const {w,h,vertical,split,graphic,still,span,duration} = job;
  const argv=[], graph=[];
  function source(name,at,box,width,height,id) {
    const index = argv.filter(x=>x==='-i').length;
    const vfr = name==='receiver';
    argv.push('-threads','3',...vfr?[]:['-ss',at],'-i',input(name));
    const normal = vfr ? 'fps=30,trim=start='+at+',' : '';
    const timing = still?'':',setpts=(PTS-STARTPTS)*'+duration+'/'+span+',fps=30';
    const [x,y,cw,ch] = box;
    graph.push('['+index+':v]'+normal+'crop='+[cw,ch,x,y].join(':')+timing+
      ',scale='+width+':'+height+':flags=lanczos,setsar=1,format=yuv420p['+id+']');
  }
  if (job.end) {
    argv.push('-loop','1','-framerate',fps,'-i',job.png);
    graph.push('[0:v]format=yuv420p[base]');
  } else if (split) {
    const box = vertical ? [450,448,1040,728] : graphic ? [450,316,1040,1040]
      : split==='meeting' ? [478,380,994,834] : [450,354,1040,872];
    const [width,height] = vertical?[1080,756]:graphic?[958,958]:[958,804];
    source(job.src,job.at,box,width,height,'a');
    source(job.other,job.at+job.offset,box,width,height,'b');
    const layout = vertical?'0_0|0_840':'0_0|962_0';
    graph.push('[a][b]xstack=inputs=2:layout='+layout+':fill=0x0b0f19,pad='+w+':'+h+':0:'+
      (vertical?84:92)+':color=0x0b0f19[base]');
  } else {
    source(job.src,job.at,job.box,w,vertical?1424:h,'shot');
    graph.push('[shot]pad='+w+':'+h+':0:(oh-ih)/2:color=0x080b14[base]');
  }
  let final='base';
  if (split || job.caption) {
    const index = argv.filter(x=>x==='-i').length;
    argv.push('-i',job.png);
    graph.push('[base]['+index+':v]overlay=0:0:format=yuv420[caption]');
    final='caption';
  }
  const target = job.file.replace(/(\.\w+)$/,'.tmp$1');
  ff(...argv,'-filter_complex',graph.join(';'),'-map','['+final+']',
    ...still?['-frames:v',1,'-update',1]:['-frames:v',job.frames,...encode],target);
  if (!still && +probe(target).streams[0].nb_frames !== job.frames) throw Error('Incomplete segment '+job.src);
  fs.renameSync(target,job.file);
}
function gif(file) {
  const dest=file.replace('.mp4','.gif');
  for(const [rate,colors] of [[15,256],[12,224],[10,192],[8,128]]) {
    ff('-i',file,'-filter_complex','fps='+rate+',split[a][b];[a]palettegen=reserve_transparent=0:max_colors='+
      colors+'[p];[b][p]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle','-loop','0',dest);
    if(stat(dest).size<8000000) return dest;
  }
  throw Error(dest+' exceeds GIF limit');
}
const inventory=[];
function inspect(file,width,height,seconds) {
  const {streams,format}=probe(file), v=streams[0], video=file.endsWith('.mp4');
  if (streams.length!==1 || v.width!==width || v.height!==height) throw Error('Wrong size or audio: '+file);
  if (seconds && Math.abs(+format.duration-seconds)>.2) throw Error('Wrong duration: '+file);
  if (video) {
    const bytes=fs.readFileSync(file);
    if(v.profile!=='High'||v.pix_fmt!=='yuv420p'||v.avg_frame_rate!=='30/1'||bytes.indexOf('moov')>bytes.indexOf('mdat'))
      throw Error('Encoding check: '+file);
  }
  if(file.includes('loops') && stat(file).size>=8000000) throw Error('Loop size: '+file);
  const row={path:path.relative(out,file),seconds:seconds?+format.duration:null,bytes:stat(file).size,width,height};
  inventory.push(row);
  console.log(row.path,row.seconds,row.bytes);
  if(!seconds) return;
  const count=Math.ceil(seconds/2), cols=Math.min(4,count), rows=Math.ceil(count/cols);
  const size=height>width?'248:-2':'440:-2';
  const sheet=path.join(review,path.basename(file)+'.jpg');
  ff('-i',file,'-vf','fps='+count+'/'+seconds+',scale='+size+',tile='+cols+'x'+rows+
    ':padding=3:color=0x111111','-frames:v',1,'-q:v',2,'-update',1,sheet);
}
function join(product) {
  const {name,list,w,h,loop,still}=product;
  const dest=path.join(out,name+(still?'.png':'.mp4'));
  if(still) {
    fs.copyFileSync(list[0].file,dest);
    return inspect(dest,w,h,0);
  }
  const manifest=path.join(work,'join.txt');
  fs.writeFileSync(manifest,list.map(job=>'file '+path.basename(job.file)).join('\n')+'\n');
  ff('-f','concat','-i',manifest,...loop?['-vf','scale=1280:720:flags=lanczos',...encode]:
    ['-an','-c:v','copy','-movflags','+faststart'],dest);
  const duration=list.reduce((sum,p)=>sum+p.frames,0)/fps;
  inspect(dest,loop?1280:w,loop?720:h,duration);
  if(loop) inspect(gif(dest),1280,720,duration);
}
async function main() {
  const pending=jobs.filter(j=>force || !fs.existsSync(j.file));
  await titles(pending.filter(j=>j.end||j.split||j.caption));
  for(const product of products) {
    for(const job of product.list) if(pending.includes(job)) {
      console.log('Rendering',product.name,job.src||'end');
      render(job);
    }
    join(product);
  }
  const poster=path.join(out,'poster.png');
  ff('-ss',8.1,'-i',path.join(out,'trailer-16x9.mp4'),'-frames:v',1,'-update',1,poster);
  inspect(poster,1920,1080,0);
  const photos=inventory.filter(x=>!x.seconds).map(p=>path.join(out,p.path));
  ff(...photos.flatMap(p=>['-i',p]),'-filter_complex',photos.map((_,i)=>'['+i+':v]scale=512:288[p'+i+']').join(';')+
    ';'+photos.map((_,i)=>'[p'+i+']').join('')+'xstack=inputs=8:layout=0_0|512_0|1024_0|1536_0|0_288|512_288|1024_288|1536_288',
    '-frames:v',1,'-q:v',2,'-update',1,path.join(review,'stills-and-poster.jpg'));
  fs.writeFileSync(path.join(out,'inventory.json'),JSON.stringify(inventory,null,2));
}
main().catch(e=>{ console.error(e); process.exitCode=1; });
