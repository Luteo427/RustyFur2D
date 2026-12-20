# Встроенные операции языка шейдеров

Здесь указаны перегрузки, зарегистрированные компилятором шейдеров. Пространство имён задаётся тегом, а признак high_end хранится отдельно для каждой сигнатуры. Общая справка содержит математические определения, области значений и примеры. [Справочник функций](manual/tutorials/shaders/shader_reference/shader_functions.html)

## `abs`

- `abs(float x) → float` · TAG_GLOBAL · [строка 2761](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2761)
- `abs(vec2 x) → vec2` · TAG_GLOBAL · [строка 2762](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2762)
- `abs(vec3 x) → vec3` · TAG_GLOBAL · [строка 2763](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2763)
- `abs(vec4 x) → vec4` · TAG_GLOBAL · [строка 2764](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2764)
- `abs(int x) → int` · TAG_GLOBAL · [строка 2766](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2766)
- `abs(ivec2 x) → ivec2` · TAG_GLOBAL · [строка 2767](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2767)
- `abs(ivec3 x) → ivec3` · TAG_GLOBAL · [строка 2768](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2768)
- `abs(ivec4 x) → ivec4` · TAG_GLOBAL · [строка 2769](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2769)

## `acos`

- `acos(float x) → float` · TAG_GLOBAL · [строка 2650](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2650)
- `acos(vec2 x) → vec2` · TAG_GLOBAL · [строка 2651](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2651)
- `acos(vec3 x) → vec3` · TAG_GLOBAL · [строка 2652](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2652)
- `acos(vec4 x) → vec4` · TAG_GLOBAL · [строка 2653](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2653)

## `acosh`

- `acosh(float x) → float` · TAG_GLOBAL · [строка 2696](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2696)
- `acosh(vec2 x) → vec2` · TAG_GLOBAL · [строка 2697](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2697)
- `acosh(vec3 x) → vec3` · TAG_GLOBAL · [строка 2698](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2698)
- `acosh(vec4 x) → vec4` · TAG_GLOBAL · [строка 2699](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2699)

## `all`

- `all(bvec2 x) → bool` · TAG_GLOBAL · [строка 3176](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3176)
- `all(bvec3 x) → bool` · TAG_GLOBAL · [строка 3177](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3177)
- `all(bvec4 x) → bool` · TAG_GLOBAL · [строка 3178](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3178)

## `any`

- `any(bvec2 x) → bool` · TAG_GLOBAL · [строка 3170](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3170)
- `any(bvec3 x) → bool` · TAG_GLOBAL · [строка 3171](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3171)
- `any(bvec4 x) → bool` · TAG_GLOBAL · [строка 3172](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3172)

## `asin`

- `asin(float x) → float` · TAG_GLOBAL · [строка 2643](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2643)
- `asin(vec2 x) → vec2` · TAG_GLOBAL · [строка 2644](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2644)
- `asin(vec3 x) → vec3` · TAG_GLOBAL · [строка 2645](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2645)
- `asin(vec4 x) → vec4` · TAG_GLOBAL · [строка 2646](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2646)

## `asinh`

- `asinh(float x) → float` · TAG_GLOBAL · [строка 2689](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2689)
- `asinh(vec2 x) → vec2` · TAG_GLOBAL · [строка 2690](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2690)
- `asinh(vec3 x) → vec3` · TAG_GLOBAL · [строка 2691](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2691)
- `asinh(vec4 x) → vec4` · TAG_GLOBAL · [строка 2692](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2692)

## `atan`

- `atan(float y_over_x) → float` · TAG_GLOBAL · [строка 2657](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2657)
- `atan(vec2 y_over_x) → vec2` · TAG_GLOBAL · [строка 2658](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2658)
- `atan(vec3 y_over_x) → vec3` · TAG_GLOBAL · [строка 2659](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2659)
- `atan(vec4 y_over_x) → vec4` · TAG_GLOBAL · [строка 2660](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2660)
- `atan(float y, float x) → float` · TAG_GLOBAL · [строка 2661](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2661)
- `atan(vec2 y, vec2 x) → vec2` · TAG_GLOBAL · [строка 2662](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2662)
- `atan(vec3 y, vec3 x) → vec3` · TAG_GLOBAL · [строка 2663](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2663)
- `atan(vec4 y, vec4 x) → vec4` · TAG_GLOBAL · [строка 2664](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2664)

## `atanh`

- `atanh(float x) → float` · TAG_GLOBAL · [строка 2703](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2703)
- `atanh(vec2 x) → vec2` · TAG_GLOBAL · [строка 2704](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2704)
- `atanh(vec3 x) → vec3` · TAG_GLOBAL · [строка 2705](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2705)
- `atanh(vec4 x) → vec4` · TAG_GLOBAL · [строка 2706](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2706)

## `bitCount`

- `bitCount(int value) → int` · TAG_GLOBAL · high_end · [строка 3484](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3484)
- `bitCount(ivec2 value) → ivec2` · TAG_GLOBAL · high_end · [строка 3485](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3485)
- `bitCount(ivec3 value) → ivec3` · TAG_GLOBAL · high_end · [строка 3486](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3486)
- `bitCount(ivec4 value) → ivec4` · TAG_GLOBAL · high_end · [строка 3487](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3487)
- `bitCount(uint value) → uint` · TAG_GLOBAL · high_end · [строка 3489](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3489)
- `bitCount(uvec2 value) → uvec2` · TAG_GLOBAL · high_end · [строка 3490](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3490)
- `bitCount(uvec3 value) → uvec3` · TAG_GLOBAL · high_end · [строка 3491](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3491)
- `bitCount(uvec4 value) → uvec4` · TAG_GLOBAL · high_end · [строка 3492](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3492)

## `bitfieldExtract`

- `bitfieldExtract(int value, int offset, int bits) → int` · TAG_GLOBAL · high_end · [строка 3448](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3448)
- `bitfieldExtract(ivec2 value, int offset, int bits) → ivec2` · TAG_GLOBAL · high_end · [строка 3449](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3449)
- `bitfieldExtract(ivec3 value, int offset, int bits) → ivec3` · TAG_GLOBAL · high_end · [строка 3450](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3450)
- `bitfieldExtract(ivec4 value, int offset, int bits) → ivec4` · TAG_GLOBAL · high_end · [строка 3451](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3451)
- `bitfieldExtract(uint value, int offset, int bits) → uint` · TAG_GLOBAL · high_end · [строка 3453](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3453)
- `bitfieldExtract(uvec2 value, int offset, int bits) → uvec2` · TAG_GLOBAL · high_end · [строка 3454](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3454)
- `bitfieldExtract(uvec3 value, int offset, int bits) → uvec3` · TAG_GLOBAL · high_end · [строка 3455](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3455)
- `bitfieldExtract(uvec4 value, int offset, int bits) → uvec4` · TAG_GLOBAL · high_end · [строка 3456](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3456)

## `bitfieldInsert`

- `bitfieldInsert(int base, int insert, int offset, int bits) → int` · TAG_GLOBAL · high_end · [строка 3460](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3460)
- `bitfieldInsert(ivec2 base, ivec2 insert, int offset, int bits) → ivec2` · TAG_GLOBAL · high_end · [строка 3461](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3461)
- `bitfieldInsert(ivec3 base, ivec3 insert, int offset, int bits) → ivec3` · TAG_GLOBAL · high_end · [строка 3462](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3462)
- `bitfieldInsert(ivec4 base, ivec4 insert, int offset, int bits) → ivec4` · TAG_GLOBAL · high_end · [строка 3463](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3463)
- `bitfieldInsert(uint base, uint insert, int offset, int bits) → uint` · TAG_GLOBAL · high_end · [строка 3465](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3465)
- `bitfieldInsert(uvec2 base, uvec2 insert, int offset, int bits) → uvec2` · TAG_GLOBAL · high_end · [строка 3466](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3466)
- `bitfieldInsert(uvec3 base, uvec3 insert, int offset, int bits) → uvec3` · TAG_GLOBAL · high_end · [строка 3467](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3467)
- `bitfieldInsert(uvec4 base, uvec4 insert, int offset, int bits) → uvec4` · TAG_GLOBAL · high_end · [строка 3468](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3468)

## `bitfieldReverse`

- `bitfieldReverse(int value) → int` · TAG_GLOBAL · high_end · [строка 3472](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3472)
- `bitfieldReverse(ivec2 value) → ivec2` · TAG_GLOBAL · high_end · [строка 3473](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3473)
- `bitfieldReverse(ivec3 value) → ivec3` · TAG_GLOBAL · high_end · [строка 3474](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3474)
- `bitfieldReverse(ivec4 value) → ivec4` · TAG_GLOBAL · high_end · [строка 3475](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3475)
- `bitfieldReverse(uint value) → uint` · TAG_GLOBAL · high_end · [строка 3477](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3477)
- `bitfieldReverse(uvec2 value) → uvec2` · TAG_GLOBAL · high_end · [строка 3478](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3478)
- `bitfieldReverse(uvec3 value) → uvec3` · TAG_GLOBAL · high_end · [строка 3479](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3479)
- `bitfieldReverse(uvec4 value) → uvec4` · TAG_GLOBAL · high_end · [строка 3480](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3480)

## `bool`

- `bool(bool) → bool` · TAG_GLOBAL · [строка 2529](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2529)
- `bool(int) → bool` · TAG_GLOBAL · [строка 2530](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2530)
- `bool(uint) → bool` · TAG_GLOBAL · [строка 2531](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2531)
- `bool(float) → bool` · TAG_GLOBAL · [строка 2532](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2532)

## `bvec2`

- `bvec2(bool) → bvec2` · TAG_GLOBAL · [строка 2444](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2444)
- `bvec2(bool, bool) → bvec2` · TAG_GLOBAL · [строка 2445](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2445)
- `bvec2(bvec2) → bvec2` · TAG_GLOBAL · [строка 2551](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2551)
- `bvec2(ivec2) → bvec2` · TAG_GLOBAL · [строка 2552](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2552)
- `bvec2(uvec2) → bvec2` · TAG_GLOBAL · [строка 2553](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2553)
- `bvec2(vec2) → bvec2` · TAG_GLOBAL · [строка 2554](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2554)

## `bvec3`

- `bvec3(bool) → bvec3` · TAG_GLOBAL · [строка 2446](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2446)
- `bvec3(bool, bool, bool) → bvec3` · TAG_GLOBAL · [строка 2447](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2447)
- `bvec3(bvec2, bool) → bvec3` · TAG_GLOBAL · [строка 2448](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2448)
- `bvec3(bool, bvec2) → bvec3` · TAG_GLOBAL · [строка 2449](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2449)
- `bvec3(bvec3) → bvec3` · TAG_GLOBAL · [строка 2571](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2571)
- `bvec3(ivec3) → bvec3` · TAG_GLOBAL · [строка 2572](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2572)
- `bvec3(uvec3) → bvec3` · TAG_GLOBAL · [строка 2573](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2573)
- `bvec3(vec3) → bvec3` · TAG_GLOBAL · [строка 2574](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2574)

## `bvec4`

