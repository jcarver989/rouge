from functools import lru_cache
from math import sin

import skia as sk

import design as d
from design import col, ease, line, mix, paint, pop, push, smooth

from .art import WHITE, picture, plate, rect, shade, travel


@lru_cache(1)
def frosted():
    im = plate("light.jpg")
    surface = sk.Surface(im.width(), im.height())
    blur = sk.ImageFilters.Blur(4.3, 4.3, sk.TileMode.kClamp)
    surface.getCanvas().drawImage(im, 0, 0, d.sample, sk.Paint(ImageFilter=blur))
    return surface.makeImageSnapshot()


@lru_cache(1)
def lens():
    return sk.RuntimeEffect.MakeForShader("""
        uniform shader photo;
        uniform shader soft;
        uniform float2 center;
        uniform float lengthX;
        uniform float time;

        half4 main(float2 xy) {
            float2 p = xy - center;
            float2 q = p - float2(clamp(p.x, -lengthX, lengthX), 0.0);
            float r = length(q);
            float2 normal = q / max(r, 0.001);
            float d = 174.0 - r;
            half3 base = photo.eval(xy).rgb;
            float fall = length(q - float2(-3,24)) - 174.0;
            base *= 1.0 - 0.39 * smoothstep(74.0, -24.0, fall);
            if (d < -1.0) return half4(base, 1.0);
            float rim = 1.0 - smoothstep(0.0, 56.0, d);
            float2 delta = normal * (139.0*rim*rim + 26.0*rim) + p*0.044;
            float2 src = xy - delta;
            float2 split = normal * rim * 5.0;
            half3 sampleColor = half3(soft.eval(src + split).r, soft.eval(src).g, soft.eval(src - split).b);
            float f = sin(time * 2.1 + p.x * 0.005);
            half3 tint = mix(half3(0.35,0.48,0.67), half3(0.99,0.92,1.0), 0.46 - p.y*0.0027);
            half3 glass = sampleColor * (0.52 + 0.25 * rim) + tint * (0.16 + 0.04*rim);
            float n = dot(normal, normalize(float2(f * 0.8 - 0.48,-0.86)));
            float fresnel = exp(-max(d,0.0)*0.39);
            float spec = pow(abs(n), 10.0);
            float glint = exp(-abs(p.x - 495.0*f)*0.016);
            glass += (0.23 + 0.52*spec + 0.48*glint) * fresnel;
            glass += (0.23 * spec + 0.12*glint)*rim;
            glass += 0.10 * smoothstep(0.53, 1.0, n) * (1.0 - smoothstep(0.0, 114.0, d));
            return half4(mix(base,glass,smoothstep(-0.85,0.85,d)),1.0);
        }
    """)


def transport(u):
    q = travel(u, 0, 1.1)
    w = mix(374 * 5.62 * 2400 / 1250, 2350 - 240 * travel(u, 0, 3), q)
    x = mix(960 - (187 + 258 * 374 / 1250) * 5.62, -312 + 231 * smooth(u, 0, 3), q)
    y = mix(
        540 - (179.5 + 150 * 359 / 1200) * 5.62,
        364 - w * 0.347 + 89 * smooth(u, 0, 3),
        q,
    )
    picture("light.jpg", x, y, w)
    mx = 960 + 384 * (1 - ease(u, -0.31, 2.54)) - 103 * sin(u * 2.27)
    my = 480 - 108 * sin(u * 2.11)
    width = 392.0 * travel(u, -0.2, 1.16)
    photo = plate("light.jpg")
    transform = sk.Matrix.Translate(x, y)
    transform.preScale(w / photo.width(), w / photo.width())
    shader = sk.RuntimeShaderBuilder(lens())
    shader.setChild("photo", photo.makeShader(d.sample, transform))
    shader.setChild("soft", frosted().makeShader(d.sample, transform))
    shader.setUniform("center", (mx, my))
    shader.setUniform("lengthX", width)
    shader.setUniform("time", float(u))
    d.C.drawRect(
        rect(mx - width - 262, my - 253, 2 * width + 524, 530),
        sk.Paint(Shader=shader.makeShader()),
    )
    push(mx, my)
    for sign in (-1, 1):
        push(sign * width * 0.84, 0, smooth(u, 0.44, 1.12))
        d.C.scale(sign, 1)
        p = sk.Path().addPoly([(-40, -43), (-40, 43), (25, 0)], True)
        d.C.drawPath(p, paint(WHITE))
        line(33, -36, 33, 36, WHITE, 1, 14)
        pop()
    for sign in (-1, 1):
        d.C.drawRoundRect(
            rect(sign * 27 - 16, -56, 32, 112),
            9,
            9,
            sk.Paint(Color=col(WHITE), AntiAlias=True),
        )
    pop()
    shade(595, 1054, 0.97)
