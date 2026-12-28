// Mèo Xiêm liền khối: đo khoảng cách tới khung xương rồi tô màu.
#define CONES 37
cbuffer Cat : register(b0) {
    float4 A[CONES], B[CONES], T[CONES], Q[6];
    // H.w: bóng không lan ra sau quá mức này; F.w, L.w: mắt cao và cách giữa mặt bao nhiêu; U.w: mõm hòa vào má; E1.w: lưỡi dài bao nhiêu; E2.w: miệng há bao nhiêu; S.w: mắt to bao nhiêu; D.w: có chùm lông xù ở má và ngực hay không.
    float4 H, F, L, U, E1, E2, D, S;
    float4 clip_box; // khung quanh mèo
    float4 view;     // rộng, cao, điểm ảnh mỗi đơn vị, tô phẳng
    float4 face;     // cos, sin hướng quay, độ mở mắt, kiểu mắt
    // Bộ lông: màu nền (kèm kiểu vằn), lưng, mảng chính, mảng phụ, kẽ ngón, lòng tai.
    float4 Base, Back, Mark, Second, Toes, Inner, IrisTop, IrisBottom, Nose, Line, Whisker;
    float4 snout;    // mũi: độ cao, nửa rộng, nửa cao; độ cao của miệng
    float4 hair[18]; // râu: gốc, giữa, chót
    float4 zzz[3];   // chữ z khi ngủ: vị trí, cỡ, độ đậm
    float4 sparks;   // vạch bắn ra khi vỗ: tâm, độ xa, hướng
    float4 dot_at;   // dấu chấm dưới bàn chân: vị trí, bán kính, viền
    float4 desk;     // bàn phím nhỏ: hiện ra bao nhiêu, nằm trước thân bao xa
};
static const float SP = 0.3335, CP = 0.94275;

float4 vs(uint i : SV_VertexID) : SV_Position {
    float2 p = float2(i & 2, (i << 1) & 2);
    return float4(p * 2 - 1, 0, 1);
}

float ss(float a, float b, float x) { float t = saturate((x - a) / (b - a)); return t * t * (3 - 2 * t); }
float smin(float a, float b, float k) { float h = max(k - abs(a - b), 0) / k; return min(a, b) - h * h * k * .25; }
float smax(float a, float b, float k) { return -smin(-a, -b, k); }