- `bvec4(bool) → bvec4` · TAG_GLOBAL · [строка 2450](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2450)
- `bvec4(bool, bool, bool, bool) → bvec4` · TAG_GLOBAL · [строка 2451](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2451)
- `bvec4(bool, bvec2, bool) → bvec4` · TAG_GLOBAL · [строка 2452](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2452)
- `bvec4(bvec2, bool, bool) → bvec4` · TAG_GLOBAL · [строка 2453](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2453)
- `bvec4(bool, bool, bvec2) → bvec4` · TAG_GLOBAL · [строка 2454](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2454)
- `bvec4(bool, bvec3) → bvec4` · TAG_GLOBAL · [строка 2455](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2455)
- `bvec4(bvec3, bool) → bvec4` · TAG_GLOBAL · [строка 2456](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2456)
- `bvec4(bvec2, bvec2) → bvec4` · TAG_GLOBAL · [строка 2457](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2457)
- `bvec4(bvec4) → bvec4` · TAG_GLOBAL · [строка 2591](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2591)
- `bvec4(ivec4) → bvec4` · TAG_GLOBAL · [строка 2592](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2592)
- `bvec4(uvec4) → bvec4` · TAG_GLOBAL · [строка 2593](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2593)
- `bvec4(vec4) → bvec4` · TAG_GLOBAL · [строка 2594](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2594)

## `ceil`

- `ceil(float x) → float` · TAG_GLOBAL · [строка 2813](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2813)
- `ceil(vec2 x) → vec2` · TAG_GLOBAL · [строка 2814](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2814)
- `ceil(vec3 x) → vec3` · TAG_GLOBAL · [строка 2815](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2815)
- `ceil(vec4 x) → vec4` · TAG_GLOBAL · [строка 2816](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2816)

## `clamp`

- `clamp(float x, float minVal, float maxVal) → float` · TAG_GLOBAL · [строка 2896](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2896)
- `clamp(vec2 x, vec2 minVal, vec2 maxVal) → vec2` · TAG_GLOBAL · [строка 2897](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2897)
- `clamp(vec3 x, vec3 minVal, vec3 maxVal) → vec3` · TAG_GLOBAL · [строка 2898](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2898)
- `clamp(vec4 x, vec4 minVal, vec4 maxVal) → vec4` · TAG_GLOBAL · [строка 2899](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2899)
- `clamp(vec2 x, float minVal, float maxVal) → vec2` · TAG_GLOBAL · [строка 2900](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2900)
- `clamp(vec3 x, float minVal, float maxVal) → vec3` · TAG_GLOBAL · [строка 2901](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2901)
- `clamp(vec4 x, float minVal, float maxVal) → vec4` · TAG_GLOBAL · [строка 2902](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2902)
- `clamp(int x, int minVal, int maxVal) → int` · TAG_GLOBAL · [строка 2904](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2904)
- `clamp(ivec2 x, ivec2 minVal, ivec2 maxVal) → ivec2` · TAG_GLOBAL · [строка 2905](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2905)
- `clamp(ivec3 x, ivec3 minVal, ivec3 maxVal) → ivec3` · TAG_GLOBAL · [строка 2906](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2906)
- `clamp(ivec4 x, ivec4 minVal, ivec4 maxVal) → ivec4` · TAG_GLOBAL · [строка 2907](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2907)
- `clamp(ivec2 x, int minVal, int maxVal) → ivec2` · TAG_GLOBAL · [строка 2908](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2908)
- `clamp(ivec3 x, int minVal, int maxVal) → ivec3` · TAG_GLOBAL · [строка 2909](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2909)
- `clamp(ivec4 x, int minVal, int maxVal) → ivec4` · TAG_GLOBAL · [строка 2910](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2910)
- `clamp(uint x, uint minVal, uint maxVal) → uint` · TAG_GLOBAL · [строка 2912](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2912)
- `clamp(uvec2 x, uvec2 minVal, uvec2 maxVal) → uvec2` · TAG_GLOBAL · [строка 2913](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2913)
- `clamp(uvec3 x, uvec3 minVal, uvec3 maxVal) → uvec3` · TAG_GLOBAL · [строка 2914](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2914)
- `clamp(uvec4 x, uvec4 minVal, uvec4 maxVal) → uvec4` · TAG_GLOBAL · [строка 2915](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2915)
- `clamp(uvec2 x, uint minVal, uint maxVal) → uvec2` · TAG_GLOBAL · [строка 2916](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2916)
- `clamp(uvec3 x, uint minVal, uint maxVal) → uvec3` · TAG_GLOBAL · [строка 2917](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2917)
- `clamp(uvec4 x, uint minVal, uint maxVal) → uvec4` · TAG_GLOBAL · [строка 2918](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2918)

## `cos`

- `cos(float angle) → float` · TAG_GLOBAL · [строка 2629](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2629)
- `cos(vec2 angle) → vec2` · TAG_GLOBAL · [строка 2630](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2630)
- `cos(vec3 angle) → vec3` · TAG_GLOBAL · [строка 2631](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2631)
- `cos(vec4 angle) → vec4` · TAG_GLOBAL · [строка 2632](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2632)

## `cosh`

- `cosh(float x) → float` · TAG_GLOBAL · [строка 2675](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2675)
- `cosh(vec2 x) → vec2` · TAG_GLOBAL · [строка 2676](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2676)
- `cosh(vec3 x) → vec3` · TAG_GLOBAL · [строка 2677](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2677)
- `cosh(vec4 x) → vec4` · TAG_GLOBAL · [строка 2678](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2678)

## `cross`

- `cross(vec3 a, vec3 b) → vec3` · TAG_GLOBAL · [строка 3019](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3019)

## `dFdx`

- `dFdx(float p) → float` · TAG_GLOBAL · [строка 3358](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3358)
- `dFdx(vec2 p) → vec2` · TAG_GLOBAL · [строка 3359](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3359)
- `dFdx(vec3 p) → vec3` · TAG_GLOBAL · [строка 3360](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3360)
- `dFdx(vec4 p) → vec4` · TAG_GLOBAL · [строка 3361](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3361)

## `dFdxCoarse`

- `dFdxCoarse(float p) → float` · TAG_GLOBAL · high_end · [строка 3365](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3365)
- `dFdxCoarse(vec2 p) → vec2` · TAG_GLOBAL · high_end · [строка 3366](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3366)
- `dFdxCoarse(vec3 p) → vec3` · TAG_GLOBAL · high_end · [строка 3367](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3367)
- `dFdxCoarse(vec4 p) → vec4` · TAG_GLOBAL · high_end · [строка 3368](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3368)

## `dFdxFine`

- `dFdxFine(float p) → float` · TAG_GLOBAL · high_end · [строка 3372](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3372)
- `dFdxFine(vec2 p) → vec2` · TAG_GLOBAL · high_end · [строка 3373](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3373)
- `dFdxFine(vec3 p) → vec3` · TAG_GLOBAL · high_end · [строка 3374](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3374)
- `dFdxFine(vec4 p) → vec4` · TAG_GLOBAL · high_end · [строка 3375](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3375)

## `dFdy`

- `dFdy(float p) → float` · TAG_GLOBAL · [строка 3379](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3379)
- `dFdy(vec2 p) → vec2` · TAG_GLOBAL · [строка 3380](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3380)
- `dFdy(vec3 p) → vec3` · TAG_GLOBAL · [строка 3381](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3381)
- `dFdy(vec4 p) → vec4` · TAG_GLOBAL · [строка 3382](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3382)

## `dFdyCoarse`

- `dFdyCoarse(float p) → float` · TAG_GLOBAL · high_end · [строка 3386](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3386)
- `dFdyCoarse(vec2 p) → vec2` · TAG_GLOBAL · high_end · [строка 3387](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3387)
- `dFdyCoarse(vec3 p) → vec3` · TAG_GLOBAL · high_end · [строка 3388](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3388)
- `dFdyCoarse(vec4 p) → vec4` · TAG_GLOBAL · high_end · [строка 3389](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3389)

## `dFdyFine`

- `dFdyFine(float p) → float` · TAG_GLOBAL · high_end · [строка 3393](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3393)
- `dFdyFine(vec2 p) → vec2` · TAG_GLOBAL · high_end · [строка 3394](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3394)
- `dFdyFine(vec3 p) → vec3` · TAG_GLOBAL · high_end · [строка 3395](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3395)
- `dFdyFine(vec4 p) → vec4` · TAG_GLOBAL · high_end · [строка 3396](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3396)

## `degrees`

- `degrees(float radians) → float` · TAG_GLOBAL · [строка 2615](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2615)
- `degrees(vec2 radians) → vec2` · TAG_GLOBAL · [строка 2616](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2616)
- `degrees(vec3 radians) → vec3` · TAG_GLOBAL · [строка 2617](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2617)
- `degrees(vec4 radians) → vec4` · TAG_GLOBAL · [строка 2618](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2618)

## `determinant`

- `determinant(mat2 m) → float` · TAG_GLOBAL · [строка 3066](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3066)
- `determinant(mat3 m) → float` · TAG_GLOBAL · [строка 3067](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3067)
- `determinant(mat4 m) → float` · TAG_GLOBAL · [строка 3068](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3068)

## `distance`

- `distance(float a, float b) → float` · TAG_GLOBAL · [строка 3005](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3005)
- `distance(vec2 a, vec2 b) → float` · TAG_GLOBAL · [строка 3006](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3006)
- `distance(vec3 a, vec3 b) → float` · TAG_GLOBAL · [строка 3007](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3007)
- `distance(vec4 a, vec4 b) → float` · TAG_GLOBAL · [строка 3008](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3008)

## `dot`

- `dot(float a, float b) → float` · TAG_GLOBAL · [строка 3012](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3012)
- `dot(vec2 a, vec2 b) → float` · TAG_GLOBAL · [строка 3013](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3013)
- `dot(vec3 a, vec3 b) → float` · TAG_GLOBAL · [строка 3014](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3014)
- `dot(vec4 a, vec4 b) → float` · TAG_GLOBAL · [строка 3015](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3015)

## `equal`

- `equal(vec2 a, vec2 b) → bvec2` · TAG_GLOBAL · [строка 3134](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3134)
- `equal(vec3 a, vec3 b) → bvec3` · TAG_GLOBAL · [строка 3135](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3135)
- `equal(vec4 a, vec4 b) → bvec4` · TAG_GLOBAL · [строка 3136](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3136)
- `equal(ivec2 a, ivec2 b) → bvec2` · TAG_GLOBAL · [строка 3138](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3138)
- `equal(ivec3 a, ivec3 b) → bvec3` · TAG_GLOBAL · [строка 3139](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3139)
- `equal(ivec4 a, ivec4 b) → bvec4` · TAG_GLOBAL · [строка 3140](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3140)
- `equal(uvec2 a, uvec2 b) → bvec2` · TAG_GLOBAL · [строка 3142](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3142)
- `equal(uvec3 a, uvec3 b) → bvec3` · TAG_GLOBAL · [строка 3143](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3143)
- `equal(uvec4 a, uvec4 b) → bvec4` · TAG_GLOBAL · [строка 3144](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3144)
- `equal(bvec2 a, bvec2 b) → bvec2` · TAG_GLOBAL · [строка 3146](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3146)
- `equal(bvec3 a, bvec3 b) → bvec3` · TAG_GLOBAL · [строка 3147](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3147)
- `equal(bvec4 a, bvec4 b) → bvec4` · TAG_GLOBAL · [строка 3148](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3148)

## `exp`

- `exp(float x) → float` · TAG_GLOBAL · [строка 2718](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2718)
- `exp(vec2 x) → vec2` · TAG_GLOBAL · [строка 2719](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2719)
- `exp(vec3 x) → vec3` · TAG_GLOBAL · [строка 2720](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2720)
- `exp(vec4 x) → vec4` · TAG_GLOBAL · [строка 2721](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2721)

