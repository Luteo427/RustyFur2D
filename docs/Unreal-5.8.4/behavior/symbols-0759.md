# Записи 758001–759000

[По модулям](README.md) · [Предыдущий том](symbols-0758.md) · [Следующий том](symbols-0760.md)

<a id="sym-758001"></a>

## GfQuatf::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 153 · function

```
GfQuatf GfQuatf::operator -() const
```

AST · строки 153–155

```
154 Возвращает GfQuatf(-GetReal(), -GetImaginary())
```

<a id="sym-758002"></a>

## GfQuatf::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 159 · function

```
bool GfQuatf::operator ==(const GfQuatf & q) const
```

AST · строки 159–162

```
160 Возвращает (GetReal() == q.GetReal() && GetImaginary() == q.GetImaginary())
```

<a id="sym-758003"></a>

## GfQuatf::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 166 · function

```
bool GfQuatf::operator !=(const GfQuatf & q) const
```

AST · строки 166–168

```
167 Возвращает !(*this == q)
```

<a id="sym-758004"></a>

## GfQuatf::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 172 · prototype

```
GF_API GfQuatf & GfQuatf::operator *=(const GfQuatf & q)
```

Реализация для этой записи пока не установлена.

<a id="sym-758005"></a>

## GfQuatf::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 175 · function

```
GfQuatf & GfQuatf::operator *=(float s)
```

Границы Ctags · строки 175–179

```
176 Обновляет _real операцией *= с s
177 Обновляет _imaginary операцией *= с s
178 Возвращает *this
```

<a id="sym-758006"></a>

## GfQuatf::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 182 · function

```
GfQuatf & GfQuatf::operator /=(float s)
```

Границы Ctags · строки 182–186

```
183 Обновляет _real операцией /= с s
184 Обновляет _imaginary операцией /= с s
185 Возвращает *this
```

<a id="sym-758007"></a>

## GfQuatf::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 189 · function

```
GfQuatf & GfQuatf::operator +=(const GfQuatf & q)
```

Границы Ctags · строки 189–193

```
190 Обновляет _real операцией += с q._real
191 Обновляет _imaginary операцией += с q._imaginary
192 Возвращает *this
```

<a id="sym-758008"></a>

## GfQuatf::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 196 · function

```
GfQuatf & GfQuatf::operator -=(const GfQuatf & q)
```

Границы Ctags · строки 196–200

```
197 Обновляет _real операцией -= с q._real
198 Обновляет _imaginary операцией -= с q._imaginary
199 Возвращает *this
```

<a id="sym-758009"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 204 · function

```
GfQuatf operator +(const GfQuatf & q1,const GfQuatf & q2)
```

AST · строки 204–206

```
205 Возвращает GfQuatf(q1) += q2
```

<a id="sym-758010"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 210 · function

```
GfQuatf operator -(const GfQuatf & q1,const GfQuatf & q2)
```

AST · строки 210–212

```
211 Возвращает GfQuatf(q1) -= q2
```

<a id="sym-758011"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 216 · function

```
GfQuatf operator *(const GfQuatf & q1,const GfQuatf & q2)
```

AST · строки 216–218

```
217 Возвращает GfQuatf(q1) *= q2
```

<a id="sym-758012"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 222 · function

```
GfQuatf operator *(const GfQuatf & q,float s)
```

AST · строки 222–224

```
223 Возвращает GfQuatf(q) *= s
```

<a id="sym-758013"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 228 · function

```
GfQuatf operator *(float s,const GfQuatf & q)
```

AST · строки 228–230

```
229 Возвращает GfQuatf(q) *= s
```

<a id="sym-758014"></a>

## operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 234 · function

```
GfQuatf operator /(const GfQuatf & q,float s)
```

AST · строки 234–236

```
235 Возвращает GfQuatf(q) /= s
```

<a id="sym-758015"></a>

## GfQuatf::_GetLengthSquared

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 247 · function

```
float GfQuatf::_GetLengthSquared() const
```

Возвращает результат GfDot с аргументами *this, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–249

```
248 Возвращает GfDot(*this, *this)
```

<a id="sym-758016"></a>

## GfSlerp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 257 · prototype

```
GF_API GfQuatf GfSlerp(double alpha,const GfQuatf & q0,const GfQuatf & q1)
```

Реализация для этой записи пока не установлена.

<a id="sym-758017"></a>

## GfSlerp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 260 · prototype

```
GF_API GfQuatf GfSlerp(const GfQuatf & q0,const GfQuatf & q1,double alpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-758018"></a>

## GfDot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 263 · function

```
float GfDot(GfQuatf const & q1,GfQuatf const & q2)
```

AST · строки 263–266

```
264 Возвращает GfDot(q1.GetImaginary(), q2.GetImaginary()) + q1.GetReal()*q2.GetReal()
```

<a id="sym-758019"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 270 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,GfQuatf const &)
```

Комментарий исходника

```
Output a GfQuatd using the format (re, i, j, k)
\ingroup group_gf_DebuggingOutput
```

<a id="sym-758020"></a>

## GfDot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 34 · prototype

```
GfHalf GfDot(const GfQuath & q1,const GfQuath & q2)
```

Комментарий исходника

```
Return the dot (inner) product of two quaternions.
```

<a id="sym-758021"></a>

## GfQuath::GfQuath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 51 · prototype

