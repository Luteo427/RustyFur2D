# Записи 1221001–1222000

[По модулям](README.md) · [Предыдущий том](symbols-1221.md) · [Следующий том](symbols-1223.md)

<a id="sym-1221001"></a>

## FUnitConversion::Convert

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 174 · prototype

```
T FUnitConversion::Convert(T InValue,EUnit From,EUnit To)
```

[Разбор связанной реализации](symbols-1222.md#sym-1221042)

Комментарий исходника

```
Convert the specified number from one unit to another. Does nothing if the units are incompatible.
```

<a id="sym-1221002"></a>

## FUnitConversion::QuantizeUnitsToBestFit

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 178 · prototype

```
FNumericUnit<T> FUnitConversion::QuantizeUnitsToBestFit(T Value,EUnit Units)
```

[Разбор связанной реализации](symbols-1222.md#sym-1221043)

Комментарий исходника

```
Quantizes this number to the most appropriate unit for user friendly presentation (e.g. 1000m returns 1km).
```

<a id="sym-1221003"></a>

## FUnitConversion::CalculateDisplayUnit

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 182 · prototype

```
EUnit FUnitConversion::CalculateDisplayUnit(T Value,EUnit InUnits)
```

[Разбор связанной реализации](symbols-1222.md#sym-1221044)

Комментарий исходника

```
Quantizes this number to the most appropriate unit for user friendly presentation (e.g. 1000m returns 1km), adhereing to global display settings.
```

<a id="sym-1221004"></a>

## FNumericUnit::FNumericUnit

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 200 · prototype

```
FNumericUnit::FNumericUnit()
```

[Разбор связанной реализации](symbols-1222.md#sym-1221045)

Комментарий исходника

```
Constructors
```

<a id="sym-1221005"></a>

## FNumericUnit::FNumericUnit

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 201 · prototype

```
FNumericUnit::FNumericUnit(const NumericType & InValue,EUnit InUnits=EUnit::Unspecified)
```

[Разбор связанной реализации](symbols-1222.md#sym-1221046)

Комментарий исходника

```
Constructors
```

<a id="sym-1221006"></a>

## FNumericUnit::FNumericUnit

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 204 · prototype

```
FNumericUnit::FNumericUnit(const FNumericUnit & Other)
```

[Разбор связанной реализации](symbols-1222.md#sym-1221047)

Комментарий исходника

```
Copy construction/assignment from the same type
```

<a id="sym-1221007"></a>

## FNumericUnit::operator =

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 205 · prototype

```
FNumericUnit & FNumericUnit::operator =(const FNumericUnit & Other)
```

Комментарий исходника

```
Copy construction/assignment from the same type
```

<a id="sym-1221008"></a>

## FNumericUnit::FNumericUnit

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 209 · prototype

```
FNumericUnit::FNumericUnit(const FNumericUnit<OtherType> & Other)
```

[Разбор связанной реализации](symbols-1222.md#sym-1221049)

Комментарий исходника

```
Templated Copy construction/assignment from differing numeric types. Relies on implicit conversion of the two numeric types.
```

<a id="sym-1221009"></a>

## FNumericUnit::operator =

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 211 · prototype

```
FNumericUnit & FNumericUnit::operator =(const FNumericUnit<OtherType> & Other)
```

Комментарий исходника

```
Templated Copy construction/assignment from differing numeric types. Relies on implicit conversion of the two numeric types.
```

<a id="sym-1221010"></a>

## FNumericUnit::ConvertTo

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 214 · prototype

```
TOptional<FNumericUnit<NumericType>> FNumericUnit::ConvertTo(EUnit ToUnits) const
```

[Разбор связанной реализации](symbols-1222.md#sym-1221051)

Комментарий исходника

```
Convert this quantity to a different unit
```

<a id="sym-1221011"></a>

## FNumericUnit::QuantizeUnitsToBestFit

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 219 · prototype

```
FNumericUnit<NumericType> FNumericUnit::QuantizeUnitsToBestFit() const
```

[Разбор связанной реализации](symbols-1222.md#sym-1221052)

Комментарий исходника

```
Quantizes this number to the most appropriate unit for user friendly presentation (e.g. 1000m returns 1km).
```

<a id="sym-1221012"></a>

## FNumericUnit::TryParseExpression

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 222 · prototype

```
TValueOrError<FNumericUnit<NumericType>,FText> FNumericUnit::TryParseExpression(const TCHAR * InExpression,EUnit InDefaultUnit,const FNumericUnit<NumericType> & InExistingValue)
```

[Разбор связанной реализации](symbols-1222.md#sym-1221053)

Комментарий исходника

```
Try and parse an expression into a numeric unit
```

<a id="sym-1221013"></a>

## FNumericUnit::TryParseString

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 225 · prototype

```
TOptional<FNumericUnit<NumericType>> FNumericUnit::TryParseString(const TCHAR * InSource)
```

[Разбор связанной реализации](symbols-1222.md#sym-1221054)

Комментарий исходника

```
Parse a numeric unit from a string
```

<a id="sym-1221014"></a>

## FNumericUnit::operator const NumericType&

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 229 · prototype

```
FNumericUnit::operator const NumericType&() const
```

Явное объявление · строки 229–229

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1221015"></a>

## FNumericUnit::CopyValueWithConversion

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 233 · prototype

```
void FNumericUnit::CopyValueWithConversion(const FNumericUnit<OtherType> & Other)
```

[Разбор связанной реализации](symbols-1222.md#sym-1221055)

Комментарий исходника

```
Copy another unit into this one, taking account of its units, and applying necessary conversion
```

<a id="sym-1221016"></a>

## FNumericUnit::ExtractNumberBoundary

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 236 · prototype

```
bool FNumericUnit::ExtractNumberBoundary(const TCHAR * Start,const TCHAR * & End)
```

[Разбор связанной реализации](symbols-1222.md#sym-1221056)

Комментарий исходника

```
Given a string, skip past whitespace, then any numeric characters. Set End pointer to the end of the last numeric character.
```

<a id="sym-1221017"></a>

## operator ==

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 240 · function

```
bool operator ==(const FNumericUnit<NumericType> & LHS,const FNumericUnit<OtherType> & RHS)
```

AST · строки 240–262

```
242 Если (LHS.Units != EUnit::Unspecified && RHS.Units != EUnit::Unspecified)
244   Если (LHS.Units == RHS.Units)
246     Возвращает LHS.Value == RHS.Value
248   Иначе
248     Если (FUnitConversion::AreUnitsCompatible(LHS.Units, RHS.Units))
250       Возвращает LHS.Value == FUnitConversion::Convert(RHS.Value, RHS.Units, LHS.Units)
252     Иначе
255       Возвращает false
258 Иначе
260   Возвращает LHS.Value == RHS.Value
```

<a id="sym-1221018"></a>

## operator !=

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 265 · function

```
bool operator !=(const FNumericUnit<NumericType> & LHS,const FNumericUnit<OtherType> & RHS)
```

AST · строки 265–268

```
267 Возвращает !(LHS == RHS)
```

<a id="sym-1221019"></a>

## operator <<

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 272 · prototype

```
TStringBuilderBase<CharType> & operator <<(TStringBuilderBase<CharType> & Builder,const FNumericUnit<T> & NumericUnit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1221020"></a>

## LexToString

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 275 · prototype

```
FString LexToString(const FNumericUnit<T> & NumericUnit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1221021"></a>

## LexToSanitizedString

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 278 · prototype

```
FString LexToSanitizedString(const FNumericUnit<T> & NumericUnit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1221022"></a>

## LexFromString

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 281 · prototype

```
void LexFromString(FNumericUnit<T> & OutValue,const TCHAR * String)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 135](symbols-1193.md#sym-1192293) · [строка 651](symbols-1200.md#sym-1199715) · [строка 1785](symbols-1202.md#sym-1201940) · [строка 2218](symbols-1212.md#sym-1211272)

<a id="sym-1221023"></a>

## LexTryParseString

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 284 · prototype

```
bool LexTryParseString(FNumericUnit<T> & OutValue,const TCHAR * String)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2287](symbols-1196.md#sym-1195911) · [строка 2320](symbols-1196.md#sym-1195914) · [строка 2357](symbols-1196.md#sym-1195917)

<a id="sym-1221024"></a>

## UnitConversion::DistanceUnificationFactor

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 22 · prototype

```
double UnitConversion::DistanceUnificationFactor(EUnit From)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197331)

Комментарий исходника

```
Find the common quantization factor for the specified distance unit. Quantizes to Meters.
```

<a id="sym-1221025"></a>

## UnitConversion::AngleUnificationFactor

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 24 · prototype

```
double UnitConversion::AngleUnificationFactor(EUnit From)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197332)

Комментарий исходника

```
Find the common quantization factor for the specified angular unit. Quantizes to Degrees.
```

<a id="sym-1221026"></a>

## UnitConversion::SpeedUnificationFactor

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 26 · prototype

```
double UnitConversion::SpeedUnificationFactor(EUnit From)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197333)

Комментарий исходника

```
Find the common quantization factor for the specified speed unit. Quantizes to km/h.
```

<a id="sym-1221027"></a>

## UnitConversion::AngularSpeedUnificationFactor

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 28 · prototype

```
double UnitConversion::AngularSpeedUnificationFactor(EUnit From)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197334)

Комментарий исходника

```
Find the common quantization factor for the specified angular speed unit. Quantizes to DegreesPerSecond.
```

<a id="sym-1221028"></a>

## UnitConversion::AccelerationUnificationFactor

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 30 · prototype

```
double UnitConversion::AccelerationUnificationFactor(EUnit From)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197335)

Комментарий исходника

```
Find the common quantization factor for the specified acceleration unit. Quantizes to m/s2.
```

<a id="sym-1221029"></a>

## UnitConversion::MassUnificationFactor

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 32 · prototype

```
double UnitConversion::MassUnificationFactor(EUnit From)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197336)

Комментарий исходника

```
Find the common quantization factor for the specified mass unit. Quantizes to Grams.
```

<a id="sym-1221030"></a>

## UnitConversion::DensityUnificationFactor

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 34 · prototype

```
double UnitConversion::DensityUnificationFactor(EUnit From)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197337)

Комментарий исходника

```
Find the common quantization factor for the specified density unit. Quantizes to GramsPerCubicCentimeter.
```

<a id="sym-1221031"></a>

## UnitConversion::ForceUnificationFactor

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 36 · prototype

```
double UnitConversion::ForceUnificationFactor(EUnit From)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197338)

Комментарий исходника

```
Find the common quantization factor for the specified force unit. Quantizes to Newtons.
```

<a id="sym-1221032"></a>

## UnitConversion::TorqueUnificationFactor

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 38 · prototype

```
double UnitConversion::TorqueUnificationFactor(EUnit From)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197339)

Комментарий исходника

```
Find the common quantization factor for the specified torque unit. Quantizes to Newton meters.
```

<a id="sym-1221033"></a>

## UnitConversion::PositionalImpulseUnificationFactor

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 40 · prototype

```
double UnitConversion::PositionalImpulseUnificationFactor(EUnit From)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197340)

Комментарий исходника

```
Find the common quantization factor for the specified position impulse unit. Quantizes to kilogram centimeters.
```

<a id="sym-1221034"></a>

## UnitConversion::FrequencyUnificationFactor

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 42 · prototype

```
double UnitConversion::FrequencyUnificationFactor(EUnit From)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197341)

Комментарий исходника

```
Find the common quantization factor for the specified frequency unit. Quantizes to KHz.
```

<a id="sym-1221035"></a>

## UnitConversion::DataSizeUnificationFactor

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 44 · prototype

```
double UnitConversion::DataSizeUnificationFactor(EUnit From)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197342)

Комментарий исходника

```
Find the common quantization factor for the specified data size unit. Quantizes to MB.
```

<a id="sym-1221036"></a>

## UnitConversion::TimeUnificationFactor

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 46 · prototype

```
double UnitConversion::TimeUnificationFactor(EUnit From)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197343)

Комментарий исходника

```
Find the common quantization factor for the specified time unit. Quantizes to hours.
```

<a id="sym-1221037"></a>

## UnitConversion::MultiplierUnificationFactor

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 48 · prototype

```
double UnitConversion::MultiplierUnificationFactor(EUnit From)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197344)

Комментарий исходника

```
Find the common quantization factor for the specified multiplier unit. Quantizes to 1.0 scale (where 1.0 == 100%).
```

<a id="sym-1221038"></a>

## UnitConversion::StressUnificationFactor

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 50 · prototype

```
double UnitConversion::StressUnificationFactor(EUnit From)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197345)

Комментарий исходника

```
Find the common quantization factor for the specified multiplier unit. Quantizes to 1.0 scale (where 1.0 == 100%).
```

<a id="sym-1221039"></a>

## UnitConversion::TryParseExpression

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 53 · prototype

```
TValueOrError<FNumericUnit<double>,FText> UnitConversion::TryParseExpression(const TCHAR * InExpression,EUnit DefaultUnit,const FNumericUnit<double> & InExistingValue)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197346)

Комментарий исходника

```
Attempt to parse an expression into a numeric unit
```

<a id="sym-1221040"></a>

## UnitConversion::FQuantizationInfo::FQuantizationInfo

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 64 · function

```
UnitConversion::FQuantizationInfo::FQuantizationInfo(EUnit InUnit,float InFactor)
```

AST · строки 64–64

```
64 Инициализирует — : Units(InUnit), Factor(InFactor)
64 Пустое тело функции.
```

<a id="sym-1221041"></a>

## UnitConversion::GetQuantizationBounds

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 68 · prototype

```
TOptional<const TArray<FQuantizationInfo> * > UnitConversion::GetQuantizationBounds(EUnit Unit)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197347)

Комментарий исходника

```
Find the quantization bounds for the specified unit, if any
```

<a id="sym-1221042"></a>

## FUnitConversion::Convert

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 74 · function

```
T FUnitConversion::Convert(T InValue,EUnit From,EUnit To)
```

AST · строки 74–147

```
76 Объявляет — using namespace UnitConversion;
78 Если (!AreUnitsCompatible(From, To))
80   Возвращает InValue
82 Иначе
82   Если (From == EUnit::Unspecified || To == EUnit::Unspecified)
84     Возвращает InValue
86   Иначе
86     Если (From == To)
88       Возвращает InValue
91 Выбор ветви — switch(FUnitConversion::GetUnitType(From))
93   Ветка EUnitType::Distance
93     Возвращает static_cast<T>(InValue * DistanceUnificationFactor(From) * (1.0 / DistanceUnificationFactor(To)))
94   Ветка EUnitType::Angle
94     Возвращает static_cast<T>(InValue * AngleUnificationFactor(From) * (1.0 / AngleUnificationFactor(To)))
95   Ветка EUnitType::Speed
95     Возвращает static_cast<T>(InValue * SpeedUnificationFactor(From) * (1.0 / SpeedUnificationFactor(To)))
96   Ветка EUnitType::AngularSpeed
96     Возвращает static_cast<T>(InValue * AngularSpeedUnificationFactor(From) * (1.0 / AngularSpeedUnificationFactor(To)))
97   Ветка EUnitType::Acceleration
97     Возвращает static_cast<T>(InValue * AccelerationUnificationFactor(From) * (1.0 / AccelerationUnificationFactor(To)))
98   Ветка EUnitType::Mass
98     Возвращает static_cast<T>(InValue * MassUnificationFactor(From) * (1.0 / MassUnificationFactor(To)))
99   Ветка EUnitType::Density
99     Возвращает static_cast<T>(InValue * DensityUnificationFactor(From) * (1.0 / DensityUnificationFactor(To)))
100   Ветка EUnitType::Force
100     Возвращает static_cast<T>(InValue * ForceUnificationFactor(From) * (1.0 / ForceUnificationFactor(To)))
101   Ветка EUnitType::Torque
101     Возвращает static_cast<T>(InValue * TorqueUnificationFactor(From) * (1.0 / TorqueUnificationFactor(To)))
102   Ветка EUnitType::PositionalImpulse
102     Возвращает static_cast<T>(InValue * PositionalImpulseUnificationFactor(From) * (1.0 / PositionalImpulseUnificationFactor(To)))
103   Ветка EUnitType::Frequency
103     Возвращает static_cast<T>(InValue * FrequencyUnificationFactor(From) * (1.0 / FrequencyUnificationFactor(To)))
104   Ветка EUnitType::DataSize
104     Возвращает static_cast<T>(InValue * DataSizeUnificationFactor(From) * (1.0 / DataSizeUnificationFactor(To)))
105   Ветка EUnitType::LuminousFlux
105     Возвращает InValue
106   Ветка EUnitType::Time
106     Возвращает static_cast<T>(InValue * TimeUnificationFactor(From) * (1.0 / TimeUnificationFactor(To)))
107   Ветка EUnitType::Multipliers
107     Возвращает static_cast<T>(InValue * MultiplierUnificationFactor(From) * (1.0 / MultiplierUnificationFactor(To)))
108   Ветка EUnitType::Stress
108     Возвращает static_cast<T>(InValue * StressUnificationFactor(From) * (1.0 / StressUnificationFactor(To)))
110   Ветка EUnitType::Temperature
112     Объявляет — double NewValue = InValue;
114     Если (From == EUnit::Celsius)
116       Записывает в NewValue значение NewValue + 273.15
118     Иначе
118       Если (From == EUnit::Farenheit)
120         Записывает в NewValue значение (NewValue + 459.67) * 5.0/9.0
123     Если (To == EUnit::Celsius)
125       Возвращает static_cast<T>(NewValue - 273.15)
127     Иначе
127       Если (To == EUnit::Farenheit)
129         Возвращает static_cast<T>(NewValue * 9.0/5.0 - 459.67)
131       Иначе
133         Возвращает static_cast<T>(NewValue)
137   Ветка EUnitType::Loudness
138   Ветка EUnitType::Impulse
139   Ветка EUnitType::LuminousIntensity
140   Ветка EUnitType::Illuminance
141   Ветка EUnitType::Luminance
142   Ветка EUnitType::PixelDensity
143   Ветка EUnitType::ExposureValue
144   Ветка EUnitType::NumberOf
145   Ветка default
145     Возвращает InValue
```

<a id="sym-1221043"></a>

## FUnitConversion::QuantizeUnitsToBestFit

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 150 · function

```
FNumericUnit<T> FUnitConversion::QuantizeUnitsToBestFit(T Value,EUnit Units)
```

AST · строки 150–202

```
152 Объявляет — auto OptionalBounds = UnitConversion::GetQuantizationBounds(Units);
153 Если (!OptionalBounds.IsSet())
155   Возвращает FNumericUnit<T>(Value, Units)
158 Объявляет — const auto& Bounds = *OptionalBounds.GetValue();
160 Объявляет — const int32 CurrentUnitIndex = (uint8)Units - (uint8)Bounds[0].Units;
162 Объявляет — EUnit NewUnits = Units;
163 Объявляет — double NewValue = Value;
165 Если (FMath::Abs(NewValue) > 1)
168   Цикл — for (int32 Index = CurrentUnitIndex; Index < Bounds.Num(); ++Index)
170     Если (Bounds[Index].Factor == 0)
172       Выходит из ближайшего цикла или switch — break;
175     Объявляет — const auto Tmp = NewValue / Bounds[Index].Factor;
177     Если (FMath::Abs(Tmp) < 1)
179       Выходит из ближайшего цикла или switch — break;
182     Записывает в NewValue значение Tmp
183     Записывает в NewUnits значение Bounds[Index + 1].Units
186 Иначе
186   Если (NewValue != 0)
189     Цикл — for (int32 Index = CurrentUnitIndex - 1; Index >= 0; --Index)
191       Обновляет NewValue операцией *= с Bounds[Index].Factor
192       Записывает в NewUnits значение Bounds[Index].Units
194       Если (FMath::Abs(NewValue) > 1)
196         Выходит из ближайшего цикла или switch — break;
201 Возвращает FNumericUnit<T>(NewValue, NewUnits)
```

<a id="sym-1221044"></a>

## FUnitConversion::CalculateDisplayUnit

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 205 · function

```
EUnit FUnitConversion::CalculateDisplayUnit(T Value,EUnit InUnits)
```

AST · строки 205–264

```
207 Если (InUnits == EUnit::Unspecified)
209   Возвращает EUnit::Unspecified
212 Объявляет — const TArray<EUnit>& DisplayUnits = Settings().GetDisplayUnits(GetUnitType(InUnits));
213 Если (DisplayUnits.Num() == 0)
215   Возвращает QuantizeUnitsToBestFit(Value, InUnits).Units
217 Если (DisplayUnits.Num() == 1)
219   Возвращает DisplayUnits[0]
223 Если (Value == 0)
225   Записывает в Value значение 1
228 Объявляет — int32 BestIndex = 0;
229 Цикл — for (int32 Index = 0; Index < DisplayUnits.Num() - 1; ++Index)
231   Объявляет — T Best, Next;
232   Если (std::is_signed_v<T>)
234     Записывает в Best значение FMath::Abs(Convert(Value, InUnits, DisplayUnits[BestIndex]))
235     Записывает в Next значение FMath::Abs(Convert(Value, InUnits, DisplayUnits[Index + 1]))
237   Иначе
239     Записывает в Best значение Convert(Value, InUnits, DisplayUnits[BestIndex])
240     Записывает в Next значение Convert(Value, InUnits, DisplayUnits[Index + 1])
243   Если (Best < 1.0 && Next >= 1.0)
245     Записывает в BestIndex значение Index + 1
247   Иначе
247     Если (Best < 1.0 && Next < 1.0)
249       Если (Next > Best)
251         Записывает в BestIndex значение Index + 1
254     Иначе
254       Если (Best >= 1.0 && Next >= 1.0)
256         Если (FMath::LogX(10.0f, Next) < FMath::LogX(10.0f, Best))
258           Записывает в BestIndex значение Index + 1
263 Возвращает DisplayUnits[BestIndex]
```

<a id="sym-1221045"></a>

## FNumericUnit::FNumericUnit

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 267 · function

```
FNumericUnit::FNumericUnit()
```

AST · строки 267–269

```
268 Инициализирует — : Units(EUnit::Unspecified)
269 Пустое тело функции.
```

<a id="sym-1221046"></a>

## FNumericUnit::FNumericUnit

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 272 · function

```
FNumericUnit::FNumericUnit(const NumericType & InValue,EUnit InUnits)
```

AST · строки 272–274

```
273 Инициализирует — : Value(InValue), Units(InUnits)
274 Пустое тело функции.
```

<a id="sym-1221047"></a>

## FNumericUnit::FNumericUnit

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 277 · function

```
FNumericUnit::FNumericUnit(const FNumericUnit & Other)
```

AST · строки 277–281

```
278 Инициализирует — : Units(EUnit::Unspecified)
280 Записывает в (*this) значение Other
```

<a id="sym-1221048"></a>

## FNumericUnit::operator =

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 284 · function

```
FNumericUnit<NumericType> & FNumericUnit::operator =(const FNumericUnit & Other)
```

Границы Ctags · строки 284–288

```
286 Вызывает CopyValueWithConversion(Other)
287 Возвращает *this
```

<a id="sym-1221049"></a>

## FNumericUnit::FNumericUnit

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 292 · function

```
FNumericUnit::FNumericUnit(const FNumericUnit<OtherType> & Other)
```

AST · строки 292–296

```
293 Инициализирует — : Units(EUnit::Unspecified)
295 Записывает в (*this) значение Other
```

<a id="sym-1221050"></a>

## FNumericUnit::operator =

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 299 · function

```
FNumericUnit<NumericType> & FNumericUnit::operator =(const FNumericUnit<OtherType> & Other)
```

Границы Ctags · строки 299–303

```
301 Вызывает CopyValueWithConversion(Other)
302 Возвращает *this
```

<a id="sym-1221051"></a>

## FNumericUnit::ConvertTo

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 307 · function

```
TOptional<FNumericUnit<NumericType>> FNumericUnit::ConvertTo(EUnit ToUnits) const
```

AST · строки 307–319

```
309 Если (Units == EUnit::Unspecified)
311   Возвращает FNumericUnit(Value, ToUnits)
313 Иначе
313   Если (FUnitConversion::AreUnitsCompatible(Units, ToUnits))
315     Возвращает FNumericUnit<NumericType>(FUnitConversion::Convert(Value, Units, ToUnits), ToUnits)
318 Возвращает TOptional<FNumericUnit<NumericType>>()
```

<a id="sym-1221052"></a>

## FNumericUnit::QuantizeUnitsToBestFit

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 322 · function

```
FNumericUnit<NumericType> FNumericUnit::QuantizeUnitsToBestFit() const
```

Возвращает результат FUnitConversion::QuantizeUnitsToBestFit с аргументами Value, Units. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–325

```
324 Возвращает FUnitConversion::QuantizeUnitsToBestFit(Value, Units)
```

<a id="sym-1221053"></a>

## FNumericUnit::TryParseExpression

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 328 · function

```
TValueOrError<FNumericUnit<NumericType>,FText> FNumericUnit::TryParseExpression(const TCHAR * InExpression,EUnit InDefaultUnit,const FNumericUnit<NumericType> & InExistingValue)
```

AST · строки 328–338

```
330 Объявляет — TValueOrError<FNumericUnit<double>, FText> Result = UnitConversion::TryParseExpression(InExpression, InDefaultUnit, InExistingValue);
331 Если (Result.IsValid())
333   Объявляет — const auto& Value = Result.GetValue();
334   Возвращает MakeValue(FNumericUnit<NumericType>((NumericType)Value.Value, Value.Units))
337 Возвращает MakeError(Result.GetError())
```

<a id="sym-1221054"></a>

## FNumericUnit::TryParseString

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 341 · function

```
TOptional<FNumericUnit<NumericType>> FNumericUnit::TryParseString(const TCHAR * InSource)
```

AST · строки 341–377

```
343 Объявляет — TOptional<FNumericUnit<NumericType>> Result;
344 Если (!InSource || !*InSource)
346   Возвращает Result
349 Объявляет — const TCHAR* NumberEnd = nullptr;
350 Если (!ExtractNumberBoundary(InSource, NumberEnd))
352   Возвращает Result
355 Объявляет — NumericType NewValue;
356 Вызывает LexFromString(NewValue, InSource)
359 Цикл с условием — while(FChar::IsWhitespace(*NumberEnd))
359   Операция — ++NumberEnd
361 Если (*NumberEnd == '\0')
364   Вызывает Result.Emplace(NewValue)
366 Иначе
369   Объявляет — auto NewUnits = FUnitConversion::UnitFromString(NumberEnd);
370   Если (NewUnits)
372     Вызывает Result.Emplace(NewValue, NewUnits.GetValue())
376 Возвращает Result
```

<a id="sym-1221055"></a>

## FNumericUnit::CopyValueWithConversion

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 381 · function

```
void FNumericUnit::CopyValueWithConversion(const FNumericUnit<OtherType> & Other)
```

AST · строки 381–409

```
383 Если (Units != EUnit::Unspecified && Other.Units != EUnit::Unspecified)
385   Если (Units == Other.Units)
387     Записывает в Value значение Other.Value
389   Иначе
389     Если (FUnitConversion::AreUnitsCompatible(Units, Other.Units))
391       Записывает в Value значение FUnitConversion::Convert(Other.Value, Other.Units, Units)
393     Иначе
398 Иначе
401   Если (Units == EUnit::Unspecified)
404     Записывает в const_cast<EUnit&>(Units) значение Other.Units
407   Записывает в Value значение Other.Value
```

<a id="sym-1221056"></a>

## FNumericUnit::ExtractNumberBoundary

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 412 · function

```
bool FNumericUnit::ExtractNumberBoundary(const TCHAR * Start,const TCHAR * & End)
```

AST · строки 412–437

```
414 Цикл с условием — while(FChar::IsWhitespace(*Start))
414   Операция — ++Start
416 Записывает в End значение Start
417 Если (*End == '-' || *End == '+')
419   Операция — End++
422 Объявляет — bool bHasDot = false;
423 Цикл с условием — while (FChar::IsDigit(*End) || *End == '.')
425   Если (*End == '.')
427     Если (bHasDot)
429       Возвращает false
431     Записывает в bHasDot значение true
433   Операция — ++End
436 Возвращает true
```

<a id="sym-1221057"></a>

## operator <<

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 444 · function

```
TStringBuilderBase<CharType> & operator <<(TStringBuilderBase<CharType> & Builder,const FNumericUnit<T> & NumericUnit)
```

Границы Ctags · строки 444–450

```
446 Операция — Builder << NumericUnit.Value
447 Операция — Builder << ANSITEXTVIEW(" ")
448 Операция — Builder << FUnitConversion::GetUnitDisplayString(NumericUnit.Units)
449 Возвращает Builder
```

<a id="sym-1221058"></a>

## LexToString

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 453 · function

```
FString LexToString(const FNumericUnit<T> & NumericUnit)
```

AST · строки 453–458

```
455 Объявляет — TStringBuilder<128> Builder;
456 Операция — Builder << NumericUnit
457 Возвращает FString(Builder)
```

<a id="sym-1221059"></a>

## LexToSanitizedString

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 461 · function

```
FString LexToSanitizedString(const FNumericUnit<T> & NumericUnit)
```

AST · строки 461–468

```
463 Объявляет — FString String = LexToSanitizedString(NumericUnit.Value);
464 Обновляет String операцией += с TEXT(" ")
465 Обновляет String операцией += с FUnitConversion::GetUnitDisplayString(NumericUnit.Units)
467 Возвращает String
```

<a id="sym-1221060"></a>

## LexFromString

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 471 · function

```
void LexFromString(FNumericUnit<T> & OutValue,const TCHAR * String)
```

AST · строки 471–478

```
473 Объявляет — auto Parsed = FNumericUnit<T>::TryParseString(String);
474 Если (Parsed)
476   Записывает в OutValue значение Parsed.GetValue()
```

<a id="sym-1221061"></a>

## LexTryParseString

Source/Runtime/Core/Public/Math/UnitConversion.inl, строка 481 · function

```
bool LexTryParseString(FNumericUnit<T> & OutValue,const TCHAR * String)
```

AST · строки 481–491

```
483 Объявляет — auto Parsed = FNumericUnit<T>::TryParseString(String);
484 Если (Parsed)
486   Записывает в OutValue значение Parsed.GetValue()
487   Возвращает true
490 Возвращает false
```

<a id="sym-1221062"></a>

## VectorRegister4Double::VectorRegister4Double

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 53 · prototype

```
VectorRegister4Double::VectorRegister4Double()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1221063"></a>

## VectorRegister4Double::VectorRegister4Double

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 55 · function

```
VectorRegister4Double::VectorRegister4Double(const VectorRegister2Double & InXY,const VectorRegister2Double & InZW)
```

AST · строки 55–61

```
57 Записывает в V[0] значение InXY.V[0]
58 Записывает в V[1] значение InXY.V[1]
59 Записывает в V[2] значение InZW.V[0]
60 Записывает в V[3] значение InZW.V[1]
```

<a id="sym-1221064"></a>

## VectorRegister4Double::VectorRegister4Double

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 63 · function

```
VectorRegister4Double::VectorRegister4Double(VectorRegister2Double InXY,VectorRegister2Double InZW,VectorRegisterConstInit)
```

Границы Ctags · строки 63–65

```
65 Пустое тело функции.
```

<a id="sym-1221065"></a>

## VectorRegister4Double::VectorRegister4Double

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 68 · function

```
VectorRegister4Double::VectorRegister4Double(const VectorRegister4Float & FloatVector)
```

AST · строки 68–74

```
70 Записывает в V[0] значение FloatVector.V[0]
71 Записывает в V[1] значение FloatVector.V[1]
72 Записывает в V[2] значение FloatVector.V[2]
73 Записывает в V[3] значение FloatVector.V[3]
```

<a id="sym-1221066"></a>

## VectorRegister4Double::operator =

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 77 · function

```
VectorRegister4Double & VectorRegister4Double::operator =(const VectorRegister4Float & From)
```

Границы Ctags · строки 77–84

```
79 Записывает в V[0] значение From.V[0]
80 Записывает в V[1] значение From.V[1]
81 Записывает в V[2] значение From.V[2]
82 Записывает в V[3] значение From.V[3]
83 Возвращает *this
```

<a id="sym-1221067"></a>

## VectorLoadAligned

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 105 · prototype

```
VectorRegister4Float VectorLoadAligned(const float * Ptr)
```

[Разбор связанной реализации](symbols-1222.md#sym-1221110)

Комментарий исходника

```
Forward declarations
```

<a id="sym-1221068"></a>

## VectorLoadAligned

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 106 · prototype

```
VectorRegister4Double VectorLoadAligned(const double * Ptr)
```

[Разбор связанной реализации](symbols-1222.md#sym-1221111)

<a id="sym-1221069"></a>

## VectorStoreAligned

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 107 · prototype

```
void VectorStoreAligned(const VectorRegister4Float & Vec,float * Ptr)
```

[Разбор связанной реализации](symbols-1222.md#sym-1221120)

<a id="sym-1221070"></a>

## VectorStoreAligned

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 108 · prototype

```
void VectorStoreAligned(const VectorRegister4Double & Vec,double * Dst)
```

[Разбор связанной реализации](symbols-1222.md#sym-1221121)

<a id="sym-1221071"></a>

## AlignedFloat4::AlignedFloat4

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 116 · function

```
AlignedFloat4::AlignedFloat4(const VectorRegister4Float & Vec)
```

Передаёт управление VectorStoreAligned с аргументами Vec, V. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает VectorStoreAligned(Vec, V)
```

<a id="sym-1221072"></a>

## AlignedFloat4::operator []

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 121 · function

```
float AlignedFloat4::operator [](int32 Index) const
```

Возвращает результат индексирования V значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа V.

AST · строки 121–121

```
121 Возвращает V[Index]
```

<a id="sym-1221073"></a>

## AlignedFloat4::operator []

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 122 · function

```
float & AlignedFloat4::operator [](int32 Index)
```

Возвращает результат индексирования V значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа V.

Границы Ctags · строки 122–122

```
122 Возвращает V[Index]
```

<a id="sym-1221074"></a>

## AlignedFloat4::ToVectorRegister

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 124 · function

```
VectorRegister4Float AlignedFloat4::ToVectorRegister() const
```

Возвращает результат VectorLoadAligned с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает VectorLoadAligned(V)
```

<a id="sym-1221075"></a>

## AlignedDouble4::AlignedDouble4

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 136 · function

```
AlignedDouble4::AlignedDouble4(const VectorRegister4Double & Vec)
```

Передаёт управление VectorStoreAligned с аргументами Vec, V. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает VectorStoreAligned(Vec, V)
```

<a id="sym-1221076"></a>

## AlignedDouble4::operator []

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 141 · function

```
double AlignedDouble4::operator [](int32 Index) const
```

Возвращает результат индексирования V значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа V.

AST · строки 141–141

```
141 Возвращает V[Index]
```

<a id="sym-1221077"></a>

## AlignedDouble4::operator []

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 142 · function

```
double & AlignedDouble4::operator [](int32 Index)
```

Возвращает результат индексирования V значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа V.

Границы Ctags · строки 142–142

```
142 Возвращает V[Index]
```

<a id="sym-1221078"></a>

## AlignedDouble4::ToVectorRegister

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 144 · function

```
VectorRegister4Double AlignedDouble4::ToVectorRegister() const
```

Возвращает результат VectorLoadAligned с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает VectorLoadAligned(V)
```

<a id="sym-1221079"></a>

## MakeVectorRegister2Double

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 158 · function

```
VectorRegister2Double MakeVectorRegister2Double(double X,double Y)
```

AST · строки 158–164

```
160 Объявляет — VectorRegister2Double Result;
161 Записывает в Result.V[0] значение X
162 Записывает в Result.V[1] значение Y
163 Возвращает Result
```

<a id="sym-1221080"></a>

## MakeVectorRegisterFloat

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 175 · function

```
VectorRegister4Float MakeVectorRegisterFloat(uint32 X,uint32 Y,uint32 Z,uint32 W)
```

AST · строки 175–183

```
177 Объявляет — VectorRegister4Float Vec;
178 Записывает в ((uint32&)Vec.V[0]) значение X
179 Записывает в ((uint32&)Vec.V[1]) значение Y
180 Записывает в ((uint32&)Vec.V[2]) значение Z
181 Записывает в ((uint32&)Vec.V[3]) значение W
182 Возвращает Vec
```

<a id="sym-1221081"></a>

## MakeVectorRegisterDouble

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 185 · function

```
VectorRegister4Double MakeVectorRegisterDouble(uint64 X,uint64 Y,uint64 Z,uint64 W)
```

AST · строки 185–193

```
187 Объявляет — VectorRegister4Double Vec;
188 Записывает в ((uint64&)Vec.V[0]) значение X
189 Записывает в ((uint64&)Vec.V[1]) значение Y
190 Записывает в ((uint64&)Vec.V[2]) значение Z
191 Записывает в ((uint64&)Vec.V[3]) значение W
192 Возвращает Vec
```

<a id="sym-1221082"></a>

## MakeVectorRegister

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 195 · function

```
VectorRegister4Float MakeVectorRegister(uint32 X,uint32 Y,uint32 Z,uint32 W)
```

Возвращает результат MakeVectorRegisterFloat с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает MakeVectorRegisterFloat(X, Y, Z, W)
```

<a id="sym-1221083"></a>

## MakeVectorRegisterFloatMask

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 201 · function

```
VectorRegister4Float MakeVectorRegisterFloatMask(uint32 X,uint32 Y,uint32 Z,uint32 W)
```

Возвращает результат MakeVectorRegisterFloat с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает MakeVectorRegisterFloat(X, Y, Z, W)
```

<a id="sym-1221084"></a>

## MakeVectorRegisterDoubleMask

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 206 · function

```
VectorRegister4Double MakeVectorRegisterDoubleMask(uint64 X,uint64 Y,uint64 Z,uint64 W)
```

Возвращает результат MakeVectorRegisterDouble с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает MakeVectorRegisterDouble(X, Y, Z, W)
```

<a id="sym-1221085"></a>

## MakeVectorRegisterFloat

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 220 · function

```
VectorRegister4Float MakeVectorRegisterFloat(float X,float Y,float Z,float W)
```

AST · строки 220–228

```
222 Объявляет — VectorRegister4Float Vec;
223 Записывает в Vec.V[0] значение X
224 Записывает в Vec.V[1] значение Y
225 Записывает в Vec.V[2] значение Z
226 Записывает в Vec.V[3] значение W
227 Возвращает Vec
```

<a id="sym-1221086"></a>

## MakeVectorRegisterDouble

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 230 · function

```
VectorRegister4Double MakeVectorRegisterDouble(double X,double Y,double Z,double W)
```

AST · строки 230–238

```
232 Объявляет — VectorRegister4Double Vec;
233 Записывает в Vec.V[0] значение X
234 Записывает в Vec.V[1] значение Y
235 Записывает в Vec.V[2] значение Z
236 Записывает в Vec.V[3] значение W
237 Возвращает Vec
```

<a id="sym-1221087"></a>

## MakeVectorRegisterDouble

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 240 · function

```
VectorRegister4Double MakeVectorRegisterDouble(const VectorRegister2Double & XY,const VectorRegister2Double & ZW)
```

Возвращает результат VectorRegister4Double с аргументами XY, ZW. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает VectorRegister4Double(XY, ZW)
```

<a id="sym-1221088"></a>

## MakeVectorRegister

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 245 · function

```
VectorRegister4Float MakeVectorRegister(float X,float Y,float Z,float W)
```

Возвращает результат MakeVectorRegisterFloat с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает MakeVectorRegisterFloat(X, Y, Z, W)
```

<a id="sym-1221089"></a>

## MakeVectorRegister

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 250 · function

```
VectorRegister4Double MakeVectorRegister(double X,double Y,double Z,double W)
```

Возвращает результат MakeVectorRegisterDouble с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает MakeVectorRegisterDouble(X, Y, Z, W)
```

<a id="sym-1221090"></a>

## MakeVectorRegisterDouble

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 256 · function

```
VectorRegister4Double MakeVectorRegisterDouble(const VectorRegister4Float & From)
```

Возвращает результат VectorRegister4Double с аргументами From. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает VectorRegister4Double(From)
```

<a id="sym-1221091"></a>

## MakeVectorRegisterFloatFromDouble

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 262 · function

```
VectorRegister4Float MakeVectorRegisterFloatFromDouble(const VectorRegister4Double & Vec4d)
```

AST · строки 262–270

```
264 Объявляет — VectorRegister4Float Vec;
265 Записывает в Vec.V[0] значение float(Vec4d.V[0])
266 Записывает в Vec.V[1] значение float(Vec4d.V[1])
267 Записывает в Vec.V[2] значение float(Vec4d.V[2])
268 Записывает в Vec.V[3] значение float(Vec4d.V[3])
269 Возвращает Vec
```

<a id="sym-1221092"></a>

## MakeVectorRegisterInt

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 282 · function

```
VectorRegister4Int MakeVectorRegisterInt(int32 X,int32 Y,int32 Z,int32 W)
```

AST · строки 282–290

```
284 Объявляет — VectorRegister4Int Vec;
285 Записывает в ((int32&)Vec.V[0]) значение X
286 Записывает в ((int32&)Vec.V[1]) значение Y
287 Записывает в ((int32&)Vec.V[2]) значение Z
288 Записывает в ((int32&)Vec.V[3]) значение W
289 Возвращает Vec
```

<a id="sym-1221093"></a>

## MakeVectorRegisterIntConstant

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 292 · function

```
VectorRegister4Int MakeVectorRegisterIntConstant(int32 X,int32 Y,int32 Z,int32 W)
```

AST · строки 292–295

```
294 Возвращает VectorRegister4Int { X, Y, Z, W }
```

<a id="sym-1221094"></a>

## MakeVectorRegisterFloatConstant

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 297 · function

```
VectorRegister4Float MakeVectorRegisterFloatConstant(float X,float Y,float Z,float W)
```

AST · строки 297–300

```
299 Возвращает VectorRegister4Float { X, Y, Z, W }
```

<a id="sym-1221095"></a>

## MakeVectorRegister2DoubleConstant

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 302 · function

```
VectorRegister2Double MakeVectorRegister2DoubleConstant(double X,double Y)
```

AST · строки 302–305

```
304 Возвращает VectorRegister2Double { X, Y }
```

<a id="sym-1221096"></a>

## MakeVectorRegisterInt64

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 307 · function

```
VectorRegister4Int MakeVectorRegisterInt64(int64 X,int64 Y)
```

AST · строки 307–313

```
309 Объявляет — VectorRegister4Int Vec;
310 Записывает в ((int64&)Vec.V[0]) значение X
311 Записывает в ((int64&)Vec.V[2]) значение Y
312 Возвращает Vec
```

<a id="sym-1221097"></a>

## VectorZeroFloat

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 331 · function

```
VectorRegister4Float VectorZeroFloat(void)
```

AST · строки 331–334

```
333 Возвращает GlobalVectorConstants::FloatZero
```

<a id="sym-1221098"></a>

## VectorZeroDouble

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 336 · function

```
VectorRegister4Double VectorZeroDouble(void)
```

AST · строки 336–339

```
338 Возвращает GlobalVectorConstants::DoubleZero
```

<a id="sym-1221099"></a>

## VectorOneFloat

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 346 · function

```
VectorRegister4Float VectorOneFloat(void)
```

AST · строки 346–349

```
348 Возвращает GlobalVectorConstants::FloatOne
```

<a id="sym-1221100"></a>

## VectorOneDouble

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 351 · function

```
VectorRegister4Double VectorOneDouble(void)
```

AST · строки 351–354

```
353 Возвращает GlobalVectorConstants::DoubleOne
```

<a id="sym-1221101"></a>

## VectorGetComponentImpl

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 364 · function

```
float VectorGetComponentImpl(const VectorRegister4Float & Vec)
```

Возвращает результат индексирования Vec.V значением ComponentIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Vec.V.

AST · строки 364–367

```
366 Возвращает Vec.V[ComponentIndex]
```

<a id="sym-1221102"></a>

## VectorGetComponentDynamic

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 369 · function

```
float VectorGetComponentDynamic(const VectorRegister4Float & Vec,uint32 ComponentIndex)
```

Возвращает результат индексирования Vec.V значением ComponentIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Vec.V.

AST · строки 369–372

```
371 Возвращает Vec.V[ComponentIndex]
```

<a id="sym-1221103"></a>

## VectorGetComponentImpl

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 375 · function

```
double VectorGetComponentImpl(const VectorRegister4Double & Vec)
```

Возвращает результат индексирования Vec.V значением ComponentIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Vec.V.

AST · строки 375–378

```
377 Возвращает Vec.V[ComponentIndex]
```

<a id="sym-1221104"></a>

## VectorGetComponentDynamic

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 380 · function

```
double VectorGetComponentDynamic(const VectorRegister4Double & Vec,uint32 ComponentIndex)
```

Возвращает результат индексирования Vec.V значением ComponentIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Vec.V.

AST · строки 380–383

```
382 Возвращает Vec.V[ComponentIndex]
```

<a id="sym-1221105"></a>

## VectorLoad

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 394 · function

```
VectorRegister4Float VectorLoad(const float * Ptr)
```

Возвращает результат MakeVectorRegisterFloat с аргументами Ptr[0], Ptr[1], Ptr[2], Ptr[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–397

```
396 Возвращает MakeVectorRegisterFloat(Ptr[0], Ptr[1], Ptr[2], Ptr[3])
```

<a id="sym-1221106"></a>

## VectorLoad

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 399 · function

```
VectorRegister4Double VectorLoad(const double * Ptr)
```

Возвращает результат MakeVectorRegisterDouble с аргументами Ptr[0], Ptr[1], Ptr[2], Ptr[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–402

```
401 Возвращает MakeVectorRegisterDouble(Ptr[0], Ptr[1], Ptr[2], Ptr[3])
```

<a id="sym-1221107"></a>

## VectorLoad16

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 410 · function

```
VectorRegister4x4Float VectorLoad16(const float * Ptr)
```

AST · строки 410–418

```
412 Объявляет — VectorRegister4x4Float Result;
413 Записывает в Result.val[0] значение VectorLoad(Ptr)
414 Записывает в Result.val[1] значение VectorLoad(Ptr + 4)
415 Записывает в Result.val[2] значение VectorLoad(Ptr + 8)
416 Записывает в Result.val[3] значение VectorLoad(Ptr + 12)
417 Возвращает Result
```

<a id="sym-1221108"></a>

## VectorLoadFloat3

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 427 · function

```
VectorRegister4Double VectorLoadFloat3(const double * Ptr)
```

Возвращает результат MakeVectorRegisterDouble с аргументами Ptr[0], Ptr[1], Ptr[2], 0.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–430

```
429 Возвращает MakeVectorRegisterDouble(Ptr[0], Ptr[1], Ptr[2], 0.0)
```

<a id="sym-1221109"></a>

## VectorLoadFloat3_W1

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 439 · function

```
VectorRegister4Double VectorLoadFloat3_W1(const double * Ptr)
```

Возвращает результат MakeVectorRegisterDouble с аргументами Ptr[0], Ptr[1], Ptr[2], 1.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 439–442

```
441 Возвращает MakeVectorRegisterDouble(Ptr[0], Ptr[1], Ptr[2], 1.0)
```

<a id="sym-1221110"></a>

## VectorLoadAligned

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 451 · function

```
VectorRegister4Float VectorLoadAligned(const float * Ptr)
```

Возвращает результат VectorLoad с аргументами Ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–454

```
453 Возвращает VectorLoad(Ptr)
```

<a id="sym-1221111"></a>

## VectorLoadAligned

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 456 · function

```
VectorRegister4Double VectorLoadAligned(const double * Ptr)
```

Возвращает результат VectorLoad с аргументами Ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–459

```
458 Возвращает VectorLoad(Ptr)
```

<a id="sym-1221112"></a>

## VectorLoadFloat1

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 468 · function

```
VectorRegister4Float VectorLoadFloat1(const float * Ptr)
```

Возвращает результат MakeVectorRegisterFloat с аргументами Ptr[0], Ptr[0], Ptr[0], Ptr[0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 468–471

```
470 Возвращает MakeVectorRegisterFloat(Ptr[0], Ptr[0], Ptr[0], Ptr[0])
```

<a id="sym-1221113"></a>

## VectorLoadDouble1

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 473 · function

```
VectorRegister4Double VectorLoadDouble1(const double * Ptr)
```

Возвращает результат MakeVectorRegisterDouble с аргументами Ptr[0], Ptr[0], Ptr[0], Ptr[0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–476

```
475 Возвращает MakeVectorRegisterDouble(Ptr[0], Ptr[0], Ptr[0], Ptr[0])
```

<a id="sym-1221114"></a>

## VectorLoadFloat2

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 485 · function

```
VectorRegister4Float VectorLoadFloat2(const float * Ptr)
```

Возвращает результат MakeVectorRegisterFloat с аргументами Ptr[0], Ptr[1], Ptr[0], Ptr[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 485–488

```
487 Возвращает MakeVectorRegisterFloat(Ptr[0], Ptr[1], Ptr[0], Ptr[1])
```

<a id="sym-1221115"></a>

## VectorLoadFloat2

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 490 · function

```
VectorRegister4Double VectorLoadFloat2(const double * Ptr)
```

Возвращает результат MakeVectorRegisterDouble с аргументами Ptr[0], Ptr[1], Ptr[0], Ptr[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–493

```
492 Возвращает MakeVectorRegisterDouble(Ptr[0], Ptr[1], Ptr[0], Ptr[1])
```

<a id="sym-1221116"></a>

## VectorLoadTwoPairsFloat

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 503 · function

```
VectorRegister4Float VectorLoadTwoPairsFloat(const float * Ptr1,const float * Ptr2)
```

Возвращает результат MakeVectorRegister с аргументами Ptr1[0], Ptr1[1], Ptr2[0], Ptr2[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–506

```
505 Возвращает MakeVectorRegister(Ptr1[0], Ptr1[1], Ptr2[0], Ptr2[1])
```

<a id="sym-1221117"></a>

## VectorLoadTwoPairsFloat

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 507 · function

```
VectorRegister4Double VectorLoadTwoPairsFloat(const double * Ptr1,const double * Ptr2)
```

Возвращает результат MakeVectorRegister с аргументами Ptr1[0], Ptr1[1], Ptr2[0], Ptr2[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 507–510

```
509 Возвращает MakeVectorRegister(Ptr1[0], Ptr1[1], Ptr2[0], Ptr2[1])
```

<a id="sym-1221118"></a>

## VectorSetFloat1

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 518 · function

```
VectorRegister4Float VectorSetFloat1(float F)
```

Возвращает результат MakeVectorRegisterFloat с аргументами F, F, F, F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–521

```
520 Возвращает MakeVectorRegisterFloat(F, F, F, F)
```

<a id="sym-1221119"></a>

## VectorSetFloat1

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 523 · function

```
VectorRegister4Double VectorSetFloat1(double D)
```

Возвращает результат MakeVectorRegisterDouble с аргументами D, D, D, D. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 523–526

```
525 Возвращает MakeVectorRegisterDouble(D, D, D, D)
```

<a id="sym-1221120"></a>

## VectorStoreAligned

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 534 · function

```
void VectorStoreAligned(const VectorRegister4Float & Vec,float * Dst)
```

AST · строки 534–537

```
536 Вызывает FMemory::Memcpy(Dst, &Vec, 4 * sizeof(float))
```

<a id="sym-1221121"></a>

## VectorStoreAligned

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 539 · function

```
void VectorStoreAligned(const VectorRegister4Double & Vec,double * Dst)
```

AST · строки 539–542

```
541 Вызывает FMemory::Memcpy(Dst, &Vec, 4 * sizeof(double))
```

<a id="sym-1221122"></a>

## VectorStoreAlignedStreamed

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 550 · function

```
void VectorStoreAlignedStreamed(const VectorRegister4Float & Vec,float * Dst)
```

Передаёт управление VectorStoreAligned с аргументами Vec, Dst. Сам вызов записан как отдельная инструкция.

AST · строки 550–553

```
552 Вызывает VectorStoreAligned(Vec, Dst)
```

<a id="sym-1221123"></a>

## VectorStoreAlignedStreamed

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 555 · function

```
void VectorStoreAlignedStreamed(const VectorRegister4Double & Vec,double * Dst)
```

Передаёт управление VectorStoreAligned с аргументами Vec, Dst. Сам вызов записан как отдельная инструкция.

AST · строки 555–558

```
557 Вызывает VectorStoreAligned(Vec, Dst)
```

<a id="sym-1221124"></a>

## VectorStore

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 566 · function

```
void VectorStore(const VectorRegister4Float & Vec,float * Dst)
```

AST · строки 566–569

```
568 Вызывает FMemory::Memcpy(Dst, &(Vec), 4 * sizeof(float))
```

<a id="sym-1221125"></a>

## VectorStore

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 571 · function

```
void VectorStore(const VectorRegister4Double & Vec,double * Dst)
```

AST · строки 571–574

```
573 Вызывает FMemory::Memcpy(Dst, &(Vec), 4 * sizeof(double))
```

<a id="sym-1221126"></a>

## VectorStore16

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 582 · function

```
void VectorStore16(const VectorRegister4x4Float & Vec,float * Dst)
```

AST · строки 582–585

```
584 Вызывает FMemory::Memcpy(Dst, &(Vec), 16 * sizeof(float))
```

<a id="sym-1221127"></a>

## VectorStoreFloat3

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 594 · function

```
void VectorStoreFloat3(const VectorRegister4Float & Vec,float * Dst)
```

AST · строки 594–597

```
596 Вызывает FMemory::Memcpy(Dst, &(Vec), 3 * sizeof(float))
```

<a id="sym-1221128"></a>

## VectorStoreFloat3

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 599 · function

```
void VectorStoreFloat3(const VectorRegister4Double & Vec,double * Dst)
```

AST · строки 599–602

```
601 Вызывает FMemory::Memcpy(Dst, &(Vec), 3 * sizeof(double))
```

<a id="sym-1221129"></a>

## VectorStoreFloat1

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 610 · function

```
void VectorStoreFloat1(const VectorRegister4Float & Vec,float * Dst)
```

AST · строки 610–613

```
612 Вызывает FMemory::Memcpy(Dst, &(Vec), 1 * sizeof(float))
```

<a id="sym-1221130"></a>

## VectorStoreFloat1

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 615 · function

```
void VectorStoreFloat1(const VectorRegister4Double & Vec,double * Dst)
```

AST · строки 615–618

```
617 Вызывает FMemory::Memcpy(Dst, &(Vec), 1 * sizeof(double))
```

<a id="sym-1221131"></a>

## VectorAbs

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 661 · function

```
VectorRegister4Float VectorAbs(const VectorRegister4Float & Vec)
```

AST · строки 661–669

```
663 Объявляет — VectorRegister4Float Vec2;
664 Записывает в Vec2.V[0] значение FMath::Abs(Vec.V[0])
665 Записывает в Vec2.V[1] значение FMath::Abs(Vec.V[1])
666 Записывает в Vec2.V[2] значение FMath::Abs(Vec.V[2])
667 Записывает в Vec2.V[3] значение FMath::Abs(Vec.V[3])
668 Возвращает Vec2
```

<a id="sym-1221132"></a>

## VectorAbs

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 671 · function

```
VectorRegister4Double VectorAbs(const VectorRegister4Double & Vec)
```

AST · строки 671–679

```
673 Объявляет — VectorRegister4Double Vec2;
674 Записывает в Vec2.V[0] значение FMath::Abs(Vec.V[0])
675 Записывает в Vec2.V[1] значение FMath::Abs(Vec.V[1])
676 Записывает в Vec2.V[2] значение FMath::Abs(Vec.V[2])
677 Записывает в Vec2.V[3] значение FMath::Abs(Vec.V[3])
678 Возвращает Vec2
```

<a id="sym-1221133"></a>

## VectorNegate

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 687 · function

```
VectorRegister4Float VectorNegate(const VectorRegister4Float & Vec)
```

AST · строки 687–690

```
689 Возвращает MakeVectorRegisterFloat(-(Vec).V[0], -(Vec).V[1], -(Vec).V[2], -(Vec).V[3])
```

<a id="sym-1221134"></a>

## VectorNegate

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 692 · function

```
VectorRegister4Double VectorNegate(const VectorRegister4Double & Vec)
```

AST · строки 692–695

```
694 Возвращает MakeVectorRegisterDouble(-(Vec).V[0], -(Vec).V[1], -(Vec).V[2], -(Vec).V[3])
```

<a id="sym-1221135"></a>

## VectorAdd

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 704 · function

```
VectorRegister4Float VectorAdd(const VectorRegister4Float & Vec1,const VectorRegister4Float & Vec2)
```

AST · строки 704–712

```
706 Объявляет — VectorRegister4Float Vec;
707 Записывает в Vec.V[0] значение Vec1.V[0] + Vec2.V[0]
708 Записывает в Vec.V[1] значение Vec1.V[1] + Vec2.V[1]
709 Записывает в Vec.V[2] значение Vec1.V[2] + Vec2.V[2]
710 Записывает в Vec.V[3] значение Vec1.V[3] + Vec2.V[3]
711 Возвращает Vec
```

<a id="sym-1221136"></a>

## VectorAdd

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 714 · function

```
VectorRegister4Double VectorAdd(const VectorRegister4Double & Vec1,const VectorRegister4Double & Vec2)
```

AST · строки 714–722

```
716 Объявляет — VectorRegister4Double Vec;
717 Записывает в Vec.V[0] значение Vec1.V[0] + Vec2.V[0]
718 Записывает в Vec.V[1] значение Vec1.V[1] + Vec2.V[1]
719 Записывает в Vec.V[2] значение Vec1.V[2] + Vec2.V[2]
720 Записывает в Vec.V[3] значение Vec1.V[3] + Vec2.V[3]
721 Возвращает Vec
```

<a id="sym-1221137"></a>

## VectorSubtract

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 731 · function

```
VectorRegister4Float VectorSubtract(const VectorRegister4Float & Vec1,const VectorRegister4Float & Vec2)
```

AST · строки 731–739

```
733 Объявляет — VectorRegister4Float Vec;
734 Записывает в Vec.V[0] значение Vec1.V[0] - Vec2.V[0]
735 Записывает в Vec.V[1] значение Vec1.V[1] - Vec2.V[1]
736 Записывает в Vec.V[2] значение Vec1.V[2] - Vec2.V[2]
737 Записывает в Vec.V[3] значение Vec1.V[3] - Vec2.V[3]
738 Возвращает Vec
```

<a id="sym-1221138"></a>

## VectorSubtract

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 741 · function

```
VectorRegister4Double VectorSubtract(const VectorRegister4Double & Vec1,const VectorRegister4Double & Vec2)
```

AST · строки 741–749

```
743 Объявляет — VectorRegister4Double Vec;
744 Записывает в Vec.V[0] значение Vec1.V[0] - Vec2.V[0]
745 Записывает в Vec.V[1] значение Vec1.V[1] - Vec2.V[1]
746 Записывает в Vec.V[2] значение Vec1.V[2] - Vec2.V[2]
747 Записывает в Vec.V[3] значение Vec1.V[3] - Vec2.V[3]
748 Возвращает Vec
```

<a id="sym-1221139"></a>

## VectorMultiply

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 758 · function

```
VectorRegister4Float VectorMultiply(const VectorRegister4Float & Vec1,const VectorRegister4Float & Vec2)
```

AST · строки 758–766

```
760 Объявляет — VectorRegister4Float Vec;
761 Записывает в Vec.V[0] значение Vec1.V[0] * Vec2.V[0]
762 Записывает в Vec.V[1] значение Vec1.V[1] * Vec2.V[1]
763 Записывает в Vec.V[2] значение Vec1.V[2] * Vec2.V[2]
764 Записывает в Vec.V[3] значение Vec1.V[3] * Vec2.V[3]
765 Возвращает Vec
```

<a id="sym-1221140"></a>

## VectorMultiply

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 768 · function

```
VectorRegister4Double VectorMultiply(const VectorRegister4Double & Vec1,const VectorRegister4Double & Vec2)
```

AST · строки 768–776

```
770 Объявляет — VectorRegister4Double Vec;
771 Записывает в Vec.V[0] значение Vec1.V[0] * Vec2.V[0]
772 Записывает в Vec.V[1] значение Vec1.V[1] * Vec2.V[1]
773 Записывает в Vec.V[2] значение Vec1.V[2] * Vec2.V[2]
774 Записывает в Vec.V[3] значение Vec1.V[3] * Vec2.V[3]
775 Возвращает Vec
```

<a id="sym-1221141"></a>

## VectorMultiplyAdd

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 786 · function

```
VectorRegister4Float VectorMultiplyAdd(const VectorRegister4Float & Vec1,const VectorRegister4Float & Vec2,const VectorRegister4Float & Vec3)
```

AST · строки 786–794

```
788 Объявляет — VectorRegister4Float Vec;
789 Записывает в Vec.V[0] значение Vec1.V[0] * Vec2.V[0] + Vec3.V[0]
790 Записывает в Vec.V[1] значение Vec1.V[1] * Vec2.V[1] + Vec3.V[1]
791 Записывает в Vec.V[2] значение Vec1.V[2] * Vec2.V[2] + Vec3.V[2]
792 Записывает в Vec.V[3] значение Vec1.V[3] * Vec2.V[3] + Vec3.V[3]
793 Возвращает Vec
```

<a id="sym-1221142"></a>

## VectorMultiplyAdd

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 796 · function

```
VectorRegister4Double VectorMultiplyAdd(const VectorRegister4Double & Vec1,const VectorRegister4Double & Vec2,const VectorRegister4Double & Vec3)
```

AST · строки 796–804

```
798 Объявляет — VectorRegister4Double Vec;
799 Записывает в Vec.V[0] значение Vec1.V[0] * Vec2.V[0] + Vec3.V[0]
800 Записывает в Vec.V[1] значение Vec1.V[1] * Vec2.V[1] + Vec3.V[1]
801 Записывает в Vec.V[2] значение Vec1.V[2] * Vec2.V[2] + Vec3.V[2]
802 Записывает в Vec.V[3] значение Vec1.V[3] * Vec2.V[3] + Vec3.V[3]
803 Возвращает Vec
```

<a id="sym-1221143"></a>

## VectorNegateMultiplyAdd

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 815 · function

```
VectorRegister4Float VectorNegateMultiplyAdd(const VectorRegister4Float & Vec1,const VectorRegister4Float & Vec2,const VectorRegister4Float & Vec3)
```

AST · строки 815–818

```
817 Возвращает VectorSubtract(Vec3, VectorMultiply(Vec1, Vec2))
```

<a id="sym-1221144"></a>

## VectorNegateMultiplyAdd

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 820 · function

```
VectorRegister4Double VectorNegateMultiplyAdd(const VectorRegister4Double & Vec1,const VectorRegister4Double & Vec2,const VectorRegister4Double & Vec3)
```

AST · строки 820–823

```
822 Возвращает VectorSubtract(Vec3, VectorMultiply(Vec1, Vec2))
```

<a id="sym-1221145"></a>

## VectorDivide

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 834 · function

```
VectorRegister4Float VectorDivide(const VectorRegister4Float & Vec1,const VectorRegister4Float & Vec2)
```

AST · строки 834–842

```
836 Объявляет — VectorRegister4Float Vec;
837 Записывает в Vec.V[0] значение Vec1.V[0] / Vec2.V[0]
838 Записывает в Vec.V[1] значение Vec1.V[1] / Vec2.V[1]
839 Записывает в Vec.V[2] значение Vec1.V[2] / Vec2.V[2]
840 Записывает в Vec.V[3] значение Vec1.V[3] / Vec2.V[3]
841 Возвращает Vec
```

<a id="sym-1221146"></a>

## VectorDivide

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 844 · function

```
VectorRegister4Double VectorDivide(const VectorRegister4Double & Vec1,const VectorRegister4Double & Vec2)
```

AST · строки 844–852

```
846 Объявляет — VectorRegister4Double Vec;
847 Записывает в Vec.V[0] значение Vec1.V[0] / Vec2.V[0]
848 Записывает в Vec.V[1] значение Vec1.V[1] / Vec2.V[1]
849 Записывает в Vec.V[2] значение Vec1.V[2] / Vec2.V[2]
850 Записывает в Vec.V[3] значение Vec1.V[3] / Vec2.V[3]
851 Возвращает Vec
```

<a id="sym-1221147"></a>

## VectorDot3Scalar

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 861 · function

```
float VectorDot3Scalar(const VectorRegister4Float & Vec1,const VectorRegister4Float & Vec2)
```

AST · строки 861–865

```
863 Объявляет — float D = Vec1.V[0] * Vec2.V[0] + Vec1.V[1] * Vec2.V[1] + Vec1.V[2] * Vec2.V[2];
864 Возвращает D
```

<a id="sym-1221148"></a>

## VectorDot3Scalar

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 867 · function

```
double VectorDot3Scalar(const VectorRegister4Double & Vec1,const VectorRegister4Double & Vec2)
```

AST · строки 867–871

```
869 Объявляет — double D = Vec1.V[0] * Vec2.V[0] + Vec1.V[1] * Vec2.V[1] + Vec1.V[2] * Vec2.V[2];
870 Возвращает D
```

<a id="sym-1221149"></a>

## VectorDot3

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 880 · function

```
VectorRegister4Float VectorDot3(const VectorRegister4Float & Vec1,const VectorRegister4Float & Vec2)
```

AST · строки 880–885

```
882 Объявляет — float D = VectorDot3Scalar(Vec1, Vec2);
883 Объявляет — VectorRegister4Float Vec = MakeVectorRegisterFloat(D, D, D, D);
884 Возвращает Vec
```

<a id="sym-1221150"></a>

## VectorDot3

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 887 · function

```
VectorRegister4Double VectorDot3(const VectorRegister4Double & Vec1,const VectorRegister4Double & Vec2)
```

AST · строки 887–892

```
889 Объявляет — double D = VectorDot3Scalar(Vec1, Vec2);
890 Объявляет — VectorRegister4Double Vec = MakeVectorRegisterDouble(D, D, D, D);
891 Возвращает Vec
```

<a id="sym-1221151"></a>

## VectorDot4

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 901 · function

```
VectorRegister4Float VectorDot4(const VectorRegister4Float & Vec1,const VectorRegister4Float & Vec2)
```

AST · строки 901–906

```
903 Объявляет — float D = Vec1.V[0] * Vec2.V[0] + Vec1.V[1] * Vec2.V[1] + Vec1.V[2] * Vec2.V[2] + Vec1.V[3] * Vec2.V[3];
904 Объявляет — VectorRegister4Float Vec = MakeVectorRegisterFloat(D, D, D, D);
905 Возвращает Vec
```

<a id="sym-1221152"></a>

## VectorDot4

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 908 · function

```
VectorRegister4Double VectorDot4(const VectorRegister4Double & Vec1,const VectorRegister4Double & Vec2)
```

AST · строки 908–913

```
910 Объявляет — double D = Vec1.V[0] * Vec2.V[0] + Vec1.V[1] * Vec2.V[1] + Vec1.V[2] * Vec2.V[2] + Vec1.V[3] * Vec2.V[3];
911 Объявляет — VectorRegister4Double Vec = MakeVectorRegisterDouble(D, D, D, D);
912 Возвращает Vec
```

<a id="sym-1221153"></a>

## VectorCompareEQ

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 923 · function

```
VectorRegister4Float VectorCompareEQ(const VectorRegister4Float & Vec1,const VectorRegister4Float & Vec2)
```

AST · строки 923–930

```
925 Возвращает MakeVectorRegisterFloat( uint32(Vec1.V[0] == Vec2.V[0] && !std::isunordered(Vec1.V[0], Vec2.V[0]) ? 0xFFFFFFFF : 0), uint32(Vec1.V[1] == Vec2.V[1] && !std::isunordered(Vec1.V[1], Vec2.V[1]) ? 0xFFFFFFFF : 0), uint32(Vec1.V[2] == Vec2.V[2] && !std::isunordered(Vec1.V[2], Vec2.V[2]) ? 0xFFFFFFFF : 0), uint32(Vec1.V[3] == Vec2.V[3] && !std::isunordered(Vec1.V[3], Vec2.V[3]) ? 0xFFFFFFFF : 0))
```

<a id="sym-1221154"></a>

## VectorCompareEQ

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 932 · function

```
VectorRegister4Double VectorCompareEQ(const VectorRegister4Double & Vec1,const VectorRegister4Double & Vec2)
```

AST · строки 932–939

```
934 Возвращает MakeVectorRegisterDouble( uint64(Vec1.V[0] == Vec2.V[0] && !std::isunordered(Vec1.V[0], Vec2.V[0]) ? 0xFFFFFFFFFFFFFFFF : 0), uint64(Vec1.V[1] == Vec2.V[1] && !std::isunordered(Vec1.V[1], Vec2.V[1]) ? 0xFFFFFFFFFFFFFFFF : 0), uint64(Vec1.V[2] == Vec2.V[2] && !std::isunordered(Vec1.V[2], Vec2.V[2]) ? 0xFFFFFFFFFFFFFFFF : 0), uint64(Vec1.V[3] == Vec2.V[3] && !std::isunordered(Vec1.V[3], Vec2.V[3]) ? 0xFFFFFFFFFFFFFFFF : 0))
```

<a id="sym-1221155"></a>

## VectorCompareNE

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 948 · function

```
VectorRegister4Float VectorCompareNE(const VectorRegister4Float & Vec1,const VectorRegister4Float & Vec2)
```

AST · строки 948–955

```
950 Возвращает MakeVectorRegisterFloat( uint32(Vec1.V[0] != Vec2.V[0] || std::isunordered(Vec1.V[0], Vec2.V[0]) ? 0xFFFFFFFF : 0), uint32(Vec1.V[1] != Vec2.V[1] || std::isunordered(Vec1.V[1], Vec2.V[1]) ? 0xFFFFFFFF : 0), uint32(Vec1.V[2] != Vec2.V[2] || std::isunordered(Vec1.V[2], Vec2.V[2]) ? 0xFFFFFFFF : 0), uint32(Vec1.V[3] != Vec2.V[3] || std::isunordered(Vec1.V[3], Vec2.V[3]) ? 0xFFFFFFFF : 0))
```

<a id="sym-1221156"></a>

## VectorCompareNE

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 957 · function

```
VectorRegister4Double VectorCompareNE(const VectorRegister4Double & Vec1,const VectorRegister4Double & Vec2)
```

AST · строки 957–964

```
959 Возвращает MakeVectorRegisterDouble( uint64(Vec1.V[0] != Vec2.V[0] || std::isunordered(Vec1.V[0], Vec2.V[0]) ? 0xFFFFFFFFFFFFFFFF : 0), uint64(Vec1.V[1] != Vec2.V[1] || std::isunordered(Vec1.V[1], Vec2.V[1]) ? 0xFFFFFFFFFFFFFFFF : 0), uint64(Vec1.V[2] != Vec2.V[2] || std::isunordered(Vec1.V[2], Vec2.V[2]) ? 0xFFFFFFFFFFFFFFFF : 0), uint64(Vec1.V[3] != Vec2.V[3] || std::isunordered(Vec1.V[3], Vec2.V[3]) ? 0xFFFFFFFFFFFFFFFF : 0))
```

<a id="sym-1221157"></a>

## VectorCompareGT

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 974 · function

```
VectorRegister4Float VectorCompareGT(const VectorRegister4Float & Vec1,const VectorRegister4Float & Vec2)
```

AST · строки 974–981

```
976 Возвращает MakeVectorRegisterFloat( uint32(std::isgreater(Vec1.V[0], Vec2.V[0]) ? 0xFFFFFFFF : 0), uint32(std::isgreater(Vec1.V[1], Vec2.V[1]) ? 0xFFFFFFFF : 0), uint32(std::isgreater(Vec1.V[2], Vec2.V[2]) ? 0xFFFFFFFF : 0), uint32(std::isgreater(Vec1.V[3], Vec2.V[3]) ? 0xFFFFFFFF : 0))
```

<a id="sym-1221158"></a>

## VectorCompareGT

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 983 · function

```
VectorRegister4Double VectorCompareGT(const VectorRegister4Double & Vec1,const VectorRegister4Double & Vec2)
```

AST · строки 983–990

```
985 Возвращает MakeVectorRegisterDouble( uint64(std::isgreater(Vec1.V[0], Vec2.V[0]) ? 0xFFFFFFFFFFFFFFFF : 0), uint64(std::isgreater(Vec1.V[1], Vec2.V[1]) ? 0xFFFFFFFFFFFFFFFF : 0), uint64(std::isgreater(Vec1.V[2], Vec2.V[2]) ? 0xFFFFFFFFFFFFFFFF : 0), uint64(std::isgreater(Vec1.V[3], Vec2.V[3]) ? 0xFFFFFFFFFFFFFFFF : 0))
```

<a id="sym-1221159"></a>

## VectorCompareGE

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1000 · function

```
VectorRegister4Float VectorCompareGE(const VectorRegister4Float & Vec1,const VectorRegister4Float & Vec2)
```

AST · строки 1000–1007

```
1002 Возвращает MakeVectorRegisterFloat( uint32(std::isgreaterequal(Vec1.V[0], Vec2.V[0]) ? 0xFFFFFFFF : 0), uint32(std::isgreaterequal(Vec1.V[1], Vec2.V[1]) ? 0xFFFFFFFF : 0), uint32(std::isgreaterequal(Vec1.V[2], Vec2.V[2]) ? 0xFFFFFFFF : 0), uint32(std::isgreaterequal(Vec1.V[3], Vec2.V[3]) ? 0xFFFFFFFF : 0))
```

<a id="sym-1221160"></a>

## VectorCompareGE

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1009 · function

```
VectorRegister4Double VectorCompareGE(const VectorRegister4Double & Vec1,const VectorRegister4Double & Vec2)
```

AST · строки 1009–1016

```
1011 Возвращает MakeVectorRegisterDouble( uint64(std::isgreaterequal(Vec1.V[0], Vec2.V[0]) ? 0xFFFFFFFFFFFFFFFF : 0), uint64(std::isgreaterequal(Vec1.V[1], Vec2.V[1]) ? 0xFFFFFFFFFFFFFFFF : 0), uint64(std::isgreaterequal(Vec1.V[2], Vec2.V[2]) ? 0xFFFFFFFFFFFFFFFF : 0), uint64(std::isgreaterequal(Vec1.V[3], Vec2.V[3]) ? 0xFFFFFFFFFFFFFFFF : 0))
```

<a id="sym-1221161"></a>

## VectorCompareLT

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1025 · function

```
VectorRegister4Float VectorCompareLT(const VectorRegister4Float & Vec1,const VectorRegister4Float & Vec2)
```

AST · строки 1025–1032

```
1027 Возвращает MakeVectorRegisterFloat( uint32(std::isless(Vec1.V[0], Vec2.V[0]) ? 0xFFFFFFFF : 0), uint32(std::isless(Vec1.V[1], Vec2.V[1]) ? 0xFFFFFFFF : 0), uint32(std::isless(Vec1.V[2], Vec2.V[2]) ? 0xFFFFFFFF : 0), uint32(std::isless(Vec1.V[3], Vec2.V[3]) ? 0xFFFFFFFF : 0))
```

<a id="sym-1221162"></a>

## VectorCompareLT

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1034 · function

```
VectorRegister4Double VectorCompareLT(const VectorRegister4Double & Vec1,const VectorRegister4Double & Vec2)
```

AST · строки 1034–1041

```
1036 Возвращает MakeVectorRegisterDouble( uint64(std::isless(Vec1.V[0], Vec2.V[0]) ? 0xFFFFFFFFFFFFFFFF : 0), uint64(std::isless(Vec1.V[1], Vec2.V[1]) ? 0xFFFFFFFFFFFFFFFF : 0), uint64(std::isless(Vec1.V[2], Vec2.V[2]) ? 0xFFFFFFFFFFFFFFFF : 0), uint64(std::isless(Vec1.V[3], Vec2.V[3]) ? 0xFFFFFFFFFFFFFFFF : 0))
```

<a id="sym-1221163"></a>

## VectorCompareLE

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1050 · function

```
VectorRegister4Float VectorCompareLE(const VectorRegister4Float & Vec1,const VectorRegister4Float & Vec2)
```

AST · строки 1050–1057

```
1052 Возвращает MakeVectorRegisterFloat( uint32(std::islessequal(Vec1.V[0], Vec2.V[0]) ? 0xFFFFFFFF : 0), uint32(std::islessequal(Vec1.V[1], Vec2.V[1]) ? 0xFFFFFFFF : 0), uint32(std::islessequal(Vec1.V[2], Vec2.V[2]) ? 0xFFFFFFFF : 0), uint32(std::islessequal(Vec1.V[3], Vec2.V[3]) ? 0xFFFFFFFF : 0))
```

<a id="sym-1221164"></a>

## VectorCompareLE

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1059 · function

```
VectorRegister4Double VectorCompareLE(const VectorRegister4Double & Vec1,const VectorRegister4Double & Vec2)
```

AST · строки 1059–1066

```
1061 Возвращает MakeVectorRegisterDouble( uint64(std::islessequal(Vec1.V[0], Vec2.V[0]) ? 0xFFFFFFFFFFFFFFFF : 0), uint64(std::islessequal(Vec1.V[1], Vec2.V[1]) ? 0xFFFFFFFFFFFFFFFF : 0), uint64(std::islessequal(Vec1.V[2], Vec2.V[2]) ? 0xFFFFFFFFFFFFFFFF : 0), uint64(std::islessequal(Vec1.V[3], Vec2.V[3]) ? 0xFFFFFFFFFFFFFFFF : 0))
```

<a id="sym-1221165"></a>

## VectorMaskBits

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1075 · function

```
int32 VectorMaskBits(const VectorRegister4Float & Vec1)
```

AST · строки 1075–1083

```
1077 Объявляет — uint32* V1 = (uint32*)(&(Vec1.V[0]));
1079 Возвращает ((V1[0] >> 31)) | ((V1[1] >> 30) & 2) | ((V1[2] >> 29) & 4) | ((V1[3] >> 28) & 8)
```

<a id="sym-1221166"></a>

## VectorMaskBits

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1085 · function

```
int32 VectorMaskBits(const VectorRegister4Double & Vec1)
```

AST · строки 1085–1093

```
1087 Объявляет — uint64* V1 = (uint64*)(&(Vec1.V[0]));
1089 Возвращает ((V1[0] >> 63)) | ((V1[1] >> 62) & 2) | ((V1[2] >> 61) & 4) | ((V1[3] >> 60) & 8)
```

<a id="sym-1221167"></a>

## VectorSelect

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1105 · function

```
VectorRegister4Float VectorSelect(const VectorRegister4Float & Mask,const VectorRegister4Float & Vec1,const VectorRegister4Float & Vec2)
```

AST · строки 1105–1117

```
1107 Объявляет — uint32* V1 = (uint32*)(&(Vec1.V[0]));
1108 Объявляет — uint32* V2 = (uint32*)(&(Vec2.V[0]));
1109 Объявляет — uint32* M = (uint32*)(&(Mask.V[0]));
1111 Возвращает MakeVectorRegisterFloat( V2[0] ^ (M[0] & (V2[0] ^ V1[0])), V2[1] ^ (M[1] & (V2[1] ^ V1[1])), V2[2] ^ (M[2] & (V2[2] ^ V1[2])), V2[3] ^ (M[3] & (V2[3] ^ V1[3])) )
```

<a id="sym-1221168"></a>

## VectorSelect

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1119 · function

```
VectorRegister4Double VectorSelect(const VectorRegister4Double & Mask,const VectorRegister4Double & Vec1,const VectorRegister4Double & Vec2)
```

AST · строки 1119–1131

```
1121 Объявляет — uint64* V1 = (uint64*)(&(Vec1.V[0]));
1122 Объявляет — uint64* V2 = (uint64*)(&(Vec2.V[0]));
1123 Объявляет — uint64* M = (uint64*)(&(Mask.V[0]));
1125 Возвращает MakeVectorRegisterDouble( V2[0] ^ (M[0] & (V2[0] ^ V1[0])), V2[1] ^ (M[1] & (V2[1] ^ V1[1])), V2[2] ^ (M[2] & (V2[2] ^ V1[2])), V2[3] ^ (M[3] & (V2[3] ^ V1[3])) )
```

<a id="sym-1221169"></a>

## VectorBitwiseOr

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1140 · function

```
VectorRegister4Float VectorBitwiseOr(const VectorRegister4Float & Vec1,const VectorRegister4Float & Vec2)
```

AST · строки 1140–1147

```
1142 Возвращает MakeVectorRegisterFloat( uint32(((uint32*)(Vec1.V))[0] | ((uint32*)(Vec2.V))[0]), uint32(((uint32*)(Vec1.V))[1] | ((uint32*)(Vec2.V))[1]), uint32(((uint32*)(Vec1.V))[2] | ((uint32*)(Vec2.V))[2]), uint32(((uint32*)(Vec1.V))[3] | ((uint32*)(Vec2.V))[3]))
```

<a id="sym-1221170"></a>

## VectorBitwiseOr

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1149 · function

```
VectorRegister4Double VectorBitwiseOr(const VectorRegister4Double & Vec1,const VectorRegister4Double & Vec2)
```

AST · строки 1149–1156

```
1151 Возвращает MakeVectorRegisterDouble( uint64(((uint64*)(Vec1.V))[0] | ((uint64*)(Vec2.V))[0]), uint64(((uint64*)(Vec1.V))[1] | ((uint64*)(Vec2.V))[1]), uint64(((uint64*)(Vec1.V))[2] | ((uint64*)(Vec2.V))[2]), uint64(((uint64*)(Vec1.V))[3] | ((uint64*)(Vec2.V))[3]))
```

<a id="sym-1221171"></a>

## VectorBitwiseAnd

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1165 · function

```
VectorRegister4Float VectorBitwiseAnd(const VectorRegister4Float & Vec1,const VectorRegister4Float & Vec2)
```

AST · строки 1165–1172

```
1167 Возвращает MakeVectorRegisterFloat( uint32(((uint32*)(Vec1.V))[0] & ((uint32*)(Vec2.V))[0]), uint32(((uint32*)(Vec1.V))[1] & ((uint32*)(Vec2.V))[1]), uint32(((uint32*)(Vec1.V))[2] & ((uint32*)(Vec2.V))[2]), uint32(((uint32*)(Vec1.V))[3] & ((uint32*)(Vec2.V))[3]))
```

<a id="sym-1221172"></a>

## VectorBitwiseAnd

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1174 · function

```
VectorRegister4Double VectorBitwiseAnd(const VectorRegister4Double & Vec1,const VectorRegister4Double & Vec2)
```

AST · строки 1174–1181

```
1176 Возвращает MakeVectorRegisterDouble( uint64(((uint64*)(Vec1.V))[0] & ((uint64*)(Vec2.V))[0]), uint64(((uint64*)(Vec1.V))[1] & ((uint64*)(Vec2.V))[1]), uint64(((uint64*)(Vec1.V))[2] & ((uint64*)(Vec2.V))[2]), uint64(((uint64*)(Vec1.V))[3] & ((uint64*)(Vec2.V))[3]))
```

<a id="sym-1221173"></a>

## VectorBitwiseXor

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1190 · function

```
VectorRegister4Float VectorBitwiseXor(const VectorRegister4Float & Vec1,const VectorRegister4Float & Vec2)
```

AST · строки 1190–1197

```
1192 Возвращает MakeVectorRegisterFloat( uint32(((uint32*)(Vec1.V))[0] ^ ((uint32*)(Vec2.V))[0]), uint32(((uint32*)(Vec1.V))[1] ^ ((uint32*)(Vec2.V))[1]), uint32(((uint32*)(Vec1.V))[2] ^ ((uint32*)(Vec2.V))[2]), uint32(((uint32*)(Vec1.V))[3] ^ ((uint32*)(Vec2.V))[3]))
```

<a id="sym-1221174"></a>

## VectorBitwiseXor

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1199 · function

```
VectorRegister4Double VectorBitwiseXor(const VectorRegister4Double & Vec1,const VectorRegister4Double & Vec2)
```

AST · строки 1199–1206

```
1201 Возвращает MakeVectorRegisterDouble( uint64(((uint64*)(Vec1.V))[0] ^ ((uint64*)(Vec2.V))[0]), uint64(((uint64*)(Vec1.V))[1] ^ ((uint64*)(Vec2.V))[1]), uint64(((uint64*)(Vec1.V))[2] ^ ((uint64*)(Vec2.V))[2]), uint64(((uint64*)(Vec1.V))[3] ^ ((uint64*)(Vec2.V))[3]))
```

<a id="sym-1221175"></a>

## VectorCross

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1216 · function

```
VectorRegister4Float VectorCross(const VectorRegister4Float & Vec1,const VectorRegister4Float & Vec2)
```

AST · строки 1216–1224

```
1218 Объявляет — VectorRegister4Float Vec;
1219 Записывает в Vec.V[0] значение Vec1.V[1] * Vec2.V[2] - Vec1.V[2] * Vec2.V[1]
1220 Записывает в Vec.V[1] значение Vec1.V[2] * Vec2.V[0] - Vec1.V[0] * Vec2.V[2]
1221 Записывает в Vec.V[2] значение Vec1.V[0] * Vec2.V[1] - Vec1.V[1] * Vec2.V[0]
1222 Записывает в Vec.V[3] значение 0.0f
1223 Возвращает Vec
```

<a id="sym-1221176"></a>

## VectorCross

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1226 · function

```
VectorRegister4Double VectorCross(const VectorRegister4Double & Vec1,const VectorRegister4Double & Vec2)
```

AST · строки 1226–1234

```
1228 Объявляет — VectorRegister4Double Vec;
1229 Записывает в Vec.V[0] значение Vec1.V[1] * Vec2.V[2] - Vec1.V[2] * Vec2.V[1]
1230 Записывает в Vec.V[1] значение Vec1.V[2] * Vec2.V[0] - Vec1.V[0] * Vec2.V[2]
1231 Записывает в Vec.V[2] значение Vec1.V[0] * Vec2.V[1] - Vec1.V[1] * Vec2.V[0]
1232 Записывает в Vec.V[3] значение 0.0
1233 Возвращает Vec
```

<a id="sym-1221177"></a>

## VectorPow

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1243 · function

```
VectorRegister4Float VectorPow(const VectorRegister4Float & Base,const VectorRegister4Float & Exponent)
```

AST · строки 1243–1251

```
1245 Объявляет — VectorRegister4Float Vec;
1246 Записывает в Vec.V[0] значение FMath::Pow(Base.V[0], Exponent.V[0])
1247 Записывает в Vec.V[1] значение FMath::Pow(Base.V[1], Exponent.V[1])
1248 Записывает в Vec.V[2] значение FMath::Pow(Base.V[2], Exponent.V[2])
1249 Записывает в Vec.V[3] значение FMath::Pow(Base.V[3], Exponent.V[3])
1250 Возвращает Vec
```

<a id="sym-1221178"></a>

## VectorPow

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1253 · function

```
VectorRegister4Double VectorPow(const VectorRegister4Double & Base,const VectorRegister4Double & Exponent)
```

AST · строки 1253–1261

```
1255 Объявляет — VectorRegister4Double Vec;
1256 Записывает в Vec.V[0] значение FMath::Pow(Base.V[0], Exponent.V[0])
1257 Записывает в Vec.V[1] значение FMath::Pow(Base.V[1], Exponent.V[1])
1258 Записывает в Vec.V[2] значение FMath::Pow(Base.V[2], Exponent.V[2])
1259 Записывает в Vec.V[3] значение FMath::Pow(Base.V[3], Exponent.V[3])
1260 Возвращает Vec
```

<a id="sym-1221179"></a>

## VectorSqrt

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1263 · function

```
VectorRegister4Float VectorSqrt(const VectorRegister4Float & Vec)
```

AST · строки 1263–1266

```
1265 Возвращает MakeVectorRegisterFloat(FMath::Sqrt(Vec.V[0]), FMath::Sqrt(Vec.V[1]), FMath::Sqrt(Vec.V[2]), FMath::Sqrt(Vec.V[3]))
```

<a id="sym-1221180"></a>

## VectorSqrt

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1268 · function

```
VectorRegister4Double VectorSqrt(const VectorRegister4Double & Vec)
```

AST · строки 1268–1271

```
1270 Возвращает MakeVectorRegisterDouble(FMath::Sqrt(Vec.V[0]), FMath::Sqrt(Vec.V[1]), FMath::Sqrt(Vec.V[2]), FMath::Sqrt(Vec.V[3]))
```

<a id="sym-1221181"></a>

## VectorReciprocalSqrt

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1279 · function

```
VectorRegister4Float VectorReciprocalSqrt(const VectorRegister4Float & Vec)
```

AST · строки 1279–1282

```
1281 Возвращает MakeVectorRegisterFloat(1.0f / FMath::Sqrt(Vec.V[0]), 1.0f / FMath::Sqrt(Vec.V[1]), 1.0f / FMath::Sqrt(Vec.V[2]), 1.0f / FMath::Sqrt(Vec.V[3]))
```

<a id="sym-1221182"></a>

## VectorReciprocalSqrt

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1284 · function

```
VectorRegister4Double VectorReciprocalSqrt(const VectorRegister4Double & Vec)
```

AST · строки 1284–1287

```
1286 Возвращает MakeVectorRegisterDouble(1.0 / FMath::Sqrt(Vec.V[0]), 1.0 / FMath::Sqrt(Vec.V[1]), 1.0 / FMath::Sqrt(Vec.V[2]), 1.0 / FMath::Sqrt(Vec.V[3]))
```

<a id="sym-1221183"></a>

## VectorReciprocalSqrtEstimate

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1295 · function

```
VectorRegister4Float VectorReciprocalSqrtEstimate(const VectorRegister4Float & Vec)
```

AST · строки 1295–1298

```
1297 Возвращает MakeVectorRegisterFloat(FMath::InvSqrtEst(Vec.V[0]), FMath::InvSqrtEst(Vec.V[1]), FMath::InvSqrtEst(Vec.V[2]), FMath::InvSqrtEst(Vec.V[3]))
```

<a id="sym-1221184"></a>

## VectorReciprocalSqrtEstimate

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1300 · function

```
VectorRegister4Double VectorReciprocalSqrtEstimate(const VectorRegister4Double & Vec)
```

AST · строки 1300–1303

```
1302 Возвращает MakeVectorRegisterDouble(FMath::InvSqrtEst(Vec.V[0]), FMath::InvSqrtEst(Vec.V[1]), FMath::InvSqrtEst(Vec.V[2]), FMath::InvSqrtEst(Vec.V[3]))
```

<a id="sym-1221185"></a>

## VectorReciprocal

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1311 · function

```
VectorRegister4Float VectorReciprocal(const VectorRegister4Float & Vec)
```

Возвращает результат VectorDivide с аргументами GlobalVectorConstants::FloatOne, Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1311–1314

```
1313 Возвращает VectorDivide(GlobalVectorConstants::FloatOne, Vec)
```

<a id="sym-1221186"></a>

## VectorReciprocal

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1316 · function

```
VectorRegister4Double VectorReciprocal(const VectorRegister4Double & Vec)
```

Возвращает результат VectorDivide с аргументами GlobalVectorConstants::DoubleOne, Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1316–1319

```
1318 Возвращает VectorDivide(GlobalVectorConstants::DoubleOne, Vec)
```

<a id="sym-1221187"></a>

## VectorReciprocalEstimate

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1327 · function

```
VectorRegister4Float VectorReciprocalEstimate(const VectorRegister4Float & Vec)
```

Возвращает результат VectorReciprocal с аргументами Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1327–1330

```
1329 Возвращает VectorReciprocal(Vec)
```

<a id="sym-1221188"></a>

## VectorReciprocalEstimate

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1332 · function

```
VectorRegister4Double VectorReciprocalEstimate(const VectorRegister4Double & Vec)
```

Возвращает результат VectorReciprocal с аргументами Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1332–1335

```
1334 Возвращает VectorReciprocal(Vec)
```

<a id="sym-1221189"></a>

## VectorReciprocalLen

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1343 · function

```
VectorRegister4Float VectorReciprocalLen(const VectorRegister4Float & Vec)
```

AST · строки 1343–1354

```
1345 Объявляет — VectorRegister4Float Len = VectorDot4(Vec, Vec);
1346 Объявляет — float rlen = 1.0f / FMath::Sqrt(Len.V[0]);
1348 Объявляет — VectorRegister4Float Result;
1349 Записывает в Result.V[0] значение rlen
1350 Записывает в Result.V[1] значение rlen
1351 Записывает в Result.V[2] значение rlen
1352 Записывает в Result.V[3] значение rlen
1353 Возвращает Result
```

<a id="sym-1221190"></a>

## VectorReciprocalLen

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1356 · function

```
VectorRegister4Double VectorReciprocalLen(const VectorRegister4Double & Vec)
```

AST · строки 1356–1367

```
1358 Объявляет — VectorRegister4Double Len = VectorDot4(Vec, Vec);
1359 Объявляет — double rlen = 1.0 / FMath::Sqrt(Len.V[0]);
1361 Объявляет — VectorRegister4Double Result;
1362 Записывает в Result.V[0] значение rlen
1363 Записывает в Result.V[1] значение rlen
1364 Записывает в Result.V[2] значение rlen
1365 Записывает в Result.V[3] значение rlen
1366 Возвращает Result
```

<a id="sym-1221191"></a>

## VectorReciprocalLenEstimate

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1375 · function

```
VectorRegister4Float VectorReciprocalLenEstimate(const VectorRegister4Float & Vector)
```

Возвращает результат VectorReciprocalLen с аргументами Vector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1375–1378

```
1377 Возвращает VectorReciprocalLen(Vector)
```

<a id="sym-1221192"></a>

## VectorReciprocalLenEstimate

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1380 · function

```
VectorRegister4Double VectorReciprocalLenEstimate(const VectorRegister4Double & Vector)
```

Возвращает результат VectorReciprocalLen с аргументами Vector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1380–1383

```
1382 Возвращает VectorReciprocalLen(Vector)
```

<a id="sym-1221193"></a>

## VectorSet_W0

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1391 · function

```
VectorRegister4Float VectorSet_W0(const VectorRegister4Float & Vec)
```

AST · строки 1391–1394

```
1393 Возвращает MakeVectorRegisterFloat((Vec).V[0], (Vec).V[1], (Vec).V[2], 0.0f)
```

<a id="sym-1221194"></a>

## VectorSet_W0

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1396 · function

```
VectorRegister4Double VectorSet_W0(const VectorRegister4Double & Vec)
```

AST · строки 1396–1399

```
1398 Возвращает MakeVectorRegisterDouble((Vec).V[0], (Vec).V[1], (Vec).V[2], 0.0)
```

<a id="sym-1221195"></a>

## VectorSet_W1

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1407 · function

```
VectorRegister4Float VectorSet_W1(const VectorRegister4Float & Vec)
```

AST · строки 1407–1410

```
1409 Возвращает MakeVectorRegisterFloat((Vec).V[0], (Vec).V[1], (Vec).V[2], 1.0f)
```

<a id="sym-1221196"></a>

## VectorSet_W1

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1412 · function

```
VectorRegister4Double VectorSet_W1(const VectorRegister4Double & Vec)
```

AST · строки 1412–1415

```
1414 Возвращает MakeVectorRegisterDouble((Vec).V[0], (Vec).V[1], (Vec).V[2], 1.0)
```

<a id="sym-1221197"></a>

## VectorQuaternionMultiply

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1431 · function

```
void VectorQuaternionMultiply(VectorRegister4Float * RESTRICT Result,const VectorRegister4Float * RESTRICT Quat1,const VectorRegister4Float * RESTRICT Quat2)
```

Границы Ctags · строки 1431–1467

```
1433 Операция — typedef float Float4[4];
1434 Объявляет — const Float4& A = *((const Float4*) Quat1);
1435 Объявляет — const Float4& B = *((const Float4*) Quat2);
1436 Объявляет — Float4 & R = *((Float4*) Result);
1438 Ветка препроцессора — #if USE_FAST_QUAT_MUL
1439   Объявляет — const float T0 = (A[2] - A[1]) * (B[1] - B[2]);
1440   Объявляет — const float T1 = (A[3] + A[0]) * (B[3] + B[0]);
1441   Объявляет — const float T2 = (A[3] - A[0]) * (B[1] + B[2]);
1442   Объявляет — const float T3 = (A[1] + A[2]) * (B[3] - B[0]);
1443   Объявляет — const float T4 = (A[2] - A[0]) * (B[0] - B[1]);
1444   Объявляет — const float T5 = (A[2] + A[0]) * (B[0] + B[1]);
1445   Объявляет — const float T6 = (A[3] + A[1]) * (B[3] - B[2]);
1446   Объявляет — const float T7 = (A[3] - A[1]) * (B[3] + B[2]);
1447   Объявляет — const float T8 = T5 + T6 + T7;
1448   Объявляет — const float T9 = 0.5f * (T4 + T8);
1450   Записывает в R[0] значение T1 + T9 - T8
1451   Записывает в R[1] значение T2 + T9 - T7
1452   Записывает в R[2] значение T3 + T9 - T6
1453   Записывает в R[3] значение T0 + T9 - T5
1454   Ветка препроцессора — #else
1456     Объявляет — const float TX = A[3]*B[0] + A[0]*B[3] + A[1]*B[2] - A[2]*B[1];
1457     Объявляет — const float TY = A[3]*B[1] - A[0]*B[2] + A[1]*B[3] + A[2]*B[0];
1458     Объявляет — const float TZ = A[3]*B[2] + A[0]*B[1] - A[1]*B[0] + A[2]*B[3];
1459     Объявляет — const float TW = A[3]*B[3] - A[0]*B[0] - A[1]*B[1] - A[2]*B[2];
1462     Записывает в R[0] значение TX
1463     Записывает в R[1] значение TY
1464     Записывает в R[2] значение TZ
1465     Записывает в R[3] значение TW
```

<a id="sym-1221198"></a>

## VectorQuaternionMultiply

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1469 · function

```
void VectorQuaternionMultiply(VectorRegister4Double * RESTRICT Result,const VectorRegister4Double * RESTRICT Quat1,const VectorRegister4Double * RESTRICT Quat2)
```

Границы Ctags · строки 1469–1505

```
1471 Операция — typedef double Double4[4];
1472 Объявляет — const Double4& A = *((const Double4*)Quat1);
1473 Объявляет — const Double4& B = *((const Double4*)Quat2);
1474 Объявляет — Double4& R = *((Double4*)Result);
1476 Ветка препроцессора — #if USE_FAST_QUAT_MUL
1477   Объявляет — const double T0 = (A[2] - A[1]) * (B[1] - B[2]);
1478   Объявляет — const double T1 = (A[3] + A[0]) * (B[3] + B[0]);
1479   Объявляет — const double T2 = (A[3] - A[0]) * (B[1] + B[2]);
1480   Объявляет — const double T3 = (A[1] + A[2]) * (B[3] - B[0]);
1481   Объявляет — const double T4 = (A[2] - A[0]) * (B[0] - B[1]);
1482   Объявляет — const double T5 = (A[2] + A[0]) * (B[0] + B[1]);
1483   Объявляет — const double T6 = (A[3] + A[1]) * (B[3] - B[2]);
1484   Объявляет — const double T7 = (A[3] - A[1]) * (B[3] + B[2]);
1485   Объявляет — const double T8 = T5 + T6 + T7;
1486   Объявляет — const double T9 = 0.5 * (T4 + T8);
1488   Записывает в R[0] значение T1 + T9 - T8
1489   Записывает в R[1] значение T2 + T9 - T7
1490   Записывает в R[2] значение T3 + T9 - T6
1491   Записывает в R[3] значение T0 + T9 - T5
1492   Ветка препроцессора — #else
1494     Объявляет — const double TX = A[3] * B[0] + A[0] * B[3] + A[1] * B[2] - A[2] * B[1];
1495     Объявляет — const double TY = A[3] * B[1] - A[0] * B[2] + A[1] * B[3] + A[2] * B[0];
1496     Объявляет — const double TZ = A[3] * B[2] + A[0] * B[1] - A[1] * B[0] + A[2] * B[3];
1497     Объявляет — const double TW = A[3] * B[3] - A[0] * B[0] - A[1] * B[1] - A[2] * B[2];
1500     Записывает в R[0] значение TX
1501     Записывает в R[1] значение TY
1502     Записывает в R[2] значение TZ
1503     Записывает в R[3] значение TW
```

<a id="sym-1221199"></a>

## VectorQuaternionMultiply2

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1517 · function

```
VectorRegister4Float VectorQuaternionMultiply2(const VectorRegister4Float & Quat1,const VectorRegister4Float & Quat2)
```

AST · строки 1517–1522

```
1519 Объявляет — VectorRegister4Float Result;
1520 Вызывает VectorQuaternionMultiply(&Result, &Quat1, &Quat2)
1521 Возвращает Result
```

<a id="sym-1221200"></a>

## VectorQuaternionMultiply2

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1524 · function

```
VectorRegister4Double VectorQuaternionMultiply2(const VectorRegister4Double & Quat1,const VectorRegister4Double & Quat2)
```

AST · строки 1524–1529

```
1526 Объявляет — VectorRegister4Double Result;
1527 Вызывает VectorQuaternionMultiply(&Result, &Quat1, &Quat2)
1528 Возвращает Result
```

<a id="sym-1221201"></a>

## VectorMatrixMultiply

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1538 · function

```
void VectorMatrixMultiply(FMatrix44d * Result,const FMatrix44d * Matrix1,const FMatrix44d * Matrix2)
```

AST · строки 1538–1564

```
1540 Операция — typedef double Double4x4[4][4];
1541 Объявляет — const Double4x4& A = *((const Double4x4*)Matrix1);
1542 Объявляет — const Double4x4& B = *((const Double4x4*)Matrix2);
1543 Объявляет — Double4x4 Temp;
1544 Записывает в Temp[0][0] значение A[0][0] * B[0][0] + A[0][1] * B[1][0] + A[0][2] * B[2][0] + A[0][3] * B[3][0]
1545 Записывает в Temp[0][1] значение A[0][0] * B[0][1] + A[0][1] * B[1][1] + A[0][2] * B[2][1] + A[0][3] * B[3][1]
1546 Записывает в Temp[0][2] значение A[0][0] * B[0][2] + A[0][1] * B[1][2] + A[0][2] * B[2][2] + A[0][3] * B[3][2]
1547 Записывает в Temp[0][3] значение A[0][0] * B[0][3] + A[0][1] * B[1][3] + A[0][2] * B[2][3] + A[0][3] * B[3][3]
1549 Записывает в Temp[1][0] значение A[1][0] * B[0][0] + A[1][1] * B[1][0] + A[1][2] * B[2][0] + A[1][3] * B[3][0]
1550 Записывает в Temp[1][1] значение A[1][0] * B[0][1] + A[1][1] * B[1][1] + A[1][2] * B[2][1] + A[1][3] * B[3][1]
1551 Записывает в Temp[1][2] значение A[1][0] * B[0][2] + A[1][1] * B[1][2] + A[1][2] * B[2][2] + A[1][3] * B[3][2]
1552 Записывает в Temp[1][3] значение A[1][0] * B[0][3] + A[1][1] * B[1][3] + A[1][2] * B[2][3] + A[1][3] * B[3][3]
1554 Записывает в Temp[2][0] значение A[2][0] * B[0][0] + A[2][1] * B[1][0] + A[2][2] * B[2][0] + A[2][3] * B[3][0]
1555 Записывает в Temp[2][1] значение A[2][0] * B[0][1] + A[2][1] * B[1][1] + A[2][2] * B[2][1] + A[2][3] * B[3][1]
1556 Записывает в Temp[2][2] значение A[2][0] * B[0][2] + A[2][1] * B[1][2] + A[2][2] * B[2][2] + A[2][3] * B[3][2]
1557 Записывает в Temp[2][3] значение A[2][0] * B[0][3] + A[2][1] * B[1][3] + A[2][2] * B[2][3] + A[2][3] * B[3][3]
1559 Записывает в Temp[3][0] значение A[3][0] * B[0][0] + A[3][1] * B[1][0] + A[3][2] * B[2][0] + A[3][3] * B[3][0]
1560 Записывает в Temp[3][1] значение A[3][0] * B[0][1] + A[3][1] * B[1][1] + A[3][2] * B[2][1] + A[3][3] * B[3][1]
1561 Записывает в Temp[3][2] значение A[3][0] * B[0][2] + A[3][1] * B[1][2] + A[3][2] * B[2][2] + A[3][3] * B[3][2]
1562 Записывает в Temp[3][3] значение A[3][0] * B[0][3] + A[3][1] * B[1][3] + A[3][2] * B[2][3] + A[3][3] * B[3][3]
1563 Вызывает memcpy(Result, &Temp, 16 * sizeof(double))
```

<a id="sym-1221202"></a>

## VectorMatrixMultiply

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1566 · function

```
void VectorMatrixMultiply(FMatrix44f * Result,const FMatrix44f * Matrix1,const FMatrix44f * Matrix2)
```

AST · строки 1566–1592

```
1568 Операция — typedef float Float4x4[4][4];
1569 Объявляет — const Float4x4& A = *((const Float4x4*)Matrix1);
1570 Объявляет — const Float4x4& B = *((const Float4x4*)Matrix2);
1571 Объявляет — Float4x4 Temp;
1572 Записывает в Temp[0][0] значение A[0][0] * B[0][0] + A[0][1] * B[1][0] + A[0][2] * B[2][0] + A[0][3] * B[3][0]
1573 Записывает в Temp[0][1] значение A[0][0] * B[0][1] + A[0][1] * B[1][1] + A[0][2] * B[2][1] + A[0][3] * B[3][1]
1574 Записывает в Temp[0][2] значение A[0][0] * B[0][2] + A[0][1] * B[1][2] + A[0][2] * B[2][2] + A[0][3] * B[3][2]
1575 Записывает в Temp[0][3] значение A[0][0] * B[0][3] + A[0][1] * B[1][3] + A[0][2] * B[2][3] + A[0][3] * B[3][3]
1577 Записывает в Temp[1][0] значение A[1][0] * B[0][0] + A[1][1] * B[1][0] + A[1][2] * B[2][0] + A[1][3] * B[3][0]
1578 Записывает в Temp[1][1] значение A[1][0] * B[0][1] + A[1][1] * B[1][1] + A[1][2] * B[2][1] + A[1][3] * B[3][1]
1579 Записывает в Temp[1][2] значение A[1][0] * B[0][2] + A[1][1] * B[1][2] + A[1][2] * B[2][2] + A[1][3] * B[3][2]
1580 Записывает в Temp[1][3] значение A[1][0] * B[0][3] + A[1][1] * B[1][3] + A[1][2] * B[2][3] + A[1][3] * B[3][3]
1582 Записывает в Temp[2][0] значение A[2][0] * B[0][0] + A[2][1] * B[1][0] + A[2][2] * B[2][0] + A[2][3] * B[3][0]
1583 Записывает в Temp[2][1] значение A[2][0] * B[0][1] + A[2][1] * B[1][1] + A[2][2] * B[2][1] + A[2][3] * B[3][1]
1584 Записывает в Temp[2][2] значение A[2][0] * B[0][2] + A[2][1] * B[1][2] + A[2][2] * B[2][2] + A[2][3] * B[3][2]
1585 Записывает в Temp[2][3] значение A[2][0] * B[0][3] + A[2][1] * B[1][3] + A[2][2] * B[2][3] + A[2][3] * B[3][3]
1587 Записывает в Temp[3][0] значение A[3][0] * B[0][0] + A[3][1] * B[1][0] + A[3][2] * B[2][0] + A[3][3] * B[3][0]
1588 Записывает в Temp[3][1] значение A[3][0] * B[0][1] + A[3][1] * B[1][1] + A[3][2] * B[2][1] + A[3][3] * B[3][1]
1589 Записывает в Temp[3][2] значение A[3][0] * B[0][2] + A[3][1] * B[1][2] + A[3][2] * B[2][2] + A[3][3] * B[3][2]
1590 Записывает в Temp[3][3] значение A[3][0] * B[0][3] + A[3][1] * B[1][3] + A[3][2] * B[2][3] + A[3][3] * B[3][3]
1591 Вызывает memcpy(Result, &Temp, 16 * sizeof(float))
```

<a id="sym-1221203"></a>

## VectorMatrixInverse

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1603 · function

```
bool VectorMatrixInverse(FMatrix44d * DstMatrix,const FMatrix44d * SrcMatrix)
```

Возвращает результат FMath::MatrixInverse с аргументами DstMatrix,SrcMatrix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1603–1606

```
1605 Возвращает FMath::MatrixInverse(DstMatrix,SrcMatrix)
```

<a id="sym-1221204"></a>

## VectorMatrixInverse

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1607 · function

```
bool VectorMatrixInverse(FMatrix44f * DstMatrix,const FMatrix44f * SrcMatrix)
```

Возвращает результат FMath::MatrixInverse с аргументами DstMatrix,SrcMatrix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1607–1610

```
1609 Возвращает FMath::MatrixInverse(DstMatrix,SrcMatrix)
```

<a id="sym-1221205"></a>

## VectorTransformVector

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1619 · function

```
VectorRegister4Float VectorTransformVector(const VectorRegister4Float & VecP,const FMatrix44f * MatrixM)
```

AST · строки 1619–1631

```
1621 Операция — typedef float Float4x4[4][4];
1622 Объявляет — VectorRegister4Float Result;
1623 Объявляет — const Float4x4& M = *((const Float4x4*)MatrixM);
1625 Записывает в Result.V[0] значение VecP.V[0] * M[0][0] + VecP.V[1] * M[1][0] + VecP.V[2] * M[2][0] + VecP.V[3] * M[3][0]
1626 Записывает в Result.V[1] значение VecP.V[0] * M[0][1] + VecP.V[1] * M[1][1] + VecP.V[2] * M[2][1] + VecP.V[3] * M[3][1]
1627 Записывает в Result.V[2] значение VecP.V[0] * M[0][2] + VecP.V[1] * M[1][2] + VecP.V[2] * M[2][2] + VecP.V[3] * M[3][2]
1628 Записывает в Result.V[3] значение VecP.V[0] * M[0][3] + VecP.V[1] * M[1][3] + VecP.V[2] * M[2][3] + VecP.V[3] * M[3][3]
1630 Возвращает Result
```

<a id="sym-1221206"></a>

## VectorTransformVector

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1633 · function

```
VectorRegister4Float VectorTransformVector(const VectorRegister4Float & VecP,const FMatrix44d * MatrixM)
```

AST · строки 1633–1647

```
1635 Операция — typedef double Double4x4[4][4];
1636 Объявляет — VectorRegister4Double Tmp, Result;
1637 Записывает в Tmp значение MakeVectorRegisterDouble(VecP)
1638 Объявляет — const Double4x4& M = *((const Double4x4*)MatrixM);
1640 Записывает в Result.V[0] значение Tmp.V[0] * M[0][0] + Tmp.V[1] * M[1][0] + Tmp.V[2] * M[2][0] + Tmp.V[3] * M[3][0]
1641 Записывает в Result.V[1] значение Tmp.V[0] * M[0][1] + Tmp.V[1] * M[1][1] + Tmp.V[2] * M[2][1] + Tmp.V[3] * M[3][1]
1642 Записывает в Result.V[2] значение Tmp.V[0] * M[0][2] + Tmp.V[1] * M[1][2] + Tmp.V[2] * M[2][2] + Tmp.V[3] * M[3][2]
1643 Записывает в Result.V[3] значение Tmp.V[0] * M[0][3] + Tmp.V[1] * M[1][3] + Tmp.V[2] * M[2][3] + Tmp.V[3] * M[3][3]
1646 Возвращает MakeVectorRegisterFloatFromDouble(Result)
```

<a id="sym-1221207"></a>

## VectorTransformVector

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1649 · function

```
VectorRegister4Double VectorTransformVector(const VectorRegister4Double & VecP,const FMatrix44d * MatrixM)
```

AST · строки 1649–1661

```
1651 Операция — typedef double Double4x4[4][4];
1652 Объявляет — VectorRegister4Double Result;
1653 Объявляет — const Double4x4& M = *((const Double4x4*)MatrixM);
1655 Записывает в Result.V[0] значение VecP.V[0] * M[0][0] + VecP.V[1] * M[1][0] + VecP.V[2] * M[2][0] + VecP.V[3] * M[3][0]
1656 Записывает в Result.V[1] значение VecP.V[0] * M[0][1] + VecP.V[1] * M[1][1] + VecP.V[2] * M[2][1] + VecP.V[3] * M[3][1]
1657 Записывает в Result.V[2] значение VecP.V[0] * M[0][2] + VecP.V[1] * M[1][2] + VecP.V[2] * M[2][2] + VecP.V[3] * M[3][2]
1658 Записывает в Result.V[3] значение VecP.V[0] * M[0][3] + VecP.V[1] * M[1][3] + VecP.V[2] * M[2][3] + VecP.V[3] * M[3][3]
1660 Возвращает Result
```

<a id="sym-1221208"></a>

## VectorTransformVector

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1663 · function

```
VectorRegister4Double VectorTransformVector(const VectorRegister4Double & VecP,const FMatrix44f * MatrixM)
```

AST · строки 1663–1676

```
1665 Операция — typedef float Float4x4[4][4];
1666 Операция — typedef double Double4x4[4][4];
1667 Объявляет — VectorRegister4Double Result;
1668 Объявляет — const Float4x4& M = *((const Float4x4*)MatrixM);
1670 Записывает в Result.V[0] значение VecP.V[0] * M[0][0] + VecP.V[1] * M[1][0] + VecP.V[2] * M[2][0] + VecP.V[3] * M[3][0]
1671 Записывает в Result.V[1] значение VecP.V[0] * M[0][1] + VecP.V[1] * M[1][1] + VecP.V[2] * M[2][1] + VecP.V[3] * M[3][1]
1672 Записывает в Result.V[2] значение VecP.V[0] * M[0][2] + VecP.V[1] * M[1][2] + VecP.V[2] * M[2][2] + VecP.V[3] * M[3][2]
1673 Записывает в Result.V[3] значение VecP.V[0] * M[0][3] + VecP.V[1] * M[1][3] + VecP.V[2] * M[2][3] + VecP.V[3] * M[3][3]
1675 Возвращает Result
```

<a id="sym-1221209"></a>

## VectorMin

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1686 · function

```
VectorRegister4Float VectorMin(const VectorRegister4Float & Vec1,const VectorRegister4Float & Vec2)
```

AST · строки 1686–1694

```
1688 Объявляет — VectorRegister4Float Vec;
1689 Записывает в Vec.V[0] значение FMath::Min(Vec1.V[0], Vec2.V[0])
1690 Записывает в Vec.V[1] значение FMath::Min(Vec1.V[1], Vec2.V[1])
1691 Записывает в Vec.V[2] значение FMath::Min(Vec1.V[2], Vec2.V[2])
1692 Записывает в Vec.V[3] значение FMath::Min(Vec1.V[3], Vec2.V[3])
1693 Возвращает Vec
```

<a id="sym-1221210"></a>

## VectorMin

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1696 · function

```
VectorRegister4Double VectorMin(const VectorRegister4Double & Vec1,const VectorRegister4Double & Vec2)
```

AST · строки 1696–1704

```
1698 Объявляет — VectorRegister4Double Vec;
1699 Записывает в Vec.V[0] значение FMath::Min(Vec1.V[0], Vec2.V[0])
1700 Записывает в Vec.V[1] значение FMath::Min(Vec1.V[1], Vec2.V[1])
1701 Записывает в Vec.V[2] значение FMath::Min(Vec1.V[2], Vec2.V[2])
1702 Записывает в Vec.V[3] значение FMath::Min(Vec1.V[3], Vec2.V[3])
1703 Возвращает Vec
```

<a id="sym-1221211"></a>

## VectorMax

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1713 · function

```
VectorRegister4Float VectorMax(const VectorRegister4Float & Vec1,const VectorRegister4Float & Vec2)
```

AST · строки 1713–1721

```
1715 Объявляет — VectorRegister4Float Vec;
1716 Записывает в Vec.V[0] значение FMath::Max(Vec1.V[0], Vec2.V[0])
1717 Записывает в Vec.V[1] значение FMath::Max(Vec1.V[1], Vec2.V[1])
1718 Записывает в Vec.V[2] значение FMath::Max(Vec1.V[2], Vec2.V[2])
1719 Записывает в Vec.V[3] значение FMath::Max(Vec1.V[3], Vec2.V[3])
1720 Возвращает Vec
```

<a id="sym-1221212"></a>

## VectorMax

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1723 · function

```
VectorRegister4Double VectorMax(const VectorRegister4Double & Vec1,const VectorRegister4Double & Vec2)
```

AST · строки 1723–1731

```
1725 Объявляет — VectorRegister4Double Vec;
1726 Записывает в Vec.V[0] значение FMath::Max(Vec1.V[0], Vec2.V[0])
1727 Записывает в Vec.V[1] значение FMath::Max(Vec1.V[1], Vec2.V[1])
1728 Записывает в Vec.V[2] значение FMath::Max(Vec1.V[2], Vec2.V[2])
1729 Записывает в Vec.V[3] значение FMath::Max(Vec1.V[3], Vec2.V[3])
1730 Возвращает Vec
```

<a id="sym-1221213"></a>

## VectorCombineHigh

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1740 · function

```
VectorRegister4Float VectorCombineHigh(const VectorRegister4Float & Vec1,const VectorRegister4Float & Vec2)
```

Возвращает результат VectorShuffle с аргументами Vec1, Vec2, 2, 3, 2, 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1740–1743

```
1742 Возвращает VectorShuffle(Vec1, Vec2, 2, 3, 2, 3)
```

<a id="sym-1221214"></a>

## VectorCombineHigh

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1745 · function

```
VectorRegister4Double VectorCombineHigh(const VectorRegister4Double & Vec1,const VectorRegister4Double & Vec2)
```

Возвращает результат VectorShuffle с аргументами Vec1, Vec2, 2, 3, 2, 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1745–1748

```
1747 Возвращает VectorShuffle(Vec1, Vec2, 2, 3, 2, 3)
```

<a id="sym-1221215"></a>

## VectorCombineLow

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1757 · function

```
VectorRegister4Float VectorCombineLow(const VectorRegister4Float & Vec1,const VectorRegister4Float & Vec2)
```

Возвращает результат VectorShuffle с аргументами Vec1, Vec2, 0, 1, 0, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1757–1760

```
1759 Возвращает VectorShuffle(Vec1, Vec2, 0, 1, 0, 1)
```

<a id="sym-1221216"></a>

## VectorCombineLow

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1762 · function

```
VectorRegister4Double VectorCombineLow(const VectorRegister4Double & Vec1,const VectorRegister4Double & Vec2)
```

Возвращает результат VectorShuffle с аргументами Vec1, Vec2, 0, 1, 0, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1762–1765

```
1764 Возвращает VectorShuffle(Vec1, Vec2, 0, 1, 0, 1)
```

<a id="sym-1221217"></a>

## VectorDeinterleave

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1777 · function

```
void VectorDeinterleave(VectorRegister4Float & RESTRICT OutEvens,VectorRegister4Float & RESTRICT OutOdds,const VectorRegister4Float & RESTRICT Lo,const VectorRegister4Float & RESTRICT Hi)
```

Границы Ctags · строки 1777–1781

```
1779 Записывает в OutEvens значение MakeVectorRegister(Lo.V[0], Lo.V[2], Hi.V[0], Hi.V[2])
1780 Записывает в OutOdds значение MakeVectorRegister(Lo.V[1], Lo.V[3], Hi.V[1], Hi.V[3])
```

<a id="sym-1221218"></a>

## VectorDeinterleave

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1783 · function

```
void VectorDeinterleave(VectorRegister4Double & RESTRICT OutEvens,VectorRegister4Double & RESTRICT OutOdds,const VectorRegister4Double & RESTRICT Lo,const VectorRegister4Double & RESTRICT Hi)
```

Границы Ctags · строки 1783–1787

```
1785 Записывает в OutEvens значение MakeVectorRegister(Lo.V[0], Lo.V[2], Hi.V[0], Hi.V[2])
1786 Записывает в OutOdds значение MakeVectorRegister(Lo.V[1], Lo.V[3], Hi.V[1], Hi.V[3])
```

<a id="sym-1221219"></a>

## VectorMergeVecXYZ_VecW

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1797 · function

```
VectorRegister4Float VectorMergeVecXYZ_VecW(const VectorRegister4Float & VecXYZ,const VectorRegister4Float & VecW)
```

Возвращает результат MakeVectorRegisterFloat с аргументами VecXYZ.V[0], VecXYZ.V[1], VecXYZ.V[2], VecW.V[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1797–1800

```
1799 Возвращает MakeVectorRegisterFloat(VecXYZ.V[0], VecXYZ.V[1], VecXYZ.V[2], VecW.V[3])
```

<a id="sym-1221220"></a>

## VectorMergeVecXYZ_VecW

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1802 · function

```
VectorRegister4Double VectorMergeVecXYZ_VecW(const VectorRegister4Double & VecXYZ,const VectorRegister4Double & VecW)
```

Возвращает результат MakeVectorRegisterDouble с аргументами VecXYZ.V[0], VecXYZ.V[1], VecXYZ.V[2], VecW.V[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1802–1805

```
1804 Возвращает MakeVectorRegisterDouble(VecXYZ.V[0], VecXYZ.V[1], VecXYZ.V[2], VecW.V[3])
```

<a id="sym-1221221"></a>

## VectorStoreByte4

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1842 · function

```
void VectorStoreByte4(const VectorRegister4Float & Vec,void * Ptr)
```

AST · строки 1842–1849

```
1844 Объявляет — uint8 *BytePtr = (uint8*) Ptr;
1845 Записывает в BytePtr[0] значение uint8( Vec.V[0] )
1846 Записывает в BytePtr[1] значение uint8( Vec.V[1] )
1847 Записывает в BytePtr[2] значение uint8( Vec.V[2] )
1848 Записывает в BytePtr[3] значение uint8( Vec.V[3] )
```

<a id="sym-1221222"></a>

## VectorStoreSignedByte4

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1858 · function

```
void VectorStoreSignedByte4(const VectorRegister4Float & Vec,void * Ptr)
```

AST · строки 1858–1865

```
1860 Объявляет — int8 *BytePtr = (int8*)Ptr;
1861 Записывает в BytePtr[0] значение int8(Vec.V[0])
1862 Записывает в BytePtr[1] значение int8(Vec.V[1])
1863 Записывает в BytePtr[2] значение int8(Vec.V[2])
1864 Записывает в BytePtr[3] значение int8(Vec.V[3])
```

<a id="sym-1221223"></a>

## VectorLoadURGB10A2N

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1875 · function

```
VectorRegister4Float VectorLoadURGB10A2N(void * Ptr)
```

AST · строки 1875–1886

```
1877 Объявляет — float V[4];
1878 Объявляет — uint32 E = *(uint32*)Ptr;
1880 Записывает в V[0] значение float((E >> 00) & 0x3FF) / 1023.0f
1881 Записывает в V[1] значение float((E >> 10) & 0x3FF) / 1023.0f
1882 Записывает в V[2] значение float((E >> 20) & 0x3FF) / 1023.0f
1883 Записывает в V[3] значение float((E >> 30) & 0x3) / 3.0f
1885 Возвращает MakeVectorRegisterFloat(V[0], V[1], V[2], V[3])
```

<a id="sym-1221224"></a>

## VectorStoreURGB10A2N

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1895 · function

```
void VectorStoreURGB10A2N(const VectorRegister4Float & Vec,void * Ptr)
```

AST · строки 1895–1908

```
1897 Объявляет — VectorRegister4Float Tmp;
1898 Записывает в Tmp значение VectorMax(Vec, MakeVectorRegisterFloat(0.0f, 0.0f, 0.0f, 0.0f))
1899 Записывает в Tmp значение VectorMin(Tmp, MakeVectorRegisterFloat(1.0f, 1.0f, 1.0f, 1.0f))
1900 Записывает в Tmp значение VectorMultiply(Tmp, MakeVectorRegisterFloat(1023.0f, 1023.0f, 1023.0f, 3.0f))
1902 Объявляет — uint32* Out = (uint32*)Ptr;
1903 Записывает в *Out значение (uint32(Tmp.V[0]) & 0x3FF) << 00 | (uint32(Tmp.V[1]) & 0x3FF) << 10 | (uint32(Tmp.V[2]) & 0x3FF) << 20 | (uint32(Tmp.V[3]) & 0x003) << 30
```

<a id="sym-1221225"></a>

## VectorAnyGreaterThan

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1917 · function

```
uint32 VectorAnyGreaterThan(const VectorRegister4Float & Vec1,const VectorRegister4Float & Vec2)
```

AST · строки 1917–1921

```
1920 Возвращает (Vec1.V[0] > Vec2.V[0]) | (Vec1.V[1] > Vec2.V[1]) | (Vec1.V[2] > Vec2.V[2]) | (Vec1.V[3] > Vec2.V[3])
```

<a id="sym-1221226"></a>

## VectorAnyGreaterThan

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1923 · function

```
uint32 VectorAnyGreaterThan(const VectorRegister4Double & Vec1,const VectorRegister4Double & Vec2)
```

AST · строки 1923–1927

```
1926 Возвращает (Vec1.V[0] > Vec2.V[0]) | (Vec1.V[1] > Vec2.V[1]) | (Vec1.V[2] > Vec2.V[2]) | (Vec1.V[3] > Vec2.V[3])
```

<a id="sym-1221227"></a>

## VectorContainsNaNOrInfinite

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1960 · function

```
bool VectorContainsNaNOrInfinite(const VectorRegister4Float & Vec)
```

AST · строки 1960–1963

```
1962 Возвращает !FMath::IsFinite(Vec.V[0]) || !FMath::IsFinite(Vec.V[1]) || !FMath::IsFinite(Vec.V[2]) || !FMath::IsFinite(Vec.V[3])
```

<a id="sym-1221228"></a>

## VectorContainsNaNOrInfinite

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1965 · function

```
bool VectorContainsNaNOrInfinite(const VectorRegister4Double & Vec)
```

AST · строки 1965–1968

```
1967 Возвращает !FMath::IsFinite(Vec.V[0]) || !FMath::IsFinite(Vec.V[1]) || !FMath::IsFinite(Vec.V[2]) || !FMath::IsFinite(Vec.V[3])
```

<a id="sym-1221229"></a>

## VectorExp

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1971 · function

```
VectorRegister4Float VectorExp(const VectorRegister4Float & Vec)
```

AST · строки 1971–1974

```
1973 Возвращает MakeVectorRegisterFloat(FMath::Exp(Vec.V[0]), FMath::Exp(Vec.V[1]), FMath::Exp(Vec.V[2]), FMath::Exp(Vec.V[3]))
```

<a id="sym-1221230"></a>

## VectorExp

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1976 · function

```
VectorRegister4Double VectorExp(const VectorRegister4Double & Vec)
```

AST · строки 1976–1979

```
1978 Возвращает MakeVectorRegisterDouble(FMath::Exp(Vec.V[0]), FMath::Exp(Vec.V[1]), FMath::Exp(Vec.V[2]), FMath::Exp(Vec.V[3]))
```

<a id="sym-1221231"></a>

## VectorExp2

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1982 · function

```
VectorRegister4Float VectorExp2(const VectorRegister4Float & Vec)
```

AST · строки 1982–1985

```
1984 Возвращает MakeVectorRegisterFloat(FMath::Exp2(Vec.V[0]), FMath::Exp2(Vec.V[1]), FMath::Exp2(Vec.V[2]), FMath::Exp2(Vec.V[3]))
```

<a id="sym-1221232"></a>

## VectorExp2

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1987 · function

```
VectorRegister4Double VectorExp2(const VectorRegister4Double & Vec)
```

AST · строки 1987–1990

```
1989 Возвращает MakeVectorRegisterDouble(FMath::Exp2(Vec.V[0]), FMath::Exp2(Vec.V[1]), FMath::Exp2(Vec.V[2]), FMath::Exp2(Vec.V[3]))
```

<a id="sym-1221233"></a>

## VectorLog

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1993 · function

```
VectorRegister4Float VectorLog(const VectorRegister4Float & Vec)
```

AST · строки 1993–1996

```
1995 Возвращает MakeVectorRegisterFloat(FMath::Loge(Vec.V[0]), FMath::Loge(Vec.V[1]), FMath::Loge(Vec.V[2]), FMath::Loge(Vec.V[3]))
```

<a id="sym-1221234"></a>

## VectorLog

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 1998 · function

```
VectorRegister4Double VectorLog(const VectorRegister4Double & Vec)
```

AST · строки 1998–2001

```
2000 Возвращает MakeVectorRegisterDouble(FMath::Loge(Vec.V[0]), FMath::Loge(Vec.V[1]), FMath::Loge(Vec.V[2]), FMath::Loge(Vec.V[3]))
```

<a id="sym-1221235"></a>

## VectorLog2

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2004 · function

```
VectorRegister4Float VectorLog2(const VectorRegister4Float & Vec)
```

AST · строки 2004–2007

```
2006 Возвращает MakeVectorRegisterFloat(FMath::Log2(Vec.V[0]), FMath::Log2(Vec.V[1]), FMath::Log2(Vec.V[2]), FMath::Log2(Vec.V[3]))
```

<a id="sym-1221236"></a>

## VectorLog2

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2009 · function

```
VectorRegister4Double VectorLog2(const VectorRegister4Double & Vec)
```

AST · строки 2009–2012

```
2011 Возвращает MakeVectorRegisterDouble(FMath::Log2(Vec.V[0]), FMath::Log2(Vec.V[1]), FMath::Log2(Vec.V[2]), FMath::Log2(Vec.V[3]))
```

<a id="sym-1221237"></a>

## VectorSin

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2015 · function

```
VectorRegister4Float VectorSin(const VectorRegister4Float & Vec)
```

AST · строки 2015–2018

```
2017 Возвращает MakeVectorRegisterFloat(FMath::Sin(Vec.V[0]), FMath::Sin(Vec.V[1]), FMath::Sin(Vec.V[2]), FMath::Sin(Vec.V[3]))
```

<a id="sym-1221238"></a>

## VectorSin

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2020 · function

```
VectorRegister4Double VectorSin(const VectorRegister4Double & Vec)
```

AST · строки 2020–2023

```
2022 Возвращает MakeVectorRegisterDouble(FMath::Sin(Vec.V[0]), FMath::Sin(Vec.V[1]), FMath::Sin(Vec.V[2]), FMath::Sin(Vec.V[3]))
```

<a id="sym-1221239"></a>

## VectorCos

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2027 · function

```
VectorRegister4Float VectorCos(const VectorRegister4Float & Vec)
```

AST · строки 2027–2030

```
2029 Возвращает MakeVectorRegisterFloat(FMath::Cos(Vec.V[0]), FMath::Cos(Vec.V[1]), FMath::Cos(Vec.V[2]), FMath::Cos(Vec.V[3]))
```

<a id="sym-1221240"></a>

## VectorCos

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2032 · function

```
VectorRegister4Double VectorCos(const VectorRegister4Double & Vec)
```

AST · строки 2032–2035

```
2034 Возвращает MakeVectorRegisterDouble(FMath::Cos(Vec.V[0]), FMath::Cos(Vec.V[1]), FMath::Cos(Vec.V[2]), FMath::Cos(Vec.V[3]))
```

<a id="sym-1221241"></a>

## VectorTan

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2039 · function

```
VectorRegister4Float VectorTan(const VectorRegister4Float & Vec)
```

AST · строки 2039–2042

```
2041 Возвращает MakeVectorRegisterFloat(FMath::Tan(Vec.V[0]), FMath::Tan(Vec.V[1]), FMath::Tan(Vec.V[2]), FMath::Tan(Vec.V[3]))
```

<a id="sym-1221242"></a>

## VectorTan

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2044 · function

```
VectorRegister4Double VectorTan(const VectorRegister4Double & Vec)
```

AST · строки 2044–2047

```
2046 Возвращает MakeVectorRegisterDouble(FMath::Tan(Vec.V[0]), FMath::Tan(Vec.V[1]), FMath::Tan(Vec.V[2]), FMath::Tan(Vec.V[3]))
```

<a id="sym-1221243"></a>

## VectorASin

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2050 · function

```
VectorRegister4Float VectorASin(const VectorRegister4Float & Vec)
```

AST · строки 2050–2053

```
2052 Возвращает MakeVectorRegisterFloat(FMath::Asin(Vec.V[0]), FMath::Asin(Vec.V[1]), FMath::Asin(Vec.V[2]), FMath::Asin(Vec.V[3]))
```

<a id="sym-1221244"></a>

## VectorASin

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2055 · function

```
VectorRegister4Double VectorASin(const VectorRegister4Double & Vec)
```

AST · строки 2055–2058

```
2057 Возвращает MakeVectorRegisterDouble(FMath::Asin(Vec.V[0]), FMath::Asin(Vec.V[1]), FMath::Asin(Vec.V[2]), FMath::Asin(Vec.V[3]))
```

<a id="sym-1221245"></a>

## VectorACos

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2061 · function

```
VectorRegister4Float VectorACos(const VectorRegister4Float & Vec)
```

AST · строки 2061–2064

```
2063 Возвращает MakeVectorRegisterFloat(FMath::Acos(Vec.V[0]), FMath::Acos(Vec.V[1]), FMath::Acos(Vec.V[2]), FMath::Acos(Vec.V[3]))
```

<a id="sym-1221246"></a>

## VectorACos

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2066 · function

```
VectorRegister4Double VectorACos(const VectorRegister4Double & Vec)
```

AST · строки 2066–2069

```
2068 Возвращает MakeVectorRegisterDouble(FMath::Acos(Vec.V[0]), FMath::Acos(Vec.V[1]), FMath::Acos(Vec.V[2]), FMath::Acos(Vec.V[3]))
```

<a id="sym-1221247"></a>

## VectorATan

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2072 · function

```
VectorRegister4Float VectorATan(const VectorRegister4Float & Vec)
```

AST · строки 2072–2075

```
2074 Возвращает MakeVectorRegisterFloat(FMath::Atan(Vec.V[0]), FMath::Atan(Vec.V[1]), FMath::Atan(Vec.V[2]), FMath::Atan(Vec.V[3]))
```

<a id="sym-1221248"></a>

## VectorATan

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2077 · function

```
VectorRegister4Double VectorATan(const VectorRegister4Double & Vec)
```

AST · строки 2077–2080

```
2079 Возвращает MakeVectorRegisterDouble(FMath::Atan(Vec.V[0]), FMath::Atan(Vec.V[1]), FMath::Atan(Vec.V[2]), FMath::Atan(Vec.V[3]))
```

<a id="sym-1221249"></a>

## VectorATan2

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2083 · function

```
VectorRegister4Float VectorATan2(const VectorRegister4Float & Y,const VectorRegister4Float & X)
```

AST · строки 2083–2090

```
2085 Возвращает MakeVectorRegisterFloat( FMath::Atan2(Y.V[0], X.V[0]), FMath::Atan2(Y.V[1], X.V[1]), FMath::Atan2(Y.V[2], X.V[2]), FMath::Atan2(Y.V[3], X.V[3]))
```

<a id="sym-1221250"></a>

## VectorATan2

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2092 · function

```
VectorRegister4Double VectorATan2(const VectorRegister4Double & Y,const VectorRegister4Double & X)
```

AST · строки 2092–2099

```
2094 Возвращает MakeVectorRegisterDouble( FMath::Atan2(Y.V[0], X.V[0]), FMath::Atan2(Y.V[1], X.V[1]), FMath::Atan2(Y.V[2], X.V[2]), FMath::Atan2(Y.V[3], X.V[3]))
```

<a id="sym-1221251"></a>

## VectorSinCos

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2109 · function

```
void VectorSinCos(VectorRegister4Float * RESTRICT VSinAngles,VectorRegister4Float * RESTRICT VCosAngles,const VectorRegister4Float * RESTRICT VAngles)
```

Границы Ctags · строки 2109–2121

```
2111 Объявляет — union { VectorRegister4Float v; float f[4]; } VecSin, VecCos, VecAngles;
2112 Записывает в VecAngles.v значение *VAngles
2114 Вызывает FMath::SinCos(&VecSin.f[0], &VecCos.f[0], VecAngles.f[0])
2115 Вызывает FMath::SinCos(&VecSin.f[1], &VecCos.f[1], VecAngles.f[1])
2116 Вызывает FMath::SinCos(&VecSin.f[2], &VecCos.f[2], VecAngles.f[2])
2117 Вызывает FMath::SinCos(&VecSin.f[3], &VecCos.f[3], VecAngles.f[3])
2119 Записывает в *VSinAngles значение VecSin.v
2120 Записывает в *VCosAngles значение VecCos.v
```

<a id="sym-1221252"></a>

## VectorSinCos

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2123 · function

```
void VectorSinCos(VectorRegister4Double * RESTRICT VSinAngles,VectorRegister4Double * RESTRICT VCosAngles,const VectorRegister4Double * RESTRICT VAngles)
```

Границы Ctags · строки 2123–2128

```
2126 Записывает в *VSinAngles значение VectorSin(*VAngles)
2127 Записывает в *VCosAngles значение VectorCos(*VAngles)
```

<a id="sym-1221253"></a>

## VectorCeil

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2131 · function

```
VectorRegister4Float VectorCeil(const VectorRegister4Float & Vec)
```

AST · строки 2131–2134

```
2133 Возвращает MakeVectorRegisterFloat(FMath::CeilToFloat(Vec.V[0]), FMath::CeilToFloat(Vec.V[1]), FMath::CeilToFloat(Vec.V[2]), FMath::CeilToFloat(Vec.V[3]))
```

<a id="sym-1221254"></a>

## VectorCeil

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2136 · function

```
VectorRegister4Double VectorCeil(const VectorRegister4Double & Vec)
```

AST · строки 2136–2139

```
2138 Возвращает MakeVectorRegisterDouble(FMath::CeilToDouble(Vec.V[0]), FMath::CeilToDouble(Vec.V[1]), FMath::CeilToDouble(Vec.V[2]), FMath::CeilToDouble(Vec.V[3]))
```

<a id="sym-1221255"></a>

## VectorFloor

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2142 · function

```
VectorRegister4Float VectorFloor(const VectorRegister4Float & Vec)
```

AST · строки 2142–2145

```
2144 Возвращает MakeVectorRegisterFloat(FMath::FloorToFloat(Vec.V[0]), FMath::FloorToFloat(Vec.V[1]), FMath::FloorToFloat(Vec.V[2]), FMath::FloorToFloat(Vec.V[3]))
```

<a id="sym-1221256"></a>

## VectorFloor

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2147 · function

```
VectorRegister4Double VectorFloor(const VectorRegister4Double & Vec)
```

AST · строки 2147–2150

```
2149 Возвращает MakeVectorRegisterDouble(FMath::FloorToDouble(Vec.V[0]), FMath::FloorToDouble(Vec.V[1]), FMath::FloorToDouble(Vec.V[2]), FMath::FloorToDouble(Vec.V[3]))
```

<a id="sym-1221257"></a>

## VectorTruncate

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2153 · function

```
VectorRegister4Float VectorTruncate(const VectorRegister4Float & Vec)
```

AST · строки 2153–2156

```
2155 Возвращает MakeVectorRegisterFloat(FMath::TruncToFloat(Vec.V[0]), FMath::TruncToFloat(Vec.V[1]), FMath::TruncToFloat(Vec.V[2]), FMath::TruncToFloat(Vec.V[3]))
```

<a id="sym-1221258"></a>

## VectorTruncate

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2158 · function

```
VectorRegister4Double VectorTruncate(const VectorRegister4Double & Vec)
```

AST · строки 2158–2161

```
2160 Возвращает MakeVectorRegisterDouble(FMath::TruncToDouble(Vec.V[0]), FMath::TruncToDouble(Vec.V[1]), FMath::TruncToDouble(Vec.V[2]), FMath::TruncToDouble(Vec.V[3]))
```

<a id="sym-1221259"></a>

## VectorRound

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2164 · function

```
VectorRegister4Float VectorRound(const VectorRegister4Float & Vec)
```

AST · строки 2164–2167

```
2166 Возвращает MakeVectorRegisterFloat(FMath::RoundToFloat(Vec.V[0]), FMath::RoundToFloat(Vec.V[1]), FMath::RoundToFloat(Vec.V[2]), FMath::RoundToFloat(Vec.V[3]))
```

<a id="sym-1221260"></a>

## VectorRound

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2169 · function

```
VectorRegister4Double VectorRound(const VectorRegister4Double & Vec)
```

AST · строки 2169–2172

```
2171 Возвращает MakeVectorRegisterDouble(FMath::RoundToDouble(Vec.V[0]), FMath::RoundToDouble(Vec.V[1]), FMath::RoundToDouble(Vec.V[2]), FMath::RoundToDouble(Vec.V[3]))
```

<a id="sym-1221261"></a>

## VectorRoundToIntHalfToEven

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2175 · function

```
VectorRegister4Int VectorRoundToIntHalfToEven(const VectorRegister4Float & A)
```

AST · строки 2175–2182

```
2177 Возвращает MakeVectorRegisterInt( (int32)FMath::RoundHalfToEven(A.V[0]), (int32)FMath::RoundHalfToEven(A.V[1]), (int32)FMath::RoundHalfToEven(A.V[2]), (int32)FMath::RoundHalfToEven(A.V[3]))
```

<a id="sym-1221262"></a>

## VectorMod

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2185 · function

```
VectorRegister4Float VectorMod(const VectorRegister4Float & X,const VectorRegister4Float & Y)
```

AST · строки 2185–2192

```
2187 Возвращает MakeVectorRegisterFloat( FMath::Fmod(X.V[0], Y.V[0]), FMath::Fmod(X.V[1], Y.V[1]), FMath::Fmod(X.V[2], Y.V[2]), FMath::Fmod(X.V[3], Y.V[3]))
```

<a id="sym-1221263"></a>

## VectorMod

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2194 · function

```
VectorRegister4Double VectorMod(const VectorRegister4Double & X,const VectorRegister4Double & Y)
```

AST · строки 2194–2201

```
2196 Возвращает MakeVectorRegisterDouble( FMath::Fmod(X.V[0], Y.V[0]), FMath::Fmod(X.V[1], Y.V[1]), FMath::Fmod(X.V[2], Y.V[2]), FMath::Fmod(X.V[3], Y.V[3]))
```

<a id="sym-1221264"></a>

## VectorSign

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2204 · function

```
VectorRegister4Float VectorSign(const VectorRegister4Float & Vec)
```

AST · строки 2204–2211

```
2206 Возвращает MakeVectorRegisterFloat( (float)(Vec.V[0] >= 0.0f ? 1.0f : -1.0f), (float)(Vec.V[1] >= 0.0f ? 1.0f : -1.0f), (float)(Vec.V[2] >= 0.0f ? 1.0f : -1.0f), (float)(Vec.V[3] >= 0.0f ? 1.0f : -1.0f))
```

<a id="sym-1221265"></a>

## VectorSign

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2213 · function

```
VectorRegister4Double VectorSign(const VectorRegister4Double & Vec)
```

AST · строки 2213–2220

```
2215 Возвращает MakeVectorRegisterDouble( (double)(Vec.V[0] >= 0.0 ? 1.0 : -1.0), (double)(Vec.V[1] >= 0.0 ? 1.0 : -1.0), (double)(Vec.V[2] >= 0.0 ? 1.0 : -1.0), (double)(Vec.V[3] >= 0.0 ? 1.0 : -1.0))
```

<a id="sym-1221266"></a>

## VectorStep

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2223 · function

```
VectorRegister4Float VectorStep(const VectorRegister4Float & Vec)
```

AST · строки 2223–2230

```
2225 Возвращает MakeVectorRegisterFloat( (float)(Vec.V[0] >= 0.0f ? 1.0f : 0.0f), (float)(Vec.V[1] >= 0.0f ? 1.0f : 0.0f), (float)(Vec.V[2] >= 0.0f ? 1.0f : 0.0f), (float)(Vec.V[3] >= 0.0f ? 1.0f : 0.0f))
```

<a id="sym-1221267"></a>

## VectorStep

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2232 · function

```
VectorRegister4Double VectorStep(const VectorRegister4Double & Vec)
```

AST · строки 2232–2239

```
2234 Возвращает MakeVectorRegisterDouble( (double)(Vec.V[0] >= 0.0 ? 1.0 : 0.0), (double)(Vec.V[1] >= 0.0 ? 1.0 : 0.0), (double)(Vec.V[2] >= 0.0 ? 1.0 : 0.0), (double)(Vec.V[3] >= 0.0 ? 1.0 : 0.0))
```

<a id="sym-1221268"></a>

## VectorLoadURGBA16N

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2248 · function

```
VectorRegister4Float VectorLoadURGBA16N(void * Ptr)
```

AST · строки 2248–2259

```
2250 Объявляет — float V[4];
2251 Объявляет — uint16* E = (uint16*)Ptr;
2253 Записывает в V[0] значение float(E[0])
2254 Записывает в V[1] значение float(E[1])
2255 Записывает в V[2] значение float(E[2])
2256 Записывает в V[3] значение float(E[3])
2258 Возвращает MakeVectorRegisterFloat(V[0], V[1], V[2], V[3])
```

<a id="sym-1221269"></a>

## VectorLoadSRGBA16N

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2268 · function

```
VectorRegister4Float VectorLoadSRGBA16N(void * Ptr)
```

AST · строки 2268–2279

```
2270 Объявляет — float V[4];
2271 Объявляет — int16* E = (int16*)Ptr;
2273 Записывает в V[0] значение float(E[0])
2274 Записывает в V[1] значение float(E[1])
2275 Записывает в V[2] значение float(E[2])
2276 Записывает в V[3] значение float(E[3])
2278 Возвращает MakeVectorRegisterFloat(V[0], V[1], V[2], V[3])
```

<a id="sym-1221270"></a>

## VectorStoreURGBA16N

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2288 · function

```
void VectorStoreURGBA16N(const VectorRegister4Float & Vec,void * Ptr)
```

AST · строки 2288–2301

```
2290 Объявляет — VectorRegister4Float Tmp;
2291 Записывает в Tmp значение VectorMax(Vec, MakeVectorRegisterFloat(0.0f, 0.0f, 0.0f, 0.0f))
2292 Записывает в Tmp значение VectorMin(Tmp, MakeVectorRegisterFloat(1.0f, 1.0f, 1.0f, 1.0f))
2293 Записывает в Tmp значение VectorMultiplyAdd(Tmp, MakeVectorRegisterFloat(65535.0f, 65535.0f, 65535.0f, 65535.0f), MakeVectorRegisterFloat(0.5f, 0.5f, 0.5f, 0.5f))
2294 Записывает в Tmp значение VectorTruncate(Tmp)
2296 Объявляет — uint16* Out = (uint16*)Ptr;
2297 Записывает в Out[0] значение (uint16)Tmp.V[0]
2298 Записывает в Out[1] значение (uint16)Tmp.V[0]
2299 Записывает в Out[2] значение (uint16)Tmp.V[0]
2300 Записывает в Out[3] значение (uint16)Tmp.V[0]
```

<a id="sym-1221271"></a>

## VectorIntAnd

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2308 · function

```
VectorRegister4Int VectorIntAnd(const VectorRegister4Int & A,const VectorRegister4Int & B)
```

Возвращает результат MakeVectorRegisterInt с аргументами  A.V[0] & B.V[0], A.V[1] & B.V[1], A.V[2] & B.V[2], A.V[3] & B.V[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2308–2315

```
2310 Возвращает MakeVectorRegisterInt( A.V[0] & B.V[0], A.V[1] & B.V[1], A.V[2] & B.V[2], A.V[3] & B.V[3])
```

<a id="sym-1221272"></a>

## VectorIntOr

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2318 · function

```
VectorRegister4Int VectorIntOr(const VectorRegister4Int & A,const VectorRegister4Int & B)
```

Возвращает результат MakeVectorRegisterInt с аргументами  A.V[0] | B.V[0], A.V[1] | B.V[1], A.V[2] | B.V[2], A.V[3] | B.V[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2318–2325

```
2320 Возвращает MakeVectorRegisterInt( A.V[0] | B.V[0], A.V[1] | B.V[1], A.V[2] | B.V[2], A.V[3] | B.V[3])
```

<a id="sym-1221273"></a>

## VectorIntXor

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2327 · function

```
VectorRegister4Int VectorIntXor(const VectorRegister4Int & A,const VectorRegister4Int & B)
```

Возвращает результат MakeVectorRegisterInt с аргументами  A.V[0] ^ B.V[0], A.V[1] ^ B.V[1], A.V[2] ^ B.V[2], A.V[3] ^ B.V[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2327–2334

```
2329 Возвращает MakeVectorRegisterInt( A.V[0] ^ B.V[0], A.V[1] ^ B.V[1], A.V[2] ^ B.V[2], A.V[3] ^ B.V[3])
```

<a id="sym-1221274"></a>

## VectorIntAndNot

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2337 · function

```
VectorRegister4Int VectorIntAndNot(const VectorRegister4Int & A,const VectorRegister4Int & B)
```

AST · строки 2337–2344

```
2339 Возвращает MakeVectorRegisterInt( (~A.V[0]) & B.V[0], (~A.V[1]) & B.V[1], (~A.V[2]) & B.V[2], (~A.V[3]) & B.V[3])
```

<a id="sym-1221275"></a>

## VectorIntNot

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2346 · function

```
VectorRegister4Int VectorIntNot(const VectorRegister4Int & A)
```

Возвращает результат MakeVectorRegisterInt с аргументами  ~A.V[0], ~A.V[1], ~A.V[2], ~A.V[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2346–2353

```
2348 Возвращает MakeVectorRegisterInt( ~A.V[0], ~A.V[1], ~A.V[2], ~A.V[3])
```

<a id="sym-1221276"></a>

## VectorIntCompareEQ

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2356 · function

```
VectorRegister4Int VectorIntCompareEQ(const VectorRegister4Int & A,const VectorRegister4Int & B)
```

Возвращает результат MakeVectorRegisterInt с аргументами  A.V[0] == B.V[0] ? 0xFFFFFFFF : 0, A.V[1] == B.V[1] ? 0xFFFFFFFF : 0, A.V[2] == B.V[2] ? 0xFFFFFFFF : 0, A.V[3] == B.V[3] ? 0xFFFFFFFF : 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2356–2363

```
2358 Возвращает MakeVectorRegisterInt( A.V[0] == B.V[0] ? 0xFFFFFFFF : 0, A.V[1] == B.V[1] ? 0xFFFFFFFF : 0, A.V[2] == B.V[2] ? 0xFFFFFFFF : 0, A.V[3] == B.V[3] ? 0xFFFFFFFF : 0)
```

<a id="sym-1221277"></a>

## VectorIntCompareNEQ

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2365 · function

```
VectorRegister4Int VectorIntCompareNEQ(const VectorRegister4Int & A,const VectorRegister4Int & B)
```

Возвращает результат MakeVectorRegisterInt с аргументами  A.V[0] != B.V[0] ? 0xFFFFFFFF : 0, A.V[1] != B.V[1] ? 0xFFFFFFFF : 0, A.V[2] != B.V[2] ? 0xFFFFFFFF : 0, A.V[3] != B.V[3] ? 0xFFFFFFFF : 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2365–2372

```
2367 Возвращает MakeVectorRegisterInt( A.V[0] != B.V[0] ? 0xFFFFFFFF : 0, A.V[1] != B.V[1] ? 0xFFFFFFFF : 0, A.V[2] != B.V[2] ? 0xFFFFFFFF : 0, A.V[3] != B.V[3] ? 0xFFFFFFFF : 0)
```

<a id="sym-1221278"></a>

## VectorIntCompareGT

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2374 · function

```
VectorRegister4Int VectorIntCompareGT(const VectorRegister4Int & A,const VectorRegister4Int & B)
```

Возвращает результат MakeVectorRegisterInt с аргументами  A.V[0] > B.V[0] ? 0xFFFFFFFF : 0, A.V[1] > B.V[1] ? 0xFFFFFFFF : 0, A.V[2] > B.V[2] ? 0xFFFFFFFF : 0, A.V[3] > B.V[3] ? 0xFFFFFFFF : 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2374–2381

```
2376 Возвращает MakeVectorRegisterInt( A.V[0] > B.V[0] ? 0xFFFFFFFF : 0, A.V[1] > B.V[1] ? 0xFFFFFFFF : 0, A.V[2] > B.V[2] ? 0xFFFFFFFF : 0, A.V[3] > B.V[3] ? 0xFFFFFFFF : 0)
```

<a id="sym-1221279"></a>

## VectorIntCompareLT

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2383 · function

```
VectorRegister4Int VectorIntCompareLT(const VectorRegister4Int & A,const VectorRegister4Int & B)
```

Возвращает результат MakeVectorRegisterInt с аргументами  A.V[0] < B.V[0] ? 0xFFFFFFFF : 0, A.V[1] < B.V[1] ? 0xFFFFFFFF : 0, A.V[2] < B.V[2] ? 0xFFFFFFFF : 0, A.V[3] < B.V[3] ? 0xFFFFFFFF : 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2383–2390

```
2385 Возвращает MakeVectorRegisterInt( A.V[0] < B.V[0] ? 0xFFFFFFFF : 0, A.V[1] < B.V[1] ? 0xFFFFFFFF : 0, A.V[2] < B.V[2] ? 0xFFFFFFFF : 0, A.V[3] < B.V[3] ? 0xFFFFFFFF : 0)
```

<a id="sym-1221280"></a>

## VectorIntCompareGE

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2392 · function

```
VectorRegister4Int VectorIntCompareGE(const VectorRegister4Int & A,const VectorRegister4Int & B)
```

Возвращает результат MakeVectorRegisterInt с аргументами  A.V[0] >= B.V[0] ? 0xFFFFFFFF : 0, A.V[1] >= B.V[1] ? 0xFFFFFFFF : 0, A.V[2] >= B.V[2] ? 0xFFFFFFFF : 0, A.V[3] >= B.V[3] ? 0xFFFFFFFF : 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2392–2399

```
2394 Возвращает MakeVectorRegisterInt( A.V[0] >= B.V[0] ? 0xFFFFFFFF : 0, A.V[1] >= B.V[1] ? 0xFFFFFFFF : 0, A.V[2] >= B.V[2] ? 0xFFFFFFFF : 0, A.V[3] >= B.V[3] ? 0xFFFFFFFF : 0)
```

<a id="sym-1221281"></a>

## VectorIntCompareLE

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2401 · function

```
VectorRegister4Int VectorIntCompareLE(const VectorRegister4Int & A,const VectorRegister4Int & B)
```

Возвращает результат MakeVectorRegisterInt с аргументами  A.V[0] <= B.V[0] ? 0xFFFFFFFF : 0, A.V[1] <= B.V[1] ? 0xFFFFFFFF : 0, A.V[2] <= B.V[2] ? 0xFFFFFFFF : 0, A.V[3] <= B.V[3] ? 0xFFFFFFFF : 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2401–2408

```
2403 Возвращает MakeVectorRegisterInt( A.V[0] <= B.V[0] ? 0xFFFFFFFF : 0, A.V[1] <= B.V[1] ? 0xFFFFFFFF : 0, A.V[2] <= B.V[2] ? 0xFFFFFFFF : 0, A.V[3] <= B.V[3] ? 0xFFFFFFFF : 0)
```

<a id="sym-1221282"></a>

## VectorIntSelect

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2411 · function

```
VectorRegister4Int VectorIntSelect(const VectorRegister4Int & Mask,const VectorRegister4Int & Vec1,const VectorRegister4Int & Vec2)
```

AST · строки 2411–2414

```
2413 Возвращает VectorIntXor(Vec2, VectorIntAnd(Mask, VectorIntXor(Vec1, Vec2)))
```

<a id="sym-1221283"></a>

## VectorIntAdd

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2417 · function

```
VectorRegister4Int VectorIntAdd(const VectorRegister4Int & A,const VectorRegister4Int & B)
```

Возвращает результат MakeVectorRegisterInt с аргументами  A.V[0] + B.V[0], A.V[1] + B.V[1], A.V[2] + B.V[2], A.V[3] + B.V[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2417–2424

```
2419 Возвращает MakeVectorRegisterInt( A.V[0] + B.V[0], A.V[1] + B.V[1], A.V[2] + B.V[2], A.V[3] + B.V[3])
```

<a id="sym-1221284"></a>

## VectorIntSubtract

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2426 · function

```
VectorRegister4Int VectorIntSubtract(const VectorRegister4Int & A,const VectorRegister4Int & B)
```

Возвращает результат MakeVectorRegisterInt с аргументами  A.V[0] - B.V[0], A.V[1] - B.V[1], A.V[2] - B.V[2], A.V[3] - B.V[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2426–2433

```
2428 Возвращает MakeVectorRegisterInt( A.V[0] - B.V[0], A.V[1] - B.V[1], A.V[2] - B.V[2], A.V[3] - B.V[3])
```

<a id="sym-1221285"></a>

## VectorIntMultiply

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2435 · function

```
VectorRegister4Int VectorIntMultiply(const VectorRegister4Int & A,const VectorRegister4Int & B)
```

Возвращает результат MakeVectorRegisterInt с аргументами  A.V[0] * B.V[0], A.V[1] * B.V[1], A.V[2] * B.V[2], A.V[3] * B.V[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2435–2442

```
2437 Возвращает MakeVectorRegisterInt( A.V[0] * B.V[0], A.V[1] * B.V[1], A.V[2] * B.V[2], A.V[3] * B.V[3])
```

<a id="sym-1221286"></a>

## VectorIntNegate

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2444 · function

```
VectorRegister4Int VectorIntNegate(const VectorRegister4Int & A)
```

Возвращает результат MakeVectorRegisterInt с аргументами  -A.V[0], -A.V[1], -A.V[2], -A.V[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2444–2451

```
2446 Возвращает MakeVectorRegisterInt( -A.V[0], -A.V[1], -A.V[2], -A.V[3])
```

<a id="sym-1221287"></a>

## VectorIntMin

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2453 · function

```
VectorRegister4Int VectorIntMin(const VectorRegister4Int & A,const VectorRegister4Int & B)
```

AST · строки 2453–2460

```
2455 Возвращает MakeVectorRegisterInt( FMath::Min(A.V[0] , B.V[0]), FMath::Min(A.V[1] , B.V[1]), FMath::Min(A.V[2] , B.V[2]), FMath::Min(A.V[3] , B.V[3]))
```

<a id="sym-1221288"></a>

## VectorIntMax

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2462 · function

```
VectorRegister4Int VectorIntMax(const VectorRegister4Int & A,const VectorRegister4Int & B)
```

AST · строки 2462–2469

```
2464 Возвращает MakeVectorRegisterInt( FMath::Max(A.V[0], B.V[0]), FMath::Max(A.V[1], B.V[1]), FMath::Max(A.V[2], B.V[2]), FMath::Max(A.V[3], B.V[3]))
```

<a id="sym-1221289"></a>

## VectorIntAbs

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2471 · function

```
VectorRegister4Int VectorIntAbs(const VectorRegister4Int & A)
```

AST · строки 2471–2478

```
2473 Возвращает MakeVectorRegisterInt( FMath::Abs(A.V[0]), FMath::Abs(A.V[1]), FMath::Abs(A.V[2]), FMath::Abs(A.V[3]))
```

<a id="sym-1221290"></a>

## VectorIntToFloat

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2482 · function

```
VectorRegister4Float VectorIntToFloat(const VectorRegister4Int & A)
```

AST · строки 2482–2489

```
2484 Возвращает MakeVectorRegisterFloat( (float)A.V[0], (float)A.V[1], (float)A.V[2], (float)A.V[3])
```

<a id="sym-1221291"></a>

## VectorFloatToInt

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2491 · function

```
VectorRegister4Int VectorFloatToInt(const VectorRegister4Float & A)
```

AST · строки 2491–2498

```
2493 Возвращает MakeVectorRegisterInt( (int32)A.V[0], (int32)A.V[1], (int32)A.V[2], (int32)A.V[3])
```

<a id="sym-1221292"></a>

## VectorFloatToInt

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2501 · function

```
VectorRegister4Int VectorFloatToInt(const VectorRegister4Double & A)
```

AST · строки 2501–2508

```
2503 Возвращает MakeVectorRegisterInt( (int32)A.V[0], (int32)A.V[1], (int32)A.V[2], (int32)A.V[3])
```

<a id="sym-1221293"></a>

## VectorDoubleToInt

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2510 · function

```
VectorRegister4Int VectorDoubleToInt(const VectorRegister4Double & A)
```

Возвращает результат VectorFloatToInt с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2510–2513

```
2512 Возвращает VectorFloatToInt(A)
```

<a id="sym-1221294"></a>

## VectorShuffleByte4

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2515 · function

```
VectorRegister4Int VectorShuffleByte4(const VectorRegister4Int & Vec,const VectorRegister4Int & Mask)
```

AST · строки 2515–2536

```
2517 Объявляет — const int8* VecPtr = (const int8*)&Vec;
2518 Объявляет — const uint8* MaskPtr = (const uint8*)&Mask;
2520 Объявляет — VectorRegister4Int OutVec;
2521 Объявляет — int8* OutPtr = (int8*)&OutVec;
2523 Объявляет — constexpr uint32 NumBytes = sizeof(VectorRegister4Int);
2527 Объявляет — constexpr uint32 ZeroFill = NumBytes;
2529 Цикл — for (uint32 Index = 0; Index < NumBytes; ++Index)
2531   Объявляет — uint32 M = MaskPtr[Index];
2532   Записывает в OutPtr[Index] значение (M < ZeroFill) ? VecPtr[M] : 0
2535 Возвращает OutVec
```

<a id="sym-1221295"></a>

## VectorIntStore

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2546 · function

```
void VectorIntStore(const VectorRegister4Int & A,const void * Ptr)
```

AST · строки 2546–2553

```
2548 Объявляет — int32* IntPtr = (int32*)Ptr;
2549 Записывает в IntPtr[0] значение A.V[0]
2550 Записывает в IntPtr[1] значение A.V[1]
2551 Записывает в IntPtr[2] значение A.V[2]
2552 Записывает в IntPtr[3] значение A.V[3]
```

<a id="sym-1221296"></a>

## VectorIntLoad

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2562 · function

```
VectorRegister4Int VectorIntLoad(const void * Ptr)
```

AST · строки 2562–2570

```
2564 Объявляет — int32* IntPtr = (int32*)Ptr;
2565 Возвращает MakeVectorRegisterInt( IntPtr[0], IntPtr[1], IntPtr[2], IntPtr[3])
```

<a id="sym-1221297"></a>

## VectorIntStoreAligned

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2578 · function

```
void VectorIntStoreAligned(const VectorRegister4Int & A,const void * Ptr)
```

AST · строки 2578–2585

```
2580 Объявляет — int32* IntPtr = (int32*)Ptr;
2581 Записывает в IntPtr[0] значение A.V[0]
2582 Записывает в IntPtr[1] значение A.V[1]
2583 Записывает в IntPtr[2] значение A.V[2]
2584 Записывает в IntPtr[3] значение A.V[3]
```

<a id="sym-1221298"></a>

## VectorIntLoadAligned

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2593 · function

```
VectorRegister4Int VectorIntLoadAligned(const void * Ptr)
```

AST · строки 2593–2601

```
2595 Объявляет — int32* IntPtr = (int32*)Ptr;
2596 Возвращает MakeVectorRegisterInt( IntPtr[0], IntPtr[1], IntPtr[2], IntPtr[3])
```

<a id="sym-1221299"></a>

## VectorIntLoad1

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2609 · function

```
VectorRegister4Int VectorIntLoad1(const void * Ptr)
```

AST · строки 2609–2618

```
2611 Объявляет — int32 IntSplat = *(int32*)Ptr;
2613 Возвращает MakeVectorRegisterInt( IntSplat, IntSplat, IntSplat, IntSplat)
```

<a id="sym-1221300"></a>

## VectorInt64Load

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2627 · function

```
VectorRegister4Int VectorInt64Load(const void * Ptr)
```

AST · строки 2627–2633

```
2629 Объявляет — int64* IntPtr = (int64*)Ptr;
2630 Возвращает MakeVectorRegisterInt64( IntPtr[0], IntPtr[1])
```

<a id="sym-1221301"></a>

## VectorDoubleLoad

Source/Runtime/Core/Public/Math/UnrealMathFPU.h, строка 2642 · function

```
VectorRegister2Double VectorDoubleLoad(const void * Ptr)
```

AST · строки 2642–2648

```
2644 Объявляет — double* DoublePtr = (double*)Ptr;
2645 Возвращает MakeVectorRegister2Double( DoublePtr[0], DoublePtr[1])
```

<a id="sym-1221302"></a>

## VectorRegisterWrapper::VectorRegisterWrapper

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 42 · prototype

```
VectorRegisterWrapper::VectorRegisterWrapper()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1221303"></a>

## VectorRegisterWrapper::VectorRegisterWrapper

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 43 · function

```
VectorRegisterWrapper::VectorRegisterWrapper(T vec)
```

Границы Ctags · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1221304"></a>

## VectorRegisterWrapper::operator T&

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 45 · function

```
VectorRegisterWrapper::operator T&()
```

AST · строки 45–45

```
45 Возвращает m_vec
```

<a id="sym-1221305"></a>

## VectorRegisterWrapper::operator const T&

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 46 · function

```
VectorRegisterWrapper::operator const T&() const
```

AST · строки 46–46

```
46 Возвращает m_vec
```

<a id="sym-1221306"></a>

## VectorRegisterWrapper::operator []

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 48 · prototype

```
BASE_TYPE VectorRegisterWrapper::operator [](int Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1221307"></a>

## VectorRegisterWrapper::operator []

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 54 · function

```
float VectorRegisterWrapper::operator [](int Index) const
```

Возвращает результат индексирования m_vec.n128_f32 значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа m_vec.n128_f32.

AST · строки 54–57

```
56 Возвращает m_vec.n128_f32[Index]
```

<a id="sym-1221308"></a>

## VectorRegisterWrapper::operator []

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 60 · function

```
double VectorRegisterWrapper::operator [](int Index) const
```

Возвращает результат индексирования m_vec.n128_f64 значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа m_vec.n128_f64.

AST · строки 60–63

```
62 Возвращает m_vec.n128_f64[Index]
```

<a id="sym-1221309"></a>

## VectorRegisterWrapper::operator []

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 66 · function

```
int VectorRegisterWrapper::operator [](int Index) const
```

Возвращает результат индексирования m_vec.n128_i32 значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа m_vec.n128_i32.

AST · строки 66–69

```
68 Возвращает m_vec.n128_i32[Index]
```

<a id="sym-1221310"></a>

## VectorRegisterWrapper::operator []

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 72 · function

```
int64 VectorRegisterWrapper::operator [](int Index) const
```

Возвращает результат индексирования m_vec.n128_i64 значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа m_vec.n128_i64.

AST · строки 72–75

```
74 Возвращает m_vec.n128_i64[Index]
```

<a id="sym-1221311"></a>

## MakeVectorRegisterIntConstant

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 85 · function

```
VectorRegister4Int MakeVectorRegisterIntConstant(int32 X,int32 Y,int32 Z,int32 W)
```

AST · строки 85–93

```
87 Объявляет — int32x4_t Out = {};
88 Записывает в Out.n128_i32[0] значение X
89 Записывает в Out.n128_i32[1] значение Y
90 Записывает в Out.n128_i32[2] значение Z
91 Записывает в Out.n128_i32[3] значение W
92 Возвращает Out
```

<a id="sym-1221312"></a>

## MakeVectorRegisterFloatConstant

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 95 · function

```
VectorRegister4Float MakeVectorRegisterFloatConstant(float X,float Y,float Z,float W)
```

AST · строки 95–103

```
97 Объявляет — float32x4_t Out = {};
98 Записывает в Out.n128_f32[0] значение X
99 Записывает в Out.n128_f32[1] значение Y
100 Записывает в Out.n128_f32[2] значение Z
101 Записывает в Out.n128_f32[3] значение W
102 Возвращает Out
```

<a id="sym-1221313"></a>

## MakeVectorRegister2DoubleConstant

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 105 · function

```
VectorRegister2Double MakeVectorRegister2DoubleConstant(double X,double Y)
```

AST · строки 105–111

```
107 Объявляет — float64x2_t Out = {};
108 Записывает в Out.n128_f64[0] значение X
109 Записывает в Out.n128_f64[1] значение Y
110 Возвращает Out
```

<a id="sym-1221314"></a>

## MakeVectorRegisterIntConstant

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 122 · function

```
VectorRegister4Int MakeVectorRegisterIntConstant(int32 X,int32 Y,int32 Z,int32 W)
```

AST · строки 122–125

```
124 Возвращает VectorRegister4Int { X, Y, Z, W }
```

<a id="sym-1221315"></a>

## MakeVectorRegisterFloatConstant

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 127 · function

```
VectorRegister4Float MakeVectorRegisterFloatConstant(float X,float Y,float Z,float W)
```

AST · строки 127–130

```
129 Возвращает VectorRegister4Float { X, Y, Z, W }
```

<a id="sym-1221316"></a>

## MakeVectorRegister2DoubleConstant

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 132 · function

```
VectorRegister2Double MakeVectorRegister2DoubleConstant(double X,double Y)
```

AST · строки 132–135

```
134 Возвращает VectorRegister2Double { X, Y }
```

<a id="sym-1221317"></a>

## VectorRegister4Double::VectorRegister4Double

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 149 · prototype

```
VectorRegister4Double::VectorRegister4Double()
```

Явное объявление · строки 149–149

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1221318"></a>

## VectorRegister4Double::VectorRegister4Double

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 150 · function

```
VectorRegister4Double::VectorRegister4Double(VectorRegister2Double xy,VectorRegister2Double zw)
```

Границы Ctags · строки 150–150

```
150 Пустое тело функции.
```

<a id="sym-1221319"></a>

## VectorRegister4Double::VectorRegister4Double

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 151 · function

```
VectorRegister4Double::VectorRegister4Double(VectorRegister2Double xy,VectorRegister2Double zw,VectorRegisterConstInit)
```

Границы Ctags · строки 151–151

```
151 Пустое тело функции.
```

<a id="sym-1221320"></a>

## VectorRegister4Double::VectorRegister4Double

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 153 · function

```
VectorRegister4Double::VectorRegister4Double(VectorRegister4Float From)
```

AST · строки 153–157

```
155 Записывает в XY значение vcvt_f64_f32(*(float32x2_t*)&From)
156 Записывает в ZW значение vcvt_high_f64_f32(From)
```

<a id="sym-1221321"></a>

## VectorRegister4Double::VectorRegister4Double

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 159 · prototype

```
VectorRegister4Double::VectorRegister4Double(VectorRegister2Double From)
```

Явное объявление · строки 159–159

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1221322"></a>

## VectorRegister4Double::operator =

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 161 · function

```
VectorRegister4Double & VectorRegister4Double::operator =(VectorRegister4Float From)
```

Границы Ctags · строки 161–165

```
163 Записывает в *this значение VectorRegister4Double(From)
164 Возвращает *this
```

<a id="sym-1221323"></a>

## VectorLoadAligned

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 173 · prototype

```
VectorRegister4Float VectorLoadAligned(const float * Ptr)
```

[Разбор связанной реализации](symbols-1222.md#sym-1221372)

Комментарий исходника

```
Forward declarations
```

<a id="sym-1221324"></a>

## VectorLoadAligned

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 174 · prototype

```
VectorRegister4Double VectorLoadAligned(const double * Ptr)
```

[Разбор связанной реализации](symbols-1222.md#sym-1221373)

<a id="sym-1221325"></a>

## VectorStoreAligned

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 175 · prototype

```
void VectorStoreAligned(VectorRegister4Float Vec,float * Ptr)
```

[Разбор связанной реализации](symbols-1222.md#sym-1221381)

<a id="sym-1221326"></a>

## VectorStoreAligned

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 176 · prototype

```
void VectorStoreAligned(VectorRegister4Double Vec,double * Dst)
```

[Разбор связанной реализации](symbols-1222.md#sym-1221382)

<a id="sym-1221327"></a>

## AlignedFloat4::AlignedFloat4

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 184 · function

```
AlignedFloat4::AlignedFloat4(VectorRegister4Float Vec)
```

Передаёт управление VectorStoreAligned с аргументами Vec, V. Сам вызов записан как отдельная инструкция.

AST · строки 184–187

```
186 Вызывает VectorStoreAligned(Vec, V)
```

<a id="sym-1221328"></a>

## AlignedFloat4::operator []

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 189 · function

```
float AlignedFloat4::operator [](int32 Index) const
```

Возвращает результат индексирования V значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа V.

AST · строки 189–189

```
189 Возвращает V[Index]
```

<a id="sym-1221329"></a>

## AlignedFloat4::operator []

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 190 · function

```
float & AlignedFloat4::operator [](int32 Index)
```

Возвращает результат индексирования V значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа V.

Границы Ctags · строки 190–190

```
190 Возвращает V[Index]
```

<a id="sym-1221330"></a>

## AlignedFloat4::ToVectorRegister

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 192 · function

```
VectorRegister4Float AlignedFloat4::ToVectorRegister() const
```

Возвращает результат VectorLoadAligned с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает VectorLoadAligned(V)
```

<a id="sym-1221331"></a>

## AlignedDouble4::AlignedDouble4

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 204 · function

```
AlignedDouble4::AlignedDouble4(VectorRegister4Double Vec)
```

Передаёт управление VectorStoreAligned с аргументами Vec, V. Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает VectorStoreAligned(Vec, V)
```

<a id="sym-1221332"></a>

## AlignedDouble4::operator []

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 209 · function

```
double AlignedDouble4::operator [](int32 Index) const
```

Возвращает результат индексирования V значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа V.

AST · строки 209–209

```
209 Возвращает V[Index]
```

<a id="sym-1221333"></a>

## AlignedDouble4::operator []

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 210 · function

```
double & AlignedDouble4::operator [](int32 Index)
```

Возвращает результат индексирования V значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа V.

Границы Ctags · строки 210–210

```
210 Возвращает V[Index]
```

<a id="sym-1221334"></a>

## AlignedDouble4::ToVectorRegister

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 212 · function

```
VectorRegister4Double AlignedDouble4::ToVectorRegister() const
```

Возвращает результат VectorLoadAligned с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает VectorLoadAligned(V)
```

<a id="sym-1221335"></a>

## MakeVectorRegister

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 240 · function

```
VectorRegister4Float MakeVectorRegister(uint32 X,uint32 Y,uint32 Z,uint32 W)
```

AST с фрагментами · строки 240–251

```
242 Объявляет — union U { VectorRegister4Float V; uint32 F[4]; FORCEINLINE U() : V() {} } Tmp;
246 Записывает в Tmp.F[0] значение X
247 Записывает в Tmp.F[1] значение Y
248 Записывает в Tmp.F[2] значение Z
249 Записывает в Tmp.F[3] значение W
250 Возвращает Tmp.V
```

<a id="sym-1221336"></a>

## MakeVectorRegister::U::U

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 244 · function

```
MakeVectorRegister::U::U()
```

Границы Ctags · строки 244–244

```
244 Пустое тело функции.
```

<a id="sym-1221337"></a>

## MakeVectorRegisterFloat

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 253 · function

```
VectorRegister4Float MakeVectorRegisterFloat(uint32 X,uint32 Y,uint32 Z,uint32 W)
```

Возвращает результат MakeVectorRegister с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает MakeVectorRegister(X, Y, Z, W)
```

<a id="sym-1221338"></a>

## MakeVectorRegisterFloatMask

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 259 · function

```
VectorRegister4Float MakeVectorRegisterFloatMask(uint32 X,uint32 Y,uint32 Z,uint32 W)
```

Возвращает результат MakeVectorRegisterFloat с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает MakeVectorRegisterFloat(X, Y, Z, W)
```

<a id="sym-1221339"></a>

## MakeVectorRegister

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 274 · function

```
VectorRegister4Float MakeVectorRegister(float X,float Y,float Z,float W)
```

AST с фрагментами · строки 274–285

```
276 Объявляет — union U { VectorRegister4Float V; float F[4]; FORCEINLINE U() : V() {} } Tmp;
280 Записывает в Tmp.F[0] значение X
281 Записывает в Tmp.F[1] значение Y
282 Записывает в Tmp.F[2] значение Z
283 Записывает в Tmp.F[3] значение W
284 Возвращает Tmp.V
```

<a id="sym-1221340"></a>

## MakeVectorRegister::U::U

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 278 · function

```
MakeVectorRegister::U::U()
```

Границы Ctags · строки 278–278

```
278 Пустое тело функции.
```

<a id="sym-1221341"></a>

## MakeVectorRegisterFloat

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 287 · function

```
VectorRegister4Float MakeVectorRegisterFloat(float X,float Y,float Z,float W)
```

Возвращает результат MakeVectorRegister с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–290

```
289 Возвращает MakeVectorRegister(X, Y, Z, W)
```

<a id="sym-1221342"></a>

## MakeVectorRegister

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 301 · function

```
VectorRegister4Double MakeVectorRegister(double X,double Y,double Z,double W)
```

AST с фрагментами · строки 301–313

```
303 Объявляет — union U { VectorRegister4Double V; double D[4]; FORCEINLINE U() : V() {} } Tmp;
308 Записывает в Tmp.D[0] значение X
309 Записывает в Tmp.D[1] значение Y
310 Записывает в Tmp.D[2] значение Z
311 Записывает в Tmp.D[3] значение W
312 Возвращает Tmp.V
```

<a id="sym-1221343"></a>

## MakeVectorRegister::U::U

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 306 · function

```
MakeVectorRegister::U::U()
```

Границы Ctags · строки 306–306

```
306 Пустое тело функции.
```

<a id="sym-1221344"></a>

## MakeVectorRegisterDouble

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 315 · function

```
VectorRegister4Double MakeVectorRegisterDouble(double X,double Y,double Z,double W)
```

Возвращает результат MakeVectorRegister с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–318

```
317 Возвращает MakeVectorRegister(X, Y, Z, W)
```

<a id="sym-1221345"></a>

## MakeVectorRegisterDouble

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 320 · function

```
VectorRegister4Double MakeVectorRegisterDouble(VectorRegister2Double XY,VectorRegister2Double ZW)
```

Возвращает результат VectorRegister4Double с аргументами XY, ZW. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает VectorRegister4Double(XY, ZW)
```

<a id="sym-1221346"></a>

## MakeVectorRegisterDouble

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 325 · function

```
VectorRegister4Double MakeVectorRegisterDouble(uint64 X,uint64 Y,uint64 Z,uint64 W)
```

AST с фрагментами · строки 325–337

```
327 Объявляет — union U { VectorRegister4Double V; uint64_t D[4]; FORCEINLINE U() : V() {} } Tmp;
332 Записывает в Tmp.D[0] значение X
333 Записывает в Tmp.D[1] значение Y
334 Записывает в Tmp.D[2] значение Z
335 Записывает в Tmp.D[3] значение W
336 Возвращает Tmp.V
```

<a id="sym-1221347"></a>

## MakeVectorRegisterDouble::U::U

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 330 · function

```
MakeVectorRegisterDouble::U::U()
```

Границы Ctags · строки 330–330

```
330 Пустое тело функции.
```

<a id="sym-1221348"></a>

## MakeVectorRegisterDoubleMask

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 340 · function

```
VectorRegister4Double MakeVectorRegisterDoubleMask(uint64 X,uint64 Y,uint64 Z,uint64 W)
```

Возвращает результат MakeVectorRegisterDouble с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–343

```
342 Возвращает MakeVectorRegisterDouble(X, Y, Z, W)
```

<a id="sym-1221349"></a>

## MakeVectorRegister2Double

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 345 · function

```
VectorRegister2Double MakeVectorRegister2Double(double X,double Y)
```

AST с фрагментами · строки 345–355

```
347 Объявляет — union U { VectorRegister2Double V; double D[2]; FORCEINLINE U() : V() {} } Tmp;
352 Записывает в Tmp.D[0] значение X
353 Записывает в Tmp.D[1] значение Y
354 Возвращает Tmp.V
```

<a id="sym-1221350"></a>

## MakeVectorRegister2Double::U::U

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 350 · function

```
MakeVectorRegister2Double::U::U()
```

Границы Ctags · строки 350–350

```
350 Пустое тело функции.
```

<a id="sym-1221351"></a>

## MakeVectorRegister2Double

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 357 · function

```
VectorRegister2Double MakeVectorRegister2Double(uint64 X,uint64 Y)
```

AST с фрагментами · строки 357–367

```
359 Объявляет — union U { VectorRegister2Double V; uint64_t D[2]; FORCEINLINE U() : V() {} } Tmp;
364 Записывает в Tmp.D[0] значение X
365 Записывает в Tmp.D[1] значение Y
366 Возвращает Tmp.V
```

<a id="sym-1221352"></a>

## MakeVectorRegister2Double::U::U

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 362 · function

```
MakeVectorRegister2Double::U::U()
```

Границы Ctags · строки 362–362

```
362 Пустое тело функции.
```

<a id="sym-1221353"></a>

## MakeVectorRegisterInt

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 378 · function

```
VectorRegister4Int MakeVectorRegisterInt(int32 X,int32 Y,int32 Z,int32 W)
```

AST с фрагментами · строки 378–389

```
380 Объявляет — union U { VectorRegister4Int V; int32 I[4]; FORCEINLINE U() : V() {} } Tmp;
384 Записывает в Tmp.I[0] значение X
385 Записывает в Tmp.I[1] значение Y
386 Записывает в Tmp.I[2] значение Z
387 Записывает в Tmp.I[3] значение W
388 Возвращает Tmp.V
```

<a id="sym-1221354"></a>

## MakeVectorRegisterInt::U::U

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 382 · function

```
MakeVectorRegisterInt::U::U()
```

Границы Ctags · строки 382–382

```
382 Пустое тело функции.
```

<a id="sym-1221355"></a>

## MakeVectorRegisterInt64

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 391 · function

```
VectorRegister4Int MakeVectorRegisterInt64(int64 X,int64 Y)
```

AST с фрагментами · строки 391–401

```
393 Объявляет — union U { VectorRegister4Int V; int64 I[2]; FORCEINLINE U() : V() {} } Tmp;
398 Записывает в Tmp.I[0] значение X
399 Записывает в Tmp.I[1] значение Y
400 Возвращает Tmp.V
```

<a id="sym-1221356"></a>

## MakeVectorRegisterInt64::U::U

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 396 · function

```
MakeVectorRegisterInt64::U::U()
```

Границы Ctags · строки 396–396

```
396 Пустое тело функции.
```

<a id="sym-1221357"></a>

## MakeVectorRegisterDouble

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 404 · function

```
VectorRegister4Double MakeVectorRegisterDouble(VectorRegister4Float From)
```

Возвращает результат VectorRegister4Double с аргументами From. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–407

```
406 Возвращает VectorRegister4Double(From)
```

<a id="sym-1221358"></a>

## MakeVectorRegisterFloatFromDouble

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 410 · function

```
VectorRegister4Float MakeVectorRegisterFloatFromDouble(VectorRegister4Double Vec)
```

AST · строки 410–413

```
412 Возвращает vcombine_f32(vcvt_f32_f64(Vec.XY), vcvt_f32_f64(Vec.ZW))
```

<a id="sym-1221359"></a>

## VectorZeroFloat

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 442 · function

```
VectorRegister4Float VectorZeroFloat()
```

Возвращает результат vdupq_n_f32 с аргументами  0.0f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–445

```
444 Возвращает vdupq_n_f32( 0.0f )
```

<a id="sym-1221360"></a>

## VectorZeroDouble

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 447 · function

```
VectorRegister4Double VectorZeroDouble()
```

AST · строки 447–451

```
449 Объявляет — VectorRegister2Double Zero = vdupq_n_f64(0.0);
450 Возвращает VectorRegister4Double(Zero, Zero)
```

<a id="sym-1221361"></a>

## VectorOneFloat

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 459 · function

```
VectorRegister4Float VectorOneFloat()
```

Возвращает результат vdupq_n_f32 с аргументами  1.0f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–462

```
461 Возвращает vdupq_n_f32( 1.0f )
```

<a id="sym-1221362"></a>

## VectorOneDouble

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 464 · function

```
VectorRegister4Double VectorOneDouble()
```

AST · строки 464–470

```
466 Объявляет — VectorRegister4Double Result;
467 Записывает в Result.XY значение vdupq_n_f64(1.0f)
468 Записывает в Result.ZW значение Result.XY
469 Возвращает Result
```

<a id="sym-1221363"></a>

## VectorLoad

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 478 · function

```
VectorRegister4Float VectorLoad(const float * Ptr)
```

AST · строки 478–481

```
480 Возвращает vld1q_f32( (float32_t*)Ptr )
```

<a id="sym-1221364"></a>

## VectorLoad

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 483 · function

```
VectorRegister4Double VectorLoad(const double * Ptr)
```

AST · строки 483–488

```
485 Объявляет — float64x2x2_t Vec = vld1q_f64_x2(Ptr);
486 Объявляет — VectorRegister4Double Result = *(VectorRegister4Double*)&Vec;
487 Возвращает Result
```

<a id="sym-1221365"></a>

## VectorLoad16

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 496 · function

```
VectorRegister4x4Float VectorLoad16(const float * Ptr)
```

Возвращает результат vld1q_f32_x4 с аргументами Ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 496–499

```
498 Возвращает vld1q_f32_x4(Ptr)
```

<a id="sym-1221366"></a>

## VectorLoadFloat2

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 507 · function

```
VectorRegister4Float VectorLoadFloat2(const float * Ptr)
```

Возвращает результат MakeVectorRegister с аргументами Ptr[0], Ptr[1], Ptr[0], Ptr[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 507–510

```
509 Возвращает MakeVectorRegister(Ptr[0], Ptr[1], Ptr[0], Ptr[1])
```

<a id="sym-1221367"></a>

## VectorLoadFloat3

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 518 · function

```
VectorRegister4Double VectorLoadFloat3(const double * Ptr)
```

AST · строки 518–524

```
520 Объявляет — VectorRegister4Double Result;
521 Записывает в Result.XY значение vld1q_f64(Ptr)
522 Записывает в Result.ZW значение vcombine_f64(vld1_f64(&Ptr[2]), vdup_n_f64(0.0))
523 Возвращает Result
```

<a id="sym-1221368"></a>

## VectorLoadFloat3_W1

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 532 · function

```
VectorRegister4Double VectorLoadFloat3_W1(const double * Ptr)
```

AST · строки 532–538

```
534 Объявляет — VectorRegister4Double Result;
535 Записывает в Result.XY значение vld1q_f64(Ptr)
536 Записывает в Result.ZW значение vcombine_f64(vld1_f64(&Ptr[2]), vdup_n_f64(1.0))
537 Возвращает Result
```

<a id="sym-1221369"></a>

## VectorSetComponentImpl

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 544 · function

```
VectorRegister4Float VectorSetComponentImpl(VectorRegister4Float Vec,float Scalar)
```

Возвращает результат vsetq_lane_f32 с аргументами Scalar, Vec, ElementIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 544–547

```
546 Возвращает vsetq_lane_f32(Scalar, Vec, ElementIndex)
```

<a id="sym-1221370"></a>

## VectorSetComponentImpl

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 550 · function

```
VectorRegister2Double VectorSetComponentImpl(VectorRegister2Double Vec,double Scalar)
```

Возвращает результат vsetq_lane_f64 с аргументами Scalar, Vec, ElementIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 550–553

```
552 Возвращает vsetq_lane_f64(Scalar, Vec, ElementIndex)
```

<a id="sym-1221371"></a>

## VectorSetComponentImpl

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 556 · function

```
VectorRegister4Double VectorSetComponentImpl(VectorRegister4Double Vec,double Scalar)
```

AST · строки 556–570

```
558 Объявляет — VectorRegister4Double Result;
559 Если (ElementIndex > 1)
561   Записывает в Result.XY значение Vec.XY
562   Записывает в Result.ZW значение VectorSetComponentImpl<ElementIndex - 2>(Vec.ZW, Scalar)
564 Иначе
566   Записывает в Result.XY значение VectorSetComponentImpl<ElementIndex>(Vec.XY, Scalar)
567   Записывает в Result.ZW значение Vec.ZW
569 Возвращает Result
```

<a id="sym-1221372"></a>

## VectorLoadAligned

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 581 · function

```
VectorRegister4Float VectorLoadAligned(const float * Ptr)
```

Возвращает результат VectorLoad с аргументами Ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 581–584

```
583 Возвращает VectorLoad(Ptr)
```

<a id="sym-1221373"></a>

## VectorLoadAligned

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 586 · function

```
VectorRegister4Double VectorLoadAligned(const double * Ptr)
```

Возвращает результат VectorLoad с аргументами Ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 586–589

```
588 Возвращает VectorLoad(Ptr)
```

<a id="sym-1221374"></a>

## VectorLoadFloat1

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 597 · function

```
VectorRegister4Float VectorLoadFloat1(const float * Ptr)
```

Возвращает результат vdupq_n_f32 с аргументами Ptr[0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 597–600

```
599 Возвращает vdupq_n_f32(Ptr[0])
```

<a id="sym-1221375"></a>

## VectorLoadDouble1

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 602 · function

```
VectorRegister4Double VectorLoadDouble1(const double * Ptr)
```

AST · строки 602–608

```
604 Объявляет — VectorRegister4Double Result;
605 Записывает в Result.XY значение vdupq_n_f64(Ptr[0])
606 Записывает в Result.ZW значение Result.XY
607 Возвращает Result
```

<a id="sym-1221376"></a>

## VectorLoad64Bits

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 610 · function

```
VectorRegister4i VectorLoad64Bits(const void * Ptr)
```

AST · строки 610–613

```
612 Возвращает vcombine_s64(vld1_s64((const int64_t *)Ptr), vdup_n_s64(0))
```

<a id="sym-1221377"></a>

## VectorLoadTwoPairsFloat

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 623 · function

```
VectorRegister4Float VectorLoadTwoPairsFloat(const float * Ptr1,const float * Ptr2)
```

AST · строки 623–628

```
625 Объявляет — float32x2_t Lo = vld1_f32(Ptr1);
626 Объявляет — float32x2_t Hi = vld1_f32(Ptr2);
627 Возвращает vcombine_f32(Lo, Hi)
```

<a id="sym-1221378"></a>

## VectorLoadTwoPairsFloat

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 630 · function

```
VectorRegister4Double VectorLoadTwoPairsFloat(const double * Ptr1,const double * Ptr2)
```

AST · строки 630–636

```
632 Объявляет — VectorRegister4Double Res;
633 Записывает в Res.XY значение vld1q_f64(Ptr1)
634 Записывает в Res.ZW значение vld1q_f64(Ptr2)
635 Возвращает Res
```

<a id="sym-1221379"></a>

## VectorSetFloat1

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 644 · function

```
VectorRegister4Float VectorSetFloat1(float X)
```

Возвращает результат vdupq_n_f32 с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 644–647

```
646 Возвращает vdupq_n_f32(X)
```

<a id="sym-1221380"></a>

## VectorSetFloat1

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 649 · function

```
VectorRegister4Double VectorSetFloat1(double X)
```

AST · строки 649–655

```
651 Объявляет — VectorRegister4Double Result;
652 Записывает в Result.XY значение vdupq_n_f64(X)
653 Записывает в Result.ZW значение Result.XY
654 Возвращает Result
```

<a id="sym-1221381"></a>

## VectorStoreAligned

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 663 · function

```
void VectorStoreAligned(VectorRegister4Float Vec,float * Ptr)
```

Передаёт управление vst1q_f32 с аргументами Ptr, Vec. Сам вызов записан как отдельная инструкция.

AST · строки 663–666

```
665 Вызывает vst1q_f32(Ptr, Vec)
```

<a id="sym-1221382"></a>

## VectorStoreAligned

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 668 · function

```
void VectorStoreAligned(VectorRegister4Double Vec,double * Ptr)
```

AST · строки 668–671

```
670 Вызывает vst1q_f64_x2(Ptr, *(float64x2x2_t*)&Vec)
```

<a id="sym-1221383"></a>

## VectorStoreAligned

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 674 · function

```
void VectorStoreAligned(VectorRegister4Float Vec,FFloat16 * Ptr)
```

AST · строки 674–681

```
676 Объявляет — AlignedFloat4 Floats(Vec);
677 Цикл — for (int i = 0; i < 4; ++i)
679   Записывает в Ptr[i] значение Floats[i]
```

<a id="sym-1221384"></a>

## VectorStore

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 697 · function

```
void VectorStore(VectorRegister4Float Vec,float * Ptr)
```

Передаёт управление vst1q_f32 с аргументами Ptr, Vec. Сам вызов записан как отдельная инструкция.

AST · строки 697–700

```
699 Вызывает vst1q_f32(Ptr, Vec)
```

<a id="sym-1221385"></a>

## VectorStore

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 702 · function

```
void VectorStore(VectorRegister4Double Vec,double * Ptr)
```

AST · строки 702–705

```
704 Вызывает vst1q_f64_x2(Ptr, *(float64x2x2_t*)&Vec)
```

<a id="sym-1221386"></a>

## VectorStore16

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 713 · function

```
void VectorStore16(VectorRegister4x4Float Vec,float * Ptr)
```

Передаёт управление vst1q_f32_x4 с аргументами Ptr, Vec. Сам вызов записан как отдельная инструкция.

AST · строки 713–716

```
715 Вызывает vst1q_f32_x4(Ptr, Vec)
```

<a id="sym-1221387"></a>

## VectorStoreFloat3

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 724 · function

```
void VectorStoreFloat3(VectorRegister4Float Vec,float * Ptr)
```

AST · строки 724–728

```
726 Вызывает vst1_f32(Ptr, *(float32x2_t*)&Vec)
727 Вызывает vst1q_lane_f32(((float32_t*)Ptr) + 2, Vec, 2)
```

<a id="sym-1221388"></a>

## VectorStoreFloat3

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 736 · function

```
void VectorStoreFloat3(VectorRegister4Double Vec,double * Ptr)
```

AST · строки 736–740

```
738 Вызывает vst1q_f64(Ptr, Vec.XY)
739 Вызывает vst1q_lane_f64(((float64_t*)Ptr) + 2, Vec.ZW, 0)
```

<a id="sym-1221389"></a>

## VectorStoreFloat1

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 749 · function

```
void VectorStoreFloat1(VectorRegister4Float Vec,float * Ptr)
```

Передаёт управление vst1q_lane_f32 с аргументами  Ptr, Vec, 0 . Сам вызов записан как отдельная инструкция.

AST · строки 749–752

```
751 Вызывает vst1q_lane_f32( Ptr, Vec, 0 )
```

<a id="sym-1221390"></a>

## VectorStoreFloat1

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 754 · function

```
void VectorStoreFloat1(VectorRegister4Double Vec,double * Ptr)
```

Передаёт управление vst1q_lane_f64 с аргументами Ptr, Vec.XY, 0. Сам вызов записан как отдельная инструкция.

AST · строки 754–757

```
756 Вызывает vst1q_lane_f64(Ptr, Vec.XY, 0)
```

<a id="sym-1221391"></a>

## VectorReplicateImpl

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 768 · function

```
VectorRegister4Float VectorReplicateImpl(VectorRegister4Float Vec)
```

AST · строки 768–771

```
770 Возвращает vdupq_n_f32(vgetq_lane_f32(Vec, ElementIndex))
```

<a id="sym-1221392"></a>

## VectorReplicateImpl

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 774 · function

```
VectorRegister2Double VectorReplicateImpl(VectorRegister2Double Vec)
```

AST · строки 774–777

```
776 Возвращает vdupq_n_f64(vgetq_lane_f64(Vec, ElementIndex))
```

<a id="sym-1221393"></a>

## VectorReplicateImpl

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 780 · function

```
VectorRegister4Double VectorReplicateImpl(VectorRegister4Double Vec)
```

AST · строки 780–794

```
782 Объявляет — VectorRegister4Double Result;
783 Если (ElementIndex <= 1)
785   Записывает в Result.XY значение VectorReplicateImpl<ElementIndex>(Vec.XY)
786   Записывает в Result.ZW значение Result.XY
788 Иначе
790   Записывает в Result.ZW значение VectorReplicateImpl<ElementIndex - 2>(Vec.ZW)
791   Записывает в Result.XY значение Result.ZW
793 Возвращает Result
```

<a id="sym-1221394"></a>

## VectorAbs

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 805 · function

```
VectorRegister4Float VectorAbs(VectorRegister4Float Vec)
```

Возвращает результат vabsq_f32 с аргументами  Vec . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 805–808

```
807 Возвращает vabsq_f32( Vec )
```

<a id="sym-1221395"></a>

## VectorAbs

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 810 · function

```
VectorRegister4Double VectorAbs(VectorRegister4Double Vec)
```

AST · строки 810–816

```
812 Объявляет — VectorRegister4Double Result;
813 Записывает в Result.XY значение vabsq_f64(Vec.XY)
814 Записывает в Result.ZW значение vabsq_f64(Vec.ZW)
815 Возвращает Result
```

<a id="sym-1221396"></a>

## VectorNegate

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 824 · function

```
VectorRegister4Float VectorNegate(VectorRegister4Float Vec)
```

Возвращает результат vnegq_f32 с аргументами  Vec . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 824–827

```
826 Возвращает vnegq_f32( Vec )
```

<a id="sym-1221397"></a>

## VectorNegate

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 829 · function

```
VectorRegister4Double VectorNegate(VectorRegister4Double Vec)
```

AST · строки 829–835

```
831 Объявляет — VectorRegister4Double Result;
832 Записывает в Result.XY значение vnegq_f64(Vec.XY)
833 Записывает в Result.ZW значение vnegq_f64(Vec.ZW)
834 Возвращает Result
```

<a id="sym-1221398"></a>

## VectorAdd

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 844 · function

```
VectorRegister4Float VectorAdd(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

Возвращает результат vaddq_f32 с аргументами  Vec1, Vec2 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 844–847

```
846 Возвращает vaddq_f32( Vec1, Vec2 )
```

<a id="sym-1221399"></a>

## VectorAdd

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 849 · function

```
VectorRegister4Double VectorAdd(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 849–855

```
851 Объявляет — VectorRegister4Double Result;
852 Записывает в Result.XY значение vaddq_f64(Vec1.XY, Vec2.XY)
853 Записывает в Result.ZW значение vaddq_f64(Vec1.ZW, Vec2.ZW)
854 Возвращает Result
```

<a id="sym-1221400"></a>

## VectorSubtract

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 865 · function

```
VectorRegister4Float VectorSubtract(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

Возвращает результат vsubq_f32 с аргументами  Vec1, Vec2 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 865–868

```
867 Возвращает vsubq_f32( Vec1, Vec2 )
```

<a id="sym-1221401"></a>

## VectorSubtract

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 870 · function

```
VectorRegister4Double VectorSubtract(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 870–876

```
872 Объявляет — VectorRegister4Double Res;
873 Записывает в Res.XY значение vsubq_f64(Vec1.XY, Vec2.XY)
874 Записывает в Res.ZW значение vsubq_f64(Vec1.ZW, Vec2.ZW)
875 Возвращает Res
```

<a id="sym-1221402"></a>

## VectorMultiply

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 886 · function

```
VectorRegister4Float VectorMultiply(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

Возвращает результат vmulq_f32 с аргументами  Vec1, Vec2 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 886–889

```
888 Возвращает vmulq_f32( Vec1, Vec2 )
```

<a id="sym-1221403"></a>

## VectorMultiply

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 891 · function

```
VectorRegister2Double VectorMultiply(VectorRegister2Double Vec1,VectorRegister2Double Vec2)
```

Возвращает результат vmulq_f64 с аргументами Vec1, Vec2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 891–894

```
893 Возвращает vmulq_f64(Vec1, Vec2)
```

<a id="sym-1221404"></a>

## VectorMultiply

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 896 · function

```
VectorRegister4Double VectorMultiply(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 896–902

```
898 Объявляет — VectorRegister4Double Result;
899 Записывает в Result.XY значение vmulq_f64(Vec1.XY, Vec2.XY)
900 Записывает в Result.ZW значение vmulq_f64(Vec1.ZW, Vec2.ZW)
901 Возвращает Result
```

<a id="sym-1221405"></a>

## VectorDivide

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 912 · function

```
VectorRegister4Float VectorDivide(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

Возвращает результат vdivq_f32 с аргументами Vec1, Vec2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 912–915

```
914 Возвращает vdivq_f32(Vec1, Vec2)
```

<a id="sym-1221406"></a>

## VectorDivide

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 917 · function

```
VectorRegister4Double VectorDivide(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 917–923

```
919 Объявляет — VectorRegister4Double Res;
920 Записывает в Res.XY значение vdivq_f64(Vec1.XY, Vec2.XY)
921 Записывает в Res.ZW значение vdivq_f64(Vec1.ZW, Vec2.ZW)
922 Возвращает Res
```

<a id="sym-1221407"></a>

## VectorMultiplyAdd

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 934 · function

```
VectorRegister4Float VectorMultiplyAdd(VectorRegister4Float Vec1,VectorRegister4Float Vec2,VectorRegister4Float Acc)
```

Возвращает результат vfmaq_f32 с аргументами Acc, Vec1, Vec2 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 934–937

```
936 Возвращает vfmaq_f32(Acc, Vec1, Vec2 )
```

<a id="sym-1221408"></a>

## VectorMultiplyAdd

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 939 · function

```
VectorRegister4Double VectorMultiplyAdd(VectorRegister4Double Vec1,VectorRegister4Double Vec2,VectorRegister4Double Acc)
```

AST · строки 939–945

```
941 Объявляет — VectorRegister4Double Result;
942 Записывает в Result.XY значение vfmaq_f64(Acc.XY, Vec1.XY, Vec2.XY)
943 Записывает в Result.ZW значение vfmaq_f64(Acc.ZW, Vec1.ZW, Vec2.ZW)
944 Возвращает Result
```

<a id="sym-1221409"></a>

## VectorNegateMultiplyAdd

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 955 · function

```
VectorRegister4Float VectorNegateMultiplyAdd(VectorRegister4Float Vec1,VectorRegister4Float Vec2,VectorRegister4Float Sub)
```

Возвращает результат vfmsq_f32 с аргументами Sub, Vec1, Vec2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 955–958

```
957 Возвращает vfmsq_f32(Sub, Vec1, Vec2)
```

<a id="sym-1221410"></a>

## VectorNegateMultiplyAdd

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 960 · function

```
VectorRegister4Double VectorNegateMultiplyAdd(VectorRegister4Double Vec1,VectorRegister4Double Vec2,VectorRegister4Double Sub)
```

AST · строки 960–966

```
962 Объявляет — VectorRegister4Double Result;
963 Записывает в Result.XY значение vfmsq_f64(Sub.XY, Vec1.XY, Vec2.XY)
964 Записывает в Result.ZW значение vfmsq_f64(Sub.ZW, Vec1.ZW, Vec2.ZW)
965 Возвращает Result
```

<a id="sym-1221411"></a>

## VectorDot3

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 977 · function

```
VectorRegister4Float VectorDot3(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

AST · строки 977–984

```
979 Объявляет — VectorRegister4Float Temp = VectorMultiply( Vec1, Vec2 );
980 Записывает в Temp значение vsetq_lane_f32( 0.0f, Temp, 3 )
981 Объявляет — float32x2_t sum = vpadd_f32( vget_low_f32( Temp ), vget_high_f32( Temp ) );
982 Записывает в sum значение vpadd_f32( sum, sum )
983 Возвращает vdupq_lane_f32( sum, 0 )
```

<a id="sym-1221412"></a>

## VectorDot3

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 986 · function

```
VectorRegister4Double VectorDot3(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 986–996

```
988 Объявляет — VectorRegister2Double A, B;
989 Записывает в A значение vmulq_f64(Vec1.XY, Vec2.XY)
990 Записывает в B значение vfmaq_f64(A, Vec1.ZW, Vec2.ZW)
991 Объявляет — float64x1_t Sum = vadd_f64(vget_low_f64(B), vget_high_f64(A));
992 Объявляет — VectorRegister4Double Temp;
993 Записывает в Temp.XY значение vdupq_lane_f64(Sum, 0)
994 Записывает в Temp.ZW значение Temp.XY
995 Возвращает Temp
```

<a id="sym-1221413"></a>

## VectorDot3Scalar

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 998 · function

```
float VectorDot3Scalar(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

AST · строки 998–1001

```
1000 Возвращает vgetq_lane_f32(VectorDot3(Vec1, Vec2), 0)
```

<a id="sym-1221414"></a>

## VectorDot3Scalar

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1003 · function

```
double VectorDot3Scalar(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1003–1010

```
1005 Объявляет — VectorRegister2Double A, B;
1006 Записывает в A значение vmulq_f64(Vec1.XY, Vec2.XY)
1007 Записывает в B значение vfmaq_f64(A, Vec1.ZW, Vec2.ZW)
1008 Объявляет — float64x1_t Sum = vadd_f64(vget_low_f64(B), vget_high_f64(A));
1009 Возвращает *(double*)&Sum
```

<a id="sym-1221415"></a>

## VectorDot4

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1022 · function

```
VectorRegister4Float VectorDot4(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

AST · строки 1022–1028

```
1024 Объявляет — VectorRegister4Float Temp = VectorMultiply(Vec1, Vec2);
1025 Объявляет — float32x2_t sum = vpadd_f32(vget_low_f32(Temp), vget_high_f32(Temp));
1026 Записывает в sum значение vpadd_f32(sum, sum)
1027 Возвращает vdupq_lane_f32(sum, 0)
```

<a id="sym-1221416"></a>

## VectorDot4

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1030 · function

```
VectorRegister4Double VectorDot4(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1030–1040

```
1032 Объявляет — VectorRegister2Double A, B;
1033 Записывает в A значение vmulq_f64(Vec1.XY, Vec2.XY)
1034 Записывает в B значение vfmaq_f64(A, Vec1.ZW, Vec2.ZW)
1035 Записывает в A значение vextq_f64(B, B, 1)
1036 Объявляет — VectorRegister4Double Temp;
1037 Записывает в Temp.XY значение vaddq_f64(A, B)
1038 Записывает в Temp.ZW значение Temp.XY
1039 Возвращает Temp
```

<a id="sym-1221417"></a>

## VectorCompareEQ

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1050 · function

```
VectorRegister4Float VectorCompareEQ(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

AST · строки 1050–1053

```
1052 Возвращает (VectorRegister4Float)vceqq_f32( Vec1, Vec2 )
```

<a id="sym-1221418"></a>

## VectorCompareEQ

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1055 · function

```
VectorRegister4Double VectorCompareEQ(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1055–1061

```
1057 Объявляет — VectorRegister4Double Result;
1058 Записывает в Result.XY значение (VectorRegister2Double)vceqq_f64(Vec1.XY, Vec2.XY)
1059 Записывает в Result.ZW значение (VectorRegister2Double)vceqq_f64(Vec1.ZW, Vec2.ZW)
1060 Возвращает Result
```

<a id="sym-1221419"></a>

## VectorCompareNE

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1073 · function

```
VectorRegister4Float VectorCompareNE(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

AST · строки 1073–1076

```
1075 Возвращает (VectorRegister4Float)vmvnq_u32( vceqq_f32( Vec1, Vec2 ) )
```

<a id="sym-1221420"></a>

## VectorCompareNE

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1078 · function

```
VectorRegister4Double VectorCompareNE(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1078–1084

```
1080 Объявляет — VectorRegister4Double Result;
1081 Записывает в Result.XY значение (VectorRegister2Double)vmvnq_u32(vceqq_f64(Vec1.XY, Vec2.XY))
1082 Записывает в Result.ZW значение (VectorRegister2Double)vmvnq_u32(vceqq_f64(Vec1.ZW, Vec2.ZW))
1083 Возвращает Result
```

<a id="sym-1221421"></a>

## VectorCompareGT

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1094 · function

```
VectorRegister4Float VectorCompareGT(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

AST · строки 1094–1097

```
1096 Возвращает (VectorRegister4Float)vcgtq_f32( Vec1, Vec2 )
```

<a id="sym-1221422"></a>

## VectorCompareGT

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1099 · function

```
VectorRegister4Double VectorCompareGT(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1099–1105

```
1101 Объявляет — VectorRegister4Double Result;
1102 Записывает в Result.XY значение (VectorRegister2Double)vcgtq_f64(Vec1.XY, Vec2.XY)
1103 Записывает в Result.ZW значение (VectorRegister2Double)vcgtq_f64(Vec1.ZW, Vec2.ZW)
1104 Возвращает Result
```

<a id="sym-1221423"></a>

## VectorCompareGE

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1115 · function

```
VectorRegister4Float VectorCompareGE(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

AST · строки 1115–1118

```
1117 Возвращает (VectorRegister4Float)vcgeq_f32( Vec1, Vec2 )
```

<a id="sym-1221424"></a>

## VectorCompareGE

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1120 · function

```
VectorRegister4Double VectorCompareGE(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1120–1126

```
1122 Объявляет — VectorRegister4Double Result;
1123 Записывает в Result.XY значение (VectorRegister2Double)vcgeq_f64(Vec1.XY, Vec2.XY)
1124 Записывает в Result.ZW значение (VectorRegister2Double)vcgeq_f64(Vec1.ZW, Vec2.ZW)
1125 Возвращает Result
```

<a id="sym-1221425"></a>

## VectorCompareLT

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1135 · function

```
VectorRegister4Float VectorCompareLT(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

AST · строки 1135–1138

```
1137 Возвращает (VectorRegister4Float)vcltq_f32(Vec1, Vec2)
```

<a id="sym-1221426"></a>

## VectorCompareLT

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1140 · function

```
VectorRegister4Double VectorCompareLT(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1140–1146

```
1142 Объявляет — VectorRegister4Double Res;
1143 Записывает в Res.XY значение (VectorRegister2Double)vcltq_f64(Vec1.XY, Vec2.XY)
1144 Записывает в Res.ZW значение (VectorRegister2Double)vcltq_f64(Vec1.ZW, Vec2.ZW)
1145 Возвращает Res
```

<a id="sym-1221427"></a>

## VectorCompareLE

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1155 · function

```
VectorRegister4Float VectorCompareLE(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

AST · строки 1155–1158

```
1157 Возвращает (VectorRegister4Float)vcleq_f32(Vec1, Vec2)
```

<a id="sym-1221428"></a>

## VectorCompareLE

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1160 · function

```
VectorRegister4Double VectorCompareLE(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1160–1166

```
1162 Объявляет — VectorRegister4Double Res;
1163 Записывает в Res.XY значение (VectorRegister2Double)vcleq_f64(Vec1.XY, Vec2.XY)
1164 Записывает в Res.ZW значение (VectorRegister2Double)vcleq_f64(Vec1.ZW, Vec2.ZW)
1165 Возвращает Res
```

<a id="sym-1221429"></a>

## VectorSelect

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1178 · function

```
VectorRegister4Float VectorSelect(VectorRegister4Float Mask,VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

AST · строки 1178–1181

```
1180 Возвращает vbslq_f32((VectorRegister4Int)Mask, Vec1, Vec2)
```

<a id="sym-1221430"></a>

## VectorSelect

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1183 · function

```
VectorRegister4Double VectorSelect(VectorRegister4Double Mask,VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1183–1189

```
1185 Объявляет — VectorRegister4Double Result;
1186 Записывает в Result.XY значение vbslq_f64((VectorRegister2Int64)Mask.XY, Vec1.XY, Vec2.XY)
1187 Записывает в Result.ZW значение vbslq_f64((VectorRegister2Int64)Mask.ZW, Vec1.ZW, Vec2.ZW)
1188 Возвращает Result
```

<a id="sym-1221431"></a>

## VectorBitwiseOr

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1198 · function

```
VectorRegister4Float VectorBitwiseOr(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

AST · строки 1198–1201

```
1200 Возвращает (VectorRegister4Float)vorrq_u32( (VectorRegister4Int)Vec1, (VectorRegister4Int)Vec2 )
```

<a id="sym-1221432"></a>

## VectorBitwiseOr

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1203 · function

```
VectorRegister4Double VectorBitwiseOr(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1203–1209

```
1205 Объявляет — VectorRegister4Double Result;
1206 Записывает в Result.XY значение (VectorRegister2Double)vorrq_u64((VectorRegister2Int64)Vec1.XY, (VectorRegister2Int64)Vec2.XY)
1207 Записывает в Result.ZW значение (VectorRegister2Double)vorrq_u64((VectorRegister2Int64)Vec1.ZW, (VectorRegister2Int64)Vec2.ZW)
1208 Возвращает Result
```

<a id="sym-1221433"></a>

## VectorBitwiseAnd

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1218 · function

```
VectorRegister4Float VectorBitwiseAnd(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

AST · строки 1218–1221

```
1220 Возвращает (VectorRegister4Float)vandq_u32( (VectorRegister4Int)Vec1, (VectorRegister4Int)Vec2 )
```

<a id="sym-1221434"></a>

## VectorBitwiseAnd

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1223 · function

```
VectorRegister4Double VectorBitwiseAnd(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1223–1229

```
1225 Объявляет — VectorRegister4Double Result;
1226 Записывает в Result.XY значение (VectorRegister2Double)vandq_u64((VectorRegister2Int64)Vec1.XY, (VectorRegister2Int64)Vec2.XY)
1227 Записывает в Result.ZW значение (VectorRegister2Double)vandq_u64((VectorRegister2Int64)Vec1.ZW, (VectorRegister2Int64)Vec2.ZW)
1228 Возвращает Result
```

<a id="sym-1221435"></a>

## VectorBitwiseXor

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1238 · function

```
VectorRegister4Float VectorBitwiseXor(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

AST · строки 1238–1241

```
1240 Возвращает (VectorRegister4Float)veorq_u32( (VectorRegister4Int)Vec1, (VectorRegister4Int)Vec2 )
```

<a id="sym-1221436"></a>

## VectorBitwiseXor

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1243 · function

```
VectorRegister4Double VectorBitwiseXor(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1243–1249

```
1245 Объявляет — VectorRegister4Double Result;
1246 Записывает в Result.XY значение (VectorRegister2Double)veorq_u64((VectorRegister2Int64)Vec1.XY, (VectorRegister2Int64)Vec2.XY)
1247 Записывает в Result.ZW значение (VectorRegister2Double)veorq_u64((VectorRegister2Int64)Vec1.ZW, (VectorRegister2Int64)Vec2.ZW)
1248 Возвращает Result
```

<a id="sym-1221437"></a>

## VectorSwizzle

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1263 · function

```
VectorRegister4Float VectorSwizzle(VectorRegister4Float V,uint32 E0,uint32 E1,uint32 E2,uint32 E3)
```

AST · строки 1263–1292

```
1272 Вызывает check((E0 < 4) && (E1 < 4) && (E2 < 4) && (E3 < 4))
1273 Объявляет — static constexpr uint32_t ControlElement[4] = { 0x03020100, // XM_SWIZZLE_X 0x07060504, // XM_SWIZZLE_Y 0x0B0A0908, // XM_SWIZZLE_Z 0x0F0E0D0C, // XM_SWIZZLE_W };
1281 Объявляет — uint8x8x2_t tbl;
1282 Записывает в tbl.val[0] значение vget_low_f32(V)
1283 Записывает в tbl.val[1] значение vget_high_f32(V)
1285 Объявляет — uint32x2_t idx = vcreate_u32(static_cast<uint64>(ControlElement[E0]) | (static_cast<uint64>(ControlElement[E1]) << 32));
1286 Объявляет — const uint8x8_t rL = vtbl2_u8(tbl, idx);
1288 Записывает в idx значение vcreate_u32(static_cast<uint64>(ControlElement[E2]) | (static_cast<uint64>(ControlElement[E3]) << 32))
1289 Объявляет — const uint8x8_t rH = vtbl2_u8(tbl, idx);
1291 Возвращает vcombine_f32(rL, rH)
```

<a id="sym-1221438"></a>

## VectorSwizzle

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1294 · function

```
VectorRegister4Double VectorSwizzle(VectorRegister4Double V,uint32 E0,uint32 E1,uint32 E2,uint32 E3)
```

AST · строки 1294–1324

```
1303 Вызывает check((E0 < 4) && (E1 < 4) && (E2 < 4) && (E3 < 4))
1304 Объявляет — static constexpr uint64_t ControlElement[4] = { 0x0706050403020100ULL, // XM_SWIZZLE_X 0x0F0E0D0C0B0A0908ULL, // XM_SWIZZLE_Y 0x1716151413121110ULL, // XM_SWIZZLE_Z 0x1F1E1D1C1B1A1918ULL, // XM_SWIZZLE_W };
1312 Объявляет — uint8x16x2_t tbl;
1313 Записывает в tbl.val[0] значение V.XY
1314 Записывает в tbl.val[1] значение V.ZW
1316 Объявляет — VectorRegister4Double Result;
1317 Объявляет — uint32x4_t idx = vcombine_u64(vcreate_u64(ControlElement[E0]), vcreate_u64(ControlElement[E1]));
1318 Записывает в Result.XY значение vqtbl2q_u8(tbl, idx)
1320 Записывает в idx значение vcombine_u64(vcreate_u64(ControlElement[E2]), vcreate_u64(ControlElement[E3]))
1321 Записывает в Result.ZW значение vqtbl2q_u8(tbl, idx)
1323 Возвращает Result
```

<a id="sym-1221439"></a>

## VectorSwizzleImpl

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1327 · function

```
VectorRegister4Float VectorSwizzleImpl(VectorRegister4Float Vec)
```

Возвращает результат __builtin_shufflevector с аргументами Vec, Vec, X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1327–1330

```
1329 Возвращает __builtin_shufflevector(Vec, Vec, X, Y, Z, W)
```

<a id="sym-1221440"></a>

## VectorSwizzleImpl2

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1333 · function

```
VectorRegister2Double VectorSwizzleImpl2(VectorRegister4Double Vec)
```

AST · строки 1333–1357

```
1335 Если (X <= 1)
1337   Если (Y <= 1)
1339     Возвращает __builtin_shufflevector(Vec.XY, Vec.XY, X, Y)
1341   Иначе
1343     Возвращает __builtin_shufflevector(Vec.XY, Vec.ZW, X, Y)
1346 Иначе
1348   Если (Y <= 1)
1350     Возвращает __builtin_shufflevector(Vec.ZW, Vec.XY, X - 2, Y + 2)
1352   Иначе
1354     Возвращает __builtin_shufflevector(Vec.ZW, Vec.ZW, X - 2, Y)
```

<a id="sym-1221441"></a>

## VectorSwizzleImpl

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1360 · function

```
VectorRegister4Double VectorSwizzleImpl(VectorRegister4Double Vec)
```

AST · строки 1360–1366

```
1362 Объявляет — VectorRegister4Double Result;
1363 Записывает в Result.XY значение VectorSwizzleImpl2<X, Y>(Vec)
1364 Записывает в Result.ZW значение VectorSwizzleImpl2<Z, W>(Vec)
1365 Возвращает Result
```

<a id="sym-1221442"></a>

## VectorShuffle

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1384 · function

```
VectorRegister4Float VectorShuffle(VectorRegister4Float V1,VectorRegister4Float V2,uint32 PermuteX,uint32 PermuteY,uint32 PermuteZ,uint32 PermuteW)
```

AST · строки 1384–1421

```
1394 Вызывает check(PermuteX <= 3 && PermuteY <= 3 && PermuteZ <= 3 && PermuteW <= 3)
1396 Объявляет — static constexpr uint32 ControlElement[8] = { 0x03020100, // XM_PERMUTE_0X 0x07060504, // XM_PERMUTE_0Y 0x0B0A0908, // XM_PERMUTE_0Z 0x0F0E0D0C, // XM_PERMUTE_0W 0x13121110, // XM_PERMUTE_1X 0x17161514, // XM_PERMUTE_1Y 0x1B1A1918, // XM_PERMUTE_1Z 0x1F1E1D1C, // XM_PERMUTE_1W };
1408 Объявляет — uint8x8x4_t tbl;
1409 Записывает в tbl.val[0] значение vget_low_f32(V1)
1410 Записывает в tbl.val[1] значение vget_high_f32(V1)
1411 Записывает в tbl.val[2] значение vget_low_f32(V2)
1412 Записывает в tbl.val[3] значение vget_high_f32(V2)
1414 Объявляет — uint32x2_t idx = vcreate_u32(static_cast<uint64>(ControlElement[PermuteX]) | (static_cast<uint64>(ControlElement[PermuteY]) << 32));
1415 Объявляет — const uint8x8_t rL = vtbl4_u8(tbl, idx);
1417 Записывает в idx значение vcreate_u32(static_cast<uint64>(ControlElement[PermuteZ + 4]) | (static_cast<uint64>(ControlElement[PermuteW + 4]) << 32))
1418 Объявляет — const uint8x8_t rH = vtbl4_u8(tbl, idx);
1420 Возвращает vcombine_f32(rL, rH)
```

<a id="sym-1221443"></a>

## VectorShuffle

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1423 · function

```
VectorRegister4Double VectorShuffle(VectorRegister4Double V1,VectorRegister4Double V2,uint32 PermuteX,uint32 PermuteY,uint32 PermuteZ,uint32 PermuteW)
```

AST · строки 1423–1462

```
1433 Вызывает check(PermuteX <= 3 && PermuteY <= 3 && PermuteZ <= 3 && PermuteW <= 3)
1435 Объявляет — static constexpr uint64 ControlElement[8] = { 0x0706050403020100ULL, // XM_PERMUTE_0X 0x0F0E0D0C0B0A0908ULL, // XM_PERMUTE_0Y 0x1716151413121110ULL, // XM_PERMUTE_0Z 0x1F1E1D1C1B1A1918ULL, // XM_PERMUTE_0W 0x2726252423222120ULL, // XM_PERMUTE_1X 0x2F2E2D2C2B2A2928ULL, // XM_PERMUTE_1Y 0x3736353433323130ULL, // XM_PERMUTE_1Z 0x3F3E3D3C3B3A3938ULL, // XM_PERMUTE_1W };
1448 Объявляет — uint8x16x4_t tbl;
1449 Записывает в tbl.val[0] значение V1.XY
1450 Записывает в tbl.val[1] значение V1.ZW
1451 Записывает в tbl.val[2] значение V2.XY
1452 Записывает в tbl.val[3] значение V2.ZW
1454 Объявляет — VectorRegister4Double Result;
1455 Объявляет — uint32x4_t idx = vcombine_u64(vcreate_u64(ControlElement[PermuteX]), vcreate_u64(ControlElement[PermuteY]));
1456 Записывает в Result.XY значение vqtbl4q_u8(tbl, idx)
1458 Записывает в idx значение vcombine_u64(vcreate_u64(ControlElement[PermuteZ + 4]), vcreate_u64(ControlElement[PermuteW + 4]))
1459 Записывает в Result.ZW значение vqtbl4q_u8(tbl, idx)
1461 Возвращает Result
```

<a id="sym-1221444"></a>

## VectorShuffleImpl

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1466 · function

```
VectorRegister4Float VectorShuffleImpl(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

Возвращает результат __builtin_shufflevector с аргументами Vec1, Vec2, X, Y, Z + 4, W + 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1466–1469

```
1468 Возвращает __builtin_shufflevector(Vec1, Vec2, X, Y, Z + 4, W + 4)
```

<a id="sym-1221445"></a>

## VectorShuffleImpl

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1472 · function

```
VectorRegister4Double VectorShuffleImpl(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1472–1478

```
1474 Объявляет — VectorRegister4Double Result;
1475 Записывает в Result.XY значение VectorSwizzleImpl2<X, Y>(Vec1)
1476 Записывает в Result.ZW значение VectorSwizzleImpl2<Z, W>(Vec2)
1477 Возвращает Result
```

<a id="sym-1221446"></a>

## VectorMaskBits

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1489 · function

```
uint32 VectorMaskBits(VectorRegister4Float VecMask)
```

AST · строки 1489–1494

```
1491 Объявляет — int32x4_t Signs = vshrq_n_s32(vreinterpretq_s32_f32(VecMask), 31);
1492 Объявляет — int32x4_t Masked = vandq_s32(Signs, MakeVectorRegisterInt(0x1, 0x2, 0x4, 0x8));
1493 Возвращает uint32(vaddvq_s32(Masked))
```

<a id="sym-1221447"></a>

## VectorMaskBits

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1496 · function

```
uint32 VectorMaskBits(VectorRegister4Double VecMask)
```

AST · строки 1496–1503

```
1498 Объявляет — int64x2_t Signs0 = vshrq_n_s64(vreinterpretq_s64_f32(VecMask.XY), 63);
1499 Объявляет — int64x2_t Signs1 = vshrq_n_s64(vreinterpretq_s64_f32(VecMask.ZW), 63);
1500 Объявляет — int32x4_t Signs = vuzp1q_s32(Signs0, Signs1);
1501 Объявляет — int32x4_t Masked = vandq_s32(Signs, MakeVectorRegisterInt(0x1, 0x2, 0x4, 0x8));
1502 Возвращает uint32(vaddvq_s32(Masked))
```

<a id="sym-1221448"></a>

## VectorCombineHigh

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1512 · function

```
VectorRegister4Float VectorCombineHigh(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

AST · строки 1512–1515

```
1514 Возвращает vcombine_f32(vget_high_f32(Vec1), vget_high_f32(Vec2))
```

<a id="sym-1221449"></a>

## VectorCombineHigh

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1517 · function

```
VectorRegister4Double VectorCombineHigh(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1517–1523

```
1519 Объявляет — VectorRegister4Double Result;
1520 Записывает в Result.XY значение Vec1.ZW
1521 Записывает в Result.ZW значение Vec2.ZW
1522 Возвращает Result
```

<a id="sym-1221450"></a>

## VectorCombineLow

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1532 · function

```
VectorRegister4Float VectorCombineLow(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

AST · строки 1532–1535

```
1534 Возвращает vcombine_f32(vget_low_f32(Vec1), vget_low_f32(Vec2))
```

<a id="sym-1221451"></a>

## VectorCombineLow

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1537 · function

```
VectorRegister4Double VectorCombineLow(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1537–1543

```
1539 Объявляет — VectorRegister4Double Result;
1540 Записывает в Result.XY значение Vec1.XY
1541 Записывает в Result.ZW значение Vec2.XY
1542 Возвращает Result
```

<a id="sym-1221452"></a>

## VectorDeinterleave

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1554 · function

```
void VectorDeinterleave(VectorRegister4Float & RESTRICT OutEvens,VectorRegister4Float & RESTRICT OutOdds,VectorRegister4Float Lo,VectorRegister4Float Hi)
```

Границы Ctags · строки 1554–1559

```
1556 Объявляет — float32x4x2_t deinterleaved = vuzpq_f32(Lo, Hi);
1557 Записывает в OutEvens значение deinterleaved.val[0]
1558 Записывает в OutOdds значение deinterleaved.val[1]
```

<a id="sym-1221453"></a>

## VectorDeinterleave

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1561 · function

```
void VectorDeinterleave(VectorRegister4Double & RESTRICT OutEvens,VectorRegister4Double & RESTRICT OutOdds,VectorRegister4Double Lo,VectorRegister4Double Hi)
```

Границы Ctags · строки 1561–1565

```
1563 Записывает в OutEvens значение VectorShuffle(Lo, Hi, 0, 2, 0, 2)
1564 Записывает в OutOdds значение VectorShuffle(Lo, Hi, 1, 3, 1, 3)
```

<a id="sym-1221454"></a>

## VectorCross

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1574 · function

```
VectorRegister4Float VectorCross(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

AST · строки 1574–1580

```
1576 Объявляет — VectorRegister4Float C = VectorMultiply(Vec1, VectorSwizzle(Vec2, 1, 2, 0, 3));
1577 Записывает в C значение VectorNegateMultiplyAdd(VectorSwizzle(Vec1, 1, 2, 0, 3), Vec2, C)
1578 Записывает в C значение VectorSwizzle(C, 1, 2, 0, 3)
1579 Возвращает C
```

<a id="sym-1221455"></a>

## VectorCross

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1582 · function

```
VectorRegister4Double VectorCross(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1582–1588

```
1584 Объявляет — VectorRegister4Double C = VectorMultiply(Vec1, VectorSwizzle(Vec2, 1, 2, 0, 3));
1585 Записывает в C значение VectorNegateMultiplyAdd(VectorSwizzle(Vec1, 1, 2, 0, 3), Vec2, C)
1586 Записывает в C значение VectorSwizzle(C, 1, 2, 0, 3)
1587 Возвращает C
```

<a id="sym-1221456"></a>

## VectorPow

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1597 · function

```
VectorRegister4Float VectorPow(VectorRegister4Float Base,VectorRegister4Float Exponent)
```

AST с фрагментами · строки 1597–1607

```
1600 Объявляет — union U { VectorRegister4Float V; float F[4]; FORCEINLINE U() : V() {} } B, E;
1604 Записывает в B.V значение Base
1605 Записывает в E.V значение Exponent
1606 Возвращает MakeVectorRegister( powf(B.F[0], E.F[0]), powf(B.F[1], E.F[1]), powf(B.F[2], E.F[2]), powf(B.F[3], E.F[3]) )
```

<a id="sym-1221457"></a>

## VectorPow::U::U

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1602 · function

```
VectorPow::U::U()
```

Границы Ctags · строки 1602–1602

```
1602 Пустое тело функции.
```

<a id="sym-1221458"></a>

## VectorPow

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1609 · function

```
VectorRegister4Double VectorPow(VectorRegister4Double Base,VectorRegister4Double Exponent)
```

AST · строки 1609–1620

```
1612 Объявляет — AlignedDouble4 Values(Base);
1613 Объявляет — AlignedDouble4 Exponents(Exponent);
1615 Записывает в Values[0] значение FMath::Pow(Values[0], Exponents[0])
1616 Записывает в Values[1] значение FMath::Pow(Values[1], Exponents[1])
1617 Записывает в Values[2] значение FMath::Pow(Values[2], Exponents[2])
1618 Записывает в Values[3] значение FMath::Pow(Values[3], Exponents[3])
1619 Возвращает Values.ToVectorRegister()
```

<a id="sym-1221459"></a>

## VectorReciprocalEstimate

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1628 · function

```
VectorRegister4Float VectorReciprocalEstimate(VectorRegister4Float Vec)
```

Возвращает результат vrecpeq_f32 с аргументами Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1628–1631

```
1630 Возвращает vrecpeq_f32(Vec)
```

<a id="sym-1221460"></a>

## VectorReciprocalEstimate

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1633 · function

```
VectorRegister4Double VectorReciprocalEstimate(VectorRegister4Double Vec)
```

AST · строки 1633–1639

```
1635 Объявляет — VectorRegister4Double Result;
1636 Записывает в Result.XY значение vrecpeq_f64(Vec.XY)
1637 Записывает в Result.ZW значение vrecpeq_f64(Vec.ZW)
1638 Возвращает Result
```

<a id="sym-1221461"></a>

## VectorReciprocal

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1648 · function

```
VectorRegister4Float VectorReciprocal(VectorRegister4Float Vec)
```

AST · строки 1648–1665

```
1654 Объявляет — VectorRegister4Float Reciprocal = VectorReciprocalEstimate(Vec);
1657 Объявляет — VectorRegister4Float Squared = VectorMultiply(Reciprocal, Reciprocal);
1658 Объявляет — VectorRegister4Float Double = VectorAdd(Reciprocal, Reciprocal);
1659 Записывает в Reciprocal значение VectorNegateMultiplyAdd(Vec, Squared, Double)
1662 Записывает в Squared значение VectorMultiply(Reciprocal, Reciprocal)
1663 Записывает в Double значение VectorAdd(Reciprocal, Reciprocal)
1664 Возвращает VectorNegateMultiplyAdd(Vec, Squared, Double)
```

<a id="sym-1221462"></a>

## VectorReciprocal

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1667 · function

```
VectorRegister4Double VectorReciprocal(VectorRegister4Double Vec)
```

Возвращает результат VectorDivide с аргументами GlobalVectorConstants::DoubleOne, Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1667–1670

```
1669 Возвращает VectorDivide(GlobalVectorConstants::DoubleOne, Vec)
```

<a id="sym-1221463"></a>

## VectorSqrt

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1679 · function

```
VectorRegister4Float VectorSqrt(VectorRegister4Float Vec)
```

Возвращает результат vsqrtq_f32 с аргументами Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1679–1682

```
1681 Возвращает vsqrtq_f32(Vec)
```

<a id="sym-1221464"></a>

## VectorSqrt

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1684 · function

```
VectorRegister4Double VectorSqrt(VectorRegister4Double Vec)
```

AST · строки 1684–1690

```
1686 Объявляет — VectorRegister4Double Result;
1687 Записывает в Result.XY значение vsqrtq_f64(Vec.XY)
1688 Записывает в Result.ZW значение vsqrtq_f64(Vec.ZW)
1689 Возвращает Result
```

<a id="sym-1221465"></a>

## VectorReciprocalSqrtEstimate

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1698 · function

```
VectorRegister4Float VectorReciprocalSqrtEstimate(VectorRegister4Float Vec)
```

Возвращает результат vrsqrteq_f32 с аргументами Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1698–1701

```
1700 Возвращает vrsqrteq_f32(Vec)
```

<a id="sym-1221466"></a>

## VectorReciprocalSqrtEstimate

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1703 · function

```
VectorRegister4Double VectorReciprocalSqrtEstimate(VectorRegister4Double Vec)
```

AST · строки 1703–1709

```
1705 Объявляет — VectorRegister4Double Result;
1706 Записывает в Result.XY значение vrsqrteq_f64(Vec.XY)
1707 Записывает в Result.ZW значение vrsqrteq_f64(Vec.ZW)
1708 Возвращает Result
```

<a id="sym-1221467"></a>

## VectorReciprocalSqrt

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1717 · function

```
VectorRegister4Float VectorReciprocalSqrt(VectorRegister4Float Vec)
```

AST · строки 1717–1725

```
1720 Объявляет — VectorRegister4Float RecipSqrt = VectorReciprocalSqrtEstimate(Vec);
1723 Записывает в RecipSqrt значение VectorMultiply(vrsqrtsq_f32(Vec, VectorMultiply(RecipSqrt, RecipSqrt)), RecipSqrt)
1724 Возвращает VectorMultiply(vrsqrtsq_f32(Vec, VectorMultiply(RecipSqrt, RecipSqrt)), RecipSqrt)
```

<a id="sym-1221468"></a>

## VectorReciprocalSqrt

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1727 · function

```
VectorRegister4Double VectorReciprocalSqrt(VectorRegister4Double Vec)
```

AST · строки 1727–1741

```
1730 Объявляет — VectorRegister4Double RecipSqrt = VectorReciprocalSqrtEstimate(Vec);
1733 Объявляет — VectorRegister4Double Tmp;
1734 Записывает в Tmp.XY значение vrsqrtsq_f64(Vec.XY, VectorMultiply(RecipSqrt.XY, RecipSqrt.XY))
1735 Записывает в Tmp.ZW значение vrsqrtsq_f64(Vec.ZW, VectorMultiply(RecipSqrt.ZW, RecipSqrt.ZW))
1736 Записывает в RecipSqrt значение VectorMultiply(Tmp, RecipSqrt)
1738 Записывает в Tmp.XY значение vrsqrtsq_f64(Vec.XY, VectorMultiply(RecipSqrt.XY, RecipSqrt.XY))
1739 Записывает в Tmp.ZW значение vrsqrtsq_f64(Vec.ZW, VectorMultiply(RecipSqrt.ZW, RecipSqrt.ZW))
1740 Возвращает VectorMultiply(Tmp, RecipSqrt)
```

<a id="sym-1221469"></a>

## VectorReciprocalLen

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1749 · function

```
VectorRegister4Float VectorReciprocalLen(VectorRegister4Float Vector)
```

AST · строки 1749–1752

```
1751 Возвращает VectorReciprocalSqrt(VectorDot4(Vector, Vector))
```

<a id="sym-1221470"></a>

## VectorReciprocalLen

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1754 · function

```
VectorRegister4Double VectorReciprocalLen(VectorRegister4Double Vector)
```

AST · строки 1754–1757

```
1756 Возвращает VectorReciprocalSqrt(VectorDot4(Vector, Vector))
```

<a id="sym-1221471"></a>

## VectorReciprocalLenEstimate

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1765 · function

```
VectorRegister4Float VectorReciprocalLenEstimate(VectorRegister4Float Vector)
```

AST · строки 1765–1768

```
1767 Возвращает VectorReciprocalSqrtEstimate(VectorDot4(Vector, Vector))
```

<a id="sym-1221472"></a>

## VectorReciprocalLenEstimate

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1770 · function

```
VectorRegister4Double VectorReciprocalLenEstimate(VectorRegister4Double Vector)
```

AST · строки 1770–1773

```
1772 Возвращает VectorReciprocalSqrtEstimate(VectorDot4(Vector, Vector))
```

<a id="sym-1221473"></a>

## VectorSet_W0

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1782 · function

```
VectorRegister4Float VectorSet_W0(VectorRegister4Float Vec)
```

Возвращает результат VectorSetComponent с аргументами Vec, 3, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1782–1785

```
1784 Возвращает VectorSetComponent(Vec, 3, 0.0f)
```

<a id="sym-1221474"></a>

## VectorSet_W0

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1787 · function

```
VectorRegister4Double VectorSet_W0(VectorRegister4Double Vec)
```

Возвращает результат VectorSetComponent с аргументами Vec, 3, 0.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1787–1790

```
1789 Возвращает VectorSetComponent(Vec, 3, 0.0)
```

<a id="sym-1221475"></a>

## VectorSet_W1

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1799 · function

```
VectorRegister4Float VectorSet_W1(VectorRegister4Float Vec)
```

Возвращает результат VectorSetComponent с аргументами Vec, 3, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1799–1802

```
1801 Возвращает VectorSetComponent(Vec, 3, 1.0f)
```

<a id="sym-1221476"></a>

## VectorSet_W1

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1804 · function

```
VectorRegister4Double VectorSet_W1(VectorRegister4Double Vec)
```

Возвращает результат VectorSetComponent с аргументами Vec, 3, 1.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1804–1807

```
1806 Возвращает VectorSetComponent(Vec, 3, 1.0)
```

<a id="sym-1221477"></a>

## VectorGetComponentImpl

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1819 · function

```
float VectorGetComponentImpl(VectorRegister4Float Vec)
```

Возвращает результат vgetq_lane_f32 с аргументами Vec, ElementIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1819–1822

```
1821 Возвращает vgetq_lane_f32(Vec, ElementIndex)
```

<a id="sym-1221478"></a>

## VectorGetComponentImpl

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1825 · function

```
double VectorGetComponentImpl(VectorRegister2Double Vec)
```

Возвращает результат vgetq_lane_f64 с аргументами Vec, ElementIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1825–1828

```
1827 Возвращает vgetq_lane_f64(Vec, ElementIndex)
```

<a id="sym-1221479"></a>

## VectorGetComponentImpl

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1831 · function

```
double VectorGetComponentImpl(VectorRegister4Double Vec)
```

AST · строки 1831–1841

```
1833 Если (ElementIndex > 1)
1835   Возвращает VectorGetComponentImpl<ElementIndex - 2>(Vec.ZW)
1837 Иначе
1839   Возвращает VectorGetComponentImpl<ElementIndex>(Vec.XY)
```

<a id="sym-1221480"></a>

## VectorGetComponentDynamic

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1845 · function

```
float VectorGetComponentDynamic(VectorRegister4Float Vec,uint32 ElementIndex)
```

AST · строки 1845–1849

```
1847 Объявляет — AlignedFloat4 Floats(Vec);
1848 Возвращает Floats[ElementIndex]
```

<a id="sym-1221481"></a>

## VectorGetComponentDynamic

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1851 · function

```
double VectorGetComponentDynamic(VectorRegister4Double Vec,uint32 ElementIndex)
```

AST · строки 1851–1855

```
1853 Объявляет — AlignedDouble4 Doubles(Vec);
1854 Возвращает Doubles[ElementIndex]
```

<a id="sym-1221482"></a>

## VectorMatrixMultiply

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1864 · function

```
void VectorMatrixMultiply(FMatrix44f * Result,const FMatrix44f * Matrix1,const FMatrix44f * Matrix2)
```

AST · строки 1864–1895

```
1866 Объявляет — float32x4x4_t A = vld1q_f32_x4((const float*)Matrix1);
1867 Объявляет — float32x4x4_t B = vld1q_f32_x4((const float*)Matrix2);
1868 Объявляет — float32x4x4_t R;
1871 Записывает в R.val[0] значение vmulq_lane_f32(B.val[0], vget_low_f32(A.val[0]), 0)
1872 Записывает в R.val[0] значение vfmaq_lane_f32(R.val[0], B.val[1], vget_low_f32(A.val[0]), 1)
1873 Записывает в R.val[0] значение vfmaq_lane_f32(R.val[0], B.val[2], vget_high_f32(A.val[0]), 0)
1874 Записывает в R.val[0] значение vfmaq_lane_f32(R.val[0], B.val[3], vget_high_f32(A.val[0]), 1)
1877 Записывает в R.val[1] значение vmulq_lane_f32(B.val[0], vget_low_f32(A.val[1]), 0)
1878 Записывает в R.val[1] значение vfmaq_lane_f32(R.val[1], B.val[1], vget_low_f32(A.val[1]), 1)
1879 Записывает в R.val[1] значение vfmaq_lane_f32(R.val[1], B.val[2], vget_high_f32(A.val[1]), 0)
1880 Записывает в R.val[1] значение vfmaq_lane_f32(R.val[1], B.val[3], vget_high_f32(A.val[1]), 1)
1883 Записывает в R.val[2] значение vmulq_lane_f32(B.val[0], vget_low_f32(A.val[2]), 0)
1884 Записывает в R.val[2] значение vfmaq_lane_f32(R.val[2], B.val[1], vget_low_f32(A.val[2]), 1)
1885 Записывает в R.val[2] значение vfmaq_lane_f32(R.val[2], B.val[2], vget_high_f32(A.val[2]), 0)
1886 Записывает в R.val[2] значение vfmaq_lane_f32(R.val[2], B.val[3], vget_high_f32(A.val[2]), 1)
1889 Записывает в R.val[3] значение vmulq_lane_f32(B.val[0], vget_low_f32(A.val[3]), 0)
1890 Записывает в R.val[3] значение vfmaq_lane_f32(R.val[3], B.val[1], vget_low_f32(A.val[3]), 1)
1891 Записывает в R.val[3] значение vfmaq_lane_f32(R.val[3], B.val[2], vget_high_f32(A.val[3]), 0)
1892 Записывает в R.val[3] значение vfmaq_lane_f32(R.val[3], B.val[3], vget_high_f32(A.val[3]), 1)
1894 Вызывает vst1q_f32_x4((float*)Result, R)
```

<a id="sym-1221483"></a>

## VectorMatrixMultiply

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1897 · function

```
void VectorMatrixMultiply(FMatrix44d * Result,const FMatrix44d * Matrix1,const FMatrix44d * Matrix2)
```

AST · строки 1897–1954

```
1899 Объявляет — float64x2x4_t A = vld1q_f64_x4((const double*)Matrix1);
1900 Объявляет — float64x2x4_t B1 = vld1q_f64_x4((const double*)Matrix2);
1901 Объявляет — float64x2x4_t B2 = vld1q_f64_x4((const double*)Matrix2 + 8);
1902 Объявляет — float64_t* V = (float64_t*)&A;
1903 Объявляет — float64x2x4_t R;
1906 Записывает в R.val[0] значение vmulq_n_f64(B1.val[0], V[0])
1907 Записывает в R.val[0] значение vfmaq_n_f64(R.val[0], B1.val[2], V[1])
1908 Записывает в R.val[0] значение vfmaq_n_f64(R.val[0], B2.val[0], V[2])
1909 Записывает в R.val[0] значение vfmaq_n_f64(R.val[0], B2.val[2], V[3])
1911 Записывает в R.val[1] значение vmulq_n_f64(B1.val[1], V[0])
1912 Записывает в R.val[1] значение vfmaq_n_f64(R.val[1], B1.val[3], V[1])
1913 Записывает в R.val[1] значение vfmaq_n_f64(R.val[1], B2.val[1], V[2])
1914 Записывает в R.val[1] значение vfmaq_n_f64(R.val[1], B2.val[3], V[3])
1917 Записывает в R.val[2] значение vmulq_n_f64(B1.val[0], V[4])
1918 Записывает в R.val[2] значение vfmaq_n_f64(R.val[2], B1.val[2], V[5])
1919 Записывает в R.val[2] значение vfmaq_n_f64(R.val[2], B2.val[0], V[6])
1920 Записывает в R.val[2] значение vfmaq_n_f64(R.val[2], B2.val[2], V[7])
1922 Записывает в R.val[3] значение vmulq_n_f64(B1.val[1], V[4])
1923 Записывает в R.val[3] значение vfmaq_n_f64(R.val[3], B1.val[3], V[5])
1924 Записывает в R.val[3] значение vfmaq_n_f64(R.val[3], B2.val[1], V[6])
1925 Записывает в R.val[3] значение vfmaq_n_f64(R.val[3], B2.val[3], V[7])
1927 Вызывает vst1q_f64_x4((double*)Result, R)
1928 Записывает в A значение vld1q_f64_x4((const double*)Matrix1 + 8)
1929 Записывает в V значение (float64_t*)&A
1932 Записывает в R.val[0] значение vmulq_n_f64(B1.val[0], V[0])
1933 Записывает в R.val[0] значение vfmaq_n_f64(R.val[0], B1.val[2], V[1])
1934 Записывает в R.val[0] значение vfmaq_n_f64(R.val[0], B2.val[0], V[2])
1935 Записывает в R.val[0] значение vfmaq_n_f64(R.val[0], B2.val[2], V[3])
1937 Записывает в R.val[1] значение vmulq_n_f64(B1.val[1], V[0])
1938 Записывает в R.val[1] значение vfmaq_n_f64(R.val[1], B1.val[3], V[1])
1939 Записывает в R.val[1] значение vfmaq_n_f64(R.val[1], B2.val[1], V[2])
1940 Записывает в R.val[1] значение vfmaq_n_f64(R.val[1], B2.val[3], V[3])
1943 Записывает в R.val[2] значение vmulq_n_f64(B1.val[0], V[4])
1944 Записывает в R.val[2] значение vfmaq_n_f64(R.val[2], B1.val[2], V[5])
1945 Записывает в R.val[2] значение vfmaq_n_f64(R.val[2], B2.val[0], V[6])
1946 Записывает в R.val[2] значение vfmaq_n_f64(R.val[2], B2.val[2], V[7])
1948 Записывает в R.val[3] значение vmulq_n_f64(B1.val[1], V[4])
1949 Записывает в R.val[3] значение vfmaq_n_f64(R.val[3], B1.val[3], V[5])
1950 Записывает в R.val[3] значение vfmaq_n_f64(R.val[3], B2.val[1], V[6])
1951 Записывает в R.val[3] значение vfmaq_n_f64(R.val[3], B2.val[3], V[7])
1953 Вызывает vst1q_f64_x4((double*)Result + 8, R)
```

<a id="sym-1221484"></a>

## VectorMatrixInverse

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1964 · function

```
bool VectorMatrixInverse(FMatrix44d * DstMatrix,const FMatrix44d * SrcMatrix)
```

Возвращает результат FMath::MatrixInverse с аргументами DstMatrix,SrcMatrix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1964–1967

```
1966 Возвращает FMath::MatrixInverse(DstMatrix,SrcMatrix)
```

<a id="sym-1221485"></a>

## VectorMatrixInverse

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1968 · function

```
bool VectorMatrixInverse(FMatrix44f * DstMatrix,const FMatrix44f * SrcMatrix)
```

Возвращает результат FMath::MatrixInverse с аргументами DstMatrix,SrcMatrix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1968–1971

```
1970 Возвращает FMath::MatrixInverse(DstMatrix,SrcMatrix)
```

<a id="sym-1221486"></a>

## VectorTransformVector

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1980 · function

```
VectorRegister4Float VectorTransformVector(VectorRegister4Float VecP,const FMatrix44f * MatrixM)
```

AST · строки 1980–1991

```
1982 Объявляет — float32x4x4_t M = vld1q_f32_x4((const float*)MatrixM);
1983 Объявляет — VectorRegister4Float Result;
1985 Записывает в Result значение vmulq_n_f32(M.val[0], VecP[0])
1986 Записывает в Result значение vfmaq_n_f32(Result, M.val[1], VecP[1])
1987 Записывает в Result значение vfmaq_n_f32(Result, M.val[2], VecP[2])
1988 Записывает в Result значение vfmaq_n_f32(Result, M.val[3], VecP[3])
1990 Возвращает Result
```

<a id="sym-1221487"></a>

## VectorTransformVector

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 1993 · function

```
VectorRegister4Float VectorTransformVector(VectorRegister4Float VecP,const FMatrix44d * MatrixM)
```

AST · строки 1993–2011

```
1995 Объявляет — float64x2x4_t M1 = vld1q_f64_x4((const double*)MatrixM);
1996 Объявляет — float64x2x4_t M2 = vld1q_f64_x4(((const double*)MatrixM) + 8);
1997 Объявляет — VectorRegister4Double Result;
1998 Объявляет — VectorRegister4Double Vec(VecP);
2000 Записывает в Result.XY значение vmulq_n_f64(M1.val[0], Vec.XY[0])
2001 Записывает в Result.XY значение vfmaq_n_f64(Result.XY, M1.val[2], Vec.XY[1])
2002 Записывает в Result.XY значение vfmaq_n_f64(Result.XY, M2.val[0], Vec.ZW[0])
2003 Записывает в Result.XY значение vfmaq_n_f64(Result.XY, M2.val[2], Vec.ZW[1])
2005 Записывает в Result.ZW значение vmulq_n_f64(M1.val[1], Vec.XY[0])
2006 Записывает в Result.ZW значение vfmaq_n_f64(Result.ZW, M1.val[3], Vec.XY[1])
2007 Записывает в Result.ZW значение vfmaq_n_f64(Result.ZW, M2.val[1], Vec.ZW[0])
2008 Записывает в Result.ZW значение vfmaq_n_f64(Result.ZW, M2.val[3], Vec.ZW[1])
2010 Возвращает MakeVectorRegisterFloatFromDouble(Result)
```

<a id="sym-1221488"></a>

## VectorTransformVector

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2013 · function

```
VectorRegister4Double VectorTransformVector(VectorRegister4Double VecP,const FMatrix44d * MatrixM)
```

AST · строки 2013–2031

```
2015 Объявляет — float64x2x4_t M1 = vld1q_f64_x4((const double*)MatrixM);
2016 Объявляет — float64x2x4_t M2 = vld1q_f64_x4(((const double*)MatrixM) + 8);
2017 Объявляет — VectorRegister4Double Result;
2020 Записывает в Result.XY значение vmulq_n_f64(M1.val[0], VecP.XY[0])
2021 Записывает в Result.XY значение vfmaq_n_f64(Result.XY, M1.val[2], VecP.XY[1])
2022 Записывает в Result.XY значение vfmaq_n_f64(Result.XY, M2.val[0], VecP.ZW[0])
2023 Записывает в Result.XY значение vfmaq_n_f64(Result.XY, M2.val[2], VecP.ZW[1])
2025 Записывает в Result.ZW значение vmulq_n_f64(M1.val[1], VecP.XY[0])
2026 Записывает в Result.ZW значение vfmaq_n_f64(Result.ZW, M1.val[3], VecP.XY[1])
2027 Записывает в Result.ZW значение vfmaq_n_f64(Result.ZW, M2.val[1], VecP.ZW[0])
2028 Записывает в Result.ZW значение vfmaq_n_f64(Result.ZW, M2.val[3], VecP.ZW[1])
2030 Возвращает Result
```

<a id="sym-1221489"></a>

## VectorMin

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2040 · function

```
VectorRegister4Float VectorMin(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

Возвращает результат vminq_f32 с аргументами  Vec1, Vec2 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2040–2043

```
2042 Возвращает vminq_f32( Vec1, Vec2 )
```

<a id="sym-1221490"></a>

## VectorMin

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2045 · function

```
VectorRegister4Double VectorMin(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 2045–2051

```
2047 Объявляет — VectorRegister4Double Result;
2048 Записывает в Result.XY значение vminq_f64(Vec1.XY, Vec2.XY)
2049 Записывает в Result.ZW значение vminq_f64(Vec1.ZW, Vec2.ZW)
2050 Возвращает Result
```

<a id="sym-1221491"></a>

## VectorMax

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2060 · function

```
VectorRegister4Float VectorMax(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

Возвращает результат vmaxq_f32 с аргументами  Vec1, Vec2 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2060–2063

```
2062 Возвращает vmaxq_f32( Vec1, Vec2 )
```

<a id="sym-1221492"></a>

## VectorMax

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2065 · function

```
VectorRegister4Double VectorMax(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 2065–2071

```
2067 Объявляет — VectorRegister4Double Result;
2068 Записывает в Result.XY значение vmaxq_f64(Vec1.XY, Vec2.XY)
2069 Записывает в Result.ZW значение vmaxq_f64(Vec1.ZW, Vec2.ZW)
2070 Возвращает Result
```

<a id="sym-1221493"></a>

## VectorMergeVecXYZ_VecW

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2080 · function

```
VectorRegister4Float VectorMergeVecXYZ_VecW(VectorRegister4Float VecXYZ,VectorRegister4Float VecW)
```

AST · строки 2080–2083

```
2082 Возвращает vsetq_lane_f32(vgetq_lane_f32(VecW, 3), VecXYZ, 3)
```

<a id="sym-1221494"></a>

## VectorMergeVecXYZ_VecW

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2085 · function

```
VectorRegister4Double VectorMergeVecXYZ_VecW(VectorRegister4Double VecXYZ,VectorRegister4Double VecW)
```

AST · строки 2085–2091

```
2087 Объявляет — VectorRegister4Double Res;
2088 Записывает в Res.XY значение VecXYZ.XY
2089 Записывает в Res.ZW значение vsetq_lane_f64(vgetq_lane_f64(VecW.ZW, 1), VecXYZ.ZW, 1)
2090 Возвращает Res
```

<a id="sym-1221495"></a>

## VectorLoadByte4

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2099 · function

```
VectorRegister4Float VectorLoadByte4(const void * Ptr)
```

AST · строки 2099–2105

```
2101 Объявляет — uint8x8_t AsUInt8 = vreinterpret_u8_u32(vld1_dup_u32((const uint32*)Ptr));
2102 Объявляет — uint16x8_t AsUInt16 = vmovl_u8(AsUInt8);
2103 Объявляет — uint32x4_t AsUInt32 = vmovl_u16(vget_low_u16(AsUInt16));
2104 Возвращает vcvtq_f32_u32(AsUInt32)
```

<a id="sym-1221496"></a>

## VectorLoadSignedByte4

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2113 · function

```
VectorRegister4Float VectorLoadSignedByte4(const void * Ptr)
```

AST · строки 2113–2119

```
2115 Объявляет — int8x8_t AsInt8 = vreinterpret_s8_u32(vld1_dup_u32((const uint32*)Ptr));
2116 Объявляет — int16x8_t AsInt16 = vmovl_s8(AsInt8);
2117 Объявляет — int32x4_t AsInt32 = vmovl_s16(vget_low_u16(AsInt16));
2118 Возвращает vcvtq_f32_s32(AsInt32)
```

<a id="sym-1221497"></a>

## VectorLoadByte4Reverse

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2127 · function

```
VectorRegister4Float VectorLoadByte4Reverse(const uint8 * Ptr)
```

AST · строки 2127–2133

```
2129 Объявляет — uint8x8_t AsUInt8 = vrev32_u8(vreinterpret_u8_u32(vld1_dup_u32((const uint32*)Ptr)));
2130 Объявляет — uint16x8_t AsUInt16 = vmovl_u8(AsUInt8);
2131 Объявляет — uint32x4_t AsUInt32 = vmovl_u16(vget_low_u16(AsUInt16));
2132 Возвращает vcvtq_f32_u32(AsUInt32)
```

<a id="sym-1221498"></a>

## VectorStoreByte4

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2141 · function

```
void VectorStoreByte4(VectorRegister4Float Vec,void * Ptr)
```

AST · строки 2141–2147

```
2143 Объявляет — uint32x4_t AsUInt32 = vcvtq_u32_f32(Vec);
2144 Объявляет — uint16x4_t AsUInt16 = vqmovn_u32(AsUInt32);
2145 Объявляет — uint8x8_t AsUInt8 = vqmovn_u16(vcombine_u16(AsUInt16, vdup_n_u16(0)));
2146 Вызывает vst1_lane_u32((uint32_t*)Ptr, AsUInt8, 0)
```

<a id="sym-1221499"></a>

## VectorStoreSignedByte4

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2155 · function

```
void VectorStoreSignedByte4(VectorRegister4Float Vec,void * Ptr)
```

AST · строки 2155–2161

```
2157 Объявляет — int32x4_t AsInt32 = vcvtq_s32_f32(Vec);
2158 Объявляет — int16x4_t AsInt16 = vqmovn_s32(AsInt32);
2159 Объявляет — int8x8_t AsInt8 = vqmovn_s16(vcombine_s16(AsInt16, vdup_n_s16(0)));
2160 Вызывает vst1_lane_u32((uint32_t*)Ptr, AsInt8, 0)
```

<a id="sym-1221500"></a>

## VectorStoreHalf4

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2170 · function

```
void VectorStoreHalf4(VectorRegister4Float Vec,void * Ptr)
```

AST · строки 2170–2174

```
2172 Объявляет — float16x4_t f16x4 = vcvt_f16_f32(Vec);
2173 Вызывает vst1_u8((uint8_t*)Ptr, f16x4)
```

<a id="sym-1221501"></a>

## VectorLoadURGB10A2N

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2182 · function

```
VectorRegister4Float VectorLoadURGB10A2N(void * Ptr)
```

AST · строки 2182–2193

```
2184 Объявляет — alignas(16) float V[4];
2185 Объявляет — const uint32 E = *(uint32*)Ptr;
2186 Записывает в V[0] значение float((E >> 00) & 0x3FF)
2187 Записывает в V[1] значение float((E >> 10) & 0x3FF)
2188 Записывает в V[2] значение float((E >> 20) & 0x3FF)
2189 Записывает в V[3] значение float((E >> 30) & 0x3)
2191 Объявляет — VectorRegister4Float Div = MakeVectorRegister(1.0f / 1023.0f, 1.0f / 1023.0f, 1.0f / 1023.0f, 1.0f / 3.0f);
2192 Возвращает VectorMultiply(MakeVectorRegister(V[0], V[1], V[2], V[3]), Div)
```

<a id="sym-1221502"></a>

## VectorStoreURGB10A2N

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2201 · function

```
void VectorStoreURGB10A2N(VectorRegister4Float Vec,void * Ptr)
```

AST с фрагментами · строки 2201–2216

```
2203 Объявляет — union U { VectorRegister4Float V; float F[4]; FORCEINLINE U() : V() {} } Tmp;
2207 Записывает в Tmp.V значение VectorMax(Vec, VectorZeroFloat())
2208 Записывает в Tmp.V значение VectorMin(Tmp.V, VectorOneFloat())
2209 Записывает в Tmp.V значение VectorMultiply(Tmp.V, MakeVectorRegister(1023.0f, 1023.0f, 1023.0f, 3.0f))
2211 Объявляет — uint32* Out = (uint32*)Ptr;
2212 Записывает в *Out значение (uint32(Tmp.F[0]) & 0x3FF) << 00 | (uint32(Tmp.F[1]) & 0x3FF) << 10 | (uint32(Tmp.F[2]) & 0x3FF) << 20 | (uint32(Tmp.F[3]) & 0x003) << 30
```

<a id="sym-1221503"></a>

## VectorStoreURGB10A2N::U::U

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2205 · function

```
VectorStoreURGB10A2N::U::U()
```

Границы Ctags · строки 2205–2205

```
2205 Пустое тело функции.
```

<a id="sym-1221504"></a>

## VectorAnyGreaterThan

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2225 · function

```
int32 VectorAnyGreaterThan(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

AST · строки 2225–2229

```
2227 Объявляет — uint32x4_t Mask = (uint32x4_t)VectorCompareGT(Vec1, Vec2);
2228 Возвращает vmaxvq_u32(Mask)
```

<a id="sym-1221505"></a>

## VectorAnyGreaterThan

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2231 · function

```
int32 VectorAnyGreaterThan(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 2231–2236

```
2233 Объявляет — uint32x4_t MaskXY = (uint32x4_t)vcgtq_f64(Vec1.XY, Vec2.XY);
2234 Объявляет — uint32x4_t MaskZW = (uint32x4_t)vcgtq_f64(Vec1.ZW, Vec2.ZW);
2235 Возвращает vmaxvq_u32(vorrq_u32(MaskXY, MaskZW))
```

<a id="sym-1221506"></a>

## VectorGetControlRegister

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2262 · function

```
uint32_t VectorGetControlRegister()
```

AST · строки 2262–2272

```
2264 Ветка препроцессора — #if PLATFORM_WINDOWS && !PLATFORM_COMPILER_CLANG
2265   Возвращает (uint32_t)_ReadStatusReg(ARM64_FPCR)
2266   Ветка препроцессора — #else
2267     Объявляет — uint64_t Value;
2269     Операция — __asm__ volatile("mrs %0, fpcr" : "=r"(Value))
2270     Возвращает (uint32_t)Value
```

<a id="sym-1221507"></a>

## VectorSetControlRegister

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2279 · function

```
void VectorSetControlRegister(uint32_t ControlStatus)
```

AST · строки 2279–2287

```
2281 Ветка препроцессора — #if PLATFORM_WINDOWS && !PLATFORM_COMPILER_CLANG
2282   Вызывает _WriteStatusReg(ARM64_FPCR, ControlStatus)
2283   Ветка препроцессора — #else
2284     Объявляет — uint64_t State64 = ControlStatus;
2285     Операция — __asm__ volatile("msr fpcr, %0" : : "r"(State64))
```

<a id="sym-1221508"></a>

## VectorQuaternionMultiply2

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2318 · function

```
VectorRegister4Float VectorQuaternionMultiply2(VectorRegister4Float Quat1,VectorRegister4Float Quat2)
```

AST · строки 2318–2326

```
2320 Объявляет — VectorRegister4Float Result = VectorMultiply(VectorReplicate(Quat1, 3), Quat2);
2321 Записывает в Result значение VectorMultiplyAdd( VectorMultiply(VectorReplicate(Quat1, 0), VectorSwizzle(Quat2, 3,2,1,0)), GlobalVectorConstants::QMULTI_SIGN_MASK0, Result)
2322 Записывает в Result значение VectorMultiplyAdd( VectorMultiply(VectorReplicate(Quat1, 1), VectorSwizzle(Quat2, 2,3,0,1)), GlobalVectorConstants::QMULTI_SIGN_MASK1, Result)
2323 Записывает в Result значение VectorMultiplyAdd( VectorMultiply(VectorReplicate(Quat1, 2), VectorSwizzle(Quat2, 1,0,3,2)), GlobalVectorConstants::QMULTI_SIGN_MASK2, Result)
2325 Возвращает Result
```

<a id="sym-1221509"></a>

## VectorQuaternionMultiply2

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2328 · function

```
VectorRegister4Double VectorQuaternionMultiply2(VectorRegister4Double Quat1,VectorRegister4Double Quat2)
```

AST · строки 2328–2336

```
2330 Объявляет — VectorRegister4Double Result = VectorMultiply(VectorReplicate(Quat1, 3), Quat2);
2331 Записывает в Result значение VectorMultiplyAdd(VectorMultiply(VectorReplicate(Quat1, 0), VectorSwizzle(Quat2, 3, 2, 1, 0)), GlobalVectorConstants::DOUBLE_QMULTI_SIGN_MASK0, Result)
2332 Записывает в Result значение VectorMultiplyAdd(VectorMultiply(VectorReplicate(Quat1, 1), VectorSwizzle(Quat2, 2, 3, 0, 1)), GlobalVectorConstants::DOUBLE_QMULTI_SIGN_MASK1, Result)
2333 Записывает в Result значение VectorMultiplyAdd(VectorMultiply(VectorReplicate(Quat1, 2), VectorSwizzle(Quat2, 1, 0, 3, 2)), GlobalVectorConstants::DOUBLE_QMULTI_SIGN_MASK2, Result)
2335 Возвращает Result
```

<a id="sym-1221510"></a>

## VectorQuaternionMultiply

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2348 · function

```
void VectorQuaternionMultiply(VectorRegister4Float * RESTRICT Result,const VectorRegister4Float * RESTRICT Quat1,const VectorRegister4Float * RESTRICT Quat2)
```

Границы Ctags · строки 2348–2351

```
2350 Записывает в *Result значение VectorQuaternionMultiply2(*Quat1, *Quat2)
```

<a id="sym-1221511"></a>

## VectorQuaternionMultiply

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2353 · function

```
void VectorQuaternionMultiply(VectorRegister4Double * RESTRICT Result,const VectorRegister4Double * RESTRICT Quat1,const VectorRegister4Double * RESTRICT Quat2)
```

Границы Ctags · строки 2353–2356

```
2355 Записывает в *Result значение VectorQuaternionMultiply2(*Quat1, *Quat2)
```

<a id="sym-1221512"></a>

## VectorSinCos

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2365 · function

```
void VectorSinCos(VectorRegister4Float * RESTRICT VSinAngles,VectorRegister4Float * RESTRICT VCosAngles,const VectorRegister4Float * RESTRICT VAngles)
```

Границы Ctags · строки 2365–2416

```
2372 Объявляет — VectorRegister4Float Quotient = VectorMultiply(*VAngles, GlobalVectorConstants::OneOverTwoPi);
2373 Записывает в Quotient значение vrndnq_f32(Quotient)
2376 Объявляет — VectorRegister4Float X = VectorNegateMultiplyAdd(GlobalVectorConstants::TwoPi, Quotient, *VAngles);
2379 Объявляет — VectorRegister4Float sign = VectorBitwiseAnd(X, GlobalVectorConstants::SignBit());
2380 Объявляет — VectorRegister4Float c = VectorBitwiseOr(GlobalVectorConstants::Pi, sign);
2381 Объявляет — VectorRegister4Float absx = VectorAbs(X);
2382 Объявляет — VectorRegister4Float rflx = VectorSubtract(c, X);
2383 Объявляет — VectorRegister4Float comp = VectorCompareGT(absx, GlobalVectorConstants::PiByTwo);
2384 Записывает в X значение VectorSelect(comp, rflx, X)
2385 Записывает в sign значение VectorSelect(comp, GlobalVectorConstants::FloatMinusOne, GlobalVectorConstants::FloatOne)
2387 Объявляет — const VectorRegister4Float XSquared = VectorMultiply(X, X);
2391 Объявляет — const VectorRegister4Float SinCoeff0 = MakeVectorRegister(1.0f, -0.16666667f, 0.0083333310f, -0.00019840874f);
2392 Объявляет — const VectorRegister4Float SinCoeff1 = MakeVectorRegister(2.7525562e-06f, -2.3889859e-08f, /*unused*/ 0.f, /*unused*/ 0.f);
2394 Объявляет — VectorRegister4Float S;
2395 Записывает в S значение VectorReplicate(SinCoeff1, 1)
2396 Записывает в S значение VectorMultiplyAdd(XSquared, S, VectorReplicate(SinCoeff1, 0))
2397 Записывает в S значение VectorMultiplyAdd(XSquared, S, VectorReplicate(SinCoeff0, 3))
2398 Записывает в S значение VectorMultiplyAdd(XSquared, S, VectorReplicate(SinCoeff0, 2))
2399 Записывает в S значение VectorMultiplyAdd(XSquared, S, VectorReplicate(SinCoeff0, 1))
2400 Записывает в S значение VectorMultiplyAdd(XSquared, S, VectorReplicate(SinCoeff0, 0))
2401 Записывает в *VSinAngles значение VectorMultiply(S, X)
2405 Объявляет — const VectorRegister4Float CosCoeff0 = MakeVectorRegister(1.0f, -0.5f, 0.041666638f, -0.0013888378f);
2406 Объявляет — const VectorRegister4Float CosCoeff1 = MakeVectorRegister(2.4760495e-05f, -2.6051615e-07f, /*unused*/ 0.f, /*unused*/ 0.f);
2408 Объявляет — VectorRegister4Float C;
2409 Записывает в C значение VectorReplicate(CosCoeff1, 1)
2410 Записывает в C значение VectorMultiplyAdd(XSquared, C, VectorReplicate(CosCoeff1, 0))
2411 Записывает в C значение VectorMultiplyAdd(XSquared, C, VectorReplicate(CosCoeff0, 3))
2412 Записывает в C значение VectorMultiplyAdd(XSquared, C, VectorReplicate(CosCoeff0, 2))
2413 Записывает в C значение VectorMultiplyAdd(XSquared, C, VectorReplicate(CosCoeff0, 1))
2414 Записывает в C значение VectorMultiplyAdd(XSquared, C, VectorReplicate(CosCoeff0, 0))
2415 Записывает в *VCosAngles значение VectorMultiply(C, sign)
```

<a id="sym-1221513"></a>

## VectorContainsNaNOrInfinite

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2419 · function

```
bool VectorContainsNaNOrInfinite(VectorRegister4Float Vec)
```

AST · строки 2419–2440

```
2426 Объявляет — union { float F; uint32 U; } InfUnion;
2427 Записывает в InfUnion.U значение 0x7F800000
2428 Объявляет — const float Inf = InfUnion.F;
2429 Объявляет — const VectorRegister4Float FloatInfinity = MakeVectorRegister(Inf, Inf, Inf, Inf);
2432 Объявляет — VectorRegister4Float ExpTest = VectorBitwiseAnd(Vec, FloatInfinity);
2435 Объявляет — const int32x4_t Table = MakeVectorRegisterIntConstant(0x0C080400, 0, 0, 0);
2437 Объявляет — uint8x16_t res = (uint8x16_t)VectorCompareEQ(ExpTest, FloatInfinity);
2439 Возвращает vgetq_lane_u32((uint32x4_t)vqtbx1q_u8(res, res, Table), 0) != 0
```

<a id="sym-1221514"></a>

## VectorContainsNaNOrInfinite

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2442 · function

```
bool VectorContainsNaNOrInfinite(VectorRegister4Double Vec)
```

AST · строки 2442–2466

```
2449 Объявляет — union { double F; uint64 U; } InfUnion;
2450 Записывает в InfUnion.U значение 0x7FF0000000000000ULL
2451 Объявляет — const double Inf = InfUnion.F;
2452 Объявляет — const VectorRegister4Double DoubleInfinity = MakeVectorRegister(Inf, Inf, Inf, Inf);
2455 Объявляет — VectorRegister4Double ExpTest = VectorBitwiseAnd(Vec, DoubleInfinity);
2458 Объявляет — const int32x4_t Table = MakeVectorRegisterIntConstant(0x18100800, 0, 0, 0);
2460 Объявляет — VectorRegister4Double InfTestRes = VectorCompareEQ(ExpTest, DoubleInfinity);
2463 Объявляет — uint8x16_t ZeroVec = vdupq_n_u8(0);
2465 Возвращает vgetq_lane_u32((uint32x4_t)vqtbx2q_u8(ZeroVec, *(uint8x16x2_t*)&InfTestRes, Table), 0) != 0
```

<a id="sym-1221515"></a>

## VectorExp

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2469 · function

```
VectorRegister4Float VectorExp(VectorRegister4Float X)
```

AST · строки 2469–2473

```
2471 Объявляет — AlignedFloat4 Val(X);
2472 Возвращает MakeVectorRegister(FMath::Exp(Val[0]), FMath::Exp(Val[1]), FMath::Exp(Val[2]), FMath::Exp(Val[3]))
```

<a id="sym-1221516"></a>

## VectorExp

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2475 · function

```
VectorRegister4Double VectorExp(VectorRegister4Double X)
```

AST · строки 2475–2479

```
2477 Объявляет — AlignedDouble4 Val(X);
2478 Возвращает MakeVectorRegister(FMath::Exp(Val[0]), FMath::Exp(Val[1]), FMath::Exp(Val[2]), FMath::Exp(Val[3]))
```

<a id="sym-1221517"></a>

## VectorExp2

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2482 · function

```
VectorRegister4Float VectorExp2(VectorRegister4Float X)
```

AST · строки 2482–2486

```
2484 Объявляет — AlignedFloat4 Val(X);
2485 Возвращает MakeVectorRegister(FMath::Exp2(Val[0]), FMath::Exp2(Val[1]), FMath::Exp2(Val[2]), FMath::Exp2(Val[3]))
```

<a id="sym-1221518"></a>

## VectorExp2

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2488 · function

```
VectorRegister4Double VectorExp2(VectorRegister4Double X)
```

AST · строки 2488–2492

```
2490 Объявляет — AlignedDouble4 Val(X);
2491 Возвращает MakeVectorRegister(FMath::Exp2(Val[0]), FMath::Exp2(Val[1]), FMath::Exp2(Val[2]), FMath::Exp2(Val[3]))
```

<a id="sym-1221519"></a>

## VectorLog

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2495 · function

```
VectorRegister4Float VectorLog(VectorRegister4Float X)
```

AST · строки 2495–2499

```
2497 Объявляет — AlignedFloat4 Val(X);
2498 Возвращает MakeVectorRegister(FMath::Loge(Val[0]), FMath::Loge(Val[1]), FMath::Loge(Val[2]), FMath::Loge(Val[3]))
```

<a id="sym-1221520"></a>

## VectorLog

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2501 · function

```
VectorRegister4Double VectorLog(VectorRegister4Double X)
```

AST · строки 2501–2505

```
2503 Объявляет — AlignedDouble4 Val(X);
2504 Возвращает MakeVectorRegister(FMath::Loge(Val[0]), FMath::Loge(Val[1]), FMath::Loge(Val[2]), FMath::Loge(Val[3]))
```

<a id="sym-1221521"></a>

## VectorLog2

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2508 · function

```
VectorRegister4Float VectorLog2(VectorRegister4Float X)
```

AST · строки 2508–2512

```
2510 Объявляет — AlignedFloat4 Val(X);
2511 Возвращает MakeVectorRegister(FMath::Log2(Val[0]), FMath::Log2(Val[1]), FMath::Log2(Val[2]), FMath::Log2(Val[3]))
```

<a id="sym-1221522"></a>

## VectorLog2

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2514 · function

```
VectorRegister4Double VectorLog2(VectorRegister4Double X)
```

AST · строки 2514–2518

```
2516 Объявляет — AlignedDouble4 Val(X);
2517 Возвращает MakeVectorRegister(FMath::Log2(Val[0]), FMath::Log2(Val[1]), FMath::Log2(Val[2]), FMath::Log2(Val[3]))
```

<a id="sym-1221523"></a>

## VectorTan

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2521 · function

```
VectorRegister4Float VectorTan(VectorRegister4Float X)
```

AST · строки 2521–2525

```
2523 Объявляет — AlignedFloat4 Val(X);
2524 Возвращает MakeVectorRegister(FMath::Tan(Val[0]), FMath::Tan(Val[1]), FMath::Tan(Val[2]), FMath::Tan(Val[3]))
```

<a id="sym-1221524"></a>

## VectorTan

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2527 · function

```
VectorRegister4Double VectorTan(VectorRegister4Double X)
```

AST · строки 2527–2531

```
2529 Объявляет — AlignedDouble4 Val(X);
2530 Возвращает MakeVectorRegister(FMath::Tan(Val[0]), FMath::Tan(Val[1]), FMath::Tan(Val[2]), FMath::Tan(Val[3]))
```

<a id="sym-1221525"></a>

## VectorASin

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2534 · function

```
VectorRegister4Float VectorASin(VectorRegister4Float X)
```

AST · строки 2534–2538

```
2536 Объявляет — AlignedFloat4 Val(X);
2537 Возвращает MakeVectorRegister(FMath::Asin(Val[0]), FMath::Asin(Val[1]), FMath::Asin(Val[2]), FMath::Asin(Val[3]))
```

<a id="sym-1221526"></a>

## VectorASin

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2540 · function

```
VectorRegister4Double VectorASin(VectorRegister4Double X)
```

AST · строки 2540–2544

```
2542 Объявляет — AlignedDouble4 Val(X);
2543 Возвращает MakeVectorRegister(FMath::Asin(Val[0]), FMath::Asin(Val[1]), FMath::Asin(Val[2]), FMath::Asin(Val[3]))
```

<a id="sym-1221527"></a>

## VectorACos

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2547 · function

```
VectorRegister4Float VectorACos(VectorRegister4Float X)
```

AST · строки 2547–2551

```
2549 Объявляет — AlignedFloat4 Val(X);
2550 Возвращает MakeVectorRegister(FMath::Acos(Val[0]), FMath::Acos(Val[1]), FMath::Acos(Val[2]), FMath::Acos(Val[3]))
```

<a id="sym-1221528"></a>

## VectorACos

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2553 · function

```
VectorRegister4Double VectorACos(VectorRegister4Double X)
```

AST · строки 2553–2557

```
2555 Объявляет — AlignedDouble4 Val(X);
2556 Возвращает MakeVectorRegister(FMath::Acos(Val[0]), FMath::Acos(Val[1]), FMath::Acos(Val[2]), FMath::Acos(Val[3]))
```

<a id="sym-1221529"></a>

## VectorATan

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2560 · function

```
VectorRegister4Float VectorATan(VectorRegister4Float X)
```

AST · строки 2560–2564

```
2562 Объявляет — AlignedFloat4 Val(X);
2563 Возвращает MakeVectorRegister(FMath::Atan(Val[0]), FMath::Atan(Val[1]), FMath::Atan(Val[2]), FMath::Atan(Val[3]))
```

<a id="sym-1221530"></a>

## VectorATan

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2566 · function

```
VectorRegister4Double VectorATan(VectorRegister4Double X)
```

AST · строки 2566–2570

```
2568 Объявляет — AlignedDouble4 Val(X);
2569 Возвращает MakeVectorRegister(FMath::Atan(Val[0]), FMath::Atan(Val[1]), FMath::Atan(Val[2]), FMath::Atan(Val[3]))
```

<a id="sym-1221531"></a>

## VectorATan2

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2573 · function

```
VectorRegister4Float VectorATan2(VectorRegister4Float X,VectorRegister4Float Y)
```

AST · строки 2573–2582

```
2575 Объявляет — AlignedFloat4 ValX(X);
2576 Объявляет — AlignedFloat4 ValY(Y);
2578 Возвращает MakeVectorRegister(FMath::Atan2(ValX[0], ValY[0]), FMath::Atan2(ValX[1], ValY[1]), FMath::Atan2(ValX[2], ValY[2]), FMath::Atan2(ValX[3], ValY[3]))
```

<a id="sym-1221532"></a>

## VectorATan2

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2584 · function

```
VectorRegister4Double VectorATan2(VectorRegister4Double X,VectorRegister4Double Y)
```

AST · строки 2584–2593

```
2586 Объявляет — AlignedDouble4 ValX(X);
2587 Объявляет — AlignedDouble4 ValY(Y);
2589 Возвращает MakeVectorRegister(FMath::Atan2(ValX[0], ValY[0]), FMath::Atan2(ValX[1], ValY[1]), FMath::Atan2(ValX[2], ValY[2]), FMath::Atan2(ValX[3], ValY[3]))
```

<a id="sym-1221533"></a>

## VectorCeil

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2595 · function

```
VectorRegister4Float VectorCeil(VectorRegister4Float X)
```

Возвращает результат vrndpq_f32 с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2595–2598

```
2597 Возвращает vrndpq_f32(X)
```

<a id="sym-1221534"></a>

## VectorCeil

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2600 · function

```
VectorRegister4Double VectorCeil(VectorRegister4Double X)
```

AST · строки 2600–2606

```
2602 Объявляет — VectorRegister4Double Result;
2603 Записывает в Result.XY значение vrndpq_f64(X.XY)
2604 Записывает в Result.ZW значение vrndpq_f64(X.ZW)
2605 Возвращает Result
```

<a id="sym-1221535"></a>

## VectorFloor

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2608 · function

```
VectorRegister4Float VectorFloor(VectorRegister4Float X)
```

Возвращает результат vrndmq_f32 с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2608–2611

```
2610 Возвращает vrndmq_f32(X)
```

<a id="sym-1221536"></a>

## VectorFloor

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2613 · function

```
VectorRegister4Double VectorFloor(VectorRegister4Double X)
```

AST · строки 2613–2619

```
2615 Объявляет — VectorRegister4Double Result;
2616 Записывает в Result.XY значение vrndmq_f64(X.XY)
2617 Записывает в Result.ZW значение vrndmq_f64(X.ZW)
2618 Возвращает Result
```

<a id="sym-1221537"></a>

## VectorTruncate

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2621 · function

```
VectorRegister4Float VectorTruncate(VectorRegister4Float X)
```

Возвращает результат vrndq_f32 с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2621–2624

```
2623 Возвращает vrndq_f32(X)
```

<a id="sym-1221538"></a>

## VectorTruncate

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2626 · function

```
VectorRegister4Double VectorTruncate(VectorRegister4Double X)
```

AST · строки 2626–2632

```
2628 Объявляет — VectorRegister4Double Result;
2629 Записывает в Result.XY значение vrndq_f64(X.XY)
2630 Записывает в Result.ZW значение vrndq_f64(X.ZW)
2631 Возвращает Result
```

<a id="sym-1221539"></a>

## VectorMod

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2634 · function

```
VectorRegister4Float VectorMod(VectorRegister4Float X,VectorRegister4Float Y)
```

AST · строки 2634–2649

```
2637 Объявляет — VectorRegister4Float InvalidDivisorMask = VectorCompareLE(VectorAbs(Y), GlobalVectorConstants::SmallNumber);
2639 Объявляет — AlignedFloat4 XFloats(X), YFloats(Y);
2640 Записывает в XFloats[0] значение fmodf(XFloats[0], YFloats[0])
2641 Записывает в XFloats[1] значение fmodf(XFloats[1], YFloats[1])
2642 Записывает в XFloats[2] значение fmodf(XFloats[2], YFloats[2])
2643 Записывает в XFloats[3] значение fmodf(XFloats[3], YFloats[3])
2644 Объявляет — VectorRegister4Float Result = XFloats.ToVectorRegister();
2647 Записывает в Result значение VectorSelect(InvalidDivisorMask, GlobalVectorConstants::FloatZero, Result)
2648 Возвращает Result
```

<a id="sym-1221540"></a>

## VectorMod

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2651 · function

```
VectorRegister4Double VectorMod(VectorRegister4Double X,VectorRegister4Double Y)
```

AST · строки 2651–2666

```
2654 Объявляет — VectorRegister4Double InvalidDivisorMask = VectorCompareLE(VectorAbs(Y), GlobalVectorConstants::DoubleSmallNumber);
2656 Объявляет — AlignedDouble4 XDoubles(X), YDoubles(Y);
2657 Записывает в XDoubles[0] значение fmod(XDoubles[0], YDoubles[0])
2658 Записывает в XDoubles[1] значение fmod(XDoubles[1], YDoubles[1])
2659 Записывает в XDoubles[2] значение fmod(XDoubles[2], YDoubles[2])
2660 Записывает в XDoubles[3] значение fmod(XDoubles[3], YDoubles[3])
2661 Объявляет — VectorRegister4Double DoubleResult = XDoubles.ToVectorRegister();
2664 Записывает в DoubleResult значение VectorSelect(InvalidDivisorMask, GlobalVectorConstants::DoubleZero, DoubleResult)
2665 Возвращает DoubleResult
```

<a id="sym-1221541"></a>

## VectorSign

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2668 · function

```
VectorRegister4Float VectorSign(VectorRegister4Float X)
```

AST · строки 2668–2672

```
2670 Объявляет — VectorRegister4Float Mask = VectorCompareGE(X, GlobalVectorConstants::FloatZero);
2671 Возвращает VectorSelect(Mask, GlobalVectorConstants::FloatOne, GlobalVectorConstants::FloatMinusOne)
```

<a id="sym-1221542"></a>

## VectorSign

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2674 · function

```
VectorRegister4Double VectorSign(VectorRegister4Double X)
```

AST · строки 2674–2678

```
2676 Объявляет — VectorRegister4Double Mask = VectorCompareGE(X, GlobalVectorConstants::DoubleZero);
2677 Возвращает VectorSelect(Mask, GlobalVectorConstants::DoubleOne, GlobalVectorConstants::DoubleMinusOne)
```

<a id="sym-1221543"></a>

## VectorStep

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2680 · function

```
VectorRegister4Float VectorStep(VectorRegister4Float X)
```

AST · строки 2680–2684

```
2682 Объявляет — VectorRegister4Float Mask = VectorCompareGE(X, GlobalVectorConstants::FloatZero);
2683 Возвращает VectorSelect(Mask, GlobalVectorConstants::FloatOne, GlobalVectorConstants::FloatZero)
```

<a id="sym-1221544"></a>

## VectorStep

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2686 · function

```
VectorRegister4Double VectorStep(VectorRegister4Double X)
```

AST · строки 2686–2690

```
2688 Объявляет — VectorRegister4Double Mask = VectorCompareGE(X, GlobalVectorConstants::DoubleZero);
2689 Возвращает VectorSelect(Mask, GlobalVectorConstants::DoubleOne, GlobalVectorConstants::DoubleZero)
```

<a id="sym-1221545"></a>

## VectorSin

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2701 · function

```
VectorRegister4Float VectorSin(VectorRegister4Float X)
```

AST · строки 2701–2719

```
2715 Объявляет — VectorRegister4Float Y = VectorMultiply(X, GlobalVectorConstants::OneOverTwoPi);
2716 Записывает в Y значение VectorSubtract(Y, VectorFloor(VectorAdd(Y, GlobalVectorConstants::FloatOneHalf)))
2717 Записывает в Y значение VectorMultiply(VectorSinConstantsNEON::A, VectorMultiply(Y, VectorSubtract(GlobalVectorConstants::FloatOneHalf, VectorAbs(Y))))
2718 Возвращает VectorMultiply(Y, VectorAdd(VectorSinConstantsNEON::B, VectorAbs(Y)))
```

<a id="sym-1221546"></a>

## VectorSin

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2721 · function

```
VectorRegister4Double VectorSin(VectorRegister4Double X)
```

AST · строки 2721–2729

```
2723 Объявляет — AlignedDouble4 Doubles(X);
2724 Записывает в Doubles[0] значение FMath::Sin(Doubles[0])
2725 Записывает в Doubles[1] значение FMath::Sin(Doubles[1])
2726 Записывает в Doubles[2] значение FMath::Sin(Doubles[2])
2727 Записывает в Doubles[3] значение FMath::Sin(Doubles[3])
2728 Возвращает Doubles.ToVectorRegister()
```

<a id="sym-1221547"></a>

## VectorCos

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2731 · function

```
VectorRegister4Float VectorCos(VectorRegister4Float X)
```

AST · строки 2731–2734

```
2733 Возвращает VectorSin(VectorAdd(X, GlobalVectorConstants::PiByTwo))
```

<a id="sym-1221548"></a>

## VectorCos

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2736 · function

```
VectorRegister4Double VectorCos(VectorRegister4Double X)
```

AST · строки 2736–2744

```
2738 Объявляет — AlignedDouble4 Doubles(X);
2739 Записывает в Doubles[0] значение FMath::Cos(Doubles[0])
2740 Записывает в Doubles[1] значение FMath::Cos(Doubles[1])
2741 Записывает в Doubles[2] значение FMath::Cos(Doubles[2])
2742 Записывает в Doubles[3] значение FMath::Cos(Doubles[3])
2743 Возвращает Doubles.ToVectorRegister()
```

<a id="sym-1221549"></a>

## VectorSinCos

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2746 · function

```
void VectorSinCos(VectorRegister4Double * RESTRICT VSinAngles,VectorRegister4Double * RESTRICT VCosAngles,const VectorRegister4Double * RESTRICT VAngles)
```

Границы Ctags · строки 2746–2750

```
2748 Записывает в *VSinAngles значение VectorSin(*VAngles)
2749 Записывает в *VCosAngles значение VectorCos(*VAngles)
```

<a id="sym-1221550"></a>

## VectorLoadURGBA16N

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2758 · function

```
VectorRegister4Float VectorLoadURGBA16N(const uint16 * E)
```

AST · строки 2758–2763

```
2760 Объявляет — uint16x4_t UInt16s = vld1_u16(E);
2761 Объявляет — uint32x4_t UInt32s = vmovl_u16(UInt16s);
2762 Возвращает vcvtq_f32_u32(UInt32s)
```

<a id="sym-1221551"></a>

## VectorLoadSRGBA16N

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2771 · function

```
VectorRegister4Float VectorLoadSRGBA16N(const void * Ptr)
```

AST · строки 2771–2776

```
2773 Объявляет — int16x4_t Int16s = vld1_s16((const int16 *)Ptr);
2774 Объявляет — int32x4_t Int32s = vmovl_s16(Int16s);
2775 Возвращает vcvtq_f32_s32(Int32s)
```

<a id="sym-1221552"></a>

## VectorStoreURGBA16N

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2784 · function

```
void VectorStoreURGBA16N(VectorRegister4Float Vec,uint16 * Out)
```

AST · строки 2784–2793

```
2786 Объявляет — VectorRegister4Float Tmp;
2787 Записывает в Tmp значение VectorMax(Vec, VectorZeroFloat())
2788 Записывает в Tmp значение VectorMin(Tmp, VectorOneFloat())
2789 Записывает в Tmp значение VectorMultiply(Tmp, vdupq_n_f32(65535.0f))
2791 Объявляет — uint32x4_t TmpUInt = vcvtnq_u32_f32(Tmp);
2792 Вызывает vst1_u16(Out, vmovn_u32(TmpUInt))
```

<a id="sym-1221553"></a>

## VectorIntSelect

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2819 · function

```
VectorRegister4Int VectorIntSelect(VectorRegister4Int Mask,VectorRegister4Int Vec1,VectorRegister4Int Vec2)
```

Возвращает результат vbslq_s32 с аргументами Mask, Vec1, Vec2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2819–2822

```
2821 Возвращает vbslq_s32(Mask, Vec1, Vec2)
```

<a id="sym-1221554"></a>

## VectorFloatToInt

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2838 · function

```
VectorRegister4Int VectorFloatToInt(VectorRegister4Float A)
```

Возвращает результат vcvtq_s32_f32 с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2838–2841

```
2840 Возвращает vcvtq_s32_f32(A)
```

<a id="sym-1221555"></a>

## VectorFloatToInt

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2843 · function

```
VectorRegister4Int VectorFloatToInt(VectorRegister4Double A)
```

AST · строки 2843–2846

```
2845 Возвращает VectorFloatToInt(MakeVectorRegisterFloatFromDouble(A))
```

<a id="sym-1221556"></a>

## VectorDoubleToInt

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2848 · function

```
VectorRegister4Int VectorDoubleToInt(VectorRegister4Double Vec)
```

AST · строки 2848–2854

```
2850 Объявляет — VectorRegister2Int64 A = vcvtq_s64_f64(Vec.XY);
2851 Объявляет — VectorRegister2Int64 B = vcvtq_s64_f64(Vec.ZW);
2853 Возвращает vcombine_s32(vqmovn_s64(A), vqmovn_s64(B))
```

<a id="sym-1221557"></a>

## VectorShuffleByte4

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2856 · function

```
VectorRegister4Int VectorShuffleByte4(VectorRegister4Int Vec,VectorRegister4Int Mask)
```

Возвращает результат vqtbl1q_u8 с аргументами Vec, Mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2856–2859

```
2858 Возвращает vqtbl1q_u8(Vec, Mask)
```

<a id="sym-1221558"></a>

## VectorRoundToIntHalfToEven

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2918 · function

```
VectorRegister4Int VectorRoundToIntHalfToEven(VectorRegister4Float Vec)
```

Возвращает результат vcvtnq_s32_f32 с аргументами Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2918–2921

```
2920 Возвращает vcvtnq_s32_f32(Vec)
```

<a id="sym-1221559"></a>

## VectorIntExpandLow16To32

Source/Runtime/Core/Public/Math/UnrealMathNeon.h, строка 2923 · function

```
VectorRegister4i VectorIntExpandLow16To32(VectorRegister4i V)
```

AST · строки 2923–2926

```
2925 Возвращает vmovl_u16(vget_low_u16(V))
```

<a id="sym-1221560"></a>

## SSE::sin_ps

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 100 · prototype

```
VectorRegister4Float SSE::sin_ps(VectorRegister4Float x)
```

Комментарий исходника

```
wrapper for sse_mathfun.h and sse_mathfun_extension.h
```

<a id="sym-1221561"></a>

## SSE::cos_ps

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 101 · prototype

```
VectorRegister4Float SSE::cos_ps(VectorRegister4Float x)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3091](symbols-1222.md#sym-1221829)

<a id="sym-1221562"></a>

## SSE::sincos_ps

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 102 · prototype

```
void SSE::sincos_ps(VectorRegister4Float x,VectorRegister4Float * s,VectorRegister4Float * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1221563"></a>

## SSE::log_ps

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 103 · prototype

```
VectorRegister4Float SSE::log_ps(VectorRegister4Float x)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2995](symbols-1222.md#sym-1221823)

<a id="sym-1221564"></a>

## SSE::exp_ps

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 104 · prototype

```
VectorRegister4Float SSE::exp_ps(VectorRegister4Float x)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1947](symbols-1222.md#sym-1221746) · [строка 2940](symbols-1222.md#sym-1221819)

<a id="sym-1221565"></a>

## SSE::tan_ps

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 105 · prototype

```
VectorRegister4Float SSE::tan_ps(VectorRegister4Float x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1221566"></a>

## SSE::cot_ps

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 106 · prototype

```
VectorRegister4Float SSE::cot_ps(VectorRegister4Float x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1221567"></a>

## SSE::atan_ps

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 107 · prototype

```
VectorRegister4Float SSE::atan_ps(VectorRegister4Float x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1221568"></a>

## SSE::atan2_ps

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 108 · prototype

```
VectorRegister4Float SSE::atan2_ps(VectorRegister4Float y,VectorRegister4Float x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1221569"></a>

## VectorRegister4Double::GetXY

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 118 · function

```
VectorRegister2Double VectorRegister4Double::GetXY() const
```

AST · строки 118–118

```
118 Возвращает XY
```

<a id="sym-1221570"></a>

## VectorRegister4Double::GetZW

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 119 · function

```
VectorRegister2Double VectorRegister4Double::GetZW() const
```

AST · строки 119–119

```
119 Возвращает ZW
```

<a id="sym-1221571"></a>

## VectorRegister4Double::VectorRegister4Double

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 136 · prototype

```
VectorRegister4Double::VectorRegister4Double()
```

Явное объявление · строки 136–136

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1221572"></a>

## VectorRegister4Double::VectorRegister4Double

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 138 · function

```
VectorRegister4Double::VectorRegister4Double(VectorRegister2Double InXY,VectorRegister2Double InZW)
```

AST · строки 138–146

```
140 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_AVX
141   Записывает в XYZW значение _mm256_setr_m128d(InXY, InZW)
142   Ветка препроцессора — #else
143     Записывает в XY значение InXY
144     Записывает в ZW значение InZW
```

<a id="sym-1221573"></a>

## VectorRegister4Double::VectorRegister4Double

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 148 · function

```
VectorRegister4Double::VectorRegister4Double(VectorRegister2Double InXY,VectorRegister2Double InZW,VectorRegisterConstInit)
```

Границы Ctags · строки 148–151

```
151 Пустое тело функции.
```

<a id="sym-1221574"></a>

## VectorRegister4Double::VectorRegister4Double

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 154 · function

```
VectorRegister4Double::VectorRegister4Double(VectorRegister4Float FloatVector)
```

AST · строки 154–162

```
156 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
157   Записывает в XY значение _mm_cvtps_pd(FloatVector)
158   Записывает в ZW значение _mm_cvtps_pd(_mm_movehl_ps(FloatVector, FloatVector))
159   Ветка препроцессора — #else
160     Записывает в XYZW значение _mm256_cvtps_pd(FloatVector)
```

<a id="sym-1221575"></a>

## VectorRegister4Double::operator =

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 165 · function

```
VectorRegister4Double & VectorRegister4Double::operator =(VectorRegister4Float FloatVector)
```

Границы Ctags · строки 165–174

```
167 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
168   Записывает в XY значение _mm_cvtps_pd(FloatVector)
169   Записывает в ZW значение _mm_cvtps_pd(_mm_movehl_ps(FloatVector, FloatVector))
170   Ветка препроцессора — #else
171     Записывает в XYZW значение _mm256_cvtps_pd(FloatVector)
173 Возвращает *this
```

<a id="sym-1221576"></a>

## VectorRegister4Double::VectorRegister4Double

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 178 · function

```
VectorRegister4Double::VectorRegister4Double(__m256d Register)
```

Выполняет присваивание XYZW из Register. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 178–181

```
180 Записывает в XYZW значение Register
```

<a id="sym-1221577"></a>

## VectorRegister4Double::operator =

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 184 · function

```
VectorRegister4Double & VectorRegister4Double::operator =(__m256d Register)
```

Границы Ctags · строки 184–188

```
186 Записывает в XYZW значение Register
187 Возвращает *this
```

<a id="sym-1221578"></a>

## VectorRegister4Double::operator __m256d

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 191 · function

```
VectorRegister4Double::operator __m256d() const
```

Границы Ctags · строки 191–194

```
193 Возвращает XYZW
```

<a id="sym-1221579"></a>

## VectorLoadAligned

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 215 · prototype

```
VectorRegister4Float VectorLoadAligned(const float * Ptr)
```

[Разбор связанной реализации](symbols-1222.md#sym-1221628)

Комментарий исходника

```
Forward declarations
```

<a id="sym-1221580"></a>

## VectorLoadAligned

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 216 · prototype

```
VectorRegister4Double VectorLoadAligned(const double * Ptr)
```

[Разбор связанной реализации](symbols-1222.md#sym-1221629)

<a id="sym-1221581"></a>

## VectorStoreAligned

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 217 · prototype

```
void VectorStoreAligned(VectorRegister4Float Vec,float * Ptr)
```

[Разбор связанной реализации](symbols-1222.md#sym-1221642)

<a id="sym-1221582"></a>

## VectorStoreAligned

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 218 · prototype

```
void VectorStoreAligned(VectorRegister4Double Vec,double * Dst)
```

[Разбор связанной реализации](symbols-1222.md#sym-1221643)

<a id="sym-1221583"></a>

## AlignedFloat4::AlignedFloat4

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 226 · function

```
AlignedFloat4::AlignedFloat4(VectorRegister4Float Vec)
```

Передаёт управление VectorStoreAligned с аргументами Vec, V. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает VectorStoreAligned(Vec, V)
```

<a id="sym-1221584"></a>

## AlignedFloat4::operator []

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 231 · function

```
float AlignedFloat4::operator [](int32 Index) const
```

Возвращает результат индексирования V значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа V.

AST · строки 231–231

```
231 Возвращает V[Index]
```

<a id="sym-1221585"></a>

## AlignedFloat4::operator []

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 232 · function

```
float & AlignedFloat4::operator [](int32 Index)
```

Возвращает результат индексирования V значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа V.

Границы Ctags · строки 232–232

```
232 Возвращает V[Index]
```

<a id="sym-1221586"></a>

## AlignedFloat4::ToVectorRegister

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 234 · function

```
VectorRegister4Float AlignedFloat4::ToVectorRegister() const
```

Возвращает результат VectorLoadAligned с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает VectorLoadAligned(V)
```

<a id="sym-1221587"></a>

## AlignedDouble4::AlignedDouble4

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 246 · function

```
AlignedDouble4::AlignedDouble4(VectorRegister4Double Vec)
```

Передаёт управление VectorStoreAligned с аргументами Vec, V. Сам вызов записан как отдельная инструкция.

AST · строки 246–249

```
248 Вызывает VectorStoreAligned(Vec, V)
```

<a id="sym-1221588"></a>

## AlignedDouble4::operator []

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 251 · function

```
double AlignedDouble4::operator [](int32 Index) const
```

Возвращает результат индексирования V значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа V.

AST · строки 251–251

```
251 Возвращает V[Index]
```

<a id="sym-1221589"></a>

## AlignedDouble4::operator []

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 252 · function

```
double & AlignedDouble4::operator [](int32 Index)
```

Возвращает результат индексирования V значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа V.

Границы Ctags · строки 252–252

```
252 Возвращает V[Index]
```

<a id="sym-1221590"></a>

## AlignedDouble4::ToVectorRegister

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 254 · function

```
VectorRegister4Double AlignedDouble4::ToVectorRegister() const
```

Возвращает результат VectorLoadAligned с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает VectorLoadAligned(V)
```

<a id="sym-1221591"></a>

## MakeVectorRegister2Double

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 275 · function

```
VectorRegister2Double MakeVectorRegister2Double(double X,double Y)
```

Возвращает результат _mm_setr_pd с аргументами X, Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает _mm_setr_pd(X, Y)
```

<a id="sym-1221592"></a>

## MakeVectorRegister2DoubleMask

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 281 · function

```
VectorRegister2Double MakeVectorRegister2DoubleMask(uint64 X,uint64 Y)
```

AST · строки 281–287

```
283 Объявляет — union { VectorRegister2Double Vd; __m128i Vi; } Result;
285 Записывает в Result.Vi значение _mm_set_epi64x(Y, X)
286 Возвращает Result.Vd
```

<a id="sym-1221593"></a>

## MakeVectorRegisterFloat

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 298 · function

```
VectorRegister4Float MakeVectorRegisterFloat(uint32 X,uint32 Y,uint32 Z,uint32 W)
```

AST · строки 298–303

```
300 Объявляет — union { VectorRegister4Float v; VectorRegister4Int i; } Tmp;
301 Записывает в Tmp.i значение _mm_setr_epi32( X, Y, Z, W )
302 Возвращает Tmp.v
```

<a id="sym-1221594"></a>

## MakeVectorRegisterDouble

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 305 · function

```
VectorRegister4Double MakeVectorRegisterDouble(uint64 X,uint64 Y,uint64 Z,uint64 W)
```

AST · строки 305–308

```
307 Возвращает VectorRegister4Double(MakeVectorRegister2DoubleMask(X, Y), MakeVectorRegister2DoubleMask(Z, W))
```

<a id="sym-1221595"></a>

## MakeVectorRegister

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 310 · function

```
VectorRegister4Float MakeVectorRegister(uint32 X,uint32 Y,uint32 Z,uint32 W)
```

Возвращает результат MakeVectorRegisterFloat с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–313

```
312 Возвращает MakeVectorRegisterFloat(X, Y, Z, W)
```

<a id="sym-1221596"></a>

## MakeVectorRegisterFloatMask

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 316 · function

```
VectorRegister4Float MakeVectorRegisterFloatMask(uint32 X,uint32 Y,uint32 Z,uint32 W)
```

Возвращает результат MakeVectorRegisterFloat с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–319

```
318 Возвращает MakeVectorRegisterFloat(X, Y, Z, W)
```

<a id="sym-1221597"></a>

## MakeVectorRegisterDoubleMask

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 321 · function

```
VectorRegister4Double MakeVectorRegisterDoubleMask(uint64 X,uint64 Y,uint64 Z,uint64 W)
```

Возвращает результат MakeVectorRegisterDouble с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–324

```
323 Возвращает MakeVectorRegisterDouble(X, Y, Z, W)
```

<a id="sym-1221598"></a>

## MakeVectorRegisterFloat

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 335 · function

```
VectorRegister4Float MakeVectorRegisterFloat(float X,float Y,float Z,float W)
```

Возвращает результат _mm_setr_ps с аргументами  X, Y, Z, W . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–338

```
337 Возвращает _mm_setr_ps( X, Y, Z, W )
```

<a id="sym-1221599"></a>

## MakeVectorRegisterDouble

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 340 · function

```
VectorRegister4Double MakeVectorRegisterDouble(double X,double Y,double Z,double W)
```

AST · строки 340–350

```
342 Объявляет — VectorRegister4Double Result;
343 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
344   Записывает в Result.XY значение _mm_setr_pd(X, Y)
345   Записывает в Result.ZW значение _mm_setr_pd(Z, W)
346   Ветка препроцессора — #else
347     Записывает в Result значение _mm256_setr_pd(X, Y, Z, W)
349 Возвращает Result
```

<a id="sym-1221600"></a>

## MakeVectorRegister

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 352 · function

```
VectorRegister4Float MakeVectorRegister(float X,float Y,float Z,float W)
```

Возвращает результат MakeVectorRegisterFloat с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–355

```
354 Возвращает MakeVectorRegisterFloat(X, Y, Z, W)
```

<a id="sym-1221601"></a>

## MakeVectorRegister

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 357 · function

```
VectorRegister4Double MakeVectorRegister(double X,double Y,double Z,double W)
```

Возвращает результат MakeVectorRegisterDouble с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–360

```
359 Возвращает MakeVectorRegisterDouble(X, Y, Z, W)
```

<a id="sym-1221602"></a>

## MakeVectorRegisterDouble

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 362 · function

```
VectorRegister4Double MakeVectorRegisterDouble(VectorRegister2Double XY,VectorRegister2Double ZW)
```

Возвращает результат VectorRegister4Double с аргументами XY, ZW. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–365

```
364 Возвращает VectorRegister4Double(XY, ZW)
```

<a id="sym-1221603"></a>

## MakeVectorRegisterDouble

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 368 · function

```
VectorRegister4Double MakeVectorRegisterDouble(VectorRegister4Float From)
```

Возвращает результат VectorRegister4Double с аргументами From. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–371

```
370 Возвращает VectorRegister4Double(From)
```

<a id="sym-1221604"></a>

## MakeVectorRegisterFloatFromDouble

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 374 · function

```
VectorRegister4Float MakeVectorRegisterFloatFromDouble(VectorRegister4Double Vec4d)
```

AST · строки 374–381

```
376 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
377   Возвращает _mm_movelh_ps(_mm_cvtpd_ps(Vec4d.XY), _mm_cvtpd_ps(Vec4d.ZW))
378   Ветка препроцессора — #else
379     Возвращает _mm256_cvtpd_ps(Vec4d)
```

<a id="sym-1221605"></a>

## MakeVectorRegisterInt

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 392 · function

```
VectorRegister4Int MakeVectorRegisterInt(int32 X,int32 Y,int32 Z,int32 W)
```

Возвращает результат _mm_setr_epi32 с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает _mm_setr_epi32(X, Y, Z, W)
```

<a id="sym-1221606"></a>

## MakeVectorRegisterInt64

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 397 · function

```
VectorRegister2Int64 MakeVectorRegisterInt64(int64 X,int64 Y)
```

Возвращает результат _mm_set_epi64x с аргументами Y, X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–400

```
399 Возвращает _mm_set_epi64x(Y, X)
```

<a id="sym-1221607"></a>

## MakeVectorRegisterIntConstant

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 413 · function

```
PRAGMA_DISABLE_UNSAFE_TYPECAST_WARNINGS PRAGMA_DISABLE_MISSING_BRACES_WARNINGS VectorRegister4Int MakeVectorRegisterIntConstant(int32 X,int32 Y,int32 Z,int32 W)
```

AST · строки 413–427

```
415 Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN
416   Операция — #error Big-endian unimplemented
417   Ветка препроцессора — #elif defined(_MSC_VER) && !defined(__clang__)
418     Возвращает {static_cast<char>(X >> 0), static_cast<char>(X >> 8), static_cast<char>(X >> 16), static_cast<char>(X >> 24), static_cast<char>(Y >> 0), static_cast<char>(Y >> 8), static_cast<char>(Y >> 16), static_cast<char>(Y >> 24), static_cast<char>(Z >> 0), static_cast<char>(Z >> 8), static_cast<char>(Z >> 16), static_cast<char>(Z >> 24), static_cast<char>(W >> 0), static_cast<char>(W >> 8), static_cast<char>(W >> 16), static_cast<char>(W >> 24)}
422     Ветка препроцессора — #else
423       Объявляет — uint64 XY = uint64(uint32(X)) | (uint64(uint32(Y)) << 32);
424       Объявляет — uint64 ZW = uint64(uint32(Z)) | (uint64(uint32(W)) << 32);
425       Возвращает VectorRegister4Int { (long long)XY, (long long)ZW }
```

<a id="sym-1221608"></a>

## MakeVectorRegisterFloatConstant

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 429 · function

```
VectorRegister4Float MakeVectorRegisterFloatConstant(float X,float Y,float Z,float W)
```

AST · строки 429–432

```
431 Возвращает VectorRegister4Float { X, Y, Z, W }
```

<a id="sym-1221609"></a>

## MakeVectorRegister2DoubleConstant

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 439 · function

```
PRAGMA_ENABLE_MISSING_BRACES_WARNINGS PRAGMA_RESTORE_UNSAFE_TYPECAST_WARNINGS VectorRegister2Double MakeVectorRegister2DoubleConstant(double X,double Y)
```

AST · строки 439–442

```
441 Возвращает VectorRegister2Double { X, Y }
```

<a id="sym-1221610"></a>

## VectorZeroFloat

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 459 · function

```
VectorRegister4Float VectorZeroFloat(void)
```

Возвращает результат _mm_setzero_ps без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–462

```
461 Возвращает _mm_setzero_ps()
```

<a id="sym-1221611"></a>

## VectorZeroDouble

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 464 · function

```
VectorRegister4Double VectorZeroDouble(void)
```

AST · строки 464–474

```
466 Объявляет — VectorRegister4Double Result;
467 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
468   Записывает в Result.XY значение _mm_setzero_pd()
469   Записывает в Result.ZW значение _mm_setzero_pd()
470   Ветка препроцессора — #else
471     Записывает в Result значение _mm256_setzero_pd()
473 Возвращает Result
```

<a id="sym-1221612"></a>

## VectorOneFloat

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 481 · function

```
VectorRegister4Float VectorOneFloat(void)
```

AST · строки 481–484

```
483 Возвращает GlobalVectorConstants::FloatOne
```

<a id="sym-1221613"></a>

## VectorOneDouble

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 486 · function

```
VectorRegister4Double VectorOneDouble(void)
```

AST · строки 486–489

```
488 Возвращает GlobalVectorConstants::DoubleOne
```

<a id="sym-1221614"></a>

## VectorGetComponentImpl

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 500 · function

```
float VectorGetComponentImpl(VectorRegister4Float Vec)
```

AST · строки 500–503

```
502 Возвращает (((float*)&(Vec))[ComponentIndex])
```

<a id="sym-1221615"></a>

## VectorGetComponentImpl

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 506 · function

```
float VectorGetComponentImpl(VectorRegister4Float Vec)
```

Возвращает результат _mm_cvtss_f32 с аргументами Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 506–509

```
508 Возвращает _mm_cvtss_f32(Vec)
```

<a id="sym-1221616"></a>

## VectorGetComponentImpl

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 512 · function

```
double VectorGetComponentImpl(VectorRegister4Double Vec)
```

AST · строки 512–519

```
514 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
515   Возвращает (((double*)&(Vec.XY))[ComponentIndex])
516   Ветка препроцессора — #else
517     Возвращает (((double*)&(Vec.XYZW))[ComponentIndex])
```

<a id="sym-1221617"></a>

## VectorGetComponentImpl

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 524 · function

```
double VectorGetComponentImpl(VectorRegister4Double Vec)
```

Возвращает результат _mm256_cvtsd_f64 с аргументами Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 524–524

```
524 Возвращает _mm256_cvtsd_f64(Vec)
```

<a id="sym-1221618"></a>

## VectorGetComponentImpl

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 525 · function

```
double VectorGetComponentImpl(VectorRegister4Double Vec)
```

AST · строки 525–525

```
525 Возвращает _mm256_cvtsd_f64(_mm256_permute_pd(Vec, 1))
```

<a id="sym-1221619"></a>

## VectorGetComponentImpl

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 526 · function

```
double VectorGetComponentImpl(VectorRegister4Double Vec)
```

AST · строки 526–526

```
526 Возвращает _mm_cvtsd_f64(_mm256_extractf128_pd(Vec, 1))
```

<a id="sym-1221620"></a>

## VectorGetComponentImpl

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 527 · function

```
double VectorGetComponentImpl(VectorRegister4Double Vec)
```

AST · строки 527–527

```
527 Возвращает _mm_cvtsd_f64(_mm_permute_pd(_mm256_extractf128_pd(Vec, 1), 1))
```

<a id="sym-1221621"></a>

## VectorGetComponentDynamic

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 532 · function

```
float VectorGetComponentDynamic(VectorRegister4Float Vec,uint32 ComponentIndex)
```

AST · строки 532–535

```
534 Возвращает (((float*)&(Vec))[ComponentIndex])
```

<a id="sym-1221622"></a>

## VectorGetComponentDynamic

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 537 · function

```
double VectorGetComponentDynamic(VectorRegister4Double Vec,uint32 ComponentIndex)
```

AST · строки 537–544

```
539 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
540   Возвращает (((double*)&(Vec.XY))[ComponentIndex])
541   Ветка препроцессора — #else
542     Возвращает (((double*)&(Vec.XYZW))[ComponentIndex])
```

<a id="sym-1221623"></a>

## VectorLoad

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 553 · function

```
VectorRegister4Float VectorLoad(const float * Ptr)
```

AST · строки 553–556

```
555 Возвращает _mm_loadu_ps((float*)(Ptr))
```

<a id="sym-1221624"></a>

## VectorLoad

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 558 · function

```
VectorRegister4Double VectorLoad(const double * Ptr)
```

AST · строки 558–568

```
560 Объявляет — VectorRegister4Double Result;
561 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
562   Записывает в Result.XY значение _mm_loadu_pd((double*)(Ptr))
563   Записывает в Result.ZW значение _mm_loadu_pd((double*)(Ptr + 2))
564   Ветка препроцессора — #else
565     Записывает в Result значение _mm256_loadu_pd((double*)Ptr)
567 Возвращает Result
```

<a id="sym-1221625"></a>

## VectorLoad16

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 576 · function

```
VectorRegister4x4Float VectorLoad16(const float * Ptr)
```

AST · строки 576–584

```
578 Объявляет — VectorRegister4x4Float Result;
579 Записывает в Result.val[0] значение VectorLoad(Ptr)
580 Записывает в Result.val[1] значение VectorLoad(Ptr + 4)
581 Записывает в Result.val[2] значение VectorLoad(Ptr + 8)
582 Записывает в Result.val[3] значение VectorLoad(Ptr + 12)
583 Возвращает Result
```

<a id="sym-1221626"></a>

## VectorLoadFloat3

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 592 · function

```
VectorRegister4Double VectorLoadFloat3(const double * Ptr)
```

AST · строки 592–602

```
594 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX_2
595   Объявляет — VectorRegister4Double Result;
596   Записывает в Result.XY значение _mm_loadu_pd((double*)(Ptr))
597   Записывает в Result.ZW значение _mm_load_sd((double*)(Ptr+2))
598   Возвращает Result
599   Ветка препроцессора — #else
600     Возвращает _mm256_maskload_pd(Ptr, _mm256_castpd_si256(GlobalVectorConstants::DoubleXYZMask()))
```

<a id="sym-1221627"></a>

## VectorLoadFloat3_W1

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 610 · function

```
VectorRegister4Double VectorLoadFloat3_W1(const double * Ptr)
```

AST · строки 610–624

```
612 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX_2
613   Объявляет — VectorRegister4Double Result;
614   Записывает в Result.XY значение _mm_loadu_pd((double*)(Ptr))
615   Записывает в Result.ZW значение MakeVectorRegister2Double(Ptr[2], 1.0)
616   Возвращает Result
617   Ветка препроцессора — #else
619     Объявляет — VectorRegister4Double Result;
620     Записывает в Result значение _mm256_maskload_pd(Ptr, _mm256_castpd_si256(GlobalVectorConstants::DoubleXYZMask()))
621     Записывает в Result значение _mm256_blend_pd(Result, VectorOneDouble(), 0b1000)
622     Возвращает Result
```

<a id="sym-1221628"></a>

## VectorLoadAligned

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 632 · function

```
VectorRegister4Float VectorLoadAligned(const float * Ptr)
```

AST · строки 632–635

```
634 Возвращает _mm_load_ps((const float*)(Ptr))
```

<a id="sym-1221629"></a>

## VectorLoadAligned

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 637 · function

```
VectorRegister4Double VectorLoadAligned(const double * Ptr)
```

AST · строки 637–648

```
639 Объявляет — VectorRegister4Double Result;
640 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
641   Записывает в Result.XY значение _mm_load_pd((const double*)(Ptr))
642   Записывает в Result.ZW значение _mm_load_pd((const double*)(Ptr + 2))
643   Ветка препроцессора — #else
645     Записывает в Result значение _mm256_loadu_pd(Ptr)
647 Возвращает Result
```

<a id="sym-1221630"></a>

## VectorLoadFloat1

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 656 · function

```
VectorRegister4Float VectorLoadFloat1(const float * Ptr)
```

AST · строки 656–663

```
658 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
659   Возвращает _mm_load1_ps(Ptr)
660   Ветка препроцессора — #else
661     Возвращает _mm_broadcast_ss(Ptr)
```

<a id="sym-1221631"></a>

## VectorLoadDouble1

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 665 · function

```
VectorRegister4Double VectorLoadDouble1(const double * Ptr)
```

AST · строки 665–675

```
667 Объявляет — VectorRegister4Double Result;
668 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
669   Записывает в Result.XY значение _mm_load1_pd(Ptr)
670   Записывает в Result.ZW значение Result.XY
671   Ветка препроцессора — #else
672     Записывает в Result значение _mm256_broadcast_sd(Ptr)
674 Возвращает Result
```

<a id="sym-1221632"></a>

## VectorLoad64Bits

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 677 · function

```
VectorRegister4i VectorLoad64Bits(const void * Ptr)
```

AST · строки 677–680

```
679 Возвращает _mm_loadu_si64((__m128i *)Ptr)
```

<a id="sym-1221633"></a>

## VectorLoadFloat2

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 688 · function

```
VectorRegister4Float VectorLoadFloat2(const float * Ptr)
```

Возвращает результат _mm_setr_ps с аргументами Ptr[0], Ptr[1], Ptr[0], Ptr[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 688–694

```
693 Возвращает _mm_setr_ps(Ptr[0], Ptr[1], Ptr[0], Ptr[1])
```

<a id="sym-1221634"></a>

## VectorLoadFloat2

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 696 · function

```
VectorRegister4Double VectorLoadFloat2(const double * Ptr)
```

AST · строки 696–707

```
698 Объявляет — VectorRegister4Double Result;
699 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
700   Записывает в Result.XY значение _mm_loadu_pd(Ptr)
701   Записывает в Result.ZW значение Result.XY
702   Ветка препроцессора — #else
703     Объявляет — const __m128d Temp = _mm_loadu_pd(Ptr);
704     Записывает в Result значение _mm256_set_m128d(Temp, Temp)
706 Возвращает Result
```

<a id="sym-1221635"></a>

## VectorLoadTwoPairsFloat

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 717 · function

```
VectorRegister4Float VectorLoadTwoPairsFloat(const float * Ptr1,const float * Ptr2)
```

AST · строки 717–723

```
720 Объявляет — __m128 Ret = _mm_castpd_ps(_mm_load_sd(reinterpret_cast<const double*>(Ptr1)));
721 Записывает в Ret значение _mm_loadh_pi(Ret, (__m64 const*)(Ptr2))
722 Возвращает Ret
```

<a id="sym-1221636"></a>

## VectorLoadTwoPairsFloat

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 725 · function

```
VectorRegister4Double VectorLoadTwoPairsFloat(const double * Ptr1,const double * Ptr2)
```

AST · строки 725–735

```
727 Объявляет — VectorRegister4Double Result;
728 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
729   Записывает в Result.XY значение _mm_loadu_pd(Ptr1)
730   Записывает в Result.ZW значение _mm_loadu_pd(Ptr2)
731   Ветка препроцессора — #else
732     Записывает в Result значение _mm256_loadu2_m128d(Ptr2, Ptr1)
734 Возвращает Result
```

<a id="sym-1221637"></a>

## VectorSetFloat1

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 743 · function

```
VectorRegister4Float VectorSetFloat1(float F)
```

Возвращает результат _mm_set1_ps с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 743–746

```
745 Возвращает _mm_set1_ps(F)
```

<a id="sym-1221638"></a>

## VectorSetFloat1

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 748 · function

```
VectorRegister4Double VectorSetFloat1(double D)
```

AST · строки 748–758

```
750 Объявляет — VectorRegister4Double Result;
751 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
752   Записывает в Result.XY значение _mm_set1_pd(D)
753   Записывает в Result.ZW значение Result.XY
754   Ветка препроцессора — #else
755     Записывает в Result значение _mm256_set1_pd(D)
757 Возвращает Result
```

<a id="sym-1221639"></a>

## VectorStore

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 766 · function

```
void VectorStore(VectorRegister4Float Vec,float * Ptr)
```

Передаёт управление _mm_storeu_ps с аргументами Ptr, Vec. Сам вызов записан как отдельная инструкция.

AST · строки 766–769

```
768 Вызывает _mm_storeu_ps(Ptr, Vec)
```

<a id="sym-1221640"></a>

## VectorStore

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 771 · function

```
void VectorStore(VectorRegister4Double Vec,double * Dst)
```

AST · строки 771–779

```
773 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
774   Вызывает _mm_storeu_pd(Dst, Vec.XY)
775   Вызывает _mm_storeu_pd(Dst + 2, Vec.ZW)
776   Ветка препроцессора — #else
777     Вызывает _mm256_storeu_pd(Dst, Vec)
```

<a id="sym-1221641"></a>

## VectorStore16

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 787 · function

```
void VectorStore16(VectorRegister4x4Float Vec,float * Ptr)
```

AST · строки 787–793

```
789 Вызывает VectorStore(Vec.val[0], Ptr)
790 Вызывает VectorStore(Vec.val[1], Ptr + 4)
791 Вызывает VectorStore(Vec.val[2], Ptr + 8)
792 Вызывает VectorStore(Vec.val[3], Ptr + 12)
```

<a id="sym-1221642"></a>

## VectorStoreAligned

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 801 · function

```
void VectorStoreAligned(VectorRegister4Float Vec,float * Dst)
```

Передаёт управление _mm_store_ps с аргументами Dst, Vec. Сам вызов записан как отдельная инструкция.

AST · строки 801–804

```
803 Вызывает _mm_store_ps(Dst, Vec)
```

<a id="sym-1221643"></a>

## VectorStoreAligned

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 806 · function

```
void VectorStoreAligned(VectorRegister4Double Vec,double * Dst)
```

AST · строки 806–815

```
808 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
809   Вызывает _mm_store_pd(Dst, Vec.XY)
810   Вызывает _mm_store_pd(Dst + 2, Vec.ZW)
811   Ветка препроцессора — #else
813     Вызывает _mm256_storeu_pd(Dst, Vec)
```

<a id="sym-1221644"></a>

## VectorStoreAlignedStreamed

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 824 · function

```
void VectorStoreAlignedStreamed(VectorRegister4Float Vec,float * Dst)
```

Передаёт управление _mm_stream_ps с аргументами Dst, Vec. Сам вызов записан как отдельная инструкция.

AST · строки 824–827

```
826 Вызывает _mm_stream_ps(Dst, Vec)
```

<a id="sym-1221645"></a>

## VectorStoreAlignedStreamed

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 829 · function

```
void VectorStoreAlignedStreamed(VectorRegister4Double Vec,double * Dst)
```

AST · строки 829–839

```
831 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
832   Вызывает _mm_stream_pd(Dst, Vec.XY)
833   Вызывает _mm_stream_pd(Dst + 2, Vec.ZW)
834   Ветка препроцессора — #else
836     Вызывает _mm_stream_pd(Dst, Vec.XY)
837     Вызывает _mm_stream_pd(Dst + 2, Vec.ZW)
```

<a id="sym-1221646"></a>

## VectorStoreFloat3

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 847 · function

```
void VectorStoreFloat3(VectorRegister4Float Vec,float * Ptr)
```

AST · строки 847–852

```
849 Объявляет — VectorRegister4Float Tmp = Vec;
850 Вызывает _mm_storel_pi((__m64*)(Ptr), Tmp)
851 Вызывает _mm_store_ss(&Ptr[2], _mm_movehl_ps(Tmp, Tmp))
```

<a id="sym-1221647"></a>

## VectorStoreFloat3

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 854 · function

```
void VectorStoreFloat3(VectorRegister4Double Vec,double * Dst)
```

AST · строки 854–863

```
856 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
857   Вызывает _mm_storeu_pd(Dst, Vec.XY)
858   Вызывает _mm_store_sd(Dst + 2, Vec.ZW)
859   Ветка препроцессора — #else
860     Вызывает _mm_storeu_pd(Dst, Vec.XY)
861     Вызывает _mm_store_sd(Dst + 2, Vec.ZW)
```

<a id="sym-1221648"></a>

## VectorStoreFloat1

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 871 · function

```
void VectorStoreFloat1(VectorRegister4Float Vec,float * Ptr)
```

Передаёт управление _mm_store_ss с аргументами Ptr, Vec. Сам вызов записан как отдельная инструкция.

AST · строки 871–874

```
873 Вызывает _mm_store_ss(Ptr, Vec)
```

<a id="sym-1221649"></a>

## VectorStoreFloat1

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 876 · function

```
void VectorStoreFloat1(VectorRegister4Double Vec,double * Dst)
```

Передаёт управление _mm_store_sd с аргументами Dst, Vec.XY. Сам вызов записан как отдельная инструкция.

AST · строки 876–879

```
878 Вызывает _mm_store_sd(Dst, Vec.XY)
```

<a id="sym-1221650"></a>

## SSEPermuteHelpers::SelectVectorSwizzle2

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 896 · function

```
VectorRegister2Double SSEPermuteHelpers::SelectVectorSwizzle2(VectorRegister4Double Vec)
```

AST · строки 896–924

```
898 Если (Index0 <= 1)
900   Если (Index1 <= 1)
903     Возвращает _mm_shuffle_pd(Vec.GetXY(), Vec.GetXY(), SHUFFLEMASK2(Index0, Index1))
905   Иначе
908     Возвращает _mm_shuffle_pd(Vec.GetXY(), Vec.GetZW(), SHUFFLEMASK2(Index0, Index1 - 2))
911 Иначе
913   Если (Index1 <= 1)
916     Возвращает _mm_shuffle_pd(Vec.GetZW(), Vec.GetXY(), SHUFFLEMASK2(Index0 - 2, Index1))
918   Иначе
921     Возвращает _mm_shuffle_pd(Vec.GetZW(), Vec.GetZW(), SHUFFLEMASK2(Index0 - 2, Index1 - 2))
```

<a id="sym-1221651"></a>

## SSEPermuteHelpers::SelectVectorSwizzle2

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 926 · function

```
VectorRegister2Double SSEPermuteHelpers::SelectVectorSwizzle2(VectorRegister4Double Vec)
```

Возвращает результат Vec.GetXY без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 926–926

```
926 Возвращает Vec.GetXY()
```

<a id="sym-1221652"></a>

## SSEPermuteHelpers::SelectVectorSwizzle2

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 927 · function

```
VectorRegister2Double SSEPermuteHelpers::SelectVectorSwizzle2(VectorRegister4Double Vec)
```

Возвращает результат Vec.GetZW без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 927–927

```
927 Возвращает Vec.GetZW()
```

<a id="sym-1221653"></a>

## SSEPermuteHelpers::SelectVectorSwizzle2

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 931 · function

```
VectorRegister2Double SSEPermuteHelpers::SelectVectorSwizzle2(VectorRegister4Double Vec)
```

Границы Ctags · строки 931–931

```
931 Возвращает _mm_blend_pd(Vec.GetXY(), Vec.GetZW(), SHUFFLEMASK2(0, 1))
```

<a id="sym-1221654"></a>

## SSEPermuteHelpers::SelectVectorSwizzle2

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 932 · function

```
VectorRegister2Double SSEPermuteHelpers::SelectVectorSwizzle2(VectorRegister4Double Vec)
```

Границы Ctags · строки 932–932

```
932 Возвращает _mm_blend_pd(Vec.GetZW(), Vec.GetXY(), SHUFFLEMASK2(0, 1))
```

<a id="sym-1221655"></a>

## SSEPermuteHelpers::PERMUTE_LANE_MASK

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 939 · function

```
int SSEPermuteHelpers::PERMUTE_LANE_MASK(int A,int B)
```

AST · строки 939–939

```
939 Возвращает (A == 0 ? 0x00 : 0x01) | (B == 0 ? (0x02 << 4) : (0x03 << 4))
```

<a id="sym-1221656"></a>

## SSEPermuteHelpers::PermuteLanes

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 942 · function

```
VectorRegister4Double SSEPermuteHelpers::PermuteLanes(VectorRegister4Double Vec)
```

AST · строки 942–946

```
944 Операция — static_assert(Lane0 >= 0 && Lane0 <= 1 && Lane1 >= 0 && Lane1 <= 1, "Invalid Index");
945 Возвращает _mm256_permute2f128_pd(Vec, Vec, PERMUTE_LANE_MASK(Lane0, Lane1))
```

<a id="sym-1221657"></a>

## SSEPermuteHelpers::PermuteLanes

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 949 · function

```
VectorRegister4Double SSEPermuteHelpers::PermuteLanes(VectorRegister4Double Vec)
```

Границы Ctags · строки 949–949

```
949 Возвращает Vec
```

<a id="sym-1221658"></a>

## SSEPermuteHelpers::PermuteLanes

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 953 · function

```
VectorRegister4Double SSEPermuteHelpers::PermuteLanes(VectorRegister4Double Vec)
```

Границы Ctags · строки 953–953

```
953 Возвращает _mm256_insertf128_pd(Vec, Vec.GetXY(), 1)
```

<a id="sym-1221659"></a>

## SSEPermuteHelpers::PermuteLanes

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 954 · function

```
VectorRegister4Double SSEPermuteHelpers::PermuteLanes(VectorRegister4Double Vec)
```

Границы Ctags · строки 954–954

```
954 Возвращает _mm256_setr_m128d(Vec.GetZW(), Vec.GetXY())
```

<a id="sym-1221660"></a>

## SSEPermuteHelpers::PermuteLanes

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 955 · function

```
VectorRegister4Double SSEPermuteHelpers::PermuteLanes(VectorRegister4Double Vec)
```

Границы Ctags · строки 955–955

```
955 Возвращает _mm256_insertf128_pd(Vec, Vec.GetZW(), 0)
```

<a id="sym-1221661"></a>

## SSEPermuteHelpers::PERMUTE_MASK

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 962 · function

```
int SSEPermuteHelpers::PERMUTE_MASK(int A,int B,int C,int D)
```

AST · строки 962–962

```
962 Возвращает ((A == 1 ? (1 << 0) : 0) | (B == 1 ? (1 << 1) : 0) | (C == 3 ? (1 << 2) : 0) | (D == 3 ? (1 << 3) : 0))
```

<a id="sym-1221662"></a>

## SSEPermuteHelpers::SelectVectorSwizzle

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 965 · function

```
VectorRegister4Double SSEPermuteHelpers::SelectVectorSwizzle(VectorRegister4Double Vec)
```

AST · строки 965–1002

```
967 Если (InLane0(Index0, Index1) && InLane1(Index2, Index3))
970   Возвращает _mm256_permute_pd(Vec, PERMUTE_MASK(Index0, Index1, Index2, Index3))
972 Иначе
972   Если (InLane1(Index0, Index1) && InLane0(Index2, Index3))
976     Возвращает SelectVectorSwizzle<Index0 - 2, Index1 - 2, Index2 + 2, Index3 + 2>(PermuteLanes<1, 0>(Vec))
978   Иначе
978     Если (InLane0(Index0, Index1) && InLane0(Index2, Index3))
982       Возвращает SelectVectorSwizzle<Index0, Index1, Index2 + 2, Index3 + 2>(PermuteLanes<0, 0>(Vec))
984     Иначе
984       Если (InLane1(Index0, Index1) && InLane1(Index2, Index3))
988         Возвращает SelectVectorSwizzle<Index0 - 2, Index1 - 2, Index2, Index3>(PermuteLanes<1, 1>(Vec))
990       Иначе
993         Ветка препроцессора — #if UE_PLATFORM_MATH_USE_AVX_2
994           Возвращает _mm256_permute4x64_pd(Vec, SHUFFLEMASK(Index0, Index1, Index2, Index3))
995           Ветка препроцессора — #else
996             Возвращает VectorRegister4Double( SelectVectorSwizzle2<Index0, Index1>(Vec), SelectVectorSwizzle2<Index2, Index3>(Vec) )
```

<a id="sym-1221663"></a>

## SSEPermuteHelpers::SelectVectorSwizzle

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1007 · function

```
VectorRegister4Double SSEPermuteHelpers::SelectVectorSwizzle(VectorRegister4Double Vec)
```

Возвращает результат _mm256_movedup_pd с аргументами Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1007–1007

```
1007 Возвращает _mm256_movedup_pd(Vec)
```

<a id="sym-1221664"></a>

## SSEPermuteHelpers::SelectVectorSwizzle

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1008 · function

```
VectorRegister4Double SSEPermuteHelpers::SelectVectorSwizzle(VectorRegister4Double Vec)
```

Границы Ctags · строки 1008–1008

```
1008 Возвращает Vec
```

<a id="sym-1221665"></a>

## SSEPermuteHelpers::SelectVectorSwizzle

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1009 · function

```
VectorRegister4Double SSEPermuteHelpers::SelectVectorSwizzle(VectorRegister4Double Vec)
```

Границы Ctags · строки 1009–1009

```
1009 Возвращает PermuteLanes<1, 0>(Vec)
```

<a id="sym-1221666"></a>

## SSEPermuteHelpers::SelectVectorSwizzle

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1010 · function

```
VectorRegister4Double SSEPermuteHelpers::SelectVectorSwizzle(VectorRegister4Double Vec)
```

Границы Ctags · строки 1010–1010

```
1010 Возвращает PermuteLanes<0, 0>(Vec)
```

<a id="sym-1221667"></a>

## SSEPermuteHelpers::SelectVectorSwizzle

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1011 · function

```
VectorRegister4Double SSEPermuteHelpers::SelectVectorSwizzle(VectorRegister4Double Vec)
```

Границы Ctags · строки 1011–1011

```
1011 Возвращает PermuteLanes<1, 1>(Vec)
```

<a id="sym-1221668"></a>

## SSEPermuteHelpers::VectorSwizzleTemplate

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1017 · function

```
VectorRegister4Double SSEPermuteHelpers::VectorSwizzleTemplate(VectorRegister4Double Vec)
```

AST · строки 1017–1029

```
1019 Операция — static_assert(Index0 >= 0 && Index0 <= 3 && Index1 >= 0 && Index1 <= 3 && Index2 >= 0 && Index2 <= 3 && Index3 >= 0 && Index3 <= 3, "Invalid Index");
1021 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_AVX
1022   Возвращает SelectVectorSwizzle<Index0, Index1, Index2, Index3>(Vec)
1023   Ветка препроцессора — #else
1024     Возвращает VectorRegister4Double( SelectVectorSwizzle2<Index0, Index1>(Vec), SelectVectorSwizzle2<Index2, Index3>(Vec) )
```

<a id="sym-1221669"></a>

## SSEPermuteHelpers::VectorSwizzleTemplate

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1032 · function

```
VectorRegister4Double SSEPermuteHelpers::VectorSwizzleTemplate(VectorRegister4Double Vec)
```

Границы Ctags · строки 1032–1032

```
1032 Возвращает Vec
```

<a id="sym-1221670"></a>

## SSEPermuteHelpers::VectorReplicateImpl2

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1039 · function

```
VectorRegister2Double SSEPermuteHelpers::VectorReplicateImpl2(VectorRegister2Double Vec)
```

AST · строки 1039–1043

```
1042 Возвращает _mm_shuffle_pd(Vec, Vec, SHUFFLEMASK2(Index, Index))
```

<a id="sym-1221671"></a>

## SSEPermuteHelpers::VectorReplicateImpl4

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1047 · function

```
VectorRegister4Double SSEPermuteHelpers::VectorReplicateImpl4(VectorRegister4Double Vec)
```

AST · строки 1047–1059

```
1049 Если (Index <= 1)
1051   Объявляет — VectorRegister2Double Temp = VectorReplicateImpl2<Index>(Vec.GetXY());
1052   Возвращает VectorRegister4Double(Temp, Temp)
1054 Иначе
1056   Объявляет — VectorRegister2Double Temp = VectorReplicateImpl2<Index - 2>(Vec.GetZW());
1057   Возвращает VectorRegister4Double(Temp, Temp)
```

<a id="sym-1221672"></a>

## SSEPermuteHelpers::VectorReplicateTemplate

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1065 · function

```
VectorRegister4Double SSEPermuteHelpers::VectorReplicateTemplate(VectorRegister4Double Vec)
```

AST · строки 1065–1074

```
1067 Операция — static_assert(Index >= 0 && Index <= 3, "Invalid Index");
1069 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_AVX_2
1070   Возвращает VectorSwizzleTemplate<Index, Index, Index, Index>(Vec)
1071   Ветка препроцессора — #else
1072     Возвращает VectorReplicateImpl4<Index>(Vec)
```

<a id="sym-1221673"></a>

## SSEPermuteHelpers::ShuffleLanes

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1086 · function

```
VectorRegister4Double SSEPermuteHelpers::ShuffleLanes(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1086–1090

```
1088 Операция — static_assert(Lane0 >= 0 && Lane0 <= 1 && Lane1 >= 0 && Lane1 <= 1, "Invalid Index");
1089 Возвращает _mm256_permute2f128_pd(Vec1, Vec2, PERMUTE_LANE_MASK(Lane0, Lane1))
```

<a id="sym-1221674"></a>

## SSEPermuteHelpers::ShuffleLanes

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1093 · function

```
VectorRegister4Double SSEPermuteHelpers::ShuffleLanes(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

Возвращает результат _mm256_blend_pd с аргументами Vec1, Vec2, 0b1100. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1093–1093

```
1093 Возвращает _mm256_blend_pd(Vec1, Vec2, 0b1100)
```

<a id="sym-1221675"></a>

## SSEPermuteHelpers::ShuffleLanes

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1097 · function

```
VectorRegister4Double SSEPermuteHelpers::ShuffleLanes(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

Границы Ctags · строки 1097–1097

```
1097 Возвращает _mm256_insertf128_pd(Vec1, Vec2.GetXY(), 1)
```

<a id="sym-1221676"></a>

## SSEPermuteHelpers::ShuffleLanes

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1098 · function

```
VectorRegister4Double SSEPermuteHelpers::ShuffleLanes(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

Границы Ctags · строки 1098–1098

```
1098 Возвращает _mm256_setr_m128d(Vec1.GetZW(), Vec2.GetXY())
```

<a id="sym-1221677"></a>

## SSEPermuteHelpers::ShuffleLanes

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1099 · function

```
VectorRegister4Double SSEPermuteHelpers::ShuffleLanes(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

Границы Ctags · строки 1099–1099

```
1099 Возвращает _mm256_insertf128_pd(Vec2, Vec1.GetZW(), 0)
```

<a id="sym-1221678"></a>

## SSEPermuteHelpers::SelectVectorShuffle

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1110 · function

```
VectorRegister4Double SSEPermuteHelpers::SelectVectorShuffle(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1110–1155

```
1112 Если (InLane0(Index0, Index1) && InLane1(Index2, Index3))
1115   Объявляет — const VectorRegister4Double Blended = ShuffleLanes<0, 1>(Vec1, Vec2);
1116   Возвращает VectorSwizzleTemplate<Index0, Index1, Index2, Index3>(Blended)
1118 Иначе
1118   Если (InLane1(Index0, Index1) && InLane0(Index2, Index3))
1121     Объявляет — const VectorRegister4Double Blended = ShuffleLanes<1, 0>(Vec1, Vec2);
1122     Возвращает VectorSwizzleTemplate<Index0 - 2, Index1 - 2, Index2 + 2, Index3 + 2>(Blended)
1124   Иначе
1124     Если (InLane0(Index0, Index1) && InLane0(Index2, Index3))
1127       Объявляет — const VectorRegister4Double Blended = ShuffleLanes<0, 0>(Vec1, Vec2);
1128       Возвращает VectorSwizzleTemplate<Index0, Index1, Index2 + 2, Index3 + 2>(Blended)
1130     Иначе
1130       Если (InLane1(Index0, Index1) && InLane1(Index2, Index3))
1133         Объявляет — const VectorRegister4Double Blended = ShuffleLanes<1, 1>(Vec1, Vec2);
1134         Возвращает VectorSwizzleTemplate<Index0 - 2, Index1 - 2, Index2, Index3>(Blended)
1136       Иначе
1136         Если (InSameLane(Index0, Index1) && OutOfLane(Index2, Index3))
1138           Объявляет — const VectorRegister4Double Vec1_XY = VectorSwizzleTemplate<Index0, Index1, 2, 3>(Vec1);
1139           Объявляет — const VectorRegister2Double Vec2_ZW = SelectVectorSwizzle2<Index2, Index3>(Vec2);
1140           Возвращает _mm256_insertf128_pd(Vec1_XY, Vec2_ZW, 0x1)
1142         Иначе
1142           Если (OutOfLane(Index0, Index1) && InSameLane(Index2, Index3))
1144             Объявляет — const VectorRegister2Double Vec1_XY = SelectVectorSwizzle2<Index0, Index1>(Vec1);
1145             Объявляет — const VectorRegister4Double Vec2_ZW = VectorSwizzleTemplate<0, 1, Index2, Index3>(Vec2);
1146             Возвращает _mm256_insertf128_pd(Vec2_ZW, Vec1_XY, 0x0)
1148           Иначе
1150             Возвращает VectorRegister4Double( SelectVectorSwizzle2<Index0, Index1>(Vec1), SelectVectorSwizzle2<Index2, Index3>(Vec2) )
```

<a id="sym-1221679"></a>

## SSEPermuteHelpers::SelectVectorShuffle

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1159 · function

```
VectorRegister4Double SSEPermuteHelpers::SelectVectorShuffle(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

Границы Ctags · строки 1159–1159

```
1159 Возвращает ShuffleLanes<0, 0>(Vec1, Vec2)
```

<a id="sym-1221680"></a>

## SSEPermuteHelpers::SelectVectorShuffle

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1160 · function

```
VectorRegister4Double SSEPermuteHelpers::SelectVectorShuffle(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

Границы Ctags · строки 1160–1160

```
1160 Возвращает ShuffleLanes<0, 1>(Vec1, Vec2)
```

<a id="sym-1221681"></a>

## SSEPermuteHelpers::SelectVectorShuffle

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1161 · function

```
VectorRegister4Double SSEPermuteHelpers::SelectVectorShuffle(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

Границы Ctags · строки 1161–1161

```
1161 Возвращает ShuffleLanes<1, 0>(Vec1, Vec2)
```

<a id="sym-1221682"></a>

## SSEPermuteHelpers::SelectVectorShuffle

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1162 · function

```
VectorRegister4Double SSEPermuteHelpers::SelectVectorShuffle(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

Границы Ctags · строки 1162–1162

```
1162 Возвращает ShuffleLanes<1, 1>(Vec1, Vec2)
```

<a id="sym-1221683"></a>

## SSEPermuteHelpers::SelectVectorShuffle

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1168 · function

```
VectorRegister4Double SSEPermuteHelpers::SelectVectorShuffle(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1168–1174

```
1170 Возвращает VectorRegister4Double( SelectVectorSwizzle2<Index0, Index1>(Vec1), SelectVectorSwizzle2<Index2, Index3>(Vec2) )
```

<a id="sym-1221684"></a>

## SSEPermuteHelpers::VectorShuffleTemplate

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1182 · function

```
VectorRegister4Double SSEPermuteHelpers::VectorShuffleTemplate(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1182–1186

```
1184 Операция — static_assert(Index0 >= 0 && Index0 <= 3 && Index1 >= 0 && Index1 <= 3 && Index2 >= 0 && Index2 <= 3 && Index3 >= 0 && Index3 <= 3, "Invalid Index");
1185 Возвращает SelectVectorShuffle<Index0, Index1, Index2, Index3>(Vec1, Vec2)
```

<a id="sym-1221685"></a>

## SSEPermuteHelpers::VectorSwizzleTemplate

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1193 · function

```
VectorRegister4Float SSEPermuteHelpers::VectorSwizzleTemplate(VectorRegister4Float Vec)
```

AST · строки 1193–1197

```
1195 Объявляет — VectorRegister4Float Result = _mm_shuffle_ps(Vec, Vec, SHUFFLEMASK(Index0, Index1, Index2, Index3));
1196 Возвращает Result
```

<a id="sym-1221686"></a>

## SSEPermuteHelpers::VectorSwizzleTemplate

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1202 · function

```
VectorRegister4Float SSEPermuteHelpers::VectorSwizzleTemplate(VectorRegister4Float Vec)
```

Границы Ctags · строки 1202–1202

```
1202 Возвращает Vec
```

<a id="sym-1221687"></a>

## SSEPermuteHelpers::VectorSwizzleTemplate

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1203 · function

```
VectorRegister4Float SSEPermuteHelpers::VectorSwizzleTemplate(VectorRegister4Float Vec)
```

Возвращает результат _mm_movelh_ps с аргументами Vec, Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1203–1203

```
1203 Возвращает _mm_movelh_ps(Vec, Vec)
```

<a id="sym-1221688"></a>

## SSEPermuteHelpers::VectorSwizzleTemplate

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1204 · function

```
VectorRegister4Float SSEPermuteHelpers::VectorSwizzleTemplate(VectorRegister4Float Vec)
```

Возвращает результат _mm_movehl_ps с аргументами Vec, Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1204–1204

```
1204 Возвращает _mm_movehl_ps(Vec, Vec)
```

<a id="sym-1221689"></a>

## SSEPermuteHelpers::VectorSwizzleTemplate

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1205 · function

```
VectorRegister4Float SSEPermuteHelpers::VectorSwizzleTemplate(VectorRegister4Float Vec)
```

Возвращает результат _mm_unpacklo_ps с аргументами Vec, Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1205–1205

```
1205 Возвращает _mm_unpacklo_ps(Vec, Vec)
```

<a id="sym-1221690"></a>

## SSEPermuteHelpers::VectorSwizzleTemplate

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1206 · function

```
VectorRegister4Float SSEPermuteHelpers::VectorSwizzleTemplate(VectorRegister4Float Vec)
```

Возвращает результат _mm_unpackhi_ps с аргументами Vec, Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1206–1206

```
1206 Возвращает _mm_unpackhi_ps(Vec, Vec)
```

<a id="sym-1221691"></a>

## SSEPermuteHelpers::VectorSwizzleTemplate

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1209 · function

```
VectorRegister4Float SSEPermuteHelpers::VectorSwizzleTemplate(VectorRegister4Float Vec)
```

Возвращает результат _mm_moveldup_ps с аргументами Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1209–1209

```
1209 Возвращает _mm_moveldup_ps(Vec)
```

<a id="sym-1221692"></a>

## SSEPermuteHelpers::VectorSwizzleTemplate

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1210 · function

```
VectorRegister4Float SSEPermuteHelpers::VectorSwizzleTemplate(VectorRegister4Float Vec)
```

Возвращает результат _mm_movehdup_ps с аргументами Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1210–1210

```
1210 Возвращает _mm_movehdup_ps(Vec)
```

<a id="sym-1221693"></a>

## SSEPermuteHelpers::VectorSwizzleTemplate

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1214 · function

```
VectorRegister4Float SSEPermuteHelpers::VectorSwizzleTemplate(VectorRegister4Float Vec)
```

Возвращает результат _mm_broadcastss_ps с аргументами Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1214–1214

```
1214 Возвращает _mm_broadcastss_ps(Vec)
```

<a id="sym-1221694"></a>

## SSEPermuteHelpers::VectorReplicateTemplate

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1220 · function

```
VectorRegister4Float SSEPermuteHelpers::VectorReplicateTemplate(VectorRegister4Float Vec)
```

AST · строки 1220–1224

```
1222 Операция — static_assert(Index >= 0 && Index <= 3, "Invalid Index");
1223 Возвращает VectorSwizzleTemplate<Index, Index, Index, Index>(Vec)
```

<a id="sym-1221695"></a>

## SSEPermuteHelpers::VectorShuffleTemplate

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1229 · function

```
VectorRegister4Float SSEPermuteHelpers::VectorShuffleTemplate(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

AST · строки 1229–1233

```
1231 Операция — static_assert(Index0 >= 0 && Index0 <= 3 && Index1 >= 0 && Index1 <= 3 && Index2 >= 0 && Index2 <= 3 && Index3 >= 0 && Index3 <= 3, "Invalid Index");
1232 Возвращает _mm_shuffle_ps(Vec1, Vec2, SHUFFLEMASK(Index0, Index1, Index2, Index3))
```

<a id="sym-1221696"></a>

## SSEPermuteHelpers::VectorShuffleTemplate

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1236 · function

```
VectorRegister4Float SSEPermuteHelpers::VectorShuffleTemplate(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

Возвращает результат _mm_movelh_ps с аргументами Vec1, Vec2. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1236–1236

```
1236 Возвращает _mm_movelh_ps(Vec1, Vec2)
```

<a id="sym-1221697"></a>

## SSEPermuteHelpers::VectorShuffleTemplate

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1237 · function

```
VectorRegister4Float SSEPermuteHelpers::VectorShuffleTemplate(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

Возвращает результат _mm_movehl_ps с аргументами Vec2, Vec1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1237–1237

```
1237 Возвращает _mm_movehl_ps(Vec2, Vec1)
```

<a id="sym-1221698"></a>

## VectorAbs

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1287 · function

```
VectorRegister4Float VectorAbs(VectorRegister4Float Vec)
```

AST · строки 1287–1290

```
1289 Возвращает _mm_and_ps(Vec, GlobalVectorConstants::SignMask())
```

<a id="sym-1221699"></a>

## VectorAbs

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1292 · function

```
VectorRegister4Double VectorAbs(VectorRegister4Double Vec)
```

AST · строки 1292–1303

```
1294 Объявляет — VectorRegister4Double Result;
1295 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
1296   Объявляет — VectorRegister2Double DoubleSignMask2d = MakeVectorRegister2DoubleMask(~(uint64(1) << 63), ~(uint64(1) << 63));
1297   Записывает в Result.XY значение _mm_and_pd(Vec.XY, DoubleSignMask2d)
1298   Записывает в Result.ZW значение _mm_and_pd(Vec.ZW, DoubleSignMask2d)
1299   Ветка препроцессора — #else
1300     Записывает в Result значение _mm256_and_pd(Vec, GlobalVectorConstants::DoubleSignMask())
1302 Возвращает Result
```

<a id="sym-1221700"></a>

## VectorNegate

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1311 · function

```
VectorRegister4Float VectorNegate(VectorRegister4Float Vec)
```

AST · строки 1311–1314

```
1313 Возвращает _mm_sub_ps(_mm_setzero_ps(), Vec)
```

<a id="sym-1221701"></a>

## VectorNegate

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1316 · function

```
VectorRegister4Double VectorNegate(VectorRegister4Double Vec)
```

AST · строки 1316–1326

```
1318 Объявляет — VectorRegister4Double Result;
1319 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
1320   Записывает в Result.XY значение _mm_sub_pd(_mm_setzero_pd(), Vec.XY)
1321   Записывает в Result.ZW значение _mm_sub_pd(_mm_setzero_pd(), Vec.ZW)
1322   Ветка препроцессора — #else
1323     Записывает в Result значение _mm256_sub_pd(_mm256_setzero_pd(), Vec)
1325 Возвращает Result
```

<a id="sym-1221702"></a>

## VectorAdd

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1336 · function

```
VectorRegister4Float VectorAdd(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

Возвращает результат _mm_add_ps с аргументами Vec1, Vec2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1336–1339

```
1338 Возвращает _mm_add_ps(Vec1, Vec2)
```

<a id="sym-1221703"></a>

## VectorAdd

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1341 · function

```
VectorRegister4Double VectorAdd(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1341–1351

```
1343 Объявляет — VectorRegister4Double Result;
1344 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
1345   Записывает в Result.XY значение _mm_add_pd(Vec1.XY, Vec2.XY)
1346   Записывает в Result.ZW значение _mm_add_pd(Vec1.ZW, Vec2.ZW)
1347   Ветка препроцессора — #else
1348     Записывает в Result значение _mm256_add_pd(Vec1, Vec2)
1350 Возвращает Result
```

<a id="sym-1221704"></a>

## VectorSubtract

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1360 · function

```
VectorRegister4Float VectorSubtract(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

Возвращает результат _mm_sub_ps с аргументами Vec1, Vec2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1360–1363

```
1362 Возвращает _mm_sub_ps(Vec1, Vec2)
```

<a id="sym-1221705"></a>

## VectorSubtract

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1365 · function

```
VectorRegister4Double VectorSubtract(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1365–1375

```
1367 Объявляет — VectorRegister4Double Result;
1368 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
1369   Записывает в Result.XY значение _mm_sub_pd(Vec1.XY, Vec2.XY)
1370   Записывает в Result.ZW значение _mm_sub_pd(Vec1.ZW, Vec2.ZW)
1371   Ветка препроцессора — #else
1372     Записывает в Result значение _mm256_sub_pd(Vec1, Vec2)
1374 Возвращает Result
```

<a id="sym-1221706"></a>

## VectorMultiply

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1384 · function

```
VectorRegister4Float VectorMultiply(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

Возвращает результат _mm_mul_ps с аргументами Vec1, Vec2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1384–1387

```
1386 Возвращает _mm_mul_ps(Vec1, Vec2)
```

<a id="sym-1221707"></a>

## VectorMultiply

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1389 · function

```
VectorRegister4Double VectorMultiply(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1389–1399

```
1391 Объявляет — VectorRegister4Double Result;
1392 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
1393   Записывает в Result.XY значение _mm_mul_pd(Vec1.XY, Vec2.XY)
1394   Записывает в Result.ZW значение _mm_mul_pd(Vec1.ZW, Vec2.ZW)
1395   Ветка препроцессора — #else
1396     Записывает в Result значение _mm256_mul_pd(Vec1, Vec2)
1398 Возвращает Result
```

<a id="sym-1221708"></a>

## VectorMultiplyAdd

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1411 · function

```
VectorRegister4Float VectorMultiplyAdd(VectorRegister4Float A,VectorRegister4Float B,VectorRegister4Float C)
```

AST · строки 1411–1418

```
1413 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_FMA3
1414   Возвращает _mm_fmadd_ps(A, B, C)
1415   Ветка препроцессора — #else
1416     Возвращает VectorAdd(VectorMultiply(A, B), C)
```

<a id="sym-1221709"></a>

## VectorMultiplyAdd

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1420 · function

```
VectorRegister4Double VectorMultiplyAdd(VectorRegister4Double A,VectorRegister4Double B,VectorRegister4Double C)
```

AST · строки 1420–1432

```
1422 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_FMA3 && UE_PLATFORM_MATH_USE_AVX
1423   Возвращает _mm256_fmadd_pd(A, B, C)
1424   Ветка препроцессора — #elif UE_PLATFORM_MATH_USE_FMA3
1425     Объявляет — VectorRegister4Double Result;
1426     Записывает в Result.XY значение _mm_fmadd_pd(A.XY, B.XY, C.XY)
1427     Записывает в Result.ZW значение _mm_fmadd_pd(A.ZW, B.ZW, C.ZW)
1428     Возвращает Result
1429     Ветка препроцессора — #else
1430       Возвращает VectorAdd(VectorMultiply(A, B), C)
```

<a id="sym-1221710"></a>

## VectorNegateMultiplyAdd

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1442 · function

```
VectorRegister4Float VectorNegateMultiplyAdd(VectorRegister4Float A,VectorRegister4Float B,VectorRegister4Float C)
```

AST · строки 1442–1449

```
1444 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_FMA3
1445   Возвращает _mm_fnmadd_ps(A, B, C)
1446   Ветка препроцессора — #else
1447     Возвращает VectorSubtract(C, VectorMultiply(A, B))
```

<a id="sym-1221711"></a>

## VectorNegateMultiplyAdd

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1451 · function

```
VectorRegister4Double VectorNegateMultiplyAdd(VectorRegister4Double A,VectorRegister4Double B,VectorRegister4Double C)
```

AST · строки 1451–1463

```
1453 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_FMA3 && UE_PLATFORM_MATH_USE_AVX
1454   Возвращает _mm256_fnmadd_pd(A, B, C)
1455   Ветка препроцессора — #elif UE_PLATFORM_MATH_USE_FMA3
1456     Объявляет — VectorRegister4Double Result;
1457     Записывает в Result.XY значение _mm_fnmadd_pd(A.XY, B.XY, C.XY)
1458     Записывает в Result.ZW значение _mm_fnmadd_pd(A.ZW, B.ZW, C.ZW)
1459     Возвращает Result
1460     Ветка препроцессора — #else
1461       Возвращает VectorSubtract(C, VectorMultiply(A, B))
```

<a id="sym-1221712"></a>

## VectorDivide

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1473 · function

```
VectorRegister4Float VectorDivide(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

Возвращает результат _mm_div_ps с аргументами Vec1, Vec2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1473–1476

```
1475 Возвращает _mm_div_ps(Vec1, Vec2)
```

<a id="sym-1221713"></a>

## VectorDivide

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1478 · function

```
VectorRegister4Double VectorDivide(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1478–1488

```
1480 Объявляет — VectorRegister4Double Result;
1481 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
1482   Записывает в Result.XY значение _mm_div_pd(Vec1.XY, Vec2.XY)
1483   Записывает в Result.ZW значение _mm_div_pd(Vec1.ZW, Vec2.ZW)
1484   Ветка препроцессора — #else
1485     Записывает в Result значение _mm256_div_pd(Vec1, Vec2)
1487 Возвращает Result
```

<a id="sym-1221714"></a>

## SSEVectorHelperFuncs::InternalVectorDot3X

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1493 · function

```
VectorRegister4Float SSEVectorHelperFuncs::InternalVectorDot3X(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

AST · строки 1493–1506

```
1496 Объявляет — VectorRegister4Float Prod = VectorMultiply(Vec1, Vec2);
1498 Объявляет — VectorRegister4Float Shuf = VectorSwizzle(Prod, 1, 1, 3, 3);
1500 Объявляет — VectorRegister4Float Sum = VectorAdd(Prod, Shuf);
1502 Записывает в Shuf значение VectorSwizzle(Prod, 2, 3, 2, 3)
1504 Записывает в Sum значение VectorAdd(Sum, Shuf)
1505 Возвращает Sum
```

<a id="sym-1221715"></a>

## SSEVectorHelperFuncs::InternalVectorDot3X_Full

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1509 · function

```
VectorRegister4Double SSEVectorHelperFuncs::InternalVectorDot3X_Full(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1509–1523

```
1512 Объявляет — VectorRegister4Double Prod = VectorMultiply(Vec1, Vec2);
1514 Объявляет — VectorRegister4Double Shuf = VectorSwizzle(Prod, 1, 1, 3, 3);
1516 Объявляет — VectorRegister4Double Sum = VectorAdd(Prod, Shuf);
1518 Записывает в Shuf значение VectorSwizzle(Prod, 2, 3, 2, 3)
1520 Записывает в Sum значение VectorAdd(Sum, Shuf)
1522 Возвращает Sum
```

<a id="sym-1221716"></a>

## SSEVectorHelperFuncs::InternalVectorDot3X_Half

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1526 · function

```
VectorRegister2Double SSEVectorHelperFuncs::InternalVectorDot3X_Half(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1526–1547

```
1528 Объявляет — VectorRegister2Double T, A;
1531 Записывает в T значение _mm_mul_pd(Vec1.XY, Vec2.XY)
1534 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_FMA3
1535   Записывает в A значение _mm_fmadd_pd(Vec1.ZW, Vec2.ZW, T)
1536   Ветка препроцессора — #else
1537     Записывает в A значение _mm_add_pd(_mm_mul_pd(Vec1.ZW, Vec2.ZW), T)
1541 Записывает в T значение _mm_shuffle_pd(T, T, SHUFFLEMASK2(1, 0))
1544 Записывает в T значение _mm_add_pd(A, T)
1546 Возвращает T
```

<a id="sym-1221717"></a>

## VectorDot3Scalar

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1559 · function

```
float VectorDot3Scalar(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

AST · строки 1559–1562

```
1561 Возвращает VectorGetComponent(SSEVectorHelperFuncs::InternalVectorDot3X(Vec1, Vec2), 0)
```

<a id="sym-1221718"></a>

## VectorDot3Scalar

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1564 · function

```
double VectorDot3Scalar(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1564–1573

```
1566 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_AVX
1567   Возвращает VectorGetComponent(SSEVectorHelperFuncs::InternalVectorDot3X_Full(Vec1, Vec2), 0)
1568   Ветка препроцессора — #else
1569     Объявляет — VectorRegister2Double T = SSEVectorHelperFuncs::InternalVectorDot3X_Half(Vec1, Vec2);
1571     Возвращает _mm_cvtsd_f64(T)
```

<a id="sym-1221719"></a>

## VectorDot3

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1582 · function

```
VectorRegister4Float VectorDot3(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

AST · строки 1582–1585

```
1584 Возвращает VectorReplicate(SSEVectorHelperFuncs::InternalVectorDot3X(Vec1, Vec2), 0)
```

<a id="sym-1221720"></a>

## VectorDot3

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1587 · function

```
VectorRegister4Double VectorDot3(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1587–1598

```
1589 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_AVX
1590   Возвращает VectorReplicate(SSEVectorHelperFuncs::InternalVectorDot3X_Full(Vec1, Vec2), 0)
1591   Ветка препроцессора — #else
1592     Объявляет — VectorRegister2Double T = SSEVectorHelperFuncs::InternalVectorDot3X_Half(Vec1, Vec2);
1594     Записывает в T значение _mm_shuffle_pd(T, T, SHUFFLEMASK2(0, 0))
1596     Возвращает VectorRegister4Double(T, T)
```

<a id="sym-1221721"></a>

## VectorDot4

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1607 · function

```
VectorRegister4Float VectorDot4(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

AST · строки 1607–1615

```
1609 Объявляет — VectorRegister4Float R, T;
1610 Записывает в R значение VectorMultiply(Vec1, Vec2)
1611 Записывает в T значение VectorSwizzle(R, 1, 0, 3, 2)
1612 Записывает в R значение VectorAdd(R, T)
1613 Записывает в T значение VectorSwizzle(R, 2, 3, 0, 1)
1614 Возвращает VectorAdd(R, T)
```

<a id="sym-1221722"></a>

## VectorDot4

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1617 · function

```
VectorRegister4Double VectorDot4(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1617–1647

```
1619 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_AVX
1621   Объявляет — VectorRegister4Double R, T;
1622   Записывает в R значение VectorMultiply(Vec1, Vec2)
1623   Записывает в T значение VectorSwizzle(R, 1, 0, 3, 2)
1624   Записывает в R значение VectorAdd(R, T)
1625   Записывает в T значение VectorSwizzle(R, 2, 3, 0, 1)
1626   Возвращает VectorAdd(R, T)
1627   Ветка препроцессора — #else
1628     Объявляет — VectorRegister2Double T, A;
1631     Записывает в T значение _mm_mul_pd(Vec1.XY, Vec2.XY)
1634     Ветка препроцессора — #if UE_PLATFORM_MATH_USE_FMA3
1635       Записывает в A значение _mm_fmadd_pd(Vec1.ZW, Vec2.ZW, T)
1636       Ветка препроцессора — #else
1637         Записывает в A значение _mm_add_pd(_mm_mul_pd(Vec1.ZW, Vec2.ZW), T)
1641     Записывает в T значение _mm_shuffle_pd(A, A, SHUFFLEMASK2(1, 0))
1644     Записывает в T значение _mm_add_pd(A, T)
1645     Возвращает VectorRegister4Double(T, T)
```

<a id="sym-1221723"></a>

## VectorCompareEQ

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1656 · function

```
VectorRegister4Float VectorCompareEQ(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

Возвращает результат _mm_cmpeq_ps с аргументами Vec1, Vec2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1656–1659

```
1658 Возвращает _mm_cmpeq_ps(Vec1, Vec2)
```

<a id="sym-1221724"></a>

## VectorCompareEQ

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1661 · function

```
VectorRegister4Double VectorCompareEQ(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1661–1671

```
1663 Объявляет — VectorRegister4Double Result;
1664 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
1665   Записывает в Result.XY значение _mm_cmpeq_pd(Vec1.XY, Vec2.XY)
1666   Записывает в Result.ZW значение _mm_cmpeq_pd(Vec1.ZW, Vec2.ZW)
1667   Ветка препроцессора — #else
1668     Записывает в Result значение _mm256_cmp_pd(Vec1, Vec2, _CMP_EQ_OQ)
1670 Возвращает Result
```

<a id="sym-1221725"></a>

## VectorCompareNE

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1680 · function

```
VectorRegister4Float VectorCompareNE(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

Возвращает результат _mm_cmpneq_ps с аргументами Vec1, Vec2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1680–1683

```
1682 Возвращает _mm_cmpneq_ps(Vec1, Vec2)
```

<a id="sym-1221726"></a>

## VectorCompareNE

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1685 · function

```
VectorRegister4Double VectorCompareNE(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1685–1697

```
1687 Объявляет — VectorRegister4Double Result;
1688 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
1689   Записывает в Result.XY значение _mm_cmpneq_pd(Vec1.XY, Vec2.XY)
1690   Записывает в Result.ZW значение _mm_cmpneq_pd(Vec1.ZW, Vec2.ZW)
1691   Ветка препроцессора — #else
1694     Записывает в Result значение _mm256_cmp_pd(Vec1, Vec2, _CMP_NEQ_UQ)
1696 Возвращает Result
```

<a id="sym-1221727"></a>

## VectorCompareGT

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1706 · function

```
VectorRegister4Float VectorCompareGT(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

Возвращает результат _mm_cmpgt_ps с аргументами Vec1, Vec2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1706–1709

```
1708 Возвращает _mm_cmpgt_ps(Vec1, Vec2)
```

<a id="sym-1221728"></a>

## VectorCompareGT

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1711 · function

```
VectorRegister4Double VectorCompareGT(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1711–1721

```
1713 Объявляет — VectorRegister4Double Result;
1714 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
1715   Записывает в Result.XY значение _mm_cmpgt_pd(Vec1.XY, Vec2.XY)
1716   Записывает в Result.ZW значение _mm_cmpgt_pd(Vec1.ZW, Vec2.ZW)
1717   Ветка препроцессора — #else
1718     Записывает в Result значение _mm256_cmp_pd(Vec1, Vec2, _CMP_GT_OQ)
1720 Возвращает Result
```

<a id="sym-1221729"></a>

## VectorCompareGE

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1730 · function

```
VectorRegister4Float VectorCompareGE(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

Возвращает результат _mm_cmpge_ps с аргументами Vec1, Vec2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1730–1733

```
1732 Возвращает _mm_cmpge_ps(Vec1, Vec2)
```

<a id="sym-1221730"></a>

## VectorCompareGE

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1735 · function

```
VectorRegister4Double VectorCompareGE(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1735–1745

```
1737 Объявляет — VectorRegister4Double Result;
1738 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
1739   Записывает в Result.XY значение _mm_cmpge_pd(Vec1.XY, Vec2.XY)
1740   Записывает в Result.ZW значение _mm_cmpge_pd(Vec1.ZW, Vec2.ZW)
1741   Ветка препроцессора — #else
1742     Записывает в Result значение _mm256_cmp_pd(Vec1, Vec2, _CMP_GE_OQ)
1744 Возвращает Result
```

<a id="sym-1221731"></a>

## VectorCompareLT

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1754 · function

```
VectorRegister4Float VectorCompareLT(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

Возвращает результат _mm_cmplt_ps с аргументами Vec1, Vec2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1754–1757

```
1756 Возвращает _mm_cmplt_ps(Vec1, Vec2)
```

<a id="sym-1221732"></a>

## VectorCompareLT

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1759 · function

```
VectorRegister4Double VectorCompareLT(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1759–1769

```
1761 Объявляет — VectorRegister4Double Result;
1762 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
1763   Записывает в Result.XY значение _mm_cmplt_pd(Vec1.XY, Vec2.XY)
1764   Записывает в Result.ZW значение _mm_cmplt_pd(Vec1.ZW, Vec2.ZW)
1765   Ветка препроцессора — #else
1766     Записывает в Result значение _mm256_cmp_pd(Vec1, Vec2, _CMP_LT_OQ)
1768 Возвращает Result
```

<a id="sym-1221733"></a>

## VectorCompareLE

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1778 · function

```
VectorRegister4Float VectorCompareLE(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

Возвращает результат _mm_cmple_ps с аргументами Vec1, Vec2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1778–1781

```
1780 Возвращает _mm_cmple_ps(Vec1, Vec2)
```

<a id="sym-1221734"></a>

## VectorCompareLE

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1783 · function

```
VectorRegister4Double VectorCompareLE(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1783–1793

```
1785 Объявляет — VectorRegister4Double Result;
1786 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
1787   Записывает в Result.XY значение _mm_cmple_pd(Vec1.XY, Vec2.XY)
1788   Записывает в Result.ZW значение _mm_cmple_pd(Vec1.ZW, Vec2.ZW)
1789   Ветка препроцессора — #else
1790     Записывает в Result значение _mm256_cmp_pd(Vec1, Vec2, _CMP_LE_OQ)
1792 Возвращает Result
```

<a id="sym-1221735"></a>

## VectorSelect

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1805 · function

```
VectorRegister4Float VectorSelect(VectorRegister4Float Mask,VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

AST · строки 1805–1810

```
1809 Возвращает _mm_or_ps(_mm_and_ps(Mask, Vec1), _mm_andnot_ps(Mask, Vec2))
```

<a id="sym-1221736"></a>

## VectorSelect

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1812 · function

```
VectorRegister2Double VectorSelect(VectorRegister2Double Mask,VectorRegister2Double Vec1,VectorRegister2Double Vec2)
```

AST · строки 1812–1815

```
1814 Возвращает _mm_or_pd(_mm_and_pd(Mask, Vec1), _mm_andnot_pd(Mask, Vec2))
```

<a id="sym-1221737"></a>

## VectorSelect

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1817 · function

```
VectorRegister4Double VectorSelect(VectorRegister4Double Mask,VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1817–1827

```
1819 Объявляет — VectorRegister4Double Result;
1820 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
1821   Записывает в Result.XY значение VectorSelect(Mask.XY, Vec1.XY, Vec2.XY)
1822   Записывает в Result.ZW значение VectorSelect(Mask.ZW, Vec1.ZW, Vec2.ZW)
1823   Ветка препроцессора — #else
1824     Записывает в Result значение _mm256_or_pd(_mm256_and_pd(Mask, Vec1), _mm256_andnot_pd(Mask, Vec2))
1826 Возвращает Result
```

<a id="sym-1221738"></a>

## VectorBitwiseOr

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1836 · function

```
VectorRegister4Float VectorBitwiseOr(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

Возвращает результат _mm_or_ps с аргументами Vec1, Vec2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1836–1839

```
1838 Возвращает _mm_or_ps(Vec1, Vec2)
```

<a id="sym-1221739"></a>

## VectorBitwiseOr

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1841 · function

```
VectorRegister4Double VectorBitwiseOr(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1841–1851

```
1843 Объявляет — VectorRegister4Double Result;
1844 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
1845   Записывает в Result.XY значение _mm_or_pd(Vec1.XY, Vec2.XY)
1846   Записывает в Result.ZW значение _mm_or_pd(Vec1.ZW, Vec2.ZW)
1847   Ветка препроцессора — #else
1848     Записывает в Result значение _mm256_or_pd(Vec1, Vec2)
1850 Возвращает Result
```

<a id="sym-1221740"></a>

## VectorBitwiseAnd

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1860 · function

```
VectorRegister4Float VectorBitwiseAnd(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

Возвращает результат _mm_and_ps с аргументами Vec1, Vec2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1860–1863

```
1862 Возвращает _mm_and_ps(Vec1, Vec2)
```

<a id="sym-1221741"></a>

## VectorBitwiseAnd

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1865 · function

```
VectorRegister4Double VectorBitwiseAnd(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1865–1875

```
1867 Объявляет — VectorRegister4Double Result;
1868 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
1869   Записывает в Result.XY значение _mm_and_pd(Vec1.XY, Vec2.XY)
1870   Записывает в Result.ZW значение _mm_and_pd(Vec1.ZW, Vec2.ZW)
1871   Ветка препроцессора — #else
1872     Записывает в Result значение _mm256_and_pd(Vec1, Vec2)
1874 Возвращает Result
```

<a id="sym-1221742"></a>

## VectorBitwiseXor

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1884 · function

```
VectorRegister4Float VectorBitwiseXor(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

Возвращает результат _mm_xor_ps с аргументами Vec1, Vec2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1884–1887

```
1886 Возвращает _mm_xor_ps(Vec1, Vec2)
```

<a id="sym-1221743"></a>

## VectorBitwiseXor

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1889 · function

```
VectorRegister4Double VectorBitwiseXor(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1889–1899

```
1891 Объявляет — VectorRegister4Double Result;
1892 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
1893   Записывает в Result.XY значение _mm_xor_pd(Vec1.XY, Vec2.XY)
1894   Записывает в Result.ZW значение _mm_xor_pd(Vec1.ZW, Vec2.ZW)
1895   Ветка препроцессора — #else
1896     Записывает в Result значение _mm256_xor_pd(Vec1, Vec2)
1898 Возвращает Result
```

<a id="sym-1221744"></a>

## VectorCross

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1908 · function

```
VectorRegister4Float VectorCross(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

AST · строки 1908–1919

```
1911 Объявляет — VectorRegister4Float A = VectorSwizzle(Vec2, 1, 2, 0, 3);
1912 Объявляет — VectorRegister4Float B = VectorSwizzle(Vec1, 1, 2, 0, 3);
1914 Записывает в A значение VectorMultiply(A, Vec1)
1916 Записывает в A значение VectorNegateMultiplyAdd(B, Vec2, A)
1918 Возвращает VectorSwizzle(A, 1, 2, 0, 3)
```

<a id="sym-1221745"></a>

## VectorCross

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1921 · function

```
VectorRegister4Double VectorCross(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 1921–1932

```
1924 Объявляет — VectorRegister4Double A = VectorSwizzle(Vec2, 1, 2, 0, 3);
1925 Объявляет — VectorRegister4Double B = VectorSwizzle(Vec1, 1, 2, 0, 3);
1927 Записывает в A значение VectorMultiply(A, Vec1)
1929 Записывает в A значение VectorNegateMultiplyAdd(B, Vec2, A)
1931 Возвращает VectorSwizzle(A, 1, 2, 0, 3)
```

<a id="sym-1221746"></a>

## VectorPow

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1941 · function

```
VectorRegister4Float VectorPow(VectorRegister4Float Base,VectorRegister4Float Exponent)
```

AST · строки 1941–1956

```
1943 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML
1944   Возвращает _mm_pow_ps(Base, Exponent)
1945   Ветка препроцессора — #else
1947     Возвращает SSE::exp_ps(_mm_mul_ps(SSE::log_ps(Base), Exponent))
```

<a id="sym-1221747"></a>

## VectorPow

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1958 · function

```
VectorRegister4Double VectorPow(VectorRegister4Double Base,VectorRegister4Double Exponent)
```

AST · строки 1958–1974

```
1960 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML_AVX
1961   Возвращает _mm256_pow_pd(Base, Exponent)
1962   Ветка препроцессора — #elif UE_PLATFORM_MATH_USE_SVML
1963     Возвращает VectorRegister4Double(_mm_pow_pd(Base.XY, Exponent.XY), _mm_pow_pd(Base.ZW, Exponent.ZW))
1964     Ветка препроцессора — #else
1965       Объявляет — AlignedDouble4 Values(Base);
1966       Объявляет — AlignedDouble4 Exponents(Exponent);
1968       Записывает в Values[0] значение FMath::Pow(Values[0], Exponents[0])
1969       Записывает в Values[1] значение FMath::Pow(Values[1], Exponents[1])
1970       Записывает в Values[2] значение FMath::Pow(Values[2], Exponents[2])
1971       Записывает в Values[3] значение FMath::Pow(Values[3], Exponents[3])
1972       Возвращает Values.ToVectorRegister()
```

<a id="sym-1221748"></a>

## VectorSqrt

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1982 · function

```
VectorRegister4Float VectorSqrt(VectorRegister4Float Vec)
```

Возвращает результат _mm_sqrt_ps с аргументами Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1982–1985

```
1984 Возвращает _mm_sqrt_ps(Vec)
```

<a id="sym-1221749"></a>

## VectorSqrt

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 1987 · function

```
VectorRegister4Double VectorSqrt(VectorRegister4Double Vec)
```

AST · строки 1987–1994

```
1989 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_AVX
1990   Возвращает _mm256_sqrt_pd(Vec)
1991   Ветка препроцессора — #else
1992     Возвращает VectorRegister4Double(_mm_sqrt_pd(Vec.XY), _mm_sqrt_pd(Vec.ZW))
```

<a id="sym-1221750"></a>

## VectorReciprocalSqrtEstimate

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2002 · function

```
VectorRegister4Float VectorReciprocalSqrtEstimate(VectorRegister4Float Vec)
```

Возвращает результат _mm_rsqrt_ps с аргументами Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2002–2006

```
2005 Возвращает _mm_rsqrt_ps(Vec)
```

<a id="sym-1221751"></a>

## VectorReciprocalSqrt

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2014 · function

```
VectorRegister4Float VectorReciprocalSqrt(VectorRegister4Float Vec)
```

AST · строки 2014–2059

```
2016 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML && 0 // NOTE: DISABLED
2019   Возвращает _mm_invsqrt_ps(Vec)
2020   Ветка препроцессора — #else
2021     Возвращает VectorDivide(GlobalVectorConstants::FloatOne, VectorSqrt(Vec))
```

<a id="sym-1221752"></a>

## VectorReciprocalSqrt

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2061 · function

```
VectorRegister4Double VectorReciprocalSqrt(VectorRegister4Double Vec)
```

AST · строки 2061–2068

```
2063 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_AVX
2064   Возвращает VectorDivide(GlobalVectorConstants::DoubleOne, _mm256_sqrt_pd(Vec))
2065   Ветка препроцессора — #else
2066     Возвращает VectorDivide(GlobalVectorConstants::DoubleOne, VectorRegister4Double(_mm_sqrt_pd(Vec.XY), _mm_sqrt_pd(Vec.ZW)))
```

<a id="sym-1221753"></a>

## VectorReciprocalSqrtEstimate

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2070 · function

```
VectorRegister4Double VectorReciprocalSqrtEstimate(VectorRegister4Double Vec)
```

AST · строки 2070–2079

```
2072 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML_AVX
2073   Возвращает _mm256_invsqrt_pd(Vec)
2074   Ветка препроцессора — #elif UE_PLATFORM_MATH_USE_SVML
2075     Возвращает VectorRegister4Double(_mm_invsqrt_pd(Vec.XY), _mm_invsqrt_pd(Vec.ZW))
2076     Ветка препроцессора — #else
2077       Возвращает VectorReciprocalSqrt(Vec)
```

<a id="sym-1221754"></a>

## VectorReciprocalLen

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2088 · function

```
VectorRegister4Float VectorReciprocalLen(VectorRegister4Float Vector)
```

AST · строки 2088–2091

```
2090 Возвращает VectorReciprocalSqrt(VectorDot4(Vector, Vector))
```

<a id="sym-1221755"></a>

## VectorReciprocalLen

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2093 · function

```
VectorRegister4Double VectorReciprocalLen(VectorRegister4Double Vector)
```

AST · строки 2093–2096

```
2095 Возвращает VectorReciprocalSqrt(VectorDot4(Vector, Vector))
```

<a id="sym-1221756"></a>

## VectorReciprocalLenEstimate

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2104 · function

```
VectorRegister4Float VectorReciprocalLenEstimate(VectorRegister4Float Vector)
```

AST · строки 2104–2107

```
2106 Возвращает VectorReciprocalSqrtEstimate(VectorDot4(Vector, Vector))
```

<a id="sym-1221757"></a>

## VectorReciprocalLenEstimate

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2109 · function

```
VectorRegister4Double VectorReciprocalLenEstimate(VectorRegister4Double Vector)
```

AST · строки 2109–2112

```
2111 Возвращает VectorReciprocalSqrtEstimate(VectorDot4(Vector, Vector))
```

<a id="sym-1221758"></a>

## VectorReciprocalEstimate

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2121 · function

```
VectorRegister4Float VectorReciprocalEstimate(VectorRegister4Float Vec)
```

Возвращает результат _mm_rcp_ps с аргументами Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2121–2125

```
2124 Возвращает _mm_rcp_ps(Vec)
```

<a id="sym-1221759"></a>

## VectorReciprocal

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2133 · function

```
VectorRegister4Float VectorReciprocal(VectorRegister4Float Vec)
```

Возвращает результат VectorDivide с аргументами GlobalVectorConstants::FloatOne, Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2133–2167

```
2135 Возвращает VectorDivide(GlobalVectorConstants::FloatOne, Vec)
```

<a id="sym-1221760"></a>

## VectorReciprocal

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2169 · function

```
VectorRegister4Double VectorReciprocal(VectorRegister4Double Vec)
```

Возвращает результат VectorDivide с аргументами GlobalVectorConstants::DoubleOne, Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2169–2172

```
2171 Возвращает VectorDivide(GlobalVectorConstants::DoubleOne, Vec)
```

<a id="sym-1221761"></a>

## VectorReciprocalEstimate

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2174 · function

```
VectorRegister4Double VectorReciprocalEstimate(VectorRegister4Double Vec)
```

Возвращает результат VectorReciprocal с аргументами Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2174–2178

```
2177 Возвращает VectorReciprocal(Vec)
```

<a id="sym-1221762"></a>

## VectorMergeVecXYZ_VecW

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2187 · function

```
VectorRegister4Float VectorMergeVecXYZ_VecW(VectorRegister4Float VecXYZ,VectorRegister4Float VecW)
```

Возвращает результат _mm_blend_ps с аргументами VecXYZ, VecW, 0b1000. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2187–2190

```
2189 Возвращает _mm_blend_ps(VecXYZ, VecW, 0b1000)
```

<a id="sym-1221763"></a>

## VectorMergeVecXYZ_VecW

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2192 · function

```
VectorRegister4Double VectorMergeVecXYZ_VecW(VectorRegister4Double VecXYZ,VectorRegister4Double VecW)
```

AST · строки 2192–2195

```
2194 Возвращает VectorRegister4Double(VecXYZ.XY, _mm_move_sd(VecW.ZW, VecXYZ.ZW))
```

<a id="sym-1221764"></a>

## VectorSet_W0

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2203 · function

```
VectorRegister4Float VectorSet_W0(VectorRegister4Float Vec)
```

Возвращает результат _mm_insert_ps с аргументами Vec, Vec, 0x08. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2203–2206

```
2205 Возвращает _mm_insert_ps(Vec, Vec, 0x08)
```

<a id="sym-1221765"></a>

## VectorSet_W0

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2208 · function

```
VectorRegister4Double VectorSet_W0(VectorRegister4Double Vec)
```

AST · строки 2208–2218

```
2210 Объявляет — VectorRegister4Double Result;
2211 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
2212   Записывает в Result.XY значение Vec.XY
2213   Записывает в Result.ZW значение _mm_move_sd(_mm_setzero_pd(), Vec.ZW)
2214   Ветка препроцессора — #else
2215     Записывает в Result значение _mm256_blend_pd(Vec, VectorZeroDouble(), 0b1000)
2217 Возвращает Result
```

<a id="sym-1221766"></a>

## VectorSet_W1

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2226 · function

```
VectorRegister4Float VectorSet_W1(VectorRegister4Float Vec)
```

AST · строки 2226–2229

```
2228 Возвращает VectorMergeVecXYZ_VecW(Vec, VectorOneFloat())
```

<a id="sym-1221767"></a>

## VectorSet_W1

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2231 · function

```
VectorRegister4Double VectorSet_W1(VectorRegister4Double Vec)
```

AST · строки 2231–2241

```
2233 Объявляет — VectorRegister4Double Result;
2234 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
2235   Записывает в Result.XY значение Vec.XY
2236   Записывает в Result.ZW значение _mm_move_sd(GlobalVectorConstants::DoubleOne2d, Vec.ZW)
2237   Ветка препроцессора — #else
2238     Записывает в Result значение _mm256_blend_pd(Vec, VectorOneDouble(), 0b1000)
2240 Возвращает Result
```

<a id="sym-1221768"></a>

## VectorMatrixMultiply

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2250 · prototype

```
void VectorMatrixMultiply(FMatrix44f * Result,const FMatrix44f * Matrix1,const FMatrix44f * Matrix2)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197500)

Комментарий исходника

```
Multiplies two 4x4 matrices.

@param Result	Pointer to where the result should be stored
@param Matrix1	Pointer to the first matrix
@param Matrix2	Pointer to the second matrix
```

<a id="sym-1221769"></a>

## VectorMatrixMultiply

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2251 · prototype

```
void VectorMatrixMultiply(FMatrix44d * Result,const FMatrix44d * Matrix1,const FMatrix44d * Matrix2)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197501)

<a id="sym-1221770"></a>

## VectorMatrixInverse

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2261 · function

```
bool VectorMatrixInverse(FMatrix44d * DstMatrix,const FMatrix44d * SrcMatrix)
```

Возвращает результат FMath::MatrixInverse с аргументами DstMatrix,SrcMatrix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2261–2264

```
2263 Возвращает FMath::MatrixInverse(DstMatrix,SrcMatrix)
```

<a id="sym-1221771"></a>

## VectorMatrixInverse

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2265 · function

```
bool VectorMatrixInverse(FMatrix44f * DstMatrix,const FMatrix44f * SrcMatrix)
```

Возвращает результат FMath::MatrixInverse с аргументами DstMatrix,SrcMatrix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2265–2268

```
2267 Возвращает FMath::MatrixInverse(DstMatrix,SrcMatrix)
```

<a id="sym-1221772"></a>

## VectorTransformVector

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2277 · function

```
VectorRegister4Float VectorTransformVector(VectorRegister4Float VecP,const FMatrix44f * MatrixM)
```

AST · строки 2277–2294

```
2279 Объявляет — const VectorRegister4Float *M = (const VectorRegister4Float *) MatrixM;
2280 Объявляет — VectorRegister4Float VTempX, VTempY, VTempZ, VTempW;
2283 Записывает в VTempX значение VectorReplicate(VecP, 0)
2284 Записывает в VTempY значение VectorReplicate(VecP, 1)
2285 Записывает в VTempZ значение VectorReplicate(VecP, 2)
2286 Записывает в VTempW значение VectorReplicate(VecP, 3)
2288 Записывает в VTempX значение VectorMultiply(VTempX, M[0])
2289 Записывает в VTempX значение VectorMultiplyAdd(VTempY, M[1], VTempX)
2290 Записывает в VTempX значение VectorMultiplyAdd(VTempZ, M[2], VTempX)
2291 Записывает в VTempX значение VectorMultiplyAdd(VTempW, M[3], VTempX)
2293 Возвращает VTempX
```

<a id="sym-1221773"></a>

## VectorTransformVector

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2296 · function

```
VectorRegister4Float VectorTransformVector(VectorRegister4Float VecP,const FMatrix44d * MatrixM)
```

AST · строки 2296–2324

```
2299 Операция — typedef double Double4x4[4][4];
2300 Объявляет — const Double4x4& MRows = *((const Double4x4*)MatrixM);
2302 Объявляет — VectorRegister4Double M[4];
2303 Записывает в M[0] значение VectorLoad(MRows[0])
2304 Записывает в M[1] значение VectorLoad(MRows[1])
2305 Записывает в M[2] значение VectorLoad(MRows[2])
2306 Записывает в M[3] значение VectorLoad(MRows[3])
2308 Объявляет — VectorRegister4Double VTempX, VTempY, VTempZ, VTempW;
2309 Объявляет — VectorRegister4Double VecPDouble = VecP;
2312 Записывает в VTempX значение VectorReplicate(VecPDouble, 0)
2313 Записывает в VTempY значение VectorReplicate(VecPDouble, 1)
2314 Записывает в VTempZ значение VectorReplicate(VecPDouble, 2)
2315 Записывает в VTempW значение VectorReplicate(VecPDouble, 3)
2317 Записывает в VTempX значение VectorMultiply(VTempX, M[0])
2318 Записывает в VTempX значение VectorMultiplyAdd(VTempY, M[1], VTempX)
2319 Записывает в VTempX значение VectorMultiplyAdd(VTempZ, M[2], VTempX)
2320 Записывает в VTempX значение VectorMultiplyAdd(VTempW, M[3], VTempX)
2323 Возвращает MakeVectorRegisterFloatFromDouble(VTempX)
```

<a id="sym-1221774"></a>

## VectorTransformVector

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2326 · function

```
VectorRegister4Double VectorTransformVector(VectorRegister4Double VecP,const FMatrix44d * MatrixM)
```

AST · строки 2326–2352

```
2329 Операция — typedef double Double4x4[4][4];
2330 Объявляет — const Double4x4& MRows = *((const Double4x4*)MatrixM);
2332 Объявляет — VectorRegister4Double M[4];
2333 Записывает в M[0] значение VectorLoad(MRows[0])
2334 Записывает в M[1] значение VectorLoad(MRows[1])
2335 Записывает в M[2] значение VectorLoad(MRows[2])
2336 Записывает в M[3] значение VectorLoad(MRows[3])
2338 Объявляет — VectorRegister4Double VTempX, VTempY, VTempZ, VTempW;
2341 Записывает в VTempX значение VectorReplicate(VecP, 0)
2342 Записывает в VTempY значение VectorReplicate(VecP, 1)
2343 Записывает в VTempZ значение VectorReplicate(VecP, 2)
2344 Записывает в VTempW значение VectorReplicate(VecP, 3)
2346 Записывает в VTempX значение VectorMultiply(VTempX, M[0])
2347 Записывает в VTempX значение VectorMultiplyAdd(VTempY, M[1], VTempX)
2348 Записывает в VTempX значение VectorMultiplyAdd(VTempZ, M[2], VTempX)
2349 Записывает в VTempX значение VectorMultiplyAdd(VTempW, M[3], VTempX)
2351 Возвращает VTempX
```

<a id="sym-1221775"></a>

## VectorTransformVector

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2354 · function

```
VectorRegister4Double VectorTransformVector(VectorRegister4Double VecP,const FMatrix44f * MatrixM)
```

AST · строки 2354–2371

```
2356 Объявляет — const VectorRegister4Float* M = (const VectorRegister4Float*) MatrixM;
2357 Объявляет — VectorRegister4Double VTempX, VTempY, VTempZ, VTempW;
2360 Записывает в VTempX значение VectorReplicate(VecP, 0)
2361 Записывает в VTempY значение VectorReplicate(VecP, 1)
2362 Записывает в VTempZ значение VectorReplicate(VecP, 2)
2363 Записывает в VTempW значение VectorReplicate(VecP, 3)
2365 Записывает в VTempX значение VectorMultiply(VTempX, VectorRegister4Double(M[0]))
2366 Записывает в VTempX значение VectorMultiplyAdd(VTempY, VectorRegister4Double(M[1]), VTempX)
2367 Записывает в VTempX значение VectorMultiplyAdd(VTempZ, VectorRegister4Double(M[2]), VTempX)
2368 Записывает в VTempX значение VectorMultiplyAdd(VTempW, VectorRegister4Double(M[3]), VTempX)
2370 Возвращает VTempX
```

<a id="sym-1221776"></a>

## VectorMin

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2380 · function

```
VectorRegister4Float VectorMin(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

Возвращает результат _mm_min_ps с аргументами Vec1, Vec2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2380–2383

```
2382 Возвращает _mm_min_ps(Vec1, Vec2)
```

<a id="sym-1221777"></a>

## VectorMin

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2385 · function

```
VectorRegister4Double VectorMin(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 2385–2395

```
2387 Объявляет — VectorRegister4Double Result;
2388 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
2389   Записывает в Result.XY значение _mm_min_pd(Vec1.XY, Vec2.XY)
2390   Записывает в Result.ZW значение _mm_min_pd(Vec1.ZW, Vec2.ZW)
2391   Ветка препроцессора — #else
2392     Записывает в Result значение _mm256_min_pd(Vec1, Vec2)
2394 Возвращает Result
```

<a id="sym-1221778"></a>

## VectorMax

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2404 · function

```
VectorRegister4Float VectorMax(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

Возвращает результат _mm_max_ps с аргументами Vec1, Vec2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2404–2407

```
2406 Возвращает _mm_max_ps(Vec1, Vec2)
```

<a id="sym-1221779"></a>

## VectorMax

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2409 · function

```
VectorRegister4Double VectorMax(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 2409–2419

```
2411 Объявляет — VectorRegister4Double Result;
2412 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
2413   Записывает в Result.XY значение _mm_max_pd(Vec1.XY, Vec2.XY)
2414   Записывает в Result.ZW значение _mm_max_pd(Vec1.ZW, Vec2.ZW)
2415   Ветка препроцессора — #else
2416     Записывает в Result значение _mm256_max_pd(Vec1, Vec2)
2418 Возвращает Result
```

<a id="sym-1221780"></a>

## VectorCombineHigh

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2428 · function

```
VectorRegister4Float VectorCombineHigh(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

Возвращает результат VectorShuffle с аргументами Vec1, Vec2, 2, 3, 2, 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2428–2431

```
2430 Возвращает VectorShuffle(Vec1, Vec2, 2, 3, 2, 3)
```

<a id="sym-1221781"></a>

## VectorCombineHigh

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2433 · function

```
VectorRegister4Double VectorCombineHigh(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

Возвращает результат VectorShuffle с аргументами Vec1, Vec2, 2, 3, 2, 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2433–2436

```
2435 Возвращает VectorShuffle(Vec1, Vec2, 2, 3, 2, 3)
```

<a id="sym-1221782"></a>

## VectorCombineLow

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2445 · function

```
VectorRegister4Float VectorCombineLow(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

Возвращает результат VectorShuffle с аргументами Vec1, Vec2, 0, 1, 0, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2445–2448

```
2447 Возвращает VectorShuffle(Vec1, Vec2, 0, 1, 0, 1)
```

<a id="sym-1221783"></a>

## VectorCombineLow

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2450 · function

```
VectorRegister4Double VectorCombineLow(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

Возвращает результат VectorShuffle с аргументами Vec1, Vec2, 0, 1, 0, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2450–2453

```
2452 Возвращает VectorShuffle(Vec1, Vec2, 0, 1, 0, 1)
```

<a id="sym-1221784"></a>

## VectorDeinterleave

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2464 · function

```
void VectorDeinterleave(VectorRegister4Float & RESTRICT OutEvens,VectorRegister4Float & RESTRICT OutOdds,VectorRegister4Float Lo,VectorRegister4Float Hi)
```

Границы Ctags · строки 2464–2468

```
2466 Записывает в OutEvens значение VectorShuffle(Lo, Hi, 0, 2, 0, 2)
2467 Записывает в OutOdds значение VectorShuffle(Lo, Hi, 1, 3, 1, 3)
```

<a id="sym-1221785"></a>

## VectorDeinterleave

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2470 · function

```
void VectorDeinterleave(VectorRegister4Double & RESTRICT OutEvens,VectorRegister4Double & RESTRICT OutOdds,VectorRegister4Double Lo,VectorRegister4Double Hi)
```

Границы Ctags · строки 2470–2474

```
2472 Записывает в OutEvens значение VectorShuffle(Lo, Hi, 0, 2, 0, 2)
2473 Записывает в OutOdds значение VectorShuffle(Lo, Hi, 1, 3, 1, 3)
```

<a id="sym-1221786"></a>

## VectorMaskBits

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2483 · function

```
int VectorMaskBits(VectorRegister4Float VecMask)
```

Возвращает результат _mm_movemask_ps с аргументами VecMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2483–2486

```
2485 Возвращает _mm_movemask_ps(VecMask)
```

<a id="sym-1221787"></a>

## VectorMaskBits

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2488 · function

```
int VectorMaskBits(VectorRegister4Double VecMask)
```

AST · строки 2488–2497

```
2490 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
2491   Объявляет — const int MaskXY = _mm_movemask_pd(VecMask.XY);
2492   Объявляет — const int MaskZW = _mm_movemask_pd(VecMask.ZW);
2493   Возвращает (MaskZW << 2) | (MaskXY)
2494   Ветка препроцессора — #else
2495     Возвращает _mm256_movemask_pd(VecMask)
```

<a id="sym-1221788"></a>

## VectorLoadSignedByte4

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2517 · function

```
VectorRegister4Float VectorLoadSignedByte4(const void * Ptr)
```

AST · строки 2517–2521

```
2519 Объявляет — __m128i Temp = _mm_cvtepi8_epi32(_mm_cvtsi32_si128(*(int32*)Ptr));
2520 Возвращает _mm_cvtepi32_ps(Temp)
```

<a id="sym-1221789"></a>

## VectorLoadByte4Reverse

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2529 · function

```
VectorRegister4Float VectorLoadByte4Reverse(void * Ptr)
```

AST · строки 2529–2533

```
2531 Объявляет — VectorRegister4Float Temp = VectorLoadByte4(Ptr);
2532 Возвращает VectorSwizzle( Temp, 3, 2, 1, 0 )
```

<a id="sym-1221790"></a>

## VectorStoreByte4

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2541 · function

```
void VectorStoreByte4(VectorRegister4Float Vec,void * Ptr)
```

AST · строки 2541–2549

```
2545 Объявляет — __m128i VecInt32 = _mm_cvttps_epi32(Vec);
2546 Объявляет — __m128i VecInt16 = _mm_packs_epi32(VecInt32, VecInt32);
2547 Объявляет — __m128i VecUInt8 = _mm_packus_epi16(VecInt16, VecInt16);
2548 Записывает в *(int32*)Ptr значение _mm_cvtsi128_si32(VecUInt8)
```

<a id="sym-1221791"></a>

## VectorStoreSignedByte4

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2557 · function

```
void VectorStoreSignedByte4(VectorRegister4Float Vec,void * Ptr)
```

AST · строки 2557–2565

```
2561 Объявляет — __m128i VecInt32 = _mm_cvttps_epi32(Vec);
2562 Объявляет — __m128i VecInt16 = _mm_packs_epi32(VecInt32, VecInt32);
2563 Объявляет — __m128i VecInt8 = _mm_packs_epi16(VecInt16, VecInt16);
2564 Записывает в *(int32*)Ptr значение _mm_cvtsi128_si32(VecInt8)
```

<a id="sym-1221792"></a>

## VectorLoadURGB10A2N

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2574 · function

```
VectorRegister4Float VectorLoadURGB10A2N(void * Ptr)
```

AST · строки 2574–2585

```
2576 Объявляет — VectorRegister4Float Tmp;
2578 Записывает в Tmp значение _mm_and_ps(_mm_load_ps1((const float *)Ptr), MakeVectorRegisterFloat(0x3FFu, 0x3FFu << 10, 0x3FFu << 20, 0x3u << 30))
2579 Записывает в Tmp значение _mm_xor_ps(Tmp, MakeVectorRegister(0, 0, 0, 0x80000000))
2580 Записывает в Tmp значение _mm_cvtepi32_ps(*(const VectorRegister4Int*)&Tmp)
2581 Записывает в Tmp значение _mm_add_ps(Tmp, MakeVectorRegister(0, 0, 0, 32768.0f*65536.0f))
2582 Записывает в Tmp значение _mm_mul_ps(Tmp, MakeVectorRegister(1.0f / 1023.0f, 1.0f / (1023.0f*1024.0f), 1.0f / (1023.0f*1024.0f*1024.0f), 1.0f / (3.0f*1024.0f*1024.0f*1024.0f)))
2584 Возвращает Tmp
```

<a id="sym-1221793"></a>

## VectorStoreURGB10A2N

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2593 · function

```
void VectorStoreURGB10A2N(VectorRegister4Float Vec,void * Ptr)
```

AST · строки 2593–2613

```
2595 Объявляет — VectorRegister4Float Tmp;
2596 Записывает в Tmp значение _mm_max_ps(Vec, MakeVectorRegisterFloat(0.0f, 0.0f, 0.0f, 0.0f))
2597 Записывает в Tmp значение _mm_min_ps(Tmp, MakeVectorRegisterFloat(1.0f, 1.0f, 1.0f, 1.0f))
2598 Записывает в Tmp значение _mm_mul_ps(Tmp, MakeVectorRegisterFloat(1023.0f, 1023.0f*1024.0f*0.5f, 1023.0f*1024.0f*1024.0f, 3.0f*1024.0f*1024.0f*1024.0f*0.5f))
2600 Объявляет — VectorRegister4Int TmpI;
2601 Записывает в TmpI значение _mm_cvttps_epi32(Tmp)
2602 Записывает в TmpI значение _mm_and_si128(TmpI, MakeVectorRegisterInt(0x3FFu, 0x3FFu << (10 - 1), 0x3FFu << 20, 0x3u << (30 - 1)))
2604 Объявляет — VectorRegister4Int TmpI2;
2605 Записывает в TmpI2 значение _mm_shuffle_epi32(TmpI, _MM_SHUFFLE(3, 2, 3, 2))
2606 Записывает в TmpI значение _mm_or_si128(TmpI, TmpI2)
2608 Записывает в TmpI2 значение _mm_shuffle_epi32(TmpI, _MM_SHUFFLE(1, 1, 1, 1))
2609 Записывает в TmpI2 значение _mm_add_epi32(TmpI2, TmpI2)
2610 Записывает в TmpI значение _mm_or_si128(TmpI, TmpI2)
2612 Вызывает _mm_store_ss((float *)Ptr, *(const VectorRegister4Float*)&TmpI)
```

<a id="sym-1221794"></a>

## VectorLoadSRGBA16N

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2629 · function

```
VectorRegister4Float VectorLoadSRGBA16N(const void * Ptr)
```

AST · строки 2629–2633

```
2631 Объявляет — __m128i Temp = _mm_cvtepi16_epi32(_mm_loadl_epi64((const __m128i*)Ptr));
2632 Возвращает _mm_cvtepi32_ps(Temp)
```

<a id="sym-1221795"></a>

## VectorStoreURGBA16N

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2641 · function

```
void VectorStoreURGBA16N(VectorRegister4Float Vec,void * Ptr)
```

AST · строки 2641–2650

```
2643 Объявляет — VectorRegister4Float Tmp;
2644 Записывает в Tmp значение _mm_max_ps(Vec, MakeVectorRegisterFloat(0.0f, 0.0f, 0.0f, 0.0f))
2645 Записывает в Tmp значение _mm_min_ps(Tmp, MakeVectorRegisterFloat(1.0f, 1.0f, 1.0f, 1.0f))
2646 Записывает в Tmp значение _mm_mul_ps(Tmp, MakeVectorRegisterFloat(65535.0f, 65535.0f, 65535.0f, 65535.0f))
2648 Объявляет — VectorRegister4Int TmpI = _mm_cvtps_epi32(Tmp);
2649 Вызывает _mm_storel_epi64((__m128i*)Ptr, _mm_packus_epi32(TmpI, TmpI))
```

<a id="sym-1221796"></a>

## VectorAnyGreaterThan

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2659 · function

```
int VectorAnyGreaterThan(VectorRegister4Float Vec1,VectorRegister4Float Vec2)
```

AST · строки 2659–2662

```
2661 Возвращает VectorMaskBits(VectorCompareGT(Vec1, Vec2))
```

<a id="sym-1221797"></a>

## VectorAnyGreaterThan

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2664 · function

```
int VectorAnyGreaterThan(VectorRegister4Double Vec1,VectorRegister4Double Vec2)
```

AST · строки 2664–2667

```
2666 Возвращает VectorMaskBits(VectorCompareGT(Vec1, Vec2))
```

<a id="sym-1221798"></a>

## VectorQuaternionMultiply2

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2718 · function

```
VectorRegister4Float VectorQuaternionMultiply2(VectorRegister4Float Quat1,VectorRegister4Float Quat2)
```

AST · строки 2718–2726

```
2720 Объявляет — VectorRegister4Float Result = VectorMultiply(VectorReplicate(Quat1, 3), Quat2);
2721 Записывает в Result значение VectorMultiplyAdd( VectorMultiply(VectorReplicate(Quat1, 0), VectorSwizzle(Quat2, 3, 2, 1, 0)), GlobalVectorConstants::QMULTI_SIGN_MASK0, Result)
2722 Записывает в Result значение VectorMultiplyAdd( VectorMultiply(VectorReplicate(Quat1, 1), VectorSwizzle(Quat2, 2, 3, 0, 1)), GlobalVectorConstants::QMULTI_SIGN_MASK1, Result)
2723 Записывает в Result значение VectorMultiplyAdd( VectorMultiply(VectorReplicate(Quat1, 2), VectorSwizzle(Quat2, 1, 0, 3, 2)), GlobalVectorConstants::QMULTI_SIGN_MASK2, Result)
2725 Возвращает Result
```

<a id="sym-1221799"></a>

## VectorQuaternionMultiply2

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2728 · function

```
VectorRegister4Double VectorQuaternionMultiply2(VectorRegister4Double Quat1,VectorRegister4Double Quat2)
```

AST · строки 2728–2736

```
2730 Объявляет — VectorRegister4Double Result = VectorMultiply(VectorReplicate(Quat1, 3), Quat2);
2731 Записывает в Result значение VectorMultiplyAdd(VectorMultiply(VectorReplicate(Quat1, 0), VectorSwizzle(Quat2, 3, 2, 1, 0)), GlobalVectorConstants::DOUBLE_QMULTI_SIGN_MASK0, Result)
2732 Записывает в Result значение VectorMultiplyAdd(VectorMultiply(VectorReplicate(Quat1, 1), VectorSwizzle(Quat2, 2, 3, 0, 1)), GlobalVectorConstants::DOUBLE_QMULTI_SIGN_MASK1, Result)
2733 Записывает в Result значение VectorMultiplyAdd(VectorMultiply(VectorReplicate(Quat1, 2), VectorSwizzle(Quat2, 1, 0, 3, 2)), GlobalVectorConstants::DOUBLE_QMULTI_SIGN_MASK2, Result)
2735 Возвращает Result
```

<a id="sym-1221800"></a>

## VectorQuaternionMultiply

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2748 · function

```
void VectorQuaternionMultiply(VectorRegister4Float * RESTRICT Result,const VectorRegister4Float * RESTRICT Quat1,const VectorRegister4Float * RESTRICT Quat2)
```

Границы Ctags · строки 2748–2751

```
2750 Записывает в *Result значение VectorQuaternionMultiply2(*Quat1, *Quat2)
```

<a id="sym-1221801"></a>

## VectorQuaternionMultiply

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2753 · function

```
void VectorQuaternionMultiply(VectorRegister4Double * RESTRICT Result,const VectorRegister4Double * RESTRICT Quat1,const VectorRegister4Double * RESTRICT Quat2)
```

Границы Ctags · строки 2753–2756

```
2755 Записывает в *Result значение VectorQuaternionMultiply2(*Quat1, *Quat2)
```

<a id="sym-1221802"></a>

## VectorContainsNaNOrInfinite

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2759 · function

```
bool VectorContainsNaNOrInfinite(VectorRegister4Float Vec)
```

AST · строки 2759–2776

```
2766 Объявляет — union { float F; uint32 U; } InfUnion;
2767 Записывает в InfUnion.U значение 0x7F800000
2768 Объявляет — const float Inf = InfUnion.F;
2769 Объявляет — const VectorRegister4Float FloatInfinity = MakeVectorRegisterFloat(Inf, Inf, Inf, Inf);
2772 Объявляет — VectorRegister4Float ExpTest = VectorBitwiseAnd(Vec, FloatInfinity);
2774 Объявляет — bool IsFinite = VectorMaskBits(VectorCompareEQ(ExpTest, FloatInfinity)) == 0;
2775 Возвращает !IsFinite
```

<a id="sym-1221803"></a>

## VectorContainsNaNOrInfinite

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2778 · function

```
bool VectorContainsNaNOrInfinite(VectorRegister4Double Vec)
```

AST · строки 2778–2795

```
2785 Объявляет — union { double D; uint64 U; } InfUnion;
2786 Записывает в InfUnion.U значение 0x7FF0000000000000
2787 Объявляет — const double Inf = InfUnion.D;
2788 Объявляет — const VectorRegister4Double DoubleInfinity = MakeVectorRegisterDouble(Inf, Inf, Inf, Inf);
2791 Объявляет — VectorRegister4Double ExpTest = VectorBitwiseAnd(Vec, DoubleInfinity);
2793 Объявляет — bool IsFinite = VectorMaskBits(VectorCompareEQ(ExpTest, DoubleInfinity)) == 0;
2794 Возвращает !IsFinite
```

<a id="sym-1221804"></a>

## VectorTruncate

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2797 · function

```
VectorRegister4Float VectorTruncate(VectorRegister4Float Vec)
```

Возвращает результат _mm_round_ps с аргументами Vec, _MM_FROUND_TRUNC. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2797–2800

```
2799 Возвращает _mm_round_ps(Vec, _MM_FROUND_TRUNC)
```

<a id="sym-1221805"></a>

## TruncateVectorRegister2d

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2802 · function

```
VectorRegister2Double TruncateVectorRegister2d(VectorRegister2Double V)
```

Возвращает результат _mm_round_pd с аргументами V, _MM_FROUND_TRUNC. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2802–2805

```
2804 Возвращает _mm_round_pd(V, _MM_FROUND_TRUNC)
```

<a id="sym-1221806"></a>

## VectorTruncate

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2807 · function

```
VectorRegister4Double VectorTruncate(VectorRegister4Double V)
```

AST · строки 2807–2817

```
2809 Объявляет — VectorRegister4Double Result;
2810 Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
2811   Записывает в Result.XY значение TruncateVectorRegister2d(V.XY)
2812   Записывает в Result.ZW значение TruncateVectorRegister2d(V.ZW)
2813   Ветка препроцессора — #else
2814     Записывает в Result значение _mm256_round_pd(V, _MM_FROUND_TO_ZERO | _MM_FROUND_NO_EXC)
2816 Возвращает Result
```

<a id="sym-1221807"></a>

## VectorRound

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2819 · function

```
VectorRegister4Float VectorRound(VectorRegister4Float Vec)
```

Возвращает результат _mm_round_ps с аргументами Vec, _MM_FROUND_TO_NEAREST_INT |_MM_FROUND_NO_EXC. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2819–2822

```
2821 Возвращает _mm_round_ps(Vec, _MM_FROUND_TO_NEAREST_INT |_MM_FROUND_NO_EXC)
```

<a id="sym-1221808"></a>

## VectorRoundToIntHalfToEven

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2824 · function

```
VectorRegister4Int VectorRoundToIntHalfToEven(VectorRegister4Float Vec)
```

Возвращает результат _mm_cvtps_epi32 с аргументами Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2824–2827

```
2826 Возвращает _mm_cvtps_epi32(Vec)
```

<a id="sym-1221809"></a>

## VectorCeil

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2829 · function

```
VectorRegister4Float VectorCeil(VectorRegister4Float V)
```

Возвращает результат _mm_ceil_ps с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2829–2832

```
2831 Возвращает _mm_ceil_ps(V)
```

<a id="sym-1221810"></a>

## VectorCeil

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2834 · function

```
VectorRegister4Double VectorCeil(VectorRegister4Double V)
```

AST · строки 2834–2846

```
2836 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_AVX
2837   Объявляет — VectorRegister4Double Result;
2838   Записывает в Result значение _mm256_round_pd(V, _MM_FROUND_TO_POS_INF | _MM_FROUND_NO_EXC)
2839   Возвращает Result
2840   Ветка препроцессора — #else
2841     Объявляет — VectorRegister4Double Result;
2842     Записывает в Result.XY значение _mm_ceil_pd(V.XY)
2843     Записывает в Result.ZW значение _mm_ceil_pd(V.ZW)
2844     Возвращает Result
```

<a id="sym-1221811"></a>

## VectorFloor

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2848 · function

```
VectorRegister4Float VectorFloor(VectorRegister4Float V)
```

Возвращает результат _mm_floor_ps с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2848–2851

```
2850 Возвращает _mm_floor_ps(V)
```

<a id="sym-1221812"></a>

## VectorFloor

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2853 · function

```
VectorRegister4Double VectorFloor(VectorRegister4Double V)
```

AST · строки 2853–2865

```
2855 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_AVX
2856   Объявляет — VectorRegister4Double Result;
2857   Записывает в Result значение _mm256_round_pd(V, _MM_FROUND_TO_NEG_INF | _MM_FROUND_NO_EXC)
2858   Возвращает Result
2859   Ветка препроцессора — #else
2860     Объявляет — VectorRegister4Double Result;
2861     Записывает в Result.XY значение _mm_floor_pd(V.XY)
2862     Записывает в Result.ZW значение _mm_floor_pd(V.ZW)
2863     Возвращает Result
```

<a id="sym-1221813"></a>

## VectorMod

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2867 · function

```
VectorRegister4Float VectorMod(VectorRegister4Float X,VectorRegister4Float Y)
```

AST · строки 2867–2886

```
2870 Объявляет — VectorRegister4Float InvalidDivisorMask = VectorCompareLE(VectorAbs(Y), GlobalVectorConstants::SmallNumber);
2872 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML
2873   Объявляет — VectorRegister4Float Result = _mm_fmod_ps(X, Y);
2874   Ветка препроцессора — #else
2875     Объявляет — AlignedFloat4 XFloats(X), YFloats(Y);
2876     Записывает в XFloats[0] значение fmodf(XFloats[0], YFloats[0])
2877     Записывает в XFloats[1] значение fmodf(XFloats[1], YFloats[1])
2878     Записывает в XFloats[2] значение fmodf(XFloats[2], YFloats[2])
2879     Записывает в XFloats[3] значение fmodf(XFloats[3], YFloats[3])
2880     Объявляет — VectorRegister4Float Result = XFloats.ToVectorRegister();
2884 Записывает в Result значение VectorSelect(InvalidDivisorMask, GlobalVectorConstants::FloatZero, Result)
2885 Возвращает Result
```

<a id="sym-1221814"></a>

## VectorMod

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2888 · function

```
VectorRegister4Double VectorMod(VectorRegister4Double X,VectorRegister4Double Y)
```

AST · строки 2888–2909

```
2891 Объявляет — VectorRegister4Double InvalidDivisorMask = VectorCompareLE(VectorAbs(Y), GlobalVectorConstants::DoubleSmallNumber);
2893 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML_AVX
2894   Объявляет — VectorRegister4Double DoubleResult = _mm256_fmod_pd(X, Y);
2895   Ветка препроцессора — #elif UE_PLATFORM_MATH_USE_SVML
2896     Объявляет — VectorRegister4Double DoubleResult = VectorRegister4Double(_mm_fmod_pd(X.XY, Y.XY), _mm_fmod_pd(X.ZW, Y.ZW));
2897     Ветка препроцессора — #else
2898       Объявляет — AlignedDouble4 XDoubles(X), YDoubles(Y);
2899       Записывает в XDoubles[0] значение fmod(XDoubles[0], YDoubles[0])
2900       Записывает в XDoubles[1] значение fmod(XDoubles[1], YDoubles[1])
2901       Записывает в XDoubles[2] значение fmod(XDoubles[2], YDoubles[2])
2902       Записывает в XDoubles[3] значение fmod(XDoubles[3], YDoubles[3])
2903       Объявляет — VectorRegister4Double DoubleResult = XDoubles.ToVectorRegister();
2907 Записывает в DoubleResult значение VectorSelect(InvalidDivisorMask, GlobalVectorConstants::DoubleZero, DoubleResult)
2908 Возвращает DoubleResult
```

<a id="sym-1221815"></a>

## VectorSign

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2911 · function

```
VectorRegister4Float VectorSign(VectorRegister4Float X)
```

AST · строки 2911–2915

```
2913 Объявляет — VectorRegister4Float Mask = VectorCompareGE(X, GlobalVectorConstants::FloatZero);
2914 Возвращает VectorSelect(Mask, GlobalVectorConstants::FloatOne, GlobalVectorConstants::FloatMinusOne)
```

<a id="sym-1221816"></a>

## VectorSign

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2917 · function

```
VectorRegister4Double VectorSign(VectorRegister4Double X)
```

AST · строки 2917–2921

```
2919 Объявляет — VectorRegister4Double Mask = VectorCompareGE(X, (GlobalVectorConstants::DoubleZero));
2920 Возвращает VectorSelect(Mask, GlobalVectorConstants::DoubleOne, GlobalVectorConstants::DoubleMinusOne)
```

<a id="sym-1221817"></a>

## VectorStep

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2923 · function

```
VectorRegister4Float VectorStep(VectorRegister4Float X)
```

AST · строки 2923–2927

```
2925 Объявляет — VectorRegister4Float Mask = VectorCompareGE(X, GlobalVectorConstants::FloatZero);
2926 Возвращает VectorSelect(Mask, GlobalVectorConstants::FloatOne, GlobalVectorConstants::FloatZero)
```

<a id="sym-1221818"></a>

## VectorStep

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2929 · function

```
VectorRegister4Double VectorStep(VectorRegister4Double X)
```

AST · строки 2929–2933

```
2931 Объявляет — VectorRegister4Double Mask = VectorCompareGE(X, GlobalVectorConstants::DoubleZero);
2932 Возвращает VectorSelect(Mask, GlobalVectorConstants::DoubleOne, GlobalVectorConstants::DoubleZero)
```

<a id="sym-1221819"></a>

## VectorExp

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2935 · function

```
VectorRegister4Float VectorExp(VectorRegister4Float X)
```

AST · строки 2935–2942

```
2937 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML
2938   Возвращает _mm_exp_ps(X)
2939   Ветка препроцессора — #else
2940     Возвращает SSE::exp_ps(X)
```

<a id="sym-1221820"></a>

## VectorExp

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2944 · function

```
VectorRegister4Double VectorExp(VectorRegister4Double X)
```

AST · строки 2944–2958

```
2946 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML_AVX
2947   Возвращает _mm256_exp_pd(X)
2948   Ветка препроцессора — #elif UE_PLATFORM_MATH_USE_SVML
2949     Возвращает VectorRegister4Double(_mm_exp_pd(X.XY), _mm_exp_pd(X.ZW))
2950     Ветка препроцессора — #else
2951       Объявляет — AlignedDouble4 Doubles(X);
2952       Записывает в Doubles[0] значение FMath::Exp(Doubles[0])
2953       Записывает в Doubles[1] значение FMath::Exp(Doubles[1])
2954       Записывает в Doubles[2] значение FMath::Exp(Doubles[2])
2955       Записывает в Doubles[3] значение FMath::Exp(Doubles[3])
2956       Возвращает Doubles.ToVectorRegister()
```

<a id="sym-1221821"></a>

## VectorExp2

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2960 · function

```
VectorRegister4Float VectorExp2(VectorRegister4Float X)
```

AST · строки 2960–2972

```
2962 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML
2963   Возвращает _mm_exp2_ps(X)
2964   Ветка препроцессора — #else
2965     Объявляет — AlignedFloat4 Floats(X);
2966     Записывает в Floats[0] значение FMath::Exp2(Floats[0])
2967     Записывает в Floats[1] значение FMath::Exp2(Floats[1])
2968     Записывает в Floats[2] значение FMath::Exp2(Floats[2])
2969     Записывает в Floats[3] значение FMath::Exp2(Floats[3])
2970     Возвращает Floats.ToVectorRegister()
```

<a id="sym-1221822"></a>

## VectorExp2

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2974 · function

```
VectorRegister4Double VectorExp2(VectorRegister4Double X)
```

AST · строки 2974–2988

```
2976 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML_AVX
2977   Возвращает _mm256_exp2_pd(X)
2978   Ветка препроцессора — #elif UE_PLATFORM_MATH_USE_SVML
2979     Возвращает VectorRegister4Double(_mm_exp2_pd(X.XY), _mm_exp2_pd(X.ZW))
2980     Ветка препроцессора — #else
2981       Объявляет — AlignedDouble4 Doubles(X);
2982       Записывает в Doubles[0] значение FMath::Exp2(Doubles[0])
2983       Записывает в Doubles[1] значение FMath::Exp2(Doubles[1])
2984       Записывает в Doubles[2] значение FMath::Exp2(Doubles[2])
2985       Записывает в Doubles[3] значение FMath::Exp2(Doubles[3])
2986       Возвращает Doubles.ToVectorRegister()
```

<a id="sym-1221823"></a>

## VectorLog

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2990 · function

```
VectorRegister4Float VectorLog(VectorRegister4Float X)
```

AST · строки 2990–2997

```
2992 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML
2993   Возвращает _mm_log_ps(X)
2994   Ветка препроцессора — #else
2995     Возвращает SSE::log_ps(X)
```

<a id="sym-1221824"></a>

## VectorLog

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 2999 · function

```
VectorRegister4Double VectorLog(VectorRegister4Double X)
```

AST · строки 2999–3013

```
3001 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML_AVX
3002   Возвращает _mm256_log_pd(X)
3003   Ветка препроцессора — #elif UE_PLATFORM_MATH_USE_SVML
3004     Возвращает VectorRegister4Double(_mm_log_pd(X.XY), _mm_log_pd(X.ZW))
3005     Ветка препроцессора — #else
3006       Объявляет — AlignedDouble4 Doubles(X);
3007       Записывает в Doubles[0] значение FMath::Loge(Doubles[0])
3008       Записывает в Doubles[1] значение FMath::Loge(Doubles[1])
3009       Записывает в Doubles[2] значение FMath::Loge(Doubles[2])
3010       Записывает в Doubles[3] значение FMath::Loge(Doubles[3])
3011       Возвращает Doubles.ToVectorRegister()
```

<a id="sym-1221825"></a>

## VectorLog2

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 3015 · function

```
VectorRegister4Float VectorLog2(VectorRegister4Float X)
```

AST · строки 3015–3027

```
3017 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML
3018   Возвращает _mm_log2_ps(X)
3019   Ветка препроцессора — #else
3020     Объявляет — AlignedFloat4 Floats(X);
3021     Записывает в Floats[0] значение FMath::Log2(Floats[0])
3022     Записывает в Floats[1] значение FMath::Log2(Floats[1])
3023     Записывает в Floats[2] значение FMath::Log2(Floats[2])
3024     Записывает в Floats[3] значение FMath::Log2(Floats[3])
3025     Возвращает Floats.ToVectorRegister()
```

<a id="sym-1221826"></a>

## VectorLog2

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 3029 · function

```
VectorRegister4Double VectorLog2(VectorRegister4Double X)
```

AST · строки 3029–3043

```
3031 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML_AVX
3032   Возвращает _mm256_log2_pd(X)
3033   Ветка препроцессора — #elif UE_PLATFORM_MATH_USE_SVML
3034     Возвращает VectorRegister4Double(_mm_log2_pd(X.XY), _mm_log2_pd(X.ZW))
3035     Ветка препроцессора — #else
3036       Объявляет — AlignedDouble4 Doubles(X);
3037       Записывает в Doubles[0] значение FMath::Log2(Doubles[0])
3038       Записывает в Doubles[1] значение FMath::Log2(Doubles[1])
3039       Записывает в Doubles[2] значение FMath::Log2(Doubles[2])
3040       Записывает в Doubles[3] значение FMath::Log2(Doubles[3])
3041       Возвращает Doubles.ToVectorRegister()
```

<a id="sym-1221827"></a>

## VectorSin

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 3061 · function

```
VectorRegister4Float VectorSin(VectorRegister4Float V)
```

AST · строки 3061–3068

```
3063 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML
3064   Возвращает _mm_sin_ps(V)
3065   Ветка препроцессора — #else
3066     Возвращает SSE::sin_ps(V)
```

<a id="sym-1221828"></a>

## VectorSin

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 3070 · function

```
VectorRegister4Double VectorSin(VectorRegister4Double V)
```

AST · строки 3070–3084

```
3072 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML_AVX
3073   Возвращает _mm256_sin_pd(V)
3074   Ветка препроцессора — #elif UE_PLATFORM_MATH_USE_SVML
3075     Возвращает VectorRegister4Double(_mm_sin_pd(V.XY), _mm_sin_pd(V.ZW))
3076     Ветка препроцессора — #else
3077       Объявляет — AlignedDouble4 Doubles(V);
3078       Записывает в Doubles[0] значение FMath::Sin(Doubles[0])
3079       Записывает в Doubles[1] значение FMath::Sin(Doubles[1])
3080       Записывает в Doubles[2] значение FMath::Sin(Doubles[2])
3081       Записывает в Doubles[3] значение FMath::Sin(Doubles[3])
3082       Возвращает Doubles.ToVectorRegister()
```

<a id="sym-1221829"></a>

## VectorCos

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 3086 · function

```
VectorRegister4Float VectorCos(VectorRegister4Float V)
```

AST · строки 3086–3093

```
3088 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML
3089   Возвращает _mm_cos_ps(V)
3090   Ветка препроцессора — #else
3091     Возвращает SSE::cos_ps(V)
```

<a id="sym-1221830"></a>

## VectorCos

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 3095 · function

```
VectorRegister4Double VectorCos(VectorRegister4Double V)
```

AST · строки 3095–3109

```
3097 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML_AVX
3098   Возвращает _mm256_cos_pd(V)
3099   Ветка препроцессора — #elif UE_PLATFORM_MATH_USE_SVML
3100     Возвращает VectorRegister4Double(_mm_cos_pd(V.XY), _mm_cos_pd(V.ZW))
3101     Ветка препроцессора — #else
3102       Объявляет — AlignedDouble4 Doubles(V);
3103       Записывает в Doubles[0] значение FMath::Cos(Doubles[0])
3104       Записывает в Doubles[1] значение FMath::Cos(Doubles[1])
3105       Записывает в Doubles[2] значение FMath::Cos(Doubles[2])
3106       Записывает в Doubles[3] значение FMath::Cos(Doubles[3])
3107       Возвращает Doubles.ToVectorRegister()
```

<a id="sym-1221831"></a>

## VectorSinCos

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 3118 · function

```
void VectorSinCos(VectorRegister4Float * RESTRICT VSinAngles,VectorRegister4Float * RESTRICT VCosAngles,const VectorRegister4Float * RESTRICT VAngles)
```

Границы Ctags · строки 3118–3172

```
3120 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML
3121   Записывает в *VSinAngles значение _mm_sincos_ps(VCosAngles, *VAngles)
3122   Ветка препроцессора — #else
3128     Объявляет — VectorRegister4Float Quotient = VectorMultiply(*VAngles, GlobalVectorConstants::OneOverTwoPi);
3129     Записывает в Quotient значение _mm_cvtepi32_ps(_mm_cvtps_epi32(Quotient))
3131     Объявляет — VectorRegister4Float X = VectorNegateMultiplyAdd(GlobalVectorConstants::TwoPi, Quotient, *VAngles);
3134     Объявляет — VectorRegister4Float sign = VectorBitwiseAnd(X, GlobalVectorConstants::SignBit());
3135     Объявляет — VectorRegister4Float c = VectorBitwiseOr(GlobalVectorConstants::Pi, sign);
3136     Объявляет — VectorRegister4Float absx = VectorAbs(X);
3137     Объявляет — VectorRegister4Float rflx = VectorSubtract(c, X);
3138     Объявляет — VectorRegister4Float comp = VectorCompareGT(absx, GlobalVectorConstants::PiByTwo);
3139     Записывает в X значение VectorSelect(comp, rflx, X)
3140     Записывает в sign значение VectorSelect(comp, GlobalVectorConstants::FloatMinusOne, GlobalVectorConstants::FloatOne)
3142     Объявляет — const VectorRegister4Float XSquared = VectorMultiply(X, X);
3146     Объявляет — const VectorRegister4Float SinCoeff0 = MakeVectorRegisterFloat(1.0f, -0.16666667f, 0.0083333310f, -0.00019840874f);
3147     Объявляет — const VectorRegister4Float SinCoeff1 = MakeVectorRegisterFloat(2.7525562e-06f, -2.3889859e-08f, /*unused*/ 0.f, /*unused*/ 0.f);
3149     Объявляет — VectorRegister4Float S;
3150     Записывает в S значение VectorReplicate(SinCoeff1, 1)
3151     Записывает в S значение VectorMultiplyAdd(XSquared, S, VectorReplicate(SinCoeff1, 0))
3152     Записывает в S значение VectorMultiplyAdd(XSquared, S, VectorReplicate(SinCoeff0, 3))
3153     Записывает в S значение VectorMultiplyAdd(XSquared, S, VectorReplicate(SinCoeff0, 2))
3154     Записывает в S значение VectorMultiplyAdd(XSquared, S, VectorReplicate(SinCoeff0, 1))
3155     Записывает в S значение VectorMultiplyAdd(XSquared, S, VectorReplicate(SinCoeff0, 0))
3156     Записывает в *VSinAngles значение VectorMultiply(S, X)
3160     Объявляет — const VectorRegister4Float CosCoeff0 = MakeVectorRegisterFloat(1.0f, -0.5f, 0.041666638f, -0.0013888378f);
3161     Объявляет — const VectorRegister4Float CosCoeff1 = MakeVectorRegisterFloat(2.4760495e-05f, -2.6051615e-07f, /*unused*/ 0.f, /*unused*/ 0.f);
3163     Объявляет — VectorRegister4Float C;
3164     Записывает в C значение VectorReplicate(CosCoeff1, 1)
3165     Записывает в C значение VectorMultiplyAdd(XSquared, C, VectorReplicate(CosCoeff1, 0))
3166     Записывает в C значение VectorMultiplyAdd(XSquared, C, VectorReplicate(CosCoeff0, 3))
3167     Записывает в C значение VectorMultiplyAdd(XSquared, C, VectorReplicate(CosCoeff0, 2))
3168     Записывает в C значение VectorMultiplyAdd(XSquared, C, VectorReplicate(CosCoeff0, 1))
3169     Записывает в C значение VectorMultiplyAdd(XSquared, C, VectorReplicate(CosCoeff0, 0))
3170     Записывает в *VCosAngles значение VectorMultiply(C, sign)
```

<a id="sym-1221832"></a>

## VectorSinCos

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 3174 · function

```
void VectorSinCos(VectorRegister4Double * RESTRICT VSinAngles,VectorRegister4Double * RESTRICT VCosAngles,const VectorRegister4Double * RESTRICT VAngles)
```

Границы Ctags · строки 3174–3185

```
3176 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML_AVX
3177   Записывает в VSinAngles->XYZW значение _mm256_sincos_pd(&(VCosAngles->XYZW), VAngles->XYZW)
3178   Ветка препроцессора — #elif UE_PLATFORM_MATH_USE_SVML
3179     Записывает в VSinAngles->XY значение _mm_sincos_pd(&(VCosAngles->XY), VAngles->XY)
3180     Записывает в VSinAngles->ZW значение _mm_sincos_pd(&(VCosAngles->ZW), VAngles->ZW)
3181     Ветка препроцессора — #else
3182       Записывает в *VSinAngles значение VectorSin(*VAngles)
3183       Записывает в *VCosAngles значение VectorCos(*VAngles)
```

<a id="sym-1221833"></a>

## VectorTan

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 3188 · function

```
VectorRegister4Float VectorTan(VectorRegister4Float X)
```

AST · строки 3188–3201

```
3190 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML
3191   Возвращает _mm_tan_ps(X)
3192   Ветка препроцессора — #else
3194     Объявляет — AlignedFloat4 Floats(X);
3195     Записывает в Floats[0] значение FMath::Tan(Floats[0])
3196     Записывает в Floats[1] значение FMath::Tan(Floats[1])
3197     Записывает в Floats[2] значение FMath::Tan(Floats[2])
3198     Записывает в Floats[3] значение FMath::Tan(Floats[3])
3199     Возвращает Floats.ToVectorRegister()
```

<a id="sym-1221834"></a>

## VectorTan

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 3203 · function

```
VectorRegister4Double VectorTan(VectorRegister4Double X)
```

AST · строки 3203–3217

```
3205 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML_AVX
3206   Возвращает _mm256_tan_pd(X)
3207   Ветка препроцессора — #elif UE_PLATFORM_MATH_USE_SVML
3208     Возвращает VectorRegister4Double(_mm_tan_pd(X.XY), _mm_tan_pd(X.ZW))
3209     Ветка препроцессора — #else
3210       Объявляет — AlignedDouble4 Doubles(X);
3211       Записывает в Doubles[0] значение FMath::Tan(Doubles[0])
3212       Записывает в Doubles[1] значение FMath::Tan(Doubles[1])
3213       Записывает в Doubles[2] значение FMath::Tan(Doubles[2])
3214       Записывает в Doubles[3] значение FMath::Tan(Doubles[3])
3215       Возвращает Doubles.ToVectorRegister()
```

<a id="sym-1221835"></a>

## VectorASin

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 3219 · function

```
VectorRegister4Float VectorASin(VectorRegister4Float X)
```

AST · строки 3219–3231

```
3221 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML
3222   Возвращает _mm_asin_ps(X)
3223   Ветка препроцессора — #else
3224     Объявляет — AlignedFloat4 Floats(X);
3225     Записывает в Floats[0] значение FMath::Asin(Floats[0])
3226     Записывает в Floats[1] значение FMath::Asin(Floats[1])
3227     Записывает в Floats[2] значение FMath::Asin(Floats[2])
3228     Записывает в Floats[3] значение FMath::Asin(Floats[3])
3229     Возвращает Floats.ToVectorRegister()
```

<a id="sym-1221836"></a>

## VectorASin

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 3233 · function

```
VectorRegister4Double VectorASin(VectorRegister4Double X)
```

AST · строки 3233–3247

```
3235 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML_AVX
3236   Возвращает _mm256_asin_pd(X)
3237   Ветка препроцессора — #elif UE_PLATFORM_MATH_USE_SVML
3238     Возвращает VectorRegister4Double(_mm_asin_pd(X.XY), _mm_asin_pd(X.ZW))
3239     Ветка препроцессора — #else
3240       Объявляет — AlignedDouble4 Doubles(X);
3241       Записывает в Doubles[0] значение FMath::Asin(Doubles[0])
3242       Записывает в Doubles[1] значение FMath::Asin(Doubles[1])
3243       Записывает в Doubles[2] значение FMath::Asin(Doubles[2])
3244       Записывает в Doubles[3] значение FMath::Asin(Doubles[3])
3245       Возвращает Doubles.ToVectorRegister()
```

<a id="sym-1221837"></a>

## VectorACos

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 3249 · function

```
VectorRegister4Float VectorACos(VectorRegister4Float X)
```

AST · строки 3249–3261

```
3251 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML
3252   Возвращает _mm_acos_ps(X)
3253   Ветка препроцессора — #else
3254     Объявляет — AlignedFloat4 Floats(X);
3255     Записывает в Floats[0] значение FMath::Acos(Floats[0])
3256     Записывает в Floats[1] значение FMath::Acos(Floats[1])
3257     Записывает в Floats[2] значение FMath::Acos(Floats[2])
3258     Записывает в Floats[3] значение FMath::Acos(Floats[3])
3259     Возвращает Floats.ToVectorRegister()
```

<a id="sym-1221838"></a>

## VectorACos

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 3263 · function

```
VectorRegister4Double VectorACos(VectorRegister4Double X)
```

AST · строки 3263–3277

```
3265 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML_AVX
3266   Возвращает _mm256_acos_pd(X)
3267   Ветка препроцессора — #elif UE_PLATFORM_MATH_USE_SVML
3268     Возвращает VectorRegister4Double(_mm_acos_pd(X.XY), _mm_acos_pd(X.ZW))
3269     Ветка препроцессора — #else
3270       Объявляет — AlignedDouble4 Doubles(X);
3271       Записывает в Doubles[0] значение FMath::Acos(Doubles[0])
3272       Записывает в Doubles[1] значение FMath::Acos(Doubles[1])
3273       Записывает в Doubles[2] значение FMath::Acos(Doubles[2])
3274       Записывает в Doubles[3] значение FMath::Acos(Doubles[3])
3275       Возвращает Doubles.ToVectorRegister()
```

<a id="sym-1221839"></a>

## VectorATan

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 3279 · function

```
VectorRegister4Float VectorATan(VectorRegister4Float X)
```

AST · строки 3279–3292

```
3281 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML
3282   Возвращает _mm_atan_ps(X)
3283   Ветка препроцессора — #else
3285     Объявляет — AlignedFloat4 Floats(X);
3286     Записывает в Floats[0] значение FMath::Atan(Floats[0])
3287     Записывает в Floats[1] значение FMath::Atan(Floats[1])
3288     Записывает в Floats[2] значение FMath::Atan(Floats[2])
3289     Записывает в Floats[3] значение FMath::Atan(Floats[3])
3290     Возвращает Floats.ToVectorRegister()
```

<a id="sym-1221840"></a>

## VectorATan

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 3294 · function

```
VectorRegister4Double VectorATan(VectorRegister4Double X)
```

AST · строки 3294–3308

```
3296 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML_AVX
3297   Возвращает _mm256_atan_pd(X)
3298   Ветка препроцессора — #elif UE_PLATFORM_MATH_USE_SVML
3299     Возвращает VectorRegister4Double(_mm_atan_pd(X.XY), _mm_atan_pd(X.ZW))
3300     Ветка препроцессора — #else
3301       Объявляет — AlignedDouble4 Doubles(X);
3302       Записывает в Doubles[0] значение FMath::Atan(Doubles[0])
3303       Записывает в Doubles[1] значение FMath::Atan(Doubles[1])
3304       Записывает в Doubles[2] значение FMath::Atan(Doubles[2])
3305       Записывает в Doubles[3] значение FMath::Atan(Doubles[3])
3306       Возвращает Doubles.ToVectorRegister()
```

<a id="sym-1221841"></a>

## VectorATan2

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 3310 · function

```
VectorRegister4Float VectorATan2(VectorRegister4Float Y,VectorRegister4Float X)
```

AST · строки 3310–3324

```
3312 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML
3313   Возвращает _mm_atan2_ps(Y, X)
3314   Ветка препроцессора — #else
3316     Объявляет — AlignedFloat4 FloatsY(Y);
3317     Объявляет — AlignedFloat4 FloatsX(X);
3318     Записывает в FloatsY[0] значение FMath::Atan2(FloatsY[0], FloatsX[0])
3319     Записывает в FloatsY[1] значение FMath::Atan2(FloatsY[1], FloatsX[1])
3320     Записывает в FloatsY[2] значение FMath::Atan2(FloatsY[2], FloatsX[2])
3321     Записывает в FloatsY[3] значение FMath::Atan2(FloatsY[3], FloatsX[3])
3322     Возвращает FloatsY.ToVectorRegister()
```

<a id="sym-1221842"></a>

## VectorATan2

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 3326 · function

```
VectorRegister4Double VectorATan2(VectorRegister4Double Y,VectorRegister4Double X)
```

AST · строки 3326–3341

```
3328 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_SVML_AVX
3329   Возвращает _mm256_atan2_pd(Y, X)
3330   Ветка препроцессора — #elif UE_PLATFORM_MATH_USE_SVML
3331     Возвращает VectorRegister4Double(_mm_atan2_pd(Y.XY, X.XY), _mm_atan2_pd(Y.ZW, X.ZW))
3332     Ветка препроцессора — #else
3333       Объявляет — AlignedDouble4 DoublesY(Y);
3334       Объявляет — AlignedDouble4 DoublesX(X);
3335       Записывает в DoublesY[0] значение FMath::Atan2(DoublesY[0], DoublesX[0])
3336       Записывает в DoublesY[1] значение FMath::Atan2(DoublesY[1], DoublesX[1])
3337       Записывает в DoublesY[2] значение FMath::Atan2(DoublesY[2], DoublesX[2])
3338       Записывает в DoublesY[3] значение FMath::Atan2(DoublesY[3], DoublesX[3])
3339       Возвращает DoublesY.ToVectorRegister()
```

<a id="sym-1221843"></a>

## VectorIntSelect

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 3368 · function

```
VectorRegister4Int VectorIntSelect(VectorRegister4Int Mask,VectorRegister4Int Vec1,VectorRegister4Int Vec2)
```

AST · строки 3368–3372

```
3371 Возвращает _mm_or_si128(_mm_and_si128(Mask, Vec1), _mm_andnot_si128(Mask, Vec2))
```

<a id="sym-1221844"></a>

## VectorIntMultiply

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 3378 · function

```
VectorRegister4Int VectorIntMultiply(VectorRegister4Int A,VectorRegister4Int B)
```

Возвращает результат _mm_mullo_epi32 с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3378–3381

```
3380 Возвращает _mm_mullo_epi32(A, B)
```

<a id="sym-1221845"></a>

## VectorIntMin

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 3385 · function

```
VectorRegister4Int VectorIntMin(VectorRegister4Int A,VectorRegister4Int B)
```

Возвращает результат _mm_min_epi32 с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3385–3388

```
3387 Возвращает _mm_min_epi32(A, B)
```

<a id="sym-1221846"></a>

## VectorIntMax

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 3390 · function

```
VectorRegister4Int VectorIntMax(VectorRegister4Int A,VectorRegister4Int B)
```

Возвращает результат _mm_max_epi32 с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3390–3393

```
3392 Возвращает _mm_max_epi32(A, B)
```

<a id="sym-1221847"></a>

## VectorIntAbs

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 3395 · function

```
VectorRegister4Int VectorIntAbs(VectorRegister4Int A)
```

Возвращает результат _mm_abs_epi32 с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3395–3398

```
3397 Возвращает _mm_abs_epi32(A)
```

<a id="sym-1221848"></a>

## VectorIntClamp

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 3400 · function

```
VectorRegister4Int VectorIntClamp(VectorRegister4Int Vec1,VectorRegister4Int Vec2,VectorRegister4Int Vec3)
```

AST · строки 3400–3403

```
3402 Возвращает VectorIntMin(VectorIntMax(Vec1, Vec2), Vec3)
```

<a id="sym-1221849"></a>

## VectorFloatToInt

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 3409 · function

```
VectorRegister4Int VectorFloatToInt(VectorRegister4Float A)
```

Возвращает результат _mm_cvttps_epi32 с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3409–3412

```
3411 Возвращает _mm_cvttps_epi32(A)
```

<a id="sym-1221850"></a>

## VectorFloatToInt

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 3415 · function

```
VectorRegister4Int VectorFloatToInt(VectorRegister4Double A)
```

AST · строки 3415–3418

```
3417 Возвращает VectorFloatToInt(MakeVectorRegisterFloatFromDouble(A))
```

<a id="sym-1221851"></a>

## VectorDoubleToInt

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 3420 · function

```
VectorRegister4Int VectorDoubleToInt(VectorRegister4Double Vec)
```

AST · строки 3420–3425

```
3422 Объявляет — VectorRegister4Int A = _mm_cvttpd_epi32(Vec.GetXY());
3423 Объявляет — VectorRegister4Int B = _mm_cvttpd_epi32(Vec.GetZW());
3424 Возвращает _mm_unpacklo_epi64(A, B)
```

<a id="sym-1221852"></a>

## VectorShuffleByte4

Source/Runtime/Core/Public/Math/UnrealMathSSE.h, строка 3427 · function

```
VectorRegister4Int VectorShuffleByte4(VectorRegister4Int Vec,VectorRegister4Int Mask)
```

Возвращает результат _mm_shuffle_epi8 с аргументами Vec, Mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3427–3430

```
3429 Возвращает _mm_shuffle_epi8(Vec, Mask)
```

<a id="sym-1221853"></a>

## FMath::RandHelper

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 274 · function

```
UE_FORCEINLINE_HINT int32 FMath::RandHelper(int32 A)
```

AST · строки 274–279

```
278 Возвращает A > 0 ? Min(TruncToInt(FRand() * (float)A), A - 1) : 0
```

<a id="sym-1221854"></a>

## FMath::RandHelper64

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 281 · function

```
UE_FORCEINLINE_HINT int64 FMath::RandHelper64(int64 A)
```

AST · строки 281–286

```
285 Возвращает A > 0 ? Min<int64>(TruncToInt(FRand() * (float)A), A - 1) : 0
```

<a id="sym-1221855"></a>

## FMath::RandRange

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 289 · function

```
int32 FMath::RandRange(int32 Min,int32 Max)
```

AST · строки 289–293

```
291 Объявляет — const int32 Range = (Max - Min) + 1;
292 Возвращает Min + RandHelper(Range)
```

<a id="sym-1221856"></a>

## FMath::RandRange

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 295 · function

```
int64 FMath::RandRange(int64 Min,int64 Max)
```

AST · строки 295–299

```
297 Объявляет — const int64 Range = (Max - Min) + 1;
298 Возвращает Min + RandHelper64(Range)
```

<a id="sym-1221857"></a>

## FMath::RandRange

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 302 · function

```
UE_FORCEINLINE_HINT float FMath::RandRange(float InMin,float InMax)
```

Возвращает результат FRandRange с аргументами InMin, InMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает FRandRange(InMin, InMax)
```

<a id="sym-1221858"></a>

## FMath::RandRange

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 307 · function

```
UE_FORCEINLINE_HINT double FMath::RandRange(double InMin,double InMax)
```

Возвращает результат FRandRange с аргументами InMin, InMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–310

```
309 Возвращает FRandRange(InMin, InMax)
```

<a id="sym-1221859"></a>

## FMath::FRandRange

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 313 · function

```
UE_FORCEINLINE_HINT float FMath::FRandRange(float InMin,float InMax)
```

AST · строки 313–316

```
315 Возвращает InMin + (InMax - InMin) * FRand()
```

<a id="sym-1221860"></a>

## FMath::FRandRange

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 319 · function

```
UE_FORCEINLINE_HINT double FMath::FRandRange(double InMin,double InMax)
```

AST · строки 319–322

```
321 Возвращает InMin + (InMax - InMin) * FRand()
```

<a id="sym-1221861"></a>

## FMath::RESOLVE_FLOAT_AMBIGUITY_2_ARGS

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 324 · prototype

```
FMath::RESOLVE_FLOAT_AMBIGUITY_2_ARGS(FRandRange)
```

[Одноимённые определения макроса](macros.md#macro-1740)

<a id="sym-1221862"></a>

## FMath::RandBool

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 327 · function

```
UE_FORCEINLINE_HINT bool FMath::RandBool()
```

AST · строки 327–330

```
329 Возвращает (RandRange(0,1) == 1) ? true : false
```

<a id="sym-1221863"></a>

## FMath::VRand

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 333 · prototype

```
FVector FMath::VRand()
```

[Разбор связанной реализации](symbols-1223.md#sym-1222525)

Комментарий исходника

```
Return a uniformly distributed random unit length vector = point on the unit sphere surface.
```

<a id="sym-1221864"></a>

## FMath::VRandCone

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 339 · prototype

```
FVector FMath::VRandCone(FVector const & Dir,float ConeHalfAngleRad)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197451)

Комментарий исходника

```
Returns a random unit vector, uniformly distributed, within the specified cone
ConeHalfAngleRad is the half-angle of cone, in radians.  Returns a normalized vector.
```

<a id="sym-1221865"></a>

## FMath::VRandCone

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 345 · prototype

```
FVector FMath::VRandCone(FVector const & Dir,float HorizontalConeHalfAngleRad,float VerticalConeHalfAngleRad)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197452)

Комментарий исходника

```
This is a version of VRandCone that handles "squished" cones, i.e. with different angle limits in the Y and Z axes.
Assumes world Y and Z, although this could be extended to handle arbitrary rotations.
```

<a id="sym-1221866"></a>

## FMath::RandPointInCircle

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 348 · prototype

```
FVector2D FMath::RandPointInCircle(float CircleRadius)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197453)

Комментарий исходника

```
Returns a random point, uniformly distributed, within the specified radius
```

<a id="sym-1221867"></a>

## FMath::RandPointInBox

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 351 · prototype

```
FVector FMath::RandPointInBox(const FBox & Box)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197454)

Комментарий исходника

```
Returns a random point within the passed in bounding box
```

<a id="sym-1221868"></a>

## FMath::GetReflectionVector

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 362 · prototype

```
FVector FMath::GetReflectionVector(const FVector & Direction,const FVector & SurfaceNormal)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197455)

Комментарий исходника

```
Given a direction vector and a surface normal, returns the vector reflected across the surface normal.
Produces a result like shining a laser at a mirror!

@param Direction Direction vector the ray is coming from.
@param SurfaceNormal A normal of the surface the ray should be reflected on.

@returns Reflected vector.
```

<a id="sym-1221869"></a>

## FMath::IsWithin

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 368 · function

```
UE_FORCEINLINE_HINT bool FMath::IsWithin(const T & TestValue,const U & MinValue,const U & MaxValue)
```

AST · строки 368–371

```
370 Возвращает ((TestValue >= MinValue) && (TestValue < MaxValue))
```

<a id="sym-1221870"></a>

## FMath::IsWithinInclusive

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 376 · function

```
UE_FORCEINLINE_HINT bool FMath::IsWithinInclusive(const T & TestValue,const U & MinValue,const U & MaxValue)
```

AST · строки 376–379

```
378 Возвращает ((TestValue>=MinValue) && (TestValue <= MaxValue))
```

<a id="sym-1221871"></a>

## FMath::IsNearlyEqual

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 388 · function

```
UE_FORCEINLINE_HINT bool FMath::IsNearlyEqual(float A,float B,float ErrorTolerance=UE_SMALL_NUMBER)
```

AST · строки 388–391

```
390 Возвращает Abs<float>( A - B ) <= ErrorTolerance
```

<a id="sym-1221872"></a>

## FMath::IsNearlyEqual

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 393 · function

```
UE_FORCEINLINE_HINT bool FMath::IsNearlyEqual(double A,double B,double ErrorTolerance=UE_DOUBLE_SMALL_NUMBER)
```

AST · строки 393–396

```
395 Возвращает Abs<double>(A - B) <= ErrorTolerance
```

<a id="sym-1221873"></a>

## FMath::RESOLVE_FLOAT_PREDICATE_AMBIGUITY_2_ARGS

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 398 · prototype

```
FMath::RESOLVE_FLOAT_PREDICATE_AMBIGUITY_2_ARGS(IsNearlyEqual)
```

[Одноимённые определения макроса](macros.md#macro-1742)

<a id="sym-1221874"></a>

## FMath::RESOLVE_FLOAT_PREDICATE_AMBIGUITY_3_ARGS

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 399 · prototype

```
FMath::RESOLVE_FLOAT_PREDICATE_AMBIGUITY_3_ARGS(IsNearlyEqual)
```

[Одноимённые определения макроса](macros.md#macro-1743)

<a id="sym-1221875"></a>

## FMath::IsNearlyZero

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 407 · function

```
UE_FORCEINLINE_HINT bool FMath::IsNearlyZero(float Value,float ErrorTolerance=UE_SMALL_NUMBER)
```

AST · строки 407–410

```
409 Возвращает Abs<float>( Value ) <= ErrorTolerance
```

<a id="sym-1221876"></a>

## FMath::IsNearlyZero

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 418 · function

```
UE_FORCEINLINE_HINT bool FMath::IsNearlyZero(double Value,double ErrorTolerance=UE_DOUBLE_SMALL_NUMBER)
```

AST · строки 418–421

```
420 Возвращает Abs<double>( Value ) <= ErrorTolerance
```

<a id="sym-1221877"></a>

## FMath::RESOLVE_FLOAT_PREDICATE_AMBIGUITY_2_ARGS

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 423 · prototype

```
FMath::RESOLVE_FLOAT_PREDICATE_AMBIGUITY_2_ARGS(IsNearlyZero)
```

[Одноимённые определения макроса](macros.md#macro-1742)

<a id="sym-1221878"></a>

## FMath::TIsNearlyEqualByULP

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 427 · function

```
bool FMath::TIsNearlyEqualByULP(FloatType A,FloatType B,int32 MaxUlps)
```

AST · строки 427–462

```
430 Если (FMath::IsNaN(A) || FMath::IsNaN(B))
432   Возвращает false
439 Если (!FMath::IsFinite(A) || !FMath::IsFinite(B))
441   Возвращает A == B
447 Объявляет — auto FloatToSignedNumber = [](IntegralType V) { if (V & SignedBit) { return ~V + 1; } else { return SignedBit | V; } };
458 Объявляет — IntegralType SNA = FloatToSignedNumber(FMath::AsUInt(A));
459 Объявляет — IntegralType SNB = FloatToSignedNumber(FMath::AsUInt(B));
460 Объявляет — IntegralType Distance = (SNA >= SNB) ? (SNA - SNB) : (SNB - SNA);
461 Возвращает Distance <= IntegralType(MaxUlps)
```

<a id="sym-1221879"></a>

## FMath::TIsNearlyEqualByULP::__anon45a3f1520102

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 447 · function

```
FMath::TIsNearlyEqualByULP::__anon45a3f1520102(IntegralType V)
```

Лямбда AST · строки 447–456

```
447 Захват лямбды — []
448 Если (V & SignedBit)
450   Возвращает ~V + 1
452 Иначе
454   Возвращает SignedBit | V
```

<a id="sym-1221880"></a>

## FMath::IsNearlyEqualByULP

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 486 · function

```
UE_FORCEINLINE_HINT bool FMath::IsNearlyEqualByULP(float A,float B,int32 MaxUlps=4)
```

AST · строки 486–489

```
488 Возвращает TIsNearlyEqualByULP<float, uint32, uint32(1U << 31)>(A, B, MaxUlps)
```

<a id="sym-1221881"></a>

## FMath::IsNearlyEqualByULP

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 508 · function

```
UE_FORCEINLINE_HINT bool FMath::IsNearlyEqualByULP(double A,double B,int32 MaxUlps=4)
```

AST · строки 508–511

```
510 Возвращает TIsNearlyEqualByULP<double, uint64, uint64(1ULL << 63)>(A, B, MaxUlps)
```

<a id="sym-1221882"></a>

## FMath::IsPowerOfTwo

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 519 · function

```
UE_FORCEINLINE_HINT bool FMath::IsPowerOfTwo(T Value)
```

AST · строки 519–522

```
521 Возвращает ((Value & (Value - 1)) == (T)0)
```

<a id="sym-1221883"></a>

## FMath::Floor

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 525 · function

```
UE_FORCEINLINE_HINT float FMath::Floor(float F)
```

Возвращает результат FloorToFloat с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 525–528

```
527 Возвращает FloorToFloat(F)
```

<a id="sym-1221884"></a>

## FMath::Floor

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 531 · function

```
UE_FORCEINLINE_HINT double FMath::Floor(double F)
```

Возвращает результат FloorToDouble с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 531–534

```
533 Возвращает FloorToDouble(F)
```

<a id="sym-1221885"></a>

## FMath::Floor

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 541 · function

```
UE_FORCEINLINE_HINT IntegralType FMath::Floor(IntegralType I)
```

AST · строки 541–544

```
543 Возвращает I
```

<a id="sym-1221886"></a>

## FMath::Max3

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 551 · function

```
UE_FORCEINLINE_HINT T FMath::Max3(const T A,const T B,const T C)
```

AST · строки 551–554

```
553 Возвращает Max ( Max( A, B ), C )
```

<a id="sym-1221887"></a>

## FMath::Min3

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 558 · function

```
UE_FORCEINLINE_HINT T FMath::Min3(const T A,const T B,const T C)
```

AST · строки 558–561

```
560 Возвращает Min ( Min( A, B ), C )
```

<a id="sym-1221888"></a>

## FMath::Max3Index

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 564 · function

```
UE_FORCEINLINE_HINT int32 FMath::Max3Index(const T A,const T B,const T C)
```

AST · строки 564–567

```
566 Возвращает ( A > B ) ? ( ( A > C ) ? 0 : 2 ) : ( ( B > C ) ? 1 : 2 )
```

<a id="sym-1221889"></a>

## FMath::Min3Index

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 571 · function

```
UE_FORCEINLINE_HINT int32 FMath::Min3Index(const T A,const T B,const T C)
```

AST · строки 571–574

```
573 Возвращает ( A < B ) ? ( ( A < C ) ? 0 : 2 ) : ( ( B < C ) ? 1 : 2 )
```

<a id="sym-1221890"></a>

## FMath::Square

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 578 · function

```
UE_FORCEINLINE_HINT T FMath::Square(const T A)
```

AST · строки 578–581

```
580 Возвращает A*A
```

<a id="sym-1221891"></a>

## FMath::Cube

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 585 · function

```
UE_FORCEINLINE_HINT T FMath::Cube(const T A)
```

AST · строки 585–588

```
587 Возвращает A*A*A
```

<a id="sym-1221892"></a>

## FMath::Clamp

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 592 · function

```
UE_FORCEINLINE_HINT T FMath::Clamp(const T X,const T MinValue,const T MaxValue)
```

AST · строки 592–595

```
594 Возвращает Max(Min(X, MaxValue), MinValue)
```

<a id="sym-1221893"></a>

## FMath::MIX_FLOATS_3_ARGS

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 597 · prototype

```
FMath::MIX_FLOATS_3_ARGS(Clamp)
```

[Одноимённые определения макроса](macros.md#macro-1546)

Комментарий исходника

```
Allow mixing float/double arguments, promoting to highest precision type.
```

<a id="sym-1221894"></a>

## FMath::Clamp

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 600 · function

```
UE_FORCEINLINE_HINT float FMath::Clamp(const float X,const float Min,const float Max)
```

AST · строки 600–600

```
600 Возвращает Clamp<float>(X, Min, Max)
```

<a id="sym-1221895"></a>

## FMath::Clamp

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 601 · function

```
UE_FORCEINLINE_HINT double FMath::Clamp(const double X,const double Min,const double Max)
```

AST · строки 601–601

```
601 Возвращает Clamp<double>(X, Min, Max)
```

<a id="sym-1221896"></a>

## FMath::Clamp

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 604 · function

```
UE_FORCEINLINE_HINT int64 FMath::Clamp(const int64 X,const int32 Min,const int32 Max)
```

AST · строки 604–604

```
604 Возвращает Clamp<int64>(X, Min, Max)
```

<a id="sym-1221897"></a>

## FMath::Wrap

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 610 · function

```
UE_FORCEINLINE_HINT T FMath::Wrap(const T X,const T Min,const T Max)
```

AST · строки 610–634

```
615 Объявляет — T Size = Max - Min;
616 Если (Size == 0)
619   Возвращает Max
622 Объявляет — T EndVal = X;
623 Если (EndVal < Min)
625   Объявляет — T Mod = FMath::Modulo(Min - EndVal, Size);
626   Записывает в EndVal значение (Mod != (T)0) ? Max - Mod : Min
628 Иначе
628   Если (EndVal > Max)
630     Объявляет — T Mod = FMath::Modulo(EndVal - Max, Size);
631     Записывает в EndVal значение (Mod != (T)0) ? Min + Mod : Max
633 Возвращает EndVal
```

<a id="sym-1221898"></a>

## FMath::WrapExclusive

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 638 · function

```
T FMath::WrapExclusive(const T X,const T Min,const T Max)
```

AST · строки 638–668

```
641 Операция — using SizeType = std::make_unsigned_t<T>;
646 Объявляет — SizeType Size = (SizeType)((SizeType)Max - (SizeType)Min);
647 Если (Size == 0)
650   Возвращает Max
653 Объявляет — SizeType Mod;
654 Если (X < Min)
656   Записывает в Mod значение (SizeType)FMath::Modulo((SizeType)((SizeType)Min - (SizeType)X), Size)
657   Если (Mod > 0)
659     Записывает в Mod значение (SizeType)(Size - Mod)
662 Иначе
664   Записывает в Mod значение (SizeType)FMath::Modulo((SizeType)((SizeType)X - (SizeType)Min), Size)
667 Возвращает (T)(Min + Mod)
```

<a id="sym-1221899"></a>

## FMath::Modulo

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 671 · function

```
auto FMath::Modulo(ValueType Value,BaseType Base)
```

AST · строки 671–681

```
673 Если (std::is_floating_point_v<ValueType>)
675   Возвращает FMath::Fmod(Value, Base)
677 Иначе
679   Возвращает Value % Base
```

<a id="sym-1221900"></a>

## FMath::GridSnap

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 685 · function

```
UE_FORCEINLINE_HINT T FMath::GridSnap(T Location,T Grid)
```

AST · строки 685–688

```
687 Возвращает (Grid == T{}) ? Location : (Floor((Location + (Grid/(T)2)) / Grid) * Grid)
```

<a id="sym-1221901"></a>

## FMath::MIX_FLOATS_2_ARGS

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 690 · prototype

```
FMath::MIX_FLOATS_2_ARGS(GridSnap)
```

[Одноимённые определения макроса](macros.md#macro-1545)

Комментарий исходника

```
Allow mixing float/double arguments, promoting to highest precision type.
```

<a id="sym-1221902"></a>

## FMath::DivideAndRoundUp

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 694 · function

```
UE_FORCEINLINE_HINT T FMath::DivideAndRoundUp(T Dividend,T Divisor)
```

AST · строки 694–697

```
696 Возвращает (Dividend + Divisor - 1) / Divisor
```

<a id="sym-1221903"></a>

## FMath::DivideAndRoundDown

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 701 · function

```
UE_FORCEINLINE_HINT T FMath::DivideAndRoundDown(T Dividend,T Divisor)
```

AST · строки 701–704

```
703 Возвращает Dividend / Divisor
```

<a id="sym-1221904"></a>

## FMath::DivideAndRoundNearest

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 708 · function

```
T FMath::DivideAndRoundNearest(T Dividend,T Divisor)
```

AST · строки 708–713

```
710 Возвращает (Dividend >= 0) ? (Dividend + Divisor / 2) / Divisor : (Dividend - Divisor / 2 + 1) / Divisor
```

<a id="sym-1221905"></a>

## FMath::SafeDivide

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 717 · function

```
decltype(Dividend/Divisor) FMath::SafeDivide(T Dividend,U Divisor)
```

AST · строки 717–720

```
719 Возвращает FMath::IsNearlyZero(Divisor) ? TNumericLimits<decltype(Dividend / Divisor)>::Max() : (Dividend / Divisor)
```

<a id="sym-1221906"></a>

## FMath::Log2

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 729 · function

```
float FMath::Log2(float Value)
```

AST · строки 729–735

```
732 Объявляет — constexpr float LogToLog2 = 1.44269502f;
734 Возвращает Loge(Value) * LogToLog2
```

<a id="sym-1221907"></a>

## FMath::Log2

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 744 · function

```
double FMath::Log2(double Value)
```

AST · строки 744–750

```
747 Объявляет — constexpr double LogToLog2 = 1.4426950408889634;
749 Возвращает Loge(Value) * LogToLog2
```

<a id="sym-1221908"></a>

## FMath::SinCos

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 760 · function

```
void FMath::SinCos(std::decay_t<T> * ScalarSin,std::decay_t<T> * ScalarCos,T Value)
```

AST · строки 760–799

```
763 Объявляет — T quotient = (UE_INV_PI*0.5f)*Value;
764 Если (Value >= 0.0f)
766   Записывает в quotient значение (T)((int64)(quotient + 0.5f))
768 Иначе
770   Записывает в quotient значение (T)((int64)(quotient - 0.5f))
772 Объявляет — T y = Value - UE_TWO_PI * quotient;
775 Объявляет — T sign;
776 Если (y > UE_HALF_PI)
778   Записывает в y значение UE_PI - y
779   Записывает в sign значение -1.0f
781 Иначе
781   Если (y < -UE_HALF_PI)
783     Записывает в y значение -UE_PI - y
784     Записывает в sign значение -1.0f
786   Иначе
788     Записывает в sign значение +1.0f
791 Объявляет — T y2 = y * y;
794 Записывает в *ScalarSin значение ( ( ( ( (-2.3889859e-08f * y2 + 2.7525562e-06f) * y2 - 0.00019840874f ) * y2 + 0.0083333310f ) * y2 - 0.16666667f ) * y2 + 1.0f ) * y
797 Объявляет — T p = ( ( ( ( -2.6051615e-07f * y2 + 2.4760495e-05f ) * y2 - 0.0013888378f ) * y2 + 0.041666638f ) * y2 - 0.5f ) * y2 + 1.0f;
798 Записывает в *ScalarCos значение sign*p
```

<a id="sym-1221909"></a>

## FMath::SinCos

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 801 · function

```
void FMath::SinCos(double * ScalarSin,double * ScalarCos,double Value)
```

AST · строки 801–806

```
804 Записывает в *ScalarSin значение FMath::Sin(Value)
805 Записывает в *ScalarCos значение FMath::Cos(Value)
```

<a id="sym-1221910"></a>

## FMath::SinCos

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 813 · function

```
UE_FORCEINLINE_HINT void FMath::SinCos(T * ScalarSin,T * ScalarCos,U Value)
```

AST · строки 813–816

```
815 Вызывает SinCos(ScalarSin, ScalarCos, T(Value))
```

<a id="sym-1221911"></a>

## FMath::FastAsin

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 831 · function

```
float FMath::FastAsin(float Value)
```

AST · строки 831–847

```
834 Объявляет — const bool nonnegative = (Value >= 0.0f);
835 Объявляет — const float x = FMath::Abs(Value);
836 Объявляет — float omx = 1.0f - x;
837 Если (omx < 0.0f)
839   Записывает в omx значение 0.0f
841 Объявляет — const float root = FMath::Sqrt(omx);
843 Объявляет — float result = ((((((-0.0012624911f * x + 0.0066700901f) * x - 0.0170881256f) * x + 0.0308918810f) * x - 0.0501743046f) * x + 0.0889789874f) * x - 0.2145988016f) * x + FASTASIN_HALF_PI;
844 Обновляет result операцией *= с root
846 Возвращает (nonnegative ? FASTASIN_HALF_PI - result : result - FASTASIN_HALF_PI)
```

<a id="sym-1221912"></a>

## FMath::FastAsin

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 850 · function

```
UE_FORCEINLINE_HINT double FMath::FastAsin(double Value)
```

Возвращает результат FMath::Asin с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 850–854

```
853 Возвращает FMath::Asin(Value)
```

<a id="sym-1221913"></a>

## FMath::RadiansToDegrees

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 864 · function

```
decltype(RadVal * (180.f/UE_PI)) FMath::RadiansToDegrees(T const & RadVal)
```

AST · строки 864–867

```
866 Возвращает RadVal * (180.f / UE_PI)
```

<a id="sym-1221914"></a>

## FMath::RadiansToDegrees

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 869 · function

```
UE_FORCEINLINE_HINT float FMath::RadiansToDegrees(float const & RadVal)
```

AST · строки 869–869

```
869 Возвращает RadVal * (180.f / UE_PI)
```

<a id="sym-1221915"></a>

## FMath::RadiansToDegrees

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 870 · function

```
UE_FORCEINLINE_HINT double FMath::RadiansToDegrees(double const & RadVal)
```

AST · строки 870–870

```
870 Возвращает RadVal * (180.0 / UE_DOUBLE_PI)
```

<a id="sym-1221916"></a>

## FMath::DegreesToRadians

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 878 · function

```
decltype(DegVal * (UE_PI/180.f)) FMath::DegreesToRadians(T const & DegVal)
```

AST · строки 878–881

```
880 Возвращает DegVal * (UE_PI / 180.f)
```

<a id="sym-1221917"></a>

## FMath::DegreesToRadians

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 883 · function

```
UE_FORCEINLINE_HINT float FMath::DegreesToRadians(float const & DegVal)
```

AST · строки 883–883

```
883 Возвращает DegVal * (UE_PI / 180.f)
```

<a id="sym-1221918"></a>

## FMath::DegreesToRadians

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 884 · function

```
UE_FORCEINLINE_HINT double FMath::DegreesToRadians(double const & DegVal)
```

AST · строки 884–884

```
884 Возвращает DegVal * (UE_DOUBLE_PI / 180.0)
```

<a id="sym-1221919"></a>

## FMath::ClampAngle

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 894 · prototype

```
T FMath::ClampAngle(T AngleDegrees,T MinAngleDegrees,T MaxAngleDegrees)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220177)

Комментарий исходника

```
Clamps an arbitrary angle to be between the given angles.  Will clamp to nearest boundary.

@param MinAngleDegrees	"from" angle that defines the beginning of the range of valid angles (sweeping clockwise)
@param MaxAngleDegrees	"to" angle that defines the end of the range of valid angles
@return Returns clamped angle in the range -180..180.
```

<a id="sym-1221920"></a>

## FMath::RESOLVE_FLOAT_AMBIGUITY_3_ARGS

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 896 · prototype

```
FMath::RESOLVE_FLOAT_AMBIGUITY_3_ARGS(ClampAngle)
```

[Одноимённые определения макроса](macros.md#macro-1741)

<a id="sym-1221921"></a>

## FMath::FindDeltaAngleDegrees

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 904 · function

```
decltype(A2-A1) FMath::FindDeltaAngleDegrees(T A1,T2 A2)
```

AST · строки 904–913

```
907 Объявляет — auto Delta = A2 - A1;
909 Операция — using DeltaType = decltype(Delta);
912 Возвращает Wrap(Delta, (DeltaType)-180, (DeltaType)180)
```

<a id="sym-1221922"></a>

## FMath::FindDeltaAngleRadians

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 921 · function

```
decltype(A2-A1) FMath::FindDeltaAngleRadians(T A1,T2 A2)
```

AST · строки 921–930

```
924 Объявляет — auto Delta = A2 - A1;
926 Операция — using DeltaType = decltype(Delta);
929 Возвращает Wrap(Delta, (DeltaType)-UE_PI, (DeltaType)UE_PI)
```

<a id="sym-1221923"></a>

## FMath::UnwindRadians

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 934 · function

```
T FMath::UnwindRadians(T A)
```

AST · строки 934–947

```
936 Цикл с условием — while(A > UE_PI)
938   Обновляет A операцией -= с UE_TWO_PI
941 Цикл с условием — while(A < -UE_PI)
943   Обновляет A операцией += с UE_TWO_PI
946 Возвращает A
```

<a id="sym-1221924"></a>

## FMath::UnwindDegrees

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 951 · function

```
T FMath::UnwindDegrees(T A)
```

AST · строки 951–964

```
953 Цикл с условием — while(A > 180.f)
955   Обновляет A операцией -= с 360.f
958 Цикл с условием — while(A < -180.f)
960   Обновляет A операцией += с 360.f
963 Возвращает A
```

<a id="sym-1221925"></a>

## FMath::WindRelativeAnglesDegrees

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 972 · prototype

```
void FMath::WindRelativeAnglesDegrees(float InAngle0,float & InOutAngle1)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197470)

Комментарий исходника

```
Given two angles in degrees, 'wind' the rotation in Angle1 so that it avoids >180 degree flips.
Good for winding rotations previously expressed as quaternions into a euler-angle representation.
@param	InAngle0	The first angle that we wind relative to.
@param	InOutAngle1	The second angle that we may wind relative to the first.
```

<a id="sym-1221926"></a>

## FMath::WindRelativeAnglesDegrees

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 973 · prototype

```
void FMath::WindRelativeAnglesDegrees(double InAngle0,double & InOutAngle1)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197471)

<a id="sym-1221927"></a>

## FMath::FixedTurn

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 983 · prototype

```
float FMath::FixedTurn(float InCurrent,float InDesired,float InDeltaRate)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197472)

Комментарий исходника

```
Returns a new rotation component value

@param InCurrent is the current rotation value
@param InDesired is the desired rotation value
@param InDeltaRate is the rotation amount to apply

@return a new rotation component value
```

<a id="sym-1221928"></a>

## FMath::CartesianToPolar

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 987 · function

```
void FMath::CartesianToPolar(const T X,const T Y,T & OutRad,T & OutAng)
```

AST · строки 987–991

```
989 Записывает в OutRad значение Sqrt(Square(X) + Square(Y))
990 Записывает в OutAng значение Atan2(Y, X)
```

<a id="sym-1221929"></a>

## FMath::CartesianToPolar

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 994 · function

```
UE_FORCEINLINE_HINT void FMath::CartesianToPolar(const UE::Math::TVector2<T> InCart,UE::Math::TVector2<T> & OutPolar)
```

Передаёт управление CartesianToPolar с аргументами InCart.X, InCart.Y, OutPolar.X, OutPolar.Y. Сам вызов записан как отдельная инструкция.

AST · строки 994–997

```
996 Вызывает CartesianToPolar(InCart.X, InCart.Y, OutPolar.X, OutPolar.Y)
```

<a id="sym-1221930"></a>

## FMath::PolarToCartesian

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1001 · function

```
void FMath::PolarToCartesian(const T Rad,const T Ang,T & OutX,T & OutY)
```

AST · строки 1001–1005

```
1003 Записывает в OutX значение Rad * Cos(Ang)
1004 Записывает в OutY значение Rad * Sin(Ang)
```

<a id="sym-1221931"></a>

## FMath::PolarToCartesian

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1008 · function

```
UE_FORCEINLINE_HINT void FMath::PolarToCartesian(const UE::Math::TVector2<T> InPolar,UE::Math::TVector2<T> & OutCart)
```

Передаёт управление PolarToCartesian с аргументами InPolar.X, InPolar.Y, OutCart.X, OutCart.Y. Сам вызов записан как отдельная инструкция.

AST · строки 1008–1011

```
1010 Вызывает PolarToCartesian(InPolar.X, InPolar.Y, OutCart.X, OutCart.Y)
```

<a id="sym-1221932"></a>

## FMath::GetDotDistance

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1031 · prototype

```
bool FMath::GetDotDistance(FVector2D & OutDotDist,const FVector & Direction,const FVector & AxisX,const FVector & AxisY,const FVector & AxisZ)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197434)

Комментарий исходника

```
Calculates the dotted distance of vector 'Direction' to coordinate system O(AxisX,AxisY,AxisZ).

Orientation: (consider 'O' the first person view of the player, and 'Direction' a vector pointing to an enemy)
- positive azimuth means enemy is on the right of crosshair. (negative means left).
- positive elevation means enemy is on top of crosshair, negative means below.

@Note: 'Azimuth' (.X) sign is changed to represent left/right and not front/behind. front/behind is the function's return value.

@param	OutDotDist	.X = 'Direction' dot AxisX relative to plane (AxisX,AxisZ). (== Cos(Azimuth))
					.Y = 'Direction' dot AxisX relative to plane (AxisX,AxisY). (== Sin(Elevation))
@param	Direction	direction of target.
@param	AxisX		X component of reference system.
@param	AxisY		Y component of reference system.
@param	AxisZ		Z component of reference system.

@return	true if 'Direction' is facing AxisX (Direction dot AxisX >= 0.f)
```

<a id="sym-1221933"></a>

## FMath::GetAzimuthAndElevation

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1048 · prototype

```
FVector2D FMath::GetAzimuthAndElevation(const FVector & Direction,const FVector & AxisX,const FVector & AxisY,const FVector & AxisZ)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197435)

Комментарий исходника

```
Returns Azimuth and Elevation of vector 'Direction' in coordinate system O(AxisX,AxisY,AxisZ).

Orientation: (consider 'O' the first person view of the player, and 'Direction' a vector pointing to an enemy)
- positive azimuth means enemy is on the right of crosshair. (negative means left).
- positive elevation means enemy is on top of crosshair, negative means below.

@param	Direction		Direction of target.
@param	AxisX			X component of reference system.
@param	AxisY			Y component of reference system.
@param	AxisZ			Z component of reference system.

@return	FVector2D	X = Azimuth angle (in radians) (-PI, +PI)
					Y = Elevation angle (in radians) (-PI/2, +PI/2)
```

<a id="sym-1221934"></a>

## FMath::GetRangePct

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1054 · function

```
auto FMath::GetRangePct(T MinValue,T MaxValue,T2 Value)
```

AST · строки 1054–1066

```
1058 Объявляет — const T Divisor = MaxValue - MinValue;
1059 Если (FMath::IsNearlyZero(Divisor))
1061   Операция — using RetType = decltype(T() / T2());
1062   Возвращает (Value >= MaxValue) ? (RetType)1 : (RetType)0
1065 Возвращает (Value - MinValue) / Divisor
```

<a id="sym-1221935"></a>

## FMath::GetRangePct

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1070 · function

```
auto FMath::GetRangePct(UE::Math::TVector2<T> const & Range,T2 Value)
```

Возвращает результат GetRangePct с аргументами Range.X, Range.Y, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1070–1073

```
1072 Возвращает GetRangePct(Range.X, Range.Y, Value)
```

<a id="sym-1221936"></a>

## FMath::GetRangeValue

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1077 · function

```
auto FMath::GetRangeValue(UE::Math::TVector2<T> const & Range,T2 Pct)
```

Возвращает результат Lerp с аргументами Range.X, Range.Y, Pct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1077–1080

```
1079 Возвращает Lerp(Range.X, Range.Y, Pct)
```

<a id="sym-1221937"></a>

## FMath::GetMappedRangeValueClamped

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1084 · function

```
auto FMath::GetMappedRangeValueClamped(const UE::Math::TVector2<T> & InputRange,const UE::Math::TVector2<T> & OutputRange,const T2 Value)
```

AST · строки 1084–1089

```
1086 Операция — using RangePctType = decltype(T() * T2());
1087 Объявляет — const RangePctType ClampedPct = Clamp<RangePctType>(GetRangePct(InputRange, Value), 0.f, 1.f);
1088 Возвращает GetRangeValue(OutputRange, ClampedPct)
```

<a id="sym-1221938"></a>

## FMath::GetMappedRangeValueUnclamped

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1093 · function

```
UE_FORCEINLINE_HINT auto FMath::GetMappedRangeValueUnclamped(const UE::Math::TVector2<T> & InputRange,const UE::Math::TVector2<T> & OutputRange,const T2 Value)
```

AST · строки 1093–1096

```
1095 Возвращает GetRangeValue(OutputRange, GetRangePct(InputRange, Value))
```

<a id="sym-1221939"></a>

## FMath::GetRangePct

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1099 · function

```
UE_FORCEINLINE_HINT double FMath::GetRangePct(TRange<T> const & Range,T Value)
```

AST · строки 1099–1102

```
1101 Возвращает GetRangePct(Range.GetLowerBoundValue(), Range.GetUpperBoundValue(), Value)
```

<a id="sym-1221940"></a>

## FMath::GetRangeValue

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1105 · function

```
UE_FORCEINLINE_HINT T FMath::GetRangeValue(TRange<T> const & Range,T Pct)
```

AST · строки 1105–1108

```
1107 Возвращает FMath::Lerp<T>(Range.GetLowerBoundValue(), Range.GetUpperBoundValue(), Pct)
```

<a id="sym-1221941"></a>

## FMath::GetMappedRangeValueClamped

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1111 · function

```
T FMath::GetMappedRangeValueClamped(const TRange<T> & InputRange,const TRange<T> & OutputRange,const T Value)
```

AST · строки 1111–1115

```
1113 Объявляет — const T ClampedPct = FMath::Clamp<T>(GetRangePct(InputRange, Value), 0, 1);
1114 Возвращает GetRangeValue(OutputRange, ClampedPct)
```

<a id="sym-1221942"></a>

## FMath::Lerp

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1123 · function

```
UE_FORCEINLINE_HINT T FMath::Lerp(const T & A,const T & B,const U & Alpha)
```

AST · строки 1123–1126

```
1125 Возвращает (T)(A + Alpha * (B-A))
```

<a id="sym-1221943"></a>

## FMath::Lerp

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1134 · function

```
UE_FORCEINLINE_HINT T FMath::Lerp(const T & A,const T & B,const U & Alpha)
```

AST · строки 1134–1137

```
1136 Возвращает TCustomLerp<T>::Lerp(A, B, Alpha)
```

<a id="sym-1221944"></a>

## FMath::Lerp

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1146 · function

```
decltype(A * B) FMath::Lerp(const T1 & A,const T2 & B,const T3 & Alpha)
```

AST · строки 1146–1150

```
1148 Операция — using ABType = decltype(A * B);
1149 Возвращает Lerp(ABType(A), ABType(B), Alpha)
```

<a id="sym-1221945"></a>

## FMath::LerpStable

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1154 · function

```
UE_FORCEINLINE_HINT T FMath::LerpStable(const T & A,const T & B,double Alpha)
```

AST · строки 1154–1157

```
1156 Возвращает (T)((A * (1.0 - Alpha)) + (B * Alpha))
```

<a id="sym-1221946"></a>

## FMath::LerpStable

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1161 · function

```
UE_FORCEINLINE_HINT T FMath::LerpStable(const T & A,const T & B,float Alpha)
```

AST · строки 1161–1164

```
1163 Возвращает (T)((A * (1.0f - Alpha)) + (B * Alpha))
```

<a id="sym-1221947"></a>

## FMath::LerpStable

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1173 · function

```
decltype(A * B) FMath::LerpStable(const T1 & A,const T2 & B,const T3 & Alpha)
```

AST · строки 1173–1177

```
1175 Операция — using ABType = decltype(A * B);
1176 Возвращает LerpStable(ABType(A), ABType(B), Alpha)
```

<a id="sym-1221948"></a>

## FMath::BiLerp

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1185 · function

```
T FMath::BiLerp(const T & P00,const T & P10,const T & P01,const T & P11,const U & FracX,const U & FracY)
```

AST · строки 1185–1192

```
1187 Возвращает Lerp( Lerp(P00,P10,FracX), Lerp(P01,P11,FracX), FracY )
```

<a id="sym-1221949"></a>

## FMath::BiLerp

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1200 · function

```
UE_FORCEINLINE_HINT T FMath::BiLerp(const T & P00,const T & P10,const T & P01,const T & P11,const U & FracX,const U & FracY)
```

AST · строки 1200–1203

```
1202 Возвращает TCustomLerp<T>::BiLerp(P00, P10, P01, P11, FracX, FracY)
```

<a id="sym-1221950"></a>

## FMath::CubicInterp

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1219 · function

```
T FMath::CubicInterp(const T & P0,const T & T0,const T & P1,const T & T1,const U & A)
```

AST · строки 1219–1225

```
1221 Объявляет — const U A2 = A * A;
1222 Объявляет — const U A3 = A2 * A;
1224 Возвращает T((((2*A3)-(3*A2)+1) * P0) + ((A3-(2*A2)+A) * T0) + ((A3-A2) * T1) + (((-2*A3)+(3*A2)) * P1))
```

<a id="sym-1221951"></a>

## FMath::CubicInterp

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1233 · function

```
UE_FORCEINLINE_HINT T FMath::CubicInterp(const T & P0,const T & T0,const T & P1,const T & T1,const U & A)
```

AST · строки 1233–1236

```
1235 Возвращает TCustomLerp<T>::CubicInterp(P0, T0, P1, T1, A)
```

<a id="sym-1221952"></a>

## FMath::CubicInterpDerivative

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1248 · function

```
T FMath::CubicInterpDerivative(const T & P0,const T & T0,const T & P1,const T & T1,const U & A)
```

AST · строки 1248–1257

```
1250 Объявляет — T a = 6.f*P0 + 3.f*T0 + 3.f*T1 - 6.f*P1;
1251 Объявляет — T b = -6.f*P0 - 4.f*T0 - 2.f*T1 + 6.f*P1;
1252 Объявляет — T c = T0;
1254 Объявляет — const U A2 = A * A;
1256 Возвращает T((a * A2) + (b * A) + c)
```

<a id="sym-1221953"></a>

## FMath::CubicInterpSecondDerivative

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1269 · function

```
T FMath::CubicInterpSecondDerivative(const T & P0,const T & T0,const T & P1,const T & T1,const U & A)
```

AST · строки 1269–1275

```
1271 Объявляет — T a = 12.f*P0 + 6.f*T0 + 6.f*T1 - 12.f*P1;
1272 Объявляет — T b = -6.f*P0 - 4.f*T0 - 2.f*T1 + 6.f*P1;
1274 Возвращает (a * A) + b
```

<a id="sym-1221954"></a>

## FMath::InterpEaseIn

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1279 · function

```
T FMath::InterpEaseIn(const T & A,const T & B,float Alpha,float Exp)
```

AST · строки 1279–1283

```
1281 Объявляет — float const ModifiedAlpha = Pow(Alpha, Exp);
1282 Возвращает Lerp<T>(A, B, ModifiedAlpha)
```

<a id="sym-1221955"></a>

## FMath::InterpEaseOut

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1287 · function

```
T FMath::InterpEaseOut(const T & A,const T & B,float Alpha,float Exp)
```

AST · строки 1287–1291

```
1289 Объявляет — float const ModifiedAlpha = 1.f - Pow(1.f - Alpha, Exp);
1290 Возвращает Lerp<T>(A, B, ModifiedAlpha)
```

<a id="sym-1221956"></a>

## FMath::InterpEaseInOut

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1295 · function

```
T FMath::InterpEaseInOut(const T & A,const T & B,float Alpha,float Exp)
```

AST · строки 1295–1300

```
1297 Возвращает Lerp<T>(A, B, (Alpha < 0.5f) ? InterpEaseIn(0.f, 1.f, Alpha * 2.f, Exp) * 0.5f : InterpEaseOut(0.f, 1.f, Alpha * 2.f - 1.f, Exp) * 0.5f + 0.5f)
```

<a id="sym-1221957"></a>

## FMath::InterpStep

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1304 · function

```
T FMath::InterpStep(const T & A,const T & B,float Alpha,int32 Steps)
```

AST · строки 1304–1319

```
1306 Если (Steps <= 1 || Alpha <= 0)
1308   Возвращает A
1310 Иначе
1310   Если (Alpha >= 1)
1312     Возвращает B
1315 Объявляет — const float StepsAsFloat = static_cast<float>(Steps);
1316 Объявляет — const float NumIntervals = StepsAsFloat - 1.f;
1317 Объявляет — float const ModifiedAlpha = FloorToFloat(Alpha * StepsAsFloat) / NumIntervals;
1318 Возвращает Lerp<T>(A, B, ModifiedAlpha)
```

<a id="sym-1221958"></a>

## FMath::InterpSinIn

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1323 · function

```
T FMath::InterpSinIn(const T & A,const T & B,float Alpha)
```

AST · строки 1323–1327

```
1325 Объявляет — float const ModifiedAlpha = -1.f * Cos(Alpha * UE_HALF_PI) + 1.f;
1326 Возвращает Lerp<T>(A, B, ModifiedAlpha)
```

<a id="sym-1221959"></a>

## FMath::InterpSinOut

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1331 · function

```
T FMath::InterpSinOut(const T & A,const T & B,float Alpha)
```

AST · строки 1331–1335

```
1333 Объявляет — float const ModifiedAlpha = Sin(Alpha * UE_HALF_PI);
1334 Возвращает Lerp<T>(A, B, ModifiedAlpha)
```

<a id="sym-1221960"></a>

## FMath::InterpSinInOut

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1339 · function

```
T FMath::InterpSinInOut(const T & A,const T & B,float Alpha)
```

AST · строки 1339–1344

```
1341 Возвращает Lerp<T>(A, B, (Alpha < 0.5f) ? InterpSinIn(0.f, 1.f, Alpha * 2.f) * 0.5f : InterpSinOut(0.f, 1.f, Alpha * 2.f - 1.f) * 0.5f + 0.5f)
```

<a id="sym-1221961"></a>

## FMath::InterpExpoIn

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1348 · function

```
T FMath::InterpExpoIn(const T & A,const T & B,float Alpha)
```

AST · строки 1348–1352

```
1350 Объявляет — float const ModifiedAlpha = (Alpha == 0.f) ? 0.f : Pow(2.f, 10.f * (Alpha - 1.f));
1351 Возвращает Lerp<T>(A, B, ModifiedAlpha)
```

<a id="sym-1221962"></a>

## FMath::InterpExpoOut

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1356 · function

```
T FMath::InterpExpoOut(const T & A,const T & B,float Alpha)
```

AST · строки 1356–1360

```
1358 Объявляет — float const ModifiedAlpha = (Alpha == 1.f) ? 1.f : -Pow(2.f, -10.f * Alpha) + 1.f;
1359 Возвращает Lerp<T>(A, B, ModifiedAlpha)
```

<a id="sym-1221963"></a>

## FMath::InterpExpoInOut

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1364 · function

```
T FMath::InterpExpoInOut(const T & A,const T & B,float Alpha)
```

AST · строки 1364–1369

```
1366 Возвращает Lerp<T>(A, B, (Alpha < 0.5f) ? InterpExpoIn(0.f, 1.f, Alpha * 2.f) * 0.5f : InterpExpoOut(0.f, 1.f, Alpha * 2.f - 1.f) * 0.5f + 0.5f)
```

<a id="sym-1221964"></a>

## FMath::InterpCircularIn

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1373 · function

```
T FMath::InterpCircularIn(const T & A,const T & B,float Alpha)
```

AST · строки 1373–1377

```
1375 Объявляет — float const ModifiedAlpha = -1.f * (Sqrt(1.f - Alpha * Alpha) - 1.f);
1376 Возвращает Lerp<T>(A, B, ModifiedAlpha)
```

<a id="sym-1221965"></a>

## FMath::InterpCircularOut

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1381 · function

```
T FMath::InterpCircularOut(const T & A,const T & B,float Alpha)
```

AST · строки 1381–1386

```
1383 Обновляет Alpha операцией -= с 1.f
1384 Объявляет — float const ModifiedAlpha = Sqrt(1.f - Alpha * Alpha);
1385 Возвращает Lerp<T>(A, B, ModifiedAlpha)
```

<a id="sym-1221966"></a>

## FMath::InterpCircularInOut

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1390 · function

```
T FMath::InterpCircularInOut(const T & A,const T & B,float Alpha)
```

AST · строки 1390–1395

```
1392 Возвращает Lerp<T>(A, B, (Alpha < 0.5f) ? InterpCircularIn(0.f, 1.f, Alpha * 2.f) * 0.5f : InterpCircularOut(0.f, 1.f, Alpha * 2.f - 1.f) * 0.5f + 0.5f)
```

<a id="sym-1221967"></a>

## FMath::LerpRange

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1400 · prototype

```
UE::Math::TRotator<T> FMath::LerpRange(const UE::Math::TRotator<T> & A,const UE::Math::TRotator<T> & B,U Alpha)
```

Комментарий исходника

```
Rotator specific interpolation
Similar to Lerp, but does not take the shortest path. Allows interpolation over more than 180 degrees.
```

<a id="sym-1221968"></a>

## FMath::CubicCRSplineInterp

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1414 · function

```
U FMath::CubicCRSplineInterp(const U & P0,const U & P1,const U & P2,const U & P3,const float T0,const float T1,const float T2,const float T3,const float T)
```

AST · строки 1414–1430

```
1417 Объявляет — float InvT1MinusT0 = 1.0f / (T1 - T0);
1418 Объявляет — U L01 = ( P0 * ((T1 - T) * InvT1MinusT0) ) + ( P1 * ((T - T0) * InvT1MinusT0) );
1419 Объявляет — float InvT2MinusT1 = 1.0f / (T2 - T1);
1420 Объявляет — U L12 = ( P1 * ((T2 - T) * InvT2MinusT1) ) + ( P2 * ((T - T1) * InvT2MinusT1) );
1421 Объявляет — float InvT3MinusT2 = 1.0f / (T3 - T2);
1422 Объявляет — U L23 = ( P2 * ((T3 - T) * InvT3MinusT2) ) + ( P3 * ((T - T2) * InvT3MinusT2) );
1424 Объявляет — float InvT2MinusT0 = 1.0f / (T2 - T0);
1425 Объявляет — U L012 = ( L01 * ((T2 - T) * InvT2MinusT0) ) + ( L12 * ((T - T0) * InvT2MinusT0) );
1426 Объявляет — float InvT3MinusT1 = 1.0f / (T3 - T1);
1427 Объявляет — U L123 = ( L12 * ((T3 - T) * InvT3MinusT1) ) + ( L23 * ((T - T1) * InvT3MinusT1) );
1429 Возвращает ( ( L012 * ((T2 - T) * InvT2MinusT1) ) + ( L123 * ((T - T1) * InvT2MinusT1) ) )
```

<a id="sym-1221969"></a>

## FMath::CubicCRSplineInterpSafe

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1434 · function

```
U FMath::CubicCRSplineInterpSafe(const U & P0,const U & P1,const U & P2,const U & P3,const float T0,const float T1,const float T2,const float T3,const float T)
```

AST · строки 1434–1461

```
1437 Объявляет — float T1MinusT0 = (T1 - T0);
1438 Объявляет — float T2MinusT1 = (T2 - T1);
1439 Объявляет — float T3MinusT2 = (T3 - T2);
1440 Объявляет — float T2MinusT0 = (T2 - T0);
1441 Объявляет — float T3MinusT1 = (T3 - T1);
1442 Если (FMath::IsNearlyZero(T1MinusT0) || FMath::IsNearlyZero(T2MinusT1) || FMath::IsNearlyZero(T3MinusT2) || FMath::IsNearlyZero(T2MinusT0) || FMath::IsNearlyZero(T3MinusT1))
1445   Возвращает P1
1448 Объявляет — float InvT1MinusT0 = 1.0f / T1MinusT0;
1449 Объявляет — U L01 = (P0 * ((T1 - T) * InvT1MinusT0)) + (P1 * ((T - T0) * InvT1MinusT0));
1450 Объявляет — float InvT2MinusT1 = 1.0f / T2MinusT1;
1451 Объявляет — U L12 = (P1 * ((T2 - T) * InvT2MinusT1)) + (P2 * ((T - T1) * InvT2MinusT1));
1452 Объявляет — float InvT3MinusT2 = 1.0f / T3MinusT2;
1453 Объявляет — U L23 = (P2 * ((T3 - T) * InvT3MinusT2)) + (P3 * ((T - T2) * InvT3MinusT2));
1455 Объявляет — float InvT2MinusT0 = 1.0f / T2MinusT0;
1456 Объявляет — U L012 = (L01 * ((T2 - T) * InvT2MinusT0)) + (L12 * ((T - T0) * InvT2MinusT0));
1457 Объявляет — float InvT3MinusT1 = 1.0f / T3MinusT1;
1458 Объявляет — U L123 = (L12 * ((T3 - T) * InvT3MinusT1)) + (L23 * ((T - T1) * InvT3MinusT1));
1460 Возвращает ((L012 * ((T2 - T) * InvT2MinusT1)) + (L123 * ((T - T1) * InvT2MinusT1)))
```

<a id="sym-1221970"></a>

## FMath::VInterpNormalRotationTo

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1467 · prototype

```
FVector FMath::VInterpNormalRotationTo(const FVector & Current,const FVector & Target,float DeltaTime,float RotationSpeedDegrees)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197436)

Комментарий исходника

```
Interpolate a normal vector Current to Target, by interpolating the angle between those vectors with constant step.
```

<a id="sym-1221971"></a>

## FMath::VInterpConstantTo

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1470 · prototype

```
FVector FMath::VInterpConstantTo(const FVector & Current,const FVector & Target,float DeltaTime,float InterpSpeed)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197437)

Комментарий исходника

```
Interpolate vector from Current to Target with constant step
```

<a id="sym-1221972"></a>

## FMath::VInterpTo

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1473 · prototype

```
FVector FMath::VInterpTo(const FVector & Current,const FVector & Target,float DeltaTime,float InterpSpeed)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197438)

Комментарий исходника

```
Interpolate vector from Current to Target. Scaled by distance to Target, so it has a strong start speed and ease out.
```

<a id="sym-1221973"></a>

## FMath::Vector2DInterpConstantTo

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1476 · prototype

```
FVector2D FMath::Vector2DInterpConstantTo(const FVector2D & Current,const FVector2D & Target,float DeltaTime,float InterpSpeed)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197439)

Комментарий исходника

```
Interpolate vector2D from Current to Target with constant step
```

<a id="sym-1221974"></a>

## FMath::Vector2DInterpTo

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1480 · prototype

```
UE::Math::TVector2<T> FMath::Vector2DInterpTo(const UE::Math::TVector2<T> & Current,const UE::Math::TVector2<T> & Target,float DeltaTime,float InterpSpeed)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197440)

Комментарий исходника

```
Interpolate vector2D from Current to Target. Scaled by distance to Target, so it has a strong start speed and ease out.
```

<a id="sym-1221975"></a>

## FMath::RInterpConstantTo

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1483 · prototype

```
FRotator FMath::RInterpConstantTo(const FRotator & Current,const FRotator & Target,float DeltaTime,float InterpSpeed)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197441)

Комментарий исходника

```
Interpolate rotator from Current to Target with constant step
```

<a id="sym-1221976"></a>

## FMath::RInterpTo

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1486 · prototype

```
FRotator FMath::RInterpTo(const FRotator & Current,const FRotator & Target,float DeltaTime,float InterpSpeed)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197442)

Комментарий исходника

```
Interpolate rotator from Current to Target. Scaled by distance to Target, so it has a strong start speed and ease out.
```

<a id="sym-1221977"></a>

## FMath::FInterpConstantTo

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1490 · function

```
auto FMath::FInterpConstantTo(T1 Current,T2 Target,T3 DeltaTime,T4 InterpSpeed)
```

AST · строки 1490–1505

```
1492 Операция — static_assert(!std::is_same_v<T1, bool> && !std::is_same_v<T2, bool>, "Boolean types may not be interpolated");
1493 Операция — using RetType = decltype(T1() * T2() * T3() * T4());
1495 Объявляет — const RetType Dist = Target - Current;
1498 Если ( FMath::Square(Dist) < UE_SMALL_NUMBER )
1500   Возвращает static_cast<RetType>(Target)
1503 Объявляет — const RetType Step = InterpSpeed * DeltaTime;
1504 Возвращает Current + FMath::Clamp(Dist, -Step, Step)
```

<a id="sym-1221978"></a>

## FMath::FInterpTo

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1509 · function

```
auto FMath::FInterpTo(T1 Current,T2 Target,T3 DeltaTime,T4 InterpSpeed)
```

AST · строки 1509–1533

```
1511 Операция — static_assert(!std::is_same_v<T1, bool> && !std::is_same_v<T2, bool>, "Boolean types may not be interpolated");
1512 Операция — using RetType = decltype(T1() * T2() * T3() * T4());
1515 Если ( InterpSpeed <= 0.f )
1517   Возвращает static_cast<RetType>(Target)
1521 Объявляет — const RetType Dist = Target - Current;
1524 Если ( FMath::Square(Dist) < UE_SMALL_NUMBER )
1526   Возвращает static_cast<RetType>(Target)
1530 Объявляет — const RetType DeltaMove = Dist * FMath::Clamp<RetType>(DeltaTime * InterpSpeed, 0.f, 1.f);
1532 Возвращает Current + DeltaMove
```

<a id="sym-1221979"></a>

## FMath::CInterpTo

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1536 · prototype

```
FLinearColor FMath::CInterpTo(const FLinearColor & Current,const FLinearColor & Target,float DeltaTime,float InterpSpeed)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197443)

Комментарий исходника

```
Interpolate Linear Color from Current to Target. Scaled by distance to Target, so it has a strong start speed and ease out.
```

<a id="sym-1221980"></a>

## FMath::QInterpConstantTo

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1540 · prototype

```
UE::Math::TQuat<T> FMath::QInterpConstantTo(const UE::Math::TQuat<T> & Current,const UE::Math::TQuat<T> & Target,float DeltaTime,float InterpSpeed)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197444)

Комментарий исходника

```
Interpolate quaternion from Current to Target with constant step (in radians)
```

<a id="sym-1221981"></a>

## FMath::QInterpTo

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1544 · prototype

```
UE::Math::TQuat<T> FMath::QInterpTo(const UE::Math::TQuat<T> & Current,const UE::Math::TQuat<T> & Target,float DeltaTime,float InterpSpeed)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197447)

Комментарий исходника

```
Interpolate quaternion from Current to Target. Scaled by angle to Target, so it has a strong start speed and ease out.
```

<a id="sym-1221982"></a>

## FMath::InvExpApprox

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1553 · function

```
T FMath::InvExpApprox(T X)
```

AST · строки 1553–1559

```
1555 Объявляет — constexpr T A(1.00746054f);
1556 Объявляет — constexpr T B(0.45053901f);
1557 Объявляет — constexpr T C(0.25724632f);
1558 Возвращает 1 / (1 + A * X + B * X * X + C * X * X * X)
```

<a id="sym-1221983"></a>

## FMath::ExponentialSmoothingApprox

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1572 · function

```
void FMath::ExponentialSmoothingApprox(T & InOutValue,const T & InTargetValue,const float InDeltaTime,const float InSmoothingTime)
```

AST · строки 1572–1588

```
1578 Если (InSmoothingTime > UE_KINDA_SMALL_NUMBER)
1580   Объявляет — const float A = InDeltaTime / InSmoothingTime;
1581   Объявляет — float Exp = InvExpApprox(A);
1582   Записывает в InOutValue значение InTargetValue + (InOutValue - InTargetValue) * Exp
1584 Иначе
1586   Записывает в InOutValue значение InTargetValue
```

<a id="sym-1221984"></a>

## FMath::CriticallyDampedSmoothing

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1608 · function

```
void FMath::CriticallyDampedSmoothing(T & InOutValue,T & InOutValueRate,const T & InTargetValue,const T & InTargetValueRate,const float InDeltaTime,const float InSmoothingTime)
```

AST · строки 1608–1652

```
1616 Если (InSmoothingTime > UE_KINDA_SMALL_NUMBER)
1631   Объявляет — T AdjustedTarget = InTargetValue + InTargetValueRate * InSmoothingTime;
1633   Объявляет — const float W = 2.0f / InSmoothingTime;
1634   Объявляет — const float A = W * InDeltaTime;
1636   Объявляет — const float Exp = InvExpApprox(A);
1637   Объявляет — T X0 = InOutValue - AdjustedTarget;
1638   Объявляет — const T B = (InOutValueRate + X0 * W) * InDeltaTime;
1639   Записывает в InOutValue значение AdjustedTarget + (X0 + B) * Exp
1640   Записывает в InOutValueRate значение (InOutValueRate - B * W) * Exp
1642 Иначе
1642   Если (InDeltaTime > 0.0f)
1644     Записывает в InOutValueRate значение (InTargetValue - InOutValue) / InDeltaTime
1645     Записывает в InOutValue значение InTargetValue
1647   Иначе
1649     Записывает в InOutValue значение InTargetValue
1650     Записывает в InOutValueRate значение T(0)
```

<a id="sym-1221985"></a>

## FMath::SpringDamper

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1670 · function

```
void FMath::SpringDamper(T & InOutValue,T & InOutValueRate,const T & InTargetValue,const T & InTargetValueRate,const float InDeltaTime,const float InUndampedFrequency,const float InDampingRatio)
```

AST · строки 1670–1751

```
1679 Если (InDeltaTime <= 0.0f)
1681   Завершает вызов без значения
1684 Объявляет — float W = InUndampedFrequency * UE_TWO_PI;
1686 Если (W < UE_SMALL_NUMBER)
1688   Обновляет InOutValue операцией += с InOutValueRate * InDeltaTime
1689   Завершает вызов без значения
1691 Иначе
1691   Если (InDampingRatio < UE_SMALL_NUMBER)
1693     Объявляет — T Err = InOutValue - InTargetValue;
1694     Объявляет — const T B = InOutValueRate / W;
1695     Объявляет — float S, C;
1696     Вызывает FMath::SinCos(&S, &C, W * InDeltaTime)
1697     Записывает в InOutValue значение InTargetValue + Err * C + B * S
1698     Записывает в InOutValueRate значение InOutValueRate * C - Err * (W * S)
1699     Завершает вызов без значения
1703 Объявляет — float SmoothingTime = 2.0f / W;
1704 Объявляет — T AdjustedTarget = InTargetValue + InTargetValueRate * (InDampingRatio * SmoothingTime);
1705 Объявляет — T Err = InOutValue - AdjustedTarget;
1708 Если (InDampingRatio > 1.0f)
1710   Объявляет — const float WD = W * FMath::Sqrt(FMath::Square(InDampingRatio) - 1.0f);
1711   Объявляет — const T C2 = -(InOutValueRate + (W * InDampingRatio - WD) * Err) / (2.0f * WD);
1712   Объявляет — const T C1 = Err - C2;
1713   Объявляет — const float A1 = (WD - InDampingRatio * W);
1714   Объявляет — const float A2 = -(WD + InDampingRatio * W);
1716   Объявляет — const float A1_DT = -A1 * InDeltaTime;
1717   Объявляет — const float A2_DT = -A2 * InDeltaTime;
1719   Объявляет — const float E1 = InvExpApprox(A1_DT);
1722   Объявляет — const float E2 = InvExpApprox(A2_DT);
1723   Записывает в InOutValue значение AdjustedTarget + E1 * C1 + E2 * C2
1724   Записывает в InOutValueRate значение E1 * C1 * A1 + E2 * C2 * A2
1726 Иначе
1726   Если (InDampingRatio < 1.0f)
1728     Объявляет — const float WD = W * FMath::Sqrt(1.0f - FMath::Square(InDampingRatio));
1729     Объявляет — const T A = Err;
1730     Объявляет — const T B = (InOutValueRate + Err * (InDampingRatio * W)) / WD;
1731     Объявляет — float S, C;
1732     Вызывает FMath::SinCos(&S, &C, WD * InDeltaTime)
1733     Объявляет — const float E0 = InDampingRatio * W * InDeltaTime;
1735     Объявляет — const float E = InvExpApprox(E0);
1736     Записывает в InOutValue значение E * (A * C + B * S)
1737     Записывает в InOutValueRate значение -InOutValue * InDampingRatio * W
1738     Обновляет InOutValueRate операцией += с E * (B * (WD * C) - A * (WD * S))
1739     Обновляет InOutValue операцией += с AdjustedTarget
1741   Иначе
1743     Объявляет — const T& C1 = Err;
1744     Объявляет — T C2 = InOutValueRate + Err * W;
1745     Объявляет — const float E0 = W * InDeltaTime;
1747     Объявляет — float E = InvExpApprox(E0);
1748     Записывает в InOutValue значение AdjustedTarget + (C1 + C2 * InDeltaTime) * E
1749     Записывает в InOutValueRate значение (C2 - C1 * W - C2 * (W * InDeltaTime)) * E
```

<a id="sym-1221986"></a>

## FMath::SpringDamperSmoothing

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1769 · function

```
void FMath::SpringDamperSmoothing(T & InOutValue,T & InOutValueRate,const T & InTargetValue,const T & InTargetValueRate,const float InDeltaTime,const float InSmoothingTime,const float InDampingRatio)
```

AST · строки 1769–1792

```
1778 Если (InSmoothingTime < UE_SMALL_NUMBER)
1780   Если (InDeltaTime <= 0.0f)
1782     Завершает вызов без значения
1784   Записывает в InOutValueRate значение (InTargetValue - InOutValue) / InDeltaTime
1785   Записывает в InOutValue значение InTargetValue
1786   Завершает вызов без значения
1790 Объявляет — float UndampedFrequency = 1.0f / (UE_PI * InSmoothingTime);
1791 Вызывает SpringDamper(InOutValue, InOutValueRate, InTargetValue, InTargetValueRate, InDeltaTime, UndampedFrequency, InDampingRatio)
```

<a id="sym-1221987"></a>

## FMath::MakePulsatingValue

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1803 · function

```
float FMath::MakePulsatingValue(const double InCurrentTime,const float InPulsesPerSecond,const float InPhase=0.0f)
```

AST · строки 1803–1806

```
1805 Возвращает 0.5f + 0.5f * FMath::Sin( ( ( 0.25f + InPhase ) * UE_TWO_PI ) + ( (float)InCurrentTime * UE_TWO_PI ) * InPulsesPerSecond )
```

<a id="sym-1221988"></a>

## FMath::RayPlaneIntersection

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1821 · prototype

```
UE::Math::TVector<FReal> FMath::RayPlaneIntersection(const UE::Math::TVector<FReal> & RayOrigin,const UE::Math::TVector<FReal> & RayDirection,const UE::Math::TPlane<FReal> & Plane)
```

Комментарий исходника

```
Find the intersection of a ray and a plane.  The ray has a start point with an infinite length.  Assumes that the
line and plane do indeed intersect; you must make sure they're not parallel before calling.

@param RayOrigin	The start point of the ray
@param RayDirection	The direction the ray is pointing (normalized vector)
@param Plane	The plane to intersect with

@return The point of intersection between the ray and the plane.
```

<a id="sym-1221989"></a>

## FMath::RayPlaneIntersectionParam

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1834 · prototype

```
FReal FMath::RayPlaneIntersectionParam(const UE::Math::TVector<FReal> & RayOrigin,const UE::Math::TVector<FReal> & RayDirection,const UE::Math::TPlane<FReal> & Plane)
```

Комментарий исходника

```
Find the intersection of a ray and a plane.  The ray has a start point with an infinite length.  Assumes that the
line and plane do indeed intersect; you must make sure they're not parallel before calling.

@param RayOrigin	The start point of the ray
@param RayDirection	The direction the ray is pointing (normalized vector)
@param Plane	The plane to intersect with

@return The distance parameter along ray of the point of intersection between the ray and the plane.
```

<a id="sym-1221990"></a>

## FMath::LinePlaneIntersection

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1849 · prototype

```
UE::Math::TVector<FReal> FMath::LinePlaneIntersection(const UE::Math::TVector<FReal> & Point1,const UE::Math::TVector<FReal> & Point2,const UE::Math::TVector<FReal> & PlaneOrigin,const UE::Math::TVector<FReal> & PlaneNormal)
```

Комментарий исходника

```
Find the intersection of a line and an offset plane. Assumes that the
line and plane do indeed intersect; you must make sure they're not
parallel before calling.

@param Point1 the first point defining the line
@param Point2 the second point defining the line
@param PlaneOrigin the origin of the plane
@param PlaneNormal the normal of the plane

@return The point of intersection between the line and the plane.
```

<a id="sym-1221991"></a>

## FMath::LinePlaneIntersection

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1863 · prototype

```
UE::Math::TVector<FReal> FMath::LinePlaneIntersection(const UE::Math::TVector<FReal> & Point1,const UE::Math::TVector<FReal> & Point2,const UE::Math::TPlane<FReal> & Plane)
```

Комментарий исходника

```
Find the intersection of a line and a plane. Assumes that the line and
plane do indeed intersect; you must make sure they're not parallel before
calling.

@param Point1 the first point defining the line
@param Point2 the second point defining the line
@param Plane the plane

@return The point of intersection between the line and the plane.
```

<a id="sym-1221992"></a>

## FMath::ComputeProjectedSphereScissorRect

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1868 · prototype

```
uint32 FMath::ComputeProjectedSphereScissorRect(FIntRect & InOutScissorRect,FVector SphereOrigin,float Radius,FVector ViewOrigin,const FMatrix & ViewMatrix,const FMatrix & ProjMatrix)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197420)

Комментарий исходника

```
@parma InOutScissorRect should be set to View.ViewRect before the call
@return 0: light is not visible, 1:use scissor rect, 2: no scissor rect needed
```

<a id="sym-1221993"></a>

## FMath::ComputeBoundingSphereForCone

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1877 · prototype

```
UE::Math::TSphere<FReal> FMath::ComputeBoundingSphereForCone(UE::Math::TVector<FReal> const & ConeOrigin,UE::Math::TVector<FReal> const & ConeDirection,FReal ConeRadius,FReal CosConeAngle,FReal SinConeAngle)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220304)

Комментарий исходника

```
@param ConeOrigin Cone origin
@param ConeDirection Cone direction
@param ConeRadius Cone Radius
@param CosConeAngle Cos of the cone angle
@param SinConeAngle Sin of the cone angle
@return Minimal bounding sphere encompassing given cone
```

<a id="sym-1221994"></a>

## FMath::PlaneAABBIntersection

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1885 · prototype

```
bool FMath::PlaneAABBIntersection(const FPlane & P,const FBox & AABB)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197422)

Комментарий исходника

```
Determine if a plane and an AABB intersect
@param P - the plane to test
@param AABB - the axis aligned bounding box to test
@return if collision occurs
```

<a id="sym-1221995"></a>

## FMath::PlaneAABBRelativePosition

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1894 · prototype

```
int32 FMath::PlaneAABBRelativePosition(const FPlane & P,const FBox & AABB)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197421)

Комментарий исходника

```
Determine the position of an AABB relative to a plane:
completely above (in the direction of the normal of the plane), completely below or intersects it
@param P - the plane to test
@param AABB - the axis aligned bounding box to test
@return -1 if below, 1 if above, 0 if intersects
```

<a id="sym-1221996"></a>

## FMath::SphereAABBIntersection

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1910 · prototype

```
bool FMath::SphereAABBIntersection(const UE::Math::TVector<FReal> & SphereCenter,const FReal RadiusSquared,const UE::Math::TBox<FReal> & AABB)
```

[Разбор связанной реализации](symbols-1219.md#sym-1218583)

Комментарий исходника

```
Performs a sphere vs box intersection test using Arvo's algorithm:

for each i in (x, y, z)
	if (SphereCenter(i) < BoxMin(i)) d2 += (SphereCenter(i) - BoxMin(i)) ^ 2
	else if (SphereCenter(i) > BoxMax(i)) d2 += (SphereCenter(i) - BoxMax(i)) ^ 2

@param SphereCenter the center of the sphere being tested against the AABB
@param RadiusSquared the size of the sphere being tested
@param AABB the box being tested against

@return Whether the sphere/box intersect or not.
```

<a id="sym-1221997"></a>

## FMath::SphereAABBIntersection

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1916 · prototype

```
bool FMath::SphereAABBIntersection(const UE::Math::TSphere<FReal> & Sphere,const UE::Math::TBox<FReal> & AABB)
```

[Разбор связанной реализации](symbols-1219.md#sym-1218584)

Комментарий исходника

```
Converts a sphere into a point plus radius squared for the test above
```

<a id="sym-1221998"></a>

## FMath::PointBoxIntersection

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1920 · prototype

```
bool FMath::PointBoxIntersection(const UE::Math::TVector<FReal> & Point,const UE::Math::TBox<FReal> & Box)
```

[Разбор связанной реализации](symbols-1219.md#sym-1218580)

Комментарий исходника

```
Determines whether a point is inside a box.
```

<a id="sym-1221999"></a>

## FMath::LineBoxIntersection

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1924 · prototype

```
bool FMath::LineBoxIntersection(const UE::Math::TBox<FReal> & Box,const UE::Math::TVector<FReal> & Start,const UE::Math::TVector<FReal> & End,const UE::Math::TVector<FReal> & Direction)
```

[Разбор связанной реализации](symbols-1219.md#sym-1218581)

Комментарий исходника

```
Determines whether a line intersects a box.
```

<a id="sym-1222000"></a>

## FMath::LineBoxIntersection

Source/Runtime/Core/Public/Math/UnrealMathUtility.h, строка 1928 · prototype

```
bool FMath::LineBoxIntersection(const UE::Math::TBox<FReal> & Box,const UE::Math::TVector<FReal> & Start,const UE::Math::TVector<FReal> & End,const UE::Math::TVector<FReal> & Direction,const UE::Math::TVector<FReal> & OneOverDirection)
```

[Разбор связанной реализации](symbols-1219.md#sym-1218582)

Комментарий исходника

```
Determines whether a line intersects a box. This overload avoids the need to do the reciprocal every time.
```

