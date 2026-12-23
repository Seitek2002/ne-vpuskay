'use strict';
/* Тонкая обёртка над WebGL2: экран малого разрешения («большие пиксели»), слои света, фигуры, финальная обработка. */
var NV = globalThis.NV = globalThis.NV || {};
(() => {
  const VS = `#version 300 es
in vec2 p; uniform vec4 R; uniform vec2 V; uniform vec4 U; out vec2 uv; out vec2 q;
void main(){ q=p; uv=mix(U.xy,U.zw,p); vec2 s=(R.xy+p*R.zw)/V*2.-1.; gl_Position=vec4(s.x,-s.y,0.,1.); }`;
  const HD = `#version 300 es
precision highp float; precision highp int; in vec2 uv; in vec2 q; out vec4 o;
vec3 dec(vec3 c){ return pow(c,vec3(2.2))*2.; }
vec3 enc(vec3 l){ return pow(clamp(l*.25,0.,1.),vec3(1./2.2)); }
float h(vec2 p){ p=fract(p*vec2(123.34,345.45)); p+=dot(p,p+34.345); return fract(p.x*p.y); }
float n(vec2 p){ vec2 i=floor(p),f=fract(p); f=f*f*(3.-2.*f); return mix(mix(h(i),h(i+vec2(1,0)),f.x),mix(h(i+vec2(0,1)),h(i+vec2(1,1)),f.x),f.y); }
`;
  const FS = {
    // коридор, створки, кабина: сумма слоёв света
    lay: HD + `uniform sampler2D a,b,c,d; uniform vec3 K[4]; uniform float al,T,rain,dust; uniform vec2 S;
void main(){ vec4 A=texture(a,uv); float cov=mix(1.,A.a,al); if(cov<.004) discard; vec3 L=dec(A.rgb)*K[0]+dec(texture(b,uv).rgb)*K[1]+dec(texture(c,uv).rgb)*K[2]+dec(texture(d,uv).rgb)*K[3];
 if(rain>0.){ vec3 w=dec(texture(c,uv).rgb); float lum=dot(w,vec3(.33)); vec2 g=vec2(uv.x*S.x*.5+uv.y*9.,uv.y*S.y*.055-T*3.2); float r=smoothstep(.93,1.,n(g*vec2(1.9,.9)+vec2(0.,floor(uv.x*S.x*.5)*7.))); L+=r*rain*smoothstep(.05,.4,lum)*vec3(.35,.45,.6)*step(uv.y,.62); }
 if(dust>0.){ float s=0.; for(int i=0;i<3;i++){ float f=float(i); vec2 g=uv*S/(26.+f*17.)+vec2(sin(T*.13+f*2.)*.8+T*.03,-T*.05*(1.+f*.4)+f*5.3); vec2 c2=floor(g); vec2 r=vec2(h(c2+f),h(c2+f+7.7)); float dd=length((fract(g)-.2-r*.6)*(26.+f*17.)); s+=smoothstep(1.1,.2,dd)*(.4+.6*sin(T*.7+r.x*40.)); } L+=max(s,0.)*dust*(dot(L,vec3(.33))*.9+.012); }
 o=vec4(enc(L)*cov,cov); }`,
    // фигура: свет трёх направлений, светящиеся глаза, вырез под заплатку, растворение
    spr: HD + `uniform sampler2D a,b; uniform vec3 Lt,Lb,Lf,amb,fog; uniform float alpha,dis,gain,T,wob; uniform vec4 hole; uniform vec2 sz; uniform vec3 flash;
void main(){ vec2 u=uv; if(wob>0.) u.x+=sin(q.y*18.+T*7.)*wob; if(hole.z>hole.x){ vec2 f=q*sz; if(f.x>hole.x&&f.y>hole.y&&f.x<hole.z&&f.y<hole.w) discard; }
 vec4 A=texture(a,u); vec3 r=texture(b,u).rgb; float al=A.a*alpha; if(dis>0.){ vec2 c=floor(gl_FragCoord.xy); al*=smoothstep(0.,.12,n(c*.16)*.75+h(c)*.25-dis*1.12+.06); } if(al<.01) discard;
 vec3 c=pow(A.rgb,vec3(2.2)); float em=smoothstep(.93,.985,min(r.r,min(r.g,r.b))); vec3 L=amb+1.7*(Lt*r.r+Lb*r.g+Lf*r.b); vec3 col=c*L*gain; col=mix(col,c*2.6*max(gain,.6),em); col=col*fog.x+flash*c; o=vec4(enc(col)*al,al); }`,
    // отражение фигуры в мокром полу (m — маска пола коридора)
    ref: HD + `uniform sampler2D a,b,m; uniform vec3 Lt,Lb,Lf,amb,fog; uniform float alpha,T,gain; uniform vec4 M; uniform vec2 V;
void main(){ vec2 sp=vec2(gl_FragCoord.x,V.y-gl_FragCoord.y); vec2 mu=(sp-M.xy)/M.zw; if(mu.x<0.||mu.y<0.||mu.x>1.||mu.y>1.) discard; float w=texture(m,mu).r; float rip=(n(sp*vec2(.22,.5)+T*.4)-.5); vec2 u=uv; u.x+=rip*.012*(1.+q.y*3.); vec4 A=texture(a,u,1.2); vec3 r=texture(b,u,1.2).rgb;
 float k=clamp(w*2.6,0.,.85)*(1.-smoothstep(.0,.72,q.y))*(.75+.5*rip); float al=A.a*alpha*k; if(al<.01) discard; vec3 c=pow(A.rgb,vec3(2.2))*(amb+1.7*(Lt*r.r+Lb*r.g+Lf*r.b))*gain*fog.x; o=vec4(enc(c)*al,al); }`,
    // обычная картинка (надписи, стекло, портреты) с умножением на свет
    tex: HD + `uniform sampler2D a; uniform vec4 mul; uniform float glow;
void main(){ vec4 A=texture(a,uv); if(A.a<.004) discard; vec3 c=pow(A.rgb,vec3(2.2))*mul.rgb; o=vec4(enc(c)*A.a*mul.a*(1.-glow),A.a*mul.a*(1.-glow))+vec4(enc(c)*A.a*mul.a*glow,0.); }`,
    // заливка: kind 0 — цвет, 1 — мягкое пятно света, 2 — шахта между этажами, 3 — тень под ногами
    fill: HD + `uniform vec4 col; uniform float kind,T,sd;
void main(){ if(kind<.5){ o=vec4(enc(col.rgb)*col.a,col.a); return; } if(kind<1.5){ float d=length(q-.5)*2.; float g=pow(max(0.,1.-d),2.2); o=vec4(enc(col.rgb*g)*col.a,0.); return; }
 if(kind<2.5){ vec2 s=q*vec2(304.,sd); float g=n(s*.09+3.)*.6+n(s*.4)*.4; float br=step(.93,fract(s.y/13.))+step(.95,fract(s.x/29.+floor(s.y/13.)*.5)); float e=smoothstep(0.,14.,s.y)*smoothstep(0.,14.,sd-s.y); vec3 c=vec3(.020,.019,.017)*(.4+g)*(1.-.6*min(br,1.)); float cb=smoothstep(3.,1.5,abs(s.x-52.-sin(s.y*.03)*3.))+smoothstep(2.,1.,abs(s.x-60.)); c*=1.-.7*min(cb,1.); c*=.35+.65*e; o=vec4(enc(c*col.rgb),1.); return; }
 float d=length((q-.5)*2.); float g=smoothstep(1.,.1,d)*col.a; o=vec4(0.,0.,0.,g); }`,
  };
  const POST = HD + `uniform sampler2D a; uniform vec2 V; uniform vec2 C; uniform float expo,T,vig,ca,red,fade,gray,white,grain;
vec3 tex(vec2 u){ vec2 p=u*V; vec2 i=floor(p)+.5; vec2 f=p-i; vec2 w=fwidth(p); vec2 s=clamp(f/max(w,1e-4)+0.,-.5,.5); vec2 e=sign(f)*max(abs(f)-(.5-w*.5),0.)/max(w,1e-4); return texture(a,(i+e)/V).rgb; }
vec3 tone(vec3 e,vec2 px){ vec3 L=pow(e,vec3(2.2))*4.*expo; float g=dot(L,vec3(.3,.59,.11)); L=g+(L-g)*(.9-gray*.8); L*=mix(vec3(1.),vec3(1.6,.42,.32),red); vec3 c=1.-exp(-L*1.75); c=pow(c,vec3(1./2.2)); c=max(c-.03,0.)*1.055; c=mix(c,c*c*(3.-2.*c),.22);
 vec2 u=(px+.5)/V-.5; c*=1.-vig*smoothstep(.22,.82,length(u*vec2(1.,.92)));
 float b=0.; vec2 m=mod(px,4.); float x=m.x,y=m.y; int i=int(x)+int(y)*4; int B[16]=int[16](0,8,2,10,12,4,14,6,3,11,1,9,15,7,13,5); b=float(B[i])/16.-.47; c+=(h(px+fract(T)*91.)-.5)*grain; c=floor(c*36.+b*.72+.5)/36.; return c; }
void main(){ vec2 u=vec2(uv.x,1.-uv.y); vec2 p=u*V; vec2 px=floor(p); vec2 w=fwidth(p); vec2 f=p-px-.5; vec2 e=clamp((f)/max(w,vec2(1e-4)),-.5,.5);
 vec2 st=vec2(1.)/V; vec2 b0=(px+.5)/V; vec3 c; vec2 d=(b0-.5)*ca/V.x;
 if(ca>.05){ c=tone(vec3(texture(a,b0+d*V.x*.02).r,texture(a,b0).g,texture(a,b0-d*V.x*.02).b),px); } else c=tone(texture(a,b0).rgb,px);
 // мягкий край большого пикселя (без лесенки при нецелом масштабе)
 vec2 ed=smoothstep(vec2(.5)-w*.75,vec2(.5),abs(f)); if(max(ed.x,ed.y)>.01){ vec2 sx=vec2(sign(f.x),0.),sy=vec2(0.,sign(f.y)); if(ed.x>ed.y) c=mix(c,tone(texture(a,b0+sx*st).rgb,px+sx),ed.x*.5); else c=mix(c,tone(texture(a,b0+sy*st).rgb,px+sy),ed.y*.5); }
 c=mix(c,vec3(1.,.96,.9),white); c*=1.-fade; o=vec4(c,1.); }`;
  class GL {
    constructor(cv) {
      this.cv = cv; const g = this.g = cv.getContext('webgl2', { alpha: false, antialias: false, depth: false, stencil: false, powerPreference: 'high-performance', preserveDrawingBuffer: false }); if (!g) throw new Error('webgl2'); this.V = [640, 360]; this.init();
    }
    init() {
      const g = this.g; this.P = {}; for (const k in FS) this.P[k] = this.prog(VS, FS[k]); this.P.post = this.prog(VS, POST);
      const vb = g.createBuffer(); g.bindBuffer(g.ARRAY_BUFFER, vb); g.bufferData(g.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), g.STATIC_DRAW); g.enableVertexAttribArray(0); g.vertexAttribPointer(0, 2, g.FLOAT, false, 0, 0);
      this.black = this.tex(1, 1, new Uint8Array([0, 0, 0, 255])); g.enable(g.BLEND); g.blendFunc(g.ONE, g.ONE_MINUS_SRC_ALPHA); this.fbo = g.createFramebuffer(); this.ft = null; this.resize(this.V[0], this.V[1], true);
    }
    prog(v, f) { const g = this.g; const sh = (t, s) => { const o = g.createShader(t); g.shaderSource(o, s); g.compileShader(o); if (!g.getShaderParameter(o, g.COMPILE_STATUS) && !g.isContextLost()) throw new Error('шейдер: ' + g.getShaderInfoLog(o)); return o; };
      const p = g.createProgram(); g.attachShader(p, sh(g.VERTEX_SHADER, v)); g.attachShader(p, sh(g.FRAGMENT_SHADER, f)); g.bindAttribLocation(p, 0, 'p'); g.linkProgram(p); if (!g.getProgramParameter(p, g.LINK_STATUS) && !g.isContextLost()) throw new Error('шейдер: ' + g.getProgramInfoLog(p));
      const u = {}; const n = g.getProgramParameter(p, g.ACTIVE_UNIFORMS); for (let i = 0; i < n; i++) { const a = g.getActiveUniform(p, i); const nm = a.name.replace('[0]', ''); u[nm] = { l: g.getUniformLocation(p, a.name), t: a.type }; } return { p, u }; }
    tex(w, h, data) { const g = this.g, t = g.createTexture(); g.bindTexture(g.TEXTURE_2D, t); g.texImage2D(g.TEXTURE_2D, 0, g.RGBA, w, h, 0, g.RGBA, g.UNSIGNED_BYTE, data || null); this.par(false, false); return t; }
    par(mip, lin = true) { const g = this.g, T = g.TEXTURE_2D; g.texParameteri(T, g.TEXTURE_WRAP_S, g.CLAMP_TO_EDGE); g.texParameteri(T, g.TEXTURE_WRAP_T, g.CLAMP_TO_EDGE); g.texParameteri(T, g.TEXTURE_MAG_FILTER, lin ? g.LINEAR : g.NEAREST); g.texParameteri(T, g.TEXTURE_MIN_FILTER, mip ? g.LINEAR_MIPMAP_LINEAR : lin ? g.LINEAR : g.NEAREST); if (mip) g.texParameterf(T, g.TEXTURE_MAX_LOD, 3); }
    img(im, mip, lin = true) { const g = this.g, t = g.createTexture(); g.bindTexture(g.TEXTURE_2D, t); g.pixelStorei(g.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false); g.pixelStorei(g.UNPACK_COLORSPACE_CONVERSION_WEBGL, g.NONE); g.texImage2D(g.TEXTURE_2D, 0, g.RGBA, g.RGBA, g.UNSIGNED_BYTE, im); if (mip) g.generateMipmap(g.TEXTURE_2D); this.par(mip, lin); return t; }
    upd(t, im) { const g = this.g; g.bindTexture(g.TEXTURE_2D, t); g.texImage2D(g.TEXTURE_2D, 0, g.RGBA, g.RGBA, g.UNSIGNED_BYTE, im); this.par(false, false); }
    resize(w, h, force) { if (!force && w === this.V[0] && h === this.V[1]) return; const g = this.g; this.V = [w, h]; if (this.ft) g.deleteTexture(this.ft); const t = this.ft = g.createTexture(); g.bindTexture(g.TEXTURE_2D, t); g.texStorage2D(g.TEXTURE_2D, 1, g.RGB10_A2, w, h); this.par(false, false); g.bindFramebuffer(g.FRAMEBUFFER, this.fbo); g.framebufferTexture2D(g.FRAMEBUFFER, g.COLOR_ATTACHMENT0, g.TEXTURE_2D, t, 0); }
    begin() { const g = this.g; g.bindFramebuffer(g.FRAMEBUFFER, this.fbo); g.viewport(0, 0, this.V[0], this.V[1]); g.disable(g.SCISSOR_TEST); g.clearColor(0, 0, 0, 1); g.clear(g.COLOR_BUFFER_BIT); g.enable(g.BLEND); this.cur = null; }
    clip(x, y, w, h) { const g = this.g; if (x === undefined) { g.disable(g.SCISSOR_TEST); return; } g.enable(g.SCISSOR_TEST); g.scissor(Math.round(x), Math.round(this.V[1] - y - h), Math.max(0, Math.round(w)), Math.max(0, Math.round(h))); }
    draw(name, rect, uv, un, texs) { const g = this.g, P = this.P[name]; if (this.cur !== P) { g.useProgram(P.p); this.cur = P; } const s = (k, v) => { const u = P.u[k]; if (!u || v === undefined) return; switch (u.t) { case g.FLOAT: g.uniform1f(u.l, v); break; case g.FLOAT_VEC2: g.uniform2fv(u.l, v); break; case g.FLOAT_VEC3: g.uniform3fv(u.l, v); break; case g.FLOAT_VEC4: g.uniform4fv(u.l, v); break; default: g.uniform1i(u.l, v); } };
      s('R', rect); s('V', this.V); s('U', uv || [0, 0, 1, 1]); for (const k in un) s(k, un[k]); let i = 0; for (const k in texs) { g.activeTexture(g.TEXTURE0 + i); g.bindTexture(g.TEXTURE_2D, texs[k] || this.black); s(k, i++); } g.drawArrays(g.TRIANGLE_STRIP, 0, 4); }
    end(un) { const g = this.g; g.bindFramebuffer(g.FRAMEBUFFER, null); g.disable(g.SCISSOR_TEST); g.disable(g.BLEND); g.viewport(0, 0, this.cv.width, this.cv.height); this.cur = null; const v = this.V; const P = this.P.post; g.useProgram(P.p); this.cur = P; this.draw('post', [0, 0, v[0], v[1]], [0, 0, 1, 1], un, { a: this.ft }); }
    drop(t) { if (t) this.g.deleteTexture(t); }
  }
  NV.GL = GL;
})();