// Khúc tròn thuôn: trả về khoảng cách và vị trí dọc khúc.
float2 cone(float3 p, int i) {
    float3 ba = B[i].xyz - A[i].xyz, pa = p - A[i].xyz;
    float l = max(length(ba), 1e-3), x = dot(pa, ba) / l, y = length(pa - ba * (x / l));
    float s = clamp((A[i].w - B[i].w) / l, -.95, .95);
    float t = saturate((x - y * s / sqrt(1 - s * s)) / l);
    return float2(length(float2(x - t * l, y)) - lerp(A[i].w, B[i].w, t), t);
}
float2 cup(float3 p, int i, float3 tip) {
    float3 a = lerp(A[i].xyz, tip, .4) + F.xyz * 6, ba = tip + F.xyz * 2.6 - a;
    float h = saturate(dot(p - a, ba) / dot(ba, ba));
    return float2(length(p - a - ba * h) - lerp(4.7, .5, h), h);
}
float skull(float3 p) {
    float3 q = p - H.xyz, v = float3(dot(q, F.xyz), dot(q, L.xyz), dot(q, U.xyz));
    float d = length(v / float3(18.6, 21.4, 18.4));
    return (d - 1) * 18.4 * min(1, .55 + .45 * d);
}
// Một chùm lông: gốc tròn, chót nhọn dần.
float tuft(float3 p, float3 a, float3 b, float wide, float end) {
    float3 ba = b - a;
    float h = saturate(dot(p - a, ba) / dot(ba, ba));
    return length(p - a - ba * h) - lerp(wide, end, h * h);
}
// Ba chùm lông mỗi bên má, chĩa ra và chúc xuống. Hai bên soi gương nên chỉ tính một.
float cheek_fur(float3 p) {
    float3 q = p - H.xyz, v = float3(dot(q, F.xyz), abs(dot(q, L.xyz)), dot(q, U.xyz));
    float d = tuft(v, float3(1, 15, -2), float3(-1, 27, -7), 6, .7);
    d = min(d, tuft(v, float3(3, 13.5, -7), float3(2, 24, -14.5), 6, .7));
    return min(d, tuft(v, float3(5, 9.5, -10), float3(6, 16.5, -20), 6, .7));
}
// Yếm lông trước ngực, xếp lớp như ngói.
float chest_fur(float3 p) {
    float3 q = p - B[3].xyz, v = float3(dot(q, cross(S.xyz, D.xyz)), abs(dot(q, S.xyz)), dot(q, D.xyz));
    float r = B[3].w;
    // Hai chùm lớn dưới cổ phủ lên một chùm giữa dài hơn.
    float d = tuft(v, float3(r - 5.5, 4.2, 4), float3(r - 1.2, 7, -7.5), 6.4, 1.8);
    return min(d, tuft(v, float3(r - 6.5, 0, 0), float3(r - 2.2, 0, -13), 6.8, 2.4));
}
// Vị trí so với giữa miệng, chỗ đầu mõm: ra trước, sang bên, lên trên.
float3 at_mouth(float3 p) {
    float3 q = p - H.xyz;
    return float3(dot(q, F.xyz) - dot(A[6].xyz - H.xyz, F.xyz) - A[6].w, dot(q, L.xyz), dot(q, U.xyz) - snout.w * 20);
}
// Môi dưới hạ xuống tới đâu.
float low_lip() { return .3 - (Base.w > 3.5 ? 5.8 : 4.8) * E2.w; }
// Hàm dưới thuôn về cằm, xoay quanh khớp ở phía sau: há càng to thì cằm càng hạ và lùi vào.
float jaw(float3 m) {
    // Mõm mèo ngắn nên cằm nhỏ và gọn, dày lên là thành nọng.
    bool dog = Base.w > 3.5;
    float3 hinge = dog ? float3(-17, 0, -4) : float3(-12, 0, -1), ba = float3(dog ? -4.4 - 2.4 * E2.w : -3 - 1.8 * E2.w, 0, low_lip() - (dog ? 1.9 : 1)) - hinge;
    m.y = max(abs(m.y) - 1.7, 0);
    float h = saturate(dot(m - hinge, ba) / dot(ba, ba));
    return length(m - hinge - ba * h) - (dog ? lerp(5.5, 2.5, h) : lerp(3, 1.5, h));
}
// Khoang miệng khoét vào mõm, mép trên sát viền môi.
float hollow(float3 m) {
    // Khóe miệng cong lên theo nụ cười.
    m.z -= .045 * m.y * m.y;
    float3 size = float3(5.5, Base.w > 3.5 ? 4.4 + .6 * E2.w : 2.4 + 1.2 * E2.w, .15 - low_lip() * .5);
    return (length((m - float3(-.5, 0, .3 - size.z)) / size) - 1) * min(size.y, size.z);
}
// Lưỡi chó: dải dẹt nằm trên hàm dưới, vắt qua môi rồi rủ xuống. Trả về khoảng cách và vị trí dọc lưỡi.
float2 tongue(float3 m) {
    float lip = low_lip();
    float2 a = float2(-6, lip + 1.5), b = float2(.3 - 2 * E2.w, lip + .55), c = float2(-.1 - 2 * E2.w, lip - .72 * E1.w);
    float2 q = m.xz, ab = b - a, bc = c - b;
    float s = saturate(dot(q - a, ab) / dot(ab, ab)), t = saturate(dot(q - b, bc) / dot(bc, bc));
    // Chót lưỡi tròn, giữa lưỡi hơi lõm.
    float wide = 2.5 * sqrt(max(1 - t * t * t, .01)), side = max(abs(m.y) - wide, 0), dip = .3 * ss(1.4, 0, abs(m.y));
    float over = length(float2(length(q - a - ab * s), side)), down = length(float2(length(q - b - bc * t), side));
    return float2(smin(over, down, 2.2) - .85 + dip * .5, over < down ? s * .4 : .4 + .6 * t);
}
float core(float3 p) {
    float d = cone(p, 0).x;
    [unroll] for (int i = 1; i < 4; i++) d = smin(d, cone(p, i).x, 5);
    d = smin(d, cone(p, 4).x, 10);
    float h = smin(skull(p), cone(p, 6).x, U.w);
    h = smin(h, cone(p, 7).x, 5);
    h = smin(h, cone(p, 8).x, 5);
    // Khoét lòng tai sau khi tai đã liền với sọ để không còn gờ ở gốc tai.
    h = smax(h, -min(cup(p, 7, E1.xyz).x, cup(p, 8, E2.xyz).x), 1.8);
    if (D.w > 0) {
        // Còn xa hẳn (ngoài tầm bóng và chỗ hòa khớp) thì trừ hao độ dài chùm lông, khỏi tính từng chùm.
        h = h > 24 ? h - 11 : smin(h, cheek_fur(p), 2);
        d = d > 17 ? d - 5 : smin(d, chest_fur(p), 1.6);
    }
    d = smin(d, h, D.w > 0 ? 3 : 6);
    if (E2.w > 0) {
        // Hàm và lưỡi ghép sau cùng: hòa chung với cổ thì phồng thành nọng, hòa với lông thì lưỡi lem viền.
        float3 m = at_mouth(p);
        d = smax(smin(d, jaw(m), D.w > 0 ? 4 : 1.6), -hollow(m), .8);
        if (E1.w > 0) d = min(d, tongue(m).x);
    }
    return d;
}
// Độ hòa luôn cố định ở từng khớp: đổi theo vị trí là da nứt thành vệt.
float map(float3 p) {
    // Còn xa thân thì chỉ cần khoảng cách tới quả cầu bao.
    float d = length(p - Q[5].xyz) - Q[5].w;
    if (d < 14) d = core(p);
    bool near[5];
    // Đùi, vai và gốc đuôi liền vào thân trước.
    [unroll] for (int j = 0; j < 5; j++) {
        near[j] = length(p - Q[j].xyz) - Q[j].w < max(d, 0) + 11;
        if (near[j]) d = smin(d, cone(p, j < 4 ? 9 + j * 3 : 21).x, j < 4 ? 10 : 7);
    }
    // Cẳng chân nối tiếp từ đùi; hòa ít để hai bàn chân cạnh nhau không dính.
    [unroll] for (int k = 0; k < 4; k++) {
        if (near[k]) d = smin(d, smin(cone(p, 10 + k * 3).x, cone(p, 11 + k * 3).x, 2), 2.2);
    }
    if (near[4]) {
        float tail = 1e3;
        [loop] for (int i = 22; i < CONES; i++) tail = min(tail, cone(p, i).x);
        d = smin(d, tail, 1.5);
    }
    return d;
}
// Khoảng cách tới chân hoặc đuôi và vị trí dọc theo nó, dùng để tô màu.
float2 limb(float3 p, int j) {
    int s = j < 4 ? 9 + j * 3 : 21, e = j < 4 ? s + 3 : CONES;
    float d = 1e3, sum = 0, t = 0;
    [loop] for (int i = s; i < e; i++) {
        float2 c = cone(p, i);
        float w = exp2(-max(c.x, -8));
        d = min(d, c.x);
        t += w * lerp(T[i].x, T[i].y, c.y);
        sum += w;
    }
    return float2(d, t / max(sum, 1e-20));
}
float3 normal(float3 p) {
    float3 n = 0;
    [loop] for (int i = 0; i < 4; i++) {
        float3 e = .5773 * (2 * float3((((i + 3) >> 1) & 1), ((i >> 1) & 1), (i & 1)) - 1);
        n += e * map(p + e * .24);
    }
    return normalize(n);
}