## `exp2`

- `exp2(float x) → float` · TAG_GLOBAL · [строка 2732](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2732)
- `exp2(vec2 x) → vec2` · TAG_GLOBAL · [строка 2733](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2733)
- `exp2(vec3 x) → vec3` · TAG_GLOBAL · [строка 2734](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2734)
- `exp2(vec4 x) → vec4` · TAG_GLOBAL · [строка 2735](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2735)

## `faceforward`

- `faceforward(vec2 N, vec2 I, vec2 Nref) → vec2` · TAG_GLOBAL · [строка 3042](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3042)
- `faceforward(vec3 N, vec3 I, vec3 Nref) → vec3` · TAG_GLOBAL · [строка 3043](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3043)
- `faceforward(vec4 N, vec4 I, vec4 Nref) → vec4` · TAG_GLOBAL · [строка 3044](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3044)

## `findLSB`

- `findLSB(int value) → int` · TAG_GLOBAL · high_end · [строка 3496](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3496)
- `findLSB(ivec2 value) → ivec2` · TAG_GLOBAL · high_end · [строка 3497](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3497)
- `findLSB(ivec3 value) → ivec3` · TAG_GLOBAL · high_end · [строка 3498](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3498)
- `findLSB(ivec4 value) → ivec4` · TAG_GLOBAL · high_end · [строка 3499](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3499)
- `findLSB(uint value) → uint` · TAG_GLOBAL · high_end · [строка 3501](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3501)
- `findLSB(uvec2 value) → uvec2` · TAG_GLOBAL · high_end · [строка 3502](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3502)
- `findLSB(uvec3 value) → uvec3` · TAG_GLOBAL · high_end · [строка 3503](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3503)
- `findLSB(uvec4 value) → uvec4` · TAG_GLOBAL · high_end · [строка 3504](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3504)

## `findMSB`

- `findMSB(int value) → int` · TAG_GLOBAL · high_end · [строка 3508](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3508)
- `findMSB(ivec2 value) → ivec2` · TAG_GLOBAL · high_end · [строка 3509](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3509)
- `findMSB(ivec3 value) → ivec3` · TAG_GLOBAL · high_end · [строка 3510](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3510)
- `findMSB(ivec4 value) → ivec4` · TAG_GLOBAL · high_end · [строка 3511](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3511)
- `findMSB(uint value) → uint` · TAG_GLOBAL · high_end · [строка 3513](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3513)
- `findMSB(uvec2 value) → uvec2` · TAG_GLOBAL · high_end · [строка 3514](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3514)
- `findMSB(uvec3 value) → uvec3` · TAG_GLOBAL · high_end · [строка 3515](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3515)
- `findMSB(uvec4 value) → uvec4` · TAG_GLOBAL · high_end · [строка 3516](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3516)

## `float`

- `float(bool) → float` · TAG_GLOBAL · [строка 2519](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2519)
- `float(int) → float` · TAG_GLOBAL · [строка 2520](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2520)
- `float(uint) → float` · TAG_GLOBAL · [строка 2521](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2521)
- `float(float) → float` · TAG_GLOBAL · [строка 2522](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2522)

## `floatBitsToInt`

- `floatBitsToInt(float x) → int` · TAG_GLOBAL · [строка 2969](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2969)
- `floatBitsToInt(vec2 x) → ivec2` · TAG_GLOBAL · [строка 2970](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2970)
- `floatBitsToInt(vec3 x) → ivec3` · TAG_GLOBAL · [строка 2971](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2971)
- `floatBitsToInt(vec4 x) → ivec4` · TAG_GLOBAL · [строка 2972](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2972)

## `floatBitsToUint`

- `floatBitsToUint(float x) → uint` · TAG_GLOBAL · [строка 2976](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2976)
- `floatBitsToUint(vec2 x) → uvec2` · TAG_GLOBAL · [строка 2977](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2977)
- `floatBitsToUint(vec3 x) → uvec3` · TAG_GLOBAL · [строка 2978](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2978)
- `floatBitsToUint(vec4 x) → uvec4` · TAG_GLOBAL · [строка 2979](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2979)

## `floor`

- `floor(float x) → float` · TAG_GLOBAL · [строка 2785](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2785)
- `floor(vec2 x) → vec2` · TAG_GLOBAL · [строка 2786](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2786)
- `floor(vec3 x) → vec3` · TAG_GLOBAL · [строка 2787](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2787)
- `floor(vec4 x) → vec4` · TAG_GLOBAL · [строка 2788](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2788)

## `fma`

- `fma(float a, float b, float c) → float` · TAG_GLOBAL · high_end · [строка 3427](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3427)
- `fma(vec2 a, vec2 b, vec2 c) → vec2` · TAG_GLOBAL · high_end · [строка 3428](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3428)
- `fma(vec3 a, vec3 b, vec3 c) → vec3` · TAG_GLOBAL · high_end · [строка 3429](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3429)
- `fma(vec4 a, vec4 b, vec4 c) → vec4` · TAG_GLOBAL · high_end · [строка 3430](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3430)

## `fract`

- `fract(float x) → float` · TAG_GLOBAL · [строка 2820](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2820)
- `fract(vec2 x) → vec2` · TAG_GLOBAL · [строка 2821](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2821)
- `fract(vec3 x) → vec3` · TAG_GLOBAL · [строка 2822](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2822)
- `fract(vec4 x) → vec4` · TAG_GLOBAL · [строка 2823](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2823)

## `frexp`

- `frexp(float x, int exp) → float` · TAG_GLOBAL · high_end · [строка 3555](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3555)
- `frexp(vec2 x, ivec2 exp) → vec2` · TAG_GLOBAL · high_end · [строка 3556](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3556)
- `frexp(vec3 x, ivec3 exp) → vec3` · TAG_GLOBAL · high_end · [строка 3557](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3557)
- `frexp(vec4 x, ivec4 exp) → vec4` · TAG_GLOBAL · high_end · [строка 3558](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3558)

## `fwidth`

- `fwidth(float p) → float` · TAG_GLOBAL · [строка 3400](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3400)
- `fwidth(vec2 p) → vec2` · TAG_GLOBAL · [строка 3401](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3401)
- `fwidth(vec3 p) → vec3` · TAG_GLOBAL · [строка 3402](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3402)
- `fwidth(vec4 p) → vec4` · TAG_GLOBAL · [строка 3403](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3403)

## `fwidthCoarse`

- `fwidthCoarse(float p) → float` · TAG_GLOBAL · high_end · [строка 3407](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3407)
- `fwidthCoarse(vec2 p) → vec2` · TAG_GLOBAL · high_end · [строка 3408](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3408)
- `fwidthCoarse(vec3 p) → vec3` · TAG_GLOBAL · high_end · [строка 3409](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3409)
- `fwidthCoarse(vec4 p) → vec4` · TAG_GLOBAL · high_end · [строка 3410](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3410)

## `fwidthFine`

- `fwidthFine(float p) → float` · TAG_GLOBAL · high_end · [строка 3414](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3414)
- `fwidthFine(vec2 p) → vec2` · TAG_GLOBAL · high_end · [строка 3415](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3415)
- `fwidthFine(vec3 p) → vec3` · TAG_GLOBAL · high_end · [строка 3416](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3416)
- `fwidthFine(vec4 p) → vec4` · TAG_GLOBAL · high_end · [строка 3417](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3417)

## `greaterThan`

- `greaterThan(vec2 a, vec2 b) → bvec2` · TAG_GLOBAL · [строка 3092](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3092)
- `greaterThan(vec3 a, vec3 b) → bvec3` · TAG_GLOBAL · [строка 3093](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3093)
- `greaterThan(vec4 a, vec4 b) → bvec4` · TAG_GLOBAL · [строка 3094](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3094)
- `greaterThan(ivec2 a, ivec2 b) → bvec2` · TAG_GLOBAL · [строка 3096](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3096)
- `greaterThan(ivec3 a, ivec3 b) → bvec3` · TAG_GLOBAL · [строка 3097](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3097)
- `greaterThan(ivec4 a, ivec4 b) → bvec4` · TAG_GLOBAL · [строка 3098](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3098)
- `greaterThan(uvec2 a, uvec2 b) → bvec2` · TAG_GLOBAL · [строка 3100](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3100)
- `greaterThan(uvec3 a, uvec3 b) → bvec3` · TAG_GLOBAL · [строка 3101](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3101)
- `greaterThan(uvec4 a, uvec4 b) → bvec4` · TAG_GLOBAL · [строка 3102](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3102)

## `greaterThanEqual`

- `greaterThanEqual(vec2 a, vec2 b) → bvec2` · TAG_GLOBAL · [строка 3120](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3120)
- `greaterThanEqual(vec3 a, vec3 b) → bvec3` · TAG_GLOBAL · [строка 3121](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3121)
- `greaterThanEqual(vec4 a, vec4 b) → bvec4` · TAG_GLOBAL · [строка 3122](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3122)
- `greaterThanEqual(ivec2 a, ivec2 b) → bvec2` · TAG_GLOBAL · [строка 3124](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3124)
- `greaterThanEqual(ivec3 a, ivec3 b) → bvec3` · TAG_GLOBAL · [строка 3125](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3125)
- `greaterThanEqual(ivec4 a, ivec4 b) → bvec4` · TAG_GLOBAL · [строка 3126](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3126)
- `greaterThanEqual(uvec2 a, uvec2 b) → bvec2` · TAG_GLOBAL · [строка 3128](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3128)
- `greaterThanEqual(uvec3 a, uvec3 b) → bvec3` · TAG_GLOBAL · [строка 3129](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3129)
- `greaterThanEqual(uvec4 a, uvec4 b) → bvec4` · TAG_GLOBAL · [строка 3130](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3130)

## `imulExtended`

- `imulExtended(int x, int y, int msb, int lsb) → void` · TAG_GLOBAL · high_end · [строка 3527](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3527)
- `imulExtended(ivec2 x, ivec2 y, ivec2 msb, ivec2 lsb) → void` · TAG_GLOBAL · high_end · [строка 3528](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3528)
- `imulExtended(ivec3 x, ivec3 y, ivec3 msb, ivec3 lsb) → void` · TAG_GLOBAL · high_end · [строка 3529](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3529)
- `imulExtended(ivec4 x, ivec4 y, ivec4 msb, ivec4 lsb) → void` · TAG_GLOBAL · high_end · [строка 3530](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3530)

## `int`

- `int(bool) → int` · TAG_GLOBAL · [строка 2514](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2514)
- `int(int) → int` · TAG_GLOBAL · [строка 2515](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2515)
- `int(uint) → int` · TAG_GLOBAL · [строка 2516](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2516)
- `int(float) → int` · TAG_GLOBAL · [строка 2517](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2517)

## `intBitsToFloat`

- `intBitsToFloat(int x) → float` · TAG_GLOBAL · [строка 2983](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2983)
- `intBitsToFloat(ivec2 x) → vec2` · TAG_GLOBAL · [строка 2984](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2984)
- `intBitsToFloat(ivec3 x) → vec3` · TAG_GLOBAL · [строка 2985](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2985)
- `intBitsToFloat(ivec4 x) → vec4` · TAG_GLOBAL · [строка 2986](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2986)

## `inverse`