```
GfQuath::GfQuath()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-758022"></a>

## GfQuath::GfQuath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 60 · function

```
GfQuath::GfQuath(GfHalf realVal)
```

AST · строки 60–60

```
60 Инициализирует — : _imaginary(0), _real(realVal)
60 Пустое тело функции.
```

<a id="sym-758023"></a>

## GfQuath::GfQuath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 63 · function

```
GfQuath::GfQuath(GfHalf real,GfHalf i,GfHalf j,GfHalf k)
```

AST · строки 63–66

```
64 Инициализирует — : _imaginary(i, j, k), _real(real)
65 Пустое тело функции.
```

<a id="sym-758024"></a>

## GfQuath::GfQuath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 69 · function

```
GfQuath::GfQuath(GfHalf real,const GfVec3h & imaginary)
```

AST · строки 69–72

```
70 Инициализирует — : _imaginary(imaginary), _real(real)
71 Пустое тело функции.
```

<a id="sym-758025"></a>

## GfQuath::GfQuath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 76 · prototype

```
GF_API GfQuath::GfQuath(class GfQuatd const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-758026"></a>

## GfQuath::GfQuath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 79 · prototype

```
GF_API GfQuath::GfQuath(class GfQuatf const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-758027"></a>

## GfQuath::GetZero

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 83 · function

```
GfQuath GfQuath::GetZero()
```

Возвращает результат GfQuath с аргументами 0.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает GfQuath(0.0)
```

<a id="sym-758028"></a>

## GfQuath::GetIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 87 · function

```
GfQuath GfQuath::GetIdentity()
```

Возвращает результат GfQuath с аргументами 1.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает GfQuath(1.0)
```

<a id="sym-758029"></a>

## GfQuath::GetReal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 90 · function

```
GfHalf GfQuath::GetReal() const
```

AST · строки 90–90

```
90 Возвращает _real
```

<a id="sym-758030"></a>

## GfQuath::SetReal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 93 · function

```
void GfQuath::SetReal(GfHalf real)
```

Выполняет присваивание _real из real. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–93

```
93 Записывает в _real значение real
```

<a id="sym-758031"></a>

## GfQuath::GetImaginary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 96 · function

```
const GfVec3h & GfQuath::GetImaginary() const
```

Границы Ctags · строки 96–96

```
96 Возвращает _imaginary
```

<a id="sym-758032"></a>

## GfQuath::SetImaginary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 99 · function

```
void GfQuath::SetImaginary(const GfVec3h & imaginary)
```

Выполняет присваивание _imaginary из imaginary. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–101

```
100 Записывает в _imaginary значение imaginary
```

<a id="sym-758033"></a>

## GfQuath::SetImaginary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 104 · function

```
void GfQuath::SetImaginary(GfHalf i,GfHalf j,GfHalf k)
```

Передаёт управление _imaginary.Set с аргументами i, j, k. Сам вызов записан как отдельная инструкция.

AST · строки 104–106

```
105 Вызывает _imaginary.Set(i, j, k)
```

<a id="sym-758034"></a>

## GfQuath::GetLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 109 · function

```
GfHalf GfQuath::GetLength() const
```

AST · строки 109–109

```
109 Возвращает GfSqrt(_GetLengthSquared())
```

<a id="sym-758035"></a>

## GfQuath::GetNormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 114 · function

```
GfQuath GfQuath::GetNormalized(GfHalf eps=GF_MIN_VECTOR_LENGTH) const
```

AST · строки 114–118

```
115 Объявляет — GfQuath ret(*this);
116 Вызывает ret.Normalize(eps)
117 Возвращает ret
```

<a id="sym-758036"></a>

## GfQuath::Normalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 124 · prototype

```
GF_API GfHalf GfQuath::Normalize(GfHalf eps=GF_MIN_VECTOR_LENGTH)
```

Реализация для этой записи пока не установлена.

<a id="sym-758037"></a>

## GfQuath::GetConjugate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 128 · function

```
GfQuath GfQuath::GetConjugate() const
```

AST · строки 128–130

```
129 Возвращает GfQuath(GetReal(), -GetImaginary())
```

<a id="sym-758038"></a>

## GfQuath::GetInverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 134 · function

```
GfQuath GfQuath::GetInverse() const
```

AST · строки 134–136

```
135 Возвращает GetConjugate() / _GetLengthSquared()
```

<a id="sym-758039"></a>

## GfQuath::Transform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 146 · prototype

```
GF_API GfVec3h GfQuath::Transform(const GfVec3h & point) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758040"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 149 · function

```
size_t hash_value(const GfQuath & q)
```

AST · строки 149–151

```
150 Возвращает TfHash::Combine(q.GetReal(), q.GetImaginary())
```

<a id="sym-758041"></a>

## GfQuath::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 154 · function

```
GfQuath GfQuath::operator -() const
```

AST · строки 154–156

```
155 Возвращает GfQuath(-GetReal(), -GetImaginary())
```

<a id="sym-758042"></a>

## GfQuath::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 160 · function

```
bool GfQuath::operator ==(const GfQuath & q) const
```

AST · строки 160–163

```
161 Возвращает (GetReal() == q.GetReal() && GetImaginary() == q.GetImaginary())
```

<a id="sym-758043"></a>

## GfQuath::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 167 · function

```
bool GfQuath::operator !=(const GfQuath & q) const
```

AST · строки 167–169

```
168 Возвращает !(*this == q)
```

<a id="sym-758044"></a>

## GfQuath::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 173 · prototype

```
GF_API GfQuath & GfQuath::operator *=(const GfQuath & q)
```

Реализация для этой записи пока не установлена.

<a id="sym-758045"></a>

## GfQuath::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 176 · function

```
GfQuath & GfQuath::operator *=(GfHalf s)
```

Границы Ctags · строки 176–180

```
177 Обновляет _real операцией *= с s
178 Обновляет _imaginary операцией *= с s
179 Возвращает *this
```

<a id="sym-758046"></a>

## GfQuath::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 183 · function

```
GfQuath & GfQuath::operator /=(GfHalf s)
```

Границы Ctags · строки 183–187

```
184 Обновляет _real операцией /= с s
185 Обновляет _imaginary операцией /= с s
186 Возвращает *this
```

<a id="sym-758047"></a>

## GfQuath::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 190 · function

```
GfQuath & GfQuath::operator +=(const GfQuath & q)
```

Границы Ctags · строки 190–194

```
191 Обновляет _real операцией += с q._real
192 Обновляет _imaginary операцией += с q._imaginary
193 Возвращает *this
```

<a id="sym-758048"></a>

## GfQuath::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 197 · function

```
GfQuath & GfQuath::operator -=(const GfQuath & q)
```

Границы Ctags · строки 197–201

```
198 Обновляет _real операцией -= с q._real
199 Обновляет _imaginary операцией -= с q._imaginary
200 Возвращает *this
```

<a id="sym-758049"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 205 · function

```
GfQuath operator +(const GfQuath & q1,const GfQuath & q2)
```

AST · строки 205–207

```
206 Возвращает GfQuath(q1) += q2
```

<a id="sym-758050"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 211 · function

```
GfQuath operator -(const GfQuath & q1,const GfQuath & q2)
```

AST · строки 211–213

```
212 Возвращает GfQuath(q1) -= q2
```

<a id="sym-758051"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 217 · function

```
GfQuath operator *(const GfQuath & q1,const GfQuath & q2)
```

AST · строки 217–219

```
218 Возвращает GfQuath(q1) *= q2
```

<a id="sym-758052"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 223 · function

```
GfQuath operator *(const GfQuath & q,GfHalf s)
```

AST · строки 223–225

```
224 Возвращает GfQuath(q) *= s
```

<a id="sym-758053"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 229 · function

```
GfQuath operator *(GfHalf s,const GfQuath & q)
```

AST · строки 229–231

```
230 Возвращает GfQuath(q) *= s
```

<a id="sym-758054"></a>

## operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 235 · function

```
GfQuath operator /(const GfQuath & q,GfHalf s)
```

AST · строки 235–237

```
236 Возвращает GfQuath(q) /= s
```

<a id="sym-758055"></a>

## GfQuath::_GetLengthSquared

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 248 · function

```
GfHalf GfQuath::_GetLengthSquared() const
```

Возвращает результат GfDot с аргументами *this, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–250

```
249 Возвращает GfDot(*this, *this)
```

<a id="sym-758056"></a>

## GfSlerp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 258 · prototype

```
GF_API GfQuath GfSlerp(double alpha,const GfQuath & q0,const GfQuath & q1)
```

Реализация для этой записи пока не установлена.

<a id="sym-758057"></a>

## GfSlerp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 261 · prototype

```
GF_API GfQuath GfSlerp(const GfQuath & q0,const GfQuath & q1,double alpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-758058"></a>

## GfDot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 264 · function

```
GfHalf GfDot(GfQuath const & q1,GfQuath const & q2)
```

AST · строки 264–267

```
265 Возвращает GfDot(q1.GetImaginary(), q2.GetImaginary()) + q1.GetReal()*q2.GetReal()
```

<a id="sym-758059"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quath.h, строка 271 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,GfQuath const &)
```

Комментарий исходника

```
Output a GfQuatd using the format (re, i, j, k)
\ingroup group_gf_DebuggingOutput
```

<a id="sym-758060"></a>

## GfRange1d::SetEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 56 · function

```
void GfRange1d::SetEmpty()
```

AST · строки 56–59

```
57 Записывает в _min значение FLT_MAX
58 Записывает в _max значение -FLT_MAX
```

<a id="sym-758061"></a>

## GfRange1d::GfRange1d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 62 · function

```
GfRange1d::GfRange1d()
```

Передаёт управление SetEmpty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–64

```
63 Вызывает SetEmpty()
```

<a id="sym-758062"></a>

## GfRange1d::GfRange1d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 67 · function

```
GfRange1d::GfRange1d(double min,double max)
```

AST · строки 67–70

```
68 Инициализирует — : _min(min), _max(max)
69 Пустое тело функции.
```

<a id="sym-758063"></a>

## GfRange1d::GfRange1d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 75 · prototype

```
GF_API GfRange1d::GfRange1d(class GfRange1f const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-758064"></a>

## GfRange1d::GetMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 78 · function

```
double GfRange1d::GetMin() const
```

AST · строки 78–78

```
78 Возвращает _min
```

<a id="sym-758065"></a>

## GfRange1d::GetMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 81 · function

```
double GfRange1d::GetMax() const
```

AST · строки 81–81

```
81 Возвращает _max
```

<a id="sym-758066"></a>

## GfRange1d::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 84 · function

```
double GfRange1d::GetSize() const
```

AST · строки 84–84

```
84 Возвращает _max - _min
```

<a id="sym-758067"></a>

## GfRange1d::GetMidpoint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 89 · function

```
double GfRange1d::GetMidpoint() const
```

AST · строки 89–92

```
90 Возвращает static_cast<ScalarType>(0.5) * _min + static_cast<ScalarType>(0.5) * _max
```

<a id="sym-758068"></a>

## GfRange1d::SetMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 95 · function

```
void GfRange1d::SetMin(double min)
```

Выполняет присваивание _min из min. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–95

```
95 Записывает в _min значение min
```

<a id="sym-758069"></a>

## GfRange1d::SetMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 98 · function

```
void GfRange1d::SetMax(double max)
```

Выполняет присваивание _max из max. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–98

```
98 Записывает в _max значение max
```

<a id="sym-758070"></a>

## GfRange1d::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 101 · function

```
bool GfRange1d::IsEmpty() const
```

Результат определяет оператор > для левого операнда _min и правого операнда _max.

AST · строки 101–103

```
102 Возвращает _min > _max
```

<a id="sym-758071"></a>

## GfRange1d::ExtendBy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 107 · function

```
void GfRange1d::ExtendBy(double point)
```

Передаёт управление UnionWith с аргументами point. Сам вызов записан как отдельная инструкция.

AST · строки 107–107

```
107 Вызывает UnionWith(point)
```

<a id="sym-758072"></a>

## GfRange1d::ExtendBy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 111 · function

```
void GfRange1d::ExtendBy(const GfRange1d & range)
```

Передаёт управление UnionWith с аргументами range. Сам вызов записан как отдельная инструкция.

AST · строки 111–111

```
111 Вызывает UnionWith(range)
```

<a id="sym-758073"></a>

## GfRange1d::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 115 · function

```
bool GfRange1d::Contains(double point) const
```

AST · строки 115–117

```
116 Возвращает (point >= _min && point <= _max)
```

<a id="sym-758074"></a>

## GfRange1d::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 122 · function

```
bool GfRange1d::Contains(const GfRange1d & range) const
```

AST · строки 122–124

```
123 Возвращает Contains(range._min) && Contains(range._max)
```

<a id="sym-758075"></a>

## GfRange1d::IsInside

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 129 · function

```
bool GfRange1d::IsInside(double point) const
```

Возвращает результат Contains с аргументами point. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–131

```
130 Возвращает Contains(point)
```

<a id="sym-758076"></a>

## GfRange1d::IsInside

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 137 · function

```
bool GfRange1d::IsInside(const GfRange1d & range) const
```

Возвращает результат Contains с аргументами range. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–139

```
138 Возвращает Contains(range)
```

<a id="sym-758077"></a>

## GfRange1d::IsOutside

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 144 · function

```
bool GfRange1d::IsOutside(const GfRange1d & range) const
```

AST · строки 144–146

```
145 Возвращает (range._max < _min || range._min > _max)
```

<a id="sym-758078"></a>

## GfRange1d::GetUnion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 149 · function

```
GfRange1d GfRange1d::GetUnion(const GfRange1d & a,const GfRange1d & b)
```

AST · строки 149–154

```
150 Объявляет — GfRange1d res = a;
151 Вызывает _FindMin(res._min,b._min)
152 Вызывает _FindMax(res._max,b._max)
153 Возвращает res
```

<a id="sym-758079"></a>

## GfRange1d::UnionWith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 157 · function

```
const GfRange1d & GfRange1d::UnionWith(const GfRange1d & b)
```

Границы Ctags · строки 157–161

```
158 Вызывает _FindMin(_min,b._min)
159 Вызывает _FindMax(_max,b._max)
160 Возвращает *this
```

<a id="sym-758080"></a>

## GfRange1d::UnionWith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 164 · function

```
const GfRange1d & GfRange1d::UnionWith(double b)
```

Границы Ctags · строки 164–168

```
165 Вызывает _FindMin(_min,b)
166 Вызывает _FindMax(_max,b)
167 Возвращает *this
```

<a id="sym-758081"></a>

## GfRange1d::Union

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 172 · function

```
GfRange1d GfRange1d::Union(const GfRange1d & a,const GfRange1d & b)
```

Возвращает результат GetUnion с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–174

```
173 Возвращает GetUnion(a, b)
```

<a id="sym-758082"></a>

## GfRange1d::Union

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 178 · function

```
const GfRange1d & GfRange1d::Union(const GfRange1d & b)
```

Возвращает результат UnionWith с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 178–180

```
179 Возвращает UnionWith(b)
```

<a id="sym-758083"></a>

## GfRange1d::Union

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 184 · function

```
const GfRange1d & GfRange1d::Union(double b)
```

Возвращает результат UnionWith с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 184–186

```
185 Возвращает UnionWith(b)
```

<a id="sym-758084"></a>

## GfRange1d::GetIntersection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 189 · function

```
GfRange1d GfRange1d::GetIntersection(const GfRange1d & a,const GfRange1d & b)
```

AST · строки 189–194

```
190 Объявляет — GfRange1d res = a;
191 Вызывает _FindMax(res._min,b._min)
192 Вызывает _FindMin(res._max,b._max)
193 Возвращает res
```

<a id="sym-758085"></a>

## GfRange1d::Intersection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 198 · function

```
GfRange1d GfRange1d::Intersection(const GfRange1d & a,const GfRange1d & b)
```

Возвращает результат GetIntersection с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–200

```
199 Возвращает GetIntersection(a, b)
```

<a id="sym-758086"></a>

## GfRange1d::IntersectWith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 204 · function

```
const GfRange1d & GfRange1d::IntersectWith(const GfRange1d & b)
```

Границы Ctags · строки 204–208

```
205 Вызывает _FindMax(_min,b._min)
206 Вызывает _FindMin(_max,b._max)
207 Возвращает *this
```

<a id="sym-758087"></a>

## GfRange1d::Intersection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 213 · function

```
const GfRange1d & GfRange1d::Intersection(const GfRange1d & b)
```

Возвращает результат IntersectWith с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 213–215

```
214 Возвращает IntersectWith(b)
```

<a id="sym-758088"></a>

## GfRange1d::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 218 · function

```
GfRange1d & GfRange1d::operator +=(const GfRange1d & b)
```

Границы Ctags · строки 218–222

```
219 Обновляет _min операцией += с b._min
220 Обновляет _max операцией += с b._max
221 Возвращает *this
```

<a id="sym-758089"></a>

## GfRange1d::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 225 · function

```
GfRange1d & GfRange1d::operator -=(const GfRange1d & b)
```

Границы Ctags · строки 225–229

```
226 Обновляет _min операцией -= с b._max
227 Обновляет _max операцией -= с b._min
228 Возвращает *this
```

<a id="sym-758090"></a>

## GfRange1d::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 232 · function

```
GfRange1d & GfRange1d::operator *=(double m)
```

Границы Ctags · строки 232–242

```
233 Если (m > 0)
234   Обновляет _min операцией *= с m
235   Обновляет _max операцией *= с m
236 Иначе
237   Объявляет — double tmp = _min;
238   Записывает в _min значение _max * m
239   Записывает в _max значение tmp * m
241 Возвращает *this
```

<a id="sym-758091"></a>

## GfRange1d::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 245 · function

```
GfRange1d & GfRange1d::operator /=(double m)
```

Границы Ctags · строки 245–247

```
246 Возвращает *this *= (1.0 / m)
```

<a id="sym-758092"></a>

## GfRange1d::operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 250 · function

```
GfRange1d GfRange1d::operator +(const GfRange1d & b) const
```

Возвращает результат GfRange1d с аргументами _min + b._min, _max + b._max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–252

```
251 Возвращает GfRange1d(_min + b._min, _max + b._max)
```

<a id="sym-758093"></a>

## GfRange1d::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 256 · function

```
GfRange1d GfRange1d::operator -(const GfRange1d & b) const
```

Возвращает результат GfRange1d с аргументами _min - b._max, _max - b._min. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–258

```
257 Возвращает GfRange1d(_min - b._max, _max - b._min)
```

<a id="sym-758094"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 261 · function

```
GfRange1d operator *(double m,const GfRange1d & r)
```

AST · строки 261–265

```
262 Возвращает (m > 0 ? GfRange1d(r._min*m, r._max*m) : GfRange1d(r._max*m, r._min*m))
```

<a id="sym-758095"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 268 · function

```
GfRange1d operator *(const GfRange1d & r,double m)
```

AST · строки 268–272

```
269 Возвращает (m > 0 ? GfRange1d(r._min*m, r._max*m) : GfRange1d(r._max*m, r._min*m))
```

<a id="sym-758096"></a>

## operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 275 · function

```
GfRange1d operator /(const GfRange1d & r,double m)
```

AST · строки 275–277

```
276 Возвращает r * (1.0 / m)
```

<a id="sym-758097"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 280 · function

```
size_t hash_value(const GfRange1d & r)
```

Возвращает результат TfHash::Combine с аргументами r._min, r._max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–282

```
281 Возвращает TfHash::Combine(r._min, r._max)
```

<a id="sym-758098"></a>

## GfRange1d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 285 · function

```
bool GfRange1d::operator ==(const GfRange1d & b) const
```

AST · строки 285–287

```
286 Возвращает (_min == b._min && _max == b._max)
```

<a id="sym-758099"></a>

## GfRange1d::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 289 · function

```
bool GfRange1d::operator !=(const GfRange1d & b) const
```

AST · строки 289–291

```
290 Возвращает !(*this == b)
```

<a id="sym-758100"></a>

## GfRange1d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 297 · prototype

```
GF_API bool GfRange1d::operator ==(const GfRange1f & other) const
```

Комментарий исходника

```
Compare this range to a GfRange1f.

The values must match exactly and it does exactly what you might
expect when comparing float and double values.
```

<a id="sym-758101"></a>

## GfRange1d::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 298 · prototype

```
GF_API bool GfRange1d::operator !=(const GfRange1f & other) const
```

[Разбор связанной реализации](symbols-0759.md#sym-758107)

<a id="sym-758102"></a>

## GfRange1d::GetDistanceSquared

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 302 · prototype

```
GF_API double GfRange1d::GetDistanceSquared(double p) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758103"></a>

## GfRange1d::_FindMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 310 · function

```
void GfRange1d::_FindMin(double & dest,double point)
```

AST · строки 310–312

```
311 Если (point < dest)
311   Записывает в dest значение point
```

<a id="sym-758104"></a>

## GfRange1d::_FindMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 315 · function

```
void GfRange1d::_FindMax(double & dest,double point)
```

AST · строки 315–317

```
316 Если (point > dest)
316   Записывает в dest значение point
```

<a id="sym-758105"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 322 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,GfRange1d const &)
```

Комментарий исходника

```
Output a GfRange1d.
\ingroup group_gf_DebuggingOutput
```

<a id="sym-758106"></a>

## GfRange1d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 329 · function

```
PXR_NAMESPACE_CLOSE_SCOPE PXR_NAMESPACE_OPEN_SCOPE bool GfRange1d::operator ==(const GfRange1f & other) const
```

AST · строки 329–332

```
330 Возвращает _min == double(other.GetMin()) && _max == double(other.GetMax())
```

<a id="sym-758107"></a>

## GfRange1d::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1d.h, строка 335 · function

```
bool GfRange1d::operator !=(const GfRange1f & other) const
```

AST · строки 335–337

```
336 Возвращает !(*this == other)
```

<a id="sym-758108"></a>

## GfRange1f::SetEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 56 · function

```
void GfRange1f::SetEmpty()
```

AST · строки 56–59

```
57 Записывает в _min значение FLT_MAX
58 Записывает в _max значение -FLT_MAX
```

<a id="sym-758109"></a>

## GfRange1f::GfRange1f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 62 · function

```
GfRange1f::GfRange1f()
```

Передаёт управление SetEmpty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–64

```
63 Вызывает SetEmpty()
```

<a id="sym-758110"></a>

## GfRange1f::GfRange1f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 67 · function

```
GfRange1f::GfRange1f(float min,float max)
```

AST · строки 67–70

```
68 Инициализирует — : _min(min), _max(max)
69 Пустое тело функции.
```

<a id="sym-758111"></a>

## GfRange1f::GfRange1f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 75 · prototype

```
GF_API GfRange1f::GfRange1f(class GfRange1d const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-758112"></a>

## GfRange1f::GetMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 78 · function

```
float GfRange1f::GetMin() const
```

AST · строки 78–78

```
78 Возвращает _min
```

<a id="sym-758113"></a>

## GfRange1f::GetMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 81 · function

```
float GfRange1f::GetMax() const
```

AST · строки 81–81

```
81 Возвращает _max
```

<a id="sym-758114"></a>

## GfRange1f::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 84 · function

```
float GfRange1f::GetSize() const
```

AST · строки 84–84

```
84 Возвращает _max - _min
```

<a id="sym-758115"></a>

## GfRange1f::GetMidpoint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 89 · function

```
float GfRange1f::GetMidpoint() const
```

AST · строки 89–92

```
90 Возвращает static_cast<ScalarType>(0.5) * _min + static_cast<ScalarType>(0.5) * _max
```

<a id="sym-758116"></a>

## GfRange1f::SetMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 95 · function

```
void GfRange1f::SetMin(float min)
```

Выполняет присваивание _min из min. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–95

```
95 Записывает в _min значение min
```

<a id="sym-758117"></a>

## GfRange1f::SetMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 98 · function

```
void GfRange1f::SetMax(float max)
```

Выполняет присваивание _max из max. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–98

```
98 Записывает в _max значение max
```

<a id="sym-758118"></a>

## GfRange1f::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 101 · function

```
bool GfRange1f::IsEmpty() const
```

Результат определяет оператор > для левого операнда _min и правого операнда _max.

AST · строки 101–103

```
102 Возвращает _min > _max
```

<a id="sym-758119"></a>

## GfRange1f::ExtendBy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 107 · function

```
void GfRange1f::ExtendBy(float point)
```

Передаёт управление UnionWith с аргументами point. Сам вызов записан как отдельная инструкция.

AST · строки 107–107

```
107 Вызывает UnionWith(point)
```

<a id="sym-758120"></a>

## GfRange1f::ExtendBy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 111 · function

```
void GfRange1f::ExtendBy(const GfRange1f & range)
```

Передаёт управление UnionWith с аргументами range. Сам вызов записан как отдельная инструкция.

AST · строки 111–111

```
111 Вызывает UnionWith(range)
```

<a id="sym-758121"></a>

## GfRange1f::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 115 · function

```
bool GfRange1f::Contains(float point) const
```

AST · строки 115–117

```
116 Возвращает (point >= _min && point <= _max)
```

<a id="sym-758122"></a>

## GfRange1f::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 122 · function

```
bool GfRange1f::Contains(const GfRange1f & range) const
```

AST · строки 122–124

```
123 Возвращает Contains(range._min) && Contains(range._max)
```

<a id="sym-758123"></a>

## GfRange1f::IsInside

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 129 · function

```
bool GfRange1f::IsInside(float point) const
```

Возвращает результат Contains с аргументами point. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–131

```
130 Возвращает Contains(point)
```

<a id="sym-758124"></a>

## GfRange1f::IsInside

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 137 · function

```
bool GfRange1f::IsInside(const GfRange1f & range) const
```

Возвращает результат Contains с аргументами range. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–139

```
138 Возвращает Contains(range)
```

<a id="sym-758125"></a>

## GfRange1f::IsOutside

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 144 · function

```
bool GfRange1f::IsOutside(const GfRange1f & range) const
```

AST · строки 144–146

```
145 Возвращает (range._max < _min || range._min > _max)
```

<a id="sym-758126"></a>

## GfRange1f::GetUnion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 149 · function

```
GfRange1f GfRange1f::GetUnion(const GfRange1f & a,const GfRange1f & b)
```

AST · строки 149–154

```
150 Объявляет — GfRange1f res = a;
151 Вызывает _FindMin(res._min,b._min)
152 Вызывает _FindMax(res._max,b._max)
153 Возвращает res
```

<a id="sym-758127"></a>

## GfRange1f::UnionWith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 157 · function

```
const GfRange1f & GfRange1f::UnionWith(const GfRange1f & b)
```

Границы Ctags · строки 157–161

```
158 Вызывает _FindMin(_min,b._min)
159 Вызывает _FindMax(_max,b._max)
160 Возвращает *this
```

<a id="sym-758128"></a>

## GfRange1f::UnionWith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 164 · function

```
const GfRange1f & GfRange1f::UnionWith(float b)
```

Границы Ctags · строки 164–168

```
165 Вызывает _FindMin(_min,b)
166 Вызывает _FindMax(_max,b)
167 Возвращает *this
```

<a id="sym-758129"></a>

## GfRange1f::Union

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 172 · function

```
GfRange1f GfRange1f::Union(const GfRange1f & a,const GfRange1f & b)
```

Возвращает результат GetUnion с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–174

```
173 Возвращает GetUnion(a, b)
```

<a id="sym-758130"></a>

## GfRange1f::Union

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 178 · function

```
const GfRange1f & GfRange1f::Union(const GfRange1f & b)
```

Возвращает результат UnionWith с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 178–180

```
179 Возвращает UnionWith(b)
```

<a id="sym-758131"></a>

## GfRange1f::Union

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 184 · function

```
const GfRange1f & GfRange1f::Union(float b)
```

Возвращает результат UnionWith с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 184–186

```
185 Возвращает UnionWith(b)
```

<a id="sym-758132"></a>

## GfRange1f::GetIntersection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 189 · function

```
GfRange1f GfRange1f::GetIntersection(const GfRange1f & a,const GfRange1f & b)
```

AST · строки 189–194

```
190 Объявляет — GfRange1f res = a;
191 Вызывает _FindMax(res._min,b._min)
192 Вызывает _FindMin(res._max,b._max)
193 Возвращает res
```

<a id="sym-758133"></a>

## GfRange1f::Intersection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 198 · function

```
GfRange1f GfRange1f::Intersection(const GfRange1f & a,const GfRange1f & b)
```

Возвращает результат GetIntersection с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–200

```
199 Возвращает GetIntersection(a, b)
```

<a id="sym-758134"></a>

## GfRange1f::IntersectWith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 204 · function

```
const GfRange1f & GfRange1f::IntersectWith(const GfRange1f & b)
```

Границы Ctags · строки 204–208

```
205 Вызывает _FindMax(_min,b._min)
206 Вызывает _FindMin(_max,b._max)
207 Возвращает *this
```

<a id="sym-758135"></a>

## GfRange1f::Intersection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 213 · function

```
const GfRange1f & GfRange1f::Intersection(const GfRange1f & b)
```

Возвращает результат IntersectWith с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 213–215

```
214 Возвращает IntersectWith(b)
```

<a id="sym-758136"></a>

## GfRange1f::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 218 · function

```
GfRange1f & GfRange1f::operator +=(const GfRange1f & b)
```

Границы Ctags · строки 218–222

```
219 Обновляет _min операцией += с b._min
220 Обновляет _max операцией += с b._max
221 Возвращает *this
```

<a id="sym-758137"></a>

## GfRange1f::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 225 · function

```
GfRange1f & GfRange1f::operator -=(const GfRange1f & b)
```

Границы Ctags · строки 225–229

```
226 Обновляет _min операцией -= с b._max
227 Обновляет _max операцией -= с b._min
228 Возвращает *this
```

<a id="sym-758138"></a>

## GfRange1f::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 232 · function

```
GfRange1f & GfRange1f::operator *=(double m)
```

Границы Ctags · строки 232–242

```
233 Если (m > 0)
234   Обновляет _min операцией *= с m
235   Обновляет _max операцией *= с m
236 Иначе
237   Объявляет — float tmp = _min;
238   Записывает в _min значение _max * m
239   Записывает в _max значение tmp * m
241 Возвращает *this
```

<a id="sym-758139"></a>

## GfRange1f::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 245 · function

```
GfRange1f & GfRange1f::operator /=(double m)
```

Границы Ctags · строки 245–247

```
246 Возвращает *this *= (1.0 / m)
```

<a id="sym-758140"></a>

## GfRange1f::operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 250 · function

```
GfRange1f GfRange1f::operator +(const GfRange1f & b) const
```

Возвращает результат GfRange1f с аргументами _min + b._min, _max + b._max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–252

```
251 Возвращает GfRange1f(_min + b._min, _max + b._max)
```

<a id="sym-758141"></a>

## GfRange1f::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 256 · function

```
GfRange1f GfRange1f::operator -(const GfRange1f & b) const
```

Возвращает результат GfRange1f с аргументами _min - b._max, _max - b._min. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–258

```
257 Возвращает GfRange1f(_min - b._max, _max - b._min)
```

<a id="sym-758142"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 261 · function

```
GfRange1f operator *(double m,const GfRange1f & r)
```

AST · строки 261–265

```
262 Возвращает (m > 0 ? GfRange1f(r._min*m, r._max*m) : GfRange1f(r._max*m, r._min*m))
```

<a id="sym-758143"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 268 · function

```
GfRange1f operator *(const GfRange1f & r,double m)
```

AST · строки 268–272

```
269 Возвращает (m > 0 ? GfRange1f(r._min*m, r._max*m) : GfRange1f(r._max*m, r._min*m))
```

<a id="sym-758144"></a>

## operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 275 · function

```
GfRange1f operator /(const GfRange1f & r,double m)
```

AST · строки 275–277

```
276 Возвращает r * (1.0 / m)
```

<a id="sym-758145"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 280 · function

```
size_t hash_value(const GfRange1f & r)
```

Возвращает результат TfHash::Combine с аргументами r._min, r._max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–282

```
281 Возвращает TfHash::Combine(r._min, r._max)
```

<a id="sym-758146"></a>

## GfRange1f::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 285 · function

```
bool GfRange1f::operator ==(const GfRange1f & b) const
```

AST · строки 285–287

```
286 Возвращает (_min == b._min && _max == b._max)
```

<a id="sym-758147"></a>

## GfRange1f::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 289 · function

```
bool GfRange1f::operator !=(const GfRange1f & b) const
```

AST · строки 289–291

```
290 Возвращает !(*this == b)
```

<a id="sym-758148"></a>

## GfRange1f::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 297 · prototype

```
GF_API bool GfRange1f::operator ==(const GfRange1d & other) const
```

Комментарий исходника

```
Compare this range to a GfRange1d.

The values must match exactly and it does exactly what you might
expect when comparing float and double values.
```

<a id="sym-758149"></a>

## GfRange1f::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 298 · prototype

```
GF_API bool GfRange1f::operator !=(const GfRange1d & other) const
```

[Разбор связанной реализации](symbols-0759.md#sym-758155)

<a id="sym-758150"></a>

## GfRange1f::GetDistanceSquared

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 302 · prototype

```
GF_API double GfRange1f::GetDistanceSquared(float p) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758151"></a>

## GfRange1f::_FindMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 310 · function

```
void GfRange1f::_FindMin(float & dest,float point)
```

AST · строки 310–312

```
311 Если (point < dest)
311   Записывает в dest значение point
```

<a id="sym-758152"></a>

## GfRange1f::_FindMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 315 · function

```
void GfRange1f::_FindMax(float & dest,float point)
```

AST · строки 315–317

```
316 Если (point > dest)
316   Записывает в dest значение point
```

<a id="sym-758153"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 322 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,GfRange1f const &)
```

Комментарий исходника

```
Output a GfRange1f.
\ingroup group_gf_DebuggingOutput
```

<a id="sym-758154"></a>

## GfRange1f::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 329 · function

```
PXR_NAMESPACE_CLOSE_SCOPE PXR_NAMESPACE_OPEN_SCOPE bool GfRange1f::operator ==(const GfRange1d & other) const
```

AST · строки 329–332

```
330 Возвращает _min == float(other.GetMin()) && _max == float(other.GetMax())
```

<a id="sym-758155"></a>

## GfRange1f::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range1f.h, строка 335 · function

```
bool GfRange1f::operator !=(const GfRange1d & other) const
```

AST · строки 335–337

```
336 Возвращает !(*this == other)
```

<a id="sym-758156"></a>

## GfRange2d::SetEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 58 · function

```
void GfRange2d::SetEmpty()
```

AST · строки 58–61

```
59 Записывает в _min[0] значение _min[1] = FLT_MAX
60 Записывает в _max[0] значение _max[1] = -FLT_MAX
```

<a id="sym-758157"></a>

## GfRange2d::GfRange2d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 64 · function

```
GfRange2d::GfRange2d()
```

Передаёт управление SetEmpty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–66

```
65 Вызывает SetEmpty()
```

<a id="sym-758158"></a>

## GfRange2d::GfRange2d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 69 · function

```
GfRange2d::GfRange2d(const GfVec2d & min,const GfVec2d & max)
```

AST · строки 69–72

```
70 Инициализирует — : _min(min), _max(max)
71 Пустое тело функции.
```

<a id="sym-758159"></a>

## GfRange2d::GfRange2d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 77 · prototype

```
GF_API GfRange2d::GfRange2d(class GfRange2f const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-758160"></a>

## GfRange2d::GetMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 80 · function

```
const GfVec2d & GfRange2d::GetMin() const
```

Границы Ctags · строки 80–80

```
80 Возвращает _min
```

<a id="sym-758161"></a>

## GfRange2d::GetMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 83 · function

```
const GfVec2d & GfRange2d::GetMax() const
```

Границы Ctags · строки 83–83

```
83 Возвращает _max
```

<a id="sym-758162"></a>

## GfRange2d::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 86 · function

```
GfVec2d GfRange2d::GetSize() const
```

AST · строки 86–86

```
86 Возвращает _max - _min
```

<a id="sym-758163"></a>

## GfRange2d::GetMidpoint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 91 · function

```
GfVec2d GfRange2d::GetMidpoint() const
```

AST · строки 91–94

```
92 Возвращает static_cast<ScalarType>(0.5) * _min + static_cast<ScalarType>(0.5) * _max
```

<a id="sym-758164"></a>

## GfRange2d::SetMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 97 · function

```
void GfRange2d::SetMin(const GfVec2d & min)
```

Выполняет присваивание _min из min. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–97

```
97 Записывает в _min значение min
```

<a id="sym-758165"></a>

## GfRange2d::SetMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 100 · function

```
void GfRange2d::SetMax(const GfVec2d & max)
```

Выполняет присваивание _max из max. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–100

```
100 Записывает в _max значение max
```

<a id="sym-758166"></a>

## GfRange2d::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 103 · function

```
bool GfRange2d::IsEmpty() const
```

AST · строки 103–105

```
104 Возвращает _min[0] > _max[0] || _min[1] > _max[1]
```

<a id="sym-758167"></a>

## GfRange2d::ExtendBy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 109 · function

```
void GfRange2d::ExtendBy(const GfVec2d & point)
```

Передаёт управление UnionWith с аргументами point. Сам вызов записан как отдельная инструкция.

AST · строки 109–109

```
109 Вызывает UnionWith(point)
```

<a id="sym-758168"></a>

## GfRange2d::ExtendBy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 113 · function

```
void GfRange2d::ExtendBy(const GfRange2d & range)
```

Передаёт управление UnionWith с аргументами range. Сам вызов записан как отдельная инструкция.

AST · строки 113–113

```
113 Вызывает UnionWith(range)
```

<a id="sym-758169"></a>

## GfRange2d::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 117 · function

```
bool GfRange2d::Contains(const GfVec2d & point) const
```

AST · строки 117–120

```
118 Возвращает (point[0] >= _min[0] && point[0] <= _max[0] && point[1] >= _min[1] && point[1] <= _max[1])
```

<a id="sym-758170"></a>

## GfRange2d::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 125 · function

```
bool GfRange2d::Contains(const GfRange2d & range) const
```

AST · строки 125–127

```
126 Возвращает Contains(range._min) && Contains(range._max)
```

<a id="sym-758171"></a>

## GfRange2d::IsInside

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 132 · function

```
bool GfRange2d::IsInside(const GfVec2d & point) const
```

Возвращает результат Contains с аргументами point. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–134

```
133 Возвращает Contains(point)
```

<a id="sym-758172"></a>

## GfRange2d::IsInside

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 140 · function

```
bool GfRange2d::IsInside(const GfRange2d & range) const
```

Возвращает результат Contains с аргументами range. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–142

```
141 Возвращает Contains(range)
```

<a id="sym-758173"></a>

## GfRange2d::IsOutside

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 147 · function

```
bool GfRange2d::IsOutside(const GfRange2d & range) const
```

AST · строки 147–150

```
148 Возвращает ((range._max[0] < _min[0] || range._min[0] > _max[0]) || (range._max[1] < _min[1] || range._min[1] > _max[1]))
```

<a id="sym-758174"></a>

## GfRange2d::GetUnion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 153 · function

```
GfRange2d GfRange2d::GetUnion(const GfRange2d & a,const GfRange2d & b)
```

AST · строки 153–158

```
154 Объявляет — GfRange2d res = a;
155 Вызывает _FindMin(res._min,b._min)
156 Вызывает _FindMax(res._max,b._max)
157 Возвращает res
```

<a id="sym-758175"></a>

## GfRange2d::UnionWith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 161 · function

```
const GfRange2d & GfRange2d::UnionWith(const GfRange2d & b)
```

Границы Ctags · строки 161–165

```
162 Вызывает _FindMin(_min,b._min)
163 Вызывает _FindMax(_max,b._max)
164 Возвращает *this
```

<a id="sym-758176"></a>

## GfRange2d::UnionWith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 168 · function

```
const GfRange2d & GfRange2d::UnionWith(const GfVec2d & b)
```

Границы Ctags · строки 168–172

```
169 Вызывает _FindMin(_min,b)
170 Вызывает _FindMax(_max,b)
171 Возвращает *this
```

<a id="sym-758177"></a>

## GfRange2d::Union

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 176 · function

```
GfRange2d GfRange2d::Union(const GfRange2d & a,const GfRange2d & b)
```

Возвращает результат GetUnion с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–178

```
177 Возвращает GetUnion(a, b)
```

<a id="sym-758178"></a>

## GfRange2d::Union

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 182 · function

```
const GfRange2d & GfRange2d::Union(const GfRange2d & b)
```

Возвращает результат UnionWith с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 182–184

```
183 Возвращает UnionWith(b)
```

<a id="sym-758179"></a>

## GfRange2d::Union

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 188 · function

```
const GfRange2d & GfRange2d::Union(const GfVec2d & b)
```

Возвращает результат UnionWith с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 188–190

```
189 Возвращает UnionWith(b)
```

<a id="sym-758180"></a>

## GfRange2d::GetIntersection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 193 · function

```
GfRange2d GfRange2d::GetIntersection(const GfRange2d & a,const GfRange2d & b)
```

AST · строки 193–198

```
194 Объявляет — GfRange2d res = a;
195 Вызывает _FindMax(res._min,b._min)
196 Вызывает _FindMin(res._max,b._max)
197 Возвращает res
```

<a id="sym-758181"></a>

## GfRange2d::Intersection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 202 · function

```
GfRange2d GfRange2d::Intersection(const GfRange2d & a,const GfRange2d & b)
```

Возвращает результат GetIntersection с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–204

```
203 Возвращает GetIntersection(a, b)
```

<a id="sym-758182"></a>

## GfRange2d::IntersectWith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 208 · function

```
const GfRange2d & GfRange2d::IntersectWith(const GfRange2d & b)
```

Границы Ctags · строки 208–212

```
209 Вызывает _FindMax(_min,b._min)
210 Вызывает _FindMin(_max,b._max)
211 Возвращает *this
```

<a id="sym-758183"></a>

## GfRange2d::Intersection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 217 · function

```
const GfRange2d & GfRange2d::Intersection(const GfRange2d & b)
```

Возвращает результат IntersectWith с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 217–219

```
218 Возвращает IntersectWith(b)
```

<a id="sym-758184"></a>

## GfRange2d::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 222 · function

```
GfRange2d & GfRange2d::operator +=(const GfRange2d & b)
```

Границы Ctags · строки 222–226

```
223 Обновляет _min операцией += с b._min
224 Обновляет _max операцией += с b._max
225 Возвращает *this
```

<a id="sym-758185"></a>

## GfRange2d::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 229 · function

```
GfRange2d & GfRange2d::operator -=(const GfRange2d & b)
```

Границы Ctags · строки 229–233

```
230 Обновляет _min операцией -= с b._max
231 Обновляет _max операцией -= с b._min
232 Возвращает *this
```

<a id="sym-758186"></a>

## GfRange2d::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 236 · function

```
GfRange2d & GfRange2d::operator *=(double m)
```

Границы Ctags · строки 236–246

```
237 Если (m > 0)
238   Обновляет _min операцией *= с m
239   Обновляет _max операцией *= с m
240 Иначе
241   Объявляет — GfVec2d tmp = _min;
242   Записывает в _min значение _max * m
243   Записывает в _max значение tmp * m
245 Возвращает *this
```

<a id="sym-758187"></a>

## GfRange2d::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 249 · function

```
GfRange2d & GfRange2d::operator /=(double m)
```

Границы Ctags · строки 249–251

```
250 Возвращает *this *= (1.0 / m)
```

<a id="sym-758188"></a>

## GfRange2d::operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 254 · function

```
GfRange2d GfRange2d::operator +(const GfRange2d & b) const
```

Возвращает результат GfRange2d с аргументами _min + b._min, _max + b._max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–256

```
255 Возвращает GfRange2d(_min + b._min, _max + b._max)
```

<a id="sym-758189"></a>

## GfRange2d::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 260 · function

```
GfRange2d GfRange2d::operator -(const GfRange2d & b) const
```

Возвращает результат GfRange2d с аргументами _min - b._max, _max - b._min. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–262

```
261 Возвращает GfRange2d(_min - b._max, _max - b._min)
```

<a id="sym-758190"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 265 · function

```
GfRange2d operator *(double m,const GfRange2d & r)
```

AST · строки 265–269

```
266 Возвращает (m > 0 ? GfRange2d(r._min*m, r._max*m) : GfRange2d(r._max*m, r._min*m))
```

<a id="sym-758191"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 272 · function

```
GfRange2d operator *(const GfRange2d & r,double m)
```

AST · строки 272–276

```
273 Возвращает (m > 0 ? GfRange2d(r._min*m, r._max*m) : GfRange2d(r._max*m, r._min*m))
```

<a id="sym-758192"></a>

## operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 279 · function

```
GfRange2d operator /(const GfRange2d & r,double m)
```

AST · строки 279–281

```
280 Возвращает r * (1.0 / m)
```

<a id="sym-758193"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 284 · function

```
size_t hash_value(const GfRange2d & r)
```

Возвращает результат TfHash::Combine с аргументами r._min, r._max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–286

```
285 Возвращает TfHash::Combine(r._min, r._max)
```

<a id="sym-758194"></a>

## GfRange2d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 289 · function

```
bool GfRange2d::operator ==(const GfRange2d & b) const
```

AST · строки 289–291

```
290 Возвращает (_min == b._min && _max == b._max)
```

<a id="sym-758195"></a>

## GfRange2d::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 293 · function

```
bool GfRange2d::operator !=(const GfRange2d & b) const
```

AST · строки 293–295

```
294 Возвращает !(*this == b)
```

<a id="sym-758196"></a>

## GfRange2d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 301 · prototype

```
GF_API bool GfRange2d::operator ==(const GfRange2f & other) const
```

Комментарий исходника

```
Compare this range to a GfRange2f.

The values must match exactly and it does exactly what you might
expect when comparing float and double values.
```

<a id="sym-758197"></a>

## GfRange2d::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 302 · prototype

```
GF_API bool GfRange2d::operator !=(const GfRange2f & other) const
```

[Разбор связанной реализации](symbols-0759.md#sym-758205)

<a id="sym-758198"></a>

## GfRange2d::GetDistanceSquared

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 306 · prototype

```
GF_API double GfRange2d::GetDistanceSquared(const GfVec2d & p) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758199"></a>

## GfRange2d::GetCorner

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 311 · prototype

```
GF_API GfVec2d GfRange2d::GetCorner(size_t i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758200"></a>

## GfRange2d::GetQuadrant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 316 · prototype

```
GF_API GfRange2d GfRange2d::GetQuadrant(size_t i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758201"></a>

## GfRange2d::_FindMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 327 · function

```
void GfRange2d::_FindMin(GfVec2d & dest,const GfVec2d & point)
```

AST · строки 327–330

```
328 Если (point[0] < dest[0])
328   Записывает в dest[0] значение point[0]
329 Если (point[1] < dest[1])
329   Записывает в dest[1] значение point[1]
```

<a id="sym-758202"></a>

## GfRange2d::_FindMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 333 · function

```
void GfRange2d::_FindMax(GfVec2d & dest,const GfVec2d & point)
```

AST · строки 333–336

```
334 Если (point[0] > dest[0])
334   Записывает в dest[0] значение point[0]
335 Если (point[1] > dest[1])
335   Записывает в dest[1] значение point[1]
```

<a id="sym-758203"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 341 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,GfRange2d const &)
```

Комментарий исходника

```
Output a GfRange2d.
\ingroup group_gf_DebuggingOutput
```

<a id="sym-758204"></a>

## GfRange2d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 348 · function

```
PXR_NAMESPACE_CLOSE_SCOPE PXR_NAMESPACE_OPEN_SCOPE bool GfRange2d::operator ==(const GfRange2f & other) const
```

AST · строки 348–351

```
349 Возвращает _min == GfVec2d(other.GetMin()) && _max == GfVec2d(other.GetMax())
```

<a id="sym-758205"></a>

## GfRange2d::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2d.h, строка 354 · function

```
bool GfRange2d::operator !=(const GfRange2f & other) const
```

AST · строки 354–356

```
355 Возвращает !(*this == other)
```

<a id="sym-758206"></a>

## GfRange2f::SetEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 58 · function

```
void GfRange2f::SetEmpty()
```

AST · строки 58–61

```
59 Записывает в _min[0] значение _min[1] = FLT_MAX
60 Записывает в _max[0] значение _max[1] = -FLT_MAX
```

<a id="sym-758207"></a>

## GfRange2f::GfRange2f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 64 · function

```
GfRange2f::GfRange2f()
```

Передаёт управление SetEmpty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–66

```
65 Вызывает SetEmpty()
```

<a id="sym-758208"></a>

## GfRange2f::GfRange2f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 69 · function

```
GfRange2f::GfRange2f(const GfVec2f & min,const GfVec2f & max)
```

AST · строки 69–72

```
70 Инициализирует — : _min(min), _max(max)
71 Пустое тело функции.
```

<a id="sym-758209"></a>

## GfRange2f::GfRange2f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 77 · prototype

```
GF_API GfRange2f::GfRange2f(class GfRange2d const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-758210"></a>

## GfRange2f::GetMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 80 · function

```
const GfVec2f & GfRange2f::GetMin() const
```

Границы Ctags · строки 80–80

```
80 Возвращает _min
```

<a id="sym-758211"></a>

## GfRange2f::GetMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 83 · function

```
const GfVec2f & GfRange2f::GetMax() const
```

Границы Ctags · строки 83–83

```
83 Возвращает _max
```

<a id="sym-758212"></a>

## GfRange2f::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 86 · function

```
GfVec2f GfRange2f::GetSize() const
```

AST · строки 86–86

```
86 Возвращает _max - _min
```

<a id="sym-758213"></a>

## GfRange2f::GetMidpoint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 91 · function

```
GfVec2f GfRange2f::GetMidpoint() const
```

AST · строки 91–94

```
92 Возвращает static_cast<ScalarType>(0.5) * _min + static_cast<ScalarType>(0.5) * _max
```

<a id="sym-758214"></a>

## GfRange2f::SetMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 97 · function

```
void GfRange2f::SetMin(const GfVec2f & min)
```

Выполняет присваивание _min из min. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–97

```
97 Записывает в _min значение min
```

<a id="sym-758215"></a>

## GfRange2f::SetMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 100 · function

```
void GfRange2f::SetMax(const GfVec2f & max)
```

Выполняет присваивание _max из max. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–100

```
100 Записывает в _max значение max
```

<a id="sym-758216"></a>

## GfRange2f::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 103 · function

```
bool GfRange2f::IsEmpty() const
```

AST · строки 103–105

```
104 Возвращает _min[0] > _max[0] || _min[1] > _max[1]
```

<a id="sym-758217"></a>

## GfRange2f::ExtendBy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 109 · function

```
void GfRange2f::ExtendBy(const GfVec2f & point)
```

Передаёт управление UnionWith с аргументами point. Сам вызов записан как отдельная инструкция.

AST · строки 109–109

```
109 Вызывает UnionWith(point)
```

<a id="sym-758218"></a>

## GfRange2f::ExtendBy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 113 · function

```
void GfRange2f::ExtendBy(const GfRange2f & range)
```

Передаёт управление UnionWith с аргументами range. Сам вызов записан как отдельная инструкция.

AST · строки 113–113

```
113 Вызывает UnionWith(range)
```

<a id="sym-758219"></a>

## GfRange2f::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 117 · function

```
bool GfRange2f::Contains(const GfVec2f & point) const
```

AST · строки 117–120

```
118 Возвращает (point[0] >= _min[0] && point[0] <= _max[0] && point[1] >= _min[1] && point[1] <= _max[1])
```

<a id="sym-758220"></a>

## GfRange2f::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 125 · function

```
bool GfRange2f::Contains(const GfRange2f & range) const
```

AST · строки 125–127

```
126 Возвращает Contains(range._min) && Contains(range._max)
```

<a id="sym-758221"></a>

## GfRange2f::IsInside

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 132 · function

```
bool GfRange2f::IsInside(const GfVec2f & point) const
```

Возвращает результат Contains с аргументами point. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–134

```
133 Возвращает Contains(point)
```

<a id="sym-758222"></a>

## GfRange2f::IsInside

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 140 · function

```
bool GfRange2f::IsInside(const GfRange2f & range) const
```

Возвращает результат Contains с аргументами range. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–142

```
141 Возвращает Contains(range)
```

<a id="sym-758223"></a>

## GfRange2f::IsOutside

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 147 · function

```
bool GfRange2f::IsOutside(const GfRange2f & range) const
```

AST · строки 147–150

```
148 Возвращает ((range._max[0] < _min[0] || range._min[0] > _max[0]) || (range._max[1] < _min[1] || range._min[1] > _max[1]))
```

<a id="sym-758224"></a>

## GfRange2f::GetUnion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 153 · function

```
GfRange2f GfRange2f::GetUnion(const GfRange2f & a,const GfRange2f & b)
```

AST · строки 153–158

```
154 Объявляет — GfRange2f res = a;
155 Вызывает _FindMin(res._min,b._min)
156 Вызывает _FindMax(res._max,b._max)
157 Возвращает res
```

<a id="sym-758225"></a>

## GfRange2f::UnionWith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 161 · function

```
const GfRange2f & GfRange2f::UnionWith(const GfRange2f & b)
```

Границы Ctags · строки 161–165

```
162 Вызывает _FindMin(_min,b._min)
163 Вызывает _FindMax(_max,b._max)
164 Возвращает *this
```

<a id="sym-758226"></a>

## GfRange2f::UnionWith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 168 · function

```
const GfRange2f & GfRange2f::UnionWith(const GfVec2f & b)
```

Границы Ctags · строки 168–172

```
169 Вызывает _FindMin(_min,b)
170 Вызывает _FindMax(_max,b)
171 Возвращает *this
```

<a id="sym-758227"></a>

## GfRange2f::Union

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 176 · function

```
GfRange2f GfRange2f::Union(const GfRange2f & a,const GfRange2f & b)
```

Возвращает результат GetUnion с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–178

```
177 Возвращает GetUnion(a, b)
```

<a id="sym-758228"></a>

## GfRange2f::Union

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 182 · function

```
const GfRange2f & GfRange2f::Union(const GfRange2f & b)
```

Возвращает результат UnionWith с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 182–184

```
183 Возвращает UnionWith(b)
```

<a id="sym-758229"></a>

## GfRange2f::Union

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 188 · function

```
const GfRange2f & GfRange2f::Union(const GfVec2f & b)
```

Возвращает результат UnionWith с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 188–190

```
189 Возвращает UnionWith(b)
```

<a id="sym-758230"></a>

## GfRange2f::GetIntersection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 193 · function

```
GfRange2f GfRange2f::GetIntersection(const GfRange2f & a,const GfRange2f & b)
```

AST · строки 193–198

```
194 Объявляет — GfRange2f res = a;
195 Вызывает _FindMax(res._min,b._min)
196 Вызывает _FindMin(res._max,b._max)
197 Возвращает res
```

<a id="sym-758231"></a>

## GfRange2f::Intersection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 202 · function

```
GfRange2f GfRange2f::Intersection(const GfRange2f & a,const GfRange2f & b)
```

Возвращает результат GetIntersection с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–204

```
203 Возвращает GetIntersection(a, b)
```

<a id="sym-758232"></a>

## GfRange2f::IntersectWith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 208 · function

```
const GfRange2f & GfRange2f::IntersectWith(const GfRange2f & b)
```

Границы Ctags · строки 208–212

```
209 Вызывает _FindMax(_min,b._min)
210 Вызывает _FindMin(_max,b._max)
211 Возвращает *this
```

<a id="sym-758233"></a>

## GfRange2f::Intersection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 217 · function

```
const GfRange2f & GfRange2f::Intersection(const GfRange2f & b)
```

Возвращает результат IntersectWith с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 217–219

```
218 Возвращает IntersectWith(b)
```

<a id="sym-758234"></a>

## GfRange2f::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 222 · function

```
GfRange2f & GfRange2f::operator +=(const GfRange2f & b)
```

Границы Ctags · строки 222–226

```
223 Обновляет _min операцией += с b._min
224 Обновляет _max операцией += с b._max
225 Возвращает *this
```

<a id="sym-758235"></a>

## GfRange2f::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 229 · function

```
GfRange2f & GfRange2f::operator -=(const GfRange2f & b)
```

Границы Ctags · строки 229–233

```
230 Обновляет _min операцией -= с b._max
231 Обновляет _max операцией -= с b._min
232 Возвращает *this
```

<a id="sym-758236"></a>

## GfRange2f::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 236 · function

```
GfRange2f & GfRange2f::operator *=(double m)
```

Границы Ctags · строки 236–246

```
237 Если (m > 0)
238   Обновляет _min операцией *= с m
239   Обновляет _max операцией *= с m
240 Иначе
241   Объявляет — GfVec2f tmp = _min;
242   Записывает в _min значение _max * m
243   Записывает в _max значение tmp * m
245 Возвращает *this
```

<a id="sym-758237"></a>

## GfRange2f::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 249 · function

```
GfRange2f & GfRange2f::operator /=(double m)
```

Границы Ctags · строки 249–251

```
250 Возвращает *this *= (1.0 / m)
```

<a id="sym-758238"></a>

## GfRange2f::operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 254 · function

```
GfRange2f GfRange2f::operator +(const GfRange2f & b) const
```

Возвращает результат GfRange2f с аргументами _min + b._min, _max + b._max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–256

```
255 Возвращает GfRange2f(_min + b._min, _max + b._max)
```

<a id="sym-758239"></a>

## GfRange2f::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 260 · function

```
GfRange2f GfRange2f::operator -(const GfRange2f & b) const
```

Возвращает результат GfRange2f с аргументами _min - b._max, _max - b._min. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–262

```
261 Возвращает GfRange2f(_min - b._max, _max - b._min)
```

<a id="sym-758240"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 265 · function

```
GfRange2f operator *(double m,const GfRange2f & r)
```

AST · строки 265–269

```
266 Возвращает (m > 0 ? GfRange2f(r._min*m, r._max*m) : GfRange2f(r._max*m, r._min*m))
```

<a id="sym-758241"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 272 · function

```
GfRange2f operator *(const GfRange2f & r,double m)
```

AST · строки 272–276

```
273 Возвращает (m > 0 ? GfRange2f(r._min*m, r._max*m) : GfRange2f(r._max*m, r._min*m))
```

<a id="sym-758242"></a>

## operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 279 · function

```
GfRange2f operator /(const GfRange2f & r,double m)
```

AST · строки 279–281

```
280 Возвращает r * (1.0 / m)
```

<a id="sym-758243"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 284 · function

```
size_t hash_value(const GfRange2f & r)
```

Возвращает результат TfHash::Combine с аргументами r._min, r._max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–286

```
285 Возвращает TfHash::Combine(r._min, r._max)
```

<a id="sym-758244"></a>

## GfRange2f::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 289 · function

```
bool GfRange2f::operator ==(const GfRange2f & b) const
```

AST · строки 289–291

```
290 Возвращает (_min == b._min && _max == b._max)
```

<a id="sym-758245"></a>

## GfRange2f::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 293 · function

```
bool GfRange2f::operator !=(const GfRange2f & b) const
```

AST · строки 293–295

```
294 Возвращает !(*this == b)
```

<a id="sym-758246"></a>

## GfRange2f::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 301 · prototype

```
GF_API bool GfRange2f::operator ==(const GfRange2d & other) const
```

Комментарий исходника

```
Compare this range to a GfRange2d.

The values must match exactly and it does exactly what you might
expect when comparing float and double values.
```

<a id="sym-758247"></a>

## GfRange2f::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 302 · prototype

```
GF_API bool GfRange2f::operator !=(const GfRange2d & other) const
```

[Разбор связанной реализации](symbols-0759.md#sym-758255)

<a id="sym-758248"></a>

## GfRange2f::GetDistanceSquared

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 306 · prototype

```
GF_API double GfRange2f::GetDistanceSquared(const GfVec2f & p) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758249"></a>

## GfRange2f::GetCorner

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 311 · prototype

```
GF_API GfVec2f GfRange2f::GetCorner(size_t i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758250"></a>

## GfRange2f::GetQuadrant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 316 · prototype

```
GF_API GfRange2f GfRange2f::GetQuadrant(size_t i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758251"></a>

## GfRange2f::_FindMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 327 · function

```
void GfRange2f::_FindMin(GfVec2f & dest,const GfVec2f & point)
```

AST · строки 327–330

```
328 Если (point[0] < dest[0])
328   Записывает в dest[0] значение point[0]
329 Если (point[1] < dest[1])
329   Записывает в dest[1] значение point[1]
```

<a id="sym-758252"></a>

## GfRange2f::_FindMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 333 · function

```
void GfRange2f::_FindMax(GfVec2f & dest,const GfVec2f & point)
```

AST · строки 333–336

```
334 Если (point[0] > dest[0])
334   Записывает в dest[0] значение point[0]
335 Если (point[1] > dest[1])
335   Записывает в dest[1] значение point[1]
```

<a id="sym-758253"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 341 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,GfRange2f const &)
```

Комментарий исходника

```
Output a GfRange2f.
\ingroup group_gf_DebuggingOutput
```

<a id="sym-758254"></a>

## GfRange2f::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 348 · function

```
PXR_NAMESPACE_CLOSE_SCOPE PXR_NAMESPACE_OPEN_SCOPE bool GfRange2f::operator ==(const GfRange2d & other) const
```

AST · строки 348–351

```
349 Возвращает _min == GfVec2f(other.GetMin()) && _max == GfVec2f(other.GetMax())
```

<a id="sym-758255"></a>

## GfRange2f::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range2f.h, строка 354 · function

```
bool GfRange2f::operator !=(const GfRange2d & other) const
```

AST · строки 354–356

```
355 Возвращает !(*this == other)
```

<a id="sym-758256"></a>

## GfRange3d::SetEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 58 · function

```
void GfRange3d::SetEmpty()
```

AST · строки 58–61

```
59 Записывает в _min[0] значение _min[1] = _min[2] = FLT_MAX
60 Записывает в _max[0] значение _max[1] = _max[2] = -FLT_MAX
```

<a id="sym-758257"></a>

## GfRange3d::GfRange3d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 64 · function

```
GfRange3d::GfRange3d()
```

Передаёт управление SetEmpty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–66

```
65 Вызывает SetEmpty()
```

<a id="sym-758258"></a>

## GfRange3d::GfRange3d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 69 · function

```
GfRange3d::GfRange3d(const GfVec3d & min,const GfVec3d & max)
```

AST · строки 69–72

```
70 Инициализирует — : _min(min), _max(max)
71 Пустое тело функции.
```

<a id="sym-758259"></a>

## GfRange3d::GfRange3d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 77 · prototype

```
GF_API GfRange3d::GfRange3d(class GfRange3f const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-758260"></a>

## GfRange3d::GetMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 80 · function

```
const GfVec3d & GfRange3d::GetMin() const
```

Границы Ctags · строки 80–80

```
80 Возвращает _min
```

<a id="sym-758261"></a>

## GfRange3d::GetMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 83 · function

```
const GfVec3d & GfRange3d::GetMax() const
```

Границы Ctags · строки 83–83

```
83 Возвращает _max
```

<a id="sym-758262"></a>

## GfRange3d::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 86 · function

```
GfVec3d GfRange3d::GetSize() const
```

AST · строки 86–86

```
86 Возвращает _max - _min
```

<a id="sym-758263"></a>

## GfRange3d::GetMidpoint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 91 · function

```
GfVec3d GfRange3d::GetMidpoint() const
```

AST · строки 91–94

```
92 Возвращает static_cast<ScalarType>(0.5) * _min + static_cast<ScalarType>(0.5) * _max
```

<a id="sym-758264"></a>

## GfRange3d::SetMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 97 · function

```
void GfRange3d::SetMin(const GfVec3d & min)
```

Выполняет присваивание _min из min. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–97

```
97 Записывает в _min значение min
```

<a id="sym-758265"></a>

## GfRange3d::SetMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 100 · function

```
void GfRange3d::SetMax(const GfVec3d & max)
```

Выполняет присваивание _max из max. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–100

```
100 Записывает в _max значение max
```

<a id="sym-758266"></a>

## GfRange3d::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 103 · function

```
bool GfRange3d::IsEmpty() const
```

AST · строки 103–105

```
104 Возвращает _min[0] > _max[0] || _min[1] > _max[1] || _min[2] > _max[2]
```

<a id="sym-758267"></a>

## GfRange3d::ExtendBy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 109 · function

```
void GfRange3d::ExtendBy(const GfVec3d & point)
```

Передаёт управление UnionWith с аргументами point. Сам вызов записан как отдельная инструкция.

AST · строки 109–109

```
109 Вызывает UnionWith(point)
```

<a id="sym-758268"></a>

## GfRange3d::ExtendBy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 113 · function

```
void GfRange3d::ExtendBy(const GfRange3d & range)
```

Передаёт управление UnionWith с аргументами range. Сам вызов записан как отдельная инструкция.

AST · строки 113–113

```
113 Вызывает UnionWith(range)
```

<a id="sym-758269"></a>

## GfRange3d::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 117 · function

```
bool GfRange3d::Contains(const GfVec3d & point) const
```

AST · строки 117–121

```
118 Возвращает (point[0] >= _min[0] && point[0] <= _max[0] && point[1] >= _min[1] && point[1] <= _max[1] && point[2] >= _min[2] && point[2] <= _max[2])
```

<a id="sym-758270"></a>

## GfRange3d::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 126 · function

```
bool GfRange3d::Contains(const GfRange3d & range) const
```

AST · строки 126–128

```
127 Возвращает Contains(range._min) && Contains(range._max)
```

<a id="sym-758271"></a>

## GfRange3d::IsInside

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 133 · function

```
bool GfRange3d::IsInside(const GfVec3d & point) const
```

Возвращает результат Contains с аргументами point. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–135

```
134 Возвращает Contains(point)
```

<a id="sym-758272"></a>

## GfRange3d::IsInside

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 141 · function

```
bool GfRange3d::IsInside(const GfRange3d & range) const
```

Возвращает результат Contains с аргументами range. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–143

```
142 Возвращает Contains(range)
```

<a id="sym-758273"></a>

## GfRange3d::IsOutside

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 148 · function

```
bool GfRange3d::IsOutside(const GfRange3d & range) const
```

AST · строки 148–152

```
149 Возвращает ((range._max[0] < _min[0] || range._min[0] > _max[0]) || (range._max[1] < _min[1] || range._min[1] > _max[1]) || (range._max[2] < _min[2] || range._min[2] > _max[2]))
```

<a id="sym-758274"></a>

## GfRange3d::GetUnion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 155 · function

```
GfRange3d GfRange3d::GetUnion(const GfRange3d & a,const GfRange3d & b)
```

AST · строки 155–160

```
156 Объявляет — GfRange3d res = a;
157 Вызывает _FindMin(res._min,b._min)
158 Вызывает _FindMax(res._max,b._max)
159 Возвращает res
```

<a id="sym-758275"></a>

## GfRange3d::UnionWith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 163 · function

```
const GfRange3d & GfRange3d::UnionWith(const GfRange3d & b)
```

Границы Ctags · строки 163–167

```
164 Вызывает _FindMin(_min,b._min)
165 Вызывает _FindMax(_max,b._max)
166 Возвращает *this
```

<a id="sym-758276"></a>

## GfRange3d::UnionWith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 170 · function

```
const GfRange3d & GfRange3d::UnionWith(const GfVec3d & b)
```

Границы Ctags · строки 170–174

```
171 Вызывает _FindMin(_min,b)
172 Вызывает _FindMax(_max,b)
173 Возвращает *this
```

<a id="sym-758277"></a>

## GfRange3d::Union

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 178 · function

```
GfRange3d GfRange3d::Union(const GfRange3d & a,const GfRange3d & b)
```

Возвращает результат GetUnion с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–180

```
179 Возвращает GetUnion(a, b)
```

<a id="sym-758278"></a>

## GfRange3d::Union

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 184 · function

```
const GfRange3d & GfRange3d::Union(const GfRange3d & b)
```

Возвращает результат UnionWith с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 184–186

```
185 Возвращает UnionWith(b)
```

<a id="sym-758279"></a>

## GfRange3d::Union

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 190 · function

```
const GfRange3d & GfRange3d::Union(const GfVec3d & b)
```

Возвращает результат UnionWith с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 190–192

```
191 Возвращает UnionWith(b)
```

<a id="sym-758280"></a>

## GfRange3d::GetIntersection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 195 · function

```
GfRange3d GfRange3d::GetIntersection(const GfRange3d & a,const GfRange3d & b)
```

AST · строки 195–200

```
196 Объявляет — GfRange3d res = a;
197 Вызывает _FindMax(res._min,b._min)
198 Вызывает _FindMin(res._max,b._max)
199 Возвращает res
```

<a id="sym-758281"></a>

## GfRange3d::Intersection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 204 · function

```
GfRange3d GfRange3d::Intersection(const GfRange3d & a,const GfRange3d & b)
```

Возвращает результат GetIntersection с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–206

```
205 Возвращает GetIntersection(a, b)
```

<a id="sym-758282"></a>

## GfRange3d::IntersectWith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 210 · function

```
const GfRange3d & GfRange3d::IntersectWith(const GfRange3d & b)
```

Границы Ctags · строки 210–214

```
211 Вызывает _FindMax(_min,b._min)
212 Вызывает _FindMin(_max,b._max)
213 Возвращает *this
```

<a id="sym-758283"></a>

## GfRange3d::Intersection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 219 · function

```
const GfRange3d & GfRange3d::Intersection(const GfRange3d & b)
```

Возвращает результат IntersectWith с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 219–221

```
220 Возвращает IntersectWith(b)
```

<a id="sym-758284"></a>

## GfRange3d::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 224 · function

```
GfRange3d & GfRange3d::operator +=(const GfRange3d & b)
```

Границы Ctags · строки 224–228

```
225 Обновляет _min операцией += с b._min
226 Обновляет _max операцией += с b._max
227 Возвращает *this
```

<a id="sym-758285"></a>

## GfRange3d::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 231 · function

```
GfRange3d & GfRange3d::operator -=(const GfRange3d & b)
```

Границы Ctags · строки 231–235

```
232 Обновляет _min операцией -= с b._max
233 Обновляет _max операцией -= с b._min
234 Возвращает *this
```

<a id="sym-758286"></a>

## GfRange3d::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 238 · function

```
GfRange3d & GfRange3d::operator *=(double m)
```

Границы Ctags · строки 238–248

```
239 Если (m > 0)
240   Обновляет _min операцией *= с m
241   Обновляет _max операцией *= с m
242 Иначе
243   Объявляет — GfVec3d tmp = _min;
244   Записывает в _min значение _max * m
245   Записывает в _max значение tmp * m
247 Возвращает *this
```

<a id="sym-758287"></a>

## GfRange3d::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 251 · function

```
GfRange3d & GfRange3d::operator /=(double m)
```

Границы Ctags · строки 251–253

```
252 Возвращает *this *= (1.0 / m)
```

<a id="sym-758288"></a>

## GfRange3d::operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 256 · function

```
GfRange3d GfRange3d::operator +(const GfRange3d & b) const
```

Возвращает результат GfRange3d с аргументами _min + b._min, _max + b._max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–258

```
257 Возвращает GfRange3d(_min + b._min, _max + b._max)
```

<a id="sym-758289"></a>

## GfRange3d::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 262 · function

```
GfRange3d GfRange3d::operator -(const GfRange3d & b) const
```

Возвращает результат GfRange3d с аргументами _min - b._max, _max - b._min. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–264

```
263 Возвращает GfRange3d(_min - b._max, _max - b._min)
```

<a id="sym-758290"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 267 · function

```
GfRange3d operator *(double m,const GfRange3d & r)
```

AST · строки 267–271

```
268 Возвращает (m > 0 ? GfRange3d(r._min*m, r._max*m) : GfRange3d(r._max*m, r._min*m))
```

<a id="sym-758291"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 274 · function

```
GfRange3d operator *(const GfRange3d & r,double m)
```

AST · строки 274–278

```
275 Возвращает (m > 0 ? GfRange3d(r._min*m, r._max*m) : GfRange3d(r._max*m, r._min*m))
```

<a id="sym-758292"></a>

## operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 281 · function

```
GfRange3d operator /(const GfRange3d & r,double m)
```

AST · строки 281–283

```
282 Возвращает r * (1.0 / m)
```

<a id="sym-758293"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 286 · function

```
size_t hash_value(const GfRange3d & r)
```

Возвращает результат TfHash::Combine с аргументами r._min, r._max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–288

```
287 Возвращает TfHash::Combine(r._min, r._max)
```

<a id="sym-758294"></a>

## GfRange3d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 291 · function

```
bool GfRange3d::operator ==(const GfRange3d & b) const
```

AST · строки 291–293

```
292 Возвращает (_min == b._min && _max == b._max)
```

<a id="sym-758295"></a>

## GfRange3d::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 295 · function

```
bool GfRange3d::operator !=(const GfRange3d & b) const
```

AST · строки 295–297

```
296 Возвращает !(*this == b)
```

<a id="sym-758296"></a>

## GfRange3d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 303 · prototype

```
GF_API bool GfRange3d::operator ==(const GfRange3f & other) const
```

Комментарий исходника

```
Compare this range to a GfRange3f.

The values must match exactly and it does exactly what you might
expect when comparing float and double values.
```

<a id="sym-758297"></a>

## GfRange3d::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 304 · prototype

```
GF_API bool GfRange3d::operator !=(const GfRange3f & other) const
```

[Разбор связанной реализации](symbols-0759.md#sym-758305)

<a id="sym-758298"></a>

## GfRange3d::GetDistanceSquared

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 308 · prototype

```
GF_API double GfRange3d::GetDistanceSquared(const GfVec3d & p) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758299"></a>

## GfRange3d::GetCorner

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 314 · prototype

```
GF_API GfVec3d GfRange3d::GetCorner(size_t i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758300"></a>

## GfRange3d::GetOctant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 320 · prototype

```
GF_API GfRange3d GfRange3d::GetOctant(size_t i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758301"></a>

## GfRange3d::_FindMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 331 · function

```
void GfRange3d::_FindMin(GfVec3d & dest,const GfVec3d & point)
```

AST · строки 331–335

```
332 Если (point[0] < dest[0])
332   Записывает в dest[0] значение point[0]
333 Если (point[1] < dest[1])
333   Записывает в dest[1] значение point[1]
334 Если (point[2] < dest[2])
334   Записывает в dest[2] значение point[2]
```

<a id="sym-758302"></a>

## GfRange3d::_FindMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 338 · function

```
void GfRange3d::_FindMax(GfVec3d & dest,const GfVec3d & point)
```

AST · строки 338–342

```
339 Если (point[0] > dest[0])
339   Записывает в dest[0] значение point[0]
340 Если (point[1] > dest[1])
340   Записывает в dest[1] значение point[1]
341 Если (point[2] > dest[2])
341   Записывает в dest[2] значение point[2]
```

<a id="sym-758303"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 347 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,GfRange3d const &)
```

Комментарий исходника

```
Output a GfRange3d.
\ingroup group_gf_DebuggingOutput
```

<a id="sym-758304"></a>

## GfRange3d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 354 · function

```
PXR_NAMESPACE_CLOSE_SCOPE PXR_NAMESPACE_OPEN_SCOPE bool GfRange3d::operator ==(const GfRange3f & other) const
```

AST · строки 354–357

```
355 Возвращает _min == GfVec3d(other.GetMin()) && _max == GfVec3d(other.GetMax())
```

<a id="sym-758305"></a>

## GfRange3d::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3d.h, строка 360 · function

```
bool GfRange3d::operator !=(const GfRange3f & other) const
```

AST · строки 360–362

```
361 Возвращает !(*this == other)
```

<a id="sym-758306"></a>

## GfRange3f::SetEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 58 · function

```
void GfRange3f::SetEmpty()
```

AST · строки 58–61

```
59 Записывает в _min[0] значение _min[1] = _min[2] = FLT_MAX
60 Записывает в _max[0] значение _max[1] = _max[2] = -FLT_MAX
```

<a id="sym-758307"></a>

## GfRange3f::GfRange3f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 64 · function

```
GfRange3f::GfRange3f()
```

Передаёт управление SetEmpty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–66

```
65 Вызывает SetEmpty()
```

<a id="sym-758308"></a>

## GfRange3f::GfRange3f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 69 · function

```
GfRange3f::GfRange3f(const GfVec3f & min,const GfVec3f & max)
```

AST · строки 69–72

```
70 Инициализирует — : _min(min), _max(max)
71 Пустое тело функции.
```

<a id="sym-758309"></a>

## GfRange3f::GfRange3f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 77 · prototype

```
GF_API GfRange3f::GfRange3f(class GfRange3d const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-758310"></a>

## GfRange3f::GetMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 80 · function

```
const GfVec3f & GfRange3f::GetMin() const
```

Границы Ctags · строки 80–80

```
80 Возвращает _min
```

<a id="sym-758311"></a>

## GfRange3f::GetMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 83 · function

```
const GfVec3f & GfRange3f::GetMax() const
```

Границы Ctags · строки 83–83

```
83 Возвращает _max
```

<a id="sym-758312"></a>

## GfRange3f::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 86 · function

```
GfVec3f GfRange3f::GetSize() const
```

AST · строки 86–86

```
86 Возвращает _max - _min
```

<a id="sym-758313"></a>

## GfRange3f::GetMidpoint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 91 · function

```
GfVec3f GfRange3f::GetMidpoint() const
```

AST · строки 91–94

```
92 Возвращает static_cast<ScalarType>(0.5) * _min + static_cast<ScalarType>(0.5) * _max
```

<a id="sym-758314"></a>

## GfRange3f::SetMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 97 · function

```
void GfRange3f::SetMin(const GfVec3f & min)
```

Выполняет присваивание _min из min. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–97

```
97 Записывает в _min значение min
```

<a id="sym-758315"></a>

## GfRange3f::SetMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 100 · function

```
void GfRange3f::SetMax(const GfVec3f & max)
```

Выполняет присваивание _max из max. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–100

```
100 Записывает в _max значение max
```

<a id="sym-758316"></a>

## GfRange3f::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 103 · function

```
bool GfRange3f::IsEmpty() const
```

AST · строки 103–105

```
104 Возвращает _min[0] > _max[0] || _min[1] > _max[1] || _min[2] > _max[2]
```

<a id="sym-758317"></a>

## GfRange3f::ExtendBy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 109 · function

```
void GfRange3f::ExtendBy(const GfVec3f & point)
```

Передаёт управление UnionWith с аргументами point. Сам вызов записан как отдельная инструкция.

AST · строки 109–109

```
109 Вызывает UnionWith(point)
```

<a id="sym-758318"></a>

## GfRange3f::ExtendBy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 113 · function

```
void GfRange3f::ExtendBy(const GfRange3f & range)
```

Передаёт управление UnionWith с аргументами range. Сам вызов записан как отдельная инструкция.

AST · строки 113–113

```
113 Вызывает UnionWith(range)
```

<a id="sym-758319"></a>

## GfRange3f::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 117 · function

```
bool GfRange3f::Contains(const GfVec3f & point) const
```

AST · строки 117–121

```
118 Возвращает (point[0] >= _min[0] && point[0] <= _max[0] && point[1] >= _min[1] && point[1] <= _max[1] && point[2] >= _min[2] && point[2] <= _max[2])
```

<a id="sym-758320"></a>

## GfRange3f::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 126 · function

```
bool GfRange3f::Contains(const GfRange3f & range) const
```

AST · строки 126–128

```
127 Возвращает Contains(range._min) && Contains(range._max)
```

<a id="sym-758321"></a>

## GfRange3f::IsInside

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 133 · function

```
bool GfRange3f::IsInside(const GfVec3f & point) const
```

Возвращает результат Contains с аргументами point. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–135

```
134 Возвращает Contains(point)
```

<a id="sym-758322"></a>

## GfRange3f::IsInside

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 141 · function

```
bool GfRange3f::IsInside(const GfRange3f & range) const
```

Возвращает результат Contains с аргументами range. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–143

```
142 Возвращает Contains(range)
```

<a id="sym-758323"></a>

## GfRange3f::IsOutside

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 148 · function

```
bool GfRange3f::IsOutside(const GfRange3f & range) const
```

AST · строки 148–152

```
149 Возвращает ((range._max[0] < _min[0] || range._min[0] > _max[0]) || (range._max[1] < _min[1] || range._min[1] > _max[1]) || (range._max[2] < _min[2] || range._min[2] > _max[2]))
```

<a id="sym-758324"></a>

## GfRange3f::GetUnion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 155 · function

```
GfRange3f GfRange3f::GetUnion(const GfRange3f & a,const GfRange3f & b)
```

AST · строки 155–160

```
156 Объявляет — GfRange3f res = a;
157 Вызывает _FindMin(res._min,b._min)
158 Вызывает _FindMax(res._max,b._max)
159 Возвращает res
```

<a id="sym-758325"></a>

## GfRange3f::UnionWith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 163 · function

```
const GfRange3f & GfRange3f::UnionWith(const GfRange3f & b)
```

Границы Ctags · строки 163–167

```
164 Вызывает _FindMin(_min,b._min)
165 Вызывает _FindMax(_max,b._max)
166 Возвращает *this
```

<a id="sym-758326"></a>

## GfRange3f::UnionWith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 170 · function

```
const GfRange3f & GfRange3f::UnionWith(const GfVec3f & b)
```

Границы Ctags · строки 170–174

```
171 Вызывает _FindMin(_min,b)
172 Вызывает _FindMax(_max,b)
173 Возвращает *this
```

<a id="sym-758327"></a>

## GfRange3f::Union

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 178 · function

```
GfRange3f GfRange3f::Union(const GfRange3f & a,const GfRange3f & b)
```

Возвращает результат GetUnion с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–180

```
179 Возвращает GetUnion(a, b)
```

<a id="sym-758328"></a>

## GfRange3f::Union

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 184 · function

```
const GfRange3f & GfRange3f::Union(const GfRange3f & b)
```

Возвращает результат UnionWith с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 184–186

```
185 Возвращает UnionWith(b)
```

<a id="sym-758329"></a>

## GfRange3f::Union

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 190 · function

```
const GfRange3f & GfRange3f::Union(const GfVec3f & b)
```

Возвращает результат UnionWith с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 190–192

```
191 Возвращает UnionWith(b)
```

<a id="sym-758330"></a>

## GfRange3f::GetIntersection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 195 · function

```
GfRange3f GfRange3f::GetIntersection(const GfRange3f & a,const GfRange3f & b)
```

AST · строки 195–200

```
196 Объявляет — GfRange3f res = a;
197 Вызывает _FindMax(res._min,b._min)
198 Вызывает _FindMin(res._max,b._max)
199 Возвращает res
```

<a id="sym-758331"></a>

## GfRange3f::Intersection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 204 · function

```
GfRange3f GfRange3f::Intersection(const GfRange3f & a,const GfRange3f & b)
```

Возвращает результат GetIntersection с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–206

```
205 Возвращает GetIntersection(a, b)
```

<a id="sym-758332"></a>

## GfRange3f::IntersectWith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 210 · function

```
const GfRange3f & GfRange3f::IntersectWith(const GfRange3f & b)
```

Границы Ctags · строки 210–214

```
211 Вызывает _FindMax(_min,b._min)
212 Вызывает _FindMin(_max,b._max)
213 Возвращает *this
```

<a id="sym-758333"></a>

## GfRange3f::Intersection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 219 · function

```
const GfRange3f & GfRange3f::Intersection(const GfRange3f & b)
```

Возвращает результат IntersectWith с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 219–221

```
220 Возвращает IntersectWith(b)
```

<a id="sym-758334"></a>

## GfRange3f::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 224 · function

```
GfRange3f & GfRange3f::operator +=(const GfRange3f & b)
```

Границы Ctags · строки 224–228

```
225 Обновляет _min операцией += с b._min
226 Обновляет _max операцией += с b._max
227 Возвращает *this
```

<a id="sym-758335"></a>

## GfRange3f::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 231 · function

```
GfRange3f & GfRange3f::operator -=(const GfRange3f & b)
```

Границы Ctags · строки 231–235

```
232 Обновляет _min операцией -= с b._max
233 Обновляет _max операцией -= с b._min
234 Возвращает *this
```

<a id="sym-758336"></a>

## GfRange3f::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 238 · function

```
GfRange3f & GfRange3f::operator *=(double m)
```

Границы Ctags · строки 238–248

```
239 Если (m > 0)
240   Обновляет _min операцией *= с m
241   Обновляет _max операцией *= с m
242 Иначе
243   Объявляет — GfVec3f tmp = _min;
244   Записывает в _min значение _max * m
245   Записывает в _max значение tmp * m
247 Возвращает *this
```

<a id="sym-758337"></a>

## GfRange3f::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 251 · function

```
GfRange3f & GfRange3f::operator /=(double m)
```

Границы Ctags · строки 251–253

```
252 Возвращает *this *= (1.0 / m)
```

<a id="sym-758338"></a>

## GfRange3f::operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 256 · function

```
GfRange3f GfRange3f::operator +(const GfRange3f & b) const
```

Возвращает результат GfRange3f с аргументами _min + b._min, _max + b._max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–258

```
257 Возвращает GfRange3f(_min + b._min, _max + b._max)
```

<a id="sym-758339"></a>

## GfRange3f::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 262 · function

```
GfRange3f GfRange3f::operator -(const GfRange3f & b) const
```

Возвращает результат GfRange3f с аргументами _min - b._max, _max - b._min. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–264

```
263 Возвращает GfRange3f(_min - b._max, _max - b._min)
```

<a id="sym-758340"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 267 · function

```
GfRange3f operator *(double m,const GfRange3f & r)
```

AST · строки 267–271

```
268 Возвращает (m > 0 ? GfRange3f(r._min*m, r._max*m) : GfRange3f(r._max*m, r._min*m))
```

<a id="sym-758341"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 274 · function

```
GfRange3f operator *(const GfRange3f & r,double m)
```

AST · строки 274–278

```
275 Возвращает (m > 0 ? GfRange3f(r._min*m, r._max*m) : GfRange3f(r._max*m, r._min*m))
```

<a id="sym-758342"></a>

## operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 281 · function

```
GfRange3f operator /(const GfRange3f & r,double m)
```

AST · строки 281–283

```
282 Возвращает r * (1.0 / m)
```

<a id="sym-758343"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 286 · function

```
size_t hash_value(const GfRange3f & r)
```

Возвращает результат TfHash::Combine с аргументами r._min, r._max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–288

```
287 Возвращает TfHash::Combine(r._min, r._max)
```

<a id="sym-758344"></a>

## GfRange3f::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 291 · function

```
bool GfRange3f::operator ==(const GfRange3f & b) const
```

AST · строки 291–293

```
292 Возвращает (_min == b._min && _max == b._max)
```

<a id="sym-758345"></a>

## GfRange3f::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 295 · function

```
bool GfRange3f::operator !=(const GfRange3f & b) const
```

AST · строки 295–297

```
296 Возвращает !(*this == b)
```

<a id="sym-758346"></a>

## GfRange3f::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 303 · prototype

```
GF_API bool GfRange3f::operator ==(const GfRange3d & other) const
```

Комментарий исходника

```
Compare this range to a GfRange3d.

The values must match exactly and it does exactly what you might
expect when comparing float and double values.
```

<a id="sym-758347"></a>

## GfRange3f::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 304 · prototype

```
GF_API bool GfRange3f::operator !=(const GfRange3d & other) const
```

[Разбор связанной реализации](symbols-0759.md#sym-758355)

<a id="sym-758348"></a>

## GfRange3f::GetDistanceSquared

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 308 · prototype

```
GF_API double GfRange3f::GetDistanceSquared(const GfVec3f & p) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758349"></a>

## GfRange3f::GetCorner

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 314 · prototype

```
GF_API GfVec3f GfRange3f::GetCorner(size_t i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758350"></a>

## GfRange3f::GetOctant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 320 · prototype

```
GF_API GfRange3f GfRange3f::GetOctant(size_t i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758351"></a>

## GfRange3f::_FindMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 331 · function

```
void GfRange3f::_FindMin(GfVec3f & dest,const GfVec3f & point)
```

AST · строки 331–335

```
332 Если (point[0] < dest[0])
332   Записывает в dest[0] значение point[0]
333 Если (point[1] < dest[1])
333   Записывает в dest[1] значение point[1]
334 Если (point[2] < dest[2])
334   Записывает в dest[2] значение point[2]
```

<a id="sym-758352"></a>

## GfRange3f::_FindMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 338 · function

```
void GfRange3f::_FindMax(GfVec3f & dest,const GfVec3f & point)
```

AST · строки 338–342

```
339 Если (point[0] > dest[0])
339   Записывает в dest[0] значение point[0]
340 Если (point[1] > dest[1])
340   Записывает в dest[1] значение point[1]
341 Если (point[2] > dest[2])
341   Записывает в dest[2] значение point[2]
```

<a id="sym-758353"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 347 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,GfRange3f const &)
```

Комментарий исходника

```
Output a GfRange3f.
\ingroup group_gf_DebuggingOutput
```

<a id="sym-758354"></a>

## GfRange3f::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 354 · function

```
PXR_NAMESPACE_CLOSE_SCOPE PXR_NAMESPACE_OPEN_SCOPE bool GfRange3f::operator ==(const GfRange3d & other) const
```

AST · строки 354–357

```
355 Возвращает _min == GfVec3f(other.GetMin()) && _max == GfVec3f(other.GetMax())
```

<a id="sym-758355"></a>

## GfRange3f::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/range3f.h, строка 360 · function

```
bool GfRange3f::operator !=(const GfRange3d & other) const
```

AST · строки 360–362

```
361 Возвращает !(*this == other)
```

<a id="sym-758356"></a>

## GfRay::GfRay

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ray.h, строка 49 · function

```
GfRay::GfRay()
```

AST · строки 49–50

```
49 Пустое тело функции.
```

<a id="sym-758357"></a>

## GfRay::GfRay

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ray.h, строка 53 · function

```
GfRay::GfRay(const GfVec3d & startPoint,const GfVec3d & direction)
```

Передаёт управление SetPointAndDirection с аргументами startPoint, direction. Сам вызов записан как отдельная инструкция.

AST · строки 53–55

```
54 Вызывает SetPointAndDirection(startPoint, direction)
```

<a id="sym-758358"></a>

## GfRay::SetPointAndDirection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ray.h, строка 59 · prototype

```
GF_API void GfRay::SetPointAndDirection(const GfVec3d & startPoint,const GfVec3d & direction)
```

Реализация для этой записи пока не установлена.

<a id="sym-758359"></a>

## GfRay::SetEnds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ray.h, строка 64 · prototype

```
GF_API void GfRay::SetEnds(const GfVec3d & startPoint,const GfVec3d & endPoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-758360"></a>

## GfRay::GetStartPoint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ray.h, строка 67 · function

```
const GfVec3d & GfRay::GetStartPoint() const
```

Границы Ctags · строки 67–69

```
68 Возвращает _startPoint
```

<a id="sym-758361"></a>

## GfRay::GetDirection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ray.h, строка 73 · function

```
const GfVec3d & GfRay::GetDirection() const
```

Границы Ctags · строки 73–75

```
74 Возвращает _direction
```

<a id="sym-758362"></a>

## GfRay::GetPoint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ray.h, строка 79 · function

```
GfVec3d GfRay::GetPoint(double distance) const
```

AST · строки 79–81

```
80 Возвращает _startPoint + distance * _direction
```

<a id="sym-758363"></a>

## GfRay::Transform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ray.h, строка 85 · prototype

```
GF_API GfRay & GfRay::Transform(const GfMatrix4d & matrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-758364"></a>

## GfRay::FindClosestPoint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ray.h, строка 91 · prototype

```
GF_API GfVec3d GfRay::FindClosestPoint(const GfVec3d & point,double * rayDistance=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758365"></a>

## GfRay::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ray.h, строка 96 · function

```
bool GfRay::operator ==(const GfRay & r) const
```

AST · строки 96–99

```
97 Возвращает (_startPoint == r._startPoint && _direction == r._direction)
```

<a id="sym-758366"></a>

## GfRay::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ray.h, строка 103 · function

```
bool GfRay::operator !=(const GfRay & r) const
```

AST · строки 103–105

```
104 Возвращает ! (*this == r)
```

<a id="sym-758367"></a>

## GfRay::Intersect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ray.h, строка 135 · prototype

```
GF_API bool GfRay::Intersect(const GfVec3d & p0,const GfVec3d & p1,const GfVec3d & p2,double * distance=NULL,GfVec3d * barycentricCoords=NULL,bool * frontFacing=NULL,double maxDist=std::numeric_limits<double>::infinity ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758368"></a>

## GfRay::Intersect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ray.h, строка 152 · prototype

```
GF_API bool GfRay::Intersect(const GfPlane & plane,double * distance=NULL,bool * frontFacing=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758369"></a>

## GfRay::Intersect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ray.h, строка 160 · prototype

```
GF_API bool GfRay::Intersect(const GfRange3d & box,double * enterDistance=NULL,double * exitDistance=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758370"></a>

## GfRay::Intersect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ray.h, строка 169 · prototype

```
GF_API bool GfRay::Intersect(const GfBBox3d & box,double * enterDistance=NULL,double * exitDistance=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758371"></a>

## GfRay::Intersect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ray.h, строка 178 · prototype

```
GF_API bool GfRay::Intersect(const GfVec3d & center,double radius,double * enterDistance=NULL,double * exitDistance=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758372"></a>

## GfRay::Intersect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ray.h, строка 191 · prototype

```
GF_API bool GfRay::Intersect(const GfVec3d & origin,const GfVec3d & axis,const double radius,double * enterDistance=NULL,double * exitDistance=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758373"></a>

## GfRay::Intersect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ray.h, строка 207 · prototype

```
GF_API bool GfRay::Intersect(const GfVec3d & origin,const GfVec3d & axis,const double radius,const double height,double * enterDistance=NULL,double * exitDistance=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758374"></a>

## GfRay::_SolveQuadratic

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ray.h, строка 228 · prototype

```
bool GfRay::_SolveQuadratic(const double a,const double b,const double c,double * enterDistance=NULL,double * exitDistance=NULL) const
```

Комментарий исходника

```
Solves the quadratic equation returning the solutions, if defined, in
\p enterDistance and \p exitDistance, where \p enterDistance is less
than or equal to \p exitDistance.
```

<a id="sym-758375"></a>

## GfFindClosestPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ray.h, строка 248 · prototype

```
GF_API bool GfFindClosestPoints(const GfRay & ray,const GfLine & line,GfVec3d * rayPoint=nullptr,GfVec3d * linePoint=nullptr,double * rayDistance=nullptr,double * lineDistance=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-758376"></a>

## GfFindClosestPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ray.h, строка 262 · prototype

```
GF_API bool GfFindClosestPoints(const GfRay & ray,const GfLineSeg & seg,GfVec3d * rayPoint=nullptr,GfVec3d * segPoint=nullptr,double * rayDistance=nullptr,double * segDistance=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-758377"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ray.h, строка 270 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,const GfRay &)
```

Комментарий исходника

```
Output a GfRay using the format [(x y z) >> (x y z)].
\ingroup group_gf_DebuggingOutput
```

<a id="sym-758378"></a>

## GfRect2i::GfRect2i

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 46 · function

```
GfRect2i::GfRect2i()
```

AST · строки 46–48

```
46 Инициализирует — : _min(0,0), _max(-1,-1)
47 Пустое тело функции.
```

<a id="sym-758379"></a>

## GfRect2i::GfRect2i

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 51 · function

```
GfRect2i::GfRect2i(const GfVec2i & min,const GfVec2i & max)
```

AST · строки 51–54

```
52 Инициализирует — : _min(min), _max(max)
53 Пустое тело функции.
```

<a id="sym-758380"></a>

## GfRect2i::GfRect2i

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 58 · function

```
GfRect2i::GfRect2i(const GfVec2i & min,int width,int height)
```

AST · строки 58–61

```
59 Инициализирует — : _min(min), _max(min + GfVec2i(width-1, height-1))
60 Пустое тело функции.
```

<a id="sym-758381"></a>

## GfRect2i::IsNull

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 77 · function

```
bool GfRect2i::IsNull() const
```

AST · строки 77–79

```
78 Возвращает GetWidth() == 0 && GetHeight() == 0
```

<a id="sym-758382"></a>

## GfRect2i::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 87 · function

```
bool GfRect2i::IsEmpty() const
```

AST · строки 87–89

```
88 Возвращает GetWidth() <= 0 || GetHeight() <= 0
```

<a id="sym-758383"></a>

## GfRect2i::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 92 · function

```
bool GfRect2i::IsValid() const
```

AST · строки 92–94

```
93 Возвращает !IsEmpty()
```

<a id="sym-758384"></a>

## GfRect2i::GetNormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 103 · prototype

```
GF_API GfRect2i GfRect2i::GetNormalized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-758385"></a>

## GfRect2i::GetMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 106 · function

```
const GfVec2i & GfRect2i::GetMin() const
```

Границы Ctags · строки 106–108

```
107 Возвращает _min
```

<a id="sym-758386"></a>

## GfRect2i::GetMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 111 · function

```
const GfVec2i & GfRect2i::GetMax() const
```

Границы Ctags · строки 111–113

```
112 Возвращает _max
```

<a id="sym-758387"></a>

## GfRect2i::GetMinX

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 117 · function

```
int GfRect2i::GetMinX() const
```

Возвращает результат индексирования _min значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа _min.

AST · строки 117–119

```
118 Возвращает _min[0]
```

<a id="sym-758388"></a>

## GfRect2i::SetMinX

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 123 · function

```
void GfRect2i::SetMinX(int x)
```

AST · строки 123–125

```
124 Записывает в _min[0] значение x
```

<a id="sym-758389"></a>

## GfRect2i::GetMaxX

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 129 · function

```
int GfRect2i::GetMaxX() const
```

Возвращает результат индексирования _max значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа _max.

AST · строки 129–131

```
130 Возвращает _max[0]
```

<a id="sym-758390"></a>

## GfRect2i::SetMaxX

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 134 · function

```
void GfRect2i::SetMaxX(int x)
```

AST · строки 134–136

```
135 Записывает в _max[0] значение x
```

<a id="sym-758391"></a>

## GfRect2i::GetMinY

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 140 · function

```
int GfRect2i::GetMinY() const
```

Возвращает результат индексирования _min значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа _min.

AST · строки 140–142

```
141 Возвращает _min[1]
```

<a id="sym-758392"></a>

## GfRect2i::SetMinY

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 146 · function

```
void GfRect2i::SetMinY(int y)
```

AST · строки 146–148

```
147 Записывает в _min[1] значение y
```

<a id="sym-758393"></a>

## GfRect2i::GetMaxY

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 151 · function

```
int GfRect2i::GetMaxY() const
```

Возвращает результат индексирования _max значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа _max.

AST · строки 151–153

```
152 Возвращает _max[1]
```

<a id="sym-758394"></a>

## GfRect2i::SetMaxY

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 156 · function

```
void GfRect2i::SetMaxY(int y)
```

AST · строки 156–158

```
157 Записывает в _max[1] значение y
```

<a id="sym-758395"></a>

## GfRect2i::SetMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 161 · function

```
void GfRect2i::SetMin(const GfVec2i & min)
```

Выполняет присваивание _min из min. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 161–163

```
162 Записывает в _min значение min
```

<a id="sym-758396"></a>

## GfRect2i::SetMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 166 · function

```
void GfRect2i::SetMax(const GfVec2i & max)
```

Выполняет присваивание _max из max. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 166–168

```
167 Записывает в _max значение max
```

<a id="sym-758397"></a>

## GfRect2i::GetCenter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 171 · function

```
GfVec2i GfRect2i::GetCenter() const
```

AST · строки 171–173

```
172 Возвращает (_min + _max) / 2
```

<a id="sym-758398"></a>

## GfRect2i::Translate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 176 · function

```
void GfRect2i::Translate(const GfVec2i & displacement)
```

AST · строки 176–179

```
177 Обновляет _min операцией += с displacement
178 Обновляет _max операцией += с displacement
```

<a id="sym-758399"></a>

## GfRect2i::GetArea

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 182 · function

```
unsigned long GfRect2i::GetArea() const
```

AST · строки 182–184

```
183 Возвращает (unsigned long)GetWidth() * (unsigned long)GetHeight()
```

<a id="sym-758400"></a>

## GfRect2i::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 187 · function

```
GfVec2i GfRect2i::GetSize() const
```

AST · строки 187–189

```
188 Возвращает GfVec2i(GetWidth(), GetHeight())
```

<a id="sym-758401"></a>

## GfRect2i::GetWidth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 195 · function

```
int GfRect2i::GetWidth() const
```

AST · строки 195–197

```
196 Возвращает (_max[0] - _min[0]) + 1
```

<a id="sym-758402"></a>

## GfRect2i::GetHeight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 203 · function

```
int GfRect2i::GetHeight() const
```

AST · строки 203–205

```
204 Возвращает (_max[1] - _min[1]) + 1
```

<a id="sym-758403"></a>

## GfRect2i::GetIntersection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 208 · function

```
GfRect2i GfRect2i::GetIntersection(const GfRect2i & that) const
```

AST · строки 208–218

```
209 Если (IsEmpty())
210   Возвращает *this
211 Иначе
211   Если (that.IsEmpty())
212     Возвращает that
213   Иначе
214     Возвращает GfRect2i(GfVec2i(GfMax(_min[0], that._min[0]), GfMax(_min[1], that._min[1])), GfVec2i(GfMin(_max[0], that._max[0]), GfMin(_max[1], that._max[1])))
```

<a id="sym-758404"></a>

## GfRect2i::Intersect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 222 · function

```
GfRect2i GfRect2i::Intersect(const GfRect2i & that) const
```

Возвращает результат GetIntersection с аргументами that. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–224

```
223 Возвращает GetIntersection(that)
```

<a id="sym-758405"></a>

## GfRect2i::GetUnion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 227 · function

```
GfRect2i GfRect2i::GetUnion(const GfRect2i & that) const
```

AST · строки 227–237

```
228 Если (IsEmpty())
229   Возвращает that
230 Иначе
230   Если (that.IsEmpty())
231     Возвращает *this
232   Иначе
233     Возвращает GfRect2i(GfVec2i(GfMin(_min[0], that._min[0]), GfMin(_min[1], that._min[1])), GfVec2i(GfMax(_max[0], that._max[0]), GfMax(_max[1], that._max[1])))
```

<a id="sym-758406"></a>

## GfRect2i::Union

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 241 · function

```
GfRect2i GfRect2i::Union(const GfRect2i & that) const
```

Возвращает результат GetUnion с аргументами that. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–243

```
242 Возвращает GetUnion(that)
```

<a id="sym-758407"></a>

## GfRect2i::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 246 · function

```
bool GfRect2i::Contains(const GfVec2i & p) const
```

AST · строки 246–249

```
247 Возвращает ((p[0] >= _min[0]) && (p[0] <= _max[0]) && (p[1] >= _min[1]) && (p[1] <= _max[1]))
```

<a id="sym-758408"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 251 · function

```
size_t hash_value(const GfRect2i & r)
```

Возвращает результат TfHash::Combine с аргументами r._min, r._max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–253

```
252 Возвращает TfHash::Combine(r._min, r._max)
```

<a id="sym-758409"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 256 · function

```
bool operator ==(const GfRect2i & r1,const GfRect2i & r2)
```

AST · строки 256–258

```
257 Возвращает r1._min == r2._min && r1._max == r2._max
```

<a id="sym-758410"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 261 · function

```
bool operator !=(const GfRect2i & r1,const GfRect2i & r2)
```

AST · строки 261–263

```
262 Возвращает !(r1 == r2)
```

<a id="sym-758411"></a>

## GfRect2i::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 267 · function

```
GfRect2i GfRect2i::operator +=(const GfRect2i & that)
```

AST · строки 267–270

```
268 Записывает в *this значение GetUnion(that)
269 Возвращает *this
```

<a id="sym-758412"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 272 · function

```
GfRect2i operator +(const GfRect2i r1,const GfRect2i & r2)
```

AST · строки 272–276

```
273 Объявляет — GfRect2i tmp(r1);
274 Обновляет tmp операцией += с r2
275 Возвращает tmp
```

<a id="sym-758413"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rect2i.h, строка 284 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,const GfRect2i &)
```

Комментарий исходника

```
Output a GfRect2i using the format [(x y):(x y)].
\ingroup group_gf_DebuggingOutput
```

<a id="sym-758414"></a>

## GfRotation::GfRotation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 42 · function

```
GfRotation::GfRotation()
```

AST · строки 42–43

```
42 Пустое тело функции.
```

<a id="sym-758415"></a>

## GfRotation::GfRotation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 47 · function

```
GfRotation::GfRotation(const GfVec3d & axis,double angle)
```

Передаёт управление SetAxisAngle с аргументами axis, angle. Сам вызов записан как отдельная инструкция.

AST · строки 47–49

```
48 Вызывает SetAxisAngle(axis, angle)
```

<a id="sym-758416"></a>

## GfRotation::GfRotation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 52 · function

```
GfRotation::GfRotation(const GfQuaternion & quaternion)
```

Передаёт управление SetQuaternion с аргументами quaternion. Сам вызов записан как отдельная инструкция.

AST · строки 52–54

```
53 Вызывает SetQuaternion(quaternion)
```

<a id="sym-758417"></a>

## GfRotation::GfRotation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 59 · function

```
GfRotation::GfRotation(const GfQuatd & quat)
```

Передаёт управление SetQuat с аргументами quat. Сам вызов записан как отдельная инструкция.

AST · строки 59–59

```
59 Вызывает SetQuat(quat)
```

<a id="sym-758418"></a>

## GfRotation::GfRotation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 65 · function

```
GF_API GfRotation::GfRotation(const GfVec3d & rotateFrom,const GfVec3d & rotateTo)
```

Передаёт управление SetRotateInto с аргументами rotateFrom, rotateTo. Сам вызов записан как отдельная инструкция.

AST · строки 65–67

```
66 Вызывает SetRotateInto(rotateFrom, rotateTo)
```

<a id="sym-758419"></a>

## GfRotation::SetAxisAngle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 70 · function

```
GfRotation & GfRotation::SetAxisAngle(const GfVec3d & axis,double angle)
```

Границы Ctags · строки 70–76

```
71 Записывает в _axis значение axis
72 Записывает в _angle значение angle
73 Если (!GfIsClose(_axis * _axis, 1.0, 1e-10))
74   Вызывает _axis.Normalize()
75 Возвращает *this
```

<a id="sym-758420"></a>

## GfRotation::SetQuat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 81 · prototype

```
GF_API GfRotation & GfRotation::SetQuat(const GfQuatd & quat)
```

Реализация для этой записи пока не установлена.

<a id="sym-758421"></a>

## GfRotation::SetQuaternion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 84 · function

```
GfRotation & GfRotation::SetQuaternion(const GfQuaternion & quat)
```

Границы Ctags · строки 84–86

```
85 Возвращает SetQuat(GfQuatd(quat.GetReal(), quat.GetImaginary()))
```

<a id="sym-758422"></a>

## GfRotation::SetRotateInto

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 92 · prototype

```
GF_API GfRotation & GfRotation::SetRotateInto(const GfVec3d & rotateFrom,const GfVec3d & rotateTo)
```

Реализация для этой записи пока не установлена.

<a id="sym-758423"></a>

## GfRotation::SetIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 97 · function

```
GfRotation & GfRotation::SetIdentity()
```

Границы Ctags · строки 97–101

```
98 Вызывает _axis.Set(1.0, 0.0, 0.0)
99 Записывает в _angle значение 0.0
100 Возвращает *this
```

<a id="sym-758424"></a>

## GfRotation::GetAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 104 · function

```
const GfVec3d & GfRotation::GetAxis() const
```

Границы Ctags · строки 104–106

```
105 Возвращает _axis
```

<a id="sym-758425"></a>

## GfRotation::GetAngle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 109 · function

```
double GfRotation::GetAngle() const
```

AST · строки 109–111

```
110 Возвращает _angle
```

<a id="sym-758426"></a>

## GfRotation::GetQuaternion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 114 · function

```
GfQuaternion GfRotation::GetQuaternion() const
```

AST · строки 114–117

```
115 Объявляет — auto quat = GetQuat();
116 Возвращает GfQuaternion(quat.GetReal(), quat.GetImaginary())
```

<a id="sym-758427"></a>

## GfRotation::GetQuat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 121 · prototype

```
GF_API GfQuatd GfRotation::GetQuat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-758428"></a>

## GfRotation::GetInverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 124 · function

```
GfRotation GfRotation::GetInverse() const
```

Возвращает результат GfRotation с аргументами _axis, -_angle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–126

```
125 Возвращает GfRotation(_axis, -_angle)
```

<a id="sym-758429"></a>

## GfRotation::Decompose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 131 · prototype

```
GF_API GfVec3d GfRotation::Decompose(const GfVec3d & axis0,const GfVec3d & axis1,const GfVec3d & axis2) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758430"></a>

## GfRotation::DecomposeRotation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 162 · prototype

```
GF_API void GfRotation::DecomposeRotation(const GfMatrix4d & rot,const GfVec3d & TwAxis,const GfVec3d & FBAxis,const GfVec3d & LRAxis,double handedness,double * thetaTw,double * thetaFB,double * thetaLR,double * thetaSw=nullptr,bool useHint=false,const double * swShift=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-758431"></a>

## GfRotation::RotateOntoProjected

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 178 · prototype

```
GF_API GfRotation GfRotation::RotateOntoProjected(const GfVec3d & v1,const GfVec3d & v2,const GfVec3d & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-758432"></a>

## GfRotation::MatchClosestEulerRotation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 192 · prototype

```
GF_API void GfRotation::MatchClosestEulerRotation(double targetTw,double targetFB,double targetLR,double targetSw,double * thetaTw,double * thetaFB,double * thetaLR,double * thetaSw)
```

Реализация для этой записи пока не установлена.

<a id="sym-758433"></a>

## GfRotation::TransformDir

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 198 · prototype

```
GF_API GfVec3d GfRotation::TransformDir(const GfVec3d & vec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758434"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 201 · function

```
size_t hash_value(const GfRotation & r)
```

Возвращает результат TfHash::Combine с аргументами r._axis, r._angle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–203

```
202 Возвращает TfHash::Combine(r._axis, r._angle)
```

<a id="sym-758435"></a>

## GfRotation::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 209 · function

```
bool GfRotation::operator ==(const GfRotation & r) const
```

AST · строки 209–212

```
210 Возвращает (_axis == r._axis && _angle == r._angle)
```

<a id="sym-758436"></a>

## GfRotation::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 218 · function

```
bool GfRotation::operator !=(const GfRotation & r) const
```

AST · строки 218–220

```
219 Возвращает ! (*this == r)
```

<a id="sym-758437"></a>

## GfRotation::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 224 · prototype

```
GF_API GfRotation & GfRotation::operator *=(const GfRotation & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-758438"></a>

## GfRotation::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 227 · function

```
GfRotation & GfRotation::operator *=(double scale)
```

Границы Ctags · строки 227–230

```
228 Обновляет _angle операцией *= с scale
229 Возвращает *this
```

<a id="sym-758439"></a>

## GfRotation::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 233 · function

```
GfRotation & GfRotation::operator /=(double scale)
```

Границы Ctags · строки 233–236

```
234 Обновляет _angle операцией /= с scale
235 Возвращает *this
```

<a id="sym-758440"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 239 · function

```
GfRotation operator *(const GfRotation & r1,const GfRotation & r2)
```

AST · строки 239–243

```
241 Объявляет — GfRotation r = r1;
242 Возвращает r *= r2
```

<a id="sym-758441"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 247 · function

```
GfRotation operator *(const GfRotation & r,double scale)
```

AST · строки 247–250

```
248 Объявляет — GfRotation rTmp = r;
249 Возвращает rTmp *= scale
```

<a id="sym-758442"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 254 · function

```
GfRotation operator *(double scale,const GfRotation & r)
```

AST · строки 254–256

```
255 Возвращает (r * scale)
```

<a id="sym-758443"></a>

## operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 260 · function

```
GfRotation operator /(const GfRotation & r,double scale)
```

AST · строки 260–263

```
261 Объявляет — GfRotation rTmp = r;
262 Возвращает rTmp /= scale
```

<a id="sym-758444"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/rotation.h, строка 275 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,const GfRotation &)
```

Комментарий исходника

```
Output a GfRotation using the format [(x y z) a].
\ingroup group_gf_DebuggingOutput
```

<a id="sym-758445"></a>

## GfSize2::GfSize2

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size2.h, строка 37 · function

```
GfSize2::GfSize2()
```

Передаёт управление Set с аргументами 0, 0. Сам вызов записан как отдельная инструкция.

AST · строки 37–39

```
38 Вызывает Set(0, 0)
```

<a id="sym-758446"></a>

## GfSize2::GfSize2

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size2.h, строка 42 · function

```
GfSize2::GfSize2(const GfSize2 & o)
```

AST · строки 42–44

```
43 Записывает в *this значение o
```

<a id="sym-758447"></a>

## GfSize2::GfSize2

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size2.h, строка 47 · function

```
GfSize2::GfSize2(const GfVec2i & o)
```

Передаёт управление Set с аргументами o[0], o[1]. Сам вызов записан как отдельная инструкция.

AST · строки 47–49

```
48 Вызывает Set(o[0], o[1])
```

<a id="sym-758448"></a>

## GfSize2::GfSize2

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size2.h, строка 52 · function

```
GfSize2::GfSize2(const size_t v[2])
```

Передаёт управление Set с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 52–54

```
53 Вызывает Set(v)
```

<a id="sym-758449"></a>

## GfSize2::GfSize2

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size2.h, строка 57 · function

```
GfSize2::GfSize2(size_t v0,size_t v1)
```

Передаёт управление Set с аргументами v0, v1. Сам вызов записан как отдельная инструкция.

AST · строки 57–59

```
58 Вызывает Set(v0, v1)
```

<a id="sym-758450"></a>

## GfSize2::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size2.h, строка 62 · function

```
GfSize2 & GfSize2::Set(const size_t v[2])
```

Границы Ctags · строки 62–66

```
63 Записывает в _vec[0] значение v[0]
64 Записывает в _vec[1] значение v[1]
65 Возвращает *this
```

<a id="sym-758451"></a>

## GfSize2::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size2.h, строка 69 · function

```
GfSize2 & GfSize2::Set(size_t v0,size_t v1)
```

Границы Ctags · строки 69–73

```
70 Записывает в _vec[0] значение v0
71 Записывает в _vec[1] значение v1
72 Возвращает *this
```

<a id="sym-758452"></a>

## GfSize2::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size2.h, строка 76 · function

```
size_t & GfSize2::operator [](size_t i)
```

Возвращает результат индексирования _vec значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _vec.

Границы Ctags · строки 76–78

```
77 Возвращает _vec[i]
```

<a id="sym-758453"></a>

## GfSize2::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size2.h, строка 81 · function

```
const size_t & GfSize2::operator [](size_t i) const
```

Возвращает результат индексирования _vec значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _vec.

Границы Ctags · строки 81–83

```
82 Возвращает _vec[i]
```

<a id="sym-758454"></a>

## GfSize2::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size2.h, строка 86 · function

```
bool GfSize2::operator ==(const GfSize2 & v) const
```

AST · строки 86–88

```
87 Возвращает _vec[0] == v._vec[0] && _vec[1] == v._vec[1]
```

<a id="sym-758455"></a>

## GfSize2::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size2.h, строка 91 · function

```
bool GfSize2::operator !=(const GfSize2 & v) const
```

AST · строки 91–93

```
92 Возвращает ! (*this == v)
```

<a id="sym-758456"></a>

## GfSize2::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size2.h, строка 96 · function

```
GfSize2 & GfSize2::operator +=(const GfSize2 & v)
```

Границы Ctags · строки 96–100

```
97 Обновляет _vec[0] операцией += с v._vec[0]
98 Обновляет _vec[1] операцией += с v._vec[1]
99 Возвращает *this
```

<a id="sym-758457"></a>

## GfSize2::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size2.h, строка 103 · function

```
GfSize2 & GfSize2::operator -=(const GfSize2 & v)
```

Границы Ctags · строки 103–107

```
104 Обновляет _vec[0] операцией -= с v._vec[0]
105 Обновляет _vec[1] операцией -= с v._vec[1]
106 Возвращает *this
```

<a id="sym-758458"></a>

## GfSize2::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size2.h, строка 110 · function

```
GfSize2 & GfSize2::operator *=(GfSize2 const & v)
```

Границы Ctags · строки 110–114

```
111 Обновляет _vec[0] операцией *= с v._vec[0]
112 Обновляет _vec[1] операцией *= с v._vec[1]
113 Возвращает *this
```

<a id="sym-758459"></a>

## GfSize2::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size2.h, строка 117 · function

```
GfSize2 & GfSize2::operator *=(int d)
```

Границы Ctags · строки 117–121

```
118 Записывает в _vec[0] значение _vec[0] * d
119 Записывает в _vec[1] значение _vec[1] * d
120 Возвращает *this
```

<a id="sym-758460"></a>

## GfSize2::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size2.h, строка 124 · function

```
GfSize2 & GfSize2::operator /=(int d)
```

Границы Ctags · строки 124–128

```
125 Записывает в _vec[0] значение _vec[0] / d
126 Записывает в _vec[1] значение _vec[1] / d
127 Возвращает *this
```

<a id="sym-758461"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size2.h, строка 131 · function

```
GfSize2 operator +(const GfSize2 & v1,const GfSize2 & v2)
```

Возвращает результат GfSize2 с аргументами v1._vec[0]+v2._vec[0], v1._vec[1]+v2._vec[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
132 Возвращает GfSize2(v1._vec[0]+v2._vec[0], v1._vec[1]+v2._vec[1])
```

<a id="sym-758462"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size2.h, строка 137 · function

```
GfSize2 operator -(const GfSize2 & v1,const GfSize2 & v2)
```

Возвращает результат GfSize2 с аргументами v1._vec[0]-v2._vec[0], v1._vec[1]-v2._vec[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
138 Возвращает GfSize2(v1._vec[0]-v2._vec[0], v1._vec[1]-v2._vec[1])
```

<a id="sym-758463"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size2.h, строка 143 · function

```
GfSize2 operator *(const GfSize2 & v1,const GfSize2 & v2)
```

Возвращает результат GfSize2 с аргументами v1._vec[0]*v2._vec[0], v1._vec[1]*v2._vec[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
144 Возвращает GfSize2(v1._vec[0]*v2._vec[0], v1._vec[1]*v2._vec[1])
```

<a id="sym-758464"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size2.h, строка 149 · function

```
GfSize2 operator *(const GfSize2 & v1,int s)
```

Возвращает результат GfSize2 с аргументами v1._vec[0]*s, v1._vec[1]*s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
150 Возвращает GfSize2(v1._vec[0]*s, v1._vec[1]*s)
```

<a id="sym-758465"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size2.h, строка 155 · function

```
GfSize2 operator *(int s,const GfSize2 & v1)
```

Возвращает результат GfSize2 с аргументами v1._vec[0]*s, v1._vec[1]*s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
156 Возвращает GfSize2(v1._vec[0]*s, v1._vec[1]*s)
```

<a id="sym-758466"></a>

## operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size2.h, строка 161 · function

```
GfSize2 operator /(const GfSize2 & v1,int s)
```

Возвращает результат GfSize2 с аргументами v1._vec[0]/s, v1._vec[1]/s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
162 Возвращает GfSize2(v1._vec[0]/s, v1._vec[1]/s)
```

<a id="sym-758467"></a>

## GfSize2::operator GfVec2i

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size2.h, строка 171 · function

```
GfSize2::operator GfVec2i() const
```

Возвращает результат GfVec2i с аргументами _vec[0], _vec[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 171–173

```
172 Возвращает GfVec2i(_vec[0], _vec[1])
```

<a id="sym-758468"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size2.h, строка 179 · prototype

```
GF_API std::ostream & operator <<(std::ostream & o,GfSize2 const & v)
```

Комментарий исходника

```
Friend functions must be declared
```

<a id="sym-758469"></a>

## GfSize3::GfSize3

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size3.h, строка 37 · function

```
GfSize3::GfSize3()
```

Передаёт управление Set с аргументами 0, 0, 0. Сам вызов записан как отдельная инструкция.

AST · строки 37–39

```
38 Вызывает Set(0, 0, 0)
```

<a id="sym-758470"></a>

## GfSize3::GfSize3

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size3.h, строка 42 · function

```
GfSize3::GfSize3(const GfSize3 & o)
```

AST · строки 42–44

```
43 Записывает в *this значение o
```

<a id="sym-758471"></a>

## GfSize3::GfSize3

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size3.h, строка 47 · function

```
GfSize3::GfSize3(const GfVec3i & o)
```

Передаёт управление Set с аргументами o[0], o[1], o[2]. Сам вызов записан как отдельная инструкция.

AST · строки 47–49

```
48 Вызывает Set(o[0], o[1], o[2])
```

<a id="sym-758472"></a>

## GfSize3::GfSize3

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size3.h, строка 52 · function

```
GfSize3::GfSize3(const size_t v[3])
```

Передаёт управление Set с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 52–54

```
53 Вызывает Set(v)
```

<a id="sym-758473"></a>

## GfSize3::GfSize3

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size3.h, строка 57 · function

```
GfSize3::GfSize3(size_t v0,size_t v1,size_t v2)
```

Передаёт управление Set с аргументами v0, v1, v2. Сам вызов записан как отдельная инструкция.

AST · строки 57–59

```
58 Вызывает Set(v0, v1, v2)
```

<a id="sym-758474"></a>

## GfSize3::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size3.h, строка 62 · function

```
GfSize3 & GfSize3::Set(const size_t v[3])
```

Границы Ctags · строки 62–67

```
63 Записывает в _vec[0] значение v[0]
64 Записывает в _vec[1] значение v[1]
65 Записывает в _vec[2] значение v[2]
66 Возвращает *this
```

<a id="sym-758475"></a>

## GfSize3::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size3.h, строка 70 · function

```
GfSize3 & GfSize3::Set(size_t v0,size_t v1,size_t v2)
```

Границы Ctags · строки 70–75

```
71 Записывает в _vec[0] значение v0
72 Записывает в _vec[1] значение v1
73 Записывает в _vec[2] значение v2
74 Возвращает *this
```

<a id="sym-758476"></a>

## GfSize3::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size3.h, строка 78 · function

```
size_t & GfSize3::operator [](size_t i)
```

Возвращает результат индексирования _vec значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _vec.

Границы Ctags · строки 78–80

```
79 Возвращает _vec[i]
```

<a id="sym-758477"></a>

## GfSize3::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size3.h, строка 83 · function

```
const size_t & GfSize3::operator [](size_t i) const
```

Возвращает результат индексирования _vec значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _vec.

Границы Ctags · строки 83–85

```
84 Возвращает _vec[i]
```

<a id="sym-758478"></a>

## GfSize3::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size3.h, строка 88 · function

```
bool GfSize3::operator ==(const GfSize3 & v) const
```

AST · строки 88–91

```
89 Возвращает _vec[0] == v._vec[0] && _vec[1] == v._vec[1] && _vec[2] == v._vec[2]
```

<a id="sym-758479"></a>

## GfSize3::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size3.h, строка 94 · function

```
bool GfSize3::operator !=(const GfSize3 & v) const
```

AST · строки 94–96

```
95 Возвращает ! (*this == v)
```

<a id="sym-758480"></a>

## GfSize3::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size3.h, строка 99 · function

```
GfSize3 & GfSize3::operator +=(const GfSize3 & v)
```

Границы Ctags · строки 99–104

```
100 Обновляет _vec[0] операцией += с v._vec[0]
101 Обновляет _vec[1] операцией += с v._vec[1]
102 Обновляет _vec[2] операцией += с v._vec[2]
103 Возвращает *this
```

<a id="sym-758481"></a>

## GfSize3::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size3.h, строка 107 · function

```
GfSize3 & GfSize3::operator -=(const GfSize3 & v)
```

Границы Ctags · строки 107–112

```
108 Обновляет _vec[0] операцией -= с v._vec[0]
109 Обновляет _vec[1] операцией -= с v._vec[1]
110 Обновляет _vec[2] операцией -= с v._vec[2]
111 Возвращает *this
```

<a id="sym-758482"></a>

## GfSize3::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size3.h, строка 115 · function

```
GfSize3 & GfSize3::operator *=(GfSize3 const & v)
```

Границы Ctags · строки 115–120

```
116 Обновляет _vec[0] операцией *= с v._vec[0]
117 Обновляет _vec[1] операцией *= с v._vec[1]
118 Обновляет _vec[2] операцией *= с v._vec[2]
119 Возвращает *this
```

<a id="sym-758483"></a>

## GfSize3::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size3.h, строка 123 · function

```
GfSize3 & GfSize3::operator *=(size_t d)
```

Границы Ctags · строки 123–128

```
124 Записывает в _vec[0] значение _vec[0] * d
125 Записывает в _vec[1] значение _vec[1] * d
126 Записывает в _vec[2] значение _vec[2] * d
127 Возвращает *this
```

<a id="sym-758484"></a>

## GfSize3::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size3.h, строка 131 · function

```
GfSize3 & GfSize3::operator /=(size_t d)
```

Границы Ctags · строки 131–136

```
132 Записывает в _vec[0] значение _vec[0] / d
133 Записывает в _vec[1] значение _vec[1] / d
134 Записывает в _vec[2] значение _vec[2] / d
135 Возвращает *this
```

<a id="sym-758485"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size3.h, строка 139 · function

```
GfSize3 operator +(const GfSize3 & v1,const GfSize3 & v3)
```

Возвращает результат GfSize3 с аргументами v1._vec[0]+v3._vec[0], v1._vec[1]+v3._vec[1], v1._vec[2]+v3._vec[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–143

```
140 Возвращает GfSize3(v1._vec[0]+v3._vec[0], v1._vec[1]+v3._vec[1], v1._vec[2]+v3._vec[2])
```

<a id="sym-758486"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size3.h, строка 146 · function

```
GfSize3 operator -(const GfSize3 & v1,const GfSize3 & v3)
```

Возвращает результат GfSize3 с аргументами v1._vec[0]-v3._vec[0], v1._vec[1]-v3._vec[1], v1._vec[2]-v3._vec[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–150

```
147 Возвращает GfSize3(v1._vec[0]-v3._vec[0], v1._vec[1]-v3._vec[1], v1._vec[2]-v3._vec[2])
```

<a id="sym-758487"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size3.h, строка 153 · function

```
GfSize3 operator *(const GfSize3 & v1,const GfSize3 & v3)
```

Возвращает результат GfSize3 с аргументами v1._vec[0]*v3._vec[0], v1._vec[1]*v3._vec[1], v1._vec[2]*v3._vec[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–157

```
154 Возвращает GfSize3(v1._vec[0]*v3._vec[0], v1._vec[1]*v3._vec[1], v1._vec[2]*v3._vec[2])
```

<a id="sym-758488"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size3.h, строка 160 · function

```
GfSize3 operator *(const GfSize3 & v1,size_t s)
```

Возвращает результат GfSize3 с аргументами v1._vec[0]*s, v1._vec[1]*s, v1._vec[2]*s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–164

```
161 Возвращает GfSize3(v1._vec[0]*s, v1._vec[1]*s, v1._vec[2]*s)
```

<a id="sym-758489"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size3.h, строка 167 · function

```
GfSize3 operator *(size_t s,const GfSize3 & v1)
```

Возвращает результат GfSize3 с аргументами v1._vec[0]*s, v1._vec[1]*s, v1._vec[2]*s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–171

```
168 Возвращает GfSize3(v1._vec[0]*s, v1._vec[1]*s, v1._vec[2]*s)
```

<a id="sym-758490"></a>

## operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size3.h, строка 174 · function

```
GfSize3 operator /(const GfSize3 & v1,size_t s)
```

Возвращает результат GfSize3 с аргументами v1._vec[0]/s, v1._vec[1]/s, v1._vec[2]/s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–178

```
175 Возвращает GfSize3(v1._vec[0]/s, v1._vec[1]/s, v1._vec[2]/s)
```

<a id="sym-758491"></a>

## GfSize3::operator GfVec3i

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size3.h, строка 184 · function

```
GfSize3::operator GfVec3i() const
```

Возвращает результат GfVec3i с аргументами _vec[0],_vec[1],_vec[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 184–186

```
185 Возвращает GfVec3i(_vec[0],_vec[1],_vec[2])
```

<a id="sym-758492"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/size3.h, строка 192 · prototype

```
GF_API std::ostream & operator <<(std::ostream & o,GfSize3 const & v)
```

Комментарий исходника

```
Friend functions must be declared
```

<a id="sym-758493"></a>

## GfTransform::GfTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/transform.h, строка 58 · function

```
GfTransform::GfTransform()
```

Передаёт управление SetIdentity без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–60

```
59 Вызывает SetIdentity()
```

<a id="sym-758494"></a>

## GfTransform::GfTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/transform.h, строка 64 · function

```
GfTransform::GfTransform(const GfVec3d & scale,const GfRotation & pivotOrientation,const GfRotation & rotation,const GfVec3d & pivotPosition,const GfVec3d & translation)
```

Передаёт управление Set с аргументами scale, pivotOrientation, rotation, pivotPosition, translation. Сам вызов записан как отдельная инструкция.

AST · строки 64–70

```
69 Вызывает Set(scale, pivotOrientation, rotation, pivotPosition, translation)
```

<a id="sym-758495"></a>

## GfTransform::GfTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/transform.h, строка 74 · function

```
GfTransform::GfTransform(const GfVec3d & translation,const GfRotation & rotation,const GfVec3d & scale,const GfVec3d & pivotPosition,const GfRotation & pivotOrientation)
```

Передаёт управление Set с аргументами translation, rotation, scale, pivotPosition, pivotOrientation. Сам вызов записан как отдельная инструкция.

AST · строки 74–80

```
79 Вызывает Set(translation, rotation, scale, pivotPosition, pivotOrientation)
```

<a id="sym-758496"></a>

## GfTransform::GfTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/transform.h, строка 84 · function

```
GfTransform::GfTransform(const GfMatrix4d & m)
```

AST · строки 84–87

```
85 Вызывает SetIdentity()
86 Вызывает SetMatrix(m)
```

<a id="sym-758497"></a>

## GfTransform::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/transform.h, строка 92 · prototype

```
GF_API GfTransform & GfTransform::Set(const GfVec3d & scale,const GfRotation & pivotOrientation,const GfRotation & rotation,const GfVec3d & pivotPosition,const GfVec3d & translation)
```

Реализация для этой записи пока не установлена.

<a id="sym-758498"></a>

## GfTransform::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/transform.h, строка 100 · function

```
GfTransform & GfTransform::Set(const GfVec3d & translation,const GfRotation & rotation,const GfVec3d & scale,const GfVec3d & pivotPosition,const GfRotation & pivotOrientation)
```

Возвращает результат Set с аргументами scale, pivotOrientation, rotation, pivotPosition, translation. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 100–107

```
105 Возвращает Set(scale, pivotOrientation, rotation, pivotPosition, translation)
```

<a id="sym-758499"></a>

## GfTransform::SetMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/transform.h, строка 113 · prototype

```
GF_API GfTransform & GfTransform::SetMatrix(const GfMatrix4d & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-758500"></a>

## GfTransform::SetIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/transform.h, строка 117 · prototype

```
GF_API GfTransform & GfTransform::SetIdentity()
```

Реализация для этой записи пока не установлена.

<a id="sym-758501"></a>

## GfTransform::SetScale

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/transform.h, строка 120 · function

```
void GfTransform::SetScale(const GfVec3d & scale)
```

Выполняет присваивание _scale из scale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 120–122

```
121 Записывает в _scale значение scale
```

<a id="sym-758502"></a>

## GfTransform::SetPivotOrientation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/transform.h, строка 125 · function

```
void GfTransform::SetPivotOrientation(const GfRotation & pivotOrient)
```

Выполняет присваивание _pivotOrientation из pivotOrient. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–127

```
126 Записывает в _pivotOrientation значение pivotOrient
```

<a id="sym-758503"></a>

## GfTransform::SetScaleOrientation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/transform.h, строка 130 · function

```
void GfTransform::SetScaleOrientation(const GfRotation & pivotOrient)
```

Передаёт управление SetPivotOrientation с аргументами pivotOrient. Сам вызов записан как отдельная инструкция.

AST · строки 130–132

```
131 Вызывает SetPivotOrientation(pivotOrient)
```

<a id="sym-758504"></a>

## GfTransform::SetRotation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/transform.h, строка 135 · function

```
void GfTransform::SetRotation(const GfRotation & rotation)
```

Выполняет присваивание _rotation из rotation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–137

```
136 Записывает в _rotation значение rotation
```

<a id="sym-758505"></a>

## GfTransform::SetPivotPosition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/transform.h, строка 140 · function

```
void GfTransform::SetPivotPosition(const GfVec3d & pivPos)
```

Выполняет присваивание _pivotPosition из pivPos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 140–142

```
141 Записывает в _pivotPosition значение pivPos
```

<a id="sym-758506"></a>

## GfTransform::SetCenter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/transform.h, строка 145 · function

```
void GfTransform::SetCenter(const GfVec3d & pivPos)
```

Передаёт управление SetPivotPosition с аргументами pivPos. Сам вызов записан как отдельная инструкция.

AST · строки 145–147

```
146 Вызывает SetPivotPosition(pivPos)
```

<a id="sym-758507"></a>

## GfTransform::SetTranslation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/transform.h, строка 150 · function

```
void GfTransform::SetTranslation(const GfVec3d & translation)
```

Выполняет присваивание _translation из translation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–152

```
151 Записывает в _translation значение translation
```

<a id="sym-758508"></a>

## GfTransform::GetScale

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/transform.h, строка 155 · function

```
const GfVec3d & GfTransform::GetScale() const
```

Границы Ctags · строки 155–157

```
156 Возвращает _scale
```

<a id="sym-758509"></a>

## GfTransform::GetPivotOrientation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/transform.h, строка 160 · function

```
const GfRotation & GfTransform::GetPivotOrientation() const
```

Границы Ctags · строки 160–162

```
161 Возвращает _pivotOrientation
```

<a id="sym-758510"></a>

## GfTransform::GetScaleOrientation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/transform.h, строка 165 · function

```
const GfRotation & GfTransform::GetScaleOrientation() const
```

Возвращает результат GetPivotOrientation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 165–167

```
166 Возвращает GetPivotOrientation()
```

<a id="sym-758511"></a>

## GfTransform::GetRotation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/transform.h, строка 170 · function

```
const GfRotation & GfTransform::GetRotation() const
```

Границы Ctags · строки 170–172

```
171 Возвращает _rotation
```

<a id="sym-758512"></a>

## GfTransform::GetPivotPosition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/transform.h, строка 175 · function

```
const GfVec3d & GfTransform::GetPivotPosition() const
```

Границы Ctags · строки 175–177

```
176 Возвращает _pivotPosition
```

<a id="sym-758513"></a>

## GfTransform::GetCenter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/transform.h, строка 180 · function

```
const GfVec3d & GfTransform::GetCenter() const
```

Возвращает результат GetPivotPosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 180–182

```
181 Возвращает GetPivotPosition()
```

<a id="sym-758514"></a>

## GfTransform::GetTranslation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/transform.h, строка 185 · function

```
const GfVec3d & GfTransform::GetTranslation() const
```

Границы Ctags · строки 185–187

```
186 Возвращает _translation
```

<a id="sym-758515"></a>

## GfTransform::GetMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/transform.h, строка 191 · prototype

```
GF_API GfMatrix4d GfTransform::GetMatrix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-758516"></a>

## GfTransform::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/transform.h, строка 196 · prototype

```
GF_API bool GfTransform::operator ==(const GfTransform & xf) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758517"></a>

## GfTransform::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/transform.h, строка 200 · function

```
bool GfTransform::operator !=(const GfTransform & xf) const
```

AST · строки 200–202

```
201 Возвращает ! (*this == xf)
```

<a id="sym-758518"></a>

## GfTransform::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/transform.h, строка 206 · prototype

```
GF_API GfTransform & GfTransform::operator *=(const GfTransform & xf)
```

Реализация для этой записи пока не установлена.

<a id="sym-758519"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/transform.h, строка 209 · function

```
GfTransform operator *(const GfTransform & xf1,const GfTransform & xf2)
```

AST · строки 209–213

```
211 Объявляет — GfTransform xf = xf1;
212 Возвращает xf *= xf2
```

<a id="sym-758520"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/transform.h, строка 231 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,const GfTransform &)
```

Комментарий исходника

```
Output a GfTransform using the format
[scale, scaleorientation, rotation, center, translation].
\ingroup group_gf_DebuggingOutput
```

<a id="sym-758521"></a>

## GfVec2d::GfVec2d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 54 · prototype

```
GfVec2d::GfVec2d()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-758522"></a>

## GfVec2d::GfVec2d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 57 · function

```
GfVec2d::GfVec2d(double value)
```

AST · строки 57–60

```
58 Инициализирует — : _data{ value, value }
59 Пустое тело функции.
```

<a id="sym-758523"></a>

## GfVec2d::GfVec2d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 63 · function

```
GfVec2d::GfVec2d(double s0,double s1)
```

AST · строки 63–66

```
64 Инициализирует — : _data{ s0, s1 }
65 Пустое тело функции.
```

<a id="sym-758524"></a>

## GfVec2d::GfVec2d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 70 · function

```
GfVec2d::GfVec2d(Scl const * p)
```

AST · строки 70–73

```
71 Инициализирует — : _data{ p[0], p[1] }
72 Пустое тело функции.
```

<a id="sym-758525"></a>

## GfVec2d::GfVec2d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 76 · prototype

```
GfVec2d::GfVec2d(class GfVec2f const & other)
```

Комментарий исходника

```
Implicitly convert from GfVec2f.
```

<a id="sym-758526"></a>

## GfVec2d::GfVec2d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 79 · prototype

```
GfVec2d::GfVec2d(class GfVec2h const & other)
```

[Разбор связанной реализации](symbols-0759.md#sym-758563)

Комментарий исходника

```
Implicitly convert from GfVec2h.
```

<a id="sym-758527"></a>

## GfVec2d::GfVec2d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 82 · prototype

```
GfVec2d::GfVec2d(class GfVec2i const & other)
```

[Разбор связанной реализации](symbols-0759.md#sym-758564)

Комментарий исходника

```
Implicitly convert from GfVec2i.
```

<a id="sym-758528"></a>

## GfVec2d::XAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 85 · function

```
GfVec2d GfVec2d::XAxis()
```

AST · строки 85–89

```
86 Объявляет — GfVec2d result(0);
87 Записывает в result[0] значение 1
88 Возвращает result
```

<a id="sym-758529"></a>

## GfVec2d::YAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 91 · function

```
GfVec2d GfVec2d::YAxis()
```

AST · строки 91–95

```
92 Объявляет — GfVec2d result(0);
93 Записывает в result[1] значение 1
94 Возвращает result
```

<a id="sym-758530"></a>

## GfVec2d::Axis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 99 · function

```
GfVec2d GfVec2d::Axis(size_t i)
```

AST · строки 99–104

```
100 Объявляет — GfVec2d result(0);
101 Если (i < 2)
102   Записывает в result[i] значение 1
103 Возвращает result
```

<a id="sym-758531"></a>

## GfVec2d::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 107 · function

```
GfVec2d & GfVec2d::Set(double s0,double s1)
```

Границы Ctags · строки 107–111

```
108 Записывает в _data[0] значение s0
109 Записывает в _data[1] значение s1
110 Возвращает *this
```

<a id="sym-758532"></a>

## GfVec2d::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 114 · function

```
GfVec2d & GfVec2d::Set(double const * a)
```

Возвращает результат Set с аргументами a[0], a[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 114–116

```
115 Возвращает Set(a[0], a[1])
```

<a id="sym-758533"></a>

## GfVec2d::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 119 · function

```
double const * GfVec2d::data() const
```

AST · строки 119–119

```
119 Возвращает _data
```

<a id="sym-758534"></a>

## GfVec2d::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 120 · function

```
double * GfVec2d::data()
```

AST · строки 120–120

```
120 Возвращает _data
```

<a id="sym-758535"></a>

## GfVec2d::GetArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 121 · function

```
double const * GfVec2d::GetArray() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает data()
```

<a id="sym-758536"></a>

## GfVec2d::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 124 · function

```
double const & GfVec2d::operator [](size_t i) const
```

Возвращает результат индексирования _data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 124–124

```
124 Возвращает _data[i]
```

<a id="sym-758537"></a>

## GfVec2d::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 125 · function

```
double & GfVec2d::operator [](size_t i)
```

Возвращает результат индексирования _data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 125–125

```
125 Возвращает _data[i]
```

<a id="sym-758538"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 128 · function

```
size_t hash_value(GfVec2d const & vec)
```

Возвращает результат TfHash::Combine с аргументами vec[0], vec[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–130

```
129 Возвращает TfHash::Combine(vec[0], vec[1])
```

<a id="sym-758539"></a>

## GfVec2d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 133 · function

```
bool GfVec2d::operator ==(GfVec2d const & other) const
```

AST · строки 133–136

```
134 Возвращает _data[0] == other[0] && _data[1] == other[1]
```

<a id="sym-758540"></a>

## GfVec2d::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 137 · function

```
bool GfVec2d::operator !=(GfVec2d const & other) const
```

AST · строки 137–139

```
138 Возвращает !(*this == other)
```

<a id="sym-758541"></a>

## GfVec2d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 144 · prototype

```
GF_API bool GfVec2d::operator ==(class GfVec2f const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758542"></a>

## GfVec2d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 147 · prototype

```
GF_API bool GfVec2d::operator ==(class GfVec2h const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758543"></a>

## GfVec2d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 150 · prototype

```
GF_API bool GfVec2d::operator ==(class GfVec2i const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758544"></a>

## GfVec2d::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 153 · function

```
GfVec2d GfVec2d::operator -() const
```

Возвращает результат GfVec2d с аргументами -_data[0], -_data[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–155

```
154 Возвращает GfVec2d(-_data[0], -_data[1])
```

<a id="sym-758545"></a>

## GfVec2d::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 158 · function

```
GfVec2d & GfVec2d::operator +=(GfVec2d const & other)
```

Границы Ctags · строки 158–162

```
159 Обновляет _data[0] операцией += с other[0]
160 Обновляет _data[1] операцией += с other[1]
161 Возвращает *this
```

<a id="sym-758546"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 163 · function

```
GfVec2d operator +(GfVec2d const & l,GfVec2d const & r)
```

AST · строки 163–165

```
164 Возвращает GfVec2d(l) += r
```

<a id="sym-758547"></a>

## GfVec2d::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 168 · function

```
GfVec2d & GfVec2d::operator -=(GfVec2d const & other)
```

Границы Ctags · строки 168–172

```
169 Обновляет _data[0] операцией -= с other[0]
170 Обновляет _data[1] операцией -= с other[1]
171 Возвращает *this
```

<a id="sym-758548"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 173 · function

```
GfVec2d operator -(GfVec2d const & l,GfVec2d const & r)
```

AST · строки 173–175

```
174 Возвращает GfVec2d(l) -= r
```

<a id="sym-758549"></a>

## GfVec2d::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 178 · function

```
GfVec2d & GfVec2d::operator *=(double s)
```

Границы Ctags · строки 178–182

```
179 Обновляет _data[0] операцией *= с s
180 Обновляет _data[1] операцией *= с s
181 Возвращает *this
```

<a id="sym-758550"></a>

## GfVec2d::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 183 · function

```
GfVec2d GfVec2d::operator *(double s) const
```

AST · строки 183–185

```
184 Возвращает GfVec2d(*this) *= s
```

<a id="sym-758551"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 186 · function

```
GfVec2d operator *(double s,GfVec2d const & v)
```

AST · строки 186–188

```
187 Возвращает v * s
```

<a id="sym-758552"></a>

## GfVec2d::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 192 · function

```
GfVec2d & GfVec2d::operator /=(double s)
```

Границы Ctags · строки 192–197

```
196 Возвращает *this *= (1.0 / s)
```

<a id="sym-758553"></a>

## GfVec2d::operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 198 · function

```
GfVec2d GfVec2d::operator /(double s) const
```

AST · строки 198–200

```
199 Возвращает *this * (1.0 / s)
```

<a id="sym-758554"></a>

## GfVec2d::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 203 · function

```
double GfVec2d::operator *(GfVec2d const & v) const
```

AST · строки 203–205

```
204 Возвращает _data[0] * v[0] + _data[1] * v[1]
```

<a id="sym-758555"></a>

## GfVec2d::GetProjection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 211 · function

```
GfVec2d GfVec2d::GetProjection(GfVec2d const & v) const
```

AST · строки 211–213

```
212 Возвращает v * (*this * v)
```

<a id="sym-758556"></a>

## GfVec2d::GetComplement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 220 · function

```
GfVec2d GfVec2d::GetComplement(GfVec2d const & b) const
```

AST · строки 220–222

```
221 Возвращает *this - this->GetProjection(b)
```

<a id="sym-758557"></a>

## GfVec2d::GetLengthSq

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 225 · function

```
double GfVec2d::GetLengthSq() const
```

AST · строки 225–227

```
226 Возвращает *this * *this
```

<a id="sym-758558"></a>

## GfVec2d::GetLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 230 · function

```
double GfVec2d::GetLength() const
```

AST · строки 230–232

```
231 Возвращает GfSqrt(GetLengthSq())
```

<a id="sym-758559"></a>

## GfVec2d::Normalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 242 · function

```
double GfVec2d::Normalize(double eps=GF_MIN_VECTOR_LENGTH)
```

AST · строки 242–248

```
245 Объявляет — double length = GetLength();
246 Обновляет *this операцией /= с (length > eps) ? length : eps
247 Возвращает length
```

<a id="sym-758560"></a>

## GfVec2d::GetNormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 250 · function

```
GfVec2d GfVec2d::GetNormalized(double eps=GF_MIN_VECTOR_LENGTH) const
```

AST · строки 250–254

```
251 Объявляет — GfVec2d normalized(*this);
252 Вызывает normalized.Normalize(eps)
253 Возвращает normalized
```

<a id="sym-758561"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 263 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,GfVec2d const &)
```

Комментарий исходника

```
Output a GfVec2d.
\ingroup group_gf_DebuggingOutput
```

<a id="sym-758562"></a>

## GfVec2d::GfVec2d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 275 · function

```
PXR_NAMESPACE_CLOSE_SCOPE PXR_NAMESPACE_OPEN_SCOPE GfVec2d::GfVec2d(class GfVec2f const & other)
```

AST · строки 275–279

```
277 Записывает в _data[0] значение other[0]
278 Записывает в _data[1] значение other[1]
```

<a id="sym-758563"></a>

## GfVec2d::GfVec2d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 281 · function

```
GfVec2d::GfVec2d(class GfVec2h const & other)
```

AST · строки 281–285

```
283 Записывает в _data[0] значение other[0]
284 Записывает в _data[1] значение other[1]
```

<a id="sym-758564"></a>

## GfVec2d::GfVec2d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 287 · function

```
GfVec2d::GfVec2d(class GfVec2i const & other)
```

AST · строки 287–291

```
289 Записывает в _data[0] значение other[0]
290 Записывает в _data[1] значение other[1]
```

<a id="sym-758565"></a>

## GfCompMult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 295 · function

```
GfVec2d GfCompMult(GfVec2d const & v1,GfVec2d const & v2)
```

Возвращает результат GfVec2d с аргументами  v1[0] * v2[0], v1[1] * v2[1] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–300

```
296 Возвращает GfVec2d( v1[0] * v2[0], v1[1] * v2[1] )
```

<a id="sym-758566"></a>

## GfCompDiv

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 304 · function

```
GfVec2d GfCompDiv(GfVec2d const & v1,GfVec2d const & v2)
```

Возвращает результат GfVec2d с аргументами  v1[0] / v2[0], v1[1] / v2[1] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–309

```
305 Возвращает GfVec2d( v1[0] / v2[0], v1[1] / v2[1] )
```

<a id="sym-758567"></a>

## GfDot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 313 · function

```
double GfDot(GfVec2d const & v1,GfVec2d const & v2)
```

AST · строки 313–315

```
314 Возвращает v1 * v2
```

<a id="sym-758568"></a>

## GfGetLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 320 · function

```
double GfGetLength(GfVec2d const & v)
```

Возвращает результат v.GetLength без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает v.GetLength()
```

<a id="sym-758569"></a>

## GfNormalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 329 · function

```
double GfNormalize(GfVec2d * v,double eps=GF_MIN_VECTOR_LENGTH)
```

Возвращает результат v->Normalize с аргументами eps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–332

```
331 Возвращает v->Normalize(eps)
```

<a id="sym-758570"></a>

## GfGetNormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 338 · function

```
GfVec2d GfGetNormalized(GfVec2d const & v,double eps=GF_MIN_VECTOR_LENGTH)
```

Возвращает результат v.GetNormalized с аргументами eps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает v.GetNormalized(eps)
```

<a id="sym-758571"></a>

## GfGetProjection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 348 · function

```
GfVec2d GfGetProjection(GfVec2d const & a,GfVec2d const & b)
```

Возвращает результат a.GetProjection с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–351

```
350 Возвращает a.GetProjection(b)
```

<a id="sym-758572"></a>

## GfGetComplement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 358 · function

```
GfVec2d GfGetComplement(GfVec2d const & a,GfVec2d const & b)
```

Возвращает результат a.GetComplement с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–361

```
360 Возвращает a.GetComplement(b)
```

<a id="sym-758573"></a>

## GfIsClose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2d.h, строка 366 · function

```
bool GfIsClose(GfVec2d const & v1,GfVec2d const & v2,double tolerance)
```

AST · строки 366–370

```
368 Объявляет — GfVec2d delta = v1 - v2;
369 Возвращает delta.GetLengthSq() <= tolerance * tolerance
```

<a id="sym-758574"></a>

## GfVec2f::GfVec2f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 54 · prototype

```
GfVec2f::GfVec2f()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-758575"></a>

## GfVec2f::GfVec2f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 57 · function

```
GfVec2f::GfVec2f(float value)
```

AST · строки 57–60

```
58 Инициализирует — : _data{ value, value }
59 Пустое тело функции.
```

<a id="sym-758576"></a>

## GfVec2f::GfVec2f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 63 · function

```
GfVec2f::GfVec2f(float s0,float s1)
```

AST · строки 63–66

```
64 Инициализирует — : _data{ s0, s1 }
65 Пустое тело функции.
```

<a id="sym-758577"></a>

## GfVec2f::GfVec2f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 70 · function

```
GfVec2f::GfVec2f(Scl const * p)
```

AST · строки 70–73

```
71 Инициализирует — : _data{ p[0], p[1] }
72 Пустое тело функции.
```

<a id="sym-758578"></a>

## GfVec2f::GfVec2f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 76 · prototype

```
GfVec2f::GfVec2f(class GfVec2d const & other)
```

Комментарий исходника

```
Construct from GfVec2d.
```

<a id="sym-758579"></a>

## GfVec2f::GfVec2f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 79 · prototype

```
GfVec2f::GfVec2f(class GfVec2h const & other)
```

[Разбор связанной реализации](symbols-0759.md#sym-758616)

Комментарий исходника

```
Implicitly convert from GfVec2h.
```

<a id="sym-758580"></a>

## GfVec2f::GfVec2f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 82 · prototype

```
GfVec2f::GfVec2f(class GfVec2i const & other)
```

[Разбор связанной реализации](symbols-0759.md#sym-758617)

Комментарий исходника

```
Implicitly convert from GfVec2i.
```

<a id="sym-758581"></a>

## GfVec2f::XAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 85 · function

```
GfVec2f GfVec2f::XAxis()
```

AST · строки 85–89

```
86 Объявляет — GfVec2f result(0);
87 Записывает в result[0] значение 1
88 Возвращает result
```

<a id="sym-758582"></a>

## GfVec2f::YAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 91 · function

```
GfVec2f GfVec2f::YAxis()
```

AST · строки 91–95

```
92 Объявляет — GfVec2f result(0);
93 Записывает в result[1] значение 1
94 Возвращает result
```

<a id="sym-758583"></a>

## GfVec2f::Axis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 99 · function

```
GfVec2f GfVec2f::Axis(size_t i)
```

AST · строки 99–104

```
100 Объявляет — GfVec2f result(0);
101 Если (i < 2)
102   Записывает в result[i] значение 1
103 Возвращает result
```

<a id="sym-758584"></a>

## GfVec2f::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 107 · function

```
GfVec2f & GfVec2f::Set(float s0,float s1)
```

Границы Ctags · строки 107–111

```
108 Записывает в _data[0] значение s0
109 Записывает в _data[1] значение s1
110 Возвращает *this
```

<a id="sym-758585"></a>

## GfVec2f::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 114 · function

```
GfVec2f & GfVec2f::Set(float const * a)
```

Возвращает результат Set с аргументами a[0], a[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 114–116

```
115 Возвращает Set(a[0], a[1])
```

<a id="sym-758586"></a>

## GfVec2f::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 119 · function

```
float const * GfVec2f::data() const
```

AST · строки 119–119

```
119 Возвращает _data
```

<a id="sym-758587"></a>

## GfVec2f::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 120 · function

```
float * GfVec2f::data()
```

AST · строки 120–120

```
120 Возвращает _data
```

<a id="sym-758588"></a>

## GfVec2f::GetArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 121 · function

```
float const * GfVec2f::GetArray() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает data()
```

<a id="sym-758589"></a>

## GfVec2f::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 124 · function

```
float const & GfVec2f::operator [](size_t i) const
```

Возвращает результат индексирования _data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 124–124

```
124 Возвращает _data[i]
```

<a id="sym-758590"></a>

## GfVec2f::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 125 · function

```
float & GfVec2f::operator [](size_t i)
```

Возвращает результат индексирования _data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 125–125

```
125 Возвращает _data[i]
```

<a id="sym-758591"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 128 · function

```
size_t hash_value(GfVec2f const & vec)
```

Возвращает результат TfHash::Combine с аргументами vec[0], vec[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–130

```
129 Возвращает TfHash::Combine(vec[0], vec[1])
```

<a id="sym-758592"></a>

## GfVec2f::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 133 · function

```
bool GfVec2f::operator ==(GfVec2f const & other) const
```

AST · строки 133–136

```
134 Возвращает _data[0] == other[0] && _data[1] == other[1]
```

<a id="sym-758593"></a>

## GfVec2f::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 137 · function

```
bool GfVec2f::operator !=(GfVec2f const & other) const
```

AST · строки 137–139

```
138 Возвращает !(*this == other)
```

<a id="sym-758594"></a>

## GfVec2f::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 144 · prototype

```
GF_API bool GfVec2f::operator ==(class GfVec2d const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758595"></a>

## GfVec2f::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 147 · prototype

```
GF_API bool GfVec2f::operator ==(class GfVec2h const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758596"></a>

## GfVec2f::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 150 · prototype

```
GF_API bool GfVec2f::operator ==(class GfVec2i const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758597"></a>

## GfVec2f::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 153 · function

```
GfVec2f GfVec2f::operator -() const
```

Возвращает результат GfVec2f с аргументами -_data[0], -_data[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–155

```
154 Возвращает GfVec2f(-_data[0], -_data[1])
```

<a id="sym-758598"></a>

## GfVec2f::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 158 · function

```
GfVec2f & GfVec2f::operator +=(GfVec2f const & other)
```

Границы Ctags · строки 158–162

```
159 Обновляет _data[0] операцией += с other[0]
160 Обновляет _data[1] операцией += с other[1]
161 Возвращает *this
```

<a id="sym-758599"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 163 · function

```
GfVec2f operator +(GfVec2f const & l,GfVec2f const & r)
```

AST · строки 163–165

```
164 Возвращает GfVec2f(l) += r
```

<a id="sym-758600"></a>

## GfVec2f::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 168 · function

```
GfVec2f & GfVec2f::operator -=(GfVec2f const & other)
```

Границы Ctags · строки 168–172

```
169 Обновляет _data[0] операцией -= с other[0]
170 Обновляет _data[1] операцией -= с other[1]
171 Возвращает *this
```

<a id="sym-758601"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 173 · function

```
GfVec2f operator -(GfVec2f const & l,GfVec2f const & r)
```

AST · строки 173–175

```
174 Возвращает GfVec2f(l) -= r
```

<a id="sym-758602"></a>

## GfVec2f::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 178 · function

```
GfVec2f & GfVec2f::operator *=(double s)
```

Границы Ctags · строки 178–182

```
179 Обновляет _data[0] операцией *= с s
180 Обновляет _data[1] операцией *= с s
181 Возвращает *this
```

<a id="sym-758603"></a>

## GfVec2f::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 183 · function

```
GfVec2f GfVec2f::operator *(double s) const
```

AST · строки 183–185

```
184 Возвращает GfVec2f(*this) *= s
```

<a id="sym-758604"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 186 · function

```
GfVec2f operator *(double s,GfVec2f const & v)
```

AST · строки 186–188

```
187 Возвращает v * s
```

<a id="sym-758605"></a>

## GfVec2f::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 192 · function

```
GfVec2f & GfVec2f::operator /=(double s)
```

Границы Ctags · строки 192–197

```
196 Возвращает *this *= (1.0 / s)
```

<a id="sym-758606"></a>

## GfVec2f::operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 198 · function

```
GfVec2f GfVec2f::operator /(double s) const
```

AST · строки 198–200

```
199 Возвращает *this * (1.0 / s)
```

<a id="sym-758607"></a>

## GfVec2f::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 203 · function

```
float GfVec2f::operator *(GfVec2f const & v) const
```

AST · строки 203–205

```
204 Возвращает _data[0] * v[0] + _data[1] * v[1]
```

<a id="sym-758608"></a>

## GfVec2f::GetProjection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 211 · function

```
GfVec2f GfVec2f::GetProjection(GfVec2f const & v) const
```

AST · строки 211–213

```
212 Возвращает v * (*this * v)
```

<a id="sym-758609"></a>

## GfVec2f::GetComplement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 220 · function

```
GfVec2f GfVec2f::GetComplement(GfVec2f const & b) const
```

AST · строки 220–222

```
221 Возвращает *this - this->GetProjection(b)
```

<a id="sym-758610"></a>

## GfVec2f::GetLengthSq

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 225 · function

```
float GfVec2f::GetLengthSq() const
```

AST · строки 225–227

```
226 Возвращает *this * *this
```

<a id="sym-758611"></a>

## GfVec2f::GetLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 230 · function

```
float GfVec2f::GetLength() const
```

AST · строки 230–232

```
231 Возвращает GfSqrt(GetLengthSq())
```

<a id="sym-758612"></a>

## GfVec2f::Normalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 242 · function

```
float GfVec2f::Normalize(float eps=GF_MIN_VECTOR_LENGTH)
```

AST · строки 242–248

```
245 Объявляет — float length = GetLength();
246 Обновляет *this операцией /= с (length > eps) ? length : eps
247 Возвращает length
```

<a id="sym-758613"></a>

## GfVec2f::GetNormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 250 · function

```
GfVec2f GfVec2f::GetNormalized(float eps=GF_MIN_VECTOR_LENGTH) const
```

AST · строки 250–254

```
251 Объявляет — GfVec2f normalized(*this);
252 Вызывает normalized.Normalize(eps)
253 Возвращает normalized
```

<a id="sym-758614"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 263 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,GfVec2f const &)
```

Комментарий исходника

```
Output a GfVec2f.
\ingroup group_gf_DebuggingOutput
```

<a id="sym-758615"></a>

## GfVec2f::GfVec2f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 275 · function

```
PXR_NAMESPACE_CLOSE_SCOPE PXR_NAMESPACE_OPEN_SCOPE GfVec2f::GfVec2f(class GfVec2d const & other)
```

AST · строки 275–279

```
277 Записывает в _data[0] значение other[0]
278 Записывает в _data[1] значение other[1]
```

<a id="sym-758616"></a>

## GfVec2f::GfVec2f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 281 · function

```
GfVec2f::GfVec2f(class GfVec2h const & other)
```

AST · строки 281–285

```
283 Записывает в _data[0] значение other[0]
284 Записывает в _data[1] значение other[1]
```

<a id="sym-758617"></a>

## GfVec2f::GfVec2f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 287 · function

```
GfVec2f::GfVec2f(class GfVec2i const & other)
```

AST · строки 287–291

```
289 Записывает в _data[0] значение other[0]
290 Записывает в _data[1] значение other[1]
```

<a id="sym-758618"></a>

## GfCompMult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 295 · function

```
GfVec2f GfCompMult(GfVec2f const & v1,GfVec2f const & v2)
```

Возвращает результат GfVec2f с аргументами  v1[0] * v2[0], v1[1] * v2[1] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–300

```
296 Возвращает GfVec2f( v1[0] * v2[0], v1[1] * v2[1] )
```

<a id="sym-758619"></a>

## GfCompDiv

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 304 · function

```
GfVec2f GfCompDiv(GfVec2f const & v1,GfVec2f const & v2)
```

Возвращает результат GfVec2f с аргументами  v1[0] / v2[0], v1[1] / v2[1] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–309

```
305 Возвращает GfVec2f( v1[0] / v2[0], v1[1] / v2[1] )
```

<a id="sym-758620"></a>

## GfDot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 313 · function

```
float GfDot(GfVec2f const & v1,GfVec2f const & v2)
```

AST · строки 313–315

```
314 Возвращает v1 * v2
```

<a id="sym-758621"></a>

## GfGetLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 320 · function

```
float GfGetLength(GfVec2f const & v)
```

Возвращает результат v.GetLength без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает v.GetLength()
```

<a id="sym-758622"></a>

## GfNormalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 329 · function

```
float GfNormalize(GfVec2f * v,float eps=GF_MIN_VECTOR_LENGTH)
```

Возвращает результат v->Normalize с аргументами eps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–332

```
331 Возвращает v->Normalize(eps)
```

<a id="sym-758623"></a>

## GfGetNormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 338 · function

```
GfVec2f GfGetNormalized(GfVec2f const & v,float eps=GF_MIN_VECTOR_LENGTH)
```

Возвращает результат v.GetNormalized с аргументами eps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает v.GetNormalized(eps)
```

<a id="sym-758624"></a>

## GfGetProjection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 348 · function

```
GfVec2f GfGetProjection(GfVec2f const & a,GfVec2f const & b)
```

Возвращает результат a.GetProjection с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–351

```
350 Возвращает a.GetProjection(b)
```

<a id="sym-758625"></a>

## GfGetComplement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 358 · function

```
GfVec2f GfGetComplement(GfVec2f const & a,GfVec2f const & b)
```

Возвращает результат a.GetComplement с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–361

```
360 Возвращает a.GetComplement(b)
```

<a id="sym-758626"></a>

## GfIsClose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2f.h, строка 366 · function

```
bool GfIsClose(GfVec2f const & v1,GfVec2f const & v2,double tolerance)
```

AST · строки 366–370

```
368 Объявляет — GfVec2f delta = v1 - v2;
369 Возвращает delta.GetLengthSq() <= tolerance * tolerance
```

<a id="sym-758627"></a>

## GfVec2h::GfVec2h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 55 · prototype

```
GfVec2h::GfVec2h()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-758628"></a>

## GfVec2h::GfVec2h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 58 · function

```
GfVec2h::GfVec2h(GfHalf value)
```

AST · строки 58–61

```
59 Инициализирует — : _data{ value, value }
60 Пустое тело функции.
```

<a id="sym-758629"></a>

## GfVec2h::GfVec2h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 64 · function

```
GfVec2h::GfVec2h(GfHalf s0,GfHalf s1)
```

AST · строки 64–67

```
65 Инициализирует — : _data{ s0, s1 }
66 Пустое тело функции.
```

<a id="sym-758630"></a>

## GfVec2h::GfVec2h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 71 · function

```
GfVec2h::GfVec2h(Scl const * p)
```

AST · строки 71–74

```
72 Инициализирует — : _data{ p[0], p[1] }
73 Пустое тело функции.
```

<a id="sym-758631"></a>

## GfVec2h::GfVec2h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 77 · prototype

```
GfVec2h::GfVec2h(class GfVec2d const & other)
```

Комментарий исходника

```
Construct from GfVec2d.
```

<a id="sym-758632"></a>

## GfVec2h::GfVec2h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 80 · prototype

```
GfVec2h::GfVec2h(class GfVec2f const & other)
```

[Разбор связанной реализации](symbols-0759.md#sym-758669)

Комментарий исходника

```
Construct from GfVec2f.
```

<a id="sym-758633"></a>

## GfVec2h::GfVec2h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 83 · prototype

```
GfVec2h::GfVec2h(class GfVec2i const & other)
```

[Разбор связанной реализации](symbols-0759.md#sym-758670)

Комментарий исходника

```
Implicitly convert from GfVec2i.
```

<a id="sym-758634"></a>

## GfVec2h::XAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 86 · function

```
GfVec2h GfVec2h::XAxis()
```

AST · строки 86–90

```
87 Объявляет — GfVec2h result(0);
88 Записывает в result[0] значение 1
89 Возвращает result
```

<a id="sym-758635"></a>

## GfVec2h::YAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 92 · function

```
GfVec2h GfVec2h::YAxis()
```

AST · строки 92–96

```
93 Объявляет — GfVec2h result(0);
94 Записывает в result[1] значение 1
95 Возвращает result
```

<a id="sym-758636"></a>

## GfVec2h::Axis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 100 · function

```
GfVec2h GfVec2h::Axis(size_t i)
```

AST · строки 100–105

```
101 Объявляет — GfVec2h result(0);
102 Если (i < 2)
103   Записывает в result[i] значение 1
104 Возвращает result
```

<a id="sym-758637"></a>

## GfVec2h::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 108 · function

```
GfVec2h & GfVec2h::Set(GfHalf s0,GfHalf s1)
```

Границы Ctags · строки 108–112

```
109 Записывает в _data[0] значение s0
110 Записывает в _data[1] значение s1
111 Возвращает *this
```

<a id="sym-758638"></a>

## GfVec2h::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 115 · function

```
GfVec2h & GfVec2h::Set(GfHalf const * a)
```

Возвращает результат Set с аргументами a[0], a[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 115–117

```
116 Возвращает Set(a[0], a[1])
```

<a id="sym-758639"></a>

## GfVec2h::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 120 · function

```
GfHalf const * GfVec2h::data() const
```

AST · строки 120–120

```
120 Возвращает _data
```

<a id="sym-758640"></a>

## GfVec2h::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 121 · function

```
GfHalf * GfVec2h::data()
```

AST · строки 121–121

```
121 Возвращает _data
```

<a id="sym-758641"></a>

## GfVec2h::GetArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 122 · function

```
GfHalf const * GfVec2h::GetArray() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает data()
```

<a id="sym-758642"></a>

## GfVec2h::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 125 · function

```
GfHalf const & GfVec2h::operator [](size_t i) const
```

Возвращает результат индексирования _data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 125–125

```
125 Возвращает _data[i]
```

<a id="sym-758643"></a>

## GfVec2h::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 126 · function

```
GfHalf & GfVec2h::operator [](size_t i)
```

Возвращает результат индексирования _data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 126–126

```
126 Возвращает _data[i]
```

<a id="sym-758644"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 129 · function

```
size_t hash_value(GfVec2h const & vec)
```

Возвращает результат TfHash::Combine с аргументами vec[0], vec[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–131

```
130 Возвращает TfHash::Combine(vec[0], vec[1])
```

<a id="sym-758645"></a>

## GfVec2h::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 134 · function

```
bool GfVec2h::operator ==(GfVec2h const & other) const
```

AST · строки 134–137

```
135 Возвращает _data[0] == other[0] && _data[1] == other[1]
```

<a id="sym-758646"></a>

## GfVec2h::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 138 · function

```
bool GfVec2h::operator !=(GfVec2h const & other) const
```

AST · строки 138–140

```
139 Возвращает !(*this == other)
```

<a id="sym-758647"></a>

## GfVec2h::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 145 · prototype

```
GF_API bool GfVec2h::operator ==(class GfVec2d const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758648"></a>

## GfVec2h::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 148 · prototype

```
GF_API bool GfVec2h::operator ==(class GfVec2f const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758649"></a>

## GfVec2h::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 151 · prototype

```
GF_API bool GfVec2h::operator ==(class GfVec2i const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758650"></a>

## GfVec2h::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 154 · function

```
GfVec2h GfVec2h::operator -() const
```

Возвращает результат GfVec2h с аргументами -_data[0], -_data[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–156

```
155 Возвращает GfVec2h(-_data[0], -_data[1])
```

<a id="sym-758651"></a>

## GfVec2h::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 159 · function

```
GfVec2h & GfVec2h::operator +=(GfVec2h const & other)
```

Границы Ctags · строки 159–163

```
160 Обновляет _data[0] операцией += с other[0]
161 Обновляет _data[1] операцией += с other[1]
162 Возвращает *this
```

<a id="sym-758652"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 164 · function

```
GfVec2h operator +(GfVec2h const & l,GfVec2h const & r)
```

AST · строки 164–166

```
165 Возвращает GfVec2h(l) += r
```

<a id="sym-758653"></a>

## GfVec2h::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 169 · function

```
GfVec2h & GfVec2h::operator -=(GfVec2h const & other)
```

Границы Ctags · строки 169–173

```
170 Обновляет _data[0] операцией -= с other[0]
171 Обновляет _data[1] операцией -= с other[1]
172 Возвращает *this
```

<a id="sym-758654"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 174 · function

```
GfVec2h operator -(GfVec2h const & l,GfVec2h const & r)
```

AST · строки 174–176

```
175 Возвращает GfVec2h(l) -= r
```

<a id="sym-758655"></a>

## GfVec2h::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 179 · function

```
GfVec2h & GfVec2h::operator *=(double s)
```

Границы Ctags · строки 179–183

```
180 Обновляет _data[0] операцией *= с s
181 Обновляет _data[1] операцией *= с s
182 Возвращает *this
```

<a id="sym-758656"></a>

## GfVec2h::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 184 · function

```
GfVec2h GfVec2h::operator *(double s) const
```

AST · строки 184–186

```
185 Возвращает GfVec2h(*this) *= s
```

<a id="sym-758657"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 187 · function

```
GfVec2h operator *(double s,GfVec2h const & v)
```

AST · строки 187–189

```
188 Возвращает v * s
```

<a id="sym-758658"></a>

## GfVec2h::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 193 · function

```
GfVec2h & GfVec2h::operator /=(double s)
```

Границы Ctags · строки 193–198

```
197 Возвращает *this *= (1.0 / s)
```

<a id="sym-758659"></a>

## GfVec2h::operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 199 · function

```
GfVec2h GfVec2h::operator /(double s) const
```

AST · строки 199–201

```
200 Возвращает *this * (1.0 / s)
```

<a id="sym-758660"></a>

## GfVec2h::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 204 · function

```
GfHalf GfVec2h::operator *(GfVec2h const & v) const
```

AST · строки 204–206

```
205 Возвращает _data[0] * v[0] + _data[1] * v[1]
```

<a id="sym-758661"></a>

## GfVec2h::GetProjection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 212 · function

```
GfVec2h GfVec2h::GetProjection(GfVec2h const & v) const
```

AST · строки 212–214

```
213 Возвращает v * (*this * v)
```

<a id="sym-758662"></a>

## GfVec2h::GetComplement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 221 · function

```
GfVec2h GfVec2h::GetComplement(GfVec2h const & b) const
```

AST · строки 221–223

```
222 Возвращает *this - this->GetProjection(b)
```

<a id="sym-758663"></a>

## GfVec2h::GetLengthSq

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 226 · function

```
GfHalf GfVec2h::GetLengthSq() const
```

AST · строки 226–228

```
227 Возвращает *this * *this
```

<a id="sym-758664"></a>

## GfVec2h::GetLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 231 · function

```
GfHalf GfVec2h::GetLength() const
```

AST · строки 231–233

```
232 Возвращает GfSqrt(GetLengthSq())
```

<a id="sym-758665"></a>

## GfVec2h::Normalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 243 · function

```
GfHalf GfVec2h::Normalize(GfHalf eps=0.001)
```

AST · строки 243–249

```
246 Объявляет — GfHalf length = GetLength();
247 Обновляет *this операцией /= с (length > eps) ? length : eps
248 Возвращает length
```

<a id="sym-758666"></a>

## GfVec2h::GetNormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 251 · function

```
GfVec2h GfVec2h::GetNormalized(GfHalf eps=0.001) const
```

AST · строки 251–255

```
252 Объявляет — GfVec2h normalized(*this);
253 Вызывает normalized.Normalize(eps)
254 Возвращает normalized
```

<a id="sym-758667"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 264 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,GfVec2h const &)
```

Комментарий исходника

```
Output a GfVec2h.
\ingroup group_gf_DebuggingOutput
```

<a id="sym-758668"></a>

## GfVec2h::GfVec2h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 276 · function

```
PXR_NAMESPACE_CLOSE_SCOPE PXR_NAMESPACE_OPEN_SCOPE GfVec2h::GfVec2h(class GfVec2d const & other)
```

AST · строки 276–280

```
278 Записывает в _data[0] значение other[0]
279 Записывает в _data[1] значение other[1]
```

<a id="sym-758669"></a>

## GfVec2h::GfVec2h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 282 · function

```
GfVec2h::GfVec2h(class GfVec2f const & other)
```

AST · строки 282–286

```
284 Записывает в _data[0] значение other[0]
285 Записывает в _data[1] значение other[1]
```

<a id="sym-758670"></a>

## GfVec2h::GfVec2h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 288 · function

```
GfVec2h::GfVec2h(class GfVec2i const & other)
```

AST · строки 288–292

```
290 Записывает в _data[0] значение other[0]
291 Записывает в _data[1] значение other[1]
```

<a id="sym-758671"></a>

## GfCompMult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 296 · function

```
GfVec2h GfCompMult(GfVec2h const & v1,GfVec2h const & v2)
```

Возвращает результат GfVec2h с аргументами  v1[0] * v2[0], v1[1] * v2[1] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–301

```
297 Возвращает GfVec2h( v1[0] * v2[0], v1[1] * v2[1] )
```

<a id="sym-758672"></a>

## GfCompDiv

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 305 · function

```
GfVec2h GfCompDiv(GfVec2h const & v1,GfVec2h const & v2)
```

Возвращает результат GfVec2h с аргументами  v1[0] / v2[0], v1[1] / v2[1] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–310

```
306 Возвращает GfVec2h( v1[0] / v2[0], v1[1] / v2[1] )
```

<a id="sym-758673"></a>

## GfDot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 314 · function

```
GfHalf GfDot(GfVec2h const & v1,GfVec2h const & v2)
```

AST · строки 314–316

```
315 Возвращает v1 * v2
```

<a id="sym-758674"></a>

## GfGetLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 321 · function

```
GfHalf GfGetLength(GfVec2h const & v)
```

Возвращает результат v.GetLength без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–324

```
323 Возвращает v.GetLength()
```

<a id="sym-758675"></a>

## GfNormalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 330 · function

```
GfHalf GfNormalize(GfVec2h * v,GfHalf eps=0.001)
```

Возвращает результат v->Normalize с аргументами eps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает v->Normalize(eps)
```

<a id="sym-758676"></a>

## GfGetNormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 339 · function

```
GfVec2h GfGetNormalized(GfVec2h const & v,GfHalf eps=0.001)
```

Возвращает результат v.GetNormalized с аргументами eps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–342

```
341 Возвращает v.GetNormalized(eps)
```

<a id="sym-758677"></a>

## GfGetProjection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 349 · function

```
GfVec2h GfGetProjection(GfVec2h const & a,GfVec2h const & b)
```

Возвращает результат a.GetProjection с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–352

```
351 Возвращает a.GetProjection(b)
```

<a id="sym-758678"></a>

## GfGetComplement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 359 · function

```
GfVec2h GfGetComplement(GfVec2h const & a,GfVec2h const & b)
```

Возвращает результат a.GetComplement с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–362

```
361 Возвращает a.GetComplement(b)
```

<a id="sym-758679"></a>

## GfIsClose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2h.h, строка 367 · function

```
bool GfIsClose(GfVec2h const & v1,GfVec2h const & v2,double tolerance)
```

AST · строки 367–371

```
369 Объявляет — GfVec2h delta = v1 - v2;
370 Возвращает delta.GetLengthSq() <= tolerance * tolerance
```

<a id="sym-758680"></a>

## GfVec2i::GfVec2i

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 52 · prototype

```
GfVec2i::GfVec2i()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-758681"></a>

## GfVec2i::GfVec2i

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 55 · function

```
GfVec2i::GfVec2i(int value)
```

AST · строки 55–58

```
56 Инициализирует — : _data{ value, value }
57 Пустое тело функции.
```

<a id="sym-758682"></a>

## GfVec2i::GfVec2i

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 61 · function

```
GfVec2i::GfVec2i(int s0,int s1)
```

AST · строки 61–64

```
62 Инициализирует — : _data{ s0, s1 }
63 Пустое тело функции.
```

<a id="sym-758683"></a>

## GfVec2i::GfVec2i

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 68 · function

```
GfVec2i::GfVec2i(Scl const * p)
```

AST · строки 68–71

```
69 Инициализирует — : _data{ p[0], p[1] }
70 Пустое тело функции.
```

<a id="sym-758684"></a>

## GfVec2i::XAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 74 · function

```
GfVec2i GfVec2i::XAxis()
```

AST · строки 74–78

```
75 Объявляет — GfVec2i result(0);
76 Записывает в result[0] значение 1
77 Возвращает result
```

<a id="sym-758685"></a>

## GfVec2i::YAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 80 · function

```
GfVec2i GfVec2i::YAxis()
```

AST · строки 80–84

```
81 Объявляет — GfVec2i result(0);
82 Записывает в result[1] значение 1
83 Возвращает result
```

<a id="sym-758686"></a>

## GfVec2i::Axis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 88 · function

```
GfVec2i GfVec2i::Axis(size_t i)
```

AST · строки 88–93

```
89 Объявляет — GfVec2i result(0);
90 Если (i < 2)
91   Записывает в result[i] значение 1
92 Возвращает result
```

<a id="sym-758687"></a>

## GfVec2i::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 96 · function

```
GfVec2i & GfVec2i::Set(int s0,int s1)
```

Границы Ctags · строки 96–100

```
97 Записывает в _data[0] значение s0
98 Записывает в _data[1] значение s1
99 Возвращает *this
```

<a id="sym-758688"></a>

## GfVec2i::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 103 · function

```
GfVec2i & GfVec2i::Set(int const * a)
```

Возвращает результат Set с аргументами a[0], a[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 103–105

```
104 Возвращает Set(a[0], a[1])
```

<a id="sym-758689"></a>

## GfVec2i::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 108 · function

```
int const * GfVec2i::data() const
```

AST · строки 108–108

```
108 Возвращает _data
```

<a id="sym-758690"></a>

## GfVec2i::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 109 · function

```
int * GfVec2i::data()
```

AST · строки 109–109

```
109 Возвращает _data
```

<a id="sym-758691"></a>

## GfVec2i::GetArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 110 · function

```
int const * GfVec2i::GetArray() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает data()
```

<a id="sym-758692"></a>

## GfVec2i::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 113 · function

```
int const & GfVec2i::operator [](size_t i) const
```

Возвращает результат индексирования _data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 113–113

```
113 Возвращает _data[i]
```

<a id="sym-758693"></a>

## GfVec2i::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 114 · function

```
int & GfVec2i::operator [](size_t i)
```

Возвращает результат индексирования _data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 114–114

```
114 Возвращает _data[i]
```

<a id="sym-758694"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 117 · function

```
size_t hash_value(GfVec2i const & vec)
```

Возвращает результат TfHash::Combine с аргументами vec[0], vec[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–119

```
118 Возвращает TfHash::Combine(vec[0], vec[1])
```

<a id="sym-758695"></a>

## GfVec2i::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 122 · function

```
bool GfVec2i::operator ==(GfVec2i const & other) const
```

AST · строки 122–125

```
123 Возвращает _data[0] == other[0] && _data[1] == other[1]
```

<a id="sym-758696"></a>

## GfVec2i::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 126 · function

```
bool GfVec2i::operator !=(GfVec2i const & other) const
```

AST · строки 126–128

```
127 Возвращает !(*this == other)
```

<a id="sym-758697"></a>

## GfVec2i::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 133 · prototype

```
GF_API bool GfVec2i::operator ==(class GfVec2d const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758698"></a>

## GfVec2i::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 136 · prototype

```
GF_API bool GfVec2i::operator ==(class GfVec2f const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758699"></a>

## GfVec2i::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 139 · prototype

```
GF_API bool GfVec2i::operator ==(class GfVec2h const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758700"></a>

## GfVec2i::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 142 · function

```
GfVec2i GfVec2i::operator -() const
```

Возвращает результат GfVec2i с аргументами -_data[0], -_data[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–144

```
143 Возвращает GfVec2i(-_data[0], -_data[1])
```

<a id="sym-758701"></a>

## GfVec2i::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 147 · function

```
GfVec2i & GfVec2i::operator +=(GfVec2i const & other)
```

Границы Ctags · строки 147–151

```
148 Обновляет _data[0] операцией += с other[0]
149 Обновляет _data[1] операцией += с other[1]
150 Возвращает *this
```

<a id="sym-758702"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 152 · function

```
GfVec2i operator +(GfVec2i const & l,GfVec2i const & r)
```

AST · строки 152–154

```
153 Возвращает GfVec2i(l) += r
```

<a id="sym-758703"></a>

## GfVec2i::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 157 · function

```
GfVec2i & GfVec2i::operator -=(GfVec2i const & other)
```

Границы Ctags · строки 157–161

```
158 Обновляет _data[0] операцией -= с other[0]
159 Обновляет _data[1] операцией -= с other[1]
160 Возвращает *this
```

<a id="sym-758704"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 162 · function

```
GfVec2i operator -(GfVec2i const & l,GfVec2i const & r)
```

AST · строки 162–164

```
163 Возвращает GfVec2i(l) -= r
```

<a id="sym-758705"></a>

## GfVec2i::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 167 · function

```
GfVec2i & GfVec2i::operator *=(double s)
```

Границы Ctags · строки 167–171

```
168 Обновляет _data[0] операцией *= с s
169 Обновляет _data[1] операцией *= с s
170 Возвращает *this
```

<a id="sym-758706"></a>

## GfVec2i::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 172 · function

```
GfVec2i GfVec2i::operator *(double s) const
```

AST · строки 172–174

```
173 Возвращает GfVec2i(*this) *= s
```

<a id="sym-758707"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 175 · function

```
GfVec2i operator *(double s,GfVec2i const & v)
```

AST · строки 175–177

```
176 Возвращает v * s
```

<a id="sym-758708"></a>

## GfVec2i::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 180 · function

```
GfVec2i & GfVec2i::operator /=(int s)
```

Границы Ctags · строки 180–184

```
181 Обновляет _data[0] операцией /= с s
182 Обновляет _data[1] операцией /= с s
183 Возвращает *this
```

<a id="sym-758709"></a>

## GfVec2i::operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 185 · function

```
GfVec2i GfVec2i::operator /(int s) const
```

AST · строки 185–187

```
186 Возвращает GfVec2i(*this) /= s
```

<a id="sym-758710"></a>

## GfVec2i::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 190 · function

```
int GfVec2i::operator *(GfVec2i const & v) const
```

AST · строки 190–192

```
191 Возвращает _data[0] * v[0] + _data[1] * v[1]
```

<a id="sym-758711"></a>

## GfVec2i::GetProjection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 198 · function

```
GfVec2i GfVec2i::GetProjection(GfVec2i const & v) const
```

AST · строки 198–200

```
199 Возвращает v * (*this * v)
```

<a id="sym-758712"></a>

## GfVec2i::GetComplement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 207 · function

```
GfVec2i GfVec2i::GetComplement(GfVec2i const & b) const
```

AST · строки 207–209

```
208 Возвращает *this - this->GetProjection(b)
```

<a id="sym-758713"></a>

## GfVec2i::GetLengthSq

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 212 · function

```
int GfVec2i::GetLengthSq() const
```

AST · строки 212–214

```
213 Возвращает *this * *this
```

<a id="sym-758714"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 223 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,GfVec2i const &)
```

Комментарий исходника

```
Output a GfVec2i.
\ingroup group_gf_DebuggingOutput
```

<a id="sym-758715"></a>

## GfCompMult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 228 · function

```
GfVec2i GfCompMult(GfVec2i const & v1,GfVec2i const & v2)
```

Возвращает результат GfVec2i с аргументами  v1[0] * v2[0], v1[1] * v2[1] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–233

```
229 Возвращает GfVec2i( v1[0] * v2[0], v1[1] * v2[1] )
```

<a id="sym-758716"></a>

## GfCompDiv

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 237 · function

```
GfVec2i GfCompDiv(GfVec2i const & v1,GfVec2i const & v2)
```

Возвращает результат GfVec2i с аргументами  v1[0] / v2[0], v1[1] / v2[1] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–242

```
238 Возвращает GfVec2i( v1[0] / v2[0], v1[1] / v2[1] )
```

<a id="sym-758717"></a>

## GfDot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec2i.h, строка 246 · function

```
int GfDot(GfVec2i const & v1,GfVec2i const & v2)
```

AST · строки 246–248

```
247 Возвращает v1 * v2
```

<a id="sym-758718"></a>

## GfVec3d::GfVec3d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 54 · prototype

```
GfVec3d::GfVec3d()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-758719"></a>

## GfVec3d::GfVec3d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 57 · function

```
GfVec3d::GfVec3d(double value)
```

AST · строки 57–60

```
58 Инициализирует — : _data{ value, value, value }
59 Пустое тело функции.
```

<a id="sym-758720"></a>

## GfVec3d::GfVec3d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 63 · function

```
GfVec3d::GfVec3d(double s0,double s1,double s2)
```

AST · строки 63–66

```
64 Инициализирует — : _data{ s0, s1, s2 }
65 Пустое тело функции.
```

<a id="sym-758721"></a>

## GfVec3d::GfVec3d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 70 · function

```
GfVec3d::GfVec3d(Scl const * p)
```

AST · строки 70–73

```
71 Инициализирует — : _data{ p[0], p[1], p[2] }
72 Пустое тело функции.
```

<a id="sym-758722"></a>

## GfVec3d::GfVec3d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 76 · prototype

```
GfVec3d::GfVec3d(class GfVec3f const & other)
```

Комментарий исходника

```
Implicitly convert from GfVec3f.
```

<a id="sym-758723"></a>

## GfVec3d::GfVec3d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 79 · prototype

```
GfVec3d::GfVec3d(class GfVec3h const & other)
```

[Разбор связанной реализации](symbols-0759.md#sym-758763)

Комментарий исходника

```
Implicitly convert from GfVec3h.
```

<a id="sym-758724"></a>

## GfVec3d::GfVec3d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 82 · prototype

```
GfVec3d::GfVec3d(class GfVec3i const & other)
```

[Разбор связанной реализации](symbols-0759.md#sym-758764)

Комментарий исходника

```
Implicitly convert from GfVec3i.
```

<a id="sym-758725"></a>

## GfVec3d::XAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 85 · function

```
GfVec3d GfVec3d::XAxis()
```

AST · строки 85–89

```
86 Объявляет — GfVec3d result(0);
87 Записывает в result[0] значение 1
88 Возвращает result
```

<a id="sym-758726"></a>

## GfVec3d::YAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 91 · function

```
GfVec3d GfVec3d::YAxis()
```

AST · строки 91–95

```
92 Объявляет — GfVec3d result(0);
93 Записывает в result[1] значение 1
94 Возвращает result
```

<a id="sym-758727"></a>

## GfVec3d::ZAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 97 · function

```
GfVec3d GfVec3d::ZAxis()
```

AST · строки 97–101

```
98 Объявляет — GfVec3d result(0);
99 Записывает в result[2] значение 1
100 Возвращает result
```

<a id="sym-758728"></a>

## GfVec3d::Axis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 105 · function

```
GfVec3d GfVec3d::Axis(size_t i)
```

AST · строки 105–110

```
106 Объявляет — GfVec3d result(0);
107 Если (i < 3)
108   Записывает в result[i] значение 1
109 Возвращает result
```

<a id="sym-758729"></a>

## GfVec3d::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 113 · function

```
GfVec3d & GfVec3d::Set(double s0,double s1,double s2)
```

Границы Ctags · строки 113–118

```
114 Записывает в _data[0] значение s0
115 Записывает в _data[1] значение s1
116 Записывает в _data[2] значение s2
117 Возвращает *this
```

<a id="sym-758730"></a>

## GfVec3d::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 121 · function

```
GfVec3d & GfVec3d::Set(double const * a)
```

Возвращает результат Set с аргументами a[0], a[1], a[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 121–123

```
122 Возвращает Set(a[0], a[1], a[2])
```

<a id="sym-758731"></a>

## GfVec3d::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 126 · function

```
double const * GfVec3d::data() const
```

AST · строки 126–126

```
126 Возвращает _data
```

<a id="sym-758732"></a>

## GfVec3d::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 127 · function

```
double * GfVec3d::data()
```

AST · строки 127–127

```
127 Возвращает _data
```

<a id="sym-758733"></a>

## GfVec3d::GetArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 128 · function

```
double const * GfVec3d::GetArray() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает data()
```

<a id="sym-758734"></a>

## GfVec3d::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 131 · function

```
double const & GfVec3d::operator [](size_t i) const
```

Возвращает результат индексирования _data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 131–131

```
131 Возвращает _data[i]
```

<a id="sym-758735"></a>

## GfVec3d::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 132 · function

```
double & GfVec3d::operator [](size_t i)
```

Возвращает результат индексирования _data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 132–132

```
132 Возвращает _data[i]
```

<a id="sym-758736"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 135 · function

```
size_t hash_value(GfVec3d const & vec)
```

Возвращает результат TfHash::Combine с аргументами vec[0], vec[1], vec[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–137

```
136 Возвращает TfHash::Combine(vec[0], vec[1], vec[2])
```

<a id="sym-758737"></a>

## GfVec3d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 140 · function

```
bool GfVec3d::operator ==(GfVec3d const & other) const
```

AST · строки 140–144

```
141 Возвращает _data[0] == other[0] && _data[1] == other[1] && _data[2] == other[2]
```

<a id="sym-758738"></a>

## GfVec3d::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 145 · function

```
bool GfVec3d::operator !=(GfVec3d const & other) const
```

AST · строки 145–147

```
146 Возвращает !(*this == other)
```

<a id="sym-758739"></a>

## GfVec3d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 152 · prototype

```
GF_API bool GfVec3d::operator ==(class GfVec3f const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758740"></a>

## GfVec3d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 155 · prototype

```
GF_API bool GfVec3d::operator ==(class GfVec3h const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758741"></a>

## GfVec3d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 158 · prototype

```
GF_API bool GfVec3d::operator ==(class GfVec3i const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758742"></a>

## GfVec3d::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 161 · function

```
GfVec3d GfVec3d::operator -() const
```

Возвращает результат GfVec3d с аргументами -_data[0], -_data[1], -_data[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–163

```
162 Возвращает GfVec3d(-_data[0], -_data[1], -_data[2])
```

<a id="sym-758743"></a>

## GfVec3d::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 166 · function

```
GfVec3d & GfVec3d::operator +=(GfVec3d const & other)
```

Границы Ctags · строки 166–171

```
167 Обновляет _data[0] операцией += с other[0]
168 Обновляет _data[1] операцией += с other[1]
169 Обновляет _data[2] операцией += с other[2]
170 Возвращает *this
```

<a id="sym-758744"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 172 · function

```
GfVec3d operator +(GfVec3d const & l,GfVec3d const & r)
```

AST · строки 172–174

```
173 Возвращает GfVec3d(l) += r
```

<a id="sym-758745"></a>

## GfVec3d::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 177 · function

```
GfVec3d & GfVec3d::operator -=(GfVec3d const & other)
```

Границы Ctags · строки 177–182

```
178 Обновляет _data[0] операцией -= с other[0]
179 Обновляет _data[1] операцией -= с other[1]
180 Обновляет _data[2] операцией -= с other[2]
181 Возвращает *this
```

<a id="sym-758746"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 183 · function

```
GfVec3d operator -(GfVec3d const & l,GfVec3d const & r)
```

AST · строки 183–185

```
184 Возвращает GfVec3d(l) -= r
```

<a id="sym-758747"></a>

## GfVec3d::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 188 · function

```
GfVec3d & GfVec3d::operator *=(double s)
```

Границы Ctags · строки 188–193

```
189 Обновляет _data[0] операцией *= с s
190 Обновляет _data[1] операцией *= с s
191 Обновляет _data[2] операцией *= с s
192 Возвращает *this
```

<a id="sym-758748"></a>

## GfVec3d::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 194 · function

```
GfVec3d GfVec3d::operator *(double s) const
```

AST · строки 194–196

```
195 Возвращает GfVec3d(*this) *= s
```

<a id="sym-758749"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 197 · function

```
GfVec3d operator *(double s,GfVec3d const & v)
```

AST · строки 197–199

```
198 Возвращает v * s
```

<a id="sym-758750"></a>

## GfVec3d::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 203 · function

```
GfVec3d & GfVec3d::operator /=(double s)
```

Границы Ctags · строки 203–208

```
207 Возвращает *this *= (1.0 / s)
```

<a id="sym-758751"></a>

## GfVec3d::operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 209 · function

```
GfVec3d GfVec3d::operator /(double s) const
```

AST · строки 209–211

```
210 Возвращает *this * (1.0 / s)
```

<a id="sym-758752"></a>

## GfVec3d::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 214 · function

```
double GfVec3d::operator *(GfVec3d const & v) const
```

AST · строки 214–216

```
215 Возвращает _data[0] * v[0] + _data[1] * v[1] + _data[2] * v[2]
```

<a id="sym-758753"></a>

## GfVec3d::GetProjection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 222 · function

```
GfVec3d GfVec3d::GetProjection(GfVec3d const & v) const
```

AST · строки 222–224

```
223 Возвращает v * (*this * v)
```

<a id="sym-758754"></a>

## GfVec3d::GetComplement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 231 · function

```
GfVec3d GfVec3d::GetComplement(GfVec3d const & b) const
```

AST · строки 231–233

```
232 Возвращает *this - this->GetProjection(b)
```

<a id="sym-758755"></a>

## GfVec3d::GetLengthSq

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 236 · function

```
double GfVec3d::GetLengthSq() const
```

AST · строки 236–238

```
237 Возвращает *this * *this
```

<a id="sym-758756"></a>

## GfVec3d::GetLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 241 · function

```
double GfVec3d::GetLength() const
```

AST · строки 241–243

```
242 Возвращает GfSqrt(GetLengthSq())
```

<a id="sym-758757"></a>

## GfVec3d::Normalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 253 · function

```
double GfVec3d::Normalize(double eps=GF_MIN_VECTOR_LENGTH)
```

AST · строки 253–259

```
256 Объявляет — double length = GetLength();
257 Обновляет *this операцией /= с (length > eps) ? length : eps
258 Возвращает length
```

<a id="sym-758758"></a>

## GfVec3d::GetNormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 261 · function

```
GfVec3d GfVec3d::GetNormalized(double eps=GF_MIN_VECTOR_LENGTH) const
```

AST · строки 261–265

```
262 Объявляет — GfVec3d normalized(*this);
263 Вызывает normalized.Normalize(eps)
264 Возвращает normalized
```

<a id="sym-758759"></a>

## GfVec3d::OrthogonalizeBasis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 277 · prototype

```
GF_API bool GfVec3d::OrthogonalizeBasis(GfVec3d * tx,GfVec3d * ty,GfVec3d * tz,const bool normalize,double eps=GF_MIN_ORTHO_TOLERANCE)
```

Реализация для этой записи пока не установлена.

<a id="sym-758760"></a>

## GfVec3d::BuildOrthonormalFrame

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 287 · prototype

```
GF_API void GfVec3d::BuildOrthonormalFrame(GfVec3d * v1,GfVec3d * v2,double eps=GF_MIN_VECTOR_LENGTH) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758761"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 297 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,GfVec3d const &)
```

Комментарий исходника

```
Output a GfVec3d.
\ingroup group_gf_DebuggingOutput
```

<a id="sym-758762"></a>

## GfVec3d::GfVec3d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 309 · function

```
PXR_NAMESPACE_CLOSE_SCOPE PXR_NAMESPACE_OPEN_SCOPE GfVec3d::GfVec3d(class GfVec3f const & other)
```

AST · строки 309–314

```
311 Записывает в _data[0] значение other[0]
312 Записывает в _data[1] значение other[1]
313 Записывает в _data[2] значение other[2]
```

<a id="sym-758763"></a>

## GfVec3d::GfVec3d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 316 · function

```
GfVec3d::GfVec3d(class GfVec3h const & other)
```

AST · строки 316–321

```
318 Записывает в _data[0] значение other[0]
319 Записывает в _data[1] значение other[1]
320 Записывает в _data[2] значение other[2]
```

<a id="sym-758764"></a>

## GfVec3d::GfVec3d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 323 · function

```
GfVec3d::GfVec3d(class GfVec3i const & other)
```

AST · строки 323–328

```
325 Записывает в _data[0] значение other[0]
326 Записывает в _data[1] значение other[1]
327 Записывает в _data[2] значение other[2]
```

<a id="sym-758765"></a>

## GfCompMult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 332 · function

```
GfVec3d GfCompMult(GfVec3d const & v1,GfVec3d const & v2)
```

Возвращает результат GfVec3d с аргументами  v1[0] * v2[0], v1[1] * v2[1], v1[2] * v2[2] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–338

```
333 Возвращает GfVec3d( v1[0] * v2[0], v1[1] * v2[1], v1[2] * v2[2] )
```

<a id="sym-758766"></a>

## GfCompDiv

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 342 · function

```
GfVec3d GfCompDiv(GfVec3d const & v1,GfVec3d const & v2)
```

Возвращает результат GfVec3d с аргументами  v1[0] / v2[0], v1[1] / v2[1], v1[2] / v2[2] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–348

```
343 Возвращает GfVec3d( v1[0] / v2[0], v1[1] / v2[1], v1[2] / v2[2] )
```

<a id="sym-758767"></a>

## GfDot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 352 · function

```
double GfDot(GfVec3d const & v1,GfVec3d const & v2)
```

AST · строки 352–354

```
353 Возвращает v1 * v2
```

<a id="sym-758768"></a>

## GfGetLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 359 · function

```
double GfGetLength(GfVec3d const & v)
```

Возвращает результат v.GetLength без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–362

```
361 Возвращает v.GetLength()
```

<a id="sym-758769"></a>

## GfNormalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 368 · function

```
double GfNormalize(GfVec3d * v,double eps=GF_MIN_VECTOR_LENGTH)
```

Возвращает результат v->Normalize с аргументами eps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–371

```
370 Возвращает v->Normalize(eps)
```

<a id="sym-758770"></a>

## GfGetNormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 377 · function

```
GfVec3d GfGetNormalized(GfVec3d const & v,double eps=GF_MIN_VECTOR_LENGTH)
```

Возвращает результат v.GetNormalized с аргументами eps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–380

```
379 Возвращает v.GetNormalized(eps)
```

<a id="sym-758771"></a>

## GfGetProjection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 387 · function

```
GfVec3d GfGetProjection(GfVec3d const & a,GfVec3d const & b)
```

Возвращает результат a.GetProjection с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–390

```
389 Возвращает a.GetProjection(b)
```

<a id="sym-758772"></a>

## GfGetComplement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 397 · function

```
GfVec3d GfGetComplement(GfVec3d const & a,GfVec3d const & b)
```

Возвращает результат a.GetComplement с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–400

```
399 Возвращает a.GetComplement(b)
```

<a id="sym-758773"></a>

## GfIsClose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 405 · function

```
bool GfIsClose(GfVec3d const & v1,GfVec3d const & v2,double tolerance)
```

AST · строки 405–409

```
407 Объявляет — GfVec3d delta = v1 - v2;
408 Возвращает delta.GetLengthSq() <= tolerance * tolerance
```

<a id="sym-758774"></a>

## GfOrthogonalizeBasis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 413 · prototype

```
GF_API bool GfOrthogonalizeBasis(GfVec3d * tx,GfVec3d * ty,GfVec3d * tz,bool normalize,double eps=GF_MIN_ORTHO_TOLERANCE)
```

Реализация для этой записи пока не установлена.

<a id="sym-758775"></a>

## GfBuildOrthonormalFrame

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 417 · prototype

```
GF_API void GfBuildOrthonormalFrame(GfVec3d const & v0,GfVec3d * v1,GfVec3d * v2,double eps=GF_MIN_VECTOR_LENGTH)
```

Реализация для этой записи пока не установлена.

<a id="sym-758776"></a>

## GfCross

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 424 · function

```
GfVec3d GfCross(GfVec3d const & v1,GfVec3d const & v2)
```

Возвращает результат GfVec3d с аргументами  v1[1] * v2[2] - v1[2] * v2[1], v1[2] * v2[0] - v1[0] * v2[2], v1[0] * v2[1] - v1[1] * v2[0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–430

```
426 Возвращает GfVec3d( v1[1] * v2[2] - v1[2] * v2[1], v1[2] * v2[0] - v1[0] * v2[2], v1[0] * v2[1] - v1[1] * v2[0])
```

<a id="sym-758777"></a>

## operator ^

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 435 · function

```
GfVec3d operator ^(GfVec3d const & v1,GfVec3d const & v2)
```

Возвращает результат GfCross с аргументами v1, v2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–438

```
437 Возвращает GfCross(v1, v2)
```

<a id="sym-758778"></a>

## GfSlerp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3d.h, строка 442 · prototype

```
GF_API GfVec3d GfSlerp(double alpha,GfVec3d const & v0,GfVec3d const & v1)
```

Реализация для этой записи пока не установлена.

<a id="sym-758779"></a>

## GfVec3f::GfVec3f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 54 · prototype

```
GfVec3f::GfVec3f()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-758780"></a>

## GfVec3f::GfVec3f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 57 · function

```
GfVec3f::GfVec3f(float value)
```

AST · строки 57–60

```
58 Инициализирует — : _data{ value, value, value }
59 Пустое тело функции.
```

<a id="sym-758781"></a>

## GfVec3f::GfVec3f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 63 · function

```
GfVec3f::GfVec3f(float s0,float s1,float s2)
```

AST · строки 63–66

```
64 Инициализирует — : _data{ s0, s1, s2 }
65 Пустое тело функции.
```

<a id="sym-758782"></a>

## GfVec3f::GfVec3f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 70 · function

```
GfVec3f::GfVec3f(Scl const * p)
```

AST · строки 70–73

```
71 Инициализирует — : _data{ p[0], p[1], p[2] }
72 Пустое тело функции.
```

<a id="sym-758783"></a>

## GfVec3f::GfVec3f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 76 · prototype

```
GfVec3f::GfVec3f(class GfVec3d const & other)
```

Комментарий исходника

```
Construct from GfVec3d.
```

<a id="sym-758784"></a>

## GfVec3f::GfVec3f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 79 · prototype

```
GfVec3f::GfVec3f(class GfVec3h const & other)
```

[Разбор связанной реализации](symbols-0759.md#sym-758824)

Комментарий исходника

```
Implicitly convert from GfVec3h.
```

<a id="sym-758785"></a>

## GfVec3f::GfVec3f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 82 · prototype

```
GfVec3f::GfVec3f(class GfVec3i const & other)
```

[Разбор связанной реализации](symbols-0759.md#sym-758825)

Комментарий исходника

```
Implicitly convert from GfVec3i.
```

<a id="sym-758786"></a>

## GfVec3f::XAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 85 · function

```
GfVec3f GfVec3f::XAxis()
```

AST · строки 85–89

```
86 Объявляет — GfVec3f result(0);
87 Записывает в result[0] значение 1
88 Возвращает result
```

<a id="sym-758787"></a>

## GfVec3f::YAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 91 · function

```
GfVec3f GfVec3f::YAxis()
```

AST · строки 91–95

```
92 Объявляет — GfVec3f result(0);
93 Записывает в result[1] значение 1
94 Возвращает result
```

<a id="sym-758788"></a>

## GfVec3f::ZAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 97 · function

```
GfVec3f GfVec3f::ZAxis()
```

AST · строки 97–101

```
98 Объявляет — GfVec3f result(0);
99 Записывает в result[2] значение 1
100 Возвращает result
```

<a id="sym-758789"></a>

## GfVec3f::Axis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 105 · function

```
GfVec3f GfVec3f::Axis(size_t i)
```

AST · строки 105–110

```
106 Объявляет — GfVec3f result(0);
107 Если (i < 3)
108   Записывает в result[i] значение 1
109 Возвращает result
```

<a id="sym-758790"></a>

## GfVec3f::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 113 · function

```
GfVec3f & GfVec3f::Set(float s0,float s1,float s2)
```

Границы Ctags · строки 113–118

```
114 Записывает в _data[0] значение s0
115 Записывает в _data[1] значение s1
116 Записывает в _data[2] значение s2
117 Возвращает *this
```

<a id="sym-758791"></a>

## GfVec3f::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 121 · function

```
GfVec3f & GfVec3f::Set(float const * a)
```

Возвращает результат Set с аргументами a[0], a[1], a[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 121–123

```
122 Возвращает Set(a[0], a[1], a[2])
```

<a id="sym-758792"></a>

## GfVec3f::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 126 · function

```
float const * GfVec3f::data() const
```

AST · строки 126–126

```
126 Возвращает _data
```

<a id="sym-758793"></a>

## GfVec3f::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 127 · function

```
float * GfVec3f::data()
```

AST · строки 127–127

```
127 Возвращает _data
```

<a id="sym-758794"></a>

## GfVec3f::GetArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 128 · function

```
float const * GfVec3f::GetArray() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает data()
```

<a id="sym-758795"></a>

## GfVec3f::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 131 · function

```
float const & GfVec3f::operator [](size_t i) const
```

Возвращает результат индексирования _data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 131–131

```
131 Возвращает _data[i]
```

<a id="sym-758796"></a>

## GfVec3f::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 132 · function

```
float & GfVec3f::operator [](size_t i)
```

Возвращает результат индексирования _data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 132–132

```
132 Возвращает _data[i]
```

<a id="sym-758797"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 135 · function

```
size_t hash_value(GfVec3f const & vec)
```

Возвращает результат TfHash::Combine с аргументами vec[0], vec[1], vec[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–137

```
136 Возвращает TfHash::Combine(vec[0], vec[1], vec[2])
```

<a id="sym-758798"></a>

## GfVec3f::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 140 · function

```
bool GfVec3f::operator ==(GfVec3f const & other) const
```

AST · строки 140–144

```
141 Возвращает _data[0] == other[0] && _data[1] == other[1] && _data[2] == other[2]
```

<a id="sym-758799"></a>

## GfVec3f::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 145 · function

```
bool GfVec3f::operator !=(GfVec3f const & other) const
```

AST · строки 145–147

```
146 Возвращает !(*this == other)
```

<a id="sym-758800"></a>

## GfVec3f::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 152 · prototype

```
GF_API bool GfVec3f::operator ==(class GfVec3d const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758801"></a>

## GfVec3f::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 155 · prototype

```
GF_API bool GfVec3f::operator ==(class GfVec3h const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758802"></a>

## GfVec3f::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 158 · prototype

```
GF_API bool GfVec3f::operator ==(class GfVec3i const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758803"></a>

## GfVec3f::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 161 · function

```
GfVec3f GfVec3f::operator -() const
```

Возвращает результат GfVec3f с аргументами -_data[0], -_data[1], -_data[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–163

```
162 Возвращает GfVec3f(-_data[0], -_data[1], -_data[2])
```

<a id="sym-758804"></a>

## GfVec3f::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 166 · function

```
GfVec3f & GfVec3f::operator +=(GfVec3f const & other)
```

Границы Ctags · строки 166–171

```
167 Обновляет _data[0] операцией += с other[0]
168 Обновляет _data[1] операцией += с other[1]
169 Обновляет _data[2] операцией += с other[2]
170 Возвращает *this
```

<a id="sym-758805"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 172 · function

```
GfVec3f operator +(GfVec3f const & l,GfVec3f const & r)
```

AST · строки 172–174

```
173 Возвращает GfVec3f(l) += r
```

<a id="sym-758806"></a>

## GfVec3f::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 177 · function

```
GfVec3f & GfVec3f::operator -=(GfVec3f const & other)
```

Границы Ctags · строки 177–182

```
178 Обновляет _data[0] операцией -= с other[0]
179 Обновляет _data[1] операцией -= с other[1]
180 Обновляет _data[2] операцией -= с other[2]
181 Возвращает *this
```

<a id="sym-758807"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 183 · function

```
GfVec3f operator -(GfVec3f const & l,GfVec3f const & r)
```

AST · строки 183–185

```
184 Возвращает GfVec3f(l) -= r
```

<a id="sym-758808"></a>

## GfVec3f::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 188 · function

```
GfVec3f & GfVec3f::operator *=(double s)
```

Границы Ctags · строки 188–193

```
189 Обновляет _data[0] операцией *= с s
190 Обновляет _data[1] операцией *= с s
191 Обновляет _data[2] операцией *= с s
192 Возвращает *this
```

<a id="sym-758809"></a>

## GfVec3f::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 194 · function

```
GfVec3f GfVec3f::operator *(double s) const
```

AST · строки 194–196

```
195 Возвращает GfVec3f(*this) *= s
```

<a id="sym-758810"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 197 · function

```
GfVec3f operator *(double s,GfVec3f const & v)
```

AST · строки 197–199

```
198 Возвращает v * s
```

<a id="sym-758811"></a>

## GfVec3f::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 203 · function

```
GfVec3f & GfVec3f::operator /=(double s)
```

Границы Ctags · строки 203–208

```
207 Возвращает *this *= (1.0 / s)
```

<a id="sym-758812"></a>

## GfVec3f::operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 209 · function

```
GfVec3f GfVec3f::operator /(double s) const
```

AST · строки 209–211

```
210 Возвращает *this * (1.0 / s)
```

<a id="sym-758813"></a>

## GfVec3f::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 214 · function

```
float GfVec3f::operator *(GfVec3f const & v) const
```

AST · строки 214–216

```
215 Возвращает _data[0] * v[0] + _data[1] * v[1] + _data[2] * v[2]
```

<a id="sym-758814"></a>

## GfVec3f::GetProjection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 222 · function

```
GfVec3f GfVec3f::GetProjection(GfVec3f const & v) const
```

AST · строки 222–224

```
223 Возвращает v * (*this * v)
```

<a id="sym-758815"></a>

## GfVec3f::GetComplement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 231 · function

```
GfVec3f GfVec3f::GetComplement(GfVec3f const & b) const
```

AST · строки 231–233

```
232 Возвращает *this - this->GetProjection(b)
```

<a id="sym-758816"></a>

## GfVec3f::GetLengthSq

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 236 · function

```
float GfVec3f::GetLengthSq() const
```

AST · строки 236–238

```
237 Возвращает *this * *this
```

<a id="sym-758817"></a>

## GfVec3f::GetLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 241 · function

```
float GfVec3f::GetLength() const
```

AST · строки 241–243

```
242 Возвращает GfSqrt(GetLengthSq())
```

<a id="sym-758818"></a>

## GfVec3f::Normalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 253 · function

```
float GfVec3f::Normalize(float eps=GF_MIN_VECTOR_LENGTH)
```

AST · строки 253–259

```
256 Объявляет — float length = GetLength();
257 Обновляет *this операцией /= с (length > eps) ? length : eps
258 Возвращает length
```

<a id="sym-758819"></a>

## GfVec3f::GetNormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 261 · function

```
GfVec3f GfVec3f::GetNormalized(float eps=GF_MIN_VECTOR_LENGTH) const
```

AST · строки 261–265

```
262 Объявляет — GfVec3f normalized(*this);
263 Вызывает normalized.Normalize(eps)
264 Возвращает normalized
```

<a id="sym-758820"></a>

## GfVec3f::OrthogonalizeBasis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 277 · prototype

```
GF_API bool GfVec3f::OrthogonalizeBasis(GfVec3f * tx,GfVec3f * ty,GfVec3f * tz,const bool normalize,double eps=GF_MIN_ORTHO_TOLERANCE)
```

Реализация для этой записи пока не установлена.

<a id="sym-758821"></a>

## GfVec3f::BuildOrthonormalFrame

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 287 · prototype

```
GF_API void GfVec3f::BuildOrthonormalFrame(GfVec3f * v1,GfVec3f * v2,float eps=GF_MIN_VECTOR_LENGTH) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758822"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 297 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,GfVec3f const &)
```

Комментарий исходника

```
Output a GfVec3f.
\ingroup group_gf_DebuggingOutput
```

<a id="sym-758823"></a>

## GfVec3f::GfVec3f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 309 · function

```
PXR_NAMESPACE_CLOSE_SCOPE PXR_NAMESPACE_OPEN_SCOPE GfVec3f::GfVec3f(class GfVec3d const & other)
```

AST · строки 309–314

```
311 Записывает в _data[0] значение other[0]
312 Записывает в _data[1] значение other[1]
313 Записывает в _data[2] значение other[2]
```

<a id="sym-758824"></a>

## GfVec3f::GfVec3f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 316 · function

```
GfVec3f::GfVec3f(class GfVec3h const & other)
```

AST · строки 316–321

```
318 Записывает в _data[0] значение other[0]
319 Записывает в _data[1] значение other[1]
320 Записывает в _data[2] значение other[2]
```

<a id="sym-758825"></a>

## GfVec3f::GfVec3f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 323 · function

```
GfVec3f::GfVec3f(class GfVec3i const & other)
```

AST · строки 323–328

```
325 Записывает в _data[0] значение other[0]
326 Записывает в _data[1] значение other[1]
327 Записывает в _data[2] значение other[2]
```

<a id="sym-758826"></a>

## GfCompMult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 332 · function

```
GfVec3f GfCompMult(GfVec3f const & v1,GfVec3f const & v2)
```

Возвращает результат GfVec3f с аргументами  v1[0] * v2[0], v1[1] * v2[1], v1[2] * v2[2] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–338

```
333 Возвращает GfVec3f( v1[0] * v2[0], v1[1] * v2[1], v1[2] * v2[2] )
```

<a id="sym-758827"></a>

## GfCompDiv

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 342 · function

```
GfVec3f GfCompDiv(GfVec3f const & v1,GfVec3f const & v2)
```

Возвращает результат GfVec3f с аргументами  v1[0] / v2[0], v1[1] / v2[1], v1[2] / v2[2] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–348

```
343 Возвращает GfVec3f( v1[0] / v2[0], v1[1] / v2[1], v1[2] / v2[2] )
```

<a id="sym-758828"></a>

## GfDot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 352 · function

```
float GfDot(GfVec3f const & v1,GfVec3f const & v2)
```

AST · строки 352–354

```
353 Возвращает v1 * v2
```

<a id="sym-758829"></a>

## GfGetLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 359 · function

```
float GfGetLength(GfVec3f const & v)
```

Возвращает результат v.GetLength без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–362

```
361 Возвращает v.GetLength()
```

<a id="sym-758830"></a>

## GfNormalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 368 · function

```
float GfNormalize(GfVec3f * v,float eps=GF_MIN_VECTOR_LENGTH)
```

Возвращает результат v->Normalize с аргументами eps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–371

```
370 Возвращает v->Normalize(eps)
```

<a id="sym-758831"></a>

## GfGetNormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 377 · function

```
GfVec3f GfGetNormalized(GfVec3f const & v,float eps=GF_MIN_VECTOR_LENGTH)
```

Возвращает результат v.GetNormalized с аргументами eps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–380

```
379 Возвращает v.GetNormalized(eps)
```

<a id="sym-758832"></a>

## GfGetProjection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 387 · function

```
GfVec3f GfGetProjection(GfVec3f const & a,GfVec3f const & b)
```

Возвращает результат a.GetProjection с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–390

```
389 Возвращает a.GetProjection(b)
```

<a id="sym-758833"></a>

## GfGetComplement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 397 · function

```
GfVec3f GfGetComplement(GfVec3f const & a,GfVec3f const & b)
```

Возвращает результат a.GetComplement с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–400

```
399 Возвращает a.GetComplement(b)
```

<a id="sym-758834"></a>

## GfIsClose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 405 · function

```
bool GfIsClose(GfVec3f const & v1,GfVec3f const & v2,double tolerance)
```

AST · строки 405–409

```
407 Объявляет — GfVec3f delta = v1 - v2;
408 Возвращает delta.GetLengthSq() <= tolerance * tolerance
```

<a id="sym-758835"></a>

## GfOrthogonalizeBasis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 413 · prototype

```
GF_API bool GfOrthogonalizeBasis(GfVec3f * tx,GfVec3f * ty,GfVec3f * tz,bool normalize,double eps=GF_MIN_ORTHO_TOLERANCE)
```

Реализация для этой записи пока не установлена.

<a id="sym-758836"></a>

## GfBuildOrthonormalFrame

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 417 · prototype

```
GF_API void GfBuildOrthonormalFrame(GfVec3f const & v0,GfVec3f * v1,GfVec3f * v2,float eps=GF_MIN_VECTOR_LENGTH)
```

Реализация для этой записи пока не установлена.

<a id="sym-758837"></a>

## GfCross

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 424 · function

```
GfVec3f GfCross(GfVec3f const & v1,GfVec3f const & v2)
```

Возвращает результат GfVec3f с аргументами  v1[1] * v2[2] - v1[2] * v2[1], v1[2] * v2[0] - v1[0] * v2[2], v1[0] * v2[1] - v1[1] * v2[0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–430

```
426 Возвращает GfVec3f( v1[1] * v2[2] - v1[2] * v2[1], v1[2] * v2[0] - v1[0] * v2[2], v1[0] * v2[1] - v1[1] * v2[0])
```

<a id="sym-758838"></a>

## operator ^

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 435 · function

```
GfVec3f operator ^(GfVec3f const & v1,GfVec3f const & v2)
```

Возвращает результат GfCross с аргументами v1, v2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–438

```
437 Возвращает GfCross(v1, v2)
```

<a id="sym-758839"></a>

## GfSlerp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3f.h, строка 442 · prototype

```
GF_API GfVec3f GfSlerp(double alpha,GfVec3f const & v0,GfVec3f const & v1)
```

Реализация для этой записи пока не установлена.

<a id="sym-758840"></a>

## GfVec3h::GfVec3h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 55 · prototype

```
GfVec3h::GfVec3h()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-758841"></a>

## GfVec3h::GfVec3h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 58 · function

```
GfVec3h::GfVec3h(GfHalf value)
```

AST · строки 58–61

```
59 Инициализирует — : _data{ value, value, value }
60 Пустое тело функции.
```

<a id="sym-758842"></a>

## GfVec3h::GfVec3h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 64 · function

```
GfVec3h::GfVec3h(GfHalf s0,GfHalf s1,GfHalf s2)
```

AST · строки 64–67

```
65 Инициализирует — : _data{ s0, s1, s2 }
66 Пустое тело функции.
```

<a id="sym-758843"></a>

## GfVec3h::GfVec3h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 71 · function

```
GfVec3h::GfVec3h(Scl const * p)
```

AST · строки 71–74

```
72 Инициализирует — : _data{ p[0], p[1], p[2] }
73 Пустое тело функции.
```

<a id="sym-758844"></a>

## GfVec3h::GfVec3h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 77 · prototype

```
GfVec3h::GfVec3h(class GfVec3d const & other)
```

Комментарий исходника

```
Construct from GfVec3d.
```

<a id="sym-758845"></a>

## GfVec3h::GfVec3h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 80 · prototype

```
GfVec3h::GfVec3h(class GfVec3f const & other)
```

[Разбор связанной реализации](symbols-0759.md#sym-758885)

Комментарий исходника

```
Construct from GfVec3f.
```

<a id="sym-758846"></a>

## GfVec3h::GfVec3h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 83 · prototype

```
GfVec3h::GfVec3h(class GfVec3i const & other)
```

[Разбор связанной реализации](symbols-0759.md#sym-758886)

Комментарий исходника

```
Implicitly convert from GfVec3i.
```

<a id="sym-758847"></a>

## GfVec3h::XAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 86 · function

```
GfVec3h GfVec3h::XAxis()
```

AST · строки 86–90

```
87 Объявляет — GfVec3h result(0);
88 Записывает в result[0] значение 1
89 Возвращает result
```

<a id="sym-758848"></a>

## GfVec3h::YAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 92 · function

```
GfVec3h GfVec3h::YAxis()
```

AST · строки 92–96

```
93 Объявляет — GfVec3h result(0);
94 Записывает в result[1] значение 1
95 Возвращает result
```

<a id="sym-758849"></a>

## GfVec3h::ZAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 98 · function

```
GfVec3h GfVec3h::ZAxis()
```

AST · строки 98–102

```
99 Объявляет — GfVec3h result(0);
100 Записывает в result[2] значение 1
101 Возвращает result
```

<a id="sym-758850"></a>

## GfVec3h::Axis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 106 · function

```
GfVec3h GfVec3h::Axis(size_t i)
```

AST · строки 106–111

```
107 Объявляет — GfVec3h result(0);
108 Если (i < 3)
109   Записывает в result[i] значение 1
110 Возвращает result
```

<a id="sym-758851"></a>

## GfVec3h::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 114 · function

```
GfVec3h & GfVec3h::Set(GfHalf s0,GfHalf s1,GfHalf s2)
```

Границы Ctags · строки 114–119

```
115 Записывает в _data[0] значение s0
116 Записывает в _data[1] значение s1
117 Записывает в _data[2] значение s2
118 Возвращает *this
```

<a id="sym-758852"></a>

## GfVec3h::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 122 · function

```
GfVec3h & GfVec3h::Set(GfHalf const * a)
```

Возвращает результат Set с аргументами a[0], a[1], a[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 122–124

```
123 Возвращает Set(a[0], a[1], a[2])
```

<a id="sym-758853"></a>

## GfVec3h::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 127 · function

```
GfHalf const * GfVec3h::data() const
```

AST · строки 127–127

```
127 Возвращает _data
```

<a id="sym-758854"></a>

## GfVec3h::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 128 · function

```
GfHalf * GfVec3h::data()
```

AST · строки 128–128

```
128 Возвращает _data
```

<a id="sym-758855"></a>

## GfVec3h::GetArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 129 · function

```
GfHalf const * GfVec3h::GetArray() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает data()
```

<a id="sym-758856"></a>

## GfVec3h::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 132 · function

```
GfHalf const & GfVec3h::operator [](size_t i) const
```

Возвращает результат индексирования _data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 132–132

```
132 Возвращает _data[i]
```

<a id="sym-758857"></a>

## GfVec3h::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 133 · function

```
GfHalf & GfVec3h::operator [](size_t i)
```

Возвращает результат индексирования _data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 133–133

```
133 Возвращает _data[i]
```

<a id="sym-758858"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 136 · function

```
size_t hash_value(GfVec3h const & vec)
```

Возвращает результат TfHash::Combine с аргументами vec[0], vec[1], vec[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–138

```
137 Возвращает TfHash::Combine(vec[0], vec[1], vec[2])
```

<a id="sym-758859"></a>

## GfVec3h::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 141 · function

```
bool GfVec3h::operator ==(GfVec3h const & other) const
```

AST · строки 141–145

```
142 Возвращает _data[0] == other[0] && _data[1] == other[1] && _data[2] == other[2]
```

<a id="sym-758860"></a>

## GfVec3h::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 146 · function

```
bool GfVec3h::operator !=(GfVec3h const & other) const
```

AST · строки 146–148

```
147 Возвращает !(*this == other)
```

<a id="sym-758861"></a>

## GfVec3h::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 153 · prototype

```
GF_API bool GfVec3h::operator ==(class GfVec3d const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758862"></a>

## GfVec3h::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 156 · prototype

```
GF_API bool GfVec3h::operator ==(class GfVec3f const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758863"></a>

## GfVec3h::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 159 · prototype

```
GF_API bool GfVec3h::operator ==(class GfVec3i const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758864"></a>

## GfVec3h::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 162 · function

```
GfVec3h GfVec3h::operator -() const
```

Возвращает результат GfVec3h с аргументами -_data[0], -_data[1], -_data[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–164

```
163 Возвращает GfVec3h(-_data[0], -_data[1], -_data[2])
```

<a id="sym-758865"></a>

## GfVec3h::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 167 · function

```
GfVec3h & GfVec3h::operator +=(GfVec3h const & other)
```

Границы Ctags · строки 167–172

```
168 Обновляет _data[0] операцией += с other[0]
169 Обновляет _data[1] операцией += с other[1]
170 Обновляет _data[2] операцией += с other[2]
171 Возвращает *this
```

<a id="sym-758866"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 173 · function

```
GfVec3h operator +(GfVec3h const & l,GfVec3h const & r)
```

AST · строки 173–175

```
174 Возвращает GfVec3h(l) += r
```

<a id="sym-758867"></a>

## GfVec3h::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 178 · function

```
GfVec3h & GfVec3h::operator -=(GfVec3h const & other)
```

Границы Ctags · строки 178–183

```
179 Обновляет _data[0] операцией -= с other[0]
180 Обновляет _data[1] операцией -= с other[1]
181 Обновляет _data[2] операцией -= с other[2]
182 Возвращает *this
```

<a id="sym-758868"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 184 · function

```
GfVec3h operator -(GfVec3h const & l,GfVec3h const & r)
```

AST · строки 184–186

```
185 Возвращает GfVec3h(l) -= r
```

<a id="sym-758869"></a>

## GfVec3h::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 189 · function

```
GfVec3h & GfVec3h::operator *=(double s)
```

Границы Ctags · строки 189–194

```
190 Обновляет _data[0] операцией *= с s
191 Обновляет _data[1] операцией *= с s
192 Обновляет _data[2] операцией *= с s
193 Возвращает *this
```

<a id="sym-758870"></a>

## GfVec3h::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 195 · function

```
GfVec3h GfVec3h::operator *(double s) const
```

AST · строки 195–197

```
196 Возвращает GfVec3h(*this) *= s
```

<a id="sym-758871"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 198 · function

```
GfVec3h operator *(double s,GfVec3h const & v)
```

AST · строки 198–200

```
199 Возвращает v * s
```

<a id="sym-758872"></a>

## GfVec3h::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 204 · function

```
GfVec3h & GfVec3h::operator /=(double s)
```

Границы Ctags · строки 204–209

```
208 Возвращает *this *= (1.0 / s)
```

<a id="sym-758873"></a>

## GfVec3h::operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 210 · function

```
GfVec3h GfVec3h::operator /(double s) const
```

AST · строки 210–212

```
211 Возвращает *this * (1.0 / s)
```

<a id="sym-758874"></a>

## GfVec3h::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 215 · function

```
GfHalf GfVec3h::operator *(GfVec3h const & v) const
```

AST · строки 215–217

```
216 Возвращает _data[0] * v[0] + _data[1] * v[1] + _data[2] * v[2]
```

<a id="sym-758875"></a>

## GfVec3h::GetProjection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 223 · function

```
GfVec3h GfVec3h::GetProjection(GfVec3h const & v) const
```

AST · строки 223–225

```
224 Возвращает v * (*this * v)
```

<a id="sym-758876"></a>

## GfVec3h::GetComplement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 232 · function

```
GfVec3h GfVec3h::GetComplement(GfVec3h const & b) const
```

AST · строки 232–234

```
233 Возвращает *this - this->GetProjection(b)
```

<a id="sym-758877"></a>

## GfVec3h::GetLengthSq

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 237 · function

```
GfHalf GfVec3h::GetLengthSq() const
```

AST · строки 237–239

```
238 Возвращает *this * *this
```

<a id="sym-758878"></a>

## GfVec3h::GetLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 242 · function

```
GfHalf GfVec3h::GetLength() const
```

AST · строки 242–244

```
243 Возвращает GfSqrt(GetLengthSq())
```

<a id="sym-758879"></a>

## GfVec3h::Normalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 254 · function

```
GfHalf GfVec3h::Normalize(GfHalf eps=0.001)
```

AST · строки 254–260

```
257 Объявляет — GfHalf length = GetLength();
258 Обновляет *this операцией /= с (length > eps) ? length : eps
259 Возвращает length
```

<a id="sym-758880"></a>

## GfVec3h::GetNormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 262 · function

```
GfVec3h GfVec3h::GetNormalized(GfHalf eps=0.001) const
```

AST · строки 262–266

```
263 Объявляет — GfVec3h normalized(*this);
264 Вызывает normalized.Normalize(eps)
265 Возвращает normalized
```

<a id="sym-758881"></a>

## GfVec3h::OrthogonalizeBasis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 278 · prototype

```
GF_API bool GfVec3h::OrthogonalizeBasis(GfVec3h * tx,GfVec3h * ty,GfVec3h * tz,const bool normalize,double eps=GF_MIN_ORTHO_TOLERANCE)
```

Реализация для этой записи пока не установлена.

<a id="sym-758882"></a>

## GfVec3h::BuildOrthonormalFrame

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 288 · prototype

```
GF_API void GfVec3h::BuildOrthonormalFrame(GfVec3h * v1,GfVec3h * v2,GfHalf eps=0.001) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758883"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 298 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,GfVec3h const &)
```

Комментарий исходника

```
Output a GfVec3h.
\ingroup group_gf_DebuggingOutput
```

<a id="sym-758884"></a>

## GfVec3h::GfVec3h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 310 · function

```
PXR_NAMESPACE_CLOSE_SCOPE PXR_NAMESPACE_OPEN_SCOPE GfVec3h::GfVec3h(class GfVec3d const & other)
```

AST · строки 310–315

```
312 Записывает в _data[0] значение other[0]
313 Записывает в _data[1] значение other[1]
314 Записывает в _data[2] значение other[2]
```

<a id="sym-758885"></a>

## GfVec3h::GfVec3h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 317 · function

```
GfVec3h::GfVec3h(class GfVec3f const & other)
```

AST · строки 317–322

```
319 Записывает в _data[0] значение other[0]
320 Записывает в _data[1] значение other[1]
321 Записывает в _data[2] значение other[2]
```

<a id="sym-758886"></a>

## GfVec3h::GfVec3h

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 324 · function

```
GfVec3h::GfVec3h(class GfVec3i const & other)
```

AST · строки 324–329

```
326 Записывает в _data[0] значение other[0]
327 Записывает в _data[1] значение other[1]
328 Записывает в _data[2] значение other[2]
```

<a id="sym-758887"></a>

## GfCompMult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 333 · function

```
GfVec3h GfCompMult(GfVec3h const & v1,GfVec3h const & v2)
```

Возвращает результат GfVec3h с аргументами  v1[0] * v2[0], v1[1] * v2[1], v1[2] * v2[2] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–339

```
334 Возвращает GfVec3h( v1[0] * v2[0], v1[1] * v2[1], v1[2] * v2[2] )
```

<a id="sym-758888"></a>

## GfCompDiv

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 343 · function

```
GfVec3h GfCompDiv(GfVec3h const & v1,GfVec3h const & v2)
```

Возвращает результат GfVec3h с аргументами  v1[0] / v2[0], v1[1] / v2[1], v1[2] / v2[2] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–349

```
344 Возвращает GfVec3h( v1[0] / v2[0], v1[1] / v2[1], v1[2] / v2[2] )
```

<a id="sym-758889"></a>

## GfDot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 353 · function

```
GfHalf GfDot(GfVec3h const & v1,GfVec3h const & v2)
```

AST · строки 353–355

```
354 Возвращает v1 * v2
```

<a id="sym-758890"></a>

## GfGetLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 360 · function

```
GfHalf GfGetLength(GfVec3h const & v)
```

Возвращает результат v.GetLength без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает v.GetLength()
```

<a id="sym-758891"></a>

## GfNormalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 369 · function

```
GfHalf GfNormalize(GfVec3h * v,GfHalf eps=0.001)
```

Возвращает результат v->Normalize с аргументами eps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–372

```
371 Возвращает v->Normalize(eps)
```

<a id="sym-758892"></a>

## GfGetNormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 378 · function

```
GfVec3h GfGetNormalized(GfVec3h const & v,GfHalf eps=0.001)
```

Возвращает результат v.GetNormalized с аргументами eps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–381

```
380 Возвращает v.GetNormalized(eps)
```

<a id="sym-758893"></a>

## GfGetProjection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 388 · function

```
GfVec3h GfGetProjection(GfVec3h const & a,GfVec3h const & b)
```

Возвращает результат a.GetProjection с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–391

```
390 Возвращает a.GetProjection(b)
```

<a id="sym-758894"></a>

## GfGetComplement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 398 · function

```
GfVec3h GfGetComplement(GfVec3h const & a,GfVec3h const & b)
```

Возвращает результат a.GetComplement с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–401

```
400 Возвращает a.GetComplement(b)
```

<a id="sym-758895"></a>

## GfIsClose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 406 · function

```
bool GfIsClose(GfVec3h const & v1,GfVec3h const & v2,double tolerance)
```

AST · строки 406–410

```
408 Объявляет — GfVec3h delta = v1 - v2;
409 Возвращает delta.GetLengthSq() <= tolerance * tolerance
```

<a id="sym-758896"></a>

## GfOrthogonalizeBasis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 414 · prototype

```
GF_API bool GfOrthogonalizeBasis(GfVec3h * tx,GfVec3h * ty,GfVec3h * tz,bool normalize,double eps=GF_MIN_ORTHO_TOLERANCE)
```

Реализация для этой записи пока не установлена.

<a id="sym-758897"></a>

## GfBuildOrthonormalFrame

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 418 · prototype

```
GF_API void GfBuildOrthonormalFrame(GfVec3h const & v0,GfVec3h * v1,GfVec3h * v2,GfHalf eps=0.001)
```

Реализация для этой записи пока не установлена.

<a id="sym-758898"></a>

## GfCross

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 425 · function

```
GfVec3h GfCross(GfVec3h const & v1,GfVec3h const & v2)
```

Возвращает результат GfVec3h с аргументами  v1[1] * v2[2] - v1[2] * v2[1], v1[2] * v2[0] - v1[0] * v2[2], v1[0] * v2[1] - v1[1] * v2[0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–431

```
427 Возвращает GfVec3h( v1[1] * v2[2] - v1[2] * v2[1], v1[2] * v2[0] - v1[0] * v2[2], v1[0] * v2[1] - v1[1] * v2[0])
```

<a id="sym-758899"></a>

## operator ^

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 436 · function

```
GfVec3h operator ^(GfVec3h const & v1,GfVec3h const & v2)
```

Возвращает результат GfCross с аргументами v1, v2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–439

```
438 Возвращает GfCross(v1, v2)
```

<a id="sym-758900"></a>

## GfSlerp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3h.h, строка 443 · prototype

```
GF_API GfVec3h GfSlerp(double alpha,GfVec3h const & v0,GfVec3h const & v1)
```

Реализация для этой записи пока не установлена.

<a id="sym-758901"></a>

## GfVec3i::GfVec3i

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 52 · prototype

```
GfVec3i::GfVec3i()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-758902"></a>

## GfVec3i::GfVec3i

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 55 · function

```
GfVec3i::GfVec3i(int value)
```

AST · строки 55–58

```
56 Инициализирует — : _data{ value, value, value }
57 Пустое тело функции.
```

<a id="sym-758903"></a>

## GfVec3i::GfVec3i

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 61 · function

```
GfVec3i::GfVec3i(int s0,int s1,int s2)
```

AST · строки 61–64

```
62 Инициализирует — : _data{ s0, s1, s2 }
63 Пустое тело функции.
```

<a id="sym-758904"></a>

## GfVec3i::GfVec3i

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 68 · function

```
GfVec3i::GfVec3i(Scl const * p)
```

AST · строки 68–71

```
69 Инициализирует — : _data{ p[0], p[1], p[2] }
70 Пустое тело функции.
```

<a id="sym-758905"></a>

## GfVec3i::XAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 74 · function

```
GfVec3i GfVec3i::XAxis()
```

AST · строки 74–78

```
75 Объявляет — GfVec3i result(0);
76 Записывает в result[0] значение 1
77 Возвращает result
```

<a id="sym-758906"></a>

## GfVec3i::YAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 80 · function

```
GfVec3i GfVec3i::YAxis()
```

AST · строки 80–84

```
81 Объявляет — GfVec3i result(0);
82 Записывает в result[1] значение 1
83 Возвращает result
```

<a id="sym-758907"></a>

## GfVec3i::ZAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 86 · function

```
GfVec3i GfVec3i::ZAxis()
```

AST · строки 86–90

```
87 Объявляет — GfVec3i result(0);
88 Записывает в result[2] значение 1
89 Возвращает result
```

<a id="sym-758908"></a>

## GfVec3i::Axis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 94 · function

```
GfVec3i GfVec3i::Axis(size_t i)
```

AST · строки 94–99

```
95 Объявляет — GfVec3i result(0);
96 Если (i < 3)
97   Записывает в result[i] значение 1
98 Возвращает result
```

<a id="sym-758909"></a>

## GfVec3i::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 102 · function

```
GfVec3i & GfVec3i::Set(int s0,int s1,int s2)
```

Границы Ctags · строки 102–107

```
103 Записывает в _data[0] значение s0
104 Записывает в _data[1] значение s1
105 Записывает в _data[2] значение s2
106 Возвращает *this
```

<a id="sym-758910"></a>

## GfVec3i::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 110 · function

```
GfVec3i & GfVec3i::Set(int const * a)
```

Возвращает результат Set с аргументами a[0], a[1], a[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 110–112

```
111 Возвращает Set(a[0], a[1], a[2])
```

<a id="sym-758911"></a>

## GfVec3i::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 115 · function

```
int const * GfVec3i::data() const
```

AST · строки 115–115

```
115 Возвращает _data
```

<a id="sym-758912"></a>

## GfVec3i::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 116 · function

```
int * GfVec3i::data()
```

AST · строки 116–116

```
116 Возвращает _data
```

<a id="sym-758913"></a>

## GfVec3i::GetArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 117 · function

```
int const * GfVec3i::GetArray() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает data()
```

<a id="sym-758914"></a>

## GfVec3i::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 120 · function

```
int const & GfVec3i::operator [](size_t i) const
```

Возвращает результат индексирования _data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 120–120

```
120 Возвращает _data[i]
```

<a id="sym-758915"></a>

## GfVec3i::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 121 · function

```
int & GfVec3i::operator [](size_t i)
```

Возвращает результат индексирования _data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 121–121

```
121 Возвращает _data[i]
```

<a id="sym-758916"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 124 · function

```
size_t hash_value(GfVec3i const & vec)
```

Возвращает результат TfHash::Combine с аргументами vec[0], vec[1], vec[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–126

```
125 Возвращает TfHash::Combine(vec[0], vec[1], vec[2])
```

<a id="sym-758917"></a>

## GfVec3i::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 129 · function

```
bool GfVec3i::operator ==(GfVec3i const & other) const
```

AST · строки 129–133

```
130 Возвращает _data[0] == other[0] && _data[1] == other[1] && _data[2] == other[2]
```

<a id="sym-758918"></a>

## GfVec3i::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 134 · function

```
bool GfVec3i::operator !=(GfVec3i const & other) const
```

AST · строки 134–136

```
135 Возвращает !(*this == other)
```

<a id="sym-758919"></a>

## GfVec3i::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 141 · prototype

```
GF_API bool GfVec3i::operator ==(class GfVec3d const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758920"></a>

## GfVec3i::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 144 · prototype

```
GF_API bool GfVec3i::operator ==(class GfVec3f const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758921"></a>

## GfVec3i::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 147 · prototype

```
GF_API bool GfVec3i::operator ==(class GfVec3h const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758922"></a>

## GfVec3i::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 150 · function

```
GfVec3i GfVec3i::operator -() const
```

Возвращает результат GfVec3i с аргументами -_data[0], -_data[1], -_data[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–152

```
151 Возвращает GfVec3i(-_data[0], -_data[1], -_data[2])
```

<a id="sym-758923"></a>

## GfVec3i::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 155 · function

```
GfVec3i & GfVec3i::operator +=(GfVec3i const & other)
```

Границы Ctags · строки 155–160

```
156 Обновляет _data[0] операцией += с other[0]
157 Обновляет _data[1] операцией += с other[1]
158 Обновляет _data[2] операцией += с other[2]
159 Возвращает *this
```

<a id="sym-758924"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 161 · function

```
GfVec3i operator +(GfVec3i const & l,GfVec3i const & r)
```

AST · строки 161–163

```
162 Возвращает GfVec3i(l) += r
```

<a id="sym-758925"></a>

## GfVec3i::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 166 · function

```
GfVec3i & GfVec3i::operator -=(GfVec3i const & other)
```

Границы Ctags · строки 166–171

```
167 Обновляет _data[0] операцией -= с other[0]
168 Обновляет _data[1] операцией -= с other[1]
169 Обновляет _data[2] операцией -= с other[2]
170 Возвращает *this
```

<a id="sym-758926"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 172 · function

```
GfVec3i operator -(GfVec3i const & l,GfVec3i const & r)
```

AST · строки 172–174

```
173 Возвращает GfVec3i(l) -= r
```

<a id="sym-758927"></a>

## GfVec3i::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 177 · function

```
GfVec3i & GfVec3i::operator *=(double s)
```

Границы Ctags · строки 177–182

```
178 Обновляет _data[0] операцией *= с s
179 Обновляет _data[1] операцией *= с s
180 Обновляет _data[2] операцией *= с s
181 Возвращает *this
```

<a id="sym-758928"></a>

## GfVec3i::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 183 · function

```
GfVec3i GfVec3i::operator *(double s) const
```

AST · строки 183–185

```
184 Возвращает GfVec3i(*this) *= s
```

<a id="sym-758929"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 186 · function

```
GfVec3i operator *(double s,GfVec3i const & v)
```

AST · строки 186–188

```
187 Возвращает v * s
```

<a id="sym-758930"></a>

## GfVec3i::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 191 · function

```
GfVec3i & GfVec3i::operator /=(int s)
```

Границы Ctags · строки 191–196

```
192 Обновляет _data[0] операцией /= с s
193 Обновляет _data[1] операцией /= с s
194 Обновляет _data[2] операцией /= с s
195 Возвращает *this
```

<a id="sym-758931"></a>

## GfVec3i::operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 197 · function

```
GfVec3i GfVec3i::operator /(int s) const
```

AST · строки 197–199

```
198 Возвращает GfVec3i(*this) /= s
```

<a id="sym-758932"></a>

## GfVec3i::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 202 · function

```
int GfVec3i::operator *(GfVec3i const & v) const
```

AST · строки 202–204

```
203 Возвращает _data[0] * v[0] + _data[1] * v[1] + _data[2] * v[2]
```

<a id="sym-758933"></a>

## GfVec3i::GetProjection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 210 · function

```
GfVec3i GfVec3i::GetProjection(GfVec3i const & v) const
```

AST · строки 210–212

```
211 Возвращает v * (*this * v)
```

<a id="sym-758934"></a>

## GfVec3i::GetComplement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 219 · function

```
GfVec3i GfVec3i::GetComplement(GfVec3i const & b) const
```

AST · строки 219–221

```
220 Возвращает *this - this->GetProjection(b)
```

<a id="sym-758935"></a>

## GfVec3i::GetLengthSq

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 224 · function

```
int GfVec3i::GetLengthSq() const
```

AST · строки 224–226

```
225 Возвращает *this * *this
```

<a id="sym-758936"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 235 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,GfVec3i const &)
```

Комментарий исходника

```
Output a GfVec3i.
\ingroup group_gf_DebuggingOutput
```

<a id="sym-758937"></a>

## GfCompMult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 240 · function

```
GfVec3i GfCompMult(GfVec3i const & v1,GfVec3i const & v2)
```

Возвращает результат GfVec3i с аргументами  v1[0] * v2[0], v1[1] * v2[1], v1[2] * v2[2] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–246

```
241 Возвращает GfVec3i( v1[0] * v2[0], v1[1] * v2[1], v1[2] * v2[2] )
```

<a id="sym-758938"></a>

## GfCompDiv

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 250 · function

```
GfVec3i GfCompDiv(GfVec3i const & v1,GfVec3i const & v2)
```

Возвращает результат GfVec3i с аргументами  v1[0] / v2[0], v1[1] / v2[1], v1[2] / v2[2] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–256

```
251 Возвращает GfVec3i( v1[0] / v2[0], v1[1] / v2[1], v1[2] / v2[2] )
```

<a id="sym-758939"></a>

## GfDot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec3i.h, строка 260 · function

```
int GfDot(GfVec3i const & v1,GfVec3i const & v2)
```

AST · строки 260–262

```
261 Возвращает v1 * v2
```

<a id="sym-758940"></a>

## GfVec4d::GfVec4d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 54 · prototype

```
GfVec4d::GfVec4d()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-758941"></a>

## GfVec4d::GfVec4d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 57 · function

```
GfVec4d::GfVec4d(double value)
```

AST · строки 57–60

```
58 Инициализирует — : _data{ value, value, value, value }
59 Пустое тело функции.
```

<a id="sym-758942"></a>

## GfVec4d::GfVec4d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 63 · function

```
GfVec4d::GfVec4d(double s0,double s1,double s2,double s3)
```

AST · строки 63–66

```
64 Инициализирует — : _data{ s0, s1, s2, s3 }
65 Пустое тело функции.
```

<a id="sym-758943"></a>

## GfVec4d::GfVec4d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 70 · function

```
GfVec4d::GfVec4d(Scl const * p)
```

AST · строки 70–73

```
71 Инициализирует — : _data{ p[0], p[1], p[2], p[3] }
72 Пустое тело функции.
```

<a id="sym-758944"></a>

## GfVec4d::GfVec4d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 76 · prototype

```
GfVec4d::GfVec4d(class GfVec4f const & other)
```

Комментарий исходника

```
Implicitly convert from GfVec4f.
```

<a id="sym-758945"></a>

## GfVec4d::GfVec4d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 79 · prototype

```
GfVec4d::GfVec4d(class GfVec4h const & other)
```

[Разбор связанной реализации](symbols-0759.md#sym-758984)

Комментарий исходника

```
Implicitly convert from GfVec4h.
```

<a id="sym-758946"></a>

## GfVec4d::GfVec4d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 82 · prototype

```
GfVec4d::GfVec4d(class GfVec4i const & other)
```

[Разбор связанной реализации](symbols-0759.md#sym-758985)

Комментарий исходника

```
Implicitly convert from GfVec4i.
```

<a id="sym-758947"></a>

## GfVec4d::XAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 85 · function

```
GfVec4d GfVec4d::XAxis()
```

AST · строки 85–89

```
86 Объявляет — GfVec4d result(0);
87 Записывает в result[0] значение 1
88 Возвращает result
```

<a id="sym-758948"></a>

## GfVec4d::YAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 91 · function

```
GfVec4d GfVec4d::YAxis()
```

AST · строки 91–95

```
92 Объявляет — GfVec4d result(0);
93 Записывает в result[1] значение 1
94 Возвращает result
```

<a id="sym-758949"></a>

## GfVec4d::ZAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 97 · function

```
GfVec4d GfVec4d::ZAxis()
```

AST · строки 97–101

```
98 Объявляет — GfVec4d result(0);
99 Записывает в result[2] значение 1
100 Возвращает result
```

<a id="sym-758950"></a>

## GfVec4d::WAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 103 · function

```
GfVec4d GfVec4d::WAxis()
```

AST · строки 103–107

```
104 Объявляет — GfVec4d result(0);
105 Записывает в result[3] значение 1
106 Возвращает result
```

<a id="sym-758951"></a>

## GfVec4d::Axis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 111 · function

```
GfVec4d GfVec4d::Axis(size_t i)
```

AST · строки 111–116

```
112 Объявляет — GfVec4d result(0);
113 Если (i < 4)
114   Записывает в result[i] значение 1
115 Возвращает result
```

<a id="sym-758952"></a>

## GfVec4d::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 119 · function

```
GfVec4d & GfVec4d::Set(double s0,double s1,double s2,double s3)
```

Границы Ctags · строки 119–125

```
120 Записывает в _data[0] значение s0
121 Записывает в _data[1] значение s1
122 Записывает в _data[2] значение s2
123 Записывает в _data[3] значение s3
124 Возвращает *this
```

<a id="sym-758953"></a>

## GfVec4d::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 128 · function

```
GfVec4d & GfVec4d::Set(double const * a)
```

Возвращает результат Set с аргументами a[0], a[1], a[2], a[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 128–130

```
129 Возвращает Set(a[0], a[1], a[2], a[3])
```

<a id="sym-758954"></a>

## GfVec4d::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 133 · function

```
double const * GfVec4d::data() const
```

AST · строки 133–133

```
133 Возвращает _data
```

<a id="sym-758955"></a>

## GfVec4d::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 134 · function

```
double * GfVec4d::data()
```

AST · строки 134–134

```
134 Возвращает _data
```

<a id="sym-758956"></a>

## GfVec4d::GetArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 135 · function

```
double const * GfVec4d::GetArray() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает data()
```

<a id="sym-758957"></a>

## GfVec4d::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 138 · function

```
double const & GfVec4d::operator [](size_t i) const
```

Возвращает результат индексирования _data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 138–138

```
138 Возвращает _data[i]
```

<a id="sym-758958"></a>

## GfVec4d::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 139 · function

```
double & GfVec4d::operator [](size_t i)
```

Возвращает результат индексирования _data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 139–139

```
139 Возвращает _data[i]
```

<a id="sym-758959"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 142 · function

```
size_t hash_value(GfVec4d const & vec)
```

Возвращает результат TfHash::Combine с аргументами vec[0], vec[1], vec[2], vec[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–144

```
143 Возвращает TfHash::Combine(vec[0], vec[1], vec[2], vec[3])
```

<a id="sym-758960"></a>

## GfVec4d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 147 · function

```
bool GfVec4d::operator ==(GfVec4d const & other) const
```

AST · строки 147–152

```
148 Возвращает _data[0] == other[0] && _data[1] == other[1] && _data[2] == other[2] && _data[3] == other[3]
```

<a id="sym-758961"></a>

## GfVec4d::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 153 · function

```
bool GfVec4d::operator !=(GfVec4d const & other) const
```

AST · строки 153–155

```
154 Возвращает !(*this == other)
```

<a id="sym-758962"></a>

## GfVec4d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 160 · prototype

```
GF_API bool GfVec4d::operator ==(class GfVec4f const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758963"></a>

## GfVec4d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 163 · prototype

```
GF_API bool GfVec4d::operator ==(class GfVec4h const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758964"></a>

## GfVec4d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 166 · prototype

```
GF_API bool GfVec4d::operator ==(class GfVec4i const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758965"></a>

## GfVec4d::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 169 · function

```
GfVec4d GfVec4d::operator -() const
```

Возвращает результат GfVec4d с аргументами -_data[0], -_data[1], -_data[2], -_data[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–171

```
170 Возвращает GfVec4d(-_data[0], -_data[1], -_data[2], -_data[3])
```

<a id="sym-758966"></a>

## GfVec4d::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 174 · function

```
GfVec4d & GfVec4d::operator +=(GfVec4d const & other)
```

Границы Ctags · строки 174–180

```
175 Обновляет _data[0] операцией += с other[0]
176 Обновляет _data[1] операцией += с other[1]
177 Обновляет _data[2] операцией += с other[2]
178 Обновляет _data[3] операцией += с other[3]
179 Возвращает *this
```

<a id="sym-758967"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 181 · function

```
GfVec4d operator +(GfVec4d const & l,GfVec4d const & r)
```

AST · строки 181–183

```
182 Возвращает GfVec4d(l) += r
```

<a id="sym-758968"></a>

## GfVec4d::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 186 · function

```
GfVec4d & GfVec4d::operator -=(GfVec4d const & other)
```

Границы Ctags · строки 186–192

```
187 Обновляет _data[0] операцией -= с other[0]
188 Обновляет _data[1] операцией -= с other[1]
189 Обновляет _data[2] операцией -= с other[2]
190 Обновляет _data[3] операцией -= с other[3]
191 Возвращает *this
```

<a id="sym-758969"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 193 · function

```
GfVec4d operator -(GfVec4d const & l,GfVec4d const & r)
```

AST · строки 193–195

```
194 Возвращает GfVec4d(l) -= r
```

<a id="sym-758970"></a>

## GfVec4d::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 198 · function

```
GfVec4d & GfVec4d::operator *=(double s)
```

Границы Ctags · строки 198–204

```
199 Обновляет _data[0] операцией *= с s
200 Обновляет _data[1] операцией *= с s
201 Обновляет _data[2] операцией *= с s
202 Обновляет _data[3] операцией *= с s
203 Возвращает *this
```

<a id="sym-758971"></a>

## GfVec4d::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 205 · function

```
GfVec4d GfVec4d::operator *(double s) const
```

AST · строки 205–207

```
206 Возвращает GfVec4d(*this) *= s
```

<a id="sym-758972"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 208 · function

```
GfVec4d operator *(double s,GfVec4d const & v)
```

AST · строки 208–210

```
209 Возвращает v * s
```

<a id="sym-758973"></a>

## GfVec4d::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 214 · function

```
GfVec4d & GfVec4d::operator /=(double s)
```

Границы Ctags · строки 214–219

```
218 Возвращает *this *= (1.0 / s)
```

<a id="sym-758974"></a>

## GfVec4d::operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 220 · function

```
GfVec4d GfVec4d::operator /(double s) const
```

AST · строки 220–222

```
221 Возвращает *this * (1.0 / s)
```

<a id="sym-758975"></a>

## GfVec4d::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 225 · function

```
double GfVec4d::operator *(GfVec4d const & v) const
```

AST · строки 225–227

```
226 Возвращает _data[0] * v[0] + _data[1] * v[1] + _data[2] * v[2] + _data[3] * v[3]
```

<a id="sym-758976"></a>

## GfVec4d::GetProjection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 233 · function

```
GfVec4d GfVec4d::GetProjection(GfVec4d const & v) const
```

AST · строки 233–235

```
234 Возвращает v * (*this * v)
```

<a id="sym-758977"></a>

## GfVec4d::GetComplement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 242 · function

```
GfVec4d GfVec4d::GetComplement(GfVec4d const & b) const
```

AST · строки 242–244

```
243 Возвращает *this - this->GetProjection(b)
```

<a id="sym-758978"></a>

## GfVec4d::GetLengthSq

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 247 · function

```
double GfVec4d::GetLengthSq() const
```

AST · строки 247–249

```
248 Возвращает *this * *this
```

<a id="sym-758979"></a>

## GfVec4d::GetLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 252 · function

```
double GfVec4d::GetLength() const
```

AST · строки 252–254

```
253 Возвращает GfSqrt(GetLengthSq())
```

<a id="sym-758980"></a>

## GfVec4d::Normalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 264 · function

```
double GfVec4d::Normalize(double eps=GF_MIN_VECTOR_LENGTH)
```

AST · строки 264–270

```
267 Объявляет — double length = GetLength();
268 Обновляет *this операцией /= с (length > eps) ? length : eps
269 Возвращает length
```

<a id="sym-758981"></a>

## GfVec4d::GetNormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 272 · function

```
GfVec4d GfVec4d::GetNormalized(double eps=GF_MIN_VECTOR_LENGTH) const
```

AST · строки 272–276

```
273 Объявляет — GfVec4d normalized(*this);
274 Вызывает normalized.Normalize(eps)
275 Возвращает normalized
```

<a id="sym-758982"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 285 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,GfVec4d const &)
```

Комментарий исходника

```
Output a GfVec4d.
\ingroup group_gf_DebuggingOutput
```

<a id="sym-758983"></a>

## GfVec4d::GfVec4d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 297 · function

```
PXR_NAMESPACE_CLOSE_SCOPE PXR_NAMESPACE_OPEN_SCOPE GfVec4d::GfVec4d(class GfVec4f const & other)
```

AST · строки 297–303

```
299 Записывает в _data[0] значение other[0]
300 Записывает в _data[1] значение other[1]
301 Записывает в _data[2] значение other[2]
302 Записывает в _data[3] значение other[3]
```

<a id="sym-758984"></a>

## GfVec4d::GfVec4d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 305 · function

```
GfVec4d::GfVec4d(class GfVec4h const & other)
```

AST · строки 305–311

```
307 Записывает в _data[0] значение other[0]
308 Записывает в _data[1] значение other[1]
309 Записывает в _data[2] значение other[2]
310 Записывает в _data[3] значение other[3]
```

<a id="sym-758985"></a>

## GfVec4d::GfVec4d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 313 · function

```
GfVec4d::GfVec4d(class GfVec4i const & other)
```

AST · строки 313–319

```
315 Записывает в _data[0] значение other[0]
316 Записывает в _data[1] значение other[1]
317 Записывает в _data[2] значение other[2]
318 Записывает в _data[3] значение other[3]
```

<a id="sym-758986"></a>

## GfCompMult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 323 · function

```
GfVec4d GfCompMult(GfVec4d const & v1,GfVec4d const & v2)
```

Возвращает результат GfVec4d с аргументами  v1[0] * v2[0], v1[1] * v2[1], v1[2] * v2[2], v1[3] * v2[3] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–330

```
324 Возвращает GfVec4d( v1[0] * v2[0], v1[1] * v2[1], v1[2] * v2[2], v1[3] * v2[3] )
```

<a id="sym-758987"></a>

## GfCompDiv

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 334 · function

```
GfVec4d GfCompDiv(GfVec4d const & v1,GfVec4d const & v2)
```

Возвращает результат GfVec4d с аргументами  v1[0] / v2[0], v1[1] / v2[1], v1[2] / v2[2], v1[3] / v2[3] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–341

```
335 Возвращает GfVec4d( v1[0] / v2[0], v1[1] / v2[1], v1[2] / v2[2], v1[3] / v2[3] )
```

<a id="sym-758988"></a>

## GfDot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 345 · function

```
double GfDot(GfVec4d const & v1,GfVec4d const & v2)
```

AST · строки 345–347

```
346 Возвращает v1 * v2
```

<a id="sym-758989"></a>

## GfGetLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 352 · function

```
double GfGetLength(GfVec4d const & v)
```

Возвращает результат v.GetLength без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–355

```
354 Возвращает v.GetLength()
```

<a id="sym-758990"></a>

## GfNormalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 361 · function

```
double GfNormalize(GfVec4d * v,double eps=GF_MIN_VECTOR_LENGTH)
```

Возвращает результат v->Normalize с аргументами eps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–364

```
363 Возвращает v->Normalize(eps)
```

<a id="sym-758991"></a>

## GfGetNormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 370 · function

```
GfVec4d GfGetNormalized(GfVec4d const & v,double eps=GF_MIN_VECTOR_LENGTH)
```

Возвращает результат v.GetNormalized с аргументами eps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–373

```
372 Возвращает v.GetNormalized(eps)
```

<a id="sym-758992"></a>

## GfGetProjection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 380 · function

```
GfVec4d GfGetProjection(GfVec4d const & a,GfVec4d const & b)
```

Возвращает результат a.GetProjection с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–383

```
382 Возвращает a.GetProjection(b)
```

<a id="sym-758993"></a>

## GfGetComplement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 390 · function

```
GfVec4d GfGetComplement(GfVec4d const & a,GfVec4d const & b)
```

Возвращает результат a.GetComplement с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает a.GetComplement(b)
```

<a id="sym-758994"></a>

## GfIsClose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4d.h, строка 398 · function

```
bool GfIsClose(GfVec4d const & v1,GfVec4d const & v2,double tolerance)
```

AST · строки 398–402

```
400 Объявляет — GfVec4d delta = v1 - v2;
401 Возвращает delta.GetLengthSq() <= tolerance * tolerance
```

<a id="sym-758995"></a>

## GfVec4f::GfVec4f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 54 · prototype

```
GfVec4f::GfVec4f()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-758996"></a>

## GfVec4f::GfVec4f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 57 · function

```
GfVec4f::GfVec4f(float value)
```

AST · строки 57–60

```
58 Инициализирует — : _data{ value, value, value, value }
59 Пустое тело функции.
```

<a id="sym-758997"></a>

## GfVec4f::GfVec4f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 63 · function

```
GfVec4f::GfVec4f(float s0,float s1,float s2,float s3)
```

AST · строки 63–66

```
64 Инициализирует — : _data{ s0, s1, s2, s3 }
65 Пустое тело функции.
```

<a id="sym-758998"></a>

## GfVec4f::GfVec4f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 70 · function

```
GfVec4f::GfVec4f(Scl const * p)
```

AST · строки 70–73

```
71 Инициализирует — : _data{ p[0], p[1], p[2], p[3] }
72 Пустое тело функции.
```

<a id="sym-758999"></a>

## GfVec4f::GfVec4f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 76 · prototype

```
GfVec4f::GfVec4f(class GfVec4d const & other)
```

Комментарий исходника

```
Construct from GfVec4d.
```

<a id="sym-759000"></a>

## GfVec4f::GfVec4f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/vec4f.h, строка 79 · prototype

```
GfVec4f::GfVec4f(class GfVec4h const & other)
```

[Разбор связанной реализации](symbols-0760.md#sym-759039)

Комментарий исходника

```
Implicitly convert from GfVec4h.
```

