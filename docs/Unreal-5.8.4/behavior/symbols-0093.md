# Записи 92001–93000

[По модулям](README.md) · [Предыдущий том](symbols-0092.md) · [Следующий том](symbols-0094.md)

<a id="sym-92001"></a>

## tdm::affine::scale

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 48 · function

```
mat<L,L,T> tdm::affine::scale(const mat<L,L,T> & m,const vec<L,T> & factors)
```

AST · строки 48–50

```
49 Возвращает m * scale(factors)
```

<a id="sym-92002"></a>

## tdm::affine::scale

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 53 · function

```
mat<L,L,T> tdm::affine::scale(T factor)
```

Возвращает результат scale с аргументами vec<L, T>{factor}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–55

```
54 Возвращает scale(vec<L, T>{factor})
```

<a id="sym-92003"></a>

## tdm::affine::scale

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 58 · function

```
mat<L,L,T> tdm::affine::scale(const mat<L,L,T> & m,T factor)
```

Возвращает результат scale с аргументами m, vec<L, T>{factor}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–60

```
59 Возвращает scale(m, vec<L, T>{factor})
```

<a id="sym-92004"></a>

## tdm::impl::rotx

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 67 · function

```
mat3<T> tdm::impl::rotx(rad<T> x,rot_dir dir)
```

AST · строки 67–76

```
68 Объявляет — const T sx = std::sin(x.value) * static_cast<T>(dir);
69 Объявляет — const T cx = std::cos(x.value);
70 Объявляет — mat3<T> m = mat3<T>::identity();
71 Записывает в m(1, 1) значение cx
72 Записывает в m(1, 2) значение sx
73 Записывает в m(2, 1) значение -sx
74 Записывает в m(2, 2) значение cx
75 Возвращает m
```

<a id="sym-92005"></a>

## tdm::impl::roty

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 79 · function

```
mat3<T> tdm::impl::roty(rad<T> y,rot_dir dir)
```

AST · строки 79–88

```
80 Объявляет — const T sy = std::sin(y.value) * static_cast<T>(dir);
81 Объявляет — const T cy = std::cos(y.value);
82 Объявляет — mat3<T> m = mat3<T>::identity();
83 Записывает в m(0, 0) значение cy
84 Записывает в m(0, 2) значение -sy
85 Записывает в m(2, 0) значение sy
86 Записывает в m(2, 2) значение cy
87 Возвращает m
```

<a id="sym-92006"></a>

## tdm::impl::rotz

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 91 · function

```
mat3<T> tdm::impl::rotz(rad<T> z,rot_dir dir)
```

AST · строки 91–100

```
92 Объявляет — const T sz = std::sin(z.value) * static_cast<T>(dir);
93 Объявляет — const T cz = std::cos(z.value);
94 Объявляет — mat3<T> m = mat3<T>::identity();
95 Записывает в m(0, 0) значение cz
96 Записывает в m(0, 1) значение sz
97 Записывает в m(1, 0) значение -sz
98 Записывает в m(1, 1) значение cz
99 Возвращает m
```

<a id="sym-92007"></a>

## tdm::impl::rot_mat::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 107 · function

```
mat3<T> tdm::impl::rot_mat::operator ()(mat3<T> x,mat3<T> y,mat3<T> z)
```

AST · строки 107–109

```
108 Возвращает x * y * z
```

<a id="sym-92008"></a>

## tdm::impl::rot_mat::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 114 · function

```
mat3<T> tdm::impl::rot_mat::operator ()(mat3<T> x,mat3<T> y,mat3<T> z)
```

AST · строки 114–116

```
115 Возвращает x * z * y
```

<a id="sym-92009"></a>

## tdm::impl::rot_mat::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 121 · function

```
mat3<T> tdm::impl::rot_mat::operator ()(mat3<T> x,mat3<T> y,mat3<T> z)
```

AST · строки 121–123

```
122 Возвращает y * x * z
```

<a id="sym-92010"></a>

## tdm::impl::rot_mat::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 128 · function

```
mat3<T> tdm::impl::rot_mat::operator ()(mat3<T> x,mat3<T> y,mat3<T> z)
```

AST · строки 128–130

```
129 Возвращает y * z * x
```

<a id="sym-92011"></a>

## tdm::impl::rot_mat::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 135 · function

```
mat3<T> tdm::impl::rot_mat::operator ()(mat3<T> x,mat3<T> y,mat3<T> z)
```

AST · строки 135–137

```
136 Возвращает z * x * y
```

<a id="sym-92012"></a>

## tdm::impl::rot_mat::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 142 · function

```
mat3<T> tdm::impl::rot_mat::operator ()(mat3<T> x,mat3<T> y,mat3<T> z)
```

AST · строки 142–144

```
143 Возвращает z * y * x
```

<a id="sym-92013"></a>

## tdm::impl::euler_to_mat

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 148 · function

```
mat3<T> tdm::impl::euler_to_mat(const rad3<T> & euler,rot_sign signs)
```

AST · строки 148–153

```
149 Объявляет — const mat3<T> rx = rotx(euler[0], signs.x);
150 Объявляет — const mat3<T> ry = roty(euler[1], signs.y);
151 Объявляет — const mat3<T> rz = rotz(euler[2], signs.z);
152 Возвращает rot_mat<T, order>()(rx, ry, rz)
```

<a id="sym-92014"></a>

## tdm::impl::euler2mat

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 156 · function

```
mat3<T> tdm::impl::euler2mat(const rad3<T> & euler,rot_seq seq,rot_sign signs)
```

AST · строки 156–172

```
157 Выбор ветви — switch (seq)
158   Ветка rot_seq::xyz
159     Возвращает euler_to_mat<T, rot_seq::xyz>(euler, signs)
160   Ветка rot_seq::xzy
161     Возвращает euler_to_mat<T, rot_seq::xzy>(euler, signs)
162   Ветка rot_seq::yxz
163     Возвращает euler_to_mat<T, rot_seq::yxz>(euler, signs)
164   Ветка rot_seq::yzx
165     Возвращает euler_to_mat<T, rot_seq::yzx>(euler, signs)
166   Ветка rot_seq::zxy
167     Возвращает euler_to_mat<T, rot_seq::zxy>(euler, signs)
168   Ветка rot_seq::zyx
169     Возвращает euler_to_mat<T, rot_seq::zyx>(euler, signs)
171 Возвращает mat3<T>{}
```

<a id="sym-92015"></a>

## tdm::impl::mat_to_euler::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 180 · function

```
rad3<T> tdm::impl::mat_to_euler::operator ()(const mat3<T> & m,rot_sign signs)
```

AST · строки 180–212

```
181 Объявляет — rad3<T> result;
187 Объявляет — const T sy = m(0, 2);
189 Если (sy < static_cast<T>(1))
190   Если (sy > static_cast<T>(-1))
192     Записывает в result[0] значение rad<T>{std::atan2(m(1, 2), m(2, 2))}
193     Записывает в result[1] значение rad<T>{std::asin(-sy)}
194     Записывает в result[2] значение rad<T>{std::atan2(m(0, 1), m(0, 0))}
195   Иначе
197     Записывает в result[0] значение rad<T>{std::atan2(-m(2, 1), m(1, 1))}
198     Записывает в result[1] значение rad<T>{static_cast<T>(0.5) * static_cast<T>(pi())}
199     Записывает в result[2] значение rad<T>{static_cast<T>(0)}
201 Иначе
203   Записывает в result[0] значение rad<T>{std::atan2(-m(2, 1), m(1, 1))}
204   Записывает в result[1] значение rad<T>{static_cast<T>(-0.5) * static_cast<T>(pi())}
205   Записывает в result[2] значение rad<T>{static_cast<T>(0)}
208 Обновляет result[0].value операцией *= с static_cast<T>(signs.x)
209 Обновляет result[1].value операцией *= с static_cast<T>(signs.y)
210 Обновляет result[2].value операцией *= с static_cast<T>(signs.z)
211 Возвращает result
```

<a id="sym-92016"></a>

## tdm::impl::mat_to_euler::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 218 · function

```
rad3<T> tdm::impl::mat_to_euler::operator ()(const mat3<T> & m,rot_sign signs)
```

AST · строки 218–245

```
219 Объявляет — rad3<T> result;
221 Объявляет — const T sz = m(0, 1);
223 Если (sz < static_cast<T>(1))
224   Если (sz > static_cast<T>(-1))
225     Записывает в result[0] значение rad<T>{std::atan2(-m(2, 1), m(1, 1))}
226     Записывает в result[1] значение rad<T>{std::atan2(-m(0, 2), m(0, 0))}
227     Записывает в result[2] значение rad<T>{std::asin(sz)}
228   Иначе
230     Записывает в result[0] значение rad<T>{-std::atan2(m(2, 0), m(2, 2))}
231     Записывает в result[1] значение rad<T>{static_cast<T>(0)}
232     Записывает в result[2] значение rad<T>{static_cast<T>(-0.5) * static_cast<T>(pi())}
234 Иначе
236   Записывает в result[0] значение rad<T>{std::atan2(m(2, 0), m(2, 2))}
237   Записывает в result[1] значение rad<T>{static_cast<T>(0)}
238   Записывает в result[2] значение rad<T>{static_cast<T>(0.5) * static_cast<T>(pi())}
241 Обновляет result[0].value операцией *= с static_cast<T>(signs.x)
242 Обновляет result[1].value операцией *= с static_cast<T>(signs.y)
243 Обновляет result[2].value операцией *= с static_cast<T>(signs.z)
244 Возвращает result
```

<a id="sym-92017"></a>

## tdm::impl::mat_to_euler::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 251 · function

```
rad3<T> tdm::impl::mat_to_euler::operator ()(const mat3<T> & m,rot_sign signs)
```

AST · строки 251–280

```
252 Объявляет — rad3<T> result;
256 Объявляет — const T sx = m(1, 2);
258 Если (sx < static_cast<T>(1))
259   Если (sx > static_cast<T>(-1))
260     Записывает в result[0] значение rad<T>{std::asin(sx)}
261     Записывает в result[1] значение rad<T>{std::atan2(-m(0, 2), m(2, 2))}
262     Записывает в result[2] значение rad<T>{std::atan2(-m(1, 0), m(1, 1))}
263   Иначе
265     Записывает в result[0] значение rad<T>{static_cast<T>(-0.5) * static_cast<T>(pi())}
266     Записывает в result[1] значение rad<T>{-std::atan2(m(0, 1), m(0, 0))}
267     Записывает в result[2] значение rad<T>{static_cast<T>(0)}
269 Иначе
271   Записывает в result[0] значение rad<T>{static_cast<T>(0.5) * static_cast<T>(pi())}
272   Записывает в result[1] значение rad<T>{std::atan2(m(0, 1), m(0, 0))}
273   Записывает в result[2] значение rad<T>{static_cast<T>(0)}
276 Обновляет result[0].value операцией *= с static_cast<T>(signs.x)
277 Обновляет result[1].value операцией *= с static_cast<T>(signs.y)
278 Обновляет result[2].value операцией *= с static_cast<T>(signs.z)
279 Возвращает result
```

<a id="sym-92018"></a>

## tdm::impl::mat_to_euler::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 286 · function

```
rad3<T> tdm::impl::mat_to_euler::operator ()(const mat3<T> & m,rot_sign signs)
```

AST · строки 286–313

```
287 Объявляет — rad3<T> result;
289 Объявляет — const T sz = m(1, 0);
291 Если (sz < static_cast<T>(1))
292   Если (sz > static_cast<T>(-1))
293     Записывает в result[0] значение rad<T>{std::atan2(m(1, 2), m(1, 1))}
294     Записывает в result[1] значение rad<T>{std::atan2(m(2, 0), m(0, 0))}
295     Записывает в result[2] значение rad<T>{std::asin(-sz)}
296   Иначе
298     Записывает в result[0] значение rad<T>{static_cast<T>(0)}
299     Записывает в result[1] значение rad<T>{std::atan2(-m(0, 2), m(2, 2))}
300     Записывает в result[2] значение rad<T>{static_cast<T>(0.5) * static_cast<T>(pi())}
302 Иначе
304   Записывает в result[0] значение rad<T>{static_cast<T>(0)}
305   Записывает в result[1] значение rad<T>{std::atan2(-m(0, 2), m(2, 2))}
306   Записывает в result[2] значение rad<T>{static_cast<T>(-0.5) * static_cast<T>(pi())}
309 Обновляет result[0].value операцией *= с static_cast<T>(signs.x)
310 Обновляет result[1].value операцией *= с static_cast<T>(signs.y)
311 Обновляет result[2].value операцией *= с static_cast<T>(signs.z)
312 Возвращает result
```

<a id="sym-92019"></a>

## tdm::impl::mat_to_euler::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 319 · function

```
rad3<T> tdm::impl::mat_to_euler::operator ()(const mat3<T> & m,rot_sign signs)
```

AST · строки 319–346

```
320 Объявляет — rad3<T> result;
322 Объявляет — const T sx = m(2, 1);
324 Если (sx < static_cast<T>(1))
325   Если (sx > static_cast<T>(-1))
326     Записывает в result[0] значение rad<T>{std::asin(-sx)}
327     Записывает в result[1] значение rad<T>{std::atan2(m(2, 0), m(2, 2))}
328     Записывает в result[2] значение rad<T>{std::atan2(m(0, 1), m(1, 1))}
329   Иначе
331     Записывает в result[0] значение rad<T>{static_cast<T>(0.5) * static_cast<T>(pi())}
332     Записывает в result[1] значение rad<T>{static_cast<T>(0)}
333     Записывает в result[2] значение rad<T>{-std::atan2(-m(0, 2), m(0, 0))}
335 Иначе
337   Записывает в result[0] значение rad<T>{static_cast<T>(-0.5) * static_cast<T>(pi())}
338   Записывает в result[1] значение rad<T>{static_cast<T>(0)}
339   Записывает в result[2] значение rad<T>{std::atan2(-m(0, 2), m(0, 0))}
342 Обновляет result[0].value операцией *= с static_cast<T>(signs.x)
343 Обновляет result[1].value операцией *= с static_cast<T>(signs.y)
344 Обновляет result[2].value операцией *= с static_cast<T>(signs.z)
345 Возвращает result
```

<a id="sym-92020"></a>

## tdm::impl::mat_to_euler::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 352 · function

```
rad3<T> tdm::impl::mat_to_euler::operator ()(const mat3<T> & m,rot_sign signs)
```

AST · строки 352–379

```
353 Объявляет — rad3<T> result;
355 Объявляет — const T sy = m(2, 0);
357 Если (sy < static_cast<T>(1))
358   Если (sy > static_cast<T>(-1))
359     Записывает в result[0] значение rad<T>{std::atan2(-m(2, 1), m(2, 2))}
360     Записывает в result[1] значение rad<T>{std::asin(sy)}
361     Записывает в result[2] значение rad<T>{std::atan2(-m(1, 0), m(0, 0))}
362   Иначе
364     Записывает в result[0] значение rad<T>{-std::atan2(m(0, 1), m(1, 1))}
365     Записывает в result[1] значение rad<T>{static_cast<T>(-0.5) * static_cast<T>(pi())}
366     Записывает в result[2] значение rad<T>{static_cast<T>(0)}
368 Иначе
370   Записывает в result[0] значение rad<T>{std::atan2(m(0, 1), m(1, 1))}
371   Записывает в result[1] значение rad<T>{static_cast<T>(0.5) * static_cast<T>(pi())}
372   Записывает в result[2] значение rad<T>{static_cast<T>(0)}
375 Обновляет result[0].value операцией *= с static_cast<T>(signs.x)
376 Обновляет result[1].value операцией *= с static_cast<T>(signs.y)
377 Обновляет result[2].value операцией *= с static_cast<T>(signs.z)
378 Возвращает result
```

<a id="sym-92021"></a>

## tdm::impl::mat2euler

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 387 · function

```
rad3<T> tdm::impl::mat2euler(const mat3<T> & m,rot_seq seq,rot_sign signs)
```

AST · строки 387–403

```
388 Выбор ветви — switch (seq)
389   Ветка rot_seq::xyz
390     Возвращает mat_to_euler<T, rot_seq::xyz>()(m, signs)
391   Ветка rot_seq::xzy
392     Возвращает mat_to_euler<T, rot_seq::xzy>()(m, signs)
393   Ветка rot_seq::yxz
394     Возвращает mat_to_euler<T, rot_seq::yxz>()(m, signs)
395   Ветка rot_seq::yzx
396     Возвращает mat_to_euler<T, rot_seq::yzx>()(m, signs)
397   Ветка rot_seq::zxy
398     Возвращает mat_to_euler<T, rot_seq::zxy>()(m, signs)
399   Ветка rot_seq::zyx
400     Возвращает mat_to_euler<T, rot_seq::zyx>()(m, signs)
402 Возвращает rad3<T>{}
```

<a id="sym-92022"></a>

## tdm::projective::rotate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 410 · function

```
mat4<T> tdm::projective::rotate(const vec3<T> & axis,rad<T> angle,rot_dir dir)
```

AST · строки 410–431

```
411 Объявляет — const rad<T> c{std::cos(angle.value)};
412 Объявляет — const rad<T> s{std::sin(angle.value) * static_cast<T>(dir)};
413 Объявляет — const rad<T> one_minus_c = rad<T>{static_cast<T>(1)} - c;
414 Объявляет — const vec3<T> n = normalize(axis);
415 Возвращает mat4<T>{n[0] * n[0] * one_minus_c.value + c.value, n[1] * n[0] * one_minus_c.value - n[2] * s.value, n[2] * n[0] * one_minus_c.value + n[1] * s.value, static_cast<T>(0), n[0] * n[1] * one_minus_c.value + n[2] * s.value, n[1] * n[1] * one_minus_c.value + c.value, n[2] * n[1] * one_minus_c.value - n[0] * s.value, static_cast<T>(0), n[0] * n[2] * one_minus_c.value - n[1] * s.value, n[1] * n[2] * one_minus_c.value + n[0] * s.value, n[2] * n[2] * one_minus_c.value + c.value, static_cast<T>(0), static_cast<T>(0), static_cast<T>(0), static_cast<T>(0), static_cast<T>(1)}
```

<a id="sym-92023"></a>

## tdm::projective::rotate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 434 · function

```
mat4<T> tdm::projective::rotate(const mat4<T> & m,const vec3<T> & axis,rad<T> angle,rot_dir dir)
```

AST · строки 434–436

```
435 Возвращает m * rotate(axis, angle, dir)
```

<a id="sym-92024"></a>

## tdm::projective::rotate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 439 · function

```
mat4<T> tdm::projective::rotate(rad<T> x,rad<T> y,rad<T> z,rot_seq order,rot_sign signs)
```

AST · строки 439–448

```
440 Объявляет — const mat3<T> mat3x3 = impl::euler2mat<T>(rad3<T>{x, y, z}, order, signs);
441 Объявляет — mat4<T> m = mat4<T>::identity();
442 Цикл — for (dim_t ri = 0; ri < mat3x3.rows(); ++ri)
443   Цикл — for (dim_t ci = 0; ci < mat3x3.columns(); ++ci)
444     Записывает в m[ri][ci] значение mat3x3[ri][ci]
447 Возвращает m
```

<a id="sym-92025"></a>

## tdm::projective::rotate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 451 · function

```
mat4<T> tdm::projective::rotate(const mat4<T> & m,rad<T> x,rad<T> y,rad<T> z,rot_seq order,rot_sign signs)
```

AST · строки 451–453

```
452 Возвращает m * rotate(x, y, z, order, signs)
```

<a id="sym-92026"></a>

## tdm::projective::rotate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 456 · function

```
mat4<T> tdm::projective::rotate(const rad3<T> & rotation,rot_seq order,rot_sign signs)
```

Возвращает результат rotate с аргументами rotation[0], rotation[1], rotation[2], order, signs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–458

```
457 Возвращает rotate(rotation[0], rotation[1], rotation[2], order, signs)
```

<a id="sym-92027"></a>

## tdm::projective::rotate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 461 · function

```
mat4<T> tdm::projective::rotate(const mat4<T> & m,const rad3<T> & rotation,rot_seq order,rot_sign signs)
```

AST · строки 461–463

```
462 Возвращает m * rotate(rotation[0], rotation[1], rotation[2], order, signs)
```

<a id="sym-92028"></a>

## tdm::projective::scale

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 466 · function

```
mat<L+1,L+1,T> tdm::projective::scale(const vec<L,T> & factors)
```

AST · строки 466–470

```
467 Объявляет — vec<L + 1, T> diagonal{static_cast<T>(1)};
468 Вызывает factors.apply([&diagonal](const T& value, dim_t i) { diagonal[i] = value; })
469 Возвращает mat<L + 1, L + 1, T>::diagonal(diagonal)
```

<a id="sym-92029"></a>

## tdm::projective::scale::__anon385b8dc10102

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 468 · function

```
tdm::projective::scale::__anon385b8dc10102(const T& value, dim_t i)
```

Лямбда AST · строки 468–468

```
468 Захват лямбды — [&diagonal]
468 Записывает в diagonal[i] значение value
```

<a id="sym-92030"></a>

## tdm::projective::scale

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 473 · function

```
mat<L+1,L+1,T> tdm::projective::scale(const mat<L+1,L+1,T> & m,const vec<L,T> & factors)
```

AST · строки 473–475

```
474 Возвращает m * scale(factors)
```

<a id="sym-92031"></a>

## tdm::projective::scale

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 478 · function

```
mat<L+1,L+1,T> tdm::projective::scale(T factor)
```

Возвращает результат scale с аргументами vec<L, T>{factor}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–480

```
479 Возвращает scale(vec<L, T>{factor})
```

<a id="sym-92032"></a>

## tdm::projective::scale

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 483 · function

```
mat<L,L,T> tdm::projective::scale(const mat<L,L,T> & m,T factor)
```

Возвращает результат scale с аргументами m, vec<L - 1, T>{factor}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 483–485

```
484 Возвращает scale(m, vec<L - 1, T>{factor})
```

<a id="sym-92033"></a>

## tdm::projective::translate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 488 · function

```
mat<L+1,L+1,T> tdm::projective::translate(const vec<L,T> & position)
```

AST · строки 488–492

```
489 Объявляет — auto m = mat<L + 1, L + 1, T>::identity();
490 Вызывает position.apply([&m](const T& value, dim_t i) { m(L, i) = value; })
491 Возвращает m
```

<a id="sym-92034"></a>

## tdm::projective::translate::__anon385b8dc10202

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 490 · function

```
tdm::projective::translate::__anon385b8dc10202(const T& value, dim_t i)
```

Лямбда AST · строки 490–490

```
490 Захват лямбды — [&m]
490 Записывает в m(L, i) значение value
```

<a id="sym-92035"></a>

## tdm::projective::translate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 495 · function

```
mat<L+1,L+1,T> tdm::projective::translate(const mat<L+1,L+1,T> & m,const vec<L,T> & position)
```

AST · строки 495–497

```
496 Возвращает m * translate(position)
```

<a id="sym-92036"></a>

## tdm::change_of_basis

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 502 · function

```
mat3<T> tdm::change_of_basis(const coord_sys & src,const coord_sys & dst)
```

AST · строки 502–506

```
505 Возвращает src.basis<T>() * transpose(dst.basis<T>())
```

<a id="sym-92037"></a>

## tdm::convert_position

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 511 · function

```
vec3<T> tdm::convert_position(const vec3<T> & pos,const mat3<T> & c)
```

AST · строки 511–513

```
512 Возвращает pos * c
```

<a id="sym-92038"></a>

## tdm::convert_position

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 516 · function

```
vec3<T> tdm::convert_position(const vec3<T> & pos,const coord_sys & src_cs,const coord_sys & dst_cs)
```

AST · строки 516–518

```
517 Возвращает convert_position(pos, change_of_basis<T>(src_cs, dst_cs))
```

<a id="sym-92039"></a>

## tdm::convert_direction

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 523 · function

```
vec3<T> tdm::convert_direction(const vec3<T> & dir,const mat3<T> & c,bool renormalize=true)
```

AST · строки 523–526

```
524 Объявляет — const vec3<T> d = dir * c;
525 Возвращает renormalize ? normalize(d) : d
```

<a id="sym-92040"></a>

## tdm::convert_direction

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 529 · function

```
vec3<T> tdm::convert_direction(const vec3<T> & dir,const coord_sys & src_cs,const coord_sys & dst_cs,bool renormalize=true)
```

AST · строки 529–531

```
530 Возвращает convert_direction(dir, change_of_basis<T>(src_cs, dst_cs), renormalize)
```

<a id="sym-92041"></a>

## tdm::convert_scale

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 548 · function

```
vec3<T> tdm::convert_scale(const vec3<T> & scale,const mat3<T> & c,sign_policy policy)
```

AST · строки 548–557

```
549 Если (policy == sign_policy::preserve)
550   Объявляет — mat3<T> magnitude = c;
551   Вызывает magnitude.apply( [](vec3<T>& row, dim_t /*unused*/) { row.apply([](T& value, dim_t /*unused*/) { value = std::fabs(value); }); })
553   Возвращает scale * magnitude
555 Объявляет — const vec3<T> result = scale * c;
556 Возвращает vec3<T>{std::fabs(result[0]), std::fabs(result[1]), std::fabs(result[2])}
```

<a id="sym-92042"></a>

## tdm::convert_scale::__anon385b8dc10302

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 552 · function

```
tdm::convert_scale::__anon385b8dc10302(vec3<T>& row, dim_t )
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-92042)

<a id="sym-92043"></a>

## tdm::convert_scale::__anon385b8dc10302::__anon385b8dc10402

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 552 · function

```
tdm::convert_scale::__anon385b8dc10302::__anon385b8dc10402(T& value, dim_t )
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-92043)

<a id="sym-92044"></a>

## tdm::convert_scale

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 560 · function

```
vec3<T> tdm::convert_scale(const vec3<T> & scale,const coord_sys & src_cs,const coord_sys & dst_cs,sign_policy policy)
```

AST · строки 560–562

```
561 Возвращает convert_scale(scale, change_of_basis<T>(src_cs, dst_cs), policy)
```

<a id="sym-92045"></a>

## tdm::convert_rotation

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 565 · function

```
rad3<T> tdm::convert_rotation(const rad3<T> & rotation,const mat3<T> & c,rot_seq src_seq,const rot_sign & src_signs,rot_seq dst_seq,const rot_sign & dst_signs)
```

AST · строки 565–577

```
572 Объявляет — const mat3<T> r_src = impl::euler2mat<T>(rotation, src_seq, src_signs);
574 Объявляет — const mat3<T> r_dst = transpose(c) * r_src * c;
576 Возвращает impl::mat2euler<T>(r_dst, dst_seq, dst_signs)
```

<a id="sym-92046"></a>

## tdm::convert_rotation

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 580 · function

```
rad3<T> tdm::convert_rotation(const rad3<T> & rotation,const coord_sys & src_cs,rot_seq src_seq,const rot_sign & src_signs,const coord_sys & dst_cs,rot_seq dst_seq,const rot_sign & dst_signs)
```

AST · строки 580–588

```
587 Возвращает convert_rotation(rotation, change_of_basis<T>(src_cs, dst_cs), src_seq, src_signs, dst_seq, dst_signs)
```

<a id="sym-92047"></a>

## tdm::vec::dimensions

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 13 · function

```
dim_t tdm::vec::dimensions()
```

AST · строки 13–15

```
14 Возвращает L
```

<a id="sym-92048"></a>

## tdm::vec::vec

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 19 · function

```
tdm::vec::vec()
```

AST · строки 19–21

```
19 Инициализирует — : values{}
20 Пустое тело функции.
```

<a id="sym-92049"></a>

## tdm::vec::~vec

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 23 · prototype

```
tdm::vec::~vec()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-92050"></a>

## tdm::vec::vec

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 25 · prototype

```
tdm::vec::vec(const vec & rhs)
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-92051"></a>

## tdm::vec::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 26 · prototype

```
vec & tdm::vec::operator =(const vec & rhs)
```

Явное объявление · строки 26–26

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-92052"></a>

## tdm::vec::vec

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 28 · prototype

```
tdm::vec::vec(vec && rhs)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-92053"></a>

## tdm::vec::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 29 · prototype

```
vec & tdm::vec::operator =(vec && rhs)
```

Явное объявление · строки 29–29

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-92054"></a>

## tdm::vec::vec

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 32 · function

```
tdm::vec::vec(const vec<L,U> & rhs)
```

AST · строки 32–34

```
33 Вызывает std::copy(std::begin(rhs.values), std::end(rhs.values), std::begin(values))
```

<a id="sym-92055"></a>

## tdm::vec::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 37 · function

```
vec & tdm::vec::operator =(const vec<L,U> & rhs)
```

Границы Ctags · строки 37–40

```
38 Вызывает std::copy(std::begin(rhs.values), std::end(rhs.values), std::begin(values))
39 Возвращает *this
```

<a id="sym-92056"></a>

## tdm::vec::vec

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 43 · function

```
tdm::vec::vec(Vs...vs)
```

AST · строки 43–45

```
43 Инициализирует — : values{vs...}
44 Пустое тело функции.
```

<a id="sym-92057"></a>

## tdm::vec::vec

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 48 · function

```
tdm::vec::vec(U v)
```

AST · строки 48–50

```
49 Вызывает std::fill_n(values, dimensions(), v)
```

<a id="sym-92058"></a>

## tdm::vec::vec

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 53 · function

```
tdm::vec::vec(U * pv)
```

AST · строки 53–55

```
54 Вызывает std::copy_n(pv, dimensions(), std::begin(values))
```

<a id="sym-92059"></a>

## tdm::vec::operator []

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 57 · function

```
T & tdm::vec::operator [](dim_t index)
```

Границы Ctags · строки 57–60

```
58 Вызывает assert(index < dimensions())
59 Возвращает values[index]
```

<a id="sym-92060"></a>

## tdm::vec::operator []

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 62 · function

```
const T & tdm::vec::operator [](dim_t index) const
```

Границы Ctags · строки 62–65

```
63 Вызывает assert(index < dimensions())
64 Возвращает values[index]
```

<a id="sym-92061"></a>

## tdm::vec::apply

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 68 · function

```
vec & tdm::vec::apply(F func)
```

Границы Ctags · строки 68–73

```
69 Цикл — for (dim_t i{}; i < dimensions(); ++i)
70   Вызывает func(values[i], i)
72 Возвращает *this
```

<a id="sym-92062"></a>

## tdm::vec::apply

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 76 · function

```
const vec & tdm::vec::apply(F func) const
```

Границы Ctags · строки 76–81

```
77 Цикл — for (dim_t i{}; i < dimensions(); ++i)
78   Вызывает func(values[i], i)
80 Возвращает *this
```

<a id="sym-92063"></a>

## tdm::vec::operator ++

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 83 · function

```
vec & tdm::vec::operator ++()
```

Границы Ctags · строки 83–85

```
84 Возвращает apply([](T& v, dim_t /*unused*/) { ++v; })
```

<a id="sym-92064"></a>

## tdm::vec::operator ++::__anond21fc1900102

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 84 · function

```
tdm::vec::operator ++::__anond21fc1900102(T& v, dim_t )
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — []
84 Операция — ++v
```

<a id="sym-92065"></a>

## tdm::vec::operator --

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 87 · function

```
vec & tdm::vec::operator --()
```

Границы Ctags · строки 87–89

```
88 Возвращает apply([](T& v, dim_t /*unused*/) { --v; })
```

<a id="sym-92066"></a>

## tdm::vec::operator --::__anond21fc1900202

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 88 · function

```
tdm::vec::operator --::__anond21fc1900202(T& v, dim_t )
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — []
88 Операция — --v
```

<a id="sym-92067"></a>

## tdm::vec::operator +=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 92 · function

```
vec & tdm::vec::operator +=(U rhs)
```

Границы Ctags · строки 92–94

```
93 Возвращает apply([rhs](T& v, dim_t /*unused*/) { v += rhs; })
```

<a id="sym-92068"></a>

## tdm::vec::operator +=::__anond21fc1900302

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 93 · function

```
tdm::vec::operator +=::__anond21fc1900302(T& v, dim_t )
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — [rhs]
93 Обновляет v операцией += с rhs
```

<a id="sym-92069"></a>

## tdm::vec::operator +=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 97 · function

```
vec & tdm::vec::operator +=(const vec<L,U> & rhs)
```

Границы Ctags · строки 97–99

```
98 Возвращает apply([&rhs](T& v, dim_t i) { v += rhs[i]; })
```

<a id="sym-92070"></a>

## tdm::vec::operator +=::__anond21fc1900402

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 98 · function

```
tdm::vec::operator +=::__anond21fc1900402(T& v, dim_t i)
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — [&rhs]
98 Обновляет v операцией += с rhs[i]
```

<a id="sym-92071"></a>

## tdm::vec::operator +=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 101 · function

```
vec & tdm::vec::operator +=(const vec & rhs)
```

Границы Ctags с фрагментами · строки 101–103

```
102 Возвращает operator+= <T>(rhs)
```

<a id="sym-92072"></a>

## tdm::vec::operator -=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 106 · function

```
vec & tdm::vec::operator -=(U rhs)
```

Границы Ctags · строки 106–108

```
107 Возвращает apply([rhs](T& v, dim_t /*unused*/) { v -= rhs; })
```

<a id="sym-92073"></a>

## tdm::vec::operator -=::__anond21fc1900502

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 107 · function

```
tdm::vec::operator -=::__anond21fc1900502(T& v, dim_t )
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — [rhs]
107 Обновляет v операцией -= с rhs
```

<a id="sym-92074"></a>

## tdm::vec::operator -=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 111 · function

```
vec & tdm::vec::operator -=(const vec<L,U> & rhs)
```

Границы Ctags · строки 111–113

```
112 Возвращает apply([&rhs](T& v, dim_t i) { v -= rhs[i]; })
```

<a id="sym-92075"></a>

## tdm::vec::operator -=::__anond21fc1900602

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 112 · function

```
tdm::vec::operator -=::__anond21fc1900602(T& v, dim_t i)
```

Лямбда AST · строки 112–112

```
112 Захват лямбды — [&rhs]
112 Обновляет v операцией -= с rhs[i]
```

<a id="sym-92076"></a>

## tdm::vec::operator -=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 115 · function

```
vec & tdm::vec::operator -=(const vec & rhs)
```

Границы Ctags с фрагментами · строки 115–117

```
116 Возвращает operator-= <T>(rhs)
```

<a id="sym-92077"></a>

## tdm::vec::operator *=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 120 · function

```
vec & tdm::vec::operator *=(U rhs)
```

Границы Ctags · строки 120–122

```
121 Возвращает apply([rhs](T& v, dim_t /*unused*/) { v *= rhs; })
```

<a id="sym-92078"></a>

## tdm::vec::operator *=::__anond21fc1900702

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 121 · function

```
tdm::vec::operator *=::__anond21fc1900702(T& v, dim_t )
```

Лямбда AST · строки 121–121

```
121 Захват лямбды — [rhs]
121 Обновляет v операцией *= с rhs
```

<a id="sym-92079"></a>

## tdm::vec::operator *=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 125 · function

```
vec & tdm::vec::operator *=(const vec<L,U> & rhs)
```

Границы Ctags · строки 125–127

```
126 Возвращает apply([&rhs](T& v, dim_t i) { v *= rhs[i]; })
```

<a id="sym-92080"></a>

## tdm::vec::operator *=::__anond21fc1900802

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 126 · function

```
tdm::vec::operator *=::__anond21fc1900802(T& v, dim_t i)
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — [&rhs]
126 Обновляет v операцией *= с rhs[i]
```

<a id="sym-92081"></a>

## tdm::vec::operator *=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 129 · function

```
vec & tdm::vec::operator *=(const vec & rhs)
```

Границы Ctags с фрагментами · строки 129–131

```
130 Возвращает operator*= <T>(rhs)
```

<a id="sym-92082"></a>

## tdm::vec::operator /=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 134 · function

```
vec & tdm::vec::operator /=(U rhs)
```

Границы Ctags · строки 134–136

```
135 Возвращает apply([rhs](T& v, dim_t /*unused*/) { v /= rhs; })
```

<a id="sym-92083"></a>

## tdm::vec::operator /=::__anond21fc1900902

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 135 · function

```
tdm::vec::operator /=::__anond21fc1900902(T& v, dim_t )
```

Лямбда AST · строки 135–135

```
135 Захват лямбды — [rhs]
135 Обновляет v операцией /= с rhs
```

<a id="sym-92084"></a>

## tdm::vec::operator /=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 139 · function

```
vec & tdm::vec::operator /=(const vec<L,U> & rhs)
```

Границы Ctags · строки 139–141

```
140 Возвращает apply([&rhs](T& v, dim_t i) { v /= rhs[i]; })
```

<a id="sym-92085"></a>

## tdm::vec::operator /=::__anond21fc1900a02

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 140 · function

```
tdm::vec::operator /=::__anond21fc1900a02(T& v, dim_t i)
```

Лямбда AST · строки 140–140

```
140 Захват лямбды — [&rhs]
140 Обновляет v операцией /= с rhs[i]
```

<a id="sym-92086"></a>

## tdm::vec::operator /=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 143 · function

```
vec & tdm::vec::operator /=(const vec & rhs)
```

Границы Ctags с фрагментами · строки 143–145

```
144 Возвращает operator/= <T>(rhs)
```

<a id="sym-92087"></a>

## tdm::vec::length

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 148 · function

```
std::enable_if<std::is_floating_point<V>::value,V>::type tdm::vec::length() const
```

AST · строки 148–151

```
149 Объявляет — const auto& v = *this;
150 Возвращает std::sqrt((v * v).sum())
```

<a id="sym-92088"></a>

## tdm::vec::normalize

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 154 · function

```
std::enable_if<std::is_floating_point<V>::value,vec &>::type tdm::vec::normalize()
```

AST · строки 154–156

```
155 Возвращает operator/=(length())
```

<a id="sym-92089"></a>

## tdm::vec::negate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 158 · function

```
vec & tdm::vec::negate()
```

Границы Ctags · строки 158–160

```
159 Возвращает apply([](T& v, dim_t /*unused*/) { v = -v; })
```

<a id="sym-92090"></a>

## tdm::vec::negate::__anond21fc1900b02

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 159 · function

```
tdm::vec::negate::__anond21fc1900b02(T& v, dim_t )
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — []
159 Записывает в v значение -v
```

<a id="sym-92091"></a>

## tdm::vec::sum

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 162 · function

```
T tdm::vec::sum() const
```

AST · строки 162–166

```
163 Объявляет — T retval{};
164 Вызывает apply([&retval](const T& v, dim_t /*unused*/) { retval += v; })
165 Возвращает retval
```

<a id="sym-92092"></a>

## tdm::vec::sum::__anond21fc1900c02

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 164 · function

```
tdm::vec::sum::__anond21fc1900c02(const T& v, dim_t )
```

Лямбда AST · строки 164–164

```
164 Захват лямбды — [&retval]
164 Обновляет retval операцией += с v
```

<a id="sym-92093"></a>

## tdm::operator ==

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 170 · function

```
bool tdm::operator ==(const vec<L,T> & lhs,const vec<L,T> & rhs)
```

AST · строки 170–174

```
171 Объявляет — bool equal = true;
172 Вызывает lhs.apply([&equal, &rhs](const T& v, dim_t i) { equal = equal && (v == rhs[i]); })
173 Возвращает equal
```

<a id="sym-92094"></a>

## tdm::operator ==::__anond21fc1900d02

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 172 · function

```
tdm::operator ==::__anond21fc1900d02(const T& v, dim_t i)
```

Лямбда AST · строки 172–172

```
172 Захват лямбды — [&equal, &rhs]
172 Записывает в equal значение equal && (v == rhs[i])
```

<a id="sym-92095"></a>

## tdm::operator !=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 177 · function

```
bool tdm::operator !=(const vec<L,T> & lhs,const vec<L,T> & rhs)
```

AST · строки 177–179

```
178 Возвращает !(lhs == rhs)
```

<a id="sym-92096"></a>

## tdm::operator +

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 182 · function

```
vec<L,T> tdm::operator +(const vec<L,T> & v)
```

AST · строки 182–184

```
183 Возвращает v
```

<a id="sym-92097"></a>

## tdm::operator -

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 187 · function

```
vec<L,T> tdm::operator -(vec<L,T> v)
```

Возвращает результат v.negate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–189

```
188 Возвращает v.negate()
```

<a id="sym-92098"></a>

## tdm::operator +

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 192 · function

```
vec<L,T> tdm::operator +(const vec<L,T> & lhs,const vec<L,U> & rhs)
```

AST · строки 192–194

```
193 Возвращает vec<L, T>(lhs) += rhs
```

<a id="sym-92099"></a>

## tdm::operator +

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 197 · function

```
vec<L,T> tdm::operator +(const vec<L,T> & lhs,U rhs)
```

AST · строки 197–199

```
198 Возвращает vec<L, T>(lhs) += rhs
```

<a id="sym-92100"></a>

## tdm::operator +

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 202 · function

```
vec<L,T> tdm::operator +(T lhs,const vec<L,U> & rhs)
```

AST · строки 202–204

```
203 Возвращает vec<L, T>(lhs) += rhs
```

<a id="sym-92101"></a>

## tdm::operator -

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 207 · function

```
vec<L,T> tdm::operator -(const vec<L,T> & lhs,const vec<L,U> & rhs)
```

AST · строки 207–209

```
208 Возвращает vec<L, T>(lhs) -= rhs
```

<a id="sym-92102"></a>

## tdm::operator -

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 212 · function

```
vec<L,T> tdm::operator -(const vec<L,T> & lhs,U rhs)
```

AST · строки 212–214

```
213 Возвращает vec<L, T>(lhs) -= rhs
```

<a id="sym-92103"></a>

## tdm::operator -

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 217 · function

```
vec<L,T> tdm::operator -(T lhs,const vec<L,U> & rhs)
```

AST · строки 217–219

```
218 Возвращает vec<L, T>(lhs) -= rhs
```

<a id="sym-92104"></a>

## tdm::operator *

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 222 · function

```
vec<L,T> tdm::operator *(const vec<L,T> & lhs,const vec<L,U> & rhs)
```

AST · строки 222–224

```
223 Возвращает vec<L, T>(lhs) *= rhs
```

<a id="sym-92105"></a>

## tdm::operator *

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 227 · function

```
std::enable_if<std::is_arithmetic<U>::value,vec<L,T>>::type tdm::operator *(const vec<L,T> & lhs,U rhs)
```

AST · строки 227–229

```
228 Возвращает vec<L, T>(lhs) *= rhs
```

<a id="sym-92106"></a>

## tdm::operator *

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 232 · function

```
std::enable_if<std::is_arithmetic<T>::value,vec<L,T>>::type tdm::operator *(T lhs,const vec<L,U> & rhs)
```

AST · строки 232–234

```
233 Возвращает vec<L, T>(lhs) *= rhs
```

<a id="sym-92107"></a>

## tdm::operator /

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 237 · function

```
vec<L,T> tdm::operator /(const vec<L,T> & lhs,const vec<L,U> & rhs)
```

AST · строки 237–239

```
238 Возвращает vec<L, T>(lhs) /= rhs
```

<a id="sym-92108"></a>

## tdm::operator /

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 242 · function

```
std::enable_if<std::is_arithmetic<U>::value,vec<L,T>>::type tdm::operator /(const vec<L,T> & lhs,U rhs)
```

AST · строки 242–244

```
243 Возвращает vec<L, T>(lhs) /= rhs
```

<a id="sym-92109"></a>

## tdm::operator /

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 247 · function

```
std::enable_if<std::is_arithmetic<T>::value,vec<L,T>>::type tdm::operator /(T lhs,const vec<L,U> & rhs)
```

AST · строки 247–249

```
248 Возвращает vec<L, T>(lhs) /= rhs
```

<a id="sym-92110"></a>

## tdm::applied

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Vec.h, строка 252 · function

```
vec<L,T> tdm::applied(const vec<L,T> & lhs,F func)
```

AST · строки 252–256

```
253 Объявляет — vec<L, T> v{lhs};
254 Вызывает v.apply(func)
255 Возвращает v
```

<a id="sym-92111"></a>

## terse::Archive::Archive

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/Archive.h, строка 19 · function

```
terse::Archive::Archive(ArchiveImpl * impl_)
```

AST · строки 19–22

```
19 Инициализирует — : impl{impl_}, userData{nullptr}
21 Пустое тело функции.
```

<a id="sym-92112"></a>

## terse::Archive::isOk

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/Archive.h, строка 24 · function

```
bool terse::Archive::isOk()
```

Возвращает результат impl->isOk без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–26

```
25 Возвращает impl->isOk()
```

<a id="sym-92113"></a>

## terse::Archive::sync

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/Archive.h, строка 28 · function

```
void terse::Archive::sync()
```

Передаёт управление impl->sync без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–30

```
29 Вызывает impl->sync()
```

<a id="sym-92114"></a>

## terse::Archive::label

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/Archive.h, строка 32 · function

```
void terse::Archive::label(const char * value)
```

Передаёт управление impl->label с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 32–34

```
33 Вызывает impl->label(value)
```

<a id="sym-92115"></a>

## terse::Archive::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/Archive.h, строка 37 · function

```
void terse::Archive::operator ()(Args &&...args)
```

AST · строки 37–39

```
38 Вызывает dispatch(std::forward<Args>(args)...)
```

<a id="sym-92116"></a>

## terse::Archive::operator <<

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/Archive.h, строка 42 · function

```
ArchiveImpl & terse::Archive::operator <<(TSerializable & source)
```

Границы Ctags · строки 42–45

```
43 Вызывает dispatch(source)
44 Возвращает *impl
```

<a id="sym-92117"></a>

## terse::Archive::operator >>

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/Archive.h, строка 48 · function

```
ArchiveImpl & terse::Archive::operator >>(TSerializable & dest)
```

Границы Ctags · строки 48–51

```
49 Вызывает dispatch(dest)
50 Возвращает *impl
```

<a id="sym-92118"></a>

## terse::Archive::getUserData

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/Archive.h, строка 53 · function

```
void * terse::Archive::getUserData() const
```

AST · строки 53–55

```
54 Возвращает userData
```

<a id="sym-92119"></a>

## terse::Archive::setUserData

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/Archive.h, строка 57 · function

```
void terse::Archive::setUserData(void * data)
```

Выполняет присваивание userData из data. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–59

```
58 Записывает в userData значение data
```

<a id="sym-92120"></a>

## terse::Archive::dispatch

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/Archive.h, строка 63 · function

```
void terse::Archive::dispatch(Head && head)
```

AST · строки 63–65

```
64 Вызывает impl->process(std::forward<Head>(head))
```

<a id="sym-92121"></a>

## terse::Archive::dispatch

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/Archive.h, строка 68 · function

```
void terse::Archive::dispatch(Head && head,Tail &&...tail)
```

AST · строки 68–71

```
69 Вызывает dispatch(std::forward<Head>(head))
70 Вызывает dispatch(std::forward<Tail>(tail)...)
```

<a id="sym-92122"></a>

## terse::impl::ValueFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Common.h, строка 37 · function

```
std::enable_if<IsPrimitive,T>::type terse::impl::ValueFactory::create(const ParentAllocator &)
```

AST · строки 37–39

```
38 Возвращает T{}
```

<a id="sym-92123"></a>

## terse::impl::ValueFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Common.h, строка 42 · function

```
std::enable_if<!IsPrimitive && NeedsMemoryResource,T>::type terse::impl::ValueFactory::create(const ParentAllocator & alloc)
```

AST · строки 42–44

```
43 Возвращает T{alloc.getMemoryResource()}
```

<a id="sym-92124"></a>

## terse::impl::ValueFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Common.h, строка 48 · function

```
std::enable_if<!IsPrimitive &&!NeedsMemoryResource && NeedsAllocator,T>::type terse::impl::ValueFactory::create(const ParentAllocator & alloc)
```

AST · строки 48–51

```
49 Операция — using TAllocator = typename std::allocator_traits<ParentAllocator>::template rebind_alloc<typename T::value_type>;
50 Возвращает T{TAllocator{alloc}}
```

<a id="sym-92125"></a>

## terse::impl::ValueFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Common.h, строка 55 · function

```
std::enable_if<!IsPrimitive &&!NeedsMemoryResource &&!NeedsAllocator && IsPair,T>::type terse::impl::ValueFactory::create(const ParentAllocator & alloc)
```

AST · строки 55–59

```
56 Операция — using K = typename T::first_type;
57 Операция — using V = typename T::second_type;
58 Возвращает T{ValueFactory<K>::create(alloc), ValueFactory<V>::create(alloc)}
```

<a id="sym-92126"></a>

## terse::impl::ValueFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Common.h, строка 63 · function

```
std::enable_if<!IsPrimitive &&!NeedsMemoryResource &&!NeedsAllocator &&!IsPair && IsTuple,T>::type terse::impl::ValueFactory::create(const ParentAllocator & alloc)
```

AST · строки 63–67

```
64 Операция — using K = typename std::tuple_element<0, T>::type;
65 Операция — using V = typename std::tuple_element<0, T>::type;
66 Возвращает T{ValueFactory<K>::create(alloc), ValueFactory<V>::create(alloc)}
```

<a id="sym-92127"></a>

## terse::traits::test_reserve_member

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Traits.h, строка 38 · prototype

```
true_sink<decltype(std::declval<TContainer> ().reserve (0u)) > terse::traits::test_reserve_member(std::int32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-92128"></a>

## terse::traits::test_reserve_member

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Traits.h, строка 41 · prototype

```
std::false_type terse::traits::test_reserve_member(std::uint32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-92129"></a>

## terse::traits::test_push_back_member

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Traits.h, строка 47 · prototype

```
true_sink<decltype(std::declval<TContainer> ().push_back (std::declval<typename TContainer::value_type> ())) > terse::traits::test_push_back_member(std::int32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-92130"></a>

## terse::traits::test_push_back_member

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Traits.h, строка 51 · prototype

```
std::false_type terse::traits::test_push_back_member(std::uint32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-92131"></a>

## terse::traits::test_serialize_member

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Traits.h, строка 59 · prototype

```
true_sink<decltype(std::declval<T> ().serialize (std::declval<T &> ())) > terse::traits::test_serialize_member(std::int32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-92132"></a>

## terse::traits::test_serialize_member

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Traits.h, строка 62 · prototype

```
std::false_type terse::traits::test_serialize_member(std::uint32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-92133"></a>

## terse::traits::test_load_member

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Traits.h, строка 68 · prototype

```
true_sink<decltype(std::declval<T> ().load (std::declval<T &> ())) > terse::traits::test_load_member(std::int32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-92134"></a>

## terse::traits::test_load_member

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Traits.h, строка 71 · prototype

```
std::false_type terse::traits::test_load_member(std::uint32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-92135"></a>

## terse::traits::test_save_member

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Traits.h, строка 77 · prototype

```
true_sink<decltype(std::declval<T> ().save (std::declval<T &> ())) > terse::traits::test_save_member(std::int32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-92136"></a>

## terse::traits::test_save_member

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Traits.h, строка 80 · prototype

```
std::false_type terse::traits::test_save_member(std::uint32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-92137"></a>

## terse::traits::test_serialize_function

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Traits.h, строка 88 · prototype

```
true_sink<decltype(serialize (std::declval<T &> (),std::declval<T &> ())) > terse::traits::test_serialize_function(std::int32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-92138"></a>

## terse::traits::test_serialize_function

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Traits.h, строка 91 · prototype

```
std::false_type terse::traits::test_serialize_function(std::uint32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-92139"></a>

## terse::traits::test_load_function

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Traits.h, строка 97 · prototype

```
true_sink<decltype(load (std::declval<T &> (),std::declval<T &> ())) > terse::traits::test_load_function(std::int32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-92140"></a>

## terse::traits::test_load_function

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Traits.h, строка 100 · prototype

```
std::false_type terse::traits::test_load_function(std::uint32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-92141"></a>

## terse::traits::test_save_function

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Traits.h, строка 106 · prototype

```
true_sink<decltype(save (std::declval<T &> (),std::declval<T &> ())) > terse::traits::test_save_function(std::int32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-92142"></a>

## terse::traits::test_save_function

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Traits.h, строка 109 · prototype

```
std::false_type terse::traits::test_save_function(std::uint32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-92143"></a>

## terse::traits::test_versioned_serialize_member

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Traits.h, строка 117 · prototype

```
true_sink<decltype(std::declval<T> ().serialize (std::declval<T &> (),V{})) > terse::traits::test_versioned_serialize_member(std::int32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-92144"></a>

## terse::traits::test_versioned_serialize_member

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Traits.h, строка 121 · prototype

```
std::false_type terse::traits::test_versioned_serialize_member(std::uint32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-92145"></a>

## terse::traits::test_versioned_load_member

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Traits.h, строка 127 · prototype

```
true_sink<decltype(std::declval<T> ().load (std::declval<T &> (),V{})) > terse::traits::test_versioned_load_member(std::int32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-92146"></a>

## terse::traits::test_versioned_load_member

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Traits.h, строка 130 · prototype

```
std::false_type terse::traits::test_versioned_load_member(std::uint32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-92147"></a>

## terse::traits::test_versioned_save_member

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Traits.h, строка 136 · prototype

```
true_sink<decltype(std::declval<T> ().save (std::declval<T &> (),V{})) > terse::traits::test_versioned_save_member(std::int32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-92148"></a>

## terse::traits::test_versioned_save_member

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Traits.h, строка 139 · prototype

```
std::false_type terse::traits::test_versioned_save_member(std::uint32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-92149"></a>

## terse::traits::test_versioned_serialize_function

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Traits.h, строка 147 · prototype

```
true_sink<decltype(serialize (std::declval<T &> (),V{},std::declval<T &> ())) > terse::traits::test_versioned_serialize_function(std::int32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-92150"></a>

## terse::traits::test_versioned_serialize_function

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Traits.h, строка 151 · prototype

```
std::false_type terse::traits::test_versioned_serialize_function(std::uint32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-92151"></a>

## terse::traits::test_versioned_load_function

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Traits.h, строка 157 · prototype

```
true_sink<decltype(load (std::declval<T &> (),V{},std::declval<T &> ())) > terse::traits::test_versioned_load_function(std::int32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-92152"></a>

## terse::traits::test_versioned_load_function

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Traits.h, строка 160 · prototype

```
std::false_type terse::traits::test_versioned_load_function(std::uint32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-92153"></a>

## terse::traits::test_versioned_save_function

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Traits.h, строка 166 · prototype

```
true_sink<decltype(save (std::declval<T &> (),V{},std::declval<T &> ())) > terse::traits::test_versioned_save_function(std::int32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-92154"></a>

## terse::traits::test_versioned_save_function

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/Traits.h, строка 169 · prototype

```
std::false_type terse::traits::test_versioned_save_function(std::uint32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-92155"></a>

## terse::ExtendableBinaryInputArchive::endianness

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 45 · function

```
Endianness terse::ExtendableBinaryInputArchive::endianness()
```

AST · строки 45–47

```
46 Возвращает EByteOrder
```

<a id="sym-92156"></a>

## terse::ExtendableBinaryInputArchive::ExtendableBinaryInputArchive

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 53 · function

```
terse::ExtendableBinaryInputArchive::ExtendableBinaryInputArchive(TExtender * extender,TStream * stream_)
```

AST · строки 53–56

```
53 Инициализирует — : BaseArchive{extender}, stream{stream_}
55 Пустое тело функции.
```

<a id="sym-92157"></a>

## terse::ExtendableBinaryInputArchive::isOk

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 58 · function

```
bool terse::ExtendableBinaryInputArchive::isOk()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–60

```
59 Возвращает true
```

<a id="sym-92158"></a>

## terse::ExtendableBinaryInputArchive::sync

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 62 · function

```
void terse::ExtendableBinaryInputArchive::sync()
```

AST · строки 62–63

```
62 Пустое тело функции.
```

<a id="sym-92159"></a>

## terse::ExtendableBinaryInputArchive::label

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 65 · function

```
void terse::ExtendableBinaryInputArchive::label(const char *)
```

AST · строки 65–66

```
65 Пустое тело функции.
```

<a id="sym-92160"></a>

## terse::ExtendableBinaryInputArchive::boundSize

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 68 · function

```
std::size_t terse::ExtendableBinaryInputArchive::boundSize(std::size_t size)
```

AST · строки 68–70

```
69 Возвращает size
```

<a id="sym-92161"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 74 · function

```
void terse::ExtendableBinaryInputArchive::process(Transparent<T> && dest)
```

Передаёт управление process с аргументами dest. Сам вызов записан как отдельная инструкция.

AST · строки 74–76

```
75 Вызывает process(dest)
```

<a id="sym-92162"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 79 · function

```
void terse::ExtendableBinaryInputArchive::process(Transparent<T> & dest)
```

Передаёт управление process с аргументами dest.data. Сам вызов записан как отдельная инструкция.

AST · строки 79–81

```
80 Вызывает process(dest.data)
```

<a id="sym-92163"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 83 · function

```
void terse::ExtendableBinaryInputArchive::process(Anchor<OffsetType> & dest)
```

AST · строки 83–85

```
84 Записывает в dest.value значение static_cast<OffsetType>(stream->tell())
```

<a id="sym-92164"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 87 · function

```
void terse::ExtendableBinaryInputArchive::process(ArchiveOffset<OffsetType> & dest)
```

Передаёт управление process с аргументами dest.value. Сам вызов записан как отдельная инструкция.

AST · строки 87–91

```
90 Вызывает process(dest.value)
```

<a id="sym-92165"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 93 · function

```
void terse::ExtendableBinaryInputArchive::process(typename ArchiveOffset<OffsetType>::Proxy & dest)
```

Передаёт управление stream->seek с аргументами dest.target->value. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает stream->seek(dest.target->value)
```

<a id="sym-92166"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 98 · function

```
void terse::ExtendableBinaryInputArchive::process(typename ArchiveOffset<OffsetType>::Proxy && dest)
```

Передаёт управление process с аргументами dest. Сам вызов записан как отдельная инструкция.

AST · строки 98–100

```
99 Вызывает process(dest)
```

<a id="sym-92167"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 102 · function

```
void terse::ExtendableBinaryInputArchive::process(ArchiveSize<SizeType,OffsetType> & dest)
```

Передаёт управление process с аргументами dest.value. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает process(dest.value)
```

<a id="sym-92168"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 107 · function

```
void terse::ExtendableBinaryInputArchive::process(typename ArchiveSize<SizeType,OffsetType>::Proxy & dest)
```

AST · строки 107–111

```
109 Вызывает assert(dest.base != nullptr)
110 Вызывает stream->seek(dest.base->value + dest.target->value)
```

<a id="sym-92169"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 113 · function

```
void terse::ExtendableBinaryInputArchive::process(typename ArchiveSize<SizeType,OffsetType>::Proxy && dest)
```

Передаёт управление process с аргументами dest. Сам вызов записан как отдельная инструкция.

AST · строки 113–115

```
114 Вызывает process(dest)
```

<a id="sym-92170"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 118 · function

```
std::enable_if<traits::has_versioned_load_member<T,V>::value,void>::type terse::ExtendableBinaryInputArchive::process(Versioned<T,V> && dest)
```

Передаёт управление process с аргументами dest. Сам вызов записан как отдельная инструкция.

AST · строки 118–120

```
119 Вызывает process(dest)
```

<a id="sym-92171"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 123 · function

```
std::enable_if<traits::has_versioned_load_member<T,V>::value,void>::type terse::ExtendableBinaryInputArchive::process(Versioned<T,V> & dest)
```

AST · строки 123–125

```
124 Вызывает dest.data.load(*static_cast<TExtender*>(this), V{})
```

<a id="sym-92172"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 128 · function

```
std::enable_if<traits::has_versioned_serialize_member<T,V>::value,void>::type terse::ExtendableBinaryInputArchive::process(Versioned<T,V> && dest)
```

Передаёт управление process с аргументами dest. Сам вызов записан как отдельная инструкция.

AST · строки 128–130

```
129 Вызывает process(dest)
```

<a id="sym-92173"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 133 · function

```
std::enable_if<traits::has_versioned_serialize_member<T,V>::value,void>::type terse::ExtendableBinaryInputArchive::process(Versioned<T,V> & dest)
```

AST · строки 133–135

```
134 Вызывает dest.data.serialize(*static_cast<TExtender*>(this), V{})
```

<a id="sym-92174"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 138 · function

```
std::enable_if<traits::has_versioned_load_function<T,V>::value,void>::type terse::ExtendableBinaryInputArchive::process(Versioned<T,V> && dest)
```

Передаёт управление process с аргументами dest. Сам вызов записан как отдельная инструкция.

AST · строки 138–140

```
139 Вызывает process(dest)
```

<a id="sym-92175"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 143 · function

```
std::enable_if<traits::has_versioned_load_function<T,V>::value,void>::type terse::ExtendableBinaryInputArchive::process(Versioned<T,V> & dest)
```

AST · строки 143–145

```
144 Вызывает load(*static_cast<TExtender*>(this), V{}, dest.data)
```

<a id="sym-92176"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 148 · function

```
std::enable_if<traits::has_versioned_serialize_function<T,V>::value,void>::type terse::ExtendableBinaryInputArchive::process(Versioned<T,V> && dest)
```

Передаёт управление process с аргументами dest. Сам вызов записан как отдельная инструкция.

AST · строки 148–150

```
149 Вызывает process(dest)
```

<a id="sym-92177"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 153 · function

```
std::enable_if<traits::has_versioned_serialize_function<T,V>::value,void>::type terse::ExtendableBinaryInputArchive::process(Versioned<T,V> & dest)
```

AST · строки 153–155

```
154 Вызывает serialize(*static_cast<TExtender*>(this), V{}, dest.data)
```

<a id="sym-92178"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 162 · function

```
terse::ExtendableBinaryInputArchive::process(Versioned<T,V> && dest)
```

Передаёт управление process с аргументами dest. Сам вызов записан как отдельная инструкция.

AST · строки 162–164

```
163 Вызывает process(dest)
```

<a id="sym-92179"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 171 · function

```
terse::ExtendableBinaryInputArchive::process(Versioned<T,V> & dest)
```

Передаёт управление BaseArchive::dispatch с аргументами dest.data. Сам вызов записан как отдельная инструкция.

AST · строки 171–175

```
174 Вызывает BaseArchive::dispatch(dest.data)
```

<a id="sym-92180"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 178 · function

```
std::enable_if<traits::has_load_member<T>::value,void>::type terse::ExtendableBinaryInputArchive::process(T & dest)
```

AST · строки 178–180

```
179 Вызывает dest.load(*static_cast<TExtender*>(this))
```

<a id="sym-92181"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 183 · function

```
std::enable_if<traits::has_serialize_member<T>::value,void>::type terse::ExtendableBinaryInputArchive::process(T & dest)
```

AST · строки 183–185

```
184 Вызывает dest.serialize(*static_cast<TExtender*>(this))
```

<a id="sym-92182"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 188 · function

```
std::enable_if<traits::has_load_function<T>::value,void>::type terse::ExtendableBinaryInputArchive::process(T & dest)
```

AST · строки 188–190

```
189 Вызывает load(*static_cast<TExtender*>(this), dest)
```

<a id="sym-92183"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 193 · function

```
std::enable_if<traits::has_serialize_function<T>::value,void>::type terse::ExtendableBinaryInputArchive::process(T & dest)
```

AST · строки 193–195

```
194 Вызывает serialize(*static_cast<TExtender*>(this), dest)
```

<a id="sym-92184"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 201 · function

```
terse::ExtendableBinaryInputArchive::process(T & dest)
```

AST · строки 201–205

```
203 Вызывает stream->read(reinterpret_cast<char*>(&dest), sizeof(T))
204 Вызывает SwapFrom<EByteOrder>::swap(dest)
```

<a id="sym-92185"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 208 · function

```
void terse::ExtendableBinaryInputArchive::process(Blob<T,Args...> & dest)
```

AST · строки 208–215

```
209 Операция — using ValueType = typename Blob<T, Args...>::value_type;
211 Если (dest.size() != 0ul)
213   Вызывает stream->read(reinterpret_cast<char*>(dest.data()), dest.size() * sizeof(ValueType))
```

<a id="sym-92186"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 218 · function

```
void terse::ExtendableBinaryInputArchive::process(std::array<T,N> & dest)
```

AST · строки 218–222

```
219 Перебор — for (auto& element : dest)
220   Вызывает BaseArchive::dispatch(element)
```

<a id="sym-92187"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 225 · function

```
void terse::ExtendableBinaryInputArchive::process(std::vector<T,Args...> & dest)
```

AST · строки 225–228

```
226 Объявляет — const auto size = processSize();
227 Вызывает processElements(dest, size)
```

<a id="sym-92188"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 231 · function

```
void terse::ExtendableBinaryInputArchive::process(DynArray<T,Args...> & dest)
```

AST · строки 231–234

```
232 Объявляет — const auto size = processSize();
233 Вызывает processElements(dest, size)
```

<a id="sym-92189"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 237 · function

```
void terse::ExtendableBinaryInputArchive::process(std::basic_string<T,Args...> & dest)
```

AST · строки 237–240

```
238 Объявляет — const auto size = processSize();
239 Вызывает processElements(dest, size)
```

<a id="sym-92190"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 243 · function

```
void terse::ExtendableBinaryInputArchive::process(std::pair<K,V> & dest)
```

AST · строки 243–246

```
244 Вызывает BaseArchive::dispatch(dest.first)
245 Вызывает BaseArchive::dispatch(dest.second)
```

<a id="sym-92191"></a>

## terse::ExtendableBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 249 · function

```
void terse::ExtendableBinaryInputArchive::process(std::tuple<K,V> & dest)
```

AST · строки 249–252

```
250 Вызывает BaseArchive::dispatch(std::get<0>(dest))
251 Вызывает BaseArchive::dispatch(std::get<1>(dest))
```

<a id="sym-92192"></a>

## terse::ExtendableBinaryInputArchive::processSize

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 254 · function

```
std::size_t terse::ExtendableBinaryInputArchive::processSize()
```

AST · строки 254–258

```
255 Объявляет — SizeType size{};
256 Вызывает process(size)
257 Возвращает static_cast<TExtender*>(this)->boundSize(static_cast<std::size_t>(size))
```

<a id="sym-92193"></a>

## terse::ExtendableBinaryInputArchive::processElements

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 263 · function

```
terse::ExtendableBinaryInputArchive::processElements(TContainer & dest,std::size_t size)
```

AST · строки 263–271

```
264 Операция — using ValueType = typename TContainer::value_type;
265 Вызывает dest.clear()
266 Вызывает dest.reserve(size)
267 Цикл — for (std::size_t i = 0ul; i < size; ++i)
268   Вызывает dest.push_back(impl::ValueFactory<ValueType>::create(dest.get_allocator()))
269   Вызывает BaseArchive::dispatch(dest.back())
```

<a id="sym-92194"></a>

## terse::ExtendableBinaryInputArchive::processElements

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 276 · function

```
terse::ExtendableBinaryInputArchive::processElements(TContainer & dest,std::size_t size)
```

AST · строки 276–281

```
277 Вызывает resize(dest, size)
278 Перебор — for (auto& element : dest)
279   Вызывает BaseArchive::dispatch(element)
```

<a id="sym-92195"></a>

## terse::ExtendableBinaryInputArchive::processElements

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 285 · function

```
std::enable_if<traits::is_batchable<TContainer>::value && traits::has_wide_elements<TContainer>::value>::type terse::ExtendableBinaryInputArchive::processElements(TContainer & dest,std::size_t size)
```

AST · строки 285–301

```
286 Операция — using ValueType = typename TContainer::value_type;
287 Если (size != 0ul)
288   Вызывает resize(dest, size)
290   Вызывает stream->read(reinterpret_cast<char*>(&dest[0]), size * sizeof(ValueType))
291   Объявляет — const std::size_t blockWidth = 16ul / sizeof(ValueType);
292   Объявляет — const std::size_t alignedSize = size - (size % blockWidth);
293   Цикл — for (std::size_t i = 0ul; i < alignedSize; i += blockWidth)
294     Вызывает SwapFrom<EByteOrder>::swap(&dest[i])
297   Цикл — for (std::size_t i = alignedSize; i < size; ++i)
298     Вызывает SwapFrom<EByteOrder>::swap(dest[i])
```

<a id="sym-92196"></a>

## terse::ExtendableBinaryInputArchive::processElements

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 305 · function

```
std::enable_if<traits::is_batchable<TContainer>::value &&!traits::has_wide_elements<TContainer>::value>::type terse::ExtendableBinaryInputArchive::processElements(TContainer & dest,std::size_t size)
```

AST · строки 305–312

```
306 Операция — using ValueType = typename TContainer::value_type;
307 Если (size != 0ul)
308   Вызывает resize(dest, size)
310   Вызывает stream->read(reinterpret_cast<char*>(&dest[0]), size * sizeof(ValueType))
```

<a id="sym-92197"></a>

## terse::ExtendableBinaryInputArchive::resize

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 316 · function

```
void terse::ExtendableBinaryInputArchive::resize(TContainer & dest,std::size_t size)
```

Передаёт управление dest.resize с аргументами size. Сам вызов записан как отдельная инструкция.

AST · строки 316–318

```
317 Вызывает dest.resize(size)
```

<a id="sym-92198"></a>

## terse::ExtendableBinaryInputArchive::resize

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 321 · function

```
void terse::ExtendableBinaryInputArchive::resize(DynArray<T,TAllocator> & dest,std::size_t size)
```

Передаёт управление dest.resize_uninitialized с аргументами size. Сам вызов записан как отдельная инструкция.

AST · строки 321–323

```
322 Вызывает dest.resize_uninitialized(size)
```

<a id="sym-92199"></a>

## terse::BinaryInputArchive::BinaryInputArchive

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 340 · function

```
terse::BinaryInputArchive::BinaryInputArchive(TStream * stream_)
```

AST · строки 340–342

```
340 Инициализирует — : BaseArchive{this, stream_}
341 Пустое тело функции.
```

<a id="sym-92200"></a>

## terse::BinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/InputArchive.h, строка 346 · function

```
void terse::BinaryInputArchive::process(T && dest)
```

AST · строки 346–348

```
347 Вызывает BaseArchive::process(std::forward<T>(dest))
```

<a id="sym-92201"></a>

## terse::ExtendableBinaryOutputArchive::endianness

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 48 · function

```
Endianness terse::ExtendableBinaryOutputArchive::endianness()
```

AST · строки 48–50

```
49 Возвращает EByteOrder
```

<a id="sym-92202"></a>

## terse::ExtendableBinaryOutputArchive::ExtendableBinaryOutputArchive

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 53 · function

```
terse::ExtendableBinaryOutputArchive::ExtendableBinaryOutputArchive(TExtender * extender,TStream * stream_)
```

AST · строки 53–56

```
53 Инициализирует — : BaseArchive{extender}, stream{stream_}
55 Пустое тело функции.
```

<a id="sym-92203"></a>

## terse::ExtendableBinaryOutputArchive::isOk

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 58 · function

```
bool terse::ExtendableBinaryOutputArchive::isOk()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–60

```
59 Возвращает true
```

<a id="sym-92204"></a>

## terse::ExtendableBinaryOutputArchive::sync

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 62 · function

```
void terse::ExtendableBinaryOutputArchive::sync()
```

AST · строки 62–63

```
62 Пустое тело функции.
```

<a id="sym-92205"></a>

## terse::ExtendableBinaryOutputArchive::label

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 65 · function

```
void terse::ExtendableBinaryOutputArchive::label(const char *)
```

AST · строки 65–66

```
65 Пустое тело функции.
```

<a id="sym-92206"></a>

## terse::ExtendableBinaryOutputArchive::boundSize

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 68 · function

```
std::size_t terse::ExtendableBinaryOutputArchive::boundSize(std::size_t size)
```

AST · строки 68–70

```
69 Возвращает size
```

<a id="sym-92207"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 74 · function

```
void terse::ExtendableBinaryOutputArchive::process(Transparent<T> && source)
```

Передаёт управление process с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 74–76

```
75 Вызывает process(source)
```

<a id="sym-92208"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 79 · function

```
void terse::ExtendableBinaryOutputArchive::process(Transparent<T> & source)
```

Передаёт управление process с аргументами source.data. Сам вызов записан как отдельная инструкция.

AST · строки 79–81

```
80 Вызывает process(source.data)
```

<a id="sym-92209"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 83 · function

```
void terse::ExtendableBinaryOutputArchive::process(Anchor<OffsetType> & source)
```

AST · строки 83–85

```
84 Записывает в source.value значение static_cast<OffsetType>(stream->tell())
```

<a id="sym-92210"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 87 · function

```
void terse::ExtendableBinaryOutputArchive::process(ArchiveOffset<OffsetType> & source)
```

AST с фрагментами · строки 87–102

```
90 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
91   Операция — #pragma GCC diagnostic push
92   Операция — #pragma GCC diagnostic ignored "-Wuseless-cast"
94 Записывает в source.position значение static_cast<decltype(source.position)>(stream->tell())
95 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
96   Операция — #pragma GCC diagnostic pop
101 Вложенное определение — process(typename ArchiveOffset<OffsetType>::ValueType{}
101 Фрагмент с неоднозначным синтаксисом — )
101 Операция — ;
```

<a id="sym-92211"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 104 · function

```
void terse::ExtendableBinaryOutputArchive::process(typename ArchiveOffset<OffsetType>::Proxy & source)
```

AST · строки 104–115

```
107 Объявляет — auto current = stream->tell();
108 Вызывает assert(current <= std::numeric_limits<OffsetType>::max())
109 Записывает в source.target->value значение static_cast<OffsetType>(current)
111 Вызывает stream->seek(source.target->position)
112 Вызывает process(static_cast<OffsetType>(current))
114 Вызывает stream->seek(current)
```

<a id="sym-92212"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 117 · function

```
void terse::ExtendableBinaryOutputArchive::process(typename ArchiveOffset<OffsetType>::Proxy && source)
```

Передаёт управление process с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 117–119

```
118 Вызывает process(source)
```

<a id="sym-92213"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 121 · function

```
void terse::ExtendableBinaryOutputArchive::process(ArchiveSize<SizeType,OffsetType> & source)
```

AST с фрагментами · строки 121–136

```
124 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
125   Операция — #pragma GCC diagnostic push
126   Операция — #pragma GCC diagnostic ignored "-Wuseless-cast"
128 Записывает в source.position значение static_cast<decltype(source.position)>(stream->tell())
129 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
130   Операция — #pragma GCC diagnostic pop
135 Вложенное определение — process(typename ArchiveSize<SizeType, OffsetType>::ValueType{}
135 Фрагмент с неоднозначным синтаксисом — )
135 Операция — ;
```

<a id="sym-92214"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 138 · function

```
void terse::ExtendableBinaryOutputArchive::process(typename ArchiveSize<SizeType,OffsetType>::Proxy & source)
```

AST · строки 138–152

```
141 Объявляет — const auto current = stream->tell();
142 Вызывает assert(source.base != nullptr)
143 Вызывает assert(source.base->value <= current)
144 Объявляет — auto size = current - source.base->value;
145 Вызывает assert(size <= std::numeric_limits<SizeType>::max())
146 Записывает в source.target->value значение static_cast<SizeType>(size)
148 Вызывает stream->seek(source.target->position)
149 Вызывает process(static_cast<SizeType>(size))
151 Вызывает stream->seek(current)
```

<a id="sym-92215"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 154 · function

```
void terse::ExtendableBinaryOutputArchive::process(typename ArchiveSize<SizeType,OffsetType>::Proxy && source)
```

Передаёт управление process с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 154–156

```
155 Вызывает process(source)
```

<a id="sym-92216"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 159 · function

```
std::enable_if<traits::has_versioned_save_member<T,V>::value,void>::type terse::ExtendableBinaryOutputArchive::process(Versioned<T,V> && source)
```

Передаёт управление process с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 159–161

```
160 Вызывает process(source)
```

<a id="sym-92217"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 164 · function

```
std::enable_if<traits::has_versioned_save_member<T,V>::value,void>::type terse::ExtendableBinaryOutputArchive::process(Versioned<T,V> & source)
```

AST · строки 164–166

```
165 Вызывает source.data.save(*static_cast<TExtender*>(this), V{})
```

<a id="sym-92218"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 169 · function

```
std::enable_if<traits::has_versioned_serialize_member<T,V>::value,void>::type terse::ExtendableBinaryOutputArchive::process(Versioned<T,V> && source)
```

Передаёт управление process с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 169–171

```
170 Вызывает process(source)
```

<a id="sym-92219"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 174 · function

```
std::enable_if<traits::has_versioned_serialize_member<T,V>::value,void>::type terse::ExtendableBinaryOutputArchive::process(Versioned<T,V> & source)
```

AST · строки 174–176

```
175 Вызывает source.data.serialize(*static_cast<TExtender*>(this), V{})
```

<a id="sym-92220"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 179 · function

```
std::enable_if<traits::has_versioned_save_function<T,V>::value,void>::type terse::ExtendableBinaryOutputArchive::process(Versioned<T,V> && source)
```

Передаёт управление process с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 179–181

```
180 Вызывает process(source)
```

<a id="sym-92221"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 184 · function

```
std::enable_if<traits::has_versioned_save_function<T,V>::value,void>::type terse::ExtendableBinaryOutputArchive::process(Versioned<T,V> & source)
```

AST · строки 184–186

```
185 Вызывает save(*static_cast<TExtender*>(this), V{}, source.data)
```

<a id="sym-92222"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 189 · function

```
std::enable_if<traits::has_versioned_serialize_function<T,V>::value,void>::type terse::ExtendableBinaryOutputArchive::process(Versioned<T,V> && source)
```

Передаёт управление process с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 189–191

```
190 Вызывает process(source)
```

<a id="sym-92223"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 194 · function

```
std::enable_if<traits::has_versioned_serialize_function<T,V>::value,void>::type terse::ExtendableBinaryOutputArchive::process(Versioned<T,V> & source)
```

AST · строки 194–196

```
195 Вызывает serialize(*static_cast<TExtender*>(this), V{}, source.data)
```

<a id="sym-92224"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 203 · function

```
terse::ExtendableBinaryOutputArchive::process(Versioned<T,V> && source)
```

Передаёт управление process с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 203–205

```
204 Вызывает process(source)
```

<a id="sym-92225"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 212 · function

```
terse::ExtendableBinaryOutputArchive::process(Versioned<T,V> & dest)
```

Передаёт управление BaseArchive::dispatch с аргументами dest.data. Сам вызов записан как отдельная инструкция.

AST · строки 212–216

```
215 Вызывает BaseArchive::dispatch(dest.data)
```

<a id="sym-92226"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 219 · function

```
std::enable_if<traits::has_save_member<T>::value,void>::type terse::ExtendableBinaryOutputArchive::process(const T & source)
```

AST · строки 219–221

```
220 Вызывает const_cast<T&>(source).save(*static_cast<TExtender*>(this))
```

<a id="sym-92227"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 224 · function

```
std::enable_if<traits::has_serialize_member<T>::value,void>::type terse::ExtendableBinaryOutputArchive::process(const T & source)
```

AST · строки 224–226

```
225 Вызывает const_cast<T&>(source).serialize(*static_cast<TExtender*>(this))
```

<a id="sym-92228"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 229 · function

```
std::enable_if<traits::has_save_function<T>::value,void>::type terse::ExtendableBinaryOutputArchive::process(const T & source)
```

AST · строки 229–231

```
230 Вызывает save(*static_cast<TExtender*>(this), const_cast<T&>(source))
```

<a id="sym-92229"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 234 · function

```
std::enable_if<traits::has_serialize_function<T>::value,void>::type terse::ExtendableBinaryOutputArchive::process(const T & source)
```

AST · строки 234–236

```
235 Вызывает serialize(*static_cast<TExtender*>(this), const_cast<T&>(source))
```

<a id="sym-92230"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 242 · function

```
terse::ExtendableBinaryOutputArchive::process(const T & source)
```

AST · строки 242–248

```
243 Объявляет — T swapped;
244 Вызывает std::memcpy(&swapped, &source, sizeof(T))
245 Вызывает SwapTo<EByteOrder>::swap(swapped)
247 Вызывает stream->write(reinterpret_cast<char*>(&swapped), sizeof(T))
```

<a id="sym-92231"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 251 · function

```
void terse::ExtendableBinaryOutputArchive::process(const Blob<T,Args...> & source)
```

AST · строки 251–257

```
252 Операция — using ValueType = typename Blob<T, Args...>::value_type;
253 Если (source.size() != 0ul)
255   Вызывает stream->write(reinterpret_cast<const char*>(source.data()), source.size() * sizeof(ValueType))
```

<a id="sym-92232"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 260 · function

```
void terse::ExtendableBinaryOutputArchive::process(const std::array<T,N> & source)
```

Передаёт управление processElements с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 260–262

```
261 Вызывает processElements(source)
```

<a id="sym-92233"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 265 · function

```
void terse::ExtendableBinaryOutputArchive::process(const std::vector<T,Args...> & source)
```

AST · строки 265–268

```
266 Вызывает processSize(source.size())
267 Вызывает processElements(source)
```

<a id="sym-92234"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 271 · function

```
void terse::ExtendableBinaryOutputArchive::process(const DynArray<T,Args...> & source)
```

AST · строки 271–274

```
272 Вызывает processSize(source.size())
273 Вызывает processElements(source)
```

<a id="sym-92235"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 277 · function

```
void terse::ExtendableBinaryOutputArchive::process(const std::basic_string<T,Args...> & source)
```

AST · строки 277–280

```
278 Вызывает processSize(source.size())
279 Вызывает processElements(source)
```

<a id="sym-92236"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 283 · function

```
void terse::ExtendableBinaryOutputArchive::process(const std::pair<K,V> & source)
```

AST · строки 283–286

```
284 Вызывает BaseArchive::dispatch(source.first)
285 Вызывает BaseArchive::dispatch(source.second)
```

<a id="sym-92237"></a>

## terse::ExtendableBinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 289 · function

```
void terse::ExtendableBinaryOutputArchive::process(const std::tuple<K,V> & source)
```

AST · строки 289–292

```
290 Вызывает BaseArchive::dispatch(std::get<0>(source))
291 Вызывает BaseArchive::dispatch(std::get<1>(source))
```

<a id="sym-92238"></a>

## terse::ExtendableBinaryOutputArchive::processSize

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 294 · function

```
void terse::ExtendableBinaryOutputArchive::processSize(std::size_t size)
```

AST · строки 294–297

```
295 Вызывает assert(size <= std::numeric_limits<SizeType>::max())
296 Вызывает process(static_cast<SizeType>(size))
```

<a id="sym-92239"></a>

## terse::ExtendableBinaryOutputArchive::processElements

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 300 · function

```
std::enable_if<!traits::is_batchable<TContainer>::value>::type terse::ExtendableBinaryOutputArchive::processElements(const TContainer & source)
```

AST · строки 300–304

```
301 Перебор — for (const auto& element : source)
302   Вызывает BaseArchive::dispatch(element)
```

<a id="sym-92240"></a>

## terse::ExtendableBinaryOutputArchive::processElements

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 308 · function

```
std::enable_if<traits::is_batchable<TContainer>::value && traits::has_wide_elements<TContainer>::value>::type terse::ExtendableBinaryOutputArchive::processElements(const TContainer & source)
```

AST · строки 308–312

```
309 Перебор — for (const auto& element : source)
310   Вызывает BaseArchive::dispatch(element)
```

<a id="sym-92241"></a>

## terse::ExtendableBinaryOutputArchive::processElements

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 316 · function

```
std::enable_if<traits::is_batchable<TContainer>::value &&!traits::has_wide_elements<TContainer>::value>::type terse::ExtendableBinaryOutputArchive::processElements(const TContainer & source)
```

AST · строки 316–326

```
317 Операция — using ValueType = typename TContainer::value_type;
318 Объявляет — const auto size = source.size();
319 Ветка препроцессора — #ifdef _MSC_VER
320   Операция — #pragma warning(suppress : 6326)
322 Если (size != 0ul)
324   Вызывает stream->write(reinterpret_cast<const char*>(&source[0]), size * sizeof(ValueType))
```

<a id="sym-92242"></a>

## terse::BinaryOutputArchive::BinaryOutputArchive

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 343 · function

```
terse::BinaryOutputArchive::BinaryOutputArchive(TStream * stream_)
```

AST · строки 343–345

```
343 Инициализирует — : BaseArchive{this, stream_}
344 Пустое тело функции.
```

<a id="sym-92243"></a>

## terse::BinaryOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/binary/OutputArchive.h, строка 349 · function

```
void terse::BinaryOutputArchive::process(T && dest)
```

AST · строки 349–351

```
350 Вызывает BaseArchive::process(std::forward<T>(dest))
```

<a id="sym-92244"></a>

## terse::ExtendableJSONInputArchive::ExtendableJSONInputArchive

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 51 · function

```
terse::ExtendableJSONInputArchive::ExtendableJSONInputArchive(TExtender * extender,TStream * stream_)
```

AST · строки 51–56

```
51 Инициализирует — : BaseArchive{extender}, streamBuf{stream_}, stream{&streamBuf}, state{false, false, false}
55 Пустое тело функции.
```

<a id="sym-92245"></a>

## terse::ExtendableJSONInputArchive::isOk

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 58 · function

```
bool terse::ExtendableJSONInputArchive::isOk() const
```

Возвращает результат применения оператора ! к state.malformed.

AST · строки 58–60

```
59 Возвращает !state.malformed
```

<a id="sym-92246"></a>

## terse::ExtendableJSONInputArchive::sync

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 62 · function

```
void terse::ExtendableJSONInputArchive::sync()
```

AST · строки 62–63

```
62 Пустое тело функции.
```

<a id="sym-92247"></a>

## terse::ExtendableJSONInputArchive::boundSize

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 65 · function

```
std::size_t terse::ExtendableJSONInputArchive::boundSize(std::size_t size)
```

AST · строки 65–67

```
66 Возвращает size
```

<a id="sym-92248"></a>

## terse::ExtendableJSONInputArchive::label

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 69 · function

```
void terse::ExtendableJSONInputArchive::label(const char * value)
```

AST · строки 69–106

```
70 Если (state.malformed)
71   Завершает вызов без значения
74 Вызывает skipWhiteSpace()
76 Если (state.firstMember)
77   Записывает в state.firstMember значение false
78 Иначе
79   Если (!expectChar(','))
80     Завершает вызов без значения
82   Вызывает skipWhiteSpace()
85 Если (!expectChar('"'))
86   Завершает вызов без значения
89 Цикл — for (std::size_t i = {}; i < std::strlen(value); ++i)
90   Если (!expectChar(value[i]))
91     Завершает вызов без значения
95 Если (!expectChar('"'))
96   Завершает вызов без значения
99 Вызывает skipWhiteSpace()
101 Если (!expectChar(':'))
102   Завершает вызов без значения
105 Вызывает skipWhiteSpace()
```

<a id="sym-92249"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 110 · function

```
void terse::ExtendableJSONInputArchive::process(Transparent<T> && dest)
```

Передаёт управление process с аргументами dest. Сам вызов записан как отдельная инструкция.

AST · строки 110–112

```
111 Вызывает process(dest)
```

<a id="sym-92250"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 115 · function

```
void terse::ExtendableJSONInputArchive::process(Transparent<T> & dest)
```

AST · строки 115–118

```
116 Вызывает pushTransparency()
117 Вызывает process(dest.data)
```

<a id="sym-92251"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 120 · function

```
void terse::ExtendableJSONInputArchive::process(Anchor<OffsetType> &)
```

AST · строки 120–122

```
120 Пустое тело функции.
```

<a id="sym-92252"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 124 · function

```
void terse::ExtendableJSONInputArchive::process(ArchiveOffset<OffsetType> & dest)
```

Передаёт управление process с аргументами dest.value. Сам вызов записан как отдельная инструкция.

AST · строки 124–126

```
125 Вызывает process(dest.value)
```

<a id="sym-92253"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 128 · function

```
void terse::ExtendableJSONInputArchive::process(typename ArchiveOffset<OffsetType>::Proxy &)
```

AST · строки 128–130

```
128 Пустое тело функции.
```

<a id="sym-92254"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 132 · function

```
void terse::ExtendableJSONInputArchive::process(typename ArchiveOffset<OffsetType>::Proxy &&)
```

AST · строки 132–134

```
132 Пустое тело функции.
```

<a id="sym-92255"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 136 · function

```
void terse::ExtendableJSONInputArchive::process(ArchiveSize<SizeType,OffsetType> & dest)
```

Передаёт управление process с аргументами dest.value. Сам вызов записан как отдельная инструкция.

AST · строки 136–138

```
137 Вызывает process(dest.value)
```

<a id="sym-92256"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 140 · function

```
void terse::ExtendableJSONInputArchive::process(typename ArchiveSize<SizeType,OffsetType>::Proxy &)
```

AST · строки 140–142

```
140 Пустое тело функции.
```

<a id="sym-92257"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 144 · function

```
void terse::ExtendableJSONInputArchive::process(typename ArchiveSize<SizeType,OffsetType>::Proxy &&)
```

AST · строки 144–146

```
144 Пустое тело функции.
```

<a id="sym-92258"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 149 · function

```
std::enable_if<traits::has_versioned_load_member<T,V>::value,void>::type terse::ExtendableJSONInputArchive::process(Versioned<T,V> && dest)
```

Передаёт управление process с аргументами dest. Сам вызов записан как отдельная инструкция.

AST · строки 149–151

```
150 Вызывает process(dest)
```

<a id="sym-92259"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 154 · function

```
std::enable_if<traits::has_versioned_load_member<T,V>::value,void>::type terse::ExtendableJSONInputArchive::process(Versioned<T,V> & dest)
```

AST · строки 154–169

```
155 Если (state.malformed)
156   Завершает вызов без значения
159 Объявляет — const bool transparent = popTransparency();
160 Если (!transparent)
161   Вызывает preStructInput()
164 Вызывает dest.data.load(*static_cast<TExtender*>(this), V{})
166 Если (!transparent)
167   Вызывает postStructInput()
```

<a id="sym-92260"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 172 · function

```
std::enable_if<traits::has_versioned_serialize_member<T,V>::value,void>::type terse::ExtendableJSONInputArchive::process(Versioned<T,V> && dest)
```

Передаёт управление process с аргументами dest. Сам вызов записан как отдельная инструкция.

AST · строки 172–174

```
173 Вызывает process(dest)
```

<a id="sym-92261"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 177 · function

```
std::enable_if<traits::has_versioned_serialize_member<T,V>::value,void>::type terse::ExtendableJSONInputArchive::process(Versioned<T,V> & dest)
```

AST · строки 177–192

```
178 Если (state.malformed)
179   Завершает вызов без значения
182 Объявляет — const bool transparent = popTransparency();
183 Если (!transparent)
184   Вызывает preStructInput()
187 Вызывает dest.data.serialize(*static_cast<TExtender*>(this), V{})
189 Если (!transparent)
190   Вызывает postStructInput()
```

<a id="sym-92262"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 195 · function

```
std::enable_if<traits::has_versioned_load_function<T,V>::value,void>::type terse::ExtendableJSONInputArchive::process(Versioned<T,V> && dest)
```

Передаёт управление process с аргументами dest. Сам вызов записан как отдельная инструкция.

AST · строки 195–197

```
196 Вызывает process(dest)
```

<a id="sym-92263"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 200 · function

```
std::enable_if<traits::has_versioned_load_function<T,V>::value,void>::type terse::ExtendableJSONInputArchive::process(Versioned<T,V> & dest)
```

AST · строки 200–215

```
201 Если (state.malformed)
202   Завершает вызов без значения
205 Объявляет — const bool transparent = popTransparency();
206 Если (!transparent)
207   Вызывает preStructInput()
210 Вызывает load(*static_cast<TExtender*>(this), V{}, dest.data)
212 Если (!transparent)
213   Вызывает postStructInput()
```

<a id="sym-92264"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 218 · function

```
std::enable_if<traits::has_versioned_serialize_function<T,V>::value,void>::type terse::ExtendableJSONInputArchive::process(Versioned<T,V> && dest)
```

Передаёт управление process с аргументами dest. Сам вызов записан как отдельная инструкция.

AST · строки 218–220

```
219 Вызывает process(dest)
```

<a id="sym-92265"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 223 · function

```
std::enable_if<traits::has_versioned_serialize_function<T,V>::value,void>::type terse::ExtendableJSONInputArchive::process(Versioned<T,V> & dest)
```

AST · строки 223–238

```
224 Если (state.malformed)
225   Завершает вызов без значения
228 Объявляет — const bool transparent = popTransparency();
229 Если (!transparent)
230   Вызывает preStructInput()
233 Вызывает serialize(*static_cast<TExtender*>(this), V{}, dest.data)
235 Если (!transparent)
236   Вызывает postStructInput()
```

<a id="sym-92266"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 245 · function

```
terse::ExtendableJSONInputArchive::process(Versioned<T,V> && dest)
```

Передаёт управление process с аргументами dest. Сам вызов записан как отдельная инструкция.

AST · строки 245–247

```
246 Вызывает process(dest)
```

<a id="sym-92267"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 254 · function

```
terse::ExtendableJSONInputArchive::process(Versioned<T,V> & dest)
```

Передаёт управление BaseArchive::dispatch с аргументами dest.data. Сам вызов записан как отдельная инструкция.

AST · строки 254–258

```
257 Вызывает BaseArchive::dispatch(dest.data)
```

<a id="sym-92268"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 261 · function

```
std::enable_if<traits::has_load_member<T>::value,void>::type terse::ExtendableJSONInputArchive::process(T & dest)
```

AST · строки 261–276

```
262 Если (state.malformed)
263   Завершает вызов без значения
266 Объявляет — const bool transparent = popTransparency();
267 Если (!transparent)
268   Вызывает preStructInput()
271 Вызывает dest.load(*static_cast<TExtender*>(this))
273 Если (!transparent)
274   Вызывает postStructInput()
```

<a id="sym-92269"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 279 · function

```
std::enable_if<traits::has_serialize_member<T>::value,void>::type terse::ExtendableJSONInputArchive::process(T & dest)
```

AST · строки 279–294

```
280 Если (state.malformed)
281   Завершает вызов без значения
284 Объявляет — const bool transparent = popTransparency();
285 Если (!transparent)
286   Вызывает preStructInput()
289 Вызывает dest.serialize(*static_cast<TExtender*>(this))
291 Если (!transparent)
292   Вызывает postStructInput()
```

<a id="sym-92270"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 297 · function

```
std::enable_if<traits::has_load_function<T>::value,void>::type terse::ExtendableJSONInputArchive::process(T & dest)
```

AST · строки 297–312

```
298 Если (state.malformed)
299   Завершает вызов без значения
302 Объявляет — const bool transparent = popTransparency();
303 Если (!transparent)
304   Вызывает preStructInput()
307 Вызывает load(*static_cast<TExtender*>(this), dest)
309 Если (!transparent)
310   Вызывает postStructInput()
```

<a id="sym-92271"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 315 · function

```
std::enable_if<traits::has_serialize_function<T>::value,void>::type terse::ExtendableJSONInputArchive::process(T & dest)
```

AST · строки 315–330

```
316 Если (state.malformed)
317   Завершает вызов без значения
320 Объявляет — const bool transparent = popTransparency();
321 Если (!transparent)
322   Вызывает preStructInput()
325 Вызывает serialize(*static_cast<TExtender*>(this), dest)
327 Если (!transparent)
328   Вызывает postStructInput()
```

<a id="sym-92272"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 336 · function

```
terse::ExtendableJSONInputArchive::process(T & dest)
```

AST · строки 336–341

```
337 Если (state.malformed)
338   Завершает вызов без значения
340 Операция — stream >> dest
```

<a id="sym-92273"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 343 · function

```
void terse::ExtendableJSONInputArchive::process(char & dest)
```

AST · строки 343–355

```
344 Если (!expectChar('"'))
345   Завершает вызов без значения
348 Если (!readChar(&dest))
349   Завершает вызов без значения
352 Если (!expectChar('"'))
353   Завершает вызов без значения
```

<a id="sym-92274"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 357 · function

```
void terse::ExtendableJSONInputArchive::process(std::uint8_t & dest)
```

AST · строки 357–361

```
358 Объявляет — std::uint16_t temp = {};
359 Операция — stream >> temp
360 Записывает в dest значение static_cast<std::uint8_t>(temp)
```

<a id="sym-92275"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 363 · function

```
void terse::ExtendableJSONInputArchive::process(std::int8_t & dest)
```

AST · строки 363–367

```
364 Объявляет — std::int16_t temp = {};
365 Операция — stream >> temp
366 Записывает в dest значение static_cast<std::int8_t>(temp)
```

<a id="sym-92276"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 370 · function

```
void terse::ExtendableJSONInputArchive::process(Blob<T,Args...> & dest)
```

AST · строки 370–380

```
371 Объявляет — std::basic_string<char, std::char_traits<char>, typename Blob<T, Args...>::allocator_type> buffer{dest.get_allocator()};
375 Вызывает buffer.reserve(base64encode(dest.size()))
377 Вызывает process(buffer)
379 Вызывает base64decode(dest.data(), buffer.data(), buffer.size())
```

<a id="sym-92277"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 383 · function

```
void terse::ExtendableJSONInputArchive::process(std::array<T,N> & dest)
```

AST · строки 383–418

```
384 Если (state.malformed)
385   Завершает вызов без значения
388 Вызывает skipWhiteSpace()
389 Если (!expectChar('['))
390   Завершает вызов без значения
392 Вызывает skipWhiteSpace()
394 Если (stream.peek() == ']')
395   Вызывает expectChar(']')
396   Завершает вызов без значения
399 Перебор — for (auto& element : dest)
400   Вызывает BaseArchive::dispatch(element)
401   Если (state.malformed)
402     Завершает вызов без значения
405   Вызывает skipWhiteSpace()
406   Объявляет — char ch = {};
407   Если (!readChar(&ch))
408     Завершает вызов без значения
410   Если (ch == ',')
411     Вызывает skipWhiteSpace()
412   Иначе
412     Если (ch == ']')
413       Выходит из ближайшего цикла или switch — break;
417 Вызывает skipWhiteSpace()
```

<a id="sym-92278"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 421 · function

```
void terse::ExtendableJSONInputArchive::process(std::vector<T,Args...> & dest)
```

AST · строки 421–458

```
422 Если (state.malformed)
423   Завершает вызов без значения
426 Вызывает skipWhiteSpace()
427 Если (!expectChar('['))
428   Завершает вызов без значения
430 Вызывает skipWhiteSpace()
432 Если (stream.peek() == ']')
433   Вызывает expectChar(']')
434   Завершает вызов без значения
437 Вызывает dest.clear()
438 Цикл с условием — while (true)
439   Вызывает dest.push_back(impl::ValueFactory<T>::create(dest.get_allocator()))
440   Вызывает BaseArchive::dispatch(dest.back())
441   Если (state.malformed)
442     Завершает вызов без значения
445   Вызывает skipWhiteSpace()
446   Объявляет — char ch = {};
447   Если (!readChar(&ch))
448     Завершает вызов без значения
450   Если (ch == ',')
451     Вызывает skipWhiteSpace()
452   Иначе
452     Если (ch == ']')
453       Выходит из ближайшего цикла или switch — break;
457 Вызывает skipWhiteSpace()
```

<a id="sym-92279"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 461 · function

```
void terse::ExtendableJSONInputArchive::process(DynArray<T,Args...> & dest)
```

AST · строки 461–505

```
462 Если (state.malformed)
463   Завершает вызов без значения
466 Вызывает skipWhiteSpace()
467 Если (!expectChar('['))
468   Завершает вызов без значения
470 Вызывает skipWhiteSpace()
472 Если (stream.peek() == ']')
473   Вызывает expectChar(']')
474   Завершает вызов без значения
477 Вызывает dest.resize_uninitialized(1ul)
478 Объявляет — std::size_t validElementCount = {};
480 Цикл с условием — while (true)
481   Вызывает BaseArchive::dispatch(dest[validElementCount])
482   Если (state.malformed)
483     Выходит из ближайшего цикла или switch — break;
486   Операция — ++validElementCount
487   Если (validElementCount == dest.size())
488     Вызывает dest.resize_uninitialized(dest.size() * 2ul)
491   Вызывает skipWhiteSpace()
492   Объявляет — char ch = {};
493   Если (!readChar(&ch))
494     Выходит из ближайшего цикла или switch — break;
496   Если (ch == ',')
497     Вызывает skipWhiteSpace()
498   Иначе
498     Если (ch == ']')
499       Выходит из ближайшего цикла или switch — break;
503 Вызывает dest.resize(validElementCount)
504 Вызывает skipWhiteSpace()
```

<a id="sym-92280"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 508 · function

```
void terse::ExtendableJSONInputArchive::process(std::basic_string<T,Args...> & dest)
```

AST · строки 508–529

```
509 Если (state.malformed)
510   Завершает вызов без значения
513 Если (!expectChar('"'))
514   Завершает вызов без значения
517 Вызывает dest.clear()
518 Объявляет — char ch = {};
519 Цикл с условием — while (readChar(&ch))
520   Если (ch == '"')
521     Завершает вызов без значения
522   Иначе
523     Вызывает dest.push_back(ch)
528 Записывает в state.malformed значение true
```

<a id="sym-92281"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 532 · function

```
void terse::ExtendableJSONInputArchive::process(std::pair<K,V> & dest)
```

AST · строки 532–558

```
533 Если (state.malformed)
534   Завершает вызов без значения
537 Вызывает skipWhiteSpace()
538 Если (!expectChar('['))
539   Завершает вызов без значения
541 Вызывает skipWhiteSpace()
543 Вызывает BaseArchive::dispatch(dest.first)
545 Вызывает skipWhiteSpace()
546 Если (!expectChar(','))
547   Завершает вызов без значения
549 Вызывает skipWhiteSpace()
551 Вызывает BaseArchive::dispatch(dest.second)
553 Вызывает skipWhiteSpace()
554 Если (!expectChar(']'))
555   Завершает вызов без значения
557 Вызывает skipWhiteSpace()
```

<a id="sym-92282"></a>

## terse::ExtendableJSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 561 · function

```
void terse::ExtendableJSONInputArchive::process(std::tuple<K,V> & dest)
```

AST · строки 561–587

```
562 Если (state.malformed)
563   Завершает вызов без значения
566 Вызывает skipWhiteSpace()
567 Если (!expectChar('['))
568   Завершает вызов без значения
570 Вызывает skipWhiteSpace()
572 Вызывает BaseArchive::dispatch(std::get<0>(dest))
574 Вызывает skipWhiteSpace()
575 Если (!expectChar(','))
576   Завершает вызов без значения
578 Вызывает skipWhiteSpace()
580 Вызывает BaseArchive::dispatch(std::get<1>(dest))
582 Вызывает skipWhiteSpace()
583 Если (!expectChar(']'))
584   Завершает вызов без значения
586 Вызывает skipWhiteSpace()
```

<a id="sym-92283"></a>

## terse::ExtendableJSONInputArchive::readChar

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 590 · function

```
bool terse::ExtendableJSONInputArchive::readChar(char * dest)
```

AST · строки 590–596

```
591 Если (!stream.read(dest, 1))
592   Записывает в state.malformed значение true
593   Возвращает false
595 Возвращает true
```

<a id="sym-92284"></a>

## terse::ExtendableJSONInputArchive::expectChar

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 598 · function

```
bool terse::ExtendableJSONInputArchive::expectChar(char expected)
```

AST · строки 598–608

```
599 Объявляет — char ch = {};
600 Если (!readChar(&ch))
601   Возвращает false
603 Если (ch != expected)
604   Записывает в state.malformed значение true
605   Возвращает false
607 Возвращает true
```

<a id="sym-92285"></a>

## terse::ExtendableJSONInputArchive::skipWhiteSpace

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 610 · function

```
void terse::ExtendableJSONInputArchive::skipWhiteSpace()
```

Передаёт управление std::ws с аргументами stream. Сам вызов записан как отдельная инструкция.

AST · строки 610–612

```
611 Вызывает std::ws(stream)
```

<a id="sym-92286"></a>

## terse::ExtendableJSONInputArchive::preStructInput

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 614 · function

```
void terse::ExtendableJSONInputArchive::preStructInput()
```

AST · строки 614–622

```
615 Записывает в state.firstMember значение true
617 Вызывает skipWhiteSpace()
618 Если (!expectChar('{'))
619   Завершает вызов без значения
621 Вызывает skipWhiteSpace()
```

<a id="sym-92287"></a>

## terse::ExtendableJSONInputArchive::postStructInput

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 624 · function

```
void terse::ExtendableJSONInputArchive::postStructInput()
```

AST · строки 624–630

```
625 Вызывает skipWhiteSpace()
626 Если (!expectChar('}'))
627   Завершает вызов без значения
629 Вызывает skipWhiteSpace()
```

<a id="sym-92288"></a>

## terse::ExtendableJSONInputArchive::pushTransparency

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 632 · function

```
void terse::ExtendableJSONInputArchive::pushTransparency()
```

Выполняет присваивание state.transparent из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 632–634

```
633 Записывает в state.transparent значение true
```

<a id="sym-92289"></a>

## terse::ExtendableJSONInputArchive::popTransparency

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 636 · function

```
bool terse::ExtendableJSONInputArchive::popTransparency()
```

AST · строки 636–640

```
637 Объявляет — const bool transparent = state.transparent;
638 Записывает в state.transparent значение false
639 Возвращает transparent
```

<a id="sym-92290"></a>

## terse::JSONInputArchive::JSONInputArchive

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 662 · function

```
terse::JSONInputArchive::JSONInputArchive(TStream * stream_)
```

AST · строки 662–664

```
662 Инициализирует — : BaseArchive{this, stream_}
663 Пустое тело функции.
```

<a id="sym-92291"></a>

## terse::JSONInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/InputArchive.h, строка 668 · function

```
void terse::JSONInputArchive::process(T && dest)
```

AST · строки 668–670

```
669 Вызывает BaseArchive::process(std::forward<T>(dest))
```

<a id="sym-92292"></a>

## terse::ExtendableJSONOutputArchive::ExtendableJSONOutputArchive

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 51 · function

```
terse::ExtendableJSONOutputArchive::ExtendableJSONOutputArchive(TExtender * extender,TStream * stream_,std::uint32_t indentWidth)
```

AST · строки 51–56

```
51 Инициализирует — : BaseArchive{extender}, streamBuf{stream_}, stream{&streamBuf}, state{indentWidth, 0u, false, false}
55 Пустое тело функции.
```

<a id="sym-92293"></a>

## terse::ExtendableJSONOutputArchive::isOk

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 58 · function

```
bool terse::ExtendableJSONOutputArchive::isOk()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–60

```
59 Возвращает true
```

<a id="sym-92294"></a>

## terse::ExtendableJSONOutputArchive::sync

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 62 · function

```
void terse::ExtendableJSONOutputArchive::sync()
```

AST · строки 62–64

```
63 Операция — stream << std::flush
```

<a id="sym-92295"></a>

## terse::ExtendableJSONOutputArchive::boundSize

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 66 · function

```
std::size_t terse::ExtendableJSONOutputArchive::boundSize(std::size_t size)
```

AST · строки 66–68

```
67 Возвращает size
```

<a id="sym-92296"></a>

## terse::ExtendableJSONOutputArchive::label

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 70 · function

```
void terse::ExtendableJSONOutputArchive::label(const char * value)
```

AST · строки 70–78

```
71 Если (state.firstMember)
72   Записывает в state.firstMember значение false
73 Иначе
74   Операция — stream << ",\n"
76 Вызывает indent()
77 Операция — stream << "\"" << value << "\"" << ": "
```

<a id="sym-92297"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 82 · function

```
void terse::ExtendableJSONOutputArchive::process(Transparent<T> && source)
```

Передаёт управление process с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 82–84

```
83 Вызывает process(source)
```

<a id="sym-92298"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 87 · function

```
void terse::ExtendableJSONOutputArchive::process(Transparent<T> & source)
```

AST · строки 87–90

```
88 Вызывает pushTransparency()
89 Вызывает process(source.data)
```

<a id="sym-92299"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 92 · function

```
void terse::ExtendableJSONOutputArchive::process(Anchor<OffsetType> &)
```

AST · строки 92–94

```
92 Пустое тело функции.
```

<a id="sym-92300"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 96 · function

```
void terse::ExtendableJSONOutputArchive::process(ArchiveOffset<OffsetType> & source)
```

Передаёт управление process с аргументами source.value. Сам вызов записан как отдельная инструкция.

AST · строки 96–98

```
97 Вызывает process(source.value)
```

<a id="sym-92301"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 100 · function

```
void terse::ExtendableJSONOutputArchive::process(typename ArchiveOffset<OffsetType>::Proxy &)
```

AST · строки 100–102

```
100 Пустое тело функции.
```

<a id="sym-92302"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 104 · function

```
void terse::ExtendableJSONOutputArchive::process(typename ArchiveOffset<OffsetType>::Proxy &&)
```

AST · строки 104–106

```
104 Пустое тело функции.
```

<a id="sym-92303"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 108 · function

```
void terse::ExtendableJSONOutputArchive::process(ArchiveSize<SizeType,OffsetType> & source)
```

Передаёт управление process с аргументами source.value. Сам вызов записан как отдельная инструкция.

AST · строки 108–110

```
109 Вызывает process(source.value)
```

<a id="sym-92304"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 112 · function

```
void terse::ExtendableJSONOutputArchive::process(typename ArchiveSize<SizeType,OffsetType>::Proxy &)
```

AST · строки 112–114

```
112 Пустое тело функции.
```

<a id="sym-92305"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 116 · function

```
void terse::ExtendableJSONOutputArchive::process(typename ArchiveSize<SizeType,OffsetType>::Proxy &&)
```

AST · строки 116–118

```
116 Пустое тело функции.
```

<a id="sym-92306"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 121 · function

```
std::enable_if<traits::has_versioned_save_member<T,V>::value,void>::type terse::ExtendableJSONOutputArchive::process(Versioned<T,V> && source)
```

Передаёт управление process с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 121–123

```
122 Вызывает process(source)
```

<a id="sym-92307"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 126 · function

```
std::enable_if<traits::has_versioned_save_member<T,V>::value,void>::type terse::ExtendableJSONOutputArchive::process(Versioned<T,V> & source)
```

AST · строки 126–135

```
127 Объявляет — const bool transparent = popTransparency();
128 Если (!transparent)
129   Вызывает preStructOutput()
131 Вызывает const_cast<T&>(source.data).save(*static_cast<TExtender*>(this), V{})
132 Если (!transparent)
133   Вызывает postStructOutput()
```

<a id="sym-92308"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 138 · function

```
std::enable_if<traits::has_versioned_serialize_member<T,V>::value,void>::type terse::ExtendableJSONOutputArchive::process(Versioned<T,V> && source)
```

Передаёт управление process с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 138–140

```
139 Вызывает process(source)
```

<a id="sym-92309"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 143 · function

```
std::enable_if<traits::has_versioned_serialize_member<T,V>::value,void>::type terse::ExtendableJSONOutputArchive::process(Versioned<T,V> & source)
```

AST · строки 143–152

```
144 Объявляет — const bool transparent = popTransparency();
145 Если (!transparent)
146   Вызывает preStructOutput()
148 Вызывает const_cast<T&>(source.data).serialize(*static_cast<TExtender*>(this), V{})
149 Если (!transparent)
150   Вызывает postStructOutput()
```

<a id="sym-92310"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 155 · function

```
std::enable_if<traits::has_versioned_save_function<T,V>::value,void>::type terse::ExtendableJSONOutputArchive::process(Versioned<T,V> && source)
```

Передаёт управление process с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 155–157

```
156 Вызывает process(source)
```

<a id="sym-92311"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 160 · function

```
std::enable_if<traits::has_versioned_save_function<T,V>::value,void>::type terse::ExtendableJSONOutputArchive::process(Versioned<T,V> & source)
```

AST · строки 160–169

```
161 Объявляет — const bool transparent = popTransparency();
162 Если (!transparent)
163   Вызывает preStructOutput()
165 Вызывает save(*static_cast<TExtender*>(this), V{}, const_cast<T&>(source.data))
166 Если (!transparent)
167   Вызывает postStructOutput()
```

<a id="sym-92312"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 172 · function

```
std::enable_if<traits::has_versioned_serialize_function<T,V>::value,void>::type terse::ExtendableJSONOutputArchive::process(Versioned<T,V> && source)
```

Передаёт управление process с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 172–174

```
173 Вызывает process(source)
```

<a id="sym-92313"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 177 · function

```
std::enable_if<traits::has_versioned_serialize_function<T,V>::value,void>::type terse::ExtendableJSONOutputArchive::process(Versioned<T,V> & source)
```

AST · строки 177–186

```
178 Объявляет — const bool transparent = popTransparency();
179 Если (!transparent)
180   Вызывает preStructOutput()
182 Вызывает serialize(*static_cast<TExtender*>(this), V{}, const_cast<T&>(source.data))
183 Если (!transparent)
184   Вызывает postStructOutput()
```

<a id="sym-92314"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 193 · function

```
terse::ExtendableJSONOutputArchive::process(Versioned<T,V> && dest)
```

Передаёт управление process с аргументами dest. Сам вызов записан как отдельная инструкция.

AST · строки 193–195

```
194 Вызывает process(dest)
```

<a id="sym-92315"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 202 · function

```
terse::ExtendableJSONOutputArchive::process(Versioned<T,V> & dest)
```

Передаёт управление BaseArchive::dispatch с аргументами dest.data. Сам вызов записан как отдельная инструкция.

AST · строки 202–206

```
205 Вызывает BaseArchive::dispatch(dest.data)
```

<a id="sym-92316"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 209 · function

```
std::enable_if<traits::has_save_member<T>::value,void>::type terse::ExtendableJSONOutputArchive::process(const T & source)
```

AST · строки 209–218

```
210 Объявляет — const bool transparent = popTransparency();
211 Если (!transparent)
212   Вызывает preStructOutput()
214 Вызывает const_cast<T&>(source).save(*static_cast<TExtender*>(this))
215 Если (!transparent)
216   Вызывает postStructOutput()
```

<a id="sym-92317"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 221 · function

```
std::enable_if<traits::has_serialize_member<T>::value,void>::type terse::ExtendableJSONOutputArchive::process(const T & source)
```

AST · строки 221–230

```
222 Объявляет — const bool transparent = popTransparency();
223 Если (!transparent)
224   Вызывает preStructOutput()
226 Вызывает const_cast<T&>(source).serialize(*static_cast<TExtender*>(this))
227 Если (!transparent)
228   Вызывает postStructOutput()
```

<a id="sym-92318"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 233 · function

```
std::enable_if<traits::has_save_function<T>::value,void>::type terse::ExtendableJSONOutputArchive::process(const T & source)
```

AST · строки 233–242

```
234 Объявляет — const bool transparent = popTransparency();
235 Если (!transparent)
236   Вызывает preStructOutput()
238 Вызывает save(*static_cast<TExtender*>(this), const_cast<T&>(source))
239 Если (!transparent)
240   Вызывает postStructOutput()
```

<a id="sym-92319"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 245 · function

```
std::enable_if<traits::has_serialize_function<T>::value,void>::type terse::ExtendableJSONOutputArchive::process(const T & source)
```

AST · строки 245–254

```
246 Объявляет — const bool transparent = popTransparency();
247 Если (!transparent)
248   Вызывает preStructOutput()
250 Вызывает serialize(*static_cast<TExtender*>(this), const_cast<T&>(source))
251 Если (!transparent)
252   Вызывает postStructOutput()
```

<a id="sym-92320"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 260 · function

```
terse::ExtendableJSONOutputArchive::process(const T & source)
```

AST · строки 260–262

```
261 Операция — stream << source
```

<a id="sym-92321"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 264 · function

```
void terse::ExtendableJSONOutputArchive::process(char source)
```

AST · строки 264–266

```
265 Операция — stream << "\"" << source << "\""
```

<a id="sym-92322"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 268 · function

```
void terse::ExtendableJSONOutputArchive::process(std::uint8_t source)
```

AST · строки 268–270

```
269 Операция — stream << static_cast<std::uint32_t>(source)
```

<a id="sym-92323"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 272 · function

```
void terse::ExtendableJSONOutputArchive::process(std::int8_t source)
```

AST · строки 272–274

```
273 Операция — stream << static_cast<std::int32_t>(source)
```

<a id="sym-92324"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 277 · function

```
void terse::ExtendableJSONOutputArchive::process(const Blob<T,Args...> & source)
```

AST · строки 277–285

```
278 Объявляет — const auto encodedSize = base64encode(source.size());
279 Объявляет — std::basic_string<char, std::char_traits<char>, typename Blob<T, Args...>::allocator_type> buffer{encodedSize, '\0', source.get_allocator()};
282 Вызывает base64encode(&buffer[0], source.data(), source.size())
284 Вызывает process(buffer)
```

<a id="sym-92325"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 288 · function

```
void terse::ExtendableJSONOutputArchive::process(const std::array<T,N> & source)
```

Передаёт управление processElements с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 288–290

```
289 Вызывает processElements(source)
```

<a id="sym-92326"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 293 · function

```
void terse::ExtendableJSONOutputArchive::process(const std::vector<T,Args...> & source)
```

Передаёт управление processElements с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 293–295

```
294 Вызывает processElements(source)
```

<a id="sym-92327"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 298 · function

```
void terse::ExtendableJSONOutputArchive::process(const DynArray<T,Args...> & source)
```

Передаёт управление processElements с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 298–300

```
299 Вызывает processElements(source)
```

<a id="sym-92328"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 303 · function

```
void terse::ExtendableJSONOutputArchive::process(const std::basic_string<T,Args...> & source)
```

AST · строки 303–305

```
304 Операция — stream << "\"" << source << "\""
```

<a id="sym-92329"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 308 · function

```
void terse::ExtendableJSONOutputArchive::process(const std::pair<K,V> & source)
```

AST · строки 308–314

```
309 Операция — stream << "["
310 Вызывает BaseArchive::dispatch(source.first)
311 Операция — stream << ", "
312 Вызывает BaseArchive::dispatch(source.second)
313 Операция — stream << "]"
```

<a id="sym-92330"></a>

## terse::ExtendableJSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 317 · function

```
void terse::ExtendableJSONOutputArchive::process(const std::tuple<K,V> & source)
```

AST · строки 317–323

```
318 Операция — stream << "["
319 Вызывает BaseArchive::dispatch(std::get<0>(source))
320 Операция — stream << ", "
321 Вызывает BaseArchive::dispatch(std::get<1>(source))
322 Операция — stream << "]"
```

<a id="sym-92331"></a>

## terse::ExtendableJSONOutputArchive::processElements

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 326 · function

```
void terse::ExtendableJSONOutputArchive::processElements(const TContainer & source)
```

AST · строки 326–340

```
327 Операция — stream << "["
328 Если (!source.empty())
329   Цикл — for (auto it = source.begin();;)
330     Вызывает BaseArchive::dispatch(*it)
331     Операция — ++it
332     Если (it == source.end())
333       Выходит из ближайшего цикла или switch — break;
334     Иначе
335       Операция — stream << ", "
339 Операция — stream << "]"
```

<a id="sym-92332"></a>

## terse::ExtendableJSONOutputArchive::indent

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 343 · function

```
void terse::ExtendableJSONOutputArchive::indent()
```

AST · строки 343–345

```
344 Вызывает std::fill_n(std::ostream_iterator<char>(stream), state.indentLevel * state.indentWidth, ' ')
```

<a id="sym-92333"></a>

## terse::ExtendableJSONOutputArchive::preStructOutput

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 347 · function

```
void terse::ExtendableJSONOutputArchive::preStructOutput()
```

AST · строки 347–354

```
348 Записывает в state.firstMember значение true
350 Операция — stream << "{"
351 Операция — stream << "\n"
353 Операция — ++state.indentLevel
```

<a id="sym-92334"></a>

## terse::ExtendableJSONOutputArchive::postStructOutput

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 356 · function

```
void terse::ExtendableJSONOutputArchive::postStructOutput()
```

AST · строки 356–362

```
357 Операция — --state.indentLevel
359 Операция — stream << "\n"
360 Вызывает indent()
361 Операция — stream << "}"
```

<a id="sym-92335"></a>

## terse::ExtendableJSONOutputArchive::pushTransparency

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 364 · function

```
void terse::ExtendableJSONOutputArchive::pushTransparency()
```

Выполняет присваивание state.transparent из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 364–366

```
365 Записывает в state.transparent значение true
```

<a id="sym-92336"></a>

## terse::ExtendableJSONOutputArchive::popTransparency

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 368 · function

```
bool terse::ExtendableJSONOutputArchive::popTransparency()
```

AST · строки 368–372

```
369 Объявляет — const bool transparent = state.transparent;
370 Записывает в state.transparent значение false
371 Возвращает transparent
```

<a id="sym-92337"></a>

## terse::JSONOutputArchive::JSONOutputArchive

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 396 · function

```
terse::JSONOutputArchive::JSONOutputArchive(TStream * stream_,std::uint32_t indentWidth_)
```

AST · строки 396–398

```
396 Инициализирует — : BaseArchive{this, stream_, indentWidth_}
397 Пустое тело функции.
```

<a id="sym-92338"></a>

## terse::JSONOutputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/archives/json/OutputArchive.h, строка 402 · function

```
void terse::JSONOutputArchive::process(T && dest)
```

AST · строки 402–404

```
403 Вызывает BaseArchive::process(std::forward<T>(dest))
```

<a id="sym-92339"></a>

## terse::Anchor::Anchor

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/Anchor.h, строка 31 · function

```
terse::Anchor::Anchor()
```

AST · строки 31–35

```
31 Инициализирует — : value{}, onMoveCallback{nullptr}, onMoveCallbackData{nullptr}
34 Пустое тело функции.
```

<a id="sym-92340"></a>

## terse::Anchor::~Anchor

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/Anchor.h, строка 37 · prototype

```
terse::Anchor::~Anchor()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-92341"></a>

## terse::Anchor::Anchor

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/Anchor.h, строка 39 · prototype

```
terse::Anchor::Anchor(const Anchor &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-92342"></a>

## terse::Anchor::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/Anchor.h, строка 40 · prototype

```
Anchor & terse::Anchor::operator =(const Anchor &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-92343"></a>

## terse::Anchor::Anchor

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/Anchor.h, строка 42 · function

```
terse::Anchor::Anchor(Anchor && rhs)
```

AST · строки 42–52

```
42 Инициализирует — : value{}, onMoveCallback{nullptr}, onMoveCallbackData{nullptr}
46 Вызывает std::swap(value, rhs.value)
47 Вызывает std::swap(onMoveCallback, rhs.onMoveCallback)
48 Вызывает std::swap(onMoveCallbackData, rhs.onMoveCallbackData)
49 Если (onMoveCallback)
50   Вызывает onMoveCallback(this, onMoveCallbackData)
```

<a id="sym-92344"></a>

## terse::Anchor::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/Anchor.h, строка 54 · function

```
Anchor & terse::Anchor::operator =(Anchor && rhs)
```

Границы Ctags · строки 54–62

```
55 Вызывает std::swap(value, rhs.value)
56 Вызывает std::swap(onMoveCallback, rhs.onMoveCallback)
57 Вызывает std::swap(onMoveCallbackData, rhs.onMoveCallbackData)
58 Если (onMoveCallback)
59   Вызывает onMoveCallback(this, onMoveCallbackData)
61 Возвращает *this
```

<a id="sym-92345"></a>

## terse::Anchor::onMove

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/Anchor.h, строка 64 · function

```
void terse::Anchor::onMove(OnMoveCallback callback,void * data)
```

AST · строки 64–67

```
65 Записывает в onMoveCallback значение callback
66 Записывает в onMoveCallbackData значение data
```

<a id="sym-92346"></a>

## terse::ArchiveOffset::Proxy::Proxy

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/ArchiveOffset.h, строка 34 · function

```
terse::ArchiveOffset::Proxy::Proxy(ArchiveOffset & ptr)
```

AST · строки 34–46

```
34 Инициализирует — : target{std::addressof(ptr)}
36 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__) && (__GNUC__ >= 12)
37   Операция — #pragma GCC diagnostic push
38   Операция — #pragma GCC diagnostic ignored "-Wdangling-pointer"
40 Ветка препроцессора — #if !defined(__clang_analyzer__)
41   Записывает в target->proxy значение this
43 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__) && (__GNUC__ >= 12)
44   Операция — #pragma GCC diagnostic pop
```

<a id="sym-92347"></a>

## terse::ArchiveOffset::Proxy::~Proxy

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/ArchiveOffset.h, строка 48 · function

```
terse::ArchiveOffset::Proxy::~Proxy()
```

AST · строки 48–52

```
49 Если (target != nullptr)
50   Записывает в target->proxy значение nullptr
```

<a id="sym-92348"></a>

## terse::ArchiveOffset::Proxy::Proxy

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/ArchiveOffset.h, строка 54 · prototype

```
terse::ArchiveOffset::Proxy::Proxy(const Proxy &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-92349"></a>

## terse::ArchiveOffset::Proxy::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/ArchiveOffset.h, строка 55 · prototype

```
Proxy & terse::ArchiveOffset::Proxy::operator =(const Proxy &)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-92350"></a>

## terse::ArchiveOffset::Proxy::Proxy

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/ArchiveOffset.h, строка 57 · function

```
terse::ArchiveOffset::Proxy::Proxy(Proxy && rhs)
```

AST · строки 57–68

```
57 Инициализирует — : target{nullptr}
59 Вызывает std::swap(target, rhs.target)
60 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__) && (__GNUC__ >= 12)
61   Операция — #pragma GCC diagnostic push
62   Операция — #pragma GCC diagnostic ignored "-Wdangling-pointer"
64 Записывает в target->proxy значение this
65 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__) && (__GNUC__ >= 12)
66   Операция — #pragma GCC diagnostic pop
```

<a id="sym-92351"></a>

## terse::ArchiveOffset::Proxy::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/ArchiveOffset.h, строка 70 · function

```
Proxy & terse::ArchiveOffset::Proxy::operator =(Proxy && rhs)
```

Границы Ctags · строки 70–81

```
71 Вызывает std::swap(target, rhs.target)
72 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__) && (__GNUC__ >= 12)
73   Операция — #pragma GCC diagnostic push
74   Операция — #pragma GCC diagnostic ignored "-Wdangling-pointer"
76 Записывает в target->proxy значение this
77 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__) && (__GNUC__ >= 12)
78   Операция — #pragma GCC diagnostic pop
80 Возвращает *this
```

<a id="sym-92352"></a>

## terse::ArchiveOffset::ArchiveOffset

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/ArchiveOffset.h, строка 94 · function

```
terse::ArchiveOffset::ArchiveOffset()
```

AST · строки 94–98

```
94 Инициализирует — : position{}, value{}, proxy{nullptr}
97 Пустое тело функции.
```

<a id="sym-92353"></a>

## terse::ArchiveOffset::~ArchiveOffset

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/ArchiveOffset.h, строка 100 · prototype

```
terse::ArchiveOffset::~ArchiveOffset()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-92354"></a>

## terse::ArchiveOffset::ArchiveOffset

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/ArchiveOffset.h, строка 102 · prototype

```
terse::ArchiveOffset::ArchiveOffset(const ArchiveOffset &)
```

Явное объявление · строки 102–102

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-92355"></a>

## terse::ArchiveOffset::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/ArchiveOffset.h, строка 103 · prototype

```
ArchiveOffset & terse::ArchiveOffset::operator =(const ArchiveOffset &)
```

Явное объявление · строки 103–103

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-92356"></a>

## terse::ArchiveOffset::ArchiveOffset

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/ArchiveOffset.h, строка 105 · function

```
terse::ArchiveOffset::ArchiveOffset(ArchiveOffset && rhs)
```

AST · строки 105–116

```
105 Инициализирует — : position{}, value{}, proxy{nullptr}
109 Вызывает std::swap(position, rhs.position)
110 Вызывает std::swap(value, rhs.value)
111 Вызывает std::swap(proxy, rhs.proxy)
113 Если (proxy != nullptr)
114   Записывает в proxy->target значение this
```

<a id="sym-92357"></a>

## terse::ArchiveOffset::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/ArchiveOffset.h, строка 118 · function

```
ArchiveOffset & terse::ArchiveOffset::operator =(ArchiveOffset && rhs)
```

Границы Ctags · строки 118–127

```
119 Вызывает std::swap(position, rhs.position)
120 Вызывает std::swap(value, rhs.value)
121 Вызывает std::swap(proxy, rhs.proxy)
123 Если (proxy != nullptr)
124   Записывает в proxy->target значение this
126 Возвращает *this
```

<a id="sym-92358"></a>

## terse::proxy

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/ArchiveOffset.h, строка 131 · function

```
ArchiveOffset<TOffset>::Proxy terse::proxy(ArchiveOffset<TOffset> & offset)
```

AST с фрагментами · строки 131–133

```
132 Возвращает typename ArchiveOffset<TOffset>::Proxy{offset}
```

<a id="sym-92359"></a>

## terse::ArchiveSize::Proxy::Proxy

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/ArchiveSize.h, строка 41 · function

```
terse::ArchiveSize::Proxy::Proxy(ArchiveSize & size,Anchor<TOffset> & offset)
```

AST · строки 41–55

```
41 Инициализирует — : target{std::addressof(size)}, base{std::addressof(offset)}
44 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__) && (__GNUC__ >= 12)
45   Операция — #pragma GCC diagnostic push
46   Операция — #pragma GCC diagnostic ignored "-Wdangling-pointer"
48 Ветка препроцессора — #if !defined(__clang_analyzer__)
49   Записывает в target->proxy значение this
50   Вызывает base->onMove(onBaseMoved, this)
52 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__) && (__GNUC__ >= 12)
53   Операция — #pragma GCC diagnostic pop
```

<a id="sym-92360"></a>

## terse::ArchiveSize::Proxy::~Proxy

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/ArchiveSize.h, строка 57 · function

```
terse::ArchiveSize::Proxy::~Proxy()
```

AST · строки 57–64

```
58 Если (target != nullptr)
59   Записывает в target->proxy значение nullptr
61 Если (base != nullptr)
62   Вызывает base->onMove(onBaseMoved, nullptr)
```

<a id="sym-92361"></a>

## terse::ArchiveSize::Proxy::Proxy

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/ArchiveSize.h, строка 66 · prototype

```
terse::ArchiveSize::Proxy::Proxy(const Proxy &)
```

Явное объявление · строки 66–66

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-92362"></a>

## terse::ArchiveSize::Proxy::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/ArchiveSize.h, строка 67 · prototype

```
Proxy & terse::ArchiveSize::Proxy::operator =(const Proxy &)
```

Явное объявление · строки 67–67

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-92363"></a>

## terse::ArchiveSize::Proxy::Proxy

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/ArchiveSize.h, строка 69 · function

```
terse::ArchiveSize::Proxy::Proxy(Proxy && rhs)
```

AST · строки 69–83

```
69 Инициализирует — : target{nullptr}, base{nullptr}
72 Вызывает std::swap(target, rhs.target)
73 Вызывает std::swap(base, rhs.base)
74 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__) && (__GNUC__ >= 12)
75   Операция — #pragma GCC diagnostic push
76   Операция — #pragma GCC diagnostic ignored "-Wdangling-pointer"
78 Записывает в target->proxy значение this
79 Вызывает base->onMove(onBaseMoved, this)
80 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__) && (__GNUC__ >= 12)
81   Операция — #pragma GCC diagnostic pop
```

<a id="sym-92364"></a>

## terse::ArchiveSize::Proxy::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/ArchiveSize.h, строка 85 · function

```
Proxy & terse::ArchiveSize::Proxy::operator =(Proxy && rhs)
```

Границы Ctags · строки 85–98

```
86 Вызывает std::swap(target, rhs.target)
87 Вызывает std::swap(base, rhs.base)
88 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__) && (__GNUC__ >= 12)
89   Операция — #pragma GCC diagnostic push
90   Операция — #pragma GCC diagnostic ignored "-Wdangling-pointer"
92 Записывает в target->proxy значение this
93 Вызывает base->onMove(onBaseMoved, this)
94 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__) && (__GNUC__ >= 12)
95   Операция — #pragma GCC diagnostic pop
97 Возвращает *this
```

<a id="sym-92365"></a>

## terse::ArchiveSize::Proxy::onBaseMoved

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/ArchiveSize.h, строка 101 · function

```
void terse::ArchiveSize::Proxy::onBaseMoved(Anchor<TOffset> * anchor,void * data)
```

AST · строки 101–106

```
102 Если (data != nullptr)
103   Объявляет — auto proxy = static_cast<Proxy*>(data);
104   Записывает в proxy->base значение anchor
```

<a id="sym-92366"></a>

## terse::ArchiveSize::ArchiveSize

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/ArchiveSize.h, строка 118 · function

```
terse::ArchiveSize::ArchiveSize()
```

AST · строки 118–122

```
118 Инициализирует — : position{}, value{}, proxy{nullptr}
121 Пустое тело функции.
```

<a id="sym-92367"></a>

## terse::ArchiveSize::~ArchiveSize

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/ArchiveSize.h, строка 124 · prototype

```
terse::ArchiveSize::~ArchiveSize()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-92368"></a>

## terse::ArchiveSize::ArchiveSize

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/ArchiveSize.h, строка 126 · prototype

```
terse::ArchiveSize::ArchiveSize(const ArchiveSize &)
```

Явное объявление · строки 126–126

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-92369"></a>

## terse::ArchiveSize::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/ArchiveSize.h, строка 127 · prototype

```
ArchiveSize & terse::ArchiveSize::operator =(const ArchiveSize &)
```

Явное объявление · строки 127–127

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-92370"></a>

## terse::ArchiveSize::ArchiveSize

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/ArchiveSize.h, строка 129 · function

```
terse::ArchiveSize::ArchiveSize(ArchiveSize && rhs)
```

AST · строки 129–140

```
129 Инициализирует — : position{}, value{}, proxy{nullptr}
133 Вызывает std::swap(position, rhs.position)
134 Вызывает std::swap(value, rhs.value)
135 Вызывает std::swap(proxy, rhs.proxy)
137 Если (proxy != nullptr)
138   Записывает в proxy->target значение this
```

<a id="sym-92371"></a>

## terse::ArchiveSize::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/ArchiveSize.h, строка 142 · function

```
ArchiveSize & terse::ArchiveSize::operator =(ArchiveSize && rhs)
```

Границы Ctags · строки 142–151

```
143 Вызывает std::swap(position, rhs.position)
144 Вызывает std::swap(value, rhs.value)
145 Вызывает std::swap(proxy, rhs.proxy)
147 Если (proxy != nullptr)
148   Записывает в proxy->target значение this
150 Возвращает *this
```

<a id="sym-92372"></a>

## terse::proxy

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/ArchiveSize.h, строка 155 · function

```
ArchiveSize<TSize,TOffset>::Proxy terse::proxy(ArchiveSize<TSize,TOffset> & size,Anchor<TOffset> & base)
```

AST с фрагментами · строки 155–157

```
156 Возвращает typename ArchiveSize<TSize, TOffset>::Proxy{size, base}
```

<a id="sym-92373"></a>

## terse::Blob::Blob

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/Blob.h, строка 23 · prototype

```
terse::Blob::Blob()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-92374"></a>

## terse::Blob::Blob

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/Blob.h, строка 25 · function

```
terse::Blob::Blob(const allocator_type & alloc)
```

AST · строки 25–27

```
25 Инициализирует — : bytes{alloc}
26 Пустое тело функции.
```

<a id="sym-92375"></a>

## terse::Blob::Blob

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/Blob.h, строка 29 · function

```
terse::Blob::Blob(std::size_t size,const allocator_type & alloc)
```

AST · строки 29–31

```
29 Инициализирует — : bytes{size, alloc}
30 Пустое тело функции.
```

<a id="sym-92376"></a>

## terse::Blob::get_allocator

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/Blob.h, строка 33 · function

```
allocator_type terse::Blob::get_allocator() const
```

Возвращает результат bytes.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–35

```
34 Возвращает bytes.get_allocator()
```

<a id="sym-92377"></a>

## terse::Blob::data

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/Blob.h, строка 37 · function

```
value_type * terse::Blob::data()
```

Возвращает результат bytes.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–39

```
38 Возвращает bytes.data()
```

<a id="sym-92378"></a>

## terse::Blob::data

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/Blob.h, строка 41 · function

```
const value_type * terse::Blob::data() const
```

Возвращает результат bytes.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–43

```
42 Возвращает bytes.data()
```

<a id="sym-92379"></a>

## terse::Blob::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/Blob.h, строка 45 · function

```
std::size_t terse::Blob::size() const
```

Возвращает результат bytes.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–47

```
46 Возвращает bytes.size()
```

<a id="sym-92380"></a>

## terse::Blob::setSize

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/Blob.h, строка 49 · function

```
void terse::Blob::setSize(std::size_t newSize)
```

Передаёт управление bytes.resize_uninitialized с аргументами newSize. Сам вызов записан как отдельная инструкция.

AST · строки 49–51

```
50 Вызывает bytes.resize_uninitialized(newSize)
```

<a id="sym-92381"></a>

## terse::CharInputStreamBuf::CharInputStreamBuf

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/CharInputStreamBuf.h, строка 27 · function

```
terse::CharInputStreamBuf::CharInputStreamBuf(TStream * stream_)
```

AST · строки 27–32

```
27 Инициализирует — : stream{stream_}, buffer{}
30 Объявляет — char* bufferEnd = buffer.data() + buffer.size();
31 Вызывает setg(bufferEnd, bufferEnd, bufferEnd)
```

<a id="sym-92382"></a>

## terse::CharInputStreamBuf::xsgetn

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/CharInputStreamBuf.h, строка 34 · function

```
std::streamsize terse::CharInputStreamBuf::xsgetn(CharType * destination,std::streamsize size)
```

AST · строки 34–61

```
35 Если (size <= 0)
36   Возвращает 0
39 Объявляет — std::streamsize bytesNeeded = size;
42 Если (gptr() < egptr())
43   Объявляет — const std::size_t bytesInBuffer = static_cast<std::size_t>(egptr() - gptr());
44   Объявляет — const std::size_t bytesToCopy = std::min(static_cast<std::size_t>(bytesNeeded), bytesInBuffer);
45   Вызывает std::memcpy(destination, gptr(), bytesToCopy)
46   Обновляет destination операцией += с bytesToCopy
47   Обновляет bytesNeeded операцией -= с static_cast<std::streamsize>(bytesToCopy)
48   Вызывает gbump(static_cast<IntType>(bytesToCopy))
52 Если (bytesNeeded > 0)
53   Объявляет — const auto bytesRead = static_cast<std::streamsize>(stream->read(destination, static_cast<std::size_t>(bytesNeeded)));
54   Обновляет bytesNeeded операцией -= с bytesRead
58 Вызывает underflow()
60 Возвращает size - bytesNeeded
```

<a id="sym-92383"></a>

## terse::CharInputStreamBuf::underflow

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/CharInputStreamBuf.h, строка 63 · function

```
IntType terse::CharInputStreamBuf::underflow()
```

AST · строки 63–87

```
64 Если (gptr() < egptr())
65   Возвращает TraitsType::to_int_type(*gptr())
68 Объявляет — char* base = buffer.data();
69 Объявляет — char* start = base;
74 Если (eback() == base)
75   Вызывает std::memcpy(base, egptr() - 1ul, 1ul)
76   Операция — ++start
80 Объявляет — const std::size_t bytesRead = stream->read(start, buffer.size() - static_cast<std::size_t>(start - base));
81 Если (bytesRead == 0ul)
82   Возвращает TraitsType::eof()
85 Вызывает setg(base, start, start + bytesRead)
86 Возвращает TraitsType::to_int_type(*gptr())
```

<a id="sym-92384"></a>

## terse::CharInputStreamBuf::showmanyc

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/CharInputStreamBuf.h, строка 89 · function

```
std::streamsize terse::CharInputStreamBuf::showmanyc()
```

AST · строки 89–91

```
90 Возвращает static_cast<std::streamsize>(stream->size() - stream->tell())
```

<a id="sym-92385"></a>

## terse::CharOutputStreamBuf::CharOutputStreamBuf

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/CharOutputStreamBuf.h, строка 27 · function

```
terse::CharOutputStreamBuf::CharOutputStreamBuf(TStream * stream_)
```

AST · строки 27–31

```
27 Инициализирует — : stream{stream_}, buffer{}
30 Вызывает setp(buffer.data(), buffer.data() + buffer.size() - 1ul)
```

<a id="sym-92386"></a>

## terse::CharOutputStreamBuf::~CharOutputStreamBuf

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/CharOutputStreamBuf.h, строка 33 · function

```
terse::CharOutputStreamBuf::~CharOutputStreamBuf()
```

Передаёт управление CharOutputStreamBuf::sync без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–35

```
34 Вызывает CharOutputStreamBuf::sync()
```

<a id="sym-92387"></a>

## terse::CharOutputStreamBuf::xsputn

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/CharOutputStreamBuf.h, строка 37 · function

```
std::streamsize terse::CharOutputStreamBuf::xsputn(const CharType * source,std::streamsize size)
```

AST · строки 37–56

```
39 Если (size <= 0)
40   Возвращает 0
44 Объявляет — const std::ptrdiff_t spaceLeft = epptr() - pptr();
45 Если (size < spaceLeft)
46   Вызывает std::memcpy(pptr(), source, static_cast<std::size_t>(size))
47   Вызывает pbump(static_cast<IntType>(size))
48   Возвращает size
52 Если (sync())
53   Возвращает 0
55 Возвращает static_cast<std::streamsize>(stream->write(source, static_cast<std::size_t>(size)))
```

<a id="sym-92388"></a>

## terse::CharOutputStreamBuf::overflow

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/CharOutputStreamBuf.h, строка 58 · function

```
IntType terse::CharOutputStreamBuf::overflow(IntType value)
```

AST · строки 58–68

```
60 Если (value == TraitsType::eof())
61   Возвращает value
64 Объявляет — const CharType data = static_cast<CharType>(value);
65 Записывает в *pptr() значение data
66 Вызывает pbump(1)
67 Возвращает (sync() ? TraitsType::eof() : value)
```

<a id="sym-92389"></a>

## terse::CharOutputStreamBuf::sync

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/CharOutputStreamBuf.h, строка 70 · function

```
IntType terse::CharOutputStreamBuf::sync()
```

AST · строки 70–79

```
71 Объявляет — const std::ptrdiff_t diff = pptr() - pbase();
72 Если (diff > 0)
73   Объявляет — const std::size_t bytesToWrite = static_cast<std::size_t>(diff);
74   Объявляет — const std::size_t bytesWritten = stream->write(buffer.data(), bytesToWrite);
75   Вызывает pbump(static_cast<IntType>(-diff))
76   Возвращает (bytesToWrite == bytesWritten ? 0 : -1)
78 Возвращает 0
```

<a id="sym-92390"></a>

## terse::DynArray::DynArray

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 41 · function

```
terse::DynArray::DynArray(const allocator_type & allocator)
```

AST · строки 41–45

```
41 Инициализирует — : alloc{allocator}, sz{}, ptr{nullptr}
44 Пустое тело функции.
```

<a id="sym-92391"></a>

## terse::DynArray::DynArray

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 47 · function

```
terse::DynArray::DynArray()
```

AST · строки 47–49

```
47 Инициализирует — : DynArray{allocator_type{}}
48 Пустое тело функции.
```

<a id="sym-92392"></a>

## terse::DynArray::DynArray

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 51 · function

```
terse::DynArray::DynArray(std::size_t size,const allocator_type & allocator=allocator_type{})
```

AST · строки 51–55

```
51 Инициализирует — : alloc{allocator}, sz{size}, ptr{create(sz, alloc)}
54 Пустое тело функции.
```

<a id="sym-92393"></a>

## terse::DynArray::DynArray

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 57 · function

```
terse::DynArray::DynArray(std::size_t size,const value_type & value,const allocator_type & allocator=allocator_type{})
```

AST · строки 57–61

```
57 Инициализирует — : DynArray{size, allocator}
60 Вызывает std::fill_n(data(), size, value)
```

<a id="sym-92394"></a>

## terse::DynArray::DynArray

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 63 · function

```
terse::DynArray::DynArray(const value_type * source,std::size_t size,const allocator_type & allocator=allocator_type{})
```

AST · строки 63–69

```
63 Инициализирует — : DynArray{size, allocator}
66 Если ((data() != nullptr) && (source != nullptr))
67   Вызывает std::memcpy(data(), source, size * sizeof(value_type))
```

<a id="sym-92395"></a>

## terse::DynArray::DynArray

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 72 · function

```
terse::DynArray::DynArray(TIterator start,TIterator end,const allocator_type & allocator=allocator_type{})
```

AST · строки 72–86

```
72 Инициализирует — : DynArray{static_cast<std::size_t>(std::distance(start, end)), allocator}
75 Ветка препроцессора — #if defined(_MSC_VER) && !defined(__clang__) && (_MSC_VER < 1938)
76   Если (size() != 0ul)
77     Ветка препроцессора — #if (_MSC_VER >= 1900) && (__cplusplus >= 202002L)
78       Вызывает std::copy(start, end, std::span{data(), size()}.begin())
79       Ветка препроцессора — #else
80         Вызывает std::copy(start, end, stdext::checked_array_iterator<value_type*>(data(), size()))
83   Ветка препроцессора — #else
84     Вызывает std::copy(start, end, data())
```

<a id="sym-92396"></a>

## terse::DynArray::~DynArray

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 88 · prototype

```
terse::DynArray::~DynArray()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-92397"></a>

## terse::DynArray::DynArray

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 90 · function

```
terse::DynArray::DynArray(const DynArray & rhs)
```

AST · строки 90–95

```
90 Инициализирует — : DynArray{rhs.size(), rhs.get_allocator()}
92 Если ((data() != nullptr) && (rhs.data() != nullptr))
93   Вызывает std::memcpy(data(), rhs.data(), rhs.size() * sizeof(value_type))
```

<a id="sym-92398"></a>

## terse::DynArray::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 97 · function

```
DynArray & terse::DynArray::operator =(const DynArray & rhs)
```

Границы Ctags · строки 97–103

```
98 Объявляет — DynArray tmp{rhs};
99 Вызывает std::swap(alloc, tmp.alloc)
100 Вызывает std::swap(ptr, tmp.ptr)
101 Вызывает std::swap(sz, tmp.sz)
102 Возвращает *this
```

<a id="sym-92399"></a>

## terse::DynArray::DynArray

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 105 · function

```
terse::DynArray::DynArray(DynArray && rhs)
```

AST · строки 105–113

```
105 Инициализирует — : alloc{}, sz{}, ptr{}
110 Вызывает std::swap(alloc, rhs.alloc)
111 Вызывает std::swap(ptr, rhs.ptr)
112 Вызывает std::swap(sz, rhs.sz)
```

<a id="sym-92400"></a>

## terse::DynArray::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 115 · function

```
DynArray & terse::DynArray::operator =(DynArray && rhs)
```

Границы Ctags · строки 115–120

```
116 Вызывает std::swap(alloc, rhs.alloc)
117 Вызывает std::swap(ptr, rhs.ptr)
118 Вызывает std::swap(sz, rhs.sz)
119 Возвращает *this
```

<a id="sym-92401"></a>

## terse::DynArray::get_allocator

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 122 · function

```
allocator_type terse::DynArray::get_allocator() const
```

AST · строки 122–124

```
123 Возвращает alloc
```

<a id="sym-92402"></a>

## terse::DynArray::clear

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 126 · function

```
void terse::DynArray::clear()
```

AST · строки 126–129

```
127 Вызывает ptr.reset()
128 Записывает в sz значение 0ul
```

<a id="sym-92403"></a>

## terse::DynArray::data

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 131 · function

```
value_type * terse::DynArray::data()
```

Возвращает результат ptr.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–133

```
132 Возвращает ptr.get()
```

<a id="sym-92404"></a>

## terse::DynArray::data

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 135 · function

```
const value_type * terse::DynArray::data() const
```

Возвращает результат ptr.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–137

```
136 Возвращает ptr.get()
```

<a id="sym-92405"></a>

## terse::DynArray::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 139 · function

```
std::size_t terse::DynArray::size() const
```

AST · строки 139–141

```
140 Возвращает sz
```

<a id="sym-92406"></a>

## terse::DynArray::empty

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 143 · function

```
bool terse::DynArray::empty() const
```

AST · строки 143–145

```
144 Возвращает (sz == 0ul)
```

<a id="sym-92407"></a>

## terse::DynArray::operator []

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 147 · function

```
value_type & terse::DynArray::operator [](std::size_t index)
```

Границы Ctags · строки 147–150

```
148 Вызывает assert(index < size())
149 Возвращает data()[index]
```

<a id="sym-92408"></a>

## terse::DynArray::operator []

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 152 · function

```
const value_type & terse::DynArray::operator [](std::size_t index) const
```

Границы Ctags · строки 152–155

```
153 Вызывает assert(index < size())
154 Возвращает data()[index]
```

<a id="sym-92409"></a>

## terse::DynArray::begin

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 157 · function

```
value_type * terse::DynArray::begin()
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–159

```
158 Возвращает data()
```

<a id="sym-92410"></a>

## terse::DynArray::end

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 161 · function

```
value_type * terse::DynArray::end()
```

AST · строки 161–163

```
162 Возвращает data() + sz
```

<a id="sym-92411"></a>

## terse::DynArray::cbegin

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 165 · function

```
const value_type * terse::DynArray::cbegin() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–167

```
166 Возвращает data()
```

<a id="sym-92412"></a>

## terse::DynArray::cend

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 169 · function

```
const value_type * terse::DynArray::cend() const
```

AST · строки 169–171

```
170 Возвращает data() + sz
```

<a id="sym-92413"></a>

## terse::DynArray::begin

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 173 · function

```
const value_type * terse::DynArray::begin() const
```

Возвращает результат cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–175

```
174 Возвращает cbegin()
```

<a id="sym-92414"></a>

## terse::DynArray::end

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 177 · function

```
const value_type * terse::DynArray::end() const
```

Возвращает результат cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–179

```
178 Возвращает cend()
```

<a id="sym-92415"></a>

## terse::DynArray::resize

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 181 · function

```
void terse::DynArray::resize(std::size_t size,const value_type & value)
```

AST · строки 181–192

```
182 Если (size > sz)
183   Объявляет — pointer_type old{ptr.release(), [this](value_type* p) { alloc.deallocate(p, sz); }};
184   Записывает в ptr значение create(size, alloc)
185   Вызывает assert(ptr != nullptr)
186   Если (old != nullptr)
187     Вызывает std::memcpy(ptr.get(), old.get(), sz * sizeof(value_type))
189   Вызывает std::fill_n(begin() + sz, size - sz, value)
191 Записывает в sz значение size
```

<a id="sym-92416"></a>

## terse::DynArray::resize::__anon9a2eb3be0102

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 183 · function

```
terse::DynArray::resize::__anon9a2eb3be0102()
```

Лямбда AST · строки 183–183

```
183 Захват лямбды — [this]
183 Вызывает alloc.deallocate(p, sz)
```

<a id="sym-92417"></a>

## terse::DynArray::resize

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 194 · function

```
void terse::DynArray::resize(std::size_t size)
```

Передаёт управление resize с аргументами size, value_type{}. Сам вызов записан как отдельная инструкция.

AST · строки 194–196

```
195 Вызывает resize(size, value_type{})
```

<a id="sym-92418"></a>

## terse::DynArray::resize_uninitialized

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 198 · function

```
void terse::DynArray::resize_uninitialized(std::size_t size)
```

AST · строки 198–208

```
199 Если (size > sz)
200   Объявляет — pointer_type old{ptr.release(), [this](value_type* p) { alloc.deallocate(p, sz); }};
201   Записывает в ptr значение create(size, alloc)
202   Вызывает assert(ptr != nullptr)
203   Если (old != nullptr)
204     Вызывает std::memcpy(ptr.get(), old.get(), sz * sizeof(value_type))
207 Записывает в sz значение size
```

<a id="sym-92419"></a>

## terse::DynArray::resize_uninitialized::__anon9a2eb3be0202

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 200 · function

```
terse::DynArray::resize_uninitialized::__anon9a2eb3be0202()
```

Лямбда AST · строки 200–200

```
200 Захват лямбды — [this]
200 Вызывает alloc.deallocate(p, sz)
```

<a id="sym-92420"></a>

## terse::DynArray::assign

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 211 · function

```
void terse::DynArray::assign(TIterator start,TIterator end)
```

AST · строки 211–224

```
212 Вызывает resize_uninitialized(static_cast<std::size_t>(std::distance(start, end)))
213 Ветка препроцессора — #if defined(_MSC_VER) && !defined(__clang__) && (_MSC_VER < 1938)
214   Если (size() != 0ul)
215     Ветка препроцессора — #if (_MSC_VER >= 1900) && (__cplusplus >= 202002L)
216       Вызывает std::copy(start, end, std::span{data(), size()}.begin())
217       Ветка препроцессора — #else
218         Вызывает std::copy(start, end, stdext::checked_array_iterator<value_type*>(data(), size()))
221   Ветка препроцессора — #else
222     Вызывает std::copy(start, end, data())
```

<a id="sym-92421"></a>

## terse::DynArray::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 227 · function

```
pointer_type terse::DynArray::create(std::size_t size,allocator_type alloc)
```

AST · строки 227–229

```
228 Возвращает pointer_type{alloc.allocate(size), [alloc, size](value_type* p) mutable { alloc.deallocate(p, size); }}
```

<a id="sym-92422"></a>

## terse::DynArray::create::__anon9a2eb3be0302

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/DynArray.h, строка 228 · function

```
terse::DynArray::create::__anon9a2eb3be0302()
```

Лямбда AST · строки 228–228

```
228 Захват лямбды — [alloc, size]
228 Вызывает alloc.deallocate(p, size)
```

<a id="sym-92423"></a>

## terse::transparent

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/Transparent.h, строка 20 · function

```
Transparent<T> terse::transparent(T & data)
```

AST · строки 20–22

```
21 Возвращает Transparent<T>{data}
```

<a id="sym-92424"></a>

## terse::Version::value

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/Versioned.h, строка 16 · function

```
std::uint64_t terse::Version::value()
```

AST · строки 16–18

```
17 Возвращает V
```

<a id="sym-92425"></a>

## terse::versioned

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/types/Versioned.h, строка 32 · function

```
Versioned<T,V> terse::versioned(T & dest,V)
```

AST · строки 32–34

```
33 Возвращает Versioned<T, V>{dest}
```

<a id="sym-92426"></a>

## terse::base64encode

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Base64.h, строка 19 · function

```
std::size_t terse::base64encode(std::size_t size)
```

AST · строки 19–21

```
20 Возвращает ((4ul * size / 3ul) + 3ul) & ~3ul
```

<a id="sym-92427"></a>

## terse::base64encode

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Base64.h, строка 24 · function

```
std::size_t terse::base64encode(char * destination,const char * source,std::size_t size)
```

AST · строки 24–50

```
25 Объявляет — char* out = destination;
27 Объявляет — int val = 0;
28 Объявляет — int valb = -6;
30 Цикл — for (std::size_t pos = {}; pos < size; ++pos)
31   Объявляет — const auto c = static_cast<unsigned char>(source[pos]);
32   Записывает в val значение (val << 8) + c
33   Обновляет valb операцией += с 8
34   Цикл с условием — while (valb >= 0)
35     Записывает в *out++ значение (alphabet[(val >> valb) & 0x3F])
36     Обновляет valb операцией -= с 6
40 Если (valb > -6)
41   Записывает в *out++ значение alphabet[((val << 8) >> (valb + 8)) & 0x3F]
44 Цикл с условием — while (static_cast<std::size_t>(out - destination) % 4)
45   Записывает в *out++ значение '='
49 Возвращает static_cast<std::size_t>(out - destination)
```

<a id="sym-92428"></a>

## terse::base64decode

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Base64.h, строка 52 · function

```
std::size_t terse::base64decode(std::size_t size)
```

AST · строки 52–54

```
53 Возвращает (size * 3ul) / 4ul
```

<a id="sym-92429"></a>

## terse::base64decode

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Base64.h, строка 57 · function

```
std::size_t terse::base64decode(char * destination,const char * source,std::size_t size)
```

AST · строки 57–84

```
58 Объявляет — char* out = destination;
60 Объявляет — int buffer[256];
61 Вызывает std::fill_n(buffer, 256, -1)
62 Цикл — for (int i = 0; i < 64; i++)
63   Записывает в buffer[static_cast<std::size_t>(alphabet[i])] значение i
66 Объявляет — int val = 0;
67 Объявляет — int valb = -8;
69 Цикл — for (std::size_t pos = {}; pos < size; ++pos)
70   Объявляет — const auto c = static_cast<unsigned char>(source[pos]);
71   Если (buffer[c] == -1)
72     Выходит из ближайшего цикла или switch — break;
74   Записывает в val значение (val << 6) + buffer[c]
75   Обновляет valb операцией += с 6
76   Если (valb >= 0)
77     Записывает в *out++ значение static_cast<char>((val >> valb) & 0xFF)
78     Обновляет valb операцией -= с 8
83 Возвращает static_cast<std::size_t>(out - destination)
```

<a id="sym-92430"></a>

## terse::impl::block128::alignment

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/ByteSwap.h, строка 43 · function

```
std::size_t terse::impl::block128::alignment()
```

AST · строки 43–49

```
44 Ветка препроцессора — #if defined(__arm__) || defined(__aarch64__) || defined(_M_ARM) || defined(_M_ARM64)
45   Возвращает std::alignment_of<std::max_align_t>::value
46   Ветка препроцессора — #else
47     Возвращает 16ul
```

<a id="sym-92431"></a>

## terse::ByteSwapper::swap

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/ByteSwap.h, строка 67 · function

```
void terse::ByteSwapper::swap(T & value)
```

AST · строки 67–81

```
68 Ветка препроцессора — #ifdef TARGET_LITTLE_ENDIAN
69   Вызывает static_cast<void>(value)
70   Ветка препроцессора — #else
71     Операция — using UIntType = typename traits::uint_of_size<sizeof(T)>::type;
72     Операция — static_assert(sizeof(T) == sizeof(UIntType), "No matching unsigned integral type found for the given type.");
76     Объявляет — UIntType swapped;
77     Вызывает std::memcpy(&swapped, &value, sizeof(T))
78     Записывает в swapped значение bswap(swapped)
79     Вызывает std::memcpy(&value, &swapped, sizeof(T))
```

<a id="sym-92432"></a>

## terse::ByteSwapper::swap

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/ByteSwap.h, строка 84 · function

```
void terse::ByteSwapper::swap(T * values)
```

AST · строки 84–98

```
85 Ветка препроцессора — #ifdef TARGET_LITTLE_ENDIAN
86   Вызывает static_cast<void>(values)
87   Ветка препроцессора — #else
88     Операция — using UIntType = typename traits::uint_of_size<sizeof(T)>::type;
89     Операция — static_assert(sizeof(T) == sizeof(UIntType), "No matching unsigned integral type found for the given type.");
93     Объявляет — alignas(impl::block128::alignment()) UIntType swapped[16ul / sizeof(T)];
94     Вызывает std::memcpy(static_cast<UIntType*>(swapped), values, 16ul)
95     Вызывает bswap(static_cast<UIntType*>(swapped))
96     Вызывает std::memcpy(values, static_cast<UIntType*>(swapped), 16ul)
```

<a id="sym-92433"></a>

## terse::ByteSwapper::swap

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/ByteSwap.h, строка 105 · function

```
void terse::ByteSwapper::swap(T & value)
```

AST · строки 105–119

```
106 Ветка препроцессора — #ifdef TARGET_LITTLE_ENDIAN
107   Операция — using UIntType = typename traits::uint_of_size<sizeof(T)>::type;
108   Операция — static_assert(sizeof(T) == sizeof(UIntType), "No matching unsigned integral type found for the given type.");
112   Объявляет — UIntType swapped;
113   Вызывает std::memcpy(&swapped, &value, sizeof(T))
114   Записывает в swapped значение bswap(swapped)
115   Вызывает std::memcpy(&value, &swapped, sizeof(T))
116   Ветка препроцессора — #else
117     Вызывает static_cast<void>(value)
```

<a id="sym-92434"></a>

## terse::ByteSwapper::swap

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/ByteSwap.h, строка 122 · function

```
void terse::ByteSwapper::swap(T * values)
```

AST · строки 122–136

```
123 Ветка препроцессора — #ifdef TARGET_LITTLE_ENDIAN
124   Операция — using UIntType = typename traits::uint_of_size<sizeof(T)>::type;
125   Операция — static_assert(sizeof(T) == sizeof(UIntType), "No matching unsigned integral type found for the given type.");
129   Объявляет — alignas(impl::block128::alignment()) UIntType swapped[16ul / sizeof(T)];
130   Вызывает std::memcpy(static_cast<UIntType*>(swapped), values, 16ul)
131   Вызывает bswap(static_cast<UIntType*>(swapped))
132   Вызывает std::memcpy(values, static_cast<UIntType*>(swapped), 16ul)
133   Ветка препроцессора — #else
134     Вызывает static_cast<void>(values)
```

<a id="sym-92435"></a>

## terse::networkToHost

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/ByteSwap.h, строка 146 · function

```
void terse::networkToHost(T & value)
```

AST · строки 146–148

```
147 Вызывает SwapFrom<Endianness::Network>::swap(value)
```

<a id="sym-92436"></a>

## terse::networkToHost128

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/ByteSwap.h, строка 151 · function

```
void terse::networkToHost128(T * values)
```

AST · строки 151–153

```
152 Вызывает SwapFrom<Endianness::Network>::swap(values)
```

<a id="sym-92437"></a>

## terse::hostToNetwork

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/ByteSwap.h, строка 156 · function

```
void terse::hostToNetwork(T & value)
```

AST · строки 156–158

```
157 Вызывает SwapTo<Endianness::Network>::swap(value)
```

<a id="sym-92438"></a>

## terse::hostToNetwork128

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/ByteSwap.h, строка 161 · function

```
void terse::hostToNetwork128(T * values)
```

AST · строки 161–163

```
162 Вызывает SwapTo<Endianness::Network>::swap(values)
```

<a id="sym-92439"></a>

## bswap16

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 102 · function

```
std::uint16_t bswap16(std::uint16_t x)
```

AST · строки 102–104

```
103 Возвращает (((x & std::uint16_t{0x00FF}) << 8) | ((x & std::uint16_t{0xFF00}) >> 8))
```

<a id="sym-92440"></a>

## bswap32

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 106 · function

```
std::uint32_t bswap32(std::uint32_t x)
```

AST · строки 106–109

```
107 Возвращает (((x & std::uint32_t{0x000000FF}) << 24) | ((x & std::uint32_t{0x0000FF00}) << 8) | ((x & std::uint32_t{0x00FF0000}) >> 8) | ((x & std::uint32_t{0xFF000000}) >> 24))
```

<a id="sym-92441"></a>

## bswap64

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 111 · function

```
std::uint64_t bswap64(std::uint64_t x)
```

AST · строки 111–116

```
112 Возвращает (((x & std::uint64_t{0x00000000000000FF}) << 56) | ((x & std::uint64_t{0x000000000000FF00}) << 40) | ((x & std::uint64_t{0x0000000000FF0000}) << 24) | ((x & std::uint64_t{0x00000000FF000000}) << 8) | ((x & std::uint64_t{0x000000FF00000000}) >> 8) | ((x & std::uint64_t{0x0000FF0000000000}) >> 24) | ((x & std::uint64_t{0x00FF000000000000}) >> 40) | ((x & std::uint64_t{0xFF00000000000000}) >> 56))
```

<a id="sym-92442"></a>

## bswap16x8

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 122 · function

```
void bswap16x8(std::uint16_t * source)
```

AST · строки 122–126

```
123 Объявляет — const __m128i v = _mm_load_si128(reinterpret_cast<__m128i*>(source));
124 Объявляет — const __m128i swapped = _mm_or_si128(_mm_slli_epi16(v, 8), _mm_srli_epi16(v, 8));
125 Вызывает _mm_store_si128(reinterpret_cast<__m128i*>(source), swapped)
```

<a id="sym-92443"></a>

## bswap32x4

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 128 · function

```
void bswap32x4(std::uint32_t * source)
```

AST · строки 128–132

```
129 Объявляет — const __m128i v = _mm_load_si128(reinterpret_cast<__m128i*>(source));
130 Объявляет — const __m128i swapped = _mm_shuffle_epi8(v, _mm_set_epi8(12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3));
131 Вызывает _mm_store_si128(reinterpret_cast<__m128i*>(source), swapped)
```

<a id="sym-92444"></a>

## bswap64x2

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 134 · function

```
void bswap64x2(std::uint64_t * source)
```

AST · строки 134–138

```
135 Объявляет — const __m128i v = _mm_load_si128(reinterpret_cast<__m128i*>(source));
136 Объявляет — const __m128i swapped = _mm_shuffle_epi8(v, _mm_set_epi8(8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7));
137 Вызывает _mm_store_si128(reinterpret_cast<__m128i*>(source), swapped)
```

<a id="sym-92445"></a>

## bswap16x8

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 142 · function

```
void bswap16x8(std::uint16_t * source)
```

AST · строки 142–151

```
143 Записывает в source[0] значение bswap16(source[0])
144 Записывает в source[1] значение bswap16(source[1])
145 Записывает в source[2] значение bswap16(source[2])
146 Записывает в source[3] значение bswap16(source[3])
147 Записывает в source[4] значение bswap16(source[4])
148 Записывает в source[5] значение bswap16(source[5])
149 Записывает в source[6] значение bswap16(source[6])
150 Записывает в source[7] значение bswap16(source[7])
```

<a id="sym-92446"></a>

## bswap32x4

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 153 · function

```
void bswap32x4(std::uint32_t * source)
```

AST · строки 153–158

```
154 Записывает в source[0] значение bswap32(source[0])
155 Записывает в source[1] значение bswap32(source[1])
156 Записывает в source[2] значение bswap32(source[2])
157 Записывает в source[3] значение bswap32(source[3])
```

<a id="sym-92447"></a>

## bswap64x2

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 160 · function

```
void bswap64x2(std::uint64_t * source)
```

AST · строки 160–163

```
161 Записывает в source[0] значение bswap64(source[0])
162 Записывает в source[1] значение bswap64(source[1])
```

<a id="sym-92448"></a>

## ntoh

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 216 · function

```
std::uint8_t ntoh(std::uint8_t x)
```

Возвращает результат ntoh8 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–218

```
217 Возвращает ntoh8(x)
```

<a id="sym-92449"></a>

## ntoh

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 220 · function

```
std::uint16_t ntoh(std::uint16_t x)
```

Возвращает результат ntoh16 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–222

```
221 Возвращает ntoh16(x)
```

<a id="sym-92450"></a>

## ntoh

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 224 · function

```
std::uint32_t ntoh(std::uint32_t x)
```

Возвращает результат ntoh32 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–226

```
225 Возвращает ntoh32(x)
```

<a id="sym-92451"></a>

## ntoh

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 228 · function

```
std::uint64_t ntoh(std::uint64_t x)
```

Возвращает результат ntoh64 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–230

```
229 Возвращает ntoh64(x)
```

<a id="sym-92452"></a>

## hton

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 232 · function

```
std::uint8_t hton(std::uint8_t x)
```

Возвращает результат hton8 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–234

```
233 Возвращает hton8(x)
```

<a id="sym-92453"></a>

## hton

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 236 · function

```
std::uint16_t hton(std::uint16_t x)
```

Возвращает результат hton16 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–238

```
237 Возвращает hton16(x)
```

<a id="sym-92454"></a>

## hton

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 240 · function

```
std::uint32_t hton(std::uint32_t x)
```

Возвращает результат hton32 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–242

```
241 Возвращает hton32(x)
```

<a id="sym-92455"></a>

## hton

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 244 · function

```
std::uint64_t hton(std::uint64_t x)
```

Возвращает результат hton64 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–246

```
245 Возвращает hton64(x)
```

<a id="sym-92456"></a>

## ntoh

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 250 · function

```
void ntoh(std::uint8_t * x)
```

Передаёт управление ntoh8x16 с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 250–252

```
251 Вызывает ntoh8x16(x)
```

<a id="sym-92457"></a>

## ntoh

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 254 · function

```
void ntoh(std::uint16_t * x)
```

Передаёт управление ntoh16x8 с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 254–256

```
255 Вызывает ntoh16x8(x)
```

<a id="sym-92458"></a>

## ntoh

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 258 · function

```
void ntoh(std::uint32_t * x)
```

Передаёт управление ntoh32x4 с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 258–260

```
259 Вызывает ntoh32x4(x)
```

<a id="sym-92459"></a>

## ntoh

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 262 · function

```
void ntoh(std::uint64_t * x)
```

Передаёт управление ntoh64x2 с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 262–264

```
263 Вызывает ntoh64x2(x)
```

<a id="sym-92460"></a>

## hton

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 266 · function

```
void hton(std::uint8_t * x)
```

Передаёт управление hton8x16 с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 266–268

```
267 Вызывает hton8x16(x)
```

<a id="sym-92461"></a>

## hton

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 270 · function

```
void hton(std::uint16_t * x)
```

Передаёт управление hton16x8 с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 270–272

```
271 Вызывает hton16x8(x)
```

<a id="sym-92462"></a>

## hton

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 274 · function

```
void hton(std::uint32_t * x)
```

Передаёт управление hton32x4 с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 274–276

```
275 Вызывает hton32x4(x)
```

<a id="sym-92463"></a>

## hton

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 278 · function

```
void hton(std::uint64_t * x)
```

Передаёт управление hton64x2 с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 278–280

```
279 Вызывает hton64x2(x)
```

<a id="sym-92464"></a>

## bswap

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 284 · function

```
std::uint8_t bswap(std::uint8_t x)
```

AST · строки 284–287

```
286 Возвращает x
```

<a id="sym-92465"></a>

## bswap

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 289 · function

```
std::uint16_t bswap(std::uint16_t x)
```

Возвращает результат bswap16 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–291

```
290 Возвращает bswap16(x)
```

<a id="sym-92466"></a>

## bswap

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 293 · function

```
std::uint32_t bswap(std::uint32_t x)
```

Возвращает результат bswap32 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–295

```
294 Возвращает bswap32(x)
```

<a id="sym-92467"></a>

## bswap

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 297 · function

```
std::uint64_t bswap(std::uint64_t x)
```

Возвращает результат bswap64 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–299

```
298 Возвращает bswap64(x)
```

<a id="sym-92468"></a>

## bswap

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 301 · function

```
void bswap(std::uint8_t * x)
```

AST · строки 301–304

```
303 Вызывает static_cast<void>(x)
```

<a id="sym-92469"></a>

## bswap

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 306 · function

```
void bswap(std::uint16_t * x)
```

Передаёт управление bswap16x8 с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 306–308

```
307 Вызывает bswap16x8(x)
```

<a id="sym-92470"></a>

## bswap

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 310 · function

```
void bswap(std::uint32_t * x)
```

Передаёт управление bswap32x4 с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 310–312

```
311 Вызывает bswap32x4(x)
```

<a id="sym-92471"></a>

## bswap

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/Endianness.h, строка 314 · function

```
void bswap(std::uint64_t * x)
```

Передаёт управление bswap64x2 с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 314–316

```
315 Вызывает bswap64x2(x)
```

<a id="sym-92472"></a>

## terse::VirtualSerializerProxy::VirtualSerializerProxy

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/VirtualSerializerProxy.h, строка 10 · function

```
terse::VirtualSerializerProxy::VirtualSerializerProxy(Serializable * instance_)
```

AST · строки 10–12

```
10 Инициализирует — : instance{instance_}
11 Пустое тело функции.
```

<a id="sym-92473"></a>

## terse::VirtualSerializerProxy::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/VirtualSerializerProxy.h, строка 15 · function

```
void terse::VirtualSerializerProxy::load(TArchive & archive)
```

Передаёт управление instance->load с аргументами archive. Сам вызов записан как отдельная инструкция.

AST · строки 15–17

```
16 Вызывает instance->load(archive)
```

<a id="sym-92474"></a>

## terse::VirtualSerializerProxy::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/terse/utils/VirtualSerializerProxy.h, строка 20 · function

```
void terse::VirtualSerializerProxy::save(TArchive & archive)
```

Передаёт управление instance->save с аргументами archive. Сам вызов записан как отдельная инструкция.

AST · строки 20–22

```
21 Вызывает instance->save(archive)
```

<a id="sym-92475"></a>

## trimd::avx::F256::F256

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 19 · function

```
trimd::avx::F256::F256()
```

AST · строки 19–21

```
19 Инициализирует — : data{_mm256_setzero_ps()}
20 Пустое тело функции.
```

<a id="sym-92476"></a>

## trimd::avx::F256::F256

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 23 · function

```
trimd::avx::F256::F256(__m256 value)
```

AST · строки 23–25

```
23 Инициализирует — : data{value}
24 Пустое тело функции.
```

<a id="sym-92477"></a>

## trimd::avx::F256::F256

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 27 · function

```
trimd::avx::F256::F256(float value)
```

AST · строки 27–29

```
27 Инициализирует — : F256{_mm256_set1_ps(value)}
28 Пустое тело функции.
```

<a id="sym-92478"></a>

## trimd::avx::F256::F256

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 31 · function

```
trimd::avx::F256::F256(float v1,float v2,float v3,float v4,float v5,float v6,float v7,float v8)
```

AST · строки 31–33

```
31 Инициализирует — : data{_mm256_set_ps(v8, v7, v6, v5, v4, v3, v2, v1)}
32 Пустое тело функции.
```

<a id="sym-92479"></a>

## trimd::avx::F256::fromAlignedSource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 35 · function

```
F256 trimd::avx::F256::fromAlignedSource(const float * source)
```

AST · строки 35–37

```
36 Возвращает F256{_mm256_load_ps(source)}
```

<a id="sym-92480"></a>

## trimd::avx::F256::fromUnalignedSource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 39 · function

```
F256 trimd::avx::F256::fromUnalignedSource(const float * source)
```

AST · строки 39–41

```
40 Возвращает F256{_mm256_loadu_ps(source)}
```

<a id="sym-92481"></a>

## trimd::avx::F256::loadSingleValue

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 43 · function

```
F256 trimd::avx::F256::loadSingleValue(const float * source)
```

AST · строки 43–46

```
44 Объявляет — const __m256i mask = _mm256_set_epi32(0, 0, 0, 0, 0, 0, 0, -1);
45 Возвращает F256{_mm256_maskload_ps(source, mask)}
```

<a id="sym-92482"></a>

## trimd::avx::F256::fromAlignedSource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 49 · prototype

```
F256 trimd::avx::F256::fromAlignedSource(const std::uint16_t * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-92483"></a>

## trimd::avx::F256::fromUnalignedSource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 50 · prototype

```
F256 trimd::avx::F256::fromUnalignedSource(const std::uint16_t * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-92484"></a>

## trimd::avx::F256::loadSingleValue

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 51 · prototype

```
F256 trimd::avx::F256::loadSingleValue(const std::uint16_t * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-92485"></a>

## trimd::avx::F256::prefetchT0

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 55 · function

```
void trimd::avx::F256::prefetchT0(const T * source)
```

AST · строки 55–64

```
56 Ветка препроцессора — #if defined(__clang__) || defined(__GNUC__)
57   Операция — #pragma GCC diagnostic push
58   Операция — #pragma GCC diagnostic ignored "-Wold-style-cast"
60 Вызывает _mm_prefetch(reinterpret_cast<const char*>(source), _MM_HINT_T0)
61 Ветка препроцессора — #if defined(__clang__) || defined(__GNUC__)
62   Операция — #pragma GCC diagnostic pop
```

<a id="sym-92486"></a>

## trimd::avx::F256::prefetchT1

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 67 · function

```
void trimd::avx::F256::prefetchT1(const T * source)
```

AST · строки 67–76

```
68 Ветка препроцессора — #if defined(__clang__) || defined(__GNUC__)
69   Операция — #pragma GCC diagnostic push
70   Операция — #pragma GCC diagnostic ignored "-Wold-style-cast"
72 Вызывает _mm_prefetch(reinterpret_cast<const char*>(source), _MM_HINT_T1)
73 Ветка препроцессора — #if defined(__clang__) || defined(__GNUC__)
74   Операция — #pragma GCC diagnostic pop
```

<a id="sym-92487"></a>

## trimd::avx::F256::prefetchT2

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 79 · function

```
void trimd::avx::F256::prefetchT2(const T * source)
```

AST · строки 79–88

```
80 Ветка препроцессора — #if defined(__clang__) || defined(__GNUC__)
81   Операция — #pragma GCC diagnostic push
82   Операция — #pragma GCC diagnostic ignored "-Wold-style-cast"
84 Вызывает _mm_prefetch(reinterpret_cast<const char*>(source), _MM_HINT_T2)
85 Ветка препроцессора — #if defined(__clang__) || defined(__GNUC__)
86   Операция — #pragma GCC diagnostic pop
```

<a id="sym-92488"></a>

## trimd::avx::F256::prefetchNTA

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 91 · function

```
void trimd::avx::F256::prefetchNTA(const T * source)
```

AST · строки 91–100

```
92 Ветка препроцессора — #if defined(__clang__) || defined(__GNUC__)
93   Операция — #pragma GCC diagnostic push
94   Операция — #pragma GCC diagnostic ignored "-Wold-style-cast"
96 Вызывает _mm_prefetch(reinterpret_cast<const char*>(source), _MM_HINT_NTA)
97 Ветка препроцессора — #if defined(__clang__) || defined(__GNUC__)
98   Операция — #pragma GCC diagnostic pop
```

<a id="sym-92489"></a>

## trimd::avx::F256::alignedLoad

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 102 · function

```
void trimd::avx::F256::alignedLoad(const float * source)
```

AST · строки 102–104

```
103 Записывает в data значение _mm256_load_ps(source)
```

<a id="sym-92490"></a>

## trimd::avx::F256::unalignedLoad

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 106 · function

```
void trimd::avx::F256::unalignedLoad(const float * source)
```

AST · строки 106–108

```
107 Записывает в data значение _mm256_loadu_ps(source)
```

<a id="sym-92491"></a>

## trimd::avx::F256::alignedStore

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 110 · function

```
void trimd::avx::F256::alignedStore(float * dest) const
```

Передаёт управление _mm256_store_ps с аргументами dest, data. Сам вызов записан как отдельная инструкция.

AST · строки 110–112

```
111 Вызывает _mm256_store_ps(dest, data)
```

<a id="sym-92492"></a>

## trimd::avx::F256::unalignedStore

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 114 · function

```
void trimd::avx::F256::unalignedStore(float * dest) const
```

Передаёт управление _mm256_storeu_ps с аргументами dest, data. Сам вызов записан как отдельная инструкция.

AST · строки 114–116

```
115 Вызывает _mm256_storeu_ps(dest, data)
```

<a id="sym-92493"></a>

## trimd::avx::F256::alignedLoad

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 119 · prototype

```
void trimd::avx::F256::alignedLoad(const std::uint16_t * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-92494"></a>

## trimd::avx::F256::unalignedLoad

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 120 · prototype

```
void trimd::avx::F256::unalignedLoad(const std::uint16_t * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-92495"></a>

## trimd::avx::F256::alignedStore

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 121 · prototype

```
void trimd::avx::F256::alignedStore(std::uint16_t * dest) const
```

Реализация для этой записи пока не установлена.

<a id="sym-92496"></a>

## trimd::avx::F256::unalignedStore

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 122 · prototype

```
void trimd::avx::F256::unalignedStore(std::uint16_t * dest) const
```

Реализация для этой записи пока не установлена.

<a id="sym-92497"></a>

## trimd::avx::F256::sum

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 125 · function

```
float trimd::avx::F256::sum() const
```

AST · строки 125–133

```
127 Объявляет — const __m128 x128 = _mm_add_ps(_mm256_extractf128_ps(data, 1), _mm256_castps256_ps128(data));
129 Объявляет — const __m128 x64 = _mm_add_ps(x128, _mm_movehl_ps(x128, x128));
131 Объявляет — const __m128 x32 = _mm_add_ss(x64, _mm_shuffle_ps(x64, x64, 0x55));
132 Возвращает _mm_cvtss_f32(x32)
```

<a id="sym-92498"></a>

## trimd::avx::F256::operator +=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 135 · function

```
F256 & trimd::avx::F256::operator +=(const F256 & rhs)
```

Границы Ctags · строки 135–138

```
136 Записывает в data значение _mm256_add_ps(data, rhs.data)
137 Возвращает *this
```

<a id="sym-92499"></a>

## trimd::avx::F256::operator -=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 140 · function

```
F256 & trimd::avx::F256::operator -=(const F256 & rhs)
```

Границы Ctags · строки 140–143

```
141 Записывает в data значение _mm256_sub_ps(data, rhs.data)
142 Возвращает *this
```

<a id="sym-92500"></a>

## trimd::avx::F256::operator *=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 145 · function

```
F256 & trimd::avx::F256::operator *=(const F256 & rhs)
```

Границы Ctags · строки 145–148

```
146 Записывает в data значение _mm256_mul_ps(data, rhs.data)
147 Возвращает *this
```

<a id="sym-92501"></a>

## trimd::avx::F256::operator /=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 150 · function

```
F256 & trimd::avx::F256::operator /=(const F256 & rhs)
```

Границы Ctags · строки 150–153

```
151 Записывает в data значение _mm256_div_ps(data, rhs.data)
152 Возвращает *this
```

<a id="sym-92502"></a>

## trimd::avx::F256::operator &=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 155 · function

```
F256 & trimd::avx::F256::operator &=(const F256 & rhs)
```

Границы Ctags · строки 155–158

```
156 Записывает в data значение _mm256_and_ps(data, rhs.data)
157 Возвращает *this
```

<a id="sym-92503"></a>

## trimd::avx::F256::operator |=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 160 · function

```
F256 & trimd::avx::F256::operator |=(const F256 & rhs)
```

Границы Ctags · строки 160–163

```
161 Записывает в data значение _mm256_or_ps(data, rhs.data)
162 Возвращает *this
```

<a id="sym-92504"></a>

## trimd::avx::F256::operator ^=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 165 · function

```
F256 & trimd::avx::F256::operator ^=(const F256 & rhs)
```

Границы Ctags · строки 165–168

```
166 Записывает в data значение _mm256_xor_ps(data, rhs.data)
167 Возвращает *this
```

<a id="sym-92505"></a>

## trimd::avx::F256::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 170 · function

```
std::size_t trimd::avx::F256::size()
```

AST · строки 170–172

```
171 Возвращает sizeof(decltype(data)) / sizeof(float)
```

<a id="sym-92506"></a>

## trimd::avx::F256::alignment

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 174 · function

```
std::size_t trimd::avx::F256::alignment()
```

AST · строки 174–176

```
175 Возвращает alignof(decltype(data))
```

<a id="sym-92507"></a>

## trimd::avx::F256::fromAlignedSource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 181 · function

```
TRIMD_TARGET_F16C F256 trimd::avx::F256::fromAlignedSource(const std::uint16_t * source)
```

AST · строки 181–183

```
182 Возвращает F256{_mm256_cvtph_ps(_mm_load_si128(reinterpret_cast<const __m128i*>(source)))}
```

<a id="sym-92508"></a>

## trimd::avx::F256::fromUnalignedSource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 185 · function

```
TRIMD_TARGET_F16C F256 trimd::avx::F256::fromUnalignedSource(const std::uint16_t * source)
```

AST · строки 185–187

```
186 Возвращает F256{_mm256_cvtph_ps(_mm_loadu_si128(reinterpret_cast<const __m128i*>(source)))}
```

<a id="sym-92509"></a>

## trimd::avx::F256::loadSingleValue

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 189 · function

```
TRIMD_TARGET_F16C F256 trimd::avx::F256::loadSingleValue(const std::uint16_t * source)
```

AST · строки 189–191

```
190 Возвращает F256{_mm256_cvtph_ps(_mm_loadu_si16(source))}
```

<a id="sym-92510"></a>

## trimd::avx::F256::alignedLoad

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 193 · function

```
TRIMD_TARGET_F16C void trimd::avx::F256::alignedLoad(const std::uint16_t * source)
```

AST · строки 193–195

```
194 Записывает в data значение _mm256_cvtph_ps(_mm_load_si128(reinterpret_cast<const __m128i*>(source)))
```

<a id="sym-92511"></a>

## trimd::avx::F256::unalignedLoad

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 197 · function

```
TRIMD_TARGET_F16C void trimd::avx::F256::unalignedLoad(const std::uint16_t * source)
```

AST · строки 197–199

```
198 Записывает в data значение _mm256_cvtph_ps(_mm_loadu_si128(reinterpret_cast<const __m128i*>(source)))
```

<a id="sym-92512"></a>

## trimd::avx::F256::alignedStore

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 201 · function

```
TRIMD_TARGET_F16C void trimd::avx::F256::alignedStore(std::uint16_t * dest) const
```

AST · строки 201–213

```
202 Ветка препроцессора — #if defined(__clang__) || defined(__GNUC__)
203   Операция — #pragma GCC diagnostic push
204   Операция — #pragma GCC diagnostic ignored "-Wold-style-cast"
205   Ветка препроцессора — #if !defined(__clang__)
206     Операция — #pragma GCC diagnostic ignored "-Wuseless-cast"
209 Вызывает _mm_store_si128(reinterpret_cast<__m128i*>(dest), _mm256_cvtps_ph(data, _MM_FROUND_CUR_DIRECTION))
210 Ветка препроцессора — #if defined(__clang__) || defined(__GNUC__)
211   Операция — #pragma GCC diagnostic pop
```

<a id="sym-92513"></a>

## trimd::avx::F256::unalignedStore

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 215 · function

```
TRIMD_TARGET_F16C void trimd::avx::F256::unalignedStore(std::uint16_t * dest) const
```

AST · строки 215–227

```
216 Ветка препроцессора — #if defined(__clang__) || defined(__GNUC__)
217   Операция — #pragma GCC diagnostic push
218   Операция — #pragma GCC diagnostic ignored "-Wold-style-cast"
219   Ветка препроцессора — #if !defined(__clang__)
220     Операция — #pragma GCC diagnostic ignored "-Wuseless-cast"
223 Вызывает _mm_storeu_si128(reinterpret_cast<__m128i*>(dest), _mm256_cvtps_ph(data, _MM_FROUND_CUR_DIRECTION))
224 Ветка препроцессора — #if defined(__clang__) || defined(__GNUC__)
225   Операция — #pragma GCC diagnostic pop
```

<a id="sym-92514"></a>

## trimd::avx::operator ==

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 231 · function

```
F256 trimd::avx::operator ==(const F256 & lhs,const F256 & rhs)
```

AST · строки 231–233

```
232 Возвращает F256{_mm256_cmp_ps(lhs.data, rhs.data, _CMP_EQ_OQ)}
```

<a id="sym-92515"></a>

## trimd::avx::operator !=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 235 · function

```
F256 trimd::avx::operator !=(const F256 & lhs,const F256 & rhs)
```

AST · строки 235–237

```
236 Возвращает F256{_mm256_cmp_ps(lhs.data, rhs.data, _CMP_NEQ_OQ)}
```

<a id="sym-92516"></a>

## trimd::avx::operator <

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 239 · function

```
F256 trimd::avx::operator <(const F256 & lhs,const F256 & rhs)
```

AST · строки 239–241

```
240 Возвращает F256{_mm256_cmp_ps(lhs.data, rhs.data, _CMP_LT_OQ)}
```

<a id="sym-92517"></a>

## trimd::avx::operator <=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 243 · function

```
F256 trimd::avx::operator <=(const F256 & lhs,const F256 & rhs)
```

AST · строки 243–245

```
244 Возвращает F256{_mm256_cmp_ps(lhs.data, rhs.data, _CMP_LE_OQ)}
```

<a id="sym-92518"></a>

## trimd::avx::operator >

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 247 · function

```
F256 trimd::avx::operator >(const F256 & lhs,const F256 & rhs)
```

AST · строки 247–249

```
248 Возвращает F256{_mm256_cmp_ps(lhs.data, rhs.data, _CMP_GT_OQ)}
```

<a id="sym-92519"></a>

## trimd::avx::operator >=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 251 · function

```
F256 trimd::avx::operator >=(const F256 & lhs,const F256 & rhs)
```

AST · строки 251–253

```
252 Возвращает F256{_mm256_cmp_ps(lhs.data, rhs.data, _CMP_GE_OQ)}
```

<a id="sym-92520"></a>

## trimd::avx::operator +

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 255 · function

```
F256 trimd::avx::operator +(const F256 & lhs,const F256 & rhs)
```

AST · строки 255–257

```
256 Возвращает F256(lhs) += rhs
```

<a id="sym-92521"></a>

## trimd::avx::operator -

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 259 · function

```
F256 trimd::avx::operator -(const F256 & lhs,const F256 & rhs)
```

AST · строки 259–261

```
260 Возвращает F256(lhs) -= rhs
```

<a id="sym-92522"></a>

## trimd::avx::operator *

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 263 · function

```
F256 trimd::avx::operator *(const F256 & lhs,const F256 & rhs)
```

AST · строки 263–265

```
264 Возвращает F256(lhs) *= rhs
```

<a id="sym-92523"></a>

## trimd::avx::operator /

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 267 · function

```
F256 trimd::avx::operator /(const F256 & lhs,const F256 & rhs)
```

AST · строки 267–269

```
268 Возвращает F256(lhs) /= rhs
```

<a id="sym-92524"></a>

## trimd::avx::operator &

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 271 · function

```
F256 trimd::avx::operator &(const F256 & lhs,const F256 & rhs)
```

AST · строки 271–273

```
272 Возвращает F256(lhs) &= rhs
```

<a id="sym-92525"></a>

## trimd::avx::operator |

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 275 · function

```
F256 trimd::avx::operator |(const F256 & lhs,const F256 & rhs)
```

AST · строки 275–277

```
276 Возвращает F256(lhs) |= rhs
```

<a id="sym-92526"></a>

## trimd::avx::operator ^

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 279 · function

```
F256 trimd::avx::operator ^(const F256 & lhs,const F256 & rhs)
```

AST · строки 279–281

```
280 Возвращает F256(lhs) ^= rhs
```

<a id="sym-92527"></a>

## trimd::avx::operator ~

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 283 · function

```
F256 trimd::avx::operator ~(const F256 & rhs)
```

AST · строки 283–287

```
284 Объявляет — F256 result{};
285 Записывает в result значение (result == result)
286 Возвращает (result ^= rhs)
```

<a id="sym-92528"></a>

## trimd::avx::transpose

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 289 · function

```
void trimd::avx::transpose(F256 & row0,F256 & row1,F256 & row2,F256 & row3,F256 & row4,F256 & row5,F256 & row6,F256 & row7)
```

AST · строки 289–314

```
290 Объявляет — __m256 t0 = _mm256_unpacklo_ps(row0.data, row1.data);
291 Объявляет — __m256 t1 = _mm256_unpackhi_ps(row0.data, row1.data);
292 Объявляет — __m256 t2 = _mm256_unpacklo_ps(row2.data, row3.data);
293 Объявляет — __m256 t3 = _mm256_unpackhi_ps(row2.data, row3.data);
294 Объявляет — __m256 t4 = _mm256_unpacklo_ps(row4.data, row5.data);
295 Объявляет — __m256 t5 = _mm256_unpackhi_ps(row4.data, row5.data);
296 Объявляет — __m256 t6 = _mm256_unpacklo_ps(row6.data, row7.data);
297 Объявляет — __m256 t7 = _mm256_unpackhi_ps(row6.data, row7.data);
298 Объявляет — __m256 tt0 = _mm256_shuffle_ps(t0, t2, _MM_SHUFFLE(1, 0, 1, 0));
299 Объявляет — __m256 tt1 = _mm256_shuffle_ps(t0, t2, _MM_SHUFFLE(3, 2, 3, 2));
300 Объявляет — __m256 tt2 = _mm256_shuffle_ps(t1, t3, _MM_SHUFFLE(1, 0, 1, 0));
301 Объявляет — __m256 tt3 = _mm256_shuffle_ps(t1, t3, _MM_SHUFFLE(3, 2, 3, 2));
302 Объявляет — __m256 tt4 = _mm256_shuffle_ps(t4, t6, _MM_SHUFFLE(1, 0, 1, 0));
303 Объявляет — __m256 tt5 = _mm256_shuffle_ps(t4, t6, _MM_SHUFFLE(3, 2, 3, 2));
304 Объявляет — __m256 tt6 = _mm256_shuffle_ps(t5, t7, _MM_SHUFFLE(1, 0, 1, 0));
305 Объявляет — __m256 tt7 = _mm256_shuffle_ps(t5, t7, _MM_SHUFFLE(3, 2, 3, 2));
306 Записывает в row0.data значение _mm256_permute2f128_ps(tt0, tt4, 0x20)
307 Записывает в row1.data значение _mm256_permute2f128_ps(tt1, tt5, 0x20)
308 Записывает в row2.data значение _mm256_permute2f128_ps(tt2, tt6, 0x20)
309 Записывает в row3.data значение _mm256_permute2f128_ps(tt3, tt7, 0x20)
310 Записывает в row4.data значение _mm256_permute2f128_ps(tt0, tt4, 0x31)
311 Записывает в row5.data значение _mm256_permute2f128_ps(tt1, tt5, 0x31)
312 Записывает в row6.data значение _mm256_permute2f128_ps(tt2, tt6, 0x31)
313 Записывает в row7.data значение _mm256_permute2f128_ps(tt3, tt7, 0x31)
```

<a id="sym-92529"></a>

## trimd::avx::abs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 316 · function

```
F256 trimd::avx::abs(const F256 & rhs)
```

AST · строки 316–319

```
317 Объявляет — const __m256 ABSMASK = _mm256_castsi256_ps(_mm256_set1_epi32(~(1 << 31)));
318 Возвращает F256{_mm256_and_ps(ABSMASK, rhs.data)}
```

<a id="sym-92530"></a>

## trimd::avx::andnot

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 321 · function

```
F256 trimd::avx::andnot(const F256 & lhs,const F256 & rhs)
```

AST · строки 321–323

```
322 Возвращает F256{_mm256_andnot_ps(lhs.data, rhs.data)}
```

<a id="sym-92531"></a>

## trimd::avx::rsqrt

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/AVX.h, строка 325 · function

```
F256 trimd::avx::rsqrt(const F256 & rhs)
```

AST · строки 325–349

```
326 Ветка препроцессора — #ifndef TRIMD_ENABLE_FAST_INVERSE_SQRT
327   Возвращает F256{_mm256_rsqrt_ps(rhs.data)}
328   Ветка препроцессора — #else
338     Объявляет — const __m128 lower = _mm256_castps256_ps128(rhs.data);
339     Объявляет — const __m128 upper = _mm256_extractf128_ps(rhs.data, 1);
340     Объявляет — const __m128i shiftedLower = _mm_srli_epi32(_mm_castps_si128(lower), 1);
341     Объявляет — const __m128i shiftedUpper = _mm_srli_epi32(_mm_castps_si128(upper), 1);
342     Объявляет — const __m128i subtractedLower = _mm_sub_epi32(_mm_set1_epi32(0x5f1ffff9), shiftedLower);
343     Объявляет — const __m128i subtractedUpper = _mm_sub_epi32(_mm_set1_epi32(0x5f1ffff9), shiftedUpper);
344     Объявляет — F256 result{ _mm256_insertf128_ps(_mm256_castps128_ps256(_mm_castsi128_ps(subtractedLower)), _mm_castsi128_ps(subtractedUpper), 1)};
346     Обновляет result операцией *= с F256{0.703952253f} * (F256{2.38924456f} - rhs * result * result)
347     Возвращает result
```

<a id="sym-92532"></a>

## trimd::fallback::T256::T256

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 25 · function

```
trimd::fallback::T256::T256(const T128 & d1,const T128 & d2)
```

AST · строки 25–28

```
25 Инициализирует — : data1{d1}, data2{d2}
27 Пустое тело функции.
```

<a id="sym-92533"></a>

## trimd::fallback::T256::T256

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 30 · function

```
trimd::fallback::T256::T256()
```

AST · строки 30–33

```
30 Инициализирует — : data1{}, data2{}
32 Пустое тело функции.
```

<a id="sym-92534"></a>

## trimd::fallback::T256::T256

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 35 · function

```
trimd::fallback::T256::T256(value_type v1,value_type v2,value_type v3,value_type v4,value_type v5,value_type v6,value_type v7,value_type v8)
```

AST · строки 35–38

```
35 Инициализирует — : data1{v1, v2, v3, v4}, data2{v5, v6, v7, v8}
37 Пустое тело функции.
```

<a id="sym-92535"></a>

## trimd::fallback::T256::T256

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 40 · function

```
trimd::fallback::T256::T256(value_type value)
```

AST · строки 40–42

```
40 Инициализирует — : T256{value, value, value, value, value, value, value, value}
41 Пустое тело функции.
```

<a id="sym-92536"></a>

## trimd::fallback::T256::fromAlignedSource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 45 · function

```
T256 trimd::fallback::T256::fromAlignedSource(const U * source)
```

AST · строки 45–47

```
46 Возвращает T256{T128::fromAlignedSource(source), T128::fromAlignedSource(source + T128::size())}
```

<a id="sym-92537"></a>

## trimd::fallback::T256::fromUnalignedSource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 50 · function

```
T256 trimd::fallback::T256::fromUnalignedSource(const U * source)
```

AST · строки 50–52

```
51 Возвращает T256{T128::fromUnalignedSource(source), T128::fromUnalignedSource(source + T128::size())}
```

<a id="sym-92538"></a>

## trimd::fallback::T256::loadSingleValue

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 55 · function

```
T256 trimd::fallback::T256::loadSingleValue(const U * source)
```

AST · строки 55–57

```
56 Возвращает T256{T128::loadSingleValue(source), T128{}}
```

<a id="sym-92539"></a>

## trimd::fallback::T256::prefetchT0

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 60 · function

```
void trimd::fallback::T256::prefetchT0(const U * source)
```

Передаёт управление T128::prefetchT0 с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 60–62

```
61 Вызывает T128::prefetchT0(source)
```

<a id="sym-92540"></a>

## trimd::fallback::T256::prefetchT1

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 65 · function

```
void trimd::fallback::T256::prefetchT1(const U * source)
```

Передаёт управление T128::prefetchT1 с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 65–67

```
66 Вызывает T128::prefetchT1(source)
```

<a id="sym-92541"></a>

## trimd::fallback::T256::prefetchT2

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 70 · function

```
void trimd::fallback::T256::prefetchT2(const U * source)
```

Передаёт управление T128::prefetchT2 с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 70–72

```
71 Вызывает T128::prefetchT2(source)
```

<a id="sym-92542"></a>

## trimd::fallback::T256::prefetchNTA

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 75 · function

```
void trimd::fallback::T256::prefetchNTA(const U * source)
```

Передаёт управление T128::prefetchNTA с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 75–77

```
76 Вызывает T128::prefetchNTA(source)
```

<a id="sym-92543"></a>

## trimd::fallback::T256::alignedLoad

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 80 · function

```
void trimd::fallback::T256::alignedLoad(const U * source)
```

AST · строки 80–83

```
81 Вызывает data1.alignedLoad(source)
82 Вызывает data2.alignedLoad(source + T128::size())
```

<a id="sym-92544"></a>

## trimd::fallback::T256::unalignedLoad

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 86 · function

```
void trimd::fallback::T256::unalignedLoad(const U * source)
```

AST · строки 86–89

```
87 Вызывает data1.unalignedLoad(source)
88 Вызывает data2.unalignedLoad(source + T128::size())
```

<a id="sym-92545"></a>

## trimd::fallback::T256::alignedStore

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 92 · function

```
void trimd::fallback::T256::alignedStore(U * dest) const
```

AST · строки 92–95

```
93 Вызывает data1.alignedStore(dest)
94 Вызывает data2.alignedStore(dest + T128::size())
```

<a id="sym-92546"></a>

## trimd::fallback::T256::unalignedStore

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 98 · function

```
void trimd::fallback::T256::unalignedStore(U * dest) const
```

AST · строки 98–101

```
99 Вызывает data1.unalignedStore(dest)
100 Вызывает data2.unalignedStore(dest + T128::size())
```

<a id="sym-92547"></a>

## trimd::fallback::T256::sum

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 103 · function

```
value_type trimd::fallback::T256::sum() const
```

AST · строки 103–105

```
104 Возвращает data1.sum() + data2.sum()
```

<a id="sym-92548"></a>

## trimd::fallback::T256::operator +=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 107 · function

```
T256 & trimd::fallback::T256::operator +=(const T256 & rhs)
```

Границы Ctags · строки 107–111

```
108 Обновляет data1 операцией += с rhs.data1
109 Обновляет data2 операцией += с rhs.data2
110 Возвращает *this
```

<a id="sym-92549"></a>

## trimd::fallback::T256::operator -=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 113 · function

```
T256 & trimd::fallback::T256::operator -=(const T256 & rhs)
```

Границы Ctags · строки 113–117

```
114 Обновляет data1 операцией -= с rhs.data1
115 Обновляет data2 операцией -= с rhs.data2
116 Возвращает *this
```

<a id="sym-92550"></a>

## trimd::fallback::T256::operator *=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 119 · function

```
T256 & trimd::fallback::T256::operator *=(const T256 & rhs)
```

Границы Ctags · строки 119–123

```
120 Обновляет data1 операцией *= с rhs.data1
121 Обновляет data2 операцией *= с rhs.data2
122 Возвращает *this
```

<a id="sym-92551"></a>

## trimd::fallback::T256::operator /=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 125 · function

```
T256 & trimd::fallback::T256::operator /=(const T256 & rhs)
```

Границы Ctags · строки 125–129

```
126 Обновляет data1 операцией /= с rhs.data1
127 Обновляет data2 операцией /= с rhs.data2
128 Возвращает *this
```

<a id="sym-92552"></a>

## trimd::fallback::T256::operator &=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 131 · function

```
T256 & trimd::fallback::T256::operator &=(const T256 & rhs)
```

Границы Ctags · строки 131–135

```
132 Обновляет data1 операцией &= с rhs.data1
133 Обновляет data2 операцией &= с rhs.data2
134 Возвращает *this
```

<a id="sym-92553"></a>

## trimd::fallback::T256::operator |=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 137 · function

```
T256 & trimd::fallback::T256::operator |=(const T256 & rhs)
```

Границы Ctags · строки 137–141

```
138 Обновляет data1 операцией |= с rhs.data1
139 Обновляет data2 операцией |= с rhs.data2
140 Возвращает *this
```

<a id="sym-92554"></a>

## trimd::fallback::T256::operator ^=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 143 · function

```
T256 & trimd::fallback::T256::operator ^=(const T256 & rhs)
```

Границы Ctags · строки 143–147

```
144 Обновляет data1 операцией ^= с rhs.data1
145 Обновляет data2 операцией ^= с rhs.data2
146 Возвращает *this
```

<a id="sym-92555"></a>

## trimd::fallback::T256::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 149 · function

```
std::size_t trimd::fallback::T256::size()
```

AST · строки 149–151

```
150 Возвращает T128::size() * 2ul
```

<a id="sym-92556"></a>

## trimd::fallback::T256::alignment

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 153 · function

```
std::size_t trimd::fallback::T256::alignment()
```

Возвращает результат T128::alignment без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–158

```
157 Возвращает T128::alignment()
```

<a id="sym-92557"></a>

## trimd::fallback::operator ==

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 162 · function

```
T256<T128> trimd::fallback::operator ==(const T256<T128> & lhs,const T256<T128> & rhs)
```

AST · строки 162–164

```
163 Возвращает T256<T128>{lhs.data1 == rhs.data1, lhs.data2 == rhs.data2}
```

<a id="sym-92558"></a>

## trimd::fallback::operator !=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 167 · function

```
T256<T128> trimd::fallback::operator !=(const T256<T128> & lhs,const T256<T128> & rhs)
```

AST · строки 167–169

```
168 Возвращает T256<T128>{lhs.data1 != rhs.data1, lhs.data2 != rhs.data2}
```

<a id="sym-92559"></a>

## trimd::fallback::operator <

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 172 · function

```
T256<T128> trimd::fallback::operator <(const T256<T128> & lhs,const T256<T128> & rhs)
```

AST · строки 172–174

```
173 Возвращает T256<T128>{lhs.data1 < rhs.data1, lhs.data2 < rhs.data2}
```

<a id="sym-92560"></a>

## trimd::fallback::operator <=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 177 · function

```
T256<T128> trimd::fallback::operator <=(const T256<T128> & lhs,const T256<T128> & rhs)
```

AST · строки 177–179

```
178 Возвращает T256<T128>{lhs.data1 <= rhs.data1, lhs.data2 <= rhs.data2}
```

<a id="sym-92561"></a>

## trimd::fallback::operator >

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 182 · function

```
T256<T128> trimd::fallback::operator >(const T256<T128> & lhs,const T256<T128> & rhs)
```

AST · строки 182–184

```
183 Возвращает T256<T128>{lhs.data1 > rhs.data1, lhs.data2 > rhs.data2}
```

<a id="sym-92562"></a>

## trimd::fallback::operator >=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 187 · function

```
T256<T128> trimd::fallback::operator >=(const T256<T128> & lhs,const T256<T128> & rhs)
```

AST · строки 187–189

```
188 Возвращает T256<T128>{lhs.data1 >= rhs.data1, lhs.data2 >= rhs.data2}
```

<a id="sym-92563"></a>

## trimd::fallback::operator +

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 192 · function

```
T256<T128> trimd::fallback::operator +(const T256<T128> & lhs,const T256<T128> & rhs)
```

AST · строки 192–194

```
193 Возвращает T256<T128>(lhs) += rhs
```

<a id="sym-92564"></a>

## trimd::fallback::operator -

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 197 · function

```
T256<T128> trimd::fallback::operator -(const T256<T128> & lhs,const T256<T128> & rhs)
```

AST · строки 197–199

```
198 Возвращает T256<T128>(lhs) -= rhs
```

<a id="sym-92565"></a>

## trimd::fallback::operator *

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 202 · function

```
T256<T128> trimd::fallback::operator *(const T256<T128> & lhs,const T256<T128> & rhs)
```

AST · строки 202–204

```
203 Возвращает T256<T128>(lhs) *= rhs
```

<a id="sym-92566"></a>

## trimd::fallback::operator /

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 207 · function

```
T256<T128> trimd::fallback::operator /(const T256<T128> & lhs,const T256<T128> & rhs)
```

AST · строки 207–209

```
208 Возвращает T256<T128>(lhs) /= rhs
```

<a id="sym-92567"></a>

## trimd::fallback::operator &

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 212 · function

```
T256<T128> trimd::fallback::operator &(const T256<T128> & lhs,const T256<T128> & rhs)
```

AST · строки 212–214

```
213 Возвращает T256<T128>(lhs) &= rhs
```

<a id="sym-92568"></a>

## trimd::fallback::operator |

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 217 · function

```
T256<T128> trimd::fallback::operator |(const T256<T128> & lhs,const T256<T128> & rhs)
```

AST · строки 217–219

```
218 Возвращает T256<T128>(lhs) |= rhs
```

<a id="sym-92569"></a>

## trimd::fallback::operator ^

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 222 · function

```
T256<T128> trimd::fallback::operator ^(const T256<T128> & lhs,const T256<T128> & rhs)
```

AST · строки 222–224

```
223 Возвращает T256<T128>(lhs) ^= rhs
```

<a id="sym-92570"></a>

## trimd::fallback::operator ~

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 227 · function

```
T256<T128> trimd::fallback::operator ~(const T256<T128> & rhs)
```

AST · строки 227–229

```
228 Возвращает T256<T128>{~rhs.data1, ~rhs.data2}
```

<a id="sym-92571"></a>

## trimd::fallback::transpose

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 232 · function

```
void trimd::fallback::transpose(T256<T128> & row0,T256<T128> & row1,T256<T128> & row2,T256<T128> & row3,T256<T128> & row4,T256<T128> & row5,T256<T128> & row6,T256<T128> & row7)
```

AST · строки 232–248

```
240 Вызывает transpose(row0.data1, row1.data1, row2.data1, row3.data1)
241 Вызывает transpose(row0.data2, row1.data2, row2.data2, row3.data2)
242 Вызывает transpose(row4.data1, row5.data1, row6.data1, row7.data1)
243 Вызывает transpose(row4.data2, row5.data2, row6.data2, row7.data2)
244 Вызывает std::swap(row0.data2, row4.data1)
245 Вызывает std::swap(row1.data2, row5.data1)
246 Вызывает std::swap(row2.data2, row6.data1)
247 Вызывает std::swap(row3.data2, row7.data1)
```

<a id="sym-92572"></a>

## trimd::fallback::abs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 251 · function

```
T256<T128> trimd::fallback::abs(const T256<T128> & rhs)
```

AST · строки 251–253

```
252 Возвращает T256<T128>{abs(rhs.data1), abs(rhs.data2)}
```

<a id="sym-92573"></a>

## trimd::fallback::andnot

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 256 · function

```
T256<T128> trimd::fallback::andnot(const T256<T128> & lhs,const T256<T128> & rhs)
```

AST · строки 256–258

```
257 Возвращает T256<T128>{andnot(lhs.data1, rhs.data1), andnot(lhs.data2, rhs.data2)}
```

<a id="sym-92574"></a>

## trimd::fallback::rsqrt

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Fallback.h, строка 261 · function

```
T256<T128> trimd::fallback::rsqrt(const T256<T128> & rhs)
```

AST · строки 261–263

```
262 Возвращает T256<T128>{rsqrt(rhs.data1), rsqrt(rhs.data2)}
```

<a id="sym-92575"></a>

## trimd::neon::F128::F128

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 22 · function

```
trimd::neon::F128::F128()
```

AST · строки 22–24

```
22 Инициализирует — : data{vdupq_n_f32(0)}
23 Пустое тело функции.
```

<a id="sym-92576"></a>

## trimd::neon::F128::F128

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 26 · function

```
trimd::neon::F128::F128(float32x4_t value)
```

AST · строки 26–28

```
26 Инициализирует — : data{value}
27 Пустое тело функции.
```

<a id="sym-92577"></a>

## trimd::neon::F128::F128

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 30 · function

```
trimd::neon::F128::F128(float value)
```

AST · строки 30–32

```
30 Инициализирует — : F128{vdupq_n_f32(value)}
31 Пустое тело функции.
```

<a id="sym-92578"></a>

## trimd::neon::F128::F128

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 34 · function

```
trimd::neon::F128::F128(float v1,float v2,float v3,float v4)
```

AST · строки 34–37

```
35 Объявляет — const float source[] = {v1, v2, v3, v4};
36 Записывает в data значение vld1q_f32(source)
```

<a id="sym-92579"></a>

## trimd::neon::F128::fromAlignedSource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 39 · function

```
F128 trimd::neon::F128::fromAlignedSource(const float * source)
```

AST · строки 39–41

```
40 Возвращает F128{vld1q_f32(source)}
```

<a id="sym-92580"></a>

## trimd::neon::F128::fromUnalignedSource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 43 · function

```
F128 trimd::neon::F128::fromUnalignedSource(const float * source)
```

AST · строки 43–45

```
44 Возвращает F128{vld1q_f32(source)}
```

<a id="sym-92581"></a>

## trimd::neon::F128::loadSingleValue

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 47 · function

```
F128 trimd::neon::F128::loadSingleValue(const float * source)
```

AST · строки 47–49

```
48 Возвращает F128{vsetq_lane_f32(*source, vdupq_n_f32(0), 0)}
```

<a id="sym-92582"></a>

## trimd::neon::F128::fromAlignedSource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 52 · prototype

```
F128 trimd::neon::F128::fromAlignedSource(const std::uint16_t * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-92583"></a>

## trimd::neon::F128::fromUnalignedSource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 53 · prototype

```
F128 trimd::neon::F128::fromUnalignedSource(const std::uint16_t * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-92584"></a>

## trimd::neon::F128::loadSingleValue

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 54 · prototype

```
F128 trimd::neon::F128::loadSingleValue(const std::uint16_t * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-92585"></a>

## trimd::neon::F128::prefetchT0

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 58 · function

```
void trimd::neon::F128::prefetchT0(const T * source)
```

Передаёт управление prefetch_t0 с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 58–60

```
59 Вызывает prefetch_t0(source)
```

<a id="sym-92586"></a>

## trimd::neon::F128::prefetchT1

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 63 · function

```
void trimd::neon::F128::prefetchT1(const T * source)
```

Передаёт управление prefetch_t1 с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 63–65

```
64 Вызывает prefetch_t1(source)
```

<a id="sym-92587"></a>

## trimd::neon::F128::prefetchT2

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 68 · function

```
void trimd::neon::F128::prefetchT2(const T * source)
```

Передаёт управление prefetch_t2 с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 68–70

```
69 Вызывает prefetch_t2(source)
```

<a id="sym-92588"></a>

## trimd::neon::F128::prefetchNTA

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 73 · function

```
void trimd::neon::F128::prefetchNTA(const T * source)
```

Передаёт управление prefetch_nta с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 73–75

```
74 Вызывает prefetch_nta(source)
```

<a id="sym-92589"></a>

## trimd::neon::F128::alignedLoad

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 77 · function

```
void trimd::neon::F128::alignedLoad(const float * source)
```

AST · строки 77–79

```
78 Записывает в data значение vld1q_f32(source)
```

<a id="sym-92590"></a>

## trimd::neon::F128::unalignedLoad

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 81 · function

```
void trimd::neon::F128::unalignedLoad(const float * source)
```

AST · строки 81–83

```
82 Записывает в data значение vld1q_f32(source)
```

<a id="sym-92591"></a>

## trimd::neon::F128::alignedStore

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 85 · function

```
void trimd::neon::F128::alignedStore(float * dest) const
```

Передаёт управление vst1q_f32 с аргументами dest, data. Сам вызов записан как отдельная инструкция.

AST · строки 85–87

```
86 Вызывает vst1q_f32(dest, data)
```

<a id="sym-92592"></a>

## trimd::neon::F128::unalignedStore

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 89 · function

```
void trimd::neon::F128::unalignedStore(float * dest) const
```

Передаёт управление vst1q_f32 с аргументами dest, data. Сам вызов записан как отдельная инструкция.

AST · строки 89–91

```
90 Вызывает vst1q_f32(dest, data)
```

<a id="sym-92593"></a>

## trimd::neon::F128::alignedLoad

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 94 · prototype

```
void trimd::neon::F128::alignedLoad(const std::uint16_t * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-92594"></a>

## trimd::neon::F128::unalignedLoad

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 95 · prototype

```
void trimd::neon::F128::unalignedLoad(const std::uint16_t * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-92595"></a>

## trimd::neon::F128::alignedStore

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 96 · prototype

```
void trimd::neon::F128::alignedStore(std::uint16_t * dest) const
```

Реализация для этой записи пока не установлена.

<a id="sym-92596"></a>

## trimd::neon::F128::unalignedStore

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 97 · prototype

```
void trimd::neon::F128::unalignedStore(std::uint16_t * dest) const
```

Реализация для этой записи пока не установлена.

<a id="sym-92597"></a>

## trimd::neon::F128::sum

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 100 · function

```
float trimd::neon::F128::sum() const
```

AST · строки 100–103

```
101 Объявляет — const float32x2_t tmp = vadd_f32(vget_high_f32(data), vget_low_f32(data));
102 Возвращает vget_lane_f32(vpadd_f32(tmp, tmp), 0)
```

<a id="sym-92598"></a>

## trimd::neon::F128::operator +=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 105 · function

```
F128 & trimd::neon::F128::operator +=(const F128 & rhs)
```

Границы Ctags · строки 105–108

```
106 Записывает в data значение vaddq_f32(data, rhs.data)
107 Возвращает *this
```

<a id="sym-92599"></a>

## trimd::neon::F128::operator -=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 110 · function

```
F128 & trimd::neon::F128::operator -=(const F128 & rhs)
```

Границы Ctags · строки 110–113

```
111 Записывает в data значение vsubq_f32(data, rhs.data)
112 Возвращает *this
```

<a id="sym-92600"></a>

## trimd::neon::F128::operator *=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 115 · function

```
F128 & trimd::neon::F128::operator *=(const F128 & rhs)
```

Границы Ctags · строки 115–118

```
116 Записывает в data значение vmulq_f32(data, rhs.data)
117 Возвращает *this
```

<a id="sym-92601"></a>

## trimd::neon::F128::operator /=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 120 · function

```
F128 & trimd::neon::F128::operator /=(const F128 & rhs)
```

Границы Ctags · строки 120–131

```
122 Объявляет — const float32x4_t reciprocal0 = vrecpeq_f32(rhs.data);
127 Объявляет — const float32x4_t reciprocal1 = vmulq_f32(reciprocal0, vrecpsq_f32(reciprocal0, rhs.data));
129 Записывает в data значение vmulq_f32(data, reciprocal1)
130 Возвращает *this
```

<a id="sym-92602"></a>

## trimd::neon::F128::operator &=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 133 · function

```
F128 & trimd::neon::F128::operator &=(const F128 & rhs)
```

Границы Ctags · строки 133–136

```
134 Записывает в data значение vreinterpretq_f32_u32(vandq_u32(vreinterpretq_u32_f32(data), vreinterpretq_u32_f32(rhs.data)))
135 Возвращает *this
```

<a id="sym-92603"></a>

## trimd::neon::F128::operator |=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 138 · function

```
F128 & trimd::neon::F128::operator |=(const F128 & rhs)
```

Границы Ctags · строки 138–141

```
139 Записывает в data значение vreinterpretq_f32_u32(vorrq_u32(vreinterpretq_u32_f32(data), vreinterpretq_u32_f32(rhs.data)))
140 Возвращает *this
```

<a id="sym-92604"></a>

## trimd::neon::F128::operator ^=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 143 · function

```
F128 & trimd::neon::F128::operator ^=(const F128 & rhs)
```

Границы Ctags · строки 143–146

```
144 Записывает в data значение vreinterpretq_f32_u32(veorq_u32(vreinterpretq_u32_f32(data), vreinterpretq_u32_f32(rhs.data)))
145 Возвращает *this
```

<a id="sym-92605"></a>

## trimd::neon::F128::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 148 · function

```
std::size_t trimd::neon::F128::size()
```

AST · строки 148–150

```
149 Возвращает sizeof(decltype(data)) / sizeof(float)
```

<a id="sym-92606"></a>

## trimd::neon::F128::alignment

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 152 · function

```
std::size_t trimd::neon::F128::alignment()
```

AST · строки 152–154

```
153 Возвращает alignof(decltype(data))
```

<a id="sym-92607"></a>

## trimd::neon::F128::fromAlignedSource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 159 · function

```
TRIMD_TARGET_NEON_FP16 F128 trimd::neon::F128::fromAlignedSource(const std::uint16_t * source)
```

AST · строки 159–161

```
160 Возвращает F128{vcvt_f32_f16(vld1_f16(reinterpret_cast<const float16_t*>(source)))}
```

<a id="sym-92608"></a>

## trimd::neon::F128::fromUnalignedSource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 163 · function

```
TRIMD_TARGET_NEON_FP16 F128 trimd::neon::F128::fromUnalignedSource(const std::uint16_t * source)
```

AST · строки 163–165

```
164 Возвращает F128{vcvt_f32_f16(vld1_f16(reinterpret_cast<const float16_t*>(source)))}
```

<a id="sym-92609"></a>

## trimd::neon::F128::loadSingleValue

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 167 · function

```
TRIMD_TARGET_NEON_FP16 F128 trimd::neon::F128::loadSingleValue(const std::uint16_t * source)
```

AST · строки 167–171

```
168 Объявляет — float16_t value;
169 Вызывает std::memcpy(&value, source, sizeof(float16_t))
170 Возвращает F128{vcvt_f32_f16(vset_lane_f16(value, vdup_n_f16(float16_t{}), 0))}
```

<a id="sym-92610"></a>

## trimd::neon::F128::alignedLoad

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 173 · function

```
TRIMD_TARGET_NEON_FP16 void trimd::neon::F128::alignedLoad(const std::uint16_t * source)
```

AST · строки 173–175

```
174 Записывает в data значение vcvt_f32_f16(vld1_f16(reinterpret_cast<const float16_t*>(source)))
```

<a id="sym-92611"></a>

## trimd::neon::F128::unalignedLoad

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 177 · function

```
TRIMD_TARGET_NEON_FP16 void trimd::neon::F128::unalignedLoad(const std::uint16_t * source)
```

AST · строки 177–179

```
178 Записывает в data значение vcvt_f32_f16(vld1_f16(reinterpret_cast<const float16_t*>(source)))
```

<a id="sym-92612"></a>

## trimd::neon::F128::alignedStore

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 181 · function

```
TRIMD_TARGET_NEON_FP16 void trimd::neon::F128::alignedStore(std::uint16_t * dest) const
```

AST · строки 181–183

```
182 Вызывает vst1_f16(reinterpret_cast<float16_t*>(dest), vcvt_f16_f32(data))
```

<a id="sym-92613"></a>

## trimd::neon::F128::unalignedStore

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 185 · function

```
TRIMD_TARGET_NEON_FP16 void trimd::neon::F128::unalignedStore(std::uint16_t * dest) const
```

AST · строки 185–187

```
186 Вызывает vst1_f16(reinterpret_cast<float16_t*>(dest), vcvt_f16_f32(data))
```

<a id="sym-92614"></a>

## trimd::neon::operator ==

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 191 · function

```
F128 trimd::neon::operator ==(const F128 & lhs,const F128 & rhs)
```

AST · строки 191–193

```
192 Возвращает F128{vreinterpretq_f32_u32(vceqq_f32(lhs.data, rhs.data))}
```

<a id="sym-92615"></a>

## trimd::neon::operator !=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 195 · function

```
F128 trimd::neon::operator !=(const F128 & lhs,const F128 & rhs)
```

AST · строки 195–197

```
196 Возвращает F128{vreinterpretq_f32_u32(vmvnq_u32(vceqq_f32(lhs.data, rhs.data)))}
```

<a id="sym-92616"></a>

## trimd::neon::operator <

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 199 · function

```
F128 trimd::neon::operator <(const F128 & lhs,const F128 & rhs)
```

AST · строки 199–201

```
200 Возвращает F128{vreinterpretq_f32_u32(vcltq_f32(lhs.data, rhs.data))}
```

<a id="sym-92617"></a>

## trimd::neon::operator <=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 203 · function

```
F128 trimd::neon::operator <=(const F128 & lhs,const F128 & rhs)
```

AST · строки 203–205

```
204 Возвращает F128{vreinterpretq_f32_u32(vcleq_f32(lhs.data, rhs.data))}
```

<a id="sym-92618"></a>

## trimd::neon::operator >

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 207 · function

```
F128 trimd::neon::operator >(const F128 & lhs,const F128 & rhs)
```

AST · строки 207–209

```
208 Возвращает F128{vreinterpretq_f32_u32(vcgtq_f32(lhs.data, rhs.data))}
```

<a id="sym-92619"></a>

## trimd::neon::operator >=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 211 · function

```
F128 trimd::neon::operator >=(const F128 & lhs,const F128 & rhs)
```

AST · строки 211–213

```
212 Возвращает F128{vreinterpretq_f32_u32(vcgeq_f32(lhs.data, rhs.data))}
```

<a id="sym-92620"></a>

## trimd::neon::operator +

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 215 · function

```
F128 trimd::neon::operator +(const F128 & lhs,const F128 & rhs)
```

AST · строки 215–217

```
216 Возвращает F128(lhs) += rhs
```

<a id="sym-92621"></a>

## trimd::neon::operator -

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 219 · function

```
F128 trimd::neon::operator -(const F128 & lhs,const F128 & rhs)
```

AST · строки 219–221

```
220 Возвращает F128(lhs) -= rhs
```

<a id="sym-92622"></a>

## trimd::neon::operator *

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 223 · function

```
F128 trimd::neon::operator *(const F128 & lhs,const F128 & rhs)
```

AST · строки 223–225

```
224 Возвращает F128(lhs) *= rhs
```

<a id="sym-92623"></a>

## trimd::neon::operator /

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 227 · function

```
F128 trimd::neon::operator /(const F128 & lhs,const F128 & rhs)
```

AST · строки 227–229

```
228 Возвращает F128(lhs) /= rhs
```

<a id="sym-92624"></a>

## trimd::neon::operator &

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 231 · function

```
F128 trimd::neon::operator &(const F128 & lhs,const F128 & rhs)
```

AST · строки 231–233

```
232 Возвращает F128(lhs) &= rhs
```

<a id="sym-92625"></a>

## trimd::neon::operator |

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 235 · function

```
F128 trimd::neon::operator |(const F128 & lhs,const F128 & rhs)
```

AST · строки 235–237

```
236 Возвращает F128(lhs) |= rhs
```

<a id="sym-92626"></a>

## trimd::neon::operator ^

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 239 · function

```
F128 trimd::neon::operator ^(const F128 & lhs,const F128 & rhs)
```

AST · строки 239–241

```
240 Возвращает F128(lhs) ^= rhs
```

<a id="sym-92627"></a>

## trimd::neon::operator ~

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 243 · function

```
F128 trimd::neon::operator ~(const F128 & rhs)
```

AST · строки 243–245

```
244 Возвращает F128{vreinterpretq_f32_u32(vmvnq_u32(vreinterpretq_u32_f32(rhs.data)))}
```

<a id="sym-92628"></a>

## trimd::neon::transpose

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 247 · function

```
void trimd::neon::transpose(F128 & row0,F128 & row1,F128 & row2,F128 & row3)
```

AST · строки 247–261

```
249 Объявляет — float32x4x2_t row01 = vtrnq_f32(row0.data, row1.data);
251 Объявляет — float32x4x2_t row23 = vtrnq_f32(row2.data, row3.data);
254 Записывает в row0 значение F128{vcombine_f32(vget_low_f32(row01.val[0]), vget_low_f32(row23.val[0]))}
256 Записывает в row1 значение F128{vcombine_f32(vget_low_f32(row01.val[1]), vget_low_f32(row23.val[1]))}
258 Записывает в row2 значение F128{vcombine_f32(vget_high_f32(row01.val[0]), vget_high_f32(row23.val[0]))}
260 Записывает в row3 значение F128{vcombine_f32(vget_high_f32(row01.val[1]), vget_high_f32(row23.val[1]))}
```

<a id="sym-92629"></a>

## trimd::neon::abs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 263 · function

```
F128 trimd::neon::abs(const F128 & rhs)
```

AST · строки 263–265

```
264 Возвращает F128{vabsq_f32(rhs.data)}
```

<a id="sym-92630"></a>

## trimd::neon::andnot

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 267 · function

```
F128 trimd::neon::andnot(const F128 & lhs,const F128 & rhs)
```

AST · строки 267–269

```
268 Возвращает F128{vreinterpretq_f32_u32(vbicq_u32(vreinterpretq_u32_f32(rhs.data), vreinterpretq_u32_f32(lhs.data)))}
```

<a id="sym-92631"></a>

## trimd::neon::rsqrt

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/NEON.h, строка 271 · function

```
F128 trimd::neon::rsqrt(const F128 & rhs)
```

AST · строки 271–283

```
272 Ветка препроцессора — #ifndef TRIMD_ENABLE_FAST_INVERSE_SQRT
273   Объявляет — const float32x4_t reciprocal0 = vrsqrteq_f32(rhs.data);
274   Объявляет — const float32x4_t reciprocal1 = vmulq_f32(vrsqrtsq_f32(vmulq_f32(reciprocal0, reciprocal0), rhs.data), reciprocal0);
275   Возвращает F128{reciprocal1}
276   Ветка препроцессора — #else
277     Объявляет — const uint32x4_t shifted = vshrq_n_u32(vreinterpretq_u32_f32(rhs.data), 1);
278     Объявляет — const uint32x4_t subtracted = vsubq_u32(vdupq_n_u32(0x5f1ffff9), shifted);
279     Объявляет — F128 result{vreinterpretq_f32_u32(subtracted)};
280     Обновляет result операцией *= с F128{0.703952253f} * (F128{2.38924456f} - rhs * result * result)
281     Возвращает result
```

<a id="sym-92632"></a>

## trimd::cpuidex

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Platform.h, строка 72 · function

```
void trimd::cpuidex(int info[4],int functionid,int subfunctionid)
```

Передаёт управление __cpuidex с аргументами info, functionid, subfunctionid. Сам вызов записан как отдельная инструкция.

AST · строки 72–74

```
73 Вызывает __cpuidex(info, functionid, subfunctionid)
```

<a id="sym-92633"></a>

## trimd::getCPUFeatures

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Platform.h, строка 84 · function

```
CPUFeatures trimd::getCPUFeatures()
```

AST · строки 84–97

```
85 Объявляет — CPUFeatures flags = {};
86 Объявляет — int info[4];
87 Вызывает cpuidex(info, 1, 0)
88 Записывает в flags.SSE значение (info[3] & (1 << 25)) != 0
89 Записывает в flags.SSE2 значение (info[3] & (1 << 26)) != 0
90 Записывает в flags.SSE3 значение (info[2] & (1 << 0)) != 0
91 Записывает в flags.SSSE3 значение (info[2] & (1 << 9)) != 0
92 Записывает в flags.SSE41 значение (info[2] & (1 << 19)) != 0
93 Записывает в flags.SSE42 значение (info[2] & (1 << 20)) != 0
94 Записывает в flags.AVX значение (info[2] & (1 << 28)) != 0
95 Записывает в flags.F16C значение (info[2] & (1 << 29)) != 0
96 Возвращает flags
```

<a id="sym-92634"></a>

## trimd::getsysctlflag

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Platform.h, строка 102 · function

```
bool trimd::getsysctlflag(const char * name)
```

AST · строки 102–106

```
103 Объявляет — unsigned int enabled = {};
104 Объявляет — size_t enabledSize = sizeof(enabled);
105 Возвращает sysctlbyname(name, &enabled, &enabledSize, nullptr, 0) == 0 && enabled
```

<a id="sym-92635"></a>

## trimd::getCPUFeatures

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Platform.h, строка 108 · function

```
CPUFeatures trimd::getCPUFeatures()
```

AST · строки 108–114

```
109 Объявляет — CPUFeatures flags = {};
110 Записывает в flags.NEON значение getsysctlflag("hw.optional.AdvSIMD") || getsysctlflag("hw.optional.neon")
111 Записывает в flags.FP16 значение (getsysctlflag("hw.optional.arm.FEAT_FP16") || getsysctlflag("hw.optional.neon_fp16")) && (getsysctlflag("hw.optional.AdvSIMD_HPFPCvt") || getsysctlflag("hw.optional.neon_hpfp"))
113 Возвращает flags
```

<a id="sym-92636"></a>

## trimd::getCPUFeatures

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Platform.h, строка 120 · function

```
CPUFeatures trimd::getCPUFeatures()
```

AST · строки 120–127

```
121 Объявляет — CPUFeatures flags = {};
122 Записывает в flags.NEON значение IsProcessorFeaturePresent(PF_ARM_NEON_INSTRUCTIONS_AVAILABLE) != 0
124 Записывает в flags.FP16 значение (IsProcessorFeaturePresent(PF_FLOATING_POINT_EMULATED) == 0) && (IsProcessorFeaturePresent(PF_ARM_FMAC_INSTRUCTIONS_AVAILABLE) != 0)
126 Возвращает flags
```

<a id="sym-92637"></a>

## trimd::getCPUFeatures

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Platform.h, строка 157 · function

```
CPUFeatures trimd::getCPUFeatures()
```

AST · строки 157–170

```
158 Объявляет — CPUFeatures flags = {};
159 Объявляет — const unsigned long hwcaps = getauxval(AT_HWCAP);
160 Ветка препроцессора — #ifdef __arm__
162   Записывает в flags.NEON значение (hwcaps & HWCAP_NEON) != 0
163   Ветка препроцессора — #else
165     Записывает в flags.NEON значение (hwcaps & HWCAP_ASIMD) != 0
168 Записывает в flags.FP16 значение ((hwcaps & HWCAP_ASIMDHP) != 0) && ((hwcaps & HWCAP_FPHP) != 0)
169 Возвращает flags
```

<a id="sym-92638"></a>

## trimd::getCPUFeatures

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Platform.h, строка 180 · function

```
CPUFeatures trimd::getCPUFeatures()
```

AST · строки 180–182

```
181 Возвращает CPUFeatures{}
```

<a id="sym-92639"></a>

## _mm_loadu_si16

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Polyfill.h, строка 18 · function

```
__m128i _mm_loadu_si16(const void * source)
```

AST · строки 18–20

```
19 Возвращает _mm_insert_epi16(_mm_setzero_si128(), *reinterpret_cast<const std::int16_t*>(source), 0)
```

<a id="sym-92640"></a>

## _mm_cvtsi128_si64

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Polyfill.h, строка 24 · function

```
std::int64_t _mm_cvtsi128_si64(__m128i source)
```

AST · строки 24–28

```
25 Объявляет — const std::uint32_t low32 = static_cast<std::uint32_t>(_mm_cvtsi128_si32(source));
26 Объявляет — const std::uint32_t high32 = static_cast<std::uint32_t>(_mm_cvtsi128_si32(_mm_srli_epi64(source, 32)));
27 Возвращает static_cast<std::int64_t>((static_cast<std::uint64_t>(high32) << 32) | low32)
```

<a id="sym-92641"></a>

## _mm_storeu_si64

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Polyfill.h, строка 33 · function

```
void _mm_storeu_si64(void * dest,__m128i source)
```

AST · строки 33–36

```
34 Объявляет — const int64_t value = _mm_cvtsi128_si64(source);
35 Вызывает std::memcpy(dest, &value, sizeof(value))
```

<a id="sym-92642"></a>

## vdup_n_f16

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Polyfill.h, строка 52 · function

```
TRIMD_TARGET_NEON_FP16 float16x4_t vdup_n_f16(float16_t value)
```

Возвращает результат vdup_n_u16 с аргументами value.n16_u16[0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–54

```
53 Возвращает vdup_n_u16(value.n16_u16[0])
```

<a id="sym-92643"></a>

## trimd::neon::prefetch_t0

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Polyfill.h, строка 68 · function

```
void trimd::neon::prefetch_t0(const T * p)
```

Передаёт управление __builtin_prefetch с аргументами p, 0, 3. Сам вызов записан как отдельная инструкция.

AST · строки 68–70

```
69 Вызывает __builtin_prefetch(p, 0, 3)
```

<a id="sym-92644"></a>

## trimd::neon::prefetch_t1

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Polyfill.h, строка 72 · function

```
void trimd::neon::prefetch_t1(const T * p)
```

Передаёт управление __builtin_prefetch с аргументами p, 0, 2. Сам вызов записан как отдельная инструкция.

AST · строки 72–74

```
73 Вызывает __builtin_prefetch(p, 0, 2)
```

<a id="sym-92645"></a>

## trimd::neon::prefetch_t2

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Polyfill.h, строка 76 · function

```
void trimd::neon::prefetch_t2(const T * p)
```

Передаёт управление __builtin_prefetch с аргументами p, 0, 1. Сам вызов записан как отдельная инструкция.

AST · строки 76–78

```
77 Вызывает __builtin_prefetch(p, 0, 1)
```

<a id="sym-92646"></a>

## trimd::neon::prefetch_nta

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Polyfill.h, строка 80 · function

```
void trimd::neon::prefetch_nta(const T * p)
```

Передаёт управление __builtin_prefetch с аргументами p, 0, 0. Сам вызов записан как отдельная инструкция.

AST · строки 80–82

```
81 Вызывает __builtin_prefetch(p, 0, 0)
```

<a id="sym-92647"></a>

## trimd::sse::F128::F128

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 20 · function

```
trimd::sse::F128::F128()
```

AST · строки 20–22

```
20 Инициализирует — : data{_mm_setzero_ps()}
21 Пустое тело функции.
```

<a id="sym-92648"></a>

## trimd::sse::F128::F128

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 24 · function

```
trimd::sse::F128::F128(__m128 value)
```

AST · строки 24–26

```
24 Инициализирует — : data{value}
25 Пустое тело функции.
```

<a id="sym-92649"></a>

## trimd::sse::F128::F128

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 28 · function

```
trimd::sse::F128::F128(float value)
```

AST · строки 28–30

```
28 Инициализирует — : F128{_mm_set1_ps(value)}
29 Пустое тело функции.
```

<a id="sym-92650"></a>

## trimd::sse::F128::F128

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 32 · function

```
trimd::sse::F128::F128(float v1,float v2,float v3,float v4)
```

AST · строки 32–34

```
32 Инициализирует — : data{_mm_set_ps(v4, v3, v2, v1)}
33 Пустое тело функции.
```

<a id="sym-92651"></a>

## trimd::sse::F128::fromAlignedSource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 36 · function

```
F128 trimd::sse::F128::fromAlignedSource(const float * source)
```

AST · строки 36–38

```
37 Возвращает F128{_mm_load_ps(source)}
```

<a id="sym-92652"></a>

## trimd::sse::F128::fromUnalignedSource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 40 · function

```
F128 trimd::sse::F128::fromUnalignedSource(const float * source)
```

AST · строки 40–42

```
41 Возвращает F128{_mm_loadu_ps(source)}
```

<a id="sym-92653"></a>

## trimd::sse::F128::loadSingleValue

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 44 · function

```
F128 trimd::sse::F128::loadSingleValue(const float * source)
```

AST · строки 44–46

```
45 Возвращает F128{_mm_load_ss(source)}
```

<a id="sym-92654"></a>

## trimd::sse::F128::fromAlignedSource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 49 · prototype

```
F128 trimd::sse::F128::fromAlignedSource(const std::uint16_t * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-92655"></a>

## trimd::sse::F128::fromUnalignedSource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 50 · prototype

```
F128 trimd::sse::F128::fromUnalignedSource(const std::uint16_t * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-92656"></a>

## trimd::sse::F128::loadSingleValue

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 51 · prototype

```
F128 trimd::sse::F128::loadSingleValue(const std::uint16_t * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-92657"></a>

## trimd::sse::F128::prefetchT0

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 55 · function

```
void trimd::sse::F128::prefetchT0(const T * source)
```

AST · строки 55–64

```
56 Ветка препроцессора — #if defined(__clang__) || defined(__GNUC__)
57   Операция — #pragma GCC diagnostic push
58   Операция — #pragma GCC diagnostic ignored "-Wold-style-cast"
60 Вызывает _mm_prefetch(reinterpret_cast<const char*>(source), _MM_HINT_T0)
61 Ветка препроцессора — #if defined(__clang__) || defined(__GNUC__)
62   Операция — #pragma GCC diagnostic pop
```

<a id="sym-92658"></a>

## trimd::sse::F128::prefetchT1

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 67 · function

```
void trimd::sse::F128::prefetchT1(const T * source)
```

AST · строки 67–76

```
68 Ветка препроцессора — #if defined(__clang__) || defined(__GNUC__)
69   Операция — #pragma GCC diagnostic push
70   Операция — #pragma GCC diagnostic ignored "-Wold-style-cast"
72 Вызывает _mm_prefetch(reinterpret_cast<const char*>(source), _MM_HINT_T1)
73 Ветка препроцессора — #if defined(__clang__) || defined(__GNUC__)
74   Операция — #pragma GCC diagnostic pop
```

<a id="sym-92659"></a>

## trimd::sse::F128::prefetchT2

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 79 · function

```
void trimd::sse::F128::prefetchT2(const T * source)
```

AST · строки 79–88

```
80 Ветка препроцессора — #if defined(__clang__) || defined(__GNUC__)
81   Операция — #pragma GCC diagnostic push
82   Операция — #pragma GCC diagnostic ignored "-Wold-style-cast"
84 Вызывает _mm_prefetch(reinterpret_cast<const char*>(source), _MM_HINT_T2)
85 Ветка препроцессора — #if defined(__clang__) || defined(__GNUC__)
86   Операция — #pragma GCC diagnostic pop
```

<a id="sym-92660"></a>

## trimd::sse::F128::prefetchNTA

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 91 · function

```
void trimd::sse::F128::prefetchNTA(const T * source)
```

AST · строки 91–100

```
92 Ветка препроцессора — #if defined(__clang__) || defined(__GNUC__)
93   Операция — #pragma GCC diagnostic push
94   Операция — #pragma GCC diagnostic ignored "-Wold-style-cast"
96 Вызывает _mm_prefetch(reinterpret_cast<const char*>(source), _MM_HINT_NTA)
97 Ветка препроцессора — #if defined(__clang__) || defined(__GNUC__)
98   Операция — #pragma GCC diagnostic pop
```

<a id="sym-92661"></a>

## trimd::sse::F128::alignedLoad

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 102 · function

```
void trimd::sse::F128::alignedLoad(const float * source)
```

AST · строки 102–104

```
103 Записывает в data значение _mm_load_ps(source)
```

<a id="sym-92662"></a>

## trimd::sse::F128::unalignedLoad

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 106 · function

```
void trimd::sse::F128::unalignedLoad(const float * source)
```

AST · строки 106–108

```
107 Записывает в data значение _mm_loadu_ps(source)
```

<a id="sym-92663"></a>

## trimd::sse::F128::alignedStore

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 110 · function

```
void trimd::sse::F128::alignedStore(float * dest) const
```

Передаёт управление _mm_store_ps с аргументами dest, data. Сам вызов записан как отдельная инструкция.

AST · строки 110–112

```
111 Вызывает _mm_store_ps(dest, data)
```

<a id="sym-92664"></a>

## trimd::sse::F128::unalignedStore

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 114 · function

```
void trimd::sse::F128::unalignedStore(float * dest) const
```

Передаёт управление _mm_storeu_ps с аргументами dest, data. Сам вызов записан как отдельная инструкция.

AST · строки 114–116

```
115 Вызывает _mm_storeu_ps(dest, data)
```

<a id="sym-92665"></a>

## trimd::sse::F128::alignedLoad

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 119 · prototype

```
void trimd::sse::F128::alignedLoad(const std::uint16_t * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-92666"></a>

## trimd::sse::F128::unalignedLoad

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 120 · prototype

```
void trimd::sse::F128::unalignedLoad(const std::uint16_t * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-92667"></a>

## trimd::sse::F128::alignedStore

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 121 · prototype

```
void trimd::sse::F128::alignedStore(std::uint16_t * dest) const
```

Реализация для этой записи пока не установлена.

<a id="sym-92668"></a>

## trimd::sse::F128::unalignedStore

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 122 · prototype

```
void trimd::sse::F128::unalignedStore(std::uint16_t * dest) const
```

Реализация для этой записи пока не установлена.

<a id="sym-92669"></a>

## trimd::sse::F128::sum

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 125 · function

```
float trimd::sse::F128::sum() const
```

AST · строки 125–131

```
126 Объявляет — __m128 temp = _mm_movehdup_ps(data);
127 Объявляет — __m128 result = _mm_add_ps(data, temp);
128 Записывает в temp значение _mm_movehl_ps(temp, result)
129 Записывает в result значение _mm_add_ss(result, temp)
130 Возвращает _mm_cvtss_f32(result)
```

<a id="sym-92670"></a>

## trimd::sse::F128::operator +=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 133 · function

```
F128 & trimd::sse::F128::operator +=(const F128 & rhs)
```

Границы Ctags · строки 133–136

```
134 Записывает в data значение _mm_add_ps(data, rhs.data)
135 Возвращает *this
```

<a id="sym-92671"></a>

## trimd::sse::F128::operator -=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 138 · function

```
F128 & trimd::sse::F128::operator -=(const F128 & rhs)
```

Границы Ctags · строки 138–141

```
139 Записывает в data значение _mm_sub_ps(data, rhs.data)
140 Возвращает *this
```

<a id="sym-92672"></a>

## trimd::sse::F128::operator *=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 143 · function

```
F128 & trimd::sse::F128::operator *=(const F128 & rhs)
```

Границы Ctags · строки 143–146

```
144 Записывает в data значение _mm_mul_ps(data, rhs.data)
145 Возвращает *this
```

<a id="sym-92673"></a>

## trimd::sse::F128::operator /=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 148 · function

```
F128 & trimd::sse::F128::operator /=(const F128 & rhs)
```

Границы Ctags · строки 148–151

```
149 Записывает в data значение _mm_div_ps(data, rhs.data)
150 Возвращает *this
```

<a id="sym-92674"></a>

## trimd::sse::F128::operator &=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 153 · function

```
F128 & trimd::sse::F128::operator &=(const F128 & rhs)
```

Границы Ctags · строки 153–156

```
154 Записывает в data значение _mm_and_ps(data, rhs.data)
155 Возвращает *this
```

<a id="sym-92675"></a>

## trimd::sse::F128::operator |=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 158 · function

```
F128 & trimd::sse::F128::operator |=(const F128 & rhs)
```

Границы Ctags · строки 158–161

```
159 Записывает в data значение _mm_or_ps(data, rhs.data)
160 Возвращает *this
```

<a id="sym-92676"></a>

## trimd::sse::F128::operator ^=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 163 · function

```
F128 & trimd::sse::F128::operator ^=(const F128 & rhs)
```

Границы Ctags · строки 163–166

```
164 Записывает в data значение _mm_xor_ps(data, rhs.data)
165 Возвращает *this
```

<a id="sym-92677"></a>

## trimd::sse::F128::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 168 · function

```
std::size_t trimd::sse::F128::size()
```

AST · строки 168–170

```
169 Возвращает sizeof(decltype(data)) / sizeof(float)
```

<a id="sym-92678"></a>

## trimd::sse::F128::alignment

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 172 · function

```
std::size_t trimd::sse::F128::alignment()
```

AST · строки 172–174

```
173 Возвращает alignof(decltype(data))
```

<a id="sym-92679"></a>

## trimd::sse::F128::fromAlignedSource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 179 · function

```
TRIMD_TARGET_F16C F128 trimd::sse::F128::fromAlignedSource(const std::uint16_t * source)
```

AST · строки 179–181

```
180 Возвращает F128{_mm_cvtph_ps(_mm_loadl_epi64(reinterpret_cast<const __m128i*>(source)))}
```

<a id="sym-92680"></a>

## trimd::sse::F128::fromUnalignedSource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 183 · function

```
TRIMD_TARGET_F16C F128 trimd::sse::F128::fromUnalignedSource(const std::uint16_t * source)
```

AST · строки 183–185

```
184 Возвращает F128{_mm_cvtph_ps(_mm_loadu_si64(reinterpret_cast<const __m128i*>(source)))}
```

<a id="sym-92681"></a>

## trimd::sse::F128::loadSingleValue

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 187 · function

```
TRIMD_TARGET_F16C F128 trimd::sse::F128::loadSingleValue(const std::uint16_t * source)
```

AST · строки 187–189

```
188 Возвращает F128{_mm_cvtph_ps(_mm_loadu_si16(source))}
```

<a id="sym-92682"></a>

## trimd::sse::F128::alignedLoad

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 191 · function

```
TRIMD_TARGET_F16C void trimd::sse::F128::alignedLoad(const std::uint16_t * source)
```

AST · строки 191–193

```
192 Записывает в data значение _mm_cvtph_ps(_mm_loadl_epi64(reinterpret_cast<const __m128i*>(source)))
```

<a id="sym-92683"></a>

## trimd::sse::F128::unalignedLoad

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 195 · function

```
TRIMD_TARGET_F16C void trimd::sse::F128::unalignedLoad(const std::uint16_t * source)
```

AST · строки 195–197

```
196 Записывает в data значение _mm_cvtph_ps(_mm_loadu_si64(reinterpret_cast<const __m128i*>(source)))
```

<a id="sym-92684"></a>

## trimd::sse::F128::alignedStore

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 199 · function

```
TRIMD_TARGET_F16C void trimd::sse::F128::alignedStore(std::uint16_t * dest) const
```

AST · строки 199–211

```
200 Ветка препроцессора — #if defined(__clang__) || defined(__GNUC__)
201   Операция — #pragma GCC diagnostic push
202   Операция — #pragma GCC diagnostic ignored "-Wold-style-cast"
203   Ветка препроцессора — #if !defined(__clang__)
204     Операция — #pragma GCC diagnostic ignored "-Wuseless-cast"
207 Вызывает _mm_storel_epi64(reinterpret_cast<__m128i*>(dest), _mm_cvtps_ph(data, _MM_FROUND_CUR_DIRECTION))
208 Ветка препроцессора — #if defined(__clang__) || defined(__GNUC__)
209   Операция — #pragma GCC diagnostic pop
```

<a id="sym-92685"></a>

## trimd::sse::F128::unalignedStore

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 213 · function

```
TRIMD_TARGET_F16C void trimd::sse::F128::unalignedStore(std::uint16_t * dest) const
```

AST · строки 213–225

```
214 Ветка препроцессора — #if defined(__clang__) || defined(__GNUC__)
215   Операция — #pragma GCC diagnostic push
216   Операция — #pragma GCC diagnostic ignored "-Wold-style-cast"
217   Ветка препроцессора — #if !defined(__clang__)
218     Операция — #pragma GCC diagnostic ignored "-Wuseless-cast"
221 Вызывает _mm_storeu_si64(reinterpret_cast<__m128i*>(dest), _mm_cvtps_ph(data, _MM_FROUND_CUR_DIRECTION))
222 Ветка препроцессора — #if defined(__clang__) || defined(__GNUC__)
223   Операция — #pragma GCC diagnostic pop
```

<a id="sym-92686"></a>

## trimd::sse::operator ==

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 229 · function

```
F128 trimd::sse::operator ==(const F128 & lhs,const F128 & rhs)
```

AST · строки 229–231

```
230 Возвращает F128{_mm_cmpeq_ps(lhs.data, rhs.data)}
```

<a id="sym-92687"></a>

## trimd::sse::operator !=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 233 · function

```
F128 trimd::sse::operator !=(const F128 & lhs,const F128 & rhs)
```

AST · строки 233–235

```
234 Возвращает F128{_mm_cmpneq_ps(lhs.data, rhs.data)}
```

<a id="sym-92688"></a>

## trimd::sse::operator <

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 237 · function

```
F128 trimd::sse::operator <(const F128 & lhs,const F128 & rhs)
```

AST · строки 237–239

```
238 Возвращает F128{_mm_cmplt_ps(lhs.data, rhs.data)}
```

<a id="sym-92689"></a>

## trimd::sse::operator <=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 241 · function

```
F128 trimd::sse::operator <=(const F128 & lhs,const F128 & rhs)
```

AST · строки 241–243

```
242 Возвращает F128{_mm_cmple_ps(lhs.data, rhs.data)}
```

<a id="sym-92690"></a>

## trimd::sse::operator >

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 245 · function

```
F128 trimd::sse::operator >(const F128 & lhs,const F128 & rhs)
```

AST · строки 245–247

```
246 Возвращает F128{_mm_cmpgt_ps(lhs.data, rhs.data)}
```

<a id="sym-92691"></a>

## trimd::sse::operator >=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 249 · function

```
F128 trimd::sse::operator >=(const F128 & lhs,const F128 & rhs)
```

AST · строки 249–251

```
250 Возвращает F128{_mm_cmpge_ps(lhs.data, rhs.data)}
```

<a id="sym-92692"></a>

## trimd::sse::operator +

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 253 · function

```
F128 trimd::sse::operator +(const F128 & lhs,const F128 & rhs)
```

AST · строки 253–255

```
254 Возвращает F128(lhs) += rhs
```

<a id="sym-92693"></a>

## trimd::sse::operator -

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 257 · function

```
F128 trimd::sse::operator -(const F128 & lhs,const F128 & rhs)
```

AST · строки 257–259

```
258 Возвращает F128(lhs) -= rhs
```

<a id="sym-92694"></a>

## trimd::sse::operator *

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 261 · function

```
F128 trimd::sse::operator *(const F128 & lhs,const F128 & rhs)
```

AST · строки 261–263

```
262 Возвращает F128(lhs) *= rhs
```

<a id="sym-92695"></a>

## trimd::sse::operator /

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 265 · function

```
F128 trimd::sse::operator /(const F128 & lhs,const F128 & rhs)
```

AST · строки 265–267

```
266 Возвращает F128(lhs) /= rhs
```

<a id="sym-92696"></a>

## trimd::sse::operator &

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 269 · function

```
F128 trimd::sse::operator &(const F128 & lhs,const F128 & rhs)
```

AST · строки 269–271

```
270 Возвращает F128(lhs) &= rhs
```

<a id="sym-92697"></a>

## trimd::sse::operator |

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 273 · function

```
F128 trimd::sse::operator |(const F128 & lhs,const F128 & rhs)
```

AST · строки 273–275

```
274 Возвращает F128(lhs) |= rhs
```

<a id="sym-92698"></a>

## trimd::sse::operator ^

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 277 · function

```
F128 trimd::sse::operator ^(const F128 & lhs,const F128 & rhs)
```

AST · строки 277–279

```
278 Возвращает F128(lhs) ^= rhs
```

<a id="sym-92699"></a>

## trimd::sse::operator ~

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 281 · function

```
F128 trimd::sse::operator ~(const F128 & rhs)
```

AST · строки 281–285

```
282 Объявляет — static const auto ones = static_cast<int>(0xFFFFFFFF);
283 Объявляет — F128 result{_mm_castsi128_ps(_mm_set1_epi32(ones))};
284 Возвращает (result ^= rhs)
```

<a id="sym-92700"></a>

## trimd::sse::transpose

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 287 · function

```
void trimd::sse::transpose(F128 & row0,F128 & row1,F128 & row2,F128 & row3)
```

Передаёт управление _MM_TRANSPOSE4_PS с аргументами row0.data, row1.data, row2.data, row3.data. Сам вызов записан как отдельная инструкция.

AST · строки 287–289

```
288 Вызывает _MM_TRANSPOSE4_PS(row0.data, row1.data, row2.data, row3.data)
```

<a id="sym-92701"></a>

## trimd::sse::abs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 291 · function

```
F128 trimd::sse::abs(const F128 & rhs)
```

AST · строки 291–294

```
292 Объявляет — const __m128 ABSMASK = _mm_castsi128_ps(_mm_set1_epi32(~(1 << 31)));
293 Возвращает F128{_mm_and_ps(ABSMASK, rhs.data)}
```

<a id="sym-92702"></a>

## trimd::sse::andnot

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 296 · function

```
F128 trimd::sse::andnot(const F128 & lhs,const F128 & rhs)
```

AST · строки 296–298

```
297 Возвращает F128{_mm_andnot_ps(lhs.data, rhs.data)}
```

<a id="sym-92703"></a>

## trimd::sse::rsqrt

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/SSE.h, строка 300 · function

```
F128 trimd::sse::rsqrt(const F128 & rhs)
```

AST · строки 300–310

```
301 Ветка препроцессора — #ifndef TRIMD_ENABLE_FAST_INVERSE_SQRT
302   Возвращает F128{_mm_rsqrt_ps(rhs.data)}
303   Ветка препроцессора — #else
304     Объявляет — const __m128i shifted = _mm_srli_epi32(_mm_castps_si128(rhs.data), 1);
305     Объявляет — const __m128i subtracted = _mm_sub_epi32(_mm_set1_epi32(0x5f1ffff9), shifted);
306     Объявляет — F128 result{_mm_castsi128_ps(subtracted)};
307     Обновляет result операцией *= с F128{0.703952253f} * (F128{2.38924456f} - rhs * result * result)
308     Возвращает result
```

<a id="sym-92704"></a>

## trimd::scalar::T128::T128

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 32 · function

```
trimd::scalar::T128::T128()
```

AST · строки 32–34

```
32 Инициализирует — : data{}
33 Пустое тело функции.
```

<a id="sym-92705"></a>

## trimd::scalar::T128::T128

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 36 · function

```
trimd::scalar::T128::T128(value_type v1,value_type v2,value_type v3,value_type v4)
```

AST · строки 36–38

```
36 Инициализирует — : data({v1, v2, v3, v4})
37 Пустое тело функции.
```

<a id="sym-92706"></a>

## trimd::scalar::T128::T128

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 40 · function

```
trimd::scalar::T128::T128(value_type value)
```

AST · строки 40–42

```
40 Инициализирует — : T128(value, value, value, value)
41 Пустое тело функции.
```

<a id="sym-92707"></a>

## trimd::scalar::T128::fromAlignedSource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 44 · function

```
T128 trimd::scalar::T128::fromAlignedSource(const value_type * source)
```

AST · строки 44–46

```
45 Возвращает T128{source[0], source[1], source[2], source[3]}
```

<a id="sym-92708"></a>

## trimd::scalar::T128::fromUnalignedSource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 48 · function

```
T128 trimd::scalar::T128::fromUnalignedSource(const value_type * source)
```

Возвращает результат T128::fromAlignedSource с аргументами source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–50

```
49 Возвращает T128::fromAlignedSource(source)
```

<a id="sym-92709"></a>

## trimd::scalar::T128::loadSingleValue

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 52 · function

```
T128 trimd::scalar::T128::loadSingleValue(const value_type * source)
```

AST · строки 52–54

```
53 Возвращает T128{source[0], value_type{}, value_type{}, value_type{}}
```

<a id="sym-92710"></a>

## trimd::scalar::T128::prefetchT0

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 57 · function

```
void trimd::scalar::T128::prefetchT0(const U *)
```

AST · строки 57–59

```
57 Пустое тело функции.
```

<a id="sym-92711"></a>

## trimd::scalar::T128::prefetchT1

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 62 · function

```
void trimd::scalar::T128::prefetchT1(const U *)
```

AST · строки 62–64

```
62 Пустое тело функции.
```

<a id="sym-92712"></a>

## trimd::scalar::T128::prefetchT2

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 67 · function

```
void trimd::scalar::T128::prefetchT2(const U *)
```

AST · строки 67–69

```
67 Пустое тело функции.
```

<a id="sym-92713"></a>

## trimd::scalar::T128::prefetchNTA

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 72 · function

```
void trimd::scalar::T128::prefetchNTA(const U *)
```

AST · строки 72–74

```
72 Пустое тело функции.
```

<a id="sym-92714"></a>

## trimd::scalar::T128::alignedLoad

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 76 · function

```
void trimd::scalar::T128::alignedLoad(const value_type * source)
```

AST · строки 76–81

```
77 Записывает в data[0] значение source[0]
78 Записывает в data[1] значение source[1]
79 Записывает в data[2] значение source[2]
80 Записывает в data[3] значение source[3]
```

<a id="sym-92715"></a>

## trimd::scalar::T128::unalignedLoad

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 83 · function

```
void trimd::scalar::T128::unalignedLoad(const value_type * source)
```

Передаёт управление alignedLoad с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 83–85

```
84 Вызывает alignedLoad(source)
```

<a id="sym-92716"></a>

## trimd::scalar::T128::alignedStore

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 87 · function

```
void trimd::scalar::T128::alignedStore(value_type * dest) const
```

AST · строки 87–92

```
88 Записывает в dest[0] значение data[0]
89 Записывает в dest[1] значение data[1]
90 Записывает в dest[2] значение data[2]
91 Записывает в dest[3] значение data[3]
```

<a id="sym-92717"></a>

## trimd::scalar::T128::unalignedStore

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 94 · function

```
void trimd::scalar::T128::unalignedStore(value_type * dest) const
```

Передаёт управление alignedStore с аргументами dest. Сам вызов записан как отдельная инструкция.

AST · строки 94–96

```
95 Вызывает alignedStore(dest)
```

<a id="sym-92718"></a>

## trimd::scalar::T128::sum

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 98 · function

```
value_type trimd::scalar::T128::sum() const
```

AST · строки 98–100

```
99 Возвращает data[0] + data[1] + data[2] + data[3]
```

<a id="sym-92719"></a>

## trimd::scalar::T128::operator +=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 102 · function

```
T128 & trimd::scalar::T128::operator +=(const T128 & rhs)
```

Границы Ctags · строки 102–108

```
103 Обновляет data[0] операцией += с rhs.data[0]
104 Обновляет data[1] операцией += с rhs.data[1]
105 Обновляет data[2] операцией += с rhs.data[2]
106 Обновляет data[3] операцией += с rhs.data[3]
107 Возвращает *this
```

<a id="sym-92720"></a>

## trimd::scalar::T128::operator -=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 110 · function

```
T128 & trimd::scalar::T128::operator -=(const T128 & rhs)
```

Границы Ctags · строки 110–116

```
111 Обновляет data[0] операцией -= с rhs.data[0]
112 Обновляет data[1] операцией -= с rhs.data[1]
113 Обновляет data[2] операцией -= с rhs.data[2]
114 Обновляет data[3] операцией -= с rhs.data[3]
115 Возвращает *this
```

<a id="sym-92721"></a>

## trimd::scalar::T128::operator *=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 118 · function

```
T128 & trimd::scalar::T128::operator *=(const T128 & rhs)
```

Границы Ctags · строки 118–124

```
119 Обновляет data[0] операцией *= с rhs.data[0]
120 Обновляет data[1] операцией *= с rhs.data[1]
121 Обновляет data[2] операцией *= с rhs.data[2]
122 Обновляет data[3] операцией *= с rhs.data[3]
123 Возвращает *this
```

<a id="sym-92722"></a>

## trimd::scalar::T128::operator /=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 126 · function

```
T128 & trimd::scalar::T128::operator /=(const T128 & rhs)
```

Границы Ctags · строки 126–132

```
127 Обновляет data[0] операцией /= с rhs.data[0]
128 Обновляет data[1] операцией /= с rhs.data[1]
129 Обновляет data[2] операцией /= с rhs.data[2]
130 Обновляет data[3] операцией /= с rhs.data[3]
131 Возвращает *this
```

<a id="sym-92723"></a>

## trimd::scalar::T128::operator &=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 134 · function

```
T128 & trimd::scalar::T128::operator &=(const T128 & rhs)
```

Границы Ctags · строки 134–140

```
135 Записывает в data[0] значение bitcast<value_type>(bitcast<std::uint32_t>(data[0]) & bitcast<std::uint32_t>(rhs.data[0]))
136 Записывает в data[1] значение bitcast<value_type>(bitcast<std::uint32_t>(data[1]) & bitcast<std::uint32_t>(rhs.data[1]))
137 Записывает в data[2] значение bitcast<value_type>(bitcast<std::uint32_t>(data[2]) & bitcast<std::uint32_t>(rhs.data[2]))
138 Записывает в data[3] значение bitcast<value_type>(bitcast<std::uint32_t>(data[3]) & bitcast<std::uint32_t>(rhs.data[3]))
139 Возвращает *this
```

<a id="sym-92724"></a>

## trimd::scalar::T128::operator |=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 142 · function

```
T128 & trimd::scalar::T128::operator |=(const T128 & rhs)
```

Границы Ctags · строки 142–148

```
143 Записывает в data[0] значение bitcast<value_type>(bitcast<std::uint32_t>(data[0]) | bitcast<std::uint32_t>(rhs.data[0]))
144 Записывает в data[1] значение bitcast<value_type>(bitcast<std::uint32_t>(data[1]) | bitcast<std::uint32_t>(rhs.data[1]))
145 Записывает в data[2] значение bitcast<value_type>(bitcast<std::uint32_t>(data[2]) | bitcast<std::uint32_t>(rhs.data[2]))
146 Записывает в data[3] значение bitcast<value_type>(bitcast<std::uint32_t>(data[3]) | bitcast<std::uint32_t>(rhs.data[3]))
147 Возвращает *this
```

<a id="sym-92725"></a>

## trimd::scalar::T128::operator ^=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 150 · function

```
T128 & trimd::scalar::T128::operator ^=(const T128 & rhs)
```

Границы Ctags · строки 150–156

```
151 Записывает в data[0] значение bitcast<value_type>(bitcast<std::uint32_t>(data[0]) ^ bitcast<std::uint32_t>(rhs.data[0]))
152 Записывает в data[1] значение bitcast<value_type>(bitcast<std::uint32_t>(data[1]) ^ bitcast<std::uint32_t>(rhs.data[1]))
153 Записывает в data[2] значение bitcast<value_type>(bitcast<std::uint32_t>(data[2]) ^ bitcast<std::uint32_t>(rhs.data[2]))
154 Записывает в data[3] значение bitcast<value_type>(bitcast<std::uint32_t>(data[3]) ^ bitcast<std::uint32_t>(rhs.data[3]))
155 Возвращает *this
```

<a id="sym-92726"></a>

## trimd::scalar::T128::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 158 · function

```
std::size_t trimd::scalar::T128::size()
```

AST · строки 158–160

```
159 Возвращает sizeof(decltype(data)) / sizeof(value_type)
```

<a id="sym-92727"></a>

## trimd::scalar::T128::alignment

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 162 · function

```
std::size_t trimd::scalar::T128::alignment()
```

AST · строки 162–168

```
163 Ветка препроцессора — #if defined(__arm__) || defined(__aarch64__) || defined(_M_ARM) || defined(_M_ARM64)
164   Возвращает std::alignment_of<std::max_align_t>::value
165   Ветка препроцессора — #else
166     Возвращает sizeof(decltype(data))
```

<a id="sym-92728"></a>

## trimd::scalar::operator ==

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 172 · function

```
T128<T> trimd::scalar::operator ==(const T128<T> & lhs,const T128<T> & rhs)
```

AST · строки 172–177

```
173 Возвращает T128<T>{bitcast<T>(static_cast<std::uint32_t>(-(lhs.data[0] == rhs.data[0]))), bitcast<T>(static_cast<std::uint32_t>(-(lhs.data[1] == rhs.data[1]))), bitcast<T>(static_cast<std::uint32_t>(-(lhs.data[2] == rhs.data[2]))), bitcast<T>(static_cast<std::uint32_t>(-(lhs.data[3] == rhs.data[3])))}
```

<a id="sym-92729"></a>

## trimd::scalar::operator !=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 180 · function

```
T128<T> trimd::scalar::operator !=(const T128<T> & lhs,const T128<T> & rhs)
```

AST · строки 180–185

```
181 Возвращает T128<T>{bitcast<T>(static_cast<std::uint32_t>(-(lhs.data[0] != rhs.data[0]))), bitcast<T>(static_cast<std::uint32_t>(-(lhs.data[1] != rhs.data[1]))), bitcast<T>(static_cast<std::uint32_t>(-(lhs.data[2] != rhs.data[2]))), bitcast<T>(static_cast<std::uint32_t>(-(lhs.data[3] != rhs.data[3])))}
```

<a id="sym-92730"></a>

## trimd::scalar::operator <

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 188 · function

```
T128<T> trimd::scalar::operator <(const T128<T> & lhs,const T128<T> & rhs)
```

AST · строки 188–193

```
189 Возвращает T128<T>{bitcast<T>(static_cast<std::uint32_t>(-(lhs.data[0] < rhs.data[0]))), bitcast<T>(static_cast<std::uint32_t>(-(lhs.data[1] < rhs.data[1]))), bitcast<T>(static_cast<std::uint32_t>(-(lhs.data[2] < rhs.data[2]))), bitcast<T>(static_cast<std::uint32_t>(-(lhs.data[3] < rhs.data[3])))}
```

<a id="sym-92731"></a>

## trimd::scalar::operator <=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 196 · function

```
T128<T> trimd::scalar::operator <=(const T128<T> & lhs,const T128<T> & rhs)
```

AST · строки 196–201

```
197 Возвращает T128<T>{bitcast<T>(static_cast<std::uint32_t>(-(lhs.data[0] <= rhs.data[0]))), bitcast<T>(static_cast<std::uint32_t>(-(lhs.data[1] <= rhs.data[1]))), bitcast<T>(static_cast<std::uint32_t>(-(lhs.data[2] <= rhs.data[2]))), bitcast<T>(static_cast<std::uint32_t>(-(lhs.data[3] <= rhs.data[3])))}
```

<a id="sym-92732"></a>

## trimd::scalar::operator >

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 204 · function

```
T128<T> trimd::scalar::operator >(const T128<T> & lhs,const T128<T> & rhs)
```

AST · строки 204–209

```
205 Возвращает T128<T>{bitcast<T>(static_cast<std::uint32_t>(-(lhs.data[0] > rhs.data[0]))), bitcast<T>(static_cast<std::uint32_t>(-(lhs.data[1] > rhs.data[1]))), bitcast<T>(static_cast<std::uint32_t>(-(lhs.data[2] > rhs.data[2]))), bitcast<T>(static_cast<std::uint32_t>(-(lhs.data[3] > rhs.data[3])))}
```

<a id="sym-92733"></a>

## trimd::scalar::operator >=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 212 · function

```
T128<T> trimd::scalar::operator >=(const T128<T> & lhs,const T128<T> & rhs)
```

AST · строки 212–217

```
213 Возвращает T128<T>{bitcast<T>(static_cast<std::uint32_t>(-(lhs.data[0] >= rhs.data[0]))), bitcast<T>(static_cast<std::uint32_t>(-(lhs.data[1] >= rhs.data[1]))), bitcast<T>(static_cast<std::uint32_t>(-(lhs.data[2] >= rhs.data[2]))), bitcast<T>(static_cast<std::uint32_t>(-(lhs.data[3] >= rhs.data[3])))}
```

<a id="sym-92734"></a>

## trimd::scalar::operator +

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 220 · function

```
T128<T> trimd::scalar::operator +(const T128<T> & lhs,const T128<T> & rhs)
```

AST · строки 220–222

```
221 Возвращает T128<T>(lhs) += rhs
```

<a id="sym-92735"></a>

## trimd::scalar::operator -

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 225 · function

```
T128<T> trimd::scalar::operator -(const T128<T> & lhs,const T128<T> & rhs)
```

AST · строки 225–227

```
226 Возвращает T128<T>(lhs) -= rhs
```

<a id="sym-92736"></a>

## trimd::scalar::operator *

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 230 · function

```
T128<T> trimd::scalar::operator *(const T128<T> & lhs,const T128<T> & rhs)
```

AST · строки 230–232

```
231 Возвращает T128<T>(lhs) *= rhs
```

<a id="sym-92737"></a>

## trimd::scalar::operator /

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 235 · function

```
T128<T> trimd::scalar::operator /(const T128<T> & lhs,const T128<T> & rhs)
```

AST · строки 235–237

```
236 Возвращает T128<T>(lhs) /= rhs
```

<a id="sym-92738"></a>

## trimd::scalar::operator &

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 240 · function

```
T128<T> trimd::scalar::operator &(const T128<T> & lhs,const T128<T> & rhs)
```

AST · строки 240–242

```
241 Возвращает T128<T>(lhs) &= rhs
```

<a id="sym-92739"></a>

## trimd::scalar::operator |

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 245 · function

```
T128<T> trimd::scalar::operator |(const T128<T> & lhs,const T128<T> & rhs)
```

AST · строки 245–247

```
246 Возвращает T128<T>(lhs) |= rhs
```

<a id="sym-92740"></a>

## trimd::scalar::operator ^

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 250 · function

```
T128<T> trimd::scalar::operator ^(const T128<T> & lhs,const T128<T> & rhs)
```

AST · строки 250–252

```
251 Возвращает T128<T>(lhs) ^= rhs
```

<a id="sym-92741"></a>

## trimd::scalar::operator ~

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 255 · function

```
T128<T> trimd::scalar::operator ~(const T128<T> & rhs)
```

AST · строки 255–260

```
256 Возвращает T128<T>(bitcast<T>(~bitcast<std::uint32_t>(rhs.data[0])), bitcast<T>(~bitcast<std::uint32_t>(rhs.data[1])), bitcast<T>(~bitcast<std::uint32_t>(rhs.data[2])), bitcast<T>(~bitcast<std::uint32_t>(rhs.data[3])))
```

<a id="sym-92742"></a>

## trimd::scalar::transpose

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 263 · function

```
void trimd::scalar::transpose(T128<T> & row0,T128<T> & row1,T128<T> & row2,T128<T> & row3)
```

AST · строки 263–272

```
264 Объявляет — T128<T> transposed0{row0.data[0], row1.data[0], row2.data[0], row3.data[0]};
265 Объявляет — T128<T> transposed1{row0.data[1], row1.data[1], row2.data[1], row3.data[1]};
266 Объявляет — T128<T> transposed2{row0.data[2], row1.data[2], row2.data[2], row3.data[2]};
267 Объявляет — T128<T> transposed3{row0.data[3], row1.data[3], row2.data[3], row3.data[3]};
268 Записывает в row0 значение transposed0
269 Записывает в row1 значение transposed1
270 Записывает в row2 значение transposed2
271 Записывает в row3 значение transposed3
```

<a id="sym-92743"></a>

## trimd::scalar::abs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 275 · function

```
T128<T> trimd::scalar::abs(const T128<T> & rhs)
```

AST · строки 275–277

```
276 Возвращает {std::abs(rhs.data[0]), std::abs(rhs.data[1]), std::abs(rhs.data[2]), std::abs(rhs.data[3])}
```

<a id="sym-92744"></a>

## trimd::scalar::andnot

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 280 · function

```
T128<T> trimd::scalar::andnot(const T128<T> & lhs,const T128<T> & rhs)
```

AST · строки 280–282

```
281 Возвращает ~lhs & rhs
```

<a id="sym-92745"></a>

## trimd::scalar::rsqrt

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Scalar.h, строка 285 · function

```
T128<T> trimd::scalar::rsqrt(const T128<T> & rhs)
```

AST · строки 285–306

```
286 Ветка препроцессора — #ifndef TRIMD_ENABLE_FAST_INVERSE_SQRT
287   Возвращает T128<T>{1.0f / std::sqrt(rhs.data[0]), 1.0f / std::sqrt(rhs.data[1]), 1.0f / std::sqrt(rhs.data[2]), 1.0f / std::sqrt(rhs.data[3])}
291   Ветка препроцессора — #else
292     Объявляет — std::uint32_t asInts[4];
293     Вызывает std::memcpy(asInts, rhs.data.data(), sizeof(asInts))
294     Записывает в asInts[0] значение 0x5f1ffff9 - (asInts[0] >> 1)
295     Записывает в asInts[1] значение 0x5f1ffff9 - (asInts[1] >> 1)
296     Записывает в asInts[2] значение 0x5f1ffff9 - (asInts[2] >> 1)
297     Записывает в asInts[3] значение 0x5f1ffff9 - (asInts[3] >> 1)
298     Объявляет — T128<T> result;
299     Вызывает std::memcpy(result.data.data(), asInts, sizeof(asInts))
300     Обновляет result.data[0] операцией *= с 0.703952253f * (2.38924456f - rhs.data[0] * result.data[0] * result.data[0])
301     Обновляет result.data[1] операцией *= с 0.703952253f * (2.38924456f - rhs.data[1] * result.data[1] * result.data[1])
302     Обновляет result.data[2] операцией *= с 0.703952253f * (2.38924456f - rhs.data[2] * result.data[2] * result.data[2])
303     Обновляет result.data[3] операцией *= с 0.703952253f * (2.38924456f - rhs.data[3] * result.data[3] * result.data[3])
304     Возвращает result
```

<a id="sym-92746"></a>

## trimd::bitcast

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trimd/Utils.h, строка 19 · function

```
FORCE_INLINE TTarget trimd::bitcast(TSource source)
```

AST · строки 19–24

```
20 Операция — static_assert(sizeof(TTarget) == sizeof(TSource), "Target and source must be of equal size.");
21 Объявляет — TTarget target;
22 Вызывает std::memcpy(&target, &source, sizeof(TSource))
23 Возвращает target
```

<a id="sym-92747"></a>

## trio::Readable::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/Concepts.h, строка 25 · prototype

```
std::size_t trio::Readable::read(char * destination,std::size_t size)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-92748"></a>

## trio::Readable::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/Concepts.h, строка 35 · prototype

```
std::size_t trio::Readable::read(Writable * destination,std::size_t size)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-92749"></a>

## trio::Readable::~Readable

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/Concepts.h, строка 38 · prototype

```
trio::Readable::~Readable()
```

[Разбор связанной реализации](symbols-0091.md#sym-90955)

<a id="sym-92750"></a>

## trio::Writable::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/Concepts.h, строка 52 · prototype

```
std::size_t trio::Writable::write(const char * source,std::size_t size)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-92751"></a>

## trio::Writable::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/Concepts.h, строка 62 · prototype

```
std::size_t trio::Writable::write(Readable * source,std::size_t size)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-92752"></a>

## trio::Writable::~Writable

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/Concepts.h, строка 65 · prototype

```
trio::Writable::~Writable()
```

[Разбор связанной реализации](symbols-0091.md#sym-90956)

<a id="sym-92753"></a>

## trio::Seekable::tell

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/Concepts.h, строка 75 · prototype

```
std::uint64_t trio::Seekable::tell()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-92754"></a>

## trio::Seekable::seek

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/Concepts.h, строка 81 · prototype

```
void trio::Seekable::seek(std::uint64_t position)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-92755"></a>

## trio::Seekable::~Seekable

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/Concepts.h, строка 84 · prototype

```
trio::Seekable::~Seekable()
```

[Разбор связанной реализации](symbols-0091.md#sym-90957)

<a id="sym-92756"></a>

## trio::Openable::open

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/Concepts.h, строка 92 · prototype

```
void trio::Openable::open()
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-92757"></a>

## trio::Openable::~Openable

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/Concepts.h, строка 95 · prototype

```
trio::Openable::~Openable()
```

[Разбор связанной реализации](symbols-0091.md#sym-90958)

<a id="sym-92758"></a>

## trio::Closeable::close

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/Concepts.h, строка 103 · prototype

```
void trio::Closeable::close()
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-92759"></a>

## trio::Closeable::~Closeable

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/Concepts.h, строка 106 · prototype

```
trio::Closeable::~Closeable()
```

[Разбор связанной реализации](symbols-0091.md#sym-90959)

<a id="sym-92760"></a>

## trio::Controllable::~Controllable

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/Concepts.h, строка 111 · prototype

```
trio::Controllable::~Controllable()
```

[Разбор связанной реализации](symbols-0091.md#sym-90960)

<a id="sym-92761"></a>

## trio::Bounded::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/Concepts.h, строка 121 · prototype

```
std::uint64_t trio::Bounded::size()
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-92762"></a>

## trio::Bounded::~Bounded

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/Concepts.h, строка 124 · prototype

```
trio::Bounded::~Bounded()
```

[Разбор связанной реализации](symbols-0091.md#sym-90961)

<a id="sym-92763"></a>

## trio::Buffered::flush

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/Concepts.h, строка 132 · prototype

```
void trio::Buffered::flush()
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-92764"></a>

## trio::Buffered::~Buffered

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/Concepts.h, строка 135 · prototype

```
trio::Buffered::~Buffered()
```

[Разбор связанной реализации](symbols-0091.md#sym-90962)

<a id="sym-92765"></a>

## trio::Resizable::resize

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/Concepts.h, строка 143 · prototype

```
void trio::Resizable::resize(std::uint64_t size)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-92766"></a>

## trio::Resizable::~Resizable

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/Concepts.h, строка 146 · prototype

```
trio::Resizable::~Resizable()
```

[Разбор связанной реализации](symbols-0091.md#sym-90963)

<a id="sym-92767"></a>

## trio::BoundedIOStream::~BoundedIOStream

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/Stream.h, строка 26 · prototype

```
trio::BoundedIOStream::~BoundedIOStream()
```

[Разбор связанной реализации](symbols-0091.md#sym-90964)

<a id="sym-92768"></a>

## trio::FileStream::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/streams/FileStream.h, строка 31 · prototype

```
FileStream * trio::FileStream::create(const char * path,AccessMode accessMode,OpenMode openMode,MemoryResource * memRes=nullptr)
```

[Разбор связанной реализации](symbols-0091.md#sym-90968)

Комментарий исходника

```
@brief Factory method for creation of a FileStream instance.
@param path
UTF-8 encoded path to file to be opened.
@param accessMode
Control whether the file is opened for reading or writing.
@param openMode
Control whether the file is opened in binary or textual mode.
@param memRes
The memory resource to be used for the allocation of the FileStream instance.
@note
If a custom memory resource is not given, a default allocation mechanism will be used.
@warning
User is responsible for releasing the returned pointer by calling destroy.
@see destroy
```

<a id="sym-92769"></a>

## trio::FileStream::destroy

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/streams/FileStream.h, строка 38 · prototype

```
void trio::FileStream::destroy(FileStream * instance)
```

[Разбор связанной реализации](symbols-0091.md#sym-90969)

Комментарий исходника

```
@brief Method for freeing a FileStream instance.
@param instance
Instance of FileStream to be freed.
@see create
```

<a id="sym-92770"></a>

## trio::FileStream::FileStream

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/streams/FileStream.h, строка 40 · prototype

```
trio::FileStream::FileStream()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-92771"></a>

## trio::FileStream::FileStream

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/streams/FileStream.h, строка 43 · prototype

```
trio::FileStream::FileStream(const FileStream &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-92772"></a>

## trio::FileStream::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/streams/FileStream.h, строка 44 · prototype

```
FileStream & trio::FileStream::operator =(const FileStream &)
```

Явное объявление · строки 44–44

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-92773"></a>

## trio::FileStream::FileStream

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/streams/FileStream.h, строка 46 · prototype

```
trio::FileStream::FileStream(FileStream &&)
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-92774"></a>

## trio::FileStream::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/streams/FileStream.h, строка 47 · prototype

```
FileStream & trio::FileStream::operator =(FileStream &&)
```

Явное объявление · строки 47–47

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-92775"></a>

## trio::MemoryMappedFileStream::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/streams/MemoryMappedFileStream.h, строка 31 · prototype

```
MemoryMappedFileStream * trio::MemoryMappedFileStream::create(const char * path,AccessMode accessMode,MemoryResource * memRes=nullptr)
```

[Разбор связанной реализации](symbols-0091.md#sym-90992)

Комментарий исходника

```
@brief Factory method for creation of a MemoryMappedFileStream instance.
@param path
UTF-8 encoded path to file to be opened.
@param accessMode
Control whether the file is opened for reading or writing.
@param memRes
The memory resource to be used for the allocation of the MemoryMappedFileStream instance.
@note
If a custom memory resource is not given, a default allocation mechanism will be used.
@warning
User is responsible for releasing the returned pointer by calling destroy.
@see destroy
```

<a id="sym-92776"></a>

## trio::MemoryMappedFileStream::destroy

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/streams/MemoryMappedFileStream.h, строка 38 · prototype

```
void trio::MemoryMappedFileStream::destroy(MemoryMappedFileStream * instance)
```

[Разбор связанной реализации](symbols-0091.md#sym-90993)

Комментарий исходника

```
@brief Method for freeing a MemoryMappedFileStream instance.
@param instance
Instance of MemoryMappedFileStream to be freed.
@see create
```

<a id="sym-92777"></a>

## trio::MemoryMappedFileStream::MemoryMappedFileStream

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/streams/MemoryMappedFileStream.h, строка 40 · prototype

```
trio::MemoryMappedFileStream::MemoryMappedFileStream()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-92778"></a>

## trio::MemoryMappedFileStream::MemoryMappedFileStream

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/streams/MemoryMappedFileStream.h, строка 43 · prototype

```
trio::MemoryMappedFileStream::MemoryMappedFileStream(const MemoryMappedFileStream &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-92779"></a>

## trio::MemoryMappedFileStream::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/streams/MemoryMappedFileStream.h, строка 44 · prototype

```
MemoryMappedFileStream & trio::MemoryMappedFileStream::operator =(const MemoryMappedFileStream &)
```

Явное объявление · строки 44–44

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-92780"></a>

## trio::MemoryMappedFileStream::MemoryMappedFileStream

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/streams/MemoryMappedFileStream.h, строка 46 · prototype

```
trio::MemoryMappedFileStream::MemoryMappedFileStream(MemoryMappedFileStream &&)
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-92781"></a>

## trio::MemoryMappedFileStream::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/streams/MemoryMappedFileStream.h, строка 47 · prototype

```
MemoryMappedFileStream & trio::MemoryMappedFileStream::operator =(MemoryMappedFileStream &&)
```

Явное объявление · строки 47–47

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-92782"></a>

## trio::MemoryStream::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/streams/MemoryStream.h, строка 27 · prototype

```
MemoryStream * trio::MemoryStream::create(MemoryResource * memRes=nullptr)
```

[Разбор связанной реализации](symbols-0092.md#sym-91136)

Комментарий исходника

```
@brief Factory method for creation of a MemoryStream instance.
@param memRes
The memory resource to be used for the allocation of the MemoryStream instance.
@note
If a custom memory resource is not given, a default allocation mechanism will be used.
@warning
User is responsible for releasing the returned pointer by calling destroy.
@see destroy
```

<a id="sym-92783"></a>

## trio::MemoryStream::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/streams/MemoryStream.h, строка 40 · prototype

```
MemoryStream * trio::MemoryStream::create(std::size_t initialSize,MemoryResource * memRes=nullptr)
```

[Разбор связанной реализации](symbols-0092.md#sym-91137)

Комментарий исходника

```
@brief Factory method for creation of a MemoryStream instance.
@param initialSize
Initial size of the memory stream.
@param memRes
The memory resource to be used for the allocation of the MemoryStream instance.
@note
If a custom memory resource is not given, a default allocation mechanism will be used.
@warning
User is responsible for releasing the returned pointer by calling destroy.
@see destroy
```

<a id="sym-92784"></a>

## trio::MemoryStream::destroy

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/streams/MemoryStream.h, строка 47 · prototype

```
void trio::MemoryStream::destroy(MemoryStream * instance)
```

[Разбор связанной реализации](symbols-0092.md#sym-91138)

Комментарий исходника

```
@brief Method for freeing a MemoryStream instance.
@param instance
Instance of MemoryStream to be freed.
@see create
```

<a id="sym-92785"></a>

## trio::MemoryStream::MemoryStream

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/streams/MemoryStream.h, строка 49 · prototype

```
trio::MemoryStream::MemoryStream()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-92786"></a>

## trio::MemoryStream::MemoryStream

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/streams/MemoryStream.h, строка 52 · prototype

```
trio::MemoryStream::MemoryStream(const MemoryStream &)
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-92787"></a>

## trio::MemoryStream::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/streams/MemoryStream.h, строка 53 · prototype

```
MemoryStream & trio::MemoryStream::operator =(const MemoryStream &)
```

Явное объявление · строки 53–53

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-92788"></a>

## trio::MemoryStream::MemoryStream

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/streams/MemoryStream.h, строка 55 · prototype

```
trio::MemoryStream::MemoryStream(MemoryStream &&)
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-92789"></a>

## trio::MemoryStream::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/streams/MemoryStream.h, строка 56 · prototype

```
MemoryStream & trio::MemoryStream::operator =(MemoryStream &&)
```

Явное объявление · строки 56–56

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-92790"></a>

## trio::StreamScope::StreamScope

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/utils/StreamScope.h, строка 13 · function

```
trio::StreamScope::StreamScope(Controllable * stream_)
```

AST · строки 13–16

```
13 Инициализирует — : stream{stream_}
15 Вызывает stream->open()
```

<a id="sym-92791"></a>

## trio::StreamScope::~StreamScope

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/utils/StreamScope.h, строка 18 · function

```
trio::StreamScope::~StreamScope()
```

AST · строки 18–22

```
19 Если (stream != nullptr)
20   Вызывает stream->close()
```

<a id="sym-92792"></a>

## trio::StreamScope::StreamScope

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/utils/StreamScope.h, строка 24 · prototype

```
trio::StreamScope::StreamScope(const StreamScope &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-92793"></a>

## trio::StreamScope::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/utils/StreamScope.h, строка 25 · prototype

```
StreamScope & trio::StreamScope::operator =(const StreamScope &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-92794"></a>

## trio::StreamScope::StreamScope

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/utils/StreamScope.h, строка 27 · function

```
trio::StreamScope::StreamScope(StreamScope && rhs)
```

AST · строки 27–30

```
27 Инициализирует — : stream{nullptr}
29 Вызывает std::swap(stream, rhs.stream)
```

<a id="sym-92795"></a>

## trio::StreamScope::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/trio/utils/StreamScope.h, строка 32 · function

```
StreamScope & trio::StreamScope::operator =(StreamScope && rhs)
```

Границы Ctags · строки 32–35

```
33 Вызывает std::swap(stream, rhs.stream)
34 Возвращает *this
```

<a id="sym-92796"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/RigLogicLibTest.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogRigLogicLibTest)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-92797"></a>

## FRigLogicLibTestPrinter::OnTestStart

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/RigLogicLibTestSuite.cpp, строка 12 · function

```
void FRigLogicLibTestPrinter::OnTestStart(const::testing::TestInfo & InTestInfo)
```

AST · строки 12–15

```
14 Вызывает UE_LOGF(LogRigLogicLibTest, Verbose, "Test %ls.%ls Starting", *FString(InTestInfo.test_suite_name()), *FString(InTestInfo.name()))
```

<a id="sym-92798"></a>

## FRigLogicLibTestPrinter::OnTestPartResult

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/RigLogicLibTestSuite.cpp, строка 17 · function

```
void FRigLogicLibTestPrinter::OnTestPartResult(const::testing::TestPartResult & InTestPartResult)
```

AST · строки 17–27

```
19 Если (InTestPartResult.failed())
21   Вызывает UE_LOGF(LogRigLogicLibTest, Error, "FAILED in %ls:%d\n%ls", *FString(InTestPartResult.file_name()), InTestPartResult.line_number(), *FString(InTestPartResult.summary()))
23 Иначе
25   Вызывает UE_LOGF(LogRigLogicLibTest, Verbose, "Succeeded in %ls:%d\n%ls", *FString(InTestPartResult.file_name()), InTestPartResult.line_number(), *FString(InTestPartResult.summary()))
```

<a id="sym-92799"></a>

## FRigLogicLibTestPrinter::OnTestEnd

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/RigLogicLibTestSuite.cpp, строка 29 · function

```
void FRigLogicLibTestPrinter::OnTestEnd(const::testing::TestInfo & InTestInfo)
```

AST · строки 29–32

```
31 Вызывает UE_LOGF(LogRigLogicLibTest, Verbose, "Test %ls.%ls Ending", *FString(InTestInfo.test_suite_name()), *FString(InTestInfo.name()))
```

<a id="sym-92800"></a>

## FRigLogicLibTestSuite::GetTests

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/RigLogicLibTestSuite.cpp, строка 37 · function

```
IMPLEMENT_COMPLEX_AUTOMATION_TEST (FRigLogicLibTestSuite,"RigLogic.RigLogicLib",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)void FRigLogicLibTestSuite::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 37–50

```
39 Вызывает ::testing::InitGoogleTest()
41 Объявляет — const ::testing::UnitTest* Instance = ::testing::UnitTest::GetInstance();
42 Цикл — for (int32 TestSuiteIndex = 0; TestSuiteIndex < Instance->total_test_suite_count(); ++TestSuiteIndex)
44   Объявляет — const ::testing::TestSuite* TestSuite = Instance->GetTestSuite(TestSuiteIndex);
45   Объявляет — const FString TestCaseName = FString::Format(TEXT("{0}"), { TestSuite->name() });
46   Вызывает OutBeautifiedNames.Add(TestCaseName)
49 Записывает в OutTestCommands значение OutBeautifiedNames
```

<a id="sym-92801"></a>

## FRigLogicLibTestSuite::RunTest

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/RigLogicLibTestSuite.cpp, строка 52 · function

```
bool FRigLogicLibTestSuite::RunTest(const FString & Parameters)
```

AST · строки 52–68

```
54 Объявляет — ::testing::TestEventListeners& Listeners = ::testing::UnitTest::GetInstance()->listeners();
56 Объявляет — FRigLogicLibTestPrinter TestPrinter;
57 Вызывает Listeners.Append(&TestPrinter)
59 Объявляет — const FString Filter = FString::Format(TEXT("{0}*"), { Parameters });
60 Объявляет — const TArray<ANSICHAR> TestFilter{ TCHAR_TO_ANSI(*Filter), Filter.Len() + 1 };
61 Записывает в ::testing::GTEST_FLAG(filter) значение TestFilter.GetData()
63 Вызывает TestTrue("RigLogicLib Tests", RUN_ALL_TESTS() == 0)
65 Вызывает Listeners.Release(&TestPrinter)
67 Возвращает true
```

<a id="sym-92802"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 11 · function

```
av::TYPED_TEST(TestArrayView,DefaultCtor)
```

AST · строки 11–15

```
12 Объявляет — ArrayView<TypeParam> arr;
13 Вызывает EXPECT_EQ(arr.data(), nullptr)
14 Вызывает EXPECT_EQ(arr.size(), 0ul)
```

<a id="sym-92803"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 17 · function

```
av::TYPED_TEST(TestArrayView,NullCtor)
```

AST · строки 17–21

```
18 Объявляет — ArrayView<TypeParam> arr{nullptr, 0ul};
19 Вызывает EXPECT_EQ(arr.data(), nullptr)
20 Вызывает EXPECT_EQ(arr.size(), 0ul)
```

<a id="sym-92804"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 23 · function

```
av::TYPED_TEST(TestArrayView,CopyCtor)
```

AST · строки 23–35

```
24 Объявляет — auto src1 = this->template initArray<length>();
25 Объявляет — auto src2 = this->template initArray<length>();
27 Объявляет — ArrayView<TypeParam> arr1(src1);
28 Объявляет — ArrayView<TypeParam> arr2(src2);
30 Объявляет — ArrayView<TypeParam> arr3(arr1);
32 Вызывает EXPECT_EQ(arr1, arr3)
33 Записывает в arr2[0] значение arr2[length - 1]
34 Вызывает EXPECT_NE(arr1, arr2)
```

<a id="sym-92805"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 37 · function

```
av::TYPED_TEST(TestArrayView,CopyAssignment)
```

AST · строки 37–49

```
38 Объявляет — auto src1 = this->template initArray<length>();
39 Объявляет — auto src2 = this->template initArray<length>();
41 Объявляет — ArrayView<TypeParam> arr1(src1);
42 Объявляет — ArrayView<TypeParam> arr2(src2);
44 Объявляет — ArrayView<TypeParam> arr3 = arr1;
46 Вызывает EXPECT_EQ(arr1, arr3)
47 Записывает в arr2[0] значение arr2[length - 1]
48 Вызывает EXPECT_NE(arr1, arr2)
```

<a id="sym-92806"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 51 · function

```
av::TYPED_TEST(TestArrayView,CreateFromArray)
```

AST · строки 51–57

```
52 Объявляет — auto src = this->template initArray<length>();
54 Объявляет — ArrayView<TypeParam> arr(src);
56 Вызывает EXPECT_EQ(arr, src)
```

<a id="sym-92807"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 59 · function

```
av::TYPED_TEST(TestArrayView,CreateFromVector)
```

AST · строки 59–65

```
60 Объявляет — auto src = this->template initVector<length>();
62 Объявляет — ArrayView<TypeParam> arr(src);
64 Вызывает EXPECT_EQ(arr, src)
```

<a id="sym-92808"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 67 · function

```
av::TYPED_TEST(TestArrayView,CreateConstFromArray)
```

AST · строки 67–73

```
68 Объявляет — auto src = this->template initArray<length>();
70 Объявляет — ArrayView<const TypeParam> arr(src);
72 Вызывает EXPECT_EQ(arr, src)
```

<a id="sym-92809"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 75 · function

```
av::TYPED_TEST(TestArrayView,CreateConstFromVector)
```

AST · строки 75–81

```
76 Объявляет — auto src = this->template initVector<length>();
78 Объявляет — ArrayView<const TypeParam> arr(src);
80 Вызывает EXPECT_EQ(arr, src)
```

<a id="sym-92810"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 83 · function

```
av::TYPED_TEST(TestArrayView,CreateFromVectorDifferent)
```

AST · строки 83–91

```
84 Объявляет — auto src1 = this->template initVector<length + 1>();
85 Объявляет — auto src2 = this->template initVector<length>();
86 Объявляет — ArrayView<TypeParam> arr(src1);
87 Вызывает EXPECT_EQ(arr, src1)
88 Вызывает src1.push_back(src1[0])
89 Вызывает EXPECT_NE(arr, src1)
90 Вызывает EXPECT_NE(arr, src2)
```

<a id="sym-92811"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 93 · function

```
av::TYPED_TEST(TestArrayView,CreateFromPtr)
```

AST · строки 93–100

```
94 Объявляет — TypeParam src[length];
95 Вызывает this->template initArray<length>(src)
97 Объявляет — ArrayView<TypeParam> arr(src, length);
99 Вызывает EXPECT_TRUE(this->equal(arr, src, length))
```

<a id="sym-92812"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 102 · function

```
av::TYPED_TEST(TestArrayView,CreateFromPtrDifferent)
```

AST · строки 102–113

```
103 Объявляет — TypeParam src1[length];
104 Объявляет — TypeParam src2[length];
105 Вызывает this->template initArray<length>(src1)
106 Вызывает this->template initArray<length>(src2)
108 Объявляет — ArrayView<TypeParam> arr(src1, length);
110 Вызывает EXPECT_FALSE(this->equal(arr, src1, length - 1))
111 Записывает в src2[0] значение src2[length - 1]
112 Вызывает EXPECT_FALSE(this->equal(arr, src2, length))
```

<a id="sym-92813"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 115 · function

```
av::TYPED_TEST(TestArrayView,CreateConstFromPtr)
```

AST · строки 115–122

```
116 Объявляет — TypeParam src[length];
117 Вызывает this->template initArray<length>(src)
119 Объявляет — ArrayView<const TypeParam> arr(src, length);
121 Вызывает EXPECT_TRUE(this->equal(arr, src, length))
```

<a id="sym-92814"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 124 · function

```
av::TYPED_TEST(TestArrayView,CreateFromLValue)
```

AST · строки 124–131

```
125 Объявляет — auto src = this->template initVector<length>();
126 Объявляет — ArrayView<TypeParam> arr{src};
127 Объявляет — ArrayView<const TypeParam> arrImmutable{arr};
128 Вызывает EXPECT_EQ(arr, arrImmutable)
129 Записывает в arrImmutable значение arr
130 Вызывает EXPECT_EQ(arr, arrImmutable)
```

<a id="sym-92815"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 133 · function

```
av::TYPED_TEST(TestArrayView,CreateConstFromLValueConst)
```

AST · строки 133–140

```
134 Объявляет — auto src = this->template initVector<length>();
135 Объявляет — const ArrayView<TypeParam> arr{src};
136 Объявляет — ArrayView<const TypeParam> arrImmutable{arr};
137 Вызывает EXPECT_EQ(arr, arrImmutable)
138 Записывает в arrImmutable значение arr
139 Вызывает EXPECT_EQ(arr, arrImmutable)
```

<a id="sym-92816"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 142 · function

```
av::TYPED_TEST(TestArrayView,CreateFromRValue)
```

AST · строки 142–148

```
143 Объявляет — std::vector<TypeParam> src1 = this->template initVector<length>();
144 Объявляет — ArrayView<TypeParam> v1(ArrayView<TypeParam>{src1.data(), src1.size()});
145 Вызывает EXPECT_EQ(v1, src1)
146 Записывает в v1 значение ArrayView<TypeParam>{src1.data(), src1.size()}
147 Вызывает EXPECT_EQ(v1, src1)
```

<a id="sym-92817"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 150 · function

```
av::TYPED_TEST(TestArrayView,CreateConstFromLValue)
```

AST · строки 150–156

```
151 Объявляет — std::vector<TypeParam> src1 = this->template initVector<length>();
152 Объявляет — ArrayView<const TypeParam> v1(ArrayView<TypeParam>{src1.data(), src1.size()});
153 Вызывает EXPECT_EQ(v1, src1)
154 Записывает в v1 значение ArrayView<TypeParam>{src1.data(), src1.size()}
155 Вызывает EXPECT_EQ(v1, src1)
```

<a id="sym-92818"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 158 · function

```
av::TYPED_TEST(TestArrayView,RValueTContainerAssignment)
```

AST · строки 158–160

```
159 Вызывает EXPECT_FALSE(can_instantiate<ArrayView<TypeParam>>(std::vector<TypeParam>{}))
```

<a id="sym-92819"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 162 · function

```
av::TYPED_TEST(TestArrayView,MixDifferentTypesTContainerAssignment)
```

AST · строки 162–165

```
163 Объявляет — std::vector<void*> container;
164 Вызывает EXPECT_FALSE(can_instantiate<ConstArrayView<TypeParam>>(container))
```

<a id="sym-92820"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 167 · function

```
av::TYPED_TEST(TestArrayView,NonConstFromConstAssignment)
```

AST · строки 167–169

```
168 Вызывает EXPECT_FALSE(can_instantiate<ArrayView<TypeParam>>(ConstArrayView<TypeParam>()))
```

<a id="sym-92821"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 171 · function

```
av::TYPED_TEST(TestArrayView,ConstFromNonConstAssignment)
```

AST · строки 171–173

```
172 Вызывает EXPECT_TRUE(can_instantiate<ConstArrayView<TypeParam>>(ArrayView<TypeParam>()))
```

<a id="sym-92822"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 175 · function

```
av::TYPED_TEST(TestArrayView,ConstFromConstDifferentTypeAssignment)
```

AST · строки 175–177

```
176 Вызывает EXPECT_FALSE(can_instantiate<ConstArrayView<TypeParam>>(ConstArrayView<void*>()))
```

<a id="sym-92823"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 179 · function

```
av::TYPED_TEST(TestArrayView,ConstFromNonConstDifferentTypeAssignment)
```

AST · строки 179–181

```
180 Вызывает EXPECT_FALSE(can_instantiate<ConstArrayView<TypeParam>>(ArrayView<void*>()))
```

<a id="sym-92824"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 183 · function

```
av::TYPED_TEST(TestArrayView,NonConstFromConstDifferentTypeAssignment)
```

AST · строки 183–185

```
184 Вызывает EXPECT_FALSE(can_instantiate<ArrayView<TypeParam>>(ConstArrayView<void*>()))
```

<a id="sym-92825"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 187 · function

```
av::TYPED_TEST(TestArrayView,NonConstFromNonConstDifferentTypeAssignment)
```

AST · строки 187–189

```
188 Вызывает EXPECT_FALSE(can_instantiate<ArrayView<TypeParam>>(ArrayView<void*>()))
```

<a id="sym-92826"></a>

## av::ExpectsArrayView::ExpectsArrayView

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 193 · function

```
av::ExpectsArrayView::ExpectsArrayView(ArrayView<T>)
```

AST · строки 193–194

```
193 Пустое тело функции.
```

<a id="sym-92827"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 197 · function

```
av::TYPED_TEST(TestArrayView,ImplicitCastToVector)
```

AST · строки 197–200

```
198 Объявляет — std::vector<TypeParam> vec(length);
199 Вызывает EXPECT_TRUE(can_instantiate<ExpectsArrayView<TypeParam>>(vec))
```

<a id="sym-92828"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 202 · function

```
av::TYPED_TEST(TestArrayView,ChangeElement)
```

AST · строки 202–210

```
203 Объявляет — auto src = this->template initArray<length>();
204 Объявляет — ArrayView<TypeParam> arr(src);
206 Записывает в arr[0] значение arr[length - 1]
207 Записывает в arr.at(1) значение arr.at(length - 2)
208 Вызывает EXPECT_EQ(arr[0], arr[length - 1])
209 Вызывает EXPECT_EQ(arr[1], arr[length - 2])
```

<a id="sym-92829"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 212 · function

```
av::TYPED_TEST(TestArrayView,DifferentSize)
```

AST · строки 212–220

```
213 Объявляет — auto src1 = this->template initArray<length>();
214 Объявляет — auto src2 = this->template initArray<length + 1>();
216 Объявляет — ArrayView<TypeParam> arr1(src1);
217 Объявляет — ArrayView<TypeParam> arr2(src2);
219 Вызывает EXPECT_NE(arr1, arr2)
```

<a id="sym-92830"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 222 · function

```
av::TYPED_TEST(TestArrayView,ConstAt)
```

AST · строки 222–227

```
223 Объявляет — auto src = this->template initArray<length>();
224 Объявляет — const ArrayView<TypeParam> arr(src);
225 Объявляет — TypeParam x = arr.at(length - 1);
226 Вызывает EXPECT_EQ(x, src[length - 1])
```

<a id="sym-92831"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 229 · function

```
av::TYPED_TEST(TestArrayView,ConstIndexOperator)
```

AST · строки 229–234

```
230 Объявляет — auto src = this->template initArray<length>();
231 Объявляет — const ArrayView<TypeParam> arr(src);
232 Объявляет — TypeParam x = arr[length - 1];
233 Вызывает EXPECT_EQ(x, src[length - 1])
```

<a id="sym-92832"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 236 · function

```
av::TYPED_TEST(TestArrayView,NonConstBeginEnd)
```

AST · строки 236–244

```
237 Объявляет — auto src = this->template initArray<length>();
238 Объявляет — auto src2 = src;
239 Объявляет — ArrayView<TypeParam> arr(src);
240 Перебор — for (auto& el : arr)
241   Записывает в el значение arr[0]
243 Вызывает EXPECT_NE(src2, arr)
```

<a id="sym-92833"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 246 · function

```
av::TYPED_TEST(TestArrayView,Subview)
```

AST · строки 246–257

```
247 Объявляет — auto src = this->template initArray<length>();
248 Объявляет — ArrayView<TypeParam> arr(src);
249 Объявляет — auto sub1 = arr.subview(0, arr.size());
250 Вызывает EXPECT_EQ(sub1, arr)
251 Объявляет — auto sub2 = arr.subview(0, length);
252 Вызывает EXPECT_EQ(sub2, sub1)
253 Объявляет — auto sub3 = arr.subview(1, length / 2);
254 Цикл — for (std::size_t i = 0; i < sub3.size(); ++i)
255   Вызывает EXPECT_EQ(sub3[i], src[i + 1])
```

<a id="sym-92834"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 259 · function

```
av::TYPED_TEST(TestArrayView,SubviewSize)
```

AST · строки 259–278

```
260 Объявляет — auto src = this->template initArray<length>();
261 Объявляет — ArrayView<TypeParam> arr(src);
263 Вызывает EXPECT_EQ((arr.subview(0, 0).size()), 0ul)
264 Вызывает EXPECT_EQ((arr.subview(4, 1).size()), 1ul)
265 Вызывает EXPECT_EQ((arr.subview(4, 2).size()), 2ul)
266 Вызывает EXPECT_EQ((arr.subview(4, 3).size()), 3ul)
268 Вызывает EXPECT_EQ((arr.subview(length, 0).size()), 0ul)
269 Вызывает EXPECT_EQ((arr.subview(0, length).size()), length)
271 Вызывает EXPECT_EQ((arr.first(0).size()), 0ul)
272 Вызывает EXPECT_EQ((arr.first(3).size()), 3ul)
273 Вызывает EXPECT_EQ((arr.first(length).size()), length)
275 Вызывает EXPECT_EQ((arr.last(0).size()), 0ul)
276 Вызывает EXPECT_EQ((arr.last(3).size()), 3ul)
277 Вызывает EXPECT_EQ((arr.last(length).size()), length)
```

<a id="sym-92835"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 280 · function

```
av::TYPED_TEST(TestArrayView,SubviewFirst)
```

AST · строки 280–291

```
281 Объявляет — auto src = this->template initArray<length>();
282 Объявляет — ArrayView<TypeParam> arr(src);
283 Объявляет — auto sub1 = arr.first(arr.size());
284 Вызывает EXPECT_EQ(sub1, arr)
285 Объявляет — auto sub2 = arr.first(length);
286 Вызывает EXPECT_EQ(sub2, sub1)
287 Объявляет — auto sub3 = arr.first(length / 2);
288 Цикл — for (std::size_t i = 0; i < sub3.size(); ++i)
289   Вызывает EXPECT_EQ(sub3[i], src[i])
```

<a id="sym-92836"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 293 · function

```
av::TYPED_TEST(TestArrayView,SubviewLast)
```

AST · строки 293–304

```
294 Объявляет — auto src = this->template initArray<length>();
295 Объявляет — ArrayView<TypeParam> arr(src);
296 Объявляет — auto sub1 = arr.last(arr.size());
297 Вызывает EXPECT_EQ(sub1, arr)
298 Объявляет — auto sub2 = arr.last(length);
299 Вызывает EXPECT_EQ(sub2, sub1)
300 Объявляет — auto sub3 = arr.last(length / 2);
301 Цикл — for (std::size_t i = 0; i < sub3.size(); ++i)
302   Вызывает EXPECT_EQ(sub3[i], src[i + length / 2])
```

<a id="sym-92837"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 306 · function

```
av::TYPED_TEST(TestArrayView,CompareArrayViews)
```

AST · строки 306–318

```
307 Объявляет — auto src1 = this->template initVector<length>();
308 Объявляет — ArrayView<TypeParam> arrView1{src1};
309 Вызывает EXPECT_EQ(arrView1, src1)
311 Объявляет — ArrayView<TypeParam> arrView2{src1};
312 Вызывает EXPECT_EQ(arrView1, arrView2)
314 Объявляет — auto src2 = std::vector<TypeParam>{};
315 Записывает в arrView2 значение ArrayView<TypeParam>{src2}
316 Вызывает EXPECT_NE(arrView1, arrView2)
317 Вызывает EXPECT_NE(arrView2, src1)
```

<a id="sym-92838"></a>

## av::TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.cpp, строка 320 · function

```
av::TYPED_TEST(TestArrayView,CompareWithVector)
```

AST · строки 320–332

```
321 Операция — using val_type = TypeParam;
322 Объявляет — std::vector<val_type> src = this->template initVector<length>();
323 Объявляет — std::vector<val_type> vec = src;
324 Объявляет — ArrayView<const val_type> view(src);
325 Вызывает EXPECT_EQ(view, vec)
326 Записывает в vec[0] значение vec[vec.size() - 1ul]
327 Вызывает EXPECT_NE(vec, view)
328 Записывает в vec[0] значение view[0]
329 Вызывает EXPECT_EQ(view, vec)
330 Вызывает vec.push_back({})
331 Вызывает EXPECT_NE(view, vec)
```

<a id="sym-92839"></a>

## av::TestArrayView::initArray

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.h, строка 26 · function

```
std::array<T,size> av::TestArrayView::initArray()
```

AST · строки 26–32

```
27 Объявляет — std::array<T, size> array{{}};
28 Цикл — for (std::size_t i = 0; i < array.size(); ++i)
29   Записывает в array.at(i) значение static_cast<T>(i)
31 Возвращает array
```

<a id="sym-92840"></a>

## av::TestArrayView::initArray

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.h, строка 35 · function

```
void av::TestArrayView::initArray(T * ptr)
```

AST · строки 35–39

```
36 Цикл — for (std::size_t i = 0; i < size; ++i)
37   Записывает в *(ptr + i) значение static_cast<T>(i)
```

<a id="sym-92841"></a>

## av::TestArrayView::initVector

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.h, строка 42 · function

```
std::vector<T> av::TestArrayView::initVector()
```

AST · строки 42–45

```
43 Объявляет — std::array<T, size> array = initArray<size>();
44 Возвращает std::vector<T>(array.begin(), array.end())
```

<a id="sym-92842"></a>

## av::TestArrayView::equal

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.h, строка 48 · function

```
bool av::TestArrayView::equal(const ArrayView<U> & arr,T * ptr,const std::size_t size)
```

AST · строки 48–51

```
49 Вызывает assert(nullptr != ptr)
50 Возвращает (arr == std::vector<T>(ptr, ptr + size))
```

<a id="sym-92843"></a>

## av::TestArrayView::string::initArray

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.h, строка 56 · function

```
std::array<std::string,size> av::TestArrayView::string::initArray()
```

AST · строки 56–62

```
57 Объявляет — std::array<std::string, size> array{{}};
58 Цикл — for (std::size_t i = 0; i < array.size(); ++i)
59   Записывает в array.at(i) значение std::to_string(i)
61 Возвращает array
```

<a id="sym-92844"></a>

## av::TestArrayView::string::initArray

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestArrayView.h, строка 66 · function

```
void av::TestArrayView::string::initArray(std::string * ptr)
```

AST · строки 66–70

```
67 Цикл — for (std::size_t i = 0; i < size; ++i)
68   Записывает в *(ptr + i) значение std::to_string(i)
```

<a id="sym-92845"></a>

## av::TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestStringView.cpp, строка 9 · function

```
av::TEST(TestStringView,CompareWithStringView)
```

AST · строки 9–19

```
10 Объявляет — const char* lhs = "lhs";
11 Объявляет — const char* rhs = "rhs";
13 Объявляет — StringView sv1{lhs, 3};
14 Объявляет — StringView sv2{lhs, 3};
15 Объявляет — StringView sv3{rhs, 3};
17 Вызывает EXPECT_EQ(sv1, sv2)
18 Вызывает EXPECT_NE(sv1, sv3)
```

<a id="sym-92846"></a>

## av::TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/TestStringView.cpp, строка 21 · function

```
av::TEST(TestStringView,CompareWithString)
```

AST · строки 21–32

```
22 Объявляет — const char* lhs = "lhs";
23 Объявляет — const std::string rhs1 = "lhs";
24 Объявляет — const std::string rhs2 = "rhs";
26 Объявляет — StringView sv{lhs, 3};
27 Вызывает EXPECT_EQ(sv, rhs1)
28 Вызывает EXPECT_EQ(rhs1, sv)
30 Вызывает EXPECT_NE(sv, rhs2)
31 Вызывает EXPECT_NE(rhs2, sv)
```

<a id="sym-92847"></a>

## try_instantiate

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/Utils.h, строка 20 · prototype

```
true_sink<decltype(T{std::forward<Args>(args)...}) > try_instantiate(std::int32_t,Args &&...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-92848"></a>

## try_instantiate

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/Utils.h, строка 23 · prototype

```
std::false_type try_instantiate(std::uint32_t,Args &&...)
```

Реализация для этой записи пока не установлена.

<a id="sym-92849"></a>

## can_instantiate

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/arrayviewtests/Utils.h, строка 30 · function

```
bool can_instantiate(Args &&...args)
```

AST · строки 30–33

```
31 Операция — using Result = decltype(try_instantiate<T>(0, std::forward<Args>(args)...));
32 Возвращает Result::value
```

<a id="sym-92850"></a>

## dna::FakeDNAReader::~FakeDNAReader

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.cpp, строка 7 · prototype

```
dna::FakeDNAReader::~FakeDNAReader()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-92851"></a>

## dna::FakeDNAReader::~FakeDNAReader

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 24 · prototype

```
dna::FakeDNAReader::~FakeDNAReader()
```

[Разбор связанной реализации](symbols-0093.md#sym-92850)

<a id="sym-92852"></a>

## dna::FakeDNAReader::getFileFormatGeneration

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 27 · function

```
std::uint16_t dna::FakeDNAReader::getFileFormatGeneration() const
```

AST · строки 27–29

```
28 Возвращает static_cast<std::uint16_t>(2)
```

<a id="sym-92853"></a>

## dna::FakeDNAReader::getFileFormatVersion

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 31 · function

```
std::uint16_t dna::FakeDNAReader::getFileFormatVersion() const
```

AST · строки 31–33

```
32 Возвращает static_cast<std::uint16_t>(1)
```

<a id="sym-92854"></a>

## dna::FakeDNAReader::getName

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 36 · function

```
StringView dna::FakeDNAReader::getName() const
```

AST · строки 36–38

```
37 Возвращает {}
```

<a id="sym-92855"></a>

## dna::FakeDNAReader::getArchetype

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 40 · function

```
Archetype dna::FakeDNAReader::getArchetype() const
```

AST · строки 40–42

```
41 Возвращает {}
```

<a id="sym-92856"></a>

## dna::FakeDNAReader::getGender

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 44 · function

```
Gender dna::FakeDNAReader::getGender() const
```

AST · строки 44–46

```
45 Возвращает {}
```

<a id="sym-92857"></a>

## dna::FakeDNAReader::getAge

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 48 · function

```
std::uint16_t dna::FakeDNAReader::getAge() const
```

AST · строки 48–50

```
49 Возвращает {}
```

<a id="sym-92858"></a>

## dna::FakeDNAReader::getMetaDataCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 52 · function

```
std::uint32_t dna::FakeDNAReader::getMetaDataCount() const
```

AST · строки 52–54

```
53 Возвращает {}
```

<a id="sym-92859"></a>

## dna::FakeDNAReader::getMetaDataKey

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 56 · function

```
StringView dna::FakeDNAReader::getMetaDataKey(std::uint32_t index) const
```

AST · строки 56–58

```
57 Возвращает {}
```

<a id="sym-92860"></a>

## dna::FakeDNAReader::getMetaDataValue

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 60 · function

```
StringView dna::FakeDNAReader::getMetaDataValue(const char * key) const
```

AST · строки 60–62

```
61 Возвращает {}
```

<a id="sym-92861"></a>

## dna::FakeDNAReader::getTranslationUnit

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 64 · function

```
TranslationUnit dna::FakeDNAReader::getTranslationUnit() const
```

AST · строки 64–66

```
65 Возвращает {}
```

<a id="sym-92862"></a>

## dna::FakeDNAReader::getRotationUnit

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 68 · function

```
RotationUnit dna::FakeDNAReader::getRotationUnit() const
```

AST · строки 68–70

```
69 Возвращает {}
```

<a id="sym-92863"></a>

## dna::FakeDNAReader::getCoordinateSystem

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 72 · function

```
CoordinateSystem dna::FakeDNAReader::getCoordinateSystem() const
```

AST · строки 72–74

```
73 Возвращает {}
```

<a id="sym-92864"></a>

## dna::FakeDNAReader::getRotationSequence

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 76 · function

```
RotationSequence dna::FakeDNAReader::getRotationSequence() const
```

AST · строки 76–78

```
77 Возвращает {}
```

<a id="sym-92865"></a>

## dna::FakeDNAReader::getRotationSign

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 80 · function

```
RotationSign dna::FakeDNAReader::getRotationSign() const
```

AST · строки 80–82

```
81 Возвращает {}
```

<a id="sym-92866"></a>

## dna::FakeDNAReader::getFaceWindingOrder

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 84 · function

```
FaceWindingOrder dna::FakeDNAReader::getFaceWindingOrder() const
```

AST · строки 84–86

```
85 Возвращает {}
```

<a id="sym-92867"></a>

## dna::FakeDNAReader::getLODCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 88 · function

```
std::uint16_t dna::FakeDNAReader::getLODCount() const
```

AST · строки 88–90

```
89 Возвращает {}
```

<a id="sym-92868"></a>

## dna::FakeDNAReader::getDBMaxLOD

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 92 · function

```
std::uint16_t dna::FakeDNAReader::getDBMaxLOD() const
```

AST · строки 92–94

```
93 Возвращает {}
```

<a id="sym-92869"></a>

## dna::FakeDNAReader::getDBComplexity

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 96 · function

```
StringView dna::FakeDNAReader::getDBComplexity() const
```

AST · строки 96–98

```
97 Возвращает {}
```

<a id="sym-92870"></a>

## dna::FakeDNAReader::getDBName

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 100 · function

```
StringView dna::FakeDNAReader::getDBName() const
```

AST · строки 100–102

```
101 Возвращает {}
```

<a id="sym-92871"></a>

## dna::FakeDNAReader::getGUIControlCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 105 · function

```
std::uint16_t dna::FakeDNAReader::getGUIControlCount() const
```

AST · строки 105–107

```
106 Возвращает {}
```

<a id="sym-92872"></a>

## dna::FakeDNAReader::getGUIControlName

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 109 · function

```
StringView dna::FakeDNAReader::getGUIControlName(std::uint16_t index) const
```

AST · строки 109–111

```
110 Возвращает {}
```

<a id="sym-92873"></a>

## dna::FakeDNAReader::getRawControlCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 113 · function

```
std::uint16_t dna::FakeDNAReader::getRawControlCount() const
```

AST · строки 113–115

```
114 Возвращает {}
```

<a id="sym-92874"></a>

## dna::FakeDNAReader::getRawControlName

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 117 · function

```
StringView dna::FakeDNAReader::getRawControlName(std::uint16_t index) const
```

AST · строки 117–119

```
118 Возвращает {}
```

<a id="sym-92875"></a>

## dna::FakeDNAReader::getJointCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 121 · function

```
std::uint16_t dna::FakeDNAReader::getJointCount() const
```

AST · строки 121–123

```
122 Возвращает {}
```

<a id="sym-92876"></a>

## dna::FakeDNAReader::getJointName

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 125 · function

```
StringView dna::FakeDNAReader::getJointName(std::uint16_t index) const
```

AST · строки 125–127

```
126 Возвращает {}
```

<a id="sym-92877"></a>

## dna::FakeDNAReader::getJointIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 129 · function

```
std::uint16_t dna::FakeDNAReader::getJointIndexListCount() const
```

AST · строки 129–131

```
130 Возвращает {}
```

<a id="sym-92878"></a>

## dna::FakeDNAReader::getJointIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 133 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getJointIndicesForLOD(std::uint16_t lod) const
```

AST · строки 133–135

```
134 Возвращает {}
```

<a id="sym-92879"></a>

## dna::FakeDNAReader::getJointParentIndex

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 137 · function

```
std::uint16_t dna::FakeDNAReader::getJointParentIndex(std::uint16_t index) const
```

AST · строки 137–139

```
138 Возвращает {}
```

<a id="sym-92880"></a>

## dna::FakeDNAReader::getBlendShapeChannelCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 141 · function

```
std::uint16_t dna::FakeDNAReader::getBlendShapeChannelCount() const
```

AST · строки 141–143

```
142 Возвращает {}
```

<a id="sym-92881"></a>

## dna::FakeDNAReader::getBlendShapeChannelName

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 145 · function

```
StringView dna::FakeDNAReader::getBlendShapeChannelName(std::uint16_t index) const
```

AST · строки 145–147

```
146 Возвращает {}
```

<a id="sym-92882"></a>

## dna::FakeDNAReader::getBlendShapeChannelIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 149 · function

```
std::uint16_t dna::FakeDNAReader::getBlendShapeChannelIndexListCount() const
```

AST · строки 149–151

```
150 Возвращает {}
```

<a id="sym-92883"></a>

## dna::FakeDNAReader::getBlendShapeChannelIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 153 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getBlendShapeChannelIndicesForLOD(std::uint16_t lod) const
```

AST · строки 153–155

```
154 Возвращает {}
```

<a id="sym-92884"></a>

## dna::FakeDNAReader::getAnimatedMapCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 157 · function

```
std::uint16_t dna::FakeDNAReader::getAnimatedMapCount() const
```

AST · строки 157–159

```
158 Возвращает {}
```

<a id="sym-92885"></a>

## dna::FakeDNAReader::getAnimatedMapIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 161 · function

```
std::uint16_t dna::FakeDNAReader::getAnimatedMapIndexListCount() const
```

AST · строки 161–163

```
162 Возвращает {}
```

<a id="sym-92886"></a>

## dna::FakeDNAReader::getAnimatedMapIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 165 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getAnimatedMapIndicesForLOD(std::uint16_t lod) const
```

AST · строки 165–167

```
166 Возвращает {}
```

<a id="sym-92887"></a>

## dna::FakeDNAReader::getAnimatedMapName

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 169 · function

```
StringView dna::FakeDNAReader::getAnimatedMapName(std::uint16_t index) const
```

AST · строки 169–171

```
170 Возвращает {}
```

<a id="sym-92888"></a>

## dna::FakeDNAReader::getMeshCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 173 · function

```
std::uint16_t dna::FakeDNAReader::getMeshCount() const
```

AST · строки 173–175

```
174 Возвращает {}
```

<a id="sym-92889"></a>

## dna::FakeDNAReader::getMeshName

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 177 · function

```
StringView dna::FakeDNAReader::getMeshName(std::uint16_t index) const
```

AST · строки 177–179

```
178 Возвращает {}
```

<a id="sym-92890"></a>

## dna::FakeDNAReader::getMeshBlendShapeChannelMappingCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 181 · function

```
std::uint16_t dna::FakeDNAReader::getMeshBlendShapeChannelMappingCount() const
```

AST · строки 181–183

```
182 Возвращает {}
```

<a id="sym-92891"></a>

## dna::FakeDNAReader::getMeshBlendShapeChannelMapping

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 185 · function

```
MeshBlendShapeChannelMapping dna::FakeDNAReader::getMeshBlendShapeChannelMapping(std::uint16_t index) const
```

AST · строки 185–187

```
186 Возвращает {}
```

<a id="sym-92892"></a>

## dna::FakeDNAReader::getMeshBlendShapeChannelMappingIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 189 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getMeshBlendShapeChannelMappingIndicesForLOD(std::uint16_t lod) const
```

AST · строки 189–191

```
190 Возвращает {}
```

<a id="sym-92893"></a>

## dna::FakeDNAReader::getMeshIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 193 · function

```
std::uint16_t dna::FakeDNAReader::getMeshIndexListCount() const
```

AST · строки 193–195

```
194 Возвращает {}
```

<a id="sym-92894"></a>

## dna::FakeDNAReader::getMeshIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 197 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getMeshIndicesForLOD(std::uint16_t lod) const
```

AST · строки 197–199

```
198 Возвращает {}
```

<a id="sym-92895"></a>

## dna::FakeDNAReader::getNeutralJointTranslation

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 201 · function

```
Vector3 dna::FakeDNAReader::getNeutralJointTranslation(std::uint16_t index) const
```

AST · строки 201–203

```
202 Возвращает {}
```

<a id="sym-92896"></a>

## dna::FakeDNAReader::getNeutralJointTranslationXs

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 205 · function

```
ConstArrayView<float> dna::FakeDNAReader::getNeutralJointTranslationXs() const
```

AST · строки 205–207

```
206 Возвращает {}
```

<a id="sym-92897"></a>

## dna::FakeDNAReader::getNeutralJointTranslationYs

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 209 · function

```
ConstArrayView<float> dna::FakeDNAReader::getNeutralJointTranslationYs() const
```

AST · строки 209–211

```
210 Возвращает {}
```

<a id="sym-92898"></a>

## dna::FakeDNAReader::getNeutralJointTranslationZs

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 213 · function

```
ConstArrayView<float> dna::FakeDNAReader::getNeutralJointTranslationZs() const
```

AST · строки 213–215

```
214 Возвращает {}
```

<a id="sym-92899"></a>

## dna::FakeDNAReader::getNeutralJointRotation

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 217 · function

```
Vector3 dna::FakeDNAReader::getNeutralJointRotation(std::uint16_t index) const
```

AST · строки 217–219

```
218 Возвращает {}
```

<a id="sym-92900"></a>

## dna::FakeDNAReader::getNeutralJointRotationXs

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 221 · function

```
ConstArrayView<float> dna::FakeDNAReader::getNeutralJointRotationXs() const
```

AST · строки 221–223

```
222 Возвращает {}
```

<a id="sym-92901"></a>

## dna::FakeDNAReader::getNeutralJointRotationYs

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 225 · function

```
ConstArrayView<float> dna::FakeDNAReader::getNeutralJointRotationYs() const
```

AST · строки 225–227

```
226 Возвращает {}
```

<a id="sym-92902"></a>

## dna::FakeDNAReader::getNeutralJointRotationZs

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 229 · function

```
ConstArrayView<float> dna::FakeDNAReader::getNeutralJointRotationZs() const
```

AST · строки 229–231

```
230 Возвращает {}
```

<a id="sym-92903"></a>

## dna::FakeDNAReader::getGUIToRawInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 234 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getGUIToRawInputIndices() const
```

AST · строки 234–236

```
235 Возвращает {}
```

<a id="sym-92904"></a>

## dna::FakeDNAReader::getGUIToRawOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 238 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getGUIToRawOutputIndices() const
```

AST · строки 238–240

```
239 Возвращает {}
```

<a id="sym-92905"></a>

## dna::FakeDNAReader::getGUIToRawFromValues

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 242 · function

```
ConstArrayView<float> dna::FakeDNAReader::getGUIToRawFromValues() const
```

AST · строки 242–244

```
243 Возвращает {}
```

<a id="sym-92906"></a>

## dna::FakeDNAReader::getGUIToRawToValues

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 246 · function

```
ConstArrayView<float> dna::FakeDNAReader::getGUIToRawToValues() const
```

AST · строки 246–248

```
247 Возвращает {}
```

<a id="sym-92907"></a>

## dna::FakeDNAReader::getGUIToRawSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 250 · function

```
ConstArrayView<float> dna::FakeDNAReader::getGUIToRawSlopeValues() const
```

AST · строки 250–252

```
251 Возвращает {}
```

<a id="sym-92908"></a>

## dna::FakeDNAReader::getGUIToRawCutValues

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 254 · function

```
ConstArrayView<float> dna::FakeDNAReader::getGUIToRawCutValues() const
```

AST · строки 254–256

```
255 Возвращает {}
```

<a id="sym-92909"></a>

## dna::FakeDNAReader::getPSDCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 258 · function

```
std::uint16_t dna::FakeDNAReader::getPSDCount() const
```

AST · строки 258–260

```
259 Возвращает {}
```

<a id="sym-92910"></a>

## dna::FakeDNAReader::getPSDRowIndices

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 262 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getPSDRowIndices() const
```

AST · строки 262–264

```
263 Возвращает {}
```

<a id="sym-92911"></a>

## dna::FakeDNAReader::getPSDColumnIndices

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 266 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getPSDColumnIndices() const
```

AST · строки 266–268

```
267 Возвращает {}
```

<a id="sym-92912"></a>

## dna::FakeDNAReader::getPSDValues

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 270 · function

```
ConstArrayView<float> dna::FakeDNAReader::getPSDValues() const
```

AST · строки 270–272

```
271 Возвращает {}
```

<a id="sym-92913"></a>

## dna::FakeDNAReader::getJointVariableAttributeIndices

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 274 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getJointVariableAttributeIndices(std::uint16_t lod) const
```

AST · строки 274–276

```
275 Возвращает {}
```

<a id="sym-92914"></a>

## dna::FakeDNAReader::getJointRowCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 278 · function

```
std::uint16_t dna::FakeDNAReader::getJointRowCount() const
```

AST · строки 278–280

```
279 Возвращает {}
```

<a id="sym-92915"></a>

## dna::FakeDNAReader::getJointColumnCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 282 · function

```
std::uint16_t dna::FakeDNAReader::getJointColumnCount() const
```

AST · строки 282–284

```
283 Возвращает {}
```

<a id="sym-92916"></a>

## dna::FakeDNAReader::getJointGroupCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 286 · function

```
std::uint16_t dna::FakeDNAReader::getJointGroupCount() const
```

AST · строки 286–288

```
287 Возвращает {}
```

<a id="sym-92917"></a>

## dna::FakeDNAReader::getJointGroupLODs

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 290 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getJointGroupLODs(std::uint16_t jointGroupIndex) const
```

AST · строки 290–292

```
291 Возвращает {}
```

<a id="sym-92918"></a>

## dna::FakeDNAReader::getJointGroupInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 294 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getJointGroupInputIndices(std::uint16_t jointGroupIndex) const
```

AST · строки 294–296

```
295 Возвращает {}
```

<a id="sym-92919"></a>

## dna::FakeDNAReader::getJointGroupOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 298 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getJointGroupOutputIndices(std::uint16_t jointGroupIndex) const
```

AST · строки 298–300

```
299 Возвращает {}
```

<a id="sym-92920"></a>

## dna::FakeDNAReader::getJointGroupValues

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 302 · function

```
ConstArrayView<float> dna::FakeDNAReader::getJointGroupValues(std::uint16_t jointGroupIndex) const
```

AST · строки 302–304

```
303 Возвращает {}
```

<a id="sym-92921"></a>

## dna::FakeDNAReader::getJointGroupJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 306 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getJointGroupJointIndices(std::uint16_t jointGroupIndex) const
```

AST · строки 306–308

```
307 Возвращает {}
```

<a id="sym-92922"></a>

## dna::FakeDNAReader::getBlendShapeChannelLODs

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 310 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getBlendShapeChannelLODs() const
```

AST · строки 310–312

```
311 Возвращает {}
```

<a id="sym-92923"></a>

## dna::FakeDNAReader::getBlendShapeChannelInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 314 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getBlendShapeChannelInputIndices() const
```

AST · строки 314–316

```
315 Возвращает {}
```

<a id="sym-92924"></a>

## dna::FakeDNAReader::getBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 318 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getBlendShapeChannelOutputIndices() const
```

AST · строки 318–320

```
319 Возвращает {}
```

<a id="sym-92925"></a>

## dna::FakeDNAReader::getAnimatedMapLODs

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 322 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getAnimatedMapLODs() const
```

AST · строки 322–324

```
323 Возвращает {}
```

<a id="sym-92926"></a>

## dna::FakeDNAReader::getAnimatedMapInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 326 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getAnimatedMapInputIndices() const
```

AST · строки 326–328

```
327 Возвращает {}
```

<a id="sym-92927"></a>

## dna::FakeDNAReader::getAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 330 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getAnimatedMapOutputIndices() const
```

AST · строки 330–332

```
331 Возвращает {}
```

<a id="sym-92928"></a>

## dna::FakeDNAReader::getAnimatedMapFromValues

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 334 · function

```
ConstArrayView<float> dna::FakeDNAReader::getAnimatedMapFromValues() const
```

AST · строки 334–336

```
335 Возвращает {}
```

<a id="sym-92929"></a>

## dna::FakeDNAReader::getAnimatedMapToValues

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 338 · function

```
ConstArrayView<float> dna::FakeDNAReader::getAnimatedMapToValues() const
```

AST · строки 338–340

```
339 Возвращает {}
```

<a id="sym-92930"></a>

## dna::FakeDNAReader::getAnimatedMapSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 342 · function

```
ConstArrayView<float> dna::FakeDNAReader::getAnimatedMapSlopeValues() const
```

AST · строки 342–344

```
343 Возвращает {}
```

<a id="sym-92931"></a>

## dna::FakeDNAReader::getAnimatedMapCutValues

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 346 · function

```
ConstArrayView<float> dna::FakeDNAReader::getAnimatedMapCutValues() const
```

AST · строки 346–348

```
347 Возвращает {}
```

<a id="sym-92932"></a>

## dna::FakeDNAReader::getVertexPositionCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 351 · function

```
std::uint32_t dna::FakeDNAReader::getVertexPositionCount(std::uint16_t meshIndex) const
```

AST · строки 351–353

```
352 Возвращает {}
```

<a id="sym-92933"></a>

## dna::FakeDNAReader::getVertexPosition

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 355 · function

```
Position dna::FakeDNAReader::getVertexPosition(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

AST · строки 355–357

```
356 Возвращает {}
```

<a id="sym-92934"></a>

## dna::FakeDNAReader::getVertexPositionXs

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 359 · function

```
ConstArrayView<float> dna::FakeDNAReader::getVertexPositionXs(std::uint16_t meshIndex) const
```

AST · строки 359–361

```
360 Возвращает {}
```

<a id="sym-92935"></a>

## dna::FakeDNAReader::getVertexPositionYs

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 363 · function

```
ConstArrayView<float> dna::FakeDNAReader::getVertexPositionYs(std::uint16_t meshIndex) const
```

AST · строки 363–365

```
364 Возвращает {}
```

<a id="sym-92936"></a>

## dna::FakeDNAReader::getVertexPositionZs

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 367 · function

```
ConstArrayView<float> dna::FakeDNAReader::getVertexPositionZs(std::uint16_t meshIndex) const
```

AST · строки 367–369

```
368 Возвращает {}
```

<a id="sym-92937"></a>

## dna::FakeDNAReader::getVertexTextureCoordinateCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 371 · function

```
std::uint32_t dna::FakeDNAReader::getVertexTextureCoordinateCount(std::uint16_t meshIndex) const
```

AST · строки 371–373

```
372 Возвращает {}
```

<a id="sym-92938"></a>

## dna::FakeDNAReader::getVertexTextureCoordinate

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 375 · function

```
TextureCoordinate dna::FakeDNAReader::getVertexTextureCoordinate(std::uint16_t meshIndex,std::uint32_t textureCoordinateIndex) const
```

AST · строки 375–377

```
376 Возвращает {}
```

<a id="sym-92939"></a>

## dna::FakeDNAReader::getVertexTextureCoordinateUs

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 379 · function

```
ConstArrayView<float> dna::FakeDNAReader::getVertexTextureCoordinateUs(std::uint16_t meshIndex) const
```

AST · строки 379–381

```
380 Возвращает {}
```

<a id="sym-92940"></a>

## dna::FakeDNAReader::getVertexTextureCoordinateVs

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 383 · function

```
ConstArrayView<float> dna::FakeDNAReader::getVertexTextureCoordinateVs(std::uint16_t meshIndex) const
```

AST · строки 383–385

```
384 Возвращает {}
```

<a id="sym-92941"></a>

## dna::FakeDNAReader::getVertexNormalCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 387 · function

```
std::uint32_t dna::FakeDNAReader::getVertexNormalCount(std::uint16_t meshIndex) const
```

AST · строки 387–389

```
388 Возвращает {}
```

<a id="sym-92942"></a>

## dna::FakeDNAReader::getVertexNormal

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 391 · function

```
Normal dna::FakeDNAReader::getVertexNormal(std::uint16_t meshIndex,std::uint32_t normalIndex) const
```

AST · строки 391–393

```
392 Возвращает {}
```

<a id="sym-92943"></a>

## dna::FakeDNAReader::getVertexNormalXs

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 395 · function

```
ConstArrayView<float> dna::FakeDNAReader::getVertexNormalXs(std::uint16_t meshIndex) const
```

AST · строки 395–397

```
396 Возвращает {}
```

<a id="sym-92944"></a>

## dna::FakeDNAReader::getVertexNormalYs

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 399 · function

```
ConstArrayView<float> dna::FakeDNAReader::getVertexNormalYs(std::uint16_t meshIndex) const
```

AST · строки 399–401

```
400 Возвращает {}
```

<a id="sym-92945"></a>

## dna::FakeDNAReader::getVertexNormalZs

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 403 · function

```
ConstArrayView<float> dna::FakeDNAReader::getVertexNormalZs(std::uint16_t meshIndex) const
```

AST · строки 403–405

```
404 Возвращает {}
```

<a id="sym-92946"></a>

## dna::FakeDNAReader::getFaceCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 407 · function

```
std::uint32_t dna::FakeDNAReader::getFaceCount(std::uint16_t meshIndex) const
```

AST · строки 407–409

```
408 Возвращает {}
```

<a id="sym-92947"></a>

## dna::FakeDNAReader::getFaceVertexLayoutIndices

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 411 · function

```
ConstArrayView<std::uint32_t> dna::FakeDNAReader::getFaceVertexLayoutIndices(std::uint16_t meshIndex,std::uint32_t faceIndex) const
```

AST · строки 411–413

```
412 Возвращает {}
```

<a id="sym-92948"></a>

## dna::FakeDNAReader::getVertexLayoutCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 415 · function

```
std::uint32_t dna::FakeDNAReader::getVertexLayoutCount(std::uint16_t meshIndex) const
```

AST · строки 415–417

```
416 Возвращает {}
```

<a id="sym-92949"></a>

## dna::FakeDNAReader::getVertexLayout

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 419 · function

```
VertexLayout dna::FakeDNAReader::getVertexLayout(std::uint16_t meshIndex,std::uint32_t layoutIndex) const
```

AST · строки 419–421

```
420 Возвращает {}
```

<a id="sym-92950"></a>

## dna::FakeDNAReader::getVertexLayoutPositionIndices

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 423 · function

```
ConstArrayView<std::uint32_t> dna::FakeDNAReader::getVertexLayoutPositionIndices(std::uint16_t meshIndex) const
```

AST · строки 423–425

```
424 Возвращает {}
```

<a id="sym-92951"></a>

## dna::FakeDNAReader::getVertexLayoutTextureCoordinateIndices

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 427 · function

```
ConstArrayView<std::uint32_t> dna::FakeDNAReader::getVertexLayoutTextureCoordinateIndices(std::uint16_t meshIndex) const
```

AST · строки 427–429

```
428 Возвращает {}
```

<a id="sym-92952"></a>

## dna::FakeDNAReader::getVertexLayoutNormalIndices

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 431 · function

```
ConstArrayView<std::uint32_t> dna::FakeDNAReader::getVertexLayoutNormalIndices(std::uint16_t meshIndex) const
```

AST · строки 431–433

```
432 Возвращает {}
```

<a id="sym-92953"></a>

## dna::FakeDNAReader::getMaximumInfluencePerVertex

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 435 · function

```
std::uint16_t dna::FakeDNAReader::getMaximumInfluencePerVertex(std::uint16_t meshIndex) const
```

AST · строки 435–437

```
436 Возвращает {}
```

<a id="sym-92954"></a>

## dna::FakeDNAReader::getSkinWeightsCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 439 · function

```
std::uint32_t dna::FakeDNAReader::getSkinWeightsCount(std::uint16_t meshIndex) const
```

AST · строки 439–441

```
440 Возвращает {}
```

<a id="sym-92955"></a>

## dna::FakeDNAReader::getSkinWeightsValues

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 443 · function

```
ConstArrayView<float> dna::FakeDNAReader::getSkinWeightsValues(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

AST · строки 443–445

```
444 Возвращает {}
```

<a id="sym-92956"></a>

## dna::FakeDNAReader::getSkinWeightsJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 447 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getSkinWeightsJointIndices(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

AST · строки 447–449

```
448 Возвращает {}
```

<a id="sym-92957"></a>

## dna::FakeDNAReader::getBlendShapeTargetCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 451 · function

```
std::uint16_t dna::FakeDNAReader::getBlendShapeTargetCount(std::uint16_t meshIndex) const
```

AST · строки 451–453

```
452 Возвращает {}
```

<a id="sym-92958"></a>

## dna::FakeDNAReader::getBlendShapeChannelIndex

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 455 · function

```
std::uint16_t dna::FakeDNAReader::getBlendShapeChannelIndex(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 455–457

```
456 Возвращает {}
```

<a id="sym-92959"></a>

## dna::FakeDNAReader::getBlendShapeTargetDeltaCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 459 · function

```
std::uint32_t dna::FakeDNAReader::getBlendShapeTargetDeltaCount(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 459–461

```
460 Возвращает {}
```

<a id="sym-92960"></a>

## dna::FakeDNAReader::getBlendShapeTargetDelta

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 463 · function

```
Delta dna::FakeDNAReader::getBlendShapeTargetDelta(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,std::uint32_t deltaIndex) const
```

AST · строки 463–467

```
466 Возвращает {}
```

<a id="sym-92961"></a>

## dna::FakeDNAReader::getBlendShapeTargetDeltaXs

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 469 · function

```
ConstArrayView<float> dna::FakeDNAReader::getBlendShapeTargetDeltaXs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 469–472

```
471 Возвращает {}
```

<a id="sym-92962"></a>

## dna::FakeDNAReader::getBlendShapeTargetDeltaYs

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 474 · function

```
ConstArrayView<float> dna::FakeDNAReader::getBlendShapeTargetDeltaYs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 474–477

```
476 Возвращает {}
```

<a id="sym-92963"></a>

## dna::FakeDNAReader::getBlendShapeTargetDeltaZs

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 479 · function

```
ConstArrayView<float> dna::FakeDNAReader::getBlendShapeTargetDeltaZs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 479–482

```
481 Возвращает {}
```

<a id="sym-92964"></a>

## dna::FakeDNAReader::getBlendShapeTargetVertexIndices

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 484 · function

```
ConstArrayView<std::uint32_t> dna::FakeDNAReader::getBlendShapeTargetVertexIndices(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 484–487

```
486 Возвращает {}
```

<a id="sym-92965"></a>

## dna::FakeDNAReader::getMLControlCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 490 · function

```
std::uint16_t dna::FakeDNAReader::getMLControlCount() const
```

AST · строки 490–492

```
491 Возвращает {}
```

<a id="sym-92966"></a>

## dna::FakeDNAReader::getMLControlName

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 494 · function

```
StringView dna::FakeDNAReader::getMLControlName(std::uint16_t index) const
```

AST · строки 494–496

```
495 Возвращает {}
```

<a id="sym-92967"></a>

## dna::FakeDNAReader::getNeuralNetworkCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 498 · function

```
std::uint16_t dna::FakeDNAReader::getNeuralNetworkCount() const
```

AST · строки 498–500

```
499 Возвращает {}
```

<a id="sym-92968"></a>

## dna::FakeDNAReader::getNeuralNetworkIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 502 · function

```
std::uint16_t dna::FakeDNAReader::getNeuralNetworkIndexListCount() const
```

AST · строки 502–504

```
503 Возвращает {}
```

<a id="sym-92969"></a>

## dna::FakeDNAReader::getNeuralNetworkIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 506 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getNeuralNetworkIndicesForLOD(std::uint16_t lod) const
```

AST · строки 506–508

```
507 Возвращает {}
```

<a id="sym-92970"></a>

## dna::FakeDNAReader::getMeshRegionCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 510 · function

```
std::uint16_t dna::FakeDNAReader::getMeshRegionCount(std::uint16_t meshIndex) const
```

AST · строки 510–512

```
511 Возвращает {}
```

<a id="sym-92971"></a>

## dna::FakeDNAReader::getMeshRegionName

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 514 · function

```
StringView dna::FakeDNAReader::getMeshRegionName(std::uint16_t meshIndex,std::uint16_t regionIndex) const
```

AST · строки 514–516

```
515 Возвращает {}
```

<a id="sym-92972"></a>

## dna::FakeDNAReader::getNeuralNetworkIndicesForMeshRegion

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 518 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getNeuralNetworkIndicesForMeshRegion(std::uint16_t meshIndex,std::uint16_t regionIndex) const
```

AST · строки 518–521

```
520 Возвращает {}
```

<a id="sym-92973"></a>

## dna::FakeDNAReader::getNeuralNetworkInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 523 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getNeuralNetworkInputIndices(std::uint16_t neuralNetIndex) const
```

AST · строки 523–525

```
524 Возвращает {}
```

<a id="sym-92974"></a>

## dna::FakeDNAReader::getNeuralNetworkOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 527 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getNeuralNetworkOutputIndices(std::uint16_t neuralNetIndex) const
```

AST · строки 527–529

```
528 Возвращает {}
```

<a id="sym-92975"></a>

## dna::FakeDNAReader::getNeuralNetworkLayerCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 531 · function

```
std::uint16_t dna::FakeDNAReader::getNeuralNetworkLayerCount(std::uint16_t neuralNetIndex) const
```

AST · строки 531–533

```
532 Возвращает {}
```

<a id="sym-92976"></a>

## dna::FakeDNAReader::getNeuralNetworkLayerActivationFunction

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 535 · function

```
ActivationFunction dna::FakeDNAReader::getNeuralNetworkLayerActivationFunction(std::uint16_t neuralNetIndex,std::uint16_t layerIndex) const
```

AST · строки 535–538

```
537 Возвращает {}
```

<a id="sym-92977"></a>

## dna::FakeDNAReader::getNeuralNetworkLayerActivationFunctionParameters

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 540 · function

```
ConstArrayView<float> dna::FakeDNAReader::getNeuralNetworkLayerActivationFunctionParameters(std::uint16_t neuralNetIndex,std::uint16_t layerIndex) const
```

AST · строки 540–543

```
542 Возвращает {}
```

<a id="sym-92978"></a>

## dna::FakeDNAReader::getNeuralNetworkLayerBiases

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 545 · function

```
ConstArrayView<float> dna::FakeDNAReader::getNeuralNetworkLayerBiases(std::uint16_t neuralNetIndex,std::uint16_t layerIndex) const
```

AST · строки 545–547

```
546 Возвращает {}
```

<a id="sym-92979"></a>

## dna::FakeDNAReader::getNeuralNetworkLayerWeights

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 549 · function

```
ConstArrayView<float> dna::FakeDNAReader::getNeuralNetworkLayerWeights(std::uint16_t neuralNetIndex,std::uint16_t layerIndex) const
```

AST · строки 549–551

```
550 Возвращает {}
```

<a id="sym-92980"></a>

## dna::FakeDNAReader::getRBFPoseCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 553 · function

```
std::uint16_t dna::FakeDNAReader::getRBFPoseCount() const
```

AST · строки 553–555

```
554 Возвращает {}
```

<a id="sym-92981"></a>

## dna::FakeDNAReader::getRBFPoseName

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 557 · function

```
StringView dna::FakeDNAReader::getRBFPoseName(std::uint16_t poseIndex) const
```

AST · строки 557–559

```
558 Возвращает {}
```

<a id="sym-92982"></a>

## dna::FakeDNAReader::getRBFPoseJointOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 561 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getRBFPoseJointOutputIndices(std::uint16_t poseIndex) const
```

AST · строки 561–563

```
562 Возвращает {}
```

<a id="sym-92983"></a>

## dna::FakeDNAReader::getRBFPoseBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 565 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getRBFPoseBlendShapeChannelOutputIndices(std::uint16_t poseIndex) const
```

AST · строки 565–567

```
566 Возвращает {}
```

<a id="sym-92984"></a>

## dna::FakeDNAReader::getRBFPoseAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 569 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getRBFPoseAnimatedMapOutputIndices(std::uint16_t poseIndex) const
```

AST · строки 569–571

```
570 Возвращает {}
```

<a id="sym-92985"></a>

## dna::FakeDNAReader::getRBFPoseJointOutputValues

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 573 · function

```
ConstArrayView<float> dna::FakeDNAReader::getRBFPoseJointOutputValues(std::uint16_t poseIndex) const
```

AST · строки 573–575

```
574 Возвращает {}
```

<a id="sym-92986"></a>

## dna::FakeDNAReader::getRBFPoseScale

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 577 · function

```
float dna::FakeDNAReader::getRBFPoseScale(std::uint16_t poseIndex) const
```

AST · строки 577–579

```
578 Возвращает {}
```

<a id="sym-92987"></a>

## dna::FakeDNAReader::getRBFPoseControlCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 581 · function

```
std::uint16_t dna::FakeDNAReader::getRBFPoseControlCount() const
```

AST · строки 581–583

```
582 Возвращает {}
```

<a id="sym-92988"></a>

## dna::FakeDNAReader::getRBFPoseControlName

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 585 · function

```
StringView dna::FakeDNAReader::getRBFPoseControlName(std::uint16_t poseControlIndex) const
```

AST · строки 585–587

```
586 Возвращает {}
```

<a id="sym-92989"></a>

## dna::FakeDNAReader::getRBFPoseInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 589 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getRBFPoseInputControlIndices(std::uint16_t poseIndex) const
```

AST · строки 589–591

```
590 Возвращает {}
```

<a id="sym-92990"></a>

## dna::FakeDNAReader::getRBFPoseOutputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 593 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getRBFPoseOutputControlIndices(std::uint16_t poseIndex) const
```

AST · строки 593–595

```
594 Возвращает {}
```

<a id="sym-92991"></a>

## dna::FakeDNAReader::getRBFPoseOutputControlWeights

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 597 · function

```
ConstArrayView<float> dna::FakeDNAReader::getRBFPoseOutputControlWeights(std::uint16_t poseIndex) const
```

AST · строки 597–599

```
598 Возвращает {}
```

<a id="sym-92992"></a>

## dna::FakeDNAReader::getRBFSolverCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 601 · function

```
std::uint16_t dna::FakeDNAReader::getRBFSolverCount() const
```

AST · строки 601–603

```
602 Возвращает {}
```

<a id="sym-92993"></a>

## dna::FakeDNAReader::getRBFSolverIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 605 · function

```
std::uint16_t dna::FakeDNAReader::getRBFSolverIndexListCount() const
```

AST · строки 605–607

```
606 Возвращает {}
```

<a id="sym-92994"></a>

## dna::FakeDNAReader::getRBFSolverIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 609 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getRBFSolverIndicesForLOD(std::uint16_t lod) const
```

AST · строки 609–611

```
610 Возвращает {}
```

<a id="sym-92995"></a>

## dna::FakeDNAReader::getRBFSolverName

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 613 · function

```
StringView dna::FakeDNAReader::getRBFSolverName(std::uint16_t solverIndex) const
```

AST · строки 613–615

```
614 Возвращает {}
```

<a id="sym-92996"></a>

## dna::FakeDNAReader::getRBFSolverRawControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 617 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getRBFSolverRawControlIndices(std::uint16_t solverIndex) const
```

AST · строки 617–619

```
618 Возвращает {}
```

<a id="sym-92997"></a>

## dna::FakeDNAReader::getRBFSolverPoseIndices

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 621 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNAReader::getRBFSolverPoseIndices(std::uint16_t solverIndex) const
```

AST · строки 621–623

```
622 Возвращает {}
```

<a id="sym-92998"></a>

## dna::FakeDNAReader::getRBFSolverRawControlValues

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 625 · function

```
ConstArrayView<float> dna::FakeDNAReader::getRBFSolverRawControlValues(std::uint16_t solverIndex) const
```

AST · строки 625–627

```
626 Возвращает {}
```

<a id="sym-92999"></a>

## dna::FakeDNAReader::getRBFSolverType

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 629 · function

```
RBFSolverType dna::FakeDNAReader::getRBFSolverType(std::uint16_t solverIndex) const
```

AST · строки 629–631

```
630 Возвращает {}
```

<a id="sym-93000"></a>

## dna::FakeDNAReader::getRBFSolverRadius

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/dnatests/FakeDNAReader.h, строка 633 · function

```
float dna::FakeDNAReader::getRBFSolverRadius(std::uint16_t solverIndex) const
```

AST · строки 633–635

```
634 Возвращает {}
```