- `inverse(mat2 m) → mat2` · TAG_GLOBAL · [строка 3072](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3072)
- `inverse(mat3 m) → mat3` · TAG_GLOBAL · [строка 3073](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3073)
- `inverse(mat4 m) → mat4` · TAG_GLOBAL · [строка 3074](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3074)

## `inversesqrt`

- `inversesqrt(float x) → float` · TAG_GLOBAL · [строка 2753](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2753)
- `inversesqrt(vec2 x) → vec2` · TAG_GLOBAL · [строка 2754](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2754)
- `inversesqrt(vec3 x) → vec3` · TAG_GLOBAL · [строка 2755](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2755)
- `inversesqrt(vec4 x) → vec4` · TAG_GLOBAL · [строка 2756](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2756)

## `isinf`

- `isinf(float x) → bool` · TAG_GLOBAL · [строка 2962](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2962)
- `isinf(vec2 x) → bvec2` · TAG_GLOBAL · [строка 2963](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2963)
- `isinf(vec3 x) → bvec3` · TAG_GLOBAL · [строка 2964](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2964)
- `isinf(vec4 x) → bvec4` · TAG_GLOBAL · [строка 2965](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2965)

## `isnan`

- `isnan(float x) → bool` · TAG_GLOBAL · [строка 2955](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2955)
- `isnan(vec2 x) → bvec2` · TAG_GLOBAL · [строка 2956](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2956)
- `isnan(vec3 x) → bvec3` · TAG_GLOBAL · [строка 2957](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2957)
- `isnan(vec4 x) → bvec4` · TAG_GLOBAL · [строка 2958](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2958)

## `ivec2`

- `ivec2(int) → ivec2` · TAG_GLOBAL · [строка 2474](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2474)
- `ivec2(int, int) → ivec2` · TAG_GLOBAL · [строка 2475](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2475)
- `ivec2(bvec2) → ivec2` · TAG_GLOBAL · [строка 2536](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2536)
- `ivec2(ivec2) → ivec2` · TAG_GLOBAL · [строка 2537](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2537)
- `ivec2(uvec2) → ivec2` · TAG_GLOBAL · [строка 2538](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2538)
- `ivec2(vec2) → ivec2` · TAG_GLOBAL · [строка 2539](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2539)

## `ivec3`

- `ivec3(int) → ivec3` · TAG_GLOBAL · [строка 2476](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2476)
- `ivec3(int, int, int) → ivec3` · TAG_GLOBAL · [строка 2477](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2477)
- `ivec3(ivec2, int) → ivec3` · TAG_GLOBAL · [строка 2478](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2478)
- `ivec3(int, ivec2) → ivec3` · TAG_GLOBAL · [строка 2479](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2479)
- `ivec3(bvec3) → ivec3` · TAG_GLOBAL · [строка 2556](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2556)
- `ivec3(ivec3) → ivec3` · TAG_GLOBAL · [строка 2557](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2557)
- `ivec3(uvec3) → ivec3` · TAG_GLOBAL · [строка 2558](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2558)
- `ivec3(vec3) → ivec3` · TAG_GLOBAL · [строка 2559](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2559)

## `ivec4`

- `ivec4(int) → ivec4` · TAG_GLOBAL · [строка 2480](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2480)
- `ivec4(int, int, int, int) → ivec4` · TAG_GLOBAL · [строка 2481](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2481)
- `ivec4(int, ivec2, int) → ivec4` · TAG_GLOBAL · [строка 2482](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2482)
- `ivec4(ivec2, int, int) → ivec4` · TAG_GLOBAL · [строка 2483](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2483)
- `ivec4(int, int, ivec2) → ivec4` · TAG_GLOBAL · [строка 2484](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2484)
- `ivec4(int, ivec3) → ivec4` · TAG_GLOBAL · [строка 2485](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2485)
- `ivec4(ivec3, int) → ivec4` · TAG_GLOBAL · [строка 2486](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2486)
- `ivec4(ivec2, ivec2) → ivec4` · TAG_GLOBAL · [строка 2487](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2487)
- `ivec4(bvec4) → ivec4` · TAG_GLOBAL · [строка 2576](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2576)
- `ivec4(ivec4) → ivec4` · TAG_GLOBAL · [строка 2577](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2577)
- `ivec4(uvec4) → ivec4` · TAG_GLOBAL · [строка 2578](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2578)
- `ivec4(vec4) → ivec4` · TAG_GLOBAL · [строка 2579](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2579)

## `ldexp`

- `ldexp(float x, int exp) → float` · TAG_GLOBAL · high_end · [строка 3548](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3548)
- `ldexp(vec2 x, ivec2 exp) → vec2` · TAG_GLOBAL · high_end · [строка 3549](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3549)
- `ldexp(vec3 x, ivec3 exp) → vec3` · TAG_GLOBAL · high_end · [строка 3550](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3550)
- `ldexp(vec4 x, ivec4 exp) → vec4` · TAG_GLOBAL · high_end · [строка 3551](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3551)

## `length`

- `length(float x) → float` · TAG_GLOBAL · [строка 2998](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2998)
- `length(vec2 x) → float` · TAG_GLOBAL · [строка 2999](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2999)
- `length(vec3 x) → float` · TAG_GLOBAL · [строка 3000](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3000)
- `length(vec4 x) → float` · TAG_GLOBAL · [строка 3001](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3001)
- `length() → int` · TAG_ARRAY · [строка 3422](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3422)

## `lessThan`

- `lessThan(vec2 a, vec2 b) → bvec2` · TAG_GLOBAL · [строка 3078](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3078)
- `lessThan(vec3 a, vec3 b) → bvec3` · TAG_GLOBAL · [строка 3079](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3079)
- `lessThan(vec4 a, vec4 b) → bvec4` · TAG_GLOBAL · [строка 3080](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3080)
- `lessThan(ivec2 a, ivec2 b) → bvec2` · TAG_GLOBAL · [строка 3082](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3082)
- `lessThan(ivec3 a, ivec3 b) → bvec3` · TAG_GLOBAL · [строка 3083](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3083)
- `lessThan(ivec4 a, ivec4 b) → bvec4` · TAG_GLOBAL · [строка 3084](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3084)
- `lessThan(uvec3 a, uvec3 b) → bvec3` · TAG_GLOBAL · [строка 3086](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3086)
- `lessThan(uvec4 a, uvec4 b) → bvec4` · TAG_GLOBAL · [строка 3087](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3087)
- `lessThan(uvec2 a, uvec2 b) → bvec2` · TAG_GLOBAL · [строка 3088](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3088)

## `lessThanEqual`

- `lessThanEqual(vec2 a, vec2 b) → bvec2` · TAG_GLOBAL · [строка 3106](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3106)
- `lessThanEqual(vec3 a, vec3 b) → bvec3` · TAG_GLOBAL · [строка 3107](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3107)
- `lessThanEqual(vec4 a, vec4 b) → bvec4` · TAG_GLOBAL · [строка 3108](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3108)
- `lessThanEqual(ivec2 a, ivec2 b) → bvec2` · TAG_GLOBAL · [строка 3110](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3110)
- `lessThanEqual(ivec3 a, ivec3 b) → bvec3` · TAG_GLOBAL · [строка 3111](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3111)
- `lessThanEqual(ivec4 a, ivec4 b) → bvec4` · TAG_GLOBAL · [строка 3112](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3112)
- `lessThanEqual(uvec2 a, uvec2 b) → bvec2` · TAG_GLOBAL · [строка 3114](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3114)
- `lessThanEqual(uvec3 a, uvec3 b) → bvec3` · TAG_GLOBAL · [строка 3115](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3115)
- `lessThanEqual(uvec4 a, uvec4 b) → bvec4` · TAG_GLOBAL · [строка 3116](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3116)

## `log`

- `log(float x) → float` · TAG_GLOBAL · [строка 2725](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2725)
- `log(vec2 x) → vec2` · TAG_GLOBAL · [строка 2726](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2726)
- `log(vec3 x) → vec3` · TAG_GLOBAL · [строка 2727](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2727)
- `log(vec4 x) → vec4` · TAG_GLOBAL · [строка 2728](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2728)

## `log2`

- `log2(float x) → float` · TAG_GLOBAL · [строка 2739](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2739)
- `log2(vec2 x) → vec2` · TAG_GLOBAL · [строка 2740](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2740)
- `log2(vec3 x) → vec3` · TAG_GLOBAL · [строка 2741](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2741)
- `log2(vec4 x) → vec4` · TAG_GLOBAL · [строка 2742](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2742)

## `mat2`

- `mat2(vec2, vec2) → mat2` · TAG_GLOBAL · [строка 2504](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2504)
- `mat2(float) → mat2` · TAG_GLOBAL · [строка 2508](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2508)
- `mat2(mat3) → mat2` · TAG_GLOBAL · [строка 2598](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2598)
- `mat2(mat4) → mat2` · TAG_GLOBAL · [строка 2599](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2599)

## `mat3`

- `mat3(vec3, vec3, vec3) → mat3` · TAG_GLOBAL · [строка 2505](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2505)
- `mat3(float) → mat3` · TAG_GLOBAL · [строка 2509](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2509)
- `mat3(mat2) → mat3` · TAG_GLOBAL · [строка 2600](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2600)
- `mat3(mat4) → mat3` · TAG_GLOBAL · [строка 2601](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2601)

## `mat4`

- `mat4(vec4, vec4, vec4, vec4) → mat4` · TAG_GLOBAL · [строка 2506](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2506)
- `mat4(float) → mat4` · TAG_GLOBAL · [строка 2510](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2510)
- `mat4(mat2) → mat4` · TAG_GLOBAL · [строка 2602](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2602)
- `mat4(mat3) → mat4` · TAG_GLOBAL · [строка 2603](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2603)

## `matrixCompMult`

- `matrixCompMult(mat2 a, mat2 b) → mat2` · TAG_GLOBAL · [строка 3048](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3048)
- `matrixCompMult(mat3 a, mat3 b) → mat3` · TAG_GLOBAL · [строка 3049](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3049)
- `matrixCompMult(mat4 a, mat4 b) → mat4` · TAG_GLOBAL · [строка 3050](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3050)

## `max`

- `max(float a, float b) → float` · TAG_GLOBAL · [строка 2870](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2870)
- `max(vec2 a, vec2 b) → vec2` · TAG_GLOBAL · [строка 2871](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2871)
- `max(vec2 a, float b) → vec2` · TAG_GLOBAL · [строка 2872](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2872)
- `max(vec3 a, vec3 b) → vec3` · TAG_GLOBAL · [строка 2873](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2873)
- `max(vec3 a, float b) → vec3` · TAG_GLOBAL · [строка 2874](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2874)
- `max(vec4 a, vec4 b) → vec4` · TAG_GLOBAL · [строка 2875](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2875)
- `max(vec4 a, float b) → vec4` · TAG_GLOBAL · [строка 2876](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2876)
- `max(int a, int b) → int` · TAG_GLOBAL · [строка 2878](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2878)
- `max(ivec2 a, ivec2 b) → ivec2` · TAG_GLOBAL · [строка 2879](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2879)
- `max(ivec2 a, int b) → ivec2` · TAG_GLOBAL · [строка 2880](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2880)
- `max(ivec3 a, ivec3 b) → ivec3` · TAG_GLOBAL · [строка 2881](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2881)
- `max(ivec3 a, int b) → ivec3` · TAG_GLOBAL · [строка 2882](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2882)
- `max(ivec4 a, ivec4 b) → ivec4` · TAG_GLOBAL · [строка 2883](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2883)
- `max(ivec4 a, int b) → ivec4` · TAG_GLOBAL · [строка 2884](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2884)
- `max(uint a, uint b) → uint` · TAG_GLOBAL · [строка 2886](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2886)
- `max(uvec2 a, uvec2 b) → uvec2` · TAG_GLOBAL · [строка 2887](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2887)
- `max(uvec2 a, uint b) → uvec2` · TAG_GLOBAL · [строка 2888](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2888)
- `max(uvec3 a, uvec3 b) → uvec3` · TAG_GLOBAL · [строка 2889](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2889)
- `max(uvec3 a, uint b) → uvec3` · TAG_GLOBAL · [строка 2890](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2890)
- `max(uvec4 a, uvec4 b) → uvec4` · TAG_GLOBAL · [строка 2891](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2891)
- `max(uvec4 a, uint b) → uvec4` · TAG_GLOBAL · [строка 2892](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2892)