float3 rgb(float r, float g, float b) { return pow(float3(r, g, b) / 255, 2.2); }

// Vạch đều nhau, mỗi đơn vị một vạch.
float band(float x) { return ss(.26, .12, abs(frac(x) - .5)); }
// Đốm tròn trên lông.
float blob(float2 p, float r) { return ss(r + .08, r - .08, length(p)); }

// Viền môi chó: hai vòng nông, khóe miệng cong lên thành nụ cười.
float lip(float l) { l = abs(l); return snout.w + 1.1 * l * l - .055 * sin(3.1416 * min(l / .27, 1)); }

float3 paint(float3 p, float3 n) {
    int kind = int(Base.w); // 0 điểm màu, 1 trơn, 2 vằn, 3 mảng trắng, 4 chó
    float aa = 1.2 / view.z, c = core(p), m = 0, own = 0, groove = 0;
    [loop] for (int j = 0; j < 5; j++) {
        float2 b = limb(p, j);
        float w = ss(3, -3, b.x - c), y = b.y, k = 0;
        bool leg = j < 4;
        if (kind == 0) k = leg ? ss(.42, .8, y) : ss(.02, .2, y);
        else if (kind == 2) k = leg ? band(y * 5) * ss(.35, .5, y) * ss(.86, .8, y) : max(band(y * 6), ss(.86, .92, y));
        else if (kind == 3) k = leg ? ss(.66, .76, y) : ss(.84, .9, y);
        else if (kind == 4) k = leg ? ss(.2, .4, y) : ss(.6, .8, y);
        m = max(m, w * k);
        own = max(own, w);
        if (leg && y > .8) { // rãnh ngón chân
            int q = 11 + j * 3;
            float3 v = p - B[q].xyz, f = normalize(B[q].xyz - A[q].xyz);
            groove = max(groove, (1 - ss(.12, .42, abs(abs(dot(v, S.xyz)) - 1.75))) * ss(1.4, 3.2, dot(v, f)) * ss(3.4, 1.2, dot(v, D.xyz)) * w);
        }
    }
    float3 q = (p - H.xyz) / 20;
    float f = dot(q, F.xyz), l = dot(q, L.xyz), u = dot(q, U.xyz), sk = skull(p);
    float face_skin = min(sk, cone(p, 6).x);
    if (D.w > 0) face_skin = min(face_skin, cheek_fur(p));
    if (E2.w > 0) face_skin = min(face_skin, jaw(at_mouth(p)));
    float hd = ss(2.5, -1, face_skin - min(cone(p, 4).x, cone(p, 3).x) - 1) * (1 - own);
    float up = dot(n, D.xyz), side = dot(n, S.xyz), dark = 0;
    float3 col = lerp(Base.rgb, Back.rgb, .55 * ss(.1, .95, up) * (1 - hd));

    float2 e1 = cone(p, 7), e2 = cone(p, 8);
    bool first = e1.x < e2.x;
    float2 e = first ? e1 : e2;
    if (kind == 0) {
        m = max(m, (1 - ss(.36, .92, length(float2(l * 1.02, (u + .2) * .94)))) * ss(.05, .42, f) * hd);
        m = max(m, ss(2.6, -.6, e.x - sk) * (1 - own) * ss(.02, .34, e.y));
    } else if (kind > 1) {
        // Vị trí dọc thân: 0 ở hông, 1 ở ngực.
        float s = 0, sum = 0, torso = (1 - own) * (1 - hd);
        [loop] for (int i = 0; i < 4; i++) {
            float2 b = cone(p, i);
            float w = exp2(-max(b.x, -8));
            s += w * (i + b.y) / 4;
            sum += w;
        }
        s /= max(sum, 1e-20);
        if (kind == 2) {
            m = max(m, band(s * 5 + .15) * ss(-.45, .25, up) * torso);
            // Ba vạch trên trán, hai vạch mỗi bên má.
            float brow = ss(.1, .04, abs(abs(l) - .3)) * ss(.28, .42, u) + ss(.1, .04, abs(l)) * ss(.36, .5, u);
            float cheek = ss(.07, .03, abs(abs(u + .2) - .13)) * ss(.62, .78, abs(l)) * ss(-.3, 0, f);
            m = max(m, saturate(brow * ss(.1, -.35, -f) + cheek) * hd);
            // Mõm sáng.
            dark = blob(float2(l * 1.25, (u + .42) * 1.5), .34) * ss(.3, .6, f) * hd;
        } else if (kind == 3) {
            float muzzle = blob(float2(l * 1.1, (u + .46) * 1.25), .18 + snout.y * 2.45), blaze = ss(.1 + max(0, -u) * .3, .02, abs(l)) * ss(.55, .3, u);
            m = max(m, max(muzzle, blaze) * ss(.2, .45, f) * hd);
            m = max(m, max(ss(.3, .55, dot(n, cross(S.xyz, D.xyz)) - side * side * .9) * ss(.4, .7, s), ss(-.45, -.75, up)) * torso);
        } else {
            // Mặt chó: trắng cả má dưới, vệt trắng lên trán.
            // Mép lông trắng răng cưa theo các chùm lông má.
            float jag = .05 * abs(frac(l * 5) - .5) * ss(.5, .7, abs(l));
            float cheeks = ss(1.05, .95, length(float2(l / 1.3, max(0, u + .42 + jag) / .47)));
            float wide = .05 + .5 * max(0, .06 - u) + .16 * max(0, u - .3);
            float blaze = ss(wide + .05, wide - .03, abs(l)) * ss(.95, .75, u);
            float front = max(ss(.05, .45, dot(n, cross(S.xyz, D.xyz)) * ss(.3, .8, s) - up), ss(1.6, .4, chest_fur(p) - c));
            // Cộng chứ không lấy số lớn, để cằm nối sang yếm không hở vệt màu.
            m = max(m, saturate(max(cheeks, blaze) * ss(-.3, -.1, f) * hd + front * torso));
        }
    }
    col = lerp(lerp(lerp(col, Mark.rgb, m), Second.rgb, dark), Toes.rgb, groove * .75);
    float2 k = first ? cup(p, 7, E1.xyz) : cup(p, 8, E2.xyz);
    col = lerp(col, lerp(Inner.rgb, col, ss(.3, .95, k.y)), ss(1.1, .1, k.x) * ss(-.7, -.35, dot(n, F.xyz)) * (1 - own));

    if (hd > .4 && f > .1) {
        float px = aa / 20 * 1.4;
        // Miệng há thì mép miệng thay cho nét môi vẽ trên da.
        float my = u - snout.w, shut = ss(.3, .05, E2.w);
        // Rãnh từ mũi xuống miệng.
        float mouth = (1 - ss(.008, .008 + px * 1.6, abs(l))) * ss(snout.x - snout.z + .007, snout.x - snout.z - .003, u) * ss(snout.w - .01, snout.w + .01, u);
        if (Base.w > 3.5) {
            mouth = max(mouth, (1 - ss(.012, .012 + px * 1.6, abs(u - lip(l)))) * ss(.31, .29, abs(l)) * shut);
        } else {
            // Miệng mèo hai vòng cung; mũi chó là hạt riêng nên chỉ mèo mới tô mũi ở đây.
            float arc = abs(length(float2(abs(l) - .082, my - .02)) - .082);
            mouth = max(mouth, (1 - ss(.01, .01 + px * 1.6, arc)) * ss(.03, 0, my) * shut);
            float2 nn = float2(l, u - snout.x) / snout.yz;
            col = lerp(col, Nose.rgb * lerp(.45, 1, ss(-.6, .9, nn.y)), ss(1 + px * 1.2 / snout.y, 1, length(float2(nn.x * (1 + .38 * max(0, -nn.y)), nn.y))));
        }
        col = lerp(col, Line.rgb, mouth * .9);
        if (E2.w > 0) {
            // Trong miệng đỏ sẫm, dưới đáy là lưỡi hồng.
            float3 v = at_mouth(p);
            float low = v.z / low_lip();
            float3 inside = lerp(rgb(120, 34, 46), rgb(244, 128, 142), E1.w > 0 ? 0 : ss(.45, .62, low - .02 * v.y * v.y));
            col = lerp(col, inside, ss(.55, .2, hollow(v)));
            if (E1.w > 0) {
                float2 lick = tongue(v);
                float3 pink = lerp(rgb(236, 112, 128), rgb(252, 134, 148), ss(.1, .6, lick.y));
                col = lerp(col, pink * lerp(.8, 1, ss(.1, .7, abs(v.y))), ss(.4, .15, lick.x));
            }
        }
    }
    return col;
}

