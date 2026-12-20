# Записи 757001–758000

[По модулям](README.md) · [Предыдущий том](symbols-0757.md) · [Следующий том](symbols-0759.md)

<a id="sym-757001"></a>

## GfColor::_SetFromChromaticity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/color.h, строка 105 · prototype

```
GF_API void GfColor::_SetFromChromaticity(const GfVec2f & xy)
```

Реализация для этой записи пока не установлена.

<a id="sym-757002"></a>

## GfIsClose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/color.h, строка 114 · function

```
bool GfIsClose(GfColor const & c1,GfColor const & c2,double tolerance)
```

AST · строки 114–117

```
116 Возвращает GfIsClose(c1.GetRGB(), c2.GetRGB(), tolerance)
```

<a id="sym-757003"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/color.h, строка 128 · prototype

```
std::ostream & operator <<(std::ostream &,GfColor const &)
```

Комментарий исходника

```
Output a GfColor.
\ingroup group_gf_DebuggingOutput
@brief Stream insertion operator for outputting GfColor objects to an output stream.

This operator allows GfColor objects to be written to an output stream.

@param os The output stream to write to.
@param color The GfColor object to be outputted.
@return The output stream after writing the GfColor object.
```

<a id="sym-757004"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/colorSpace.h, строка 95 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(GfColorSpaceNames,GF_API,GF_COLORSPACE_NAME_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-757005"></a>

## GfColorSpace::GfColorSpace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/colorSpace.h, строка 122 · prototype

```
GF_API GfColorSpace::GfColorSpace(const TfToken & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-757006"></a>

## GfColorSpace::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/colorSpace.h, строка 127 · prototype

```
GF_API bool GfColorSpace::IsValid(const TfToken & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-757007"></a>

## GfColorSpace::GfColorSpace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/colorSpace.h, строка 139 · prototype

```
GF_API GfColorSpace::GfColorSpace(const TfToken & name,const GfVec2f & redChroma,const GfVec2f & greenChroma,const GfVec2f & blueChroma,const GfVec2f & whitePoint,float gamma,float linearBias)
```

Реализация для этой записи пока не установлена.

<a id="sym-757008"></a>

## GfColorSpace::GfColorSpace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/colorSpace.h, строка 154 · prototype

```
GF_API GfColorSpace::GfColorSpace(const TfToken & name,const GfMatrix3f & rgbToXYZ,float gamma,float linearBias)
```

Реализация для этой записи пока не установлена.

<a id="sym-757009"></a>

## GfColorSpace::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/colorSpace.h, строка 163 · prototype

```
GF_API TfToken GfColorSpace::GetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757010"></a>

## GfColorSpace::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/colorSpace.h, строка 170 · prototype

```
GF_API bool GfColorSpace::operator ==(const GfColorSpace & rh) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757011"></a>

## GfColorSpace::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/colorSpace.h, строка 176 · function

```
bool GfColorSpace::operator !=(const GfColorSpace & rh) const
```

AST · строки 176–176

```
176 Возвращает !(*this == rh)
```

<a id="sym-757012"></a>

## GfColorSpace::ConvertRGBSpan

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/colorSpace.h, строка 183 · prototype

```
GF_API void GfColorSpace::ConvertRGBSpan(const GfColorSpace & srcColorSpace,TfSpan<float> rgb) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757013"></a>

## GfColorSpace::ConvertRGBASpan

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/colorSpace.h, строка 190 · prototype

```
GF_API void GfColorSpace::ConvertRGBASpan(const GfColorSpace & srcColorSpace,TfSpan<float> rgba) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757014"></a>

## GfColorSpace::Convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/colorSpace.h, строка 194 · prototype

```
GF_API GfColor GfColorSpace::Convert(const GfColorSpace & srcColorSpace,const GfVec3f & rgb) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757015"></a>

## GfColorSpace::GetRGBToXYZ

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/colorSpace.h, строка 200 · prototype

```
GF_API GfMatrix3f GfColorSpace::GetRGBToXYZ() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757016"></a>

## GfColorSpace::GetRGBToRGB

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/colorSpace.h, строка 206 · prototype

```
GF_API GfMatrix3f GfColorSpace::GetRGBToRGB(const GfColorSpace & srcColorSpace) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757017"></a>

## GfColorSpace::GetGamma

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/colorSpace.h, строка 212 · prototype

```
GF_API float GfColorSpace::GetGamma() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757018"></a>

## GfColorSpace::GetLinearBias

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/colorSpace.h, строка 218 · prototype

```
GF_API float GfColorSpace::GetLinearBias() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757019"></a>

## GfColorSpace::GetTransferFunctionParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/colorSpace.h, строка 223 · prototype

```
GF_API std::pair<float,float> GfColorSpace::GetTransferFunctionParams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757020"></a>

## GfColorSpace::GetPrimariesAndWhitePoint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/colorSpace.h, строка 235 · prototype

```
GF_API std::tuple<GfVec2f,GfVec2f,GfVec2f,GfVec2f> GfColorSpace::GetPrimariesAndWhitePoint() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757021"></a>

## GfDot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 33 · prototype

```
double GfDot(const GfDualQuatd & dq1,const GfDualQuatd & dq2)
```

[Разбор связанной реализации](symbols-0758.md#sym-757058)

Комментарий исходника

```
Return the dot (inner) product of two dual quaternions.
```

<a id="sym-757022"></a>

## GfDualQuatd::GfDualQuatd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 56 · prototype

```
GfDualQuatd::GfDualQuatd()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-757023"></a>

## GfDualQuatd::GfDualQuatd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 65 · function

```
GfDualQuatd::GfDualQuatd(double realVal)
```

AST · строки 65–65

```
65 Инициализирует — : _real( realVal ), _dual( 0 )
65 Пустое тело функции.
```

<a id="sym-757024"></a>

## GfDualQuatd::GfDualQuatd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 70 · function

```
GfDualQuatd::GfDualQuatd(const GfQuatd & real)
```

AST · строки 70–72

```
71 Инициализирует — : _real( real ), _dual( 0 )
71 Пустое тело функции.
```

<a id="sym-757025"></a>

## GfDualQuatd::GfDualQuatd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 75 · function

```
GfDualQuatd::GfDualQuatd(const GfQuatd & real,const GfQuatd & dual)
```

AST · строки 75–77

```
76 Инициализирует — : _real( real ), _dual( dual )
76 Пустое тело функции.
```

<a id="sym-757026"></a>

## GfDualQuatd::GfDualQuatd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 80 · function

```
GfDualQuatd::GfDualQuatd(const GfQuatd & rotation,const GfVec3d & translation)
```

AST · строки 80–83

```
81 Инициализирует — : _real( rotation )
82 Вызывает SetTranslation( translation )
```

<a id="sym-757027"></a>

## GfDualQuatd::GfDualQuatd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 87 · prototype

```
GF_API GfDualQuatd::GfDualQuatd(const GfDualQuatf & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-757028"></a>

## GfDualQuatd::GfDualQuatd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 90 · prototype

```
GF_API GfDualQuatd::GfDualQuatd(const GfDualQuath & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-757029"></a>

## GfDualQuatd::SetReal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 93 · function

```
void GfDualQuatd::SetReal(const GfQuatd & real)
```

Выполняет присваивание _real из real. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–95

```
94 Записывает в _real значение real
```

<a id="sym-757030"></a>

## GfDualQuatd::SetDual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 98 · function

```
void GfDualQuatd::SetDual(const GfQuatd & dual)
```

Выполняет присваивание _dual из dual. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–100

```
99 Записывает в _dual значение dual
```

<a id="sym-757031"></a>

## GfDualQuatd::GetReal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 103 · function

```
const GfQuatd & GfDualQuatd::GetReal() const
```

Границы Ctags · строки 103–105

```
104 Возвращает _real
```

<a id="sym-757032"></a>

## GfDualQuatd::GetDual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 108 · function

```
const GfQuatd & GfDualQuatd::GetDual() const
```

Границы Ctags · строки 108–110

```
109 Возвращает _dual
```

<a id="sym-757033"></a>

## GfDualQuatd::GetZero

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 114 · function

```
GfDualQuatd GfDualQuatd::GetZero()
```

AST · строки 114–116

```
115 Возвращает GfDualQuatd(GfQuatd::GetZero(), GfQuatd::GetZero())
```

<a id="sym-757034"></a>

## GfDualQuatd::GetIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 120 · function

```
GfDualQuatd GfDualQuatd::GetIdentity()
```

AST · строки 120–122

```
121 Возвращает GfDualQuatd(GfQuatd::GetIdentity(), GfQuatd::GetZero())
```

<a id="sym-757035"></a>

## GfDualQuatd::GetLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 126 · prototype

```
GF_API std::pair<double,double> GfDualQuatd::GetLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757036"></a>

## GfDualQuatd::GetNormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 132 · prototype

```
GF_API GfDualQuatd GfDualQuatd::GetNormalized(double eps=GF_MIN_VECTOR_LENGTH) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757037"></a>

## GfDualQuatd::Normalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 139 · prototype

```
GF_API std::pair<double,double> GfDualQuatd::Normalize(double eps=GF_MIN_VECTOR_LENGTH)
```

Реализация для этой записи пока не установлена.

<a id="sym-757038"></a>

## GfDualQuatd::GetConjugate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 143 · prototype

```
GF_API GfDualQuatd GfDualQuatd::GetConjugate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757039"></a>

## GfDualQuatd::GetInverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 147 · prototype

```
GF_API GfDualQuatd GfDualQuatd::GetInverse() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757040"></a>

## GfDualQuatd::SetTranslation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 151 · prototype

```
GF_API void GfDualQuatd::SetTranslation(const GfVec3d & translation)
```

Реализация для этой записи пока не установлена.

<a id="sym-757041"></a>

## GfDualQuatd::GetTranslation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 155 · prototype

```
GF_API GfVec3d GfDualQuatd::GetTranslation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757042"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 158 · function

```
size_t hash_value(const GfDualQuatd & dq)
```

AST · строки 158–160

```
159 Возвращает TfHash::Combine(dq.GetReal(), dq.GetDual())
```

<a id="sym-757043"></a>

## GfDualQuatd::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 164 · function

```
bool GfDualQuatd::operator ==(const GfDualQuatd & dq) const
```

AST · строки 164–167

```
165 Возвращает (GetReal() == dq.GetReal() && GetDual() == dq.GetDual())
```

<a id="sym-757044"></a>

## GfDualQuatd::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 171 · function

```
bool GfDualQuatd::operator !=(const GfDualQuatd & dq) const
```

AST · строки 171–173

```
172 Возвращает ! (*this == dq)
```

<a id="sym-757045"></a>

## GfDualQuatd::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 176 · function

```
GfDualQuatd & GfDualQuatd::operator +=(const GfDualQuatd & dq)
```

Границы Ctags · строки 176–180

```
177 Обновляет _real операцией += с dq._real
178 Обновляет _dual операцией += с dq._dual
179 Возвращает *this
```

<a id="sym-757046"></a>

## GfDualQuatd::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 183 · function

```
GfDualQuatd & GfDualQuatd::operator -=(const GfDualQuatd & dq)
```

Границы Ctags · строки 183–187

```
184 Обновляет _real операцией -= с dq._real
185 Обновляет _dual операцией -= с dq._dual
186 Возвращает *this
```

<a id="sym-757047"></a>

## GfDualQuatd::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 191 · prototype

```
GF_API GfDualQuatd & GfDualQuatd::operator *=(const GfDualQuatd & dq)
```

Реализация для этой записи пока не установлена.

<a id="sym-757048"></a>

## GfDualQuatd::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 194 · function

```
GfDualQuatd & GfDualQuatd::operator *=(double s)
```

Границы Ctags · строки 194–198

```
195 Обновляет _real операцией *= с s
196 Обновляет _dual операцией *= с s
197 Возвращает *this
```

<a id="sym-757049"></a>

## GfDualQuatd::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 201 · function

```
GfDualQuatd & GfDualQuatd::operator /=(double s)
```

Границы Ctags · строки 201–203

```
202 Возвращает (*this) *= 1.0 / s
```

<a id="sym-757050"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 206 · function

```
GfDualQuatd operator +(const GfDualQuatd & dq1,const GfDualQuatd & dq2)
```

AST · строки 206–210

```
208 Объявляет — GfDualQuatd dqt = dq1;
209 Возвращает dqt += dq2
```

<a id="sym-757051"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 213 · function

```
GfDualQuatd operator -(const GfDualQuatd & dq1,const GfDualQuatd & dq2)
```

AST · строки 213–217

```
215 Объявляет — GfDualQuatd dqt = dq1;
216 Возвращает dqt -= dq2
```

<a id="sym-757052"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 220 · function

```
GfDualQuatd operator *(const GfDualQuatd & dq1,const GfDualQuatd & dq2)
```

AST · строки 220–224

```
222 Объявляет — GfDualQuatd dqt = dq1;
223 Возвращает dqt *= dq2
```

<a id="sym-757053"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 227 · function

```
GfDualQuatd operator *(const GfDualQuatd & dq,double s)
```

AST · строки 227–230

```
228 Объявляет — GfDualQuatd dqt = dq;
229 Возвращает dqt *= s
```

<a id="sym-757054"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 233 · function

```
GfDualQuatd operator *(double s,const GfDualQuatd & dq)
```

AST · строки 233–236

```
234 Объявляет — GfDualQuatd dqt = dq;
235 Возвращает dqt *= s
```

<a id="sym-757055"></a>

## operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 239 · function

```
GfDualQuatd operator /(const GfDualQuatd & dq,double s)
```

AST · строки 239–242

```
240 Объявляет — GfDualQuatd dqt = dq;
241 Возвращает dqt /= s
```

<a id="sym-757056"></a>

## GfDualQuatd::Transform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 246 · prototype

```
GF_API GfVec3d GfDualQuatd::Transform(const GfVec3d & vec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757057"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 256 · prototype

```
GF_API std::ostream & operator <<(std::ostream & out,const GfDualQuatd & dq)
```

Комментарий исходника

```
Output a GfDualQuatd using the format ((rw, rx, ry, rz), (dw, dx, dy, dz)).
\ingroup group_gf_DebuggingOutput
```

<a id="sym-757058"></a>

## GfDot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatd.h, строка 261 · function

```
double GfDot(const GfDualQuatd & dq1,const GfDualQuatd & dq2)
```

AST · строки 261–263

```
262 Возвращает GfDot(dq1.GetReal(), dq2.GetReal()) + GfDot(dq1.GetDual(), dq2.GetDual())
```

<a id="sym-757059"></a>

## GfDot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 33 · prototype

```
float GfDot(const GfDualQuatf & dq1,const GfDualQuatf & dq2)
```

[Разбор связанной реализации](symbols-0758.md#sym-757096)

Комментарий исходника

```
Return the dot (inner) product of two dual quaternions.
```

<a id="sym-757060"></a>

## GfDualQuatf::GfDualQuatf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 56 · prototype

```
GfDualQuatf::GfDualQuatf()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-757061"></a>

## GfDualQuatf::GfDualQuatf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 65 · function

```
GfDualQuatf::GfDualQuatf(float realVal)
```

AST · строки 65–65

```
65 Инициализирует — : _real( realVal ), _dual( 0 )
65 Пустое тело функции.
```

<a id="sym-757062"></a>

## GfDualQuatf::GfDualQuatf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 70 · function

```
GfDualQuatf::GfDualQuatf(const GfQuatf & real)
```

AST · строки 70–72

```
71 Инициализирует — : _real( real ), _dual( 0 )
71 Пустое тело функции.
```

<a id="sym-757063"></a>

## GfDualQuatf::GfDualQuatf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 75 · function

```
GfDualQuatf::GfDualQuatf(const GfQuatf & real,const GfQuatf & dual)
```

AST · строки 75–77

```
76 Инициализирует — : _real( real ), _dual( dual )
76 Пустое тело функции.
```

<a id="sym-757064"></a>

## GfDualQuatf::GfDualQuatf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 80 · function

```
GfDualQuatf::GfDualQuatf(const GfQuatf & rotation,const GfVec3f & translation)
```

AST · строки 80–83

```
81 Инициализирует — : _real( rotation )
82 Вызывает SetTranslation( translation )
```

<a id="sym-757065"></a>

## GfDualQuatf::GfDualQuatf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 87 · prototype

```
GF_API GfDualQuatf::GfDualQuatf(const GfDualQuatd & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-757066"></a>

## GfDualQuatf::GfDualQuatf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 90 · prototype

```
GF_API GfDualQuatf::GfDualQuatf(const GfDualQuath & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-757067"></a>

## GfDualQuatf::SetReal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 93 · function

```
void GfDualQuatf::SetReal(const GfQuatf & real)
```

Выполняет присваивание _real из real. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–95

```
94 Записывает в _real значение real
```

<a id="sym-757068"></a>

## GfDualQuatf::SetDual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 98 · function

```
void GfDualQuatf::SetDual(const GfQuatf & dual)
```

Выполняет присваивание _dual из dual. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–100

```
99 Записывает в _dual значение dual
```

<a id="sym-757069"></a>

## GfDualQuatf::GetReal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 103 · function

```
const GfQuatf & GfDualQuatf::GetReal() const
```

Границы Ctags · строки 103–105

```
104 Возвращает _real
```

<a id="sym-757070"></a>

## GfDualQuatf::GetDual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 108 · function

```
const GfQuatf & GfDualQuatf::GetDual() const
```

Границы Ctags · строки 108–110

```
109 Возвращает _dual
```

<a id="sym-757071"></a>

## GfDualQuatf::GetZero

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 114 · function

```
GfDualQuatf GfDualQuatf::GetZero()
```

AST · строки 114–116

```
115 Возвращает GfDualQuatf(GfQuatf::GetZero(), GfQuatf::GetZero())
```

<a id="sym-757072"></a>

## GfDualQuatf::GetIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 120 · function

```
GfDualQuatf GfDualQuatf::GetIdentity()
```

AST · строки 120–122

```
121 Возвращает GfDualQuatf(GfQuatf::GetIdentity(), GfQuatf::GetZero())
```

<a id="sym-757073"></a>

## GfDualQuatf::GetLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 126 · prototype

```
GF_API std::pair<float,float> GfDualQuatf::GetLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757074"></a>

## GfDualQuatf::GetNormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 132 · prototype

```
GF_API GfDualQuatf GfDualQuatf::GetNormalized(float eps=GF_MIN_VECTOR_LENGTH) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757075"></a>

## GfDualQuatf::Normalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 139 · prototype

```
GF_API std::pair<float,float> GfDualQuatf::Normalize(float eps=GF_MIN_VECTOR_LENGTH)
```

Реализация для этой записи пока не установлена.

<a id="sym-757076"></a>

## GfDualQuatf::GetConjugate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 143 · prototype

```
GF_API GfDualQuatf GfDualQuatf::GetConjugate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757077"></a>

## GfDualQuatf::GetInverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 147 · prototype

```
GF_API GfDualQuatf GfDualQuatf::GetInverse() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757078"></a>

## GfDualQuatf::SetTranslation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 151 · prototype

```
GF_API void GfDualQuatf::SetTranslation(const GfVec3f & translation)
```

Реализация для этой записи пока не установлена.

<a id="sym-757079"></a>

## GfDualQuatf::GetTranslation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 155 · prototype

```
GF_API GfVec3f GfDualQuatf::GetTranslation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757080"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 158 · function

```
size_t hash_value(const GfDualQuatf & dq)
```

AST · строки 158–160

```
159 Возвращает TfHash::Combine(dq.GetReal(), dq.GetDual())
```

<a id="sym-757081"></a>

## GfDualQuatf::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 164 · function

```
bool GfDualQuatf::operator ==(const GfDualQuatf & dq) const
```

AST · строки 164–167

```
165 Возвращает (GetReal() == dq.GetReal() && GetDual() == dq.GetDual())
```

<a id="sym-757082"></a>

## GfDualQuatf::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 171 · function

```
bool GfDualQuatf::operator !=(const GfDualQuatf & dq) const
```

AST · строки 171–173

```
172 Возвращает ! (*this == dq)
```

<a id="sym-757083"></a>

## GfDualQuatf::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 176 · function

```
GfDualQuatf & GfDualQuatf::operator +=(const GfDualQuatf & dq)
```

Границы Ctags · строки 176–180

```
177 Обновляет _real операцией += с dq._real
178 Обновляет _dual операцией += с dq._dual
179 Возвращает *this
```

<a id="sym-757084"></a>

## GfDualQuatf::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 183 · function

```
GfDualQuatf & GfDualQuatf::operator -=(const GfDualQuatf & dq)
```

Границы Ctags · строки 183–187

```
184 Обновляет _real операцией -= с dq._real
185 Обновляет _dual операцией -= с dq._dual
186 Возвращает *this
```

<a id="sym-757085"></a>

## GfDualQuatf::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 191 · prototype

```
GF_API GfDualQuatf & GfDualQuatf::operator *=(const GfDualQuatf & dq)
```

Реализация для этой записи пока не установлена.

<a id="sym-757086"></a>

## GfDualQuatf::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 194 · function

```
GfDualQuatf & GfDualQuatf::operator *=(float s)
```

Границы Ctags · строки 194–198

```
195 Обновляет _real операцией *= с s
196 Обновляет _dual операцией *= с s
197 Возвращает *this
```

<a id="sym-757087"></a>

## GfDualQuatf::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 201 · function

```
GfDualQuatf & GfDualQuatf::operator /=(float s)
```

Границы Ctags · строки 201–203

```
202 Возвращает (*this) *= 1.0 / s
```

<a id="sym-757088"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 206 · function

```
GfDualQuatf operator +(const GfDualQuatf & dq1,const GfDualQuatf & dq2)
```

AST · строки 206–210

```
208 Объявляет — GfDualQuatf dqt = dq1;
209 Возвращает dqt += dq2
```

<a id="sym-757089"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 213 · function

```
GfDualQuatf operator -(const GfDualQuatf & dq1,const GfDualQuatf & dq2)
```

AST · строки 213–217

```
215 Объявляет — GfDualQuatf dqt = dq1;
216 Возвращает dqt -= dq2
```

<a id="sym-757090"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 220 · function

```
GfDualQuatf operator *(const GfDualQuatf & dq1,const GfDualQuatf & dq2)
```

AST · строки 220–224

```
222 Объявляет — GfDualQuatf dqt = dq1;
223 Возвращает dqt *= dq2
```

<a id="sym-757091"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 227 · function

```
GfDualQuatf operator *(const GfDualQuatf & dq,float s)
```

AST · строки 227–230

```
228 Объявляет — GfDualQuatf dqt = dq;
229 Возвращает dqt *= s
```

<a id="sym-757092"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 233 · function

```
GfDualQuatf operator *(float s,const GfDualQuatf & dq)
```

AST · строки 233–236

```
234 Объявляет — GfDualQuatf dqt = dq;
235 Возвращает dqt *= s
```

<a id="sym-757093"></a>

## operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 239 · function

```
GfDualQuatf operator /(const GfDualQuatf & dq,float s)
```

AST · строки 239–242

```
240 Объявляет — GfDualQuatf dqt = dq;
241 Возвращает dqt /= s
```

<a id="sym-757094"></a>

## GfDualQuatf::Transform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 246 · prototype

```
GF_API GfVec3f GfDualQuatf::Transform(const GfVec3f & vec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757095"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 256 · prototype

```
GF_API std::ostream & operator <<(std::ostream & out,const GfDualQuatf & dq)
```

Комментарий исходника

```
Output a GfDualQuatf using the format ((rw, rx, ry, rz), (dw, dx, dy, dz)).
\ingroup group_gf_DebuggingOutput
```

<a id="sym-757096"></a>

## GfDot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuatf.h, строка 261 · function

```
float GfDot(const GfDualQuatf & dq1,const GfDualQuatf & dq2)
```

AST · строки 261–263

```
262 Возвращает GfDot(dq1.GetReal(), dq2.GetReal()) + GfDot(dq1.GetDual(), dq2.GetDual())
```

<a id="sym-757097"></a>

## GfDot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 34 · prototype

```
GfHalf GfDot(const GfDualQuath & dq1,const GfDualQuath & dq2)
```

[Разбор связанной реализации](symbols-0758.md#sym-757134)

Комментарий исходника

```
Return the dot (inner) product of two dual quaternions.
```

<a id="sym-757098"></a>

## GfDualQuath::GfDualQuath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 57 · prototype

```
GfDualQuath::GfDualQuath()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-757099"></a>

## GfDualQuath::GfDualQuath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 66 · function

```
GfDualQuath::GfDualQuath(GfHalf realVal)
```

AST · строки 66–66

```
66 Инициализирует — : _real( realVal ), _dual( 0 )
66 Пустое тело функции.
```

<a id="sym-757100"></a>

## GfDualQuath::GfDualQuath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 71 · function

```
GfDualQuath::GfDualQuath(const GfQuath & real)
```

AST · строки 71–73

```
72 Инициализирует — : _real( real ), _dual( 0 )
72 Пустое тело функции.
```

<a id="sym-757101"></a>

## GfDualQuath::GfDualQuath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 76 · function

```
GfDualQuath::GfDualQuath(const GfQuath & real,const GfQuath & dual)
```

AST · строки 76–78

```
77 Инициализирует — : _real( real ), _dual( dual )
77 Пустое тело функции.
```

<a id="sym-757102"></a>

## GfDualQuath::GfDualQuath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 81 · function

```
GfDualQuath::GfDualQuath(const GfQuath & rotation,const GfVec3h & translation)
```

AST · строки 81–84

```
82 Инициализирует — : _real( rotation )
83 Вызывает SetTranslation( translation )
```

<a id="sym-757103"></a>

## GfDualQuath::GfDualQuath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 88 · prototype

```
GF_API GfDualQuath::GfDualQuath(const GfDualQuatd & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-757104"></a>

## GfDualQuath::GfDualQuath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 91 · prototype

```
GF_API GfDualQuath::GfDualQuath(const GfDualQuatf & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-757105"></a>

## GfDualQuath::SetReal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 94 · function

```
void GfDualQuath::SetReal(const GfQuath & real)
```

Выполняет присваивание _real из real. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–96

```
95 Записывает в _real значение real
```

<a id="sym-757106"></a>

## GfDualQuath::SetDual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 99 · function

```
void GfDualQuath::SetDual(const GfQuath & dual)
```

Выполняет присваивание _dual из dual. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–101

```
100 Записывает в _dual значение dual
```

<a id="sym-757107"></a>

## GfDualQuath::GetReal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 104 · function

```
const GfQuath & GfDualQuath::GetReal() const
```

Границы Ctags · строки 104–106

```
105 Возвращает _real
```

<a id="sym-757108"></a>

## GfDualQuath::GetDual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 109 · function

```
const GfQuath & GfDualQuath::GetDual() const
```

Границы Ctags · строки 109–111

```
110 Возвращает _dual
```

<a id="sym-757109"></a>

## GfDualQuath::GetZero

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 115 · function

```
GfDualQuath GfDualQuath::GetZero()
```

AST · строки 115–117

```
116 Возвращает GfDualQuath(GfQuath::GetZero(), GfQuath::GetZero())
```

<a id="sym-757110"></a>

## GfDualQuath::GetIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 121 · function

```
GfDualQuath GfDualQuath::GetIdentity()
```

AST · строки 121–123

```
122 Возвращает GfDualQuath(GfQuath::GetIdentity(), GfQuath::GetZero())
```

<a id="sym-757111"></a>

## GfDualQuath::GetLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 127 · prototype

```
GF_API std::pair<GfHalf,GfHalf> GfDualQuath::GetLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757112"></a>

## GfDualQuath::GetNormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 133 · prototype

```
GF_API GfDualQuath GfDualQuath::GetNormalized(GfHalf eps=GF_MIN_VECTOR_LENGTH) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757113"></a>

## GfDualQuath::Normalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 140 · prototype

```
GF_API std::pair<GfHalf,GfHalf> GfDualQuath::Normalize(GfHalf eps=GF_MIN_VECTOR_LENGTH)
```

Реализация для этой записи пока не установлена.

<a id="sym-757114"></a>

## GfDualQuath::GetConjugate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 144 · prototype

```
GF_API GfDualQuath GfDualQuath::GetConjugate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757115"></a>

## GfDualQuath::GetInverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 148 · prototype

```
GF_API GfDualQuath GfDualQuath::GetInverse() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757116"></a>

## GfDualQuath::SetTranslation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 152 · prototype

```
GF_API void GfDualQuath::SetTranslation(const GfVec3h & translation)
```

Реализация для этой записи пока не установлена.

<a id="sym-757117"></a>

## GfDualQuath::GetTranslation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 156 · prototype

```
GF_API GfVec3h GfDualQuath::GetTranslation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757118"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 159 · function

```
size_t hash_value(const GfDualQuath & dq)
```

AST · строки 159–161

```
160 Возвращает TfHash::Combine(dq.GetReal(), dq.GetDual())
```

<a id="sym-757119"></a>

## GfDualQuath::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 165 · function

```
bool GfDualQuath::operator ==(const GfDualQuath & dq) const
```

AST · строки 165–168

```
166 Возвращает (GetReal() == dq.GetReal() && GetDual() == dq.GetDual())
```

<a id="sym-757120"></a>

## GfDualQuath::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 172 · function

```
bool GfDualQuath::operator !=(const GfDualQuath & dq) const
```

AST · строки 172–174

```
173 Возвращает ! (*this == dq)
```

<a id="sym-757121"></a>

## GfDualQuath::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 177 · function

```
GfDualQuath & GfDualQuath::operator +=(const GfDualQuath & dq)
```

Границы Ctags · строки 177–181

```
178 Обновляет _real операцией += с dq._real
179 Обновляет _dual операцией += с dq._dual
180 Возвращает *this
```

<a id="sym-757122"></a>

## GfDualQuath::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 184 · function

```
GfDualQuath & GfDualQuath::operator -=(const GfDualQuath & dq)
```

Границы Ctags · строки 184–188

```
185 Обновляет _real операцией -= с dq._real
186 Обновляет _dual операцией -= с dq._dual
187 Возвращает *this
```

<a id="sym-757123"></a>

## GfDualQuath::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 192 · prototype

```
GF_API GfDualQuath & GfDualQuath::operator *=(const GfDualQuath & dq)
```

Реализация для этой записи пока не установлена.

<a id="sym-757124"></a>

## GfDualQuath::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 195 · function

```
GfDualQuath & GfDualQuath::operator *=(GfHalf s)
```

Границы Ctags · строки 195–199

```
196 Обновляет _real операцией *= с s
197 Обновляет _dual операцией *= с s
198 Возвращает *this
```

<a id="sym-757125"></a>

## GfDualQuath::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 202 · function

```
GfDualQuath & GfDualQuath::operator /=(GfHalf s)
```

Границы Ctags · строки 202–204

```
203 Возвращает (*this) *= 1.0 / s
```

<a id="sym-757126"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 207 · function

```
GfDualQuath operator +(const GfDualQuath & dq1,const GfDualQuath & dq2)
```

AST · строки 207–211

```
209 Объявляет — GfDualQuath dqt = dq1;
210 Возвращает dqt += dq2
```

<a id="sym-757127"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 214 · function

```
GfDualQuath operator -(const GfDualQuath & dq1,const GfDualQuath & dq2)
```

AST · строки 214–218

```
216 Объявляет — GfDualQuath dqt = dq1;
217 Возвращает dqt -= dq2
```

<a id="sym-757128"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 221 · function

```
GfDualQuath operator *(const GfDualQuath & dq1,const GfDualQuath & dq2)
```

AST · строки 221–225

```
223 Объявляет — GfDualQuath dqt = dq1;
224 Возвращает dqt *= dq2
```

<a id="sym-757129"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 228 · function

```
GfDualQuath operator *(const GfDualQuath & dq,GfHalf s)
```

AST · строки 228–231

```
229 Объявляет — GfDualQuath dqt = dq;
230 Возвращает dqt *= s
```

<a id="sym-757130"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 234 · function

```
GfDualQuath operator *(GfHalf s,const GfDualQuath & dq)
```

AST · строки 234–237

```
235 Объявляет — GfDualQuath dqt = dq;
236 Возвращает dqt *= s
```

<a id="sym-757131"></a>

## operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 240 · function

```
GfDualQuath operator /(const GfDualQuath & dq,GfHalf s)
```

AST · строки 240–243

```
241 Объявляет — GfDualQuath dqt = dq;
242 Возвращает dqt /= s
```

<a id="sym-757132"></a>

## GfDualQuath::Transform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 247 · prototype

```
GF_API GfVec3h GfDualQuath::Transform(const GfVec3h & vec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757133"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 257 · prototype

```
GF_API std::ostream & operator <<(std::ostream & out,const GfDualQuath & dq)
```

Комментарий исходника

```
Output a GfDualQuath using the format ((rw, rx, ry, rz), (dw, dx, dy, dz)).
\ingroup group_gf_DebuggingOutput
```

<a id="sym-757134"></a>

## GfDot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/dualQuath.h, строка 262 · function

```
GfHalf GfDot(const GfDualQuath & dq1,const GfDualQuath & dq2)
```

AST · строки 262–264

```
263 Возвращает GfDot(dq1.GetReal(), dq2.GetReal()) + GfDot(dq1.GetDual(), dq2.GetDual())
```

<a id="sym-757135"></a>

## GfFrustum::GfFrustum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 88 · prototype

```
GF_API GfFrustum::GfFrustum()
```

Комментарий исходника

```
This constructor creates an instance with default viewing parameters:
\li The position is the origin.
\li The rotation is the identity rotation. (The view is along
the -z axis, with the +y axis as "up").
\li The window is -1 to +1 in both dimensions.
\li The near/far interval is (1, 10).
\li The view distance is 5.0.
\li The projection type is \c GfFrustum::Perspective.
```

<a id="sym-757136"></a>

## GfFrustum::GfFrustum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 91 · function

```
GfFrustum::GfFrustum(GfFrustum const & o)
```

AST · строки 91–102

```
92 Инициализирует — : _position(o._position) , _rotation(o._rotation) , _window(o._window) , _nearFar(o._nearFar) , _viewDistance(o._viewDistance) , _projectionType(o._projectionType) , _planes(nullptr)
99 Если (auto *planes = o._planes.load())
100   Записывает в _planes значение new std::array<GfPlane, 6>(*planes)
```

<a id="sym-757137"></a>

## GfFrustum::GfFrustum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 105 · function

```
GfFrustum::GfFrustum(GfFrustum && o)
```

AST · строки 105–117

```
106 Инициализирует — : _position(o._position) , _rotation(o._rotation) , _window(o._window) , _nearFar(o._nearFar) , _viewDistance(o._viewDistance) , _projectionType(o._projectionType) , _planes(nullptr)
113 Если (auto *planes = o._planes.exchange(nullptr, std::memory_order_relaxed))
115   Записывает в _planes значение planes
```

<a id="sym-757138"></a>

## GfFrustum::GfFrustum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 121 · prototype

```
GF_API GfFrustum::GfFrustum(const GfVec3d & position,const GfRotation & rotation,const GfRange2d & window,const GfRange1d & nearFar,GfFrustum::ProjectionType projectionType,double viewDistance=5.0)
```

Комментарий исходника

```
This constructor creates an instance with the given viewing
parameters.
```

<a id="sym-757139"></a>

## GfFrustum::GfFrustum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 129 · prototype

```
GF_API GfFrustum::GfFrustum(const GfMatrix4d & camToWorldXf,const GfRange2d & window,const GfRange1d & nearFar,GfFrustum::ProjectionType projectionType,double viewDistance=5.0)
```

Комментарий исходника

```
This constructor creates an instance from a camera matrix (always of a
y-Up camera, also see SetPositionAndRotationFromMatrix) and the given
viewing parameters.
```

<a id="sym-757140"></a>

## GfFrustum::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 135 · function

```
GfFrustum & GfFrustum::operator =(GfFrustum const & o)
```

Границы Ctags · строки 135–154

```
136 Если (this == &o)
137   Возвращает *this
139 Записывает в _position значение o._position
140 Записывает в _rotation значение o._rotation
141 Записывает в _window значение o._window
142 Записывает в _nearFar значение o._nearFar
143 Записывает в _viewDistance значение o._viewDistance
144 Записывает в _projectionType значение o._projectionType
145 Операция — delete _planes.load(std::memory_order_relaxed)
146 Если (auto *planes = o._planes.load(std::memory_order_relaxed))
147   Вызывает _planes.store(new std::array<GfPlane, 6>(*planes), std::memory_order_relaxed)
150 Иначе
151   Вызывает _planes.store(nullptr, std::memory_order_relaxed)
153 Возвращает *this
```

<a id="sym-757141"></a>

## GfFrustum::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 157 · function

```
GfFrustum & GfFrustum::operator =(GfFrustum && o)
```

Границы Ctags · строки 157–172

```
158 Если (this == &o)
159   Возвращает *this
161 Записывает в _position значение o._position
162 Записывает в _rotation значение o._rotation
163 Записывает в _window значение o._window
164 Записывает в _nearFar значение o._nearFar
165 Записывает в _viewDistance значение o._viewDistance
166 Записывает в _projectionType значение o._projectionType
167 Операция — delete _planes.load(std::memory_order_relaxed)
168 Вызывает _planes.store(o._planes.load(std::memory_order_relaxed), std::memory_order_relaxed)
170 Вызывает o._planes.store(nullptr, std::memory_order_relaxed)
171 Возвращает *this
```

<a id="sym-757142"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 174 · function

```
size_t hash_value(const GfFrustum & f)
```

Возвращает результат TfHash::Combine с аргументами  f._position, f._rotation, f._window, f._nearFar, f._viewDistance, f._projectionType . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–183

```
175 Возвращает TfHash::Combine( f._position, f._rotation, f._window, f._nearFar, f._viewDistance, f._projectionType )
```

<a id="sym-757143"></a>

## GfFrustum::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 186 · function

```
bool GfFrustum::operator ==(const GfFrustum & f) const
```

AST · строки 186–195

```
187 Если (_position != f._position)
187   Возвращает false
188 Если (_rotation != f._rotation)
188   Возвращает false
189 Если (_window != f._window)
189   Возвращает false
190 Если (_nearFar != f._nearFar)
190   Возвращает false
191 Если (_viewDistance != f._viewDistance)
191   Возвращает false
192 Если (_projectionType != f._projectionType)
192   Возвращает false
194 Возвращает true
```

<a id="sym-757144"></a>

## GfFrustum::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 198 · function

```
bool GfFrustum::operator !=(const GfFrustum & f) const
```

AST · строки 198–200

```
199 Возвращает !(*this == f)
```

<a id="sym-757145"></a>

## GfFrustum::~GfFrustum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 203 · prototype

```
GF_API GfFrustum::~GfFrustum()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-757146"></a>

## GfFrustum::SetPosition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 211 · function

```
void GfFrustum::SetPosition(const GfVec3d & position)
```

AST · строки 211–214

```
212 Записывает в _position значение position
213 Вызывает _DirtyFrustumPlanes()
```

<a id="sym-757147"></a>

## GfFrustum::GetPosition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 217 · function

```
const GfVec3d & GfFrustum::GetPosition() const
```

Границы Ctags · строки 217–219

```
218 Возвращает _position
```

<a id="sym-757148"></a>

## GfFrustum::SetRotation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 224 · function

```
void GfFrustum::SetRotation(const GfRotation & rotation)
```

AST · строки 224–227

```
225 Записывает в _rotation значение rotation
226 Вызывает _DirtyFrustumPlanes()
```

<a id="sym-757149"></a>

## GfFrustum::GetRotation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 231 · function

```
const GfRotation & GfFrustum::GetRotation() const
```

Границы Ctags · строки 231–233

```
232 Возвращает _rotation
```

<a id="sym-757150"></a>

## GfFrustum::SetPositionAndRotationFromMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 240 · prototype

```
GF_API void GfFrustum::SetPositionAndRotationFromMatrix(const GfMatrix4d & camToWorldXf)
```

Комментарий исходника

```
Sets the position and rotation of the frustum from a camera matrix
(always from a y-Up camera). The resulting frustum's transform will
always represent a right-handed and orthonormal coordinate sytem
(scale, shear, and projection are removed from the given \p
camToWorldXf).
```

<a id="sym-757151"></a>

## GfFrustum::SetWindow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 244 · function

```
void GfFrustum::SetWindow(const GfRange2d & window)
```

AST · строки 244–247

```
245 Записывает в _window значение window
246 Вызывает _DirtyFrustumPlanes()
```

<a id="sym-757152"></a>

## GfFrustum::GetWindow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 250 · function

```
const GfRange2d & GfFrustum::GetWindow() const
```

Границы Ctags · строки 250–252

```
251 Возвращает _window
```

<a id="sym-757153"></a>

## GfFrustum::GetReferencePlaneDepth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 255 · function

```
double GfFrustum::GetReferencePlaneDepth()
```

AST · строки 255–257

```
256 Возвращает 1.0
```

<a id="sym-757154"></a>

## GfFrustum::SetNearFar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 260 · function

```
void GfFrustum::SetNearFar(const GfRange1d & nearFar)
```

AST · строки 260–263

```
261 Записывает в _nearFar значение nearFar
262 Вызывает _DirtyFrustumPlanes()
```

<a id="sym-757155"></a>

## GfFrustum::GetNearFar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 266 · function

```
const GfRange1d & GfFrustum::GetNearFar() const
```

Границы Ctags · строки 266–268

```
267 Возвращает _nearFar
```

<a id="sym-757156"></a>

## GfFrustum::SetViewDistance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 271 · function

```
void GfFrustum::SetViewDistance(double viewDistance)
```

Выполняет присваивание _viewDistance из viewDistance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 271–273

```
272 Записывает в _viewDistance значение viewDistance
```

<a id="sym-757157"></a>

## GfFrustum::GetViewDistance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 276 · function

```
double GfFrustum::GetViewDistance() const
```

AST · строки 276–278

```
277 Возвращает _viewDistance
```

<a id="sym-757158"></a>

## GfFrustum::SetProjectionType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 281 · function

```
void GfFrustum::SetProjectionType(GfFrustum::ProjectionType projectionType)
```

AST · строки 281–284

```
282 Записывает в _projectionType значение projectionType
283 Вызывает _DirtyFrustumPlanes()
```

<a id="sym-757159"></a>

## GfFrustum::GetProjectionType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 287 · function

```
GfFrustum::ProjectionType GfFrustum::GetProjectionType() const
```

AST · строки 287–289

```
288 Возвращает _projectionType
```

<a id="sym-757160"></a>

## GfFrustum::SetPerspective

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 318 · prototype

```
GF_API void GfFrustum::SetPerspective(double fieldOfViewHeight,double aspectRatio,double nearDistance,double farDistance)
```

Комментарий исходника

```
Sets up the frustum in a manner similar to \c gluPerspective().

It sets the projection type to \c GfFrustum::Perspective and sets the
window specification so that the resulting symmetric frustum encloses
an angle of \p fieldOfViewHeight degrees in the vertical direction,
with \p aspectRatio used to figure the angle in the horizontal
direction. The near and far distances are specified as well. The
window coordinates are computed as:
\code
top    = tan(fieldOfViewHeight / 2)
bottom = -top
right  = top * aspectRatio
left   = -right
near   = nearDistance
far    = farDistance
\endcode
```

<a id="sym-757161"></a>

## GfFrustum::SetPerspective

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 349 · prototype

```
GF_API void GfFrustum::SetPerspective(double fieldOfView,bool isFovVertical,double aspectRatio,double nearDistance,double farDistance)
```

Комментарий исходника

```
Sets up the frustum in a manner similar to gluPerspective().

It sets the projection type to \c GfFrustum::Perspective and
sets the window specification so that:

If \a isFovVertical is true, the resulting symmetric frustum encloses
an angle of \p fieldOfView degrees in the vertical direction, with \p
aspectRatio used to figure the angle in the horizontal direction.

If \a isFovVertical is false, the resulting symmetric frustum encloses
an angle of \p fieldOfView degrees in the horizontal direction, with
\p aspectRatio used to figure the angle in the vertical direction.

The near and far distances are specified as well. The window
coordinates are computed as follows:

\li if isFovVertical:
\li top    = tan(fieldOfView / 2)
\li right  = top * aspectRatio
\li if NOT isFovVertical:
\li right    = tan(fieldOfView / 2)
\li top  = right / aspectRation
\li bottom = -top
\li left   = -right
\li near   = nearDistance
\li far    = farDistance
```

<a id="sym-757162"></a>

## GfFrustum::GetPerspective

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 357 · prototype

```
GF_API bool GfFrustum::GetPerspective(double * fieldOfViewHeight,double * aspectRatio,double * nearDistance,double * farDistance) const
```

Комментарий исходника

```
Returns the current frustum in the format used by \c SetPerspective().
If the current frustum is not a perspective projection, this returns
\c false and leaves the parameters untouched.
```

<a id="sym-757163"></a>

## GfFrustum::GetPerspective

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 365 · prototype

```
GF_API bool GfFrustum::GetPerspective(bool isFovVertical,double * fieldOfView,double * aspectRatio,double * nearDistance,double * farDistance) const
```

Комментарий исходника

```
Returns the current frustum in the format used by \c SetPerspective().
If the current frustum is not a perspective projection, this returns
\c false and leaves the parameters untouched.
```

<a id="sym-757164"></a>

## GfFrustum::GetFOV

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 382 · prototype

```
GF_API double GfFrustum::GetFOV(bool isFovVertical=false) const
```

Комментарий исходника

```
Returns the horizontal or vertical fov of the frustum. The fov of the
frustum is not necessarily the same value as displayed in the viewer.
The displayed fov is a function of the focal length or FOV avar. The
frustum's fov may be different due to things like lens breathing.

If the frustum is not of type \c GfFrustum::Perspective, the returned
FOV will be 0.0.

\note The default value for \c isFovVertical is false so calling \c
GetFOV without an argument will return the horizontal field of view
which is compatible with menv2x's old GfFrustum::GetFOV routine.
```

<a id="sym-757165"></a>

## GfFrustum::SetOrthographic

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 389 · prototype

```
GF_API void GfFrustum::SetOrthographic(double left,double right,double bottom,double top,double nearPlane,double farPlane)
```

Реализация для этой записи пока не установлена.

<a id="sym-757166"></a>

## GfFrustum::GetOrthographic

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 396 · prototype

```
GF_API bool GfFrustum::GetOrthographic(double * left,double * right,double * bottom,double * top,double * nearPlane,double * farPlane) const
```

Комментарий исходника

```
Returns the current frustum in the format used by \c
SetOrthographic(). If the current frustum is not an orthographic
projection, this returns \c false and leaves the parameters untouched.
```

<a id="sym-757167"></a>

## GfFrustum::FitToSphere

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 406 · prototype

```
GF_API void GfFrustum::FitToSphere(const GfVec3d & center,double radius,double slack=0.0)
```

Комментарий исходника

```
Modifies the frustum to tightly enclose a sphere with the given center
and radius, using the current view direction. The planes of the
frustum are adjusted as necessary. The given amount of slack is added
to the sphere's radius is used around the sphere to avoid boundary
problems.
```

<a id="sym-757168"></a>

## GfFrustum::Transform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 423 · prototype

```
GF_API GfFrustum & GfFrustum::Transform(const GfMatrix4d & matrix)
```

Комментарий исходника

```
Transforms the frustum by the given matrix.

The transformation matrix is applied as follows: the position and the
direction vector are transformed with the given matrix. Then the
length of the new direction vector is used to rescale the near and far
plane and the view distance. Finally, the points that define the
reference plane are transformed by the matrix. This method assures
that the frustum will not be sheared or perspective-projected.

\note Note that this definition means that the transformed frustum
does not preserve scales very well. Do \em not use this function to
transform a frustum that is to be used for precise operations such as
intersection testing.
```

<a id="sym-757169"></a>

## GfFrustum::ComputeViewDirection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 427 · prototype

```
GF_API GfVec3d GfFrustum::ComputeViewDirection() const
```

Комментарий исходника

```
Returns the normalized world-space view direction vector, which is
computed by rotating the -z axis by the frustum's rotation.
```

<a id="sym-757170"></a>

## GfFrustum::ComputeUpVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 431 · prototype

```
GF_API GfVec3d GfFrustum::ComputeUpVector() const
```

Комментарий исходника

```
Returns the normalized world-space up vector, which is computed by
rotating the y axis by the frustum's rotation.
```

<a id="sym-757171"></a>

## GfFrustum::ComputeViewFrame

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 446 · prototype

```
GF_API void GfFrustum::ComputeViewFrame(GfVec3d * side,GfVec3d * up,GfVec3d * view) const
```

Комментарий исходника

```
Computes the view frame defined by this frustum. The frame consists of
the view direction, up vector and side vector, as shown in this
diagram.

\code
up
^   ^
|  /
| / view
|/
+- - - - > side
\endcode
```

<a id="sym-757172"></a>

## GfFrustum::ComputeLookAtPoint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 452 · prototype

```
GF_API GfVec3d GfFrustum::ComputeLookAtPoint() const
```

Комментарий исходника

```
Computes and returns the world-space look-at point from the eye point
(position), view direction (rotation), and view distance.
```

<a id="sym-757173"></a>

## GfFrustum::ComputeViewMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 457 · prototype

```
GF_API GfMatrix4d GfFrustum::ComputeViewMatrix() const
```

Комментарий исходника

```
Returns a matrix that represents the viewing transformation for this
frustum.  That is, it returns the matrix that converts points from
world space to eye (frustum) space.
```

<a id="sym-757174"></a>

## GfFrustum::ComputeViewInverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 462 · prototype

```
GF_API GfMatrix4d GfFrustum::ComputeViewInverse() const
```

Комментарий исходника

```
Returns a matrix that represents the inverse viewing transformation
for this frustum.  That is, it returns the matrix that converts points
from eye (frustum) space to world space.
```

<a id="sym-757175"></a>

## GfFrustum::ComputeProjectionMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 466 · prototype

```
GF_API GfMatrix4d GfFrustum::ComputeProjectionMatrix() const
```

Комментарий исходника

```
Returns a GL-style projection matrix corresponding to the frustum's
projection.
```

<a id="sym-757176"></a>

## GfFrustum::ComputeAspectRatio

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 471 · prototype

```
GF_API double GfFrustum::ComputeAspectRatio() const
```

Комментарий исходника

```
Returns the aspect ratio of the frustum, defined as the width of the
window divided by the height. If the height is zero or negative, this
returns 0.
```

<a id="sym-757177"></a>

## GfFrustum::ComputeCorners

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 484 · prototype

```
GF_API std::vector<GfVec3d> GfFrustum::ComputeCorners() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757178"></a>

## GfFrustum::ComputeCornersAtDistance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 496 · prototype

```
GF_API std::vector<GfVec3d> GfFrustum::ComputeCornersAtDistance(double d) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757179"></a>

## GfFrustum::ComputeNarrowedFrustum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 514 · prototype

```
GF_API GfFrustum GfFrustum::ComputeNarrowedFrustum(const GfVec2d & windowPos,const GfVec2d & size) const
```

Комментарий исходника

```
Returns a frustum that is a narrowed-down version of this frustum. The
new frustum has the same near and far planes, but the other planes are
adjusted to be centered on \p windowPos with the new width and height
obtained from the existing width and height by multiplying by \p size[0]
and \p size[1], respectively.  Finally, the new frustum is clipped
against this frustum so that it is completely contained in the existing
frustum.

\p windowPos is given in normalized coords (-1 to +1 in both dimensions).
\p size is given as a scalar (0 to 1 in both dimensions).

If the \p windowPos or \p size given is outside these ranges, it may
result in returning a collapsed frustum.

This method is useful for computing a volume to use for interactive
picking.
```

<a id="sym-757180"></a>

## GfFrustum::ComputeNarrowedFrustum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 536 · prototype

```
GF_API GfFrustum GfFrustum::ComputeNarrowedFrustum(const GfVec3d & worldPoint,const GfVec2d & size) const
```

Комментарий исходника

```
Returns a frustum that is a narrowed-down version of this frustum. The
new frustum has the same near and far planes, but the other planes are
adjusted to be centered on \p worldPoint with the new width and height
obtained from the existing width and height by multiplying by \p size[0]
and \p size[1], respectively.  Finally, the new frustum is clipped
against this frustum so that it is completely contained in the existing
frustum.

\p worldPoint is given in world space coordinates.
\p size is given as a scalar (0 to 1 in both dimensions).

If the \p size given is outside this range, it may result in returning
a collapsed frustum.

If the \p worldPoint is at or behind the eye of the frustum, it will
return a frustum equal to this frustum.

This method is useful for computing a volume to use for interactive
picking.
```

<a id="sym-757181"></a>

## GfFrustum::ComputeRay

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 546 · prototype

```
GF_API GfRay GfFrustum::ComputeRay(const GfVec2d & windowPos) const
```

Комментарий исходника

```
Builds and returns a \c GfRay that starts at the viewpoint and extends
through the given \a windowPos given in normalized coords (-1 to +1 in
both dimensions) window position.

Contrasted with ComputePickRay(), this method returns a ray whose
origin is the eyepoint, while that method returns a ray whose origin
is on the near plane.
```

<a id="sym-757182"></a>

## GfFrustum::ComputeRay

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 554 · prototype

```
GF_API GfRay GfFrustum::ComputeRay(const GfVec3d & worldSpacePos) const
```

Комментарий исходника

```
Builds and returns a \c GfRay that connects the viewpoint to the given
3d point in worldspace.

Contrasted with ComputePickRay(), this method returns a ray whose
origin is the eyepoint, while that method returns a ray whose origin
is on the near plane.
```

<a id="sym-757183"></a>

## GfFrustum::ComputePickRay

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 562 · prototype

```
GF_API GfRay GfFrustum::ComputePickRay(const GfVec2d & windowPos) const
```

Комментарий исходника

```
Builds and returns a \c GfRay that can be used for picking at the
given normalized (-1 to +1 in both dimensions) window position.

Contrasted with ComputeRay(), that method returns a ray whose origin
is the eyepoint, while this method returns a ray whose origin is on
the near plane.
```

<a id="sym-757184"></a>

## GfFrustum::ComputePickRay

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 566 · prototype

```
GF_API GfRay GfFrustum::ComputePickRay(const GfVec3d & worldSpacePos) const
```

Комментарий исходника

```
Builds and returns a \c GfRay that can be used for picking that
connects the viewpoint to the given 3d point in worldspace.
```

<a id="sym-757185"></a>

## GfFrustum::Intersects

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 580 · prototype

```
GF_API bool GfFrustum::Intersects(const GfBBox3d & bbox) const
```

Комментарий исходника

```
Returns true if the given axis-aligned bbox is inside or intersecting
the frustum. Otherwise, it returns false. Useful when doing picking or
frustum culling.
```

<a id="sym-757186"></a>

## GfFrustum::Intersects

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 584 · prototype

```
GF_API bool GfFrustum::Intersects(const GfVec3d & point) const
```

Комментарий исходника

```
Returns true if the given point is inside or intersecting the frustum.
Otherwise, it returns false.
```

<a id="sym-757187"></a>

## GfFrustum::Intersects

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 588 · prototype

```
GF_API bool GfFrustum::Intersects(const GfVec3d & p0,const GfVec3d & p1) const
```

Комментарий исходника

```
Returns \c true if the line segment formed by the given points is
inside or intersecting the frustum.  Otherwise, it returns false.
```

<a id="sym-757188"></a>

## GfFrustum::Intersects

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 593 · prototype

```
GF_API bool GfFrustum::Intersects(const GfVec3d & p0,const GfVec3d & p1,const GfVec3d & p2) const
```

Комментарий исходника

```
Returns \c true if the triangle formed by the given points is inside
or intersecting the frustum.  Otherwise, it returns false.
```

<a id="sym-757189"></a>

## GfFrustum::IntersectsViewVolume

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 608 · prototype

```
GF_API bool GfFrustum::IntersectsViewVolume(const GfBBox3d & bbox,const GfMatrix4d & vpMat)
```

Комментарий исходника

```
Returns \c true if the bbox volume intersects the view volume given by
the view-projection matrix, erring on the side of false positives for
efficiency.

This method is intended for cases where a GfFrustum is not available
or when the view-projection matrix yields a view volume that is not
expressable as a GfFrustum.

Because it errs on the side of false positives, it is suitable for
early-out tests such as draw or intersection culling.
```

<a id="sym-757190"></a>

## GfFrustum::_DirtyFrustumPlanes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 615 · prototype

```
GF_API void GfFrustum::_DirtyFrustumPlanes()
```

Комментарий исходника

```
Dirty the result of _CalculateFrustumPlanes.
```

<a id="sym-757191"></a>

## GfFrustum::_CalculateFrustumPlanes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 618 · prototype

```
GF_API void GfFrustum::_CalculateFrustumPlanes() const
```

Комментарий исходника

```
Calculates cached frustum planes used for intersection tests.
```

<a id="sym-757192"></a>

## GfFrustum::_ComputePickRayOffsetToNearPlane

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 623 · prototype

```
GF_API GfRay GfFrustum::_ComputePickRayOffsetToNearPlane(const GfVec3d & camSpaceFrom,const GfVec3d & camSpaceDir) const
```

Комментарий исходника

```
Builds and returns a \c GfRay that can be used for picking. Given an
eye position and direction in camera space, offsets the ray to emanate
from the near plane, then transforms into worldspace
```

<a id="sym-757193"></a>

## GfFrustum::_ComputeNarrowedFrustumSub

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 643 · prototype

```
GfFrustum GfFrustum::_ComputeNarrowedFrustumSub(const GfVec2d windowPoint,const GfVec2d & size) const
```

Комментарий исходника

```
Returns a frustum that is a narrowed-down version of this frustum. The
new frustum has the same near and far planes, but the other planes are
adjusted to be centered on \p windowPoint with the new width and height
obtained from the existing width and height by multiplying by \p size[0]
and \p size[1], respectively.  Finally, the new frustum is clipped
against this frustum so that it is completely contained in the existing
frustum.

\p windowPoint is given in window coordinates.
\p size is given as a scalar (0 to 1 in both dimensions).

If the \p size given is outside this range, it may result in returning
a collapsed frustum.

This method is useful for computing a volume to use for interactive
picking.
```

<a id="sym-757194"></a>

## GfFrustum::_SegmentIntersects

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 646 · prototype

```
bool GfFrustum::_SegmentIntersects(GfVec3d const & p0,uint32_t p0Mask,GfVec3d const & p1,uint32_t p1Mask) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757195"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/frustum.h, строка 680 · prototype

```
GF_API std::ostream & operator <<(std::ostream & out,const GfFrustum & f)
```

Комментарий исходника

```
Output a GfFrustum using the format [(position) (rotation) [window]
[nearFar] viewDistance type]

The "type" is "perspective", or "orthographic, depending on the
projection type of the frustum.

\ingroup group_gf_DebuggingOutput
```

<a id="sym-757196"></a>

## GfApplyGamma

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/gamma.h, строка 28 · prototype

```
GF_API GfVec3f GfApplyGamma(const GfVec3f & v,double gamma)
```

Реализация для этой записи пока не установлена.

<a id="sym-757197"></a>

## GfApplyGamma

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/gamma.h, строка 33 · prototype

```
GF_API GfVec3d GfApplyGamma(const GfVec3d & v,double gamma)
```

Реализация для этой записи пока не установлена.

<a id="sym-757198"></a>

## GfApplyGamma

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/gamma.h, строка 37 · prototype

```
GF_API GfVec3h GfApplyGamma(const GfVec3h & v,double gamma)
```

Реализация для этой записи пока не установлена.

<a id="sym-757199"></a>

## GfApplyGamma

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/gamma.h, строка 42 · prototype

```
GF_API GfVec4f GfApplyGamma(const GfVec4f & v,double gamma)
```

Реализация для этой записи пока не установлена.

<a id="sym-757200"></a>

## GfApplyGamma

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/gamma.h, строка 47 · prototype

```
GF_API GfVec4d GfApplyGamma(const GfVec4d & v,double gamma)
```

Реализация для этой записи пока не установлена.

<a id="sym-757201"></a>

## GfApplyGamma

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/gamma.h, строка 51 · prototype

```
GF_API GfVec4h GfApplyGamma(const GfVec4h & v,double gamma)
```

Реализация для этой записи пока не установлена.

<a id="sym-757202"></a>

## GfApplyGamma

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/gamma.h, строка 55 · prototype

```
GF_API float GfApplyGamma(const float & v,double gamma)
```

Реализация для этой записи пока не установлена.

<a id="sym-757203"></a>

## GfApplyGamma

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/gamma.h, строка 59 · prototype

```
GF_API unsigned char GfApplyGamma(const unsigned char & v,double gamma)
```

Реализация для этой записи пока не установлена.

<a id="sym-757204"></a>

## GfGetDisplayGamma

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/gamma.h, строка 63 · prototype

```
GF_API double GfGetDisplayGamma()
```

Реализация для этой записи пока не установлена.

<a id="sym-757205"></a>

## GfConvertLinearToDisplay

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/gamma.h, строка 67 · prototype

```
GF_API GfVec3f GfConvertLinearToDisplay(const GfVec3f & v)
```

Комментарий исходника

```
Given a vec, \p v, representing an energy-linear RGB(A) color, return a
vec of the same type converted to the system's display gamma.
```

<a id="sym-757206"></a>

## GfConvertLinearToDisplay

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/gamma.h, строка 68 · prototype

```
GF_API GfVec3d GfConvertLinearToDisplay(const GfVec3d & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-757207"></a>

## GfConvertLinearToDisplay

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/gamma.h, строка 69 · prototype

```
GF_API GfVec3h GfConvertLinearToDisplay(const GfVec3h & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-757208"></a>

## GfConvertLinearToDisplay

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/gamma.h, строка 70 · prototype

```
GF_API GfVec4f GfConvertLinearToDisplay(const GfVec4f & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-757209"></a>

## GfConvertLinearToDisplay

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/gamma.h, строка 71 · prototype

```
GF_API GfVec4d GfConvertLinearToDisplay(const GfVec4d & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-757210"></a>

## GfConvertLinearToDisplay

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/gamma.h, строка 72 · prototype

```
GF_API GfVec4h GfConvertLinearToDisplay(const GfVec4h & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-757211"></a>

## GfConvertLinearToDisplay

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/gamma.h, строка 73 · prototype

```
GF_API float GfConvertLinearToDisplay(const float & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-757212"></a>

## GfConvertLinearToDisplay

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/gamma.h, строка 74 · prototype

```
GF_API unsigned char GfConvertLinearToDisplay(const unsigned char & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-757213"></a>

## GfConvertDisplayToLinear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/gamma.h, строка 78 · prototype

```
GF_API GfVec3f GfConvertDisplayToLinear(const GfVec3f & v)
```

Комментарий исходника

```
Given a vec, \p v, representing an RGB(A) color in the system's display
gamma space, return an energy-linear vec of the same type.
```

<a id="sym-757214"></a>

## GfConvertDisplayToLinear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/gamma.h, строка 79 · prototype

```
GF_API GfVec3d GfConvertDisplayToLinear(const GfVec3d & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-757215"></a>

## GfConvertDisplayToLinear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/gamma.h, строка 80 · prototype

```
GF_API GfVec3h GfConvertDisplayToLinear(const GfVec3h & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-757216"></a>

## GfConvertDisplayToLinear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/gamma.h, строка 81 · prototype

```
GF_API GfVec4f GfConvertDisplayToLinear(const GfVec4f & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-757217"></a>

## GfConvertDisplayToLinear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/gamma.h, строка 82 · prototype

```
GF_API GfVec4d GfConvertDisplayToLinear(const GfVec4d & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-757218"></a>

## GfConvertDisplayToLinear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/gamma.h, строка 83 · prototype

```
GF_API GfVec4h GfConvertDisplayToLinear(const GfVec4h & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-757219"></a>

## GfConvertDisplayToLinear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/gamma.h, строка 84 · prototype

```
GF_API float GfConvertDisplayToLinear(const float & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-757220"></a>

## GfConvertDisplayToLinear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/gamma.h, строка 85 · prototype

```
GF_API unsigned char GfConvertDisplayToLinear(const unsigned char & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-757221"></a>

## pxr_half::hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/half.h, строка 30 · function

```
std::size_t pxr_half::hash_value(const half h)
```

Возвращает результат h.bits без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает h.bits()
```

<a id="sym-757222"></a>

## pxr_half::hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/half.h, строка 32 · prototype

```
std::size_t pxr_half::hash_value(float)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-757223"></a>

## GfGetHomogenized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/homogeneous.h, строка 27 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE GF_API GfVec4f GfGetHomogenized(const GfVec4f & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-757224"></a>

## GfHomogeneousCross

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/homogeneous.h, строка 34 · prototype

```
GF_API GfVec4f GfHomogeneousCross(const GfVec4f & a,const GfVec4f & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-757225"></a>

## GfGetHomogenized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/homogeneous.h, строка 37 · prototype

```
GF_API GfVec4d GfGetHomogenized(const GfVec4d & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-757226"></a>

## GfHomogeneousCross

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/homogeneous.h, строка 44 · prototype

```
GF_API GfVec4d GfHomogeneousCross(const GfVec4d & a,const GfVec4d & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-757227"></a>

## GfProject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/homogeneous.h, строка 48 · function

```
GfVec3f GfProject(const GfVec4f & v)
```

AST · строки 48–51

```
49 Объявляет — float inv = (v[3] != 0.0f) ? 1.0f/v[3] : 1.0f;
50 Возвращает GfVec3f(inv * v[0], inv * v[1], inv * v[2])
```

<a id="sym-757228"></a>

## GfProject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/homogeneous.h, строка 55 · function

```
GfVec3d GfProject(const GfVec4d & v)
```

AST · строки 55–58

```
56 Объявляет — double inv = (v[3] != 0.0) ? 1.0/v[3] : 1.0;
57 Возвращает GfVec3d(inv * v[0], inv * v[1], inv * v[2])
```

<a id="sym-757229"></a>

## pxr_half::half::half

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 105 · prototype

```
pxr_half::half::half()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-757230"></a>

## pxr_half::half::half

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 106 · prototype

```
pxr_half::half::half(float f)
```

[Разбор связанной реализации](symbols-0758.md#sym-757269)

<a id="sym-757231"></a>

## pxr_half::half::~half

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 108 · prototype

```
pxr_half::half::~half()
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-757232"></a>

## pxr_half::half::half

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 109 · prototype

```
pxr_half::half::half(const half &)
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-757233"></a>

## pxr_half::half::half

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 110 · prototype

```
pxr_half::half::half(half &&)
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-757234"></a>

## pxr_half::half::operator float

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 116 · prototype

```
pxr_half::half::operator float() const
```

[Разбор связанной реализации](symbols-0758.md#sym-757270)

<a id="sym-757235"></a>

## pxr_half::half::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 123 · prototype

```
half pxr_half::half::operator -() const
```

[Разбор связанной реализации](symbols-0758.md#sym-757272)

<a id="sym-757236"></a>

## pxr_half::half::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 130 · prototype

```
half & pxr_half::half::operator =(const half & h)
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-757237"></a>

## pxr_half::half::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 131 · prototype

```
half & pxr_half::half::operator =(half && h)
```

Явное объявление · строки 131–131

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-757238"></a>

## pxr_half::half::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 132 · prototype

```
half & pxr_half::half::operator =(float f)
```

[Разбор связанной реализации](symbols-0758.md#sym-757273)

<a id="sym-757239"></a>

## pxr_half::half::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 134 · prototype

```
half & pxr_half::half::operator +=(half h)
```

[Разбор связанной реализации](symbols-0758.md#sym-757274)

<a id="sym-757240"></a>

## pxr_half::half::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 135 · prototype

```
half & pxr_half::half::operator +=(float f)
```

[Разбор связанной реализации](symbols-0758.md#sym-757275)

<a id="sym-757241"></a>

## pxr_half::half::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 137 · prototype

```
half & pxr_half::half::operator -=(half h)
```

[Разбор связанной реализации](symbols-0758.md#sym-757276)

<a id="sym-757242"></a>

## pxr_half::half::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 138 · prototype

```
half & pxr_half::half::operator -=(float f)
```

[Разбор связанной реализации](symbols-0758.md#sym-757277)

<a id="sym-757243"></a>

## pxr_half::half::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 140 · prototype

```
half & pxr_half::half::operator *=(half h)
```

[Разбор связанной реализации](symbols-0758.md#sym-757278)

<a id="sym-757244"></a>

## pxr_half::half::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 141 · prototype

```
half & pxr_half::half::operator *=(float f)
```

[Разбор связанной реализации](symbols-0758.md#sym-757279)

<a id="sym-757245"></a>

## pxr_half::half::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 143 · prototype

```
half & pxr_half::half::operator /=(half h)
```

[Разбор связанной реализации](symbols-0758.md#sym-757280)

<a id="sym-757246"></a>

## pxr_half::half::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 144 · prototype

```
half & pxr_half::half::operator /=(float f)
```

[Разбор связанной реализации](symbols-0758.md#sym-757281)

<a id="sym-757247"></a>

## pxr_half::half::round

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 153 · prototype

```
half pxr_half::half::round(unsigned int n) const
```

[Разбор связанной реализации](symbols-0758.md#sym-757271)

<a id="sym-757248"></a>

## pxr_half::half::isFinite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 177 · prototype

```
bool pxr_half::half::isFinite() const
```

[Разбор связанной реализации](symbols-0758.md#sym-757282)

<a id="sym-757249"></a>

## pxr_half::half::isNormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 178 · prototype

```
bool pxr_half::half::isNormalized() const
```

[Разбор связанной реализации](symbols-0758.md#sym-757283)

<a id="sym-757250"></a>

## pxr_half::half::isDenormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 179 · prototype

```
bool pxr_half::half::isDenormalized() const
```

[Разбор связанной реализации](symbols-0758.md#sym-757284)

<a id="sym-757251"></a>

## pxr_half::half::isZero

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 180 · prototype

```
bool pxr_half::half::isZero() const
```

[Разбор связанной реализации](symbols-0758.md#sym-757285)

<a id="sym-757252"></a>

## pxr_half::half::isNan

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 181 · prototype

```
bool pxr_half::half::isNan() const
```

[Разбор связанной реализации](symbols-0758.md#sym-757286)

<a id="sym-757253"></a>

## pxr_half::half::isInfinity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 182 · prototype

```
bool pxr_half::half::isInfinity() const
```

[Разбор связанной реализации](symbols-0758.md#sym-757287)

<a id="sym-757254"></a>

## pxr_half::half::isNegative

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 183 · prototype

```
bool pxr_half::half::isNegative() const
```

[Разбор связанной реализации](symbols-0758.md#sym-757288)

<a id="sym-757255"></a>

## pxr_half::half::posInf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 200 · prototype

```
half pxr_half::half::posInf()
```

[Разбор связанной реализации](symbols-0758.md#sym-757289)

<a id="sym-757256"></a>

## pxr_half::half::negInf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 201 · prototype

```
half pxr_half::half::negInf()
```

[Разбор связанной реализации](symbols-0758.md#sym-757290)

<a id="sym-757257"></a>

## pxr_half::half::qNan

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 202 · prototype

```
half pxr_half::half::qNan()
```

[Разбор связанной реализации](symbols-0758.md#sym-757291)

<a id="sym-757258"></a>

## pxr_half::half::sNan

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 203 · prototype

```
half pxr_half::half::sNan()
```

[Разбор связанной реализации](symbols-0758.md#sym-757292)

<a id="sym-757259"></a>

## pxr_half::half::bits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 210 · prototype

```
GF_API unsigned short pxr_half::half::bits() const
```

[Разбор связанной реализации](symbols-0758.md#sym-757293)

<a id="sym-757260"></a>

## pxr_half::half::setBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 211 · prototype

```
GF_API void pxr_half::half::setBits(unsigned short bits)
```

[Разбор связанной реализации](symbols-0758.md#sym-757294)

<a id="sym-757261"></a>

## pxr_half::half::convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 224 · prototype

```
GF_API short pxr_half::half::convert(int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-757262"></a>

## pxr_half::half::overflow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 225 · prototype

```
GF_API float pxr_half::half::overflow()
```

Реализация для этой записи пока не установлена.

<a id="sym-757263"></a>

## pxr_half::operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 239 · prototype

```
GF_API std::ostream & pxr_half::operator <<(std::ostream & os,half h)
```

Реализация для этой записи пока не установлена.

<a id="sym-757264"></a>

## pxr_half::operator >>

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 240 · prototype

```
GF_API std::istream & pxr_half::operator >>(std::istream & is,half & h)
```

Реализация для этой записи пока не установлена.

<a id="sym-757265"></a>

## pxr_half::printBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 247 · prototype

```
GF_API void pxr_half::printBits(std::ostream & os,half h)
```

Реализация для этой записи пока не установлена.

<a id="sym-757266"></a>

## pxr_half::printBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 248 · prototype

```
GF_API void pxr_half::printBits(std::ostream & os,float f)
```

Реализация для этой записи пока не установлена.

<a id="sym-757267"></a>

## pxr_half::printBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 249 · prototype

```
GF_API void pxr_half::printBits(char c[19],half h)
```

Реализация для этой записи пока не установлена.

<a id="sym-757268"></a>

## pxr_half::printBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 250 · prototype

```
GF_API void pxr_half::printBits(char c[35],float f)
```

Реализация для этой записи пока не установлена.

<a id="sym-757269"></a>

## pxr_half::half::half

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 435 · function

```
pxr_half::half::half(float f)
```

AST · строки 435–491

```
437 Объявляет — uif x;
439 Записывает в x.f значение f
441 Если (f == 0)
448   Записывает в _h значение (x.i >> 16)
450 Иначе
468   Объявляет — int e = (x.i >> 23) & 0x000001ff;
470   Записывает в e значение _eLut[e]
472   Если (e)
479     Объявляет — int m = x.i & 0x007fffff;
480     Записывает в _h значение e + ((m + 0x00000fff + ((m >> 13) & 1)) >> 13)
482   Иначе
488     Записывает в _h значение convert (x.i)
```

<a id="sym-757270"></a>

## pxr_half::half::operator float

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 499 · function

```
pxr_half::half::operator float() const
```

Границы Ctags · строки 499–502

```
501 Возвращает _toFloat[_h].f
```

<a id="sym-757271"></a>

## pxr_half::half::round

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 510 · function

```
half pxr_half::half::round(unsigned int n) const
```

AST · строки 510–561

```
516 Если (n >= 10)
517   Возвращает *this
524 Объявляет — unsigned short s = _h & 0x8000;
525 Объявляет — unsigned short e = _h & 0x7fff;
534 Обновляет e операцией >>= с 9 - n
535 Обновляет e операцией += с e & 1
536 Обновляет e операцией <<= с 9 - n
542 Если (e >= 0x7c00)
548   Записывает в e значение _h
549   Обновляет e операцией >>= с 10 - n
550   Обновляет e операцией <<= с 10 - n
557 Объявляет — half h;
558 Записывает в h._h значение s | e
560 Возвращает h
```

<a id="sym-757272"></a>

## pxr_half::half::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 569 · function

```
half pxr_half::half::operator -() const
```

AST · строки 569–574

```
571 Объявляет — half h;
572 Записывает в h._h значение _h ^ 0x8000
573 Возвращает h
```

<a id="sym-757273"></a>

## pxr_half::half::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 578 · function

```
half & pxr_half::half::operator =(float f)
```

AST · строки 578–582

```
580 Записывает в *this значение half (f)
581 Возвращает *this
```

<a id="sym-757274"></a>

## pxr_half::half::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 586 · function

```
half & pxr_half::half::operator +=(half h)
```

AST · строки 586–590

```
588 Записывает в *this значение half (float (*this) + float (h))
589 Возвращает *this
```

<a id="sym-757275"></a>

## pxr_half::half::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 594 · function

```
half & pxr_half::half::operator +=(float f)
```

AST · строки 594–598

```
596 Записывает в *this значение half (float (*this) + f)
597 Возвращает *this
```

<a id="sym-757276"></a>

## pxr_half::half::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 602 · function

```
half & pxr_half::half::operator -=(half h)
```

AST · строки 602–606

```
604 Записывает в *this значение half (float (*this) - float (h))
605 Возвращает *this
```

<a id="sym-757277"></a>

## pxr_half::half::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 610 · function

```
half & pxr_half::half::operator -=(float f)
```

AST · строки 610–614

```
612 Записывает в *this значение half (float (*this) - f)
613 Возвращает *this
```

<a id="sym-757278"></a>

## pxr_half::half::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 618 · function

```
half & pxr_half::half::operator *=(half h)
```

AST · строки 618–622

```
620 Записывает в *this значение half (float (*this) * float (h))
621 Возвращает *this
```

<a id="sym-757279"></a>

## pxr_half::half::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 626 · function

```
half & pxr_half::half::operator *=(float f)
```

AST · строки 626–630

```
628 Записывает в *this значение half (float (*this) * f)
629 Возвращает *this
```

<a id="sym-757280"></a>

## pxr_half::half::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 634 · function

```
half & pxr_half::half::operator /=(half h)
```

AST · строки 634–638

```
636 Записывает в *this значение half (float (*this) / float (h))
637 Возвращает *this
```

<a id="sym-757281"></a>

## pxr_half::half::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 642 · function

```
half & pxr_half::half::operator /=(float f)
```

AST · строки 642–646

```
644 Записывает в *this значение half (float (*this) / f)
645 Возвращает *this
```

<a id="sym-757282"></a>

## pxr_half::half::isFinite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 650 · function

```
bool pxr_half::half::isFinite() const
```

AST · строки 650–654

```
652 Объявляет — unsigned short e = (_h >> 10) & 0x001f;
653 Возвращает e < 31
```

<a id="sym-757283"></a>

## pxr_half::half::isNormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 658 · function

```
bool pxr_half::half::isNormalized() const
```

AST · строки 658–662

```
660 Объявляет — unsigned short e = (_h >> 10) & 0x001f;
661 Возвращает e > 0 && e < 31
```

<a id="sym-757284"></a>

## pxr_half::half::isDenormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 666 · function

```
bool pxr_half::half::isDenormalized() const
```

AST · строки 666–671

```
668 Объявляет — unsigned short e = (_h >> 10) & 0x001f;
669 Объявляет — unsigned short m = _h & 0x3ff;
670 Возвращает e == 0 && m != 0
```

<a id="sym-757285"></a>

## pxr_half::half::isZero

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 675 · function

```
bool pxr_half::half::isZero() const
```

AST · строки 675–678

```
677 Возвращает (_h & 0x7fff) == 0
```

<a id="sym-757286"></a>

## pxr_half::half::isNan

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 682 · function

```
bool pxr_half::half::isNan() const
```

AST · строки 682–687

```
684 Объявляет — unsigned short e = (_h >> 10) & 0x001f;
685 Объявляет — unsigned short m = _h & 0x3ff;
686 Возвращает e == 31 && m != 0
```

<a id="sym-757287"></a>

## pxr_half::half::isInfinity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 691 · function

```
bool pxr_half::half::isInfinity() const
```

AST · строки 691–696

```
693 Объявляет — unsigned short e = (_h >> 10) & 0x001f;
694 Объявляет — unsigned short m = _h & 0x3ff;
695 Возвращает e == 31 && m == 0
```

<a id="sym-757288"></a>

## pxr_half::half::isNegative

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 700 · function

```
bool pxr_half::half::isNegative() const
```

AST · строки 700–703

```
702 Возвращает (_h & 0x8000) != 0
```

<a id="sym-757289"></a>

## pxr_half::half::posInf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 707 · function

```
half pxr_half::half::posInf()
```

AST · строки 707–712

```
709 Объявляет — half h;
710 Записывает в h._h значение 0x7c00
711 Возвращает h
```

<a id="sym-757290"></a>

## pxr_half::half::negInf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 716 · function

```
half pxr_half::half::negInf()
```

AST · строки 716–721

```
718 Объявляет — half h;
719 Записывает в h._h значение 0xfc00
720 Возвращает h
```

<a id="sym-757291"></a>

## pxr_half::half::qNan

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 725 · function

```
half pxr_half::half::qNan()
```

AST · строки 725–730

```
727 Объявляет — half h;
728 Записывает в h._h значение 0x7fff
729 Возвращает h
```

<a id="sym-757292"></a>

## pxr_half::half::sNan

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 734 · function

```
half pxr_half::half::sNan()
```

AST · строки 734–739

```
736 Объявляет — half h;
737 Записывает в h._h значение 0x7dff
738 Возвращает h
```

<a id="sym-757293"></a>

## pxr_half::half::bits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 743 · function

```
unsigned short pxr_half::half::bits() const
```

AST · строки 743–746

```
745 Возвращает _h
```

<a id="sym-757294"></a>

## pxr_half::half::setBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_half.h, строка 750 · function

```
void pxr_half::half::setBits(unsigned short bits)
```

Выполняет присваивание _h из bits. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 750–753

```
752 Записывает в _h значение bits
```

<a id="sym-757295"></a>

## std::numeric_limits::min

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_halfLimits.h, строка 66 · function

```
half std::numeric_limits::min()
```

AST · строки 66–66

```
66 Возвращает PXR_HALF_NRM_MIN
```

<a id="sym-757296"></a>

## std::numeric_limits::max

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_halfLimits.h, строка 67 · function

```
half std::numeric_limits::max()
```

AST · строки 67–67

```
67 Возвращает PXR_HALF_MAX
```

<a id="sym-757297"></a>

## std::numeric_limits::epsilon

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_halfLimits.h, строка 75 · function

```
half std::numeric_limits::epsilon()
```

AST · строки 75–75

```
75 Возвращает PXR_HALF_EPSILON
```

<a id="sym-757298"></a>

## std::numeric_limits::round_error

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_halfLimits.h, строка 76 · function

```
half std::numeric_limits::round_error()
```

AST · строки 76–76

```
76 Возвращает PXR_HALF_EPSILON / 2
```

<a id="sym-757299"></a>

## std::numeric_limits::infinity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_halfLimits.h, строка 88 · function

```
half std::numeric_limits::infinity()
```

Возвращает результат half::posInf без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает half::posInf()
```

<a id="sym-757300"></a>

## std::numeric_limits::quiet_NaN

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_halfLimits.h, строка 89 · function

```
half std::numeric_limits::quiet_NaN()
```

Возвращает результат half::qNan без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает half::qNan()
```

<a id="sym-757301"></a>

## std::numeric_limits::signaling_NaN

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_halfLimits.h, строка 90 · function

```
half std::numeric_limits::signaling_NaN()
```

Возвращает результат half::sNan без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает half::sNan()
```

<a id="sym-757302"></a>

## std::numeric_limits::denorm_min

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_halfLimits.h, строка 91 · function

```
half std::numeric_limits::denorm_min()
```

AST · строки 91–91

```
91 Возвращает PXR_HALF_MIN
```

<a id="sym-757303"></a>

## std::numeric_limits::lowest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/ilmbase_halfLimits.h, строка 105 · function

```
half std::numeric_limits::lowest()
```

AST · строки 105–105

```
105 Возвращает -PXR_HALF_MAX
```

<a id="sym-757304"></a>

## GfInterval::GfInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 39 · function

```
GfInterval::GfInterval()
```

AST · строки 39–42

```
39 Инициализирует — : _min(0.0, false), _max(0.0, false)
42 Пустое тело функции.
```

<a id="sym-757305"></a>

## GfInterval::GfInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 45 · function

```
GfInterval::GfInterval(double val)
```

AST · строки 45–48

```
45 Инициализирует — : _min(val, true), _max(val, true)
48 Пустое тело функции.
```

<a id="sym-757306"></a>

## GfInterval::GfInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 51 · function

```
GfInterval::GfInterval(double min,double max,bool minClosed=true,bool maxClosed=true)
```

AST · строки 51–55

```
52 Инициализирует — : _min(min, minClosed), _max(max, maxClosed)
55 Пустое тело функции.
```

<a id="sym-757307"></a>

## GfInterval::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 60 · function

```
bool GfInterval::operator ==(const GfInterval & rhs) const
```

AST · строки 60–62

```
61 Возвращает _min == rhs._min && _max == rhs._max
```

<a id="sym-757308"></a>

## GfInterval::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 65 · function

```
bool GfInterval::operator !=(const GfInterval & rhs) const
```

AST · строки 65–67

```
66 Возвращает !(*this == rhs)
```

<a id="sym-757309"></a>

## GfInterval::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 70 · function

```
bool GfInterval::operator <(const GfInterval & rhs) const
```

AST · строки 70–81

```
72 Если (_min != rhs._min)
73   Возвращает _min < rhs._min
76 Если (_max != rhs._max)
77   Возвращает _max < rhs._max
80 Возвращает false
```

<a id="sym-757310"></a>

## GfInterval::Hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 85 · function

```
size_t GfInterval::Hash() const
```

Возвращает результат hash_value с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает hash_value(*this)
```

<a id="sym-757311"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 87 · function

```
size_t hash_value(GfInterval const & i)
```

Возвращает результат TfHash::Combine с аргументами i._min, i._max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–89

```
88 Возвращает TfHash::Combine(i._min, i._max)
```

<a id="sym-757312"></a>

## GfInterval::GetMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 92 · function

```
double GfInterval::GetMin() const
```

AST · строки 92–92

```
92 Возвращает _min.value
```

<a id="sym-757313"></a>

## GfInterval::GetMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 95 · function

```
double GfInterval::GetMax() const
```

AST · строки 95–95

```
95 Возвращает _max.value
```

<a id="sym-757314"></a>

## GfInterval::SetMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 98 · function

```
void GfInterval::SetMin(double v)
```

AST · строки 98–100

```
99 Записывает в _min значение _Bound(v, _min.closed)
```

<a id="sym-757315"></a>

## GfInterval::SetMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 103 · function

```
void GfInterval::SetMin(double v,bool minClosed)
```

AST · строки 103–105

```
104 Записывает в _min значение _Bound(v, minClosed)
```

<a id="sym-757316"></a>

## GfInterval::SetMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 108 · function

```
void GfInterval::SetMax(double v)
```

AST · строки 108–110

```
109 Записывает в _max значение _Bound(v, _max.closed)
```

<a id="sym-757317"></a>

## GfInterval::SetMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 113 · function

```
void GfInterval::SetMax(double v,bool maxClosed)
```

AST · строки 113–115

```
114 Записывает в _max значение _Bound(v, maxClosed)
```

<a id="sym-757318"></a>

## GfInterval::IsMinClosed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 118 · function

```
bool GfInterval::IsMinClosed() const
```

AST · строки 118–118

```
118 Возвращает _min.closed
```

<a id="sym-757319"></a>

## GfInterval::IsMaxClosed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 121 · function

```
bool GfInterval::IsMaxClosed() const
```

AST · строки 121–121

```
121 Возвращает _max.closed
```

<a id="sym-757320"></a>

## GfInterval::IsMinOpen

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 124 · function

```
bool GfInterval::IsMinOpen() const
```

Возвращает результат применения оператора ! к _min.closed.

AST · строки 124–124

```
124 Возвращает ! _min.closed
```

<a id="sym-757321"></a>

## GfInterval::IsMaxOpen

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 127 · function

```
bool GfInterval::IsMaxOpen() const
```

Возвращает результат применения оператора ! к _max.closed.

AST · строки 127–127

```
127 Возвращает ! _max.closed
```

<a id="sym-757322"></a>

## GfInterval::IsMaxFinite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 130 · function

```
bool GfInterval::IsMaxFinite() const
```

AST · строки 130–133

```
131 Возвращает (_max.value != -std::numeric_limits<double>::infinity() && _max.value != std::numeric_limits<double>::infinity())
```

<a id="sym-757323"></a>

## GfInterval::IsMinFinite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 136 · function

```
bool GfInterval::IsMinFinite() const
```

AST · строки 136–139

```
137 Возвращает (_min.value != -std::numeric_limits<double>::infinity() && _min.value != std::numeric_limits<double>::infinity())
```

<a id="sym-757324"></a>

## GfInterval::IsFinite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 142 · function

```
bool GfInterval::IsFinite() const
```

AST · строки 142–144

```
143 Возвращает IsMaxFinite() && IsMinFinite()
```

<a id="sym-757325"></a>

## GfInterval::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 147 · function

```
bool GfInterval::IsEmpty() const
```

AST · строки 147–151

```
148 Возвращает (_min.value > _max.value) || ((_min.value == _max.value) && (! _min.closed || !_max.closed))
```

<a id="sym-757326"></a>

## GfInterval::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 155 · function

```
double GfInterval::GetSize() const
```

Возвращает результат GfMax с аргументами  0.0, _max.value - _min.value . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–157

```
156 Возвращает GfMax( 0.0, _max.value - _min.value )
```

<a id="sym-757327"></a>

## GfInterval::Size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 160 · function

```
double GfInterval::Size() const
```

Возвращает результат GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает GetSize()
```

<a id="sym-757328"></a>

## GfInterval::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 164 · function

```
bool GfInterval::Contains(double d) const
```

AST · строки 164–167

```
165 Возвращает ((d > _min.value) || (d == _min.value && _min.closed)) && ((d < _max.value) || (d == _max.value && _max.closed))
```

<a id="sym-757329"></a>

## GfInterval::In

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 170 · function

```
bool GfInterval::In(double d) const
```

Возвращает результат Contains с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает Contains(d)
```

<a id="sym-757330"></a>

## GfInterval::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 175 · function

```
bool GfInterval::Contains(const GfInterval & i) const
```

AST · строки 175–177

```
176 Возвращает (*this & i) == i
```

<a id="sym-757331"></a>

## GfInterval::Intersects

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 180 · function

```
bool GfInterval::Intersects(const GfInterval & i) const
```

AST · строки 180–182

```
181 Возвращает !(*this & i).IsEmpty()
```

<a id="sym-757332"></a>

## GfInterval::operator &=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 188 · function

```
GfInterval & GfInterval::operator &=(const GfInterval & rhs)
```

Границы Ctags · строки 188–208

```
189 Если (IsEmpty())
191 Иначе
191   Если (rhs.IsEmpty())
193     Записывает в *this значение GfInterval()
194   Иначе
196     Если (_min.value < rhs._min.value)
197       Записывает в _min значение rhs._min
198     Иначе
198       Если (_min.value == rhs._min.value)
199         Обновляет _min.closed операцией &= с rhs._min.closed
202     Если (_max.value > rhs._max.value)
203       Записывает в _max значение rhs._max
204     Иначе
204       Если (_max.value == rhs._max.value)
205         Обновляет _max.closed операцией &= с rhs._max.closed
207 Возвращает *this
```

<a id="sym-757333"></a>

## GfInterval::operator |=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 211 · function

```
GfInterval & GfInterval::operator |=(const GfInterval & rhs)
```

Границы Ctags · строки 211–230

```
212 Если (IsEmpty())
213   Записывает в *this значение rhs
214 Иначе
214   Если (rhs.IsEmpty())
216   Иначе
218     Если (_min.value > rhs._min.value)
219       Записывает в _min значение rhs._min
220     Иначе
220       Если (_min.value == rhs._min.value)
221         Обновляет _min.closed операцией |= с rhs._min.closed
224     Если (_max.value < rhs._max.value)
225       Записывает в _max значение rhs._max
226     Иначе
226       Если (_max.value == rhs._max.value)
227         Обновляет _max.closed операцией |= с rhs._max.closed
229 Возвращает *this
```

<a id="sym-757334"></a>

## GfInterval::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 233 · function

```
GfInterval & GfInterval::operator +=(const GfInterval & rhs)
```

Границы Ctags · строки 233–241

```
234 Если (!rhs.IsEmpty())
235   Обновляет _min.value операцией += с rhs._min.value
236   Обновляет _max.value операцией += с rhs._max.value
237   Обновляет _min.closed операцией &= с rhs._min.closed
238   Обновляет _max.closed операцией &= с rhs._max.closed
240 Возвращает *this
```

<a id="sym-757335"></a>

## GfInterval::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 244 · function

```
GfInterval & GfInterval::operator -=(const GfInterval & rhs)
```

Границы Ctags · строки 244–246

```
245 Возвращает *this += -rhs
```

<a id="sym-757336"></a>

## GfInterval::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 249 · function

```
GfInterval GfInterval::operator -() const
```

Возвращает результат GfInterval с аргументами -_max.value, -_min.value, _max.closed, _min.closed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–251

```
250 Возвращает GfInterval(-_max.value, -_min.value, _max.closed, _min.closed)
```

<a id="sym-757337"></a>

## GfInterval::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 254 · function

```
GfInterval & GfInterval::operator *=(const GfInterval & rhs)
```

Границы Ctags · строки 254–262

```
255 Объявляет — const _Bound a = _min * rhs._min;
256 Объявляет — const _Bound b = _min * rhs._max;
257 Объявляет — const _Bound c = _max * rhs._min;
258 Объявляет — const _Bound d = _max * rhs._max;
259 Записывает в _max значение _Max( _Max(a,b), _Max(c,d) )
260 Записывает в _min значение _Min( _Min(a,b), _Min(c,d) )
261 Возвращает *this
```

<a id="sym-757338"></a>

## GfInterval::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 265 · function

```
bool GfInterval::operator >(const GfInterval & rhs)
```

AST · строки 265–268

```
267 Возвращает rhs < *this
```

<a id="sym-757339"></a>

## GfInterval::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 271 · function

```
bool GfInterval::operator <=(const GfInterval & rhs)
```

AST · строки 271–274

```
273 Возвращает !(rhs < *this)
```

<a id="sym-757340"></a>

## GfInterval::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 277 · function

```
bool GfInterval::operator >=(const GfInterval & rhs)
```

AST · строки 277–280

```
279 Возвращает !(*this < rhs)
```

<a id="sym-757341"></a>

## GfInterval::operator |

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 283 · function

```
GfInterval GfInterval::operator |(const GfInterval & rhs) const
```

AST · строки 283–288

```
285 Объявляет — GfInterval tmp(*this);
286 Обновляет tmp операцией |= с rhs
287 Возвращает tmp
```

<a id="sym-757342"></a>

## GfInterval::operator &

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 291 · function

```
GfInterval GfInterval::operator &(const GfInterval & rhs) const
```

AST · строки 291–296

```
293 Объявляет — GfInterval tmp(*this);
294 Обновляет tmp операцией &= с rhs
295 Возвращает tmp
```

<a id="sym-757343"></a>

## GfInterval::operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 299 · function

```
GfInterval GfInterval::operator +(const GfInterval & rhs) const
```

AST · строки 299–304

```
301 Объявляет — GfInterval tmp(*this);
302 Обновляет tmp операцией += с rhs
303 Возвращает tmp
```

<a id="sym-757344"></a>

## GfInterval::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 307 · function

```
GfInterval GfInterval::operator -(const GfInterval & rhs) const
```

AST · строки 307–312

```
309 Объявляет — GfInterval tmp(*this);
310 Обновляет tmp операцией -= с rhs
311 Возвращает tmp
```

<a id="sym-757345"></a>

## GfInterval::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 315 · function

```
GfInterval GfInterval::operator *(const GfInterval & rhs) const
```

AST · строки 315–320

```
317 Объявляет — GfInterval tmp(*this);
318 Обновляет tmp операцией *= с rhs
319 Возвращает tmp
```

<a id="sym-757346"></a>

## GfInterval::GetFullInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 325 · function

```
GfInterval GfInterval::GetFullInterval()
```

AST · строки 325–329

```
326 Возвращает GfInterval( -std::numeric_limits<double>::infinity(), std::numeric_limits<double>::infinity(), false, false )
```

<a id="sym-757347"></a>

## GfInterval::_Bound::_Bound

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 340 · function

```
GfInterval::_Bound::_Bound(double val,bool isClosed)
```

AST · строки 340–350

```
340 Инициализирует — : value(val), closed(isClosed)
346 Если (value == -std::numeric_limits<double>::infinity() || value == std::numeric_limits<double>::infinity())
348   Записывает в closed значение false
```

<a id="sym-757348"></a>

## GfInterval::_Bound::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 352 · function

```
bool GfInterval::_Bound::operator ==(const _Bound & rhs) const
```

AST · строки 352–354

```
353 Возвращает value == rhs.value && closed == rhs.closed
```

<a id="sym-757349"></a>

## GfInterval::_Bound::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 356 · function

```
bool GfInterval::_Bound::operator !=(const _Bound & rhs) const
```

AST · строки 356–358

```
357 Возвращает !(*this == rhs)
```

<a id="sym-757350"></a>

## GfInterval::_Bound::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 360 · function

```
bool GfInterval::_Bound::operator <(const _Bound & rhs) const
```

AST · строки 360–362

```
361 Возвращает value < rhs.value || (value == rhs.value && closed && !rhs.closed)
```

<a id="sym-757351"></a>

## GfInterval::_Bound::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 364 · function

```
_Bound & GfInterval::_Bound::operator =(const _Bound & rhs)
```

Границы Ctags · строки 364–368

```
365 Записывает в value значение rhs.value
366 Записывает в closed значение rhs.closed
367 Возвращает *this
```

<a id="sym-757352"></a>

## GfInterval::_Bound::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 369 · function

```
_Bound GfInterval::_Bound::operator *(const _Bound & rhs) const
```

Возвращает результат _Bound с аргументами  value * rhs.value, closed & rhs.closed . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–371

```
370 Возвращает _Bound( value * rhs.value, closed & rhs.closed )
```

<a id="sym-757353"></a>

## GfInterval::hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 372 · function

```
size_t GfInterval::hash_value(const _Bound & b)
```

Возвращает результат TfHash::Combine с аргументами b.value, b.closed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–374

```
373 Возвращает TfHash::Combine(b.value, b.closed)
```

<a id="sym-757354"></a>

## GfInterval::_Min

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 379 · function

```
const _Bound & GfInterval::_Min(const _Bound & a,const _Bound & b)
```

AST · строки 379–383

```
380 Возвращает (a.value < b.value || ((a.value == b.value) && a.closed && !b.closed)) ? a : b
```

<a id="sym-757355"></a>

## GfInterval::_Max

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 387 · function

```
const _Bound & GfInterval::_Max(const _Bound & a,const _Bound & b)
```

AST · строки 387–391

```
388 Возвращает (a.value < b.value || ((a.value == b.value) && !a.closed && b.closed)) ? b : a
```

<a id="sym-757356"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/interval.h, строка 399 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,const GfInterval &)
```

Комментарий исходника

```
Output a GfInterval using the format (x, y).
\ingroup group_gf_DebuggingOutput
```

<a id="sym-757357"></a>

## GfLine::GfLine

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/line.h, строка 37 · function

```
GfLine::GfLine()
```

AST · строки 37–38

```
37 Пустое тело функции.
```

<a id="sym-757358"></a>

## GfLine::GfLine

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/line.h, строка 41 · function

```
GfLine::GfLine(const GfVec3d & p0,const GfVec3d & dir)
```

Передаёт управление Set с аргументами  p0, dir . Сам вызов записан как отдельная инструкция.

AST · строки 41–43

```
42 Вызывает Set( p0, dir )
```

<a id="sym-757359"></a>

## GfLine::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/line.h, строка 45 · function

```
double GfLine::Set(const GfVec3d & p0,const GfVec3d & dir)
```

AST · строки 45–49

```
46 Записывает в _p0 значение p0
47 Записывает в _dir значение dir
48 Возвращает _dir.Normalize()
```

<a id="sym-757360"></a>

## GfLine::GetPoint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/line.h, строка 53 · function

```
GfVec3d GfLine::GetPoint(double t) const
```

AST · строки 53–53

```
53 Возвращает _p0 + _dir * t
```

<a id="sym-757361"></a>

## GfLine::GetDirection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/line.h, строка 56 · function

```
const GfVec3d & GfLine::GetDirection() const
```

Границы Ctags · строки 56–56

```
56 Возвращает _dir
```

<a id="sym-757362"></a>

## GfLine::FindClosestPoint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/line.h, строка 62 · prototype

```
GF_API GfVec3d GfLine::FindClosestPoint(const GfVec3d & point,double * t=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757363"></a>

## GfLine::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/line.h, строка 66 · function

```
bool GfLine::operator ==(const GfLine & l) const
```

AST · строки 66–68

```
67 Возвращает _p0 == l._p0 && _dir == l._dir
```

<a id="sym-757364"></a>

## GfLine::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/line.h, строка 72 · function

```
bool GfLine::operator !=(const GfLine & r) const
```

AST · строки 72–74

```
73 Возвращает ! (*this == r)
```

<a id="sym-757365"></a>

## GfFindClosestPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/line.h, строка 96 · prototype

```
GF_API bool GfFindClosestPoints(const GfLine & l1,const GfLine & l2,GfVec3d * p1=nullptr,GfVec3d * p2=nullptr,double * t1=nullptr,double * t2=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-757366"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/line.h, строка 102 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,const GfLine &)
```

Комментарий исходника

```
Output a GfLine.
\ingroup group_gf_DebuggingOutput
```

<a id="sym-757367"></a>

## GfLine2d::GfLine2d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/line2d.h, строка 37 · function

```
GfLine2d::GfLine2d()
```

AST · строки 37–38

```
37 Пустое тело функции.
```

<a id="sym-757368"></a>

## GfLine2d::GfLine2d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/line2d.h, строка 41 · function

```
GfLine2d::GfLine2d(const GfVec2d & p0,const GfVec2d & dir)
```

Передаёт управление Set с аргументами  p0, dir . Сам вызов записан как отдельная инструкция.

AST · строки 41–43

```
42 Вызывает Set( p0, dir )
```

<a id="sym-757369"></a>

## GfLine2d::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/line2d.h, строка 45 · function

```
double GfLine2d::Set(const GfVec2d & p0,const GfVec2d & dir)
```

AST · строки 45–49

```
46 Записывает в _p0 значение p0
47 Записывает в _dir значение dir
48 Возвращает _dir.Normalize()
```

<a id="sym-757370"></a>

## GfLine2d::GetPoint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/line2d.h, строка 53 · function

```
GfVec2d GfLine2d::GetPoint(double t) const
```

AST · строки 53–53

```
53 Возвращает _p0 + _dir * t
```

<a id="sym-757371"></a>

## GfLine2d::GetDirection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/line2d.h, строка 56 · function

```
const GfVec2d & GfLine2d::GetDirection() const
```

Границы Ctags · строки 56–56

```
56 Возвращает _dir
```

<a id="sym-757372"></a>

## GfLine2d::FindClosestPoint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/line2d.h, строка 62 · prototype

```
GF_API GfVec2d GfLine2d::FindClosestPoint(const GfVec2d & point,double * t=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757373"></a>

## GfLine2d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/line2d.h, строка 66 · function

```
bool GfLine2d::operator ==(const GfLine2d & l) const
```

AST · строки 66–68

```
67 Возвращает _p0 == l._p0 && _dir == l._dir
```

<a id="sym-757374"></a>

## GfLine2d::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/line2d.h, строка 72 · function

```
bool GfLine2d::operator !=(const GfLine2d & r) const
```

AST · строки 72–74

```
73 Возвращает ! (*this == r)
```

<a id="sym-757375"></a>

## GfFindClosestPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/line2d.h, строка 97 · prototype

```
GF_API bool GfFindClosestPoints(const GfLine2d & l1,const GfLine2d & l2,GfVec2d * p1=nullptr,GfVec2d * p2=nullptr,double * t1=nullptr,double * t2=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-757376"></a>

## GfLineSeg::GfLineSeg

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/lineSeg.h, строка 35 · function

```
GfLineSeg::GfLineSeg()
```

AST · строки 35–36

```
35 Пустое тело функции.
```

<a id="sym-757377"></a>

## GfLineSeg::GfLineSeg

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/lineSeg.h, строка 39 · function

```
GfLineSeg::GfLineSeg(const GfVec3d & p0,const GfVec3d & p1)
```

AST · строки 39–41

```
40 Записывает в _length значение _line.Set( p0, p1 - p0 )
```

<a id="sym-757378"></a>

## GfLineSeg::GetPoint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/lineSeg.h, строка 45 · function

```
GfVec3d GfLineSeg::GetPoint(double t) const
```

Возвращает результат _line.GetPoint с аргументами  t * _length . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает _line.GetPoint( t * _length )
```

<a id="sym-757379"></a>

## GfLineSeg::GetDirection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/lineSeg.h, строка 48 · function

```
const GfVec3d & GfLineSeg::GetDirection() const
```

Возвращает результат _line.GetDirection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 48–48

```
48 Возвращает _line.GetDirection()
```

<a id="sym-757380"></a>

## GfLineSeg::GetLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/lineSeg.h, строка 51 · function

```
double GfLineSeg::GetLength() const
```

AST · строки 51–51

```
51 Возвращает _length
```

<a id="sym-757381"></a>

## GfLineSeg::FindClosestPoint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/lineSeg.h, строка 57 · prototype

```
GF_API GfVec3d GfLineSeg::FindClosestPoint(const GfVec3d & point,double * t=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757382"></a>

## GfLineSeg::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/lineSeg.h, строка 61 · function

```
bool GfLineSeg::operator ==(const GfLineSeg & l) const
```

AST · строки 61–63

```
62 Возвращает (_line == l._line && _length == l._length)
```

<a id="sym-757383"></a>

## GfLineSeg::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/lineSeg.h, строка 68 · function

```
bool GfLineSeg::operator !=(const GfLineSeg & r) const
```

AST · строки 68–70

```
69 Возвращает ! (*this == r)
```

<a id="sym-757384"></a>

## GfFindClosestPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/lineSeg.h, строка 96 · prototype

```
GF_API bool GfFindClosestPoints(const GfLine & line,const GfLineSeg & seg,GfVec3d * p1=nullptr,GfVec3d * p2=nullptr,double * t1=nullptr,double * t2=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-757385"></a>

## GfFindClosestPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/lineSeg.h, строка 108 · prototype

```
GF_API bool GfFindClosestPoints(const GfLineSeg & seg1,const GfLineSeg & seg2,GfVec3d * p1=nullptr,GfVec3d * p2=nullptr,double * t1=nullptr,double * t2=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-757386"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/lineSeg.h, строка 114 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,const GfLineSeg &)
```

Комментарий исходника

```
Output a GfLineSeg.
\ingroup group_gf_DebuggingOutput
```

<a id="sym-757387"></a>

## GfLineSeg2d::GfLineSeg2d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/lineSeg2d.h, строка 34 · function

```
GfLineSeg2d::GfLineSeg2d()
```

AST · строки 34–35

```
34 Пустое тело функции.
```

<a id="sym-757388"></a>

## GfLineSeg2d::GfLineSeg2d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/lineSeg2d.h, строка 38 · function

```
GfLineSeg2d::GfLineSeg2d(const GfVec2d & p0,const GfVec2d & p1)
```

AST · строки 38–40

```
39 Записывает в _length значение _line.Set( p0, p1 - p0 )
```

<a id="sym-757389"></a>

## GfLineSeg2d::GetPoint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/lineSeg2d.h, строка 44 · function

```
GfVec2d GfLineSeg2d::GetPoint(double t) const
```

Возвращает результат _line.GetPoint с аргументами  t * _length . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает _line.GetPoint( t * _length )
```

<a id="sym-757390"></a>

## GfLineSeg2d::GetDirection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/lineSeg2d.h, строка 47 · function

```
const GfVec2d & GfLineSeg2d::GetDirection() const
```

Возвращает результат _line.GetDirection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 47–47

```
47 Возвращает _line.GetDirection()
```

<a id="sym-757391"></a>

## GfLineSeg2d::GetLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/lineSeg2d.h, строка 50 · function

```
double GfLineSeg2d::GetLength() const
```

AST · строки 50–50

```
50 Возвращает _length
```

<a id="sym-757392"></a>

## GfLineSeg2d::FindClosestPoint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/lineSeg2d.h, строка 56 · prototype

```
GF_API GfVec2d GfLineSeg2d::FindClosestPoint(const GfVec2d & point,double * t=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757393"></a>

## GfLineSeg2d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/lineSeg2d.h, строка 60 · function

```
bool GfLineSeg2d::operator ==(const GfLineSeg2d & l) const
```

AST · строки 60–62

```
61 Возвращает (_line == l._line && _length == l._length)
```

<a id="sym-757394"></a>

## GfLineSeg2d::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/lineSeg2d.h, строка 67 · function

```
bool GfLineSeg2d::operator !=(const GfLineSeg2d & r) const
```

AST · строки 67–69

```
68 Возвращает ! (*this == r)
```

<a id="sym-757395"></a>

## GfFindClosestPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/lineSeg2d.h, строка 95 · prototype

```
GF_API bool GfFindClosestPoints(const GfLine2d & line,const GfLineSeg2d & seg,GfVec2d * p1=nullptr,GfVec2d * p2=nullptr,double * t1=nullptr,double * t2=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-757396"></a>

## GfFindClosestPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/lineSeg2d.h, строка 108 · prototype

```
GF_API bool GfFindClosestPoints(const GfLineSeg2d & seg1,const GfLineSeg2d & seg2,GfVec2d * p1=nullptr,GfVec2d * p2=nullptr,double * t1=nullptr,double * t2=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-757397"></a>

## GfIsClose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 25 · function

```
PXR_NAMESPACE_OPEN_SCOPE bool GfIsClose(double a,double b,double epsilon)
```

AST · строки 25–27

```
26 Возвращает fabs(a-b) < epsilon
```

<a id="sym-757398"></a>

## GfRadiansToDegrees

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 31 · function

```
double GfRadiansToDegrees(double radians)
```

AST · строки 31–33

```
32 Возвращает radians * (180.0 / M_PI)
```

<a id="sym-757399"></a>

## GfDegreesToRadians

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 37 · function

```
double GfDegreesToRadians(double degrees)
```

AST · строки 37–39

```
38 Возвращает degrees * (M_PI / 180.0)
```

<a id="sym-757400"></a>

## GfSmoothStep

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 49 · prototype

```
GF_API double GfSmoothStep(double min,double max,double val,double slope0=0.0,double slope1=0.0)
```

Реализация для этой записи пока не установлена.

<a id="sym-757401"></a>

## GfSmoothRamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 163 · prototype

```
GF_API double GfSmoothRamp(double tmin,double tmax,double t,double w0,double w1)
```

Реализация для этой записи пока не установлена.

<a id="sym-757402"></a>

## GfSqr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 169 · function

```
double GfSqr(const T & x)
```

AST · строки 169–171

```
170 Возвращает x * x
```

<a id="sym-757403"></a>

## GfSgn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 181 · function

```
T GfSgn(T v)
```

AST · строки 181–183

```
182 Возвращает (v < 0) ? -1 : ((v > 0) ? 1 : 0)
```

<a id="sym-757404"></a>

## GfSqrt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 187 · function

```
double GfSqrt(double f)
```

Возвращает результат std::sqrt с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–187

```
187 Возвращает std::sqrt(f)
```

<a id="sym-757405"></a>

## GfSqrt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 190 · function

```
float GfSqrt(float f)
```

Возвращает результат std::sqrt с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–190

```
190 Возвращает std::sqrt(f)
```

<a id="sym-757406"></a>

## GfExp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 194 · function

```
double GfExp(double f)
```

Возвращает результат std::exp с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–194

```
194 Возвращает std::exp(f)
```

<a id="sym-757407"></a>

## GfExp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 197 · function

```
float GfExp(float f)
```

Возвращает результат std::exp с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает std::exp(f)
```

<a id="sym-757408"></a>

## GfLog

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 201 · function

```
double GfLog(double f)
```

Возвращает результат std::log с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–201

```
201 Возвращает std::log(f)
```

<a id="sym-757409"></a>

## GfLog

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 204 · function

```
float GfLog(float f)
```

Возвращает результат std::log с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–204

```
204 Возвращает std::log(f)
```

<a id="sym-757410"></a>

## GfFloor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 208 · function

```
double GfFloor(double f)
```

Возвращает результат std::floor с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–208

```
208 Возвращает std::floor(f)
```

<a id="sym-757411"></a>

## GfFloor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 211 · function

```
float GfFloor(float f)
```

Возвращает результат std::floor с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–211

```
211 Возвращает std::floor(f)
```

<a id="sym-757412"></a>

## GfCeil

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 215 · function

```
double GfCeil(double f)
```

Возвращает результат std::ceil с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–215

```
215 Возвращает std::ceil(f)
```

<a id="sym-757413"></a>

## GfCeil

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 218 · function

```
float GfCeil(float f)
```

Возвращает результат std::ceil с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает std::ceil(f)
```

<a id="sym-757414"></a>

## GfAbs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 222 · function

```
double GfAbs(double f)
```

Возвращает результат std::fabs с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–222

```
222 Возвращает std::fabs(f)
```

<a id="sym-757415"></a>

## GfAbs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 225 · function

```
float GfAbs(float f)
```

Возвращает результат std::fabs с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–225

```
225 Возвращает std::fabs(f)
```

<a id="sym-757416"></a>

## GfRound

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 229 · function

```
double GfRound(double f)
```

Возвращает результат std::rint с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–229

```
229 Возвращает std::rint(f)
```

<a id="sym-757417"></a>

## GfRound

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 232 · function

```
float GfRound(float f)
```

Возвращает результат std::rint с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–232

```
232 Возвращает std::rint(f)
```

<a id="sym-757418"></a>

## GfPow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 236 · function

```
double GfPow(double f,double p)
```

Возвращает результат std::pow с аргументами f, p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–236

```
236 Возвращает std::pow(f, p)
```

<a id="sym-757419"></a>

## GfPow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 239 · function

```
float GfPow(float f,float p)
```

Возвращает результат std::pow с аргументами f, p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–239

```
239 Возвращает std::pow(f, p)
```

<a id="sym-757420"></a>

## GfSin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 243 · function

```
double GfSin(double v)
```

Возвращает результат std::sin с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–243

```
243 Возвращает std::sin(v)
```

<a id="sym-757421"></a>

## GfSin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 246 · function

```
float GfSin(float v)
```

Возвращает результат std::sin с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–246

```
246 Возвращает std::sin(v)
```

<a id="sym-757422"></a>

## GfCos

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 249 · function

```
double GfCos(double v)
```

Возвращает результат std::cos с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–249

```
249 Возвращает std::cos(v)
```

<a id="sym-757423"></a>

## GfCos

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 252 · function

```
float GfCos(float v)
```

Возвращает результат std::cos с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–252

```
252 Возвращает std::cos(v)
```

<a id="sym-757424"></a>

## GfSinCos

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 255 · function

```
void GfSinCos(double v,double * s,double * c)
```

Передаёт управление ArchSinCos с аргументами v, s, c. Сам вызов записан как отдельная инструкция.

AST · строки 255–255

```
255 Вызывает ArchSinCos(v, s, c)
```

<a id="sym-757425"></a>

## GfSinCos

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 258 · function

```
void GfSinCos(float v,float * s,float * c)
```

Передаёт управление ArchSinCosf с аргументами v, s, c. Сам вызов записан как отдельная инструкция.

AST · строки 258–258

```
258 Вызывает ArchSinCosf(v, s, c)
```

<a id="sym-757426"></a>

## GfClamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 263 · function

```
double GfClamp(double value,double min,double max)
```

AST · строки 263–267

```
264 Если (value < min)
264   Возвращает min
265 Если (value > max)
265   Возвращает max
266 Возвращает value
```

<a id="sym-757427"></a>

## GfClamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 271 · function

```
float GfClamp(float value,float min,float max)
```

AST · строки 271–275

```
272 Если (value < min)
272   Возвращает min
273 Если (value > max)
273   Возвращает max
274 Возвращает value
```

<a id="sym-757428"></a>

## GfMod

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 285 · prototype

```
GF_API double GfMod(double a,double b)
```

Реализация для этой записи пока не установлена.

<a id="sym-757429"></a>

## GfMod

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 289 · prototype

```
GF_API float GfMod(float a,float b)
```

Реализация для этой записи пока не установлена.

<a id="sym-757430"></a>

## GfLerp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 300 · function

```
T GfLerp(double alpha,const T & a,const T & b)
```

AST · строки 300–302

```
301 Возвращает (1-alpha)* a + alpha * b
```

<a id="sym-757431"></a>

## GfMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 307 · function

```
T GfMin(T a1,T a2)
```

AST · строки 307–309

```
308 Возвращает (a1 < a2 ? a1 : a2)
```

<a id="sym-757432"></a>

## GfMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 311 · function

```
T GfMin(T a1,T a2,T a3)
```

AST · строки 311–313

```
312 Возвращает GfMin(GfMin(a1, a2), a3)
```

<a id="sym-757433"></a>

## GfMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 315 · function

```
T GfMin(T a1,T a2,T a3,T a4)
```

AST · строки 315–317

```
316 Возвращает GfMin(GfMin(a1, a2, a3), a4)
```

<a id="sym-757434"></a>

## GfMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 319 · function

```
T GfMin(T a1,T a2,T a3,T a4,T a5)
```

AST · строки 319–321

```
320 Возвращает GfMin(GfMin(a1, a2, a3, a4), a5)
```

<a id="sym-757435"></a>

## GfMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 326 · function

```
T GfMax(T a1,T a2)
```

AST · строки 326–328

```
327 Возвращает (a1 < a2 ? a2 : a1)
```

<a id="sym-757436"></a>

## GfMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 330 · function

```
T GfMax(T a1,T a2,T a3)
```

AST · строки 330–332

```
331 Возвращает GfMax(GfMax(a1, a2), a3)
```

<a id="sym-757437"></a>

## GfMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 334 · function

```
T GfMax(T a1,T a2,T a3,T a4)
```

AST · строки 334–336

```
335 Возвращает GfMax(GfMax(a1, a2, a3), a4)
```

<a id="sym-757438"></a>

## GfMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 338 · function

```
T GfMax(T a1,T a2,T a3,T a4,T a5)
```

AST · строки 338–340

```
339 Возвращает GfMax(GfMax(a1, a2, a3, a4), a5)
```

<a id="sym-757439"></a>

## GfDot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 349 · function

```
decltype(std::declval<Left> ()* std::declval<Right> ()) GfDot(Left left,Right right)
```

AST · строки 349–351

```
350 Возвращает left * right
```

<a id="sym-757440"></a>

## GfCompMult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 360 · function

```
decltype(std::declval<Left> ()* std::declval<Right> ()) GfCompMult(Left left,Right right)
```

AST · строки 360–362

```
361 Возвращает left * right
```

<a id="sym-757441"></a>

## GfCompDiv

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/math.h, строка 371 · function

```
decltype(std::declval<Left> ()/std::declval<Right> ()) GfCompDiv(Left left,Right right)
```

AST · строки 371–373

```
372 Возвращает left / right
```

<a id="sym-757442"></a>

## GfMatrix2d::GfMatrix2d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 54 · prototype

```
GfMatrix2d::GfMatrix2d()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-757443"></a>

## GfMatrix2d::GfMatrix2d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 59 · function

```
GfMatrix2d::GfMatrix2d(double m00,double m01,double m10,double m11)
```

Передаёт управление Set с аргументами m00, m01, m10, m11. Сам вызов записан как отдельная инструкция.

AST · строки 59–63

```
61 Вызывает Set(m00, m01, m10, m11)
```

<a id="sym-757444"></a>

## GfMatrix2d::GfMatrix2d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 67 · function

```
GfMatrix2d::GfMatrix2d(const double m[2][2])
```

Передаёт управление Set с аргументами m. Сам вызов записан как отдельная инструкция.

AST · строки 67–69

```
68 Вызывает Set(m)
```

<a id="sym-757445"></a>

## GfMatrix2d::GfMatrix2d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 73 · function

```
GfMatrix2d::GfMatrix2d(double s)
```

Передаёт управление SetDiagonal с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 73–75

```
74 Вызывает SetDiagonal(s)
```

<a id="sym-757446"></a>

## GfMatrix2d::GfMatrix2d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 79 · function

```
GfMatrix2d::GfMatrix2d(int s)
```

Передаёт управление SetDiagonal с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 79–81

```
80 Вызывает SetDiagonal(s)
```

<a id="sym-757447"></a>

## GfMatrix2d::GfMatrix2d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 85 · function

```
GfMatrix2d::GfMatrix2d(const GfVec2d & v)
```

Передаёт управление SetDiagonal с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 85–87

```
86 Вызывает SetDiagonal(v)
```

<a id="sym-757448"></a>

## GfMatrix2d::GfMatrix2d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 96 · prototype

```
GF_API GfMatrix2d::GfMatrix2d(const std::vector<std::vector<double>> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-757449"></a>

## GfMatrix2d::GfMatrix2d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 105 · prototype

```
GF_API GfMatrix2d::GfMatrix2d(const std::vector<std::vector<float>> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-757450"></a>

## GfMatrix2d::GfMatrix2d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 109 · prototype

```
GF_API GfMatrix2d::GfMatrix2d(const class GfMatrix2f & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-757451"></a>

## GfMatrix2d::SetRow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 112 · function

```
void GfMatrix2d::SetRow(int i,const GfVec2d & v)
```

AST · строки 112–115

```
113 Записывает в _mtx[i][0] значение v[0]
114 Записывает в _mtx[i][1] значение v[1]
```

<a id="sym-757452"></a>

## GfMatrix2d::SetColumn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 118 · function

```
void GfMatrix2d::SetColumn(int i,const GfVec2d & v)
```

AST · строки 118–121

```
119 Записывает в _mtx[0][i] значение v[0]
120 Записывает в _mtx[1][i] значение v[1]
```

<a id="sym-757453"></a>

## GfMatrix2d::GetRow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 124 · function

```
GfVec2d GfMatrix2d::GetRow(int i) const
```

Возвращает результат GfVec2d с аргументами _mtx[i][0], _mtx[i][1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–126

```
125 Возвращает GfVec2d(_mtx[i][0], _mtx[i][1])
```

<a id="sym-757454"></a>

## GfMatrix2d::GetColumn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 129 · function

```
GfVec2d GfMatrix2d::GetColumn(int i) const
```

Возвращает результат GfVec2d с аргументами _mtx[0][i], _mtx[1][i]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–131

```
130 Возвращает GfVec2d(_mtx[0][i], _mtx[1][i])
```

<a id="sym-757455"></a>

## GfMatrix2d::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 136 · function

```
GfMatrix2d & GfMatrix2d::Set(double m00,double m01,double m10,double m11)
```

Границы Ctags · строки 136–141

```
138 Записывает в _mtx[0][0] значение m00
138 Записывает в _mtx[0][1] значение m01
139 Записывает в _mtx[1][0] значение m10
139 Записывает в _mtx[1][1] значение m11
140 Возвращает *this
```

<a id="sym-757456"></a>

## GfMatrix2d::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 145 · function

```
GfMatrix2d & GfMatrix2d::Set(const double m[2][2])
```

Границы Ctags · строки 145–151

```
146 Записывает в _mtx[0][0] значение m[0][0]
147 Записывает в _mtx[0][1] значение m[0][1]
148 Записывает в _mtx[1][0] значение m[1][0]
149 Записывает в _mtx[1][1] значение m[1][1]
150 Возвращает *this
```

<a id="sym-757457"></a>

## GfMatrix2d::SetIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 154 · function

```
GfMatrix2d & GfMatrix2d::SetIdentity()
```

Возвращает результат SetDiagonal с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 154–156

```
155 Возвращает SetDiagonal(1)
```

<a id="sym-757458"></a>

## GfMatrix2d::SetZero

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 159 · function

```
GfMatrix2d & GfMatrix2d::SetZero()
```

Возвращает результат SetDiagonal с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 159–161

```
160 Возвращает SetDiagonal(0)
```

<a id="sym-757459"></a>

## GfMatrix2d::SetDiagonal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 165 · prototype

```
GF_API GfMatrix2d & GfMatrix2d::SetDiagonal(double s)
```

Реализация для этой записи пока не установлена.

<a id="sym-757460"></a>

## GfMatrix2d::SetDiagonal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 169 · prototype

```
GF_API GfMatrix2d & GfMatrix2d::SetDiagonal(const GfVec2d &)
```

Реализация для этой записи пока не установлена.

<a id="sym-757461"></a>

## GfMatrix2d::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 174 · prototype

```
GF_API double * GfMatrix2d::Get(double m[2][2]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757462"></a>

## GfMatrix2d::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 178 · function

```
double * GfMatrix2d::data()
```

Возвращает результат _mtx.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–180

```
179 Возвращает _mtx.GetData()
```

<a id="sym-757463"></a>

## GfMatrix2d::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 184 · function

```
const double * GfMatrix2d::data() const
```

Возвращает результат _mtx.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–186

```
185 Возвращает _mtx.GetData()
```

<a id="sym-757464"></a>

## GfMatrix2d::GetArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 189 · function

```
double * GfMatrix2d::GetArray()
```

Возвращает результат _mtx.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–191

```
190 Возвращает _mtx.GetData()
```

<a id="sym-757465"></a>

## GfMatrix2d::GetArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 194 · function

```
const double * GfMatrix2d::GetArray() const
```

Возвращает результат _mtx.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–196

```
195 Возвращает _mtx.GetData()
```

<a id="sym-757466"></a>

## GfMatrix2d::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 201 · function

```
double * GfMatrix2d::operator [](int i)
```

Возвращает результат индексирования _mtx значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _mtx.

AST · строки 201–201

```
201 Возвращает _mtx[i]
```

<a id="sym-757467"></a>

## GfMatrix2d::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 206 · function

```
const double * GfMatrix2d::operator [](int i) const
```

Возвращает результат индексирования _mtx значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _mtx.

AST · строки 206–206

```
206 Возвращает _mtx[i]
```

<a id="sym-757468"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 209 · function

```
size_t hash_value(GfMatrix2d const & m)
```

Возвращает результат TfHash::Combine с аргументами  m._mtx[0][0], m._mtx[0][1], m._mtx[1][0], m._mtx[1][1] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–216

```
210 Возвращает TfHash::Combine( m._mtx[0][0], m._mtx[0][1], m._mtx[1][0], m._mtx[1][1] )
```

<a id="sym-757469"></a>

## GfMatrix2d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 221 · prototype

```
GF_API bool GfMatrix2d::operator ==(const GfMatrix2d & m) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757470"></a>

## GfMatrix2d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 226 · prototype

```
GF_API bool GfMatrix2d::operator ==(const GfMatrix2f & m) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757471"></a>

## GfMatrix2d::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 230 · function

```
bool GfMatrix2d::operator !=(const GfMatrix2d & m) const
```

AST · строки 230–232

```
231 Возвращает !(*this == m)
```

<a id="sym-757472"></a>

## GfMatrix2d::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 236 · function

```
bool GfMatrix2d::operator !=(const GfMatrix2f & m) const
```

AST · строки 236–238

```
237 Возвращает !(*this == m)
```

<a id="sym-757473"></a>

## GfMatrix2d::GetTranspose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 242 · prototype

```
GF_API GfMatrix2d GfMatrix2d::GetTranspose() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757474"></a>

## GfMatrix2d::GetInverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 250 · prototype

```
GF_API GfMatrix2d GfMatrix2d::GetInverse(double * det=NULL,double eps=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757475"></a>

## GfMatrix2d::GetDeterminant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 254 · prototype

```
GF_API double GfMatrix2d::GetDeterminant() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757476"></a>

## GfMatrix2d::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 259 · prototype

```
GF_API GfMatrix2d & GfMatrix2d::operator *=(const GfMatrix2d & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-757477"></a>

## GfMatrix2d::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 263 · prototype

```
GF_API GfMatrix2d & GfMatrix2d::operator *=(double)
```

Реализация для этой записи пока не установлена.

<a id="sym-757478"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 266 · function

```
GfMatrix2d operator *(const GfMatrix2d & m1,double d)
```

AST · строки 266–270

```
268 Объявляет — GfMatrix2d m = m1;
269 Возвращает m *= d
```

<a id="sym-757479"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 274 · function

```
GfMatrix2d operator *(double d,const GfMatrix2d & m)
```

AST · строки 274–277

```
276 Возвращает m * d
```

<a id="sym-757480"></a>

## GfMatrix2d::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 281 · prototype

```
GF_API GfMatrix2d & GfMatrix2d::operator +=(const GfMatrix2d & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-757481"></a>

## GfMatrix2d::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 285 · prototype

```
GF_API GfMatrix2d & GfMatrix2d::operator -=(const GfMatrix2d & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-757482"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 292 · function

```
GfMatrix2d operator +(const GfMatrix2d & m1,const GfMatrix2d & m2)
```

AST · строки 292–297

```
294 Объявляет — GfMatrix2d tmp(m1);
295 Обновляет tmp операцией += с m2
296 Возвращает tmp
```

<a id="sym-757483"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 300 · function

```
GfMatrix2d operator -(const GfMatrix2d & m1,const GfMatrix2d & m2)
```

AST · строки 300–305

```
302 Объявляет — GfMatrix2d tmp(m1);
303 Обновляет tmp операцией -= с m2
304 Возвращает tmp
```

<a id="sym-757484"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 308 · function

```
GfMatrix2d operator *(const GfMatrix2d & m1,const GfMatrix2d & m2)
```

AST · строки 308–313

```
310 Объявляет — GfMatrix2d tmp(m1);
311 Обновляет tmp операцией *= с m2
312 Возвращает tmp
```

<a id="sym-757485"></a>

## operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 316 · function

```
GfMatrix2d operator /(const GfMatrix2d & m1,const GfMatrix2d & m2)
```

AST · строки 316–319

```
318 Возвращает (m1 * m2.GetInverse())
```

<a id="sym-757486"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 322 · function

```
GfVec2d operator *(const GfMatrix2d & m,const GfVec2d & vec)
```

Возвращает результат GfVec2d с аргументами vec[0] * m._mtx[0][0] + vec[1] * m._mtx[0][1], vec[0] * m._mtx[1][0] + vec[1] * m._mtx[1][1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–325

```
323 Возвращает GfVec2d(vec[0] * m._mtx[0][0] + vec[1] * m._mtx[0][1], vec[0] * m._mtx[1][0] + vec[1] * m._mtx[1][1])
```

<a id="sym-757487"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 328 · function

```
GfVec2d operator *(const GfVec2d & vec,const GfMatrix2d & m)
```

Возвращает результат GfVec2d с аргументами vec[0] * m._mtx[0][0] + vec[1] * m._mtx[1][0], vec[0] * m._mtx[0][1] + vec[1] * m._mtx[1][1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–331

```
329 Возвращает GfVec2d(vec[0] * m._mtx[0][0] + vec[1] * m._mtx[1][0], vec[0] * m._mtx[0][1] + vec[1] * m._mtx[1][1])
```

<a id="sym-757488"></a>

## GfIsClose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 347 · prototype

```
GF_API bool GfIsClose(GfMatrix2d const & m1,GfMatrix2d const & m2,double tolerance)
```

Реализация для этой записи пока не установлена.

<a id="sym-757489"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2d.h, строка 351 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,GfMatrix2d const &)
```

Комментарий исходника

```
Output a GfMatrix2d
\ingroup group_gf_DebuggingOutput
```

<a id="sym-757490"></a>

## GfMatrix2f::GfMatrix2f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 54 · prototype

```
GfMatrix2f::GfMatrix2f()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-757491"></a>

## GfMatrix2f::GfMatrix2f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 59 · function

```
GfMatrix2f::GfMatrix2f(float m00,float m01,float m10,float m11)
```

Передаёт управление Set с аргументами m00, m01, m10, m11. Сам вызов записан как отдельная инструкция.

AST · строки 59–63

```
61 Вызывает Set(m00, m01, m10, m11)
```

<a id="sym-757492"></a>

## GfMatrix2f::GfMatrix2f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 67 · function

```
GfMatrix2f::GfMatrix2f(const float m[2][2])
```

Передаёт управление Set с аргументами m. Сам вызов записан как отдельная инструкция.

AST · строки 67–69

```
68 Вызывает Set(m)
```

<a id="sym-757493"></a>

## GfMatrix2f::GfMatrix2f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 73 · function

```
GfMatrix2f::GfMatrix2f(float s)
```

Передаёт управление SetDiagonal с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 73–75

```
74 Вызывает SetDiagonal(s)
```

<a id="sym-757494"></a>

## GfMatrix2f::GfMatrix2f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 79 · function

```
GfMatrix2f::GfMatrix2f(int s)
```

Передаёт управление SetDiagonal с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 79–81

```
80 Вызывает SetDiagonal(s)
```

<a id="sym-757495"></a>

## GfMatrix2f::GfMatrix2f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 85 · function

```
GfMatrix2f::GfMatrix2f(const GfVec2f & v)
```

Передаёт управление SetDiagonal с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 85–87

```
86 Вызывает SetDiagonal(v)
```

<a id="sym-757496"></a>

## GfMatrix2f::GfMatrix2f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 96 · prototype

```
GF_API GfMatrix2f::GfMatrix2f(const std::vector<std::vector<double>> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-757497"></a>

## GfMatrix2f::GfMatrix2f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 105 · prototype

```
GF_API GfMatrix2f::GfMatrix2f(const std::vector<std::vector<float>> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-757498"></a>

## GfMatrix2f::GfMatrix2f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 109 · prototype

```
GF_API GfMatrix2f::GfMatrix2f(const class GfMatrix2d & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-757499"></a>

## GfMatrix2f::SetRow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 112 · function

```
void GfMatrix2f::SetRow(int i,const GfVec2f & v)
```

AST · строки 112–115

```
113 Записывает в _mtx[i][0] значение v[0]
114 Записывает в _mtx[i][1] значение v[1]
```

<a id="sym-757500"></a>

## GfMatrix2f::SetColumn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 118 · function

```
void GfMatrix2f::SetColumn(int i,const GfVec2f & v)
```

AST · строки 118–121

```
119 Записывает в _mtx[0][i] значение v[0]
120 Записывает в _mtx[1][i] значение v[1]
```

<a id="sym-757501"></a>

## GfMatrix2f::GetRow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 124 · function

```
GfVec2f GfMatrix2f::GetRow(int i) const
```

Возвращает результат GfVec2f с аргументами _mtx[i][0], _mtx[i][1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–126

```
125 Возвращает GfVec2f(_mtx[i][0], _mtx[i][1])
```

<a id="sym-757502"></a>

## GfMatrix2f::GetColumn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 129 · function

```
GfVec2f GfMatrix2f::GetColumn(int i) const
```

Возвращает результат GfVec2f с аргументами _mtx[0][i], _mtx[1][i]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–131

```
130 Возвращает GfVec2f(_mtx[0][i], _mtx[1][i])
```

<a id="sym-757503"></a>

## GfMatrix2f::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 136 · function

```
GfMatrix2f & GfMatrix2f::Set(float m00,float m01,float m10,float m11)
```

Границы Ctags · строки 136–141

```
138 Записывает в _mtx[0][0] значение m00
138 Записывает в _mtx[0][1] значение m01
139 Записывает в _mtx[1][0] значение m10
139 Записывает в _mtx[1][1] значение m11
140 Возвращает *this
```

<a id="sym-757504"></a>

## GfMatrix2f::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 145 · function

```
GfMatrix2f & GfMatrix2f::Set(const float m[2][2])
```

Границы Ctags · строки 145–151

```
146 Записывает в _mtx[0][0] значение m[0][0]
147 Записывает в _mtx[0][1] значение m[0][1]
148 Записывает в _mtx[1][0] значение m[1][0]
149 Записывает в _mtx[1][1] значение m[1][1]
150 Возвращает *this
```

<a id="sym-757505"></a>

## GfMatrix2f::SetIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 154 · function

```
GfMatrix2f & GfMatrix2f::SetIdentity()
```

Возвращает результат SetDiagonal с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 154–156

```
155 Возвращает SetDiagonal(1)
```

<a id="sym-757506"></a>

## GfMatrix2f::SetZero

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 159 · function

```
GfMatrix2f & GfMatrix2f::SetZero()
```

Возвращает результат SetDiagonal с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 159–161

```
160 Возвращает SetDiagonal(0)
```

<a id="sym-757507"></a>

## GfMatrix2f::SetDiagonal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 165 · prototype

```
GF_API GfMatrix2f & GfMatrix2f::SetDiagonal(float s)
```

Реализация для этой записи пока не установлена.

<a id="sym-757508"></a>

## GfMatrix2f::SetDiagonal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 169 · prototype

```
GF_API GfMatrix2f & GfMatrix2f::SetDiagonal(const GfVec2f &)
```

Реализация для этой записи пока не установлена.

<a id="sym-757509"></a>

## GfMatrix2f::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 174 · prototype

```
GF_API float * GfMatrix2f::Get(float m[2][2]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757510"></a>

## GfMatrix2f::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 178 · function

```
float * GfMatrix2f::data()
```

Возвращает результат _mtx.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–180

```
179 Возвращает _mtx.GetData()
```

<a id="sym-757511"></a>

## GfMatrix2f::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 184 · function

```
const float * GfMatrix2f::data() const
```

Возвращает результат _mtx.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–186

```
185 Возвращает _mtx.GetData()
```

<a id="sym-757512"></a>

## GfMatrix2f::GetArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 189 · function

```
float * GfMatrix2f::GetArray()
```

Возвращает результат _mtx.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–191

```
190 Возвращает _mtx.GetData()
```

<a id="sym-757513"></a>

## GfMatrix2f::GetArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 194 · function

```
const float * GfMatrix2f::GetArray() const
```

Возвращает результат _mtx.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–196

```
195 Возвращает _mtx.GetData()
```

<a id="sym-757514"></a>

## GfMatrix2f::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 201 · function

```
float * GfMatrix2f::operator [](int i)
```

Возвращает результат индексирования _mtx значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _mtx.

AST · строки 201–201

```
201 Возвращает _mtx[i]
```

<a id="sym-757515"></a>

## GfMatrix2f::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 206 · function

```
const float * GfMatrix2f::operator [](int i) const
```

Возвращает результат индексирования _mtx значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _mtx.

AST · строки 206–206

```
206 Возвращает _mtx[i]
```

<a id="sym-757516"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 209 · function

```
size_t hash_value(GfMatrix2f const & m)
```

Возвращает результат TfHash::Combine с аргументами  m._mtx[0][0], m._mtx[0][1], m._mtx[1][0], m._mtx[1][1] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–216

```
210 Возвращает TfHash::Combine( m._mtx[0][0], m._mtx[0][1], m._mtx[1][0], m._mtx[1][1] )
```

<a id="sym-757517"></a>

## GfMatrix2f::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 221 · prototype

```
GF_API bool GfMatrix2f::operator ==(const GfMatrix2d & m) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757518"></a>

## GfMatrix2f::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 226 · prototype

```
GF_API bool GfMatrix2f::operator ==(const GfMatrix2f & m) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757519"></a>

## GfMatrix2f::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 230 · function

```
bool GfMatrix2f::operator !=(const GfMatrix2d & m) const
```

AST · строки 230–232

```
231 Возвращает !(*this == m)
```

<a id="sym-757520"></a>

## GfMatrix2f::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 236 · function

```
bool GfMatrix2f::operator !=(const GfMatrix2f & m) const
```

AST · строки 236–238

```
237 Возвращает !(*this == m)
```

<a id="sym-757521"></a>

## GfMatrix2f::GetTranspose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 242 · prototype

```
GF_API GfMatrix2f GfMatrix2f::GetTranspose() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757522"></a>

## GfMatrix2f::GetInverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 250 · prototype

```
GF_API GfMatrix2f GfMatrix2f::GetInverse(double * det=NULL,double eps=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757523"></a>

## GfMatrix2f::GetDeterminant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 254 · prototype

```
GF_API double GfMatrix2f::GetDeterminant() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757524"></a>

## GfMatrix2f::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 259 · prototype

```
GF_API GfMatrix2f & GfMatrix2f::operator *=(const GfMatrix2f & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-757525"></a>

## GfMatrix2f::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 263 · prototype

```
GF_API GfMatrix2f & GfMatrix2f::operator *=(double)
```

Реализация для этой записи пока не установлена.

<a id="sym-757526"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 266 · function

```
GfMatrix2f operator *(const GfMatrix2f & m1,double d)
```

AST · строки 266–270

```
268 Объявляет — GfMatrix2f m = m1;
269 Возвращает m *= d
```

<a id="sym-757527"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 274 · function

```
GfMatrix2f operator *(double d,const GfMatrix2f & m)
```

AST · строки 274–277

```
276 Возвращает m * d
```

<a id="sym-757528"></a>

## GfMatrix2f::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 281 · prototype

```
GF_API GfMatrix2f & GfMatrix2f::operator +=(const GfMatrix2f & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-757529"></a>

## GfMatrix2f::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 285 · prototype

```
GF_API GfMatrix2f & GfMatrix2f::operator -=(const GfMatrix2f & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-757530"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 292 · function

```
GfMatrix2f operator +(const GfMatrix2f & m1,const GfMatrix2f & m2)
```

AST · строки 292–297

```
294 Объявляет — GfMatrix2f tmp(m1);
295 Обновляет tmp операцией += с m2
296 Возвращает tmp
```

<a id="sym-757531"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 300 · function

```
GfMatrix2f operator -(const GfMatrix2f & m1,const GfMatrix2f & m2)
```

AST · строки 300–305

```
302 Объявляет — GfMatrix2f tmp(m1);
303 Обновляет tmp операцией -= с m2
304 Возвращает tmp
```

<a id="sym-757532"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 308 · function

```
GfMatrix2f operator *(const GfMatrix2f & m1,const GfMatrix2f & m2)
```

AST · строки 308–313

```
310 Объявляет — GfMatrix2f tmp(m1);
311 Обновляет tmp операцией *= с m2
312 Возвращает tmp
```

<a id="sym-757533"></a>

## operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 316 · function

```
GfMatrix2f operator /(const GfMatrix2f & m1,const GfMatrix2f & m2)
```

AST · строки 316–319

```
318 Возвращает (m1 * m2.GetInverse())
```

<a id="sym-757534"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 322 · function

```
GfVec2f operator *(const GfMatrix2f & m,const GfVec2f & vec)
```

Возвращает результат GfVec2f с аргументами vec[0] * m._mtx[0][0] + vec[1] * m._mtx[0][1], vec[0] * m._mtx[1][0] + vec[1] * m._mtx[1][1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–325

```
323 Возвращает GfVec2f(vec[0] * m._mtx[0][0] + vec[1] * m._mtx[0][1], vec[0] * m._mtx[1][0] + vec[1] * m._mtx[1][1])
```

<a id="sym-757535"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 328 · function

```
GfVec2f operator *(const GfVec2f & vec,const GfMatrix2f & m)
```

Возвращает результат GfVec2f с аргументами vec[0] * m._mtx[0][0] + vec[1] * m._mtx[1][0], vec[0] * m._mtx[0][1] + vec[1] * m._mtx[1][1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–331

```
329 Возвращает GfVec2f(vec[0] * m._mtx[0][0] + vec[1] * m._mtx[1][0], vec[0] * m._mtx[0][1] + vec[1] * m._mtx[1][1])
```

<a id="sym-757536"></a>

## GfIsClose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 347 · prototype

```
GF_API bool GfIsClose(GfMatrix2f const & m1,GfMatrix2f const & m2,double tolerance)
```

Реализация для этой записи пока не установлена.

<a id="sym-757537"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix2f.h, строка 351 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,GfMatrix2f const &)
```

Комментарий исходника

```
Output a GfMatrix2f
\ingroup group_gf_DebuggingOutput
```

<a id="sym-757538"></a>

## GfMatrix3d::GfMatrix3d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 74 · prototype

```
GfMatrix3d::GfMatrix3d()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-757539"></a>

## GfMatrix3d::GfMatrix3d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 79 · function

```
GfMatrix3d::GfMatrix3d(double m00,double m01,double m02,double m10,double m11,double m12,double m20,double m21,double m22)
```

Передаёт управление Set с аргументами m00, m01, m02, m10, m11, m12, m20, m21, m22. Сам вызов записан как отдельная инструкция.

AST · строки 79–85

```
82 Вызывает Set(m00, m01, m02, m10, m11, m12, m20, m21, m22)
```

<a id="sym-757540"></a>

## GfMatrix3d::GfMatrix3d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 89 · function

```
GfMatrix3d::GfMatrix3d(const double m[3][3])
```

Передаёт управление Set с аргументами m. Сам вызов записан как отдельная инструкция.

AST · строки 89–91

```
90 Вызывает Set(m)
```

<a id="sym-757541"></a>

## GfMatrix3d::GfMatrix3d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 95 · function

```
GfMatrix3d::GfMatrix3d(double s)
```

Передаёт управление SetDiagonal с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 95–97

```
96 Вызывает SetDiagonal(s)
```

<a id="sym-757542"></a>

## GfMatrix3d::GfMatrix3d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 101 · function

```
GfMatrix3d::GfMatrix3d(int s)
```

Передаёт управление SetDiagonal с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 101–103

```
102 Вызывает SetDiagonal(s)
```

<a id="sym-757543"></a>

## GfMatrix3d::GfMatrix3d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 107 · function

```
GfMatrix3d::GfMatrix3d(const GfVec3d & v)
```

Передаёт управление SetDiagonal с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 107–109

```
108 Вызывает SetDiagonal(v)
```

<a id="sym-757544"></a>

## GfMatrix3d::GfMatrix3d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 118 · prototype

```
GF_API GfMatrix3d::GfMatrix3d(const std::vector<std::vector<double>> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-757545"></a>

## GfMatrix3d::GfMatrix3d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 127 · prototype

```
GF_API GfMatrix3d::GfMatrix3d(const std::vector<std::vector<float>> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-757546"></a>

## GfMatrix3d::GfMatrix3d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 131 · prototype

```
GF_API GfMatrix3d::GfMatrix3d(const GfRotation & rot)
```

Реализация для этой записи пока не установлена.

<a id="sym-757547"></a>

## GfMatrix3d::GfMatrix3d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 135 · prototype

```
GF_API GfMatrix3d::GfMatrix3d(const GfQuatd & rot)
```

Реализация для этой записи пока не установлена.

<a id="sym-757548"></a>

## GfMatrix3d::GfMatrix3d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 139 · prototype

```
GF_API GfMatrix3d::GfMatrix3d(const class GfMatrix3f & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-757549"></a>

## GfMatrix3d::SetRow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 142 · function

```
void GfMatrix3d::SetRow(int i,const GfVec3d & v)
```

AST · строки 142–146

```
143 Записывает в _mtx[i][0] значение v[0]
144 Записывает в _mtx[i][1] значение v[1]
145 Записывает в _mtx[i][2] значение v[2]
```

<a id="sym-757550"></a>

## GfMatrix3d::SetColumn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 149 · function

```
void GfMatrix3d::SetColumn(int i,const GfVec3d & v)
```

AST · строки 149–153

```
150 Записывает в _mtx[0][i] значение v[0]
151 Записывает в _mtx[1][i] значение v[1]
152 Записывает в _mtx[2][i] значение v[2]
```

<a id="sym-757551"></a>

## GfMatrix3d::GetRow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 156 · function

```
GfVec3d GfMatrix3d::GetRow(int i) const
```

Возвращает результат GfVec3d с аргументами _mtx[i][0], _mtx[i][1], _mtx[i][2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–158

```
157 Возвращает GfVec3d(_mtx[i][0], _mtx[i][1], _mtx[i][2])
```

<a id="sym-757552"></a>

## GfMatrix3d::GetColumn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 161 · function

```
GfVec3d GfMatrix3d::GetColumn(int i) const
```

Возвращает результат GfVec3d с аргументами _mtx[0][i], _mtx[1][i], _mtx[2][i]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–163

```
162 Возвращает GfVec3d(_mtx[0][i], _mtx[1][i], _mtx[2][i])
```

<a id="sym-757553"></a>

## GfMatrix3d::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 168 · function

```
GfMatrix3d & GfMatrix3d::Set(double m00,double m01,double m02,double m10,double m11,double m12,double m20,double m21,double m22)
```

Границы Ctags · строки 168–175

```
171 Записывает в _mtx[0][0] значение m00
171 Записывает в _mtx[0][1] значение m01
171 Записывает в _mtx[0][2] значение m02
172 Записывает в _mtx[1][0] значение m10
172 Записывает в _mtx[1][1] значение m11
172 Записывает в _mtx[1][2] значение m12
173 Записывает в _mtx[2][0] значение m20
173 Записывает в _mtx[2][1] значение m21
173 Записывает в _mtx[2][2] значение m22
174 Возвращает *this
```

<a id="sym-757554"></a>

## GfMatrix3d::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 179 · function

```
GfMatrix3d & GfMatrix3d::Set(const double m[3][3])
```

Границы Ctags · строки 179–190

```
180 Записывает в _mtx[0][0] значение m[0][0]
181 Записывает в _mtx[0][1] значение m[0][1]
182 Записывает в _mtx[0][2] значение m[0][2]
183 Записывает в _mtx[1][0] значение m[1][0]
184 Записывает в _mtx[1][1] значение m[1][1]
185 Записывает в _mtx[1][2] значение m[1][2]
186 Записывает в _mtx[2][0] значение m[2][0]
187 Записывает в _mtx[2][1] значение m[2][1]
188 Записывает в _mtx[2][2] значение m[2][2]
189 Возвращает *this
```

<a id="sym-757555"></a>

## GfMatrix3d::SetIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 193 · function

```
GfMatrix3d & GfMatrix3d::SetIdentity()
```

Возвращает результат SetDiagonal с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 193–195

```
194 Возвращает SetDiagonal(1)
```

<a id="sym-757556"></a>

## GfMatrix3d::SetZero

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 198 · function

```
GfMatrix3d & GfMatrix3d::SetZero()
```

Возвращает результат SetDiagonal с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 198–200

```
199 Возвращает SetDiagonal(0)
```

<a id="sym-757557"></a>

## GfMatrix3d::SetDiagonal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 204 · prototype

```
GF_API GfMatrix3d & GfMatrix3d::SetDiagonal(double s)
```

Реализация для этой записи пока не установлена.

<a id="sym-757558"></a>

## GfMatrix3d::SetDiagonal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 208 · prototype

```
GF_API GfMatrix3d & GfMatrix3d::SetDiagonal(const GfVec3d &)
```

Реализация для этой записи пока не установлена.

<a id="sym-757559"></a>

## GfMatrix3d::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 213 · prototype

```
GF_API double * GfMatrix3d::Get(double m[3][3]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757560"></a>

## GfMatrix3d::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 217 · function

```
double * GfMatrix3d::data()
```

Возвращает результат _mtx.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–219

```
218 Возвращает _mtx.GetData()
```

<a id="sym-757561"></a>

## GfMatrix3d::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 223 · function

```
const double * GfMatrix3d::data() const
```

Возвращает результат _mtx.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–225

```
224 Возвращает _mtx.GetData()
```

<a id="sym-757562"></a>

## GfMatrix3d::GetArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 228 · function

```
double * GfMatrix3d::GetArray()
```

Возвращает результат _mtx.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–230

```
229 Возвращает _mtx.GetData()
```

<a id="sym-757563"></a>

## GfMatrix3d::GetArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 233 · function

```
const double * GfMatrix3d::GetArray() const
```

Возвращает результат _mtx.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–235

```
234 Возвращает _mtx.GetData()
```

<a id="sym-757564"></a>

## GfMatrix3d::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 240 · function

```
double * GfMatrix3d::operator [](int i)
```

Возвращает результат индексирования _mtx значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _mtx.

AST · строки 240–240

```
240 Возвращает _mtx[i]
```

<a id="sym-757565"></a>

## GfMatrix3d::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 245 · function

```
const double * GfMatrix3d::operator [](int i) const
```

Возвращает результат индексирования _mtx значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _mtx.

AST · строки 245–245

```
245 Возвращает _mtx[i]
```

<a id="sym-757566"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 248 · function

```
size_t hash_value(GfMatrix3d const & m)
```

Возвращает результат TfHash::Combine с аргументами  m._mtx[0][0], m._mtx[0][1], m._mtx[0][2], m._mtx[1][0], m._mtx[1][1], m._mtx[1][2], m._mtx[2][0], m._mtx[2][1], m._mtx[2][2] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–260

```
249 Возвращает TfHash::Combine( m._mtx[0][0], m._mtx[0][1], m._mtx[0][2], m._mtx[1][0], m._mtx[1][1], m._mtx[1][2], m._mtx[2][0], m._mtx[2][1], m._mtx[2][2] )
```

<a id="sym-757567"></a>

## GfMatrix3d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 265 · prototype

```
GF_API bool GfMatrix3d::operator ==(const GfMatrix3d & m) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757568"></a>

## GfMatrix3d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 270 · prototype

```
GF_API bool GfMatrix3d::operator ==(const GfMatrix3f & m) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757569"></a>

## GfMatrix3d::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 274 · function

```
bool GfMatrix3d::operator !=(const GfMatrix3d & m) const
```

AST · строки 274–276

```
275 Возвращает !(*this == m)
```

<a id="sym-757570"></a>

## GfMatrix3d::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 280 · function

```
bool GfMatrix3d::operator !=(const GfMatrix3f & m) const
```

AST · строки 280–282

```
281 Возвращает !(*this == m)
```

<a id="sym-757571"></a>

## GfMatrix3d::GetTranspose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 286 · prototype

```
GF_API GfMatrix3d GfMatrix3d::GetTranspose() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757572"></a>

## GfMatrix3d::GetInverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 294 · prototype

```
GF_API GfMatrix3d GfMatrix3d::GetInverse(double * det=NULL,double eps=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757573"></a>

## GfMatrix3d::GetDeterminant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 298 · prototype

```
GF_API double GfMatrix3d::GetDeterminant() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757574"></a>

## GfMatrix3d::Orthonormalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 309 · prototype

```
GF_API bool GfMatrix3d::Orthonormalize(bool issueWarning=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-757575"></a>

## GfMatrix3d::GetOrthonormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 313 · prototype

```
GF_API GfMatrix3d GfMatrix3d::GetOrthonormalized(bool issueWarning=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757576"></a>

## GfMatrix3d::GetHandedness

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 319 · prototype

```
GF_API double GfMatrix3d::GetHandedness() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757577"></a>

## GfMatrix3d::IsRightHanded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 323 · function

```
bool GfMatrix3d::IsRightHanded() const
```

AST · строки 323–325

```
324 Возвращает GetHandedness() == 1.0
```

<a id="sym-757578"></a>

## GfMatrix3d::IsLeftHanded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 329 · function

```
bool GfMatrix3d::IsLeftHanded() const
```

AST · строки 329–331

```
330 Возвращает GetHandedness() == -1.0
```

<a id="sym-757579"></a>

## GfMatrix3d::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 335 · prototype

```
GF_API GfMatrix3d & GfMatrix3d::operator *=(const GfMatrix3d & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-757580"></a>

## GfMatrix3d::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 339 · prototype

```
GF_API GfMatrix3d & GfMatrix3d::operator *=(double)
```

Реализация для этой записи пока не установлена.

<a id="sym-757581"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 342 · function

```
GfMatrix3d operator *(const GfMatrix3d & m1,double d)
```

AST · строки 342–346

```
344 Объявляет — GfMatrix3d m = m1;
345 Возвращает m *= d
```

<a id="sym-757582"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 350 · function

```
GfMatrix3d operator *(double d,const GfMatrix3d & m)
```

AST · строки 350–353

```
352 Возвращает m * d
```

<a id="sym-757583"></a>

## GfMatrix3d::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 357 · prototype

```
GF_API GfMatrix3d & GfMatrix3d::operator +=(const GfMatrix3d & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-757584"></a>

## GfMatrix3d::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 361 · prototype

```
GF_API GfMatrix3d & GfMatrix3d::operator -=(const GfMatrix3d & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-757585"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 368 · function

```
GfMatrix3d operator +(const GfMatrix3d & m1,const GfMatrix3d & m2)
```

AST · строки 368–373

```
370 Объявляет — GfMatrix3d tmp(m1);
371 Обновляет tmp операцией += с m2
372 Возвращает tmp
```

<a id="sym-757586"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 376 · function

```
GfMatrix3d operator -(const GfMatrix3d & m1,const GfMatrix3d & m2)
```

AST · строки 376–381

```
378 Объявляет — GfMatrix3d tmp(m1);
379 Обновляет tmp операцией -= с m2
380 Возвращает tmp
```

<a id="sym-757587"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 384 · function

```
GfMatrix3d operator *(const GfMatrix3d & m1,const GfMatrix3d & m2)
```

AST · строки 384–389

```
386 Объявляет — GfMatrix3d tmp(m1);
387 Обновляет tmp операцией *= с m2
388 Возвращает tmp
```

<a id="sym-757588"></a>

## operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 392 · function

```
GfMatrix3d operator /(const GfMatrix3d & m1,const GfMatrix3d & m2)
```

AST · строки 392–395

```
394 Возвращает (m1 * m2.GetInverse())
```

<a id="sym-757589"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 398 · function

```
GfVec3d operator *(const GfMatrix3d & m,const GfVec3d & vec)
```

Возвращает результат GfVec3d с аргументами vec[0] * m._mtx[0][0] + vec[1] * m._mtx[0][1] + vec[2] * m._mtx[0][2], vec[0] * m._mtx[1][0] + vec[1] * m._mtx[1][1] + vec[2] * m._mtx[1][2], vec[0] * m._mtx[2][0] + vec[1] * m._mtx[2][1] + vec[2] * m._mtx[2][2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–402

```
399 Возвращает GfVec3d(vec[0] * m._mtx[0][0] + vec[1] * m._mtx[0][1] + vec[2] * m._mtx[0][2], vec[0] * m._mtx[1][0] + vec[1] * m._mtx[1][1] + vec[2] * m._mtx[1][2], vec[0] * m._mtx[2][0] + vec[1] * m._mtx[2][1] + vec[2] * m._mtx[2][2])
```

<a id="sym-757590"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 405 · function

```
GfVec3d operator *(const GfVec3d & vec,const GfMatrix3d & m)
```

Возвращает результат GfVec3d с аргументами vec[0] * m._mtx[0][0] + vec[1] * m._mtx[1][0] + vec[2] * m._mtx[2][0], vec[0] * m._mtx[0][1] + vec[1] * m._mtx[1][1] + vec[2] * m._mtx[2][1], vec[0] * m._mtx[0][2] + vec[1] * m._mtx[1][2] + vec[2] * m._mtx[2][2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–409

```
406 Возвращает GfVec3d(vec[0] * m._mtx[0][0] + vec[1] * m._mtx[1][0] + vec[2] * m._mtx[2][0], vec[0] * m._mtx[0][1] + vec[1] * m._mtx[1][1] + vec[2] * m._mtx[2][1], vec[0] * m._mtx[0][2] + vec[1] * m._mtx[1][2] + vec[2] * m._mtx[2][2])
```

<a id="sym-757591"></a>

## GfMatrix3d::SetScale

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 413 · prototype

```
GF_API GfMatrix3d & GfMatrix3d::SetScale(double scaleFactor)
```

Реализация для этой записи пока не установлена.

<a id="sym-757592"></a>

## GfMatrix3d::SetRotate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 420 · prototype

```
GF_API GfMatrix3d & GfMatrix3d::SetRotate(const GfQuatd & rot)
```

Реализация для этой записи пока не установлена.

<a id="sym-757593"></a>

## GfMatrix3d::SetRotate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 424 · prototype

```
GF_API GfMatrix3d & GfMatrix3d::SetRotate(const GfRotation & rot)
```

Реализация для этой записи пока не установлена.

<a id="sym-757594"></a>

## GfMatrix3d::SetScale

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 429 · prototype

```
GF_API GfMatrix3d & GfMatrix3d::SetScale(const GfVec3d & scaleFactors)
```

Реализация для этой записи пока не установлена.

<a id="sym-757595"></a>

## GfMatrix3d::ExtractRotation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 437 · prototype

```
GF_API GfRotation GfMatrix3d::ExtractRotation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757596"></a>

## GfMatrix3d::DecomposeRotation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 446 · prototype

```
GF_API GfVec3d GfMatrix3d::DecomposeRotation(const GfVec3d & axis0,const GfVec3d & axis1,const GfVec3d & axis2) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757597"></a>

## GfMatrix3d::ExtractRotationQuaternion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 456 · prototype

```
GF_API GfQuaternion GfMatrix3d::ExtractRotationQuaternion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757598"></a>

## GfMatrix3d::_SetRotateFromQuat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 463 · prototype

```
void GfMatrix3d::_SetRotateFromQuat(double r,const GfVec3d & i)
```

Комментарий исходника

```
Set the matrix to the rotation given by a quaternion,
defined by the real component \p r and imaginary components \p i.
```

<a id="sym-757599"></a>

## GfIsClose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 479 · prototype

```
GF_API bool GfIsClose(GfMatrix3d const & m1,GfMatrix3d const & m2,double tolerance)
```

Реализация для этой записи пока не установлена.

<a id="sym-757600"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3d.h, строка 483 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,GfMatrix3d const &)
```

Комментарий исходника

```
Output a GfMatrix3d
\ingroup group_gf_DebuggingOutput
```

<a id="sym-757601"></a>

## GfMatrix3f::GfMatrix3f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 74 · prototype

```
GfMatrix3f::GfMatrix3f()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-757602"></a>

## GfMatrix3f::GfMatrix3f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 79 · function

```
GfMatrix3f::GfMatrix3f(float m00,float m01,float m02,float m10,float m11,float m12,float m20,float m21,float m22)
```

Передаёт управление Set с аргументами m00, m01, m02, m10, m11, m12, m20, m21, m22. Сам вызов записан как отдельная инструкция.

AST · строки 79–85

```
82 Вызывает Set(m00, m01, m02, m10, m11, m12, m20, m21, m22)
```

<a id="sym-757603"></a>

## GfMatrix3f::GfMatrix3f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 89 · function

```
GfMatrix3f::GfMatrix3f(const float m[3][3])
```

Передаёт управление Set с аргументами m. Сам вызов записан как отдельная инструкция.

AST · строки 89–91

```
90 Вызывает Set(m)
```

<a id="sym-757604"></a>

## GfMatrix3f::GfMatrix3f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 95 · function

```
GfMatrix3f::GfMatrix3f(float s)
```

Передаёт управление SetDiagonal с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 95–97

```
96 Вызывает SetDiagonal(s)
```

<a id="sym-757605"></a>

## GfMatrix3f::GfMatrix3f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 101 · function

```
GfMatrix3f::GfMatrix3f(int s)
```

Передаёт управление SetDiagonal с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 101–103

```
102 Вызывает SetDiagonal(s)
```

<a id="sym-757606"></a>

## GfMatrix3f::GfMatrix3f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 107 · function

```
GfMatrix3f::GfMatrix3f(const GfVec3f & v)
```

Передаёт управление SetDiagonal с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 107–109

```
108 Вызывает SetDiagonal(v)
```

<a id="sym-757607"></a>

## GfMatrix3f::GfMatrix3f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 118 · prototype

```
GF_API GfMatrix3f::GfMatrix3f(const std::vector<std::vector<double>> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-757608"></a>

## GfMatrix3f::GfMatrix3f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 127 · prototype

```
GF_API GfMatrix3f::GfMatrix3f(const std::vector<std::vector<float>> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-757609"></a>

## GfMatrix3f::GfMatrix3f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 131 · prototype

```
GF_API GfMatrix3f::GfMatrix3f(const GfRotation & rot)
```

Реализация для этой записи пока не установлена.

<a id="sym-757610"></a>

## GfMatrix3f::GfMatrix3f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 135 · prototype

```
GF_API GfMatrix3f::GfMatrix3f(const GfQuatf & rot)
```

Реализация для этой записи пока не установлена.

<a id="sym-757611"></a>

## GfMatrix3f::GfMatrix3f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 139 · prototype

```
GF_API GfMatrix3f::GfMatrix3f(const class GfMatrix3d & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-757612"></a>

## GfMatrix3f::SetRow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 142 · function

```
void GfMatrix3f::SetRow(int i,const GfVec3f & v)
```

AST · строки 142–146

```
143 Записывает в _mtx[i][0] значение v[0]
144 Записывает в _mtx[i][1] значение v[1]
145 Записывает в _mtx[i][2] значение v[2]
```

<a id="sym-757613"></a>

## GfMatrix3f::SetColumn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 149 · function

```
void GfMatrix3f::SetColumn(int i,const GfVec3f & v)
```

AST · строки 149–153

```
150 Записывает в _mtx[0][i] значение v[0]
151 Записывает в _mtx[1][i] значение v[1]
152 Записывает в _mtx[2][i] значение v[2]
```

<a id="sym-757614"></a>

## GfMatrix3f::GetRow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 156 · function

```
GfVec3f GfMatrix3f::GetRow(int i) const
```

Возвращает результат GfVec3f с аргументами _mtx[i][0], _mtx[i][1], _mtx[i][2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–158

```
157 Возвращает GfVec3f(_mtx[i][0], _mtx[i][1], _mtx[i][2])
```

<a id="sym-757615"></a>

## GfMatrix3f::GetColumn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 161 · function

```
GfVec3f GfMatrix3f::GetColumn(int i) const
```

Возвращает результат GfVec3f с аргументами _mtx[0][i], _mtx[1][i], _mtx[2][i]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–163

```
162 Возвращает GfVec3f(_mtx[0][i], _mtx[1][i], _mtx[2][i])
```

<a id="sym-757616"></a>

## GfMatrix3f::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 168 · function

```
GfMatrix3f & GfMatrix3f::Set(float m00,float m01,float m02,float m10,float m11,float m12,float m20,float m21,float m22)
```

Границы Ctags · строки 168–175

```
171 Записывает в _mtx[0][0] значение m00
171 Записывает в _mtx[0][1] значение m01
171 Записывает в _mtx[0][2] значение m02
172 Записывает в _mtx[1][0] значение m10
172 Записывает в _mtx[1][1] значение m11
172 Записывает в _mtx[1][2] значение m12
173 Записывает в _mtx[2][0] значение m20
173 Записывает в _mtx[2][1] значение m21
173 Записывает в _mtx[2][2] значение m22
174 Возвращает *this
```

<a id="sym-757617"></a>

## GfMatrix3f::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 179 · function

```
GfMatrix3f & GfMatrix3f::Set(const float m[3][3])
```

Границы Ctags · строки 179–190

```
180 Записывает в _mtx[0][0] значение m[0][0]
181 Записывает в _mtx[0][1] значение m[0][1]
182 Записывает в _mtx[0][2] значение m[0][2]
183 Записывает в _mtx[1][0] значение m[1][0]
184 Записывает в _mtx[1][1] значение m[1][1]
185 Записывает в _mtx[1][2] значение m[1][2]
186 Записывает в _mtx[2][0] значение m[2][0]
187 Записывает в _mtx[2][1] значение m[2][1]
188 Записывает в _mtx[2][2] значение m[2][2]
189 Возвращает *this
```

<a id="sym-757618"></a>

## GfMatrix3f::SetIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 193 · function

```
GfMatrix3f & GfMatrix3f::SetIdentity()
```

Возвращает результат SetDiagonal с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 193–195

```
194 Возвращает SetDiagonal(1)
```

<a id="sym-757619"></a>

## GfMatrix3f::SetZero

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 198 · function

```
GfMatrix3f & GfMatrix3f::SetZero()
```

Возвращает результат SetDiagonal с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 198–200

```
199 Возвращает SetDiagonal(0)
```

<a id="sym-757620"></a>

## GfMatrix3f::SetDiagonal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 204 · prototype

```
GF_API GfMatrix3f & GfMatrix3f::SetDiagonal(float s)
```

Реализация для этой записи пока не установлена.

<a id="sym-757621"></a>

## GfMatrix3f::SetDiagonal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 208 · prototype

```
GF_API GfMatrix3f & GfMatrix3f::SetDiagonal(const GfVec3f &)
```

Реализация для этой записи пока не установлена.

<a id="sym-757622"></a>

## GfMatrix3f::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 213 · prototype

```
GF_API float * GfMatrix3f::Get(float m[3][3]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757623"></a>

## GfMatrix3f::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 217 · function

```
float * GfMatrix3f::data()
```

Возвращает результат _mtx.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–219

```
218 Возвращает _mtx.GetData()
```

<a id="sym-757624"></a>

## GfMatrix3f::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 223 · function

```
const float * GfMatrix3f::data() const
```

Возвращает результат _mtx.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–225

```
224 Возвращает _mtx.GetData()
```

<a id="sym-757625"></a>

## GfMatrix3f::GetArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 228 · function

```
float * GfMatrix3f::GetArray()
```

Возвращает результат _mtx.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–230

```
229 Возвращает _mtx.GetData()
```

<a id="sym-757626"></a>

## GfMatrix3f::GetArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 233 · function

```
const float * GfMatrix3f::GetArray() const
```

Возвращает результат _mtx.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–235

```
234 Возвращает _mtx.GetData()
```

<a id="sym-757627"></a>

## GfMatrix3f::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 240 · function

```
float * GfMatrix3f::operator [](int i)
```

Возвращает результат индексирования _mtx значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _mtx.

AST · строки 240–240

```
240 Возвращает _mtx[i]
```

<a id="sym-757628"></a>

## GfMatrix3f::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 245 · function

```
const float * GfMatrix3f::operator [](int i) const
```

Возвращает результат индексирования _mtx значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _mtx.

AST · строки 245–245

```
245 Возвращает _mtx[i]
```

<a id="sym-757629"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 248 · function

```
size_t hash_value(GfMatrix3f const & m)
```

Возвращает результат TfHash::Combine с аргументами  m._mtx[0][0], m._mtx[0][1], m._mtx[0][2], m._mtx[1][0], m._mtx[1][1], m._mtx[1][2], m._mtx[2][0], m._mtx[2][1], m._mtx[2][2] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–260

```
249 Возвращает TfHash::Combine( m._mtx[0][0], m._mtx[0][1], m._mtx[0][2], m._mtx[1][0], m._mtx[1][1], m._mtx[1][2], m._mtx[2][0], m._mtx[2][1], m._mtx[2][2] )
```

<a id="sym-757630"></a>

## GfMatrix3f::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 265 · prototype

```
GF_API bool GfMatrix3f::operator ==(const GfMatrix3d & m) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757631"></a>

## GfMatrix3f::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 270 · prototype

```
GF_API bool GfMatrix3f::operator ==(const GfMatrix3f & m) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757632"></a>

## GfMatrix3f::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 274 · function

```
bool GfMatrix3f::operator !=(const GfMatrix3d & m) const
```

AST · строки 274–276

```
275 Возвращает !(*this == m)
```

<a id="sym-757633"></a>

## GfMatrix3f::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 280 · function

```
bool GfMatrix3f::operator !=(const GfMatrix3f & m) const
```

AST · строки 280–282

```
281 Возвращает !(*this == m)
```

<a id="sym-757634"></a>

## GfMatrix3f::GetTranspose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 286 · prototype

```
GF_API GfMatrix3f GfMatrix3f::GetTranspose() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757635"></a>

## GfMatrix3f::GetInverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 294 · prototype

```
GF_API GfMatrix3f GfMatrix3f::GetInverse(double * det=NULL,double eps=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757636"></a>

## GfMatrix3f::GetDeterminant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 298 · prototype

```
GF_API double GfMatrix3f::GetDeterminant() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757637"></a>

## GfMatrix3f::Orthonormalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 309 · prototype

```
GF_API bool GfMatrix3f::Orthonormalize(bool issueWarning=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-757638"></a>

## GfMatrix3f::GetOrthonormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 313 · prototype

```
GF_API GfMatrix3f GfMatrix3f::GetOrthonormalized(bool issueWarning=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757639"></a>

## GfMatrix3f::GetHandedness

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 319 · prototype

```
GF_API double GfMatrix3f::GetHandedness() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757640"></a>

## GfMatrix3f::IsRightHanded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 323 · function

```
bool GfMatrix3f::IsRightHanded() const
```

AST · строки 323–325

```
324 Возвращает GetHandedness() == 1.0
```

<a id="sym-757641"></a>

## GfMatrix3f::IsLeftHanded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 329 · function

```
bool GfMatrix3f::IsLeftHanded() const
```

AST · строки 329–331

```
330 Возвращает GetHandedness() == -1.0
```

<a id="sym-757642"></a>

## GfMatrix3f::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 335 · prototype

```
GF_API GfMatrix3f & GfMatrix3f::operator *=(const GfMatrix3f & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-757643"></a>

## GfMatrix3f::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 339 · prototype

```
GF_API GfMatrix3f & GfMatrix3f::operator *=(double)
```

Реализация для этой записи пока не установлена.

<a id="sym-757644"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 342 · function

```
GfMatrix3f operator *(const GfMatrix3f & m1,double d)
```

AST · строки 342–346

```
344 Объявляет — GfMatrix3f m = m1;
345 Возвращает m *= d
```

<a id="sym-757645"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 350 · function

```
GfMatrix3f operator *(double d,const GfMatrix3f & m)
```

AST · строки 350–353

```
352 Возвращает m * d
```

<a id="sym-757646"></a>

## GfMatrix3f::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 357 · prototype

```
GF_API GfMatrix3f & GfMatrix3f::operator +=(const GfMatrix3f & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-757647"></a>

## GfMatrix3f::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 361 · prototype

```
GF_API GfMatrix3f & GfMatrix3f::operator -=(const GfMatrix3f & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-757648"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 368 · function

```
GfMatrix3f operator +(const GfMatrix3f & m1,const GfMatrix3f & m2)
```

AST · строки 368–373

```
370 Объявляет — GfMatrix3f tmp(m1);
371 Обновляет tmp операцией += с m2
372 Возвращает tmp
```

<a id="sym-757649"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 376 · function

```
GfMatrix3f operator -(const GfMatrix3f & m1,const GfMatrix3f & m2)
```

AST · строки 376–381

```
378 Объявляет — GfMatrix3f tmp(m1);
379 Обновляет tmp операцией -= с m2
380 Возвращает tmp
```

<a id="sym-757650"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 384 · function

```
GfMatrix3f operator *(const GfMatrix3f & m1,const GfMatrix3f & m2)
```

AST · строки 384–389

```
386 Объявляет — GfMatrix3f tmp(m1);
387 Обновляет tmp операцией *= с m2
388 Возвращает tmp
```

<a id="sym-757651"></a>

## operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 392 · function

```
GfMatrix3f operator /(const GfMatrix3f & m1,const GfMatrix3f & m2)
```

AST · строки 392–395

```
394 Возвращает (m1 * m2.GetInverse())
```

<a id="sym-757652"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 398 · function

```
GfVec3f operator *(const GfMatrix3f & m,const GfVec3f & vec)
```

Возвращает результат GfVec3f с аргументами vec[0] * m._mtx[0][0] + vec[1] * m._mtx[0][1] + vec[2] * m._mtx[0][2], vec[0] * m._mtx[1][0] + vec[1] * m._mtx[1][1] + vec[2] * m._mtx[1][2], vec[0] * m._mtx[2][0] + vec[1] * m._mtx[2][1] + vec[2] * m._mtx[2][2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–402

```
399 Возвращает GfVec3f(vec[0] * m._mtx[0][0] + vec[1] * m._mtx[0][1] + vec[2] * m._mtx[0][2], vec[0] * m._mtx[1][0] + vec[1] * m._mtx[1][1] + vec[2] * m._mtx[1][2], vec[0] * m._mtx[2][0] + vec[1] * m._mtx[2][1] + vec[2] * m._mtx[2][2])
```

<a id="sym-757653"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 405 · function

```
GfVec3f operator *(const GfVec3f & vec,const GfMatrix3f & m)
```

Возвращает результат GfVec3f с аргументами vec[0] * m._mtx[0][0] + vec[1] * m._mtx[1][0] + vec[2] * m._mtx[2][0], vec[0] * m._mtx[0][1] + vec[1] * m._mtx[1][1] + vec[2] * m._mtx[2][1], vec[0] * m._mtx[0][2] + vec[1] * m._mtx[1][2] + vec[2] * m._mtx[2][2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–409

```
406 Возвращает GfVec3f(vec[0] * m._mtx[0][0] + vec[1] * m._mtx[1][0] + vec[2] * m._mtx[2][0], vec[0] * m._mtx[0][1] + vec[1] * m._mtx[1][1] + vec[2] * m._mtx[2][1], vec[0] * m._mtx[0][2] + vec[1] * m._mtx[1][2] + vec[2] * m._mtx[2][2])
```

<a id="sym-757654"></a>

## GfMatrix3f::SetScale

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 413 · prototype

```
GF_API GfMatrix3f & GfMatrix3f::SetScale(float scaleFactor)
```

Реализация для этой записи пока не установлена.

<a id="sym-757655"></a>

## GfMatrix3f::SetRotate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 420 · prototype

```
GF_API GfMatrix3f & GfMatrix3f::SetRotate(const GfQuatf & rot)
```

Реализация для этой записи пока не установлена.

<a id="sym-757656"></a>

## GfMatrix3f::SetRotate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 424 · prototype

```
GF_API GfMatrix3f & GfMatrix3f::SetRotate(const GfRotation & rot)
```

Реализация для этой записи пока не установлена.

<a id="sym-757657"></a>

## GfMatrix3f::SetScale

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 429 · prototype

```
GF_API GfMatrix3f & GfMatrix3f::SetScale(const GfVec3f & scaleFactors)
```

Реализация для этой записи пока не установлена.

<a id="sym-757658"></a>

## GfMatrix3f::ExtractRotation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 437 · prototype

```
GF_API GfRotation GfMatrix3f::ExtractRotation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757659"></a>

## GfMatrix3f::DecomposeRotation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 446 · prototype

```
GF_API GfVec3f GfMatrix3f::DecomposeRotation(const GfVec3f & axis0,const GfVec3f & axis1,const GfVec3f & axis2) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757660"></a>

## GfMatrix3f::ExtractRotationQuaternion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 456 · prototype

```
GF_API GfQuaternion GfMatrix3f::ExtractRotationQuaternion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757661"></a>

## GfMatrix3f::_SetRotateFromQuat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 463 · prototype

```
void GfMatrix3f::_SetRotateFromQuat(float r,const GfVec3f & i)
```

Комментарий исходника

```
Set the matrix to the rotation given by a quaternion,
defined by the real component \p r and imaginary components \p i.
```

<a id="sym-757662"></a>

## GfIsClose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 479 · prototype

```
GF_API bool GfIsClose(GfMatrix3f const & m1,GfMatrix3f const & m2,double tolerance)
```

Реализация для этой записи пока не установлена.

<a id="sym-757663"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix3f.h, строка 483 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,GfMatrix3f const &)
```

Комментарий исходника

```
Output a GfMatrix3f
\ingroup group_gf_DebuggingOutput
```

<a id="sym-757664"></a>

## GfMatrix4d::GfMatrix4d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 80 · prototype

```
GfMatrix4d::GfMatrix4d()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-757665"></a>

## GfMatrix4d::GfMatrix4d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 85 · function

```
GfMatrix4d::GfMatrix4d(double m00,double m01,double m02,double m03,double m10,double m11,double m12,double m13,double m20,double m21,double m22,double m23,double m30,double m31,double m32,double m33)
```

Передаёт управление Set с аргументами m00, m01, m02, m03, m10, m11, m12, m13, m20, m21, m22, m23, m30, m31, m32, m33. Сам вызов записан как отдельная инструкция.

AST · строки 85–93

```
89 Вызывает Set(m00, m01, m02, m03, m10, m11, m12, m13, m20, m21, m22, m23, m30, m31, m32, m33)
```

<a id="sym-757666"></a>

## GfMatrix4d::GfMatrix4d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 97 · function

```
GfMatrix4d::GfMatrix4d(const double m[4][4])
```

Передаёт управление Set с аргументами m. Сам вызов записан как отдельная инструкция.

AST · строки 97–99

```
98 Вызывает Set(m)
```

<a id="sym-757667"></a>

## GfMatrix4d::GfMatrix4d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 103 · function

```
GfMatrix4d::GfMatrix4d(double s)
```

Передаёт управление SetDiagonal с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 103–105

```
104 Вызывает SetDiagonal(s)
```

<a id="sym-757668"></a>

## GfMatrix4d::GfMatrix4d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 109 · function

```
GfMatrix4d::GfMatrix4d(const GfVec4d & v)
```

Передаёт управление SetDiagonal с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 109–111

```
110 Вызывает SetDiagonal(v)
```

<a id="sym-757669"></a>

## GfMatrix4d::GfMatrix4d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 120 · prototype

```
GF_API GfMatrix4d::GfMatrix4d(const std::vector<std::vector<double>> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-757670"></a>

## GfMatrix4d::GfMatrix4d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 129 · prototype

```
GF_API GfMatrix4d::GfMatrix4d(const std::vector<std::vector<float>> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-757671"></a>

## GfMatrix4d::GfMatrix4d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 138 · prototype

```
GF_API GfMatrix4d::GfMatrix4d(const std::vector<double> & r0,const std::vector<double> & r1,const std::vector<double> & r2,const std::vector<double> & r3)
```

Реализация для этой записи пока не установлена.

<a id="sym-757672"></a>

## GfMatrix4d::GfMatrix4d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 150 · prototype

```
GF_API GfMatrix4d::GfMatrix4d(const std::vector<float> & r0,const std::vector<float> & r1,const std::vector<float> & r2,const std::vector<float> & r3)
```

Реализация для этой записи пока не установлена.

<a id="sym-757673"></a>

## GfMatrix4d::GfMatrix4d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 158 · prototype

```
GF_API GfMatrix4d::GfMatrix4d(const GfRotation & rotate,const GfVec3d & translate)
```

Реализация для этой записи пока не установлена.

<a id="sym-757674"></a>

## GfMatrix4d::GfMatrix4d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 164 · prototype

```
GF_API GfMatrix4d::GfMatrix4d(const GfMatrix3d & rotmx,const GfVec3d & translate)
```

Реализация для этой записи пока не установлена.

<a id="sym-757675"></a>

## GfMatrix4d::GfMatrix4d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 168 · prototype

```
GF_API GfMatrix4d::GfMatrix4d(const class GfMatrix4f & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-757676"></a>

## GfMatrix4d::SetRow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 171 · function

```
void GfMatrix4d::SetRow(int i,const GfVec4d & v)
```

AST · строки 171–176

```
172 Записывает в _mtx[i][0] значение v[0]
173 Записывает в _mtx[i][1] значение v[1]
174 Записывает в _mtx[i][2] значение v[2]
175 Записывает в _mtx[i][3] значение v[3]
```

<a id="sym-757677"></a>

## GfMatrix4d::SetColumn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 179 · function

```
void GfMatrix4d::SetColumn(int i,const GfVec4d & v)
```

AST · строки 179–184

```
180 Записывает в _mtx[0][i] значение v[0]
181 Записывает в _mtx[1][i] значение v[1]
182 Записывает в _mtx[2][i] значение v[2]
183 Записывает в _mtx[3][i] значение v[3]
```

<a id="sym-757678"></a>

## GfMatrix4d::GetRow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 187 · function

```
GfVec4d GfMatrix4d::GetRow(int i) const
```

Возвращает результат GfVec4d с аргументами _mtx[i][0], _mtx[i][1], _mtx[i][2], _mtx[i][3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–189

```
188 Возвращает GfVec4d(_mtx[i][0], _mtx[i][1], _mtx[i][2], _mtx[i][3])
```

<a id="sym-757679"></a>

## GfMatrix4d::GetColumn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 192 · function

```
GfVec4d GfMatrix4d::GetColumn(int i) const
```

Возвращает результат GfVec4d с аргументами _mtx[0][i], _mtx[1][i], _mtx[2][i], _mtx[3][i]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–194

```
193 Возвращает GfVec4d(_mtx[0][i], _mtx[1][i], _mtx[2][i], _mtx[3][i])
```

<a id="sym-757680"></a>

## GfMatrix4d::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 199 · function

```
GfMatrix4d & GfMatrix4d::Set(double m00,double m01,double m02,double m03,double m10,double m11,double m12,double m13,double m20,double m21,double m22,double m23,double m30,double m31,double m32,double m33)
```

Границы Ctags · строки 199–208

```
203 Записывает в _mtx[0][0] значение m00
203 Записывает в _mtx[0][1] значение m01
203 Записывает в _mtx[0][2] значение m02
203 Записывает в _mtx[0][3] значение m03
204 Записывает в _mtx[1][0] значение m10
204 Записывает в _mtx[1][1] значение m11
204 Записывает в _mtx[1][2] значение m12
204 Записывает в _mtx[1][3] значение m13
205 Записывает в _mtx[2][0] значение m20
205 Записывает в _mtx[2][1] значение m21
205 Записывает в _mtx[2][2] значение m22
205 Записывает в _mtx[2][3] значение m23
206 Записывает в _mtx[3][0] значение m30
206 Записывает в _mtx[3][1] значение m31
206 Записывает в _mtx[3][2] значение m32
206 Записывает в _mtx[3][3] значение m33
207 Возвращает *this
```

<a id="sym-757681"></a>

## GfMatrix4d::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 212 · function

```
GfMatrix4d & GfMatrix4d::Set(const double m[4][4])
```

Границы Ctags · строки 212–230

```
213 Записывает в _mtx[0][0] значение m[0][0]
214 Записывает в _mtx[0][1] значение m[0][1]
215 Записывает в _mtx[0][2] значение m[0][2]
216 Записывает в _mtx[0][3] значение m[0][3]
217 Записывает в _mtx[1][0] значение m[1][0]
218 Записывает в _mtx[1][1] значение m[1][1]
219 Записывает в _mtx[1][2] значение m[1][2]
220 Записывает в _mtx[1][3] значение m[1][3]
221 Записывает в _mtx[2][0] значение m[2][0]
222 Записывает в _mtx[2][1] значение m[2][1]
223 Записывает в _mtx[2][2] значение m[2][2]
224 Записывает в _mtx[2][3] значение m[2][3]
225 Записывает в _mtx[3][0] значение m[3][0]
226 Записывает в _mtx[3][1] значение m[3][1]
227 Записывает в _mtx[3][2] значение m[3][2]
228 Записывает в _mtx[3][3] значение m[3][3]
229 Возвращает *this
```

<a id="sym-757682"></a>

## GfMatrix4d::SetIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 233 · function

```
GfMatrix4d & GfMatrix4d::SetIdentity()
```

Возвращает результат SetDiagonal с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 233–235

```
234 Возвращает SetDiagonal(1)
```

<a id="sym-757683"></a>

## GfMatrix4d::SetZero

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 238 · function

```
GfMatrix4d & GfMatrix4d::SetZero()
```

Возвращает результат SetDiagonal с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 238–240

```
239 Возвращает SetDiagonal(0)
```

<a id="sym-757684"></a>

## GfMatrix4d::SetDiagonal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 244 · prototype

```
GF_API GfMatrix4d & GfMatrix4d::SetDiagonal(double s)
```

Реализация для этой записи пока не установлена.

<a id="sym-757685"></a>

## GfMatrix4d::SetDiagonal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 248 · prototype

```
GF_API GfMatrix4d & GfMatrix4d::SetDiagonal(const GfVec4d &)
```

Реализация для этой записи пока не установлена.

<a id="sym-757686"></a>

## GfMatrix4d::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 253 · prototype

```
GF_API double * GfMatrix4d::Get(double m[4][4]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757687"></a>

## GfMatrix4d::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 257 · function

```
double * GfMatrix4d::data()
```

Возвращает результат _mtx.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–259

```
258 Возвращает _mtx.GetData()
```

<a id="sym-757688"></a>

## GfMatrix4d::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 263 · function

```
const double * GfMatrix4d::data() const
```

Возвращает результат _mtx.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–265

```
264 Возвращает _mtx.GetData()
```

<a id="sym-757689"></a>

## GfMatrix4d::GetArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 268 · function

```
double * GfMatrix4d::GetArray()
```

Возвращает результат _mtx.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–270

```
269 Возвращает _mtx.GetData()
```

<a id="sym-757690"></a>

## GfMatrix4d::GetArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 273 · function

```
const double * GfMatrix4d::GetArray() const
```

Возвращает результат _mtx.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–275

```
274 Возвращает _mtx.GetData()
```

<a id="sym-757691"></a>

## GfMatrix4d::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 280 · function

```
double * GfMatrix4d::operator [](int i)
```

Возвращает результат индексирования _mtx значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _mtx.

AST · строки 280–280

```
280 Возвращает _mtx[i]
```

<a id="sym-757692"></a>

## GfMatrix4d::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 285 · function

```
const double * GfMatrix4d::operator [](int i) const
```

Возвращает результат индексирования _mtx значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _mtx.

AST · строки 285–285

```
285 Возвращает _mtx[i]
```

<a id="sym-757693"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 288 · function

```
size_t hash_value(GfMatrix4d const & m)
```

Возвращает результат TfHash::Combine с аргументами  m._mtx[0][0], m._mtx[0][1], m._mtx[0][2], m._mtx[0][3], m._mtx[1][0], m._mtx[1][1], m._mtx[1][2], m._mtx[1][3], m._mtx[2][0], m._mtx[2][1], m._mtx[2][2], m._mtx[2][3], m._mtx[3][0], m._mtx[3][1], m._mtx[3][2], m._mtx[3][3] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–307

```
289 Возвращает TfHash::Combine( m._mtx[0][0], m._mtx[0][1], m._mtx[0][2], m._mtx[0][3], m._mtx[1][0], m._mtx[1][1], m._mtx[1][2], m._mtx[1][3], m._mtx[2][0], m._mtx[2][1], m._mtx[2][2], m._mtx[2][3], m._mtx[3][0], m._mtx[3][1], m._mtx[3][2], m._mtx[3][3] )
```

<a id="sym-757694"></a>

## GfMatrix4d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 312 · prototype

```
GF_API bool GfMatrix4d::operator ==(const GfMatrix4d & m) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757695"></a>

## GfMatrix4d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 317 · prototype

```
GF_API bool GfMatrix4d::operator ==(const GfMatrix4f & m) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757696"></a>

## GfMatrix4d::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 321 · function

```
bool GfMatrix4d::operator !=(const GfMatrix4d & m) const
```

AST · строки 321–323

```
322 Возвращает !(*this == m)
```

<a id="sym-757697"></a>

## GfMatrix4d::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 327 · function

```
bool GfMatrix4d::operator !=(const GfMatrix4f & m) const
```

AST · строки 327–329

```
328 Возвращает !(*this == m)
```

<a id="sym-757698"></a>

## GfMatrix4d::GetTranspose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 333 · prototype

```
GF_API GfMatrix4d GfMatrix4d::GetTranspose() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757699"></a>

## GfMatrix4d::GetInverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 341 · prototype

```
GF_API GfMatrix4d GfMatrix4d::GetInverse(double * det=NULL,double eps=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757700"></a>

## GfMatrix4d::GetDeterminant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 345 · prototype

```
GF_API double GfMatrix4d::GetDeterminant() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757701"></a>

## GfMatrix4d::SetRow3

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 349 · function

```
void GfMatrix4d::SetRow3(int i,const GfVec3d & v)
```

AST · строки 349–353

```
350 Записывает в _mtx[i][0] значение v[0]
351 Записывает в _mtx[i][1] значение v[1]
352 Записывает в _mtx[i][2] значение v[2]
```

<a id="sym-757702"></a>

## GfMatrix4d::GetRow3

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 356 · function

```
GfVec3d GfMatrix4d::GetRow3(int i) const
```

Возвращает результат GfVec3d с аргументами _mtx[i][0], _mtx[i][1], _mtx[i][2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–358

```
357 Возвращает GfVec3d(_mtx[i][0], _mtx[i][1], _mtx[i][2])
```

<a id="sym-757703"></a>

## GfMatrix4d::GetDeterminant3

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 363 · function

```
double GfMatrix4d::GetDeterminant3() const
```

Возвращает результат _GetDeterminant3 с аргументами 0, 1, 2, 0, 1, 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–365

```
364 Возвращает _GetDeterminant3(0, 1, 2, 0, 1, 2)
```

<a id="sym-757704"></a>

## GfMatrix4d::HasOrthogonalRows3

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 370 · function

```
bool GfMatrix4d::HasOrthogonalRows3() const
```

AST · строки 370–377

```
373 Объявляет — GfVec3d axis0(GetRow3(0)), axis1(GetRow3(1)), axis2(GetRow3(2));
374 Возвращает (GfAbs(GfDot(axis0, axis1)) < GF_MIN_ORTHO_TOLERANCE && GfAbs(GfDot(axis0, axis2)) < GF_MIN_ORTHO_TOLERANCE && GfAbs(GfDot(axis1, axis2)) < GF_MIN_ORTHO_TOLERANCE)
```

<a id="sym-757705"></a>

## GfMatrix4d::Orthonormalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 388 · prototype

```
GF_API bool GfMatrix4d::Orthonormalize(bool issueWarning=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-757706"></a>

## GfMatrix4d::GetOrthonormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 392 · prototype

```
GF_API GfMatrix4d GfMatrix4d::GetOrthonormalized(bool issueWarning=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757707"></a>

## GfMatrix4d::GetHandedness

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 398 · prototype

```
GF_API double GfMatrix4d::GetHandedness() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757708"></a>

## GfMatrix4d::IsRightHanded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 402 · function

```
bool GfMatrix4d::IsRightHanded() const
```

AST · строки 402–404

```
403 Возвращает GetHandedness() == 1.0
```

<a id="sym-757709"></a>

## GfMatrix4d::IsLeftHanded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 408 · function

```
bool GfMatrix4d::IsLeftHanded() const
```

AST · строки 408–410

```
409 Возвращает GetHandedness() == -1.0
```

<a id="sym-757710"></a>

## GfMatrix4d::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 414 · prototype

```
GF_API GfMatrix4d & GfMatrix4d::operator *=(const GfMatrix4d & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-757711"></a>

## GfMatrix4d::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 418 · prototype

```
GF_API GfMatrix4d & GfMatrix4d::operator *=(double)
```

Реализация для этой записи пока не установлена.

<a id="sym-757712"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 421 · function

```
GfMatrix4d operator *(const GfMatrix4d & m1,double d)
```

AST · строки 421–425

```
423 Объявляет — GfMatrix4d m = m1;
424 Возвращает m *= d
```

<a id="sym-757713"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 429 · function

```
GfMatrix4d operator *(double d,const GfMatrix4d & m)
```

AST · строки 429–432

```
431 Возвращает m * d
```

<a id="sym-757714"></a>

## GfMatrix4d::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 436 · prototype

```
GF_API GfMatrix4d & GfMatrix4d::operator +=(const GfMatrix4d & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-757715"></a>

## GfMatrix4d::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 440 · prototype

```
GF_API GfMatrix4d & GfMatrix4d::operator -=(const GfMatrix4d & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-757716"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 447 · function

```
GfMatrix4d operator +(const GfMatrix4d & m1,const GfMatrix4d & m2)
```

AST · строки 447–452

```
449 Объявляет — GfMatrix4d tmp(m1);
450 Обновляет tmp операцией += с m2
451 Возвращает tmp
```

<a id="sym-757717"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 455 · function

```
GfMatrix4d operator -(const GfMatrix4d & m1,const GfMatrix4d & m2)
```

AST · строки 455–460

```
457 Объявляет — GfMatrix4d tmp(m1);
458 Обновляет tmp операцией -= с m2
459 Возвращает tmp
```

<a id="sym-757718"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 463 · function

```
GfMatrix4d operator *(const GfMatrix4d & m1,const GfMatrix4d & m2)
```

AST · строки 463–468

```
465 Объявляет — GfMatrix4d tmp(m1);
466 Обновляет tmp операцией *= с m2
467 Возвращает tmp
```

<a id="sym-757719"></a>

## operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 471 · function

```
GfMatrix4d operator /(const GfMatrix4d & m1,const GfMatrix4d & m2)
```

AST · строки 471–474

```
473 Возвращает (m1 * m2.GetInverse())
```

<a id="sym-757720"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 477 · function

```
GfVec4d operator *(const GfMatrix4d & m,const GfVec4d & vec)
```

Возвращает результат GfVec4d с аргументами vec[0] * m._mtx[0][0] + vec[1] * m._mtx[0][1] + vec[2] * m._mtx[0][2] + vec[3] * m._mtx[0][3], vec[0] * m._mtx[1][0] + vec[1] * m._mtx[1][1] + vec[2] * m._mtx[1][2] + vec[3] * m._mtx[1][3], vec[0] * m._mtx[2][0] + vec[1] * m._mtx[2][1] + vec[2] * m._mtx[2][2] + vec[3] * m._mtx[2][3], vec[0] * m._mtx[3][0] + vec[1] * m._mtx[3][1] + vec[2] * m._mtx[3][2] + vec[3] * m._mtx[3][3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–482

```
478 Возвращает GfVec4d(vec[0] * m._mtx[0][0] + vec[1] * m._mtx[0][1] + vec[2] * m._mtx[0][2] + vec[3] * m._mtx[0][3], vec[0] * m._mtx[1][0] + vec[1] * m._mtx[1][1] + vec[2] * m._mtx[1][2] + vec[3] * m._mtx[1][3], vec[0] * m._mtx[2][0] + vec[1] * m._mtx[2][1] + vec[2] * m._mtx[2][2] + vec[3] * m._mtx[2][3], vec[0] * m._mtx[3][0] + vec[1] * m._mtx[3][1] + vec[2] * m._mtx[3][2] + vec[3] * m._mtx[3][3])
```

<a id="sym-757721"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 485 · function

```
GfVec4d operator *(const GfVec4d & vec,const GfMatrix4d & m)
```

Возвращает результат GfVec4d с аргументами vec[0] * m._mtx[0][0] + vec[1] * m._mtx[1][0] + vec[2] * m._mtx[2][0] + vec[3] * m._mtx[3][0], vec[0] * m._mtx[0][1] + vec[1] * m._mtx[1][1] + vec[2] * m._mtx[2][1] + vec[3] * m._mtx[3][1], vec[0] * m._mtx[0][2] + vec[1] * m._mtx[1][2] + vec[2] * m._mtx[2][2] + vec[3] * m._mtx[3][2], vec[0] * m._mtx[0][3] + vec[1] * m._mtx[1][3] + vec[2] * m._mtx[2][3] + vec[3] * m._mtx[3][3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 485–490

```
486 Возвращает GfVec4d(vec[0] * m._mtx[0][0] + vec[1] * m._mtx[1][0] + vec[2] * m._mtx[2][0] + vec[3] * m._mtx[3][0], vec[0] * m._mtx[0][1] + vec[1] * m._mtx[1][1] + vec[2] * m._mtx[2][1] + vec[3] * m._mtx[3][1], vec[0] * m._mtx[0][2] + vec[1] * m._mtx[1][2] + vec[2] * m._mtx[2][2] + vec[3] * m._mtx[3][2], vec[0] * m._mtx[0][3] + vec[1] * m._mtx[1][3] + vec[2] * m._mtx[2][3] + vec[3] * m._mtx[3][3])
```

<a id="sym-757722"></a>

## GfMatrix4d::SetScale

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 494 · prototype

```
GF_API GfMatrix4d & GfMatrix4d::SetScale(double scaleFactor)
```

Реализация для этой записи пока не установлена.

<a id="sym-757723"></a>

## GfMatrix4d::RemoveScaleShear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 500 · prototype

```
GF_API GfMatrix4d GfMatrix4d::RemoveScaleShear() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757724"></a>

## GfMatrix4d::SetRotate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 508 · prototype

```
GF_API GfMatrix4d & GfMatrix4d::SetRotate(const GfQuatd & rot)
```

Реализация для этой записи пока не установлена.

<a id="sym-757725"></a>

## GfMatrix4d::SetRotateOnly

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 513 · prototype

```
GF_API GfMatrix4d & GfMatrix4d::SetRotateOnly(const GfQuatd & rot)
```

Реализация для этой записи пока не установлена.

<a id="sym-757726"></a>

## GfMatrix4d::SetRotate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 518 · prototype

```
GF_API GfMatrix4d & GfMatrix4d::SetRotate(const GfRotation & rot)
```

Реализация для этой записи пока не установлена.

<a id="sym-757727"></a>

## GfMatrix4d::SetRotateOnly

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 523 · prototype

```
GF_API GfMatrix4d & GfMatrix4d::SetRotateOnly(const GfRotation & rot)
```

Реализация для этой записи пока не установлена.

<a id="sym-757728"></a>

## GfMatrix4d::SetRotate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 528 · prototype

```
GF_API GfMatrix4d & GfMatrix4d::SetRotate(const GfMatrix3d & mx)
```

Реализация для этой записи пока не установлена.

<a id="sym-757729"></a>

## GfMatrix4d::SetRotateOnly

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 533 · prototype

```
GF_API GfMatrix4d & GfMatrix4d::SetRotateOnly(const GfMatrix3d & mx)
```

Реализация для этой записи пока не установлена.

<a id="sym-757730"></a>

## GfMatrix4d::SetScale

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 538 · prototype

```
GF_API GfMatrix4d & GfMatrix4d::SetScale(const GfVec3d & scaleFactors)
```

Реализация для этой записи пока не установлена.

<a id="sym-757731"></a>

## GfMatrix4d::SetTranslate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 543 · prototype

```
GF_API GfMatrix4d & GfMatrix4d::SetTranslate(const GfVec3d & trans)
```

Реализация для этой записи пока не установлена.

<a id="sym-757732"></a>

## GfMatrix4d::SetTranslateOnly

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 548 · prototype

```
GF_API GfMatrix4d & GfMatrix4d::SetTranslateOnly(const GfVec3d & t)
```

Реализация для этой записи пока не установлена.

<a id="sym-757733"></a>

## GfMatrix4d::SetTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 553 · prototype

```
GF_API GfMatrix4d & GfMatrix4d::SetTransform(const GfRotation & rotate,const GfVec3d & translate)
```

Реализация для этой записи пока не установлена.

<a id="sym-757734"></a>

## GfMatrix4d::SetTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 559 · prototype

```
GF_API GfMatrix4d & GfMatrix4d::SetTransform(const GfMatrix3d & rotmx,const GfVec3d & translate)
```

Реализация для этой записи пока не установлена.

<a id="sym-757735"></a>

## GfMatrix4d::SetLookAt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 568 · prototype

```
GF_API GfMatrix4d & GfMatrix4d::SetLookAt(const GfVec3d & eyePoint,const GfVec3d & centerPoint,const GfVec3d & upDirection)
```

Реализация для этой записи пока не установлена.

<a id="sym-757736"></a>

## GfMatrix4d::SetLookAt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 578 · prototype

```
GF_API GfMatrix4d & GfMatrix4d::SetLookAt(const GfVec3d & eyePoint,const GfRotation & orientation)
```

Реализация для этой записи пока не установлена.

<a id="sym-757737"></a>

## GfMatrix4d::Factor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 596 · prototype

```
GF_API bool GfMatrix4d::Factor(GfMatrix4d * r,GfVec3d * s,GfMatrix4d * u,GfVec3d * t,GfMatrix4d * p,double eps=1e-10) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757738"></a>

## GfMatrix4d::ExtractTranslation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 602 · function

```
GfVec3d GfMatrix4d::ExtractTranslation() const
```

Возвращает результат GfVec3d с аргументами _mtx[3][0], _mtx[3][1], _mtx[3][2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 602–604

```
603 Возвращает GfVec3d(_mtx[3][0], _mtx[3][1], _mtx[3][2])
```

<a id="sym-757739"></a>

## GfMatrix4d::ExtractRotation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 612 · prototype

```
GF_API GfRotation GfMatrix4d::ExtractRotation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757740"></a>

## GfMatrix4d::ExtractRotationQuat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 620 · prototype

```
GF_API GfQuatd GfMatrix4d::ExtractRotationQuat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757741"></a>

## GfMatrix4d::DecomposeRotation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 628 · prototype

```
GF_API GfVec3d GfMatrix4d::DecomposeRotation(const GfVec3d & axis0,const GfVec3d & axis1,const GfVec3d & axis2) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757742"></a>

## GfMatrix4d::ExtractRotationMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 638 · prototype

```
GF_API GfMatrix3d GfMatrix4d::ExtractRotationMatrix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757743"></a>

## GfMatrix4d::Transform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 643 · function

```
GfVec3d GfMatrix4d::Transform(const GfVec3d & vec) const
```

AST · строки 643–649

```
644 Возвращает GfProject(GfVec4d( vec[0] * _mtx[0][0] + vec[1] * _mtx[1][0] + vec[2] * _mtx[2][0] + _mtx[3][0], vec[0] * _mtx[0][1] + vec[1] * _mtx[1][1] + vec[2] * _mtx[2][1] + _mtx[3][1], vec[0] * _mtx[0][2] + vec[1] * _mtx[1][2] + vec[2] * _mtx[2][2] + _mtx[3][2], vec[0] * _mtx[0][3] + vec[1] * _mtx[1][3] + vec[2] * _mtx[2][3] + _mtx[3][3]))
```

<a id="sym-757744"></a>

## GfMatrix4d::TransformDir

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 655 · function

```
GfVec3d GfMatrix4d::TransformDir(const GfVec3d & vec) const
```

Возвращает результат GfVec3d с аргументами  vec[0] * _mtx[0][0] + vec[1] * _mtx[1][0] + vec[2] * _mtx[2][0], vec[0] * _mtx[0][1] + vec[1] * _mtx[1][1] + vec[2] * _mtx[2][1], vec[0] * _mtx[0][2] + vec[1] * _mtx[1][2] + vec[2] * _mtx[2][2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 655–660

```
656 Возвращает GfVec3d( vec[0] * _mtx[0][0] + vec[1] * _mtx[1][0] + vec[2] * _mtx[2][0], vec[0] * _mtx[0][1] + vec[1] * _mtx[1][1] + vec[2] * _mtx[2][1], vec[0] * _mtx[0][2] + vec[1] * _mtx[1][2] + vec[2] * _mtx[2][2])
```

<a id="sym-757745"></a>

## GfMatrix4d::TransformAffine

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 666 · function

```
GfVec3d GfMatrix4d::TransformAffine(const GfVec3d & vec) const
```

Возвращает результат GfVec3d с аргументами  vec[0] * _mtx[0][0] + vec[1] * _mtx[1][0] + vec[2] * _mtx[2][0] + _mtx[3][0], vec[0] * _mtx[0][1] + vec[1] * _mtx[1][1] + vec[2] * _mtx[2][1] + _mtx[3][1], vec[0] * _mtx[0][2] + vec[1] * _mtx[1][2] + vec[2] * _mtx[2][2] + _mtx[3][2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 666–671

```
667 Возвращает GfVec3d( vec[0] * _mtx[0][0] + vec[1] * _mtx[1][0] + vec[2] * _mtx[2][0] + _mtx[3][0], vec[0] * _mtx[0][1] + vec[1] * _mtx[1][1] + vec[2] * _mtx[2][1] + _mtx[3][1], vec[0] * _mtx[0][2] + vec[1] * _mtx[1][2] + vec[2] * _mtx[2][2] + _mtx[3][2])
```

<a id="sym-757746"></a>

## GfMatrix4d::_GetDeterminant3

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 678 · prototype

```
GF_API double GfMatrix4d::_GetDeterminant3(size_t row1,size_t row2,size_t row3,size_t col1,size_t col2,size_t col3) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757747"></a>

## GfMatrix4d::_Jacobi3

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 682 · prototype

```
void GfMatrix4d::_Jacobi3(GfVec3d * eigenvalues,GfVec3d eigenvectors[3]) const
```

Комментарий исходника

```
Diagonalizes the upper 3x3 matrix of a matrix known to be symmetric.
```

<a id="sym-757748"></a>

## GfMatrix4d::_SetRotateFromQuat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 686 · prototype

```
void GfMatrix4d::_SetRotateFromQuat(double r,const GfVec3d & i)
```

Комментарий исходника

```
Set the 3x3 submatrix to the rotation given by a quaternion,
defined by the real component \p r and imaginary components \p i.
```

<a id="sym-757749"></a>

## GfIsClose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 702 · prototype

```
GF_API bool GfIsClose(GfMatrix4d const & m1,GfMatrix4d const & m2,double tolerance)
```

Реализация для этой записи пока не установлена.

<a id="sym-757750"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4d.h, строка 706 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,GfMatrix4d const &)
```

Комментарий исходника

```
Output a GfMatrix4d
\ingroup group_gf_DebuggingOutput
```

<a id="sym-757751"></a>

## GfMatrix4f::GfMatrix4f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 80 · prototype

```
GfMatrix4f::GfMatrix4f()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-757752"></a>

## GfMatrix4f::GfMatrix4f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 85 · function

```
GfMatrix4f::GfMatrix4f(float m00,float m01,float m02,float m03,float m10,float m11,float m12,float m13,float m20,float m21,float m22,float m23,float m30,float m31,float m32,float m33)
```

Передаёт управление Set с аргументами m00, m01, m02, m03, m10, m11, m12, m13, m20, m21, m22, m23, m30, m31, m32, m33. Сам вызов записан как отдельная инструкция.

AST · строки 85–93

```
89 Вызывает Set(m00, m01, m02, m03, m10, m11, m12, m13, m20, m21, m22, m23, m30, m31, m32, m33)
```

<a id="sym-757753"></a>

## GfMatrix4f::GfMatrix4f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 97 · function

```
GfMatrix4f::GfMatrix4f(const float m[4][4])
```

Передаёт управление Set с аргументами m. Сам вызов записан как отдельная инструкция.

AST · строки 97–99

```
98 Вызывает Set(m)
```

<a id="sym-757754"></a>

## GfMatrix4f::GfMatrix4f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 103 · function

```
GfMatrix4f::GfMatrix4f(float s)
```

Передаёт управление SetDiagonal с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 103–105

```
104 Вызывает SetDiagonal(s)
```

<a id="sym-757755"></a>

## GfMatrix4f::GfMatrix4f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 109 · function

```
GfMatrix4f::GfMatrix4f(const GfVec4f & v)
```

Передаёт управление SetDiagonal с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 109–111

```
110 Вызывает SetDiagonal(v)
```

<a id="sym-757756"></a>

## GfMatrix4f::GfMatrix4f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 120 · prototype

```
GF_API GfMatrix4f::GfMatrix4f(const std::vector<std::vector<double>> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-757757"></a>

## GfMatrix4f::GfMatrix4f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 129 · prototype

```
GF_API GfMatrix4f::GfMatrix4f(const std::vector<std::vector<float>> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-757758"></a>

## GfMatrix4f::GfMatrix4f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 138 · prototype

```
GF_API GfMatrix4f::GfMatrix4f(const std::vector<double> & r0,const std::vector<double> & r1,const std::vector<double> & r2,const std::vector<double> & r3)
```

Реализация для этой записи пока не установлена.

<a id="sym-757759"></a>

## GfMatrix4f::GfMatrix4f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 150 · prototype

```
GF_API GfMatrix4f::GfMatrix4f(const std::vector<float> & r0,const std::vector<float> & r1,const std::vector<float> & r2,const std::vector<float> & r3)
```

Реализация для этой записи пока не установлена.

<a id="sym-757760"></a>

## GfMatrix4f::GfMatrix4f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 158 · prototype

```
GF_API GfMatrix4f::GfMatrix4f(const GfRotation & rotate,const GfVec3f & translate)
```

Реализация для этой записи пока не установлена.

<a id="sym-757761"></a>

## GfMatrix4f::GfMatrix4f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 164 · prototype

```
GF_API GfMatrix4f::GfMatrix4f(const GfMatrix3f & rotmx,const GfVec3f & translate)
```

Реализация для этой записи пока не установлена.

<a id="sym-757762"></a>

## GfMatrix4f::GfMatrix4f

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 168 · prototype

```
GF_API GfMatrix4f::GfMatrix4f(const class GfMatrix4d & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-757763"></a>

## GfMatrix4f::SetRow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 171 · function

```
void GfMatrix4f::SetRow(int i,const GfVec4f & v)
```

AST · строки 171–176

```
172 Записывает в _mtx[i][0] значение v[0]
173 Записывает в _mtx[i][1] значение v[1]
174 Записывает в _mtx[i][2] значение v[2]
175 Записывает в _mtx[i][3] значение v[3]
```

<a id="sym-757764"></a>

## GfMatrix4f::SetColumn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 179 · function

```
void GfMatrix4f::SetColumn(int i,const GfVec4f & v)
```

AST · строки 179–184

```
180 Записывает в _mtx[0][i] значение v[0]
181 Записывает в _mtx[1][i] значение v[1]
182 Записывает в _mtx[2][i] значение v[2]
183 Записывает в _mtx[3][i] значение v[3]
```

<a id="sym-757765"></a>

## GfMatrix4f::GetRow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 187 · function

```
GfVec4f GfMatrix4f::GetRow(int i) const
```

Возвращает результат GfVec4f с аргументами _mtx[i][0], _mtx[i][1], _mtx[i][2], _mtx[i][3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–189

```
188 Возвращает GfVec4f(_mtx[i][0], _mtx[i][1], _mtx[i][2], _mtx[i][3])
```

<a id="sym-757766"></a>

## GfMatrix4f::GetColumn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 192 · function

```
GfVec4f GfMatrix4f::GetColumn(int i) const
```

Возвращает результат GfVec4f с аргументами _mtx[0][i], _mtx[1][i], _mtx[2][i], _mtx[3][i]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–194

```
193 Возвращает GfVec4f(_mtx[0][i], _mtx[1][i], _mtx[2][i], _mtx[3][i])
```

<a id="sym-757767"></a>

## GfMatrix4f::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 199 · function

```
GfMatrix4f & GfMatrix4f::Set(float m00,float m01,float m02,float m03,float m10,float m11,float m12,float m13,float m20,float m21,float m22,float m23,float m30,float m31,float m32,float m33)
```

Границы Ctags · строки 199–208

```
203 Записывает в _mtx[0][0] значение m00
203 Записывает в _mtx[0][1] значение m01
203 Записывает в _mtx[0][2] значение m02
203 Записывает в _mtx[0][3] значение m03
204 Записывает в _mtx[1][0] значение m10
204 Записывает в _mtx[1][1] значение m11
204 Записывает в _mtx[1][2] значение m12
204 Записывает в _mtx[1][3] значение m13
205 Записывает в _mtx[2][0] значение m20
205 Записывает в _mtx[2][1] значение m21
205 Записывает в _mtx[2][2] значение m22
205 Записывает в _mtx[2][3] значение m23
206 Записывает в _mtx[3][0] значение m30
206 Записывает в _mtx[3][1] значение m31
206 Записывает в _mtx[3][2] значение m32
206 Записывает в _mtx[3][3] значение m33
207 Возвращает *this
```

<a id="sym-757768"></a>

## GfMatrix4f::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 212 · function

```
GfMatrix4f & GfMatrix4f::Set(const float m[4][4])
```

Границы Ctags · строки 212–230

```
213 Записывает в _mtx[0][0] значение m[0][0]
214 Записывает в _mtx[0][1] значение m[0][1]
215 Записывает в _mtx[0][2] значение m[0][2]
216 Записывает в _mtx[0][3] значение m[0][3]
217 Записывает в _mtx[1][0] значение m[1][0]
218 Записывает в _mtx[1][1] значение m[1][1]
219 Записывает в _mtx[1][2] значение m[1][2]
220 Записывает в _mtx[1][3] значение m[1][3]
221 Записывает в _mtx[2][0] значение m[2][0]
222 Записывает в _mtx[2][1] значение m[2][1]
223 Записывает в _mtx[2][2] значение m[2][2]
224 Записывает в _mtx[2][3] значение m[2][3]
225 Записывает в _mtx[3][0] значение m[3][0]
226 Записывает в _mtx[3][1] значение m[3][1]
227 Записывает в _mtx[3][2] значение m[3][2]
228 Записывает в _mtx[3][3] значение m[3][3]
229 Возвращает *this
```

<a id="sym-757769"></a>

## GfMatrix4f::SetIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 233 · function

```
GfMatrix4f & GfMatrix4f::SetIdentity()
```

Возвращает результат SetDiagonal с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 233–235

```
234 Возвращает SetDiagonal(1)
```

<a id="sym-757770"></a>

## GfMatrix4f::SetZero

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 238 · function

```
GfMatrix4f & GfMatrix4f::SetZero()
```

Возвращает результат SetDiagonal с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 238–240

```
239 Возвращает SetDiagonal(0)
```

<a id="sym-757771"></a>

## GfMatrix4f::SetDiagonal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 244 · prototype

```
GF_API GfMatrix4f & GfMatrix4f::SetDiagonal(float s)
```

Реализация для этой записи пока не установлена.

<a id="sym-757772"></a>

## GfMatrix4f::SetDiagonal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 248 · prototype

```
GF_API GfMatrix4f & GfMatrix4f::SetDiagonal(const GfVec4f &)
```

Реализация для этой записи пока не установлена.

<a id="sym-757773"></a>

## GfMatrix4f::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 253 · prototype

```
GF_API float * GfMatrix4f::Get(float m[4][4]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757774"></a>

## GfMatrix4f::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 257 · function

```
float * GfMatrix4f::data()
```

Возвращает результат _mtx.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–259

```
258 Возвращает _mtx.GetData()
```

<a id="sym-757775"></a>

## GfMatrix4f::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 263 · function

```
const float * GfMatrix4f::data() const
```

Возвращает результат _mtx.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–265

```
264 Возвращает _mtx.GetData()
```

<a id="sym-757776"></a>

## GfMatrix4f::GetArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 268 · function

```
float * GfMatrix4f::GetArray()
```

Возвращает результат _mtx.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–270

```
269 Возвращает _mtx.GetData()
```

<a id="sym-757777"></a>

## GfMatrix4f::GetArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 273 · function

```
const float * GfMatrix4f::GetArray() const
```

Возвращает результат _mtx.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–275

```
274 Возвращает _mtx.GetData()
```

<a id="sym-757778"></a>

## GfMatrix4f::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 280 · function

```
float * GfMatrix4f::operator [](int i)
```

Возвращает результат индексирования _mtx значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _mtx.

AST · строки 280–280

```
280 Возвращает _mtx[i]
```

<a id="sym-757779"></a>

## GfMatrix4f::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 285 · function

```
const float * GfMatrix4f::operator [](int i) const
```

Возвращает результат индексирования _mtx значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _mtx.

AST · строки 285–285

```
285 Возвращает _mtx[i]
```

<a id="sym-757780"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 288 · function

```
size_t hash_value(GfMatrix4f const & m)
```

Возвращает результат TfHash::Combine с аргументами  m._mtx[0][0], m._mtx[0][1], m._mtx[0][2], m._mtx[0][3], m._mtx[1][0], m._mtx[1][1], m._mtx[1][2], m._mtx[1][3], m._mtx[2][0], m._mtx[2][1], m._mtx[2][2], m._mtx[2][3], m._mtx[3][0], m._mtx[3][1], m._mtx[3][2], m._mtx[3][3] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–307

```
289 Возвращает TfHash::Combine( m._mtx[0][0], m._mtx[0][1], m._mtx[0][2], m._mtx[0][3], m._mtx[1][0], m._mtx[1][1], m._mtx[1][2], m._mtx[1][3], m._mtx[2][0], m._mtx[2][1], m._mtx[2][2], m._mtx[2][3], m._mtx[3][0], m._mtx[3][1], m._mtx[3][2], m._mtx[3][3] )
```

<a id="sym-757781"></a>

## GfMatrix4f::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 312 · prototype

```
GF_API bool GfMatrix4f::operator ==(const GfMatrix4d & m) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757782"></a>

## GfMatrix4f::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 317 · prototype

```
GF_API bool GfMatrix4f::operator ==(const GfMatrix4f & m) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757783"></a>

## GfMatrix4f::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 321 · function

```
bool GfMatrix4f::operator !=(const GfMatrix4d & m) const
```

AST · строки 321–323

```
322 Возвращает !(*this == m)
```

<a id="sym-757784"></a>

## GfMatrix4f::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 327 · function

```
bool GfMatrix4f::operator !=(const GfMatrix4f & m) const
```

AST · строки 327–329

```
328 Возвращает !(*this == m)
```

<a id="sym-757785"></a>

## GfMatrix4f::GetTranspose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 333 · prototype

```
GF_API GfMatrix4f GfMatrix4f::GetTranspose() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757786"></a>

## GfMatrix4f::GetInverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 341 · prototype

```
GF_API GfMatrix4f GfMatrix4f::GetInverse(double * det=NULL,double eps=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757787"></a>

## GfMatrix4f::GetDeterminant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 345 · prototype

```
GF_API double GfMatrix4f::GetDeterminant() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757788"></a>

## GfMatrix4f::SetRow3

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 349 · function

```
void GfMatrix4f::SetRow3(int i,const GfVec3f & v)
```

AST · строки 349–353

```
350 Записывает в _mtx[i][0] значение v[0]
351 Записывает в _mtx[i][1] значение v[1]
352 Записывает в _mtx[i][2] значение v[2]
```

<a id="sym-757789"></a>

## GfMatrix4f::GetRow3

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 356 · function

```
GfVec3f GfMatrix4f::GetRow3(int i) const
```

Возвращает результат GfVec3f с аргументами _mtx[i][0], _mtx[i][1], _mtx[i][2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–358

```
357 Возвращает GfVec3f(_mtx[i][0], _mtx[i][1], _mtx[i][2])
```

<a id="sym-757790"></a>

## GfMatrix4f::GetDeterminant3

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 363 · function

```
double GfMatrix4f::GetDeterminant3() const
```

Возвращает результат _GetDeterminant3 с аргументами 0, 1, 2, 0, 1, 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–365

```
364 Возвращает _GetDeterminant3(0, 1, 2, 0, 1, 2)
```

<a id="sym-757791"></a>

## GfMatrix4f::HasOrthogonalRows3

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 370 · function

```
bool GfMatrix4f::HasOrthogonalRows3() const
```

AST · строки 370–377

```
373 Объявляет — GfVec3f axis0(GetRow3(0)), axis1(GetRow3(1)), axis2(GetRow3(2));
374 Возвращает (GfAbs(GfDot(axis0, axis1)) < GF_MIN_ORTHO_TOLERANCE && GfAbs(GfDot(axis0, axis2)) < GF_MIN_ORTHO_TOLERANCE && GfAbs(GfDot(axis1, axis2)) < GF_MIN_ORTHO_TOLERANCE)
```

<a id="sym-757792"></a>

## GfMatrix4f::Orthonormalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 388 · prototype

```
GF_API bool GfMatrix4f::Orthonormalize(bool issueWarning=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-757793"></a>

## GfMatrix4f::GetOrthonormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 392 · prototype

```
GF_API GfMatrix4f GfMatrix4f::GetOrthonormalized(bool issueWarning=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757794"></a>

## GfMatrix4f::GetHandedness

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 398 · prototype

```
GF_API double GfMatrix4f::GetHandedness() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757795"></a>

## GfMatrix4f::IsRightHanded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 402 · function

```
bool GfMatrix4f::IsRightHanded() const
```

AST · строки 402–404

```
403 Возвращает GetHandedness() == 1.0
```

<a id="sym-757796"></a>

## GfMatrix4f::IsLeftHanded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 408 · function

```
bool GfMatrix4f::IsLeftHanded() const
```

AST · строки 408–410

```
409 Возвращает GetHandedness() == -1.0
```

<a id="sym-757797"></a>

## GfMatrix4f::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 414 · prototype

```
GF_API GfMatrix4f & GfMatrix4f::operator *=(const GfMatrix4f & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-757798"></a>

## GfMatrix4f::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 418 · prototype

```
GF_API GfMatrix4f & GfMatrix4f::operator *=(double)
```

Реализация для этой записи пока не установлена.

<a id="sym-757799"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 421 · function

```
GfMatrix4f operator *(const GfMatrix4f & m1,double d)
```

AST · строки 421–425

```
423 Объявляет — GfMatrix4f m = m1;
424 Возвращает m *= d
```

<a id="sym-757800"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 429 · function

```
GfMatrix4f operator *(double d,const GfMatrix4f & m)
```

AST · строки 429–432

```
431 Возвращает m * d
```

<a id="sym-757801"></a>

## GfMatrix4f::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 436 · prototype

```
GF_API GfMatrix4f & GfMatrix4f::operator +=(const GfMatrix4f & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-757802"></a>

## GfMatrix4f::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 440 · prototype

```
GF_API GfMatrix4f & GfMatrix4f::operator -=(const GfMatrix4f & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-757803"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 447 · function

```
GfMatrix4f operator +(const GfMatrix4f & m1,const GfMatrix4f & m2)
```

AST · строки 447–452

```
449 Объявляет — GfMatrix4f tmp(m1);
450 Обновляет tmp операцией += с m2
451 Возвращает tmp
```

<a id="sym-757804"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 455 · function

```
GfMatrix4f operator -(const GfMatrix4f & m1,const GfMatrix4f & m2)
```

AST · строки 455–460

```
457 Объявляет — GfMatrix4f tmp(m1);
458 Обновляет tmp операцией -= с m2
459 Возвращает tmp
```

<a id="sym-757805"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 463 · function

```
GfMatrix4f operator *(const GfMatrix4f & m1,const GfMatrix4f & m2)
```

AST · строки 463–468

```
465 Объявляет — GfMatrix4f tmp(m1);
466 Обновляет tmp операцией *= с m2
467 Возвращает tmp
```

<a id="sym-757806"></a>

## operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 471 · function

```
GfMatrix4f operator /(const GfMatrix4f & m1,const GfMatrix4f & m2)
```

AST · строки 471–474

```
473 Возвращает (m1 * m2.GetInverse())
```

<a id="sym-757807"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 477 · function

```
GfVec4f operator *(const GfMatrix4f & m,const GfVec4f & vec)
```

Возвращает результат GfVec4f с аргументами vec[0] * m._mtx[0][0] + vec[1] * m._mtx[0][1] + vec[2] * m._mtx[0][2] + vec[3] * m._mtx[0][3], vec[0] * m._mtx[1][0] + vec[1] * m._mtx[1][1] + vec[2] * m._mtx[1][2] + vec[3] * m._mtx[1][3], vec[0] * m._mtx[2][0] + vec[1] * m._mtx[2][1] + vec[2] * m._mtx[2][2] + vec[3] * m._mtx[2][3], vec[0] * m._mtx[3][0] + vec[1] * m._mtx[3][1] + vec[2] * m._mtx[3][2] + vec[3] * m._mtx[3][3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–482

```
478 Возвращает GfVec4f(vec[0] * m._mtx[0][0] + vec[1] * m._mtx[0][1] + vec[2] * m._mtx[0][2] + vec[3] * m._mtx[0][3], vec[0] * m._mtx[1][0] + vec[1] * m._mtx[1][1] + vec[2] * m._mtx[1][2] + vec[3] * m._mtx[1][3], vec[0] * m._mtx[2][0] + vec[1] * m._mtx[2][1] + vec[2] * m._mtx[2][2] + vec[3] * m._mtx[2][3], vec[0] * m._mtx[3][0] + vec[1] * m._mtx[3][1] + vec[2] * m._mtx[3][2] + vec[3] * m._mtx[3][3])
```

<a id="sym-757808"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 485 · function

```
GfVec4f operator *(const GfVec4f & vec,const GfMatrix4f & m)
```

Возвращает результат GfVec4f с аргументами vec[0] * m._mtx[0][0] + vec[1] * m._mtx[1][0] + vec[2] * m._mtx[2][0] + vec[3] * m._mtx[3][0], vec[0] * m._mtx[0][1] + vec[1] * m._mtx[1][1] + vec[2] * m._mtx[2][1] + vec[3] * m._mtx[3][1], vec[0] * m._mtx[0][2] + vec[1] * m._mtx[1][2] + vec[2] * m._mtx[2][2] + vec[3] * m._mtx[3][2], vec[0] * m._mtx[0][3] + vec[1] * m._mtx[1][3] + vec[2] * m._mtx[2][3] + vec[3] * m._mtx[3][3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 485–490

```
486 Возвращает GfVec4f(vec[0] * m._mtx[0][0] + vec[1] * m._mtx[1][0] + vec[2] * m._mtx[2][0] + vec[3] * m._mtx[3][0], vec[0] * m._mtx[0][1] + vec[1] * m._mtx[1][1] + vec[2] * m._mtx[2][1] + vec[3] * m._mtx[3][1], vec[0] * m._mtx[0][2] + vec[1] * m._mtx[1][2] + vec[2] * m._mtx[2][2] + vec[3] * m._mtx[3][2], vec[0] * m._mtx[0][3] + vec[1] * m._mtx[1][3] + vec[2] * m._mtx[2][3] + vec[3] * m._mtx[3][3])
```

<a id="sym-757809"></a>

## GfMatrix4f::SetScale

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 494 · prototype

```
GF_API GfMatrix4f & GfMatrix4f::SetScale(float scaleFactor)
```

Реализация для этой записи пока не установлена.

<a id="sym-757810"></a>

## GfMatrix4f::RemoveScaleShear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 500 · prototype

```
GF_API GfMatrix4f GfMatrix4f::RemoveScaleShear() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757811"></a>

## GfMatrix4f::SetRotate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 508 · prototype

```
GF_API GfMatrix4f & GfMatrix4f::SetRotate(const GfQuatf & rot)
```

Реализация для этой записи пока не установлена.

<a id="sym-757812"></a>

## GfMatrix4f::SetRotateOnly

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 513 · prototype

```
GF_API GfMatrix4f & GfMatrix4f::SetRotateOnly(const GfQuatf & rot)
```

Реализация для этой записи пока не установлена.

<a id="sym-757813"></a>

## GfMatrix4f::SetRotate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 518 · prototype

```
GF_API GfMatrix4f & GfMatrix4f::SetRotate(const GfRotation & rot)
```

Реализация для этой записи пока не установлена.

<a id="sym-757814"></a>

## GfMatrix4f::SetRotateOnly

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 523 · prototype

```
GF_API GfMatrix4f & GfMatrix4f::SetRotateOnly(const GfRotation & rot)
```

Реализация для этой записи пока не установлена.

<a id="sym-757815"></a>

## GfMatrix4f::SetRotate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 528 · prototype

```
GF_API GfMatrix4f & GfMatrix4f::SetRotate(const GfMatrix3f & mx)
```

Реализация для этой записи пока не установлена.

<a id="sym-757816"></a>

## GfMatrix4f::SetRotateOnly

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 533 · prototype

```
GF_API GfMatrix4f & GfMatrix4f::SetRotateOnly(const GfMatrix3f & mx)
```

Реализация для этой записи пока не установлена.

<a id="sym-757817"></a>

## GfMatrix4f::SetScale

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 538 · prototype

```
GF_API GfMatrix4f & GfMatrix4f::SetScale(const GfVec3f & scaleFactors)
```

Реализация для этой записи пока не установлена.

<a id="sym-757818"></a>

## GfMatrix4f::SetTranslate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 543 · prototype

```
GF_API GfMatrix4f & GfMatrix4f::SetTranslate(const GfVec3f & trans)
```

Реализация для этой записи пока не установлена.

<a id="sym-757819"></a>

## GfMatrix4f::SetTranslateOnly

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 548 · prototype

```
GF_API GfMatrix4f & GfMatrix4f::SetTranslateOnly(const GfVec3f & t)
```

Реализация для этой записи пока не установлена.

<a id="sym-757820"></a>

## GfMatrix4f::SetTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 553 · prototype

```
GF_API GfMatrix4f & GfMatrix4f::SetTransform(const GfRotation & rotate,const GfVec3f & translate)
```

Реализация для этой записи пока не установлена.

<a id="sym-757821"></a>

## GfMatrix4f::SetTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 559 · prototype

```
GF_API GfMatrix4f & GfMatrix4f::SetTransform(const GfMatrix3f & rotmx,const GfVec3f & translate)
```

Реализация для этой записи пока не установлена.

<a id="sym-757822"></a>

## GfMatrix4f::SetLookAt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 568 · prototype

```
GF_API GfMatrix4f & GfMatrix4f::SetLookAt(const GfVec3f & eyePoint,const GfVec3f & centerPoint,const GfVec3f & upDirection)
```

Реализация для этой записи пока не установлена.

<a id="sym-757823"></a>

## GfMatrix4f::SetLookAt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 578 · prototype

```
GF_API GfMatrix4f & GfMatrix4f::SetLookAt(const GfVec3f & eyePoint,const GfRotation & orientation)
```

Реализация для этой записи пока не установлена.

<a id="sym-757824"></a>

## GfMatrix4f::Factor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 596 · prototype

```
GF_API bool GfMatrix4f::Factor(GfMatrix4f * r,GfVec3f * s,GfMatrix4f * u,GfVec3f * t,GfMatrix4f * p,float eps=1e-5) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757825"></a>

## GfMatrix4f::ExtractTranslation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 602 · function

```
GfVec3f GfMatrix4f::ExtractTranslation() const
```

Возвращает результат GfVec3f с аргументами _mtx[3][0], _mtx[3][1], _mtx[3][2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 602–604

```
603 Возвращает GfVec3f(_mtx[3][0], _mtx[3][1], _mtx[3][2])
```

<a id="sym-757826"></a>

## GfMatrix4f::ExtractRotation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 612 · prototype

```
GF_API GfRotation GfMatrix4f::ExtractRotation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757827"></a>

## GfMatrix4f::ExtractRotationQuat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 620 · prototype

```
GF_API GfQuatf GfMatrix4f::ExtractRotationQuat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757828"></a>

## GfMatrix4f::DecomposeRotation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 628 · prototype

```
GF_API GfVec3f GfMatrix4f::DecomposeRotation(const GfVec3f & axis0,const GfVec3f & axis1,const GfVec3f & axis2) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757829"></a>

## GfMatrix4f::ExtractRotationMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 638 · prototype

```
GF_API GfMatrix3f GfMatrix4f::ExtractRotationMatrix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757830"></a>

## GfMatrix4f::Transform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 643 · function

```
GfVec3d GfMatrix4f::Transform(const GfVec3d & vec) const
```

AST · строки 643–649

```
644 Возвращает GfProject(GfVec4d( vec[0] * _mtx[0][0] + vec[1] * _mtx[1][0] + vec[2] * _mtx[2][0] + _mtx[3][0], vec[0] * _mtx[0][1] + vec[1] * _mtx[1][1] + vec[2] * _mtx[2][1] + _mtx[3][1], vec[0] * _mtx[0][2] + vec[1] * _mtx[1][2] + vec[2] * _mtx[2][2] + _mtx[3][2], vec[0] * _mtx[0][3] + vec[1] * _mtx[1][3] + vec[2] * _mtx[2][3] + _mtx[3][3]))
```

<a id="sym-757831"></a>

## GfMatrix4f::Transform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 655 · function

```
GfVec3f GfMatrix4f::Transform(const GfVec3f & vec) const
```

AST · строки 655–661

```
656 Возвращает (GfProject(GfVec4f( vec[0] * _mtx[0][0] + vec[1] * _mtx[1][0] + vec[2] * _mtx[2][0] + _mtx[3][0], vec[0] * _mtx[0][1] + vec[1] * _mtx[1][1] + vec[2] * _mtx[2][1] + _mtx[3][1], vec[0] * _mtx[0][2] + vec[1] * _mtx[1][2] + vec[2] * _mtx[2][2] + _mtx[3][2], vec[0] * _mtx[0][3] + vec[1] * _mtx[1][3] + vec[2] * _mtx[2][3] + _mtx[3][3])))
```

<a id="sym-757832"></a>

## GfMatrix4f::TransformDir

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 667 · function

```
GfVec3d GfMatrix4f::TransformDir(const GfVec3d & vec) const
```

Возвращает результат GfVec3d с аргументами  vec[0] * _mtx[0][0] + vec[1] * _mtx[1][0] + vec[2] * _mtx[2][0], vec[0] * _mtx[0][1] + vec[1] * _mtx[1][1] + vec[2] * _mtx[2][1], vec[0] * _mtx[0][2] + vec[1] * _mtx[1][2] + vec[2] * _mtx[2][2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 667–672

```
668 Возвращает GfVec3d( vec[0] * _mtx[0][0] + vec[1] * _mtx[1][0] + vec[2] * _mtx[2][0], vec[0] * _mtx[0][1] + vec[1] * _mtx[1][1] + vec[2] * _mtx[2][1], vec[0] * _mtx[0][2] + vec[1] * _mtx[1][2] + vec[2] * _mtx[2][2])
```

<a id="sym-757833"></a>

## GfMatrix4f::TransformDir

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 680 · function

```
GfVec3f GfMatrix4f::TransformDir(const GfVec3f & vec) const
```

Возвращает результат GfVec3f с аргументами  vec[0] * _mtx[0][0] + vec[1] * _mtx[1][0] + vec[2] * _mtx[2][0], vec[0] * _mtx[0][1] + vec[1] * _mtx[1][1] + vec[2] * _mtx[2][1], vec[0] * _mtx[0][2] + vec[1] * _mtx[1][2] + vec[2] * _mtx[2][2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 680–685

```
681 Возвращает GfVec3f( vec[0] * _mtx[0][0] + vec[1] * _mtx[1][0] + vec[2] * _mtx[2][0], vec[0] * _mtx[0][1] + vec[1] * _mtx[1][1] + vec[2] * _mtx[2][1], vec[0] * _mtx[0][2] + vec[1] * _mtx[1][2] + vec[2] * _mtx[2][2])
```

<a id="sym-757834"></a>

## GfMatrix4f::TransformAffine

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 691 · function

```
GfVec3d GfMatrix4f::TransformAffine(const GfVec3d & vec) const
```

Возвращает результат GfVec3d с аргументами  vec[0] * _mtx[0][0] + vec[1] * _mtx[1][0] + vec[2] * _mtx[2][0] + _mtx[3][0], vec[0] * _mtx[0][1] + vec[1] * _mtx[1][1] + vec[2] * _mtx[2][1] + _mtx[3][1], vec[0] * _mtx[0][2] + vec[1] * _mtx[1][2] + vec[2] * _mtx[2][2] + _mtx[3][2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 691–696

```
692 Возвращает GfVec3d( vec[0] * _mtx[0][0] + vec[1] * _mtx[1][0] + vec[2] * _mtx[2][0] + _mtx[3][0], vec[0] * _mtx[0][1] + vec[1] * _mtx[1][1] + vec[2] * _mtx[2][1] + _mtx[3][1], vec[0] * _mtx[0][2] + vec[1] * _mtx[1][2] + vec[2] * _mtx[2][2] + _mtx[3][2])
```

<a id="sym-757835"></a>

## GfMatrix4f::TransformAffine

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 702 · function

```
GfVec3f GfMatrix4f::TransformAffine(const GfVec3f & vec) const
```

Возвращает результат GfVec3f с аргументами  vec[0] * _mtx[0][0] + vec[1] * _mtx[1][0] + vec[2] * _mtx[2][0] + _mtx[3][0], vec[0] * _mtx[0][1] + vec[1] * _mtx[1][1] + vec[2] * _mtx[2][1] + _mtx[3][1], vec[0] * _mtx[0][2] + vec[1] * _mtx[1][2] + vec[2] * _mtx[2][2] + _mtx[3][2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 702–707

```
703 Возвращает GfVec3f( vec[0] * _mtx[0][0] + vec[1] * _mtx[1][0] + vec[2] * _mtx[2][0] + _mtx[3][0], vec[0] * _mtx[0][1] + vec[1] * _mtx[1][1] + vec[2] * _mtx[2][1] + _mtx[3][1], vec[0] * _mtx[0][2] + vec[1] * _mtx[1][2] + vec[2] * _mtx[2][2] + _mtx[3][2])
```

<a id="sym-757836"></a>

## GfMatrix4f::_GetDeterminant3

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 714 · prototype

```
GF_API double GfMatrix4f::_GetDeterminant3(size_t row1,size_t row2,size_t row3,size_t col1,size_t col2,size_t col3) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757837"></a>

## GfMatrix4f::_Jacobi3

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 718 · prototype

```
void GfMatrix4f::_Jacobi3(GfVec3d * eigenvalues,GfVec3d eigenvectors[3]) const
```

Комментарий исходника

```
Diagonalizes the upper 3x3 matrix of a matrix known to be symmetric.
```

<a id="sym-757838"></a>

## GfMatrix4f::_SetRotateFromQuat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 722 · prototype

```
void GfMatrix4f::_SetRotateFromQuat(float r,const GfVec3f & i)
```

Комментарий исходника

```
Set the 3x3 submatrix to the rotation given by a quaternion,
defined by the real component \p r and imaginary components \p i.
```

<a id="sym-757839"></a>

## GfIsClose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 738 · prototype

```
GF_API bool GfIsClose(GfMatrix4f const & m1,GfMatrix4f const & m2,double tolerance)
```

Реализация для этой записи пока не установлена.

<a id="sym-757840"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrix4f.h, строка 742 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,GfMatrix4f const &)
```

Комментарий исходника

```
Output a GfMatrix4f
\ingroup group_gf_DebuggingOutput
```

<a id="sym-757841"></a>

## GfMatrixData::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrixData.h, строка 23 · function

```
T * GfMatrixData::operator [](int row)
```

AST · строки 23–25

```
24 Возвращает _data + (row * Columns)
```

<a id="sym-757842"></a>

## GfMatrixData::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrixData.h, строка 28 · function

```
T const * GfMatrixData::operator [](int row) const
```

AST · строки 28–30

```
29 Возвращает _data + (row * Columns)
```

<a id="sym-757843"></a>

## GfMatrixData::GetData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrixData.h, строка 33 · function

```
T * GfMatrixData::GetData()
```

AST · строки 33–35

```
34 Возвращает _data
```

<a id="sym-757844"></a>

## GfMatrixData::GetData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/matrixData.h, строка 38 · function

```
T const * GfMatrixData::GetData() const
```

AST · строки 38–40

```
39 Возвращает _data
```

<a id="sym-757845"></a>

## GfMultiInterval::GfMultiInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 39 · prototype

```
GfMultiInterval::GfMultiInterval()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-757846"></a>

## GfMultiInterval::GfMultiInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 41 · prototype

```
GF_API GfMultiInterval::GfMultiInterval(const GfInterval & i)
```

Комментарий исходника

```
Constructs an multi-interval with the single given interval.
```

<a id="sym-757847"></a>

## GfMultiInterval::GfMultiInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 43 · prototype

```
GF_API GfMultiInterval::GfMultiInterval(const std::vector<GfInterval> & intervals)
```

Комментарий исходника

```
Constructs an multi-interval containing the given input intervals.
```

<a id="sym-757848"></a>

## GfMultiInterval::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 46 · function

```
GF_API bool GfMultiInterval::operator ==(const GfMultiInterval & that) const
```

Результат определяет оператор == для левого операнда _set и правого операнда that._set.

AST · строки 46–46

```
46 Возвращает _set == that._set
```

<a id="sym-757849"></a>

## GfMultiInterval::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 47 · function

```
GF_API bool GfMultiInterval::operator !=(const GfMultiInterval & that) const
```

AST · строки 47–47

```
47 Возвращает !(*this == that)
```

<a id="sym-757850"></a>

## GfMultiInterval::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 48 · function

```
GF_API bool GfMultiInterval::operator <(const GfMultiInterval & that) const
```

Результат определяет оператор < для левого операнда _set и правого операнда that._set.

AST · строки 48–48

```
48 Возвращает _set < that._set
```

<a id="sym-757851"></a>

## GfMultiInterval::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 49 · function

```
GF_API bool GfMultiInterval::operator >=(const GfMultiInterval & that) const
```

AST · строки 49–49

```
49 Возвращает !(*this < that)
```

<a id="sym-757852"></a>

## GfMultiInterval::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 50 · function

```
GF_API bool GfMultiInterval::operator >(const GfMultiInterval & that) const
```

AST · строки 50–50

```
50 Возвращает (that < *this)
```

<a id="sym-757853"></a>

## GfMultiInterval::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 51 · function

```
GF_API bool GfMultiInterval::operator <=(const GfMultiInterval & that) const
```

AST · строки 51–51

```
51 Возвращает !(that < *this)
```

<a id="sym-757854"></a>

## GfMultiInterval::Hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 56 · prototype

```
GF_API size_t GfMultiInterval::Hash() const
```

Комментарий исходника

```
Hash value.
Just a basic hash function, not particularly high quality.
```

<a id="sym-757855"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 58 · function

```
size_t hash_value(const GfMultiInterval & mi)
```

Возвращает результат mi.Hash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–60

```
59 Возвращает mi.Hash()
```

<a id="sym-757856"></a>

## GfMultiInterval::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 66 · function

```
GF_API bool GfMultiInterval::IsEmpty() const
```

Возвращает результат _set.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает _set.empty()
```

<a id="sym-757857"></a>

## GfMultiInterval::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 69 · function

```
GF_API size_t GfMultiInterval::GetSize() const
```

Возвращает результат _set.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает _set.size()
```

<a id="sym-757858"></a>

## GfMultiInterval::GetBounds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 73 · prototype

```
GF_API GfInterval GfMultiInterval::GetBounds() const
```

Комментарий исходника

```
Returns an interval bounding the entire multi-interval.
Returns an empty interval if the multi-interval is empty.
```

<a id="sym-757859"></a>

## GfMultiInterval::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 76 · prototype

```
GF_API bool GfMultiInterval::Contains(double d) const
```

Комментарий исходника

```
Returns true if the multi-interval contains the given value.
```

<a id="sym-757860"></a>

## GfMultiInterval::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 79 · prototype

```
GF_API bool GfMultiInterval::Contains(const GfInterval & i) const
```

Комментарий исходника

```
Returns true if the multi-interval contains the given interval.
```

<a id="sym-757861"></a>

## GfMultiInterval::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 83 · prototype

```
GF_API bool GfMultiInterval::Contains(const GfMultiInterval & s) const
```

Комментарий исходника

```
Returns true if the multi-interval contains all the intervals in the
given multi-interval.
```

<a id="sym-757862"></a>

## GfMultiInterval::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 91 · function

```
GF_API void GfMultiInterval::Clear()
```

Передаёт управление _set.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 91–91

```
91 Вызывает _set.clear()
```

<a id="sym-757863"></a>

## GfMultiInterval::Add

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 94 · prototype

```
GF_API void GfMultiInterval::Add(const GfInterval & i)
```

Комментарий исходника

```
Add the given interval to the multi-interval.
```

<a id="sym-757864"></a>

## GfMultiInterval::Add

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 97 · prototype

```
GF_API void GfMultiInterval::Add(const GfMultiInterval & s)
```

Комментарий исходника

```
Add the given multi-interval to the multi-interval.
Sets this object to the union of the two sets.
```

<a id="sym-757865"></a>

## GfMultiInterval::ArithmeticAdd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 101 · prototype

```
GF_API void GfMultiInterval::ArithmeticAdd(const GfInterval & i)
```

Комментарий исходника

```
Uses the given interval to extend the multi-interval in
the interval arithmetic sense.
```

<a id="sym-757866"></a>

## GfMultiInterval::Remove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 104 · prototype

```
GF_API void GfMultiInterval::Remove(const GfInterval & i)
```

Комментарий исходника

```
Remove the given interval from this multi-interval.
```

<a id="sym-757867"></a>

## GfMultiInterval::Remove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 106 · prototype

```
GF_API void GfMultiInterval::Remove(const GfMultiInterval & s)
```

Комментарий исходника

```
Remove the given multi-interval from this multi-interval.
```

<a id="sym-757868"></a>

## GfMultiInterval::Intersect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 108 · prototype

```
GF_API void GfMultiInterval::Intersect(const GfInterval & i)
```

Реализация для этой записи пока не установлена.

<a id="sym-757869"></a>

## GfMultiInterval::Intersect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 109 · prototype

```
GF_API void GfMultiInterval::Intersect(const GfMultiInterval & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-757870"></a>

## GfMultiInterval::GetComplement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 112 · prototype

```
GF_API GfMultiInterval GfMultiInterval::GetComplement() const
```

Комментарий исходника

```
Return the complement of this set.
```

<a id="sym-757871"></a>

## GfMultiInterval::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 121 · function

```
GF_API const_iterator GfMultiInterval::begin() const
```

Возвращает результат _set.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает _set.begin()
```

<a id="sym-757872"></a>

## GfMultiInterval::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 122 · function

```
GF_API const_iterator GfMultiInterval::end() const
```

Возвращает результат _set.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает _set.end()
```

<a id="sym-757873"></a>

## GfMultiInterval::lower_bound

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 126 · prototype

```
GF_API const_iterator GfMultiInterval::lower_bound(double x) const
```

Комментарий исходника

```
Returns an iterator identifying the first (lowest) interval whose
minimum value is >= x.  If no such interval exists, returns end().
```

<a id="sym-757874"></a>

## GfMultiInterval::upper_bound

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 130 · prototype

```
GF_API const_iterator GfMultiInterval::upper_bound(double x) const
```

Комментарий исходника

```
Returns an iterator identifying the first (lowest) interval whose
minimum value is > x.  If no such interval exists, returns end().
```

<a id="sym-757875"></a>

## GfMultiInterval::GetNextNonContainingInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 134 · prototype

```
GF_API const_iterator GfMultiInterval::GetNextNonContainingInterval(double x) const
```

Комментарий исходника

```
Returns an iterator identifying the first (lowest) interval whose
minimum value is > x.  If no such interval exists, returns end().
```

<a id="sym-757876"></a>

## GfMultiInterval::GetPriorNonContainingInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 138 · prototype

```
GF_API const_iterator GfMultiInterval::GetPriorNonContainingInterval(double x) const
```

Комментарий исходника

```
Returns an iterator identifying the last (highest) interval whose
maximum value is < x.  If no such interval exists, returns end().
```

<a id="sym-757877"></a>

## GfMultiInterval::GetContainingInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 142 · prototype

```
GF_API const_iterator GfMultiInterval::GetContainingInterval(double x) const
```

Комментарий исходника

```
Returns an iterator identifying the interval that contains x.  If
no interval contains x, then it returns end()
```

<a id="sym-757878"></a>

## GfMultiInterval::GetFullInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 147 · function

```
GfMultiInterval GfMultiInterval::GetFullInterval()
```

AST · строки 147–149

```
148 Возвращает GfMultiInterval(GfInterval::GetFullInterval())
```

<a id="sym-757879"></a>

## GfMultiInterval::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 152 · function

```
void GfMultiInterval::swap(GfMultiInterval & other)
```

Передаёт управление _set.swap с аргументами other._set. Сам вызов записан как отдельная инструкция.

AST · строки 152–152

```
152 Вызывает _set.swap(other._set)
```

<a id="sym-757880"></a>

## GfMultiInterval::_AssertInvariants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 155 · prototype

```
void GfMultiInterval::_AssertInvariants() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757881"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/multiInterval.h, строка 162 · prototype

```
GF_API std::ostream & operator <<(std::ostream & out,const GfMultiInterval & s)
```

Комментарий исходника

```
Output a GfMultiInterval
\ingroup group_gf_DebuggingOutput
```

<a id="sym-757882"></a>

## GfIntegerCompareLess

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/numericCast.h, строка 31 · function

```
PXR_NAMESPACE_OPEN_SCOPE bool GfIntegerCompareLess(T t,U u)
```

AST · строки 31–45

```
33 Операция — static_assert(std::is_integral_v<T> && !std::is_same_v<T, bool> && std::is_integral_v<U> && !std::is_same_v<U, bool>);
36 Если (std::is_signed_v<T> == std::is_signed_v<U>)
37   Возвращает t < u
39 Иначе
39   Если (std::is_signed_v<T>)
40     Возвращает t < 0 || std::make_unsigned_t<T>(t) < u
42   Иначе
43     Возвращает u >= 0 && t < std::make_unsigned_t<U>(u)
```

<a id="sym-757883"></a>

## GfNumericCast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/numericCast.h, строка 84 · function

```
std::optional<To> GfNumericCast(From from,GfNumericCastFailureType * failType=nullptr)
```

AST с фрагментами · строки 84–179

```
91 Ветка препроцессора — #if defined(ARCH_COMPILER_MSVC)
92   Операция — ARCH_PRAGMA_PUSH
93   Вызывает ARCH_PRAGMA(warning(disable:4756))
96 Операция — static_assert(GfIsArithmetic<From>::value && GfIsArithmetic<To>::value);
99 Операция — using FromLimits = std::numeric_limits<From>;
100 Операция — using ToLimits = std::numeric_limits<To>;
102 Объявляет — auto setFail = [&failType](GfNumericCastFailureType ft) { if (failType) { *failType = ft; }; };
109 Если (std::is_same_v<From, bool> || std::is_same_v<To, bool>)
111   Операция — (void)setFail
115   Возвращает static_cast<To>(from)
118 Иначе
118   Если (std::is_integral_v<From> && std::is_integral_v<To>)
121     Если (GfIntegerCompareLess(from, ToLimits::min()))
122       Вызывает setFail(GfNumericCastNegOverflow)
123       Возвращает {}
125     Если (GfIntegerCompareLess(ToLimits::max(), from))
126       Вызывает setFail(GfNumericCastPosOverflow)
127       Возвращает {}
130     Возвращает static_cast<To>(from)
133   Иначе
133     Если (GfIsFloatingPoint<From>::value && std::is_integral_v<To>)
136       Если (std::isnan(from))
137         Вызывает setFail(GfNumericCastNaN)
138         Возвращает {}
141       Если (std::isinf(from))
142         Вызывает setFail(std::signbit(static_cast<double>(from)) ? GfNumericCastNegOverflow : GfNumericCastPosOverflow)
145         Возвращает {}
154       Объявляет — From low = static_cast<From>(ToLimits::lowest()) - static_cast<From>(1);
155       Объявляет — From high = static_cast<From>(ToLimits::max()) + static_cast<From>(1);
157       Если (from <= low)
158         Вызывает setFail(GfNumericCastNegOverflow)
159         Возвращает {}
161       Если (from >= high)
162         Вызывает setFail(GfNumericCastPosOverflow)
163         Возвращает {}
166       Возвращает static_cast<To>(from)
169     Иначе
170       Операция — (void)setFail
173       Возвращает static_cast<To>(from)
176 Ветка препроцессора — #if defined(ARCH_COMPILER_MSVC)
177   Операция — ARCH_PRAGMA_POP
```

<a id="sym-757884"></a>

## GfNumericCast::__anon07a36f580102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/numericCast.h, строка 102 · function

```
GfNumericCast::__anon07a36f580102(GfNumericCastFailureType ft)
```

Лямбда AST · строки 102–106

```
102 Захват лямбды — [&failType]
103 Если (failType)
104   Записывает в *failType значение ft
105 Операция — ;
```

<a id="sym-757885"></a>

## GfPlane::GfPlane

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/plane.h, строка 41 · function

```
GfPlane::GfPlane()
```

AST · строки 41–42

```
41 Пустое тело функции.
```

<a id="sym-757886"></a>

## GfPlane::GfPlane

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/plane.h, строка 47 · function

```
GfPlane::GfPlane(const GfVec3d & normal,double distanceToOrigin)
```

Передаёт управление Set с аргументами normal, distanceToOrigin. Сам вызов записан как отдельная инструкция.

AST · строки 47–49

```
48 Вызывает Set(normal, distanceToOrigin)
```

<a id="sym-757887"></a>

## GfPlane::GfPlane

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/plane.h, строка 54 · function

```
GfPlane::GfPlane(const GfVec3d & normal,const GfVec3d & point)
```

Передаёт управление Set с аргументами normal, point. Сам вызов записан как отдельная инструкция.

AST · строки 54–56

```
55 Вызывает Set(normal, point)
```

<a id="sym-757888"></a>

## GfPlane::GfPlane

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/plane.h, строка 62 · function

```
GfPlane::GfPlane(const GfVec3d & p0,const GfVec3d & p1,const GfVec3d & p2)
```

Передаёт управление Set с аргументами p0, p1, p2. Сам вызов записан как отдельная инструкция.

AST · строки 62–64

```
63 Вызывает Set(p0, p1, p2)
```

<a id="sym-757889"></a>

## GfPlane::GfPlane

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/plane.h, строка 68 · function

```
GfPlane::GfPlane(const GfVec4d & eqn)
```

Передаёт управление Set с аргументами eqn. Сам вызов записан как отдельная инструкция.

AST · строки 68–70

```
69 Вызывает Set(eqn)
```

<a id="sym-757890"></a>

## GfPlane::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/plane.h, строка 75 · function

```
void GfPlane::Set(const GfVec3d & normal,double distanceToOrigin)
```

AST · строки 75–78

```
76 Записывает в _normal значение normal.GetNormalized()
77 Записывает в _distance значение distanceToOrigin
```

<a id="sym-757891"></a>

## GfPlane::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/plane.h, строка 84 · prototype

```
GF_API void GfPlane::Set(const GfVec3d & normal,const GfVec3d & point)
```

Реализация для этой записи пока не установлена.

<a id="sym-757892"></a>

## GfPlane::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/plane.h, строка 91 · prototype

```
GF_API void GfPlane::Set(const GfVec3d & p0,const GfVec3d & p1,const GfVec3d & p2)
```

Реализация для этой записи пока не установлена.

<a id="sym-757893"></a>

## GfPlane::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/plane.h, строка 98 · prototype

```
GF_API void GfPlane::Set(const GfVec4d & eqn)
```

Реализация для этой записи пока не установлена.

<a id="sym-757894"></a>

## GfPlane::GetNormal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/plane.h, строка 101 · function

```
const GfVec3d & GfPlane::GetNormal() const
```

Границы Ctags · строки 101–103

```
102 Возвращает _normal
```

<a id="sym-757895"></a>

## GfPlane::GetDistanceFromOrigin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/plane.h, строка 106 · function

```
double GfPlane::GetDistanceFromOrigin() const
```

AST · строки 106–108

```
107 Возвращает _distance
```

<a id="sym-757896"></a>

## GfPlane::GetEquation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/plane.h, строка 113 · prototype

```
GF_API GfVec4d GfPlane::GetEquation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757897"></a>

## GfPlane::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/plane.h, строка 117 · function

```
bool GfPlane::operator ==(const GfPlane & p) const
```

AST · строки 117–120

```
118 Возвращает (_normal == p._normal && _distance == p._distance)
```

<a id="sym-757898"></a>

## GfPlane::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/plane.h, строка 124 · function

```
bool GfPlane::operator !=(const GfPlane & p) const
```

AST · строки 124–126

```
125 Возвращает ! (*this == p)
```

<a id="sym-757899"></a>

## GfPlane::GetDistance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/plane.h, строка 131 · function

```
double GfPlane::GetDistance(const GfVec3d & p) const
```

AST · строки 131–133

```
132 Возвращает p * _normal - _distance
```

<a id="sym-757900"></a>

## GfPlane::Project

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/plane.h, строка 136 · function

```
GfVec3d GfPlane::Project(const GfVec3d & p) const
```

AST · строки 136–138

```
137 Возвращает p - GetDistance(p) * _normal
```

<a id="sym-757901"></a>

## GfPlane::Transform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/plane.h, строка 142 · prototype

```
GF_API GfPlane & GfPlane::Transform(const GfMatrix4d & matrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-757902"></a>

## GfPlane::Reorient

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/plane.h, строка 146 · function

```
void GfPlane::Reorient(const GfVec3d & p)
```

AST · строки 146–151

```
147 Если (GetDistance(p) < 0)
148   Записывает в _normal значение -_normal
149   Записывает в _distance значение -_distance
```

<a id="sym-757903"></a>

## GfPlane::IntersectsPositiveHalfSpace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/plane.h, строка 157 · prototype

```
GF_API bool GfPlane::IntersectsPositiveHalfSpace(const GfRange3d & box) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757904"></a>

## GfPlane::IntersectsPositiveHalfSpace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/plane.h, строка 161 · function

```
bool GfPlane::IntersectsPositiveHalfSpace(const GfVec3d & pt) const
```

AST · строки 161–163

```
162 Возвращает GetDistance(pt) >= 0.0
```

<a id="sym-757905"></a>

## GfFitPlaneToPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/plane.h, строка 191 · prototype

```
GF_API bool GfFitPlaneToPoints(const std::vector<GfVec3d> & points,GfPlane * fitPlane)
```

Реализация для этой записи пока не установлена.

<a id="sym-757906"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/plane.h, строка 195 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,const GfPlane &)
```

Комментарий исходника

```
Output a GfPlane using the format [(nx ny nz) distance].
\ingroup group_gf_DebuggingOutput
```

<a id="sym-757907"></a>

## Gf_GetPyBufferFmtFor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/pyBufferUtils.h, строка 21 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE char * Gf_GetPyBufferFmtFor()
```

Комментарий исходника

```
This function template is explicitly instantiated for T =
bool, [unsigned] (char, short, int, long), half, float, and double.
```

<a id="sym-757908"></a>

## GfDot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 33 · prototype

```
double GfDot(const GfQuatd & q1,const GfQuatd & q2)
```

Комментарий исходника

```
Return the dot (inner) product of two quaternions.
```

<a id="sym-757909"></a>

## GfQuatd::GfQuatd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 50 · prototype

```
GfQuatd::GfQuatd()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-757910"></a>

## GfQuatd::GfQuatd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 59 · function

```
GfQuatd::GfQuatd(double realVal)
```

AST · строки 59–59

```
59 Инициализирует — : _imaginary(0), _real(realVal)
59 Пустое тело функции.
```

<a id="sym-757911"></a>

## GfQuatd::GfQuatd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 62 · function

```
GfQuatd::GfQuatd(double real,double i,double j,double k)
```

AST · строки 62–65

```
63 Инициализирует — : _imaginary(i, j, k), _real(real)
64 Пустое тело функции.
```

<a id="sym-757912"></a>

## GfQuatd::GfQuatd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 68 · function

```
GfQuatd::GfQuatd(double real,const GfVec3d & imaginary)
```

AST · строки 68–71

```
69 Инициализирует — : _imaginary(imaginary), _real(real)
70 Пустое тело функции.
```

<a id="sym-757913"></a>

## GfQuatd::GfQuatd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 75 · prototype

```
GF_API GfQuatd::GfQuatd(class GfQuatf const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-757914"></a>

## GfQuatd::GfQuatd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 78 · prototype

```
GF_API GfQuatd::GfQuatd(class GfQuath const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-757915"></a>

## GfQuatd::GetZero

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 82 · function

```
GfQuatd GfQuatd::GetZero()
```

Возвращает результат GfQuatd с аргументами 0.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает GfQuatd(0.0)
```

<a id="sym-757916"></a>

## GfQuatd::GetIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 86 · function

```
GfQuatd GfQuatd::GetIdentity()
```

Возвращает результат GfQuatd с аргументами 1.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает GfQuatd(1.0)
```

<a id="sym-757917"></a>

## GfQuatd::GetReal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 89 · function

```
double GfQuatd::GetReal() const
```

AST · строки 89–89

```
89 Возвращает _real
```

<a id="sym-757918"></a>

## GfQuatd::SetReal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 92 · function

```
void GfQuatd::SetReal(double real)
```

Выполняет присваивание _real из real. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–92

```
92 Записывает в _real значение real
```

<a id="sym-757919"></a>

## GfQuatd::GetImaginary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 95 · function

```
const GfVec3d & GfQuatd::GetImaginary() const
```

Границы Ctags · строки 95–95

```
95 Возвращает _imaginary
```

<a id="sym-757920"></a>

## GfQuatd::SetImaginary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 98 · function

```
void GfQuatd::SetImaginary(const GfVec3d & imaginary)
```

Выполняет присваивание _imaginary из imaginary. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–100

```
99 Записывает в _imaginary значение imaginary
```

<a id="sym-757921"></a>

## GfQuatd::SetImaginary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 103 · function

```
void GfQuatd::SetImaginary(double i,double j,double k)
```

Передаёт управление _imaginary.Set с аргументами i, j, k. Сам вызов записан как отдельная инструкция.

AST · строки 103–105

```
104 Вызывает _imaginary.Set(i, j, k)
```

<a id="sym-757922"></a>

## GfQuatd::GetLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 108 · function

```
double GfQuatd::GetLength() const
```

AST · строки 108–108

```
108 Возвращает GfSqrt(_GetLengthSquared())
```

<a id="sym-757923"></a>

## GfQuatd::GetNormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 113 · function

```
GfQuatd GfQuatd::GetNormalized(double eps=GF_MIN_VECTOR_LENGTH) const
```

AST · строки 113–117

```
114 Объявляет — GfQuatd ret(*this);
115 Вызывает ret.Normalize(eps)
116 Возвращает ret
```

<a id="sym-757924"></a>

## GfQuatd::Normalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 123 · prototype

```
GF_API double GfQuatd::Normalize(double eps=GF_MIN_VECTOR_LENGTH)
```

Реализация для этой записи пока не установлена.

<a id="sym-757925"></a>

## GfQuatd::GetConjugate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 127 · function

```
GfQuatd GfQuatd::GetConjugate() const
```

AST · строки 127–129

```
128 Возвращает GfQuatd(GetReal(), -GetImaginary())
```

<a id="sym-757926"></a>

## GfQuatd::GetInverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 133 · function

```
GfQuatd GfQuatd::GetInverse() const
```

AST · строки 133–135

```
134 Возвращает GetConjugate() / _GetLengthSquared()
```

<a id="sym-757927"></a>

## GfQuatd::Transform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 145 · prototype

```
GF_API GfVec3d GfQuatd::Transform(const GfVec3d & point) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757928"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 148 · function

```
size_t hash_value(const GfQuatd & q)
```

AST · строки 148–150

```
149 Возвращает TfHash::Combine(q.GetReal(), q.GetImaginary())
```

<a id="sym-757929"></a>

## GfQuatd::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 153 · function

```
GfQuatd GfQuatd::operator -() const
```

AST · строки 153–155

```
154 Возвращает GfQuatd(-GetReal(), -GetImaginary())
```

<a id="sym-757930"></a>

## GfQuatd::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 159 · function

```
bool GfQuatd::operator ==(const GfQuatd & q) const
```

AST · строки 159–162

```
160 Возвращает (GetReal() == q.GetReal() && GetImaginary() == q.GetImaginary())
```

<a id="sym-757931"></a>

## GfQuatd::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 166 · function

```
bool GfQuatd::operator !=(const GfQuatd & q) const
```

AST · строки 166–168

```
167 Возвращает !(*this == q)
```

<a id="sym-757932"></a>

## GfQuatd::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 172 · prototype

```
GF_API GfQuatd & GfQuatd::operator *=(const GfQuatd & q)
```

Реализация для этой записи пока не установлена.

<a id="sym-757933"></a>

## GfQuatd::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 175 · function

```
GfQuatd & GfQuatd::operator *=(double s)
```

Границы Ctags · строки 175–179

```
176 Обновляет _real операцией *= с s
177 Обновляет _imaginary операцией *= с s
178 Возвращает *this
```

<a id="sym-757934"></a>

## GfQuatd::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 182 · function

```
GfQuatd & GfQuatd::operator /=(double s)
```

Границы Ctags · строки 182–186

```
183 Обновляет _real операцией /= с s
184 Обновляет _imaginary операцией /= с s
185 Возвращает *this
```

<a id="sym-757935"></a>

## GfQuatd::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 189 · function

```
GfQuatd & GfQuatd::operator +=(const GfQuatd & q)
```

Границы Ctags · строки 189–193

```
190 Обновляет _real операцией += с q._real
191 Обновляет _imaginary операцией += с q._imaginary
192 Возвращает *this
```

<a id="sym-757936"></a>

## GfQuatd::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 196 · function

```
GfQuatd & GfQuatd::operator -=(const GfQuatd & q)
```

Границы Ctags · строки 196–200

```
197 Обновляет _real операцией -= с q._real
198 Обновляет _imaginary операцией -= с q._imaginary
199 Возвращает *this
```

<a id="sym-757937"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 204 · function

```
GfQuatd operator +(const GfQuatd & q1,const GfQuatd & q2)
```

AST · строки 204–206

```
205 Возвращает GfQuatd(q1) += q2
```

<a id="sym-757938"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 210 · function

```
GfQuatd operator -(const GfQuatd & q1,const GfQuatd & q2)
```

AST · строки 210–212

```
211 Возвращает GfQuatd(q1) -= q2
```

<a id="sym-757939"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 216 · function

```
GfQuatd operator *(const GfQuatd & q1,const GfQuatd & q2)
```

AST · строки 216–218

```
217 Возвращает GfQuatd(q1) *= q2
```

<a id="sym-757940"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 222 · function

```
GfQuatd operator *(const GfQuatd & q,double s)
```

AST · строки 222–224

```
223 Возвращает GfQuatd(q) *= s
```

<a id="sym-757941"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 228 · function

```
GfQuatd operator *(double s,const GfQuatd & q)
```

AST · строки 228–230

```
229 Возвращает GfQuatd(q) *= s
```

<a id="sym-757942"></a>

## operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 234 · function

```
GfQuatd operator /(const GfQuatd & q,double s)
```

AST · строки 234–236

```
235 Возвращает GfQuatd(q) /= s
```

<a id="sym-757943"></a>

## GfQuatd::_GetLengthSquared

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 247 · function

```
double GfQuatd::_GetLengthSquared() const
```

Возвращает результат GfDot с аргументами *this, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–249

```
248 Возвращает GfDot(*this, *this)
```

<a id="sym-757944"></a>

## GfSlerp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 257 · prototype

```
GF_API GfQuatd GfSlerp(double alpha,const GfQuatd & q0,const GfQuatd & q1)
```

Реализация для этой записи пока не установлена.

<a id="sym-757945"></a>

## GfSlerp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 260 · prototype

```
GF_API GfQuatd GfSlerp(const GfQuatd & q0,const GfQuatd & q1,double alpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-757946"></a>

## GfDot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 263 · function

```
double GfDot(GfQuatd const & q1,GfQuatd const & q2)
```

AST · строки 263–266

```
264 Возвращает GfDot(q1.GetImaginary(), q2.GetImaginary()) + q1.GetReal()*q2.GetReal()
```

<a id="sym-757947"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatd.h, строка 270 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,GfQuatd const &)
```

Комментарий исходника

```
Output a GfQuatd using the format (re, i, j, k)
\ingroup group_gf_DebuggingOutput
```

<a id="sym-757948"></a>

## GfQuaternion::GfQuaternion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 38 · prototype

```
GfQuaternion::GfQuaternion()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-757949"></a>

## GfQuaternion::GfQuaternion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 46 · function

```
GfQuaternion::GfQuaternion(int realVal)
```

AST · строки 46–49

```
47 Инициализирует — : _real(realVal), _imaginary(0)
48 Пустое тело функции.
```

<a id="sym-757950"></a>

## GfQuaternion::GfQuaternion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 52 · function

```
GfQuaternion::GfQuaternion(double real,const GfVec3d & imaginary)
```

AST · строки 52–54

```
53 Инициализирует — : _real(real), _imaginary(imaginary)
53 Пустое тело функции.
```

<a id="sym-757951"></a>

## GfQuaternion::SetReal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 57 · function

```
void GfQuaternion::SetReal(double real)
```

Выполняет присваивание _real из real. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–59

```
58 Записывает в _real значение real
```

<a id="sym-757952"></a>

## GfQuaternion::SetImaginary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 62 · function

```
void GfQuaternion::SetImaginary(const GfVec3d & imaginary)
```

Выполняет присваивание _imaginary из imaginary. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–64

```
63 Записывает в _imaginary значение imaginary
```

<a id="sym-757953"></a>

## GfQuaternion::GetReal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 67 · function

```
double GfQuaternion::GetReal() const
```

AST · строки 67–69

```
68 Возвращает _real
```

<a id="sym-757954"></a>

## GfQuaternion::GetImaginary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 72 · function

```
const GfVec3d & GfQuaternion::GetImaginary() const
```

Границы Ctags · строки 72–74

```
73 Возвращает _imaginary
```

<a id="sym-757955"></a>

## GfQuaternion::GetZero

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 78 · function

```
GfQuaternion GfQuaternion::GetZero()
```

AST · строки 78–80

```
79 Возвращает GfQuaternion(0.0, GfVec3d(0.0, 0.0, 0.0))
```

<a id="sym-757956"></a>

## GfQuaternion::GetIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 84 · function

```
GfQuaternion GfQuaternion::GetIdentity()
```

AST · строки 84–86

```
85 Возвращает GfQuaternion(1.0, GfVec3d(0.0, 0.0, 0.0))
```

<a id="sym-757957"></a>

## GfQuaternion::GetLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 90 · prototype

```
GF_API double GfQuaternion::GetLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757958"></a>

## GfQuaternion::GetNormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 96 · prototype

```
GF_API GfQuaternion GfQuaternion::GetNormalized(double eps=GF_MIN_VECTOR_LENGTH) const
```

Реализация для этой записи пока не установлена.

<a id="sym-757959"></a>

## GfQuaternion::Normalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 102 · prototype

```
GF_API double GfQuaternion::Normalize(double eps=GF_MIN_VECTOR_LENGTH)
```

Реализация для этой записи пока не установлена.

<a id="sym-757960"></a>

## GfQuaternion::GetInverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 106 · prototype

```
GF_API GfQuaternion GfQuaternion::GetInverse() const
```

Реализация для этой записи пока не установлена.

<a id="sym-757961"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 109 · function

```
size_t hash_value(const GfQuaternion & q)
```

AST · строки 109–111

```
110 Возвращает TfHash::Combine(q.GetReal(), q.GetImaginary())
```

<a id="sym-757962"></a>

## GfQuaternion::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 115 · function

```
bool GfQuaternion::operator ==(const GfQuaternion & q) const
```

AST · строки 115–118

```
116 Возвращает (GetReal() == q.GetReal() && GetImaginary() == q.GetImaginary())
```

<a id="sym-757963"></a>

## GfQuaternion::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 122 · function

```
bool GfQuaternion::operator !=(const GfQuaternion & q) const
```

AST · строки 122–124

```
123 Возвращает ! (*this == q)
```

<a id="sym-757964"></a>

## GfQuaternion::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 128 · prototype

```
GF_API GfQuaternion & GfQuaternion::operator *=(const GfQuaternion & q)
```

Реализация для этой записи пока не установлена.

<a id="sym-757965"></a>

## GfQuaternion::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 132 · prototype

```
GF_API GfQuaternion & GfQuaternion::operator *=(double s)
```

Реализация для этой записи пока не установлена.

<a id="sym-757966"></a>

## GfQuaternion::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 135 · function

```
GfQuaternion & GfQuaternion::operator /=(double s)
```

Границы Ctags · строки 135–137

```
136 Возвращает (*this) *= 1.0 / s
```

<a id="sym-757967"></a>

## GfQuaternion::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 140 · function

```
GfQuaternion & GfQuaternion::operator +=(const GfQuaternion & q)
```

Границы Ctags · строки 140–144

```
141 Обновляет _real операцией += с q._real
142 Обновляет _imaginary операцией += с q._imaginary
143 Возвращает *this
```

<a id="sym-757968"></a>

## GfQuaternion::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 147 · function

```
GfQuaternion & GfQuaternion::operator -=(const GfQuaternion & q)
```

Границы Ctags · строки 147–151

```
148 Обновляет _real операцией -= с q._real
149 Обновляет _imaginary операцией -= с q._imaginary
150 Возвращает *this
```

<a id="sym-757969"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 154 · function

```
GfQuaternion operator +(const GfQuaternion & q1,const GfQuaternion & q2)
```

AST · строки 154–158

```
156 Объявляет — GfQuaternion qt = q1;
157 Возвращает qt += q2
```

<a id="sym-757970"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 161 · function

```
GfQuaternion operator -(const GfQuaternion & q1,const GfQuaternion & q2)
```

AST · строки 161–165

```
163 Объявляет — GfQuaternion qt = q1;
164 Возвращает qt -= q2
```

<a id="sym-757971"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 168 · function

```
GfQuaternion operator *(const GfQuaternion & q1,const GfQuaternion & q2)
```

AST · строки 168–172

```
170 Объявляет — GfQuaternion qt = q1;
171 Возвращает qt *= q2
```

<a id="sym-757972"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 175 · function

```
GfQuaternion operator *(const GfQuaternion & q,double s)
```

AST · строки 175–178

```
176 Объявляет — GfQuaternion qt = q;
177 Возвращает qt *= s
```

<a id="sym-757973"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 181 · function

```
GfQuaternion operator *(double s,const GfQuaternion & q)
```

AST · строки 181–184

```
182 Объявляет — GfQuaternion qt = q;
183 Возвращает qt *= s
```

<a id="sym-757974"></a>

## operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 187 · function

```
GfQuaternion operator /(const GfQuaternion & q,double s)
```

AST · строки 187–190

```
188 Объявляет — GfQuaternion qt = q;
189 Возвращает qt /= s
```

<a id="sym-757975"></a>

## GfQuaternion::_GetLengthSquared

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 214 · function

```
double GfQuaternion::_GetLengthSquared() const
```

AST · строки 214–216

```
215 Возвращает (_real * _real + GfDot(_imaginary, _imaginary))
```

<a id="sym-757976"></a>

## GfSlerp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 220 · prototype

```
GF_API GfQuaternion GfSlerp(double alpha,const GfQuaternion & q0,const GfQuaternion & q1)
```

Комментарий исходника

```
Friend functions must be declared.
```

<a id="sym-757977"></a>

## GfSlerp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 221 · prototype

```
GF_API GfQuaternion GfSlerp(const GfQuaternion & q0,const GfQuaternion & q1,double alpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-757978"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 225 · prototype

```
GF_API std::ostream & operator <<(std::ostream & out,const GfQuaternion & q)
```

Комментарий исходника

```
Output a GfQuaternion using the format (r + (x, y, z)).
\ingroup group_gf_DebuggingOutput
```

<a id="sym-757979"></a>

## GfDot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quaternion.h, строка 230 · function

```
double GfDot(const GfQuaternion & q1,const GfQuaternion & q2)
```

AST · строки 230–232

```
231 Возвращает (q1.GetReal() * q2.GetReal()) + GfDot(q1.GetImaginary(), q2.GetImaginary())
```

<a id="sym-757980"></a>

## GfDot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 33 · prototype

```
float GfDot(const GfQuatf & q1,const GfQuatf & q2)
```

Комментарий исходника

```
Return the dot (inner) product of two quaternions.
```

<a id="sym-757981"></a>

## GfQuatf::GfQuatf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 50 · prototype

```
GfQuatf::GfQuatf()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-757982"></a>

## GfQuatf::GfQuatf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 59 · function

```
GfQuatf::GfQuatf(float realVal)
```

AST · строки 59–59

```
59 Инициализирует — : _imaginary(0), _real(realVal)
59 Пустое тело функции.
```

<a id="sym-757983"></a>

## GfQuatf::GfQuatf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 62 · function

```
GfQuatf::GfQuatf(float real,float i,float j,float k)
```

AST · строки 62–65

```
63 Инициализирует — : _imaginary(i, j, k), _real(real)
64 Пустое тело функции.
```

<a id="sym-757984"></a>

## GfQuatf::GfQuatf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 68 · function

```
GfQuatf::GfQuatf(float real,const GfVec3f & imaginary)
```

AST · строки 68–71

```
69 Инициализирует — : _imaginary(imaginary), _real(real)
70 Пустое тело функции.
```

<a id="sym-757985"></a>

## GfQuatf::GfQuatf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 75 · prototype

```
GF_API GfQuatf::GfQuatf(class GfQuatd const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-757986"></a>

## GfQuatf::GfQuatf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 78 · prototype

```
GF_API GfQuatf::GfQuatf(class GfQuath const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-757987"></a>

## GfQuatf::GetZero

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 82 · function

```
GfQuatf GfQuatf::GetZero()
```

Возвращает результат GfQuatf с аргументами 0.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает GfQuatf(0.0)
```

<a id="sym-757988"></a>

## GfQuatf::GetIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 86 · function

```
GfQuatf GfQuatf::GetIdentity()
```

Возвращает результат GfQuatf с аргументами 1.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает GfQuatf(1.0)
```

<a id="sym-757989"></a>

## GfQuatf::GetReal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 89 · function

```
float GfQuatf::GetReal() const
```

AST · строки 89–89

```
89 Возвращает _real
```

<a id="sym-757990"></a>

## GfQuatf::SetReal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 92 · function

```
void GfQuatf::SetReal(float real)
```

Выполняет присваивание _real из real. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–92

```
92 Записывает в _real значение real
```

<a id="sym-757991"></a>

## GfQuatf::GetImaginary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 95 · function

```
const GfVec3f & GfQuatf::GetImaginary() const
```

Границы Ctags · строки 95–95

```
95 Возвращает _imaginary
```

<a id="sym-757992"></a>

## GfQuatf::SetImaginary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 98 · function

```
void GfQuatf::SetImaginary(const GfVec3f & imaginary)
```

Выполняет присваивание _imaginary из imaginary. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–100

```
99 Записывает в _imaginary значение imaginary
```

<a id="sym-757993"></a>

## GfQuatf::SetImaginary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 103 · function

```
void GfQuatf::SetImaginary(float i,float j,float k)
```

Передаёт управление _imaginary.Set с аргументами i, j, k. Сам вызов записан как отдельная инструкция.

AST · строки 103–105

```
104 Вызывает _imaginary.Set(i, j, k)
```

<a id="sym-757994"></a>

## GfQuatf::GetLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 108 · function

```
float GfQuatf::GetLength() const
```

AST · строки 108–108

```
108 Возвращает GfSqrt(_GetLengthSquared())
```

<a id="sym-757995"></a>

## GfQuatf::GetNormalized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 113 · function

```
GfQuatf GfQuatf::GetNormalized(float eps=GF_MIN_VECTOR_LENGTH) const
```

AST · строки 113–117

```
114 Объявляет — GfQuatf ret(*this);
115 Вызывает ret.Normalize(eps)
116 Возвращает ret
```

<a id="sym-757996"></a>

## GfQuatf::Normalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 123 · prototype

```
GF_API float GfQuatf::Normalize(float eps=GF_MIN_VECTOR_LENGTH)
```

Реализация для этой записи пока не установлена.

<a id="sym-757997"></a>

## GfQuatf::GetConjugate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 127 · function

```
GfQuatf GfQuatf::GetConjugate() const
```

AST · строки 127–129

```
128 Возвращает GfQuatf(GetReal(), -GetImaginary())
```

<a id="sym-757998"></a>

## GfQuatf::GetInverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 133 · function

```
GfQuatf GfQuatf::GetInverse() const
```

AST · строки 133–135

```
134 Возвращает GetConjugate() / _GetLengthSquared()
```

<a id="sym-757999"></a>

## GfQuatf::Transform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 145 · prototype

```
GF_API GfVec3f GfQuatf::Transform(const GfVec3f & point) const
```

Реализация для этой записи пока не установлена.

<a id="sym-758000"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/quatf.h, строка 148 · function

```
size_t hash_value(const GfQuatf & q)
```

AST · строки 148–150

```
149 Возвращает TfHash::Combine(q.GetReal(), q.GetImaginary())
```