## `min`

- `min(float a, float b) → float` · TAG_GLOBAL · [строка 2844](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2844)
- `min(vec2 a, vec2 b) → vec2` · TAG_GLOBAL · [строка 2845](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2845)
- `min(vec2 a, float b) → vec2` · TAG_GLOBAL · [строка 2846](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2846)
- `min(vec3 a, vec3 b) → vec3` · TAG_GLOBAL · [строка 2847](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2847)
- `min(vec3 a, float b) → vec3` · TAG_GLOBAL · [строка 2848](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2848)
- `min(vec4 a, vec4 b) → vec4` · TAG_GLOBAL · [строка 2849](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2849)
- `min(vec4 a, float b) → vec4` · TAG_GLOBAL · [строка 2850](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2850)
- `min(int a, int b) → int` · TAG_GLOBAL · [строка 2852](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2852)
- `min(ivec2 a, ivec2 b) → ivec2` · TAG_GLOBAL · [строка 2853](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2853)
- `min(ivec2 a, int b) → ivec2` · TAG_GLOBAL · [строка 2854](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2854)
- `min(ivec3 a, ivec3 b) → ivec3` · TAG_GLOBAL · [строка 2855](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2855)
- `min(ivec3 a, int b) → ivec3` · TAG_GLOBAL · [строка 2856](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2856)
- `min(ivec4 a, ivec4 b) → ivec4` · TAG_GLOBAL · [строка 2857](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2857)
- `min(ivec4 a, int b) → ivec4` · TAG_GLOBAL · [строка 2858](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2858)
- `min(uint a, uint b) → uint` · TAG_GLOBAL · [строка 2860](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2860)
- `min(uvec2 a, uvec2 b) → uvec2` · TAG_GLOBAL · [строка 2861](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2861)
- `min(uvec2 a, uint b) → uvec2` · TAG_GLOBAL · [строка 2862](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2862)
- `min(uvec3 a, uvec3 b) → uvec3` · TAG_GLOBAL · [строка 2863](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2863)
- `min(uvec3 a, uint b) → uvec3` · TAG_GLOBAL · [строка 2864](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2864)
- `min(uvec4 a, uvec4 b) → uvec4` · TAG_GLOBAL · [строка 2865](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2865)
- `min(uvec4 a, uint b) → uvec4` · TAG_GLOBAL · [строка 2866](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2866)

## `mix`

- `mix(float a, float b, float value) → float` · TAG_GLOBAL · [строка 2922](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2922)
- `mix(vec2 a, vec2 b, float value) → vec2` · TAG_GLOBAL · [строка 2923](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2923)
- `mix(vec2 a, vec2 b, bvec2 value) → vec2` · TAG_GLOBAL · [строка 2924](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2924)
- `mix(vec2 a, vec2 b, vec2 value) → vec2` · TAG_GLOBAL · [строка 2925](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2925)
- `mix(vec3 a, vec3 b, float value) → vec3` · TAG_GLOBAL · [строка 2926](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2926)
- `mix(vec3 a, vec3 b, bvec3 value) → vec3` · TAG_GLOBAL · [строка 2927](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2927)
- `mix(vec3 a, vec3 b, vec3 value) → vec3` · TAG_GLOBAL · [строка 2928](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2928)
- `mix(vec4 a, vec4 b, float value) → vec4` · TAG_GLOBAL · [строка 2929](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2929)
- `mix(vec4 a, vec4 b, bvec4 value) → vec4` · TAG_GLOBAL · [строка 2930](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2930)
- `mix(vec4 a, vec4 b, vec4 value) → vec4` · TAG_GLOBAL · [строка 2931](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2931)

## `mod`

- `mod(float x, float y) → float` · TAG_GLOBAL · [строка 2827](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2827)
- `mod(vec2 x, vec2 y) → vec2` · TAG_GLOBAL · [строка 2828](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2828)
- `mod(vec2 x, float y) → vec2` · TAG_GLOBAL · [строка 2829](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2829)
- `mod(vec3 x, vec3 y) → vec3` · TAG_GLOBAL · [строка 2830](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2830)
- `mod(vec3 x, float y) → vec3` · TAG_GLOBAL · [строка 2831](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2831)
- `mod(vec4 x, vec4 y) → vec4` · TAG_GLOBAL · [строка 2832](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2832)
- `mod(vec4 x, float y) → vec4` · TAG_GLOBAL · [строка 2833](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2833)

## `modf`

- `modf(float x, float i) → float` · TAG_GLOBAL · [строка 2837](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2837)
- `modf(vec2 x, vec2 i) → vec2` · TAG_GLOBAL · [строка 2838](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2838)
- `modf(vec3 x, vec3 i) → vec3` · TAG_GLOBAL · [строка 2839](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2839)
- `modf(vec4 x, vec4 i) → vec4` · TAG_GLOBAL · [строка 2840](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2840)

## `normalize`

- `normalize(float v) → float` · TAG_GLOBAL · [строка 3023](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3023)
- `normalize(vec2 v) → vec2` · TAG_GLOBAL · [строка 3024](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3024)
- `normalize(vec3 v) → vec3` · TAG_GLOBAL · [строка 3025](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3025)
- `normalize(vec4 v) → vec4` · TAG_GLOBAL · [строка 3026](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3026)

## `not`

- `not(bvec2 x) → bvec2` · TAG_GLOBAL · [строка 3182](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3182)
- `not(bvec3 x) → bvec3` · TAG_GLOBAL · [строка 3183](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3183)
- `not(bvec4 x) → bvec4` · TAG_GLOBAL · [строка 3184](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3184)

## `notEqual`

- `notEqual(vec2 a, vec2 b) → bvec2` · TAG_GLOBAL · [строка 3152](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3152)
- `notEqual(vec3 a, vec3 b) → bvec3` · TAG_GLOBAL · [строка 3153](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3153)
- `notEqual(vec4 a, vec4 b) → bvec4` · TAG_GLOBAL · [строка 3154](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3154)
- `notEqual(ivec2 a, ivec2 b) → bvec2` · TAG_GLOBAL · [строка 3156](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3156)
- `notEqual(ivec3 a, ivec3 b) → bvec3` · TAG_GLOBAL · [строка 3157](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3157)
- `notEqual(ivec4 a, ivec4 b) → bvec4` · TAG_GLOBAL · [строка 3158](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3158)
- `notEqual(uvec2 a, uvec2 b) → bvec2` · TAG_GLOBAL · [строка 3160](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3160)
- `notEqual(uvec3 a, uvec3 b) → bvec3` · TAG_GLOBAL · [строка 3161](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3161)
- `notEqual(uvec4 a, uvec4 b) → bvec4` · TAG_GLOBAL · [строка 3162](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3162)
- `notEqual(bvec2 a, bvec2 b) → bvec2` · TAG_GLOBAL · [строка 3164](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3164)
- `notEqual(bvec3 a, bvec3 b) → bvec3` · TAG_GLOBAL · [строка 3165](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3165)
- `notEqual(bvec4 a, bvec4 b) → bvec4` · TAG_GLOBAL · [строка 3166](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3166)

## `outerProduct`

- `outerProduct(vec2 c, vec2 r) → mat2` · TAG_GLOBAL · [строка 3054](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3054)
- `outerProduct(vec3 c, vec3 r) → mat3` · TAG_GLOBAL · [строка 3055](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3055)
- `outerProduct(vec4 c, vec4 r) → mat4` · TAG_GLOBAL · [строка 3056](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3056)

## `packHalf2x16`

- `packHalf2x16(vec2 v) → uint` · TAG_GLOBAL · [строка 3434](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3434)

## `packSnorm2x16`

- `packSnorm2x16(vec2 v) → uint` · TAG_GLOBAL · [строка 3436](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3436)

## `packSnorm4x8`

- `packSnorm4x8(vec4 v) → uint` · TAG_GLOBAL · [строка 3438](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3438)

## `packUnorm2x16`

- `packUnorm2x16(vec2 v) → uint` · TAG_GLOBAL · [строка 3435](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3435)

## `packUnorm4x8`

- `packUnorm4x8(vec4 v) → uint` · TAG_GLOBAL · [строка 3437](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3437)

## `pow`

- `pow(float x, float y) → float` · TAG_GLOBAL · [строка 2711](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2711)
- `pow(vec2 x, vec2 y) → vec2` · TAG_GLOBAL · [строка 2712](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2712)
- `pow(vec3 x, vec3 y) → vec3` · TAG_GLOBAL · [строка 2713](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2713)
- `pow(vec4 x, vec4 y) → vec4` · TAG_GLOBAL · [строка 2714](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2714)

## `radians`

- `radians(float degrees) → float` · TAG_GLOBAL · [строка 2608](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2608)
- `radians(vec2 degrees) → vec2` · TAG_GLOBAL · [строка 2609](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2609)
- `radians(vec3 degrees) → vec3` · TAG_GLOBAL · [строка 2610](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2610)
- `radians(vec4 degrees) → vec4` · TAG_GLOBAL · [строка 2611](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2611)

## `reflect`

- `reflect(vec2 I, vec2 N) → vec2` · TAG_GLOBAL · [строка 3030](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3030)
- `reflect(vec3 I, vec3 N) → vec3` · TAG_GLOBAL · [строка 3031](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3031)
- `reflect(vec4 I, vec4 N) → vec4` · TAG_GLOBAL · [строка 3032](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3032)

## `refract`

- `refract(vec2 I, vec2 N, float eta) → vec2` · TAG_GLOBAL · [строка 3036](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3036)
- `refract(vec3 I, vec3 N, float eta) → vec3` · TAG_GLOBAL · [строка 3037](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3037)
- `refract(vec4 I, vec4 N, float eta) → vec4` · TAG_GLOBAL · [строка 3038](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3038)

## `round`

- `round(float x) → float` · TAG_GLOBAL · [строка 2799](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2799)
- `round(vec2 x) → vec2` · TAG_GLOBAL · [строка 2800](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2800)
- `round(vec3 x) → vec3` · TAG_GLOBAL · [строка 2801](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2801)
- `round(vec4 x) → vec4` · TAG_GLOBAL · [строка 2802](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2802)

## `roundEven`

- `roundEven(float x) → float` · TAG_GLOBAL · [строка 2806](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2806)
- `roundEven(vec2 x) → vec2` · TAG_GLOBAL · [строка 2807](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2807)
- `roundEven(vec3 x) → vec3` · TAG_GLOBAL · [строка 2808](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2808)
- `roundEven(vec4 x) → vec4` · TAG_GLOBAL · [строка 2809](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2809)