float3 local(float3 v) { return float3(v.x * face.x + v.y * face.y, -v.x * face.y + v.y * face.x, v.z); }

// Bóng trên đất nhòe sẵn nên bốn ô của một điểm ảnh dùng chung một lần tính.
static float ground = -1;
// Vẽ thân; depth là độ sâu chạm da, rất xa nếu không chạm.
float4 body(float3 ro, float3 dir, out float depth) {
    float near = clamp(.12 / view.z, .02, .1), t = 20, dm = 1e3, tm = t;
    [loop] for (int i = 0; i < 128; i++) {
        float d = map(ro + dir * t);
        if (d < dm) { dm = d; tm = t; }
        if (d < near || t > 155) break;
        t += d * .96;
    }
    depth = dm <= near ? tm : 1e3;
    float cov = dm <= near ? 1 : saturate(.75 - dm * view.z);
    float shadow = 0;
    float3 g = ro + dir * (-ro.z / dir.z);
    if (cov < 1 && dot(g, local(float3(0, 1, 0))) < H.w) {
        if (ground < 0) {
            shadow = .3 * ss(9, -6, map(float3(g.xy, 4)));
            // Bóng ngả nhẹ sang phải: đi từ mặt đất về phía đèn, càng cao càng nhòe.
            float3 lean = local(float3(-.5, -.1, 1));
            float cast = 0, highest = 34 + clip_box.w / CP;
            [loop] for (int j = 0; j < 18 && cast < .98; j++) {
                float h = 2 + (highest - 2) * j / 18, soft = 3 + h * .09;
                cast = max(cast, ss(soft, -soft, map(g + lean * h)));
            }
            float x = dot(g, local(float3(1, 0, 0)));
            shadow = max(shadow, .2 * cast * ss(73, 58, x));
            ground = shadow;
        }
        shadow = ground;
    }
    if (cov <= 0) return float4(0, 0, 0, shadow);

    float3 p = ro + dir * tm, n = normal(p), key = normalize(local(float3(-.5, -.62, .9)));
    float3 col = paint(p, n);
    float ao = saturate(map(p + n * 6) / 6) * .55 + saturate(map(p + n * 2.2) / 2.2) * .45;
    float nk = dot(n, key), sky = n.z * .5 + .5, rim = pow(saturate(1 + dot(n, dir)), 3);
    if (view.w < .5) {
        float3 light = float3(1, .965, .91) * (.7 * saturate(nk * .5 + .5)) + float3(.40, .44, .53) * (.3 + .7 * sky) * ao;
        light *= lerp(float3(.74, .64, .60), 1, ao);
        col = col * light + (col * .7 + .05) * rim * .3 * sky * ao;
    } else {
        float band = min(ss(-.1, -.02, nk), lerp(.35, 1, ss(.22, .52, ao)));
        col *= lerp(float3(.76, .69, .70), 1, band);
    }
    col = pow(saturate(col), 1 / 2.2);
    return float4(col * cov, cov + shadow * (1 - cov));
}

