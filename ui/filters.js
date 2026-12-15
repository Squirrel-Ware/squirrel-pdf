// Calculate differences with exact integer arithmetic. The CPU path in
// workbench.js stays available on systems without a usable WebGL2 context.
export function diffGl(a, b, tolerance) {
  const c = document.createElement("canvas");
  c.width = a.width;
  c.height = a.height;
  const gl = c.getContext("webgl2", {
    alpha: true,
    antialias: false,
    preserveDrawingBuffer: false,
    premultipliedAlpha: false,
    powerPreference: "low-power",
  });
  if (!gl) return null;
  try {
    function shader(type, src) {
      const s = gl.createShader(type);
      gl.shaderSource(s, src);
      gl.compileShader(s);
      if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw Error("shader");
      return s;
    }
    const program = gl.createProgram();
    gl.attachShader(
      program,
      shader(
        gl.VERTEX_SHADER,
        `#version 300 es
    void main(){vec2 pos=vec2(gl_VertexID==1?3.:-1.,gl_VertexID==2?3.:-1.);gl_Position=vec4(pos,0.,1.);}`,
      ),
    );
    gl.attachShader(
      program,
      shader(
        gl.FRAGMENT_SHADER,
        `#version 300 es
    precision highp float;
    precision highp int;
    uniform highp usampler2D first;
    uniform highp usampler2D second;
    uniform int threshold;
    out vec4 result;
    void main(){
      ivec2 p=ivec2(gl_FragCoord.xy);
      ivec3 a=ivec3(texelFetch(first,p,0).rgb);
      ivec3 b=ivec3(texelFetch(second,p,0).rgb);
      ivec3 d=abs(a-b);
      int value=b.r+b.g+b.b;
      if(max(max(d.r,d.g),d.b)>threshold){
        result=vec4((a.r+a.g+a.b>value?vec3(0.,139.,117.):vec3(220.,35.,102.))/255.,1.);
      }else{
        result=vec4(vec3((154.+float(value)*.13)/255.),1.);
      }
    }`,
      ),
    );
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) return null;
    gl.useProgram(program);
    gl.disable(gl.DITHER);
    for (const [i, image] of [a, b].entries()) {
      gl.activeTexture(gl.TEXTURE0 + i);
      gl.bindTexture(gl.TEXTURE_2D, gl.createTexture());
      for (const field of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER])
        gl.texParameteri(gl.TEXTURE_2D, field, gl.NEAREST);
      gl.texImage2D(
        gl.TEXTURE_2D,
        0,
        gl.RGBA8UI,
        c.width,
        c.height,
        0,
        gl.RGBA_INTEGER,
        gl.UNSIGNED_BYTE,
        new Uint8Array(image.data.buffer),
      );
      gl.uniform1i(
        gl.getUniformLocation(program, i === 0 ? "first" : "second"),
        i,
      );
    }
    gl.uniform1i(gl.getUniformLocation(program, "threshold"), tolerance);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    const result = new Uint8Array(a.data.length);
    gl.readPixels(0, 0, c.width, c.height, gl.RGBA, gl.UNSIGNED_BYTE, result);
    if (
      gl.getError() !== gl.NO_ERROR ||
      gl.isContextLost() ||
      result[3] !== 255
    )
      return null;
    let changed = 0;
    for (let i = 0; i < result.length; i += 4)
      if (result[i] !== result[i + 1]) changed++;
    a.data.set(result);
    return changed;
  } catch {
    return null;
  } finally {
    gl.getExtension("WEBGL_lose_context")?.loseContext();
  }
}