## `sign`

- `sign(float x) → float` · TAG_GLOBAL · [строка 2773](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2773)
- `sign(vec2 x) → vec2` · TAG_GLOBAL · [строка 2774](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2774)
- `sign(vec3 x) → vec3` · TAG_GLOBAL · [строка 2775](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2775)
- `sign(vec4 x) → vec4` · TAG_GLOBAL · [строка 2776](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2776)
- `sign(int x) → int` · TAG_GLOBAL · [строка 2778](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2778)
- `sign(ivec2 x) → ivec2` · TAG_GLOBAL · [строка 2779](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2779)
- `sign(ivec3 x) → ivec3` · TAG_GLOBAL · [строка 2780](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2780)
- `sign(ivec4 x) → ivec4` · TAG_GLOBAL · [строка 2781](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2781)

## `sin`

- `sin(float angle) → float` · TAG_GLOBAL · [строка 2622](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2622)
- `sin(vec2 angle) → vec2` · TAG_GLOBAL · [строка 2623](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2623)
- `sin(vec3 angle) → vec3` · TAG_GLOBAL · [строка 2624](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2624)
- `sin(vec4 angle) → vec4` · TAG_GLOBAL · [строка 2625](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2625)

## `sinh`

- `sinh(float x) → float` · TAG_GLOBAL · [строка 2668](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2668)
- `sinh(vec2 x) → vec2` · TAG_GLOBAL · [строка 2669](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2669)
- `sinh(vec3 x) → vec3` · TAG_GLOBAL · [строка 2670](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2670)
- `sinh(vec4 x) → vec4` · TAG_GLOBAL · [строка 2671](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2671)

## `smoothstep`

- `smoothstep(float edge0, float edge1, float value) → float` · TAG_GLOBAL · [строка 2945](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2945)
- `smoothstep(vec2 edge0, vec2 edge1, vec2 value) → vec2` · TAG_GLOBAL · [строка 2946](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2946)
- `smoothstep(vec3 edge0, vec3 edge1, vec3 value) → vec3` · TAG_GLOBAL · [строка 2947](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2947)
- `smoothstep(vec4 edge0, vec4 edge1, vec4 value) → vec4` · TAG_GLOBAL · [строка 2948](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2948)
- `smoothstep(float edge0, float edge1, vec2 value) → vec2` · TAG_GLOBAL · [строка 2949](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2949)
- `smoothstep(float edge0, float edge1, vec3 value) → vec3` · TAG_GLOBAL · [строка 2950](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2950)
- `smoothstep(float edge0, float edge1, vec4 value) → vec4` · TAG_GLOBAL · [строка 2951](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2951)

## `sqrt`

- `sqrt(float x) → float` · TAG_GLOBAL · [строка 2746](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2746)
- `sqrt(vec2 x) → vec2` · TAG_GLOBAL · [строка 2747](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2747)
- `sqrt(vec3 x) → vec3` · TAG_GLOBAL · [строка 2748](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2748)
- `sqrt(vec4 x) → vec4` · TAG_GLOBAL · [строка 2749](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2749)

## `step`

- `step(float edge, float x) → float` · TAG_GLOBAL · [строка 2935](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2935)
- `step(vec2 edge, vec2 x) → vec2` · TAG_GLOBAL · [строка 2936](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2936)
- `step(vec3 edge, vec3 x) → vec3` · TAG_GLOBAL · [строка 2937](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2937)
- `step(vec4 edge, vec4 x) → vec4` · TAG_GLOBAL · [строка 2938](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2938)
- `step(float edge, vec2 x) → vec2` · TAG_GLOBAL · [строка 2939](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2939)
- `step(float edge, vec3 x) → vec3` · TAG_GLOBAL · [строка 2940](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2940)
- `step(float edge, vec4 x) → vec4` · TAG_GLOBAL · [строка 2941](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2941)

## `tan`

- `tan(float angle) → float` · TAG_GLOBAL · [строка 2636](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2636)
- `tan(vec2 angle) → vec2` · TAG_GLOBAL · [строка 2637](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2637)
- `tan(vec3 angle) → vec3` · TAG_GLOBAL · [строка 2638](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2638)
- `tan(vec4 angle) → vec4` · TAG_GLOBAL · [строка 2639](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2639)

## `tanh`

- `tanh(float x) → float` · TAG_GLOBAL · [строка 2682](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2682)
- `tanh(vec2 x) → vec2` · TAG_GLOBAL · [строка 2683](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2683)
- `tanh(vec3 x) → vec3` · TAG_GLOBAL · [строка 2684](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2684)
- `tanh(vec4 x) → vec4` · TAG_GLOBAL · [строка 2685](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2685)

## `texelFetch`

- `texelFetch(sampler2d sampler, ivec2 coords, int lod) → vec4` · TAG_GLOBAL · [строка 3265](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3265)
- `texelFetch(isampler2d sampler, ivec2 coords, int lod) → ivec4` · TAG_GLOBAL · [строка 3266](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3266)
- `texelFetch(usampler2d sampler, ivec2 coords, int lod) → uvec4` · TAG_GLOBAL · [строка 3267](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3267)
- `texelFetch(sampler2darray sampler, ivec3 coords, int lod) → vec4` · TAG_GLOBAL · [строка 3268](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3268)
- `texelFetch(isampler2darray sampler, ivec3 coords, int lod) → ivec4` · TAG_GLOBAL · [строка 3269](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3269)
- `texelFetch(usampler2darray sampler, ivec3 coords, int lod) → uvec4` · TAG_GLOBAL · [строка 3270](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3270)
- `texelFetch(sampler3d sampler, ivec3 coords, int lod) → vec4` · TAG_GLOBAL · [строка 3271](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3271)
- `texelFetch(isampler3d sampler, ivec3 coords, int lod) → ivec4` · TAG_GLOBAL · [строка 3272](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3272)
- `texelFetch(usampler3d sampler, ivec3 coords, int lod) → uvec4` · TAG_GLOBAL · [строка 3273](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3273)

## `texture`

- `texture(sampler2d sampler, vec2 coords) → vec4` · TAG_GLOBAL · [строка 3203](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3203)
- `texture(sampler2d sampler, vec2 coords, float bias) → vec4` · TAG_GLOBAL · [строка 3204](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3204)
- `texture(usampler2d sampler, vec2 coords) → uvec4` · TAG_GLOBAL · [строка 3205](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3205)
- `texture(usampler2d sampler, vec2 coords, float bias) → uvec4` · TAG_GLOBAL · [строка 3206](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3206)
- `texture(isampler2d sampler, vec2 coords) → ivec4` · TAG_GLOBAL · [строка 3207](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3207)
- `texture(isampler2d sampler, vec2 coords, float bias) → ivec4` · TAG_GLOBAL · [строка 3208](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3208)
- `texture(sampler2darray sampler, vec3 coords) → vec4` · TAG_GLOBAL · [строка 3209](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3209)
- `texture(sampler2darray sampler, vec3 coords, float bias) → vec4` · TAG_GLOBAL · [строка 3210](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3210)
- `texture(usampler2darray sampler, vec3 coords) → uvec4` · TAG_GLOBAL · [строка 3211](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3211)
- `texture(usampler2darray sampler, vec3 coords, float bias) → uvec4` · TAG_GLOBAL · [строка 3212](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3212)
- `texture(isampler2darray sampler, vec3 coords) → ivec4` · TAG_GLOBAL · [строка 3213](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3213)
- `texture(isampler2darray sampler, vec3 coords, float bias) → ivec4` · TAG_GLOBAL · [строка 3214](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3214)
- `texture(sampler3d sampler, vec3 coords) → vec4` · TAG_GLOBAL · [строка 3215](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3215)
- `texture(sampler3d sampler, vec3 coords, float bias) → vec4` · TAG_GLOBAL · [строка 3216](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3216)
- `texture(usampler3d sampler, vec3 coords) → uvec4` · TAG_GLOBAL · [строка 3217](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3217)
- `texture(usampler3d sampler, vec3 coords, float bias) → uvec4` · TAG_GLOBAL · [строка 3218](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3218)
- `texture(isampler3d sampler, vec3 coords) → ivec4` · TAG_GLOBAL · [строка 3219](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3219)
- `texture(isampler3d sampler, vec3 coords, float bias) → ivec4` · TAG_GLOBAL · [строка 3220](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3220)
- `texture(samplercube sampler, vec3 coords) → vec4` · TAG_GLOBAL · [строка 3221](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3221)
- `texture(samplercube sampler, vec3 coords, float bias) → vec4` · TAG_GLOBAL · [строка 3222](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3222)
- `texture(samplercubearray sampler, vec4 coords) → vec4` · TAG_GLOBAL · [строка 3223](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3223)
- `texture(samplercubearray sampler, vec4 coords, float bias) → vec4` · TAG_GLOBAL · [строка 3224](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3224)
- `texture(samplerext sampler, vec2 coords) → vec4` · TAG_GLOBAL · [строка 3225](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3225)
- `texture(samplerext sampler, vec2 coords, float bias) → vec4` · TAG_GLOBAL · [строка 3226](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3226)

## `textureGather`

- `textureGather(sampler2d sampler, vec2 coords) → vec4` · TAG_GLOBAL · high_end · [строка 3315](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3315)
- `textureGather(isampler2d sampler, vec2 coords) → ivec4` · TAG_GLOBAL · high_end · [строка 3316](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3316)
- `textureGather(usampler2d sampler, vec2 coords) → uvec4` · TAG_GLOBAL · high_end · [строка 3317](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3317)
- `textureGather(sampler2d sampler, vec2 coords, int comp) → vec4` · TAG_GLOBAL · high_end · [строка 3318](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3318)
- `textureGather(isampler2d sampler, vec2 coords, int comp) → ivec4` · TAG_GLOBAL · high_end · [строка 3319](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3319)
- `textureGather(usampler2d sampler, vec2 coords, int comp) → uvec4` · TAG_GLOBAL · high_end · [строка 3320](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3320)
- `textureGather(sampler2darray sampler, vec3 coords) → vec4` · TAG_GLOBAL · high_end · [строка 3321](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3321)
- `textureGather(isampler2darray sampler, vec3 coords) → ivec4` · TAG_GLOBAL · high_end · [строка 3322](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3322)
- `textureGather(usampler2darray sampler, vec3 coords) → uvec4` · TAG_GLOBAL · high_end · [строка 3323](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3323)
- `textureGather(sampler2darray sampler, vec3 coords, int comp) → vec4` · TAG_GLOBAL · high_end · [строка 3324](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3324)
- `textureGather(isampler2darray sampler, vec3 coords, int comp) → ivec4` · TAG_GLOBAL · high_end · [строка 3325](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3325)
- `textureGather(usampler2darray sampler, vec3 coords, int comp) → uvec4` · TAG_GLOBAL · high_end · [строка 3326](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3326)
- `textureGather(samplercube sampler, vec3 coords) → vec4` · TAG_GLOBAL · high_end · [строка 3327](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3327)
- `textureGather(samplercube sampler, vec3 coords, int comp) → vec4` · TAG_GLOBAL · high_end · [строка 3328](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3328)

## `textureGrad`