// Hạt bầu dục có ba trục riêng: trả về điểm chạm trong hệ của hạt, và khoảng cách t.
bool bead(float3 q, float3 dir, float3 x, float3 y, float3 z, float3 size, out float3 at, out float t) {
    float3 a = float3(dot(q, x), dot(q, y), dot(q, z)) / size, b = float3(dot(dir, x), dot(dir, y), dot(dir, z)) / size;
    float bb = dot(b, b), ab = dot(a, b), root = ab * ab - bb * (dot(a, a) - 1);
    t = (-ab - sqrt(max(root, 0))) / bb;
    at = a + b * t;
    return root > 0;
}

// Mắt là hai hạt dẹt gắn vào đầu, tách khỏi da nên mõm nhô ra không kéo lệch được.
float4 eyes(float4 pixel, float3 ro, float3 dir, float depth) {
    float fw = 1.68 / (S.w * view.z), open = face.z, big = S.w * 1.27;
    int mode = int(face.w);
    // Chỗ mắt chạm mặt sọ.
    float ahead = 18.6 * sqrt(1 - L.w * L.w / (21.4 * 21.4) - F.w * F.w / (18.4 * 18.4));
    [loop] for (int i = 0; i < 2; i++) {
        float s = i * 2 - 1;
        // Hướng nhìn ra và hướng ngang của mắt trên má.
        float3 o = F.xyz * .934 + L.xyz * (.357 * s), w = L.xyz * (.934 * s) - F.xyz * .357;
        float3 q = ro - H.xyz - F.xyz * ahead - L.xyz * (L.w * s) - U.xyz * F.w + o * 1.6;
        // Nửa bề dày 2,6; bán kính rộng hơn con mắt một chút cho viền.
        float3 at;
        float t;
        if (!bead(q, dir, o, w, U.xyz, float3(2.6, big, big), at, t)) continue;
        // Bị che thì khuất; phần thò ra ngoài đầu, sau lưng không có da, thì bỏ.
        float seen = ss(4.6, 3.8, t - depth) * ss(7, 5, depth - t) * ss(0, .1, at.x);
        if (seen <= 0) continue;
        float x = at.y * big / S.w, y = at.z * big / S.w;
        // Trên lông sẫm thì nét mắt nhắm và quầng quanh mắt phải sáng mới thấy.
        bool dog = Base.w > 3.5, dark = dog && Base.r < .2;
        float3 col = dark ? Toes.rgb : Line.rgb;
        float alpha;
        if (mode == 1 || mode == 2 || open < .3) {
            float v = mode == 2 ? -y : y;
            alpha = (1 - ss(.1, .1 + fw, abs(length(float2(x, v - .6)) - 1))) * ss(.14, 0, v);
        } else if (dog && mode == 0) {
            // Mắt chó: viên bi đen bóng hơi bầu dọc, đáy hửng màu, quanh mắt có quầng mềm.
            float r = length(float2(x * 1.08, y / open));
            alpha = ss(1 + fw, 1, r);
            col = lerp(IrisTop.rgb, IrisBottom.rgb, ss(.1, .95, length(float2(x * .7, y - .35))) * ss(.1, -.6, y));
            col = lerp(col, col + float3(.02, .024, .032), ss(-.1, .9, y));
            col = lerp(col, 1, open * ss(.25 + fw, .25 - fw, length(float2(x * s + .28, y - .4))));
            col = lerp(col, 1, open * .55 * ss(.12 + fw, .1, length(float2(x * s - .32, y + .42))));
            float shade = dark ? .85 * ss(1.24, 1.08, r) : .38 * ss(1.26, .95, r);
            col = lerp(dark ? Mark.rgb * .62 : 0, col, alpha / max(alpha + shade * (1 - alpha), 1e-3));
            alpha += shade * (1 - alpha);
        } else {
            float r = length(float2(x, mode == 3 ? y : y / open));
            alpha = ss(1.13 + fw, 1.13, r);
            col = rgb(22, 13, 12);
            if (mode == 3) { // xoáy chóng mặt
                float turn = atan2(y, x) / 6.28318 * s + frac(face.w) * 4;
                col = lerp(col, rgb(236, 246, 252), ss(1 + fw, 1, r));
                col = lerp(col, rgb(38, 98, 170), ss(1 + fw, 1, r) * ss(.38, .38 + fw * 2, abs(frac(r * 1.7 - turn) - .5) * 2));
            } else {
                float3 iris = lerp(IrisTop.rgb, IrisBottom.rgb, ss(.75, -.9, y));
                iris *= lerp(1, .62, ss(.72, .98, r)) * lerp(.6, 1, ss(.95, .25, y));
                col = lerp(col, iris, ss(1 + fw, 1, r));
                col = lerp(col, rgb(10, 9, 14), ss(1 + fw * 1.6, 1, r / .66));
                float glint = max(ss(.27 + fw, .27, length(float2(x * s - .26, y - .36))), .8 * ss(.11 + fw, .11, length(float2(x * s + .3, y + .38))));
                col = lerp(col, 1, glint * open);
            }
        }
        pixel = lerp(pixel, float4(pow(saturate(col), 1 / 2.2), 1), alpha * seen);
    }
    return pixel;
}

