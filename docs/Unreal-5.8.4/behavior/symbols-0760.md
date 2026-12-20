# Записи 759001–760000

[По модулям](README.md) · [Предыдущий том](symbols-0759.md) · [Следующий том](symbols-0761.md)

<a id="sym-759001"></a>

## GfVec4f::GfVec4f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 82 · prototype

```
GfVec4f::GfVec4f(class GfVec4i const & other)
```

[Разбор связанной реализации](symbols-0760.md#sym-759040)

Комментарий исходника

```
Implicitly convert from GfVec4i.
```

<a id="sym-759002"></a>

## GfVec4f::XAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 85 · function

```
GfVec4f GfVec4f::XAxis()
```

AST · строки 85–89

```
86 Объявляет — GfVec4f result(0);
87 Записывает в result[0] значение 1
88 Возвращает result
```

<a id="sym-759003"></a>

## GfVec4f::YAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 91 · function

```
GfVec4f GfVec4f::YAxis()
```

AST · строки 91–95

```
92 Объявляет — GfVec4f result(0);
93 Записывает в result[1] значение 1
94 Возвращает result
```

<a id="sym-759004"></a>

## GfVec4f::ZAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 97 · function

```
GfVec4f GfVec4f::ZAxis()
```

AST · строки 97–101

```
98 Объявляет — GfVec4f result(0);
99 Записывает в result[2] значение 1
100 Возвращает result
```

<a id="sym-759005"></a>

## GfVec4f::WAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 103 · function

```
GfVec4f GfVec4f::WAxis()
```

AST · строки 103–107

```
104 Объявляет — GfVec4f result(0);
105 Записывает в result[3] значение 1
106 Возвращает result
```

<a id="sym-759006"></a>

## GfVec4f::Axis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 111 · function

```
GfVec4f GfVec4f::Axis(size_t i)
```

AST · строки 111–116

```
112 Объявляет — GfVec4f result(0);
113 Если (i < 4)
114   Записывает в result[i] значение 1
115 Возвращает result
```

<a id="sym-759007"></a>

## GfVec4f::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 119 · function

```
GfVec4f & GfVec4f::Set(float s0,float s1,float s2,float s3)
```

Границы Ctags · строки 119–125

```
120 Записывает в _data[0] значение s0
121 Записывает в _data[1] значение s1
122 Записывает в _data[2] значение s2
123 Записывает в _data[3] значение s3
124 Возвращает *this
```

<a id="sym-759008"></a>

## GfVec4f::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 128 · function

```
GfVec4f & GfVec4f::Set(float const * a)
```

Возвращает результат Set с аргументами a[0], a[1], a[2], a[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 128–130

```
129 Возвращает Set(a[0], a[1], a[2], a[3])
```

<a id="sym-759009"></a>

## GfVec4f::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 133 · function

```
float const * GfVec4f::data() const
```

AST · строки 133–133

```
133 Возвращает _data
```

<a id="sym-759010"></a>

## GfVec4f::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 134 · function

```
float * GfVec4f::data()
```

AST · строки 134–134

```
134 Возвращает _data
```

<a id="sym-759011"></a>

## GfVec4f::GetArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 135 · function

```
float const * GfVec4f::GetArray() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает data()
```

<a id="sym-759012"></a>

## GfVec4f::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 138 · function

```
float const & GfVec4f::operator [](size_t i) const
```

Возвращает результат индексирования _data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 138–138

```
138 Возвращает _data[i]
```

<a id="sym-759013"></a>

## GfVec4f::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 139 · function

```
float & GfVec4f::operator [](size_t i)
```

Возвращает результат индексирования _data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 139–139

```
139 Возвращает _data[i]
```

<a id="sym-759014"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 142 · function

```
size_t hash_value(GfVec4f const & vec)
```

Возвращает результат TfHash::Combine с аргументами vec[0], vec[1], vec[2], vec[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–144

```
143 Возвращает TfHash::Combine(vec[0], vec[1], vec[2], vec[3])
```

<a id="sym-759015"></a>

## GfVec4f::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 147 · function

```
bool GfVec4f::operator ==(GfVec4f const & other) const
```

AST · строки 147–152

```
148 Возвращает _data[0] == other[0] && _data[1] == other[1] && _data[2] == other[2] && _data[3] == other[3]
```

<a id="sym-759016"></a>

## GfVec4f::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 153 · function

```
bool GfVec4f::operator !=(GfVec4f const & other) const
```

AST · строки 153–155

```
154 Возвращает !(*this == other)
```

<a id="sym-759017"></a>

## GfVec4f::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 160 · prototype

```
GF_API bool GfVec4f::operator ==(class GfVec4d const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-759018"></a>

## GfVec4f::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 163 · prototype

```
GF_API bool GfVec4f::operator ==(class GfVec4h const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-759019"></a>

## GfVec4f::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 166 · prototype

```
GF_API bool GfVec4f::operator ==(class GfVec4i const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-759020"></a>

## GfVec4f::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 169 · function

```
GfVec4f GfVec4f::operator -() const
```

Возвращает результат GfVec4f с аргументами -_data[0], -_data[1], -_data[2], -_data[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–171

```
170 Возвращает GfVec4f(-_data[0], -_data[1], -_data[2], -_data[3])
```

<a id="sym-759021"></a>

## GfVec4f::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 174 · function

```
GfVec4f & GfVec4f::operator +=(GfVec4f const & other)
```

Границы Ctags · строки 174–180

```
175 Обновляет _data[0] операцией += с other[0]
176 Обновляет _data[1] операцией += с other[1]
177 Обновляет _data[2] операцией += с other[2]
178 Обновляет _data[3] операцией += с other[3]
179 Возвращает *this
```

<a id="sym-759022"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 181 · function

```
GfVec4f operator +(GfVec4f const & l,GfVec4f const & r)
```

AST · строки 181–183

```
182 Возвращает GfVec4f(l) += r
```

<a id="sym-759023"></a>

## GfVec4f::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 186 · function

```
GfVec4f & GfVec4f::operator -=(GfVec4f const & other)
```

Границы Ctags · строки 186–192

```
187 Обновляет _data[0] операцией -= с other[0]
188 Обновляет _data[1] операцией -= с other[1]
189 Обновляет _data[2] операцией -= с other[2]
190 Обновляет _data[3] операцией -= с other[3]
191 Возвращает *this
```

<a id="sym-759024"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 193 · function

```
GfVec4f operator -(GfVec4f const & l,GfVec4f const & r)
```

AST · строки 193–195

```
194 Возвращает GfVec4f(l) -= r
```

<a id="sym-759025"></a>

## GfVec4f::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 198 · function

```
GfVec4f & GfVec4f::operator *=(double s)
```

Границы Ctags · строки 198–204

```
199 Обновляет _data[0] операцией *= с s
200 Обновляет _data[1] операцией *= с s
201 Обновляет _data[2] операцией *= с s
202 Обновляет _data[3] операцией *= с s
203 Возвращает *this
```

<a id="sym-759026"></a>

## GfVec4f::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 205 · function

```
GfVec4f GfVec4f::operator *(double s) const
```

AST · строки 205–207

```
206 Возвращает GfVec4f(*this) *= s
```

<a id="sym-759027"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 208 · function

```
GfVec4f operator *(double s,GfVec4f const & v)
```

AST · строки 208–210

```
209 Возвращает v * s
```

<a id="sym-759028"></a>

## GfVec4f::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 214 · function

```
GfVec4f & GfVec4f::operator /=(double s)
```

Границы Ctags · строки 214–219

```
218 Возвращает *this *= (1.0 / s)
```

<a id="sym-759029"></a>

## GfVec4f::operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 220 · function

```
GfVec4f GfVec4f::operator /(double s) const
```

AST · строки 220–222

```
221 Возвращает *this * (1.0 / s)
```

<a id="sym-759030"></a>

## GfVec4f::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 225 · function

```
float GfVec4f::operator *(GfVec4f const & v) const
```

AST · строки 225–227

```
226 Возвращает _data[0] * v[0] + _data[1] * v[1] + _data[2] * v[2] + _data[3] * v[3]
```

<a id="sym-759031"></a>

## GfVec4f::GetProjection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 233 · function

```
GfVec4f GfVec4f::GetProjection(GfVec4f const & v) const
```

AST · строки 233–235

```
234 Возвращает v * (*this * v)
```

<a id="sym-759032"></a>

## GfVec4f::GetComplement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 242 · function

```
GfVec4f GfVec4f::GetComplement(GfVec4f const & b) const
```

AST · строки 242–244

```
243 Возвращает *this - this->GetProjection(b)
```

<a id="sym-759033"></a>

## GfVec4f::GetLengthSq

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 247 · function

```
float GfVec4f::GetLengthSq() const
```

AST · строки 247–249

```
248 Возвращает *this * *this
```

<a id="sym-759034"></a>

## GfVec4f::GetLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 252 · function

```
float GfVec4f::GetLength() const
```

AST · строки 252–254

```
253 Возвращает GfSqrt(GetLengthSq())
```

<a id="sym-759035"></a>

## GfVec4f::Normalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 264 · function

```
float GfVec4f::Normalize(float eps=GF_MIN_VECTOR_LENGTH)
```

AST · строки 264–270

```
267 Объявляет — float length = GetLength();
268 Обновляет *this операцией /= с (length > eps) ? length : eps
269 Возвращает length
```

<a id="sym-759036"></a>

## GfVec4f::GetNormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 272 · function

```
GfVec4f GfVec4f::GetNormalized(float eps=GF_MIN_VECTOR_LENGTH) const
```

AST · строки 272–276

```
273 Объявляет — GfVec4f normalized(*this);
274 Вызывает normalized.Normalize(eps)
275 Возвращает normalized
```

<a id="sym-759037"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 285 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,GfVec4f const &)
```

Комментарий исходника

```
Output a GfVec4f.
\ingroup group_gf_DebuggingOutput
```

<a id="sym-759038"></a>

## GfVec4f::GfVec4f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 297 · function

```
PXR_NAMESPACE_CLOSE_SCOPE PXR_NAMESPACE_OPEN_SCOPE GfVec4f::GfVec4f(class GfVec4d const & other)
```

AST · строки 297–303

```
299 Записывает в _data[0] значение other[0]
300 Записывает в _data[1] значение other[1]
301 Записывает в _data[2] значение other[2]
302 Записывает в _data[3] значение other[3]
```

<a id="sym-759039"></a>

## GfVec4f::GfVec4f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 305 · function

```
GfVec4f::GfVec4f(class GfVec4h const & other)
```

AST · строки 305–311

```
307 Записывает в _data[0] значение other[0]
308 Записывает в _data[1] значение other[1]
309 Записывает в _data[2] значение other[2]
310 Записывает в _data[3] значение other[3]
```

<a id="sym-759040"></a>

## GfVec4f::GfVec4f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 313 · function

```
GfVec4f::GfVec4f(class GfVec4i const & other)
```

AST · строки 313–319

```
315 Записывает в _data[0] значение other[0]
316 Записывает в _data[1] значение other[1]
317 Записывает в _data[2] значение other[2]
318 Записывает в _data[3] значение other[3]
```

<a id="sym-759041"></a>

## GfCompMult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 323 · function

```
GfVec4f GfCompMult(GfVec4f const & v1,GfVec4f const & v2)
```

Возвращает результат GfVec4f с аргументами  v1[0] * v2[0], v1[1] * v2[1], v1[2] * v2[2], v1[3] * v2[3] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–330

```
324 Возвращает GfVec4f( v1[0] * v2[0], v1[1] * v2[1], v1[2] * v2[2], v1[3] * v2[3] )
```

<a id="sym-759042"></a>

## GfCompDiv

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 334 · function

```
GfVec4f GfCompDiv(GfVec4f const & v1,GfVec4f const & v2)
```

Возвращает результат GfVec4f с аргументами  v1[0] / v2[0], v1[1] / v2[1], v1[2] / v2[2], v1[3] / v2[3] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–341

```
335 Возвращает GfVec4f( v1[0] / v2[0], v1[1] / v2[1], v1[2] / v2[2], v1[3] / v2[3] )
```

<a id="sym-759043"></a>

## GfDot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 345 · function

```
float GfDot(GfVec4f const & v1,GfVec4f const & v2)
```

AST · строки 345–347

```
346 Возвращает v1 * v2
```

<a id="sym-759044"></a>

## GfGetLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 352 · function

```
float GfGetLength(GfVec4f const & v)
```

Возвращает результат v.GetLength без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–355

```
354 Возвращает v.GetLength()
```

<a id="sym-759045"></a>

## GfNormalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 361 · function

```
float GfNormalize(GfVec4f * v,float eps=GF_MIN_VECTOR_LENGTH)
```

Возвращает результат v->Normalize с аргументами eps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–364

```
363 Возвращает v->Normalize(eps)
```

<a id="sym-759046"></a>

## GfGetNormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 370 · function

```
GfVec4f GfGetNormalized(GfVec4f const & v,float eps=GF_MIN_VECTOR_LENGTH)
```

Возвращает результат v.GetNormalized с аргументами eps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–373

```
372 Возвращает v.GetNormalized(eps)
```

<a id="sym-759047"></a>

## GfGetProjection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 380 · function

```
GfVec4f GfGetProjection(GfVec4f const & a,GfVec4f const & b)
```

Возвращает результат a.GetProjection с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–383

```
382 Возвращает a.GetProjection(b)
```

<a id="sym-759048"></a>

## GfGetComplement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 390 · function

```
GfVec4f GfGetComplement(GfVec4f const & a,GfVec4f const & b)
```

Возвращает результат a.GetComplement с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает a.GetComplement(b)
```

<a id="sym-759049"></a>

## GfIsClose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 398 · function

```
bool GfIsClose(GfVec4f const & v1,GfVec4f const & v2,double tolerance)
```

AST · строки 398–402

```
400 Объявляет — GfVec4f delta = v1 - v2;
401 Возвращает delta.GetLengthSq() <= tolerance * tolerance
```

<a id="sym-759050"></a>

## GfVec4h::GfVec4h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 55 · prototype

```
GfVec4h::GfVec4h()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-759051"></a>

## GfVec4h::GfVec4h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 58 · function

```
GfVec4h::GfVec4h(GfHalf value)
```

AST · строки 58–61

```
59 Инициализирует — : _data{ value, value, value, value }
60 Пустое тело функции.
```

<a id="sym-759052"></a>

## GfVec4h::GfVec4h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 64 · function

```
GfVec4h::GfVec4h(GfHalf s0,GfHalf s1,GfHalf s2,GfHalf s3)
```

AST · строки 64–67

```
65 Инициализирует — : _data{ s0, s1, s2, s3 }
66 Пустое тело функции.
```

<a id="sym-759053"></a>

## GfVec4h::GfVec4h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 71 · function

```
GfVec4h::GfVec4h(Scl const * p)
```

AST · строки 71–74

```
72 Инициализирует — : _data{ p[0], p[1], p[2], p[3] }
73 Пустое тело функции.
```

<a id="sym-759054"></a>

## GfVec4h::GfVec4h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 77 · prototype

```
GfVec4h::GfVec4h(class GfVec4d const & other)
```

Комментарий исходника

```
Construct from GfVec4d.
```

<a id="sym-759055"></a>

## GfVec4h::GfVec4h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 80 · prototype

```
GfVec4h::GfVec4h(class GfVec4f const & other)
```

[Разбор связанной реализации](symbols-0760.md#sym-759094)

Комментарий исходника

```
Construct from GfVec4f.
```

<a id="sym-759056"></a>

## GfVec4h::GfVec4h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 83 · prototype

```
GfVec4h::GfVec4h(class GfVec4i const & other)
```

[Разбор связанной реализации](symbols-0760.md#sym-759095)

Комментарий исходника

```
Implicitly convert from GfVec4i.
```

<a id="sym-759057"></a>

## GfVec4h::XAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 86 · function

```
GfVec4h GfVec4h::XAxis()
```

AST · строки 86–90

```
87 Объявляет — GfVec4h result(0);
88 Записывает в result[0] значение 1
89 Возвращает result
```

<a id="sym-759058"></a>

## GfVec4h::YAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 92 · function

```
GfVec4h GfVec4h::YAxis()
```

AST · строки 92–96

```
93 Объявляет — GfVec4h result(0);
94 Записывает в result[1] значение 1
95 Возвращает result
```

<a id="sym-759059"></a>

## GfVec4h::ZAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 98 · function

```
GfVec4h GfVec4h::ZAxis()
```

AST · строки 98–102

```
99 Объявляет — GfVec4h result(0);
100 Записывает в result[2] значение 1
101 Возвращает result
```

<a id="sym-759060"></a>

## GfVec4h::WAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 104 · function

```
GfVec4h GfVec4h::WAxis()
```

AST · строки 104–108

```
105 Объявляет — GfVec4h result(0);
106 Записывает в result[3] значение 1
107 Возвращает result
```

<a id="sym-759061"></a>

## GfVec4h::Axis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 112 · function

```
GfVec4h GfVec4h::Axis(size_t i)
```

AST · строки 112–117

```
113 Объявляет — GfVec4h result(0);
114 Если (i < 4)
115   Записывает в result[i] значение 1
116 Возвращает result
```

<a id="sym-759062"></a>

## GfVec4h::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 120 · function

```
GfVec4h & GfVec4h::Set(GfHalf s0,GfHalf s1,GfHalf s2,GfHalf s3)
```

Границы Ctags · строки 120–126

```
121 Записывает в _data[0] значение s0
122 Записывает в _data[1] значение s1
123 Записывает в _data[2] значение s2
124 Записывает в _data[3] значение s3
125 Возвращает *this
```

<a id="sym-759063"></a>

## GfVec4h::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 129 · function

```
GfVec4h & GfVec4h::Set(GfHalf const * a)
```

Возвращает результат Set с аргументами a[0], a[1], a[2], a[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 129–131

```
130 Возвращает Set(a[0], a[1], a[2], a[3])
```

<a id="sym-759064"></a>

## GfVec4h::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 134 · function

```
GfHalf const * GfVec4h::data() const
```

AST · строки 134–134

```
134 Возвращает _data
```

<a id="sym-759065"></a>

## GfVec4h::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 135 · function

```
GfHalf * GfVec4h::data()
```

AST · строки 135–135

```
135 Возвращает _data
```

<a id="sym-759066"></a>

## GfVec4h::GetArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 136 · function

```
GfHalf const * GfVec4h::GetArray() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает data()
```

<a id="sym-759067"></a>

## GfVec4h::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 139 · function

```
GfHalf const & GfVec4h::operator [](size_t i) const
```

Возвращает результат индексирования _data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 139–139

```
139 Возвращает _data[i]
```

<a id="sym-759068"></a>

## GfVec4h::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 140 · function

```
GfHalf & GfVec4h::operator [](size_t i)
```

Возвращает результат индексирования _data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 140–140

```
140 Возвращает _data[i]
```

<a id="sym-759069"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 143 · function

```
size_t hash_value(GfVec4h const & vec)
```

Возвращает результат TfHash::Combine с аргументами vec[0], vec[1], vec[2], vec[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–145

```
144 Возвращает TfHash::Combine(vec[0], vec[1], vec[2], vec[3])
```

<a id="sym-759070"></a>

## GfVec4h::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 148 · function

```
bool GfVec4h::operator ==(GfVec4h const & other) const
```

AST · строки 148–153

```
149 Возвращает _data[0] == other[0] && _data[1] == other[1] && _data[2] == other[2] && _data[3] == other[3]
```

<a id="sym-759071"></a>

## GfVec4h::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 154 · function

```
bool GfVec4h::operator !=(GfVec4h const & other) const
```

AST · строки 154–156

```
155 Возвращает !(*this == other)
```

<a id="sym-759072"></a>

## GfVec4h::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 161 · prototype

```
GF_API bool GfVec4h::operator ==(class GfVec4d const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-759073"></a>

## GfVec4h::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 164 · prototype

```
GF_API bool GfVec4h::operator ==(class GfVec4f const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-759074"></a>

## GfVec4h::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 167 · prototype

```
GF_API bool GfVec4h::operator ==(class GfVec4i const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-759075"></a>

## GfVec4h::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 170 · function

```
GfVec4h GfVec4h::operator -() const
```

Возвращает результат GfVec4h с аргументами -_data[0], -_data[1], -_data[2], -_data[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–172

```
171 Возвращает GfVec4h(-_data[0], -_data[1], -_data[2], -_data[3])
```

<a id="sym-759076"></a>

## GfVec4h::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 175 · function

```
GfVec4h & GfVec4h::operator +=(GfVec4h const & other)
```

Границы Ctags · строки 175–181

```
176 Обновляет _data[0] операцией += с other[0]
177 Обновляет _data[1] операцией += с other[1]
178 Обновляет _data[2] операцией += с other[2]
179 Обновляет _data[3] операцией += с other[3]
180 Возвращает *this
```

<a id="sym-759077"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 182 · function

```
GfVec4h operator +(GfVec4h const & l,GfVec4h const & r)
```

AST · строки 182–184

```
183 Возвращает GfVec4h(l) += r
```

<a id="sym-759078"></a>

## GfVec4h::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 187 · function

```
GfVec4h & GfVec4h::operator -=(GfVec4h const & other)
```

Границы Ctags · строки 187–193

```
188 Обновляет _data[0] операцией -= с other[0]
189 Обновляет _data[1] операцией -= с other[1]
190 Обновляет _data[2] операцией -= с other[2]
191 Обновляет _data[3] операцией -= с other[3]
192 Возвращает *this
```

<a id="sym-759079"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 194 · function

```
GfVec4h operator -(GfVec4h const & l,GfVec4h const & r)
```

AST · строки 194–196

```
195 Возвращает GfVec4h(l) -= r
```

<a id="sym-759080"></a>

## GfVec4h::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 199 · function

```
GfVec4h & GfVec4h::operator *=(double s)
```

Границы Ctags · строки 199–205

```
200 Обновляет _data[0] операцией *= с s
201 Обновляет _data[1] операцией *= с s
202 Обновляет _data[2] операцией *= с s
203 Обновляет _data[3] операцией *= с s
204 Возвращает *this
```

<a id="sym-759081"></a>

## GfVec4h::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 206 · function

```
GfVec4h GfVec4h::operator *(double s) const
```

AST · строки 206–208

```
207 Возвращает GfVec4h(*this) *= s
```

<a id="sym-759082"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 209 · function

```
GfVec4h operator *(double s,GfVec4h const & v)
```

AST · строки 209–211

```
210 Возвращает v * s
```

<a id="sym-759083"></a>

## GfVec4h::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 215 · function

```
GfVec4h & GfVec4h::operator /=(double s)
```

Границы Ctags · строки 215–220

```
219 Возвращает *this *= (1.0 / s)
```

<a id="sym-759084"></a>

## GfVec4h::operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 221 · function

```
GfVec4h GfVec4h::operator /(double s) const
```

AST · строки 221–223

```
222 Возвращает *this * (1.0 / s)
```

<a id="sym-759085"></a>

## GfVec4h::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 226 · function

```
GfHalf GfVec4h::operator *(GfVec4h const & v) const
```

AST · строки 226–228

```
227 Возвращает _data[0] * v[0] + _data[1] * v[1] + _data[2] * v[2] + _data[3] * v[3]
```

<a id="sym-759086"></a>

## GfVec4h::GetProjection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 234 · function

```
GfVec4h GfVec4h::GetProjection(GfVec4h const & v) const
```

AST · строки 234–236

```
235 Возвращает v * (*this * v)
```

<a id="sym-759087"></a>

## GfVec4h::GetComplement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 243 · function

```
GfVec4h GfVec4h::GetComplement(GfVec4h const & b) const
```

AST · строки 243–245

```
244 Возвращает *this - this->GetProjection(b)
```

<a id="sym-759088"></a>

## GfVec4h::GetLengthSq

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 248 · function

```
GfHalf GfVec4h::GetLengthSq() const
```

AST · строки 248–250

```
249 Возвращает *this * *this
```

<a id="sym-759089"></a>

## GfVec4h::GetLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 253 · function

```
GfHalf GfVec4h::GetLength() const
```

AST · строки 253–255

```
254 Возвращает GfSqrt(GetLengthSq())
```

<a id="sym-759090"></a>

## GfVec4h::Normalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 265 · function

```
GfHalf GfVec4h::Normalize(GfHalf eps=0.001)
```

AST · строки 265–271

```
268 Объявляет — GfHalf length = GetLength();
269 Обновляет *this операцией /= с (length > eps) ? length : eps
270 Возвращает length
```

<a id="sym-759091"></a>

## GfVec4h::GetNormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 273 · function

```
GfVec4h GfVec4h::GetNormalized(GfHalf eps=0.001) const
```

AST · строки 273–277

```
274 Объявляет — GfVec4h normalized(*this);
275 Вызывает normalized.Normalize(eps)
276 Возвращает normalized
```

<a id="sym-759092"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 286 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,GfVec4h const &)
```

Комментарий исходника

```
Output a GfVec4h.
\ingroup group_gf_DebuggingOutput
```

<a id="sym-759093"></a>

## GfVec4h::GfVec4h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 298 · function

```
PXR_NAMESPACE_CLOSE_SCOPE PXR_NAMESPACE_OPEN_SCOPE GfVec4h::GfVec4h(class GfVec4d const & other)
```

AST · строки 298–304

```
300 Записывает в _data[0] значение other[0]
301 Записывает в _data[1] значение other[1]
302 Записывает в _data[2] значение other[2]
303 Записывает в _data[3] значение other[3]
```

<a id="sym-759094"></a>

## GfVec4h::GfVec4h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 306 · function

```
GfVec4h::GfVec4h(class GfVec4f const & other)
```

AST · строки 306–312

```
308 Записывает в _data[0] значение other[0]
309 Записывает в _data[1] значение other[1]
310 Записывает в _data[2] значение other[2]
311 Записывает в _data[3] значение other[3]
```

<a id="sym-759095"></a>

## GfVec4h::GfVec4h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 314 · function

```
GfVec4h::GfVec4h(class GfVec4i const & other)
```

AST · строки 314–320

```
316 Записывает в _data[0] значение other[0]
317 Записывает в _data[1] значение other[1]
318 Записывает в _data[2] значение other[2]
319 Записывает в _data[3] значение other[3]
```

<a id="sym-759096"></a>

## GfCompMult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 324 · function

```
GfVec4h GfCompMult(GfVec4h const & v1,GfVec4h const & v2)
```

Возвращает результат GfVec4h с аргументами  v1[0] * v2[0], v1[1] * v2[1], v1[2] * v2[2], v1[3] * v2[3] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–331

```
325 Возвращает GfVec4h( v1[0] * v2[0], v1[1] * v2[1], v1[2] * v2[2], v1[3] * v2[3] )
```

<a id="sym-759097"></a>

## GfCompDiv

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 335 · function

```
GfVec4h GfCompDiv(GfVec4h const & v1,GfVec4h const & v2)
```

Возвращает результат GfVec4h с аргументами  v1[0] / v2[0], v1[1] / v2[1], v1[2] / v2[2], v1[3] / v2[3] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–342

```
336 Возвращает GfVec4h( v1[0] / v2[0], v1[1] / v2[1], v1[2] / v2[2], v1[3] / v2[3] )
```

<a id="sym-759098"></a>

## GfDot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 346 · function

```
GfHalf GfDot(GfVec4h const & v1,GfVec4h const & v2)
```

AST · строки 346–348

```
347 Возвращает v1 * v2
```

<a id="sym-759099"></a>

## GfGetLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 353 · function

```
GfHalf GfGetLength(GfVec4h const & v)
```

Возвращает результат v.GetLength без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–356

```
355 Возвращает v.GetLength()
```

<a id="sym-759100"></a>

## GfNormalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 362 · function

```
GfHalf GfNormalize(GfVec4h * v,GfHalf eps=0.001)
```

Возвращает результат v->Normalize с аргументами eps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–365

```
364 Возвращает v->Normalize(eps)
```

<a id="sym-759101"></a>

## GfGetNormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 371 · function

```
GfVec4h GfGetNormalized(GfVec4h const & v,GfHalf eps=0.001)
```

Возвращает результат v.GetNormalized с аргументами eps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–374

```
373 Возвращает v.GetNormalized(eps)
```

<a id="sym-759102"></a>

## GfGetProjection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 381 · function

```
GfVec4h GfGetProjection(GfVec4h const & a,GfVec4h const & b)
```

Возвращает результат a.GetProjection с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–384

```
383 Возвращает a.GetProjection(b)
```

<a id="sym-759103"></a>

## GfGetComplement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 391 · function

```
GfVec4h GfGetComplement(GfVec4h const & a,GfVec4h const & b)
```

Возвращает результат a.GetComplement с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает a.GetComplement(b)
```

<a id="sym-759104"></a>

## GfIsClose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4h.h, строка 399 · function

```
bool GfIsClose(GfVec4h const & v1,GfVec4h const & v2,double tolerance)
```

AST · строки 399–403

```
401 Объявляет — GfVec4h delta = v1 - v2;
402 Возвращает delta.GetLengthSq() <= tolerance * tolerance
```

<a id="sym-759105"></a>

## GfVec4i::GfVec4i

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 52 · prototype

```
GfVec4i::GfVec4i()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-759106"></a>

## GfVec4i::GfVec4i

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 55 · function

```
GfVec4i::GfVec4i(int value)
```

AST · строки 55–58

```
56 Инициализирует — : _data{ value, value, value, value }
57 Пустое тело функции.
```

<a id="sym-759107"></a>

## GfVec4i::GfVec4i

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 61 · function

```
GfVec4i::GfVec4i(int s0,int s1,int s2,int s3)
```

AST · строки 61–64

```
62 Инициализирует — : _data{ s0, s1, s2, s3 }
63 Пустое тело функции.
```

<a id="sym-759108"></a>

## GfVec4i::GfVec4i

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 68 · function

```
GfVec4i::GfVec4i(Scl const * p)
```

AST · строки 68–71

```
69 Инициализирует — : _data{ p[0], p[1], p[2], p[3] }
70 Пустое тело функции.
```

<a id="sym-759109"></a>

## GfVec4i::XAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 74 · function

```
GfVec4i GfVec4i::XAxis()
```

AST · строки 74–78

```
75 Объявляет — GfVec4i result(0);
76 Записывает в result[0] значение 1
77 Возвращает result
```

<a id="sym-759110"></a>

## GfVec4i::YAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 80 · function

```
GfVec4i GfVec4i::YAxis()
```

AST · строки 80–84

```
81 Объявляет — GfVec4i result(0);
82 Записывает в result[1] значение 1
83 Возвращает result
```

<a id="sym-759111"></a>

## GfVec4i::ZAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 86 · function

```
GfVec4i GfVec4i::ZAxis()
```

AST · строки 86–90

```
87 Объявляет — GfVec4i result(0);
88 Записывает в result[2] значение 1
89 Возвращает result
```

<a id="sym-759112"></a>

## GfVec4i::WAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 92 · function

```
GfVec4i GfVec4i::WAxis()
```

AST · строки 92–96

```
93 Объявляет — GfVec4i result(0);
94 Записывает в result[3] значение 1
95 Возвращает result
```

<a id="sym-759113"></a>

## GfVec4i::Axis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 100 · function

```
GfVec4i GfVec4i::Axis(size_t i)
```

AST · строки 100–105

```
101 Объявляет — GfVec4i result(0);
102 Если (i < 4)
103   Записывает в result[i] значение 1
104 Возвращает result
```

<a id="sym-759114"></a>

## GfVec4i::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 108 · function

```
GfVec4i & GfVec4i::Set(int s0,int s1,int s2,int s3)
```

Границы Ctags · строки 108–114

```
109 Записывает в _data[0] значение s0
110 Записывает в _data[1] значение s1
111 Записывает в _data[2] значение s2
112 Записывает в _data[3] значение s3
113 Возвращает *this
```

<a id="sym-759115"></a>

## GfVec4i::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 117 · function

```
GfVec4i & GfVec4i::Set(int const * a)
```

Возвращает результат Set с аргументами a[0], a[1], a[2], a[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 117–119

```
118 Возвращает Set(a[0], a[1], a[2], a[3])
```

<a id="sym-759116"></a>

## GfVec4i::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 122 · function

```
int const * GfVec4i::data() const
```

AST · строки 122–122

```
122 Возвращает _data
```

<a id="sym-759117"></a>

## GfVec4i::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 123 · function

```
int * GfVec4i::data()
```

AST · строки 123–123

```
123 Возвращает _data
```

<a id="sym-759118"></a>

## GfVec4i::GetArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 124 · function

```
int const * GfVec4i::GetArray() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает data()
```

<a id="sym-759119"></a>

## GfVec4i::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 127 · function

```
int const & GfVec4i::operator [](size_t i) const
```

Возвращает результат индексирования _data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 127–127

```
127 Возвращает _data[i]
```

<a id="sym-759120"></a>

## GfVec4i::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 128 · function

```
int & GfVec4i::operator [](size_t i)
```

Возвращает результат индексирования _data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 128–128

```
128 Возвращает _data[i]
```

<a id="sym-759121"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 131 · function

```
size_t hash_value(GfVec4i const & vec)
```

Возвращает результат TfHash::Combine с аргументами vec[0], vec[1], vec[2], vec[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–133

```
132 Возвращает TfHash::Combine(vec[0], vec[1], vec[2], vec[3])
```

<a id="sym-759122"></a>

## GfVec4i::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 136 · function

```
bool GfVec4i::operator ==(GfVec4i const & other) const
```

AST · строки 136–141

```
137 Возвращает _data[0] == other[0] && _data[1] == other[1] && _data[2] == other[2] && _data[3] == other[3]
```

<a id="sym-759123"></a>

## GfVec4i::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 142 · function

```
bool GfVec4i::operator !=(GfVec4i const & other) const
```

AST · строки 142–144

```
143 Возвращает !(*this == other)
```

<a id="sym-759124"></a>

## GfVec4i::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 149 · prototype

```
GF_API bool GfVec4i::operator ==(class GfVec4d const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-759125"></a>

## GfVec4i::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 152 · prototype

```
GF_API bool GfVec4i::operator ==(class GfVec4f const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-759126"></a>

## GfVec4i::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 155 · prototype

```
GF_API bool GfVec4i::operator ==(class GfVec4h const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-759127"></a>

## GfVec4i::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 158 · function

```
GfVec4i GfVec4i::operator -() const
```

Возвращает результат GfVec4i с аргументами -_data[0], -_data[1], -_data[2], -_data[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–160

```
159 Возвращает GfVec4i(-_data[0], -_data[1], -_data[2], -_data[3])
```

<a id="sym-759128"></a>

## GfVec4i::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 163 · function

```
GfVec4i & GfVec4i::operator +=(GfVec4i const & other)
```

Границы Ctags · строки 163–169

```
164 Обновляет _data[0] операцией += с other[0]
165 Обновляет _data[1] операцией += с other[1]
166 Обновляет _data[2] операцией += с other[2]
167 Обновляет _data[3] операцией += с other[3]
168 Возвращает *this
```

<a id="sym-759129"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 170 · function

```
GfVec4i operator +(GfVec4i const & l,GfVec4i const & r)
```

AST · строки 170–172

```
171 Возвращает GfVec4i(l) += r
```

<a id="sym-759130"></a>

## GfVec4i::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 175 · function

```
GfVec4i & GfVec4i::operator -=(GfVec4i const & other)
```

Границы Ctags · строки 175–181

```
176 Обновляет _data[0] операцией -= с other[0]
177 Обновляет _data[1] операцией -= с other[1]
178 Обновляет _data[2] операцией -= с other[2]
179 Обновляет _data[3] операцией -= с other[3]
180 Возвращает *this
```

<a id="sym-759131"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 182 · function

```
GfVec4i operator -(GfVec4i const & l,GfVec4i const & r)
```

AST · строки 182–184

```
183 Возвращает GfVec4i(l) -= r
```

<a id="sym-759132"></a>

## GfVec4i::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 187 · function

```
GfVec4i & GfVec4i::operator *=(double s)
```

Границы Ctags · строки 187–193

```
188 Обновляет _data[0] операцией *= с s
189 Обновляет _data[1] операцией *= с s
190 Обновляет _data[2] операцией *= с s
191 Обновляет _data[3] операцией *= с s
192 Возвращает *this
```

<a id="sym-759133"></a>

## GfVec4i::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 194 · function

```
GfVec4i GfVec4i::operator *(double s) const
```

AST · строки 194–196

```
195 Возвращает GfVec4i(*this) *= s
```

<a id="sym-759134"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 197 · function

```
GfVec4i operator *(double s,GfVec4i const & v)
```

AST · строки 197–199

```
198 Возвращает v * s
```

<a id="sym-759135"></a>

## GfVec4i::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 202 · function

```
GfVec4i & GfVec4i::operator /=(int s)
```

Границы Ctags · строки 202–208

```
203 Обновляет _data[0] операцией /= с s
204 Обновляет _data[1] операцией /= с s
205 Обновляет _data[2] операцией /= с s
206 Обновляет _data[3] операцией /= с s
207 Возвращает *this
```

<a id="sym-759136"></a>

## GfVec4i::operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 209 · function

```
GfVec4i GfVec4i::operator /(int s) const
```

AST · строки 209–211

```
210 Возвращает GfVec4i(*this) /= s
```

<a id="sym-759137"></a>

## GfVec4i::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 214 · function

```
int GfVec4i::operator *(GfVec4i const & v) const
```

AST · строки 214–216

```
215 Возвращает _data[0] * v[0] + _data[1] * v[1] + _data[2] * v[2] + _data[3] * v[3]
```

<a id="sym-759138"></a>

## GfVec4i::GetProjection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 222 · function

```
GfVec4i GfVec4i::GetProjection(GfVec4i const & v) const
```

AST · строки 222–224

```
223 Возвращает v * (*this * v)
```

<a id="sym-759139"></a>

## GfVec4i::GetComplement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 231 · function

```
GfVec4i GfVec4i::GetComplement(GfVec4i const & b) const
```

AST · строки 231–233

```
232 Возвращает *this - this->GetProjection(b)
```

<a id="sym-759140"></a>

## GfVec4i::GetLengthSq

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 236 · function

```
int GfVec4i::GetLengthSq() const
```

AST · строки 236–238

```
237 Возвращает *this * *this
```

<a id="sym-759141"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 247 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,GfVec4i const &)
```

Комментарий исходника

```
Output a GfVec4i.
\ingroup group_gf_DebuggingOutput
```

<a id="sym-759142"></a>

## GfCompMult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 252 · function

```
GfVec4i GfCompMult(GfVec4i const & v1,GfVec4i const & v2)
```

Возвращает результат GfVec4i с аргументами  v1[0] * v2[0], v1[1] * v2[1], v1[2] * v2[2], v1[3] * v2[3] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–259

```
253 Возвращает GfVec4i( v1[0] * v2[0], v1[1] * v2[1], v1[2] * v2[2], v1[3] * v2[3] )
```

<a id="sym-759143"></a>

## GfCompDiv

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 263 · function

```
GfVec4i GfCompDiv(GfVec4i const & v1,GfVec4i const & v2)
```

Возвращает результат GfVec4i с аргументами  v1[0] / v2[0], v1[1] / v2[1], v1[2] / v2[2], v1[3] / v2[3] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–270

```
264 Возвращает GfVec4i( v1[0] / v2[0], v1[1] / v2[1], v1[2] / v2[2], v1[3] / v2[3] )
```

<a id="sym-759144"></a>

## GfDot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4i.h, строка 274 · function

```
int GfDot(GfVec4i const & v1,GfVec4i const & v2)
```

AST · строки 274–276

```
275 Возвращает v1 * v2
```

<a id="sym-759145"></a>

## Js_ValueToInt::Apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/converter.h, строка 22 · function

```
ValueType Js_ValueToInt::Apply(const JsValue & value)
```

AST · строки 22–25

```
23 Возвращает value.IsUInt64() ? ValueType(value.GetUInt64()) : ValueType(value.GetInt64())
```

<a id="sym-759146"></a>

## Js_ValueToInt::Apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/converter.h, строка 33 · function

```
ValueType Js_ValueToInt::Apply(const JsValue & value)
```

AST · строки 33–35

```
34 Возвращает ValueType(value.GetInt())
```

<a id="sym-759147"></a>

## JsValueTypeConverter::Convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/converter.h, строка 69 · function

```
ValueType JsValueTypeConverter::Convert(const JsValue & value)
```

Возвращает результат _ToValueType с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–71

```
70 Возвращает _ToValueType(value)
```

<a id="sym-759148"></a>

## JsValueTypeConverter::_ToValueType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/converter.h, строка 75 · function

```
ValueType JsValueTypeConverter::_ToValueType(const JsValue & value)
```

AST · строки 75–96

```
76 Выбор ветви — switch (value.GetType())
77   Ветка JsValue::ObjectType
78     Возвращает ValueType(_ObjectToMap(value.GetJsObject()))
79   Ветка JsValue::ArrayType
80     Возвращает ValueType(_ArrayToVector(value.GetJsArray()))
81   Ветка JsValue::BoolType
82     Возвращает ValueType(value.GetBool())
83   Ветка JsValue::StringType
84     Возвращает ValueType(value.GetString())
85   Ветка JsValue::RealType
86     Возвращает ValueType(value.GetReal())
87   Ветка JsValue::IntType
88     Возвращает Js_ValueToInt<ValueType, MapType, UseInt64>::Apply(value)
89   Ветка JsValue::NullType
90     Возвращает ValueType()
91   Ветка default
92     Вызывает TF_CODING_ERROR("unknown value type")
93     Возвращает ValueType()
```

<a id="sym-759149"></a>

## JsValueTypeConverter::_ObjectToMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/converter.h, строка 99 · function

```
MapType JsValueTypeConverter::_ObjectToMap(const JsObject & object)
```

AST · строки 99–105

```
100 Объявляет — MapType result;
101 Перебор — for (const auto& p : object)
102   Записывает в result[p.first] значение _ToValueType(p.second)
104 Возвращает result
```

<a id="sym-759150"></a>

## JsValueTypeConverter::_ArrayToVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/converter.h, строка 108 · function

```
VectorType JsValueTypeConverter::_ArrayToVector(const JsArray & array)
```

AST · строки 108–115

```
109 Объявляет — VectorType result;
110 Вызывает result.reserve(array.size())
111 Перебор — for (const auto& value : array)
112   Вызывает result.push_back(_ToValueType(value))
114 Возвращает result
```

<a id="sym-759151"></a>

## JsConvertToContainerType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/converter.h, строка 122 · function

```
ValueType JsConvertToContainerType(const JsValue & value)
```

AST · строки 122–124

```
123 Возвращает JsValueTypeConverter<ValueType, MapType>::Convert(value)
```

<a id="sym-759152"></a>

## JsParseError::JsParseError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 28 · function

```
JsParseError::JsParseError()
```

AST · строки 28–28

```
28 Инициализирует — : line(0), column(0)
28 Пустое тело функции.
```

<a id="sym-759153"></a>

## JsParseStream

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 37 · prototype

```
JS_API JsValue JsParseStream(std::istream & istr,JsParseError * error=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-759154"></a>

## JsParseString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 42 · prototype

```
JS_API JsValue JsParseString(const std::string & data,JsParseError * error=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-759155"></a>

## JsWriteToStream

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 47 · prototype

```
JS_API void JsWriteToStream(const JsValue & value,std::ostream & ostr)
```

Реализация для этой записи пока не установлена.

<a id="sym-759156"></a>

## JsWriteToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 51 · prototype

```
JS_API std::string JsWriteToString(const JsValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-759157"></a>

## JsWriter::JsWriter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 68 · prototype

```
JS_API JsWriter::JsWriter(std::ostream & ostr,Style style=Style::Compact)
```

Комментарий исходника

```
Constructor. The lifetime of the /p ostr parameter is assumed to be
longer than the JsWriter instance.
```

<a id="sym-759158"></a>

## JsWriter::~JsWriter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 71 · prototype

```
JS_API JsWriter::~JsWriter()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-759159"></a>

## JsWriter::JsWriter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 74 · prototype

```
JsWriter::JsWriter(const JsWriter &)
```

Явное объявление · строки 74–74

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759160"></a>

## JsWriter::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 75 · prototype

```
JsWriter & JsWriter::operator =(const JsWriter &)
```

Явное объявление · строки 75–75

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759161"></a>

## JsWriter::WriteValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 78 · prototype

```
JS_API bool JsWriter::WriteValue(std::nullptr_t)
```

Комментарий исходника

```
Write a null value.
```

<a id="sym-759162"></a>

## JsWriter::WriteValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 81 · prototype

```
JS_API bool JsWriter::WriteValue(bool b)
```

Комментарий исходника

```
Write a boolean value.
```

<a id="sym-759163"></a>

## JsWriter::WriteValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 84 · prototype

```
JS_API bool JsWriter::WriteValue(int i)
```

Комментарий исходника

```
Write an integer value.
```

<a id="sym-759164"></a>

## JsWriter::WriteValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 87 · prototype

```
JS_API bool JsWriter::WriteValue(unsigned u)
```

Комментарий исходника

```
Write an unsigned integer value.
```

<a id="sym-759165"></a>

## JsWriter::WriteValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 90 · prototype

```
JS_API bool JsWriter::WriteValue(int64_t i)
```

Комментарий исходника

```
Write a 64-bit integer value.
```

<a id="sym-759166"></a>

## JsWriter::WriteValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 93 · prototype

```
JS_API bool JsWriter::WriteValue(uint64_t u)
```

Комментарий исходника

```
Write a 64-bit unsigned integer value.
```

<a id="sym-759167"></a>

## JsWriter::WriteValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 96 · prototype

```
JS_API bool JsWriter::WriteValue(double d)
```

Комментарий исходника

```
Write a double value.
```

<a id="sym-759168"></a>

## JsWriter::WriteValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 99 · prototype

```
JS_API bool JsWriter::WriteValue(const std::string & s)
```

Комментарий исходника

```
Write a string value.
```

<a id="sym-759169"></a>

## JsWriter::WriteValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 102 · prototype

```
JS_API bool JsWriter::WriteValue(const char * s)
```

Комментарий исходника

```
Write a string value.
```

<a id="sym-759170"></a>

## JsWriter::WriteValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 106 · function

```
bool JsWriter::WriteValue(const char (& s)[N])
```

Возвращает результат _String с аргументами s, N-1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает _String(s, N-1)
```

<a id="sym-759171"></a>

## JsWriter::BeginObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 109 · prototype

```
JS_API bool JsWriter::BeginObject()
```

Комментарий исходника

```
Write the start of an object.
```

<a id="sym-759172"></a>

## JsWriter::WriteKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 112 · prototype

```
JS_API bool JsWriter::WriteKey(const std::string &)
```

Комментарий исходника

```
Write an object key.
```

<a id="sym-759173"></a>

## JsWriter::WriteKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 115 · prototype

```
JS_API bool JsWriter::WriteKey(const char *)
```

Комментарий исходника

```
Write an object key.
```

<a id="sym-759174"></a>

## JsWriter::WriteKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 119 · function

```
bool JsWriter::WriteKey(const char (& s)[N])
```

Возвращает результат _Key с аргументами s, N-1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает _Key(s, N-1)
```

<a id="sym-759175"></a>

## JsWriter::WriteKeyValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 123 · function

```
void JsWriter::WriteKeyValue(K && k,V && v)
```

AST · строки 123–125

```
124 Вызывает _WriteObjectFields(std::forward<K>(k), std::forward<V>(v))
```

<a id="sym-759176"></a>

## JsWriter::EndObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 128 · prototype

```
JS_API bool JsWriter::EndObject()
```

Комментарий исходника

```
Write the end of an object.
```

<a id="sym-759177"></a>

## JsWriter::BeginArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 131 · prototype

```
JS_API bool JsWriter::BeginArray()
```

Комментарий исходника

```
Write the start of an array.
```

<a id="sym-759178"></a>

## JsWriter::EndArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 134 · prototype

```
JS_API bool JsWriter::EndArray()
```

Комментарий исходника

```
Write the end of an array.
```

<a id="sym-759179"></a>

## JsWriter::WriteArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 138 · function

```
void JsWriter::WriteArray(const Container & c)
```

AST · строки 138–144

```
139 Вызывает BeginArray()
140 Перебор — for (const auto& i : c)
141   Вызывает WriteValue(i)
143 Вызывает EndArray()
```

<a id="sym-759180"></a>

## JsWriter::WriteArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 149 · function

```
void JsWriter::WriteArray(const Container & c,const ItemWriteFn & f)
```

AST · строки 149–155

```
150 Вызывает BeginArray()
151 Перебор — for (const auto& i : c)
152   Вызывает f(*this, i)
154 Вызывает EndArray()
```

<a id="sym-759181"></a>

## JsWriter::WriteArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 160 · function

```
void JsWriter::WriteArray(const Iterator & begin,const Iterator & end,const ItemWriteFn & f)
```

AST · строки 160–167

```
162 Вызывает BeginArray()
163 Цикл — for (Iterator i = begin; i != end; ++i)
164   Вызывает f(*this, i)
166 Вызывает EndArray()
```

<a id="sym-759182"></a>

## JsWriter::WriteObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 173 · function

```
void JsWriter::WriteObject(T &&...f)
```

AST · строки 173–179

```
174 Операция — static_assert(sizeof...(T) %2 == 0, "Arguments must come in key value pairs");
176 Вызывает BeginObject()
177 Вызывает _WriteObjectFields(std::forward<T>(f)...)
178 Вызывает EndObject()
```

<a id="sym-759183"></a>

## JsWriter::WriteValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 184 · prototype

```
bool JsWriter::WriteValue(T)
```

Явное объявление · строки 184–184

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759184"></a>

## JsWriter::_String

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 186 · prototype

```
JS_API bool JsWriter::_String(const char * s,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-759185"></a>

## JsWriter::_Key

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 187 · prototype

```
JS_API bool JsWriter::_Key(const char * s,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-759186"></a>

## JsWriter::_WriteObjectFields

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 190 · function

```
decltype(WriteValue (std::forward<T> (v)),void ()) JsWriter::_WriteObjectFields(KeyType && key,T && v)
```

AST · строки 190–194

```
192 Вызывает WriteKey(std::forward<KeyType>(key))
193 Вызывает WriteValue(std::forward<T>(v))
```

<a id="sym-759187"></a>

## JsWriter::_WriteObjectFields

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 197 · function

```
decltype(v (std::declval<JsWriter &> ()),void ()) JsWriter::_WriteObjectFields(KeyType && key,T && v)
```

AST · строки 197–201

```
199 Вызывает WriteKey(std::forward<KeyType>(key))
200 Вызывает v(*this)
```

<a id="sym-759188"></a>

## JsWriter::_WriteObjectFields

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 204 · function

```
void JsWriter::_WriteObjectFields(Key0 && key0,T0 && f0,T &&...f)
```

AST · строки 204–207

```
205 Вызывает _WriteObjectFields(std::forward<Key0>(key0), std::forward<T0>(f0))
206 Вызывает _WriteObjectFields(std::forward<T>(f)...)
```

<a id="sym-759189"></a>

## JsWriteValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/json.h, строка 214 · prototype

```
JS_API void JsWriteValue(JsWriter * writer,const JsValue & value)
```

Комментарий исходника

```
Write a json value.
```

<a id="sym-759190"></a>

## JsFindValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/utils.h, строка 28 · prototype

```
JS_API JsOptionalValue JsFindValue(const JsObject & object,const std::string & key,const JsOptionalValue & defaultValue=std::nullopt)
```

Реализация для этой записи пока не установлена.

<a id="sym-759191"></a>

## JsValue::JsValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 61 · prototype

```
JS_API JsValue::JsValue()
```

Комментарий исходника

```
Constructs a null value.
```

<a id="sym-759192"></a>

## JsValue::JsValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 64 · prototype

```
JS_API JsValue::JsValue(const JsObject & value)
```

Комментарий исходника

```
Constructs a value holding the given object.
```

<a id="sym-759193"></a>

## JsValue::JsValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 67 · prototype

```
JS_API JsValue::JsValue(JsObject && value)
```

Комментарий исходника

```
Constructs a value holding the given object rvalue reference.
```

<a id="sym-759194"></a>

## JsValue::JsValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 70 · prototype

```
JS_API JsValue::JsValue(const JsArray & value)
```

Комментарий исходника

```
Constructs a value holding the given array.
```

<a id="sym-759195"></a>

## JsValue::JsValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 73 · prototype

```
JS_API JsValue::JsValue(JsArray && value)
```

Комментарий исходника

```
Constructs a value holding the given array rvalue reference.
```

<a id="sym-759196"></a>

## JsValue::JsValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 76 · prototype

```
JS_API JsValue::JsValue(const char * value)
```

Комментарий исходника

```
Constructs a value holding the given char array as a std::string.
```

<a id="sym-759197"></a>

## JsValue::JsValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 79 · prototype

```
JS_API JsValue::JsValue(const std::string & value)
```

Комментарий исходника

```
Constructs a value holding the given std::string.
```

<a id="sym-759198"></a>

## JsValue::JsValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 82 · prototype

```
JS_API JsValue::JsValue(std::string && value)
```

Комментарий исходника

```
Constructs a value holding the given std::string rvalue reference.
```

<a id="sym-759199"></a>

## JsValue::JsValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 85 · prototype

```
JS_API JsValue::JsValue(bool value)
```

Комментарий исходника

```
Constructs a value holding a bool.
```

<a id="sym-759200"></a>

## JsValue::JsValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 88 · prototype

```
JS_API JsValue::JsValue(int value)
```

Комментарий исходника

```
Constructs a value holding a signed integer.
```

<a id="sym-759201"></a>

## JsValue::JsValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 91 · prototype

```
JS_API JsValue::JsValue(int64_t value)
```

Комментарий исходника

```
Constructs a value holding a 64-bit signed integer.
```

<a id="sym-759202"></a>

## JsValue::JsValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 94 · prototype

```
JS_API JsValue::JsValue(uint64_t value)
```

Комментарий исходника

```
Constructs a value holding a 64-bit unsigned integer.
```

<a id="sym-759203"></a>

## JsValue::JsValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 97 · prototype

```
JS_API JsValue::JsValue(double value)
```

Комментарий исходника

```
Constructs a value holding a double.
```

<a id="sym-759204"></a>

## JsValue::GetJsObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 102 · prototype

```
JS_API const JsObject & JsValue::GetJsObject() const
```

Комментарий исходника

```
Returns the object held by this value. If this value is not holding an
object, this method raises a coding error and an empty object is
returned.
```

<a id="sym-759205"></a>

## JsValue::GetJsArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 107 · prototype

```
JS_API const JsArray & JsValue::GetJsArray() const
```

Комментарий исходника

```
Returns the array held by this value. If this value is not holding an
array, this method raises a coding error and an empty array is
returned.
```

<a id="sym-759206"></a>

## JsValue::GetString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 112 · prototype

```
JS_API const std::string & JsValue::GetString() const
```

Комментарий исходника

```
Returns the string held by this value. If this value is not holding a
string, this method raises a coding error and an empty string is
returned.
```

<a id="sym-759207"></a>

## JsValue::GetBool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 116 · prototype

```
JS_API bool JsValue::GetBool() const
```

Комментарий исходника

```
Returns the bool held by this value. If this value is not holding a
bool, this method raises a coding error and false is returned.
```

<a id="sym-759208"></a>

## JsValue::GetInt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 122 · prototype

```
JS_API int JsValue::GetInt() const
```

Комментарий исходника

```
Returns the integer held by this value. If this value is not holding
an int, this method raises a coding error and zero is returned. If the
value is holding a 64-bit integer larger than the platform int may
hold, the value is truncated.
```

<a id="sym-759209"></a>

## JsValue::GetInt64

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 127 · prototype

```
JS_API int64_t JsValue::GetInt64() const
```

Комментарий исходника

```
Returns the 64-bit integer held by this value. If this value is not
holding a 64-bit integer, this method raises a coding error and zero
is returned.
```

<a id="sym-759210"></a>

## JsValue::GetUInt64

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 132 · prototype

```
JS_API uint64_t JsValue::GetUInt64() const
```

Комментарий исходника

```
Returns the 64-bit unsigned integer held by this value. If this value
is not holding a 64-bit unsigned integer, this method raises a coding
error and zero is returned.
```

<a id="sym-759211"></a>

## JsValue::GetReal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 136 · prototype

```
JS_API double JsValue::GetReal() const
```

Комментарий исходника

```
Returns the double held by this value. If this value is not holding a
double, this method raises a coding error and zero is returned.
```

<a id="sym-759212"></a>

## JsValue::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 152 · function

```
ReturnType JsValue::Get() const
```

AST · строки 152–154

```
153 Возвращает _Get(static_cast<T*>(nullptr))
```

<a id="sym-759213"></a>

## JsValue::GetArrayOf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 163 · prototype

```
std::vector<T> JsValue::GetArrayOf() const
```

[Разбор связанной реализации](symbols-0760.md#sym-759255)

Комментарий исходника

```
Returns a vector holding the elements of this value's array that
correspond to the C++ type specified as the template parameter.
If this value is not holding an array, an empty vector is returned.
If any of the array's elements does not correspond to the C++ type,
it is replaced with the default value used by the Get functions above.
In both cases, a coding error will be raised.
```

<a id="sym-759214"></a>

## JsValue::GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 166 · prototype

```
JS_API Type JsValue::GetType() const
```

Комментарий исходника

```
Returns the type of this value.
```

<a id="sym-759215"></a>

## JsValue::GetTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 169 · prototype

```
JS_API std::string JsValue::GetTypeName() const
```

Комментарий исходника

```
Returns a display name for the type of this value.
```

<a id="sym-759216"></a>

## JsValue::IsObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 172 · prototype

```
JS_API bool JsValue::IsObject() const
```

Комментарий исходника

```
Returns true if this value is holding an object type.
```

<a id="sym-759217"></a>

## JsValue::IsArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 175 · prototype

```
JS_API bool JsValue::IsArray() const
```

Комментарий исходника

```
Returns true if this value is holding an array type.
```

<a id="sym-759218"></a>

## JsValue::IsString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 178 · prototype

```
JS_API bool JsValue::IsString() const
```

Комментарий исходника

```
Returns true if this value is holding a string type.
```

<a id="sym-759219"></a>

## JsValue::IsBool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 181 · prototype

```
JS_API bool JsValue::IsBool() const
```

Комментарий исходника

```
Returns true if this value is holding a boolean type.
```

<a id="sym-759220"></a>

## JsValue::IsInt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 184 · prototype

```
JS_API bool JsValue::IsInt() const
```

Комментарий исходника

```
Returns true if this value is holding an integer type.
```

<a id="sym-759221"></a>

## JsValue::IsReal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 187 · prototype

```
JS_API bool JsValue::IsReal() const
```

Комментарий исходника

```
Returns true if this value is holding a real type.
```

<a id="sym-759222"></a>

## JsValue::IsUInt64

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 190 · prototype

```
JS_API bool JsValue::IsUInt64() const
```

Комментарий исходника

```
Returns true if this value is holding a 64-bit unsigned integer.
```

<a id="sym-759223"></a>

## JsValue::Is

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 195 · function

```
bool JsValue::Is() const
```

AST · строки 195–197

```
196 Возвращает _Is(static_cast<T*>(nullptr))
```

<a id="sym-759224"></a>

## JsValue::IsArrayOf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 202 · prototype

```
bool JsValue::IsArrayOf() const
```

[Разбор связанной реализации](symbols-0760.md#sym-759257)

Комментарий исходника

```
Returns true if this value is holding an array whose elements all
correspond to the C++ type specified as the template parameter.
```

<a id="sym-759225"></a>

## JsValue::IsNull

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 205 · prototype

```
JS_API bool JsValue::IsNull() const
```

Комментарий исходника

```
Returns true if this value is null, false otherwise.
```

<a id="sym-759226"></a>

## JsValue::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 208 · prototype

```
JS_API JsValue::operator bool() const
```

Комментарий исходника

```
Evaluates to true if this value is not null.
```

<a id="sym-759227"></a>

## JsValue::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 212 · prototype

```
JS_API bool JsValue::operator ==(const JsValue & other) const
```

Комментарий исходника

```
Returns true of both values hold the same type and the underlying held
values are equal.
```

<a id="sym-759228"></a>

## JsValue::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 216 · prototype

```
JS_API bool JsValue::operator !=(const JsValue & other) const
```

Комментарий исходника

```
Returns true if values are of different type, or the underlying held
values are not equal.
```

<a id="sym-759229"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 219 · function

```
void swap(JsValue & lhs,JsValue & rhs)
```

Передаёт управление lhs._value.swap с аргументами rhs._value. Сам вызов записан как отдельная инструкция.

AST · строки 219–221

```
220 Вызывает lhs._value.swap(rhs._value)
```

<a id="sym-759230"></a>

## JsValue::_Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 228 · function

```
T JsValue::_Get(T *) const
```

AST · строки 228–232

```
229 Операция — static_assert(_InvalidTypeHelper<T>::value, "Invalid type for JsValue");
231 Возвращает T()
```

<a id="sym-759231"></a>

## JsValue::_Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 234 · function

```
const JsObject & JsValue::_Get(JsObject *) const
```

Возвращает результат GetJsObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 234–234

```
234 Возвращает GetJsObject()
```

<a id="sym-759232"></a>

## JsValue::_Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 235 · function

```
const JsArray & JsValue::_Get(JsArray *) const
```

Возвращает результат GetJsArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 235–235

```
235 Возвращает GetJsArray()
```

<a id="sym-759233"></a>

## JsValue::_Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 236 · function

```
const std::string & JsValue::_Get(std::string *) const
```

Возвращает результат GetString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 236–236

```
236 Возвращает GetString()
```

<a id="sym-759234"></a>

## JsValue::_Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 237 · function

```
bool JsValue::_Get(bool *) const
```

Возвращает результат GetBool без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–237

```
237 Возвращает GetBool()
```

<a id="sym-759235"></a>

## JsValue::_Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 238 · function

```
int JsValue::_Get(int *) const
```

Возвращает результат GetInt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–238

```
238 Возвращает GetInt()
```

<a id="sym-759236"></a>

## JsValue::_Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 239 · function

```
int64_t JsValue::_Get(int64_t *) const
```

Возвращает результат GetInt64 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–239

```
239 Возвращает GetInt64()
```

<a id="sym-759237"></a>

## JsValue::_Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 240 · function

```
uint64_t JsValue::_Get(uint64_t *) const
```

Возвращает результат GetUInt64 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–240

```
240 Возвращает GetUInt64()
```

<a id="sym-759238"></a>

## JsValue::_Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 241 · function

```
double JsValue::_Get(double *) const
```

Возвращает результат GetReal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–241

```
241 Возвращает GetReal()
```

<a id="sym-759239"></a>

## JsValue::_Is

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 244 · function

```
bool JsValue::_Is(T *) const
```

AST · строки 244–248

```
245 Операция — static_assert(_InvalidTypeHelper<T>::value, "Invalid type for JsValue");
247 Возвращает false
```

<a id="sym-759240"></a>

## JsValue::_Is

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 250 · function

```
bool JsValue::_Is(JsObject *) const
```

Возвращает результат IsObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–250

```
250 Возвращает IsObject()
```

<a id="sym-759241"></a>

## JsValue::_Is

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 251 · function

```
bool JsValue::_Is(JsArray *) const
```

Возвращает результат IsArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–251

```
251 Возвращает IsArray()
```

<a id="sym-759242"></a>

## JsValue::_Is

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 252 · function

```
bool JsValue::_Is(std::string *) const
```

Возвращает результат IsString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–252

```
252 Возвращает IsString()
```

<a id="sym-759243"></a>

## JsValue::_Is

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 253 · function

```
bool JsValue::_Is(bool *) const
```

Возвращает результат IsBool без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–253

```
253 Возвращает IsBool()
```

<a id="sym-759244"></a>

## JsValue::_Is

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 254 · function

```
bool JsValue::_Is(int *) const
```

Возвращает результат IsInt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–254

```
254 Возвращает IsInt()
```

<a id="sym-759245"></a>

## JsValue::_Is

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 255 · function

```
bool JsValue::_Is(int64_t *) const
```

Возвращает результат IsInt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–255

```
255 Возвращает IsInt()
```

<a id="sym-759246"></a>

## JsValue::_Is

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 256 · function

```
bool JsValue::_Is(uint64_t *) const
```

Возвращает результат IsUInt64 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–256

```
256 Возвращает IsUInt64()
```

<a id="sym-759247"></a>

## JsValue::_Is

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 257 · function

```
bool JsValue::_Is(double *) const
```

Возвращает результат IsReal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–257

```
257 Возвращает IsReal()
```

<a id="sym-759248"></a>

## JsValue::_HolderBase::_HolderBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 273 · prototype

```
JsValue::_HolderBase::_HolderBase()
```

Явное объявление · строки 273–273

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-759249"></a>

## JsValue::_HolderBase::~_HolderBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 274 · prototype

```
JsValue::_HolderBase::~_HolderBase()
```

Явное объявление · строки 274–274

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-759250"></a>

## JsValue::TfDelegatedCountIncrement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 277 · function

```
void JsValue::TfDelegatedCountIncrement(const _HolderBase * h)
```

Передаёт управление h->_refCount.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 277–279

```
278 Вызывает h->_refCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-759251"></a>

## JsValue::TfDelegatedCountDecrement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 281 · function

```
void JsValue::TfDelegatedCountDecrement(const _HolderBase * h)
```

AST · строки 281–287

```
282 Объявляет — const int rc = h->_refCount.fetch_sub(1, std::memory_order_release);
283 Если (rc == 1)
284   Вызывает std::atomic_thread_fence(std::memory_order_acquire)
285   Вызывает _Delete(h)
```

<a id="sym-759252"></a>

## JsValue::_HolderBase::_Delete

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 289 · prototype

```
JS_API void JsValue::_HolderBase::_Delete(const _HolderBase *)
```

Реализация для этой записи пока не установлена.

<a id="sym-759253"></a>

## JsValue::_JsNull::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 302 · function

```
bool JsValue::_JsNull::operator ==(const _JsNull & v) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 302–304

```
303 Возвращает true
```

<a id="sym-759254"></a>

## JsValue::_JsNull::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 305 · function

```
bool JsValue::_JsNull::operator !=(const _JsNull & v) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 305–307

```
306 Возвращает false
```

<a id="sym-759255"></a>

## JsValue::GetArrayOf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 323 · function

```
std::vector<T> JsValue::GetArrayOf() const
```

AST · строки 323–330

```
325 Объявляет — const JsArray& array = GetJsArray();
326 Объявляет — std::vector<T> result(array.size());
327 Вызывает std::transform(array.begin(), array.end(), result.begin(), [](const JsValue& v) { return v.Get<T>(); })
329 Возвращает result
```

<a id="sym-759256"></a>

## JsValue::GetArrayOf::__anon4a1c6c470102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 328 · function

```
JsValue::GetArrayOf::__anon4a1c6c470102(const JsValue& v)
```

Лямбда AST · строки 328–328

```
328 Захват лямбды — []
328 Возвращает v.Get<T>()
```

<a id="sym-759257"></a>

## JsValue::IsArrayOf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 333 · function

```
bool JsValue::IsArrayOf() const
```

AST · строки 333–341

```
335 Если (!IsArray())
336   Возвращает false
338 Объявляет — const JsArray& array = GetJsArray();
339 Возвращает std::all_of(array.begin(), array.end(), [](const JsValue& v) { return v.Is<T>(); })
```

<a id="sym-759258"></a>

## JsValue::IsArrayOf::__anon4a1c6c470202

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/js/value.h, строка 340 · function

```
JsValue::IsArrayOf::__anon4a1c6c470202(const JsValue& v)
```

Лямбда AST · строки 340–340

```
340 Захват лямбды — []
340 Возвращает v.Is<T>()
```

<a id="sym-759259"></a>

## PXR_PEGTL_NAMESPACE::internal::make_argv_source

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/argv_input.hpp, строка 21 · function

```
std::string PXR_PEGTL_NAMESPACE::internal::make_argv_source(const std::size_t argn)
```

AST · строки 21–26

```
23 Объявляет — std::ostringstream oss;
24 Операция — oss << "argv[" << argn << ']'
25 Возвращает std::move( oss ).str()
```

<a id="sym-759260"></a>

## PXR_PEGTL_NAMESPACE::argv_input::argv_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/argv_input.hpp, строка 35 · function

```
PXR_PEGTL_NAMESPACE::argv_input::argv_input(char ** argv,const std::size_t argn,T && in_source)
```

AST · строки 35–37

```
36 Инициализирует — : memory_input< P, Eol >( static_cast< const char* >( argv[ argn ] ), std::forward< T >( in_source ) )
37 Пустое тело функции.
```

<a id="sym-759261"></a>

## PXR_PEGTL_NAMESPACE::argv_input::argv_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/argv_input.hpp, строка 39 · function

```
PXR_PEGTL_NAMESPACE::argv_input::argv_input(char ** argv,const std::size_t argn)
```

AST · строки 39–41

```
40 Инициализирует — : argv_input( argv, argn, internal::make_argv_source( argn ) )
41 Пустое тело функции.
```

<a id="sym-759262"></a>

## PXR_PEGTL_NAMESPACE::argv_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/argv_input.hpp, строка 45 · prototype

```
PXR_PEGTL_NAMESPACE::argv_input(Ts &&...)
```

Реализация для этой записи пока не установлена.

<a id="sym-759263"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::buffer_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 52 · function

```
PXR_PEGTL_NAMESPACE::buffer_input::buffer_input(T && in_source,const std::size_t maximum,As &&...as)
```

AST · строки 52–62

```
53 Инициализирует — : m_reader( std::forward< As >( as )... ), m_maximum( maximum + Chunk ), m_buffer( new char[ maximum + Chunk ] ), m_current( m_buffer.get() ), m_end( m_buffer.get() ), m_source( std::forward< T >( in_source ) )
60 Операция — static_assert( Chunk != 0, "zero chunk size not implemented" );
61 Вызывает assert( m_maximum > maximum )
```

<a id="sym-759264"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::buffer_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 64 · prototype

```
PXR_PEGTL_NAMESPACE::buffer_input::buffer_input(const buffer_input &)
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759265"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::buffer_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 65 · prototype

```
PXR_PEGTL_NAMESPACE::buffer_input::buffer_input(buffer_input &&)
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759266"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::~buffer_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 67 · prototype

```
PXR_PEGTL_NAMESPACE::buffer_input::~buffer_input()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-759267"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 69 · prototype

```
buffer_input & PXR_PEGTL_NAMESPACE::buffer_input::operator =(const buffer_input &)
```

Явное объявление · строки 69–69

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759268"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 70 · prototype

```
buffer_input & PXR_PEGTL_NAMESPACE::buffer_input::operator =(buffer_input &&)
```

Явное объявление · строки 70–70

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759269"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 72 · function

```
bool PXR_PEGTL_NAMESPACE::buffer_input::empty()
```

AST · строки 72–76

```
74 Вызывает require( 1 )
75 Возвращает m_current.data == m_end
```

<a id="sym-759270"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 78 · function

```
std::size_t PXR_PEGTL_NAMESPACE::buffer_input::size(const std::size_t amount)
```

AST · строки 78–82

```
80 Вызывает require( amount )
81 Возвращает buffer_occupied()
```

<a id="sym-759271"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::current

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 84 · function

```
const char * PXR_PEGTL_NAMESPACE::buffer_input::current() const
```

AST · строки 84–87

```
86 Возвращает m_current.data
```

<a id="sym-759272"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 89 · function

```
const char * PXR_PEGTL_NAMESPACE::buffer_input::end(const std::size_t amount)
```

AST · строки 89–93

```
91 Вызывает require( amount )
92 Возвращает m_end
```

<a id="sym-759273"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::byte

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 95 · function

```
std::size_t PXR_PEGTL_NAMESPACE::buffer_input::byte() const
```

AST · строки 95–98

```
97 Возвращает m_current.byte
```

<a id="sym-759274"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::line

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 100 · function

```
std::size_t PXR_PEGTL_NAMESPACE::buffer_input::line() const
```

AST · строки 100–103

```
102 Возвращает m_current.line
```

<a id="sym-759275"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::column

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 105 · function

```
std::size_t PXR_PEGTL_NAMESPACE::buffer_input::column() const
```

AST · строки 105–108

```
107 Возвращает m_current.column
```

<a id="sym-759276"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::source

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 110 · function

```
const Source & PXR_PEGTL_NAMESPACE::buffer_input::source() const
```

Границы Ctags · строки 110–113

```
112 Возвращает m_source
```

<a id="sym-759277"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::peek_char

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 115 · function

```
char PXR_PEGTL_NAMESPACE::buffer_input::peek_char(const std::size_t offset=0) const
```

AST · строки 115–118

```
117 Возвращает m_current.data[ offset ]
```

<a id="sym-759278"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::peek_uint8

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 120 · function

```
std::uint8_t PXR_PEGTL_NAMESPACE::buffer_input::peek_uint8(const std::size_t offset=0) const
```

AST · строки 120–123

```
122 Возвращает static_cast< std::uint8_t >( peek_char( offset ) )
```

<a id="sym-759279"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::bump

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 125 · function

```
void PXR_PEGTL_NAMESPACE::buffer_input::bump(const std::size_t in_count=1)
```

Передаёт управление internal::bump с аргументами  m_current, in_count, Eol::ch . Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает internal::bump( m_current, in_count, Eol::ch )
```

<a id="sym-759280"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::bump_in_this_line

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 130 · function

```
void PXR_PEGTL_NAMESPACE::buffer_input::bump_in_this_line(const std::size_t in_count=1)
```

Передаёт управление internal::bump_in_this_line с аргументами  m_current, in_count . Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает internal::bump_in_this_line( m_current, in_count )
```

<a id="sym-759281"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::bump_to_next_line

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 135 · function

```
void PXR_PEGTL_NAMESPACE::buffer_input::bump_to_next_line(const std::size_t in_count=1)
```

Передаёт управление internal::bump_to_next_line с аргументами  m_current, in_count . Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает internal::bump_to_next_line( m_current, in_count )
```

<a id="sym-759282"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::discard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 140 · function

```
void PXR_PEGTL_NAMESPACE::buffer_input::discard()
```

AST · строки 140–148

```
142 Если ( m_current.data > m_buffer.get() + Chunk )
143   Объявляет — const auto s = m_end - m_current.data;
144   Вызывает std::memmove( m_buffer.get(), m_current.data, s )
145   Записывает в m_current.data значение m_buffer.get()
146   Записывает в m_end значение m_buffer.get() + s
```

<a id="sym-759283"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::require

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 150 · function

```
void PXR_PEGTL_NAMESPACE::buffer_input::require(const std::size_t amount)
```

AST · строки 150–166

```
152 Если ( m_current.data + amount <= m_end )
153   Завершает вызов без значения
155 Если ( m_current.data + amount > m_buffer.get() + m_maximum )
156   Ветка препроцессора — #if defined( __cpp_exceptions )
157     Выбрасывает исключение — throw std::overflow_error( "require() beyond end of buffer" );
158     Ветка препроцессора — #else
159       Вызывает std::fputs( "overflow error: require() beyond end of buffer\n", stderr )
160       Вызывает std::terminate()
163 Если ( const auto r = m_reader( m_end, ( std::min )( buffer_free_after_end(), ( std::max )( amount - buffer_occupied(), Chunk ) ) ) )
164   Обновляет m_end операцией += с r
```

<a id="sym-759284"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::mark

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 169 · function

```
internal::marker<iterator_t,M> PXR_PEGTL_NAMESPACE::buffer_input::mark()
```

AST · строки 169–172

```
171 Возвращает internal::marker< iterator_t, M >( m_current )
```

<a id="sym-759285"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::position

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 174 · function

```
PXR_PEGTL_NAMESPACE::position PXR_PEGTL_NAMESPACE::buffer_input::position(const iterator_t & it) const
```

Возвращает результат PXR_PEGTL_NAMESPACE::position с аргументами  it, m_source . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает PXR_PEGTL_NAMESPACE::position( it, m_source )
```

<a id="sym-759286"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::position

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 179 · function

```
PXR_PEGTL_NAMESPACE::position PXR_PEGTL_NAMESPACE::buffer_input::position() const
```

Возвращает результат position с аргументами  m_current . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает position( m_current )
```

<a id="sym-759287"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 184 · function

```
const iterator_t & PXR_PEGTL_NAMESPACE::buffer_input::iterator() const
```

Границы Ctags · строки 184–187

```
186 Возвращает m_current
```

<a id="sym-759288"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::buffer_capacity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 189 · function

```
std::size_t PXR_PEGTL_NAMESPACE::buffer_input::buffer_capacity() const
```

AST · строки 189–192

```
191 Возвращает m_maximum
```

<a id="sym-759289"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::buffer_occupied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 194 · function

```
std::size_t PXR_PEGTL_NAMESPACE::buffer_input::buffer_occupied() const
```

AST · строки 194–198

```
196 Вызывает assert( m_end >= m_current.data )
197 Возвращает std::size_t( m_end - m_current.data )
```

<a id="sym-759290"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::buffer_free_before_current

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 200 · function

```
std::size_t PXR_PEGTL_NAMESPACE::buffer_input::buffer_free_before_current() const
```

AST · строки 200–204

```
202 Вызывает assert( m_current.data >= m_buffer.get() )
203 Возвращает std::size_t( m_current.data - m_buffer.get() )
```

<a id="sym-759291"></a>

## PXR_PEGTL_NAMESPACE::buffer_input::buffer_free_after_end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/buffer_input.hpp, строка 206 · function

```
std::size_t PXR_PEGTL_NAMESPACE::buffer_input::buffer_free_after_end() const
```

AST · строки 206–210

```
208 Вызывает assert( m_buffer.get() + m_maximum >= m_end )
209 Возвращает std::size_t( m_buffer.get() + m_maximum - m_end )
```

<a id="sym-759292"></a>

## PXR_PEGTL_NAMESPACE::change_action::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/change_action.hpp, строка 29 · function

```
bool PXR_PEGTL_NAMESPACE::change_action::match(ParseInput & in,States &&...st)
```

AST · строки 29–33

```
31 Операция — static_assert( !std::is_same_v< Action< void >, NewAction< void > >, "old and new action class templates are identical" );
32 Возвращает Control< Rule >::template match< A, M, NewAction, Control >( in, st... )
```

<a id="sym-759293"></a>

## PXR_PEGTL_NAMESPACE::change_action_and_state::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/change_action_and_state.hpp, строка 32 · function

```
bool PXR_PEGTL_NAMESPACE::change_action_and_state::match(ParseInput & in,States &&...st)
```

AST · строки 32–59

```
34 Операция — static_assert( !std::is_same_v< Action< void >, NewAction< void > >, "old and new action class templates are identical" );
36 Если ( std::is_constructible_v< NewState, const ParseInput&, States... > )
37   Объявляет — NewState s( static_cast< const ParseInput& >( in ), st... );
38   Если ( Control< Rule >::template match< A, M, NewAction, Control >( in, s ) )
39     Если ( A == apply_mode::action )
40       Вызывает Action< Rule >::success( static_cast< const ParseInput& >( in ), s, st... )
42     Возвращает true
44   Возвращает false
46 Иначе
46   Если ( std::is_default_constructible_v< NewState > )
47     Объявляет — NewState s;
48     Если ( Control< Rule >::template match< A, M, NewAction, Control >( in, s ) )
49       Если ( A == apply_mode::action )
50         Вызывает Action< Rule >::success( static_cast< const ParseInput& >( in ), s, st... )
52       Возвращает true
54     Возвращает false
56   Иначе
57     Операция — static_assert( internal::dependent_false< NewState >, "unable to instantiate new state" );
```

<a id="sym-759294"></a>

## PXR_PEGTL_NAMESPACE::change_action_and_state::success

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/change_action_and_state.hpp, строка 63 · function

```
void PXR_PEGTL_NAMESPACE::change_action_and_state::success(const ParseInput & in,NewState & s,States &&...st)
```

Передаёт управление s.success с аргументами  in, st... . Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает s.success( in, st... )
```

<a id="sym-759295"></a>

## PXR_PEGTL_NAMESPACE::change_action_and_states::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/change_action_and_states.hpp, строка 32 · function

```
bool PXR_PEGTL_NAMESPACE::change_action_and_states::match(std::index_sequence<Ns...>,ParseInput & in,States &&...st)
```

AST · строки 32–42

```
34 Объявляет — auto t = std::tie( st... );
35 Если ( Control< Rule >::template match< A, M, NewAction, Control >( in, std::get< Ns >( t )... ) )
36   Если ( A == apply_mode::action )
37     Вызывает Action< Rule >::success( static_cast< const ParseInput& >( in ), st... )
39   Возвращает true
41 Возвращает false
```

<a id="sym-759296"></a>

## PXR_PEGTL_NAMESPACE::change_action_and_states::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/change_action_and_states.hpp, строка 53 · function

```
bool PXR_PEGTL_NAMESPACE::change_action_and_states::match(ParseInput & in,States &&...st)
```

AST · строки 53–57

```
55 Операция — static_assert( !std::is_same_v< Action< void >, NewAction< void > >, "old and new action class templates are identical" );
56 Возвращает match< Rule, A, M, Action, Control >( std::index_sequence_for< NewStates... >(), in, NewStates()..., st... )
```

<a id="sym-759297"></a>

## PXR_PEGTL_NAMESPACE::change_control::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/change_control.hpp, строка 28 · function

```
bool PXR_PEGTL_NAMESPACE::change_control::match(ParseInput & in,States &&...st)
```

AST · строки 28–31

```
30 Возвращает PXR_PEGTL_NAMESPACE::match< Rule, A, M, Action, NewControl >( in, st... )
```

<a id="sym-759298"></a>

## PXR_PEGTL_NAMESPACE::change_state::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/change_state.hpp, строка 32 · function

```
bool PXR_PEGTL_NAMESPACE::change_state::match(ParseInput & in,States &&...st)
```

AST · строки 32–57

```
34 Если ( std::is_constructible_v< NewState, const ParseInput&, States... > )
35   Объявляет — NewState s( static_cast< const ParseInput& >( in ), st... );
36   Если ( PXR_PEGTL_NAMESPACE::match< Rule, A, M, Action, Control >( in, s ) )
37     Если ( A == apply_mode::action )
38       Вызывает Action< Rule >::success( static_cast< const ParseInput& >( in ), s, st... )
40     Возвращает true
42   Возвращает false
44 Иначе
44   Если ( std::is_default_constructible_v< NewState > )
45     Объявляет — NewState s;
46     Если ( PXR_PEGTL_NAMESPACE::match< Rule, A, M, Action, Control >( in, s ) )
47       Если ( A == apply_mode::action )
48         Вызывает Action< Rule >::success( static_cast< const ParseInput& >( in ), s, st... )
50       Возвращает true
52     Возвращает false
54   Иначе
55     Операция — static_assert( internal::dependent_false< NewState >, "unable to instantiate new state" );
```

<a id="sym-759299"></a>

## PXR_PEGTL_NAMESPACE::change_state::success

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/change_state.hpp, строка 61 · function

```
void PXR_PEGTL_NAMESPACE::change_state::success(const ParseInput & in,NewState & s,States &&...st)
```

Передаёт управление s.success с аргументами  in, st... . Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает s.success( in, st... )
```

<a id="sym-759300"></a>

## PXR_PEGTL_NAMESPACE::change_states::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/change_states.hpp, строка 32 · function

```
bool PXR_PEGTL_NAMESPACE::change_states::match(std::index_sequence<Ns...>,ParseInput & in,States &&...st)
```

AST · строки 32–42

```
34 Объявляет — auto t = std::tie( st... );
35 Если ( PXR_PEGTL_NAMESPACE::match< Rule, A, M, Action, Control >( in, std::get< Ns >( t )... ) )
36   Если ( A == apply_mode::action )
37     Вызывает Action< Rule >::success( static_cast< const ParseInput& >( in ), st... )
39   Возвращает true
41 Возвращает false
```

<a id="sym-759301"></a>

## PXR_PEGTL_NAMESPACE::change_states::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/change_states.hpp, строка 53 · function

```
bool PXR_PEGTL_NAMESPACE::change_states::match(ParseInput & in,States &&...st)
```

AST · строки 53–56

```
55 Возвращает match< Rule, A, M, Action, Control >( std::index_sequence_for< NewStates... >(), in, NewStates()..., st... )
```

<a id="sym-759302"></a>

## PXR_PEGTL_NAMESPACE::add_state::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/add_state.hpp, строка 32 · function

```
bool PXR_PEGTL_NAMESPACE::add_state::match(ParseInput & in,States &&...st)
```

AST · строки 32–57

```
34 Если ( std::is_constructible_v< AddState, const ParseInput&, States... > )
35   Объявляет — AddState s( static_cast< const ParseInput& >( in ), st... );
36   Если ( PXR_PEGTL_NAMESPACE::match< Rule, A, M, Action, Control >( in, s, st... ) )
37     Если ( A == apply_mode::action )
38       Вызывает Action< Rule >::success( static_cast< const ParseInput& >( in ), s, st... )
40     Возвращает true
42   Возвращает false
44 Иначе
44   Если ( std::is_default_constructible_v< AddState > )
45     Объявляет — AddState s;
46     Если ( PXR_PEGTL_NAMESPACE::match< Rule, A, M, Action, Control >( in, s, st... ) )
47       Если ( A == apply_mode::action )
48         Вызывает Action< Rule >::success( static_cast< const ParseInput& >( in ), s, st... )
50       Возвращает true
52     Возвращает false
54   Иначе
55     Операция — static_assert( internal::dependent_false< AddState >, "unable to instantiate new state" );
```

<a id="sym-759303"></a>

## PXR_PEGTL_NAMESPACE::add_state::success

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/add_state.hpp, строка 61 · function

```
void PXR_PEGTL_NAMESPACE::add_state::success(const ParseInput & in,AddState & s,States &&...st)
```

Передаёт управление s.success с аргументами  in, st... . Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает s.success( in, st... )
```

<a id="sym-759304"></a>

## PXR_PEGTL_NAMESPACE::internal::analyze_entry::analyze_entry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/analyze.hpp, строка 31 · function

```
PXR_PEGTL_NAMESPACE::internal::analyze_entry::analyze_entry(const analyze_type in_type)
```

AST · строки 31–33

```
32 Инициализирует — : type( in_type )
33 Пустое тело функции.
```

<a id="sym-759305"></a>

## PXR_PEGTL_NAMESPACE::internal::analyze_cycles_impl::analyze_cycles_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/analyze.hpp, строка 42 · prototype

```
PXR_PEGTL_NAMESPACE::internal::analyze_cycles_impl::analyze_cycles_impl(analyze_cycles_impl &&)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759306"></a>

## PXR_PEGTL_NAMESPACE::internal::analyze_cycles_impl::analyze_cycles_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/analyze.hpp, строка 43 · prototype

```
PXR_PEGTL_NAMESPACE::internal::analyze_cycles_impl::analyze_cycles_impl(const analyze_cycles_impl &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759307"></a>

## PXR_PEGTL_NAMESPACE::internal::analyze_cycles_impl::~analyze_cycles_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/analyze.hpp, строка 45 · prototype

```
PXR_PEGTL_NAMESPACE::internal::analyze_cycles_impl::~analyze_cycles_impl()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-759308"></a>

## PXR_PEGTL_NAMESPACE::internal::analyze_cycles_impl::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/analyze.hpp, строка 47 · prototype

```
analyze_cycles_impl & PXR_PEGTL_NAMESPACE::internal::analyze_cycles_impl::operator =(analyze_cycles_impl &&)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759309"></a>

## PXR_PEGTL_NAMESPACE::internal::analyze_cycles_impl::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/analyze.hpp, строка 48 · prototype

```
analyze_cycles_impl & PXR_PEGTL_NAMESPACE::internal::analyze_cycles_impl::operator =(const analyze_cycles_impl &)
```

Явное объявление · строки 48–48

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759310"></a>

## PXR_PEGTL_NAMESPACE::internal::analyze_cycles_impl::problems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/analyze.hpp, строка 50 · function

```
std::size_t PXR_PEGTL_NAMESPACE::internal::analyze_cycles_impl::problems()
```

AST · строки 50–59

```
52 Перебор — for( auto& i : m_entries )
53   Вызывает assert( m_trace.empty() )
54   Вызывает assert( m_stack.empty() )
55   Записывает в m_results[ i.first ] значение work( i, false )
58 Возвращает m_problems
```

<a id="sym-759311"></a>

## PXR_PEGTL_NAMESPACE::internal::analyze_cycles_impl::consumes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/analyze.hpp, строка 62 · function

```
bool PXR_PEGTL_NAMESPACE::internal::analyze_cycles_impl::consumes() const
```

AST · строки 62–66

```
65 Возвращает m_results.at( demangle< Rule >() )
```

<a id="sym-759312"></a>

## PXR_PEGTL_NAMESPACE::internal::analyze_cycles_impl::analyze_cycles_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/analyze.hpp, строка 69 · function

```
PXR_PEGTL_NAMESPACE::internal::analyze_cycles_impl::analyze_cycles_impl(const int verbose)
```

AST · строки 69–72

```
70 Инициализирует — : m_verbose( verbose ), m_problems( 0 )
72 Пустое тело функции.
```

<a id="sym-759313"></a>

## PXR_PEGTL_NAMESPACE::internal::analyze_cycles_impl::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/analyze.hpp, строка 74 · function

```
const std::pair<const std::string_view,analyze_entry> & PXR_PEGTL_NAMESPACE::internal::analyze_cycles_impl::find(const std::string_view name) const
```

Границы Ctags · строки 74–79

```
76 Объявляет — const auto iter = m_entries.find( name );
77 Вызывает assert( iter != m_entries.end() )
78 Возвращает *iter
```

<a id="sym-759314"></a>

## PXR_PEGTL_NAMESPACE::internal::analyze_cycles_impl::work

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/analyze.hpp, строка 81 · function

```
bool PXR_PEGTL_NAMESPACE::internal::analyze_cycles_impl::work(const std::pair<const std::string_view,analyze_entry> & entry,const bool accum)
```

AST · строки 81–138

```
83 Если ( const auto g = set_stack_guard( m_stack, entry.first ) )
84   Объявляет — const auto v = vector_stack_guard( m_trace, entry.first );
85   Выбор ветви — switch( entry.second.type )
86     Ветка analyze_type::any
87       Объявляет — bool a = false;
88       Перебор — for( const auto& r : entry.second.subs )
89         Записывает в a значение a || work( find( r ), accum || a )
91       Возвращает true
93     Ветка analyze_type::opt
94       Объявляет — bool a = false;
95       Перебор — for( const auto& r : entry.second.subs )
96         Записывает в a значение a || work( find( r ), accum || a )
98       Возвращает false
100     Ветка analyze_type::seq
101       Объявляет — bool a = false;
102       Перебор — for( const auto& r : entry.second.subs )
103         Записывает в a значение a || work( find( r ), accum || a )
105       Возвращает a
107     Ветка analyze_type::sor
108       Объявляет — bool a = true;
109       Перебор — for( const auto& r : entry.second.subs )
110         Записывает в a значение a && work( find( r ), accum )
112       Возвращает a
115   Вызывает assert( false )
117 Вызывает assert( !m_trace.empty() )
119 Если ( !accum )
120   Операция — ++m_problems
122   Если ( ( m_verbose >= 0 ) && ( m_trace.front() == entry.first ) )
123     Перебор — for( const auto& r : m_trace )
124       Если ( r < entry.first )
125         Возвращает accum
128     Операция — std::cerr << "WARNING: Possible cycle without progress at rule " << entry.first << std::endl
129     Если ( m_verbose > 0 )
130       Перебор — for( const auto& r : m_trace )
131         Операция — std::cerr << "- involved (transformed) rule: " << r << std::endl
137 Возвращает accum
```

<a id="sym-759315"></a>

## PXR_PEGTL_NAMESPACE::internal::analyze_insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/analyze.hpp, строка 151 · function

```
std::string_view PXR_PEGTL_NAMESPACE::internal::analyze_insert(std::map<std::string_view,analyze_entry> & entry)
```

AST с фрагментами · строки 151–160

```
153 Операция — using Traits = analyze_traits< Name, typename Name::rule_t >;
155 Объявляет — const auto [ i, b ] = entry.try_emplace( demangle< Name >(), Traits::type_v );
156 Если ( b )
157   Фрагмент с неоднозначным синтаксисом — analyze_insert_impl( typename Traits::subs_t(), i->second.subs, entry )
157   Операция — ;
159 Возвращает i->first
```

<a id="sym-759316"></a>

## PXR_PEGTL_NAMESPACE::internal::analyze_insert_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/analyze.hpp, строка 163 · function

```
void PXR_PEGTL_NAMESPACE::internal::analyze_insert_impl(type_list<Subs...>,std::vector<std::string_view> & subs,std::map<std::string_view,analyze_entry> & entry)
```

AST · строки 163–166

```
165 Операция — ( subs.emplace_back( analyze_insert< Subs >( entry ) ), ... )
```

<a id="sym-759317"></a>

## PXR_PEGTL_NAMESPACE::internal::analyze_cycles::analyze_cycles

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/analyze.hpp, строка 172 · function

```
PXR_PEGTL_NAMESPACE::internal::analyze_cycles::analyze_cycles(const int verbose)
```

AST · строки 172–176

```
173 Инициализирует — : analyze_cycles_impl( verbose )
175 Вызывает analyze_insert< Grammar >( m_entries )
```

<a id="sym-759318"></a>

## PXR_PEGTL_NAMESPACE::analyze

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/analyze.hpp, строка 182 · function

```
std::size_t PXR_PEGTL_NAMESPACE::analyze(const int verbose=1)
```

AST · строки 182–185

```
184 Возвращает internal::analyze_cycles< Grammar >( verbose ).problems()
```

<a id="sym-759319"></a>

## PXR_PEGTL_NAMESPACE::check_bytes::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/check_bytes.hpp, строка 35 · function

```
bool PXR_PEGTL_NAMESPACE::check_bytes::match(ParseInput & in,States &&...st)
```

AST · строки 35–50

```
37 Объявляет — const auto* start = in.current();
38 Если ( PXR_PEGTL_NAMESPACE::match< Rule, A, M, Action, Control >( in, st... ) )
39   Если ( std::size_t( in.current() - start ) > Maximum )
40     Ветка препроцессора — #if defined( __cpp_exceptions )
41       Выбрасывает исключение — throw PXR_PEGTL_NAMESPACE::parse_error( "maximum allowed rule consumption exceeded", in );
42       Ветка препроцессора — #else
43         Вызывает std::fputs( "maximum allowed rule consumption exceeded\n", stderr )
44         Вызывает std::terminate()
47   Возвращает true
49 Возвращает false
```

<a id="sym-759320"></a>

## PXR_PEGTL_NAMESPACE::control_action::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/control_action.hpp, строка 37 · function

```
bool PXR_PEGTL_NAMESPACE::control_action::match(ParseInput & in,States &&...st)
```

AST · строки 37–55

```
39 Ветка препроцессора — #if defined( __cpp_exceptions )
40   Если ( internal::action_has_unwind< void, Rule, Action, ParseInput, States... > )
41     Защищённый блок — try
42       Возвращает control_action::match_impl< Rule, A, M, Action, Control >( in, st... )
44       Обработчик исключения — catch( ... )
45         Вызывает Action< Rule >::unwind( const_cast< const ParseInput& >( in ), st... )
46         Выбрасывает исключение — throw;
49   Иначе
50     Возвращает control_action::match_impl< Rule, A, M, Action, Control >( in, st... )
52   Ветка препроцессора — #else
53     Возвращает control_action::match_impl< Rule, A, M, Action, Control >( in, st... )
```

<a id="sym-759321"></a>

## PXR_PEGTL_NAMESPACE::control_action::start

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/control_action.hpp, строка 58 · function

```
void PXR_PEGTL_NAMESPACE::control_action::start(const ParseInput &,States &&...)
```

AST · строки 58–59

```
59 Пустое тело функции.
```

<a id="sym-759322"></a>

## PXR_PEGTL_NAMESPACE::control_action::success

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/control_action.hpp, строка 62 · function

```
void PXR_PEGTL_NAMESPACE::control_action::success(const ParseInput &,States &&...)
```

AST · строки 62–63

```
63 Пустое тело функции.
```

<a id="sym-759323"></a>

## PXR_PEGTL_NAMESPACE::control_action::failure

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/control_action.hpp, строка 66 · function

```
void PXR_PEGTL_NAMESPACE::control_action::failure(const ParseInput &,States &&...)
```

AST · строки 66–67

```
67 Пустое тело функции.
```

<a id="sym-759324"></a>

## PXR_PEGTL_NAMESPACE::control_action::match_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/control_action.hpp, строка 79 · function

```
bool PXR_PEGTL_NAMESPACE::control_action::match_impl(ParseInput & in,States &&...st)
```

AST · строки 79–88

```
81 Вызывает Action< Rule >::start( const_cast< const ParseInput& >( in ), st... )
82 Если ( PXR_PEGTL_NAMESPACE::match< Rule, A, M, Action, Control >( in, st... ) )
83   Вызывает Action< Rule >::success( const_cast< const ParseInput& >( in ), st... )
84   Возвращает true
86 Вызывает Action< Rule >::failure( const_cast< const ParseInput& >( in ), st... )
87 Возвращает false
```

<a id="sym-759325"></a>

## PXR_PEGTL_NAMESPACE::internal::coverage_insert::visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/coverage.hpp, строка 48 · function

```
void PXR_PEGTL_NAMESPACE::internal::coverage_insert::visit(std::map<std::string_view,coverage_entry> & map)
```

AST с фрагментами · строки 48–51

```
50 Вызывает visit_branches( map.try_emplace( demangle< Rule >() ).first->second.branches, typename Rule::subs_t() )
```

<a id="sym-759326"></a>

## PXR_PEGTL_NAMESPACE::internal::coverage_insert::visit_branches

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/coverage.hpp, строка 54 · function

```
void PXR_PEGTL_NAMESPACE::internal::coverage_insert::visit_branches(std::map<std::string_view,coverage_info> & branches,type_list<Ts...>)
```

AST · строки 54–57

```
56 Операция — ( branches.try_emplace( demangle< Ts >() ), ... )
```

<a id="sym-759327"></a>

## PXR_PEGTL_NAMESPACE::internal::coverage_state::coverage_state

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/coverage.hpp, строка 65 · function

```
PXR_PEGTL_NAMESPACE::internal::coverage_state::coverage_state(coverage_result & in_result)
```

AST · строки 65–67

```
66 Инициализирует — : result( in_result )
67 Пустое тело функции.
```

<a id="sym-759328"></a>

## PXR_PEGTL_NAMESPACE::internal::coverage_state::start

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/coverage.hpp, строка 73 · function

```
void PXR_PEGTL_NAMESPACE::internal::coverage_state::start(const ParseInput &,States &&...)
```

AST · строки 73–81

```
75 Объявляет — const auto name = demangle< Rule >();
76 Операция — ++result.at( name ).start
77 Если ( !stack.empty() )
78   Операция — ++result.at( stack.back() ).branches.at( name ).start
80 Вызывает stack.push_back( name )
```

<a id="sym-759329"></a>

## PXR_PEGTL_NAMESPACE::internal::coverage_state::success

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/coverage.hpp, строка 84 · function

```
void PXR_PEGTL_NAMESPACE::internal::coverage_state::success(const ParseInput &,States &&...)
```

AST · строки 84–92

```
86 Вызывает stack.pop_back()
87 Объявляет — const auto name = demangle< Rule >();
88 Операция — ++result.at( name ).success
89 Если ( !stack.empty() )
90   Операция — ++result.at( stack.back() ).branches.at( name ).success
```

<a id="sym-759330"></a>

## PXR_PEGTL_NAMESPACE::internal::coverage_state::failure

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/coverage.hpp, строка 95 · function

```
void PXR_PEGTL_NAMESPACE::internal::coverage_state::failure(const ParseInput &,States &&...)
```

AST · строки 95–103

```
97 Вызывает stack.pop_back()
98 Объявляет — const auto name = demangle< Rule >();
99 Операция — ++result.at( name ).failure
100 Если ( !stack.empty() )
101   Операция — ++result.at( stack.back() ).branches.at( name ).failure
```

<a id="sym-759331"></a>

## PXR_PEGTL_NAMESPACE::internal::coverage_state::raise

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/coverage.hpp, строка 106 · function

```
void PXR_PEGTL_NAMESPACE::internal::coverage_state::raise(const ParseInput &,States &&...)
```

AST · строки 106–113

```
108 Объявляет — const auto name = demangle< Rule >();
109 Операция — ++result.at( name ).raise
110 Если ( !stack.empty() )
111   Операция — ++result.at( stack.back() ).branches.at( name ).raise
```

<a id="sym-759332"></a>

## PXR_PEGTL_NAMESPACE::internal::coverage_state::unwind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/coverage.hpp, строка 116 · function

```
void PXR_PEGTL_NAMESPACE::internal::coverage_state::unwind(const ParseInput &,States &&...)
```

AST · строки 116–124

```
118 Вызывает stack.pop_back()
119 Объявляет — const auto name = demangle< Rule >();
120 Операция — ++result.at( name ).unwind
121 Если ( !stack.empty() )
122   Операция — ++result.at( stack.back() ).branches.at( name ).unwind
```

<a id="sym-759333"></a>

## PXR_PEGTL_NAMESPACE::internal::coverage_state::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/coverage.hpp, строка 127 · function

```
void PXR_PEGTL_NAMESPACE::internal::coverage_state::apply(const ParseInput &,States &&...)
```

AST · строки 127–128

```
128 Пустое тело функции.
```

<a id="sym-759334"></a>

## PXR_PEGTL_NAMESPACE::internal::coverage_state::apply0

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/coverage.hpp, строка 131 · function

```
void PXR_PEGTL_NAMESPACE::internal::coverage_state::apply0(const ParseInput &,States &&...)
```

AST · строки 131–132

```
132 Пустое тело функции.
```

<a id="sym-759335"></a>

## PXR_PEGTL_NAMESPACE::coverage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/coverage.hpp, строка 142 · function

```
bool PXR_PEGTL_NAMESPACE::coverage(ParseInput && in,coverage_result & result,States &&...st)
```

AST · строки 142–147

```
144 Объявляет — internal::coverage_state state( result );
145 Вызывает visit< Rule, internal::coverage_insert >( state.result )
146 Возвращает parse< Rule, Action, state_control< Control >::template type >( in, st..., state )
```

<a id="sym-759336"></a>

## PXR_PEGTL_NAMESPACE::internal::function::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/function.hpp, строка 34 · function

```
bool PXR_PEGTL_NAMESPACE::internal::function::match(ParseInput & in,States...st)
```

Возвращает результат U с аргументами  in, st... . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает U( in, st... )
```

<a id="sym-759337"></a>

## PXR_PEGTL_NAMESPACE::http::chunk_size::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/http.hpp, строка 143 · function

```
bool PXR_PEGTL_NAMESPACE::http::chunk_size::match(ParseInput & in,std::size_t & size,States &&...)
```

AST · строки 143–171

```
145 Записывает в size значение 0
146 Объявляет — std::size_t i = 0;
147 Цикл с условием — while( in.size( i + 1 ) >= i + 1 )
148   Объявляет — const auto c = in.peek_char( i );
149   Если ( ( '0' <= c ) && ( c <= '9' ) )
150     Обновляет size операцией <<= с 4
151     Обновляет size операцией |= с std::size_t( c - '0' )
152     Операция — ++i
153     Переходит к следующей итерации — continue;
155   Если ( ( 'a' <= c ) && ( c <= 'f' ) )
156     Обновляет size операцией <<= с 4
157     Обновляет size операцией |= с std::size_t( c - 'a' + 10 )
158     Операция — ++i
159     Переходит к следующей итерации — continue;
161   Если ( ( 'A' <= c ) && ( c <= 'F' ) )
162     Обновляет size операцией <<= с 4
163     Обновляет size операцией |= с std::size_t( c - 'A' + 10 )
164     Операция — ++i
165     Переходит к следующей итерации — continue;
167   Выходит из ближайшего цикла или switch — break;
169 Вызывает in.bump_in_this_line( i )
170 Возвращает i > 0
```

<a id="sym-759338"></a>

## PXR_PEGTL_NAMESPACE::http::chunk_data::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/http.hpp, строка 192 · function

```
bool PXR_PEGTL_NAMESPACE::http::chunk_data::match(ParseInput & in,const std::size_t size,States &&...)
```

AST · строки 192–199

```
194 Если ( in.size( size ) >= size )
195   Вызывает in.bump( size )
196   Возвращает true
198 Возвращает false
```

<a id="sym-759339"></a>

## PXR_PEGTL_NAMESPACE::http::internal::chunk_helper::control::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/http.hpp, строка 220 · function

```
bool PXR_PEGTL_NAMESPACE::http::internal::chunk_helper::control::match(ParseInput & in,State &&,States &&...st)
```

AST · строки 220–223

```
222 Возвращает Control< Rule >::template match< A, M, Action, Control >( in, st... )
```

<a id="sym-759340"></a>

## PXR_PEGTL_NAMESPACE::http::chunk::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/http.hpp, строка 259 · function

```
bool PXR_PEGTL_NAMESPACE::http::chunk::match(ParseInput & in,States &&...st)
```

AST · строки 259–263

```
261 Объявляет — std::size_t size{};
262 Возвращает impl::template match< A, M, Action, internal::chunk_helper::bind< Control >::template type >( in, size, st... )
```

<a id="sym-759341"></a>

## PXR_PEGTL_NAMESPACE::internal::icu::binary_property::test

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/icu/internal.hpp, строка 31 · function

```
bool PXR_PEGTL_NAMESPACE::internal::icu::binary_property::test(const data_t c)
```

AST · строки 31–34

```
33 Возвращает u_hasBinaryProperty( c, P ) == V
```

<a id="sym-759342"></a>

## PXR_PEGTL_NAMESPACE::internal::icu::binary_property::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/icu/internal.hpp, строка 37 · function

```
bool PXR_PEGTL_NAMESPACE::internal::icu::binary_property::match(ParseInput & in)
```

AST · строки 37–46

```
39 Если ( const auto t = Peek::peek( in ) )
40   Если ( test( t.data ) )
41     Вызывает in.bump( t.size )
42     Возвращает true
45 Возвращает false
```

<a id="sym-759343"></a>

## PXR_PEGTL_NAMESPACE::internal::icu::property_value::test

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/icu/internal.hpp, строка 58 · function

```
bool PXR_PEGTL_NAMESPACE::internal::icu::property_value::test(const data_t c)
```

AST · строки 58–61

```
60 Возвращает u_getIntPropertyValue( c, P ) == V
```

<a id="sym-759344"></a>

## PXR_PEGTL_NAMESPACE::internal::icu::property_value::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/icu/internal.hpp, строка 64 · function

```
bool PXR_PEGTL_NAMESPACE::internal::icu::property_value::match(ParseInput & in)
```

AST · строки 64–73

```
66 Если ( const auto t = Peek::peek( in ) )
67   Если ( test( t.data ) )
68     Вызывает in.bump( t.size )
69     Возвращает true
72 Возвращает false
```

<a id="sym-759345"></a>

## PXR_PEGTL_NAMESPACE::instantiate::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/instantiate.hpp, строка 29 · function

```
bool PXR_PEGTL_NAMESPACE::instantiate::match(ParseInput & in,States &&...st)
```

AST · строки 29–33

```
31 Объявляет — const T t( static_cast< const ParseInput& >( in ), st... );
32 Возвращает PXR_PEGTL_NAMESPACE::match< Rule, A, M, Action, Control >( in, st... )
```

<a id="sym-759346"></a>

## PXR_PEGTL_NAMESPACE::internal::is_digit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/integer.hpp, строка 61 · function

```
bool PXR_PEGTL_NAMESPACE::internal::is_digit(const char c)
```

AST · строки 61–67

```
66 Возвращает ( '0' <= c ) && ( c <= '9' )
```

<a id="sym-759347"></a>

## PXR_PEGTL_NAMESPACE::internal::accumulate_digit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/integer.hpp, строка 70 · function

```
bool PXR_PEGTL_NAMESPACE::internal::accumulate_digit(Integer & result,const char digit)
```

AST · строки 70–87

```
74 Операция — static_assert( std::is_integral_v< Integer > );
76 Объявляет — constexpr Integer cutoff = Maximum / 10;
77 Объявляет — constexpr Integer cutlim = Maximum % 10;
79 Объявляет — const Integer c = digit - '0';
81 Если ( ( result > cutoff ) || ( ( result == cutoff ) && ( c > cutlim ) ) )
82   Возвращает false
84 Обновляет result операцией *= с 10
85 Обновляет result операцией += с c
86 Возвращает true
```

<a id="sym-759348"></a>

## PXR_PEGTL_NAMESPACE::internal::accumulate_digits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/integer.hpp, строка 90 · function

```
bool PXR_PEGTL_NAMESPACE::internal::accumulate_digits(Integer & result,const std::string_view input)
```

AST · строки 90–100

```
94 Перебор — for( char c : input )
95   Если ( !accumulate_digit< Integer, Maximum >( result, c ) )
96     Возвращает false
99 Возвращает true
```

<a id="sym-759349"></a>

## PXR_PEGTL_NAMESPACE::internal::convert_positive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/integer.hpp, строка 103 · function

```
bool PXR_PEGTL_NAMESPACE::internal::convert_positive(Integer & result,const std::string_view input)
```

AST · строки 103–109

```
107 Операция — static_assert( std::is_integral_v< Integer > );
108 Возвращает accumulate_digits< Integer, Maximum >( result, input )
```

<a id="sym-759350"></a>

## PXR_PEGTL_NAMESPACE::internal::convert_negative

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/integer.hpp, строка 112 · function

```
bool PXR_PEGTL_NAMESPACE::internal::convert_negative(Signed & result,const std::string_view input)
```

AST · строки 112–125

```
116 Операция — static_assert( std::is_signed_v< Signed > );
117 Операция — using Unsigned = std::make_unsigned_t< Signed >;
118 Объявляет — constexpr Unsigned maximum = static_cast< Unsigned >( ( std::numeric_limits< Signed >::max )() ) + 1;
119 Объявляет — Unsigned temporary = 0;
120 Если ( accumulate_digits< Unsigned, maximum >( temporary, input ) )
121   Записывает в result значение static_cast< Signed >( ~temporary ) + 1
122   Возвращает true
124 Возвращает false
```

<a id="sym-759351"></a>

## PXR_PEGTL_NAMESPACE::internal::convert_unsigned

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/integer.hpp, строка 128 · function

```
bool PXR_PEGTL_NAMESPACE::internal::convert_unsigned(Unsigned & result,const std::string_view input)
```

AST · строки 128–134

```
132 Операция — static_assert( std::is_unsigned_v< Unsigned > );
133 Возвращает accumulate_digits< Unsigned, Maximum >( result, input )
```

<a id="sym-759352"></a>

## PXR_PEGTL_NAMESPACE::internal::convert_signed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/integer.hpp, строка 137 · function

```
bool PXR_PEGTL_NAMESPACE::internal::convert_signed(Signed & result,const std::string_view input)
```

AST · строки 137–147

```
141 Операция — static_assert( std::is_signed_v< Signed > );
142 Если ( input[ 0 ] == '-' )
143   Возвращает convert_negative< Signed >( result, std::string_view( input.data() + 1, input.size() - 1 ) )
145 Объявляет — const auto offset = unsigned( input[ 0 ] == '+' );
146 Возвращает convert_positive< Signed >( result, std::string_view( input.data() + offset, input.size() - offset ) )
```

<a id="sym-759353"></a>

## PXR_PEGTL_NAMESPACE::internal::match_unsigned

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/integer.hpp, строка 150 · function

```
bool PXR_PEGTL_NAMESPACE::internal::match_unsigned(ParseInput & in)
```

AST · строки 150–166

```
152 Если ( !in.empty() )
153   Объявляет — const char c = in.peek_char();
154   Если ( is_digit( c ) )
155     Вызывает in.bump_in_this_line()
156     Если ( c == '0' )
157       Возвращает in.empty() || ( !is_digit( in.peek_char() ) )
159     Цикл с условием — while( ( !in.empty() ) && is_digit( in.peek_char() ) )
160       Вызывает in.bump_in_this_line()
162     Возвращает true
165 Возвращает false
```

<a id="sym-759354"></a>

## PXR_PEGTL_NAMESPACE::internal::match_and_convert_unsigned_with_maximum_throws

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/integer.hpp, строка 171 · function

```
bool PXR_PEGTL_NAMESPACE::internal::match_and_convert_unsigned_with_maximum_throws(ParseInput & in,Unsigned & st)
```

AST · строки 171–192

```
175 Если ( !in.empty() )
176   Объявляет — char c = in.peek_char();
177   Если ( is_digit( c ) )
178     Если ( c == '0' )
179       Вызывает in.bump_in_this_line()
180       Возвращает in.empty() || ( !is_digit( in.peek_char() ) )
182     Тело цикла — do
183       Если ( !accumulate_digit< Unsigned, Maximum >( st, c ) )
184         Выбрасывает исключение — throw PXR_PEGTL_NAMESPACE::parse_error( "integer overflow", in );
186       Вызывает in.bump_in_this_line()
182     Условие продолжения — ( ( !in.empty() ) && is_digit( c = in.peek_char() ) )
188     Возвращает true
191 Возвращает false
```

<a id="sym-759355"></a>

## PXR_PEGTL_NAMESPACE::internal::match_and_convert_unsigned_with_maximum_nothrow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/integer.hpp, строка 197 · function

```
bool PXR_PEGTL_NAMESPACE::internal::match_and_convert_unsigned_with_maximum_nothrow(ParseInput & in,Unsigned & st)
```

AST · строки 197–224

```
201 Если ( !in.empty() )
202   Объявляет — char c = in.peek_char();
203   Если ( c == '0' )
204     Если ( ( in.size( 2 ) < 2 ) || ( !is_digit( in.peek_char( 1 ) ) ) )
205       Вызывает in.bump_in_this_line()
206       Возвращает true
208     Возвращает false
210   Если ( is_digit( c ) )
211     Объявляет — unsigned b = 0;
213     Тело цикла — do
214       Если ( !accumulate_digit< Unsigned, Maximum >( st, c ) )
215         Возвращает false
217       Операция — ++b
213     Условие продолжения — ( ( !in.empty() ) && is_digit( c = in.peek_char( b ) ) )
219     Вызывает in.bump_in_this_line( b )
220     Возвращает true
223 Возвращает false
```

<a id="sym-759356"></a>

## PXR_PEGTL_NAMESPACE::unsigned_action::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/integer.hpp, строка 233 · function

```
void PXR_PEGTL_NAMESPACE::unsigned_action::apply(const ActionInput & in,Unsigned & st)
```

AST · строки 233–240

```
236 Записывает в st значение 0
237 Если ( !internal::convert_unsigned( st, in.string_view() ) )
238   Выбрасывает исключение — throw parse_error( "unsigned integer overflow", in );
```

<a id="sym-759357"></a>

## PXR_PEGTL_NAMESPACE::unsigned_rule::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/integer.hpp, строка 249 · function

```
bool PXR_PEGTL_NAMESPACE::unsigned_rule::match(ParseInput & in)
```

Возвращает результат internal::match_unsigned с аргументами  in . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает internal::match_unsigned( in )
```

<a id="sym-759358"></a>

## PXR_PEGTL_NAMESPACE::unsigned_rule_with_action::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/integer.hpp, строка 268 · function

```
auto PXR_PEGTL_NAMESPACE::unsigned_rule_with_action::match(ParseInput & in,States &&...)
```

Возвращает результат internal::match_unsigned с аргументами  in . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает internal::match_unsigned( in )
```

<a id="sym-759359"></a>

## PXR_PEGTL_NAMESPACE::unsigned_rule_with_action::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/integer.hpp, строка 281 · function

```
std::enable_if_t<(A==apply_mode::action)&& std::is_unsigned_v<Unsigned>,bool> PXR_PEGTL_NAMESPACE::unsigned_rule_with_action::match(ParseInput & in,Unsigned & st)
```

AST · строки 281–286

```
284 Записывает в st значение 0
285 Возвращает internal::match_and_convert_unsigned_with_maximum_throws( in, st )
```

<a id="sym-759360"></a>

## PXR_PEGTL_NAMESPACE::maximum_action::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/integer.hpp, строка 297 · function

```
void PXR_PEGTL_NAMESPACE::maximum_action::apply(const ActionInput & in,Unsigned2 & st)
```

AST · строки 297–304

```
300 Записывает в st значение 0
301 Если ( !internal::convert_unsigned< Unsigned, Maximum >( st, in.string_view() ) )
302   Выбрасывает исключение — throw parse_error( "unsigned integer overflow", in );
```

<a id="sym-759361"></a>

## PXR_PEGTL_NAMESPACE::maximum_rule::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/integer.hpp, строка 316 · function

```
bool PXR_PEGTL_NAMESPACE::maximum_rule::match(ParseInput & in)
```

AST · строки 316–320

```
318 Объявляет — Unsigned st = 0;
319 Возвращает internal::match_and_convert_unsigned_with_maximum_nothrow< ParseInput, Unsigned, Maximum >( in, st )
```

<a id="sym-759362"></a>

## PXR_PEGTL_NAMESPACE::maximum_rule_with_action::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/integer.hpp, строка 339 · function

```
std::enable_if_t<A==apply_mode::nothing,bool> PXR_PEGTL_NAMESPACE::maximum_rule_with_action::match(ParseInput & in,States &&...)
```

AST · строки 339–343

```
341 Объявляет — Unsigned st = 0;
342 Возвращает internal::match_and_convert_unsigned_with_maximum_throws< ParseInput, Unsigned, Maximum >( in, st )
```

<a id="sym-759363"></a>

## PXR_PEGTL_NAMESPACE::maximum_rule_with_action::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/integer.hpp, строка 353 · function

```
std::enable_if_t<(A==apply_mode::action)&& std::is_same_v<Unsigned,Unsigned2>,bool> PXR_PEGTL_NAMESPACE::maximum_rule_with_action::match(ParseInput & in,Unsigned2 & st)
```

AST · строки 353–358

```
356 Записывает в st значение 0
357 Возвращает internal::match_and_convert_unsigned_with_maximum_throws< ParseInput, Unsigned, Maximum >( in, st )
```

<a id="sym-759364"></a>

## PXR_PEGTL_NAMESPACE::signed_action::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/integer.hpp, строка 367 · function

```
void PXR_PEGTL_NAMESPACE::signed_action::apply(const ActionInput & in,Signed & st)
```

AST · строки 367–374

```
370 Записывает в st значение 0
371 Если ( !internal::convert_signed( st, in.string_view() ) )
372   Выбрасывает исключение — throw parse_error( "signed integer overflow", in );
```

<a id="sym-759365"></a>

## PXR_PEGTL_NAMESPACE::signed_rule::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/integer.hpp, строка 383 · function

```
bool PXR_PEGTL_NAMESPACE::signed_rule::match(ParseInput & in)
```

AST · строки 383–386

```
385 Возвращает PXR_PEGTL_NAMESPACE::parse< signed_rule_new >( in )
```

<a id="sym-759366"></a>

## PXR_PEGTL_NAMESPACE::signed_rule_with_action::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/integer.hpp, строка 416 · function

```
auto PXR_PEGTL_NAMESPACE::signed_rule_with_action::match(ParseInput & in,States &&...)
```

AST · строки 416–419

```
418 Возвращает PXR_PEGTL_NAMESPACE::parse< signed_rule_new >( in )
```

<a id="sym-759367"></a>

## PXR_PEGTL_NAMESPACE::signed_rule_with_action::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/integer.hpp, строка 429 · function

```
std::enable_if_t<(A==apply_mode::action)&& std::is_signed_v<Signed>,bool> PXR_PEGTL_NAMESPACE::signed_rule_with_action::match(ParseInput & in,Signed & st)
```

AST · строки 429–432

```
431 Возвращает PXR_PEGTL_NAMESPACE::parse< signed_rule_new, internal::signed_action_action >( in, st )
```

<a id="sym-759368"></a>

## PXR_PEGTL_NAMESPACE::internal::h_to_be

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/endian.hpp, строка 36 · function

```
N PXR_PEGTL_NAMESPACE::internal::h_to_be(const N n)
```

AST · строки 36–39

```
38 Возвращает N( to_and_from_be< sizeof( N ) >::convert( n ) )
```

<a id="sym-759369"></a>

## PXR_PEGTL_NAMESPACE::internal::be_to_h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/endian.hpp, строка 42 · function

```
N PXR_PEGTL_NAMESPACE::internal::be_to_h(const N n)
```

Возвращает результат h_to_be с аргументами  n . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает h_to_be( n )
```

<a id="sym-759370"></a>

## PXR_PEGTL_NAMESPACE::internal::be_to_h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/endian.hpp, строка 48 · function

```
N PXR_PEGTL_NAMESPACE::internal::be_to_h(const void * p)
```

AST · строки 48–53

```
50 Объявляет — N n;
51 Вызывает std::memcpy( &n, p, sizeof( n ) )
52 Возвращает internal::be_to_h( n )
```

<a id="sym-759371"></a>

## PXR_PEGTL_NAMESPACE::internal::h_to_le

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/endian.hpp, строка 56 · function

```
N PXR_PEGTL_NAMESPACE::internal::h_to_le(const N n)
```

AST · строки 56–59

```
58 Возвращает N( to_and_from_le< sizeof( N ) >::convert( n ) )
```

<a id="sym-759372"></a>

## PXR_PEGTL_NAMESPACE::internal::le_to_h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/endian.hpp, строка 62 · function

```
N PXR_PEGTL_NAMESPACE::internal::le_to_h(const N n)
```

Возвращает результат h_to_le с аргументами  n . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает h_to_le( n )
```

<a id="sym-759373"></a>

## PXR_PEGTL_NAMESPACE::internal::le_to_h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/endian.hpp, строка 68 · function

```
N PXR_PEGTL_NAMESPACE::internal::le_to_h(const void * p)
```

AST · строки 68–73

```
70 Объявляет — N n;
71 Вызывает std::memcpy( &n, p, sizeof( n ) )
72 Возвращает internal::le_to_h( n )
```

<a id="sym-759374"></a>

## PXR_PEGTL_NAMESPACE::internal::to_and_from_le::convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/endian_win.hpp, строка 17 · function

```
T PXR_PEGTL_NAMESPACE::internal::to_and_from_le::convert(const T t)
```

AST · строки 17–20

```
19 Возвращает t
```

<a id="sym-759375"></a>

## PXR_PEGTL_NAMESPACE::internal::to_and_from_be::convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/endian_win.hpp, строка 29 · function

```
std::int8_t PXR_PEGTL_NAMESPACE::internal::to_and_from_be::convert(const std::int8_t n)
```

AST · строки 29–32

```
31 Возвращает n
```

<a id="sym-759376"></a>

## PXR_PEGTL_NAMESPACE::internal::to_and_from_be::convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/endian_win.hpp, строка 34 · function

```
std::uint8_t PXR_PEGTL_NAMESPACE::internal::to_and_from_be::convert(const std::uint8_t n)
```

AST · строки 34–37

```
36 Возвращает n
```

<a id="sym-759377"></a>

## PXR_PEGTL_NAMESPACE::internal::to_and_from_be::convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/endian_win.hpp, строка 43 · function

```
std::int16_t PXR_PEGTL_NAMESPACE::internal::to_and_from_be::convert(const std::int16_t n)
```

AST · строки 43–46

```
45 Возвращает std::int16_t( _byteswap_ushort( std::uint16_t( n ) ) )
```

<a id="sym-759378"></a>

## PXR_PEGTL_NAMESPACE::internal::to_and_from_be::convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/endian_win.hpp, строка 48 · function

```
std::uint16_t PXR_PEGTL_NAMESPACE::internal::to_and_from_be::convert(const std::uint16_t n)
```

Возвращает результат _byteswap_ushort с аргументами  n . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает _byteswap_ushort( n )
```

<a id="sym-759379"></a>

## PXR_PEGTL_NAMESPACE::internal::to_and_from_be::convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/endian_win.hpp, строка 57 · function

```
float PXR_PEGTL_NAMESPACE::internal::to_and_from_be::convert(float n)
```

AST · строки 57–64

```
59 Объявляет — std::uint32_t u;
60 Вызывает std::memcpy( &u, &n, 4 )
61 Записывает в u значение convert( u )
62 Вызывает std::memcpy( &n, &u, 4 )
63 Возвращает n
```

<a id="sym-759380"></a>

## PXR_PEGTL_NAMESPACE::internal::to_and_from_be::convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/endian_win.hpp, строка 66 · function

```
std::int32_t PXR_PEGTL_NAMESPACE::internal::to_and_from_be::convert(const std::int32_t n)
```

AST · строки 66–69

```
68 Возвращает std::int32_t( _byteswap_ulong( std::uint32_t( n ) ) )
```

<a id="sym-759381"></a>

## PXR_PEGTL_NAMESPACE::internal::to_and_from_be::convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/endian_win.hpp, строка 71 · function

```
std::uint32_t PXR_PEGTL_NAMESPACE::internal::to_and_from_be::convert(const std::uint32_t n)
```

Возвращает результат _byteswap_ulong с аргументами  n . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает _byteswap_ulong( n )
```

<a id="sym-759382"></a>

## PXR_PEGTL_NAMESPACE::internal::to_and_from_be::convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/endian_win.hpp, строка 80 · function

```
double PXR_PEGTL_NAMESPACE::internal::to_and_from_be::convert(double n)
```

AST · строки 80–87

```
82 Объявляет — std::uint64_t u;
83 Вызывает std::memcpy( &u, &n, 8 )
84 Записывает в u значение convert( u )
85 Вызывает std::memcpy( &n, &u, 8 )
86 Возвращает n
```

<a id="sym-759383"></a>

## PXR_PEGTL_NAMESPACE::internal::to_and_from_be::convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/endian_win.hpp, строка 89 · function

```
std::int64_t PXR_PEGTL_NAMESPACE::internal::to_and_from_be::convert(const std::int64_t n)
```

AST · строки 89–92

```
91 Возвращает std::int64_t( _byteswap_uint64( std::uint64_t( n ) ) )
```

<a id="sym-759384"></a>

## PXR_PEGTL_NAMESPACE::internal::to_and_from_be::convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/endian_win.hpp, строка 94 · function

```
std::uint64_t PXR_PEGTL_NAMESPACE::internal::to_and_from_be::convert(const std::uint64_t n)
```

Возвращает результат _byteswap_uint64 с аргументами  n . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает _byteswap_uint64( n )
```

<a id="sym-759385"></a>

## PXR_PEGTL_NAMESPACE::internal::peek_mask_uint_impl::peek

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/peek_mask_uint.hpp, строка 24 · function

```
pair_t PXR_PEGTL_NAMESPACE::internal::peek_mask_uint_impl::peek(ParseInput & in)
```

AST · строки 24–31

```
26 Если ( in.size( sizeof( data_t ) ) < sizeof( data_t ) )
27   Возвращает { 0, 0 }
29 Объявляет — const data_t data = R::read( in.current() ) & M;
30 Возвращает { data, sizeof( data_t ) }
```

<a id="sym-759386"></a>

## PXR_PEGTL_NAMESPACE::internal::peek_mask_uint8::peek

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/peek_mask_uint8.hpp, строка 22 · function

```
pair_t PXR_PEGTL_NAMESPACE::internal::peek_mask_uint8::peek(ParseInput & in)
```

AST · строки 22–28

```
24 Если ( in.empty() )
25   Возвращает { 0, 0 }
27 Возвращает { std::uint8_t( in.peek_uint8() & M ), 1 }
```

<a id="sym-759387"></a>

## PXR_PEGTL_NAMESPACE::internal::peek_uint_impl::peek

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/peek_uint.hpp, строка 24 · function

```
pair_t PXR_PEGTL_NAMESPACE::internal::peek_uint_impl::peek(ParseInput & in)
```

AST · строки 24–31

```
26 Если ( in.size( sizeof( data_t ) ) < sizeof( data_t ) )
27   Возвращает { 0, 0 }
29 Объявляет — const data_t data = R::read( in.current() );
30 Возвращает { data, sizeof( data_t ) }
```

<a id="sym-759388"></a>

## PXR_PEGTL_NAMESPACE::internal::peek_uint8::peek

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/peek_uint8.hpp, строка 21 · function

```
pair_t PXR_PEGTL_NAMESPACE::internal::peek_uint8::peek(ParseInput & in)
```

AST · строки 21–27

```
23 Если ( in.empty() )
24   Возвращает { 0, 0 }
26 Возвращает { in.peek_uint8(), 1 }
```

<a id="sym-759389"></a>

## PXR_PEGTL_NAMESPACE::internal::peek_utf16_impl::peek

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/peek_utf16.hpp, строка 28 · function

```
pair_t PXR_PEGTL_NAMESPACE::internal::peek_utf16_impl::peek(ParseInput & in)
```

AST · строки 28–46

```
30 Если ( in.size( 2 ) < 2 )
31   Возвращает { 0, 0 }
33 Объявляет — const char32_t t = R::read( in.current() );
34 Если ( ( t < 0xd800 ) || ( t > 0xdfff ) )
35   Возвращает { t, 2 }
37 Если ( ( t >= 0xdc00 ) || ( in.size( 4 ) < 4 ) )
38   Возвращает { 0, 0 }
40 Объявляет — const char32_t u = R::read( in.current() + 2 );
41 Если ( ( u >= 0xdc00 ) && ( u <= 0xdfff ) )
42   Объявляет — const auto cp = ( ( ( t & 0x03ff ) << 10 ) | ( u & 0x03ff ) ) + 0x10000;
43   Возвращает { cp, 4 }
45 Возвращает { 0, 0 }
```

<a id="sym-759390"></a>

## PXR_PEGTL_NAMESPACE::internal::peek_utf32_impl::peek

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/peek_utf32.hpp, строка 25 · function

```
pair_t PXR_PEGTL_NAMESPACE::internal::peek_utf32_impl::peek(ParseInput & in)
```

AST · строки 25–35

```
27 Если ( in.size( 4 ) < 4 )
28   Возвращает { 0, 0 }
30 Объявляет — const char32_t t = R::read( in.current() );
31 Если ( ( t <= 0x10ffff ) && !( t >= 0xd800 && t <= 0xdfff ) )
32   Возвращает { t, 4 }
34 Возвращает { 0, 0 }
```

<a id="sym-759391"></a>

## PXR_PEGTL_NAMESPACE::internal::read_uint16_be::read

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/read_uint.hpp, строка 19 · function

```
std::uint16_t PXR_PEGTL_NAMESPACE::internal::read_uint16_be::read(const void * d)
```

AST · строки 19–22

```
21 Возвращает be_to_h< std::uint16_t >( d )
```

<a id="sym-759392"></a>

## PXR_PEGTL_NAMESPACE::internal::read_uint16_le::read

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/read_uint.hpp, строка 29 · function

```
std::uint16_t PXR_PEGTL_NAMESPACE::internal::read_uint16_le::read(const void * d)
```

AST · строки 29–32

```
31 Возвращает le_to_h< std::uint16_t >( d )
```

<a id="sym-759393"></a>

## PXR_PEGTL_NAMESPACE::internal::read_uint32_be::read

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/read_uint.hpp, строка 39 · function

```
std::uint32_t PXR_PEGTL_NAMESPACE::internal::read_uint32_be::read(const void * d)
```

AST · строки 39–42

```
41 Возвращает be_to_h< std::uint32_t >( d )
```

<a id="sym-759394"></a>

## PXR_PEGTL_NAMESPACE::internal::read_uint32_le::read

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/read_uint.hpp, строка 49 · function

```
std::uint32_t PXR_PEGTL_NAMESPACE::internal::read_uint32_le::read(const void * d)
```

AST · строки 49–52

```
51 Возвращает le_to_h< std::uint32_t >( d )
```

<a id="sym-759395"></a>

## PXR_PEGTL_NAMESPACE::internal::read_uint64_be::read

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/read_uint.hpp, строка 59 · function

```
std::uint64_t PXR_PEGTL_NAMESPACE::internal::read_uint64_be::read(const void * d)
```

AST · строки 59–62

```
61 Возвращает be_to_h< std::uint64_t >( d )
```

<a id="sym-759396"></a>

## PXR_PEGTL_NAMESPACE::internal::read_uint64_le::read

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/read_uint.hpp, строка 69 · function

```
std::uint64_t PXR_PEGTL_NAMESPACE::internal::read_uint64_le::read(const void * d)
```

AST · строки 69–72

```
71 Возвращает le_to_h< std::uint64_t >( d )
```

<a id="sym-759397"></a>

## PXR_PEGTL_NAMESPACE::internal::set_stack_guard::set_stack_guard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/set_stack_guard.hpp, строка 19 · function

```
PXR_PEGTL_NAMESPACE::internal::set_stack_guard::set_stack_guard(std::set<Cs...> & set,Ts &&...ts)
```

AST · строки 19–22

```
20 Инициализирует — : m_i( set.emplace( std::forward< Ts >( ts )... ) ), m_s( set )
22 Пустое тело функции.
```

<a id="sym-759398"></a>

## PXR_PEGTL_NAMESPACE::internal::set_stack_guard::set_stack_guard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/set_stack_guard.hpp, строка 24 · prototype

```
PXR_PEGTL_NAMESPACE::internal::set_stack_guard::set_stack_guard(set_stack_guard &&)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759399"></a>

## PXR_PEGTL_NAMESPACE::internal::set_stack_guard::set_stack_guard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/set_stack_guard.hpp, строка 25 · prototype

```
PXR_PEGTL_NAMESPACE::internal::set_stack_guard::set_stack_guard(const set_stack_guard &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759400"></a>

## PXR_PEGTL_NAMESPACE::internal::set_stack_guard::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/set_stack_guard.hpp, строка 27 · prototype

```
set_stack_guard & PXR_PEGTL_NAMESPACE::internal::set_stack_guard::operator =(set_stack_guard &&)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759401"></a>

## PXR_PEGTL_NAMESPACE::internal::set_stack_guard::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/set_stack_guard.hpp, строка 28 · prototype

```
set_stack_guard & PXR_PEGTL_NAMESPACE::internal::set_stack_guard::operator =(const set_stack_guard &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759402"></a>

## PXR_PEGTL_NAMESPACE::internal::set_stack_guard::~set_stack_guard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/set_stack_guard.hpp, строка 30 · function

```
PXR_PEGTL_NAMESPACE::internal::set_stack_guard::~set_stack_guard()
```

AST · строки 30–35

```
32 Если ( m_i.second )
33   Вызывает m_s.erase( m_i.first )
```

<a id="sym-759403"></a>

## PXR_PEGTL_NAMESPACE::internal::set_stack_guard::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/set_stack_guard.hpp, строка 37 · function

```
PXR_PEGTL_NAMESPACE::internal::set_stack_guard::operator bool() const
```

Границы Ctags · строки 37–40

```
39 Возвращает m_i.second
```

<a id="sym-759404"></a>

## PXR_PEGTL_NAMESPACE::internal::set_stack_guard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/set_stack_guard.hpp, строка 48 · prototype

```
PXR_PEGTL_NAMESPACE::internal::set_stack_guard(std::set<Cs...> &,const typename std::set<Cs...>::value_type &)
```

Реализация для этой записи пока не установлена.

<a id="sym-759405"></a>

## PXR_PEGTL_NAMESPACE::internal::vector_stack_guard::vector_stack_guard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/vector_stack_guard.hpp, строка 19 · function

```
PXR_PEGTL_NAMESPACE::internal::vector_stack_guard::vector_stack_guard(std::vector<Cs...> & vector,Ts &&...ts)
```

AST · строки 19–23

```
20 Инициализирует — : m_s( vector )
22 Вызывает m_s.emplace_back( std::forward< Ts >( ts )... )
```

<a id="sym-759406"></a>

## PXR_PEGTL_NAMESPACE::internal::vector_stack_guard::vector_stack_guard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/vector_stack_guard.hpp, строка 25 · prototype

```
PXR_PEGTL_NAMESPACE::internal::vector_stack_guard::vector_stack_guard(vector_stack_guard &&)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759407"></a>

## PXR_PEGTL_NAMESPACE::internal::vector_stack_guard::vector_stack_guard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/vector_stack_guard.hpp, строка 26 · prototype

```
PXR_PEGTL_NAMESPACE::internal::vector_stack_guard::vector_stack_guard(const vector_stack_guard &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759408"></a>

## PXR_PEGTL_NAMESPACE::internal::vector_stack_guard::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/vector_stack_guard.hpp, строка 28 · prototype

```
vector_stack_guard & PXR_PEGTL_NAMESPACE::internal::vector_stack_guard::operator =(vector_stack_guard &&)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759409"></a>

## PXR_PEGTL_NAMESPACE::internal::vector_stack_guard::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/vector_stack_guard.hpp, строка 29 · prototype

```
vector_stack_guard & PXR_PEGTL_NAMESPACE::internal::vector_stack_guard::operator =(const vector_stack_guard &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759410"></a>

## PXR_PEGTL_NAMESPACE::internal::vector_stack_guard::~vector_stack_guard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/vector_stack_guard.hpp, строка 31 · function

```
PXR_PEGTL_NAMESPACE::internal::vector_stack_guard::~vector_stack_guard()
```

Передаёт управление m_s.pop_back без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает m_s.pop_back()
```

<a id="sym-759411"></a>

## PXR_PEGTL_NAMESPACE::internal::vector_stack_guard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/internal/vector_stack_guard.hpp, строка 41 · prototype

```
PXR_PEGTL_NAMESPACE::internal::vector_stack_guard(std::vector<Cs...> &,const typename std::vector<Cs...>::value_type &)
```

Реализация для этой записи пока не установлена.

<a id="sym-759412"></a>

## PXR_PEGTL_NAMESPACE::internal::bytes_guard::bytes_guard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/limit_bytes.hpp, строка 32 · function

```
PXR_PEGTL_NAMESPACE::internal::bytes_guard::bytes_guard(MemoryInput & in_in)
```

AST · строки 32–37

```
33 Инициализирует — : m_in( in_in ), m_end( in_in.end() )
36 Вызывает m_in.private_set_end( m_in.begin() + std::min( m_in.size(), Maximum ) )
```

<a id="sym-759413"></a>

## PXR_PEGTL_NAMESPACE::internal::bytes_guard::bytes_guard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/limit_bytes.hpp, строка 39 · prototype

```
PXR_PEGTL_NAMESPACE::internal::bytes_guard::bytes_guard(bytes_guard &&)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759414"></a>

## PXR_PEGTL_NAMESPACE::internal::bytes_guard::bytes_guard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/limit_bytes.hpp, строка 40 · prototype

```
PXR_PEGTL_NAMESPACE::internal::bytes_guard::bytes_guard(const bytes_guard &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759415"></a>

## PXR_PEGTL_NAMESPACE::internal::bytes_guard::~bytes_guard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/limit_bytes.hpp, строка 42 · function

```
PXR_PEGTL_NAMESPACE::internal::bytes_guard::~bytes_guard()
```

Передаёт управление m_in.private_set_end с аргументами  m_end . Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает m_in.private_set_end( m_end )
```

<a id="sym-759416"></a>

## PXR_PEGTL_NAMESPACE::internal::bytes_guard::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/limit_bytes.hpp, строка 47 · prototype

```
bytes_guard & PXR_PEGTL_NAMESPACE::internal::bytes_guard::operator =(bytes_guard &&)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759417"></a>

## PXR_PEGTL_NAMESPACE::internal::bytes_guard::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/limit_bytes.hpp, строка 48 · prototype

```
bytes_guard & PXR_PEGTL_NAMESPACE::internal::bytes_guard::operator =(const bytes_guard &)
```

Явное объявление · строки 48–48

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759418"></a>

## PXR_PEGTL_NAMESPACE::limit_bytes::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/limit_bytes.hpp, строка 68 · function

```
bool PXR_PEGTL_NAMESPACE::limit_bytes::match(ParseInput & in,States &&...st)
```

AST · строки 68–83

```
70 Объявляет — internal::bytes_guard< Maximum, ParseInput > bg( in );
71 Если ( PXR_PEGTL_NAMESPACE::match< Rule, A, M, Action, Control >( in, st... ) )
72   Если ( in.empty() && ( bg.m_end != in.current() ) )
73     Ветка препроцессора — #if defined( __cpp_exceptions )
74       Выбрасывает исключение — throw PXR_PEGTL_NAMESPACE::parse_error( "maximum allowed rule consumption reached", in );
75       Ветка препроцессора — #else
76         Вызывает std::fputs( "maximum allowed rule consumption reached\n", stderr )
77         Вызывает std::terminate()
80   Возвращает true
82 Возвращает false
```

<a id="sym-759419"></a>

## PXR_PEGTL_NAMESPACE::internal::depth_guard::depth_guard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/limit_depth.hpp, строка 28 · function

```
PXR_PEGTL_NAMESPACE::internal::depth_guard::depth_guard(std::size_t & depth)
```

AST · строки 28–32

```
29 Инициализирует — : m_depth( depth )
31 Операция — ++m_depth
```

<a id="sym-759420"></a>

## PXR_PEGTL_NAMESPACE::internal::depth_guard::depth_guard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/limit_depth.hpp, строка 34 · prototype

```
PXR_PEGTL_NAMESPACE::internal::depth_guard::depth_guard(depth_guard &&)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759421"></a>

## PXR_PEGTL_NAMESPACE::internal::depth_guard::depth_guard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/limit_depth.hpp, строка 35 · prototype

```
PXR_PEGTL_NAMESPACE::internal::depth_guard::depth_guard(const depth_guard &)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759422"></a>

## PXR_PEGTL_NAMESPACE::internal::depth_guard::~depth_guard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/limit_depth.hpp, строка 37 · function

```
PXR_PEGTL_NAMESPACE::internal::depth_guard::~depth_guard()
```

AST · строки 37–40

```
39 Операция — --m_depth
```

<a id="sym-759423"></a>

## PXR_PEGTL_NAMESPACE::internal::depth_guard::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/limit_depth.hpp, строка 42 · prototype

```
depth_guard & PXR_PEGTL_NAMESPACE::internal::depth_guard::operator =(depth_guard &&)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759424"></a>

## PXR_PEGTL_NAMESPACE::internal::depth_guard::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/limit_depth.hpp, строка 43 · prototype

```
depth_guard & PXR_PEGTL_NAMESPACE::internal::depth_guard::operator =(const depth_guard &)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759425"></a>

## PXR_PEGTL_NAMESPACE::limit_depth::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/limit_depth.hpp, строка 61 · function

```
bool PXR_PEGTL_NAMESPACE::limit_depth::match(ParseInput & in,States &&...st)
```

AST · строки 61–78

```
63 Если ( Control< Rule >::enable )
64   Объявляет — const internal::depth_guard dg( in.private_depth );
65   Если ( in.private_depth > Maximum )
66     Ветка препроцессора — #if defined( __cpp_exceptions )
67       Выбрасывает исключение — throw PXR_PEGTL_NAMESPACE::parse_error( "maximum parser rule nesting depth exceeded", in );
68       Ветка препроцессора — #else
69         Вызывает std::fputs( "maximum parser rule nesting depth exceeded\n", stderr )
70         Вызывает std::terminate()
73   Возвращает PXR_PEGTL_NAMESPACE::match< Rule, A, M, Action, Control >( in, st... )
75 Иначе
76   Возвращает PXR_PEGTL_NAMESPACE::match< Rule, A, M, Action, Control >( in, st... )
```

<a id="sym-759426"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::basic_node::basic_node

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 49 · prototype

```
PXR_PEGTL_NAMESPACE::parse_tree::basic_node::basic_node()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-759427"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::basic_node::basic_node

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 53 · prototype

```
PXR_PEGTL_NAMESPACE::parse_tree::basic_node::basic_node(const basic_node &)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759428"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::basic_node::basic_node

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 54 · prototype

```
PXR_PEGTL_NAMESPACE::parse_tree::basic_node::basic_node(basic_node &&)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759429"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::basic_node::~basic_node

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 56 · prototype

```
PXR_PEGTL_NAMESPACE::parse_tree::basic_node::~basic_node()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-759430"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::basic_node::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 59 · prototype

```
basic_node & PXR_PEGTL_NAMESPACE::parse_tree::basic_node::operator =(const basic_node &)
```

Явное объявление · строки 59–59

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759431"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::basic_node::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 60 · prototype

```
basic_node & PXR_PEGTL_NAMESPACE::parse_tree::basic_node::operator =(basic_node &&)
```

Явное объявление · строки 60–60

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759432"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::basic_node::is_root

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 62 · function

```
bool PXR_PEGTL_NAMESPACE::parse_tree::basic_node::is_root() const
```

Возвращает результат type.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает type.empty()
```

<a id="sym-759433"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::basic_node::is_type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 68 · function

```
bool PXR_PEGTL_NAMESPACE::parse_tree::basic_node::is_type() const
```

AST · строки 68–72

```
70 Объявляет — const auto u = demangle< U >();
71 Возвращает ( ( type.data() == u.data() ) && ( type.size() == u.size() ) ) || ( type == u )
```

<a id="sym-759434"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::basic_node::set_type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 75 · function

```
void PXR_PEGTL_NAMESPACE::parse_tree::basic_node::set_type()
```

AST · строки 75–78

```
77 Записывает в type значение demangle< U >()
```

<a id="sym-759435"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::basic_node::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 80 · function

```
position PXR_PEGTL_NAMESPACE::parse_tree::basic_node::begin() const
```

Возвращает результат position с аргументами  m_begin, source . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает position( m_begin, source )
```

<a id="sym-759436"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::basic_node::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 85 · function

```
position PXR_PEGTL_NAMESPACE::parse_tree::basic_node::end() const
```

Возвращает результат position с аргументами  m_end, source . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает position( m_end, source )
```

<a id="sym-759437"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::basic_node::has_content

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 90 · function

```
bool PXR_PEGTL_NAMESPACE::parse_tree::basic_node::has_content() const
```

Результат определяет оператор != для левого операнда m_end.data и правого операнда nullptr.

AST · строки 90–93

```
92 Возвращает m_end.data != nullptr
```

<a id="sym-759438"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::basic_node::string_view

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 95 · function

```
std::string_view PXR_PEGTL_NAMESPACE::parse_tree::basic_node::string_view() const
```

AST · строки 95–99

```
97 Вызывает assert( has_content() )
98 Возвращает std::string_view( m_begin.data, m_end.data - m_begin.data )
```

<a id="sym-759439"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::basic_node::string

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 101 · function

```
std::string PXR_PEGTL_NAMESPACE::parse_tree::basic_node::string() const
```

AST · строки 101–105

```
103 Вызывает assert( has_content() )
104 Возвращает std::string( m_begin.data, m_end.data )
```

<a id="sym-759440"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::basic_node::as_memory_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 108 · function

```
memory_input<P,Eol> PXR_PEGTL_NAMESPACE::parse_tree::basic_node::as_memory_input() const
```

AST · строки 108–112

```
110 Вызывает assert( has_content() )
111 Возвращает { m_begin.data, m_end.data, source, m_begin.byte, m_begin.line, m_begin.column }
```

<a id="sym-759441"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::basic_node::remove_content

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 115 · function

```
void PXR_PEGTL_NAMESPACE::parse_tree::basic_node::remove_content(States &&...)
```

AST · строки 115–118

```
117 Записывает в m_end значение PXR_PEGTL_NAMESPACE::internal::iterator()
```

<a id="sym-759442"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::basic_node::start

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 122 · function

```
void PXR_PEGTL_NAMESPACE::parse_tree::basic_node::start(const ParseInput & in,States &&...)
```

AST · строки 122–127

```
124 Вызывает set_type< Rule >()
125 Записывает в source значение in.source()
126 Записывает в m_begin значение PXR_PEGTL_NAMESPACE::internal::iterator( in.iterator() )
```

<a id="sym-759443"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::basic_node::success

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 131 · function

```
void PXR_PEGTL_NAMESPACE::parse_tree::basic_node::success(const ParseInput & in,States &&...)
```

AST · строки 131–134

```
133 Записывает в m_end значение PXR_PEGTL_NAMESPACE::internal::iterator( in.iterator() )
```

<a id="sym-759444"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::basic_node::failure

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 138 · function

```
void PXR_PEGTL_NAMESPACE::parse_tree::basic_node::failure(const ParseInput &,States &&...)
```

AST · строки 138–139

```
139 Пустое тело функции.
```

<a id="sym-759445"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::basic_node::emplace_back

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 146 · function

```
void PXR_PEGTL_NAMESPACE::parse_tree::basic_node::emplace_back(std::unique_ptr<node_t> && child,States &&...)
```

AST · строки 146–150

```
148 Вызывает assert( child )
149 Вызывает children.emplace_back( std::move( child ) )
```

<a id="sym-759446"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::internal::state::state

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 164 · function

```
PXR_PEGTL_NAMESPACE::parse_tree::internal::state::state()
```

Передаёт управление emplace_back без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает emplace_back()
```

<a id="sym-759447"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::internal::state::emplace_back

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 169 · function

```
void PXR_PEGTL_NAMESPACE::parse_tree::internal::state::emplace_back()
```

AST · строки 169–172

```
171 Вызывает stack.emplace_back( std::make_unique< Node >() )
```

<a id="sym-759448"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::internal::state::back

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 174 · function

```
std::unique_ptr<Node> & PXR_PEGTL_NAMESPACE::parse_tree::internal::state::back()
```

Границы Ctags · строки 174–178

```
176 Вызывает assert( !stack.empty() )
177 Возвращает stack.back()
```

<a id="sym-759449"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::internal::state::pop_back

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 180 · function

```
void PXR_PEGTL_NAMESPACE::parse_tree::internal::state::pop_back()
```

AST · строки 180–184

```
182 Вызывает assert( !stack.empty() )
183 Возвращает stack.pop_back()
```

<a id="sym-759450"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::internal::transform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 188 · function

```
void PXR_PEGTL_NAMESPACE::parse_tree::internal::transform(Parameters &&...)
```

AST · строки 188–189

```
189 Пустое тело функции.
```

<a id="sym-759451"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::internal::transform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 192 · function

```
auto PXR_PEGTL_NAMESPACE::parse_tree::internal::transform(const ParseInput & in,std::unique_ptr<Node> & n,States &&...st)
```

Передаёт управление Selector::transform с аргументами  in, n, st... . Сам вызов записан как отдельная инструкция.

AST · строки 192–196

```
195 Вызывает Selector::transform( in, n, st... )
```

<a id="sym-759452"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::internal::transform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 199 · function

```
auto PXR_PEGTL_NAMESPACE::parse_tree::internal::transform(const ParseInput &,std::unique_ptr<Node> & n,States &&...st)
```

Передаёт управление Selector::transform с аргументами  n, st... . Сам вызов записан как отдельная инструкция.

AST · строки 199–203

```
202 Вызывает Selector::transform( n, st... )
```

<a id="sym-759453"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::internal::make_control::state_handler::start

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 256 · function

```
void PXR_PEGTL_NAMESPACE::parse_tree::internal::make_control::state_handler::start(const ParseInput &,state<Node> & state,States &&...)
```

Передаёт управление state.emplace_back без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 256–259

```
258 Вызывает state.emplace_back()
```

<a id="sym-759454"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::internal::make_control::state_handler::success

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 262 · function

```
void PXR_PEGTL_NAMESPACE::parse_tree::internal::make_control::state_handler::success(const ParseInput &,state<Node> & state,States &&...)
```

AST · строки 262–269

```
264 Объявляет — auto n = std::move( state.back() );
265 Вызывает state.pop_back()
266 Перебор — for( auto& c : n->children )
267   Вызывает state.back()->children.emplace_back( std::move( c ) )
```

<a id="sym-759455"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::internal::make_control::state_handler::failure

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 272 · function

```
void PXR_PEGTL_NAMESPACE::parse_tree::internal::make_control::state_handler::failure(const ParseInput &,state<Node> & state,States &&...)
```

Передаёт управление state.pop_back без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 272–275

```
274 Вызывает state.pop_back()
```

<a id="sym-759456"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::internal::make_control::state_handler::unwind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 278 · function

```
void PXR_PEGTL_NAMESPACE::parse_tree::internal::make_control::state_handler::unwind(const ParseInput &,state<Node> & state,States &&...)
```

Передаёт управление state.pop_back без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает state.pop_back()
```

<a id="sym-759457"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::internal::make_control::state_handler::start

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 290 · function

```
void PXR_PEGTL_NAMESPACE::parse_tree::internal::make_control::state_handler::start(const ParseInput & in,state<Node> & state,States &&...st)
```

AST · строки 290–295

```
292 Вызывает Control< Rule >::start( in, st... )
293 Вызывает state.emplace_back()
294 Вызывает state.back()->template start< Rule >( in, st... )
```

<a id="sym-759458"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::internal::make_control::state_handler::success

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 298 · function

```
void PXR_PEGTL_NAMESPACE::parse_tree::internal::make_control::state_handler::success(const ParseInput & in,state<Node> & state,States &&...st)
```

AST · строки 298–308

```
300 Объявляет — auto n = std::move( state.back() );
301 Вызывает state.pop_back()
302 Вызывает n->template success< Rule >( in, st... )
303 Вызывает transform< Selector< Rule > >( in, n, st... )
304 Если ( n )
305   Вызывает state.back()->emplace_back( std::move( n ), st... )
307 Вызывает Control< Rule >::success( in, st... )
```

<a id="sym-759459"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::internal::make_control::state_handler::failure

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 311 · function

```
void PXR_PEGTL_NAMESPACE::parse_tree::internal::make_control::state_handler::failure(const ParseInput & in,state<Node> & state,States &&...st)
```

AST · строки 311–316

```
313 Вызывает state.back()->template failure< Rule >( in, st... )
314 Вызывает state.pop_back()
315 Вызывает Control< Rule >::failure( in, st... )
```

<a id="sym-759460"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::internal::make_control::state_handler::unwind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 319 · function

```
void PXR_PEGTL_NAMESPACE::parse_tree::internal::make_control::state_handler::unwind(const ParseInput & in,state<Node> & state,States &&...st)
```

AST · строки 319–332

```
321 Если ( node_has_unwind< Node, Rule, void, const ParseInput&, States... > )
322   Вызывает state.back()->template unwind< Rule >( in, st... )
324 Вызывает state.pop_back()
325 Если ( control_has_unwind< Control< Rule >, const ParseInput&, States... > )
326   Вызывает Control< Rule >::unwind( in, st... )
328 Ветка препроцессора — #if defined( _MSC_VER )
329   Операция — ( (void)st, ... )
```

<a id="sym-759461"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::remove_content::transform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 388 · function

```
void PXR_PEGTL_NAMESPACE::parse_tree::remove_content::transform(std::unique_ptr<Node> & n,States &&...st)
```

Передаёт управление n->remove_content с аргументами  st... . Сам вызов записан как отдельная инструкция.

AST · строки 388–391

```
390 Вызывает n->remove_content( st... )
```

<a id="sym-759462"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::fold_one::transform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 399 · function

```
void PXR_PEGTL_NAMESPACE::parse_tree::fold_one::transform(std::unique_ptr<Node> & n,States &&...st)
```

AST · строки 399–407

```
401 Если ( n->children.size() == 1 )
402   Записывает в n значение std::move( n->children.front() )
404 Иначе
405   Вызывает n->remove_content( st... )
```

<a id="sym-759463"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::discard_empty::transform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 415 · function

```
void PXR_PEGTL_NAMESPACE::parse_tree::discard_empty::transform(std::unique_ptr<Node> & n,States &&...st)
```

AST · строки 415–423

```
417 Если ( n->children.empty() )
418   Вызывает n.reset()
420 Иначе
421   Вызывает n->remove_content( st... )
```

<a id="sym-759464"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::parse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 433 · function

```
std::unique_ptr<Node> PXR_PEGTL_NAMESPACE::parse_tree::parse(ParseInput && in,States &&...st)
```

AST · строки 433–441

```
435 Объявляет — internal::state< Node > state;
436 Если ( !PXR_PEGTL_NAMESPACE::parse< Rule, Action, internal::make_control< Node, Selector, Control >::template type >( in, st..., state ) )
437   Возвращает nullptr
439 Вызывает assert( state.stack.size() == 1 )
440 Возвращает std::move( state.back() )
```

<a id="sym-759465"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::parse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree.hpp, строка 449 · function

```
std::unique_ptr<node> PXR_PEGTL_NAMESPACE::parse_tree::parse(ParseInput && in,States &&...st)
```

AST · строки 449–452

```
451 Возвращает parse< Rule, node, Selector, Action, Control >( in, st... )
```

<a id="sym-759466"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::internal::escape

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree_to_dot.hpp, строка 17 · function

```
void PXR_PEGTL_NAMESPACE::parse_tree::internal::escape(std::ostream & os,const std::string_view s)
```

AST · строки 17–75

```
19 Объявляет — static const char* h = "0123456789abcdef";
21 Объявляет — const char* p = s.data();
22 Объявляет — const char* l = p;
23 Объявляет — const char* const e = s.data() + s.size();
24 Цикл с условием — while( p != e )
25   Объявляет — const unsigned char c = *p;
26   Если ( c == '\\' )
27     Вызывает os.write( l, p - l )
28     Записывает в l значение ++p
29     Операция — os << "\\\\\\\\"
31   Иначе
31     Если ( c == '"' )
32       Вызывает os.write( l, p - l )
33       Записывает в l значение ++p
34       Операция — os << "\\\\\\\""
36     Иначе
36       Если ( c < 32 )
37         Вызывает os.write( l, p - l )
38         Записывает в l значение ++p
39         Выбор ветви — switch( c )
40           Ветка '\a'
41             Операция — os << "\\\\a"
42             Выходит из ближайшего цикла или switch — break;
43           Ветка '\b'
44             Операция — os << "\\\\b"
45             Выходит из ближайшего цикла или switch — break;
46           Ветка '\f'
47             Операция — os << "\\\\f"
48             Выходит из ближайшего цикла или switch — break;
49           Ветка '\n'
50             Операция — os << "\\\\n"
51             Выходит из ближайшего цикла или switch — break;
52           Ветка '\r'
53             Операция — os << "\\\\r"
54             Выходит из ближайшего цикла или switch — break;
55           Ветка '\t'
56             Операция — os << "\\\\t"
57             Выходит из ближайшего цикла или switch — break;
58           Ветка '\v'
59             Операция — os << "\\\\v"
60             Выходит из ближайшего цикла или switch — break;
61           Ветка default
62             Операция — os << "\\\\u00" << h[ ( c & 0xf0 ) >> 4 ] << h[ c & 0x0f ]
65       Иначе
65         Если ( c == 127 )
66           Вызывает os.write( l, p - l )
67           Записывает в l значение ++p
68           Операция — os << "\\\\u007f"
70         Иначе
71           Операция — ++p
74 Вызывает os.write( l, p - l )
```

<a id="sym-759467"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::internal::print_dot_node

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree_to_dot.hpp, строка 78 · function

```
void PXR_PEGTL_NAMESPACE::parse_tree::internal::print_dot_node(std::ostream & os,const Node & n,const std::string_view s)
```

AST · строки 78–97

```
80 Операция — os << "  x" << &n << " [ label=\""
81 Вызывает escape( os, s )
82 Если ( n.has_content() )
83   Операция — os << "\\n\\\""
84   Вызывает escape( os, n.string_view() )
85   Операция — os << "\\\""
87 Операция — os << "\" ]\n"
88 Если ( !n.children.empty() )
89   Операция — os << "  x" << &n << " -> { "
90   Перебор — for( auto& up : n.children )
91     Операция — os << "x" << up.get() << ( ( up == n.children.back() ) ? " }\n" : ", " )
93   Перебор — for( auto& up : n.children )
94     Вызывает print_dot_node( os, *up, up->type )
```

<a id="sym-759468"></a>

## PXR_PEGTL_NAMESPACE::parse_tree::print_dot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/parse_tree_to_dot.hpp, строка 102 · function

```
void PXR_PEGTL_NAMESPACE::parse_tree::print_dot(std::ostream & os,const Node & n)
```

AST · строки 102–107

```
104 Операция — os << "digraph parse_tree\n{\n"
105 Вызывает internal::print_dot_node( os, n, n.is_root() ? "ROOT" : n.type )
106 Операция — os << "}\n"
```

<a id="sym-759469"></a>

## PXR_PEGTL_NAMESPACE::internal::predicates_and_test::test

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/predicates.hpp, строка 29 · function

```
bool PXR_PEGTL_NAMESPACE::internal::predicates_and_test::test(const data_t c)
```

AST · строки 29–32

```
31 Возвращает ( Ps::test( c ) && ... )
```

<a id="sym-759470"></a>

## PXR_PEGTL_NAMESPACE::internal::predicate_not_test::test

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/predicates.hpp, строка 41 · function

```
bool PXR_PEGTL_NAMESPACE::internal::predicate_not_test::test(const data_t c)
```

AST · строки 41–44

```
43 Возвращает !P::test( c )
```

<a id="sym-759471"></a>

## PXR_PEGTL_NAMESPACE::internal::predicates_or_test::test

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/predicates.hpp, строка 53 · function

```
bool PXR_PEGTL_NAMESPACE::internal::predicates_or_test::test(const data_t c)
```

AST · строки 53–56

```
55 Возвращает ( Ps::test( c ) || ... )
```

<a id="sym-759472"></a>

## PXR_PEGTL_NAMESPACE::internal::predicates::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/predicates.hpp, строка 76 · function

```
bool PXR_PEGTL_NAMESPACE::internal::predicates::match(ParseInput & in)
```

AST · строки 76–85

```
78 Если ( const auto t = Peek::peek( in ) )
79   Если ( test( t.data ) )
80     Вызывает bump_help< predicates >( in, t.size )
81     Возвращает true
84 Возвращает false
```

<a id="sym-759473"></a>

## PXR_PEGTL_NAMESPACE::internal::print_names::visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/print.hpp, строка 21 · function

```
void PXR_PEGTL_NAMESPACE::internal::print_names::visit(std::ostream & os)
```

AST · строки 21–24

```
23 Операция — os << demangle< Name >() << '\n'
```

<a id="sym-759474"></a>

## PXR_PEGTL_NAMESPACE::internal::print_debug::visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/print.hpp, строка 30 · function

```
void PXR_PEGTL_NAMESPACE::internal::print_debug::visit(std::ostream & os)
```

AST с фрагментами · строки 30–43

```
32 Объявляет — const auto first = demangle< Name >();
33 Операция — os << first << '\n'
35 Объявляет — const auto second = demangle< typename Name::rule_t >();
36 Если ( first != second )
37   Операция — os << " (aka) " << second << '\n'
40 Фрагмент с неоднозначным синтаксисом — print_subs( os, typename Name::subs_t() )
40 Операция — ;
42 Операция — os << '\n'
```

<a id="sym-759475"></a>

## PXR_PEGTL_NAMESPACE::internal::print_debug::print_subs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/print.hpp, строка 47 · function

```
void PXR_PEGTL_NAMESPACE::internal::print_debug::print_subs(std::ostream & os,type_list<Rules...>)
```

AST · строки 47–50

```
49 Операция — ( print_sub< Rules >( os ), ... )
```

<a id="sym-759476"></a>

## PXR_PEGTL_NAMESPACE::internal::print_debug::print_sub

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/print.hpp, строка 53 · function

```
void PXR_PEGTL_NAMESPACE::internal::print_debug::print_sub(std::ostream & os)
```

AST · строки 53–56

```
55 Операция — os << " (sub) " << demangle< Rule >() << '\n'
```

<a id="sym-759477"></a>

## PXR_PEGTL_NAMESPACE::print_names

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/print.hpp, строка 62 · function

```
void PXR_PEGTL_NAMESPACE::print_names(std::ostream & os)
```

AST · строки 62–65

```
64 Вызывает visit< Grammar, internal::print_names >( os )
```

<a id="sym-759478"></a>

## PXR_PEGTL_NAMESPACE::print_debug

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/print.hpp, строка 68 · function

```
void PXR_PEGTL_NAMESPACE::print_debug(std::ostream & os)
```

AST · строки 68–71

```
70 Вызывает visit< Grammar, internal::print_debug >( os )
```

<a id="sym-759479"></a>

## PXR_PEGTL_NAMESPACE::operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/print_coverage.hpp, строка 13 · function

```
std::ostream & PXR_PEGTL_NAMESPACE::operator <<(std::ostream & os,const coverage_result & result)
```

Границы Ctags · строки 13–49

```
15 Операция — os << "[\n"
16 Объявляет — bool f = true;
17 Перебор — for( const auto& [ k, v ] : result )
18   Если ( f )
19     Записывает в f значение false
21   Иначе
22     Операция — os << ",\n"
24   Операция — os << "  {\n" << "    \"rule\": \"" << k << "\",\n" << "    \"start\": " << v.start << ", \"success\": " << v.success << ", \"failure\": " << v.failure << ", \"unwind\": " << v.unwind << ", \"raise\": " << v.raise << ",\n"
27   Если ( v.branches.empty() )
28     Операция — os << "    \"branches\": []\n"
30   Иначе
31     Операция — os << "    \"branches\": [\n"
32     Объявляет — bool f2 = true;
33     Перебор — for( const auto& [ k2, v2 ] : v.branches )
34       Если ( f2 )
35         Записывает в f2 значение false
37       Иначе
38         Операция — os << ",\n"
40       Операция — os << "      { \"branch\": \"" << k2 << "\", \"start\": " << v2.start << ", \"success\": " << v2.success << ", \"failure\": " << v2.failure << ", \"unwind\": " << v2.unwind << ", \"raise\": " << v2.raise << " }"
42     Операция — os << "\n    ]\n"
44   Операция — os << "  }"
46 Операция — os << "\n"
47 Операция — os << "]\n"
48 Возвращает os
```

<a id="sym-759480"></a>

## PXR_PEGTL_NAMESPACE::internal::raw_string_open::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/raw_string.hpp, строка 35 · function

```
bool PXR_PEGTL_NAMESPACE::internal::raw_string_open::match(ParseInput & in,std::size_t & marker_size)
```

AST · строки 35–54

```
37 Если ( in.empty() || ( in.peek_char( 0 ) != Open ) )
38   Возвращает false
40 Цикл — for( std::size_t i = 1; i < in.size( i + 1 ); ++i )
41   Выбор ветви — switch( const auto c = in.peek_char( i ) )
42     Ветка Open
43       Записывает в marker_size значение i + 1
44       Вызывает in.bump_in_this_line( marker_size )
45       Операция — (void)eol::match( in )
46       Возвращает true
47     Ветка Marker
48       Выходит из ближайшего цикла или switch — break;
49     Ветка default
50       Возвращает false
53 Возвращает false
```

<a id="sym-759481"></a>

## PXR_PEGTL_NAMESPACE::internal::at_raw_string_close::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/raw_string.hpp, строка 73 · function

```
bool PXR_PEGTL_NAMESPACE::internal::at_raw_string_close::match(ParseInput & in,const std::size_t & marker_size)
```

AST · строки 73–90

```
75 Если ( in.size( marker_size ) < marker_size )
76   Возвращает false
78 Если ( in.peek_char( 0 ) != Close )
79   Возвращает false
81 Если ( in.peek_char( marker_size - 1 ) != Close )
82   Возвращает false
84 Цикл — for( std::size_t i = 0; i < ( marker_size - 2 ); ++i )
85   Если ( in.peek_char( i + 1 ) != Marker )
86     Возвращает false
89 Возвращает true
```

<a id="sym-759482"></a>

## PXR_PEGTL_NAMESPACE::internal::raw_string_until::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/raw_string.hpp, строка 115 · function

```
bool PXR_PEGTL_NAMESPACE::internal::raw_string_until::match(ParseInput & in,const std::size_t & marker_size,States &&...)
```

AST · строки 115–126

```
117 Объявляет — auto m = in.template mark< M >();
119 Цикл с условием — while( !Control< Cond >::template match< A, rewind_mode::required, Action, Control >( in, marker_size ) )
120   Если ( in.empty() )
121     Возвращает false
123   Вызывает in.bump()
125 Возвращает m( true )
```

<a id="sym-759483"></a>

## PXR_PEGTL_NAMESPACE::internal::raw_string_until::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/raw_string.hpp, строка 143 · function

```
bool PXR_PEGTL_NAMESPACE::internal::raw_string_until::match(ParseInput & in,const std::size_t & marker_size,States &&...st)
```

AST · строки 143–154

```
145 Объявляет — auto m = in.template mark< M >();
146 Операция — using m_t = decltype( m );
148 Цикл с условием — while( !Control< Cond >::template match< A, rewind_mode::required, Action, Control >( in, marker_size ) )
149   Если ( !Control< Rule >::template match< A, m_t::next_rewind_mode, Action, Control >( in, st... ) )
150     Возвращает false
153 Возвращает m( true )
```

<a id="sym-759484"></a>

## PXR_PEGTL_NAMESPACE::raw_string::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/raw_string.hpp, строка 207 · function

```
bool PXR_PEGTL_NAMESPACE::raw_string::match(ParseInput & in,States &&...st)
```

AST · строки 207–217

```
209 Объявляет — std::size_t marker_size;
210 Если ( Control< internal::raw_string_open< Open, Marker > >::template match< A, M, Action, Control >( in, marker_size ) )
211   Если ( Control< content >::template match< A, M, Action, Control >( in, marker_size, st... ) )
212     Вызывает in.bump_in_this_line( marker_size )
213     Возвращает true
216 Возвращает false
```

<a id="sym-759485"></a>

## PXR_PEGTL_NAMESPACE::remove_first_state::start

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/remove_first_state.hpp, строка 25 · function

```
void PXR_PEGTL_NAMESPACE::remove_first_state::start(const ParseInput & in,State &&,States &&...st)
```

Передаёт управление Base::start с аргументами  in, st... . Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает Base::start( in, st... )
```

<a id="sym-759486"></a>

## PXR_PEGTL_NAMESPACE::remove_first_state::success

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/remove_first_state.hpp, строка 31 · function

```
void PXR_PEGTL_NAMESPACE::remove_first_state::success(const ParseInput & in,State &&,States &&...st)
```

Передаёт управление Base::success с аргументами  in, st... . Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Base::success( in, st... )
```

<a id="sym-759487"></a>

## PXR_PEGTL_NAMESPACE::remove_first_state::failure

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/remove_first_state.hpp, строка 37 · function

```
void PXR_PEGTL_NAMESPACE::remove_first_state::failure(const ParseInput & in,State &&,States &&...st)
```

Передаёт управление Base::failure с аргументами  in, st... . Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает Base::failure( in, st... )
```

<a id="sym-759488"></a>

## PXR_PEGTL_NAMESPACE::remove_first_state::raise

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/remove_first_state.hpp, строка 43 · function

```
void PXR_PEGTL_NAMESPACE::remove_first_state::raise(const ParseInput & in,State &&,States &&...st)
```

Передаёт управление Base::raise с аргументами  in, st... . Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает Base::raise( in, st... )
```

<a id="sym-759489"></a>

## PXR_PEGTL_NAMESPACE::remove_first_state::unwind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/remove_first_state.hpp, строка 49 · function

```
std::enable_if_t<internal::has_unwind<Base,void,const ParseInput &,States...>> PXR_PEGTL_NAMESPACE::remove_first_state::unwind(const ParseInput & in,State &&,States &&...st)
```

Передаёт управление Base::unwind с аргументами  in, st... . Сам вызов записан как отдельная инструкция.

AST · строки 49–53

```
52 Вызывает Base::unwind( in, st... )
```

<a id="sym-759490"></a>

## PXR_PEGTL_NAMESPACE::remove_first_state::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/remove_first_state.hpp, строка 56 · function

```
auto PXR_PEGTL_NAMESPACE::remove_first_state::apply(const Iterator & begin,const ParseInput & in,State &&,States &&...st)
```

AST · строки 56–60

```
59 Возвращает Base::template apply< Action >( begin, in, st... )
```

<a id="sym-759491"></a>

## PXR_PEGTL_NAMESPACE::remove_first_state::apply0

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/remove_first_state.hpp, строка 63 · function

```
auto PXR_PEGTL_NAMESPACE::remove_first_state::apply0(const ParseInput & in,State &&,States &&...st)
```

AST · строки 63–67

```
66 Возвращает Base::template apply0< Action >( in, st... )
```

<a id="sym-759492"></a>

## PXR_PEGTL_NAMESPACE::remove_last_states::start_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/remove_last_states.hpp, строка 26 · function

```
void PXR_PEGTL_NAMESPACE::remove_last_states::start_impl(const ParseInput & in,const Tuple & t,std::index_sequence<Is...>)
```

AST · строки 26–29

```
28 Вызывает Base::start( in, std::get< Is >( t )... )
```

<a id="sym-759493"></a>

## PXR_PEGTL_NAMESPACE::remove_last_states::start

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/remove_last_states.hpp, строка 32 · function

```
void PXR_PEGTL_NAMESPACE::remove_last_states::start(const ParseInput & in,States &&...st)
```

AST · строки 32–35

```
34 Вызывает start_impl( in, std::tie( st... ), std::make_index_sequence< sizeof...( st ) - N >() )
```

<a id="sym-759494"></a>

## PXR_PEGTL_NAMESPACE::remove_last_states::success_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/remove_last_states.hpp, строка 38 · function

```
void PXR_PEGTL_NAMESPACE::remove_last_states::success_impl(const ParseInput & in,const Tuple & t,std::index_sequence<Is...>)
```

AST · строки 38–41

```
40 Вызывает Base::success( in, std::get< Is >( t )... )
```

<a id="sym-759495"></a>

## PXR_PEGTL_NAMESPACE::remove_last_states::success

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/remove_last_states.hpp, строка 44 · function

```
void PXR_PEGTL_NAMESPACE::remove_last_states::success(const ParseInput & in,States &&...st)
```

AST · строки 44–47

```
46 Вызывает success_impl( in, std::tie( st... ), std::make_index_sequence< sizeof...( st ) - N >() )
```

<a id="sym-759496"></a>

## PXR_PEGTL_NAMESPACE::remove_last_states::failure_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/remove_last_states.hpp, строка 50 · function

```
void PXR_PEGTL_NAMESPACE::remove_last_states::failure_impl(const ParseInput & in,const Tuple & t,std::index_sequence<Is...>)
```

AST · строки 50–53

```
52 Вызывает Base::failure( in, std::get< Is >( t )... )
```

<a id="sym-759497"></a>

## PXR_PEGTL_NAMESPACE::remove_last_states::failure

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/remove_last_states.hpp, строка 56 · function

```
void PXR_PEGTL_NAMESPACE::remove_last_states::failure(const ParseInput & in,States &&...st)
```

AST · строки 56–59

```
58 Вызывает failure_impl( in, std::tie( st... ), std::make_index_sequence< sizeof...( st ) - N >() )
```

<a id="sym-759498"></a>

## PXR_PEGTL_NAMESPACE::remove_last_states::raise_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/remove_last_states.hpp, строка 62 · function

```
void PXR_PEGTL_NAMESPACE::remove_last_states::raise_impl(const ParseInput & in,const Tuple & t,std::index_sequence<Is...>)
```

AST · строки 62–65

```
64 Вызывает Base::raise( in, std::get< Is >( t )... )
```

<a id="sym-759499"></a>

## PXR_PEGTL_NAMESPACE::remove_last_states::raise

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/remove_last_states.hpp, строка 68 · function

```
void PXR_PEGTL_NAMESPACE::remove_last_states::raise(const ParseInput & in,States &&...st)
```

AST · строки 68–71

```
70 Вызывает raise_impl( in, std::tie( st... ), std::make_index_sequence< sizeof...( st ) - N >() )
```

<a id="sym-759500"></a>

## PXR_PEGTL_NAMESPACE::remove_last_states::unwind_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/remove_last_states.hpp, строка 74 · function

```
std::enable_if_t<internal::has_unwind<Base,void,const ParseInput &,std::tuple_element_t<Is,Tuple>...>> PXR_PEGTL_NAMESPACE::remove_last_states::unwind_impl(const ParseInput & in,const Tuple & t,std::index_sequence<Is...>)
```

AST · строки 74–78

```
77 Вызывает Base::unwind( in, std::get< Is >( t )... )
```

<a id="sym-759501"></a>

## PXR_PEGTL_NAMESPACE::remove_last_states::unwind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/remove_last_states.hpp, строка 81 · function

```
decltype(unwind_impl (in,std::tie (st...),std::make_index_sequence<sizeof...(st)-N> ())) PXR_PEGTL_NAMESPACE::remove_last_states::unwind(const ParseInput & in,States &&...st)
```

AST · строки 81–85

```
84 Вызывает unwind_impl( in, std::tie( st... ), std::make_index_sequence< sizeof...( st ) - N >() )
```

<a id="sym-759502"></a>

## PXR_PEGTL_NAMESPACE::remove_last_states::apply_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/remove_last_states.hpp, строка 88 · function

```
auto PXR_PEGTL_NAMESPACE::remove_last_states::apply_impl(const Iterator & begin,const ParseInput & in,const Tuple & t,std::index_sequence<Is...>)
```

AST · строки 88–92

```
91 Возвращает Base::template apply< Action >( begin, in, std::get< Is >( t )... )
```

<a id="sym-759503"></a>

## PXR_PEGTL_NAMESPACE::remove_last_states::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/remove_last_states.hpp, строка 95 · function

```
auto PXR_PEGTL_NAMESPACE::remove_last_states::apply(const Iterator & begin,const ParseInput & in,States &&...st)
```

AST · строки 95–99

```
98 Возвращает apply_impl< Action >( begin, in, std::tie( st... ), std::make_index_sequence< sizeof...( st ) - N >() )
```

<a id="sym-759504"></a>

## PXR_PEGTL_NAMESPACE::remove_last_states::apply0_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/remove_last_states.hpp, строка 102 · function

```
auto PXR_PEGTL_NAMESPACE::remove_last_states::apply0_impl(const ParseInput & in,const Tuple & t,std::index_sequence<Is...>)
```

AST · строки 102–106

```
105 Возвращает Base::template apply0< Action >( in, std::get< Is >( t )... )
```

<a id="sym-759505"></a>

## PXR_PEGTL_NAMESPACE::remove_last_states::apply0

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/remove_last_states.hpp, строка 109 · function

```
auto PXR_PEGTL_NAMESPACE::remove_last_states::apply0(const ParseInput & in,States &&...st)
```

AST · строки 109–113

```
112 Возвращает apply0_impl< Action >( in, std::tie( st... ), std::make_index_sequence< sizeof...( st ) - N >() )
```

<a id="sym-759506"></a>

## PXR_PEGTL_NAMESPACE::internal::rep_one_min_max::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/rep_one_min_max.hpp, строка 36 · function

```
bool PXR_PEGTL_NAMESPACE::internal::rep_one_min_max::match(ParseInput & in)
```

AST · строки 36–51

```
38 Объявляет — const auto size = in.size( Max + 1 );
39 Если ( size < Min )
40   Возвращает false
42 Объявляет — std::size_t i = 0;
43 Цикл с условием — while( ( i < size ) && ( in.peek_char( i ) == C ) )
44   Операция — ++i
46 Если ( ( Min <= i ) && ( i <= Max ) )
47   Вызывает bump_help< rep_one_min_max >( in, i )
48   Возвращает true
50 Возвращает false
```

<a id="sym-759507"></a>

## PXR_PEGTL_NAMESPACE::internal::rep_one_min_max::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/rep_one_min_max.hpp, строка 64 · function

```
bool PXR_PEGTL_NAMESPACE::internal::rep_one_min_max::match(ParseInput & in)
```

AST · строки 64–76

```
66 Объявляет — const auto size = in.size( Max + 1 );
67 Объявляет — std::size_t i = 0;
68 Цикл с условием — while( ( i < size ) && ( in.peek_char( i ) == C ) )
69   Операция — ++i
71 Если ( i <= Max )
72   Вызывает bump_help< rep_one_min_max >( in, i )
73   Возвращает true
75 Возвращает false
```

<a id="sym-759508"></a>

## PXR_PEGTL_NAMESPACE::shuffle_states::start_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/shuffle_states.hpp, строка 47 · function

```
void PXR_PEGTL_NAMESPACE::shuffle_states::start_impl(const ParseInput & in,const Tuple & t,std::index_sequence<Is...>)
```

AST · строки 47–50

```
49 Вызывает Base::start( in, std::get< Shuffle::template value< Is, sizeof...( Is ) > >( t )... )
```

<a id="sym-759509"></a>

## PXR_PEGTL_NAMESPACE::shuffle_states::start

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/shuffle_states.hpp, строка 53 · function

```
void PXR_PEGTL_NAMESPACE::shuffle_states::start(const ParseInput & in,States &&...st)
```

AST · строки 53–56

```
55 Вызывает start_impl( in, std::tie( st... ), std::make_index_sequence< sizeof...( st ) >() )
```

<a id="sym-759510"></a>

## PXR_PEGTL_NAMESPACE::shuffle_states::start

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/shuffle_states.hpp, строка 59 · function

```
void PXR_PEGTL_NAMESPACE::shuffle_states::start(const ParseInput & in,State && st)
```

Передаёт управление Base::start с аргументами  in, st . Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает Base::start( in, st )
```

<a id="sym-759511"></a>

## PXR_PEGTL_NAMESPACE::shuffle_states::success_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/shuffle_states.hpp, строка 65 · function

```
void PXR_PEGTL_NAMESPACE::shuffle_states::success_impl(const ParseInput & in,const Tuple & t,std::index_sequence<Is...>)
```

AST · строки 65–68

```
67 Вызывает Base::success( in, std::get< Shuffle::template value< Is, sizeof...( Is ) > >( t )... )
```

<a id="sym-759512"></a>

## PXR_PEGTL_NAMESPACE::shuffle_states::success

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/shuffle_states.hpp, строка 71 · function

```
void PXR_PEGTL_NAMESPACE::shuffle_states::success(const ParseInput & in,States &&...st)
```

AST · строки 71–74

```
73 Вызывает success_impl( in, std::tie( st... ), std::make_index_sequence< sizeof...( st ) >() )
```

<a id="sym-759513"></a>

## PXR_PEGTL_NAMESPACE::shuffle_states::success

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/shuffle_states.hpp, строка 77 · function

```
void PXR_PEGTL_NAMESPACE::shuffle_states::success(const ParseInput & in,State && st)
```

Передаёт управление Base::success с аргументами  in, st . Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает Base::success( in, st )
```

<a id="sym-759514"></a>

## PXR_PEGTL_NAMESPACE::shuffle_states::failure_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/shuffle_states.hpp, строка 83 · function

```
void PXR_PEGTL_NAMESPACE::shuffle_states::failure_impl(const ParseInput & in,const Tuple & t,std::index_sequence<Is...>)
```

AST · строки 83–86

```
85 Вызывает Base::failure( in, std::get< Shuffle::template value< Is, sizeof...( Is ) > >( t )... )
```

<a id="sym-759515"></a>

## PXR_PEGTL_NAMESPACE::shuffle_states::failure

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/shuffle_states.hpp, строка 89 · function

```
void PXR_PEGTL_NAMESPACE::shuffle_states::failure(const ParseInput & in,States &&...st)
```

AST · строки 89–92

```
91 Вызывает failure_impl( in, std::tie( st... ), std::make_index_sequence< sizeof...( st ) >() )
```

<a id="sym-759516"></a>

## PXR_PEGTL_NAMESPACE::shuffle_states::failure

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/shuffle_states.hpp, строка 95 · function

```
void PXR_PEGTL_NAMESPACE::shuffle_states::failure(const ParseInput & in,State && st)
```

Передаёт управление Base::failure с аргументами  in, st . Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает Base::failure( in, st )
```

<a id="sym-759517"></a>

## PXR_PEGTL_NAMESPACE::shuffle_states::raise_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/shuffle_states.hpp, строка 101 · function

```
void PXR_PEGTL_NAMESPACE::shuffle_states::raise_impl(const ParseInput & in,const Tuple & t,std::index_sequence<Is...>)
```

AST · строки 101–104

```
103 Вызывает Base::raise( in, std::get< Shuffle::template value< Is, sizeof...( Is ) > >( t )... )
```

<a id="sym-759518"></a>

## PXR_PEGTL_NAMESPACE::shuffle_states::raise

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/shuffle_states.hpp, строка 107 · function

```
void PXR_PEGTL_NAMESPACE::shuffle_states::raise(const ParseInput & in,States &&...st)
```

AST · строки 107–110

```
109 Вызывает raise_impl( in, std::tie( st... ), std::make_index_sequence< sizeof...( st ) >() )
```

<a id="sym-759519"></a>

## PXR_PEGTL_NAMESPACE::shuffle_states::raise

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/shuffle_states.hpp, строка 113 · function

```
void PXR_PEGTL_NAMESPACE::shuffle_states::raise(const ParseInput & in,State && st)
```

Передаёт управление Base::raise с аргументами  in, st . Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает Base::raise( in, st )
```

<a id="sym-759520"></a>

## PXR_PEGTL_NAMESPACE::shuffle_states::unwind_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/shuffle_states.hpp, строка 119 · function

```
std::enable_if_t<internal::has_unwind<Base,void,const ParseInput &,std::tuple_element_t<Shuffle::value,Tuple>...>> PXR_PEGTL_NAMESPACE::shuffle_states::unwind_impl(const ParseInput & in,const Tuple & t,std::index_sequence<Is...>)
```

AST · строки 119–123

```
122 Вызывает Base::unwind( in, std::get< Shuffle::template value< Is, sizeof...( Is ) > >( t )... )
```

<a id="sym-759521"></a>

## PXR_PEGTL_NAMESPACE::shuffle_states::unwind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/shuffle_states.hpp, строка 126 · function

```
decltype(unwind_impl (in,std::tie (st...),std::make_index_sequence<sizeof...(st)> ())) PXR_PEGTL_NAMESPACE::shuffle_states::unwind(const ParseInput & in,States &&...st)
```

AST · строки 126–130

```
129 Вызывает unwind_impl( in, std::tie( st... ), std::make_index_sequence< sizeof...( st ) >() )
```

<a id="sym-759522"></a>

## PXR_PEGTL_NAMESPACE::shuffle_states::unwind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/shuffle_states.hpp, строка 133 · function

```
std::enable_if_t<internal::has_unwind<Base,void,const ParseInput &,State>> PXR_PEGTL_NAMESPACE::shuffle_states::unwind(const ParseInput & in,State && st)
```

Передаёт управление Base::unwind с аргументами  in, st . Сам вызов записан как отдельная инструкция.

AST · строки 133–137

```
136 Вызывает Base::unwind( in, st )
```

<a id="sym-759523"></a>

## PXR_PEGTL_NAMESPACE::shuffle_states::apply_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/shuffle_states.hpp, строка 140 · function

```
auto PXR_PEGTL_NAMESPACE::shuffle_states::apply_impl(const Iterator & begin,const ParseInput & in,const Tuple & t,std::index_sequence<Is...>)
```

AST · строки 140–144

```
143 Возвращает Base::template apply< Action >( begin, in, std::get< Shuffle::template value< Is, sizeof...( Is ) > >( t )... )
```

<a id="sym-759524"></a>

## PXR_PEGTL_NAMESPACE::shuffle_states::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/shuffle_states.hpp, строка 147 · function

```
auto PXR_PEGTL_NAMESPACE::shuffle_states::apply(const Iterator & begin,const ParseInput & in,States &&...st)
```

AST · строки 147–151

```
150 Возвращает apply_impl< Action >( begin, in, std::tie( st... ), std::make_index_sequence< sizeof...( st ) >() )
```

<a id="sym-759525"></a>

## PXR_PEGTL_NAMESPACE::shuffle_states::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/shuffle_states.hpp, строка 154 · function

```
auto PXR_PEGTL_NAMESPACE::shuffle_states::apply(const Iterator & begin,const ParseInput & in,State && st)
```

AST · строки 154–158

```
157 Возвращает Base::template apply< Action >( begin, in, st )
```

<a id="sym-759526"></a>

## PXR_PEGTL_NAMESPACE::shuffle_states::apply0_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/shuffle_states.hpp, строка 161 · function

```
auto PXR_PEGTL_NAMESPACE::shuffle_states::apply0_impl(const ParseInput & in,const Tuple & t,std::index_sequence<Is...>)
```

AST · строки 161–165

```
164 Возвращает Base::template apply0< Action >( in, std::get< Shuffle::template value< Is, sizeof...( Is ) > >( t )... )
```

<a id="sym-759527"></a>

## PXR_PEGTL_NAMESPACE::shuffle_states::apply0

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/shuffle_states.hpp, строка 168 · function

```
auto PXR_PEGTL_NAMESPACE::shuffle_states::apply0(const ParseInput & in,States &&...st)
```

AST · строки 168–172

```
171 Возвращает apply0_impl< Action >( in, std::tie( st... ), std::make_index_sequence< sizeof...( st ) >() )
```

<a id="sym-759528"></a>

## PXR_PEGTL_NAMESPACE::shuffle_states::apply0

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/shuffle_states.hpp, строка 175 · function

```
auto PXR_PEGTL_NAMESPACE::shuffle_states::apply0(const ParseInput & in,State && st)
```

AST · строки 175–179

```
178 Возвращает Base::template apply0< Action >( in, st )
```

<a id="sym-759529"></a>

## PXR_PEGTL_NAMESPACE::state_control::control::start

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/state_control.hpp, строка 26 · function

```
void PXR_PEGTL_NAMESPACE::state_control::control::start(const ParseInput & in,State & state,States &&...st)
```

AST · строки 26–38

```
28 Если ( Control< Rule >::enable )
29   Вызывает Control< Rule >::start( in, st... )
31 Если ( State::template enable< Rule > )
32   Вызывает state.template start< Rule >( in, st... )
34 Ветка препроцессора — #if defined( _MSC_VER )
35   Операция — ( (void)st, ... )
```

<a id="sym-759530"></a>

## PXR_PEGTL_NAMESPACE::state_control::control::success

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/state_control.hpp, строка 41 · function

```
void PXR_PEGTL_NAMESPACE::state_control::control::success(const ParseInput & in,State & state,States &&...st)
```

AST · строки 41–53

```
43 Если ( State::template enable< Rule > )
44   Вызывает state.template success< Rule >( in, st... )
46 Если ( Control< Rule >::enable )
47   Вызывает Control< Rule >::success( in, st... )
49 Ветка препроцессора — #if defined( _MSC_VER )
50   Операция — ( (void)st, ... )
```

<a id="sym-759531"></a>

## PXR_PEGTL_NAMESPACE::state_control::control::failure

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/state_control.hpp, строка 56 · function

```
void PXR_PEGTL_NAMESPACE::state_control::control::failure(const ParseInput & in,State & state,States &&...st)
```

AST · строки 56–68

```
58 Если ( State::template enable< Rule > )
59   Вызывает state.template failure< Rule >( in, st... )
61 Если ( Control< Rule >::enable )
62   Вызывает Control< Rule >::failure( in, st... )
64 Ветка препроцессора — #if defined( _MSC_VER )
65   Операция — ( (void)st, ... )
```

<a id="sym-759532"></a>

## PXR_PEGTL_NAMESPACE::state_control::control::raise

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/state_control.hpp, строка 71 · function

```
void PXR_PEGTL_NAMESPACE::state_control::control::raise(const ParseInput & in,State & state,States &&...st)
```

AST · строки 71–77

```
73 Если ( State::template enable< Rule > )
74   Вызывает state.template raise< Rule >( in, st... )
76 Вызывает Control< Rule >::raise( in, st... )
```

<a id="sym-759533"></a>

## PXR_PEGTL_NAMESPACE::state_control::control::unwind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/state_control.hpp, строка 80 · function

```
std::enable_if_t<State::enable||(Control<Rule>::enable && internal::has_unwind<Control<Rule>,void,const ParseInput &,States...>)> PXR_PEGTL_NAMESPACE::state_control::control::unwind(const ParseInput & in,State & state,States &&...st)
```

AST · строки 80–93

```
83 Если ( State::template enable< Rule > )
84   Вызывает state.template unwind< Rule >( in, st... )
86 Если ( Control< Rule >::enable && internal::has_unwind< Control< Rule >, void, const ParseInput&, States... > )
87   Вызывает Control< Rule >::unwind( in, st... )
89 Ветка препроцессора — #if defined( _MSC_VER )
90   Операция — ( (void)st, ... )
```

<a id="sym-759534"></a>

## PXR_PEGTL_NAMESPACE::state_control::control::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/state_control.hpp, строка 96 · function

```
decltype(Control<Rule>::template apply<Action> (begin,in,st...)) PXR_PEGTL_NAMESPACE::state_control::control::apply(const Iterator & begin,const ParseInput & in,State & state,States &&...st)
```

AST · строки 96–103

```
99 Если ( State::template enable< Rule > )
100   Вызывает state.template apply< Rule >( in, st... )
102 Возвращает Control< Rule >::template apply< Action >( begin, in, st... )
```

<a id="sym-759535"></a>

## PXR_PEGTL_NAMESPACE::state_control::control::apply0

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/state_control.hpp, строка 106 · function

```
decltype(Control<Rule>::template apply0<Action> (in,st...)) PXR_PEGTL_NAMESPACE::state_control::control::apply0(const ParseInput & in,State & state,States &&...st)
```

AST · строки 106–113

```
109 Если ( State::template enable< Rule > )
110   Вызывает state.template apply0< Rule >( in, st... )
112 Возвращает Control< Rule >::template apply0< Action >( in, st... )
```

<a id="sym-759536"></a>

## PXR_PEGTL_NAMESPACE::internal::to_string::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/to_string.hpp, строка 21 · function

```
std::string PXR_PEGTL_NAMESPACE::internal::to_string::get()
```

AST · строки 21–25

```
23 Объявляет — const char s[] = { Cs..., 0 };
24 Возвращает std::string( s, sizeof...( Cs ) )
```

<a id="sym-759537"></a>

## PXR_PEGTL_NAMESPACE::to_string

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/to_string.hpp, строка 31 · function

```
std::string PXR_PEGTL_NAMESPACE::to_string()
```

AST · строки 31–34

```
33 Возвращает internal::to_string< T >::get()
```

<a id="sym-759538"></a>

## PXR_PEGTL_NAMESPACE::tracer::tracer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/trace.hpp, строка 61 · function

```
PXR_PEGTL_NAMESPACE::tracer::tracer(const ParseInput & in)
```

AST · строки 61–67

```
62 Инициализирует — : m_flags( std::cerr.flags() ), m_position( in.position() )
65 Операция — std::cerr << std::left
66 Вызывает print_position()
```

<a id="sym-759539"></a>

## PXR_PEGTL_NAMESPACE::tracer::tracer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/trace.hpp, строка 69 · prototype

```
PXR_PEGTL_NAMESPACE::tracer::tracer(const tracer &)
```

Явное объявление · строки 69–69

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759540"></a>

## PXR_PEGTL_NAMESPACE::tracer::tracer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/trace.hpp, строка 70 · prototype

```
PXR_PEGTL_NAMESPACE::tracer::tracer(tracer &&)
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759541"></a>

## PXR_PEGTL_NAMESPACE::tracer::~tracer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/trace.hpp, строка 72 · function

```
PXR_PEGTL_NAMESPACE::tracer::~tracer()
```

Передаёт управление std::cerr.flags с аргументами  m_flags . Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает std::cerr.flags( m_flags )
```

<a id="sym-759542"></a>

## PXR_PEGTL_NAMESPACE::tracer::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/trace.hpp, строка 77 · prototype

```
tracer & PXR_PEGTL_NAMESPACE::tracer::operator =(const tracer &)
```

Явное объявление · строки 77–77

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759543"></a>

## PXR_PEGTL_NAMESPACE::tracer::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/trace.hpp, строка 78 · prototype

```
tracer & PXR_PEGTL_NAMESPACE::tracer::operator =(tracer &&)
```

Явное объявление · строки 78–78

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759544"></a>

## PXR_PEGTL_NAMESPACE::tracer::indent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/trace.hpp, строка 80 · function

```
std::size_t PXR_PEGTL_NAMESPACE::tracer::indent() const
```

AST · строки 80–83

```
82 Возвращает TracerTraits::initial_indent + TracerTraits::indent_increment * m_stack.size()
```

<a id="sym-759545"></a>

## PXR_PEGTL_NAMESPACE::tracer::print_position

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/trace.hpp, строка 85 · function

```
void PXR_PEGTL_NAMESPACE::tracer::print_position() const
```

AST · строки 85–88

```
87 Операция — std::cerr << std::setw( indent() ) << ' ' << TracerTraits::ansi_position << "position" << TracerTraits::ansi_reset << ' ' << m_position << '\n'
```

<a id="sym-759546"></a>

## PXR_PEGTL_NAMESPACE::tracer::update_position

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/trace.hpp, строка 90 · function

```
void PXR_PEGTL_NAMESPACE::tracer::update_position(const position & p)
```

AST · строки 90–96

```
92 Если ( m_position != p )
93   Записывает в m_position значение p
94   Вызывает print_position()
```

<a id="sym-759547"></a>

## PXR_PEGTL_NAMESPACE::tracer::start

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/trace.hpp, строка 99 · function

```
void PXR_PEGTL_NAMESPACE::tracer::start(const ParseInput &,States &&...)
```

AST · строки 99–103

```
101 Операция — std::cerr << '#' << std::setw( indent() - 1 ) << ++m_count << TracerTraits::ansi_rule << demangle< Rule >() << TracerTraits::ansi_reset << '\n'
102 Вызывает m_stack.push_back( m_count )
```

<a id="sym-759548"></a>

## PXR_PEGTL_NAMESPACE::tracer::success

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/trace.hpp, строка 106 · function

```
void PXR_PEGTL_NAMESPACE::tracer::success(const ParseInput & in,States &&...)
```

AST · строки 106–116

```
108 Объявляет — const auto prev = m_stack.back();
109 Вызывает m_stack.pop_back()
110 Операция — std::cerr << std::setw( indent() ) << ' ' << TracerTraits::ansi_success << "success" << TracerTraits::ansi_reset
111 Если ( m_count != prev )
112   Операция — std::cerr << " #" << prev << ' ' << TracerTraits::ansi_hide << demangle< Rule >() << TracerTraits::ansi_reset
114 Операция — std::cerr << '\n'
115 Вызывает update_position( in.position() )
```

<a id="sym-759549"></a>

## PXR_PEGTL_NAMESPACE::tracer::failure

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/trace.hpp, строка 119 · function

```
void PXR_PEGTL_NAMESPACE::tracer::failure(const ParseInput & in,States &&...)
```

AST · строки 119–129

```
121 Объявляет — const auto prev = m_stack.back();
122 Вызывает m_stack.pop_back()
123 Операция — std::cerr << std::setw( indent() ) << ' ' << TracerTraits::ansi_failure << "failure" << TracerTraits::ansi_reset
124 Если ( m_count != prev )
125   Операция — std::cerr << " #" << prev << ' ' << TracerTraits::ansi_hide << demangle< Rule >() << TracerTraits::ansi_reset
127 Операция — std::cerr << '\n'
128 Вызывает update_position( in.position() )
```

<a id="sym-759550"></a>

## PXR_PEGTL_NAMESPACE::tracer::raise

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/trace.hpp, строка 132 · function

```
void PXR_PEGTL_NAMESPACE::tracer::raise(const ParseInput &,States &&...)
```

AST · строки 132–135

```
134 Операция — std::cerr << std::setw( indent() ) << ' ' << TracerTraits::ansi_raise << "raise" << TracerTraits::ansi_reset << ' ' << TracerTraits::ansi_rule << demangle< Rule >() << TracerTraits::ansi_reset << '\n'
```

<a id="sym-759551"></a>

## PXR_PEGTL_NAMESPACE::tracer::unwind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/trace.hpp, строка 138 · function

```
void PXR_PEGTL_NAMESPACE::tracer::unwind(const ParseInput & in,States &&...)
```

AST · строки 138–148

```
140 Объявляет — const auto prev = m_stack.back();
141 Вызывает m_stack.pop_back()
142 Операция — std::cerr << std::setw( indent() ) << ' ' << TracerTraits::ansi_unwind << "unwind" << TracerTraits::ansi_reset
143 Если ( m_count != prev )
144   Операция — std::cerr << " #" << prev << ' ' << TracerTraits::ansi_hide << demangle< Rule >() << TracerTraits::ansi_reset
146 Операция — std::cerr << '\n'
147 Вызывает update_position( in.position() )
```

<a id="sym-759552"></a>

## PXR_PEGTL_NAMESPACE::tracer::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/trace.hpp, строка 151 · function

```
void PXR_PEGTL_NAMESPACE::tracer::apply(const ParseInput &,States &&...)
```

AST · строки 151–154

```
153 Операция — std::cerr << std::setw( static_cast< int >( indent() - TracerTraits::indent_increment ) ) << ' ' << TracerTraits::ansi_apply << "apply" << TracerTraits::ansi_reset << '\n'
```

<a id="sym-759553"></a>

## PXR_PEGTL_NAMESPACE::tracer::apply0

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/trace.hpp, строка 157 · function

```
void PXR_PEGTL_NAMESPACE::tracer::apply0(const ParseInput &,States &&...)
```

AST · строки 157–160

```
159 Операция — std::cerr << std::setw( static_cast< int >( indent() - TracerTraits::indent_increment ) ) << ' ' << TracerTraits::ansi_apply << "apply0" << TracerTraits::ansi_reset << '\n'
```

<a id="sym-759554"></a>

## PXR_PEGTL_NAMESPACE::tracer::parse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/trace.hpp, строка 167 · function

```
bool PXR_PEGTL_NAMESPACE::tracer::parse(ParseInput && in,States &&...st)
```

AST · строки 167–170

```
169 Возвращает PXR_PEGTL_NAMESPACE::parse< Rule, Action, state_control< Control >::template type >( in, st..., *this )
```

<a id="sym-759555"></a>

## PXR_PEGTL_NAMESPACE::standard_trace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/trace.hpp, строка 178 · function

```
bool PXR_PEGTL_NAMESPACE::standard_trace(ParseInput && in,States &&...st)
```

AST · строки 178–182

```
180 Объявляет — tracer< standard_tracer_traits > tr( in );
181 Возвращает tr.parse< Rule, Action, Control >( in, st... )
```

<a id="sym-759556"></a>

## PXR_PEGTL_NAMESPACE::complete_trace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/trace.hpp, строка 189 · function

```
bool PXR_PEGTL_NAMESPACE::complete_trace(ParseInput && in,States &&...st)
```

AST · строки 189–193

```
191 Объявляет — tracer< complete_tracer_traits > tr( in );
192 Возвращает tr.parse< Rule, Action, Control >( in, st... )
```

<a id="sym-759557"></a>

## PXR_PEGTL_NAMESPACE::trace::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/trace.hpp, строка 208 · function

```
bool PXR_PEGTL_NAMESPACE::trace::match(ParseInput & in,States &&...st)
```

AST · строки 208–219

```
210 Если ( sizeof...( st ) == 0 )
211   Возвращает PXR_PEGTL_NAMESPACE::match< Rule, A, M, Action, state_control< Control >::template type >( in, st..., Tracer( in ) )
213 Иначе
213   Если ( !std::is_same_v< std::tuple_element_t< sizeof...( st ) - 1, std::tuple< States... > >, Tracer& > )
214     Возвращает PXR_PEGTL_NAMESPACE::match< Rule, A, M, Action, state_control< Control >::template type >( in, st..., Tracer( in ) )
216   Иначе
217     Возвращает PXR_PEGTL_NAMESPACE::match< Rule, A, M, Action, Control >( in, st... )
```

<a id="sym-759558"></a>

## PXR_PEGTL_NAMESPACE::unescape::utf8_append_utf32

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/unescape.hpp, строка 19 · function

```
bool PXR_PEGTL_NAMESPACE::unescape::utf8_append_utf32(std::string & string,const unsigned utf32)
```

AST · строки 19–51

```
21 Если ( utf32 <= 0x7f )
22   Обновляет string операцией += с char( utf32 & 0xff )
23   Возвращает true
25 Если ( utf32 <= 0x7ff )
26   Объявляет — char tmp[] = { char( ( ( utf32 & 0x7c0 ) >> 6 ) | 0xc0 ), char( ( ( utf32 & 0x03f ) ) | 0x80 ) };
28   Вызывает string.append( tmp, sizeof( tmp ) )
29   Возвращает true
31 Если ( utf32 <= 0xffff )
32   Если ( utf32 >= 0xd800 && utf32 <= 0xdfff )
34     Возвращает false
36   Объявляет — char tmp[] = { char( ( ( utf32 & 0xf000 ) >> 12 ) | 0xe0 ), char( ( ( utf32 & 0x0fc0 ) >> 6 ) | 0x80 ), char( ( ( utf32 & 0x003f ) ) | 0x80 ) };
39   Вызывает string.append( tmp, sizeof( tmp ) )
40   Возвращает true
42 Если ( utf32 <= 0x10ffff )
43   Объявляет — char tmp[] = { char( ( ( utf32 & 0x1c0000 ) >> 18 ) | 0xf0 ), char( ( ( utf32 & 0x03f000 ) >> 12 ) | 0x80 ), char( ( ( utf32 & 0x000fc0 ) >> 6 ) | 0x80 ), char( ( ( utf32 & 0x00003f ) ) | 0x80 ) };
47   Вызывает string.append( tmp, sizeof( tmp ) )
48   Возвращает true
50 Возвращает false
```

<a id="sym-759559"></a>

## PXR_PEGTL_NAMESPACE::unescape::unhex_char

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/unescape.hpp, строка 55 · function

```
I PXR_PEGTL_NAMESPACE::unescape::unhex_char(const char c)
```

AST · строки 55–86

```
57 Выбор ветви — switch( c )
58   Ветка '0'
59   Ветка '1'
60   Ветка '2'
61   Ветка '3'
62   Ветка '4'
63   Ветка '5'
64   Ветка '6'
65   Ветка '7'
66   Ветка '8'
67   Ветка '9'
68     Возвращает I( c - '0' )
69   Ветка 'a'
70   Ветка 'b'
71   Ветка 'c'
72   Ветка 'd'
73   Ветка 'e'
74   Ветка 'f'
75     Возвращает I( c - 'a' + 10 )
76   Ветка 'A'
77   Ветка 'B'
78   Ветка 'C'
79   Ветка 'D'
80   Ветка 'E'
81   Ветка 'F'
82     Возвращает I( c - 'A' + 10 )
83   Ветка default
84     Вызывает std::terminate()
```

<a id="sym-759560"></a>

## PXR_PEGTL_NAMESPACE::unescape::unhex_string

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/unescape.hpp, строка 89 · function

```
I PXR_PEGTL_NAMESPACE::unescape::unhex_string(const char * begin,const char * end)
```

AST · строки 89–97

```
91 Объявляет — I r = 0;
92 Цикл с условием — while( begin != end )
93   Обновляет r операцией <<= с 4
94   Обновляет r операцией += с unhex_char< I >( *begin++ )
96 Возвращает r
```

<a id="sym-759561"></a>

## PXR_PEGTL_NAMESPACE::unescape::append_all::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/unescape.hpp, строка 104 · function

```
void PXR_PEGTL_NAMESPACE::unescape::append_all::apply(const ActionInput & in,std::string & s)
```

AST · строки 104–107

```
106 Вызывает s.append( in.begin(), in.size() )
```

<a id="sym-759562"></a>

## PXR_PEGTL_NAMESPACE::unescape::unescape_c::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/unescape.hpp, строка 115 · function

```
void PXR_PEGTL_NAMESPACE::unescape::unescape_c::apply(const ActionInput & in,std::string & s)
```

AST · строки 115–119

```
117 Вызывает assert( in.size() == 1 )
118 Обновляет s операцией += с apply_one( in, static_cast< const T* >( nullptr ) )
```

<a id="sym-759563"></a>

## PXR_PEGTL_NAMESPACE::unescape::unescape_c::apply_one

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/unescape.hpp, строка 122 · function

```
char PXR_PEGTL_NAMESPACE::unescape::unescape_c::apply_one(const ActionInput & in,const one<Qs...> *)
```

AST · строки 122–126

```
124 Операция — static_assert( sizeof...( Qs ) == sizeof...( Rs ), "size mismatch between escaped characters and their mappings" );
125 Возвращает apply_two( in, { Qs... }, { Rs... } )
```

<a id="sym-759564"></a>

## PXR_PEGTL_NAMESPACE::unescape::unescape_c::apply_two

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/unescape.hpp, строка 129 · function

```
char PXR_PEGTL_NAMESPACE::unescape::unescape_c::apply_two(const ActionInput & in,const std::initializer_list<char> & q,const std::initializer_list<char> & r)
```

AST · строки 129–138

```
131 Объявляет — const char c = *in.begin();
132 Цикл — for( std::size_t i = 0; i < q.size(); ++i )
133   Если ( *( q.begin() + i ) == c )
134     Возвращает *( r.begin() + i )
137 Вызывает std::terminate()
```

<a id="sym-759565"></a>

## PXR_PEGTL_NAMESPACE::unescape::unescape_u::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/unescape.hpp, строка 149 · function

```
void PXR_PEGTL_NAMESPACE::unescape::unescape_u::apply(const ActionInput & in,std::string & s)
```

AST · строки 149–155

```
151 Вызывает assert( !in.empty() )
152 Если ( !utf8_append_utf32( s, unhex_string< unsigned >( in.begin() + 1, in.end() ) ) )
153   Выбрасывает исключение — throw parse_error( "invalid escaped unicode code point", in );
```

<a id="sym-759566"></a>

## PXR_PEGTL_NAMESPACE::unescape::unescape_x::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/unescape.hpp, строка 169 · function

```
void PXR_PEGTL_NAMESPACE::unescape::unescape_x::apply(const ActionInput & in,std::string & s)
```

AST · строки 169–173

```
171 Вызывает assert( !in.empty() )
172 Обновляет s операцией += с unhex_string< char >( in.begin() + 1, in.end() )
```

<a id="sym-759567"></a>

## PXR_PEGTL_NAMESPACE::unescape::unescape_j::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/contrib/unescape.hpp, строка 187 · function

```
bool PXR_PEGTL_NAMESPACE::unescape::unescape_j::apply(const ActionInput & in,std::string & s)
```

AST · строки 187–209

```
189 Вызывает assert( ( ( in.size() + 1 ) % 6 ) == 0 )
190 Цикл — for( const char* b = in.begin() + 1; b < in.end(); b += 6 )
191   Объявляет — const auto c = unhex_string< unsigned >( b, b + 4 );
192   Если ( ( 0xd800 <= c ) && ( c <= 0xdbff ) && ( b + 6 < in.end() ) )
193     Объявляет — const auto d = unhex_string< unsigned >( b + 6, b + 10 );
194     Если ( ( 0xdc00 <= d ) && ( d <= 0xdfff ) )
195       Обновляет b операцией += с 6
196       Операция — (void)utf8_append_utf32( s, ( ( ( c & 0x03ff ) << 10 ) | ( d & 0x03ff ) ) + 0x10000 )
197       Переходит к следующей итерации — continue;
200   Если ( !utf8_append_utf32( s, c ) )
201     Ветка препроцессора — #if defined( __cpp_exceptions )
202       Выбрасывает исключение — throw parse_error( "invalid escaped unicode code point", in );
203       Ветка препроцессора — #else
204         Возвращает false
208 Возвращает true
```

<a id="sym-759568"></a>

## PXR_PEGTL_NAMESPACE::cstream_input::cstream_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/cstream_input.hpp, строка 22 · function

```
PXR_PEGTL_NAMESPACE::cstream_input::cstream_input(std::FILE * in_stream,const std::size_t in_maximum,T && in_source)
```

AST · строки 22–24

```
23 Инициализирует — : buffer_input< internal::cstream_reader, Eol, std::string, Chunk >( std::forward< T >( in_source ), in_maximum, in_stream )
24 Пустое тело функции.
```

<a id="sym-759569"></a>

## PXR_PEGTL_NAMESPACE::cstream_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/cstream_input.hpp, строка 28 · prototype

```
PXR_PEGTL_NAMESPACE::cstream_input(Ts &&...)
```

Реализация для этой записи пока не установлена.

<a id="sym-759570"></a>

## PXR_PEGTL_NAMESPACE::demangle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/demangle.hpp, строка 17 · prototype

```
std::string_view PXR_PEGTL_NAMESPACE::demangle()
```

Реализация для этой записи пока не установлена.

<a id="sym-759571"></a>

## PXR_PEGTL_NAMESPACE::demangle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/demangle.hpp, строка 33 · function

```
std::string_view PXR_PEGTL_NAMESPACE::demangle()
```

AST · строки 33–39

```
35 Объявляет — constexpr std::string_view sv = __PRETTY_FUNCTION__;
36 Объявляет — constexpr auto begin = sv.find( '=' );
37 Операция — static_assert( begin != std::string_view::npos );
38 Возвращает sv.substr( begin + 2, sv.size() - begin - 3 )
```

<a id="sym-759572"></a>

## PXR_PEGTL_NAMESPACE::internal::string_view_find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/demangle.hpp, строка 47 · function

```
const char * PXR_PEGTL_NAMESPACE::internal::string_view_find(const char * p,std::size_t n)
```

AST · строки 47–57

```
49 Цикл с условием — while( n )
50   Если ( *p == C )
51     Возвращает p
53   Операция — ++p
54   Операция — --n
56 Возвращает nullptr
```

<a id="sym-759573"></a>

## PXR_PEGTL_NAMESPACE::demangle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/demangle.hpp, строка 62 · function

```
std::string_view PXR_PEGTL_NAMESPACE::demangle()
```

AST · строки 62–68

```
64 Объявляет — constexpr std::string_view sv = __PRETTY_FUNCTION__;
65 Объявляет — constexpr auto begin = internal::string_view_find< '=' >( sv.data(), sv.size() );
66 Операция — static_assert( begin != nullptr );
67 Возвращает { begin + 2, sv.data() + sv.size() - begin - 3 }
```

<a id="sym-759574"></a>

## PXR_PEGTL_NAMESPACE::demangle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/demangle.hpp, строка 79 · function

```
std::string_view PXR_PEGTL_NAMESPACE::demangle()
```

AST · строки 79–86

```
81 Объявляет — const std::string_view sv = __PRETTY_FUNCTION__;
82 Объявляет — const auto begin = sv.find( '=' );
83 Объявляет — const auto tmp = sv.substr( begin + 2 );
84 Объявляет — const auto end = tmp.rfind( ';' );
85 Возвращает tmp.substr( 0, end )
```

<a id="sym-759575"></a>

## PXR_PEGTL_NAMESPACE::demangle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/demangle.hpp, строка 99 · function

```
std::string_view PXR_PEGTL_NAMESPACE::demangle()
```

AST · строки 99–103

```
102 Возвращает typeid( T ).name()
```

<a id="sym-759576"></a>

## PXR_PEGTL_NAMESPACE::special::demangle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/demangle.hpp, строка 112 · function

```
std::string_view PXR_PEGTL_NAMESPACE::special::demangle()
```

AST · строки 112–121

```
114 Объявляет — constexpr std::string_view sv = __PRETTY_FUNCTION__;
115 Объявляет — constexpr auto begin = sv.find( '=' );
116 Операция — static_assert( begin != std::string_view::npos );
117 Объявляет — constexpr auto tmp = sv.substr( begin + 2 );
118 Объявляет — constexpr auto end = tmp.rfind( ';' );
119 Операция — static_assert( end != std::string_view::npos );
120 Возвращает tmp.substr( 0, end )
```

<a id="sym-759577"></a>

## PXR_PEGTL_NAMESPACE::demangle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/demangle.hpp, строка 126 · function

```
std::string_view PXR_PEGTL_NAMESPACE::demangle()
```

AST · строки 126–129

```
128 Возвращает special::demangle< T >()
```

<a id="sym-759578"></a>

## PXR_PEGTL_NAMESPACE::demangle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/demangle.hpp, строка 138 · function

```
std::string_view PXR_PEGTL_NAMESPACE::demangle()
```

AST · строки 138–145

```
140 Объявляет — const std::string_view sv = __FUNCSIG__;
141 Объявляет — const auto begin = sv.find( "demangle<" );
142 Объявляет — const auto tmp = sv.substr( begin + 9 );
143 Объявляет — const auto end = tmp.rfind( '>' );
144 Возвращает tmp.substr( 0, end )
```

<a id="sym-759579"></a>

## PXR_PEGTL_NAMESPACE::demangle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/demangle.hpp, строка 150 · function

```
std::string_view PXR_PEGTL_NAMESPACE::demangle()
```

AST · строки 150–159

```
154 Объявляет — constexpr std::string_view sv = __FUNCSIG__;
155 Объявляет — constexpr auto begin = sv.find( "demangle<" );
156 Объявляет — constexpr auto tmp = sv.substr( begin + 9 );
157 Объявляет — constexpr auto end = tmp.rfind( '>' );
158 Возвращает tmp.substr( 0, end )
```

<a id="sym-759580"></a>

## PXR_PEGTL_NAMESPACE::demangle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/demangle.hpp, строка 172 · function

```
std::string_view PXR_PEGTL_NAMESPACE::demangle()
```

AST · строки 172–176

```
175 Возвращает typeid( T ).name()
```

<a id="sym-759581"></a>

## PXR_PEGTL_NAMESPACE::disable_action::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/disable_action.hpp, строка 27 · function

```
bool PXR_PEGTL_NAMESPACE::disable_action::match(ParseInput & in,States &&...st)
```

AST · строки 27–30

```
29 Возвращает PXR_PEGTL_NAMESPACE::match< Rule, apply_mode::nothing, M, Action, Control >( in, st... )
```

<a id="sym-759582"></a>

## PXR_PEGTL_NAMESPACE::discard_input::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/discard_input.hpp, строка 27 · function

```
bool PXR_PEGTL_NAMESPACE::discard_input::match(ParseInput & in,States &&...st)
```

AST · строки 27–32

```
29 Объявляет — const bool result = PXR_PEGTL_NAMESPACE::match< Rule, A, M, Action, Control >( in, st... );
30 Вызывает in.discard()
31 Возвращает result
```

<a id="sym-759583"></a>

## PXR_PEGTL_NAMESPACE::discard_input_on_failure::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/discard_input_on_failure.hpp, строка 27 · function

```
bool PXR_PEGTL_NAMESPACE::discard_input_on_failure::match(ParseInput & in,States &&...st)
```

AST · строки 27–34

```
29 Объявляет — const bool result = PXR_PEGTL_NAMESPACE::match< Rule, A, M, Action, Control >( in, st... );
30 Если ( !result )
31   Вызывает in.discard()
33 Возвращает result
```

<a id="sym-759584"></a>

## PXR_PEGTL_NAMESPACE::discard_input_on_success::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/discard_input_on_success.hpp, строка 27 · function

```
bool PXR_PEGTL_NAMESPACE::discard_input_on_success::match(ParseInput & in,States &&...st)
```

AST · строки 27–34

```
29 Объявляет — const bool result = PXR_PEGTL_NAMESPACE::match< Rule, A, M, Action, Control >( in, st... );
30 Если ( result )
31   Вызывает in.discard()
33 Возвращает result
```

<a id="sym-759585"></a>

## PXR_PEGTL_NAMESPACE::enable_action::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/enable_action.hpp, строка 27 · function

```
bool PXR_PEGTL_NAMESPACE::enable_action::match(ParseInput & in,States &&...st)
```

AST · строки 27–30

```
29 Возвращает PXR_PEGTL_NAMESPACE::match< Rule, apply_mode::action, M, Action, Control >( in, st... )
```

<a id="sym-759586"></a>

## PXR_PEGTL_NAMESPACE::file_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/file_input.hpp, строка 40 · prototype

```
PXR_PEGTL_NAMESPACE::file_input(Ts &&...)
```

Реализация для этой записи пока не установлена.

<a id="sym-759587"></a>

## PXR_PEGTL_NAMESPACE::internal::action::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/action.hpp, строка 43 · function

```
bool PXR_PEGTL_NAMESPACE::internal::action::match(ParseInput & in,States &&...st)
```

AST · строки 43–46

```
45 Возвращает Control< Rule >::template match< A, M, Action, Control >( in, st... )
```

<a id="sym-759588"></a>

## PXR_PEGTL_NAMESPACE::internal::action_input::action_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/action_input.hpp, строка 26 · function

```
PXR_PEGTL_NAMESPACE::internal::action_input::action_input(const iterator_t & in_begin,const ParseInput & in_input)
```

AST · строки 26–29

```
27 Инициализирует — : m_begin( in_begin ), m_input( in_input )
29 Пустое тело функции.
```

<a id="sym-759589"></a>

## PXR_PEGTL_NAMESPACE::internal::action_input::action_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/action_input.hpp, строка 31 · prototype

```
PXR_PEGTL_NAMESPACE::internal::action_input::action_input(const action_input &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759590"></a>

## PXR_PEGTL_NAMESPACE::internal::action_input::action_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/action_input.hpp, строка 32 · prototype

```
PXR_PEGTL_NAMESPACE::internal::action_input::action_input(action_input &&)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759591"></a>

## PXR_PEGTL_NAMESPACE::internal::action_input::~action_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/action_input.hpp, строка 34 · prototype

```
PXR_PEGTL_NAMESPACE::internal::action_input::~action_input()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-759592"></a>

## PXR_PEGTL_NAMESPACE::internal::action_input::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/action_input.hpp, строка 36 · prototype

```
action_input & PXR_PEGTL_NAMESPACE::internal::action_input::operator =(const action_input &)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759593"></a>

## PXR_PEGTL_NAMESPACE::internal::action_input::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/action_input.hpp, строка 37 · prototype

```
action_input & PXR_PEGTL_NAMESPACE::internal::action_input::operator =(action_input &&)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759594"></a>

## PXR_PEGTL_NAMESPACE::internal::action_input::iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/action_input.hpp, строка 39 · function

```
const iterator_t & PXR_PEGTL_NAMESPACE::internal::action_input::iterator() const
```

Границы Ctags · строки 39–42

```
41 Возвращает m_begin
```

<a id="sym-759595"></a>

## PXR_PEGTL_NAMESPACE::internal::action_input::input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/action_input.hpp, строка 44 · function

```
const ParseInput & PXR_PEGTL_NAMESPACE::internal::action_input::input() const
```

Границы Ctags · строки 44–47

```
46 Возвращает m_input
```

<a id="sym-759596"></a>

## PXR_PEGTL_NAMESPACE::internal::action_input::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/action_input.hpp, строка 49 · function

```
const char * PXR_PEGTL_NAMESPACE::internal::action_input::begin() const
```

AST · строки 49–57

```
51 Если ( std::is_same_v< iterator_t, const char* > )
52   Возвращает iterator()
54 Иначе
55   Возвращает iterator().data
```

<a id="sym-759597"></a>

## PXR_PEGTL_NAMESPACE::internal::action_input::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/action_input.hpp, строка 59 · function

```
const char * PXR_PEGTL_NAMESPACE::internal::action_input::end() const
```

AST · строки 59–62

```
61 Возвращает input().current()
```

<a id="sym-759598"></a>

## PXR_PEGTL_NAMESPACE::internal::action_input::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/action_input.hpp, строка 64 · function

```
bool PXR_PEGTL_NAMESPACE::internal::action_input::empty() const
```

AST · строки 64–67

```
66 Возвращает begin() == end()
```

<a id="sym-759599"></a>

## PXR_PEGTL_NAMESPACE::internal::action_input::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/action_input.hpp, строка 69 · function

```
std::size_t PXR_PEGTL_NAMESPACE::internal::action_input::size() const
```

AST · строки 69–72

```
71 Возвращает std::size_t( end() - begin() )
```

<a id="sym-759600"></a>

## PXR_PEGTL_NAMESPACE::internal::action_input::string

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/action_input.hpp, строка 74 · function

```
std::string PXR_PEGTL_NAMESPACE::internal::action_input::string() const
```

AST · строки 74–77

```
76 Возвращает std::string( begin(), size() )
```

<a id="sym-759601"></a>

## PXR_PEGTL_NAMESPACE::internal::action_input::string_view

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/action_input.hpp, строка 79 · function

```
std::string_view PXR_PEGTL_NAMESPACE::internal::action_input::string_view() const
```

AST · строки 79–82

```
81 Возвращает std::string_view( begin(), size() )
```

<a id="sym-759602"></a>

## PXR_PEGTL_NAMESPACE::internal::action_input::peek_char

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/action_input.hpp, строка 84 · function

```
char PXR_PEGTL_NAMESPACE::internal::action_input::peek_char(const std::size_t offset=0) const
```

AST · строки 84–87

```
86 Возвращает begin()[ offset ]
```

<a id="sym-759603"></a>

## PXR_PEGTL_NAMESPACE::internal::action_input::peek_uint8

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/action_input.hpp, строка 89 · function

```
std::uint8_t PXR_PEGTL_NAMESPACE::internal::action_input::peek_uint8(const std::size_t offset=0) const
```

AST · строки 89–92

```
91 Возвращает static_cast< std::uint8_t >( peek_char( offset ) )
```

<a id="sym-759604"></a>

## PXR_PEGTL_NAMESPACE::internal::action_input::position

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/action_input.hpp, строка 94 · function

```
PXR_PEGTL_NAMESPACE::position PXR_PEGTL_NAMESPACE::internal::action_input::position() const
```

AST · строки 94–97

```
96 Возвращает input().position( iterator() )
```

<a id="sym-759605"></a>

## PXR_PEGTL_NAMESPACE::internal::any::test

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/any.hpp, строка 28 · function

```
bool PXR_PEGTL_NAMESPACE::internal::any::test(const char)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–31

```
30 Возвращает true
```

<a id="sym-759606"></a>

## PXR_PEGTL_NAMESPACE::internal::any::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/any.hpp, строка 34 · function

```
bool PXR_PEGTL_NAMESPACE::internal::any::match(ParseInput & in)
```

AST · строки 34–41

```
36 Если ( !in.empty() )
37   Вызывает in.bump()
38   Возвращает true
40 Возвращает false
```

<a id="sym-759607"></a>

## PXR_PEGTL_NAMESPACE::internal::any::test

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/any.hpp, строка 56 · function

```
bool PXR_PEGTL_NAMESPACE::internal::any::test(const data_t)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–59

```
58 Возвращает true
```

<a id="sym-759608"></a>

## PXR_PEGTL_NAMESPACE::internal::any::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/any.hpp, строка 62 · function

```
bool PXR_PEGTL_NAMESPACE::internal::any::match(ParseInput & in)
```

AST · строки 62–69

```
64 Если ( const auto t = Peek::peek( in ) )
65   Вызывает in.bump( t.size )
66   Возвращает true
68 Возвращает false
```

<a id="sym-759609"></a>

## PXR_PEGTL_NAMESPACE::internal::apply::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/apply.hpp, строка 32 · function

```
bool PXR_PEGTL_NAMESPACE::internal::apply::match(ParseInput & in,States &&...st)
```

AST · строки 32–45

```
34 Если ( ( A == apply_mode::action ) && ( sizeof...( Actions ) > 0 ) )
35   Операция — using action_t = typename ParseInput::action_t;
36   Объявляет — const action_t i2( in.iterator(), in );
37   Возвращает ( apply_single< Actions >::match( i2, st... ) && ... )
39 Иначе
40   Ветка препроцессора — #if defined( _MSC_VER )
41     Операция — ( (void)st, ... )
43   Возвращает true
```

<a id="sym-759610"></a>

## PXR_PEGTL_NAMESPACE::internal::apply0::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/apply0.hpp, строка 32 · function

```
bool PXR_PEGTL_NAMESPACE::internal::apply0::match(ParseInput &,States &&...st)
```

AST · строки 32–43

```
34 Если ( A == apply_mode::action )
35   Возвращает ( apply0_single< Actions >::match( st... ) && ... )
37 Иначе
38   Ветка препроцессора — #if defined( _MSC_VER )
39     Операция — ( (void)st, ... )
41   Возвращает true
```

<a id="sym-759611"></a>

## PXR_PEGTL_NAMESPACE::internal::apply0_single::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/apply0_single.hpp, строка 17 · function

```
auto PXR_PEGTL_NAMESPACE::internal::apply0_single::match(States &&...st)
```

AST · строки 17–22

```
20 Вызывает Action::apply0( st... )
21 Возвращает true
```

<a id="sym-759612"></a>

## PXR_PEGTL_NAMESPACE::internal::apply0_single::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/apply0_single.hpp, строка 25 · function

```
auto PXR_PEGTL_NAMESPACE::internal::apply0_single::match(States &&...st)
```

Возвращает результат Action::apply0 с аргументами  st... . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–29

```
28 Возвращает Action::apply0( st... )
```

<a id="sym-759613"></a>

## PXR_PEGTL_NAMESPACE::internal::apply_single::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/apply_single.hpp, строка 17 · function

```
auto PXR_PEGTL_NAMESPACE::internal::apply_single::match(const ActionInput & in,States &&...st)
```

AST · строки 17–22

```
20 Вызывает Action::apply( in, st... )
21 Возвращает true
```

<a id="sym-759614"></a>

## PXR_PEGTL_NAMESPACE::internal::apply_single::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/apply_single.hpp, строка 25 · function

```
auto PXR_PEGTL_NAMESPACE::internal::apply_single::match(const ActionInput & in,States &&...st)
```

Возвращает результат Action::apply с аргументами  in, st... . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–29

```
28 Возвращает Action::apply( in, st... )
```

<a id="sym-759615"></a>

## PXR_PEGTL_NAMESPACE::internal::at::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/at.hpp, строка 43 · function

```
bool PXR_PEGTL_NAMESPACE::internal::at::match(ParseInput & in,States &&...st)
```

AST · строки 43–47

```
45 Объявляет — const auto m = in.template mark< rewind_mode::required >();
46 Возвращает Control< Rule >::template match< apply_mode::nothing, rewind_mode::active, Action, Control >( in, st... )
```

<a id="sym-759616"></a>

## PXR_PEGTL_NAMESPACE::internal::bof::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/bof.hpp, строка 21 · function

```
bool PXR_PEGTL_NAMESPACE::internal::bof::match(ParseInput & in)
```

AST · строки 21–24

```
23 Возвращает in.byte() == 0
```

<a id="sym-759617"></a>

## PXR_PEGTL_NAMESPACE::internal::bol::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/bol.hpp, строка 20 · function

```
bool PXR_PEGTL_NAMESPACE::internal::bol::match(ParseInput & in)
```

AST · строки 20–23

```
22 Возвращает in.column() == 1
```

<a id="sym-759618"></a>

## PXR_PEGTL_NAMESPACE::internal::bump

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/bump.hpp, строка 13 · function

```
void PXR_PEGTL_NAMESPACE::internal::bump(iterator & iter,const std::size_t count,const int ch)
```

AST · строки 13–26

```
15 Цикл — for( std::size_t i = 0; i < count; ++i )
16   Если ( iter.data[ i ] == ch )
17     Операция — ++iter.line
18     Записывает в iter.column значение 1
20   Иначе
21     Операция — ++iter.column
24 Обновляет iter.byte операцией += с count
25 Обновляет iter.data операцией += с count
```

<a id="sym-759619"></a>

## PXR_PEGTL_NAMESPACE::internal::bump_in_this_line

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/bump.hpp, строка 28 · function

```
void PXR_PEGTL_NAMESPACE::internal::bump_in_this_line(iterator & iter,const std::size_t count)
```

AST · строки 28–33

```
30 Обновляет iter.data операцией += с count
31 Обновляет iter.byte операцией += с count
32 Обновляет iter.column операцией += с count
```

<a id="sym-759620"></a>

## PXR_PEGTL_NAMESPACE::internal::bump_to_next_line

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/bump.hpp, строка 35 · function

```
void PXR_PEGTL_NAMESPACE::internal::bump_to_next_line(iterator & iter,const std::size_t count)
```

AST · строки 35–41

```
37 Операция — ++iter.line
38 Обновляет iter.byte операцией += с count
39 Записывает в iter.column значение 1
40 Обновляет iter.data операцией += с count
```

<a id="sym-759621"></a>

## PXR_PEGTL_NAMESPACE::internal::bump_help

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/bump_help.hpp, строка 14 · function

```
void PXR_PEGTL_NAMESPACE::internal::bump_help(ParseInput & in,const std::size_t count)
```

AST · строки 14–22

```
16 Если ( Rule::template can_match_eol< ParseInput::eol_t::ch > )
17   Вызывает in.bump( count )
19 Иначе
20   Вызывает in.bump_in_this_line( count )
```

<a id="sym-759622"></a>

## PXR_PEGTL_NAMESPACE::internal::bytes::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/bytes.hpp, строка 23 · function

```
bool PXR_PEGTL_NAMESPACE::internal::bytes::match(ParseInput & in)
```

AST · строки 23–30

```
25 Если ( in.size( Cnt ) >= Cnt )
26   Вызывает in.bump( Cnt )
27   Возвращает true
29 Возвращает false
```

<a id="sym-759623"></a>

## PXR_PEGTL_NAMESPACE::internal::control::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/control.hpp, строка 43 · function

```
bool PXR_PEGTL_NAMESPACE::internal::control::match(ParseInput & in,States &&...st)
```

AST · строки 43–46

```
45 Возвращает Control< Rule >::template match< A, M, Action, Control >( in, st... )
```

<a id="sym-759624"></a>

## PXR_PEGTL_NAMESPACE::internal::cr_crlf_eol::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/cr_crlf_eol.hpp, строка 17 · function

```
eol_pair PXR_PEGTL_NAMESPACE::internal::cr_crlf_eol::match(ParseInput & in)
```

AST · строки 17–27

```
19 Объявляет — eol_pair p = { false, in.size( 2 ) };
20 Если ( p.second )
21   Если ( in.peek_char() == '\r' )
22     Вызывает in.bump_to_next_line( 1 + ( ( p.second > 1 ) && ( in.peek_char( 1 ) == '\n' ) ) )
23     Записывает в p.first значение true
26 Возвращает p
```

<a id="sym-759625"></a>

## PXR_PEGTL_NAMESPACE::internal::cr_eol::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/cr_eol.hpp, строка 17 · function

```
eol_pair PXR_PEGTL_NAMESPACE::internal::cr_eol::match(ParseInput & in)
```

AST · строки 17–27

```
19 Объявляет — eol_pair p = { false, in.size( 1 ) };
20 Если ( p.second )
21   Если ( in.peek_char() == '\r' )
22     Вызывает in.bump_to_next_line()
23     Записывает в p.first значение true
26 Возвращает p
```

<a id="sym-759626"></a>

## PXR_PEGTL_NAMESPACE::internal::crlf_eol::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/crlf_eol.hpp, строка 17 · function

```
eol_pair PXR_PEGTL_NAMESPACE::internal::crlf_eol::match(ParseInput & in)
```

AST · строки 17–27

```
19 Объявляет — eol_pair p = { false, in.size( 2 ) };
20 Если ( p.second > 1 )
21   Если ( ( in.peek_char() == '\r' ) && ( in.peek_char( 1 ) == '\n' ) )
22     Вызывает in.bump_to_next_line( 2 )
23     Записывает в p.first значение true
26 Возвращает p
```

<a id="sym-759627"></a>

## PXR_PEGTL_NAMESPACE::internal::cstream_reader::cstream_reader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/cstream_reader.hpp, строка 23 · function

```
PXR_PEGTL_NAMESPACE::internal::cstream_reader::cstream_reader(std::FILE * s)
```

AST · строки 23–27

```
24 Инициализирует — : m_cstream( s )
26 Вызывает assert( m_cstream != nullptr )
```

<a id="sym-759628"></a>

## PXR_PEGTL_NAMESPACE::internal::cstream_reader::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/cstream_reader.hpp, строка 29 · function

```
std::size_t PXR_PEGTL_NAMESPACE::internal::cstream_reader::operator ()(char * buffer,const std::size_t length) const
```

AST · строки 29–51

```
31 Если ( const auto r = std::fread( buffer, 1, length, m_cstream ) )
32   Возвращает r
34 Если ( std::feof( m_cstream ) != 0 )
35   Возвращает 0
42 Ветка препроцессора — #if defined( __cpp_exceptions )
43   Объявляет — const auto ec = std::ferror( m_cstream );
44   Вызывает assert( ec != 0 )
45   Выбрасывает исключение — throw std::system_error( ec, std::system_category(), "std::fread() failed" );
46   Ветка препроцессора — #else
47     Вызывает std::fputs( "std::fread() failed\n", stderr )
48     Вызывает std::terminate()
```

<a id="sym-759629"></a>

## PXR_PEGTL_NAMESPACE::internal::cstring_reader::cstring_reader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/cstring_reader.hpp, строка 16 · function

```
PXR_PEGTL_NAMESPACE::internal::cstring_reader::cstring_reader(const char * zero_terminated)
```

AST · строки 16–20

```
17 Инициализирует — : m_cstring( zero_terminated )
19 Вызывает assert( m_cstring != nullptr )
```

<a id="sym-759630"></a>

## PXR_PEGTL_NAMESPACE::internal::cstring_reader::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/cstring_reader.hpp, строка 22 · function

```
std::size_t PXR_PEGTL_NAMESPACE::internal::cstring_reader::operator ()(char * buffer,const std::size_t length)
```

AST · строки 22–33

```
24 Объявляет — std::size_t i = 0;
25 Объявляет — char c;
27 Цикл с условием — while( ( i < length ) && ( ( c = m_cstring[ i ] ) != 0 ) )
28   Записывает в *buffer++ значение c
29   Операция — ++i
31 Обновляет m_cstring операцией += с i
32 Возвращает i
```

<a id="sym-759631"></a>

## PXR_PEGTL_NAMESPACE::internal::disable::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/disable.hpp, строка 43 · function

```
bool PXR_PEGTL_NAMESPACE::internal::disable::match(ParseInput & in,States &&...st)
```

AST · строки 43–46

```
45 Возвращает Control< Rule >::template match< apply_mode::nothing, M, Action, Control >( in, st... )
```

<a id="sym-759632"></a>

## PXR_PEGTL_NAMESPACE::internal::discard::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/discard.hpp, строка 21 · function

```
bool PXR_PEGTL_NAMESPACE::internal::discard::match(ParseInput & in)
```

AST · строки 21–26

```
23 Операция — static_assert( noexcept( in.discard() ) );
24 Вызывает in.discard()
25 Возвращает true
```

<a id="sym-759633"></a>

## PXR_PEGTL_NAMESPACE::internal::enable::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/enable.hpp, строка 43 · function

```
bool PXR_PEGTL_NAMESPACE::internal::enable::match(ParseInput & in,States &&...st)
```

AST · строки 43–46

```
45 Возвращает Control< Rule >::template match< apply_mode::action, M, Action, Control >( in, st... )
```

<a id="sym-759634"></a>

## PXR_PEGTL_NAMESPACE::internal::eof::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/eof.hpp, строка 21 · function

```
bool PXR_PEGTL_NAMESPACE::internal::eof::match(ParseInput & in)
```

Возвращает результат in.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает in.empty()
```

<a id="sym-759635"></a>

## PXR_PEGTL_NAMESPACE::internal::eol::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/eol.hpp, строка 21 · function

```
bool PXR_PEGTL_NAMESPACE::internal::eol::match(ParseInput & in)
```

AST · строки 21–24

```
23 Возвращает ParseInput::eol_t::match( in ).first
```

<a id="sym-759636"></a>

## PXR_PEGTL_NAMESPACE::internal::eolf::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/eolf.hpp, строка 21 · function

```
bool PXR_PEGTL_NAMESPACE::internal::eolf::match(ParseInput & in)
```

AST · строки 21–25

```
23 Объявляет — const auto p = ParseInput::eol_t::match( in );
24 Возвращает p.first || ( !p.second )
```

<a id="sym-759637"></a>

## PXR_PEGTL_NAMESPACE::internal::failure::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/failure.hpp, строка 21 · function

```
bool PXR_PEGTL_NAMESPACE::internal::failure::match(ParseInput &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–24

```
23 Возвращает false
```

<a id="sym-759638"></a>

## PXR_PEGTL_NAMESPACE::internal::file_opener::file_opener

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_posix.hpp, строка 28 · function

```
PXR_PEGTL_NAMESPACE::internal::file_opener::file_opener(const internal::filesystem::path & path)
```

AST · строки 28–31

```
29 Инициализирует — : m_path( path ), m_fd( open() )
31 Пустое тело функции.
```

<a id="sym-759639"></a>

## PXR_PEGTL_NAMESPACE::internal::file_opener::file_opener

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_posix.hpp, строка 33 · prototype

```
PXR_PEGTL_NAMESPACE::internal::file_opener::file_opener(const file_opener &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759640"></a>

## PXR_PEGTL_NAMESPACE::internal::file_opener::file_opener

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_posix.hpp, строка 34 · prototype

```
PXR_PEGTL_NAMESPACE::internal::file_opener::file_opener(file_opener &&)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759641"></a>

## PXR_PEGTL_NAMESPACE::internal::file_opener::~file_opener

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_posix.hpp, строка 36 · function

```
PXR_PEGTL_NAMESPACE::internal::file_opener::~file_opener()
```

AST · строки 36–39

```
38 Вызывает ::close( m_fd )
```

<a id="sym-759642"></a>

## PXR_PEGTL_NAMESPACE::internal::file_opener::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_posix.hpp, строка 41 · prototype

```
file_opener & PXR_PEGTL_NAMESPACE::internal::file_opener::operator =(const file_opener &)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759643"></a>

## PXR_PEGTL_NAMESPACE::internal::file_opener::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_posix.hpp, строка 42 · prototype

```
file_opener & PXR_PEGTL_NAMESPACE::internal::file_opener::operator =(file_opener &&)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759644"></a>

## PXR_PEGTL_NAMESPACE::internal::file_opener::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_posix.hpp, строка 44 · function

```
std::size_t PXR_PEGTL_NAMESPACE::internal::file_opener::size() const
```

AST · строки 44–60

```
46 Объявляет — struct stat st;
47 Записывает в errno значение 0
48 Если ( ::fstat( m_fd, &st ) < 0 )
50   Ветка препроцессора — #if defined( __cpp_exceptions )
51     Объявляет — internal::error_code ec( errno, internal::system_category() );
52     Выбрасывает исключение — throw internal::filesystem::filesystem_error( "fstat() failed", m_path, ec );
53     Ветка препроцессора — #else
54       Вызывает std::perror( "fstat() failed" )
55       Вызывает std::terminate()
59 Возвращает std::size_t( st.st_size )
```

<a id="sym-759645"></a>

## PXR_PEGTL_NAMESPACE::internal::file_opener::open

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_posix.hpp, строка 66 · function

```
int PXR_PEGTL_NAMESPACE::internal::file_opener::open() const
```

AST с фрагментами · строки 66–85

```
68 Записывает в errno значение 0
69 Объявляет — const int fd = ::open( m_path.c_str(), O_RDONLY #if defined( O_CLOEXEC ) | O_CLOEXEC #endif );
75 Если ( fd >= 0 )
76   Возвращает fd
78 Ветка препроцессора — #if defined( __cpp_exceptions )
79   Объявляет — internal::error_code ec( errno, internal::system_category() );
80   Выбрасывает исключение — throw internal::filesystem::filesystem_error( "open() failed", m_path, ec );
81   Ветка препроцессора — #else
82     Вызывает std::perror( "open() failed" )
83     Вызывает std::terminate()
```

<a id="sym-759646"></a>

## PXR_PEGTL_NAMESPACE::internal::file_mapper::file_mapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_posix.hpp, строка 91 · function

```
PXR_PEGTL_NAMESPACE::internal::file_mapper::file_mapper(const internal::filesystem::path & path)
```

AST · строки 91–93

```
92 Инициализирует — : file_mapper( file_opener( path ) )
93 Пустое тело функции.
```

<a id="sym-759647"></a>

## PXR_PEGTL_NAMESPACE::internal::file_mapper::file_mapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_posix.hpp, строка 95 · function

```
PXR_PEGTL_NAMESPACE::internal::file_mapper::file_mapper(const file_opener & reader)
```

AST · строки 95–110

```
96 Инициализирует — : m_size( reader.size() ), m_data( static_cast< const char* >( ::mmap( nullptr, m_size, PROT_READ, MAP_PRIVATE, reader.m_fd, 0 ) ) )
99 Если ( ( m_size != 0 ) && ( intptr_t( m_data ) == -1 ) )
101   Ветка препроцессора — #if defined( __cpp_exceptions )
102     Объявляет — internal::error_code ec( errno, internal::system_category() );
103     Выбрасывает исключение — throw internal::filesystem::filesystem_error( "mmap() failed", reader.m_path, ec );
104     Ветка препроцессора — #else
105       Вызывает std::perror( "mmap() failed" )
106       Вызывает std::terminate()
```

<a id="sym-759648"></a>

## PXR_PEGTL_NAMESPACE::internal::file_mapper::file_mapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_posix.hpp, строка 112 · prototype

```
PXR_PEGTL_NAMESPACE::internal::file_mapper::file_mapper(const file_mapper &)
```

Явное объявление · строки 112–112

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759649"></a>

## PXR_PEGTL_NAMESPACE::internal::file_mapper::file_mapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_posix.hpp, строка 113 · prototype

```
PXR_PEGTL_NAMESPACE::internal::file_mapper::file_mapper(file_mapper &&)
```

Явное объявление · строки 113–113

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759650"></a>

## PXR_PEGTL_NAMESPACE::internal::file_mapper::~file_mapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_posix.hpp, строка 115 · function

```
PXR_PEGTL_NAMESPACE::internal::file_mapper::~file_mapper()
```

AST · строки 115–119

```
118 Вызывает ::munmap( const_cast< char* >( m_data ), m_size )
```

<a id="sym-759651"></a>

## PXR_PEGTL_NAMESPACE::internal::file_mapper::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_posix.hpp, строка 121 · prototype

```
file_mapper & PXR_PEGTL_NAMESPACE::internal::file_mapper::operator =(const file_mapper &)
```

Явное объявление · строки 121–121

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759652"></a>

## PXR_PEGTL_NAMESPACE::internal::file_mapper::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_posix.hpp, строка 122 · prototype

```
file_mapper & PXR_PEGTL_NAMESPACE::internal::file_mapper::operator =(file_mapper &&)
```

Явное объявление · строки 122–122

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759653"></a>

## PXR_PEGTL_NAMESPACE::internal::file_mapper::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_posix.hpp, строка 124 · function

```
bool PXR_PEGTL_NAMESPACE::internal::file_mapper::empty() const
```

Результат определяет оператор == для левого операнда m_size и правого операнда 0.

AST · строки 124–127

```
126 Возвращает m_size == 0
```

<a id="sym-759654"></a>

## PXR_PEGTL_NAMESPACE::internal::file_mapper::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_posix.hpp, строка 129 · function

```
std::size_t PXR_PEGTL_NAMESPACE::internal::file_mapper::size() const
```

AST · строки 129–132

```
131 Возвращает m_size
```

<a id="sym-759655"></a>

## PXR_PEGTL_NAMESPACE::internal::file_mapper::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_posix.hpp, строка 137 · function

```
iterator PXR_PEGTL_NAMESPACE::internal::file_mapper::data() const
```

AST · строки 137–140

```
139 Возвращает m_data
```

<a id="sym-759656"></a>

## PXR_PEGTL_NAMESPACE::internal::file_mapper::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_posix.hpp, строка 142 · function

```
iterator PXR_PEGTL_NAMESPACE::internal::file_mapper::begin() const
```

AST · строки 142–145

```
144 Возвращает m_data
```

<a id="sym-759657"></a>

## PXR_PEGTL_NAMESPACE::internal::file_mapper::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_posix.hpp, строка 147 · function

```
iterator PXR_PEGTL_NAMESPACE::internal::file_mapper::end() const
```

AST · строки 147–150

```
149 Возвращает m_data + m_size
```

<a id="sym-759658"></a>

## PXR_PEGTL_NAMESPACE::internal::file_opener::file_opener

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_win32.hpp, строка 42 · function

```
PXR_PEGTL_NAMESPACE::internal::file_opener::file_opener(const internal::filesystem::path & path)
```

AST · строки 42–45

```
43 Инициализирует — : m_path( path ), m_handle( open() )
45 Пустое тело функции.
```

<a id="sym-759659"></a>

## PXR_PEGTL_NAMESPACE::internal::file_opener::file_opener

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_win32.hpp, строка 47 · prototype

```
PXR_PEGTL_NAMESPACE::internal::file_opener::file_opener(const file_opener &)
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759660"></a>

## PXR_PEGTL_NAMESPACE::internal::file_opener::file_opener

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_win32.hpp, строка 48 · prototype

```
PXR_PEGTL_NAMESPACE::internal::file_opener::file_opener(file_opener &&)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759661"></a>

## PXR_PEGTL_NAMESPACE::internal::file_opener::~file_opener

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_win32.hpp, строка 50 · function

```
PXR_PEGTL_NAMESPACE::internal::file_opener::~file_opener()
```

AST · строки 50–53

```
52 Вызывает ::CloseHandle( m_handle )
```

<a id="sym-759662"></a>

## PXR_PEGTL_NAMESPACE::internal::file_opener::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_win32.hpp, строка 55 · prototype

```
file_opener & PXR_PEGTL_NAMESPACE::internal::file_opener::operator =(const file_opener &)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759663"></a>

## PXR_PEGTL_NAMESPACE::internal::file_opener::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_win32.hpp, строка 56 · prototype

```
file_opener & PXR_PEGTL_NAMESPACE::internal::file_opener::operator =(file_opener &&)
```

Явное объявление · строки 56–56

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759664"></a>

## PXR_PEGTL_NAMESPACE::internal::file_opener::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_win32.hpp, строка 58 · function

```
std::size_t PXR_PEGTL_NAMESPACE::internal::file_opener::size() const
```

AST · строки 58–71

```
60 Объявляет — LARGE_INTEGER size;
61 Если ( !::GetFileSizeEx( m_handle, &size ) )
62   Ветка препроцессора — #if defined( __cpp_exceptions )
63     Объявляет — internal::error_code ec( ::GetLastError(), internal::system_category() );
64     Выбрасывает исключение — throw internal::filesystem::filesystem_error( "GetFileSizeEx() failed", m_path, ec );
65     Ветка препроцессора — #else
66       Вызывает std::perror( "GetFileSizeEx() failed" )
67       Вызывает std::terminate()
70 Возвращает std::size_t( size.QuadPart )
```

<a id="sym-759665"></a>

## PXR_PEGTL_NAMESPACE::internal::file_opener::open

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_win32.hpp, строка 77 · function

```
HANDLE PXR_PEGTL_NAMESPACE::internal::file_opener::open() const
```

AST · строки 77–115

```
79 Вызывает SetLastError( 0 )
80 Ветка препроцессора — #if( _WIN32_WINNT >= 0x0602 )
81   Объявляет — const HANDLE handle = ::CreateFile2( m_path.c_str(), GENERIC_READ, FILE_SHARE_READ, OPEN_EXISTING, nullptr );
86   Если ( handle != INVALID_HANDLE_VALUE )
87     Возвращает handle
89   Ветка препроцессора — #if defined( __cpp_exceptions )
90     Объявляет — internal::error_code ec( ::GetLastError(), internal::system_category() );
91     Выбрасывает исключение — throw internal::filesystem::filesystem_error( "CreateFile2() failed", m_path, ec );
92     Ветка препроцессора — #else
93       Вызывает std::perror( "CreateFile2() failed" )
94       Вызывает std::terminate()
96   Ветка препроцессора — #else
97     Объявляет — const HANDLE handle = ::CreateFileW( m_path.c_str(), GENERIC_READ, FILE_SHARE_READ, nullptr, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, nullptr );
104     Если ( handle != INVALID_HANDLE_VALUE )
105       Возвращает handle
107     Ветка препроцессора — #if defined( __cpp_exceptions )
108       Объявляет — internal::error_code ec( ::GetLastError(), internal::system_category() );
109       Выбрасывает исключение — throw internal::filesystem::filesystem_error( "CreateFileW()", m_path, ec );
110       Ветка препроцессора — #else
111         Вызывает std::perror( "CreateFileW() failed" )
112         Вызывает std::terminate()
```

<a id="sym-759666"></a>

## PXR_PEGTL_NAMESPACE::internal::win32_file_mapper::win32_file_mapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_win32.hpp, строка 120 · function

```
PXR_PEGTL_NAMESPACE::internal::win32_file_mapper::win32_file_mapper(const internal::filesystem::path & path)
```

AST · строки 120–122

```
121 Инициализирует — : win32_file_mapper( file_opener( path ) )
122 Пустое тело функции.
```

<a id="sym-759667"></a>

## PXR_PEGTL_NAMESPACE::internal::win32_file_mapper::win32_file_mapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_win32.hpp, строка 124 · function

```
PXR_PEGTL_NAMESPACE::internal::win32_file_mapper::win32_file_mapper(const file_opener & reader)
```

AST · строки 124–127

```
125 Инициализирует — : m_size( reader.size() ), m_handle( open( reader ) )
127 Пустое тело функции.
```

<a id="sym-759668"></a>

## PXR_PEGTL_NAMESPACE::internal::win32_file_mapper::win32_file_mapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_win32.hpp, строка 129 · prototype

```
PXR_PEGTL_NAMESPACE::internal::win32_file_mapper::win32_file_mapper(const win32_file_mapper &)
```

Явное объявление · строки 129–129

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759669"></a>

## PXR_PEGTL_NAMESPACE::internal::win32_file_mapper::win32_file_mapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_win32.hpp, строка 130 · prototype

```
PXR_PEGTL_NAMESPACE::internal::win32_file_mapper::win32_file_mapper(win32_file_mapper &&)
```

Явное объявление · строки 130–130

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759670"></a>

## PXR_PEGTL_NAMESPACE::internal::win32_file_mapper::~win32_file_mapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_win32.hpp, строка 132 · function

```
PXR_PEGTL_NAMESPACE::internal::win32_file_mapper::~win32_file_mapper()
```

AST · строки 132–135

```
134 Вызывает ::CloseHandle( m_handle )
```

<a id="sym-759671"></a>

## PXR_PEGTL_NAMESPACE::internal::win32_file_mapper::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_win32.hpp, строка 137 · prototype

```
win32_file_mapper & PXR_PEGTL_NAMESPACE::internal::win32_file_mapper::operator =(const win32_file_mapper &)
```

Явное объявление · строки 137–137

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759672"></a>

## PXR_PEGTL_NAMESPACE::internal::win32_file_mapper::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_win32.hpp, строка 138 · prototype

```
win32_file_mapper & PXR_PEGTL_NAMESPACE::internal::win32_file_mapper::operator =(win32_file_mapper &&)
```

Явное объявление · строки 138–138

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759673"></a>

## PXR_PEGTL_NAMESPACE::internal::win32_file_mapper::open

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_win32.hpp, строка 144 · function

```
HANDLE PXR_PEGTL_NAMESPACE::internal::win32_file_mapper::open(const file_opener & reader) const
```

AST · строки 144–168

```
146 Объявляет — const uint64_t file_size = reader.size();
147 Вызывает SetLastError( 0 )
152 Объявляет — const HANDLE handle = ::CreateFileMappingW( reader.m_handle, nullptr, PAGE_READONLY, DWORD( file_size >> 32 ), DWORD( file_size & 0xffffffff ), nullptr );
158 Если ( handle != NULL || file_size == 0 )
159   Возвращает handle
161 Ветка препроцессора — #if defined( __cpp_exceptions )
162   Объявляет — internal::error_code ec( ::GetLastError(), internal::system_category() );
163   Выбрасывает исключение — throw internal::filesystem::filesystem_error( "CreateFileMappingW() failed", reader.m_path, ec );
164   Ветка препроцессора — #else
165     Вызывает std::perror( "CreateFileMappingW() failed" )
166     Вызывает std::terminate()
```

<a id="sym-759674"></a>

## PXR_PEGTL_NAMESPACE::internal::file_mapper::file_mapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_win32.hpp, строка 174 · function

```
PXR_PEGTL_NAMESPACE::internal::file_mapper::file_mapper(const internal::filesystem::path & path)
```

AST · строки 174–176

```
175 Инициализирует — : file_mapper( win32_file_mapper( path ) )
176 Пустое тело функции.
```

<a id="sym-759675"></a>

## PXR_PEGTL_NAMESPACE::internal::file_mapper::file_mapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_win32.hpp, строка 178 · function

```
PXR_PEGTL_NAMESPACE::internal::file_mapper::file_mapper(const win32_file_mapper & mapper)
```

AST · строки 178–195

```
179 Инициализирует — : m_size( mapper.m_size ), m_data( static_cast< const char* >( ::MapViewOfFile( mapper.m_handle, FILE_MAP_READ, 0, 0, 0 ) ) )
186 Если ( ( m_size != 0 ) && ( intptr_t( m_data ) == 0 ) )
187   Ветка препроцессора — #if defined( __cpp_exceptions )
188     Объявляет — internal::error_code ec( ::GetLastError(), internal::system_category() );
189     Выбрасывает исключение — throw internal::filesystem::filesystem_error( "MapViewOfFile() failed", ec );
190     Ветка препроцессора — #else
191       Вызывает std::perror( "MapViewOfFile() failed" )
192       Вызывает std::terminate()
```

<a id="sym-759676"></a>

## PXR_PEGTL_NAMESPACE::internal::file_mapper::file_mapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_win32.hpp, строка 197 · prototype

```
PXR_PEGTL_NAMESPACE::internal::file_mapper::file_mapper(const file_mapper &)
```

Явное объявление · строки 197–197

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759677"></a>

## PXR_PEGTL_NAMESPACE::internal::file_mapper::file_mapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_win32.hpp, строка 198 · prototype

```
PXR_PEGTL_NAMESPACE::internal::file_mapper::file_mapper(file_mapper &&)
```

Явное объявление · строки 198–198

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759678"></a>

## PXR_PEGTL_NAMESPACE::internal::file_mapper::~file_mapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_win32.hpp, строка 200 · function

```
PXR_PEGTL_NAMESPACE::internal::file_mapper::~file_mapper()
```

AST · строки 200–203

```
202 Вызывает ::UnmapViewOfFile( LPCVOID( m_data ) )
```

<a id="sym-759679"></a>

## PXR_PEGTL_NAMESPACE::internal::file_mapper::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_win32.hpp, строка 205 · prototype

```
file_mapper & PXR_PEGTL_NAMESPACE::internal::file_mapper::operator =(const file_mapper &)
```

Явное объявление · строки 205–205

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759680"></a>

## PXR_PEGTL_NAMESPACE::internal::file_mapper::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_win32.hpp, строка 206 · prototype

```
file_mapper & PXR_PEGTL_NAMESPACE::internal::file_mapper::operator =(file_mapper &&)
```

Явное объявление · строки 206–206

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759681"></a>

## PXR_PEGTL_NAMESPACE::internal::file_mapper::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_win32.hpp, строка 208 · function

```
bool PXR_PEGTL_NAMESPACE::internal::file_mapper::empty() const
```

Результат определяет оператор == для левого операнда m_size и правого операнда 0.

AST · строки 208–211

```
210 Возвращает m_size == 0
```

<a id="sym-759682"></a>

## PXR_PEGTL_NAMESPACE::internal::file_mapper::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_win32.hpp, строка 213 · function

```
std::size_t PXR_PEGTL_NAMESPACE::internal::file_mapper::size() const
```

AST · строки 213–216

```
215 Возвращает m_size
```

<a id="sym-759683"></a>

## PXR_PEGTL_NAMESPACE::internal::file_mapper::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_win32.hpp, строка 221 · function

```
iterator PXR_PEGTL_NAMESPACE::internal::file_mapper::data() const
```

AST · строки 221–224

```
223 Возвращает m_data
```

<a id="sym-759684"></a>

## PXR_PEGTL_NAMESPACE::internal::file_mapper::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_win32.hpp, строка 226 · function

```
iterator PXR_PEGTL_NAMESPACE::internal::file_mapper::begin() const
```

AST · строки 226–229

```
228 Возвращает m_data
```

<a id="sym-759685"></a>

## PXR_PEGTL_NAMESPACE::internal::file_mapper::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_mapper_win32.hpp, строка 231 · function

```
iterator PXR_PEGTL_NAMESPACE::internal::file_mapper::end() const
```

AST · строки 231–234

```
233 Возвращает m_data + m_size
```

<a id="sym-759686"></a>

## PXR_PEGTL_NAMESPACE::internal::file_open

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_reader.hpp, строка 22 · function

```
std::FILE * PXR_PEGTL_NAMESPACE::internal::file_open(const internal::filesystem::path & path)
```

AST с фрагментами · строки 22–54

```
24 Записывает в errno значение 0
25 Ветка препроцессора — #if defined( _MSC_VER )
26   Объявляет — std::FILE* file;
27   Если ( ::_wfopen_s( &file, path.c_str(), L"rb" ) == 0 )
28     Возвращает file
30   Ветка препроцессора — #if defined( __cpp_exceptions )
31     Объявляет — internal::error_code ec( errno, internal::system_category() );
32     Выбрасывает исключение — throw internal::filesystem::filesystem_error( "_wfopen_s() failed", path, ec );
33     Ветка препроцессора — #else
34       Вызывает std::perror( "_wfopen_s() failed" )
35       Вызывает std::terminate()
37   Ветка препроцессора — #else
38     Ветка препроцессора — #if defined( __MINGW32__ )
39       Если ( auto* file = std::fopen( path.string().c_str(), "rb" ) )
41         Если ( auto* file = std::fopen( path.c_str(), "rbe" ) )
41           Операция — 
44     Возвращает file
46     Ветка препроцессора — #if defined( __cpp_exceptions )
47       Объявляет — internal::error_code ec( errno, internal::system_category() );
48       Выбрасывает исключение — throw internal::filesystem::filesystem_error( "std::fopen() failed", path, ec );
49       Ветка препроцессора — #else
50         Вызывает std::perror( "std::fopen() failed" )
51         Вызывает std::terminate()
```

<a id="sym-759687"></a>

## PXR_PEGTL_NAMESPACE::internal::file_close::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_reader.hpp, строка 58 · function

```
void PXR_PEGTL_NAMESPACE::internal::file_close::operator ()(FILE * f) const
```

Передаёт управление std::fclose с аргументами  f . Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает std::fclose( f )
```

<a id="sym-759688"></a>

## PXR_PEGTL_NAMESPACE::internal::file_reader::file_reader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_reader.hpp, строка 67 · function

```
PXR_PEGTL_NAMESPACE::internal::file_reader::file_reader(const internal::filesystem::path & path)
```

AST · строки 67–69

```
68 Инициализирует — : file_reader( file_open( path ), path )
69 Пустое тело функции.
```

<a id="sym-759689"></a>

## PXR_PEGTL_NAMESPACE::internal::file_reader::file_reader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_reader.hpp, строка 71 · function

```
PXR_PEGTL_NAMESPACE::internal::file_reader::file_reader(FILE * file,const internal::filesystem::path & path)
```

AST · строки 71–74

```
72 Инициализирует — : m_path( path ), m_file( file )
74 Пустое тело функции.
```

<a id="sym-759690"></a>

## PXR_PEGTL_NAMESPACE::internal::file_reader::file_reader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_reader.hpp, строка 76 · prototype

```
PXR_PEGTL_NAMESPACE::internal::file_reader::file_reader(const file_reader &)
```

Явное объявление · строки 76–76

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759691"></a>

## PXR_PEGTL_NAMESPACE::internal::file_reader::file_reader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_reader.hpp, строка 77 · prototype

```
PXR_PEGTL_NAMESPACE::internal::file_reader::file_reader(file_reader &&)
```

Явное объявление · строки 77–77

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759692"></a>

## PXR_PEGTL_NAMESPACE::internal::file_reader::~file_reader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_reader.hpp, строка 79 · prototype

```
PXR_PEGTL_NAMESPACE::internal::file_reader::~file_reader()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-759693"></a>

## PXR_PEGTL_NAMESPACE::internal::file_reader::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_reader.hpp, строка 81 · prototype

```
file_reader & PXR_PEGTL_NAMESPACE::internal::file_reader::operator =(const file_reader &)
```

Явное объявление · строки 81–81

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759694"></a>

## PXR_PEGTL_NAMESPACE::internal::file_reader::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_reader.hpp, строка 82 · prototype

```
file_reader & PXR_PEGTL_NAMESPACE::internal::file_reader::operator =(file_reader &&)
```

Явное объявление · строки 82–82

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759695"></a>

## PXR_PEGTL_NAMESPACE::internal::file_reader::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_reader.hpp, строка 84 · function

```
std::size_t PXR_PEGTL_NAMESPACE::internal::file_reader::size() const
```

AST · строки 84–124

```
86 Записывает в errno значение 0
87 Если ( std::fseek( m_file.get(), 0, SEEK_END ) != 0 )
89   Ветка препроцессора — #if defined( __cpp_exceptions )
90     Объявляет — internal::error_code ec( errno, internal::system_category() );
91     Выбрасывает исключение — throw internal::filesystem::filesystem_error( "std::fseek() failed [SEEK_END]", m_path, ec );
92     Ветка препроцессора — #else
93       Вызывает std::perror( "std::fseek() failed [SEEK_END]" )
94       Вызывает std::terminate()
98 Записывает в errno значение 0
99 Объявляет — const auto s = std::ftell( m_file.get() );
100 Если ( s < 0 )
102   Ветка препроцессора — #if defined( __cpp_exceptions )
103     Объявляет — internal::error_code ec( errno, internal::system_category() );
104     Выбрасывает исключение — throw internal::filesystem::filesystem_error( "std::ftell() failed", m_path, ec );
105     Ветка препроцессора — #else
106       Вызывает std::perror( "std::ftell() failed" )
107       Вызывает std::terminate()
111 Записывает в errno значение 0
112 Если ( std::fseek( m_file.get(), 0, SEEK_SET ) != 0 )
114   Ветка препроцессора — #if defined( __cpp_exceptions )
115     Объявляет — internal::error_code ec( errno, internal::system_category() );
116     Выбрасывает исключение — throw internal::filesystem::filesystem_error( "std::fseek() failed [SEEK_SET]", m_path, ec );
117     Ветка препроцессора — #else
118       Вызывает std::perror( "std::fseek() failed [SEEK_SET]" )
119       Вызывает std::terminate()
123 Возвращает std::size_t( s )
```

<a id="sym-759696"></a>

## PXR_PEGTL_NAMESPACE::internal::file_reader::read

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/file_reader.hpp, строка 126 · function

```
std::string PXR_PEGTL_NAMESPACE::internal::file_reader::read() const
```

AST · строки 126–143

```
128 Объявляет — std::string nrv;
129 Вызывает nrv.resize( size() )
130 Записывает в errno значение 0
131 Если ( !nrv.empty() && ( std::fread( &nrv[ 0 ], nrv.size(), 1, m_file.get() ) != 1 ) )
133   Ветка препроцессора — #if defined( __cpp_exceptions )
134     Объявляет — internal::error_code ec( errno, internal::system_category() );
135     Выбрасывает исключение — throw internal::filesystem::filesystem_error( "std::fread() failed", m_path, ec );
136     Ветка препроцессора — #else
137       Вызывает std::perror( "std::fread() failed" )
138       Вызывает std::terminate()
142 Возвращает nrv
```

<a id="sym-759697"></a>

## PXR_PEGTL_NAMESPACE::internal::system_category

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/filesystem.hpp, строка 21 · function

```
const auto & PXR_PEGTL_NAMESPACE::internal::system_category()
```

Границы Ctags · строки 21–24

```
23 Возвращает ::boost::system::system_category()
```

<a id="sym-759698"></a>

## PXR_PEGTL_NAMESPACE::internal::system_category

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/filesystem.hpp, строка 38 · function

```
const auto & PXR_PEGTL_NAMESPACE::internal::system_category()
```

Границы Ctags · строки 38–41

```
40 Возвращает ::std::system_category()
```

<a id="sym-759699"></a>

## PXR_PEGTL_NAMESPACE::internal::system_category

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/filesystem.hpp, строка 55 · function

```
const auto & PXR_PEGTL_NAMESPACE::internal::system_category()
```

Границы Ctags · строки 55–58

```
57 Возвращает ::std::system_category()
```

<a id="sym-759700"></a>

## PXR_PEGTL_NAMESPACE::internal::if_apply::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/if_apply.hpp, строка 32 · function

```
bool PXR_PEGTL_NAMESPACE::internal::if_apply::match(ParseInput & in,States &&...st)
```

AST · строки 32–46

```
34 Если ( ( A == apply_mode::action ) && ( sizeof...( Actions ) != 0 ) )
35   Операция — using action_t = typename ParseInput::action_t;
36   Объявляет — auto m = in.template mark< rewind_mode::required >();
37   Если ( Control< Rule >::template match< apply_mode::action, rewind_mode::active, Action, Control >( in, st... ) )
38     Объявляет — const action_t i2( m.iterator(), in );
39     Возвращает m( ( apply_single< Actions >::match( i2, st... ) && ... ) )
41   Возвращает false
43 Иначе
44   Возвращает Control< Rule >::template match< A, M, Action, Control >( in, st... )
```

<a id="sym-759701"></a>

## PXR_PEGTL_NAMESPACE::internal::if_must::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/if_must.hpp, строка 36 · function

```
bool PXR_PEGTL_NAMESPACE::internal::if_must::match(ParseInput & in,States &&...st)
```

AST · строки 36–43

```
38 Если ( Control< Cond >::template match< A, M, Action, Control >( in, st... ) )
39   Операция — (void)Control< must< Rules... > >::template match< A, M, Action, Control >( in, st... )
40   Возвращает true
42 Возвращает Default
```

<a id="sym-759702"></a>

## PXR_PEGTL_NAMESPACE::internal::if_then_else::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/if_then_else.hpp, строка 34 · function

```
bool PXR_PEGTL_NAMESPACE::internal::if_then_else::match(ParseInput & in,States &&...st)
```

AST · строки 34–43

```
36 Объявляет — auto m = in.template mark< M >();
37 Операция — using m_t = decltype( m );
39 Если ( Control< Cond >::template match< A, rewind_mode::required, Action, Control >( in, st... ) )
40   Возвращает m( Control< Then >::template match< A, m_t::next_rewind_mode, Action, Control >( in, st... ) )
42 Возвращает m( Control< Else >::template match< A, m_t::next_rewind_mode, Action, Control >( in, st... ) )
```

<a id="sym-759703"></a>

## PXR_PEGTL_NAMESPACE::internal::input_pair::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/input_pair.hpp, строка 21 · function

```
PXR_PEGTL_NAMESPACE::internal::input_pair::operator bool() const
```

Результат определяет оператор > для левого операнда size и правого операнда 0.

Границы Ctags · строки 21–24

```
23 Возвращает size > 0
```

<a id="sym-759704"></a>

## PXR_PEGTL_NAMESPACE::internal::istream_reader::istream_reader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/istream_reader.hpp, строка 22 · function

```
PXR_PEGTL_NAMESPACE::internal::istream_reader::istream_reader(std::istream & s)
```

AST · строки 22–24

```
23 Инициализирует — : m_istream( s )
24 Пустое тело функции.
```

<a id="sym-759705"></a>

## PXR_PEGTL_NAMESPACE::internal::istream_reader::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/istream_reader.hpp, строка 26 · function

```
std::size_t PXR_PEGTL_NAMESPACE::internal::istream_reader::operator ()(char * buffer,const std::size_t length)
```

AST · строки 26–43

```
28 Вызывает m_istream.read( buffer, std::streamsize( length ) )
30 Если ( const auto r = m_istream.gcount() )
31   Возвращает std::size_t( r )
33 Если ( m_istream.eof() )
34   Возвращает 0
36 Ветка препроцессора — #if defined( __cpp_exceptions )
37   Объявляет — const auto ec = errno;
38   Выбрасывает исключение — throw std::system_error( ec, std::system_category(), "std::istream::read() failed" );
39   Ветка препроцессора — #else
40     Вызывает std::fputs( "std::istream::read() failed\n", stderr )
41     Вызывает std::terminate()
```

<a id="sym-759706"></a>

## PXR_PEGTL_NAMESPACE::internal::ichar_equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/istring.hpp, строка 25 · function

```
bool PXR_PEGTL_NAMESPACE::internal::ichar_equal(const char c)
```

AST · строки 25–33

```
27 Если ( is_alpha< C > )
28   Возвращает ( C | 0x20 ) == ( c | 0x20 )
30 Иначе
31   Возвращает c == C
```

<a id="sym-759707"></a>

## PXR_PEGTL_NAMESPACE::internal::istring_equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/istring.hpp, строка 36 · function

```
bool PXR_PEGTL_NAMESPACE::internal::istring_equal(const char * r)
```

AST · строки 36–39

```
38 Возвращает ( ichar_equal< Cs >( *r++ ) && ... )
```

<a id="sym-759708"></a>

## PXR_PEGTL_NAMESPACE::internal::istring::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/istring.hpp, строка 64 · function

```
bool PXR_PEGTL_NAMESPACE::internal::istring::match(ParseInput & in)
```

AST · строки 64–73

```
66 Если ( in.size( sizeof...( Cs ) ) >= sizeof...( Cs ) )
67   Если ( istring_equal< Cs... >( in.current() ) )
68     Вызывает bump_help< istring >( in, sizeof...( Cs ) )
69     Возвращает true
72 Возвращает false
```

<a id="sym-759709"></a>

## PXR_PEGTL_NAMESPACE::internal::iterator::iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/iterator.hpp, строка 16 · prototype

```
PXR_PEGTL_NAMESPACE::internal::iterator::iterator()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-759710"></a>

## PXR_PEGTL_NAMESPACE::internal::iterator::iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/iterator.hpp, строка 18 · function

```
PXR_PEGTL_NAMESPACE::internal::iterator::iterator(const char * in_data)
```

AST · строки 18–20

```
19 Инициализирует — : data( in_data )
20 Пустое тело функции.
```

<a id="sym-759711"></a>

## PXR_PEGTL_NAMESPACE::internal::iterator::iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/iterator.hpp, строка 22 · function

```
PXR_PEGTL_NAMESPACE::internal::iterator::iterator(const char * in_data,const std::size_t in_byte,const std::size_t in_line,const std::size_t in_column)
```

AST · строки 22–30

```
23 Инициализирует — : data( in_data ), byte( in_byte ), line( in_line ), column( in_column )
28 Вызывает assert( in_line != 0 )
29 Вызывает assert( in_column != 0 )
```

<a id="sym-759712"></a>

## PXR_PEGTL_NAMESPACE::internal::iterator::iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/iterator.hpp, строка 32 · prototype

```
PXR_PEGTL_NAMESPACE::internal::iterator::iterator(const iterator &)
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-759713"></a>

## PXR_PEGTL_NAMESPACE::internal::iterator::iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/iterator.hpp, строка 33 · prototype

```
PXR_PEGTL_NAMESPACE::internal::iterator::iterator(iterator &&)
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-759714"></a>

## PXR_PEGTL_NAMESPACE::internal::iterator::~iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/iterator.hpp, строка 35 · prototype

```
PXR_PEGTL_NAMESPACE::internal::iterator::~iterator()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-759715"></a>

## PXR_PEGTL_NAMESPACE::internal::iterator::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/iterator.hpp, строка 37 · prototype

```
iterator & PXR_PEGTL_NAMESPACE::internal::iterator::operator =(const iterator &)
```

Явное объявление · строки 37–37

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-759716"></a>

## PXR_PEGTL_NAMESPACE::internal::iterator::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/iterator.hpp, строка 38 · prototype

```
iterator & PXR_PEGTL_NAMESPACE::internal::iterator::operator =(iterator &&)
```

Явное объявление · строки 38–38

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-759717"></a>

## PXR_PEGTL_NAMESPACE::internal::lf_crlf_eol::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/lf_crlf_eol.hpp, строка 17 · function

```
eol_pair PXR_PEGTL_NAMESPACE::internal::lf_crlf_eol::match(ParseInput & in)
```

AST · строки 17–32

```
19 Объявляет — eol_pair p = { false, in.size( 2 ) };
20 Если ( p.second )
21   Объявляет — const auto a = in.peek_char();
22   Если ( a == '\n' )
23     Вызывает in.bump_to_next_line()
24     Записывает в p.first значение true
26   Иначе
26     Если ( ( a == '\r' ) && ( p.second > 1 ) && ( in.peek_char( 1 ) == '\n' ) )
27       Вызывает in.bump_to_next_line( 2 )
28       Записывает в p.first значение true
31 Возвращает p
```

<a id="sym-759718"></a>

## PXR_PEGTL_NAMESPACE::internal::lf_eol::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/lf_eol.hpp, строка 17 · function

```
eol_pair PXR_PEGTL_NAMESPACE::internal::lf_eol::match(ParseInput & in)
```

AST · строки 17–27

```
19 Объявляет — eol_pair p = { false, in.size( 1 ) };
20 Если ( p.second )
21   Если ( in.peek_char() == '\n' )
22     Вызывает in.bump_to_next_line()
23     Записывает в p.first значение true
26 Возвращает p
```

<a id="sym-759719"></a>

## PXR_PEGTL_NAMESPACE::internal::marker::marker

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/marker.hpp, строка 18 · function

```
PXR_PEGTL_NAMESPACE::internal::marker::marker(const Iterator &)
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-759720"></a>

## PXR_PEGTL_NAMESPACE::internal::marker::marker

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/marker.hpp, строка 21 · prototype

```
PXR_PEGTL_NAMESPACE::internal::marker::marker(const marker &)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759721"></a>

## PXR_PEGTL_NAMESPACE::internal::marker::marker

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/marker.hpp, строка 22 · prototype

```
PXR_PEGTL_NAMESPACE::internal::marker::marker(marker &&)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759722"></a>

## PXR_PEGTL_NAMESPACE::internal::marker::~marker

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/marker.hpp, строка 24 · prototype

```
PXR_PEGTL_NAMESPACE::internal::marker::~marker()
```

[Разбор связанной реализации](symbols-0760.md#sym-759729)

<a id="sym-759723"></a>

## PXR_PEGTL_NAMESPACE::internal::marker::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/marker.hpp, строка 26 · prototype

```
marker & PXR_PEGTL_NAMESPACE::internal::marker::operator =(const marker &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759724"></a>

## PXR_PEGTL_NAMESPACE::internal::marker::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/marker.hpp, строка 27 · prototype

```
marker & PXR_PEGTL_NAMESPACE::internal::marker::operator =(marker &&)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759725"></a>

## PXR_PEGTL_NAMESPACE::internal::marker::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/marker.hpp, строка 29 · function

```
bool PXR_PEGTL_NAMESPACE::internal::marker::operator ()(const bool result) const
```

AST · строки 29–32

```
31 Возвращает result
```

<a id="sym-759726"></a>

## PXR_PEGTL_NAMESPACE::internal::marker::marker

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/marker.hpp, строка 41 · function

```
PXR_PEGTL_NAMESPACE::internal::marker::marker(Iterator & i)
```

AST · строки 41–44

```
42 Инициализирует — : m_saved( i ), m_input( &i )
44 Пустое тело функции.
```

<a id="sym-759727"></a>

## PXR_PEGTL_NAMESPACE::internal::marker::marker

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/marker.hpp, строка 46 · prototype

```
PXR_PEGTL_NAMESPACE::internal::marker::marker(const marker &)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759728"></a>

## PXR_PEGTL_NAMESPACE::internal::marker::marker

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/marker.hpp, строка 47 · prototype

```
PXR_PEGTL_NAMESPACE::internal::marker::marker(marker &&)
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759729"></a>

## PXR_PEGTL_NAMESPACE::internal::marker::~marker

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/marker.hpp, строка 49 · function

```
PXR_PEGTL_NAMESPACE::internal::marker::~marker()
```

AST · строки 49–54

```
51 Если ( m_input != nullptr )
52   Записывает в ( *m_input ) значение m_saved
```

<a id="sym-759730"></a>

## PXR_PEGTL_NAMESPACE::internal::marker::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/marker.hpp, строка 56 · prototype

```
marker & PXR_PEGTL_NAMESPACE::internal::marker::operator =(const marker &)
```

Явное объявление · строки 56–56

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759731"></a>

## PXR_PEGTL_NAMESPACE::internal::marker::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/marker.hpp, строка 57 · prototype

```
marker & PXR_PEGTL_NAMESPACE::internal::marker::operator =(marker &&)
```

Явное объявление · строки 57–57

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759732"></a>

## PXR_PEGTL_NAMESPACE::internal::marker::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/marker.hpp, строка 59 · function

```
bool PXR_PEGTL_NAMESPACE::internal::marker::operator ()(const bool result)
```

AST · строки 59–66

```
61 Если ( result )
62   Записывает в m_input значение nullptr
63   Возвращает true
65 Возвращает false
```

<a id="sym-759733"></a>

## PXR_PEGTL_NAMESPACE::internal::marker::iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/marker.hpp, строка 68 · function

```
const Iterator & PXR_PEGTL_NAMESPACE::internal::marker::iterator() const
```

Границы Ctags · строки 68–71

```
70 Возвращает m_saved
```

<a id="sym-759734"></a>

## PXR_PEGTL_NAMESPACE::internal::missing_apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/missing_apply.hpp, строка 17 · function

```
void PXR_PEGTL_NAMESPACE::internal::missing_apply(ParseInput & in,States &&...st)
```

AST · строки 17–24

```
21 Объявляет — auto m = in.template mark< rewind_mode::required >();
22 Операция — (void)Control::template apply< Action >( m.iterator(), in, st... )
```

<a id="sym-759735"></a>

## PXR_PEGTL_NAMESPACE::internal::missing_apply0

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/missing_apply0.hpp, строка 16 · function

```
void PXR_PEGTL_NAMESPACE::internal::missing_apply0(ParseInput & in,States &&...st)
```

AST · строки 16–22

```
20 Операция — (void)Control::template apply0< Action >( in, st... )
```

<a id="sym-759736"></a>

## PXR_PEGTL_NAMESPACE::internal::must::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/must.hpp, строка 54 · function

```
bool PXR_PEGTL_NAMESPACE::internal::must::match(ParseInput & in,States &&...st)
```

AST · строки 54–60

```
56 Если ( !Control< Rule >::template match< A, rewind_mode::dontcare, Action, Control >( in, st... ) )
57   Вызывает Control< Rule >::raise( static_cast< const ParseInput& >( in ), st... )
59 Возвращает true
```

<a id="sym-759737"></a>

## PXR_PEGTL_NAMESPACE::internal::not_at::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/not_at.hpp, строка 43 · function

```
bool PXR_PEGTL_NAMESPACE::internal::not_at::match(ParseInput & in,States &&...st)
```

AST · строки 43–47

```
45 Объявляет — const auto m = in.template mark< rewind_mode::required >();
46 Возвращает !Control< Rule >::template match< apply_mode::nothing, rewind_mode::active, Action, Control >( in, st... )
```

<a id="sym-759738"></a>

## PXR_PEGTL_NAMESPACE::internal::one::test

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/one.hpp, строка 30 · function

```
bool PXR_PEGTL_NAMESPACE::internal::one::test(const data_t c)
```

AST · строки 30–33

```
32 Возвращает ( ( c == Cs ) || ... ) == bool( R )
```

<a id="sym-759739"></a>

## PXR_PEGTL_NAMESPACE::internal::one::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/one.hpp, строка 39 · function

```
bool PXR_PEGTL_NAMESPACE::internal::one::match(ParseInput & in)
```

AST · строки 39–48

```
41 Если ( const auto t = Peek::peek( in ) )
42   Если ( test( t.data ) )
43     Вызывает bump_help< one >( in, t.size )
44     Возвращает true
47 Возвращает false
```

<a id="sym-759740"></a>

## PXR_PEGTL_NAMESPACE::internal::opt::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/opt.hpp, строка 45 · function

```
bool PXR_PEGTL_NAMESPACE::internal::opt::match(ParseInput & in,States &&...st)
```

AST · строки 45–49

```
47 Операция — (void)Control< Rule >::template match< A, rewind_mode::required, Action, Control >( in, st... )
48 Возвращает true
```

<a id="sym-759741"></a>

## PXR_PEGTL_NAMESPACE::internal::path_to_string

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/path_to_string.hpp, строка 14 · function

```
std::string PXR_PEGTL_NAMESPACE::internal::path_to_string(const internal::filesystem::path & path)
```

AST · строки 14–24

```
16 Ветка препроцессора — #if defined( PXR_PEGTL_BOOST_FILESYSTEM )
17   Возвращает path.string()
18   Ветка препроцессора — #elif defined( __cpp_char8_t )
19     Объявляет — const auto s = path.u8string();
20     Возвращает { reinterpret_cast< const char* >( s.data() ), s.size() }
21     Ветка препроцессора — #else
22       Возвращает path.u8string()
```

<a id="sym-759742"></a>

## PXR_PEGTL_NAMESPACE::internal::peek_char::peek

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/peek_char.hpp, строка 21 · function

```
pair_t PXR_PEGTL_NAMESPACE::internal::peek_char::peek(ParseInput & in)
```

AST · строки 21–27

```
23 Если ( in.empty() )
24   Возвращает { 0, 0 }
26 Возвращает { in.peek_char(), 1 }
```

<a id="sym-759743"></a>

## PXR_PEGTL_NAMESPACE::internal::peek_utf8::peek

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/peek_utf8.hpp, строка 19 · function

```
pair_t PXR_PEGTL_NAMESPACE::internal::peek_utf8::peek(ParseInput & in)
```

AST · строки 19–29

```
21 Если ( in.empty() )
22   Возвращает { 0, 0 }
24 Объявляет — const char32_t c0 = in.peek_uint8();
25 Если ( ( c0 & 0x80 ) == 0 )
26   Возвращает { c0, 1 }
28 Возвращает peek_impl( in, c0 )
```

<a id="sym-759744"></a>

## PXR_PEGTL_NAMESPACE::internal::peek_utf8::peek_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/peek_utf8.hpp, строка 33 · function

```
pair_t PXR_PEGTL_NAMESPACE::internal::peek_utf8::peek_impl(ParseInput & in,char32_t c0)
```

AST · строки 33–84

```
35 Если ( ( c0 & 0xE0 ) == 0xC0 )
36   Если ( in.size( 2 ) >= 2 )
37     Объявляет — const char32_t c1 = in.peek_uint8( 1 );
38     Если ( ( c1 & 0xC0 ) == 0x80 )
39       Обновляет c0 операцией &= с 0x1F
40       Обновляет c0 операцией <<= с 6
41       Обновляет c0 операцией |= с ( c1 & 0x3F )
42       Если ( c0 >= 0x80 )
43         Возвращает { c0, 2 }
48 Иначе
48   Если ( ( c0 & 0xF0 ) == 0xE0 )
49     Если ( in.size( 3 ) >= 3 )
50       Объявляет — const char32_t c1 = in.peek_uint8( 1 );
51       Объявляет — const char32_t c2 = in.peek_uint8( 2 );
52       Если ( ( ( c1 & 0xC0 ) == 0x80 ) && ( ( c2 & 0xC0 ) == 0x80 ) )
53         Обновляет c0 операцией &= с 0x0F
54         Обновляет c0 операцией <<= с 6
55         Обновляет c0 операцией |= с ( c1 & 0x3F )
56         Обновляет c0 операцией <<= с 6
57         Обновляет c0 операцией |= с ( c2 & 0x3F )
58         Если ( c0 >= 0x800 && !( c0 >= 0xD800 && c0 <= 0xDFFF ) )
59           Возвращает { c0, 3 }
64   Иначе
64     Если ( ( c0 & 0xF8 ) == 0xF0 )
65       Если ( in.size( 4 ) >= 4 )
66         Объявляет — const char32_t c1 = in.peek_uint8( 1 );
67         Объявляет — const char32_t c2 = in.peek_uint8( 2 );
68         Объявляет — const char32_t c3 = in.peek_uint8( 3 );
69         Если ( ( ( c1 & 0xC0 ) == 0x80 ) && ( ( c2 & 0xC0 ) == 0x80 ) && ( ( c3 & 0xC0 ) == 0x80 ) )
70           Обновляет c0 операцией &= с 0x07
71           Обновляет c0 операцией <<= с 6
72           Обновляет c0 операцией |= с ( c1 & 0x3F )
73           Обновляет c0 операцией <<= с 6
74           Обновляет c0 операцией |= с ( c2 & 0x3F )
75           Обновляет c0 операцией <<= с 6
76           Обновляет c0 операцией |= с ( c3 & 0x3F )
77           Если ( c0 >= 0x10000 && c0 <= 0x10FFFF )
78             Возвращает { c0, 4 }
83 Возвращает { 0, 0 }
```

<a id="sym-759745"></a>

## PXR_PEGTL_NAMESPACE::internal::plus::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/plus.hpp, строка 44 · function

```
bool PXR_PEGTL_NAMESPACE::internal::plus::match(ParseInput & in,States &&...st)
```

AST · строки 44–52

```
46 Если ( Control< Rule >::template match< A, M, Action, Control >( in, st... ) )
47   Цикл с условием — while( Control< Rule >::template match< A, rewind_mode::required, Action, Control >( in, st... ) )
49   Возвращает true
51 Возвращает false
```

<a id="sym-759746"></a>

## PXR_PEGTL_NAMESPACE::internal::raise::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/raise.hpp, строка 37 · function

```
bool PXR_PEGTL_NAMESPACE::internal::raise::match(ParseInput & in,States &&...st)
```

AST · строки 37–40

```
39 Вызывает Control< T >::raise( static_cast< const ParseInput& >( in ), st... )
```

<a id="sym-759747"></a>

## PXR_PEGTL_NAMESPACE::internal::range::test

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/range.hpp, строка 29 · function

```
bool PXR_PEGTL_NAMESPACE::internal::range::test(const data_t c)
```

AST · строки 29–32

```
31 Возвращает ( ( Lo <= c ) && ( c <= Hi ) ) == bool( R )
```

<a id="sym-759748"></a>

## PXR_PEGTL_NAMESPACE::internal::range::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/range.hpp, строка 38 · function

```
bool PXR_PEGTL_NAMESPACE::internal::range::match(ParseInput & in)
```

AST · строки 38–47

```
40 Если ( const auto t = Peek::peek( in ) )
41   Если ( test( t.data ) )
42     Вызывает bump_help< range >( in, t.size )
43     Возвращает true
46 Возвращает false
```

<a id="sym-759749"></a>

## PXR_PEGTL_NAMESPACE::internal::validate_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/ranges.hpp, строка 22 · function

```
bool PXR_PEGTL_NAMESPACE::internal::validate_range(Char c)
```

AST · строки 22–26

```
24 Операция — static_assert( Lo <= Hi, "invalid range" );
25 Возвращает ( Lo <= c ) && ( c <= Hi )
```

<a id="sym-759750"></a>

## PXR_PEGTL_NAMESPACE::internal::ranges::test

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/ranges.hpp, строка 38 · function

```
bool PXR_PEGTL_NAMESPACE::internal::ranges::test(std::index_sequence<Is...>,const data_t c)
```

AST · строки 38–47

```
40 Объявляет — constexpr const data_t cs[] = { Cs... };
41 Если ( sizeof...( Cs ) % 2 == 0 )
42   Возвращает ( validate_range< data_t, cs[ 2 * Is ], cs[ 2 * Is + 1 ] >( c ) || ... )
44 Иначе
45   Возвращает ( validate_range< data_t, cs[ 2 * Is ], cs[ 2 * Is + 1 ] >( c ) || ... ) || ( c == cs[ sizeof...( Cs ) - 1 ] )
```

<a id="sym-759751"></a>

## PXR_PEGTL_NAMESPACE::internal::ranges::test

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/ranges.hpp, строка 49 · function

```
bool PXR_PEGTL_NAMESPACE::internal::ranges::test(const data_t c)
```

AST · строки 49–52

```
51 Возвращает test( std::make_index_sequence< sizeof...( Cs ) / 2 >(), c )
```

<a id="sym-759752"></a>

## PXR_PEGTL_NAMESPACE::internal::ranges::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/ranges.hpp, строка 58 · function

```
bool PXR_PEGTL_NAMESPACE::internal::ranges::match(ParseInput & in)
```

AST · строки 58–67

```
60 Если ( const auto t = Peek::peek( in ) )
61   Если ( test( t.data ) )
62     Вызывает bump_help< ranges >( in, t.size )
63     Возвращает true
66 Возвращает false
```

<a id="sym-759753"></a>

## PXR_PEGTL_NAMESPACE::internal::rematch::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/rematch.hpp, строка 35 · function

```
bool PXR_PEGTL_NAMESPACE::internal::rematch::match(ParseInput & in,States &&...st)
```

AST · строки 35–38

```
37 Возвращает Control< Head >::template match< A, M, Action, Control >( in, st... )
```

<a id="sym-759754"></a>

## PXR_PEGTL_NAMESPACE::internal::rematch::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/rematch.hpp, строка 55 · function

```
bool PXR_PEGTL_NAMESPACE::internal::rematch::match(ParseInput & in,States &&...st)
```

AST · строки 55–64

```
57 Объявляет — auto m = in.template mark< rewind_mode::required >();
59 Если ( Control< Head >::template match< A, rewind_mode::active, Action, Control >( in, st... ) )
60   Объявляет — memory_input< ParseInput::tracking_mode_v, typename ParseInput::eol_t, typename ParseInput::source_t > i2( m.iterator(), in.current(), in.source() );
61   Возвращает m( ( Control< Rule >::template match< A, rewind_mode::active, Action, Control >( i2, st... ) && ... && ( i2.restart( m ), Control< Rules >::template match< A, rewind_mode::active, Action, Control >( i2, st... ) ) ) )
63 Возвращает false
```

<a id="sym-759755"></a>

## PXR_PEGTL_NAMESPACE::internal::rep::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/rep.hpp, строка 48 · function

```
bool PXR_PEGTL_NAMESPACE::internal::rep::match(ParseInput & in,States &&...st)
```

AST · строки 48–59

```
50 Объявляет — auto m = in.template mark< M >();
51 Операция — using m_t = decltype( m );
53 Цикл — for( unsigned i = 0; i != Cnt; ++i )
54   Если ( !Control< Rule >::template match< A, m_t::next_rewind_mode, Action, Control >( in, st... ) )
55     Возвращает false
58 Возвращает m( true )
```

<a id="sym-759756"></a>

## PXR_PEGTL_NAMESPACE::internal::rep_min_max::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/rep_min_max.hpp, строка 57 · function

```
bool PXR_PEGTL_NAMESPACE::internal::rep_min_max::match(ParseInput & in,States &&...st)
```

AST · строки 57–73

```
59 Объявляет — auto m = in.template mark< M >();
60 Операция — using m_t = decltype( m );
62 Цикл — for( unsigned i = 0; i != Min; ++i )
63   Если ( !Control< Rule >::template match< A, m_t::next_rewind_mode, Action, Control >( in, st... ) )
64     Возвращает false
67 Цикл — for( unsigned i = Min; i != Max; ++i )
68   Если ( !Control< Rule >::template match< A, rewind_mode::required, Action, Control >( in, st... ) )
69     Возвращает m( true )
72 Возвращает m( Control< not_at< Rule > >::template match< A, m_t::next_rewind_mode, Action, Control >( in, st... ) )
```

<a id="sym-759757"></a>

## PXR_PEGTL_NAMESPACE::internal::rep_opt::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/rep_opt.hpp, строка 48 · function

```
bool PXR_PEGTL_NAMESPACE::internal::rep_opt::match(ParseInput & in,States &&...st)
```

AST · строки 48–53

```
50 Цикл — for( unsigned i = 0; ( i != Max ) && Control< Rule >::template match< A, rewind_mode::required, Action, Control >( in, st... ); ++i )
52 Возвращает true
```

<a id="sym-759758"></a>

## PXR_PEGTL_NAMESPACE::internal::require::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/require.hpp, строка 31 · function

```
bool PXR_PEGTL_NAMESPACE::internal::require::match(ParseInput & in)
```

AST · строки 31–34

```
33 Возвращает in.size( Amount ) >= Amount
```

<a id="sym-759759"></a>

## PXR_PEGTL_NAMESPACE::internal::seq::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/seq.hpp, строка 40 · function

```
bool PXR_PEGTL_NAMESPACE::internal::seq::match(ParseInput & in,States &&...st)
```

AST · строки 40–50

```
42 Если ( sizeof...( Rules ) == 1 )
43   Возвращает Control< Rules... >::template match< A, M, Action, Control >( in, st... )
45 Иначе
46   Объявляет — auto m = in.template mark< M >();
47   Операция — using m_t = decltype( m );
48   Возвращает m( ( Control< Rules >::template match< A, m_t::next_rewind_mode, Action, Control >( in, st... ) && ... ) )
```

<a id="sym-759760"></a>

## PXR_PEGTL_NAMESPACE::internal::sor::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/sor.hpp, строка 43 · function

```
bool PXR_PEGTL_NAMESPACE::internal::sor::match(std::index_sequence<Indices...>,ParseInput & in,States &&...st)
```

AST · строки 43–46

```
45 Возвращает ( Control< Rules >::template match< A, ( ( Indices == ( sizeof...( Rules ) - 1 ) ) ? M : rewind_mode::required ), Action, Control >( in, st... ) || ... )
```

<a id="sym-759761"></a>

## PXR_PEGTL_NAMESPACE::internal::sor::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/sor.hpp, строка 56 · function

```
bool PXR_PEGTL_NAMESPACE::internal::sor::match(ParseInput & in,States &&...st)
```

AST · строки 56–59

```
58 Возвращает match< A, M, Action, Control >( std::index_sequence_for< Rules... >(), in, st... )
```

<a id="sym-759762"></a>

## PXR_PEGTL_NAMESPACE::internal::star::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/star.hpp, строка 39 · function

```
bool PXR_PEGTL_NAMESPACE::internal::star::match(ParseInput & in,States &&...st)
```

AST · строки 39–44

```
41 Цикл с условием — while( Control< Rule >::template match< A, rewind_mode::required, Action, Control >( in, st... ) )
43 Возвращает true
```

<a id="sym-759763"></a>

## PXR_PEGTL_NAMESPACE::internal::state::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/state.hpp, строка 46 · function

```
bool PXR_PEGTL_NAMESPACE::internal::state::match(ParseInput & in,States &&...st)
```

AST · строки 46–67

```
48 Если ( std::is_constructible_v< NewState, const ParseInput&, States... > )
49   Объявляет — NewState s( static_cast< const ParseInput& >( in ), st... );
50   Если ( Control< Rule >::template match< A, M, Action, Control >( in, s ) )
51     Вызывает s.success( static_cast< const ParseInput& >( in ), st... )
52     Возвращает true
54   Возвращает false
56 Иначе
56   Если ( std::is_default_constructible_v< NewState > )
57     Объявляет — NewState s;
58     Если ( Control< Rule >::template match< A, M, Action, Control >( in, s ) )
59       Вызывает s.success( static_cast< const ParseInput& >( in ), st... )
60       Возвращает true
62     Возвращает false
64   Иначе
65     Операция — static_assert( internal::dependent_false< NewState >, "unable to instantiate new state" );
```

<a id="sym-759764"></a>

## PXR_PEGTL_NAMESPACE::internal::unsafe_equals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/string.hpp, строка 22 · function

```
bool PXR_PEGTL_NAMESPACE::internal::unsafe_equals(const char * s,const std::initializer_list<char> & l)
```

AST · строки 22–25

```
24 Возвращает std::memcmp( s, &*l.begin(), l.size() ) == 0
```

<a id="sym-759765"></a>

## PXR_PEGTL_NAMESPACE::internal::string::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/string.hpp, строка 50 · function

```
bool PXR_PEGTL_NAMESPACE::internal::string::match(ParseInput & in)
```

AST · строки 50–59

```
52 Если ( in.size( sizeof...( Cs ) ) >= sizeof...( Cs ) )
53   Если ( unsafe_equals( in.current(), { Cs... } ) )
54     Вызывает bump_help< string >( in, sizeof...( Cs ) )
55     Возвращает true
58 Возвращает false
```

<a id="sym-759766"></a>

## PXR_PEGTL_NAMESPACE::internal::success::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/success.hpp, строка 21 · function

```
bool PXR_PEGTL_NAMESPACE::internal::success::match(ParseInput &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–24

```
23 Возвращает true
```

<a id="sym-759767"></a>

## PXR_PEGTL_NAMESPACE::internal::try_catch_type::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/try_catch_type.hpp, строка 49 · function

```
bool PXR_PEGTL_NAMESPACE::internal::try_catch_type::match(ParseInput & in,States &&...st)
```

AST · строки 49–60

```
51 Объявляет — auto m = in.template mark< M >();
52 Операция — using m_t = decltype( m );
54 Защищённый блок — try
55   Возвращает m( Control< Rule >::template match< A, m_t::next_rewind_mode, Action, Control >( in, st... ) )
57   Обработчик исключения — catch( const Exception& )
58     Возвращает false
```

<a id="sym-759768"></a>

## PXR_PEGTL_NAMESPACE::internal::until::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/until.hpp, строка 41 · function

```
bool PXR_PEGTL_NAMESPACE::internal::until::match(ParseInput & in,States &&...st)
```

AST · строки 41–52

```
43 Объявляет — auto m = in.template mark< M >();
45 Цикл с условием — while( !Control< Cond >::template match< A, rewind_mode::required, Action, Control >( in, st... ) )
46   Если ( in.empty() )
47     Возвращает false
49   Вызывает in.bump()
51 Возвращает m( true )
```

<a id="sym-759769"></a>

## PXR_PEGTL_NAMESPACE::internal::until::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/until.hpp, строка 69 · function

```
bool PXR_PEGTL_NAMESPACE::internal::until::match(ParseInput & in,States &&...st)
```

AST · строки 69–80

```
71 Объявляет — auto m = in.template mark< M >();
72 Операция — using m_t = decltype( m );
74 Цикл с условием — while( !Control< Cond >::template match< A, rewind_mode::required, Action, Control >( in, st... ) )
75   Если ( !Control< Rule >::template match< A, m_t::next_rewind_mode, Action, Control >( in, st... ) )
76     Возвращает false
79 Возвращает m( true )
```

<a id="sym-759770"></a>

## PXR_PEGTL_NAMESPACE::internal::unwind_guard::unwind_guard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/unwind_guard.hpp, строка 17 · function

```
PXR_PEGTL_NAMESPACE::internal::unwind_guard::unwind_guard(Unwind && unwind_impl)
```

AST · строки 17–19

```
18 Инициализирует — : unwind( std::move( unwind_impl ) )
19 Пустое тело функции.
```

<a id="sym-759771"></a>

## PXR_PEGTL_NAMESPACE::internal::unwind_guard::~unwind_guard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/unwind_guard.hpp, строка 21 · function

```
PXR_PEGTL_NAMESPACE::internal::unwind_guard::~unwind_guard()
```

AST · строки 21–26

```
23 Если ( unwind )
24   Вызывает ( *unwind )()
```

<a id="sym-759772"></a>

## PXR_PEGTL_NAMESPACE::internal::unwind_guard::unwind_guard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/unwind_guard.hpp, строка 28 · prototype

```
PXR_PEGTL_NAMESPACE::internal::unwind_guard::unwind_guard(const unwind_guard &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759773"></a>

## PXR_PEGTL_NAMESPACE::internal::unwind_guard::unwind_guard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/unwind_guard.hpp, строка 29 · prototype

```
PXR_PEGTL_NAMESPACE::internal::unwind_guard::unwind_guard(unwind_guard &&)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759774"></a>

## PXR_PEGTL_NAMESPACE::internal::unwind_guard::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/unwind_guard.hpp, строка 31 · prototype

```
unwind_guard & PXR_PEGTL_NAMESPACE::internal::unwind_guard::operator =(const unwind_guard &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759775"></a>

## PXR_PEGTL_NAMESPACE::internal::unwind_guard::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/internal/unwind_guard.hpp, строка 32 · prototype

```
unwind_guard & PXR_PEGTL_NAMESPACE::internal::unwind_guard::operator =(unwind_guard &&)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759776"></a>

## PXR_PEGTL_NAMESPACE::istream_input::istream_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/istream_input.hpp, строка 22 · function

```
PXR_PEGTL_NAMESPACE::istream_input::istream_input(std::istream & in_stream,const std::size_t in_maximum,T && in_source)
```

AST · строки 22–24

```
23 Инициализирует — : buffer_input< internal::istream_reader, Eol, std::string, Chunk >( std::forward< T >( in_source ), in_maximum, in_stream )
24 Пустое тело функции.
```

<a id="sym-759777"></a>

## PXR_PEGTL_NAMESPACE::istream_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/istream_input.hpp, строка 28 · prototype

```
PXR_PEGTL_NAMESPACE::istream_input(Ts &&...)
```

Реализация для этой записи пока не установлена.

<a id="sym-759778"></a>

## PXR_PEGTL_NAMESPACE::internal::match_no_control

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/match.hpp, строка 42 · function

```
decltype(Rule::template match<A,M,Action,Control> (in,st...)) PXR_PEGTL_NAMESPACE::internal::match_no_control(ParseInput & in,States &&...st)
```

AST · строки 42–46

```
45 Возвращает Rule::template match< A, M, Action, Control >( in, st... )
```

<a id="sym-759779"></a>

## PXR_PEGTL_NAMESPACE::internal::match_no_control

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/match.hpp, строка 57 · function

```
decltype(Rule::match (in)) PXR_PEGTL_NAMESPACE::internal::match_no_control(ParseInput & in,States &&...)
```

Возвращает результат Rule::match с аргументами  in . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–61

```
60 Возвращает Rule::match( in )
```

<a id="sym-759780"></a>

## PXR_PEGTL_NAMESPACE::internal::match_control_unwind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/match.hpp, строка 72 · function

```
auto PXR_PEGTL_NAMESPACE::internal::match_control_unwind(ParseInput & in,States &&...st)
```

AST · строки 72–89

```
74 Ветка препроцессора — #if defined( __cpp_exceptions )
75   Если ( has_unwind< Control< Rule >, void, const ParseInput&, States... > )
76     Объявляет — unwind_guard ug( [ & ] { Control< Rule >::unwind( static_cast< const ParseInput& >( in ), st... ); } );
79     Объявляет — const auto result = match_no_control< Rule, A, M, Action, Control >( in, st... );
80     Вызывает ug.unwind.reset()
81     Возвращает result
83   Иначе
84     Возвращает match_no_control< Rule, A, M, Action, Control >( in, st... )
86   Ветка препроцессора — #else
87     Возвращает match_no_control< Rule, A, M, Action, Control >( in, st... )
```

<a id="sym-759781"></a>

## PXR_PEGTL_NAMESPACE::internal::match_control_unwind::__anon2be462810102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/match.hpp, строка 76 · function

```
PXR_PEGTL_NAMESPACE::internal::match_control_unwind::__anon2be462810102
```

Лямбда AST · строки 76–78

```
76 Захват лямбды — [ & ]
77 Вызывает Control< Rule >::unwind( static_cast< const ParseInput& >( in ), st... )
```

<a id="sym-759782"></a>

## PXR_PEGTL_NAMESPACE::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/match.hpp, строка 102 · function

```
auto PXR_PEGTL_NAMESPACE::match(ParseInput & in,States &&...st)
```

AST · строки 102–165

```
104 Если ( !Control< Rule >::enable )
105   Возвращает internal::match_no_control< Rule, A, M, Action, Control >( in, st... )
107 Иначе
108   Объявляет — constexpr bool enable_action = ( A == apply_mode::action );
110   Операция — using iterator_t = typename ParseInput::iterator_t;
111   Объявляет — constexpr bool has_apply_void = enable_action && internal::has_apply< Control< Rule >, void, Action, const iterator_t&, const ParseInput&, States... >;
112   Объявляет — constexpr bool has_apply_bool = enable_action && internal::has_apply< Control< Rule >, bool, Action, const iterator_t&, const ParseInput&, States... >;
113   Объявляет — constexpr bool has_apply = has_apply_void || has_apply_bool;
115   Объявляет — constexpr bool has_apply0_void = enable_action && internal::has_apply0< Control< Rule >, void, Action, const ParseInput&, States... >;
116   Объявляет — constexpr bool has_apply0_bool = enable_action && internal::has_apply0< Control< Rule >, bool, Action, const ParseInput&, States... >;
117   Объявляет — constexpr bool has_apply0 = has_apply0_void || has_apply0_bool;
119   Операция — static_assert( !( has_apply && has_apply0 ), "both apply() and apply0() defined" );
121   Объявляет — constexpr bool is_nothing = std::is_base_of_v< nothing< Rule >, Action< Rule > >;
122   Операция — static_assert( !( has_apply && is_nothing ), "unexpected apply() defined" );
123   Операция — static_assert( !( has_apply0 && is_nothing ), "unexpected apply0() defined" );
125   Если ( !has_apply && std::is_base_of_v< require_apply, Action< Rule > > )
126     Вызывает internal::missing_apply< Control< Rule >, Action >( in, st... )
129   Если ( !has_apply0 && std::is_base_of_v< require_apply0, Action< Rule > > )
130     Вызывает internal::missing_apply0< Control< Rule >, Action >( in, st... )
133   Объявляет — constexpr bool validate_nothing = std::is_base_of_v< maybe_nothing, Action< void > >;
134   Объявляет — constexpr bool is_maybe_nothing = std::is_base_of_v< maybe_nothing, Action< Rule > >;
135   Операция — static_assert( !enable_action || !validate_nothing || is_nothing || is_maybe_nothing || has_apply || has_apply0, "either apply() or apply0() must be defined" );
137   Объявляет — constexpr bool use_marker = has_apply || has_apply0_bool;
139   Объявляет — auto m = in.template mark< ( use_marker ? rewind_mode::required : rewind_mode::dontcare ) >();
140   Вызывает Control< Rule >::start( static_cast< const ParseInput& >( in ), st... )
141   Объявляет — auto result = internal::match_control_unwind< Rule, A, ( use_marker ? rewind_mode::active : M ), Action, Control >( in, st... );
142   Если ( result )
143     Если ( has_apply_void )
144       Вызывает Control< Rule >::template apply< Action >( m.iterator(), static_cast< const ParseInput& >( in ), st... )
146     Иначе
146       Если ( has_apply_bool )
147         Записывает в result значение Control< Rule >::template apply< Action >( m.iterator(), static_cast< const ParseInput& >( in ), st... )
149       Иначе
149         Если ( has_apply0_void )
150           Вызывает Control< Rule >::template apply0< Action >( static_cast< const ParseInput& >( in ), st... )
152         Иначе
152           Если ( has_apply0_bool )
153             Записывает в result значение Control< Rule >::template apply0< Action >( static_cast< const ParseInput& >( in ), st... )
156   Если ( result )
157     Вызывает Control< Rule >::success( static_cast< const ParseInput& >( in ), st... )
159   Иначе
160     Вызывает Control< Rule >::failure( static_cast< const ParseInput& >( in ), st... )
162   Операция — (void)m( result )
163   Возвращает result
```

<a id="sym-759783"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::memory_input_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 45 · function

```
PXR_PEGTL_NAMESPACE::internal::memory_input_base::memory_input_base(const iterator_t & in_begin,const char * in_end,T && in_source)
```

AST · строки 45–50

```
46 Инициализирует — : m_begin( in_begin.data ), m_current( in_begin ), m_end( in_end ), m_source( std::forward< T >( in_source ) )
50 Пустое тело функции.
```

<a id="sym-759784"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::memory_input_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 53 · function

```
PXR_PEGTL_NAMESPACE::internal::memory_input_base::memory_input_base(const char * in_begin,const char * in_end,T && in_source)
```

AST · строки 53–58

```
54 Инициализирует — : m_begin( in_begin ), m_current( in_begin ), m_end( in_end ), m_source( std::forward< T >( in_source ) )
58 Пустое тело функции.
```

<a id="sym-759785"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::memory_input_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 60 · prototype

```
PXR_PEGTL_NAMESPACE::internal::memory_input_base::memory_input_base(const memory_input_base &)
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759786"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::memory_input_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 61 · prototype

```
PXR_PEGTL_NAMESPACE::internal::memory_input_base::memory_input_base(memory_input_base &&)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759787"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::~memory_input_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 63 · prototype

```
PXR_PEGTL_NAMESPACE::internal::memory_input_base::~memory_input_base()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-759788"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 65 · prototype

```
memory_input_base & PXR_PEGTL_NAMESPACE::internal::memory_input_base::operator =(const memory_input_base &)
```

Явное объявление · строки 65–65

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759789"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 66 · prototype

```
memory_input_base & PXR_PEGTL_NAMESPACE::internal::memory_input_base::operator =(memory_input_base &&)
```

Явное объявление · строки 66–66

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759790"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::current

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 68 · function

```
const char * PXR_PEGTL_NAMESPACE::internal::memory_input_base::current() const
```

AST · строки 68–71

```
70 Возвращает m_current.data
```

<a id="sym-759791"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 73 · function

```
const char * PXR_PEGTL_NAMESPACE::internal::memory_input_base::begin() const
```

AST · строки 73–76

```
75 Возвращает m_begin
```

<a id="sym-759792"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 78 · function

```
const char * PXR_PEGTL_NAMESPACE::internal::memory_input_base::end(const std::size_t=0) const
```

AST · строки 78–81

```
80 Возвращает m_end
```

<a id="sym-759793"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::byte

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 83 · function

```
std::size_t PXR_PEGTL_NAMESPACE::internal::memory_input_base::byte() const
```

AST · строки 83–86

```
85 Возвращает m_current.byte
```

<a id="sym-759794"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::line

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 88 · function

```
std::size_t PXR_PEGTL_NAMESPACE::internal::memory_input_base::line() const
```

AST · строки 88–91

```
90 Возвращает m_current.line
```

<a id="sym-759795"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::column

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 93 · function

```
std::size_t PXR_PEGTL_NAMESPACE::internal::memory_input_base::column() const
```

AST · строки 93–96

```
95 Возвращает m_current.column
```

<a id="sym-759796"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::bump

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 98 · function

```
void PXR_PEGTL_NAMESPACE::internal::memory_input_base::bump(const std::size_t in_count=1)
```

Передаёт управление internal::bump с аргументами  m_current, in_count, Eol::ch . Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает internal::bump( m_current, in_count, Eol::ch )
```

<a id="sym-759797"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::bump_in_this_line

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 103 · function

```
void PXR_PEGTL_NAMESPACE::internal::memory_input_base::bump_in_this_line(const std::size_t in_count=1)
```

Передаёт управление internal::bump_in_this_line с аргументами  m_current, in_count . Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает internal::bump_in_this_line( m_current, in_count )
```

<a id="sym-759798"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::bump_to_next_line

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 108 · function

```
void PXR_PEGTL_NAMESPACE::internal::memory_input_base::bump_to_next_line(const std::size_t in_count=1)
```

Передаёт управление internal::bump_to_next_line с аргументами  m_current, in_count . Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает internal::bump_to_next_line( m_current, in_count )
```

<a id="sym-759799"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::position

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 113 · function

```
PXR_PEGTL_NAMESPACE::position PXR_PEGTL_NAMESPACE::internal::memory_input_base::position(const iterator_t & it) const
```

Возвращает результат PXR_PEGTL_NAMESPACE::position с аргументами  it, m_source . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает PXR_PEGTL_NAMESPACE::position( it, m_source )
```

<a id="sym-759800"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::restart

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 118 · function

```
void PXR_PEGTL_NAMESPACE::internal::memory_input_base::restart(const std::size_t in_byte=0,const std::size_t in_line=1,const std::size_t in_column=1)
```

AST · строки 118–128

```
120 Вызывает assert( in_line != 0 )
121 Вызывает assert( in_column != 0 )
123 Записывает в m_current.data значение m_begin
124 Записывает в m_current.byte значение in_byte
125 Записывает в m_current.line значение in_line
126 Записывает в m_current.column значение in_column
127 Записывает в private_depth значение 0
```

<a id="sym-759801"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::memory_input_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 147 · function

```
PXR_PEGTL_NAMESPACE::internal::memory_input_base::memory_input_base(const internal::iterator & in_begin,const char * in_end,T && in_source)
```

AST · строки 147–152

```
148 Инициализирует — : m_begin( in_begin ), m_current( in_begin.data ), m_end( in_end ), m_source( std::forward< T >( in_source ) )
152 Пустое тело функции.
```

<a id="sym-759802"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::memory_input_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 155 · function

```
PXR_PEGTL_NAMESPACE::internal::memory_input_base::memory_input_base(const char * in_begin,const char * in_end,T && in_source)
```

AST · строки 155–160

```
156 Инициализирует — : m_begin( in_begin ), m_current( in_begin ), m_end( in_end ), m_source( std::forward< T >( in_source ) )
160 Пустое тело функции.
```

<a id="sym-759803"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::memory_input_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 162 · prototype

```
PXR_PEGTL_NAMESPACE::internal::memory_input_base::memory_input_base(const memory_input_base &)
```

Явное объявление · строки 162–162

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759804"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::memory_input_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 163 · prototype

```
PXR_PEGTL_NAMESPACE::internal::memory_input_base::memory_input_base(memory_input_base &&)
```

Явное объявление · строки 163–163

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759805"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::~memory_input_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 165 · prototype

```
PXR_PEGTL_NAMESPACE::internal::memory_input_base::~memory_input_base()
```

Явное объявление · строки 165–165

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-759806"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 167 · prototype

```
memory_input_base & PXR_PEGTL_NAMESPACE::internal::memory_input_base::operator =(const memory_input_base &)
```

Явное объявление · строки 167–167

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759807"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 168 · prototype

```
memory_input_base & PXR_PEGTL_NAMESPACE::internal::memory_input_base::operator =(memory_input_base &&)
```

Явное объявление · строки 168–168

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759808"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::current

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 170 · function

```
const char * PXR_PEGTL_NAMESPACE::internal::memory_input_base::current() const
```

AST · строки 170–173

```
172 Возвращает m_current
```

<a id="sym-759809"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 175 · function

```
const char * PXR_PEGTL_NAMESPACE::internal::memory_input_base::begin() const
```

AST · строки 175–178

```
177 Возвращает m_begin.data
```

<a id="sym-759810"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 180 · function

```
const char * PXR_PEGTL_NAMESPACE::internal::memory_input_base::end(const std::size_t=0) const
```

AST · строки 180–183

```
182 Возвращает m_end
```

<a id="sym-759811"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::byte

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 185 · function

```
std::size_t PXR_PEGTL_NAMESPACE::internal::memory_input_base::byte() const
```

AST · строки 185–188

```
187 Возвращает std::size_t( current() - m_begin.data )
```

<a id="sym-759812"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::bump

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 190 · function

```
void PXR_PEGTL_NAMESPACE::internal::memory_input_base::bump(const std::size_t in_count=1)
```

AST · строки 190–193

```
192 Обновляет m_current операцией += с in_count
```

<a id="sym-759813"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::bump_in_this_line

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 195 · function

```
void PXR_PEGTL_NAMESPACE::internal::memory_input_base::bump_in_this_line(const std::size_t in_count=1)
```

AST · строки 195–198

```
197 Обновляет m_current операцией += с in_count
```

<a id="sym-759814"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::bump_to_next_line

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 200 · function

```
void PXR_PEGTL_NAMESPACE::internal::memory_input_base::bump_to_next_line(const std::size_t in_count=1)
```

AST · строки 200–203

```
202 Обновляет m_current операцией += с in_count
```

<a id="sym-759815"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::position

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 205 · function

```
PXR_PEGTL_NAMESPACE::position PXR_PEGTL_NAMESPACE::internal::memory_input_base::position(const iterator_t it) const
```

AST · строки 205–210

```
207 Объявляет — internal::iterator c( m_begin );
208 Вызывает internal::bump( c, std::size_t( it - m_begin.data ), Eol::ch )
209 Возвращает PXR_PEGTL_NAMESPACE::position( c, m_source )
```

<a id="sym-759816"></a>

## PXR_PEGTL_NAMESPACE::internal::memory_input_base::restart

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 212 · function

```
void PXR_PEGTL_NAMESPACE::internal::memory_input_base::restart()
```

AST · строки 212–216

```
214 Записывает в m_current значение m_begin.data
215 Записывает в private_depth значение 0
```

<a id="sym-759817"></a>

## PXR_PEGTL_NAMESPACE::memory_input::memory_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 247 · function

```
PXR_PEGTL_NAMESPACE::memory_input::memory_input(const char * in_begin,const std::size_t in_size,T && in_source)
```

AST · строки 247–249

```
248 Инициализирует — : memory_input( in_begin, in_begin + in_size, std::forward< T >( in_source ) )
249 Пустое тело функции.
```

<a id="sym-759818"></a>

## PXR_PEGTL_NAMESPACE::memory_input::memory_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 252 · function

```
PXR_PEGTL_NAMESPACE::memory_input::memory_input(const std::string & in_string,T && in_source)
```

AST · строки 252–254

```
253 Инициализирует — : memory_input( in_string.data(), in_string.size(), std::forward< T >( in_source ) )
254 Пустое тело функции.
```

<a id="sym-759819"></a>

## PXR_PEGTL_NAMESPACE::memory_input::memory_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 257 · function

```
PXR_PEGTL_NAMESPACE::memory_input::memory_input(const std::string_view in_string,T && in_source)
```

AST · строки 257–259

```
258 Инициализирует — : memory_input( in_string.data(), in_string.size(), std::forward< T >( in_source ) )
259 Пустое тело функции.
```

<a id="sym-759820"></a>

## PXR_PEGTL_NAMESPACE::memory_input::memory_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 262 · prototype

```
PXR_PEGTL_NAMESPACE::memory_input::memory_input(std::string &&,T &&)
```

Явное объявление · строки 262–262

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759821"></a>

## PXR_PEGTL_NAMESPACE::memory_input::memory_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 265 · function

```
PXR_PEGTL_NAMESPACE::memory_input::memory_input(const char * in_begin,T && in_source)
```

AST · строки 265–267

```
266 Инициализирует — : memory_input( in_begin, std::strlen( in_begin ), std::forward< T >( in_source ) )
267 Пустое тело функции.
```

<a id="sym-759822"></a>

## PXR_PEGTL_NAMESPACE::memory_input::memory_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 270 · function

```
PXR_PEGTL_NAMESPACE::memory_input::memory_input(const char * in_begin,const char * in_end,T && in_source,const std::size_t in_byte,const std::size_t in_line,const std::size_t in_column)
```

AST · строки 270–272

```
271 Инициализирует — : memory_input( { in_begin, in_byte, in_line, in_column }, in_end, std::forward< T >( in_source ) )
272 Пустое тело функции.
```

<a id="sym-759823"></a>

## PXR_PEGTL_NAMESPACE::memory_input::memory_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 274 · prototype

```
PXR_PEGTL_NAMESPACE::memory_input::memory_input(const memory_input &)
```

Явное объявление · строки 274–274

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759824"></a>

## PXR_PEGTL_NAMESPACE::memory_input::memory_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 275 · prototype

```
PXR_PEGTL_NAMESPACE::memory_input::memory_input(memory_input &&)
```

Явное объявление · строки 275–275

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759825"></a>

## PXR_PEGTL_NAMESPACE::memory_input::~memory_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 277 · prototype

```
PXR_PEGTL_NAMESPACE::memory_input::~memory_input()
```

Явное объявление · строки 277–277

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-759826"></a>

## PXR_PEGTL_NAMESPACE::memory_input::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 279 · prototype

```
memory_input & PXR_PEGTL_NAMESPACE::memory_input::operator =(const memory_input &)
```

Явное объявление · строки 279–279

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759827"></a>

## PXR_PEGTL_NAMESPACE::memory_input::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 280 · prototype

```
memory_input & PXR_PEGTL_NAMESPACE::memory_input::operator =(memory_input &&)
```

Явное объявление · строки 280–280

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759828"></a>

## PXR_PEGTL_NAMESPACE::memory_input::source

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 282 · function

```
const Source & PXR_PEGTL_NAMESPACE::memory_input::source() const
```

Границы Ctags · строки 282–285

```
284 Возвращает this->m_source
```

<a id="sym-759829"></a>

## PXR_PEGTL_NAMESPACE::memory_input::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 287 · function

```
bool PXR_PEGTL_NAMESPACE::memory_input::empty() const
```

AST · строки 287–290

```
289 Возвращает this->current() == this->end()
```

<a id="sym-759830"></a>

## PXR_PEGTL_NAMESPACE::memory_input::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 292 · function

```
std::size_t PXR_PEGTL_NAMESPACE::memory_input::size(const std::size_t=0) const
```

AST · строки 292–295

```
294 Возвращает std::size_t( this->end() - this->current() )
```

<a id="sym-759831"></a>

## PXR_PEGTL_NAMESPACE::memory_input::peek_char

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 297 · function

```
char PXR_PEGTL_NAMESPACE::memory_input::peek_char(const std::size_t offset=0) const
```

AST · строки 297–300

```
299 Возвращает this->current()[ offset ]
```

<a id="sym-759832"></a>

## PXR_PEGTL_NAMESPACE::memory_input::peek_uint8

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 302 · function

```
std::uint8_t PXR_PEGTL_NAMESPACE::memory_input::peek_uint8(const std::size_t offset=0) const
```

AST · строки 302–305

```
304 Возвращает static_cast< std::uint8_t >( peek_char( offset ) )
```

<a id="sym-759833"></a>

## PXR_PEGTL_NAMESPACE::memory_input::iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 307 · function

```
iterator_t & PXR_PEGTL_NAMESPACE::memory_input::iterator()
```

Границы Ctags · строки 307–310

```
309 Возвращает this->m_current
```

<a id="sym-759834"></a>

## PXR_PEGTL_NAMESPACE::memory_input::iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 312 · function

```
const iterator_t & PXR_PEGTL_NAMESPACE::memory_input::iterator() const
```

Границы Ctags · строки 312–315

```
314 Возвращает this->m_current
```

<a id="sym-759835"></a>

## PXR_PEGTL_NAMESPACE::memory_input::restart

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 320 · function

```
void PXR_PEGTL_NAMESPACE::memory_input::restart(const internal::marker<iterator_t,M> & m)
```

AST · строки 320–323

```
322 Записывает в iterator() значение m.iterator()
```

<a id="sym-759836"></a>

## PXR_PEGTL_NAMESPACE::memory_input::position

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 327 · function

```
PXR_PEGTL_NAMESPACE::position PXR_PEGTL_NAMESPACE::memory_input::position() const
```

AST · строки 327–330

```
329 Возвращает position( iterator() )
```

<a id="sym-759837"></a>

## PXR_PEGTL_NAMESPACE::memory_input::discard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 332 · function

```
void PXR_PEGTL_NAMESPACE::memory_input::discard() const
```

AST · строки 332–332

```
332 Пустое тело функции.
```

<a id="sym-759838"></a>

## PXR_PEGTL_NAMESPACE::memory_input::require

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 334 · function

```
void PXR_PEGTL_NAMESPACE::memory_input::require(const std::size_t) const
```

AST · строки 334–334

```
334 Пустое тело функции.
```

<a id="sym-759839"></a>

## PXR_PEGTL_NAMESPACE::memory_input::mark

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 337 · function

```
internal::marker<iterator_t,M> PXR_PEGTL_NAMESPACE::memory_input::mark()
```

AST · строки 337–340

```
339 Возвращает internal::marker< iterator_t, M >( iterator() )
```

<a id="sym-759840"></a>

## PXR_PEGTL_NAMESPACE::memory_input::at

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 342 · function

```
const char * PXR_PEGTL_NAMESPACE::memory_input::at(const PXR_PEGTL_NAMESPACE::position & p) const
```

AST · строки 342–345

```
344 Возвращает this->begin() + p.byte
```

<a id="sym-759841"></a>

## PXR_PEGTL_NAMESPACE::memory_input::begin_of_line

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 347 · function

```
const char * PXR_PEGTL_NAMESPACE::memory_input::begin_of_line(const PXR_PEGTL_NAMESPACE::position & p) const
```

AST · строки 347–350

```
349 Возвращает at( p ) - ( p.column - 1 )
```

<a id="sym-759842"></a>

## PXR_PEGTL_NAMESPACE::memory_input::end_of_line

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 352 · function

```
const char * PXR_PEGTL_NAMESPACE::memory_input::end_of_line(const PXR_PEGTL_NAMESPACE::position & p) const
```

AST · строки 352–359

```
354 Операция — using input_t = memory_input< tracking_mode::lazy, Eol, const char* >;
355 Объявляет — input_t in( at( p ), this->end(), "" );
356 Операция — using grammar = internal::until< internal::at< internal::eolf > >;
357 Операция — (void)normal< grammar >::match< apply_mode::nothing, rewind_mode::dontcare, nothing, normal >( in )
358 Возвращает in.current()
```

<a id="sym-759843"></a>

## PXR_PEGTL_NAMESPACE::memory_input::line_at

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 361 · function

```
std::string_view PXR_PEGTL_NAMESPACE::memory_input::line_at(const PXR_PEGTL_NAMESPACE::position & p) const
```

AST · строки 361–365

```
363 Объявляет — const char* b = begin_of_line( p );
364 Возвращает std::string_view( b, static_cast< std::size_t >( end_of_line( p ) - b ) )
```

<a id="sym-759844"></a>

## PXR_PEGTL_NAMESPACE::memory_input::private_set_end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 367 · function

```
void PXR_PEGTL_NAMESPACE::memory_input::private_set_end(const char * new_end)
```

Выполняет присваивание this->m_end из new_end. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 367–370

```
369 Записывает в this->m_end значение new_end
```

<a id="sym-759845"></a>

## PXR_PEGTL_NAMESPACE::memory_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/memory_input.hpp, строка 374 · prototype

```
PXR_PEGTL_NAMESPACE::memory_input(Ts &&...)
```

Реализация для этой записи пока не установлена.

<a id="sym-759846"></a>

## PXR_PEGTL_NAMESPACE::internal::mmap_holder::mmap_holder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/mmap_input.hpp, строка 36 · function

```
PXR_PEGTL_NAMESPACE::internal::mmap_holder::mmap_holder(const internal::filesystem::path & path)
```

AST · строки 36–38

```
37 Инициализирует — : data( path )
38 Пустое тело функции.
```

<a id="sym-759847"></a>

## PXR_PEGTL_NAMESPACE::internal::mmap_holder::mmap_holder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/mmap_input.hpp, строка 40 · prototype

```
PXR_PEGTL_NAMESPACE::internal::mmap_holder::mmap_holder(const mmap_holder &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759848"></a>

## PXR_PEGTL_NAMESPACE::internal::mmap_holder::mmap_holder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/mmap_input.hpp, строка 41 · prototype

```
PXR_PEGTL_NAMESPACE::internal::mmap_holder::mmap_holder(mmap_holder &&)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759849"></a>

## PXR_PEGTL_NAMESPACE::internal::mmap_holder::~mmap_holder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/mmap_input.hpp, строка 43 · prototype

```
PXR_PEGTL_NAMESPACE::internal::mmap_holder::~mmap_holder()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-759850"></a>

## PXR_PEGTL_NAMESPACE::internal::mmap_holder::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/mmap_input.hpp, строка 45 · prototype

```
mmap_holder & PXR_PEGTL_NAMESPACE::internal::mmap_holder::operator =(const mmap_holder &)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759851"></a>

## PXR_PEGTL_NAMESPACE::internal::mmap_holder::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/mmap_input.hpp, строка 46 · prototype

```
mmap_holder & PXR_PEGTL_NAMESPACE::internal::mmap_holder::operator =(mmap_holder &&)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759852"></a>

## PXR_PEGTL_NAMESPACE::mmap_input::mmap_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/mmap_input.hpp, строка 56 · function

```
PXR_PEGTL_NAMESPACE::mmap_input::mmap_input(const internal::filesystem::path & path,const std::string & source)
```

AST · строки 56–59

```
57 Инициализирует — : internal::mmap_holder( path ), memory_input< P, Eol >( data.begin(), data.end(), source )
59 Пустое тело функции.
```

<a id="sym-759853"></a>

## PXR_PEGTL_NAMESPACE::mmap_input::mmap_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/mmap_input.hpp, строка 61 · function

```
PXR_PEGTL_NAMESPACE::mmap_input::mmap_input(const internal::filesystem::path & path)
```

AST · строки 61–63

```
62 Инициализирует — : mmap_input( path, internal::path_to_string( path ) )
63 Пустое тело функции.
```

<a id="sym-759854"></a>

## PXR_PEGTL_NAMESPACE::mmap_input::mmap_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/mmap_input.hpp, строка 65 · prototype

```
PXR_PEGTL_NAMESPACE::mmap_input::mmap_input(const mmap_input &)
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759855"></a>

## PXR_PEGTL_NAMESPACE::mmap_input::mmap_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/mmap_input.hpp, строка 66 · prototype

```
PXR_PEGTL_NAMESPACE::mmap_input::mmap_input(mmap_input &&)
```

Явное объявление · строки 66–66

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759856"></a>

## PXR_PEGTL_NAMESPACE::mmap_input::~mmap_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/mmap_input.hpp, строка 68 · prototype

```
PXR_PEGTL_NAMESPACE::mmap_input::~mmap_input()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-759857"></a>

## PXR_PEGTL_NAMESPACE::mmap_input::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/mmap_input.hpp, строка 70 · prototype

```
mmap_input & PXR_PEGTL_NAMESPACE::mmap_input::operator =(const mmap_input &)
```

Явное объявление · строки 70–70

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759858"></a>

## PXR_PEGTL_NAMESPACE::mmap_input::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/mmap_input.hpp, строка 71 · prototype

```
mmap_input & PXR_PEGTL_NAMESPACE::mmap_input::operator =(mmap_input &&)
```

Явное объявление · строки 71–71

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759859"></a>

## PXR_PEGTL_NAMESPACE::mmap_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/mmap_input.hpp, строка 75 · prototype

```
PXR_PEGTL_NAMESPACE::mmap_input(Ts &&...)
```

Реализация для этой записи пока не установлена.

<a id="sym-759860"></a>

## PXR_PEGTL_NAMESPACE::must_if::control::failure

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/must_if.hpp, строка 36 · function

```
void PXR_PEGTL_NAMESPACE::must_if::control::failure(const ParseInput & in,States &&...st)
```

AST · строки 36–44

```
38 Если ( internal::raise_on_failure< Errors, Rule > )
39   Вызывает raise( in, st... )
41 Иначе
42   Вызывает Base< Rule >::failure( in, st... )
```

<a id="sym-759861"></a>

## PXR_PEGTL_NAMESPACE::must_if::control::raise

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/must_if.hpp, строка 47 · function

```
void PXR_PEGTL_NAMESPACE::must_if::control::raise(const ParseInput & in,States &&...st)
```

AST · строки 47–62

```
49 Если ( RequireMessage )
50   Операция — static_assert( Errors::template message< Rule > != nullptr );
52 Если ( Errors::template message< Rule > != nullptr )
53   Объявляет — constexpr const char* p = Errors::template message< Rule >;
54   Выбрасывает исключение — throw parse_error( p, in );
55   Ветка препроцессора — #if defined( _MSC_VER )
56     Операция — ( (void)st, ... )
59 Иначе
60   Вызывает Base< Rule >::raise( in, st... )
```

<a id="sym-759862"></a>

## PXR_PEGTL_NAMESPACE::normal::start

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/normal.hpp, строка 35 · function

```
void PXR_PEGTL_NAMESPACE::normal::start(const ParseInput &,States &&...)
```

AST · строки 35–36

```
36 Пустое тело функции.
```

<a id="sym-759863"></a>

## PXR_PEGTL_NAMESPACE::normal::success

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/normal.hpp, строка 39 · function

```
void PXR_PEGTL_NAMESPACE::normal::success(const ParseInput &,States &&...)
```

AST · строки 39–40

```
40 Пустое тело функции.
```

<a id="sym-759864"></a>

## PXR_PEGTL_NAMESPACE::normal::failure

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/normal.hpp, строка 43 · function

```
void PXR_PEGTL_NAMESPACE::normal::failure(const ParseInput &,States &&...)
```

AST · строки 43–44

```
44 Пустое тело функции.
```

<a id="sym-759865"></a>

## PXR_PEGTL_NAMESPACE::normal::raise

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/normal.hpp, строка 47 · function

```
void PXR_PEGTL_NAMESPACE::normal::raise(const ParseInput & in,States &&...)
```

AST · строки 47–56

```
49 Ветка препроцессора — #if defined( __cpp_exceptions )
50   Выбрасывает исключение — throw parse_error( "parse error matching " + std::string( demangle< Rule >() ), in );
51   Ветка препроцессора — #else
52     Операция — static_assert( internal::dependent_false< Rule >, "exception support required for normal< Rule >::raise()" );
53     Операция — (void)in
54     Вызывает std::terminate()
```

<a id="sym-759866"></a>

## PXR_PEGTL_NAMESPACE::normal::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/normal.hpp, строка 62 · function

```
auto PXR_PEGTL_NAMESPACE::normal::apply(const Iterator & begin,const ParseInput & in,States &&...st)
```

AST · строки 62–67

```
65 Объявляет — const typename ParseInput::action_t action_input( begin, in );
66 Возвращает Action< Rule >::apply( action_input, st... )
```

<a id="sym-759867"></a>

## PXR_PEGTL_NAMESPACE::normal::apply0

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/normal.hpp, строка 72 · function

```
auto PXR_PEGTL_NAMESPACE::normal::apply0(const ParseInput &,States &&...st)
```

AST · строки 72–76

```
75 Возвращает Action< Rule >::apply0( st... )
```

<a id="sym-759868"></a>

## PXR_PEGTL_NAMESPACE::normal::match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/normal.hpp, строка 86 · function

```
bool PXR_PEGTL_NAMESPACE::normal::match(ParseInput & in,States &&...st)
```

AST · строки 86–94

```
88 Если ( internal::has_match< bool, Rule, A, M, Action, Control, ParseInput, States... > )
89   Возвращает Action< Rule >::template match< Rule, A, M, Action, Control >( in, st... )
91 Иначе
92   Возвращает PXR_PEGTL_NAMESPACE::match< Rule, A, M, Action, Control >( in, st... )
```

<a id="sym-759869"></a>

## PXR_PEGTL_NAMESPACE::internal::get_position

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/parse.hpp, строка 21 · function

```
auto PXR_PEGTL_NAMESPACE::internal::get_position(const position & p)
```

AST · строки 21–24

```
23 Возвращает p
```

<a id="sym-759870"></a>

## PXR_PEGTL_NAMESPACE::internal::get_position

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/parse.hpp, строка 27 · function

```
position PXR_PEGTL_NAMESPACE::internal::get_position(const ParseInput & in)
```

Возвращает результат in.position без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает in.position()
```

<a id="sym-759871"></a>

## PXR_PEGTL_NAMESPACE::parse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/parse.hpp, строка 41 · function

```
auto PXR_PEGTL_NAMESPACE::parse(ParseInput && in,States &&...st)
```

AST · строки 41–44

```
43 Возвращает Control< Rule >::template match< A, M, Action, Control >( in, st... )
```

<a id="sym-759872"></a>

## PXR_PEGTL_NAMESPACE::parse_nested

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/parse.hpp, строка 54 · function

```
auto PXR_PEGTL_NAMESPACE::parse_nested(const Outer & o,ParseInput && in,States &&...st)
```

AST · строки 54–68

```
56 Ветка препроцессора — #if defined( __cpp_exceptions )
57   Защищённый блок — try
58     Возвращает parse< Rule, Action, Control, A, M >( in, st... )
60     Обработчик исключения — catch( parse_error& e )
61       Вызывает e.add_position( internal::get_position( o ) )
62       Выбрасывает исключение — throw;
64   Ветка препроцессора — #else
65     Операция — (void)o
66     Возвращает parse< Rule, Action, Control, A, M >( in, st... )
```

<a id="sym-759873"></a>

## PXR_PEGTL_NAMESPACE::internal::parse_error::parse_error

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/parse_error.hpp, строка 30 · function

```
PXR_PEGTL_NAMESPACE::internal::parse_error::parse_error(const char * msg)
```

AST · строки 30–32

```
31 Инициализирует — : m_msg( msg )
32 Пустое тело функции.
```

<a id="sym-759874"></a>

## PXR_PEGTL_NAMESPACE::internal::parse_error::what

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/parse_error.hpp, строка 34 · function

```
const char * PXR_PEGTL_NAMESPACE::internal::parse_error::what() const
```

Возвращает результат m_msg.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает m_msg.c_str()
```

<a id="sym-759875"></a>

## PXR_PEGTL_NAMESPACE::internal::parse_error::message

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/parse_error.hpp, строка 39 · function

```
std::string_view PXR_PEGTL_NAMESPACE::internal::parse_error::message() const
```

AST · строки 39–42

```
41 Возвращает { m_msg.data() + m_prefix, m_msg.size() - m_prefix }
```

<a id="sym-759876"></a>

## PXR_PEGTL_NAMESPACE::internal::parse_error::positions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/parse_error.hpp, строка 44 · function

```
const std::vector<position> & PXR_PEGTL_NAMESPACE::internal::parse_error::positions() const
```

Границы Ctags · строки 44–47

```
46 Возвращает m_positions
```

<a id="sym-759877"></a>

## PXR_PEGTL_NAMESPACE::internal::parse_error::add_position

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/parse_error.hpp, строка 49 · function

```
void PXR_PEGTL_NAMESPACE::internal::parse_error::add_position(position && p)
```

AST · строки 49–55

```
51 Объявляет — const auto prefix = to_string( p );
52 Записывает в m_msg значение prefix + ": " + m_msg
53 Обновляет m_prefix операцией += с prefix.size() + 2
54 Вызывает m_positions.emplace_back( std::move( p ) )
```

<a id="sym-759878"></a>

## PXR_PEGTL_NAMESPACE::parse_error::parse_error

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/parse_error.hpp, строка 67 · function

```
PXR_PEGTL_NAMESPACE::parse_error::parse_error(const char * msg,position p)
```

AST · строки 67–72

```
68 Инициализирует — : std::runtime_error( msg ), m_impl( std::make_shared< internal::parse_error >( msg ) )
71 Вызывает m_impl->add_position( std::move( p ) )
```

<a id="sym-759879"></a>

## PXR_PEGTL_NAMESPACE::parse_error::parse_error

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/parse_error.hpp, строка 74 · function

```
PXR_PEGTL_NAMESPACE::parse_error::parse_error(const std::string & msg,position p)
```

AST · строки 74–76

```
75 Инициализирует — : parse_error( msg.c_str(), std::move( p ) )
76 Пустое тело функции.
```

<a id="sym-759880"></a>

## PXR_PEGTL_NAMESPACE::parse_error::parse_error

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/parse_error.hpp, строка 79 · function

```
PXR_PEGTL_NAMESPACE::parse_error::parse_error(const char * msg,const ParseInput & in)
```

AST · строки 79–81

```
80 Инициализирует — : parse_error( msg, in.position() )
81 Пустое тело функции.
```

<a id="sym-759881"></a>

## PXR_PEGTL_NAMESPACE::parse_error::parse_error

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/parse_error.hpp, строка 84 · function

```
PXR_PEGTL_NAMESPACE::parse_error::parse_error(const std::string & msg,const ParseInput & in)
```

AST · строки 84–86

```
85 Инициализирует — : parse_error( msg, in.position() )
86 Пустое тело функции.
```

<a id="sym-759882"></a>

## PXR_PEGTL_NAMESPACE::parse_error::what

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/parse_error.hpp, строка 88 · function

```
const char * PXR_PEGTL_NAMESPACE::parse_error::what() const
```

Возвращает результат m_impl->what без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает m_impl->what()
```

<a id="sym-759883"></a>

## PXR_PEGTL_NAMESPACE::parse_error::message

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/parse_error.hpp, строка 93 · function

```
std::string_view PXR_PEGTL_NAMESPACE::parse_error::message() const
```

Возвращает результат m_impl->message без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает m_impl->message()
```

<a id="sym-759884"></a>

## PXR_PEGTL_NAMESPACE::parse_error::positions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/parse_error.hpp, строка 98 · function

```
const std::vector<position> & PXR_PEGTL_NAMESPACE::parse_error::positions() const
```

Возвращает результат m_impl->positions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 98–101

```
100 Возвращает m_impl->positions()
```

<a id="sym-759885"></a>

## PXR_PEGTL_NAMESPACE::parse_error::add_position

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/parse_error.hpp, строка 103 · function

```
void PXR_PEGTL_NAMESPACE::parse_error::add_position(position && p)
```

AST · строки 103–109

```
105 Если ( m_impl.use_count() > 1 )
106   Записывает в m_impl значение std::make_shared< internal::parse_error >( *m_impl )
108 Вызывает m_impl->add_position( std::move( p ) )
```

<a id="sym-759886"></a>

## PXR_PEGTL_NAMESPACE::parse_error::add_position

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/parse_error.hpp, строка 111 · function

```
void PXR_PEGTL_NAMESPACE::parse_error::add_position(const position & p)
```

AST · строки 111–114

```
113 Вызывает add_position( position( p ) )
```

<a id="sym-759887"></a>

## PXR_PEGTL_NAMESPACE::position::position

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/position.hpp, строка 21 · prototype

```
PXR_PEGTL_NAMESPACE::position::position()
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759888"></a>

## PXR_PEGTL_NAMESPACE::position::position

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/position.hpp, строка 27 · function

```
PXR_PEGTL_NAMESPACE::position::position(position && p)
```

AST · строки 27–32

```
28 Инициализирует — : byte( p.byte ), line( p.line ), column( p.column ), source( std::move( p.source ) )
32 Пустое тело функции.
```

<a id="sym-759889"></a>

## PXR_PEGTL_NAMESPACE::position::position

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/position.hpp, строка 37 · prototype

```
PXR_PEGTL_NAMESPACE::position::position(const position &)
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-759890"></a>

## PXR_PEGTL_NAMESPACE::position::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/position.hpp, строка 39 · function

```
position & PXR_PEGTL_NAMESPACE::position::operator =(position && p)
```

Границы Ctags · строки 39–46

```
41 Записывает в byte значение p.byte
42 Записывает в line значение p.line
43 Записывает в column значение p.column
44 Записывает в source значение std::move( p.source )
45 Возвращает *this
```

<a id="sym-759891"></a>

## PXR_PEGTL_NAMESPACE::position::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/position.hpp, строка 48 · prototype

```
position & PXR_PEGTL_NAMESPACE::position::operator =(const position &)
```

Явное объявление · строки 48–48

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-759892"></a>

## PXR_PEGTL_NAMESPACE::position::position

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/position.hpp, строка 51 · function

```
PXR_PEGTL_NAMESPACE::position::position(const internal::iterator & in_iter,T && in_source)
```

AST · строки 51–56

```
52 Инициализирует — : byte( in_iter.byte ), line( in_iter.line ), column( in_iter.column ), source( std::forward< T >( in_source ) )
56 Пустое тело функции.
```

<a id="sym-759893"></a>

## PXR_PEGTL_NAMESPACE::position::position

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/position.hpp, строка 59 · function

```
PXR_PEGTL_NAMESPACE::position::position(const std::size_t in_byte,const std::size_t in_line,const std::size_t in_column,T && in_source)
```

AST · строки 59–64

```
60 Инициализирует — : byte( in_byte ), line( in_line ), column( in_column ), source( in_source )
64 Пустое тело функции.
```

<a id="sym-759894"></a>

## PXR_PEGTL_NAMESPACE::position::~position

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/position.hpp, строка 66 · prototype

```
PXR_PEGTL_NAMESPACE::position::~position()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-759895"></a>

## PXR_PEGTL_NAMESPACE::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/position.hpp, строка 74 · function

```
bool PXR_PEGTL_NAMESPACE::operator ==(const position & lhs,const position & rhs)
```

AST · строки 74–77

```
76 Возвращает ( lhs.byte == rhs.byte ) && ( lhs.source == rhs.source )
```

<a id="sym-759896"></a>

## PXR_PEGTL_NAMESPACE::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/position.hpp, строка 79 · function

```
bool PXR_PEGTL_NAMESPACE::operator !=(const position & lhs,const position & rhs)
```

AST · строки 79–82

```
81 Возвращает !( lhs == rhs )
```

<a id="sym-759897"></a>

## PXR_PEGTL_NAMESPACE::operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/position.hpp, строка 84 · function

```
std::ostream & PXR_PEGTL_NAMESPACE::operator <<(std::ostream & os,const position & p)
```

Границы Ctags · строки 84–87

```
86 Возвращает os << p.source << ':' << p.line << ':' << p.column
```

<a id="sym-759898"></a>

## PXR_PEGTL_NAMESPACE::to_string

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/position.hpp, строка 89 · function

```
std::string PXR_PEGTL_NAMESPACE::to_string(const position & p)
```

AST · строки 89–94

```
91 Объявляет — std::ostringstream oss;
92 Операция — oss << p
93 Возвращает std::move( oss ).str()
```

<a id="sym-759899"></a>

## PXR_PEGTL_NAMESPACE::read_input::read_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/read_input.hpp, строка 24 · function

```
PXR_PEGTL_NAMESPACE::read_input::read_input(const internal::filesystem::path & path,const std::string & source)
```

AST · строки 24–26

```
25 Инициализирует — : string_input< P, Eol >( internal::file_reader( path ).read(), source )
26 Пустое тело функции.
```

<a id="sym-759900"></a>

## PXR_PEGTL_NAMESPACE::read_input::read_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/read_input.hpp, строка 28 · function

```
PXR_PEGTL_NAMESPACE::read_input::read_input(const internal::filesystem::path & path)
```

AST · строки 28–30

```
29 Инициализирует — : read_input( path, internal::path_to_string( path ) )
30 Пустое тело функции.
```

<a id="sym-759901"></a>

## PXR_PEGTL_NAMESPACE::read_input::read_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/read_input.hpp, строка 32 · function

```
PXR_PEGTL_NAMESPACE::read_input::read_input(FILE * file,const internal::filesystem::path & path,const std::string & source)
```

AST · строки 32–34

```
33 Инициализирует — : string_input< P, Eol >( internal::file_reader( file, path ).read(), source )
34 Пустое тело функции.
```

<a id="sym-759902"></a>

## PXR_PEGTL_NAMESPACE::read_input::read_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/read_input.hpp, строка 36 · function

```
PXR_PEGTL_NAMESPACE::read_input::read_input(FILE * file,const internal::filesystem::path & path)
```

AST · строки 36–38

```
37 Инициализирует — : read_input( file, path, internal::path_to_string( path ) )
38 Пустое тело функции.
```

<a id="sym-759903"></a>

## PXR_PEGTL_NAMESPACE::read_input::read_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/read_input.hpp, строка 40 · prototype

```
PXR_PEGTL_NAMESPACE::read_input::read_input(const read_input &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759904"></a>

## PXR_PEGTL_NAMESPACE::read_input::read_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/read_input.hpp, строка 41 · prototype

```
PXR_PEGTL_NAMESPACE::read_input::read_input(read_input &&)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759905"></a>

## PXR_PEGTL_NAMESPACE::read_input::~read_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/read_input.hpp, строка 43 · prototype

```
PXR_PEGTL_NAMESPACE::read_input::~read_input()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-759906"></a>

## PXR_PEGTL_NAMESPACE::read_input::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/read_input.hpp, строка 45 · prototype

```
read_input & PXR_PEGTL_NAMESPACE::read_input::operator =(const read_input &)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759907"></a>

## PXR_PEGTL_NAMESPACE::read_input::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/read_input.hpp, строка 46 · prototype

```
read_input & PXR_PEGTL_NAMESPACE::read_input::operator =(read_input &&)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759908"></a>

## PXR_PEGTL_NAMESPACE::read_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/read_input.hpp, строка 50 · prototype

```
PXR_PEGTL_NAMESPACE::read_input(Ts &&...)
```

Реализация для этой записи пока не установлена.

<a id="sym-759909"></a>

## PXR_PEGTL_NAMESPACE::internal::string_holder::string_holder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/string_input.hpp, строка 24 · function

```
PXR_PEGTL_NAMESPACE::internal::string_holder::string_holder(T && in_data)
```

AST · строки 24–26

```
25 Инициализирует — : data( std::forward< T >( in_data ) )
26 Пустое тело функции.
```

<a id="sym-759910"></a>

## PXR_PEGTL_NAMESPACE::internal::string_holder::string_holder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/string_input.hpp, строка 28 · prototype

```
PXR_PEGTL_NAMESPACE::internal::string_holder::string_holder(const string_holder &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759911"></a>

## PXR_PEGTL_NAMESPACE::internal::string_holder::string_holder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/string_input.hpp, строка 29 · prototype

```
PXR_PEGTL_NAMESPACE::internal::string_holder::string_holder(string_holder &&)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759912"></a>

## PXR_PEGTL_NAMESPACE::internal::string_holder::~string_holder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/string_input.hpp, строка 31 · prototype

```
PXR_PEGTL_NAMESPACE::internal::string_holder::~string_holder()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-759913"></a>

## PXR_PEGTL_NAMESPACE::internal::string_holder::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/string_input.hpp, строка 33 · prototype

```
string_holder & PXR_PEGTL_NAMESPACE::internal::string_holder::operator =(const string_holder &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759914"></a>

## PXR_PEGTL_NAMESPACE::internal::string_holder::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/string_input.hpp, строка 34 · prototype

```
string_holder & PXR_PEGTL_NAMESPACE::internal::string_holder::operator =(string_holder &&)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759915"></a>

## PXR_PEGTL_NAMESPACE::string_input::string_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/string_input.hpp, строка 45 · function

```
PXR_PEGTL_NAMESPACE::string_input::string_input(V && in_data,T && in_source,Ts &&...ts)
```

AST · строки 45–48

```
46 Инициализирует — : internal::string_holder( std::forward< V >( in_data ) ), memory_input< P, Eol, Source >( data.data(), data.size(), std::forward< T >( in_source ), std::forward< Ts >( ts )... )
48 Пустое тело функции.
```

<a id="sym-759916"></a>

## PXR_PEGTL_NAMESPACE::string_input::string_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/string_input.hpp, строка 50 · prototype

```
PXR_PEGTL_NAMESPACE::string_input::string_input(const string_input &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759917"></a>

## PXR_PEGTL_NAMESPACE::string_input::string_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/string_input.hpp, строка 51 · prototype

```
PXR_PEGTL_NAMESPACE::string_input::string_input(string_input &&)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759918"></a>

## PXR_PEGTL_NAMESPACE::string_input::~string_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/string_input.hpp, строка 53 · prototype

```
PXR_PEGTL_NAMESPACE::string_input::~string_input()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-759919"></a>

## PXR_PEGTL_NAMESPACE::string_input::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/string_input.hpp, строка 55 · prototype

```
string_input & PXR_PEGTL_NAMESPACE::string_input::operator =(const string_input &)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759920"></a>

## PXR_PEGTL_NAMESPACE::string_input::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/string_input.hpp, строка 56 · prototype

```
string_input & PXR_PEGTL_NAMESPACE::string_input::operator =(string_input &&)
```

Явное объявление · строки 56–56

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759921"></a>

## PXR_PEGTL_NAMESPACE::string_input

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/string_input.hpp, строка 60 · prototype

```
PXR_PEGTL_NAMESPACE::string_input(Ts &&...)
```

Реализация для этой записи пока не установлена.

<a id="sym-759922"></a>

## PXR_PEGTL_NAMESPACE::internal::visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/visit.hpp, строка 59 · function

```
void PXR_PEGTL_NAMESPACE::internal::visit(type_list<Rules...>,Args &&...args)
```

AST · строки 59–62

```
61 Операция — ( Func< Rules >::visit( args... ), ... )
```

<a id="sym-759923"></a>

## PXR_PEGTL_NAMESPACE::visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/pegtl/pegtl/visit.hpp, строка 73 · function

```
void PXR_PEGTL_NAMESPACE::visit(Args &&...args)
```

AST · строки 73–76

```
75 Вызывает internal::visit< Func >( rule_list_t< Rule >(), args... )
```

<a id="sym-759924"></a>

## Plug_InterfaceFactory::Base::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/interfaceFactory.h, строка 22 · prototype

```
void * Plug_InterfaceFactory::Base::New()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-759925"></a>

## Plug_InterfaceFactory::SingletonFactory::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/interfaceFactory.h, строка 28 · function

```
void * Plug_InterfaceFactory::SingletonFactory::New()
```

AST · строки 28–34

```
30 Операция — static_assert(std::is_abstract<Interface>::value, "Interface type must be abstract.");
32 Объявляет — static Implementation impl;
33 Возвращает static_cast<Interface*>(&impl)
```

<a id="sym-759926"></a>

## TF_DECLARE_WEAK_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/notice.h, строка 17 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_WEAK_PTRS(PlugPlugin)
```

[Одноимённые определения макроса](macros.md#macro-1867)

<a id="sym-759927"></a>

## PlugNotice::Base::~Base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/notice.h, строка 28 · prototype

```
PLUG_API PlugNotice::Base::~Base()
```

Реализация для этой записи пока не установлена.

<a id="sym-759928"></a>

## PlugNotice::DidRegisterPlugins::DidRegisterPlugins

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/notice.h, строка 36 · prototype

```
PlugNotice::DidRegisterPlugins::DidRegisterPlugins(const PlugPluginPtrVector & newPlugins)
```

Реализация для этой записи пока не установлена.

<a id="sym-759929"></a>

## PlugNotice::DidRegisterPlugins::~DidRegisterPlugins

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/notice.h, строка 37 · prototype

```
PLUG_API PlugNotice::DidRegisterPlugins::~DidRegisterPlugins()
```

Реализация для этой записи пока не установлена.

<a id="sym-759930"></a>

## PlugNotice::DidRegisterPlugins::GetNewPlugins

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/notice.h, строка 39 · function

```
const PlugPluginPtrVector & PlugNotice::DidRegisterPlugins::GetNewPlugins() const
```

Границы Ctags · строки 39–40

```
40 Возвращает _plugins
```

<a id="sym-759931"></a>

## PlugNotice::PlugNotice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/notice.h, строка 47 · prototype

```
PlugNotice::PlugNotice()
```

Реализация для этой записи пока не установлена.

<a id="sym-759932"></a>

## TF_DECLARE_WEAK_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 24 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_WEAK_PTRS(PlugPlugin)
```

[Одноимённые определения макроса](macros.md#macro-1867)

<a id="sym-759933"></a>

## PlugPlugin::~PlugPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 42 · prototype

```
PLUG_API PlugPlugin::~PlugPlugin()
```

Реализация для этой записи пока не установлена.

<a id="sym-759934"></a>

## PlugPlugin::Load

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 46 · prototype

```
PLUG_API bool PlugPlugin::Load()
```

Комментарий исходника

```
Loads the plugin.
This is a noop if the plugin is already loaded.
```

<a id="sym-759935"></a>

## PlugPlugin::IsLoaded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 50 · prototype

```
PLUG_API bool PlugPlugin::IsLoaded() const
```

Комментарий исходника

```
Returns \c true if the plugin is currently loaded.  Resource
plugins always report as loaded.
```

<a id="sym-759936"></a>

## PlugPlugin::IsPythonModule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 54 · prototype

```
PLUG_API bool PlugPlugin::IsPythonModule() const
```

Комментарий исходника

```
Returns \c true if the plugin is a python module.
```

<a id="sym-759937"></a>

## PlugPlugin::IsResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 58 · prototype

```
PLUG_API bool PlugPlugin::IsResource() const
```

Комментарий исходника

```
Returns \c true if the plugin is resource-only.
```

<a id="sym-759938"></a>

## PlugPlugin::GetMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 61 · prototype

```
PLUG_API JsObject PlugPlugin::GetMetadata()
```

Комментарий исходника

```
Returns the dictionary containing meta-data for the plugin.
```

<a id="sym-759939"></a>

## PlugPlugin::GetMetadataForType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 64 · prototype

```
PLUG_API JsObject PlugPlugin::GetMetadataForType(const TfType & type)
```

Комментарий исходника

```
Returns the metadata sub-dictionary for a particular type.
```

<a id="sym-759940"></a>

## PlugPlugin::GetDependencies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 67 · prototype

```
PLUG_API JsObject PlugPlugin::GetDependencies()
```

Комментарий исходника

```
Returns the dictionary containing the dependencies for the plugin.
```

<a id="sym-759941"></a>

## PlugPlugin::DeclaresType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 72 · prototype

```
PLUG_API bool PlugPlugin::DeclaresType(const TfType & type,bool includeSubclasses=false) const
```

Комментарий исходника

```
Returns true if \p type is declared by this plugin.
If \p includeSubclasses is specified, also returns true if any
subclasses of \p type have been declared.
```

<a id="sym-759942"></a>

## PlugPlugin::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 75 · function

```
std::string const & PlugPlugin::GetName() const
```

Границы Ctags · строки 75–77

```
76 Возвращает _name
```

<a id="sym-759943"></a>

## PlugPlugin::GetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 80 · function

```
std::string const & PlugPlugin::GetPath() const
```

Границы Ctags · строки 80–82

```
81 Возвращает _path
```

<a id="sym-759944"></a>

## PlugPlugin::GetResourcePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 85 · function

```
std::string const & PlugPlugin::GetResourcePath() const
```

Границы Ctags · строки 85–87

```
86 Возвращает _resourcePath
```

<a id="sym-759945"></a>

## PlugPlugin::MakeResourcePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 91 · prototype

```
PLUG_API std::string PlugPlugin::MakeResourcePath(const std::string & path) const
```

Комментарий исходника

```
Build a plugin resource path by returning a given absolute path or
combining the plugin's resource path with a given relative path.
```

<a id="sym-759946"></a>

## PlugPlugin::FindPluginResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 97 · prototype

```
PLUG_API std::string PlugPlugin::FindPluginResource(const std::string & path,bool verify=true) const
```

Комментарий исходника

```
Find a plugin resource by absolute or relative path optionally
verifying that file exists.  If verification fails an empty path
is returned.  Relative paths are relative to the plugin's resource
path.
```

<a id="sym-759947"></a>

## PlugPlugin::PlugPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 108 · prototype

```
PLUG_LOCAL PlugPlugin::PlugPlugin(const std::string & path,const std::string & name,const std::string & resourcePath,const JsObject & plugInfo,_Type type)
```

Реализация для этой записи пока не установлена.

<a id="sym-759948"></a>

## PlugPlugin::_GetPluginForType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 115 · prototype

```
PLUG_LOCAL PlugPluginPtr PlugPlugin::_GetPluginForType(const TfType & type)
```

Реализация для этой записи пока не установлена.

<a id="sym-759949"></a>

## PlugPlugin::_RegisterAllPlugins

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 118 · prototype

```
PLUG_LOCAL void PlugPlugin::_RegisterAllPlugins()
```

Реализация для этой записи пока не установлена.

<a id="sym-759950"></a>

## PlugPlugin::_GetPluginWithName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 120 · prototype

```
PLUG_LOCAL PlugPluginPtr PlugPlugin::_GetPluginWithName(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-759951"></a>

## PlugPlugin::_GetAllPlugins

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 122 · prototype

```
PLUG_LOCAL PlugPluginPtrVector PlugPlugin::_GetAllPlugins()
```

Реализация для этой записи пока не установлена.

<a id="sym-759952"></a>

## PlugPlugin::_NewPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 127 · prototype

```
PLUG_LOCAL std::pair<PlugPluginPtr,bool> PlugPlugin::_NewPlugin(const Plug_RegistrationMetadata & metadata,_Type pluginType,const std::string & pluginCreationPath,PluginMap * allPluginsByNamePtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-759953"></a>

## PlugPlugin::_NewDynamicLibraryPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 134 · prototype

```
PLUG_LOCAL std::pair<PlugPluginPtr,bool> PlugPlugin::_NewDynamicLibraryPlugin(const Plug_RegistrationMetadata & metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-759954"></a>

## PlugPlugin::_NewPythonModulePlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 139 · prototype

```
PLUG_LOCAL std::pair<PlugPluginPtr,bool> PlugPlugin::_NewPythonModulePlugin(const Plug_RegistrationMetadata & metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-759955"></a>

## PlugPlugin::_NewResourcePlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 144 · prototype

```
PLUG_LOCAL std::pair<PlugPluginPtr,bool> PlugPlugin::_NewResourcePlugin(const Plug_RegistrationMetadata & metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-759956"></a>

## PlugPlugin::_Load

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 147 · prototype

```
PLUG_LOCAL bool PlugPlugin::_Load()
```

Реализация для этой записи пока не установлена.

<a id="sym-759957"></a>

## PlugPlugin::_DeclareAliases

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 150 · prototype

```
PLUG_LOCAL void PlugPlugin::_DeclareAliases(TfType t,const JsObject & metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-759958"></a>

## PlugPlugin::_DeclareTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 152 · prototype

```
PLUG_LOCAL void PlugPlugin::_DeclareTypes()
```

Реализация для этой записи пока не установлена.

<a id="sym-759959"></a>

## PlugPlugin::_DeclareType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 154 · prototype

```
PLUG_LOCAL void PlugPlugin::_DeclareType(const std::string & name,const JsObject & dict)
```

Реализация для этой записи пока не установлена.

<a id="sym-759960"></a>

## PlugPlugin::_DefineType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 156 · prototype

```
PLUG_LOCAL void PlugPlugin::_DefineType(TfType t)
```

Реализация для этой записи пока не установлена.

<a id="sym-759961"></a>

## PlugPlugin::_LoadWithDependents

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 160 · prototype

```
PLUG_LOCAL bool PlugPlugin::_LoadWithDependents(_SeenPlugins * seenPlugins)
```

Реализация для этой записи пока не установлена.

<a id="sym-759962"></a>

## PlugPlugin::_UpdatePluginMaps

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 163 · prototype

```
PLUG_LOCAL void PlugPlugin::_UpdatePluginMaps(const TfType & baseType)
```

Реализация для этой записи пока не установлена.

<a id="sym-759963"></a>

## PlugPlugin::_GetPluginTypeDisplayName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 166 · prototype

```
PLUG_LOCAL char const * PlugPlugin::_GetPluginTypeDisplayName(_Type type)
```

Реализация для этой записи пока не установлена.

<a id="sym-759964"></a>

## PlugFindPluginResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/plugin.h, строка 186 · prototype

```
PLUG_API std::string PlugFindPluginResource(const PlugPluginPtr & plugin,const std::string & path,bool verify=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-759965"></a>

## TF_DECLARE_WEAK_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/registry.h, строка 29 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_WEAK_PTRS(PlugPlugin)
```

[Одноимённые определения макроса](macros.md#macro-1867)

<a id="sym-759966"></a>

## PlugRegistry::PlugRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/registry.h, строка 320 · prototype

```
PlugRegistry::PlugRegistry(PlugRegistry const &)
```

Явное объявление · строки 320–320

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-759967"></a>

## PlugRegistry::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/registry.h, строка 321 · prototype

```
PlugRegistry & PlugRegistry::operator =(PlugRegistry const &)
```

Явное объявление · строки 321–321

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-759968"></a>

## PlugRegistry::GetInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/registry.h, строка 328 · prototype

```
PLUG_API PlugRegistry & PlugRegistry::GetInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-759969"></a>

## PlugRegistry::RegisterPlugins

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/registry.h, строка 333 · prototype

```
PLUG_API PlugPluginPtrVector PlugRegistry::RegisterPlugins(const std::string & pathToPlugInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-759970"></a>

## PlugRegistry::RegisterPlugins

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/registry.h, строка 339 · prototype

```
PLUG_API PlugPluginPtrVector PlugRegistry::RegisterPlugins(const std::vector<std::string> & pathsToPlugInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-759971"></a>

## PlugRegistry::FindTypeByName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/registry.h, строка 350 · prototype

```
PLUG_API TfType PlugRegistry::FindTypeByName(std::string const & typeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-759972"></a>

## PlugRegistry::FindDerivedTypeByName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/registry.h, строка 363 · prototype

```
PLUG_API TfType PlugRegistry::FindDerivedTypeByName(TfType base,std::string const & typeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-759973"></a>

## PlugRegistry::FindDerivedTypeByName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/registry.h, строка 376 · function

```
TfType PlugRegistry::FindDerivedTypeByName(std::string const & typeName)
```

AST · строки 376–378

```
377 Возвращает FindDerivedTypeByName(TfType::Find<Base>(), typeName)
```

<a id="sym-759974"></a>

## PlugRegistry::GetDirectlyDerivedTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/registry.h, строка 386 · prototype

```
PLUG_API std::vector<TfType> PlugRegistry::GetDirectlyDerivedTypes(TfType base)
```

Реализация для этой записи пока не установлена.

<a id="sym-759975"></a>

## PlugRegistry::GetAllDerivedTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/registry.h, строка 396 · prototype

```
PLUG_API void PlugRegistry::GetAllDerivedTypes(TfType base,std::set<TfType> * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-759976"></a>

## PlugRegistry::GetAllDerivedTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/registry.h, строка 406 · function

```
void PlugRegistry::GetAllDerivedTypes(std::set<TfType> * result)
```

AST · строки 406–408

```
407 Возвращает GetAllDerivedTypes(TfType::Find<Base>(), result)
```

<a id="sym-759977"></a>

## PlugRegistry::GetPluginForType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/registry.h, строка 413 · prototype

```
PLUG_API PlugPluginPtr PlugRegistry::GetPluginForType(TfType t) const
```

Реализация для этой записи пока не установлена.

<a id="sym-759978"></a>

## PlugRegistry::DemandPluginForType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/registry.h, строка 423 · prototype

```
PLUG_API PlugPluginPtr PlugRegistry::DemandPluginForType(TfType t) const
```

Реализация для этой записи пока не установлена.

<a id="sym-759979"></a>

## PlugRegistry::GetAllPlugins

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/registry.h, строка 428 · prototype

```
PLUG_API PlugPluginPtrVector PlugRegistry::GetAllPlugins() const
```

Реализация для этой записи пока не установлена.

<a id="sym-759980"></a>

## PlugRegistry::GetPluginWithName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/registry.h, строка 434 · prototype

```
PLUG_API PlugPluginPtr PlugRegistry::GetPluginWithName(const std::string & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-759981"></a>

## PlugRegistry::GetStringFromPluginMetaData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/registry.h, строка 439 · prototype

```
PLUG_API std::string PlugRegistry::GetStringFromPluginMetaData(TfType type,const std::string & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-759982"></a>

## PlugRegistry::GetDataFromPluginMetaData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/registry.h, строка 445 · prototype

```
PLUG_API JsValue PlugRegistry::GetDataFromPluginMetaData(TfType type,const std::string & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-759983"></a>

## PlugRegistry::PlugRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/registry.h, строка 451 · prototype

```
PLUG_LOCAL PlugRegistry::PlugRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-759984"></a>

## PlugRegistry::_RegisterPlugins

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/registry.h, строка 458 · prototype

```
PLUG_LOCAL PlugPluginPtrVector PlugRegistry::_RegisterPlugins(const std::vector<std::string> & pathsToPlugInfo,bool pathsAreOrdered)
```

Реализация для этой записи пока не установлена.

<a id="sym-759985"></a>

## PlugRegistry::_RegisterPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/registry.h, строка 463 · prototype

```
PLUG_LOCAL void PlugRegistry::_RegisterPlugin(const Plug_RegistrationMetadata &,ConcurrentVector * newPlugins)
```

Реализация для этой записи пока не установлена.

<a id="sym-759986"></a>

## PlugRegistry::_InsertRegisteredPluginPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/registry.h, строка 466 · prototype

```
PLUG_LOCAL bool PlugRegistry::_InsertRegisteredPluginPath(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-759987"></a>

## Plug_StaticInterfaceBase::IsInitialized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/staticInterface.h, строка 27 · function

```
bool Plug_StaticInterfaceBase::IsInitialized() const
```

AST · строки 27–30

```
29 Возвращает _initialized
```

<a id="sym-759988"></a>

## Plug_StaticInterfaceBase::_LoadAndInstantiate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/staticInterface.h, строка 38 · prototype

```
PLUG_API void Plug_StaticInterfaceBase::_LoadAndInstantiate(const std::type_info & type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-759989"></a>

## PlugStaticInterface::operator UnspecifiedBoolType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/staticInterface.h, строка 154 · function

```
PlugStaticInterface::operator UnspecifiedBoolType() const
```

Границы Ctags · строки 154–157

```
156 Возвращает _GetPtr() ? &This::_ptr : nullptr
```

<a id="sym-759990"></a>

## PlugStaticInterface::operator !

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/staticInterface.h, строка 161 · function

```
bool PlugStaticInterface::operator !() const
```

AST · строки 161–164

```
163 Возвращает !*this
```

<a id="sym-759991"></a>

## PlugStaticInterface::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/staticInterface.h, строка 168 · function

```
Interface * PlugStaticInterface::Get() const
```

Возвращает результат _GetPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает _GetPtr()
```

<a id="sym-759992"></a>

## PlugStaticInterface::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/staticInterface.h, строка 175 · function

```
Interface * PlugStaticInterface::operator ->() const
```

Возвращает результат _GetPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает _GetPtr()
```

<a id="sym-759993"></a>

## PlugStaticInterface::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/staticInterface.h, строка 183 · function

```
Interface & PlugStaticInterface::operator *() const
```

Границы Ctags · строки 183–186

```
185 Возвращает *_GetPtr()
```

<a id="sym-759994"></a>

## PlugStaticInterface::_GetPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/plug/staticInterface.h, строка 189 · function

```
Interface * PlugStaticInterface::_GetPtr() const
```

AST · строки 189–198

```
191 Если (!_initialized)
192   Вызывает _LoadAndInstantiate(typeid(Interface))
197 Возвращает static_cast<Interface*>(_ptr)
```

<a id="sym-759995"></a>

## TfAnyUniquePtr::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyUniquePtr.h, строка 30 · function

```
TfAnyUniquePtr TfAnyUniquePtr::New()
```

AST · строки 30–33

```
31 Операция — static_assert(!std::is_array<T>::value, "Array types not supported");
32 Возвращает TfAnyUniquePtr(new T())
```

<a id="sym-759996"></a>

## TfAnyUniquePtr::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyUniquePtr.h, строка 36 · function

```
TfAnyUniquePtr TfAnyUniquePtr::New(T const & v)
```

AST · строки 36–39

```
37 Операция — static_assert(!std::is_array<T>::value, "Array types not supported");
38 Возвращает TfAnyUniquePtr(new T(v))
```

<a id="sym-759997"></a>

## TfAnyUniquePtr::TfAnyUniquePtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyUniquePtr.h, строка 41 · function

```
TfAnyUniquePtr::TfAnyUniquePtr(TfAnyUniquePtr && other)
```

AST · строки 41–49

```
42 Инициализирует — : _ptr(other._ptr) , _delete(other._delete)
45 Записывает в other._ptr значение nullptr
```

<a id="sym-759998"></a>

## TfAnyUniquePtr::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyUniquePtr.h, строка 51 · function

```
TfAnyUniquePtr & TfAnyUniquePtr::operator =(TfAnyUniquePtr && other)
```

Границы Ctags · строки 51–59

```
52 Если (this != &other)
53   Вызывает _delete(_ptr)
54   Записывает в _ptr значение other._ptr
55   Записывает в _delete значение other._delete
56   Записывает в other._ptr значение nullptr
58 Возвращает *this
```

<a id="sym-759999"></a>

## TfAnyUniquePtr::TfAnyUniquePtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyUniquePtr.h, строка 61 · prototype

```
TfAnyUniquePtr::TfAnyUniquePtr(TfAnyUniquePtr const &)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-760000"></a>

## TfAnyUniquePtr::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyUniquePtr.h, строка 62 · prototype

```
TfAnyUniquePtr & TfAnyUniquePtr::operator =(TfAnyUniquePtr const &)
```

Явное объявление · строки 62–62

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