- `textureGrad(sampler2d sampler, vec2 coords, vec2 dPdx, vec2 dPdy) → vec4` · TAG_GLOBAL · [строка 3289](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3289)
- `textureGrad(isampler2d sampler, vec2 coords, vec2 dPdx, vec2 dPdy) → ivec4` · TAG_GLOBAL · [строка 3290](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3290)
- `textureGrad(usampler2d sampler, vec2 coords, vec2 dPdx, vec2 dPdy) → uvec4` · TAG_GLOBAL · [строка 3291](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3291)
- `textureGrad(sampler2darray sampler, vec3 coords, vec2 dPdx, vec2 dPdy) → vec4` · TAG_GLOBAL · [строка 3292](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3292)
- `textureGrad(isampler2darray sampler, vec3 coords, vec2 dPdx, vec2 dPdy) → ivec4` · TAG_GLOBAL · [строка 3293](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3293)
- `textureGrad(usampler2darray sampler, vec3 coords, vec2 dPdx, vec2 dPdy) → uvec4` · TAG_GLOBAL · [строка 3294](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3294)
- `textureGrad(sampler3d sampler, vec3 coords, vec3 dPdx, vec3 dPdy) → vec4` · TAG_GLOBAL · [строка 3295](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3295)
- `textureGrad(isampler3d sampler, vec3 coords, vec3 dPdx, vec3 dPdy) → ivec4` · TAG_GLOBAL · [строка 3296](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3296)
- `textureGrad(usampler3d sampler, vec3 coords, vec3 dPdx, vec3 dPdy) → uvec4` · TAG_GLOBAL · [строка 3297](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3297)
- `textureGrad(samplercube sampler, vec3 coords, vec3 dPdx, vec3 dPdy) → vec4` · TAG_GLOBAL · [строка 3298](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3298)
- `textureGrad(samplercubearray sampler, vec4 coords, vec3 dPdx, vec3 dPdy) → vec4` · TAG_GLOBAL · [строка 3299](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3299)

## `textureLod`

- `textureLod(sampler2d sampler, vec2 coords, float lod) → vec4` · TAG_GLOBAL · [строка 3251](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3251)
- `textureLod(isampler2d sampler, vec2 coords, float lod) → ivec4` · TAG_GLOBAL · [строка 3252](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3252)
- `textureLod(usampler2d sampler, vec2 coords, float lod) → uvec4` · TAG_GLOBAL · [строка 3253](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3253)
- `textureLod(sampler2darray sampler, vec3 coords, float lod) → vec4` · TAG_GLOBAL · [строка 3254](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3254)
- `textureLod(isampler2darray sampler, vec3 coords, float lod) → ivec4` · TAG_GLOBAL · [строка 3255](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3255)
- `textureLod(usampler2darray sampler, vec3 coords, float lod) → uvec4` · TAG_GLOBAL · [строка 3256](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3256)
- `textureLod(sampler3d sampler, vec3 coords, float lod) → vec4` · TAG_GLOBAL · [строка 3257](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3257)
- `textureLod(isampler3d sampler, vec3 coords, float lod) → ivec4` · TAG_GLOBAL · [строка 3258](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3258)
- `textureLod(usampler3d sampler, vec3 coords, float lod) → uvec4` · TAG_GLOBAL · [строка 3259](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3259)
- `textureLod(samplercube sampler, vec3 coords, float lod) → vec4` · TAG_GLOBAL · [строка 3260](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3260)
- `textureLod(samplercubearray sampler, vec4 coords, float lod) → vec4` · TAG_GLOBAL · [строка 3261](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3261)

## `textureProj`

- `textureProj(sampler2d sampler, vec3 coords) → vec4` · TAG_GLOBAL · [строка 3230](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3230)
- `textureProj(sampler2d sampler, vec4 coords) → vec4` · TAG_GLOBAL · [строка 3231](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3231)
- `textureProj(sampler2d sampler, vec3 coords, float bias) → vec4` · TAG_GLOBAL · [строка 3232](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3232)
- `textureProj(sampler2d sampler, vec4 coords, float bias) → vec4` · TAG_GLOBAL · [строка 3233](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3233)
- `textureProj(isampler2d sampler, vec3 coords) → ivec4` · TAG_GLOBAL · [строка 3234](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3234)
- `textureProj(isampler2d sampler, vec4 coords) → ivec4` · TAG_GLOBAL · [строка 3235](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3235)
- `textureProj(isampler2d sampler, vec3 coords, float bias) → ivec4` · TAG_GLOBAL · [строка 3236](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3236)
- `textureProj(isampler2d sampler, vec4 coords, float bias) → ivec4` · TAG_GLOBAL · [строка 3237](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3237)
- `textureProj(usampler2d sampler, vec3 coords) → uvec4` · TAG_GLOBAL · [строка 3238](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3238)
- `textureProj(usampler2d sampler, vec4 coords) → uvec4` · TAG_GLOBAL · [строка 3239](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3239)
- `textureProj(usampler2d sampler, vec3 coords, float bias) → uvec4` · TAG_GLOBAL · [строка 3240](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3240)
- `textureProj(usampler2d sampler, vec4 coords, float bias) → uvec4` · TAG_GLOBAL · [строка 3241](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3241)
- `textureProj(sampler3d sampler, vec4 coords) → vec4` · TAG_GLOBAL · [строка 3242](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3242)
- `textureProj(sampler3d sampler, vec4 coords, float bias) → vec4` · TAG_GLOBAL · [строка 3243](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3243)
- `textureProj(isampler3d sampler, vec4 coords) → ivec4` · TAG_GLOBAL · [строка 3244](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3244)
- `textureProj(isampler3d sampler, vec4 coords, float bias) → ivec4` · TAG_GLOBAL · [строка 3245](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3245)
- `textureProj(usampler3d sampler, vec4 coords) → uvec4` · TAG_GLOBAL · [строка 3246](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3246)
- `textureProj(usampler3d sampler, vec4 coords, float bias) → uvec4` · TAG_GLOBAL · [строка 3247](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3247)

## `textureProjGrad`

- `textureProjGrad(sampler2d sampler, vec3 coords, vec2 dPdx, vec2 dPdy) → vec4` · TAG_GLOBAL · [строка 3303](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3303)
- `textureProjGrad(sampler2d sampler, vec4 coords, vec2 dPdx, vec2 dPdy) → vec4` · TAG_GLOBAL · [строка 3304](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3304)
- `textureProjGrad(isampler2d sampler, vec3 coords, vec2 dPdx, vec2 dPdy) → ivec4` · TAG_GLOBAL · [строка 3305](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3305)
- `textureProjGrad(isampler2d sampler, vec4 coords, vec2 dPdx, vec2 dPdy) → ivec4` · TAG_GLOBAL · [строка 3306](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3306)
- `textureProjGrad(usampler2d sampler, vec3 coords, vec2 dPdx, vec2 dPdy) → uvec4` · TAG_GLOBAL · [строка 3307](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3307)
- `textureProjGrad(usampler2d sampler, vec4 coords, vec2 dPdx, vec2 dPdy) → uvec4` · TAG_GLOBAL · [строка 3308](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3308)
- `textureProjGrad(sampler3d sampler, vec4 coords, vec3 dPdx, vec3 dPdy) → vec4` · TAG_GLOBAL · [строка 3309](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3309)
- `textureProjGrad(isampler3d sampler, vec4 coords, vec3 dPdx, vec3 dPdy) → ivec4` · TAG_GLOBAL · [строка 3310](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3310)
- `textureProjGrad(usampler3d sampler, vec4 coords, vec3 dPdx, vec3 dPdy) → uvec4` · TAG_GLOBAL · [строка 3311](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3311)

## `textureProjLod`

- `textureProjLod(sampler2d sampler, vec3 coords, float lod) → vec4` · TAG_GLOBAL · [строка 3277](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3277)
- `textureProjLod(sampler2d sampler, vec4 coords, float lod) → vec4` · TAG_GLOBAL · [строка 3278](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3278)
- `textureProjLod(isampler2d sampler, vec3 coords, float lod) → ivec4` · TAG_GLOBAL · [строка 3279](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3279)
- `textureProjLod(isampler2d sampler, vec4 coords, float lod) → ivec4` · TAG_GLOBAL · [строка 3280](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3280)
- `textureProjLod(usampler2d sampler, vec3 coords, float lod) → uvec4` · TAG_GLOBAL · [строка 3281](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3281)
- `textureProjLod(usampler2d sampler, vec4 coords, float lod) → uvec4` · TAG_GLOBAL · [строка 3282](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3282)
- `textureProjLod(sampler3d sampler, vec4 coords, float lod) → vec4` · TAG_GLOBAL · [строка 3283](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3283)
- `textureProjLod(isampler3d sampler, vec4 coords, float lod) → ivec4` · TAG_GLOBAL · [строка 3284](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3284)
- `textureProjLod(usampler3d sampler, vec4 coords, float lod) → uvec4` · TAG_GLOBAL · [строка 3285](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3285)

## `textureQueryLevels`

- `textureQueryLevels(sampler2d sampler) → int` · TAG_GLOBAL · high_end · [строка 3345](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3345)
- `textureQueryLevels(isampler2d sampler) → int` · TAG_GLOBAL · high_end · [строка 3346](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3346)
- `textureQueryLevels(usampler2d sampler) → int` · TAG_GLOBAL · high_end · [строка 3347](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3347)
- `textureQueryLevels(sampler2darray sampler) → int` · TAG_GLOBAL · high_end · [строка 3348](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3348)
- `textureQueryLevels(isampler2darray sampler) → int` · TAG_GLOBAL · high_end · [строка 3349](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3349)
- `textureQueryLevels(usampler2darray sampler) → int` · TAG_GLOBAL · high_end · [строка 3350](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3350)
- `textureQueryLevels(sampler3d sampler) → int` · TAG_GLOBAL · high_end · [строка 3351](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3351)
- `textureQueryLevels(isampler3d sampler) → int` · TAG_GLOBAL · high_end · [строка 3352](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3352)
- `textureQueryLevels(usampler3d sampler) → int` · TAG_GLOBAL · high_end · [строка 3353](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3353)
- `textureQueryLevels(samplercube sampler) → int` · TAG_GLOBAL · high_end · [строка 3354](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3354)

## `textureQueryLod`

- `textureQueryLod(sampler2d sampler, vec2 coords) → vec2` · TAG_GLOBAL · high_end · [строка 3332](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3332)
- `textureQueryLod(isampler2d sampler, vec2 coords) → vec2` · TAG_GLOBAL · high_end · [строка 3333](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3333)
- `textureQueryLod(usampler2d sampler, vec2 coords) → vec2` · TAG_GLOBAL · high_end · [строка 3334](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3334)
- `textureQueryLod(sampler2darray sampler, vec2 coords) → vec2` · TAG_GLOBAL · high_end · [строка 3335](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3335)
- `textureQueryLod(isampler2darray sampler, vec2 coords) → vec2` · TAG_GLOBAL · high_end · [строка 3336](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3336)
- `textureQueryLod(usampler2darray sampler, vec2 coords) → vec2` · TAG_GLOBAL · high_end · [строка 3337](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3337)
- `textureQueryLod(sampler3d sampler, vec3 coords) → vec2` · TAG_GLOBAL · high_end · [строка 3338](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3338)
- `textureQueryLod(isampler3d sampler, vec3 coords) → vec2` · TAG_GLOBAL · high_end · [строка 3339](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3339)
- `textureQueryLod(usampler3d sampler, vec3 coords) → vec2` · TAG_GLOBAL · high_end · [строка 3340](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3340)
- `textureQueryLod(samplercube sampler, vec3 coords) → vec2` · TAG_GLOBAL · high_end · [строка 3341](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3341)