// Mũi chó cũng là hạt riêng nhô khỏi mõm.
float4 snout_beads(float4 pixel, float3 ro, float3 dir, float depth) {
    float3 q = ro - H.xyz, at;
    // Đầu mõm nhô ra tới đâu.
    float t, tip = dot(A[6].xyz - H.xyz, F.xyz) + A[6].w * .8;
    if (bead(q - F.xyz * tip - U.xyz * (snout.x * 20), dir, F.xyz, L.xyz, U.xyz, float3(2, snout.yz * 20), at, t)) {
        // Mũi ướt: một đốm sáng phía trên.
        float3 col = lerp(Nose.rgb * lerp(.5, 1.3, ss(-.6, .9, at.z)), 1, .75 * ss(.34, .16, length(at.yz * float2(1, 1.5) - float2(.12, .75))));
        pixel = lerp(pixel, float4(pow(saturate(col), 1 / 2.2), 1), ss(1.6, .8, t - depth));
    }
    return pixel;
}

// Bàn phím nhỏ là hộp bo góc, mặt nghiêng về phía người xem cho thấy phím.
static const float3 KEYBOARD = float3(8.5, 23, 1.5);
float keyboard_at(float3 p) {
    float3 q = abs(p) - KEYBOARD + 1.2;
    return length(max(q, 0)) + min(max(q.x, max(q.y, q.z)), 0) - 1.2;
}
float4 keyboard(float4 pixel, float3 ro, float3 dir, float depth) {
    // Bóng trên mặt đất.
    float3 g = ro - dir * (ro.z / dir.z) - float3(desk.y, 0, 0);
    float2 rim = abs(g.xy) - KEYBOARD.xy * desk.x + 2;
    pixel.a += (1 - pixel.a) * .3 * ss(4, -2, length(max(rim, 0)) + min(max(rim.x, rim.y), 0) - 2) * desk.x;

    float s, c;
    sincos(.32, s, c);
    float3 x = float3(c, 0, -s), z = float3(s, 0, c), q = (ro - float3(desk.y, 0, 4.3 * desk.x)) / desk.x;
    float3 o = float3(dot(q, x), q.y, dot(q, z)), v = float3(dot(dir, x), dir.y, dot(dir, z));
    float t = max(-dot(o, v) - 20, 0), d = 1;
    [loop] for (int i = 0; i < 24 && d > .02 && t < 200; i++) {
        d = keyboard_at(o + v * t);
        t += d;
    }
    if (d > .1) return pixel;
    float3 p = o + v * t, col = rgb(74, 66, 88);
    if (p.z > KEYBOARD.z - .3) {
        // Bốn hàng mười một phím; hàng gần con thú có phím cách dài.
        float2 cell = float2((p.x + 7.4) / 3.7, (p.y + 21.45) / 3.9);
        float2 id = floor(cell), at = frac(cell) - .5;
        float wide = 0;
        if (id.x == 0 && id.y > 2 && id.y < 8) {
            at.y = cell.y - 5.5;
            wide = 2;
        }
        if (all(cell > 0) && cell.x < 4 && cell.y < 11) {
            float soft = .3 / (view.z * desk.x), e = max(abs(at.x) - .38, abs(at.y) - .4 - wide);
            float3 cap = rgb(250, 244, 236);
            if (id.x == 0 && wide > 0) cap = rgb(255, 176, 186);
            else if (id.x == 3 && id.y == 0) cap = rgb(134, 200, 240);
            else if (id.x == 1 && id.y == 10) cap = rgb(255, 214, 120);
            col = lerp(col, cap, ss(soft * .5, -soft * .5, e));
        }
    } else {
        col *= .72;
    }
    float4 paint = float4(pow(col, 1 / 2.2), 1);
    // Bàn tay ở gần hơn thì che bàn phím; mép tay còn hở thì thấy phím phía sau.
    return t * desk.x < depth ? paint : pixel + paint * (1 - pixel.a);
}

