// How the card shrinks a picture for a file, one way at a time: across, then down. The formula
// is worked out again in shrink.rs, and the gate holds the two against each other.
//
// What the program carries is the compiled form beside this file. After a change here:
//   fxc /nologo /O3 /Qstrip_reflect /T vs_5_0 /E corner /Fo shrink_corner.cso shrink.hlsl
//   fxc /nologo /O3 /Qstrip_reflect /T ps_5_0 /E weigh /Fo shrink_weigh.cso shrink.hlsl

Texture2D<float4> picture : register(t0);

cbuffer How : register(b0)
{
    // (1, 0) across, (0, 1) down.
    int2 way;
    // How many of the picture's pixels go into one of the file's.
    float ratio;
    // The picture's last pixel that way.
    int last;
};

// One triangle that covers everything.
float4 corner(uint n : SV_VertexID) : SV_Position
{
    return float4(n == 1 ? 3 : -1, n == 2 ? -3 : 1, 0, 1);
}

// Catmull and Rom's curve: whole at its middle, a little under nothing between one and two.
float curve(float x)
{
    x = abs(x);
    return x < 1 ? (1.5 * x - 2.5) * x * x + 1
         : x < 2 ? ((2.5 - 0.5 * x) * x - 4) * x + 2
                 : 0;
}

float4 weigh(float4 at : SV_Position) : SV_Target
{
    int2 here = int2(at.xy);
    float middle = (dot(way, here) + 0.5) * ratio - 0.5;
    int end = (int)floor(middle + 2 * ratio);
    float4 sum = 0;
    float all = 0;
    for (int n = (int)ceil(middle - 2 * ratio); n <= end; n++)
    {
        float share = curve((n - middle) / ratio);
        sum += share * picture.Load(int3((1 - way) * here + way * clamp(n, 0, last), 0));
        all += share;
    }
    return sum / all;
}