## `textureSize`

- `textureSize(sampler2d sampler, int lod) → ivec2` · TAG_GLOBAL · [строка 3189](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3189)
- `textureSize(isampler2d sampler, int lod) → ivec2` · TAG_GLOBAL · [строка 3190](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3190)
- `textureSize(usampler2d sampler, int lod) → ivec2` · TAG_GLOBAL · [строка 3191](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3191)
- `textureSize(sampler2darray sampler, int lod) → ivec3` · TAG_GLOBAL · [строка 3192](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3192)
- `textureSize(isampler2darray sampler, int lod) → ivec3` · TAG_GLOBAL · [строка 3193](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3193)
- `textureSize(usampler2darray sampler, int lod) → ivec3` · TAG_GLOBAL · [строка 3194](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3194)
- `textureSize(sampler3d sampler, int lod) → ivec3` · TAG_GLOBAL · [строка 3195](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3195)
- `textureSize(isampler3d sampler, int lod) → ivec3` · TAG_GLOBAL · [строка 3196](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3196)
- `textureSize(usampler3d sampler, int lod) → ivec3` · TAG_GLOBAL · [строка 3197](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3197)
- `textureSize(samplercube sampler, int lod) → ivec2` · TAG_GLOBAL · [строка 3198](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3198)
- `textureSize(samplercubearray sampler, int lod) → ivec2` · TAG_GLOBAL · [строка 3199](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3199)

## `transpose`

- `transpose(mat2 m) → mat2` · TAG_GLOBAL · [строка 3060](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3060)
- `transpose(mat3 m) → mat3` · TAG_GLOBAL · [строка 3061](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3061)
- `transpose(mat4 m) → mat4` · TAG_GLOBAL · [строка 3062](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3062)

## `trunc`

- `trunc(float x) → float` · TAG_GLOBAL · [строка 2792](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2792)
- `trunc(vec2 x) → vec2` · TAG_GLOBAL · [строка 2793](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2793)
- `trunc(vec3 x) → vec3` · TAG_GLOBAL · [строка 2794](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2794)
- `trunc(vec4 x) → vec4` · TAG_GLOBAL · [строка 2795](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2795)

## `uaddCarry`

- `uaddCarry(uint x, uint y, uint carry) → uint` · TAG_GLOBAL · high_end · [строка 3534](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3534)
- `uaddCarry(uvec2 x, uvec2 y, uvec2 carry) → uvec2` · TAG_GLOBAL · high_end · [строка 3535](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3535)
- `uaddCarry(uvec3 x, uvec3 y, uvec3 carry) → uvec3` · TAG_GLOBAL · high_end · [строка 3536](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3536)
- `uaddCarry(uvec4 x, uvec4 y, uvec4 carry) → uvec4` · TAG_GLOBAL · high_end · [строка 3537](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3537)

## `uint`

- `uint(bool) → uint` · TAG_GLOBAL · [строка 2524](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2524)
- `uint(int) → uint` · TAG_GLOBAL · [строка 2525](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2525)
- `uint(uint) → uint` · TAG_GLOBAL · [строка 2526](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2526)
- `uint(float) → uint` · TAG_GLOBAL · [строка 2527](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2527)

## `uintBitsToFloat`

- `uintBitsToFloat(uint x) → float` · TAG_GLOBAL · [строка 2990](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2990)
- `uintBitsToFloat(uvec2 x) → vec2` · TAG_GLOBAL · [строка 2991](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2991)
- `uintBitsToFloat(uvec3 x) → vec3` · TAG_GLOBAL · [строка 2992](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2992)
- `uintBitsToFloat(uvec4 x) → vec4` · TAG_GLOBAL · [строка 2993](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2993)

## `umulExtended`

- `umulExtended(uint x, uint y, uint msb, uint lsb) → void` · TAG_GLOBAL · high_end · [строка 3520](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3520)
- `umulExtended(uvec2 x, uvec2 y, uvec2 msb, uvec2 lsb) → void` · TAG_GLOBAL · high_end · [строка 3521](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3521)
- `umulExtended(uvec3 x, uvec3 y, uvec3 msb, uvec3 lsb) → void` · TAG_GLOBAL · high_end · [строка 3522](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3522)
- `umulExtended(uvec4 x, uvec4 y, uvec4 msb, uvec4 lsb) → void` · TAG_GLOBAL · high_end · [строка 3523](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3523)

## `unpackHalf2x16`

- `unpackHalf2x16(uint v) → vec2` · TAG_GLOBAL · [строка 3440](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3440)

## `unpackSnorm2x16`

- `unpackSnorm2x16(uint v) → vec2` · TAG_GLOBAL · [строка 3442](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3442)

## `unpackSnorm4x8`

- `unpackSnorm4x8(uint v) → vec4` · TAG_GLOBAL · [строка 3444](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3444)

## `unpackUnorm2x16`

- `unpackUnorm2x16(uint v) → vec2` · TAG_GLOBAL · [строка 3441](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3441)

## `unpackUnorm4x8`

- `unpackUnorm4x8(uint v) → vec4` · TAG_GLOBAL · [строка 3443](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3443)

## `usubBorrow`

- `usubBorrow(uint x, uint y, uint borrow) → uint` · TAG_GLOBAL · high_end · [строка 3541](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3541)
- `usubBorrow(uvec2 x, uvec2 y, uvec2 borrow) → uvec2` · TAG_GLOBAL · high_end · [строка 3542](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3542)
- `usubBorrow(uvec3 x, uvec3 y, uvec3 borrow) → uvec3` · TAG_GLOBAL · high_end · [строка 3543](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3543)
- `usubBorrow(uvec4 x, uvec4 y, uvec4 borrow) → uvec4` · TAG_GLOBAL · high_end · [строка 3544](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L3544)

## `uvec2`

- `uvec2(uint) → uvec2` · TAG_GLOBAL · [строка 2489](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2489)
- `uvec2(uint, uint) → uvec2` · TAG_GLOBAL · [строка 2490](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2490)
- `uvec2(bvec2) → uvec2` · TAG_GLOBAL · [строка 2546](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2546)
- `uvec2(ivec2) → uvec2` · TAG_GLOBAL · [строка 2547](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2547)
- `uvec2(uvec2) → uvec2` · TAG_GLOBAL · [строка 2548](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2548)
- `uvec2(vec2) → uvec2` · TAG_GLOBAL · [строка 2549](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2549)

## `uvec3`

- `uvec3(uint) → uvec3` · TAG_GLOBAL · [строка 2491](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2491)
- `uvec3(uint, uint, uint) → uvec3` · TAG_GLOBAL · [строка 2492](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2492)
- `uvec3(uvec2, uint) → uvec3` · TAG_GLOBAL · [строка 2493](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2493)
- `uvec3(uint, uvec2) → uvec3` · TAG_GLOBAL · [строка 2494](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2494)
- `uvec3(bvec3) → uvec3` · TAG_GLOBAL · [строка 2566](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2566)
- `uvec3(ivec3) → uvec3` · TAG_GLOBAL · [строка 2567](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2567)
- `uvec3(uvec3) → uvec3` · TAG_GLOBAL · [строка 2568](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2568)
- `uvec3(vec3) → uvec3` · TAG_GLOBAL · [строка 2569](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2569)

## `uvec4`

- `uvec4(uint) → uvec4` · TAG_GLOBAL · [строка 2495](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2495)
- `uvec4(uint, uint, uint, uint) → uvec4` · TAG_GLOBAL · [строка 2496](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2496)
- `uvec4(uint, uvec2, uint) → uvec4` · TAG_GLOBAL · [строка 2497](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2497)
- `uvec4(uvec2, uint, uint) → uvec4` · TAG_GLOBAL · [строка 2498](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2498)
- `uvec4(uint, uint, uvec2) → uvec4` · TAG_GLOBAL · [строка 2499](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2499)
- `uvec4(uint, uvec3) → uvec4` · TAG_GLOBAL · [строка 2500](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2500)
- `uvec4(uvec3, uint) → uvec4` · TAG_GLOBAL · [строка 2501](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2501)
- `uvec4(uvec2, uvec2) → uvec4` · TAG_GLOBAL · [строка 2502](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2502)
- `uvec4(bvec4) → uvec4` · TAG_GLOBAL · [строка 2586](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2586)
- `uvec4(ivec4) → uvec4` · TAG_GLOBAL · [строка 2587](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2587)
- `uvec4(uvec4) → uvec4` · TAG_GLOBAL · [строка 2588](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2588)
- `uvec4(vec4) → uvec4` · TAG_GLOBAL · [строка 2589](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2589)

## `vec2`

- `vec2(float) → vec2` · TAG_GLOBAL · [строка 2459](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2459)
- `vec2(float, float) → vec2` · TAG_GLOBAL · [строка 2460](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2460)
- `vec2(bvec2) → vec2` · TAG_GLOBAL · [строка 2541](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2541)
- `vec2(ivec2) → vec2` · TAG_GLOBAL · [строка 2542](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2542)
- `vec2(uvec2) → vec2` · TAG_GLOBAL · [строка 2543](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2543)
- `vec2(vec2) → vec2` · TAG_GLOBAL · [строка 2544](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2544)

## `vec3`

- `vec3(float) → vec3` · TAG_GLOBAL · [строка 2461](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2461)
- `vec3(float, float, float) → vec3` · TAG_GLOBAL · [строка 2462](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2462)
- `vec3(vec2, float) → vec3` · TAG_GLOBAL · [строка 2463](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2463)
- `vec3(float, vec2) → vec3` · TAG_GLOBAL · [строка 2464](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2464)
- `vec3(bvec3) → vec3` · TAG_GLOBAL · [строка 2561](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2561)
- `vec3(ivec3) → vec3` · TAG_GLOBAL · [строка 2562](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2562)
- `vec3(uvec3) → vec3` · TAG_GLOBAL · [строка 2563](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2563)
- `vec3(vec3) → vec3` · TAG_GLOBAL · [строка 2564](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2564)

## `vec4`

- `vec4(float) → vec4` · TAG_GLOBAL · [строка 2465](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2465)
- `vec4(float, float, float, float) → vec4` · TAG_GLOBAL · [строка 2466](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2466)
- `vec4(float, vec2, float) → vec4` · TAG_GLOBAL · [строка 2467](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2467)
- `vec4(vec2, float, float) → vec4` · TAG_GLOBAL · [строка 2468](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2468)
- `vec4(float, float, vec2) → vec4` · TAG_GLOBAL · [строка 2469](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2469)
- `vec4(float, vec3) → vec4` · TAG_GLOBAL · [строка 2470](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2470)
- `vec4(vec3, float) → vec4` · TAG_GLOBAL · [строка 2471](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2471)
- `vec4(vec2, vec2) → vec4` · TAG_GLOBAL · [строка 2472](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2472)
- `vec4(bvec4) → vec4` · TAG_GLOBAL · [строка 2581](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2581)
- `vec4(ivec4) → vec4` · TAG_GLOBAL · [строка 2582](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2582)
- `vec4(uvec4) → vec4` · TAG_GLOBAL · [строка 2583](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2583)
- `vec4(vec4) → vec4` · TAG_GLOBAL · [строка 2584](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/servers/rendering/shader_language.cpp#L2584)