// Râu mảnh hơn một điểm ảnh nên vẽ thẳng lên hình, chỉ so độ sâu để đầu che được râu phía sau.
float4 pet(float2 uv) {
    if (any(uv < clip_box.xy) || any(uv > clip_box.zw)) return 0;
    float3 mid = float3(0, 0, 34), dir = local(float3(0, CP, -SP)), right = local(float3(1, 0, 0)), top = local(float3(0, SP, CP));
    float depth, a = 0;
    float3 ro = mid + right * uv.x + top * uv.y - dir * 80;
    float4 pixel = body(ro, dir, depth);
    pixel = eyes(pixel, ro, dir, depth);
    if (Base.w > 3.5) pixel = snout_beads(pixel, ro, dir, depth);
    if (desk.x > 0) pixel = keyboard(pixel, ro, dir, depth);
    [loop] for (int i = 0; i < 6; i++) {
        float3 p0 = hair[i * 3].xyz - mid, p1 = hair[i * 3 + 1].xyz - mid, p2 = hair[i * 3 + 2].xyz - mid, from = p0;
        [loop] for (int j = 1; j <= 6; j++) {
            float s = j / 6.0;
            float3 to = lerp(lerp(p0, 2 * p1 - (p0 + p2) * .5, s), lerp(2 * p1 - (p0 + p2) * .5, p2, s), s);
            float2 q = float2(dot(from, right), dot(from, top)), e = float2(dot(to, right), dot(to, top)) - q;
            float h = saturate(dot(uv - q, e) / max(dot(e, e), 1e-4)), along = (j - 1 + h) / 6;
            float wide = max(.34 * (1 - .6 * along) * view.z, .62);
            float cover = saturate(wide + .5 - length(uv - q - e * h) * view.z) * (1 - .45 * along * along);
            if (80 + dot(lerp(from, to, h), dir) < depth + 1.2) a = max(a, cover);
            from = to;
        }
    }
    return lerp(pixel, float4(pow(Whisker.rgb, 1 / 2.2), 1), a);
}

float stroke(float2 p, float2 a, float2 b) {
    float2 e = b - a;
    return length(p - a - e * saturate(dot(p - a, e) / dot(e, e)));
}

// Nét sẫm viền trắng để nền nào cũng đọc được; d và wide tính bằng điểm ảnh.
float4 ink(float4 pixel, float d, float wide, float rim, float alpha) {
    float a = saturate(wide + rim + .5 - d) * alpha;
    return pixel * (1 - a) + float4(lerp(float3(1, 1, 1), float3(.24, .19, .26), saturate(wide + .5 - d)) * a, a);
}

float4 shade(float2 at) {
    float2 uv = float2(at.x - view.x * .5, view.y * .5 - at.y) / view.z;
    float4 pixel = pet(uv);
    if (dot_at.z > 0) {
        float d = length(uv - dot_at.xy) - dot_at.z;
        float a = saturate(.5 - (d - dot_at.w) * view.z);
        pixel += float4((1 - saturate(.5 - d * view.z)) * a.xxx, a) * (1 - pixel.a);
    }
    [loop] for (int i = 0; i < 3; i++) {
        float4 z = zzz[i];
        if (z.w <= 0) continue;
        float2 p = (uv - z.xy) / z.z, c = float2(.36, .42);
        p = float2(p.x + p.y * .12, p.y - p.x * .12);
        float d = min(min(stroke(p, float2(-c.x, c.y), c), stroke(p, c, -c)), stroke(p, -c, float2(c.x, -c.y))) * z.z * view.z;
        pixel = ink(pixel, d, max(.1 * z.z * view.z, .7), max(.09 * z.z * view.z, .9), z.w);
    }
    if (sparks.z > 0) {
        float d = 1e3, near = 11 + 7 * sparks.z, far = near + 6.5 * (1 - .6 * sparks.z);
        [loop] for (int j = 0; j < 5; j++) {
            float s, c;
            sincos(sparks.w + (j - 2) * .46, s, c);
            d = min(d, stroke(uv - sparks.xy, float2(c, s) * near, float2(c, s) * far));
        }
        pixel = ink(pixel, d * view.z, max(.85 * view.z, .7), max(.7 * view.z, .8), ss(1, .45, sparks.z));
    }
    return pixel;
}

// Khử răng cưa: mỗi điểm ảnh chia bốn ô. Hai ô chéo nhau gần giống nhau thì khỏi tính hai ô còn lại.
float4 ps(float4 at : SV_Position) : SV_Target {
    static const float2 spot[4] = { float2(-.5, -.5), float2(.5, .5), float2(.5, -.5), float2(-.5, .5) };
    float4 sum = 0, first = 0;
    [loop] for (int i = 0; i < 4; i++) {
        float4 one = shade(at.xy * 2 + spot[i]);
        sum += one;
        if (i == 0) first = one;
        else if (i == 1 && all(abs(one - first) < .03)) return sum * .5;
    }
    return sum * .25;
}
