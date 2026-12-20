# Записи 894001–895000

[По модулям](README.md) · [Предыдущий том](symbols-0894.md) · [Следующий том](symbols-0896.md)

<a id="sym-894001"></a>

## TRemoteControlTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 702 · function

```
bool TRemoteControlTypeTraits::IsSupportedRangeType()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 702–702

```
702 Возвращает false
```

<a id="sym-894002"></a>

## TRemoteControlTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 705 · function

```
bool TRemoteControlTypeTraits::IsSupportedMappingType()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 705–705

```
705 Возвращает true
```

<a id="sym-894003"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 707 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMin()
```

AST · строки 707–712

```
709 Возвращает Type(TRemoteControlTypeTraits<float>::DefaultMappingValueMin(), TRemoteControlTypeTraits<float>::DefaultMappingValueMin(), TRemoteControlTypeTraits<float>::DefaultMappingValueMin())
```

<a id="sym-894004"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 714 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMax()
```

AST · строки 714–719

```
716 Возвращает Type(TRemoteControlTypeTraits<float>::DefaultMappingValueMax(), TRemoteControlTypeTraits<float>::DefaultMappingValueMax(), TRemoteControlTypeTraits<float>::DefaultMappingValueMax())
```

<a id="sym-894005"></a>

## RemoteControlTypeUtilities::__anon90299b8b0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeUtilities.h, строка 155 · function

```
RemoteControlTypeUtilities::__anon90299b8b0102(auto&& InValues)
```

Лямбда AST · строки 155–155

```
155 Захват лямбды — []
155 Возвращает FMath::Min(InValues)
```

<a id="sym-894006"></a>

## RemoteControlTypeUtilities::__anon90299b8b0202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeUtilities.h, строка 159 · function

```
RemoteControlTypeUtilities::__anon90299b8b0202(auto&& InValues)
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — []
159 Возвращает FMath::Max(InValues)
```

<a id="sym-894007"></a>

## RemoteControlTypeUtilities::GetMetadataValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeUtilities.h, строка 167 · function

```
ValueType RemoteControlTypeUtilities::GetMetadataValue(const PropertyType * InProperty,const FName & InKey,const ValueType & InDefaultValue)
```

AST · строки 167–191

```
169 Ветка препроцессора — #if WITH_EDITORONLY_DATA
170   Если (RemoteControlTypeTraits::TNumericValueConstraint_V<ValueType>)
172     Если (InProperty->HasMetaData(InKey))
174       Если (const FNumericProperty* NumericProperty = CastField<FNumericProperty>(InProperty))
176         Если (NumericProperty->IsInteger())
178           Возвращает static_cast<ValueType>(NumericProperty->GetIntMetaData(InKey))
181         Если (NumericProperty->IsFloatingPoint())
183           Возвращает static_cast<ValueType>(NumericProperty->GetFloatMetaData(InKey))
190 Возвращает InDefaultValue
```

<a id="sym-894008"></a>

## RemoteControlTypeUtilities::GetClampedValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeUtilities.h, строка 194 · function

```
ValueType RemoteControlTypeUtilities::GetClampedValue(Func InFunc,const PropertyType * InProperty,ValueType InValue,const TArray<FName> & InMetaKeys)
```

AST · строки 194–208

```
196 Объявляет — TArray<ValueType> Params;
197 Вызывает Params.Reserve(InMetaKeys.Num())
198 Перебор — for(const FName& Key : InMetaKeys)
200   Вызывает Params.Add( RemoteControlTypeUtilities::GetMetadataValue( InProperty, Key, InValue))
207 Возвращает InFunc(Params)
```

<a id="sym-894009"></a>

## RemoteControlTypeUtilities::ClampToPropertyType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeUtilities.h, строка 212 · function

```
ValueType RemoteControlTypeUtilities::ClampToPropertyType(const FNumericProperty * InProperty,ValueType & InOutValue)
```

AST · строки 212–276

```
214 Вызывает check(InProperty)
216 Объявляет — const FName PropertyTypeName = InProperty->GetClass()->GetFName();
217 Если (InProperty->IsInteger())
219   Если (PropertyTypeName == NAME_ByteProperty)
221     Операция — using T = uint8;
222     Записывает в InOutValue значение FMath::Clamp<T>(InOutValue, TNumericLimits<T>::Min(), TNumericLimits<T>::Max())
224   Иначе
224     Если (PropertyTypeName == NAME_Int8Property)
226       Операция — using T = int8;
227       Записывает в InOutValue значение FMath::Clamp<T>(InOutValue, TNumericLimits<T>::Min(), TNumericLimits<T>::Max())
229     Иначе
229       Если (PropertyTypeName == NAME_Int16Property)
231         Операция — using T = int16;
232         Записывает в InOutValue значение FMath::Clamp<T>(InOutValue, TNumericLimits<T>::Min(), TNumericLimits<T>::Max())
234       Иначе
234         Если (PropertyTypeName == NAME_UInt16Property)
236           Операция — using T = uint16;
237           Записывает в InOutValue значение FMath::Clamp<T>(InOutValue, TNumericLimits<T>::Min(), TNumericLimits<T>::Max())
239         Иначе
239           Если (PropertyTypeName == NAME_Int32Property)
241             Операция — using T = int32;
242             Записывает в InOutValue значение FMath::Clamp<T>(InOutValue, TNumericLimits<T>::Min(), TNumericLimits<T>::Max())
244           Иначе
244             Если (PropertyTypeName == NAME_UInt32Property)
246               Операция — using T = uint32;
247               Записывает в InOutValue значение FMath::Clamp<T>(InOutValue, TNumericLimits<T>::Min(), TNumericLimits<T>::Max())
249             Иначе
249               Если (PropertyTypeName == NAME_Int64Property)
251                 Операция — using T = int64;
252                 Записывает в InOutValue значение FMath::Clamp<T>(InOutValue, TNumericLimits<T>::Min(), TNumericLimits<T>::Max())
254               Иначе
254                 Если (PropertyTypeName == NAME_UInt64Property)
256                   Операция — using T = uint64;
257                   Записывает в InOutValue значение FMath::Clamp<T>(InOutValue, TNumericLimits<T>::Min(), TNumericLimits<T>::Max())
260 Иначе
260   Если (InProperty->IsFloatingPoint())
263     Если (PropertyTypeName == NAME_FloatProperty)
265       Операция — using T = float;
266       Записывает в InOutValue значение FMath::Clamp<T>(InOutValue, TNumericLimits<T>::Lowest(), TNumericLimits<T>::Max())
268     Иначе
268       Если (PropertyTypeName == NAME_DoubleProperty)
270         Операция — using T = double;
271         Записывает в InOutValue значение FMath::Clamp<T>(InOutValue, TNumericLimits<T>::Lowest(), TNumericLimits<T>::Max())
275 Возвращает InOutValue
```

<a id="sym-894010"></a>

## RemoteControlTypeUtilities::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeUtilities.h, строка 281 · prototype

```
bool RemoteControlTypeUtilities::IsSupportedRangeType(const PropertyType * InProperty)
```

[Разбор связанной реализации](symbols-0895.md#sym-894011)

<a id="sym-894011"></a>

## RemoteControlTypeUtilities::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeUtilities.h, строка 285 · function

```
bool RemoteControlTypeUtilities::IsSupportedRangeType(const PropertyType * InProperty)
```

AST с фрагментами · строки 285–307

```
287 Вызывает check(InProperty)
289 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(InProperty))
291   Возвращает TRemoteControlPropertyTypeTraits<FArrayProperty>::IsSupportedRangeType() && IsSupportedRangeType(ArrayProperty->Inner)
294 Если (const FSetProperty* SetProperty = CastField<FSetProperty>(InProperty))
296   Возвращает TRemoteControlPropertyTypeTraits<FArrayProperty>::IsSupportedRangeType() && IsSupportedRangeType(SetProperty->ElementProp)
299 Если (const FMapProperty* MapProperty = CastField<FMapProperty>(InProperty))
301   Возвращает TRemoteControlPropertyTypeTraits<FArrayProperty>::IsSupportedRangeType() && IsSupportedRangeType(MapProperty->KeyProp)
304 Вызывает FOREACH_CAST_PROPERTY(InProperty, TRemoteControlPropertyTypeTraits<CastPropertyType>::IsSupportedRangeType())
306 Возвращает false
```

<a id="sym-894012"></a>

## RemoteControlTypeUtilities::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeUtilities.h, строка 311 · prototype

```
bool RemoteControlTypeUtilities::IsSupportedMappingType(const PropertyType * InProperty)
```

[Разбор связанной реализации](symbols-0895.md#sym-894013)

Комментарий исходника

```
Is ValueType supported as a mapping (property output) value?
```

<a id="sym-894013"></a>

## RemoteControlTypeUtilities::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeUtilities.h, строка 315 · function

```
bool RemoteControlTypeUtilities::IsSupportedMappingType(const PropertyType * InProperty)
```

AST с фрагментами · строки 315–337

```
317 Вызывает check(InProperty)
319 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(InProperty))
321   Возвращает TRemoteControlPropertyTypeTraits<FArrayProperty>::IsSupportedMappingType() && IsSupportedMappingType(ArrayProperty->Inner)
324 Если (const FSetProperty* SetProperty = CastField<FSetProperty>(InProperty))
326   Возвращает TRemoteControlPropertyTypeTraits<FSetProperty>::IsSupportedMappingType() && IsSupportedMappingType(SetProperty->ElementProp)
329 Если (const FMapProperty* MapProperty = CastField<FMapProperty>(InProperty))
331   Возвращает TRemoteControlPropertyTypeTraits<FMapProperty>::IsSupportedMappingType() && IsSupportedMappingType(MapProperty->ValueProp)
334 Вызывает FOREACH_CAST_PROPERTY(InProperty, TRemoteControlPropertyTypeTraits<CastPropertyType>::IsSupportedMappingType())
336 Возвращает false
```

<a id="sym-894014"></a>

## RemoteControlTypeUtilities::GetDefaultRangeValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeUtilities.h, строка 340 · function

```
ValueType RemoteControlTypeUtilities::GetDefaultRangeValueMin()
```

AST · строки 340–343

```
342 Возвращает TRemoteControlTypeTraits<ValueType>::DefaultRangeValueMin()
```

<a id="sym-894015"></a>

## RemoteControlTypeUtilities::GetDefaultRangeValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeUtilities.h, строка 346 · function

```
ValueType RemoteControlTypeUtilities::GetDefaultRangeValueMin(const FProperty * InProperty)
```

AST · строки 346–367

```
348 Вызывает check(InProperty)
350 Если (RemoteControlTypeTraits::TNumericValueConstraint_V<ValueType>)
353   Объявляет — ValueType ValueResult = GetClampedValue(MaxOp<ValueType>, InProperty, TRemoteControlTypeTraits<ValueType>::DefaultRangeValueMin(), { ClampMinKey, UIMinKey });
356   Если (const FNumericProperty* NumericProperty = CastField<FNumericProperty>(InProperty))
358     Вызывает ClampToPropertyType<ValueType>(NumericProperty, ValueResult)
361   Возвращает ValueResult
363 Иначе
365   Возвращает TRemoteControlTypeTraits<ValueType>::DefaultRangeValueMin()
```

<a id="sym-894016"></a>

## RemoteControlTypeUtilities::GetDefaultRangeValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeUtilities.h, строка 370 · function

```
ValueType RemoteControlTypeUtilities::GetDefaultRangeValueMax()
```

AST · строки 370–373

```
372 Возвращает TRemoteControlTypeTraits<ValueType>::DefaultRangeValueMax()
```

<a id="sym-894017"></a>

## RemoteControlTypeUtilities::GetDefaultRangeValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeUtilities.h, строка 376 · function

```
ValueType RemoteControlTypeUtilities::GetDefaultRangeValueMax(const FProperty * InProperty)
```

AST · строки 376–397

```
378 Вызывает check(InProperty)
380 Если (RemoteControlTypeTraits::TNumericValueConstraint_V<ValueType>)
383   Объявляет — ValueType ValueResult = GetClampedValue(MinOp<ValueType>, InProperty, TRemoteControlTypeTraits<ValueType>::DefaultRangeValueMax(), { ClampMaxKey, UIMaxKey });
386   Если (const FNumericProperty* NumericProperty = CastField<FNumericProperty>(InProperty))
388     Вызывает ClampToPropertyType<ValueType>(NumericProperty, ValueResult)
391   Возвращает ValueResult
393 Иначе
395   Возвращает TRemoteControlTypeTraits<ValueType>::DefaultRangeValueMax()
```

<a id="sym-894018"></a>

## RemoteControlTypeUtilities::GetDefaultMappingValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeUtilities.h, строка 400 · function

```
ValueType RemoteControlTypeUtilities::GetDefaultMappingValueMin()
```

AST · строки 400–403

```
402 Возвращает TRemoteControlTypeTraits<ValueType>::DefaultMappingValueMin()
```

<a id="sym-894019"></a>

## RemoteControlTypeUtilities::GetDefaultMappingValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeUtilities.h, строка 406 · function

```
ValueType RemoteControlTypeUtilities::GetDefaultMappingValueMin(const FProperty * InProperty)
```

AST · строки 406–426

```
408 Вызывает check(InProperty)
410 Если (RemoteControlTypeTraits::TNumericValueConstraint_V<ValueType>)
412   Объявляет — ValueType ValueResult = GetClampedValue(MaxOp<ValueType>, InProperty, TRemoteControlTypeTraits<ValueType>::DefaultMappingValueMin(), { ClampMinKey, UIMinKey });
415   Если (const FNumericProperty* NumericProperty = CastField<FNumericProperty>(InProperty))
417     Вызывает ClampToPropertyType<ValueType>(NumericProperty, ValueResult)
420   Возвращает ValueResult
422 Иначе
424   Возвращает TRemoteControlTypeTraits<ValueType>::DefaultMappingValueMin()
```

<a id="sym-894020"></a>

## RemoteControlTypeUtilities::GetDefaultMappingValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeUtilities.h, строка 432 · function

```
TSharedPtr<ValueType> RemoteControlTypeUtilities::GetDefaultMappingValueMin(const FStructProperty * InProperty)
```

AST · строки 432–448

```
434 Вызывает check(InProperty)
436 Объявляет — TSharedPtr<FStructOnScope> PopulatedStruct = MakeShared<FStructOnScope>(InProperty->Struct);
447 Возвращает PopulatedStruct
```

<a id="sym-894021"></a>

## RemoteControlTypeUtilities::GetDefaultMappingValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeUtilities.h, строка 451 · function

```
ValueType RemoteControlTypeUtilities::GetDefaultMappingValueMax()
```

AST · строки 451–454

```
453 Возвращает TRemoteControlTypeTraits<ValueType>::DefaultMappingValueMax()
```

<a id="sym-894022"></a>

## RemoteControlTypeUtilities::GetDefaultMappingValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeUtilities.h, строка 457 · function

```
ValueType RemoteControlTypeUtilities::GetDefaultMappingValueMax(const FProperty * InProperty)
```

AST · строки 457–477

```
459 Вызывает check(InProperty)
461 Если (RemoteControlTypeTraits::TNumericValueConstraint_V<ValueType>)
463   Объявляет — ValueType ValueResult = GetClampedValue(MinOp<ValueType>, InProperty, TRemoteControlTypeTraits<ValueType>::DefaultMappingValueMax(), { ClampMaxKey, UIMaxKey });
466   Если (const FNumericProperty* NumericProperty = CastField<FNumericProperty>(InProperty))
468     Вызывает ClampToPropertyType<ValueType>(NumericProperty, ValueResult)
471   Возвращает ValueResult
473 Иначе
475   Возвращает TRemoteControlTypeTraits<ValueType>::DefaultMappingValueMax()
```

<a id="sym-894023"></a>

## RemoteControlTypeUtilities::GetDefaultMappingValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeUtilities.h, строка 483 · function

```
TSharedPtr<ValueType> RemoteControlTypeUtilities::GetDefaultMappingValueMax(const FStructProperty * InProperty)
```

AST · строки 483–488

```
485 Вызывает check(InProperty)
487 Возвращает TRemoteControlTypeTraits<ValueType>::DefaultMappingValueMax()
```

<a id="sym-894024"></a>

## RemoteControlTypeUtilities::GetDefaultRangeValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeUtilities.h, строка 500 · function

```
ValueType RemoteControlTypeUtilities::GetDefaultRangeValueMin(const PropertyType * InProperty)
```

AST · строки 500–507

```
502 Вызывает check(InProperty)
504 Операция — using FTraits = TRemoteControlTypeTraits<ValueType>;
506 Возвращает GetClampedValue(MaxOp<ValueType>, InProperty, TRemoteControlTypeTraits<ValueType>::DefaultRangeValueMin(), { ClampMinKey, UIMinKey })
```

<a id="sym-894025"></a>

## RemoteControlTypeUtilities::GetDefaultRangeValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeUtilities.h, строка 514 · function

```
ValueType RemoteControlTypeUtilities::GetDefaultRangeValueMax(const FProperty * InProperty)
```

AST · строки 514–521

```
516 Вызывает check(InProperty)
518 Операция — using FTraits = TRemoteControlTypeTraits<ValueType>;
520 Возвращает GetClampedValue(MinOp<ValueType>, InProperty, TRemoteControlTypeTraits<ValueType>::DefaultRangeValueMax(), { ClampMaxKey, UIMaxKey })
```

<a id="sym-894026"></a>

## RemoteControlTypeUtilities::GetDefaultMappingValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeUtilities.h, строка 528 · function

```
ValueType RemoteControlTypeUtilities::GetDefaultMappingValueMin(const FProperty * InProperty)
```

AST · строки 528–535

```
530 Вызывает check(InProperty)
532 Операция — using FTraits = TRemoteControlTypeTraits<ValueType>;
534 Возвращает GetClampedValue(MaxOp<ValueType>, InProperty, TRemoteControlTypeTraits<ValueType>::DefaultMappingValueMin(), { ClampMinKey, UIMinKey })
```

<a id="sym-894027"></a>

## RemoteControlTypeUtilities::GetDefaultMappingValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeUtilities.h, строка 542 · function

```
ValueType RemoteControlTypeUtilities::GetDefaultMappingValueMax(const FProperty * InProperty)
```

AST · строки 542–549

```
544 Вызывает check(InProperty)
546 Операция — using FTraits = TRemoteControlTypeTraits<ValueType>;
548 Возвращает GetClampedValue(MinOp<ValueType>, InProperty, TRemoteControlTypeTraits<ValueType>::DefaultMappingValueMax(), { ClampMaxKey, UIMaxKey })
```

<a id="sym-894028"></a>

## RemoteControlTypeUtilities::GetPropertySize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeUtilities.h, строка 552 · prototype

```
SIZE_T RemoteControlTypeUtilities::GetPropertySize(const FProperty * InProperty,void * InData)
```

[Разбор связанной реализации](symbols-0894.md#sym-893755)

Комментарий исходника

```
Size of given property + data, accounting for item count (arrays, strings, etc.)
```

<a id="sym-894029"></a>

## RemoteControlTypeUtilities::GetPropertySize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeUtilities.h, строка 556 · prototype

```
SIZE_T RemoteControlTypeUtilities::GetPropertySize(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0894.md#sym-893756)

Комментарий исходника

```
Size of given property + data, accounting for item count (arrays, strings, etc.)
```

<a id="sym-894030"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RemoteControlCommon.h, строка 37 · prototype

```
ENUM_CLASS_FLAGS(ERCMask)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-894031"></a>

## FRCNetworkAddress::FRCNetworkAddress

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RemoteControlSettings.h, строка 19 · prototype

```
FRCNetworkAddress::FRCNetworkAddress()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-894032"></a>

## FRCNetworkAddress::FRCNetworkAddress

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RemoteControlSettings.h, строка 20 · function

```
FRCNetworkAddress::FRCNetworkAddress(uint8 InClassA,uint8 InClassB,uint8 InClassC,uint8 InClassD)
```

AST · строки 20–22

```
21 Инициализирует — : ClassA(InClassA), ClassB(InClassB), ClassC(InClassC), ClassD(InClassD)
22 Пустое тело функции.
```

<a id="sym-894033"></a>

## FRCNetworkAddress::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RemoteControlSettings.h, строка 24 · function

```
bool FRCNetworkAddress::operator ==(const FRCNetworkAddress & OtherNetworkAddress) const
```

AST · строки 24–30

```
26 Возвращает ClassA == OtherNetworkAddress.ClassA && ClassB == OtherNetworkAddress.ClassB && ClassC == OtherNetworkAddress.ClassC && ClassD == OtherNetworkAddress.ClassD
```

<a id="sym-894034"></a>

## GetTypeHash

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RemoteControlSettings.h, строка 38 · function

```
uint32 GetTypeHash(const FRCNetworkAddress & NetworkAddress)
```

AST · строки 38–44

```
40 Объявляет — const uint32 NetworkPartHash = HashCombine(GetTypeHash(NetworkAddress.ClassA), GetTypeHash(NetworkAddress.ClassB));
41 Объявляет — const uint32 HostPartHash = HashCombine(GetTypeHash(NetworkAddress.ClassC), GetTypeHash(NetworkAddress.ClassD));
43 Возвращает HashCombine(NetworkPartHash, HostPartHash)
```

<a id="sym-894035"></a>

## FRCNetworkAddress::ToString

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RemoteControlSettings.h, строка 49 · function

```
const FString FRCNetworkAddress::ToString() const
```

AST · строки 49–52

```
51 Возвращает FString::Printf(TEXT("%d.%d.%d.%d"), ClassA, ClassB, ClassC, ClassD)
```

<a id="sym-894036"></a>

## FRCNetworkAddressRange::FRCNetworkAddressRange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RemoteControlSettings.h, строка 79 · prototype

```
FRCNetworkAddressRange::FRCNetworkAddressRange()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-894037"></a>

## FRCNetworkAddressRange::FRCNetworkAddressRange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RemoteControlSettings.h, строка 80 · function

```
FRCNetworkAddressRange::FRCNetworkAddressRange(FRCNetworkAddress InLowerBound,FRCNetworkAddress InUpperBound)
```

AST · строки 80–82

```
81 Инициализирует — : LowerBound(InLowerBound), UpperBound(InUpperBound)
82 Пустое тело функции.
```

<a id="sym-894038"></a>

## FRCNetworkAddressRange::AllowAllIPs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RemoteControlSettings.h, строка 84 · function

```
FRCNetworkAddressRange FRCNetworkAddressRange::AllowAllIPs()
```

AST · строки 84–90

```
86 Объявляет — FRCNetworkAddressRange Range;
87 Записывает в Range.LowerBound значение { 0, 0, 0, 0 }
88 Записывает в Range.UpperBound значение { 255, 255, 255, 255 }
89 Возвращает Range
```

<a id="sym-894039"></a>

## FRCNetworkAddressRange::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RemoteControlSettings.h, строка 92 · function

```
bool FRCNetworkAddressRange::operator ==(const FRCNetworkAddressRange & OtherNetworkAddressRange) const
```

AST · строки 92–96

```
94 Возвращает LowerBound == OtherNetworkAddressRange.LowerBound && UpperBound == OtherNetworkAddressRange.UpperBound
```

<a id="sym-894040"></a>

## GetTypeHash

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RemoteControlSettings.h, строка 104 · function

```
uint32 GetTypeHash(const FRCNetworkAddressRange & NetworkAddressRange)
```

AST · строки 104–110

```
106 Объявляет — const uint32 LowerBoundHash = GetTypeHash(NetworkAddressRange.LowerBound);
107 Объявляет — const uint32 UpperBoundHash = GetTypeHash(NetworkAddressRange.UpperBound);
109 Возвращает HashCombine(LowerBoundHash, UpperBoundHash)
```

<a id="sym-894041"></a>

## FRCNetworkAddressRange::IsInRange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RemoteControlSettings.h, строка 112 · function

```
bool FRCNetworkAddressRange::IsInRange(const FString & InNetworkAddress) const
```

AST · строки 112–126

```
114 Объявляет — TArray<FString> IndividualClasses;
116 Если (InNetworkAddress.ParseIntoArray(IndividualClasses, TEXT(".")) == 4)
118   Возвращает IsInRange_Internal(FCString::Atoi(*IndividualClasses[0]) , FCString::Atoi(*IndividualClasses[1]) , FCString::Atoi(*IndividualClasses[2]) , FCString::Atoi(*IndividualClasses[3]) )
125 Возвращает false
```

<a id="sym-894042"></a>

## FRCNetworkAddressRange::IsInRange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RemoteControlSettings.h, строка 128 · function

```
bool FRCNetworkAddressRange::IsInRange(const FRCNetworkAddress & InNetworkAddress) const
```

Возвращает результат IsInRange_Internal с аргументами InNetworkAddress.ClassA , InNetworkAddress.ClassB , InNetworkAddress.ClassC , InNetworkAddress.ClassD . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–135

```
130 Возвращает IsInRange_Internal(InNetworkAddress.ClassA , InNetworkAddress.ClassB , InNetworkAddress.ClassC , InNetworkAddress.ClassD )
```

<a id="sym-894043"></a>

## FRCNetworkAddressRange::IsInRange_Internal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RemoteControlSettings.h, строка 139 · function

```
bool FRCNetworkAddressRange::IsInRange_Internal(uint8 InClassA,uint8 InClassB,uint8 InClassC,uint8 InClassD) const
```

AST · строки 139–147

```
141 Объявляет — bool bClassAIsInRange = InClassA >= LowerBound.ClassA && InClassA <= UpperBound.ClassA;
142 Объявляет — bool bClassBIsInRange = InClassB >= LowerBound.ClassB && InClassB <= UpperBound.ClassB;
143 Объявляет — bool bClassCIsInRange = InClassC >= LowerBound.ClassC && InClassC <= UpperBound.ClassC;
144 Объявляет — bool bClassDIsInRange = InClassD >= LowerBound.ClassD && InClassD <= UpperBound.ClassD;
146 Возвращает bClassAIsInRange && bClassBIsInRange && bClassCIsInRange && bClassDIsInRange
```

<a id="sym-894044"></a>

## FRCPassphrase::FRCPassphrase

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RemoteControlSettings.h, строка 168 · function

```
FRCPassphrase::FRCPassphrase()
```

AST · строки 168–168

```
168 Пустое тело функции.
```

<a id="sym-894045"></a>

## URemoteControlSettings::URemoteControlSettings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RemoteControlSettings.h, строка 186 · prototype

```
URemoteControlSettings::URemoteControlSettings()
```

[Разбор связанной реализации](symbols-0894.md#sym-893759)

<a id="sym-894046"></a>

## URemoteControlSettings::GetContainerName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RemoteControlSettings.h, строка 189 · function

```
FName URemoteControlSettings::GetContainerName() const
```

AST · строки 189–192

```
191 Возвращает "Project"
```

<a id="sym-894047"></a>

## URemoteControlSettings::GetCategoryName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RemoteControlSettings.h, строка 195 · function

```
FName URemoteControlSettings::GetCategoryName() const
```

AST · строки 195–198

```
197 Возвращает "Plugins"
```

<a id="sym-894048"></a>

## URemoteControlSettings::GetSectionName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RemoteControlSettings.h, строка 201 · function

```
FName URemoteControlSettings::GetSectionName() const
```

AST · строки 201–204

```
203 Возвращает "Remote Control"
```

<a id="sym-894049"></a>

## URemoteControlSettings::GetSectionText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RemoteControlSettings.h, строка 206 · function

```
FText URemoteControlSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "RemoteControlSettings", "RemoteControlSettingsSection", "Remote Control". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает NSLOCTEXT("RemoteControlSettings", "RemoteControlSettingsSection", "Remote Control")
```

<a id="sym-894050"></a>

## URemoteControlSettings::GetHashedPassphrases

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RemoteControlSettings.h, строка 211 · function

```
TArray<FString> URemoteControlSettings::GetHashedPassphrases() const
```

AST · строки 211–221

```
213 Объявляет — TArray<FString> OutArray;
215 Перебор — for (const FRCPassphrase& Passphrase : Passphrases)
217   Вызывает OutArray.Add(Passphrase.Passphrase)
220 Возвращает OutArray
```

<a id="sym-894051"></a>

## URemoteControlSettings::AllowClient

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RemoteControlSettings.h, строка 223 · function

```
void URemoteControlSettings::AllowClient(const FString & InClientAddressStr)
```

AST · строки 223–246

```
226 Если (IsClientAllowed(InClientAddressStr))
228   Завершает вызов без значения
232 Объявляет — TArray<FString> IndividualClasses;
234 Если (InClientAddressStr.ParseIntoArray(IndividualClasses, TEXT(".")) == 4)
236   Объявляет — FRCNetworkAddress LowerAndUpperBounds { (uint8)FCString::Atoi(*IndividualClasses[0]) // Class A , (uint8)FCString::Atoi(*IndividualClasses[1]) // Class B , (uint8)FCString::Atoi(*IndividualClasses[2]) // Class C , (uint8)FCString::Atoi(*IndividualClasses[3]) // Class D };
242   Объявляет — FRCNetworkAddressRange NewRange = { LowerAndUpperBounds, LowerAndUpperBounds };
244   Вызывает AllowlistedClients.Add(NewRange)
```

<a id="sym-894052"></a>

## URemoteControlSettings::IsClientAllowed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RemoteControlSettings.h, строка 248 · function

```
bool URemoteControlSettings::IsClientAllowed(const FString & InClientAddressStr) const
```

AST · строки 248–259

```
250 Перебор — for (const FRCNetworkAddressRange& AllowlistedClient : AllowlistedClients)
252   Если (AllowlistedClient.IsInRange(InClientAddressStr))
254     Возвращает true
258 Возвращает false
```

<a id="sym-894053"></a>

## URemoteControlSettings::GetExposedEntitiesColumnNames

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RemoteControlSettings.h, строка 262 · function

```
const TSet<FName> & URemoteControlSettings::GetExposedEntitiesColumnNames()
```

Границы Ctags · строки 262–272

```
264 Объявляет — static TSet<FName> ColumnNames = { TEXT("PropertyID") , TEXT("OwnerName") , TEXT("Subobject Path") , TEXT("Description") , TEXT("Value")};
271 Возвращает ColumnNames
```

<a id="sym-894054"></a>

## UE::RCCustomBindActionUtilities::Private::ExpandSequencePathTokens

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCCustomBindActionUtilities.cpp, строка 20 · function

```
FString UE::RCCustomBindActionUtilities::Private::ExpandSequencePathTokens(const FString & InPath)
```

AST · строки 20–29

```
23 Объявляет — FString ExpandedPath = InPath .Replace(TEXT("{project_dir}"), *FPaths::ConvertRelativePathToFull(FPaths::ProjectDir()));
26 Вызывает FPaths::NormalizeDirectoryName(ExpandedPath)
27 Вызывает FPaths::RemoveDuplicateSlashes(ExpandedPath)
28 Возвращает ExpandedPath
```

<a id="sym-894055"></a>

## UE::RCCustomBindActionUtilities::Private::TryResolvePath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCCustomBindActionUtilities.cpp, строка 34 · function

```
FString UE::RCCustomBindActionUtilities::Private::TryResolvePath(const FString & InPath)
```

AST · строки 34–51

```
37 Если (FPaths::FileExists(InPath))
39   Возвращает InPath
43 Объявляет — const FString ResolvedPath = FPaths::Combine(FPaths::ProjectContentDir(), InPath);
44 Если (FPaths::FileExists(ResolvedPath))
46   Возвращает FPaths::ConvertRelativePathToFull(ResolvedPath)
50 Возвращает ExpandSequencePathTokens(InPath)
```

<a id="sym-894056"></a>

## UE::RCCustomBindActionUtilities::Private::TryMakeRelativeToContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCCustomBindActionUtilities.cpp, строка 53 · function

```
FString UE::RCCustomBindActionUtilities::Private::TryMakeRelativeToContent(const FString & InPath)
```

AST · строки 53–65

```
55 Объявляет — const FString ContentPath = FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir());
56 Объявляет — FString ConvertedPath = ExpandSequencePathTokens(InPath);
57 Если (FPaths::IsUnderDirectory(ConvertedPath, ContentPath))
59   Если (FPaths::MakePathRelativeTo(ConvertedPath, *ContentPath))
61     Возвращает ConvertedPath
64 Возвращает InPath
```

<a id="sym-894057"></a>

## UE::RCCustomBindActionUtilities::Private::GetTextureObjectNameFromPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCCustomBindActionUtilities.cpp, строка 70 · function

```
FString UE::RCCustomBindActionUtilities::Private::GetTextureObjectNameFromPath(const FString & InPath)
```

AST · строки 70–92

```
73 Объявляет — FString TextureName = TEXT("RCExtTexture_");
76 Объявляет — FString ConvertedPath = TryMakeRelativeToContent(InPath);
79 Вызывает ConvertedPath.ReplaceInline(TEXT("{project_dir}"), TEXT("Project_"))
82 Цикл — for (const TCHAR* InvalidCharacters = INVALID_OBJECTNAME_CHARACTERS; *InvalidCharacters; ++InvalidCharacters)
84   Вызывает ConvertedPath.ReplaceCharInline(*InvalidCharacters, TEXT('_'))
87 Вызывает TextureName.Append(ConvertedPath)
90 Вызывает TextureName.Appendf(TEXT("_%x"), GetTypeHash(InPath))
91 Возвращает TextureName
```

<a id="sym-894058"></a>

## UE::RCCustomBindActionUtilities::Private::LoadAsTextureAsset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCCustomBindActionUtilities.cpp, строка 97 · function

```
UTexture2D * UE::RCCustomBindActionUtilities::Private::LoadAsTextureAsset(const FString & InPath)
```

AST · строки 97–104

```
99 Если (FPackageName::IsValidTextForLongPackageName(InPath))
101   Возвращает Cast<UTexture2D>(StaticLoadObject(UTexture2D::StaticClass(), nullptr, *InPath))
103 Возвращает nullptr
```

<a id="sym-894059"></a>

## UE::RCCustomBindActionUtilities::Private::LoadExternalAsTransientTexture

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCCustomBindActionUtilities.cpp, строка 106 · function

```
UTexture2D * UE::RCCustomBindActionUtilities::Private::LoadExternalAsTransientTexture(const FString & InPath)
```

AST · строки 106–129

```
108 Объявляет — const FString TextureName = Private::GetTextureObjectNameFromPath(InPath);
110 Если (UTexture2D* Texture = Cast<UTexture2D>(StaticFindObject(UTexture2D::StaticClass(), GetTransientPackage(), *TextureName)))
112   Возвращает Texture
115 Объявляет — const FString ResolvedPath = TryResolvePath(InPath);
117 Если (FPaths::FileExists(ResolvedPath))
120   Объявляет — UTexture2D* Texture = UKismetRenderingLibrary::ImportFileAsTexture2D(nullptr, ResolvedPath);
122   Если (Texture)
124     Вызывает Texture->Rename(*TextureName, GetTransientPackage(), REN_DontCreateRedirectors | REN_DoNotDirty)
126   Возвращает Texture
128 Возвращает nullptr
```

<a id="sym-894060"></a>

## UE::RCCustomBindActionUtilities::LoadTextureFromPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCCustomBindActionUtilities.cpp, строка 133 · function

```
UTexture * UE::RCCustomBindActionUtilities::LoadTextureFromPath(UObject * InOuter,const FString & InPath)
```

Границы Ctags · строки 133–181

```
136 Если (UTexture* TextureAsset = Private::LoadAsTextureAsset(InPath))
138   Возвращает TextureAsset
142 Если (!InOuter)
144   Возвращает Private::LoadExternalAsTransientTexture(InPath)
148 Если (const ULevel* Level = InOuter->GetTypedOuter<ULevel>())
150   Если (Level->IsInstancedLevel())
152     Возвращает Private::LoadExternalAsTransientTexture(InPath)
156 Объявляет — const FString ResolvedPath = Private::TryResolvePath(InPath);
160 Если (FPaths::FileExists(ResolvedPath))
162   Объявляет — const FString TextureName = Private::GetTextureObjectNameFromPath(InPath);
164   Если (UTexture* Texture = Cast<UTexture>(StaticFindObject(UTexture::StaticClass(), InOuter, *TextureName)))
166     Возвращает Texture
171   Объявляет — UTexture* Texture = URCExternalTexture::Create(ResolvedPath);
173   Если (Texture && InOuter)
175     Вызывает Texture->Rename(*TextureName, InOuter, REN_DontCreateRedirectors | REN_DoNotDirty)
176     Вызывает Texture->ClearFlags(RF_Transient)
178   Возвращает Texture
180 Возвращает nullptr
```

<a id="sym-894061"></a>

## UE::RCCustomBindActionUtilities::LoadTextureFromPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCCustomBindActionUtilities.cpp, строка 183 · function

```
UTexture2D * UE::RCCustomBindActionUtilities::LoadTextureFromPath(const FString & InPath)
```

Границы Ctags · строки 183–193

```
186 Если (UTexture2D* TextureAsset = Private::LoadAsTextureAsset(InPath))
188   Возвращает TextureAsset
192 Возвращает Private::LoadExternalAsTransientTexture(InPath)
```

<a id="sym-894062"></a>

## UE::RCCustomBindActionUtilities::SetTexturePropertyFromPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCCustomBindActionUtilities.cpp, строка 195 · function

```
void UE::RCCustomBindActionUtilities::SetTexturePropertyFromPath(const TSharedRef<FRemoteControlProperty> & InRemoteControlEntityAsProperty,const FString & InPath)
```

Границы Ctags · строки 195–201

```
197 Если (UTexture2D* LoadedTexture = LoadTextureFromPath(InPath))
199   Вызывает SetTextureProperty(InRemoteControlEntityAsProperty, LoadedTexture)
```

<a id="sym-894063"></a>

## UE::RCCustomBindActionUtilities::SetTexturePropertyFromPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCCustomBindActionUtilities.cpp, строка 203 · function

```
bool UE::RCCustomBindActionUtilities::SetTexturePropertyFromPath(const TSharedRef<FRemoteControlProperty> & InRemoteControlEntityAsProperty,UObject * InOuter,const FString & InPath)
```

Границы Ctags · строки 203–210

```
205 Если (UTexture* LoadedTexture = LoadTextureFromPath(InOuter, InPath))
207   Возвращает SetTextureProperty(InRemoteControlEntityAsProperty, LoadedTexture)
209 Возвращает false
```

<a id="sym-894064"></a>

## UE::RCCustomBindActionUtilities::SetTextureProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCCustomBindActionUtilities.cpp, строка 212 · function

```
bool UE::RCCustomBindActionUtilities::SetTextureProperty(const TSharedRef<FRemoteControlProperty> & InRemoteControlEntityAsProperty,UTexture * InTexture)
```

Границы Ctags · строки 212–227

```
214 Объявляет — const FProperty* RemoteControlProperty = InRemoteControlEntityAsProperty->GetProperty();
215 Если (RemoteControlProperty == nullptr)
217   Возвращает false
220 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle>& RemoteControlHandle = InRemoteControlEntityAsProperty->GetPropertyHandle();
221 Если (!ensure(RemoteControlHandle))
223   Возвращает false
226 Возвращает RemoteControlHandle->SetValue(InTexture)
```

<a id="sym-894065"></a>

## UE::RCCustomBindActionUtilities::LoadTextureFromPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCCustomBindActionUtilitiesPrivate.h, строка 12 · prototype

```
UTexture * UE::RCCustomBindActionUtilities::LoadTextureFromPath(UObject * InOuter,const FString & InPath)
```

[Разбор связанной реализации](symbols-0895.md#sym-894060)

<a id="sym-894066"></a>

## UE::RCCustomBindActionUtilities::SetTexturePropertyFromPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCCustomBindActionUtilitiesPrivate.h, строка 18 · prototype

```
bool UE::RCCustomBindActionUtilities::SetTexturePropertyFromPath(const TSharedRef<FRemoteControlProperty> & InRemoteControlEntityAsProperty,UObject * InOuter,const FString & InPath)
```

[Разбор связанной реализации](symbols-0895.md#sym-894063)

Комментарий исходника

```
Loads the texture found at the specified path, and uses it to set a Texture value in the specified RC Property
Useful e.g. for Custom External Texture Controller
```

<a id="sym-894067"></a>

## UE::RCCustomBindActionUtilities::SetTextureProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCCustomBindActionUtilitiesPrivate.h, строка 20 · prototype

```
bool UE::RCCustomBindActionUtilities::SetTextureProperty(const TSharedRef<FRemoteControlProperty> & InRemoteControlEntityAsProperty,UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0895.md#sym-894064)

<a id="sym-894068"></a>

## UE::RCExternalTexture::FResourceCacheEntry::FResourceCacheEntry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCExternalTexture.cpp, строка 18 · prototype

```
UE::RCExternalTexture::FResourceCacheEntry::FResourceCacheEntry()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-894069"></a>

## UE::RCExternalTexture::FResourceCacheEntry::FResourceCacheEntry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCExternalTexture.cpp, строка 20 · function

```
UE::RCExternalTexture::FResourceCacheEntry::FResourceCacheEntry(const FRCExternalTextureInfo & InCachedInfo)
```

AST · строки 20–21

```
21 Инициализирует — : CachedInfo(InCachedInfo)
21 Пустое тело функции.
```

<a id="sym-894070"></a>

## UE::RCExternalTexture::FResourceCache::Find

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCExternalTexture.cpp, строка 31 · function

```
TSharedPtr<FResourceCacheEntry> UE::RCExternalTexture::FResourceCache::Find(const FString & InPath) const
```

AST · строки 31–36

```
33 Объявляет — FScopeLock ScopeLock(&EntriesSection);
34 Объявляет — const TWeakPtr<FResourceCacheEntry>* Found = EntriesWeak.Find(InPath);
35 Возвращает Found ? (*Found).Pin() : nullptr
```

<a id="sym-894071"></a>

## UE::RCExternalTexture::FResourceCache::Add

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCExternalTexture.cpp, строка 38 · function

```
void UE::RCExternalTexture::FResourceCache::Add(const FString & InPath,const TSharedRef<FResourceCacheEntry> & InEntry)
```

AST · строки 38–42

```
40 Объявляет — FScopeLock ScopeLock(&EntriesSection);
41 Вызывает EntriesWeak.Add(InPath, InEntry)
```

<a id="sym-894072"></a>

## UE::RCExternalTexture::FResourceCache::Get

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCExternalTexture.cpp, строка 46 · function

```
TSharedPtr<FResourceCache> UE::RCExternalTexture::FResourceCache::Get()
```

AST · строки 46–50

```
48 Объявляет — static TSharedRef<FResourceCache> Instance = MakeShared<FResourceCache>();
49 Возвращает Instance
```

<a id="sym-894073"></a>

## FRCExternalTextureResource::FRCExternalTextureResource

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCExternalTexture.cpp, строка 69 · function

```
FRCExternalTextureResource::FRCExternalTextureResource(URCExternalTexture * InOwner,const FString & InPath)
```

AST · строки 69–75

```
70 Инициализирует — : FTexture2DDynamicResource(InOwner) , RCTextureOwner(InOwner) , Path(InPath)
73 Пустое тело функции.
```

<a id="sym-894074"></a>

## FRCExternalTextureResource::GetSizeX

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCExternalTexture.cpp, строка 77 · function

```
uint32 FRCExternalTextureResource::GetSizeX() const
```

AST · строки 77–80

```
79 Возвращает RCTextureOwner->SizeX
```

<a id="sym-894075"></a>

## FRCExternalTextureResource::GetSizeY

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCExternalTexture.cpp, строка 82 · function

```
uint32 FRCExternalTextureResource::GetSizeY() const
```

AST · строки 82–85

```
84 Возвращает RCTextureOwner->SizeY
```

<a id="sym-894076"></a>

## FRCExternalTextureResource::InitRHI

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCExternalTexture.cpp, строка 87 · function

```
void FRCExternalTextureResource::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 87–102

```
89 Объявляет — const TSharedPtr<FResourceCache> RHICache = FResourceCache::Get();
90 Записывает в CacheEntry значение RHICache->Find(Path)
93 Если (CacheEntry && CacheEntry->TextureRHI.IsValid())
95   Вызывает UpdateRHIFromCacheEntry(RHICmdList)
96   Завершает вызов без значения
99 Вызывает FTexture2DDynamicResource::InitRHI(RHICmdList)
101 Вызывает UpdateCacheEntry()
```

<a id="sym-894077"></a>

## FRCExternalTextureResource::ReleaseRHI

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCExternalTexture.cpp, строка 104 · function

```
void FRCExternalTextureResource::ReleaseRHI()
```

AST · строки 104–108

```
106 Вызывает CacheEntry.Reset()
107 Вызывает FTexture2DDynamicResource::ReleaseRHI()
```

<a id="sym-894078"></a>

## FRCExternalTextureResource::SetCacheEntry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCExternalTexture.cpp, строка 110 · function

```
void FRCExternalTextureResource::SetCacheEntry(FRHICommandListBase & RHICmdList,const FString & InNewPath,const TSharedPtr<FResourceCacheEntry> & InNewEntry)
```

AST · строки 110–117

```
112 Вызывает ReleaseRHI()
114 Записывает в Path значение InNewPath
115 Записывает в CacheEntry значение InNewEntry
116 Вызывает UpdateRHIFromCacheEntry(RHICmdList)
```

<a id="sym-894079"></a>

## FRCExternalTextureResource::UpdateRHIFromCacheEntry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCExternalTexture.cpp, строка 119 · function

```
void FRCExternalTextureResource::UpdateRHIFromCacheEntry(FRHICommandListBase & RHICmdList)
```

AST · строки 119–127

```
121 Если (CacheEntry)
123   Записывает в TextureRHI значение CacheEntry->TextureRHI
124   Записывает в SamplerStateRHI значение CacheEntry->SamplerStateRHI
125   Вызывает RHICmdList.UpdateTextureReference(RCTextureOwner->TextureReference.TextureReferenceRHI,TextureRHI)
```

<a id="sym-894080"></a>

## FRCExternalTextureResource::UpdateCacheEntry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCExternalTexture.cpp, строка 129 · function

```
void FRCExternalTextureResource::UpdateCacheEntry()
```

AST · строки 129–136

```
131 Если (CacheEntry)
133   Записывает в CacheEntry->TextureRHI значение GetTextureRHI()
134   Записывает в CacheEntry->SamplerStateRHI значение SamplerStateRHI
```

<a id="sym-894081"></a>

## URCExternalTexture::PostLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCExternalTexture.cpp, строка 143 · function

```
void URCExternalTexture::PostLoad()
```

AST · строки 143–157

```
145 Записывает в SizeX значение CachedInfo.SizeX
146 Записывает в SizeY значение CachedInfo.SizeY
147 Записывает в Format значение CachedInfo.Format
148 Записывает в NumMips значение 1
149 Записывает в bIsResolveTarget значение false
151 Вызывает Super::PostLoad()
153 Если (!Path.IsEmpty())
155   Вызывает LoadFromPath(Path)
```

<a id="sym-894082"></a>

## URCExternalTexture::CreateResource

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCExternalTexture.cpp, строка 159 · function

```
FTextureResource * URCExternalTexture::CreateResource()
```

AST · строки 159–162

```
161 Возвращает new FRCExternalTextureResource(this, Path)
```

<a id="sym-894083"></a>

## URCExternalTexture::LoadFromPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCExternalTexture.cpp, строка 164 · function

```
void URCExternalTexture::LoadFromPath(const FString & InPath)
```

AST · строки 164–236

```
166 Объявляет — using namespace UE::RCExternalTexture;
168 Если (const TSharedPtr<FResourceCacheEntry> ExistingEntry = FResourceCache::Get()->Find(InPath))
170   Записывает в Path значение InPath
171   Записывает в CachedInfo значение ExistingEntry->CachedInfo
174   Если (SizeX != CachedInfo.SizeX || SizeY != CachedInfo.SizeY || Format != CachedInfo.Format || !GetResource())
176     Вызывает Init(CachedInfo.SizeX, CachedInfo.SizeY, CachedInfo.Format)
179   Если (FRCExternalTextureResource* TextureResource = static_cast<FRCExternalTextureResource*>(GetResource()))
181     Вызывает ENQUEUE_RENDER_COMMAND(FUpdateSharedTextureEntry)( [TextureResource, ExistingEntry, NewPath=Path](FRHICommandListImmediate& RHICmdList) { TextureResource->SetCacheEntry(RHICmdList, NewPath, ExistingEntry); })
187   Завершает вызов без значения
195 Объявляет — FImage Image;
196 Если (FImageUtils::LoadImage(*InPath, Image))
199   Записывает в Path значение InPath
201   Записывает в SRGB значение Image.GetGammaSpace() == EGammaSpace::Linear ? 0 : 1
203   Объявляет — ERawImageFormat::Type PixelFormatRawFormat;
204   Объявляет — const EPixelFormat PixelFormat = FImageCoreUtils::GetPixelFormatForRawImageFormat(Image.Format,&PixelFormatRawFormat);
205   Вызывает CachedInfo.Set(Image.GetWidth(), Image.GetHeight(), PixelFormat)
207   Если (SizeX != Image.GetWidth() || SizeY != Image.GetHeight() || Format != PixelFormat || !GetResource())
209     Вызывает Init(Image.GetWidth(), Image.GetHeight(), PixelFormat)
212   Если (FRCExternalTextureResource* TextureResource = static_cast<FRCExternalTextureResource*>(GetResource()))
214     Объявляет — TSharedRef<FResourceCacheEntry> NewEntry = MakeShared<FResourceCacheEntry>(CachedInfo);
215     Вызывает FResourceCache::Get()->Add(Path, NewEntry)
217     Вызывает ENQUEUE_RENDER_COMMAND(FWriteRawDataToTexture)( [TextureResource, NewEntry, NewPath=Path, NewImage = MoveTemp(Image)](FRHICommandListImmediate& InRHICmdList) { #if !UE_SERVER // Todo: support mipmaps. some format like dds can have mipmaps (but not supported by FImageUtils for now). TextureResource->WriteRawToTexture_RenderThread(NewImage.RawData); #endif TextureResource->Path = NewPath; TextureResource->CacheEntry = NewEntry; TextureResource->UpdateCacheEntry(); })
229   Завершает вызов без значения
234 Вызывает Path.Reset()
235 Вызывает Init(CachedInfo.SizeX, CachedInfo.SizeY, CachedInfo.Format)
```

<a id="sym-894084"></a>

## URCExternalTexture::LoadFromPath::__anon41da62f60102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCExternalTexture.cpp, строка 183 · function

```
URCExternalTexture::LoadFromPath::__anon41da62f60102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 183–185

```
182 Захват лямбды — [TextureResource, ExistingEntry, NewPath=Path]
184 Вызывает TextureResource->SetCacheEntry(RHICmdList, NewPath, ExistingEntry)
```

<a id="sym-894085"></a>

## URCExternalTexture::LoadFromPath::__anon41da62f60202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCExternalTexture.cpp, строка 219 · function

```
URCExternalTexture::LoadFromPath::__anon41da62f60202(FRHICommandListImmediate& InRHICmdList)
```

Лямбда AST · строки 219–227

```
218 Захват лямбды — [TextureResource, NewEntry, NewPath=Path, NewImage = MoveTemp(Image)]
220 Ветка препроцессора — #if !UE_SERVER
222   Вызывает TextureResource->WriteRawToTexture_RenderThread(NewImage.RawData)
224 Записывает в TextureResource->Path значение NewPath
225 Записывает в TextureResource->CacheEntry значение NewEntry
226 Вызывает TextureResource->UpdateCacheEntry()
```

<a id="sym-894086"></a>

## URCExternalTexture::Create

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCExternalTexture.cpp, строка 238 · function

```
URCExternalTexture * URCExternalTexture::Create(const FTexture2DDynamicCreateInfo & InCreateInfo)
```

AST · строки 238–267

```
240 Объявляет — URCExternalTexture* NewTexture = NewObject<URCExternalTexture>(GetTransientPackage(), NAME_None, RF_Transient);
241 Если (NewTexture)
243   Записывает в NewTexture->Filter значение InCreateInfo.Filter
244   Записывает в NewTexture->SamplerAddressMode значение InCreateInfo.SamplerAddressMode
245   Записывает в NewTexture->SRGB значение InCreateInfo.bSRGB
248   Записывает в NewTexture->CompressionSettings значение TC_Default
249   Ветка препроцессора — #if WITH_EDITORONLY_DATA
250     Записывает в NewTexture->CompressionNone значение true
251     Записывает в NewTexture->MipGenSettings значение TMGS_NoMipmaps
252     Записывает в NewTexture->CompressionNoAlpha значение true
253     Записывает в NewTexture->DeferCompression значение false
255   Если (InCreateInfo.bIsResolveTarget)
257     Записывает в NewTexture->bNoTiling значение false
259   Иначе
262     Записывает в NewTexture->bNoTiling значение true
264   Записывает в NewTexture->bIsResolveTarget значение InCreateInfo.bIsResolveTarget
266 Возвращает NewTexture
```

<a id="sym-894087"></a>

## URCExternalTexture::Create

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCExternalTexture.cpp, строка 269 · function

```
URCExternalTexture * URCExternalTexture::Create(const FString & InPath,const FTexture2DDynamicCreateInfo & InCreateInfo)
```

AST · строки 269–277

```
271 Объявляет — URCExternalTexture* NewTexture = Create(InCreateInfo);
272 Если (NewTexture)
274   Вызывает NewTexture->LoadFromPath(InPath)
276 Возвращает NewTexture
```

<a id="sym-894088"></a>

## FRCExternalTextureInfo::Set

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCExternalTexture.h, строка 23 · function

```
void FRCExternalTextureInfo::Set(int32 InSizeX,int32 InSizeY,EPixelFormat InFormat)
```

AST · строки 23–28

```
25 Записывает в SizeX значение InSizeX
26 Записывает в SizeY значение InSizeY
27 Записывает в Format значение InFormat
```

<a id="sym-894089"></a>

## URCExternalTexture::PostLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCExternalTexture.h, строка 61 · prototype

```
void URCExternalTexture::PostLoad()
```

[Разбор связанной реализации](symbols-0895.md#sym-894081)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-894090"></a>

## URCExternalTexture::CreateResource

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCExternalTexture.h, строка 65 · prototype

```
FTextureResource * URCExternalTexture::CreateResource()
```

[Разбор связанной реализации](symbols-0895.md#sym-894082)

Комментарий исходника

```
~ Begin UTexture
```

<a id="sym-894091"></a>

## URCExternalTexture::LoadFromPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCExternalTexture.h, строка 72 · prototype

```
void URCExternalTexture::LoadFromPath(const FString & InPath)
```

[Разбор связанной реализации](symbols-0895.md#sym-894083)

Комментарий исходника

```
@brief Load the content of the texture from the given path.
@param InPath Path of the texture file.
```

<a id="sym-894092"></a>

## URCExternalTexture::Create

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCExternalTexture.h, строка 79 · prototype

```
URCExternalTexture * URCExternalTexture::Create(const FTexture2DDynamicCreateInfo & InCreateInfo=FTexture2DDynamicCreateInfo ())
```

[Разбор связанной реализации](symbols-0895.md#sym-894086)

Комментарий исходника

```
@brief Utility function to create an empty, uninitialized external texture. Need to call Init() or LoadFromPath() after this.
@param InCreateInfo creation parameters
@return created texture
```

<a id="sym-894093"></a>

## URCExternalTexture::Create

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCExternalTexture.h, строка 86 · prototype

```
URCExternalTexture * URCExternalTexture::Create(const FString & InPath,const FTexture2DDynamicCreateInfo & InCreateInfo=FTexture2DDynamicCreateInfo ())
```

[Разбор связанной реализации](symbols-0895.md#sym-894087)

Комментарий исходника

```
@brief Utility function to create and initialize the texture from the given file path.
@param InCreateInfo creation parameters
@return created and initialized texture
```

<a id="sym-894094"></a>

## SetStructPropertyFromController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCPropertyBindAction.cpp, строка 17 · function

```
void SetStructPropertyFromController(const FProperty * RemoteControlProperty,TSharedRef<IRemoteControlPropertyHandle> RemoteControlHandle,const URCController * Controller)
```

AST · строки 17–77

```
19 Объявляет — const FStructProperty* SourceStructProperty = CastField<FStructProperty>(Controller->GetProperty());
20 Объявляет — const FStructProperty* TargetStructProperty = CastField<FStructProperty>(RemoteControlProperty);
22 Если (ensure(SourceStructProperty && TargetStructProperty))
25   Если (SourceStructProperty->Struct == TargetStructProperty->Struct)
28     Если (TargetStructProperty->Struct == TBaseStructure<FVector>::Get())
30       Объявляет — FVector VectorValue;
31       Вызывает Controller->GetValueVector(VectorValue)
33       Вызывает RemoteControlHandle->SetValue(VectorValue)
36     Иначе
36       Если (TargetStructProperty->Struct == TBaseStructure<FVector2D>::Get())
38         Объявляет — FVector2D Vector2DValue;
39         Вызывает Controller->GetValueVector2D(Vector2DValue)
41         Вызывает RemoteControlHandle->SetValue(Vector2DValue)
44       Иначе
44         Если (TargetStructProperty->Struct == TBaseStructure<FColor>::Get())
46           Объявляет — FColor ColorValue;
47           Вызывает Controller->GetValueColor(ColorValue)
49           Вызывает RemoteControlHandle->SetValue(ColorValue)
52         Иначе
52           Если (TargetStructProperty->Struct == TBaseStructure<FRotator>::Get())
54             Объявляет — FRotator RotatorValue;
55             Вызывает Controller->GetValueRotator(RotatorValue)
57             Вызывает RemoteControlHandle->SetValue(RotatorValue)
61   Иначе
64     Если (SourceStructProperty->Struct == TBaseStructure<FColor>::Get())
67       Если (TargetStructProperty->Struct == TBaseStructure<FLinearColor>::Get())
69         Объявляет — FColor ColorValue;
70         Вызывает Controller->GetValueColor(ColorValue)
72         Вызывает RemoteControlHandle->SetValue(FLinearColor(ColorValue))
```

<a id="sym-894095"></a>

## GetPropertyIndexInArray

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCPropertyBindAction.cpp, строка 81 · function

```
int32 GetPropertyIndexInArray(const TSharedRef<FRemoteControlProperty> & InRemoteControlEntityAsProperty)
```

AST · строки 81–103

```
83 Объявляет — FString FieldName = InRemoteControlEntityAsProperty->FieldName.ToString();
85 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle>& RemoteControlHandle = InRemoteControlEntityAsProperty->GetPropertyHandle();
86 Если (!ensure(RemoteControlHandle))
88   Возвращает -1
91 Объявляет — const TSharedPtr<IRemoteControlPropertyHandleArray>& AsArray = RemoteControlHandle->AsArray();
92 Объявляет — const int32 ElementsNum = AsArray->GetNumElements();
94 Вызывает FieldName.RemoveFromEnd(TEXT("]"))
97 Объявляет — const int32 Digits = FMath::Floor(FMath::LogX(10.0f, ElementsNum) + 1);
98 Объявляет — const int32 CharactersToRemove = FieldName.Len() - Digits;
99 Вызывает FieldName.RemoveAt(0, CharactersToRemove, EAllowShrinking::Yes)
100 Объявляет — const int32 Index = FCString::Atoi(*FieldName);
102 Возвращает Index
```

<a id="sym-894096"></a>

## SetObjectPropertyFromController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCPropertyBindAction.cpp, строка 105 · function

```
void SetObjectPropertyFromController(const TSharedRef<FRemoteControlProperty> & InRemoteControlEntityAsProperty,const URCController * Controller)
```

AST · строки 105–168

```
107 Объявляет — FProperty* RemoteControlProperty = InRemoteControlEntityAsProperty->GetProperty();
108 Если (RemoteControlProperty == nullptr)
110   Завершает вызов без значения
113 Объявляет — const TSharedPtr<IRemoteControlPropertyHandle>& RemoteControlHandle = InRemoteControlEntityAsProperty->GetPropertyHandle();
114 Если (!ensure(RemoteControlHandle))
116   Завершает вызов без значения
119 Объявляет — const FObjectProperty* SourceObjectProperty = CastField<FObjectProperty>(Controller->GetProperty());
120 Объявляет — const FObjectProperty* TargetObjectProperty = CastField<FObjectProperty>(RemoteControlProperty);
122 Если (!TargetObjectProperty && RemoteControlProperty->IsA(FArrayProperty::StaticClass()))
124   Если (const FArrayProperty* TargetArrayProperty = CastField<FArrayProperty>(RemoteControlProperty))
126     Если (FProperty* InnerProperty = TargetArrayProperty->Inner)
128       Записывает в TargetObjectProperty значение CastField<FObjectProperty>(InnerProperty)
133 Если (ensure(SourceObjectProperty && TargetObjectProperty))
135   Объявляет — bool bApplyValue = false;
138   Если (SourceObjectProperty->SameType(TargetObjectProperty))
140     Записывает в bApplyValue значение true
143   Иначе
148   Если (bApplyValue)
150     Если (UObject* ObjectValue = Controller->GetValueObject())
152       Если (RemoteControlProperty->IsA(FArrayProperty::StaticClass()))
155         Объявляет — const int32 Index = GetPropertyIndexInArray(InRemoteControlEntityAsProperty);
156         Если (const TSharedPtr<IRemoteControlPropertyHandle>& ElementToUpdate = RemoteControlHandle->AsArray()->GetElement(Index))
158           Вызывает ElementToUpdate->SetValueInArray(ObjectValue, Index)
161       Иначе
163         Вызывает RemoteControlHandle->SetValue(ObjectValue)
```

<a id="sym-894097"></a>

## URCPropertyBindAction::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Bind/RCPropertyBindAction.cpp, строка 170 · function

```
void URCPropertyBindAction::Execute() const
```

AST · строки 170–378

```
172 Если (!ensure(Controller))
174   Завершает вызов без значения
177 Если (TSharedPtr<FRemoteControlProperty> RemoteControlEntityAsProperty = GetRemoteControlProperty())
179   Объявляет — const FProperty* ControllerAsProperty = Controller->GetProperty();
180   Объявляет — FProperty* RemoteControlProperty = RemoteControlEntityAsProperty->GetProperty();
181   Если (RemoteControlProperty == nullptr)
183     Завершает вызов без значения
186   Объявляет — TSharedPtr<IRemoteControlPropertyHandle> Handle = RemoteControlEntityAsProperty->GetPropertyHandle();
187   Если (!ensure(Handle))
189     Завершает вызов без значения
193   Если (ControllerAsProperty->IsA(FStrProperty::StaticClass()))
195     Объявляет — FString StringValue;
196     Вызывает Controller->GetValueString(StringValue)
199     Если (RemoteControlProperty->IsA(FStrProperty::StaticClass()) || RemoteControlProperty->IsA(FTextProperty::StaticClass()) || RemoteControlProperty->IsA(FNameProperty::StaticClass()))
205       Вызывает Handle->SetValue(StringValue)
207     Иначе
209       Объявляет — const float NumericValue = FCString::Atof(*StringValue);
212       Если (RemoteControlProperty->IsA(FByteProperty::StaticClass()))
214         Вызывает Handle->SetValue((uint8)NumericValue)
217       Иначе
217         Если (RemoteControlProperty->IsA(FNumericProperty::StaticClass()))
219           Вызывает Handle->SetValue(NumericValue)
222         Иначе
222           Если (RemoteControlProperty->IsA(FBoolProperty::StaticClass()))
224             Вызывает Handle->SetValue((bool)NumericValue)
226           Иначе
228             Объявляет — const FString& CustomControllerType = UE::RCCustomControllers::GetCustomControllerTypeName(Controller);
230             Если (!CustomControllerType.IsEmpty())
233               Если (CustomControllerType == UE::RCCustomControllers::CustomTextureControllerName)
235                 Если (RemoteControlProperty->IsA(FObjectProperty::StaticClass()))
237                   Вызывает UE::RCCustomBindActionUtilities::SetTexturePropertyFromPath(RemoteControlEntityAsProperty.ToSharedRef(), Controller, StringValue)
246   Иначе
246     Если (ControllerAsProperty->IsA(FNumericProperty::StaticClass()))
249       Объявляет — float NumericValue = 0.f;
250       Если (ControllerAsProperty->IsA(FIntProperty::StaticClass()))
252         Объявляет — int32 IntValue;
253         Вызывает Controller->GetValueInt32(IntValue)
254         Записывает в NumericValue значение IntValue
256       Иначе
256         Если (ControllerAsProperty->IsA(FFloatProperty::StaticClass()))
258           Вызывает Controller->GetValueFloat(NumericValue)
262       Если (RemoteControlProperty->IsA(FByteProperty::StaticClass()) || RemoteControlProperty->IsA(FEnumProperty::StaticClass()))
265         Вызывает Handle->SetValue((uint8)NumericValue)
269       Если (RemoteControlProperty->IsA(FNumericProperty::StaticClass()))
271         Если (RemoteControlProperty->IsA(FFloatProperty::StaticClass()))
273           Вызывает Handle->SetValue(NumericValue)
275         Иначе
275           Если (RemoteControlProperty->IsA(FIntProperty::StaticClass()))
277             Вызывает Handle->SetValue((int32)NumericValue)
279           Иначе
279             Если (RemoteControlProperty->IsA(FDoubleProperty::StaticClass()))
281               Вызывает Handle->SetValue((double)NumericValue)
285       Иначе
285         Если (RemoteControlProperty->IsA(FBoolProperty::StaticClass()))
287           Вызывает Handle->SetValue((bool)NumericValue)
290         Иначе
290           Если (RemoteControlProperty->IsA(FStrProperty::StaticClass()) || RemoteControlProperty->IsA(FTextProperty::StaticClass()) || RemoteControlProperty->IsA(FNameProperty::StaticClass()))
294             Объявляет — FString StringValue;
296             Если (ControllerAsProperty->IsA(FIntProperty::StaticClass()))
298               Записывает в StringValue значение FString::Printf(TEXT("%d"), (int32)NumericValue)
299               Вызывает Handle->SetValue(StringValue)
301             Иначе
304               Записывает в StringValue значение FString::Printf(TEXT("%g"), NumericValue)
307             Вызывает Handle->SetValue(StringValue)
310           Иначе
310             Если (const FStructProperty* TargetStructProperty = CastField<FStructProperty>(RemoteControlProperty))
313               Если (TargetStructProperty->Struct == TBaseStructure<FVector>::Get())
315                 Объявляет — const FVector VectorValue(NumericValue, NumericValue, NumericValue);
316                 Вызывает Handle->SetValue(VectorValue)
319               Иначе
319                 Если (TargetStructProperty->Struct == TBaseStructure<FVector2D>::Get())
321                   Объявляет — const FVector2D Vector2DValue(NumericValue, NumericValue);
322                   Вызывает Handle->SetValue(Vector2DValue)
325                 Иначе
325                   Если (TargetStructProperty->Struct == TBaseStructure<FRotator>::Get())
327                     Объявляет — const FRotator RotatorValue(NumericValue, NumericValue, NumericValue);
328                     Вызывает Handle->SetValue(RotatorValue)
333     Иначе
333       Если (ControllerAsProperty->IsA(FBoolProperty::StaticClass()))
335         Объявляет — bool BoolValue;
336         Вызывает Controller->GetValueBool(BoolValue)
338         Если (RemoteControlProperty->IsA(FBoolProperty::StaticClass()))
340           Вызывает Handle->SetValue(BoolValue)
342         Иначе
342           Если (RemoteControlProperty->IsA(FNumericProperty::StaticClass()))
344             Вызывает Handle->SetValue((float)BoolValue)
348       Иначе
348         Если (ControllerAsProperty->IsA(FStructProperty::StaticClass()))
350           Вызывает SetStructPropertyFromController(RemoteControlProperty, Handle.ToSharedRef(), Controller)
352         Иначе
352           Если (ControllerAsProperty->IsA(FObjectProperty::StaticClass()))
354             Вызывает SetObjectPropertyFromController(RemoteControlEntityAsProperty.ToSharedRef(), Controller)
358   Ветка препроцессора — #if WITH_EDITOR
359     Перебор — for (UObject* Object : RemoteControlEntityAsProperty->GetBoundObjects())
362       Если (USceneComponent* SceneComponent = Cast<USceneComponent>(Object))
364         Если (AActor* Actor = SceneComponent->GetOwner())
366           Если (Actor->IsSelectedInEditor())
371             Вызывает GUnrealEd->UpdatePivotLocationForSelection()
```

<a id="sym-894098"></a>

## URCSetAssetByPathActionNew::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Path/RCSetAssetByPathActionNew.cpp, строка 29 · function

```
void URCSetAssetByPathActionNew::Execute() const
```

AST · строки 29–39

```
31 Если (IsInternal())
33   Вызывает const_cast<URCSetAssetByPathActionNew*>(this)->UpdateInternal()
35 Иначе
37   Вызывает const_cast<URCSetAssetByPathActionNew*>(this)->UpdateExternal()
```

<a id="sym-894099"></a>

## URCSetAssetByPathActionNew::GetSetAssetByPathBehavior

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Path/RCSetAssetByPathActionNew.cpp, строка 41 · function

```
URCSetAssetByPathBehaviorNew * URCSetAssetByPathActionNew::GetSetAssetByPathBehavior() const
```

AST · строки 41–44

```
43 Возвращает Cast<URCSetAssetByPathBehaviorNew>(GetParentBehaviour())
```

<a id="sym-894100"></a>

## URCSetAssetByPathActionNew::IsInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Path/RCSetAssetByPathActionNew.cpp, строка 46 · function

```
bool URCSetAssetByPathActionNew::IsInternal() const
```

AST · строки 46–54

```
48 Если (URCSetAssetByPathBehaviorNew* SetAssetByPathBehavior = GetSetAssetByPathBehavior())
50   Возвращает SetAssetByPathBehavior->bInternal
53 Возвращает true
```

<a id="sym-894101"></a>

## URCSetAssetByPathActionNew::GetPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Path/RCSetAssetByPathActionNew.cpp, строка 56 · function

```
FString URCSetAssetByPathActionNew::GetPath() const
```

AST · строки 56–71

```
58 Объявляет — URCSetAssetByPathBehaviorNew* SetAssetByPath = GetSetAssetByPathBehavior();
59 Если (!SetAssetByPath)
61   Возвращает FString()
64 Объявляет — FString BaseAssetPath = SetAssetByPath->GetCurrentPath();
65 Если (BaseAssetPath.IsEmpty())
67   Возвращает FString()
70 Возвращает BaseAssetPath.Replace(TEXT("//"), TEXT("/"))
70 Операция — ;
```

<a id="sym-894102"></a>

## URCSetAssetByPathActionNew::UpdateInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Path/RCSetAssetByPathActionNew.cpp, строка 73 · function

```
bool URCSetAssetByPathActionNew::UpdateInternal()
```

AST · строки 73–106

```
75 Объявляет — const FString AssetPath = GetPath();
77 Объявляет — TSharedPtr<FRemoteControlProperty> RemoteControlProperty = GetRemoteControlProperty();
78 Если (!RemoteControlProperty.IsValid())
80   Возвращает false
83 Объявляет — FProperty* Property = RemoteControlProperty->GetProperty();
84 Если (!Property)
86   Возвращает false
89 Объявляет — FSoftObjectPath MainObjectRef(AssetPath);
91 Объявляет — UObject* Object = MainObjectRef.TryLoad();
93 Если (!Object)
95   Возвращает false
98 Объявляет — using namespace UE::RemoteControl::Logic;
100 Вызывает FRemoteControlLogger::Get().Log(SetAssetByPathNew::SetAssetByPathBehaviour, [MainObjectRef] { return FText::FromString(FString("Path Behavior attempts to set Asset to %s") + *MainObjectRef.GetAssetPathString()); })
105 Возвращает SetInternalAsset(Object)
```

<a id="sym-894103"></a>

## URCSetAssetByPathActionNew::UpdateInternal::__anondabed44e0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Path/RCSetAssetByPathActionNew.cpp, строка 101 · function

```
URCSetAssetByPathActionNew::UpdateInternal::__anondabed44e0102
```

Лямбда AST · строки 101–103

```
100 Захват лямбды — [MainObjectRef]
102 Возвращает FText::FromString(FString("Path Behavior attempts to set Asset to %s") + *MainObjectRef.GetAssetPathString())
```

<a id="sym-894104"></a>

## URCSetAssetByPathActionNew::UpdateExternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Path/RCSetAssetByPathActionNew.cpp, строка 108 · function

```
bool URCSetAssetByPathActionNew::UpdateExternal()
```

AST · строки 108–148

```
110 Объявляет — const FString AssetPath = GetPath();
112 Объявляет — using namespace UE::RemoteControl::Logic;
114 Вызывает FRemoteControlLogger::Get().Log(SetAssetByPathNew::SetAssetByPathBehaviour, [AssetPath] { return FText::FromString(FString("Path Behavior attempts to set Asset to %s") + *AssetPath); })
119 Ветка препроцессора — #if !WITH_EDITOR
120   Возвращает SetExternalAsset(AssetPath)
121   Ветка препроцессора — #else
122     Объявляет — TSharedPtr<FRemoteControlProperty> RemoteControlProperty = GetRemoteControlProperty();
123     Если (!RemoteControlProperty.IsValid())
125       Возвращает false
128     Объявляет — FProperty* Property = RemoteControlProperty->GetProperty();
129     Если (!Property)
131       Возвращает false
134     Объявляет — FEditPropertyChain PropertyChain;
135     Вызывает PropertyChain.AddHead(Property)
136     Вызывает RemoteControlProperty->GetBoundObject()->PreEditChange(PropertyChain)
138     Если (SetExternalAsset(AssetPath))
140       Объявляет — FPropertyChangedEvent ChangedEvent(Property, EPropertyChangeType::ValueSet);
141       Вызывает RemoteControlProperty->GetBoundObject()->PostEditChangeProperty(ChangedEvent)
143       Возвращает true
146     Возвращает false
```

<a id="sym-894105"></a>

## URCSetAssetByPathActionNew::UpdateExternal::__anondabed44e0202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Path/RCSetAssetByPathActionNew.cpp, строка 115 · function

```
URCSetAssetByPathActionNew::UpdateExternal::__anondabed44e0202
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — [AssetPath]
116 Возвращает FText::FromString(FString("Path Behavior attempts to set Asset to %s") + *AssetPath)
```

<a id="sym-894106"></a>

## URCSetAssetByPathActionNew::SetTextureFromPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Path/RCSetAssetByPathActionNew.cpp, строка 150 · function

```
bool URCSetAssetByPathActionNew::SetTextureFromPath(TSharedPtr<FRemoteControlProperty> InRCPropertyToSet,const FString & InFileName)
```

AST · строки 150–166

```
152 Если (InRCPropertyToSet.IsValid())
154   Если (URCBehaviour* Behavior = GetParentBehaviour())
156     Если (URCController* Controller = Behavior->ControllerWeakPtr.Get())
158       Вызывает UE::RCCustomBindActionUtilities::SetTexturePropertyFromPath(InRCPropertyToSet.ToSharedRef(), Controller, InFileName)
162   Возвращает true
165 Возвращает false
```

<a id="sym-894107"></a>

## URCSetAssetByPathActionNew::SetInternalAsset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Path/RCSetAssetByPathActionNew.cpp, строка 168 · function

```
bool URCSetAssetByPathActionNew::SetInternalAsset(UObject * InSetterObject)
```

AST · строки 168–281

```
170 Объявляет — using namespace UE::RemoteControl::Logic;
172 Если (!InSetterObject)
174   Вызывает FRemoteControlLogger::Get().Log(SetAssetByPathNew::SetAssetByPathBehaviour, [InSetterObject] { return FText::FromString(FString("Path Behavior fails to set Asset: Null")); }, EVerbosityLevel::Error)
179   Возвращает false
182 Объявляет — URCSetAssetByPathBehaviorNew* SetAssetByPath = GetSetAssetByPathBehavior();
183 Если (!SetAssetByPath)
185   Возвращает false
188 Объявляет — URCController* Controller = SetAssetByPath->ControllerWeakPtr.Get();
189 Если (!Controller)
191   Возвращает false
194 Объявляет — URemoteControlPreset* Preset = Controller->PresetWeakPtr.Get();
195 Если (!Preset)
197   Возвращает false
200 Объявляет — TSharedPtr<FRemoteControlProperty> RemoteControlProperty = GetRemoteControlProperty();
202 Если (!RemoteControlProperty.IsValid())
204   Возвращает false
207 Если (InSetterObject->IsA(UBlueprint::StaticClass()))
209   Если (AActor* OldActor = Cast<AActor>(RemoteControlProperty->GetBoundObject()))
211     Объявляет — UWorld* World = OldActor->GetWorld();
213     Вызывает OldActor->UnregisterAllComponents()
215     Объявляет — const FVector OldLocation = OldActor->GetActorLocation();
216     Объявляет — const FRotator OldRotation = OldActor->GetActorRotation();
217     Объявляет — const FName OldActorName = OldActor->GetFName();
219     Объявляет — FActorSpawnParameters SpawnParams;
220     Записывает в SpawnParams.Name значение OldActorName
222     Объявляет — const FName OldActorReplacedNamed = MakeUniqueObjectName(OldActor->GetOuter(), OldActor->GetClass(), *FString::Printf(TEXT("%s_REPLACED"), *OldActor->GetFName().ToString()));
223     Вызывает OldActor->Rename(*OldActorReplacedNamed.ToString(), OldActor->GetOuter(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
225     Если (AActor* NewActor = World->SpawnActor(Cast<UBlueprint>(InSetterObject)->GeneratedClass, &OldLocation, &OldRotation, SpawnParams))
227       Вызывает World->DestroyActor(OldActor)
229       Вызывает UE_LOGF(LogRemoteControl, Verbose, "Path Behavior sets Blueprint Asset %ls", *InSetterObject->GetName())
230       Возвращает true
233     Вызывает UE_LOGF(LogRemoteControl, Error, "Path Behavior unable to delete old Actor %ls", *OldActor->GetName())
234     Вызывает OldActor->UObject::Rename(*OldActorName.ToString(), OldActor->GetOuter(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
235     Вызывает OldActor->RegisterAllComponents()
237     Возвращает false
241 Если (TSharedPtr<IRemoteControlPropertyHandle> PropertyHandle = RemoteControlProperty->GetPropertyHandle())
243   Объявляет — UClass* SetterObjectClass = InSetterObject->GetClass();
245   Если (TSharedPtr<IRemoteControlPropertyHandleArray> ArrayHandle = PropertyHandle->AsArray())
247     Объявляет — const int32 Index = PropertyHandle->GetIndexInArray();
249     Если (Index >= 0)
251       Если (ArrayHandle->GetNumElements() > 0)
253         Если (TSharedPtr<IRemoteControlPropertyHandle> SubPropertyHandle = ArrayHandle->GetElement(Index))
255           Если (FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(SubPropertyHandle->GetProperty()))
257             Если (ObjectProperty->PropertyClass && (SetterObjectClass == ObjectProperty->PropertyClass || SetterObjectClass->IsChildOf(ObjectProperty->PropertyClass)))
259               Вызывает UE_LOGF(LogRemoteControl, Verbose, "Path Behavior sets Array Property %ls", *InSetterObject->GetName())
260               Вызывает SubPropertyHandle->SetValue(InSetterObject)
261               Возвращает true
268   Иначе
268     Если (FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(PropertyHandle->GetProperty()))
270       Если (ObjectProperty->PropertyClass && (SetterObjectClass == ObjectProperty->PropertyClass || SetterObjectClass->IsChildOf(ObjectProperty->PropertyClass)))
272         Вызывает UE_LOGF(LogRemoteControl, Verbose, "Path Behavior sets Property %ls", *InSetterObject->GetName())
273         Вызывает PropertyHandle->SetValue(InSetterObject)
274         Возвращает true
279 Вызывает UE_LOGF(LogRemoteControl, Error, "Path Behavior fails to set Asset %ls", *InSetterObject->GetName())
280 Возвращает false
```

<a id="sym-894108"></a>

## URCSetAssetByPathActionNew::SetInternalAsset::__anondabed44e0302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Path/RCSetAssetByPathActionNew.cpp, строка 175 · function

```
URCSetAssetByPathActionNew::SetInternalAsset::__anondabed44e0302
```

Лямбда AST · строки 175–177

```
174 Захват лямбды — [InSetterObject]
176 Возвращает FText::FromString(FString("Path Behavior fails to set Asset: Null"))
```

<a id="sym-894109"></a>

## URCSetAssetByPathActionNew::SetExternalAsset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Path/RCSetAssetByPathActionNew.cpp, строка 283 · function

```
bool URCSetAssetByPathActionNew::SetExternalAsset(const FString & InExternalPath)
```

AST · строки 283–338

```
285 Объявляет — using namespace UE::RemoteControl::Logic;
287 Если (InExternalPath.IsEmpty())
289   Вызывает FRemoteControlLogger::Get().Log(SetAssetByPathNew::SetAssetByPathBehaviour, [InExternalPath] { return FText::FromString(FString("Path Behavior fails to set Asset: %s") + *InExternalPath); }, EVerbosityLevel::Error)
294   Возвращает false
297 Объявляет — URCSetAssetByPathBehaviorNew* SetAssetByPath = GetSetAssetByPathBehavior();
298 Если (!SetAssetByPath)
300   Возвращает false
303 Объявляет — URCController* Controller = SetAssetByPath->ControllerWeakPtr.Get();
304 Если (!Controller)
306   Возвращает false
309 Объявляет — URemoteControlPreset* Preset = Controller->PresetWeakPtr.Get();
310 Если (!Preset)
312   Возвращает false
315 Объявляет — TSharedPtr<FRemoteControlProperty> RemoteControlProperty = GetRemoteControlProperty();
317 Если (!RemoteControlProperty.IsValid())
319   Возвращает false
322 Если (SetTextureFromPath(RemoteControlProperty, InExternalPath))
324   Вызывает FRemoteControlLogger::Get().Log(SetAssetByPathNew::SetAssetByPathBehaviour, [InExternalPath] { return FText::FromString(FString("Path Behavior Set external Asset: ") + *InExternalPath); })
329   Возвращает true
332 Вызывает FRemoteControlLogger::Get().Log(SetAssetByPathNew::SetAssetByPathBehaviour, [] { return FText::FromString(TEXT("Path Behavior Set external Asset failed")); })
337 Возвращает false
```

<a id="sym-894110"></a>

## URCSetAssetByPathActionNew::SetExternalAsset::__anondabed44e0402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Path/RCSetAssetByPathActionNew.cpp, строка 290 · function

```
URCSetAssetByPathActionNew::SetExternalAsset::__anondabed44e0402
```

Лямбда AST · строки 290–292

```
289 Захват лямбды — [InExternalPath]
291 Возвращает FText::FromString(FString("Path Behavior fails to set Asset: %s") + *InExternalPath)
```

<a id="sym-894111"></a>

## URCSetAssetByPathActionNew::SetExternalAsset::__anondabed44e0502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Path/RCSetAssetByPathActionNew.cpp, строка 325 · function

```
URCSetAssetByPathActionNew::SetExternalAsset::__anondabed44e0502
```

Лямбда AST · строки 325–327

```
324 Захват лямбды — [InExternalPath]
326 Возвращает FText::FromString(FString("Path Behavior Set external Asset: ") + *InExternalPath)
```

<a id="sym-894112"></a>

## URCSetAssetByPathActionNew::SetExternalAsset::__anondabed44e0602

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/Path/RCSetAssetByPathActionNew.cpp, строка 333 · function

```
URCSetAssetByPathActionNew::SetExternalAsset::__anondabed44e0602
```

Лямбда AST · строки 333–335

```
332 Захват лямбды — []
334 Возвращает FText::FromString(TEXT("Path Behavior Set external Asset failed"))
```

<a id="sym-894113"></a>

## URCActionContainer::ExecuteActions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCActionContainer.cpp, строка 19 · function

```
void URCActionContainer::ExecuteActions()
```

AST · строки 19–25

```
21 Перебор — for (const URCAction* Action : Actions)
23   Вызывает Action->Execute()
```

<a id="sym-894114"></a>

## URCActionContainer::GetDefaultActionUniquenessTest

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCActionContainer.cpp, строка 27 · function

```
TRCActionUniquenessTest URCActionContainer::GetDefaultActionUniquenessTest(const TSharedRef<const FRemoteControlField> InRemoteControlField)
```

AST · строки 27–43

```
29 Объявляет — const FGuid FieldId = InRemoteControlField->GetId();
31 Возвращает [FieldId](const TSet<TObjectPtr<URCAction>>& InActions) { for (const URCAction* Action : InActions) { if (Action->ExposedFieldId == FieldId) { return false; } } return true; }
```

<a id="sym-894115"></a>

## URCActionContainer::GetDefaultActionUniquenessTest::__anon4764e8d70102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCActionContainer.cpp, строка 32 · function

```
URCActionContainer::GetDefaultActionUniquenessTest::__anon4764e8d70102(const TSet<TObjectPtr<URCAction>>& InActions)
```

Лямбда AST · строки 32–42

```
31 Захват лямбды — [FieldId]
33 Перебор — for (const URCAction* Action : InActions)
35   Если (Action->ExposedFieldId == FieldId)
37     Возвращает false
41 Возвращает true
```

<a id="sym-894116"></a>

## URCActionContainer::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCActionContainer.cpp, строка 45 · function

```
URCAction * URCActionContainer::AddAction()
```

AST · строки 45–55

```
48 Объявляет — URCPropertyIdAction* NewPropertyIdAction = NewObject<URCPropertyIdAction>(this);
49 Записывает в NewPropertyIdAction->PresetWeakPtr значение PresetWeakPtr
50 Записывает в NewPropertyIdAction->Id значение FGuid::NewGuid()
51 Вызывает NewPropertyIdAction->Initialize()
52 Вызывает NewPropertyIdAction->UpdatePropertyId()
53 Вызывает AddAction(NewPropertyIdAction)
54 Возвращает NewPropertyIdAction
```

<a id="sym-894117"></a>

## URCActionContainer::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCActionContainer.cpp, строка 57 · function

```
URCAction * URCActionContainer::AddAction(FName InFieldId)
```

AST · строки 57–68

```
60 Объявляет — URCPropertyIdAction* NewPropertyIdAction = NewObject<URCPropertyIdAction>(this);
61 Записывает в NewPropertyIdAction->PresetWeakPtr значение PresetWeakPtr
62 Записывает в NewPropertyIdAction->Id значение FGuid::NewGuid()
63 Записывает в NewPropertyIdAction->PropertyId значение InFieldId
64 Вызывает NewPropertyIdAction->Initialize()
65 Вызывает NewPropertyIdAction->UpdatePropertyId()
66 Вызывает AddAction(NewPropertyIdAction)
67 Возвращает NewPropertyIdAction
```

<a id="sym-894118"></a>

## URCActionContainer::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCActionContainer.cpp, строка 70 · function

```
URCAction * URCActionContainer::AddAction(const TSharedRef<const FRemoteControlField> InRemoteControlField)
```

AST · строки 70–73

```
72 Возвращает AddAction(GetDefaultActionUniquenessTest(InRemoteControlField), InRemoteControlField)
```

<a id="sym-894119"></a>

## URCActionContainer::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCActionContainer.cpp, строка 76 · function

```
URCAction * URCActionContainer::AddAction(TRCActionUniquenessTest InUniquenessTest,const TSharedRef<const FRemoteControlField> InRemoteControlField)
```

AST · строки 76–95

```
78 Если (!InUniquenessTest(Actions))
80   Возвращает nullptr
83 Объявляет — URCAction* NewAction = nullptr;
85 Если (InRemoteControlField->FieldType == EExposedFieldType::Property)
87   Записывает в NewAction значение AddPropertyAction(StaticCastSharedRef<const FRemoteControlProperty>(InRemoteControlField))
89 Иначе
89   Если (InRemoteControlField->FieldType == EExposedFieldType::Function)
91     Записывает в NewAction значение AddFunctionAction(StaticCastSharedRef<const FRemoteControlFunction>(InRemoteControlField))
94 Возвращает NewAction
```

<a id="sym-894120"></a>

## URCActionContainer::GetParentBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCActionContainer.cpp, строка 97 · function

```
URCBehaviour * URCActionContainer::GetParentBehaviour()
```

AST · строки 97–100

```
99 Возвращает Cast<URCBehaviour>(GetOuter())
```

<a id="sym-894121"></a>

## URCActionContainer::ForEachAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCActionContainer.cpp, строка 102 · function

```
void URCActionContainer::ForEachAction(TFunctionRef<void (URCAction *)> InActionFunction,bool bInRecursive)
```

AST · строки 102–122

```
104 Перебор — for (URCAction* Action : GetActions())
106   Если (Action)
108     Вызывает InActionFunction(Action)
112 Если (bInRecursive)
114   Перебор — for (URCActionContainer* ChildActionContainer : ActionContainers)
116     Если (ChildActionContainer)
118       Вызывает ChildActionContainer->ForEachAction(InActionFunction, bInRecursive)
```

<a id="sym-894122"></a>

## URCActionContainer::GetPropertyActions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCActionContainer.cpp, строка 124 · function

```
TArray<const URCPropertyAction * > URCActionContainer::GetPropertyActions() const
```

AST · строки 124–133

```
126 Объявляет — TArray<const URCPropertyAction*> PropertyActions;
128 Вызывает Algo::TransformIf(Actions, PropertyActions, [](const URCAction* Action) { return Action->IsA(URCPropertyAction::StaticClass()); }, [](const URCAction* Action) { return Cast<URCPropertyAction>(Action); })
132 Возвращает PropertyActions
```

<a id="sym-894123"></a>

## URCActionContainer::GetPropertyActions::__anon4764e8d70202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCActionContainer.cpp, строка 129 · function

```
URCActionContainer::GetPropertyActions::__anon4764e8d70202(const URCAction* Action)
```

Лямбда AST · строки 129–129

```
129 Захват лямбды — []
129 Возвращает Action->IsA(URCPropertyAction::StaticClass())
```

<a id="sym-894124"></a>

## URCActionContainer::GetPropertyActions::__anon4764e8d70302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCActionContainer.cpp, строка 130 · function

```
URCActionContainer::GetPropertyActions::__anon4764e8d70302(const URCAction* Action)
```

Лямбда AST · строки 130–130

```
130 Захват лямбды — []
130 Возвращает Cast<URCPropertyAction>(Action)
```

<a id="sym-894125"></a>

## URCActionContainer::AddPropertyAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCActionContainer.cpp, строка 135 · function

```
URCPropertyAction * URCActionContainer::AddPropertyAction(const TSharedRef<const FRemoteControlProperty> InRemoteControlProperty)
```

AST · строки 135–202

```
138 Объявляет — URCPropertyAction* NewPropertyAction = NewObject<URCPropertyAction>(this);
139 Записывает в NewPropertyAction->PresetWeakPtr значение PresetWeakPtr
140 Записывает в NewPropertyAction->ExposedFieldId значение InRemoteControlProperty->GetId()
141 Записывает в NewPropertyAction->Id значение FGuid::NewGuid()
143 Если (!InRemoteControlProperty->GetBoundObjects().Num())
147   Возвращает nullptr
150 Объявляет — bool bFoundMatchingContainer = false;
152 Если (FProperty* Property = InRemoteControlProperty->GetProperty())
156   Если (Property->IsA(FArrayProperty::StaticClass()))
158     Перебор — for (const URCPropertyAction* PropertyAction : GetPropertyActions())
160       Если (FProperty* InputFieldProperty = PropertyAction->GetProperty())
162         Если (InputFieldProperty->GetFName() == Property->GetFName())
164           Если (const TSharedPtr<const FRemoteControlProperty> RemoteControlPropertyForAction = PropertyAction->GetRemoteControlProperty())
166             Если (InRemoteControlProperty->GetBoundObject() == RemoteControlPropertyForAction->GetBoundObject())
170               Записывает в NewPropertyAction->PropertySelfContainer значение PropertyAction->PropertySelfContainer
172               Записывает в bFoundMatchingContainer значение true
181 Если (!bFoundMatchingContainer)
184   Объявляет — FRCObjectReference ObjectRefReading;
185   Объявляет — const bool bResolveForReading = IRemoteControlModule::Get().ResolveObjectProperty(ERCAccess::READ_ACCESS, InRemoteControlProperty->GetBoundObjects()[0], InRemoteControlProperty->FieldPathInfo.ToString(), ObjectRefReading);
187   Объявляет — FRCObjectReference ObjectRefWriting;
188   Объявляет — const bool bResolveForWriting = IRemoteControlModule::Get().ResolveObjectProperty(ERCAccess::WRITE_ACCESS, InRemoteControlProperty->GetBoundObjects()[0], InRemoteControlProperty->FieldPathInfo.ToString(), ObjectRefWriting);
191   Если (bResolveForReading && bResolveForWriting)
193     Объявляет — const FName& PropertyName = InRemoteControlProperty->GetProperty()->GetFName();
194     Вызывает NewPropertyAction->PropertySelfContainer->DuplicatePropertyWithCopy(PropertyName, InRemoteControlProperty->GetProperty(), (uint8*)ObjectRefReading.ContainerAdress)
195     Записывает в NewPropertyAction->PropertySelfContainer->PresetWeakPtr значение PresetWeakPtr
199 Вызывает AddAction(NewPropertyAction)
201 Возвращает NewPropertyAction
```

<a id="sym-894126"></a>

## URCActionContainer::AddFunctionAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCActionContainer.cpp, строка 204 · function

```
URCFunctionAction * URCActionContainer::AddFunctionAction(const TSharedRef<const FRemoteControlFunction> InRemoteControlFunction)
```

AST · строки 204–215

```
207 Объявляет — URCFunctionAction* NewFunctionAction = NewObject<URCFunctionAction>(this);
208 Записывает в NewFunctionAction->PresetWeakPtr значение PresetWeakPtr
209 Записывает в NewFunctionAction->ExposedFieldId значение InRemoteControlFunction->GetId()
210 Записывает в NewFunctionAction->Id значение FGuid::NewGuid()
212 Вызывает AddAction(NewFunctionAction)
214 Возвращает NewFunctionAction
```

<a id="sym-894127"></a>

## URCActionContainer::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCActionContainer.cpp, строка 217 · function

```
void URCActionContainer::AddAction(URCAction * NewAction)
```

Передаёт управление Actions.Add с аргументами NewAction. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает Actions.Add(NewAction)
```

<a id="sym-894128"></a>

## URCActionContainer::PostEditUndo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCActionContainer.cpp, строка 223 · function

```
void URCActionContainer::PostEditUndo()
```

AST · строки 223–228

```
225 Вызывает Super::PostEditUndo()
227 Вызывает OnActionsListModified.Broadcast()
```

<a id="sym-894129"></a>

## URCActionContainer::FindActionByFieldId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCActionContainer.cpp, строка 231 · function

```
URCAction * URCActionContainer::FindActionByFieldId(const FGuid InId) const
```

AST · строки 231–242

```
233 Перебор — for (URCAction* Action : Actions)
235   Если (Action->ExposedFieldId == InId)
237     Возвращает Action
241 Возвращает nullptr
```

<a id="sym-894130"></a>

## URCActionContainer::FindActionByField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCActionContainer.cpp, строка 244 · function

```
URCAction * URCActionContainer::FindActionByField(const TSharedRef<const FRemoteControlField> InRemoteControlField) const
```

AST · строки 244–247

```
246 Возвращает FindActionByFieldId(InRemoteControlField->GetId())
```

<a id="sym-894131"></a>

## URCActionContainer::RemoveAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCActionContainer.cpp, строка 249 · function

```
int32 URCActionContainer::RemoveAction(const FGuid InExposedFieldId)
```

AST · строки 249–263

```
251 Объявляет — int32 RemoveCount = 0;
253 Цикл — for (auto ActionsIt = Actions.CreateIterator(); ActionsIt; ++ActionsIt)
255   Если (const URCAction* Action = *ActionsIt; Action->ExposedFieldId == InExposedFieldId)
257     Вызывает ActionsIt.RemoveCurrent()
258     Операция — RemoveCount++
262 Возвращает RemoveCount
```

<a id="sym-894132"></a>

## URCActionContainer::RemoveAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCActionContainer.cpp, строка 265 · function

```
int32 URCActionContainer::RemoveAction(URCAction * InAction)
```

Возвращает результат Actions.Remove с аргументами InAction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает Actions.Remove(InAction)
```

<a id="sym-894133"></a>

## URCActionContainer::EmptyActions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCActionContainer.cpp, строка 270 · function

```
void URCActionContainer::EmptyActions()
```

Передаёт управление Actions.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 270–273

```
272 Вызывает Actions.Empty()
```

<a id="sym-894134"></a>

## URCActionContainer::UpdateEntityUsage

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCActionContainer.cpp, строка 275 · function

```
void URCActionContainer::UpdateEntityUsage(const URCBehaviour * InBehavior,TMap<FGuid,TSet<UObject * >> & InEntityToBehavior) const
```

AST · строки 275–286

```
277 Перебор — for (URCActionContainer* ActionContainer : ActionContainers)
279   Вызывает ActionContainer->UpdateEntityUsage(InBehavior, InEntityToBehavior)
282 Перебор — for (URCAction* Action : Actions)
284   Вызывает Action->UpdateEntityUsage(InBehavior, InEntityToBehavior)
```

<a id="sym-894135"></a>

## URCFunctionAction::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCFunctionAction.cpp, строка 10 · function

```
void URCFunctionAction::Execute() const
```

AST · строки 10–56

```
12 Если (!PresetWeakPtr.IsValid())
14   Завершает вызов без значения
17 Если (!ExposedFieldId.IsValid())
19   Завершает вызов без значения
22 Если (TSharedPtr<FRemoteControlFunction> RemoteControlFunction = PresetWeakPtr->GetExposedEntity<FRemoteControlFunction>(ExposedFieldId).Pin())
25   Объявляет — FStructOnScope FunctionArgs{ RemoteControlFunction->GetFunction() };
26   Цикл — for (TFieldIterator<FProperty> It(RemoteControlFunction->GetFunction()); It; ++It)
28     Если (It->HasAnyPropertyFlags(CPF_Parm) && !It->HasAnyPropertyFlags(CPF_ReturnParm | CPF_OutParm))
30       Вызывает It->CopyCompleteValue_InContainer(FunctionArgs.GetStructMemory(), RemoteControlFunction->FunctionArguments->GetStructMemory())
34   Объявляет — TArray<uint8> FunctionPayload;
35   Объявляет — FMemoryWriter Writer(FunctionPayload);
37   Объявляет — FCborStructSerializerBackend SerializerBackend{ Writer, EStructSerializerBackendFlags::Default };
38   Вызывает FStructSerializer::Serialize(FunctionArgs.GetStructMemory(), *const_cast<UStruct*>(FunctionArgs.GetStruct()), SerializerBackend)
40   Перебор — for (UObject* Object : RemoteControlFunction->GetBoundObjects())
42     Объявляет — FRCCallReference CallRef;
43     Записывает в CallRef.Object значение Object
44     Записывает в CallRef.Function значение RemoteControlFunction->GetFunction()
46     Объявляет — FRCCall Call;
47     Записывает в Call.CallRef значение MoveTemp(CallRef)
48     Записывает в Call.TransactionMode значение ERCTransactionMode::AUTOMATIC
49     Записывает в Call.ParamStruct значение FStructOnScope(FunctionArgs.GetStruct(), FunctionArgs.GetStructMemory())
51     Вызывает IRemoteControlModule::Get().InvokeCall(Call, ERCPayloadType::Cbor, FunctionPayload)
55 Вызывает Super::Execute()
```

<a id="sym-894136"></a>

## URCPropertyAction::URCPropertyAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCPropertyAction.cpp, строка 19 · function

```
URCPropertyAction::URCPropertyAction()
```

AST · строки 19–22

```
21 Записывает в PropertySelfContainer значение CreateDefaultSubobject<URCVirtualPropertySelfContainer>(FName("VirtualPropertySelfContainer"))
```

<a id="sym-894137"></a>

## URCAction::GetParentBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCPropertyAction.cpp, строка 24 · function

```
URCBehaviour * URCAction::GetParentBehaviour() const
```

AST · строки 24–33

```
26 Объявляет — URCActionContainer* ActionContainer = Cast<URCActionContainer>(GetOuter());
27 Если (ensure(ActionContainer))
29   Возвращает ActionContainer->GetParentBehaviour()
32 Возвращает nullptr
```

<a id="sym-894138"></a>

## URCAction::UpdateEntityIds

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCPropertyAction.cpp, строка 35 · function

```
void URCAction::UpdateEntityIds(const TMap<FGuid,FGuid> & InEntityIdMap)
```

AST · строки 35–41

```
37 Если (const FGuid* FoundId = InEntityIdMap.Find(ExposedFieldId))
39   Записывает в ExposedFieldId значение *FoundId
```

<a id="sym-894139"></a>

## URCAction::UpdateEntityUsage

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCPropertyAction.cpp, строка 43 · function

```
void URCAction::UpdateEntityUsage(const URCBehaviour * InBehavior,TMap<FGuid,TSet<UObject * >> & InEntityToBehavior) const
```

AST · строки 43–58

```
45 Объявляет — URCBehaviour* Behavior = GetParentBehaviour();
47 Если (!Behavior || Behavior != InBehavior || !InBehavior->HasAction(this))
49   Завершает вызов без значения
52 Если (!ExposedFieldId.IsValid())
54   Завершает вызов без значения
57 Вызывает InEntityToBehavior.FindOrAdd(ExposedFieldId).Add(Behavior)
```

<a id="sym-894140"></a>

## URCAction::NotifyActionValueChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCPropertyAction.cpp, строка 60 · function

```
void URCAction::NotifyActionValueChanged()
```

AST · строки 60–66

```
62 Если (URCBehaviour* Behaviour = GetParentBehaviour())
64   Вызывает Behaviour->NotifyActionValueChanged(this)
```

<a id="sym-894141"></a>

## URCPropertyAction::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCPropertyAction.cpp, строка 68 · function

```
void URCPropertyAction::Execute() const
```

AST · строки 68–108

```
70 Если (!PresetWeakPtr.IsValid())
72   Завершает вызов без значения
75 Если (TSharedPtr<FRemoteControlProperty> RemoteControlProperty = PresetWeakPtr->GetExposedEntity<FRemoteControlProperty>(ExposedFieldId).Pin())
77   Объявляет — FRCObjectReference ObjectRef;
78   Записывает в ObjectRef.Property значение RemoteControlProperty->GetProperty()
79   Записывает в ObjectRef.Access значение ERCAccess::WRITE_ACCESS
81   Записывает в ObjectRef.PropertyPathInfo значение RemoteControlProperty->FieldPathInfo.ToString()
83   Объявляет — bool bSuccess = true;
84   Перебор — for (UObject* Object : RemoteControlProperty->GetBoundObjects())
86     Если (IRemoteControlModule::Get().ResolveObjectProperty(ObjectRef.Access, Object, ObjectRef.PropertyPathInfo, ObjectRef))
88       Объявляет — TArray<uint8> Buffer;
89       Объявляет — FMemoryWriter Writer(Buffer);
91       Объявляет — FCborStructSerializerBackend SerializerBackend(Writer, EStructSerializerBackendFlags::Default);
93       Объявляет — FStructSerializerPolicies Policies;
94       Записывает в Policies.MapSerialization значение EStructSerializerMapPolicies::Array
96       Вызывает PropertySelfContainer->SerializeToBackend(SerializerBackend)
99       Объявляет — FMemoryReader Reader(Buffer);
100       Объявляет — FCborStructDeserializerBackend DeserializerBackend(Reader);
102       Вызывает IRemoteControlModule::Get().SetObjectProperties(ObjectRef, DeserializerBackend, ERCPayloadType::Cbor, Buffer)
107 Вызывает Super::Execute()
```

<a id="sym-894142"></a>

## URCPropertyAction::UpdateEntityIds

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCPropertyAction.cpp, строка 110 · function

```
void URCPropertyAction::UpdateEntityIds(const TMap<FGuid,FGuid> & InEntityIdMap)
```

AST · строки 110–118

```
112 Если (PropertySelfContainer)
114   Вызывает PropertySelfContainer->UpdateEntityIds(InEntityIdMap)
117 Вызывает Super::UpdateEntityIds(InEntityIdMap)
```

<a id="sym-894143"></a>

## URCPropertyAction::GetProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCPropertyAction.cpp, строка 120 · function

```
FProperty * URCPropertyAction::GetProperty() const
```

AST · строки 120–128

```
122 Если (ensure(PropertySelfContainer))
124   Возвращает PropertySelfContainer->GetProperty()
127 Возвращает nullptr
```

<a id="sym-894144"></a>

## URCPropertyAction::UpdateValueBasedOnRCProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCPropertyAction.cpp, строка 130 · function

```
void URCPropertyAction::UpdateValueBasedOnRCProperty() const
```

AST · строки 130–140

```
132 Если (const TSharedPtr<FRemoteControlProperty> RCExposedProperty = GetRemoteControlProperty())
134   Объявляет — const FProperty* RCProperty = RCExposedProperty->GetProperty();
135   Если (PropertySelfContainer)
137     Вызывает PropertySelfContainer->UpdateValueWithProperty(RCProperty, RCExposedProperty->GetFieldContainerAddress())
```

<a id="sym-894145"></a>

## URCAction::GetExposedFieldLabel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCPropertyAction.cpp, строка 142 · function

```
FName URCAction::GetExposedFieldLabel() const
```

AST · строки 142–153

```
144 Если (const URemoteControlPreset* Preset = PresetWeakPtr.Get())
146   Если (TSharedPtr<const FRemoteControlField> RemoteControlField = Preset->GetExposedEntity<FRemoteControlField>(ExposedFieldId).Pin())
148     Возвращает RemoteControlField->GetLabel()
152 Возвращает NAME_None
```

<a id="sym-894146"></a>

## URCPropertyAction::GetRemoteControlProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCPropertyAction.cpp, строка 155 · function

```
TSharedPtr<FRemoteControlProperty> URCPropertyAction::GetRemoteControlProperty() const
```

AST · строки 155–166

```
157 Если (URemoteControlPreset* Preset = PresetWeakPtr.Get())
159   Если (TSharedPtr<FRemoteControlProperty> RemoteControlProperty = Preset->GetExposedEntity<FRemoteControlProperty>(ExposedFieldId).Pin())
161     Возвращает RemoteControlProperty
165 Возвращает nullptr
```

<a id="sym-894147"></a>

## URCPropertyIdAction::~URCPropertyIdAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCPropertyIdAction.cpp, строка 23 · function

```
URCPropertyIdAction::~URCPropertyIdAction()
```

AST · строки 23–33

```
25 Если (PresetWeakPtr.IsValid())
27   Вызывает PresetWeakPtr->OnEntityUnexposed().RemoveAll(this)
28   Если (const TObjectPtr<URemoteControlPropertyIdRegistry> Registry = PresetWeakPtr->GetPropertyIdRegistry())
30     Вызывает Registry->OnPropertyIdUpdated().RemoveAll(this)
```

<a id="sym-894148"></a>

## URCPropertyIdAction::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCPropertyIdAction.cpp, строка 35 · function

```
void URCPropertyIdAction::Execute() const
```

AST · строки 35–76

```
37 Если (!PresetWeakPtr.IsValid())
39   Завершает вызов без значения
42 Если (PropertySelfContainer.IsEmpty())
44   Завершает вызов без значения
47 Перебор — for (const TPair<FPropertyIdContainerKey, TObjectPtr<URCVirtualPropertySelfContainer>>& PropertyContainer : PropertySelfContainer)
49   Если (FProperty* Property = PropertyContainer.Value->GetProperty())
51     Объявляет — FRemoteControlPropertyIdArgs PropertyIdArgs;
52     Записывает в PropertyIdArgs.VirtualProperty значение PropertyContainer.Value
53     Записывает в PropertyIdArgs.PropertyId значение PropertyContainer.Key.PropertyId
54     Записывает в PropertyIdArgs.RealProperties значение RealPropertySelfContainer
56     Объявляет — TSharedPtr<IPropertyIdHandler> PropertyIdHandler = IRemoteControlModule::Get().GetPropertyIdHandlerFor(Property);
57     Если (!PropertyIdHandler.IsValid())
59       Переходит к следующей итерации — continue;
62     Записывает в PropertyIdArgs.SuperType значение PropertyIdHandler->GetPropertySuperTypeName(Property)
63     Объявляет — const EPropertyBagPropertyType PropertyBagType = PropertyIdHandler->GetPropertyType(Property);
65     Если (PropertyBagType == EPropertyBagPropertyType::Enum || PropertyBagType == EPropertyBagPropertyType::Object || PropertyBagType == EPropertyBagPropertyType::Struct)
69       Записывает в PropertyIdArgs.SubType значение PropertyIdHandler->GetPropertySubTypeName(Property)
72     Вызывает PresetWeakPtr->PerformChainReaction(PropertyIdArgs)
75 Вызывает Super::Execute()
```

<a id="sym-894149"></a>

## URCPropertyIdAction::UpdateEntityIds

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCPropertyIdAction.cpp, строка 78 · function

```
void URCPropertyIdAction::UpdateEntityIds(const TMap<FGuid,FGuid> & InEntityIdMap)
```

AST · строки 78–96

```
80 Перебор — for (const TPair<FPropertyIdContainerKey, TObjectPtr<URCVirtualPropertySelfContainer>>& PropertyContainerEntry : PropertySelfContainer)
82   Если (PropertyContainerEntry.Value)
84     Вызывает PropertyContainerEntry.Value->UpdateEntityIds(InEntityIdMap)
87 Перебор — for (const TPair<FPropertyIdContainerKey, TObjectPtr<URCVirtualPropertySelfContainer>>& PropertyContainerEntry : CachedPropertySelfContainer)
89   Если (PropertyContainerEntry.Value)
91     Вызывает PropertyContainerEntry.Value->UpdateEntityIds(InEntityIdMap)
95 Вызывает Super::UpdateEntityIds(InEntityIdMap)
```

<a id="sym-894150"></a>

## URCPropertyIdAction::PostLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCPropertyIdAction.cpp, строка 98 · function

```
void URCPropertyIdAction::PostLoad()
```

AST · строки 98–102

```
100 Вызывает UObject::PostLoad()
101 Вызывает Initialize()
```

<a id="sym-894151"></a>

## URCPropertyIdAction::PostEditChangeChainProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCPropertyIdAction.cpp, строка 105 · function

```
void URCPropertyIdAction::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 105–115

```
107 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
108 Если (const FProperty* Property = PropertyChangedEvent.Property)
110   Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(URCPropertyIdAction, PropertyId))
112     Вызывает UpdatePropertyId()
```

<a id="sym-894152"></a>

## URCPropertyIdAction::UpdatePropertyId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCPropertyIdAction.cpp, строка 118 · function

```
void URCPropertyIdAction::UpdatePropertyId()
```

AST · строки 118–287

```
120 Если (URemoteControlPreset* Preset = PresetWeakPtr.Get())
122   Вызывает PropertySelfContainer.Empty()
123   Объявляет — TArray<FGuid> CurrentRCGuidsInAction;
124   Объявляет — const TObjectPtr<URemoteControlPropertyIdRegistry> PropertyIdRegistry = Preset->GetPropertyIdRegistry();
126   Перебор — for (const FGuid& TargetProperty : PropertyIdRegistry->GetEntityIdsList())
128     Если (const TSharedPtr<FRemoteControlProperty> TargetRCProperty = Preset->GetExposedEntity<FRemoteControlProperty>(TargetProperty).Pin())
130       Если (PropertyIdRegistry->Contains(TargetRCProperty->PropertyId, PropertyId))
132         Если (FProperty* Property = TargetRCProperty->GetProperty())
134           Объявляет — TSharedPtr<IPropertyIdHandler> PropertyIdHandler = IRemoteControlModule::Get().GetPropertyIdHandlerFor(Property);
135           Если (!PropertyIdHandler.IsValid())
137             Переходит к следующей итерации — continue;
140           Объявляет — const FName PropertyClassName = *(TargetRCProperty->PropertyId.ToString() + TEXT(".") + PropertyIdHandler->GetPropertySubTypeName(Property).ToString());
143           Объявляет — const FName NewPropertyIdName = *SlugStringForValidName(TargetRCProperty->PropertyId.ToString() + TEXT("_") + PropertyClassName.ToString(), TEXT("_"));
145           Объявляет — FPropertyIdContainerKey CurrentKey = FPropertyIdContainerKey(TargetRCProperty->PropertyId, PropertyClassName);
147           Объявляет — TArray<UObject*> BoundObjects = TargetRCProperty->GetBoundObjects();
148           Если (BoundObjects.IsEmpty() || !BoundObjects[0])
150             Переходит к следующей итерации — continue;
153           Объявляет — FRCObjectReference ObjectRefReading;
154           Объявляет — const bool bResolveForReading = IRemoteControlModule::Get().ResolveObjectProperty(ERCAccess::READ_ACCESS, BoundObjects[0], TargetRCProperty->FieldPathInfo.ToString(), ObjectRefReading);
155           Объявляет — const FProperty* PropToDuplicate = PropertyIdHandler->GetPropertyInsideContainer(Property);
157           Если (!bResolveForReading)
159             Переходит к следующей итерации — continue;
162           Объявляет — const FName& PropertyName = TargetRCProperty->GetProperty()->GetFName();
163           Объявляет — const uint8* RealPropAddress = (uint8*)ObjectRefReading.ContainerAdress;
165           Если (RealPropAddress && PropToDuplicate != Property)
167             Записывает в RealPropAddress значение PropToDuplicate->ContainerPtrToValuePtr<uint8>(ObjectRefReading.ContainerAdress)
170           Если (!RealPropAddress)
172             Переходит к следующей итерации — continue;
175           Объявляет — FGuid RCGuid = TargetRCProperty->GetId();
176           Вызывает CurrentRCGuidsInAction.Add(RCGuid)
177           Если (!RealPropertySelfContainer.Contains(RCGuid))
179             Вызывает RealPropertySelfContainer.Add(RCGuid, NewObject<URCVirtualPropertySelfContainer>(this))
180             Вызывает RealPropertySelfContainer[RCGuid]->DuplicateProperty(PropertyName, PropToDuplicate)
181             Записывает в RealPropertySelfContainer[RCGuid]->PresetWeakPtr значение PresetWeakPtr
184           Если (CachedPropertySelfContainer.Contains(CurrentKey))
186             Вызывает PropertySelfContainer.Add(CurrentKey, CachedPropertySelfContainer[CurrentKey])
188           Иначе
190             Вызывает CachedPropertySelfContainer.Add(CurrentKey, NewObject<URCVirtualPropertySelfContainer>(this))
192             Объявляет — bool bIsSpecialCase = false;
193             Объявляет — FName StructName = NAME_None;
196             Если (PropToDuplicate->IsA<FFloatProperty>())
198               Вызывает CachedPropertySelfContainer[CurrentKey]->AddProperty(NewPropertyIdName, PropertyIdHandler->GetPropertyType(Property), PropertyIdHandler->GetPropertyTypeObject(Property))
202               Записывает в bIsSpecialCase значение true
204             Иначе
204               Если (const FStructProperty* StructProp = CastField<FStructProperty>(PropToDuplicate))
206                 Если (StructProp->Struct)
208                   Записывает в StructName значение StructProp->Struct->GetFName()
209                   Если (StructName == NAME_LinearColor || StructName == NAME_Color)
212                     Вызывает CachedPropertySelfContainer[CurrentKey]->AddProperty(NewPropertyIdName, PropertyIdHandler->GetPropertyType(Property), PropertyIdHandler->GetPropertyTypeObject(Property))
215                     Ветка препроцессора — #if WITH_EDITORONLY_DATA
216                       Объявляет — FProperty* BagProperty = CachedPropertySelfContainer[CurrentKey]->GetProperty();
217                       Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(BagProperty);
218                       Если (StructProperty && StructProperty->Struct && !StructProperty->HasMetaData("OnlyUpdateOnInteractionEnd"))
221                         Вызывает StructProperty->AppendMetaData({{FName("OnlyUpdateOnInteractionEnd"), TEXT("true")}})
224                     Записывает в bIsSpecialCase значение true
229             Если (!bIsSpecialCase)
231               Вызывает CachedPropertySelfContainer[CurrentKey]->DuplicateProperty(NewPropertyIdName, PropToDuplicate)
232               Ветка препроцессора — #if WITH_EDITORONLY_DATA
234                 Если (FProperty* CachedProperty = CachedPropertySelfContainer[CurrentKey]->GetProperty())
236                   Вызывает CachedProperty->RemoveMetaData(TEXT("AllowPreserveRatio"))
244             Объявляет — bool bCanCopyValue = true;
245             Если (PropToDuplicate->IsA<FObjectProperty>())
247               Записывает в bCanCopyValue значение false
250             Если (StructName != NAME_None)
252               Если (!AllowedStructNameToCopy.Contains(StructName))
254                 Записывает в bCanCopyValue значение false
258             Если (bCanCopyValue)
260               Вызывает CachedPropertySelfContainer[CurrentKey]->UpdateValueWithProperty(PropToDuplicate, RealPropAddress)
262             Записывает в CachedPropertySelfContainer[CurrentKey]->PresetWeakPtr значение PresetWeakPtr
263             Вызывает PropertySelfContainer.Add(CurrentKey, CachedPropertySelfContainer[CurrentKey])
271   Объявляет — TArray<FGuid> CurrentRealPropertyGuids;
272   Вызывает RealPropertySelfContainer.GetKeys(CurrentRealPropertyGuids)
274   Вызывает CurrentRealPropertyGuids.RemoveAll([CurrentRCGuidsInAction] (const FGuid& InGuid) { return CurrentRCGuidsInAction.Contains(InGuid); })
275   Перебор — for (const FGuid& Guid : CurrentRealPropertyGuids)
277     Вызывает RealPropertySelfContainer.Remove(Guid)
280   Ветка препроцессора — #if WITH_EDITOR
281     Если (PresetWeakPtr.IsValid())
283       Вызывает PresetWeakPtr->GetPropertyIdRegistry()->OnPropertyIdActionNeedsRefresh().Broadcast()
```

<a id="sym-894153"></a>

## URCPropertyIdAction::UpdatePropertyId::__anon7e5492260102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCPropertyIdAction.cpp, строка 274 · function

```
URCPropertyIdAction::UpdatePropertyId::__anon7e5492260102(const FGuid& InGuid)
```

Лямбда AST · строки 274–274

```
274 Захват лямбды — [CurrentRCGuidsInAction]
274 Возвращает CurrentRCGuidsInAction.Contains(InGuid)
```

<a id="sym-894154"></a>

## URCPropertyIdAction::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCPropertyIdAction.cpp, строка 289 · function

```
void URCPropertyIdAction::Initialize()
```

AST · строки 289–299

```
291 Если (PresetWeakPtr.IsValid())
293   Вызывает PresetWeakPtr->OnEntityUnexposed().AddUObject(this, &URCPropertyIdAction::OnEntityUnexposed)
294   Если (const TObjectPtr<URemoteControlPropertyIdRegistry> Registry = PresetWeakPtr->GetPropertyIdRegistry())
296     Вызывает Registry->OnPropertyIdUpdated().AddUObject(this, &URCPropertyIdAction::UpdatePropertyId)
```

<a id="sym-894155"></a>

## URCPropertyIdAction::OnEntityUnexposed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Action/RCPropertyIdAction.cpp, строка 301 · function

```
void URCPropertyIdAction::OnEntityUnexposed(URemoteControlPreset * InPreset,const FGuid & InGuid)
```

AST · строки 301–320

```
303 Если (InPreset)
305   Объявляет — const TWeakPtr<FRemoteControlField> UnexposedEntity = StaticCastWeakPtr<FRemoteControlField>(InPreset->GetExposedEntity(InGuid));
306   Если (UnexposedEntity.IsValid())
309     Если (UnexposedEntity.Pin()->PropertyId == PropertyId)
311       Вызывает InPreset->GetPropertyIdRegistry()->RemoveIdentifiedField(UnexposedEntity.Pin()->GetId())
312       Вызывает InPreset->GetPropertyIdRegistry()->OnPropertyIdUpdated().Broadcast()
314     Завершает вызов без значения
319 Вызывает UpdatePropertyId()
```

<a id="sym-894156"></a>

## URCBehaviourBind::URCBehaviourBind

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Bind/RCBehaviourBind.cpp, строка 15 · function

```
URCBehaviourBind::URCBehaviourBind()
```

Выполняет присваивание bExecuteBehavioursDuringPreChange из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–19

```
18 Записывает в bExecuteBehavioursDuringPreChange значение true
```

<a id="sym-894157"></a>

## URCBehaviourBind::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Bind/RCBehaviourBind.cpp, строка 21 · function

```
void URCBehaviourBind::Initialize()
```

Передаёт управление Super::Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает Super::Initialize()
```

<a id="sym-894158"></a>

## URCBehaviourBind::AddPropertyBindAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Bind/RCBehaviourBind.cpp, строка 26 · function

```
URCPropertyBindAction * URCBehaviourBind::AddPropertyBindAction(const TSharedRef<const FRemoteControlProperty> InRemoteControlProperty)
```

AST · строки 26–43

```
28 Если (!ensure(ControllerWeakPtr.IsValid() && ActionContainer))
30   Возвращает nullptr
33 Объявляет — URCPropertyBindAction* BindAction = NewObject<URCPropertyBindAction>(ActionContainer);
34 Записывает в BindAction->PresetWeakPtr значение ActionContainer->PresetWeakPtr
35 Записывает в BindAction->ExposedFieldId значение InRemoteControlProperty->GetId()
36 Записывает в BindAction->Controller значение ControllerWeakPtr.Get()
37 Записывает в BindAction->Id значение FGuid::NewGuid()
40 Вызывает ActionContainer->AddAction(BindAction)
42 Возвращает BindAction
```

<a id="sym-894159"></a>

## URCBehaviourBind::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Bind/RCBehaviourBind.cpp, строка 45 · function

```
URCAction * URCBehaviourBind::AddAction(const TSharedRef<const FRemoteControlField> InRemoteControlField)
```

AST · строки 45–60

```
47 Объявляет — const TSharedRef<const FRemoteControlProperty> RemoteControlProperty = StaticCastSharedRef<const FRemoteControlProperty>(InRemoteControlField);
49 Объявляет — URCAction* BindAction = AddPropertyBindAction(RemoteControlProperty);
51 Если (ensure(BindAction))
56   Вызывает BindAction->Execute()
59 Возвращает BindAction
```

<a id="sym-894160"></a>

## URCBehaviourBind::CanHaveActionForField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Bind/RCBehaviourBind.cpp, строка 62 · function

```
bool URCBehaviourBind::CanHaveActionForField(const TSharedPtr<FRemoteControlField> InRemoteControlField) const
```

AST · строки 62–98

```
64 Если (!InRemoteControlField.IsValid())
66   Возвращает false
70 Если (ActionContainer->FindActionByFieldId(InRemoteControlField->GetId()))
72   Возвращает false
76 Если (InRemoteControlField->FieldType != EExposedFieldType::Property)
78   Возвращает false
82 Если (const TSharedPtr<FRemoteControlProperty> RCProperty = StaticCastSharedPtr<FRemoteControlProperty>(InRemoteControlField))
84   Если (URCController* Controller = ControllerWeakPtr.Get())
86     Если (URCBehaviourBind::CanHaveActionForField(Controller, RCProperty.ToSharedRef(), bAllowNumericInputAsStrings))
88       Если (const FProperty* Property = RCProperty->GetProperty())
90         Объявляет — const FPropertyBagPropertyDesc PropertyBagDesc = FPropertyBagPropertyDesc(Property->GetFName(), Property);
91         Возвращает RCProperty->IsEditable() && PropertyBagDesc.ValueType != EPropertyBagPropertyType::None
97 Возвращает false
```

<a id="sym-894161"></a>

## EvaluateBindCompatibility

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Bind/RCBehaviourBind.cpp, строка 100 · function

```
bool EvaluateBindCompatibility(const TMap<FFieldClass *,TArray<FFieldClass * >> & BindingsMap,const FFieldClass * ControllerPropertyClass,const FFieldClass * InRemoteControlPropertyClass)
```

AST · строки 100–125

```
102 Объявляет — TArray< FFieldClass*> Keys;
103 Вызывает BindingsMap.GenerateKeyArray(Keys)
105 Перебор — for (const FFieldClass* PropertyType : Keys)
107   Если (ControllerPropertyClass->IsChildOf(PropertyType))
109     Объявляет — const TArray<FFieldClass*>* SupportedBindings = BindingsMap.Find(PropertyType);
111     Если (SupportedBindings)
113       Перебор — for (const FFieldClass* SupportedBinding : *SupportedBindings)
115         Если (InRemoteControlPropertyClass->IsChildOf(SupportedBinding))
117           Возвращает true
124 Возвращает false
```

<a id="sym-894162"></a>

## EvaluateBindCompatibility

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Bind/RCBehaviourBind.cpp, строка 127 · function

```
bool EvaluateBindCompatibility(const TMap<FFieldClass *,TArray<UScriptStruct * >> & InBindingsMap,const FFieldClass * InControllerPropertyClass,const FProperty * InRemoteControlProperty)
```

AST · строки 127–153

```
129 Объявляет — TArray<FFieldClass*> Keys;
130 Вызывает InBindingsMap.GenerateKeyArray(Keys)
132 Если (const FStructProperty* RCFieldStructProperty = CastField<FStructProperty>(InRemoteControlProperty))
134   Перебор — for (const FFieldClass* PropertyType : Keys)
136     Если (InControllerPropertyClass->IsChildOf(PropertyType))
138       Если (const TArray<UScriptStruct*>* SupportedBindings = InBindingsMap.Find(PropertyType))
140         Перебор — for (const UScriptStruct* SupportedBinding : *SupportedBindings)
142           Если (RCFieldStructProperty->Struct && RCFieldStructProperty->Struct->IsChildOf(SupportedBinding))
144             Возвращает true
152 Возвращает false
```

<a id="sym-894163"></a>

## EvaluateCustomControllerBindCompatibility

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Bind/RCBehaviourBind.cpp, строка 155 · function

```
bool EvaluateCustomControllerBindCompatibility(const URCController * InController,const FFieldClass * InControllerPropertyClass,const FFieldClass * InRemoteControlPropertyClass,const FProperty * InRemoteControlProperty)
```

AST · строки 155–184

```
157 Если (!InController)
159   Возвращает false
162 Объявляет — const FString& CustomName = UE::RCCustomControllers::GetCustomControllerTypeName(InController);
164 Если (CustomName.IsEmpty())
166   Возвращает false
170 Если (CustomName == UE::RCCustomControllers::CustomTextureControllerName && InControllerPropertyClass == FStrProperty::StaticClass())
173   Если (const FObjectProperty* TargetObjectProperty = CastField<FObjectProperty>(InRemoteControlProperty))
176     Если (TargetObjectProperty->PropertyClass == UTexture::StaticClass())
178       Возвращает true
183 Возвращает false
```

<a id="sym-894164"></a>

## URCBehaviourBind::CanHaveActionForField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Bind/RCBehaviourBind.cpp, строка 186 · function

```
bool URCBehaviourBind::CanHaveActionForField(URCController * Controller,TSharedRef<const FRemoteControlField> InRemoteControlField,const bool bInAllowNumericInputAsStrings)
```

AST · строки 186–349

```
189 Если (InRemoteControlField->FieldType != EExposedFieldType::Property)
191   Возвращает false
194 Объявляет — TSharedRef<const FRemoteControlProperty> RemoteControlEntityAsProperty = StaticCastSharedRef<const FRemoteControlProperty>(InRemoteControlField);
196 Объявляет — const FProperty* ControllerAsProperty = Controller->GetProperty();
197 Объявляет — const FProperty* RemoteControlProperty = RemoteControlEntityAsProperty->GetProperty();
198 Объявляет — const FStructProperty* RemoteControlEntityAsStructProperty = CastField<FStructProperty>(RemoteControlProperty);
200 Если (!ControllerAsProperty || !RemoteControlProperty)
202   Возвращает false
205 Объявляет — const UEnum* Enum = nullptr;
207 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(RemoteControlProperty))
209   Записывает в Enum значение EnumProperty->GetEnum()
212 Иначе
212   Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(RemoteControlProperty))
214     Записывает в Enum значение ByteProperty->Enum
218 Если (Enum)
220   Объявляет — const int64 MaxEnumValue = Enum->GetMaxEnumValue();
221   Объявляет — const uint32 NeededBits = FMath::RoundUpToPowerOfTwo(MaxEnumValue);
224   Возвращает NeededBits <= 256
229 Объявляет — const static TMap<FFieldClass*, TArray<FFieldClass*>> SupportedIndirectBindsMap = { /* Controller Type */ /* Supported Remote Control Property Types */ { FStrProperty::StaticClass(), /* --> */ { FTextProperty::StaticClass(), FNameProperty::StaticClass()}}, { FNumericProperty::StaticClass(), /* --> */ { FNumericProperty::StaticClass(), FBoolProperty::StaticClass(), FByteProperty::StaticClass(), FEnumProperty::StaticClass() } }, { FBoolProperty::StaticClass(), /* --> */ { FFloatProperty::StaticClass(), FIntProperty::StaticClass(), FBoolProperty::StaticClass() } } };
240 Объявляет — const static TMap<FFieldClass*, TArray<FFieldClass*>> SupportedNumericConversionsMap = { /* Controller Type */ /* Supported Remote Control Property Types */ { FStrProperty::StaticClass(), /* --> */ { FNumericProperty::StaticClass(), FBoolProperty::StaticClass(), FByteProperty::StaticClass() } }, { FNumericProperty::StaticClass(), /* --> */ { FStrProperty::StaticClass(), FTextProperty::StaticClass(), FNameProperty::StaticClass() } } };
250 Объявляет — const static TMap<FFieldClass*, TArray<UScriptStruct*>> SupportedNumericConversionsStructMap = { /* Controller Type */ /* Supported Remote Control Property Types */ { FNumericProperty::StaticClass(), /* --> */ { TBaseStructure<FVector>::Get(), TBaseStructure<FVector2D>::Get(), TBaseStructure<FRotator>::Get(), } } };
259 Объявляет — const static TMap<UScriptStruct*, TArray<UScriptStruct*>> SupportedStructConversions = { /* Struct Type */ /* Supported Struct Types */ { TBaseStructure<FColor>::Get(), /* --> */ { TBaseStructure<FLinearColor>::Get() } } };
266 Объявляет — const FFieldClass* ControllerPropertyClass = ControllerAsProperty->GetClass();
267 Объявляет — const FFieldClass* RemoteControlPropertyClass = RemoteControlProperty->GetClass();
268 Объявляет — const bool bIsStructController = ControllerAsProperty->IsA(FStructProperty::StaticClass());
269 Объявляет — const bool bIsObjectController = ControllerAsProperty->IsA(FObjectProperty::StaticClass());
272 Если (ControllerPropertyClass == RemoteControlPropertyClass && !bIsStructController)
274   Возвращает true
277 Иначе
277   Если (EvaluateBindCompatibility(SupportedIndirectBindsMap, ControllerPropertyClass, RemoteControlPropertyClass))
279     Возвращает true
282   Иначе
282     Если (EvaluateBindCompatibility(SupportedNumericConversionsStructMap, ControllerPropertyClass, RemoteControlProperty))
284       Возвращает true
287     Иначе
287       Если (bInAllowNumericInputAsStrings)
289         Если (EvaluateBindCompatibility(SupportedNumericConversionsMap, ControllerPropertyClass, RemoteControlPropertyClass))
291           Возвращает true
296 Если (bIsStructController)
298   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(ControllerAsProperty))
300     Если (const FStructProperty* RCFieldStructProperty = CastField<FStructProperty>(RemoteControlProperty))
302       Если (RCFieldStructProperty->Struct == StructProperty->Struct)
304         Возвращает true
306       Иначе
308         Если (const TArray<UScriptStruct*>* SupportedConversions = SupportedStructConversions.Find(StructProperty->Struct))
310           Если (SupportedConversions->Contains(RCFieldStructProperty->Struct))
312             Возвращает true
321 Если (bIsObjectController)
323   Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(ControllerAsProperty))
325     Если (const FObjectProperty* RCFieldObjectProperty = CastField<FObjectProperty>(RemoteControlProperty))
327       Если (ObjectProperty->SameType(RCFieldObjectProperty))
329         Возвращает true
332     Иначе
332       Если (const FArrayProperty* RCFieldArrayProperty = CastField<FArrayProperty>(RemoteControlProperty))
334         Если (ObjectProperty->SameType(RCFieldArrayProperty->Inner))
336           Возвращает true
343 Если (EvaluateCustomControllerBindCompatibility(Controller, ControllerPropertyClass, RemoteControlPropertyClass, RemoteControlProperty))
345   Возвращает true
348 Возвращает false
```

<a id="sym-894165"></a>

## URCBehaviourBind::GetPropertyBagTypeFromFieldProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Bind/RCBehaviourBind.cpp, строка 351 · function

```
bool URCBehaviourBind::GetPropertyBagTypeFromFieldProperty(const FProperty * InProperty,EPropertyBagPropertyType & OutPropertyBagType,UObject * & OutStructObject)
```

AST · строки 351–435

```
353 Объявляет — const static TMap<EPropertyBagPropertyType, TArray<FFieldClass*>> PropertyBagTypesMap = { /* Property Bag Type */ /* Input - Remote Control Property Type */ { EPropertyBagPropertyType::String, /* --> */ { FStrProperty::StaticClass(), FTextProperty::StaticClass(), FNameProperty::StaticClass()}}, { EPropertyBagPropertyType::Int32, /* --> */ { FIntProperty::StaticClass(), FInt64Property::StaticClass(), FInt16Property::StaticClass(), FUInt32Property::StaticClass(), FUInt64Property::StaticClass(), FUInt16Property::StaticClass(), FByteProperty::StaticClass() } }, { EPropertyBagPropertyType::Float, /* --> */ { FFloatProperty::StaticClass(), FDoubleProperty::StaticClass() } }, { EPropertyBagPropertyType::Bool, /* --> */ { FBoolProperty::StaticClass() } }, { EPropertyBagPropertyType::Enum, /* --> */ { FEnumProperty::StaticClass() } }, { EPropertyBagPropertyType::Struct, /* --> */ { FStructProperty::StaticClass() }, }, { EPropertyBagPropertyType::Object, /* --> */ { FObjectProperty::StaticClass() } /* this will probably never occur, so we manually set the out bag type later */ } };
366 Записывает в OutPropertyBagType значение EPropertyBagPropertyType::None
368 Объявляет — TArray<EPropertyBagPropertyType> Keys;
369 Вызывает PropertyBagTypesMap.GenerateKeyArray(Keys)
371 Перебор — for (const EPropertyBagPropertyType PropertyBagType : Keys)
373   Если (PropertyBagTypesMap.Find(PropertyBagType)->Contains(InProperty->GetClass()))
375     Записывает в OutPropertyBagType значение PropertyBagType
380 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
382   Записывает в OutStructObject значение StructProperty->Struct
385 Иначе
385   Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InProperty))
387     Если (UClass* ObjectClass = ObjectProperty->PropertyClass)
389       Записывает в OutStructObject значение ObjectClass
390       Записывает в OutPropertyBagType значение EPropertyBagPropertyType::Object
394   Иначе
394     Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(InProperty))
396       Если (FProperty* InnerProperty = ArrayProperty->Inner)
398         Если (const FObjectProperty* InnerObjectProperty = CastField<FObjectProperty>(InnerProperty))
400           Если (UClass* InnerObjectClass = InnerObjectProperty->PropertyClass)
402             Записывает в OutStructObject значение InnerObjectClass
403             Записывает в OutPropertyBagType значение EPropertyBagPropertyType::Object
409     Иначе
409       Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(InProperty))
411         Записывает в OutStructObject значение EnumProperty->GetEnum()
414       Иначе
414         Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(InProperty))
416           Если (ByteProperty->Enum)
418             Записывает в OutPropertyBagType значение EPropertyBagPropertyType::Enum
419             Записывает в OutStructObject значение ByteProperty->Enum
423 Если (OutStructObject == UTexture::StaticClass())
425   Записывает в OutPropertyBagType значение EPropertyBagPropertyType::String
429 Иначе
429   Если (OutStructObject == TBaseStructure<FLinearColor>::Get())
431     Записывает в OutStructObject значение TBaseStructure<FColor>::Get()
434 Возвращает OutPropertyBagType != EPropertyBagPropertyType::None
```

<a id="sym-894166"></a>

## URCBehaviourBind::CopyPropertyValueToController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Bind/RCBehaviourBind.cpp, строка 437 · function

```
bool URCBehaviourBind::CopyPropertyValueToController(URCController * InController,TSharedRef<const FRemoteControlProperty> InRemoteControlProperty)
```

AST · строки 437–539

```
439 Объявляет — FProperty* ControllerAsProperty = InController->GetProperty();
440 Объявляет — FProperty* RemoteControlProperty = InRemoteControlProperty->GetProperty();
441 Если (!ensure(ControllerAsProperty && RemoteControlProperty))
443   Возвращает false
446 Объявляет — TSharedPtr<IRemoteControlPropertyHandle> PropertyHandle = InRemoteControlProperty->GetPropertyHandle();
447 Если (!ensure(PropertyHandle))
449   Возвращает false
453 Если (ControllerAsProperty->IsA(FStrProperty::StaticClass()))
455   Объявляет — FString StringValue;
456   Если (RemoteControlProperty->IsA(FStrProperty::StaticClass()) || RemoteControlProperty->IsA(FNameProperty::StaticClass()))
458     Вызывает PropertyHandle->GetValue(StringValue)
460   Иначе
460     Если (RemoteControlProperty->IsA(FTextProperty::StaticClass()))
462       Объявляет — FText TextValue;
463       Вызывает PropertyHandle->GetValue(TextValue)
464       Записывает в StringValue значение TextValue.ToString()
467   Вызывает InController->SetValueString(StringValue)
469   Возвращает true
472 Иначе
472   Если (ControllerAsProperty->IsA(FIntProperty::StaticClass()))
474     Объявляет — int32 IntValue;
475     Вызывает PropertyHandle->GetValue(IntValue)
477     Вызывает InController->SetValueDouble(IntValue)
479     Возвращает true
482   Иначе
482     Если (ControllerAsProperty->IsA(FFloatProperty::StaticClass()))
485       Если (RemoteControlProperty->IsA(FFloatProperty::StaticClass()))
487         Объявляет — float FloatValue;
488         Вызывает PropertyHandle->GetValue(FloatValue)
489         Вызывает InController->SetValueFloat(FloatValue)
491       Иначе
491         Если (RemoteControlProperty->IsA(FDoubleProperty::StaticClass()))
493           Объявляет — double DoubleValue;
494           Вызывает PropertyHandle->GetValue(DoubleValue)
495           Вызывает InController->SetValueFloat(DoubleValue)
498       Возвращает true
501     Иначе
501       Если (ControllerAsProperty->IsA(FBoolProperty::StaticClass()))
503         Объявляет — bool BoolValue;
504         Вызывает PropertyHandle->GetValue(BoolValue)
506         Вызывает InController->SetValueBool(BoolValue)
508         Возвращает true
510       Иначе
510         Если (FStructProperty* ControllerAsStructProperty = CastField<FStructProperty>(ControllerAsProperty))
512           Если (ControllerAsStructProperty->Struct == TBaseStructure<FVector>::Get())
514             Объявляет — FVector VectorValue;
515             Вызывает PropertyHandle->GetValue(VectorValue)
516             Вызывает InController->SetValueVector(VectorValue)
518           Если (ControllerAsStructProperty->Struct == TBaseStructure<FVector2D>::Get())
520             Объявляет — FVector2D Vector2DValue;
521             Вызывает PropertyHandle->GetValue(Vector2DValue)
522             Вызывает InController->SetValueVector2D(Vector2DValue)
524           Иначе
524             Если (ControllerAsStructProperty->Struct == TBaseStructure<FRotator>::Get())
526               Объявляет — FRotator RotatorValue;
527               Вызывает PropertyHandle->GetValue(RotatorValue)
528               Вызывает InController->SetValueRotator(RotatorValue)
530             Иначе
530               Если (ControllerAsStructProperty->Struct == TBaseStructure<FColor>::Get())
532                 Объявляет — FColor ColorValue;
533                 Вызывает PropertyHandle->GetValue(ColorValue)
534                 Вызывает InController->SetValueColor(ColorValue)
538 Возвращает false
```

<a id="sym-894167"></a>

## URCBehaviourBindNode::URCBehaviourBindNode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Bind/RCBehaviourBindNode.cpp, строка 12 · function

```
URCBehaviourBindNode::URCBehaviourBindNode()
```

AST · строки 12–16

```
14 Записывает в DisplayName значение LOCTEXT("BehaviorNameBind", "Bind")
15 Записывает в BehaviorDescription значение LOCTEXT("BehaviorDescBind", "Bind exposed properties to match the value of the controller. Properties added to the action list will not receive input values")
```

<a id="sym-894168"></a>

## URCBehaviourBindNode::Execute_Implementation

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Bind/RCBehaviourBindNode.cpp, строка 18 · function

```
bool URCBehaviourBindNode::Execute_Implementation(URCBehaviour * InBehaviour) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–21

```
20 Возвращает true
```

<a id="sym-894169"></a>

## URCBehaviourBindNode::IsSupported_Implementation

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Bind/RCBehaviourBindNode.cpp, строка 23 · function

```
bool URCBehaviourBindNode::IsSupported_Implementation(URCBehaviour * InBehaviour) const
```

AST · строки 23–31

```
25 Если (const URCController* RCController = InBehaviour->ControllerWeakPtr.Get())
27   Возвращает !FRCStatelessEventController::IsStatelessEventController(RCController)
30 Возвращает false
```

<a id="sym-894170"></a>

## URCBehaviourBindNode::GetBehaviourClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Bind/RCBehaviourBindNode.cpp, строка 33 · function

```
UClass * URCBehaviourBindNode::GetBehaviourClass() const
```

Возвращает результат URCBehaviourBind::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает URCBehaviourBind::StaticClass()
```

<a id="sym-894171"></a>

## URCBehaviourBindNode::OnPassed_Implementation

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Bind/RCBehaviourBindNode.cpp, строка 38 · function

```
void URCBehaviourBindNode::OnPassed_Implementation(URCBehaviour * InBehaviour) const
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-894172"></a>

## URCBehaviourConditional::URCBehaviourConditional

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Conditional/RCBehaviourConditional.cpp, строка 14 · function

```
URCBehaviourConditional::URCBehaviourConditional()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-894173"></a>

## URCBehaviourConditional::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Conditional/RCBehaviourConditional.cpp, строка 18 · function

```
void URCBehaviourConditional::Initialize()
```

Передаёт управление Super::Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает Super::Initialize()
```

<a id="sym-894174"></a>

## URCBehaviourConditional::DuplicateAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Conditional/RCBehaviourConditional.cpp, строка 23 · function

```
URCAction * URCBehaviourConditional::DuplicateAction(URCAction * InAction,URCBehaviour * InBehaviour)
```

AST · строки 23–46

```
25 Объявляет — URCBehaviourConditional* InBehaviourConditional = Cast<URCBehaviourConditional>(InBehaviour);
26 Если (!ensureMsgf(InBehaviourConditional, TEXT("Expected Behaviour of the same type (Conditional) For CopyAction operation!")))
28   Возвращает nullptr
31 Объявляет — URCAction* NewAction = Super::DuplicateAction(InAction, InBehaviour);
32 Если (ensure(NewAction))
35   Если (FRCBehaviourCondition* ConditionData = this->Conditions.Find(InAction))
38     Записывает в Comparand значение NewObject<URCVirtualPropertySelfContainer>(InBehaviourConditional)
39     Вызывает Comparand->DuplicatePropertyWithCopy(ConditionData->Comparand)
41     Вызывает InBehaviourConditional->OnActionAdded(NewAction, ConditionData->ConditionType, Comparand)
45 Возвращает NewAction
```

<a id="sym-894175"></a>

## URCBehaviourConditional::OnActionAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Conditional/RCBehaviourConditional.cpp, строка 48 · function

```
void URCBehaviourConditional::OnActionAdded(URCAction * Action,const ERCBehaviourConditionType InConditionType,const TObjectPtr<URCVirtualPropertySelfContainer> InComparand)
```

AST · строки 48–53

```
50 Объявляет — FRCBehaviourCondition Condition(InConditionType, InComparand);
52 Вызывает Conditions.Add(Action, MoveTemp(Condition))
```

<a id="sym-894176"></a>

## URCBehaviourConditional::AddConditionalAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Conditional/RCBehaviourConditional.cpp, строка 55 · function

```
URCAction * URCBehaviourConditional::AddConditionalAction(const TSharedRef<const FRemoteControlField> InRemoteControlField,const ERCBehaviourConditionType InConditionType,const TObjectPtr<URCVirtualPropertySelfContainer> InComparand)
```

AST · строки 55–80

```
57 Объявляет — TRCActionUniquenessTest UniquenessTest = [this, InRemoteControlField, InConditionType, InComparand](const TSet<TObjectPtr<URCAction>>& Actions) { const FGuid FieldId = InRemoteControlField->GetId(); for (const URCAction* Action : Actions) { if (const FRCBehaviourCondition* Condition = this->Conditions.Find(Action)) { const ERCBehaviourConditionType ActionCondition = Condition->ConditionType; TObjectPtr<URCVirtualPropertySelfContainer> ActionComparand = Condition->Comparand; if (Action->ExposedFieldId == FieldId && ActionCondition == InConditionType && ActionComparand->IsValueEqual(InComparand)) { return false; // Not Unique! } } } return true; };
79 Возвращает ActionContainer->AddAction(UniquenessTest, InRemoteControlField)
```

<a id="sym-894177"></a>

## URCBehaviourConditional::AddConditionalAction::__anone287e2df0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Conditional/RCBehaviourConditional.cpp, строка 58 · function

```
URCBehaviourConditional::AddConditionalAction::__anone287e2df0102(const TSet<TObjectPtr<URCAction>>& Actions)
```

Лямбда AST · строки 58–77

```
57 Захват лямбды — [this, InRemoteControlField, InConditionType, InComparand]
59 Объявляет — const FGuid FieldId = InRemoteControlField->GetId();
61 Перебор — for (const URCAction* Action : Actions)
63   Если (const FRCBehaviourCondition* Condition = this->Conditions.Find(Action))
65     Объявляет — const ERCBehaviourConditionType ActionCondition = Condition->ConditionType;
67     Объявляет — TObjectPtr<URCVirtualPropertySelfContainer> ActionComparand = Condition->Comparand;
69     Если (Action->ExposedFieldId == FieldId && ActionCondition == InConditionType && ActionComparand->IsValueEqual(InComparand))
71       Возвращает false
76 Возвращает true
```

<a id="sym-894178"></a>

## URCBehaviourConditional::CanHaveActionForField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Conditional/RCBehaviourConditional.cpp, строка 82 · function

```
bool URCBehaviourConditional::CanHaveActionForField(const TSharedPtr<FRemoteControlField> InRemoteControlField) const
```

AST · строки 82–97

```
84 Если (InRemoteControlField->FieldType == EExposedFieldType::Property)
86   Если (const TSharedPtr<FRemoteControlProperty>& RCProperty = StaticCastSharedPtr<FRemoteControlProperty>(InRemoteControlField))
88     Если (const FProperty* Property = RCProperty->GetProperty())
90       Объявляет — const FPropertyBagPropertyDesc PropertyBagDesc = FPropertyBagPropertyDesc(Property->GetFName(), Property);
91       Возвращает RCProperty->IsEditable() && PropertyBagDesc.ValueType != EPropertyBagPropertyType::None
96 Возвращает true
```

<a id="sym-894179"></a>

## URCBehaviourConditional::GetConditionTypeAsText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Conditional/RCBehaviourConditional.cpp, строка 99 · function

```
FText URCBehaviourConditional::GetConditionTypeAsText(ERCBehaviourConditionType ConditionType) const
```

AST · строки 99–142

```
101 Объявляет — FText ConditionDisplayText;
103 Выбор ветви — switch (ConditionType)
105   Ветка ERCBehaviourConditionType::IsEqual
107     Записывает в ConditionDisplayText значение FText::FromName("=")
108     Выходит из ближайшего цикла или switch — break;
110   Ветка ERCBehaviourConditionType::IsGreaterThan
112     Записывает в ConditionDisplayText значение FText::FromName(">")
113     Выходит из ближайшего цикла или switch — break;
115   Ветка ERCBehaviourConditionType::IsLesserThan
117     Записывает в ConditionDisplayText значение FText::FromName("<")
118     Выходит из ближайшего цикла или switch — break;
120   Ветка ERCBehaviourConditionType::IsGreaterThanOrEqualTo
122     Записывает в ConditionDisplayText значение FText::FromName(">=")
123     Выходит из ближайшего цикла или switch — break;
125   Ветка ERCBehaviourConditionType::IsLesserThanOrEqualTo
127     Записывает в ConditionDisplayText значение FText::FromName("<=")
128     Выходит из ближайшего цикла или switch — break;
130   Ветка ERCBehaviourConditionType::Else
132     Записывает в ConditionDisplayText значение FText::FromName("Else")
133     Выходит из ближайшего цикла или switch — break;
135   Ветка default
137     Вызывает ensureMsgf(false, TEXT("Unknown condition type"))
141 Возвращает ConditionDisplayText
```

<a id="sym-894180"></a>

## URCBehaviourConditional::NotifyActionValueChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Conditional/RCBehaviourConditional.cpp, строка 144 · function

```
void URCBehaviourConditional::NotifyActionValueChanged(URCAction * InChangedAction)
```

AST · строки 144–150

```
146 Если (InChangedAction)
148   Вызывает ExecuteSingleAction(InChangedAction)
```

<a id="sym-894181"></a>

## URCBehaviourConditional::ExecuteInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Conditional/RCBehaviourConditional.cpp, строка 152 · function

```
void URCBehaviourConditional::ExecuteInternal(const TSet<TObjectPtr<URCAction>> & InActionsToExecute)
```

AST · строки 152–258

```
154 Объявляет — const URCBehaviourNode* BehaviourNode = GetBehaviourNode();
155 Вызывает check(BehaviourNode)
157 Если (BehaviourNode->GetClass() != URCBehaviourConditionalNode::StaticClass())
159   Завершает вызов без значения
163 Вызывает BehaviourNode->PreExecute(this)
165 Объявляет — bool bConditionPass = false;
184 Объявляет — bool bHasEqualitySuccess = false;
185 Объявляет — bool bPreviousConditionPass = false;
187 Объявляет — ERCBehaviourConditionType PreviousConditionType = ERCBehaviourConditionType::None;
190 Перебор — for (const TObjectPtr<URCAction>& Action : InActionsToExecute)
192   Объявляет — FRCBehaviourCondition* Condition = Conditions.Find(Action);
193   Если (!Condition)
195     Вызывает ensureMsgf(false, TEXT("Unable to find condition for Action"))
196     Переходит к следующей итерации — continue;
199   Объявляет — const ERCBehaviourConditionType ConditionType = Condition->ConditionType;
201   Если (ConditionType != PreviousConditionType)
203     Если (ConditionType != ERCBehaviourConditionType::Else)
205       Записывает в bHasEqualitySuccess значение false
209   Объявляет — URCController* RCController = ControllerWeakPtr.Get();
210   Если (RCController)
212     Выбор ветви — switch (ConditionType)
214       Ветка ERCBehaviourConditionType::IsEqual
215         Записывает в bConditionPass значение RCController->IsValueEqual(Condition->Comparand)
216         Обновляет bHasEqualitySuccess операцией |= с bConditionPass
217         Выходит из ближайшего цикла или switch — break;
219       Ветка ERCBehaviourConditionType::IsGreaterThan
220         Записывает в bConditionPass значение RCController->IsValueGreaterThan(Condition->Comparand)
221         Выходит из ближайшего цикла или switch — break;
223       Ветка ERCBehaviourConditionType::IsGreaterThanOrEqualTo
224         Записывает в bConditionPass значение RCController->IsValueGreaterThanOrEqualTo(Condition->Comparand)
225         Выходит из ближайшего цикла или switch — break;
227       Ветка ERCBehaviourConditionType::IsLesserThan
228         Записывает в bConditionPass значение RCController->IsValueLesserThan(Condition->Comparand)
229         Выходит из ближайшего цикла или switch — break;
231       Ветка ERCBehaviourConditionType::IsLesserThanOrEqualTo
232         Записывает в bConditionPass значение RCController->IsValueLesserThanOrEqualTo(Condition->Comparand)
233         Выходит из ближайшего цикла или switch — break;
235       Ветка ERCBehaviourConditionType::Else
237         Записывает в bConditionPass значение !bPreviousConditionPass && !bHasEqualitySuccess
238         Выходит из ближайшего цикла или switch — break;
240       Ветка default
241         Вызывает ensureAlwaysMsgf(false, TEXT("Unimplemented comparator!"))
244     Записывает в PreviousConditionType значение ConditionType
246     Если (ConditionType != ERCBehaviourConditionType::Else)
248       Записывает в bPreviousConditionPass значение bConditionPass
252   Если (bConditionPass)
254     Вызывает Action->Execute()
255     Вызывает BehaviourNode->OnPassed(this)
```

<a id="sym-894182"></a>

## URCBehaviourConditionalNode::URCBehaviourConditionalNode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Conditional/RCBehaviourConditionalNode.cpp, строка 13 · function

```
URCBehaviourConditionalNode::URCBehaviourConditionalNode()
```

AST · строки 13–17

```
15 Записывает в DisplayName значение LOCTEXT("BehaviorNameConditional", "Conditional")
16 Записывает в BehaviorDescription значение LOCTEXT("BehaviorDescConditional", "If value matches a set condition, apply action list.")
```

<a id="sym-894183"></a>

## URCBehaviourConditionalNode::Execute_Implementation

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Conditional/RCBehaviourConditionalNode.cpp, строка 19 · function

```
bool URCBehaviourConditionalNode::Execute_Implementation(URCBehaviour * InBehaviour) const
```

AST · строки 19–31

```
21 Если (GetClass() != URCBehaviourConditionalNode::GetClass())
23   Возвращает true
28 Вызывает ensureAlwaysMsgf(false, TEXT("Unexpected flow for Conditional Behaviour! Control should never come here."))
30 Возвращает false
```

<a id="sym-894184"></a>

## URCBehaviourConditionalNode::IsSupported_Implementation

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Conditional/RCBehaviourConditionalNode.cpp, строка 33 · function

```
bool URCBehaviourConditionalNode::IsSupported_Implementation(URCBehaviour * InBehaviour) const
```

AST · строки 33–44

```
38 Если (const URCController* RCController = InBehaviour->ControllerWeakPtr.Get())
40   Возвращает !FRCStatelessEventController::IsStatelessEventController(RCController)
43 Возвращает false
```

<a id="sym-894185"></a>

## URCBehaviourConditionalNode::GetBehaviourClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Conditional/RCBehaviourConditionalNode.cpp, строка 46 · function

```
UClass * URCBehaviourConditionalNode::GetBehaviourClass() const
```

Возвращает результат URCBehaviourConditional::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает URCBehaviourConditional::StaticClass()
```

<a id="sym-894186"></a>

## URCBehaviourConditionalNode::OnPassed_Implementation

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Conditional/RCBehaviourConditionalNode.cpp, строка 51 · function

```
void URCBehaviourConditionalNode::OnPassed_Implementation(URCBehaviour * InBehaviour) const
```

AST · строки 51–53

```
52 Пустое тело функции.
```

<a id="sym-894187"></a>

## URCBehaviorSetAssetByPathNodeNew::URCBehaviorSetAssetByPathNodeNew

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathNodeNew.cpp, строка 9 · function

```
URCBehaviorSetAssetByPathNodeNew::URCBehaviorSetAssetByPathNodeNew()
```

AST · строки 9–13

```
11 Записывает в DisplayName значение LOCTEXT("Behaviour Name - Set Asset By Path", "Path")
12 Записывает в BehaviorDescription значение LOCTEXT("Behaviour Desc - Set Asset By Path", "Triggers an event which sets objects by building a path to an asset.")
```

<a id="sym-894188"></a>

## URCBehaviorSetAssetByPathNodeNew::Execute_Implementation

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathNodeNew.cpp, строка 15 · function

```
bool URCBehaviorSetAssetByPathNodeNew::Execute_Implementation(URCBehaviour * InBehavior) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–18

```
17 Возвращает true
```

<a id="sym-894189"></a>

## URCBehaviorSetAssetByPathNodeNew::IsSupported_Implementation

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathNodeNew.cpp, строка 20 · function

```
bool URCBehaviorSetAssetByPathNodeNew::IsSupported_Implementation(URCBehaviour * InBehavior) const
```

AST · строки 20–28

```
22 Объявляет — static const TArray<TPair<EPropertyBagPropertyType, UObject*>> SupportedPropertyBagTypes = { {EPropertyBagPropertyType::String, nullptr} };
27 Возвращает SupportedPropertyBagTypes.ContainsByPredicate(GetIsSupportedCallback(InBehavior))
```

<a id="sym-894190"></a>

## URCBehaviorSetAssetByPathNodeNew::GetBehaviourClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathNodeNew.cpp, строка 30 · function

```
UClass * URCBehaviorSetAssetByPathNodeNew::GetBehaviourClass() const
```

Возвращает результат URCSetAssetByPathBehaviorNew::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает URCSetAssetByPathBehaviorNew::StaticClass()
```

<a id="sym-894191"></a>

## URCBehaviourSetAssetByPathNode::URCBehaviourSetAssetByPathNode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathNode.cpp, строка 11 · function

```
URCBehaviourSetAssetByPathNode::URCBehaviourSetAssetByPathNode()
```

AST · строки 11–15

```
13 Записывает в DisplayName значение NSLOCTEXT("Remote Control Behaviour", "Behaviour Name - Set Asset By Path", "Path")
14 Записывает в BehaviorDescription значение NSLOCTEXT("Remote Control Behaviour", "Behaviour Desc - Set Asset By Path", "Triggers an event which sets an object based on the selected Exposed Entity.")
```

<a id="sym-894192"></a>

## URCBehaviourSetAssetByPathNode::Execute_Implementation

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathNode.cpp, строка 17 · function

```
bool URCBehaviourSetAssetByPathNode::Execute_Implementation(URCBehaviour * InBehaviour) const
```

AST · строки 17–42

```
19 Если (!ensure(InBehaviour))
21   Возвращает false
24 Объявляет — URCController* RCController = InBehaviour->ControllerWeakPtr.Get();
25 Если (!RCController)
27   Возвращает false
30 Объявляет — URCSetAssetByPathBehaviour* SetAssetByPathBehaviour = Cast<URCSetAssetByPathBehaviour>(InBehaviour);
31 Если (!SetAssetByPathBehaviour)
33   Возвращает false
36 Объявляет — FString DefaultString;
37 Вызывает SetAssetByPathBehaviour->PropertyInContainer->GetVirtualProperty(SetAssetByPathBehaviourHelpers::DefaultInput)->GetValueString(DefaultString)
39 Объявляет — const FString ConcatPath = SetAssetByPathBehaviour->GetCurrentPath();
41 Возвращает SetAssetByPathBehaviour->SetAssetByPath(ConcatPath, DefaultString)
```

<a id="sym-894193"></a>

## URCBehaviourSetAssetByPathNode::IsSupported_Implementation

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathNode.cpp, строка 44 · function

```
bool URCBehaviourSetAssetByPathNode::IsSupported_Implementation(URCBehaviour * InBehaviour) const
```

AST · строки 44–52

```
46 Объявляет — static TArray<TPair<EPropertyBagPropertyType, UObject*>> SupportedPropertyBagTypes = { { EPropertyBagPropertyType::String, nullptr } };
51 Возвращает SupportedPropertyBagTypes.ContainsByPredicate(GetIsSupportedCallback(InBehaviour))
```

<a id="sym-894194"></a>

## URCBehaviourSetAssetByPathNode::GetBehaviourClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathNode.cpp, строка 54 · function

```
UClass * URCBehaviourSetAssetByPathNode::GetBehaviourClass() const
```

Возвращает результат URCSetAssetByPathBehaviour::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает URCSetAssetByPathBehaviour::StaticClass()
```

<a id="sym-894195"></a>

## URCSetAssetByPathBehaviorNew::AddPropertyBindAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviorNew.cpp, строка 16 · function

```
URCSetAssetByPathActionNew * URCSetAssetByPathBehaviorNew::AddPropertyBindAction(const TSharedRef<const FRemoteControlProperty> InRemoteControlProperty)
```

AST · строки 16–32

```
18 Если (!ensure(ControllerWeakPtr.IsValid() && ActionContainer))
20   Возвращает nullptr
23 Объявляет — URCSetAssetByPathActionNew* BindAction = NewObject<URCSetAssetByPathActionNew>(ActionContainer);
24 Записывает в BindAction->PresetWeakPtr значение ActionContainer->PresetWeakPtr
25 Записывает в BindAction->ExposedFieldId значение InRemoteControlProperty->GetId()
26 Записывает в BindAction->Id значение FGuid::NewGuid()
29 Вызывает ActionContainer->AddAction(BindAction)
31 Возвращает BindAction
```

<a id="sym-894196"></a>

## URCSetAssetByPathBehaviorNew::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviorNew.cpp, строка 34 · function

```
void URCSetAssetByPathBehaviorNew::Initialize()
```

AST · строки 34–44

```
38 Если (URCController* Controller = Cast<URCController>(GetOuter()))
40   Объявляет — FRCAssetPathElementNew& ControllerPathElement = PathStruct.AssetPath.AddDefaulted_GetRef();
41   Записывает в ControllerPathElement.bIsInput значение true
42   Записывает в ControllerPathElement.Path значение Controller->DisplayName.ToString()
```

<a id="sym-894197"></a>

## URCSetAssetByPathBehaviorNew::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviorNew.cpp, строка 46 · function

```
URCAction * URCSetAssetByPathBehaviorNew::AddAction(const TSharedRef<const FRemoteControlField> InRemoteControlField)
```

AST · строки 46–58

```
48 Объявляет — const TSharedRef<const FRemoteControlProperty> RemoteControlProperty = StaticCastSharedRef<const FRemoteControlProperty>(InRemoteControlField);
50 Объявляет — URCAction* SetAssetByPathAction = AddPropertyBindAction(RemoteControlProperty);
52 Если (ensure(SetAssetByPathAction))
54   Вызывает SetAssetByPathAction->Execute()
57 Возвращает SetAssetByPathAction
```

<a id="sym-894198"></a>

## URCSetAssetByPathBehaviorNew::CanHaveActionForField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviorNew.cpp, строка 61 · function

```
bool URCSetAssetByPathBehaviorNew::CanHaveActionForField(const TSharedPtr<FRemoteControlField> InRemoteControlField) const
```

AST · строки 61–115

```
63 Если (!InRemoteControlField.IsValid())
65   Возвращает false
68 Если (!Super::CanHaveActionForField(InRemoteControlField))
70   Возвращает false
73 Если (!InRemoteControlField->FieldPathInfo.IsResolved())
75   Объявляет — UObject* BoundObject = InRemoteControlField->GetBoundObject();
77   Если (!BoundObject)
79     Возвращает false
82   Если (!InRemoteControlField->FieldPathInfo.Resolve(BoundObject))
84     Возвращает false
88 Объявляет — TSharedPtr<FPropertyPath> PropertyPath = InRemoteControlField->FieldPathInfo.ToPropertyPath();
90 Если (!PropertyPath.IsValid() || PropertyPath->GetNumProperties() <= 0)
92   Возвращает false
95 Объявляет — FProperty* Property = PropertyPath->GetPropertyInfo(PropertyPath->GetNumProperties() - 1).Property.Get();
97 Если (!Property)
99   Возвращает false
102 Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
104   Если (ArrayProperty->Inner && ArrayProperty->IsA<FObjectPropertyBase>())
106     Возвращает true
109 Иначе
109   Если (Property->IsA<FObjectPropertyBase>())
111     Возвращает true
114 Возвращает false
```

<a id="sym-894199"></a>

## URCSetAssetByPathBehaviorNew::GetCurrentPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviorNew.cpp, строка 118 · function

```
FString URCSetAssetByPathBehaviorNew::GetCurrentPath() const
```

AST · строки 118–190

```
120 Объявляет — using namespace UE::RemoteControl::Logic;
122 Объявляет — FString CurrentPath;
123 Объявляет — URCController* RCController = ControllerWeakPtr.Get();
124 Если (!RCController)
126   Вызывает ensureMsgf(false, TEXT("Controller is invalid."))
127   Возвращает TEXT("Path is invalid!")
130 Вызывает CurrentPath.Empty()
131 Объявляет — FString ControllerString;
132 Вызывает RCController->GetValueString(ControllerString)
135 Записывает в CurrentPath значение bInternal ? SetAssetByPathNew::ContentFolder : FString("")
137 Перебор — for (FRCAssetPathElementNew PathPart : PathStruct.AssetPath)
139   Если (PathPart.bIsInput)
141     Если (PathPart.Path.IsEmpty())
143       Объявляет — URCController* Controller = ControllerWeakPtr.Get();
144       Если (!Controller)
146         Вызывает ensureMsgf(false, TEXT("Cannot find parent controller"))
147         Переходит к следующей итерации — continue;
150       Объявляет — FString ControllerValue;
151       Если (!Controller->GetValueString(ControllerValue))
153         Вызывает ensureMsgf(false, TEXT("Unable to get controller value as string"))
154         Переходит к следующей итерации — continue;
157       Записывает в PathPart.Path значение ControllerValue
159     Иначе
161       Объявляет — const URemoteControlPreset* RemoteControlPreset = RCController->PresetWeakPtr.Get();
162       Если (!RemoteControlPreset)
164         Вызывает ensureMsgf(false, TEXT("Remote Control Preset is invalid"))
165         Переходит к следующей итерации — continue;
168       Объявляет — const URCVirtualPropertyBase* TokenController = RemoteControlPreset->GetControllerByDisplayName(FName(PathPart.Path));
169       Если (!TokenController)
171         Записывает в PathPart.Path значение TEXT("InvalidControllerName")
173       Иначе
175         Записывает в PathPart.Path значение TokenController->GetDisplayValueAsString()
179   Иначе
179     Если (PathPart.Path.IsEmpty())
181       Переходит к следующей итерации — continue;
184   Вызывает PathPart.Path.ReplaceCharInline(TCHAR('\\'), TCHAR('/'), ESearchCase::IgnoreCase)
186   Обновляет CurrentPath операцией += с PathPart.Path
189 Возвращает CurrentPath.Replace(TEXT("//"), TEXT("/"))
```

<a id="sym-894200"></a>

## URCSetAssetByPathBehaviorNew::GetPathElements

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviorNew.cpp, строка 192 · function

```
TArray<FRCSetAssetByPathBehaviorNewPathElement> URCSetAssetByPathBehaviorNew::GetPathElements() const
```

AST · строки 192–283

```
194 Объявляет — TArray<FRCSetAssetByPathBehaviorNewPathElement> PathElements;
196 Объявляет — FString CurrentPath;
197 Объявляет — URCController* OwningController = ControllerWeakPtr.Get();
198 Если (!OwningController)
200   Вызывает UE_LOGF(LogRemoteControl, Error, "Owning controller is invalid.")
201   Возвращает PathElements
204 Объявляет — FString ControllerString;
205 Вызывает OwningController->GetValueString(ControllerString)
207 Объявляет — using namespace UE::RemoteControl::Logic;
210 Записывает в CurrentPath значение bInternal ? SetAssetByPathNew::ContentFolder : FString("")
212 Перебор — for (const FRCAssetPathElementNew& PathPart : PathStruct.AssetPath)
214   Объявляет — FRCSetAssetByPathBehaviorNewPathElement PathElement;
216   Если (PathPart.bIsInput)
218     Записывает в PathElement.Controller значение nullptr
219     Записывает в PathElement.ControllerName значение *PathPart.Path
221     Если (PathPart.Path.IsEmpty())
223       Записывает в PathElement.Controller значение OwningController
225     Иначе
225       Если (const URemoteControlPreset* RemoteControlPreset = OwningController->PresetWeakPtr.Get())
227         Записывает в PathElement.Controller значение RemoteControlPreset->GetControllerByDisplayName(*PathPart.Path)
229         Если (!PathElement.Controller)
231           Вызывает UE_LOGF(LogRemoteControl, Error, "Unable to find controller. [%ls]", *PathPart.Path)
232           Записывает в PathElement.Path значение TEXT("InvalidControllerName")
233           Записывает в PathElement.bIsError значение true
236       Иначе
238         Вызывает UE_LOGF(LogRemoteControl, Error, "Unable to find remote control preset.")
239         Записывает в PathElement.Path значение TEXT("InvalidPreset")
240         Записывает в PathElement.bIsError значение true
244     Если (PathElement.Controller)
246       Объявляет — FString ControllerValue;
248       Если (PathElement.Controller->GetValueString(ControllerValue))
250         Записывает в PathElement.Path значение ControllerValue
252       Иначе
254         Если (PathPart.Path.IsEmpty())
256           Вызывает UE_LOGF(LogRemoteControl, Error, "Failed to get owning controller value as string.")
258         Иначе
260           Вызывает UE_LOGF(LogRemoteControl, Error, "Failed to get controller value as string. [%ls]", *PathPart.Path)
263         Записывает в PathElement.Path значение TEXT("UnableToGetControllerValue")
264         Записывает в PathElement.bIsError значение true
268   Иначе
270     Записывает в PathElement.Path значение PathPart.Path
271     Записывает в PathElement.Controller значение nullptr
274   Вызывает PathElement.Path.ReplaceCharInline(TCHAR('\\'), TCHAR('/'), ESearchCase::IgnoreCase)
275   Вызывает PathElement.Path.ReplaceInline(TEXT("//"), TEXT("/"), ESearchCase::IgnoreCase)
277   Обновляет CurrentPath операцией += с PathElement.Path
279   Вызывает PathElements.Add(PathElement)
282 Возвращает PathElements
```

<a id="sym-894201"></a>

## URCSetAssetByPathBehaviorNew::RefreshPathArray

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviorNew.cpp, строка 285 · function

```
void URCSetAssetByPathBehaviorNew::RefreshPathArray()
```

AST · строки 285–291

```
287 Если (PathStruct.AssetPath.Num() < 1)
289   Вызывает PathStruct.AssetPath.AddDefaulted()
```

<a id="sym-894202"></a>

## URCSetAssetByPathBehaviour::URCSetAssetByPathBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.cpp, строка 30 · function

```
URCSetAssetByPathBehaviour::URCSetAssetByPathBehaviour()
```

AST · строки 30–33

```
32 Записывает в PropertyInContainer значение CreateDefaultSubobject<URCVirtualPropertyContainerBase>(FName("VirtualPropertyInContainer"))
```

<a id="sym-894203"></a>

## URCSetAssetByPathBehaviour::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.cpp, строка 35 · function

```
void URCSetAssetByPathBehaviour::Initialize()
```

AST · строки 35–41

```
37 Вызывает PropertyInContainer->AddProperty(SetAssetByPathBehaviourHelpers::DefaultInput, URCController::StaticClass(), EPropertyBagPropertyType::String)
38 Вызывает UpdateTargetEntity()
40 Вызывает Super::Initialize()
```

<a id="sym-894204"></a>

## URCSetAssetByPathBehaviour::UpdateEntityIds

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.cpp, строка 43 · function

```
void URCSetAssetByPathBehaviour::UpdateEntityIds(const TMap<FGuid,FGuid> & InEntityIdMap)
```

AST · строки 43–51

```
45 Если (const FGuid* FoundId = InEntityIdMap.Find(TargetEntityId))
47   Записывает в TargetEntityId значение *FoundId
50 Вызывает Super::UpdateEntityIds(InEntityIdMap)
```

<a id="sym-894205"></a>

## URCSetAssetByPathBehaviour::PostLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.cpp, строка 53 · function

```
void URCSetAssetByPathBehaviour::PostLoad()
```

AST с фрагментами · строки 53–88

```
55 Вызывает Super::PostLoad()
56 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // support for older version, loading the data of the deprecated property into the new one if (!PathStruct.PathArray_DEPRECATED.IsEmpty())
60 Вызывает PathStruct.AssetPath.Empty()
62 Перебор — for (const FString& Path : PathStruct.PathArray_DEPRECATED)
64   Объявляет — bool bIsInput = false;
65   Объявляет — FString PathToCopy = Path;
66   Если (PathToCopy.Contains(SetAssetByPathBehaviourHelpers::InputToken) && PathToCopy.Find(SetAssetByPathBehaviourHelpers::InputToken) == 0)
69     Записывает в bIsInput значение true
70     Вызывает PathToCopy.RemoveFromStart(SetAssetByPathBehaviourHelpers::InputToken)
71     Объявляет — int32 CharIndexStart;
72     Объявляет — int32 CharIndexEnd;
73     Вызывает PathToCopy.FindChar('(', CharIndexStart)
74     Вызывает PathToCopy.FindChar(')', CharIndexEnd)
75     Если (CharIndexStart != INDEX_NONE)
77       Вызывает PathToCopy.RemoveAt(CharIndexStart)
79     Если (CharIndexEnd != INDEX_NONE)
81       Вызывает PathToCopy.RemoveAt(CharIndexEnd-1)
84   Вызывает PathStruct.AssetPath.Add(FRCAssetPathElement(bIsInput, PathToCopy))
86 Вызывает PathStruct.PathArray_DEPRECATED.Empty()
87 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-894206"></a>

## URCSetAssetByPathBehaviour::SetAssetByPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.cpp, строка 90 · function

```
bool URCSetAssetByPathBehaviour::SetAssetByPath(const FString & AssetPath,const FString & DefaultString)
```

AST · строки 90–210

```
92 Объявляет — const URCController* Controller = ControllerWeakPtr.Get();
94 Если (AssetPath.IsEmpty() || !Controller)
96   Возвращает false
99 Объявляет — FString ControllerString;
100 Если (!Controller->GetValueString(ControllerString))
102   Возвращает false
105 Объявляет — URemoteControlPreset* Preset = Controller->PresetWeakPtr.Get();
106 Если (!Preset)
108   Возвращает false
111 Объявляет — const TSharedPtr<FRemoteControlProperty> RemoteControlProperty = Preset->GetExposedEntity<FRemoteControlProperty>(TargetEntityId).Pin();
112 Если (!RemoteControlProperty)
114   Возвращает false
117 Объявляет — FProperty* Property = RemoteControlProperty->GetProperty();
118 Если (!Property)
120   Возвращает false
123 Если (!bInternal)
125   Вызывает FRemoteControlLogger::Get().Log(SetAssetByPathBehaviourHelpers::SetAssetByPathBehaviour, [AssetPath, ControllerString] { return FText::FromString(FString("Path Behaviour attempts to set Asset to %s") + *AssetPath + *ControllerString); })
130   Ветка препроцессора — #if WITH_EDITOR
131     Объявляет — FEditPropertyChain PropertyChain;
132     Вызывает PropertyChain.AddHead(Property)
133     Вызывает RemoteControlProperty->GetBoundObject()->PreEditChange(PropertyChain)
135   Если (SetExternalAsset(AssetPath + ControllerString))
137     Ветка препроцессора — #if WITH_EDITOR
138       Объявляет — FPropertyChangedEvent ChangedEvent(Property, EPropertyChangeType::ValueSet);
139       Вызывает RemoteControlProperty->GetBoundObject()->PostEditChangeProperty(ChangedEvent)
142     Возвращает true
145   Вызывает FRemoteControlLogger::Get().Log(SetAssetByPathBehaviourHelpers::SetAssetByPathBehaviour, [AssetPath, DefaultString] { return FText::FromString(FString("Path Behaviour attempts to set Asset to %s") + *AssetPath + *DefaultString); })
149   Если (!DefaultString.IsEmpty() && SetExternalAsset(AssetPath + DefaultString))
151     Возвращает true
154   Возвращает false
157 Объявляет — FSoftObjectPath MainObjectRef(AssetPath + ControllerString);
159 Если (UObject* Object = MainObjectRef.TryLoad())
161   Вызывает FRemoteControlLogger::Get().Log(SetAssetByPathBehaviourHelpers::SetAssetByPathBehaviour, [MainObjectRef] { return FText::FromString(FString("Path Behaviour attempts to set Asset to %s") + *MainObjectRef.GetAssetPathString()); })
166   Ветка препроцессора — #if WITH_EDITOR
167     Объявляет — FEditPropertyChain PropertyChain;
168     Вызывает PropertyChain.AddHead(Property)
169     Вызывает RemoteControlProperty->GetBoundObject()->PreEditChange(PropertyChain)
171   Если (SetInternalAsset(Object))
173     Ветка препроцессора — #if WITH_EDITOR
174       Объявляет — FPropertyChangedEvent ChangedEvent(Property, EPropertyChangeType::ValueSet);
175       Вызывает RemoteControlProperty->GetBoundObject()->PostEditChangeProperty(ChangedEvent)
178     Возвращает true
181   Возвращает false
184 Если (!DefaultString.IsEmpty())
186   Объявляет — FSoftObjectPath DefaultObjectRef(AssetPath + DefaultString);
188   Вызывает FRemoteControlLogger::Get().Log(SetAssetByPathBehaviourHelpers::SetAssetByPathBehaviour, [DefaultObjectRef] { return FText::FromString(FString("Path Behaviour attempts to set Asset to %s") + *DefaultObjectRef.GetAssetPathString()); })
193   Ветка препроцессора — #if WITH_EDITOR
194     Объявляет — FEditPropertyChain PropertyChain;
195     Вызывает PropertyChain.AddHead(Property)
196     Вызывает RemoteControlProperty->GetBoundObject()->PreEditChange(PropertyChain)
198   Если (SetInternalAsset(DefaultObjectRef.TryLoad()))
200     Ветка препроцессора — #if WITH_EDITOR
201       Объявляет — FPropertyChangedEvent ChangedEvent(Property, EPropertyChangeType::ValueSet);
202       Вызывает RemoteControlProperty->GetBoundObject()->PostEditChangeProperty(ChangedEvent)
205     Возвращает true
209 Возвращает false
```

<a id="sym-894207"></a>

## URCSetAssetByPathBehaviour::SetAssetByPath::__anona828e0b80102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.cpp, строка 126 · function

```
URCSetAssetByPathBehaviour::SetAssetByPath::__anona828e0b80102
```

Лямбда AST · строки 126–128

```
125 Захват лямбды — [AssetPath, ControllerString]
127 Возвращает FText::FromString(FString("Path Behaviour attempts to set Asset to %s") + *AssetPath + *ControllerString)
```

<a id="sym-894208"></a>

## URCSetAssetByPathBehaviour::SetAssetByPath::__anona828e0b80202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.cpp, строка 146 · function

```
URCSetAssetByPathBehaviour::SetAssetByPath::__anona828e0b80202
```

Лямбда AST · строки 146–148

```
145 Захват лямбды — [AssetPath, DefaultString]
147 Возвращает FText::FromString(FString("Path Behaviour attempts to set Asset to %s") + *AssetPath + *DefaultString)
```

<a id="sym-894209"></a>

## URCSetAssetByPathBehaviour::SetAssetByPath::__anona828e0b80302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.cpp, строка 162 · function

```
URCSetAssetByPathBehaviour::SetAssetByPath::__anona828e0b80302
```

Лямбда AST · строки 162–164

```
161 Захват лямбды — [MainObjectRef]
163 Возвращает FText::FromString(FString("Path Behaviour attempts to set Asset to %s") + *MainObjectRef.GetAssetPathString())
```

<a id="sym-894210"></a>

## URCSetAssetByPathBehaviour::SetAssetByPath::__anona828e0b80402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.cpp, строка 189 · function

```
URCSetAssetByPathBehaviour::SetAssetByPath::__anona828e0b80402
```

Лямбда AST · строки 189–191

```
188 Захват лямбды — [DefaultObjectRef]
190 Возвращает FText::FromString(FString("Path Behaviour attempts to set Asset to %s") + *DefaultObjectRef.GetAssetPathString())
```

<a id="sym-894211"></a>

## URCSetAssetByPathBehaviour::SetInternalAsset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.cpp, строка 212 · function

```
bool URCSetAssetByPathBehaviour::SetInternalAsset(UObject * SetterObject)
```

AST · строки 212–311

```
214 Объявляет — const URCController* Controller = ControllerWeakPtr.Get();
216 Если (!TargetEntity || TargetEntity->GetId() != TargetEntityId)
218   Вызывает UpdateTargetEntity()
221 Если (!SetterObject || !Controller || !TargetEntity)
223   Вызывает FRemoteControlLogger::Get().Log(SetAssetByPathBehaviourHelpers::SetAssetByPathBehaviour, [SetterObject] { return FText::FromString(FString("Path Behaviour fails to set Asset: %s") + *SetterObject->GetName()); }, EVerbosityLevel::Error)
227   Возвращает false
230 Объявляет — const TWeakObjectPtr<URemoteControlPreset> PresetPtr = Controller->PresetWeakPtr;
232 Объявляет — TArray<TWeakPtr<FRemoteControlProperty>> ExposedProperties = PresetPtr->GetExposedEntities<FRemoteControlProperty>();
234 Если (const TWeakPtr<FRemoteControlProperty>* ExposedPropertyPtr = ExposedProperties.FindByPredicate([this](const TWeakPtr<FRemoteControlProperty>& Property){ return Property.Pin()->GetLabel() == TargetEntity->GetLabel(); }))
236   Объявляет — const TSharedPtr<FRemoteControlProperty> ExposedProperty = (*ExposedPropertyPtr).Pin();
237   Если (!ExposedProperty)
239     Вызывает ensureMsgf(false, TEXT("Exposed Property is not valid."))
240     Возвращает false
243   Если (AssetClass == UStaticMesh::StaticClass() && SetterObject->IsA(UStaticMesh::StaticClass()))
245     Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(ExposedProperty->GetBoundObject());
246     Вызывает StaticMeshComponent->SetStaticMesh(Cast<UStaticMesh>(SetterObject))
248     Вызывает UE_LOGF(LogRemoteControl, Verbose, "Path Behaviour sets Static Mesh Asset %ls", *SetterObject->GetName())
249     Возвращает true
252   Если (AssetClass == UMaterial::StaticClass() && SetterObject->IsA(UMaterial::StaticClass()))
254     Если (UMeshComponent* MaterialOwnerComponent = Cast<UMeshComponent>(ExposedProperty->GetBoundObject()))
256       Вызывает MaterialOwnerComponent->SetMaterial(0, Cast<UMaterial>(SetterObject))
259     Вызывает UE_LOGF(LogRemoteControl, Verbose, "Path Behaviour sets Material Asset %ls", *SetterObject->GetName())
260     Возвращает true
264   Если (GetSupportedClasses().Contains(AssetClass) && SetterObject->IsA(UTexture::StaticClass()))
266     Если (const TSharedPtr<FRemoteControlProperty> RemoteControlProperty = ExposedProperty)
268       Вызывает SetTextureAsset(RemoteControlProperty, Cast<UTexture>(SetterObject))
272   Возвращает false
275 Если (TargetEntity)
277   Объявляет — const TWeakPtr<const FRemoteControlEntity> ExposedEntity = TargetEntity;
278   Если (AssetClass == UBlueprint::StaticClass() && SetterObject->IsA(UBlueprint::StaticClass()))
280     Объявляет — AActor* OldActor = Cast<AActor>(ExposedEntity.Pin()->GetBoundObject());
281     Объявляет — UWorld* World = OldActor->GetWorld();
283     Вызывает OldActor->UnregisterAllComponents()
285     Объявляет — const FVector OldLocation = OldActor->GetActorLocation();
286     Объявляет — const FRotator OldRotation = OldActor->GetActorRotation();
287     Объявляет — const FName OldActorName = OldActor->GetFName();
289     Объявляет — FActorSpawnParameters SpawnParams;
290     Записывает в SpawnParams.Name значение OldActorName
292     Объявляет — const FName OldActorReplacedNamed = MakeUniqueObjectName(OldActor->GetOuter(), OldActor->GetClass(), *FString::Printf(TEXT("%s_REPLACED"), *OldActor->GetFName().ToString()));
293     Вызывает OldActor->Rename(*OldActorReplacedNamed.ToString(), OldActor->GetOuter(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
295     Если (AActor* NewActor = World->SpawnActor(Cast<UBlueprint>(SetterObject)->GeneratedClass, &OldLocation, &OldRotation, SpawnParams))
297       Вызывает World->DestroyActor(OldActor)
299       Вызывает UE_LOGF(LogRemoteControl, Verbose, "Path Behaviour sets Blueprint Asset %ls", *SetterObject->GetName())
300       Возвращает true
303     Вызывает UE_LOGF(LogRemoteControl, Error, "Path Behaviour unable to delete old Actor %ls", *OldActor->GetName())
304     Вызывает OldActor->UObject::Rename(*OldActorName.ToString(), OldActor->GetOuter(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
305     Вызывает OldActor->RegisterAllComponents()
309 Вызывает UE_LOGF(LogRemoteControl, Error, "Path Behaviour fails to set Asset %ls", *SetterObject->GetName())
310 Возвращает false
```

<a id="sym-894212"></a>

## URCSetAssetByPathBehaviour::SetInternalAsset::__anona828e0b80502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.cpp, строка 224 · function

```
URCSetAssetByPathBehaviour::SetInternalAsset::__anona828e0b80502
```

Лямбда AST · строки 224–226

```
223 Захват лямбды — [SetterObject]
225 Возвращает FText::FromString(FString("Path Behaviour fails to set Asset: %s") + *SetterObject->GetName())
```

<a id="sym-894213"></a>

## URCSetAssetByPathBehaviour::SetInternalAsset::__anona828e0b80602

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.cpp, строка 234 · function

```
URCSetAssetByPathBehaviour::SetInternalAsset::__anona828e0b80602(const TWeakPtr<FRemoteControlProperty>& Property)
```

Лямбда AST · строки 234–234

```
234 Захват лямбды — [this]
234 Возвращает Property.Pin()->GetLabel() == TargetEntity->GetLabel()
```

<a id="sym-894214"></a>

## URCSetAssetByPathBehaviour::GetSupportedClasses

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.cpp, строка 313 · function

```
TArray<UClass * > URCSetAssetByPathBehaviour::GetSupportedClasses() const
```

AST · строки 313–324

```
315 Объявляет — static TArray<UClass*> SupportedClasses = { UStaticMesh::StaticClass(), UMaterial::StaticClass(), UTexture::StaticClass(), UBlueprint::StaticClass(), };
323 Возвращает SupportedClasses
```

<a id="sym-894215"></a>

## URCSetAssetByPathBehaviour::GetCurrentPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.cpp, строка 326 · function

```
FString URCSetAssetByPathBehaviour::GetCurrentPath()
```

AST · строки 326–386

```
328 Объявляет — FString CurrentPath;
329 Объявляет — URCController* RCController = ControllerWeakPtr.Get();
330 Если (!RCController)
332   Вызывает ensureMsgf(false, TEXT("Controller is invalid."))
333   Возвращает TEXT("Path is invalid!")
336 Вызывает CurrentPath.Empty()
337 Объявляет — FString ControllerString;
338 Вызывает RCController->GetValueString(ControllerString)
341 Записывает в CurrentPath значение bInternal ? SetAssetByPathBehaviourHelpers::ContentFolder : FString("")
342 Перебор — for (FRCAssetPathElement PathPart : PathStruct.AssetPath)
344   Если (PathPart.Path.IsEmpty())
346     Переходит к следующей итерации — continue;
349   Если (PathPart.bIsInput)
351     Объявляет — const URemoteControlPreset* RemoteControlPreset = RCController->PresetWeakPtr.Get();
352     Если (!RemoteControlPreset)
354       Вызывает ensureMsgf(false, TEXT("Remote Control Preset is invalid"))
355       Переходит к следующей итерации — continue;
358     Объявляет — const URCVirtualPropertyBase* TokenController = RemoteControlPreset->GetControllerByDisplayName(FName(PathPart.Path));
359     Если (!TokenController)
361       Записывает в PathPart.Path значение TEXT("InvalidControllerName")
363     Иначе
365       Записывает в PathPart.Path значение TokenController->GetDisplayValueAsString()
370   Объявляет — int32 IndexFound;
371   Если (PathPart.Path.FindLastChar('_', IndexFound) && IndexFound == PathPart.Path.Len() - 1)
375   Иначе
375     Если (!PathPart.Path.FindLastChar('/', IndexFound) || IndexFound < PathPart.Path.Len() - 1)
377       Записывает в PathPart.Path значение PathPart.Path.AppendChar('/')
380   Вызывает PathPart.Path.ReplaceCharInline(TCHAR('\\'), TCHAR('/'), ESearchCase::IgnoreCase)
382   Обновляет CurrentPath операцией += с PathPart.Path
385 Возвращает CurrentPath
```

<a id="sym-894216"></a>

## URCSetAssetByPathBehaviour::SetTargetEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.cpp, строка 388 · function

```
void URCSetAssetByPathBehaviour::SetTargetEntity(const TSharedPtr<const FRemoteControlEntity> & InEntity)
```

AST · строки 388–392

```
390 Записывает в TargetEntityId значение InEntity->GetId()
391 Записывает в TargetEntity значение InEntity
```

<a id="sym-894217"></a>

## URCSetAssetByPathBehaviour::GetTargetEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.cpp, строка 394 · function

```
TWeakPtr<const FRemoteControlEntity> URCSetAssetByPathBehaviour::GetTargetEntity() const
```

AST · строки 394–397

```
396 Возвращает TargetEntity
```

<a id="sym-894218"></a>

## URCSetAssetByPathBehaviour::GetTargetEntityId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.cpp, строка 399 · function

```
const FGuid & URCSetAssetByPathBehaviour::GetTargetEntityId() const
```

Границы Ctags · строки 399–402

```
401 Возвращает TargetEntityId
```

<a id="sym-894219"></a>

## URCSetAssetByPathBehaviour::SetExternalAsset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.cpp, строка 404 · function

```
bool URCSetAssetByPathBehaviour::SetExternalAsset(FString InExternalPath)
```

AST · строки 404–459

```
406 Объявляет — URCController* Controller = ControllerWeakPtr.Get();
408 Если (!TargetEntity || TargetEntity->GetId() != TargetEntityId)
410   Вызывает UpdateTargetEntity()
413 Если (!Controller || !TargetEntity)
415   Возвращает false
418 Объявляет — URemoteControlPreset* PresetPtr = Controller->PresetWeakPtr.Get();
419 Если (!PresetPtr)
421   Возвращает false
424 Объявляет — TArray<TWeakPtr<FRemoteControlProperty>> ExposedProperties = PresetPtr->GetExposedEntities<FRemoteControlProperty>();
425 Объявляет — const TWeakPtr<FRemoteControlProperty>* ExposedPropertyPtr = ExposedProperties.FindByPredicate([this](const TWeakPtr<FRemoteControlProperty>& Property) { if (const TSharedPtr<FRemoteControlProperty> PinnedProperty = Property.Pin()) { return PinnedProperty->GetLabel() == TargetEntity->GetLabel(); } return false; });
435 Объявляет — const TSharedPtr<FRemoteControlProperty> RemoteControlProperty = ExposedPropertyPtr->Pin();
436 Если (!RemoteControlProperty)
438   Вызывает FRemoteControlLogger::Get().Log(SetAssetByPathBehaviourHelpers::SetAssetByPathBehaviour, [] { return FText::FromString(TEXT("Path Behaviour Exposed Property not found")); })
442   Возвращает false
445 Если (!SetTextureFromPath(RemoteControlProperty, InExternalPath))
447   Вызывает FRemoteControlLogger::Get().Log(SetAssetByPathBehaviourHelpers::SetAssetByPathBehaviour, [InExternalPath] { return FText::FromString(FString("Path Behaviour Set external Asset: ") + *InExternalPath); })
451   Возвращает true
454 Вызывает FRemoteControlLogger::Get().Log(SetAssetByPathBehaviourHelpers::SetAssetByPathBehaviour, [] { return FText::FromString(TEXT("Path Behaviour Set external Asset failed")); })
458 Возвращает false
```

<a id="sym-894220"></a>

## URCSetAssetByPathBehaviour::SetExternalAsset::__anona828e0b80702

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.cpp, строка 426 · function

```
URCSetAssetByPathBehaviour::SetExternalAsset::__anona828e0b80702(const TWeakPtr<FRemoteControlProperty>& Property)
```

Лямбда AST · строки 426–433

```
425 Захват лямбды — [this]
427 Если (const TSharedPtr<FRemoteControlProperty> PinnedProperty = Property.Pin())
429   Возвращает PinnedProperty->GetLabel() == TargetEntity->GetLabel()
432 Возвращает false
```

<a id="sym-894221"></a>

## URCSetAssetByPathBehaviour::SetExternalAsset::__anona828e0b80802

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.cpp, строка 439 · function

```
URCSetAssetByPathBehaviour::SetExternalAsset::__anona828e0b80802
```

Лямбда AST · строки 439–441

```
438 Захват лямбды — []
440 Возвращает FText::FromString(TEXT("Path Behaviour Exposed Property not found"))
```

<a id="sym-894222"></a>

## URCSetAssetByPathBehaviour::SetExternalAsset::__anona828e0b80902

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.cpp, строка 448 · function

```
URCSetAssetByPathBehaviour::SetExternalAsset::__anona828e0b80902
```

Лямбда AST · строки 448–450

```
447 Захват лямбды — [InExternalPath]
449 Возвращает FText::FromString(FString("Path Behaviour Set external Asset: ") + *InExternalPath)
```

<a id="sym-894223"></a>

## URCSetAssetByPathBehaviour::SetExternalAsset::__anona828e0b80a02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.cpp, строка 455 · function

```
URCSetAssetByPathBehaviour::SetExternalAsset::__anona828e0b80a02
```

Лямбда AST · строки 455–457

```
454 Захват лямбды — []
456 Возвращает FText::FromString(TEXT("Path Behaviour Set external Asset failed"))
```

<a id="sym-894224"></a>

## URCSetAssetByPathBehaviour::SetTextureAsset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.cpp, строка 461 · function

```
bool URCSetAssetByPathBehaviour::SetTextureAsset(TSharedPtr<FRemoteControlProperty> InRemoteControlPropertyPtr,UTexture * InObject)
```

AST · строки 461–497

```
463 Если (!InObject)
465   Возвращает false
468 Объявляет — FRCObjectReference ObjectRef;
469 Записывает в ObjectRef.Property значение InRemoteControlPropertyPtr->GetProperty()
470 Записывает в ObjectRef.Access значение InRemoteControlPropertyPtr->GetPropertyHandle()->ShouldGenerateTransaction() ? ERCAccess::WRITE_TRANSACTION_ACCESS : ERCAccess::WRITE_ACCESS
471 Записывает в ObjectRef.PropertyPathInfo значение InRemoteControlPropertyPtr->FieldPathInfo.ToString()
473 Перебор — for (UObject* Object : InRemoteControlPropertyPtr->GetBoundObjects())
475   Если (IRemoteControlModule::Get().ResolveObjectProperty(ObjectRef.Access, Object, ObjectRef.PropertyPathInfo, ObjectRef))
478     Объявляет — FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(InRemoteControlPropertyPtr->GetProperty());
479     Если (!ObjectProperty)
481       Возвращает false
484     Объявляет — FProperty* Property = InRemoteControlPropertyPtr->GetProperty();
485     Объявляет — uint8* ValueAddress = Property->ContainerPtrToValuePtr<uint8>(ObjectRef.ContainerAdress);
486     Вызывает ObjectProperty->SetObjectPropertyValue(ValueAddress, InObject)
488     Объявляет — TArray<uint8> Buffer;
489     Объявляет — FMemoryReader Reader(Buffer);
490     Объявляет — FCborStructDeserializerBackend DeserializerBackend(Reader);
492     Вызывает IRemoteControlModule::Get().SetObjectProperties(ObjectRef, DeserializerBackend, ERCPayloadType::Cbor, Buffer)
493     Возвращает true
496 Возвращает false
```

<a id="sym-894225"></a>

## URCSetAssetByPathBehaviour::UpdateTargetEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.cpp, строка 499 · function

```
void URCSetAssetByPathBehaviour::UpdateTargetEntity()
```

AST · строки 499–520

```
501 Объявляет — const URCController* Controller = ControllerWeakPtr.Get();
502 Если (!Controller)
504   Завершает вызов без значения
507 Объявляет — const URemoteControlPreset* PresetPtr = Controller->PresetWeakPtr.Get();
508 Если (!PresetPtr)
510   Завершает вызов без значения
513 Объявляет — TWeakPtr<const FRemoteControlEntity> ExposedEntity = PresetPtr->GetExposedEntity<FRemoteControlEntity>(TargetEntityId);
514 Если (!ExposedEntity.Pin())
516   Завершает вызов без значения
519 Записывает в TargetEntity значение ExposedEntity.Pin()
```

<a id="sym-894226"></a>

## URCSetAssetByPathBehaviour::RefreshPathArray

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.cpp, строка 522 · function

```
void URCSetAssetByPathBehaviour::RefreshPathArray()
```

AST · строки 522–528

```
524 Если (PathStruct.AssetPath.Num() < 1)
526   Вызывает PathStruct.AssetPath.AddDefaulted()
```

<a id="sym-894227"></a>

## URCSetAssetByPathBehaviour::SetTextureFromPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.cpp, строка 530 · function

```
bool URCSetAssetByPathBehaviour::SetTextureFromPath(TSharedPtr<FRemoteControlProperty> RCPropertyToSet,FString & FileName)
```

AST · строки 530–548

```
533 Если (FPaths::FileExists(FileName))
535   Если (UTexture2D* LocalTexturePtr = UKismetRenderingLibrary::ImportFileAsTexture2D(this, FileName))
537     Вызывает SetTextureAsset(RCPropertyToSet, LocalTexturePtr)
538     Возвращает true
543 Объявляет — TSharedRef<class IHttpRequest> HttpRequest = FHttpModule::Get().CreateRequest();
544 Вызывает HttpRequest->OnProcessRequestComplete().BindUObject(this, &URCSetAssetByPathBehaviour::ReadFileHttpHandler, RCPropertyToSet)
545 Вызывает HttpRequest->SetURL(FileName)
546 Вызывает HttpRequest->SetVerb(TEXT("GET"))
547 Возвращает HttpRequest->ProcessRequest()
```

<a id="sym-894228"></a>

## URCSetAssetByPathBehaviour::ReadFileHttpHandler

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.cpp, строка 550 · function

```
void URCSetAssetByPathBehaviour::ReadFileHttpHandler(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,TSharedPtr<FRemoteControlProperty> InRCPropertyToSet)
```

AST · строки 550–567

```
552 Если (!HttpRequest.IsValid())
554   Завершает вызов без значения
557 Если (bSucceeded && HttpResponse.IsValid())
559   Вызывает UE_LOGF(LogTemp, Verbose, "ReadFile request complete, Url=%ls Code=%d", *HttpRequest->GetURL(), HttpResponse->GetResponseCode())
561   Объявляет — const TArray<uint8> ResponseBuffer = HttpResponse->GetContent();
562   Если (UTexture2D* HttpTexture = UKismetRenderingLibrary::ImportBufferAsTexture2D(this, ResponseBuffer))
564     Вызывает SetTextureAsset(InRCPropertyToSet, HttpTexture)
```

<a id="sym-894229"></a>

## URCBehaviourOnValueChangedNode::URCBehaviourOnValueChangedNode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RCBehaviourOnValueChangedNode.cpp, строка 9 · function

```
URCBehaviourOnValueChangedNode::URCBehaviourOnValueChangedNode()
```

AST · строки 9–13

```
11 Записывает в DisplayName значение NSLOCTEXT("Remote Control Behaviour", "Behavior Name - On Value Changed", "On Modify")
12 Записывает в BehaviorDescription значение NSLOCTEXT("Remote Control Behaviour", "Behavior Desc - On Value Changed", "Triggers an event when the associated property is modified")
```

<a id="sym-894230"></a>

## URCBehaviourOnValueChangedNode::Execute_Implementation

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RCBehaviourOnValueChangedNode.cpp, строка 16 · function

```
bool URCBehaviourOnValueChangedNode::Execute_Implementation(URCBehaviour * InBehaviour) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–19

```
18 Возвращает true
```

<a id="sym-894231"></a>

## URCBehaviourOnValueChangedNode::IsSupported_Implementation

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RCBehaviourOnValueChangedNode.cpp, строка 21 · function

```
bool URCBehaviourOnValueChangedNode::IsSupported_Implementation(URCBehaviour * InBehaviour) const
```

AST · строки 21–43

```
23 Объявляет — static TArray<EPropertyBagPropertyType> SupportedPropertyBagTypes = { EPropertyBagPropertyType::Bool, EPropertyBagPropertyType::Byte, EPropertyBagPropertyType::Int32, EPropertyBagPropertyType::Float, EPropertyBagPropertyType::Double, EPropertyBagPropertyType::Name, EPropertyBagPropertyType::String, EPropertyBagPropertyType::Text, EPropertyBagPropertyType::Struct, EPropertyBagPropertyType::Enum };
37 Если (const URCController* RCController = InBehaviour->ControllerWeakPtr.Get())
39   Возвращает SupportedPropertyBagTypes.Contains(RCController->GetValueType())
42 Возвращает false
```

<a id="sym-894232"></a>

## URCBehaviourRangeMapNode::URCBehaviourRangeMapNode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RangeMap/RCBehaviourRangeMapNode.cpp, строка 9 · function

```
URCBehaviourRangeMapNode::URCBehaviourRangeMapNode()
```

AST · строки 9–13

```
11 Записывает в DisplayName значение NSLOCTEXT("Remote Control Behaviour", "Behavior Name - Range Mapping", "Range")
12 Записывает в BehaviorDescription значение NSLOCTEXT("Remote Control Behaviour", "Behavior Desc - Range Mapping", "This Behaviours can take a list of Actions, sort them using normalized values between 0..1, and interpolates numerical values whilst executing non-numerical whose distance are less than 0.05 from a given action.")
```

<a id="sym-894233"></a>

## URCBehaviourRangeMapNode::Execute_Implementation

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RangeMap/RCBehaviourRangeMapNode.cpp, строка 15 · function

```
bool URCBehaviourRangeMapNode::Execute_Implementation(URCBehaviour * InBehaviour) const
```

AST · строки 15–30

```
17 Если (!ensure(InBehaviour))
19   Возвращает false
22 Объявляет — URCRangeMapBehaviour* RangeMapBehaviour = Cast<URCRangeMapBehaviour>(InBehaviour);
23 Если (!RangeMapBehaviour)
25   Возвращает false
28 Вызывает RangeMapBehaviour->Refresh()
29 Возвращает true
```

<a id="sym-894234"></a>

## URCBehaviourRangeMapNode::IsSupported_Implementation

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RangeMap/RCBehaviourRangeMapNode.cpp, строка 32 · function

```
bool URCBehaviourRangeMapNode::IsSupported_Implementation(URCBehaviour * InBehaviour) const
```

AST · строки 32–40

```
34 Объявляет — static TArray<TPair<EPropertyBagPropertyType, UObject*>> SupportedPropertyBagTypes = { { EPropertyBagPropertyType::Float, nullptr}, };
39 Возвращает SupportedPropertyBagTypes.ContainsByPredicate(GetIsSupportedCallback(InBehaviour))
```

<a id="sym-894235"></a>

## URCBehaviourRangeMapNode::GetBehaviourClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RangeMap/RCBehaviourRangeMapNode.cpp, строка 42 · function

```
UClass * URCBehaviourRangeMapNode::GetBehaviourClass() const
```

Возвращает результат URCRangeMapBehaviour::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает URCRangeMapBehaviour::StaticClass()
```

<a id="sym-894236"></a>

## URCBehaviourRangeMapNode::OnPassed_Implementation

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RangeMap/RCBehaviourRangeMapNode.cpp, строка 47 · function

```
void URCBehaviourRangeMapNode::OnPassed_Implementation(URCBehaviour * InBehaviour) const
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-894237"></a>

## URCRangeMapBehaviour::URCRangeMapBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.cpp, строка 31 · function

```
URCRangeMapBehaviour::URCRangeMapBehaviour()
```

AST · строки 31–36

```
33 Записывает в PropertyContainer значение CreateDefaultSubobject<URCVirtualPropertyContainerBase>(FName("VirtualPropertyContainer"))
35 Записывает в bExecuteBehavioursDuringPreChange значение true
```

<a id="sym-894238"></a>

## URCRangeMapBehaviour::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.cpp, строка 38 · function

```
void URCRangeMapBehaviour::Initialize()
```

AST · строки 38–53

```
40 Объявляет — const URCController* RCController = ControllerWeakPtr.Get();
41 Если (!RCController)
43   Завершает вызов без значения
46 Объявляет — const TWeakObjectPtr<URCVirtualPropertyContainerBase> ContainerPtr = PropertyContainer;
48 Вызывает ContainerPtr->AddProperty(UE::RCRangeMapBehaviour::InputMin, URCController::StaticClass(), EPropertyBagPropertyType::Double)
49 Вызывает ContainerPtr->AddProperty(UE::RCRangeMapBehaviour::InputMax, URCController::StaticClass(), EPropertyBagPropertyType::Double)
50 Вызывает ContainerPtr->AddProperty(UE::RCRangeMapBehaviour::Input, URCController::StaticClass(), EPropertyBagPropertyType::Double)
52 Вызывает Super::Initialize()
```

<a id="sym-894239"></a>

## URCRangeMapBehaviour::IsSupportedActionLerpType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.cpp, строка 55 · function

```
bool URCRangeMapBehaviour::IsSupportedActionLerpType(TObjectPtr<URCAction> InAction) const
```

AST · строки 55–74

```
57 Если (TObjectPtr<URCFunctionAction> InFunctionAction = Cast<URCFunctionAction>(InAction))
60   Возвращает false
63 Объявляет — const TObjectPtr<URCPropertyAction> InPropertyAction = Cast<URCPropertyAction>(InAction);
64 Если (!InPropertyAction)
66   Возвращает false
69 Объявляет — const bool bIsNumeric = InPropertyAction->PropertySelfContainer->IsNumericType();
70 Объявляет — const bool bIsVector = InPropertyAction->PropertySelfContainer->IsVectorType();
71 Объявляет — const bool bIsRotator = InPropertyAction->PropertySelfContainer->IsRotatorType();
73 Возвращает bIsNumeric || bIsVector || bIsRotator
```

<a id="sym-894240"></a>

## URCRangeMapBehaviour::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.cpp, строка 76 · function

```
void URCRangeMapBehaviour::Refresh()
```

AST · строки 76–100

```
78 Объявляет — URCController* Controller = ControllerWeakPtr.Get();
79 Если (!Controller)
81   Завершает вызов без значения
84 Если (!PropertyContainer->GetVirtualProperty(UE::RCRangeMapBehaviour::InputMin) || !PropertyContainer->GetVirtualProperty(UE::RCRangeMapBehaviour::InputMax))
86   Завершает вызов без значения
89 Вызывает PropertyContainer->GetVirtualProperty(UE::RCRangeMapBehaviour::InputMin)->GetValueDouble(InputMin)
90 Вызывает PropertyContainer->GetVirtualProperty(UE::RCRangeMapBehaviour::InputMax)->GetValueDouble(InputMax)
92 Вызывает Controller->GetValueFloat(ControllerFloatValue)
95 Если (ControllerFloatValue < InputMin || InputMax < ControllerFloatValue)
97   Записывает в ControllerFloatValue значение FMath::Clamp(ControllerFloatValue, InputMin, InputMax)
98   Вызывает Controller->SetValueFloat(ControllerFloatValue)
```

<a id="sym-894241"></a>

## URCRangeMapBehaviour::GetNearestActionByThreshold

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.cpp, строка 102 · function

```
bool URCRangeMapBehaviour::GetNearestActionByThreshold(TTuple<URCAction *,bool> & OutTuple)
```

AST · строки 102–135

```
105 Объявляет — TMap<double, URCAction*> NonLerpActions = GetNonLerpActions();
107 Объявляет — TArray<double> InputActionArray;
108 Вызывает NonLerpActions.GenerateKeyArray(InputActionArray)
111 Объявляет — const double NormalizedControllerValue = UKismetMathLibrary::NormalizeToRange(ControllerFloatValue, InputMin, InputMax);
114 Цикл — for (int InputIndex = 0; InputIndex < InputActionArray.Num(); InputIndex++)
116   Объявляет — const double InputValue = InputActionArray[InputIndex];
117   Объявляет — const double NormalizedInputValue = UKismetMathLibrary::NormalizeToRange(InputValue, InputMin, InputMax);
118   Объявляет — const double ValueDifference = FMath::Abs(NormalizedInputValue - NormalizedControllerValue);
120   Если (InputActionArray.Num() > 1 && InputIndex > 0)
122     Объявляет — const double PrevNormalizedInputValue = UKismetMathLibrary::NormalizeToRange(InputActionArray[InputIndex-1], InputMin, InputMax);
123     Объявляет — const double PrevValueDifference = FMath::Abs(PrevNormalizedInputValue - NormalizedControllerValue);
126     Если (PrevValueDifference <= ValueDifference)
128       Выходит из ближайшего цикла или switch — break;
131   Записывает в OutTuple значение TTuple<URCAction*, bool>(NonLerpActions[InputValue], ValueDifference <= UE::RCRangeMapBehaviour::Threshold)
134 Возвращает true
```

<a id="sym-894242"></a>

## FRCRangeMapInput::SetInputValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.cpp, строка 137 · function

```
bool FRCRangeMapInput::SetInputValue(double InValue) const
```

AST · строки 137–144

```
139 Если (InputProperty)
141   Возвращает InputProperty->SetValueDouble(InValue)
143 Возвращает false
```

<a id="sym-894243"></a>

## FRCRangeMapInput::GetInputValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.cpp, строка 146 · function

```
bool FRCRangeMapInput::GetInputValue(double & OutValue) const
```

AST · строки 146–154

```
148 Если (InputProperty)
150   Возвращает InputProperty->GetValueDouble(OutValue)
153 Возвращает false
```

<a id="sym-894244"></a>

## URCRangeMapBehaviour::GetValueForAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.cpp, строка 156 · function

```
bool URCRangeMapBehaviour::GetValueForAction(const URCAction * InAction,double & OutValue)
```

AST · строки 156–164

```
158 Если (FRCRangeMapInput* StepData = RangeMapActionContainer.Find(InAction))
160   Возвращает StepData->GetInputValue(OutValue)
163 Возвращает false
```

<a id="sym-894245"></a>

## URCRangeMapBehaviour::NotifyActionValueChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.cpp, строка 166 · function

```
void URCRangeMapBehaviour::NotifyActionValueChanged(URCAction * InChangedAction)
```

AST · строки 166–172

```
168 Если (InChangedAction)
170   Вызывает ExecuteSingleAction(InChangedAction)
```

<a id="sym-894246"></a>

## URCRangeMapBehaviour::ExecuteInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.cpp, строка 174 · function

```
void URCRangeMapBehaviour::ExecuteInternal(const TSet<TObjectPtr<URCAction>> & InActionsToExecute)
```

AST с фрагментами · строки 174–329

```
176 Вызывает Refresh()
177 Объявляет — const URCBehaviourNode* BehaviourNode = GetBehaviourNode();
178 Вызывает check(BehaviourNode)
180 Если (BehaviourNode->GetClass() != URCBehaviourRangeMapNode::StaticClass())
182   Завершает вызов без значения
185 Если (InputMax <= InputMin)
187   Вызывает UE_LOGF(LogRemoteControl, Warning, "Mapping Behaviour Input Max cannot be equal or smaller than the Minimum.")
192 Вызывает BehaviourNode->PreExecute(this)
194 Объявляет — const URCController* RCController = ControllerWeakPtr.Get();
195 Если (!RCController)
197   Вызывает ensureMsgf(false, TEXT("Remote Control Controller is not available/nullptr."))
198   Завершает вызов без значения
201 Вызывает RCController->GetValueFloat(ControllerFloatValue)
202 Записывает в ControllerFloatValue значение FMath::Clamp(ControllerFloatValue, InputMin, InputMax)
204 Объявляет — TTuple<URCAction*, bool> NearestAction;
205 Если (GetNearestActionByThreshold(NearestAction) && NearestAction.Value)
208   Вызывает NearestAction.Key->Execute()
212 Объявляет — TMap<FGuid, TTuple<URCAction*, URCAction*>> LerpActions;
213 Объявляет — TSet<TObjectPtr<URCAction>> RangeMapActionToExecute;
216 Если (InActionsToExecute.Num() == 1)
219   Объявляет — const TObjectPtr<URCAction> ActionToExecute = InActionsToExecute.Array()[0];
222   Перебор — for (const TObjectPtr<URCAction>& Action : ActionContainer->GetActions())
224     Если (Action->ExposedFieldId == ActionToExecute->ExposedFieldId)
226       Вызывает RangeMapActionToExecute.Add(Action)
230 Иначе
232   Записывает в RangeMapActionToExecute значение InActionsToExecute
235 Если (!GetRangeValuePairsForLerp(LerpActions, RangeMapActionToExecute))
237   Завершает вызов без значения
240 Перебор — for (const TTuple<FGuid, TTuple<URCAction*, URCAction*>>& LerpAction : LerpActions)
242   Объявляет — URemoteControlPreset* Preset = RCController->PresetWeakPtr.Get();
243   Если (!Preset)
245     Вызывает ensureMsgf(false, TEXT("Preset is invalid or unavailable."))
246     Завершает вызов без значения
248   Объявляет — FGuid CurrentFieldId = LerpAction.Key;
251   Объявляет — const URCAction* MinActionOfPair = LerpAction.Value.Key;
252   Объявляет — const URCAction* MaxActionOfPair = LerpAction.Value.Value;
254   Если (!MinActionOfPair || !MaxActionOfPair)
256     Завершает вызов без значения
259   Объявляет — const FRCRangeMapInput* MinRangeMapInput = RangeMapActionContainer.Find(MinActionOfPair);
260   Объявляет — const FRCRangeMapInput* MaxRangeMapInput = RangeMapActionContainer.Find(MaxActionOfPair);
262   Если (!(MinRangeMapInput && MaxRangeMapInput))
264     Вызывает ensureMsgf(false, TEXT("%s is an invalid pointer."), MinRangeMapInput ? TEXT("MaxRangeMapInput") : TEXT("MinRangeMapInput"))
265     Завершает вызов без значения
268   Объявляет — double MinRangeValue, MaxRangeValue;
269   Объявляет — bool bRes1 = MinRangeMapInput->GetInputValue(MinRangeValue);
270   Объявляет — bool bRes2 = MaxRangeMapInput->GetInputValue(MaxRangeValue);
271   Если (!(bRes1 && bRes2))
273     Переходит к следующей итерации — continue;
277   Объявляет — const double MappedMinInput = UKismetMathLibrary::Lerp(InputMin, InputMax, UKismetMathLibrary::NormalizeToRange(MinRangeValue, InputMin, InputMax));
278   Объявляет — const double MappedMaxInput = UKismetMathLibrary::Lerp(InputMin, InputMax, UKismetMathLibrary::NormalizeToRange(MaxRangeValue, InputMin, InputMax));
281   Объявляет — double CustomNormalizedInputValue = UKismetMathLibrary::NormalizeToRange(ControllerFloatValue, MappedMinInput, MappedMaxInput);
284   Выбор ветви — switch(MinRangeMapInput->PropertyValue->GetValueType())
286     Ветка EPropertyBagPropertyType::Double
288       Объявляет — double MinRangeDouble;
289       Объявляет — double MaxRangeDouble;
291       Вызывает MinRangeMapInput->PropertyValue->GetValueDouble(MinRangeDouble)
292       Вызывает MaxRangeMapInput->PropertyValue->GetValueDouble(MaxRangeDouble)
294       Объявляет — const double ResultDouble = UKismetMathLibrary::Lerp(MinRangeDouble, MaxRangeDouble, CustomNormalizedInputValue);
295       Если (const TSharedPtr<FRemoteControlProperty> RCProperty = Preset->GetExposedEntity<FRemoteControlProperty>(CurrentFieldId).Pin())
297         Вызывает RCProperty->GetPropertyHandle()->SetValue(ResultDouble)
300       Выходит из ближайшего цикла или switch — break;
302     Ветка EPropertyBagPropertyType::Float
304       Объявляет — float MinRangeFloat;
305       Объявляет — float MaxRangeFloat;
307       Вызывает MinRangeMapInput->PropertyValue->GetValueFloat(MinRangeFloat)
308       Вызывает MaxRangeMapInput->PropertyValue->GetValueFloat(MaxRangeFloat)
310       Объявляет — const float ResultFloat = UKismetMathLibrary::Lerp(MinRangeFloat, MaxRangeFloat, CustomNormalizedInputValue);
311       Если (const TSharedPtr<FRemoteControlProperty> RCProperty = Preset->GetExposedEntity<FRemoteControlProperty>(CurrentFieldId).Pin())
313         Вызывает RCProperty->GetPropertyHandle()->SetValue(ResultFloat)
316       Выходит из ближайшего цикла или switch — break;
318     Ветка EPropertyBagPropertyType::Struct
320       Вызывает ApplyLerpOnStruct(MinRangeMapInput, MaxRangeMapInput, CustomNormalizedInputValue, CurrentFieldId)
322       Выходит из ближайшего цикла или switch — break;
324     Ветка default
326       Вызывает ensureMsgf(false, TEXT("Unsupported Lerp Type."))
```

<a id="sym-894247"></a>

## URCRangeMapBehaviour::GetLerpActions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.cpp, строка 331 · function

```
void URCRangeMapBehaviour::GetLerpActions(TMap<FGuid,TArray<URCAction * >> & OutNumericActionsByField,const TSet<TObjectPtr<URCAction>> & InActionsToExecute)
```

AST · строки 331–364

```
333 Перебор — for (URCAction* Action : InActionsToExecute)
335   Объявляет — TArray<URCAction*>& LerpActionArray = OutNumericActionsByField.FindOrAdd(Action->ExposedFieldId);
338   Если (IsSupportedActionLerpType(Action))
341     Вызывает LerpActionArray.Add(Action)
346 Перебор — for (TTuple<FGuid, TArray<URCAction*>>& NumericActionTuple : OutNumericActionsByField)
348   Объявляет — TArray<URCAction*>& ArrayToSort = NumericActionTuple.Value;
350   Вызывает Algo::Sort(ArrayToSort, [this](const URCAction* ActionA, const URCAction* ActionB) { double A, B; bool bRes1 = GetValueForAction(ActionA, A); bool bRes2 = GetValueForAction(ActionB, B); if (bRes1 && bRes2) { return A < B; } return false; })
```

<a id="sym-894248"></a>

## URCRangeMapBehaviour::GetLerpActions::__anon9485790d0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.cpp, строка 351 · function

```
URCRangeMapBehaviour::GetLerpActions::__anon9485790d0102(const URCAction* ActionA, const URCAction* ActionB)
```

Лямбда AST · строки 351–362

```
350 Захват лямбды — [this]
352 Объявляет — double A, B;
353 Объявляет — bool bRes1 = GetValueForAction(ActionA, A);
354 Объявляет — bool bRes2 = GetValueForAction(ActionB, B);
356 Если (bRes1 && bRes2)
358   Возвращает A < B
361 Возвращает false
```

<a id="sym-894249"></a>

## URCRangeMapBehaviour::DuplicateAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.cpp, строка 366 · function

```
URCAction * URCRangeMapBehaviour::DuplicateAction(URCAction * InAction,URCBehaviour * InBehaviour)
```

AST · строки 366–398

```
368 Объявляет — URCRangeMapBehaviour* InBehaviourRangeMap = Cast< URCRangeMapBehaviour>(InBehaviour);
369 Если (!ensureMsgf(InBehaviourRangeMap, TEXT("Expected Behaviour of the same type (Range Map) For CopyAction operation!")))
371   Возвращает nullptr
374 Объявляет — URCAction* NewAction = Super::DuplicateAction(InAction, InBehaviour);
375 Если (ensure(NewAction))
378   Если (const FRCRangeMapInput* RangeMapInputData = RangeMapActionContainer.Find(InAction))
380     Объявляет — URCVirtualPropertySelfContainer* ActionValueProperty = nullptr;
381     Если (const URCPropertyAction* PropertyAction = Cast<URCPropertyAction>(NewAction))
383       Записывает в ActionValueProperty значение PropertyAction->PropertySelfContainer
386     Объявляет — URCVirtualPropertySelfContainer* ActionInputProperty = NewObject<URCVirtualPropertySelfContainer>(InBehaviour);
387     Вызывает ActionInputProperty->DuplicatePropertyWithCopy(RangeMapInputData->InputProperty)
389     Если (ensureAlways(ActionValueProperty))
391       Объявляет — const FRCRangeMapInput NewData(ActionInputProperty, ActionValueProperty);
392       Вызывает InBehaviourRangeMap->RangeMapActionContainer.Add(NewAction, NewData)
397 Возвращает NewAction
```

<a id="sym-894250"></a>

## URCRangeMapBehaviour::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.cpp, строка 400 · function

```
URCAction * URCRangeMapBehaviour::AddAction(const TSharedRef<const FRemoteControlField> InRemoteControlField)
```

AST · строки 400–407

```
404 Объявляет — const TRCActionUniquenessTest PassthroughUniquenessTest = [](const TSet<TObjectPtr<URCAction>>& Actions) { return true; };
406 Возвращает ActionContainer->AddAction(PassthroughUniquenessTest, InRemoteControlField)
```

<a id="sym-894251"></a>

## URCRangeMapBehaviour::AddAction::__anon9485790d0202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.cpp, строка 404 · function

```
URCRangeMapBehaviour::AddAction::__anon9485790d0202(const TSet<TObjectPtr<URCAction>>& Actions)
```

Лямбда AST · строки 404–404

```
404 Захват лямбды — []
404 Возвращает true
```

<a id="sym-894252"></a>

## URCRangeMapBehaviour::OnActionAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.cpp, строка 409 · function

```
void URCRangeMapBehaviour::OnActionAdded(URCAction * Action,URCVirtualPropertySelfContainer * InPropertyValue)
```

AST · строки 409–418

```
412 Объявляет — URCVirtualPropertySelfContainer* InputProperty = NewObject<URCVirtualPropertySelfContainer>(this);
413 Вызывает InputProperty->AddProperty(UE::RCRangeMapBehaviour::Input, EPropertyBagPropertyType::Double)
415 Объявляет — FRCRangeMapInput RangeMapInput = FRCRangeMapInput(InputProperty, InPropertyValue);
417 Вызывает RangeMapActionContainer.Add(Action, MoveTemp(RangeMapInput))
```

<a id="sym-894253"></a>

## URCRangeMapBehaviour::GetRangeValuePairsForLerp

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.cpp, строка 420 · function

```
bool URCRangeMapBehaviour::GetRangeValuePairsForLerp(TMap<FGuid,TTuple<URCAction *,URCAction * >> & OutPairs,const TSet<TObjectPtr<URCAction>> & InActionsToExecute)
```

AST · строки 420–492

```
422 Объявляет — const double NormalizedControllerValue = UKismetMathLibrary::NormalizeToRange(ControllerFloatValue, InputMin, InputMax);
424 Объявляет — TMap<FGuid, TArray<URCAction*>> LerpActionMap;
425 Вызывает GetLerpActions(LerpActionMap, InActionsToExecute)
427 Перебор — for (TTuple<FGuid, TArray<URCAction*>>& NumericActionTuple : LerpActionMap)
429   Если (NumericActionTuple.Value.Num() < 2)
432     Переходит к следующей итерации — continue;
436   Объявляет — FRCRangeMapInput* MaxRangeMap = nullptr;
437   Объявляет — FRCRangeMapInput* MinRangeMap = nullptr;
438   Объявляет — URCAction* MaxAction = nullptr;
439   Объявляет — URCAction* MinAction = nullptr;
441   Перебор — for (URCAction* CurrentAction : NumericActionTuple.Value)
443     Объявляет — FRCRangeMapInput* RangeMap = RangeMapActionContainer.Find(CurrentAction);
444     Если (!RangeMap)
447       Переходит к следующей итерации — continue;
450     Объявляет — double Value;
451     Объявляет — bool bRes = RangeMap->GetInputValue(Value);
452     Если (!bRes)
454       Переходит к следующей итерации — continue;
457     Объявляет — const double NormalizedValue = UKismetMathLibrary::NormalizeToRange(Value, InputMin, InputMax);
460     Если (NormalizedValue <= NormalizedControllerValue && NumericActionTuple.Value.Last() != CurrentAction)
462       Записывает в MinAction значение CurrentAction
463       Записывает в MinRangeMap значение RangeMap
465       Переходит к следующей итерации — continue;
468     Если (NormalizedControllerValue <= NormalizedValue)
470       Записывает в MaxAction значение CurrentAction
471       Записывает в MaxRangeMap значение RangeMap
473       Если (MinRangeMap)
475         Выходит из ближайшего цикла или switch — break;
478       Переходит к следующей итерации — continue;
482     Если (!MinRangeMap || !MaxRangeMap)
484       Возвращает false
488   Вызывает OutPairs.Add(NumericActionTuple.Key, TTuple<URCAction*, URCAction*>(MinAction, MaxAction))
491 Возвращает true
```

<a id="sym-894254"></a>

## URCRangeMapBehaviour::GetNonLerpActions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.cpp, строка 494 · function

```
TMap<double,URCAction * > URCRangeMapBehaviour::GetNonLerpActions()
```

AST · строки 494–514

```
496 Объявляет — TMap<double, URCAction*> ActionMap;
498 Перебор — for (URCAction* Action : ActionContainer->GetActions())
500   Если (!IsSupportedActionLerpType(Action))
502     Если (const FRCRangeMapInput* RangeMapInput = RangeMapActionContainer.Find(Action))
504       Объявляет — double InputValue;
505       Если (RangeMapInput->GetInputValue(InputValue))
507         Вызывает ActionMap.Add(InputValue, Action)
513 Возвращает ActionMap
```

<a id="sym-894255"></a>

## URCRangeMapBehaviour::CanHaveActionForField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.cpp, строка 516 · function

```
bool URCRangeMapBehaviour::CanHaveActionForField(const TSharedPtr<FRemoteControlField> InRemoteControlField) const
```

AST · строки 516–531

```
518 Если (InRemoteControlField->FieldType == EExposedFieldType::Property)
520   Если (const TSharedPtr<FRemoteControlProperty>& RCProperty = StaticCastSharedPtr<FRemoteControlProperty>(InRemoteControlField))
522     Если (const FProperty* Property = RCProperty->GetProperty())
524       Объявляет — const FPropertyBagPropertyDesc PropertyBagDesc = FPropertyBagPropertyDesc(Property->GetFName(), Property);
525       Возвращает RCProperty->IsEditable() && PropertyBagDesc.ValueType != EPropertyBagPropertyType::None
530 Возвращает false
```

<a id="sym-894256"></a>

## URCRangeMapBehaviour::ApplyLerpOnStruct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.cpp, строка 533 · function

```
void URCRangeMapBehaviour::ApplyLerpOnStruct(const FRCRangeMapInput * MinRangeInput,const FRCRangeMapInput * MaxRangeInput,const double & InputAlpha,const FGuid & FieldId)
```

AST · строки 533–579

```
535 Объявляет — const URCController* RCController = ControllerWeakPtr.Get();
536 Если (!RCController)
538   Вызывает ensureMsgf(false, TEXT("Remote Controller is invalid or unavailable."))
539   Завершает вызов без значения
542 Объявляет — URemoteControlPreset* Preset = RCController->PresetWeakPtr.Get();
543 Если (!Preset)
545   Вызывает ensureMsgf(false, TEXT("Preset is invalid or unavailable."))
546   Завершает вызов без значения
550 Если (MinRangeInput->PropertyValue->IsVectorType())
552   Объявляет — FVector MinRangeVector;
553   Объявляет — FVector MaxRangeVector;
555   Вызывает MinRangeInput->PropertyValue->GetValueVector(MinRangeVector)
556   Вызывает MaxRangeInput->PropertyValue->GetValueVector(MaxRangeVector)
558   Объявляет — const FVector ResultVector = UKismetMathLibrary::VLerp(MinRangeVector, MaxRangeVector, InputAlpha);
559   Если (const TSharedPtr<FRemoteControlProperty> RCProperty = Preset->GetExposedEntity<FRemoteControlProperty>(FieldId).Pin())
561     Вызывает RCProperty->GetPropertyHandle()->SetValue(ResultVector)
565 Если (MinRangeInput->PropertyValue->IsRotatorType())
567   Объявляет — FRotator MinRangeRotator;
568   Объявляет — FRotator MaxRangeRotator;
570   Вызывает MinRangeInput->PropertyValue->GetValueRotator(MinRangeRotator)
571   Вызывает MaxRangeInput->PropertyValue->GetValueRotator(MaxRangeRotator)
573   Объявляет — const FRotator ResultVector = UKismetMathLibrary::RLerp(MinRangeRotator, MaxRangeRotator, InputAlpha, true);
574   Если (const TSharedPtr<FRemoteControlProperty> RCProperty = Preset->GetExposedEntity<FRemoteControlProperty>(FieldId).Pin())
576     Вызывает RCProperty->GetPropertyHandle()->SetValue(ResultVector)
```

<a id="sym-894257"></a>

## URCRangeMapBehaviour::IsActionUnique

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.cpp, строка 581 · function

```
bool URCRangeMapBehaviour::IsActionUnique(const TSharedRef<const FRemoteControlField> InRemoteControlField,const double & InValue,const TSet<TObjectPtr<URCAction>> & InActions)
```

AST · строки 581–604

```
583 Объявляет — const FGuid FieldId = InRemoteControlField->GetId();
585 Перебор — for (const URCAction* Action : InActions)
588   Если (const FRCRangeMapInput* RangeMapInput = this->RangeMapActionContainer.Find(Action))
591     Объявляет — double ActionStepValue;
592     Если (RangeMapInput->GetInputValue(ActionStepValue))
595       Если (Action->ExposedFieldId == FieldId && FMath::IsNearlyEqual(ActionStepValue, InValue))
597         Возвращает false
603 Возвращает true
```

<a id="sym-894258"></a>

## URCBehaviour::URCBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviour.cpp, строка 15 · function

```
URCBehaviour::URCBehaviour()
```

AST · строки 15–18

```
17 Записывает в ActionContainer значение CreateDefaultSubobject<URCActionContainer>(FName("ActionContainer"))
```

<a id="sym-894259"></a>

## URCBehaviour::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviour.cpp, строка 20 · function

```
void URCBehaviour::Execute()
```

AST · строки 20–23

```
22 Вызывает ExecuteInternal(ActionContainer->GetActions())
```

<a id="sym-894260"></a>

## URCBehaviour::ExecuteSingleAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviour.cpp, строка 25 · function

```
void URCBehaviour::ExecuteSingleAction(URCAction * InAction)
```

AST · строки 25–31

```
27 Если (InAction)
29   Вызывает ExecuteInternal({ InAction })
```

<a id="sym-894261"></a>

## URCBehaviour::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviour.cpp, строка 33 · function

```
URCAction * URCBehaviour::AddAction()
```

AST · строки 33–40

```
35 Ветка препроцессора — #if WITH_EDITOR
36   Вызывает ActionContainer->Modify()
39 Возвращает ActionContainer->AddAction()
```

<a id="sym-894262"></a>

## URCBehaviour::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviour.cpp, строка 42 · function

```
URCAction * URCBehaviour::AddAction(FName InFieldId)
```

AST · строки 42–49

```
44 Ветка препроцессора — #if WITH_EDITOR
45   Вызывает ActionContainer->Modify()
48 Возвращает ActionContainer->AddAction(InFieldId)
```

<a id="sym-894263"></a>

## URCBehaviour::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviour.cpp, строка 51 · function

```
URCAction * URCBehaviour::AddAction(const TSharedRef<const FRemoteControlField> InRemoteControlField)
```

AST · строки 51–58

```
53 Ветка препроцессора — #if WITH_EDITOR
54   Вызывает ActionContainer->Modify()
57 Возвращает ActionContainer->AddAction(InRemoteControlField)
```

<a id="sym-894264"></a>

## URCBehaviour::DuplicateAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviour.cpp, строка 60 · function

```
URCAction * URCBehaviour::DuplicateAction(URCAction * InAction,URCBehaviour * InBehaviour)
```

AST · строки 60–71

```
62 Объявляет — URCAction* NewAction = DuplicateObject<URCAction>(InAction, InBehaviour->ActionContainer);
63 Если (ensure(NewAction))
65   Вызывает InBehaviour->ActionContainer->AddAction(NewAction)
67   Возвращает NewAction
70 Возвращает nullptr
```

<a id="sym-894265"></a>

## URCBehaviour::GetNumActions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviour.cpp, строка 73 · function

```
int32 URCBehaviour::GetNumActions() const
```

AST · строки 73–76

```
75 Возвращает ActionContainer->GetActions().Num()
```

<a id="sym-894266"></a>

## URCBehaviour::HasAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviour.cpp, строка 78 · function

```
bool URCBehaviour::HasAction(const URCAction * InAction) const
```

AST · строки 78–81

```
80 Возвращает InAction && ActionContainer->GetActions().Contains(InAction)
```

<a id="sym-894267"></a>

## URCBehaviour::CanHaveActionForField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviour.cpp, строка 83 · function

```
bool URCBehaviour::CanHaveActionForField(const TSharedPtr<FRemoteControlField> InRemoteControlField) const
```

AST · строки 83–103

```
85 Если (ActionContainer->FindActionByFieldId(InRemoteControlField->GetId()))
87   Возвращает false
90 Если (InRemoteControlField->FieldType == EExposedFieldType::Property)
92   Если (const TSharedPtr<FRemoteControlProperty>& RCProperty = StaticCastSharedPtr<FRemoteControlProperty>(InRemoteControlField))
94     Если (const FProperty* Property = RCProperty->GetProperty())
96       Объявляет — const FPropertyBagPropertyDesc PropertyBagDesc = FPropertyBagPropertyDesc(Property->GetFName(), Property);
97       Возвращает RCProperty->IsEditable() && PropertyBagDesc.ValueType != EPropertyBagPropertyType::None
102 Возвращает true
```

<a id="sym-894268"></a>

## URCBehaviour::GetOverrideBehaviourBlueprintClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviour.cpp, строка 105 · function

```
UClass * URCBehaviour::GetOverrideBehaviourBlueprintClass() const
```

AST · строки 105–121

```
108 Если (!OverrideBehaviourBlueprintClassPath.IsValid() || !ensure(OverrideBehaviourBlueprintClassPath.IsAsset()))
110   Возвращает nullptr
114 Если (UClass* ResolveClass = OverrideBehaviourBlueprintClassPath.ResolveClass())
116   Возвращает ResolveClass
120 Возвращает OverrideBehaviourBlueprintClassPath.TryLoadClass<URCBehaviourNode>()
```

<a id="sym-894269"></a>

## URCBehaviour::GetBlueprint

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviour.cpp, строка 124 · function

```
UBlueprint * URCBehaviour::GetBlueprint() const
```

AST · строки 124–128

```
126 Объявляет — UClass* OverrideBehaviourBlueprintClass = GetOverrideBehaviourBlueprintClass();
127 Возвращает OverrideBehaviourBlueprintClass ? Cast<UBlueprint>(OverrideBehaviourBlueprintClass->ClassGeneratedBy) : nullptr
```

<a id="sym-894270"></a>

## URCBehaviour::SetOverrideBehaviourBlueprintClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviour.cpp, строка 131 · function

```
void URCBehaviour::SetOverrideBehaviourBlueprintClass(UBlueprint * InBlueprint)
```

AST · строки 131–137

```
133 Если (InBlueprint)
135   Записывает в OverrideBehaviourBlueprintClassPath значение InBlueprint->GeneratedClass.Get()
```

<a id="sym-894271"></a>

## URCBehaviour::GetBehaviourNode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviour.cpp, строка 139 · function

```
URCBehaviourNode * URCBehaviour::GetBehaviourNode()
```

AST · строки 139–150

```
141 Объявляет — UClass* OverrideBehaviourBlueprintClass = GetOverrideBehaviourBlueprintClass();
142 Объявляет — UClass* FinalBehaviourNodeClass = OverrideBehaviourBlueprintClass ? OverrideBehaviourBlueprintClass : BehaviourNodeClass.Get();
144 Если (!CachedBehaviourNode || CachedBehaviourNode->GetClass() != FinalBehaviourNodeClass)
146   Записывает в CachedBehaviourNode значение NewObject<URCBehaviourNode>(this, FinalBehaviourNodeClass)
149 Возвращает CachedBehaviourNode
```

<a id="sym-894272"></a>

## URCBehaviour::UpdateEntityUsage

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviour.cpp, строка 152 · function

```
void URCBehaviour::UpdateEntityUsage(const URCController * InController,TMap<FGuid,TSet<UObject * >> & InEntityToBehavior) const
```

AST · строки 152–165

```
154 Объявляет — URCController* Controller = ControllerWeakPtr.Get();
156 Если (!Controller || Controller != InController || !Controller->HasBehavior(this))
158   Завершает вызов без значения
161 Если (ActionContainer)
163   Вызывает ActionContainer->UpdateEntityUsage(this, InEntityToBehavior)
```

<a id="sym-894273"></a>

## URCBehaviour::ExecuteInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviour.cpp, строка 167 · function

```
void URCBehaviour::ExecuteInternal(const TSet<TObjectPtr<URCAction>> & InActionsToExecute)
```

AST · строки 167–182

```
169 Объявляет — const URCBehaviourNode* BehaviourNode = GetBehaviourNode();
172 Вызывает BehaviourNode->PreExecute(this)
174 Если (BehaviourNode->Execute(this))
176   Перебор — for (const TObjectPtr<URCAction>& Action : InActionsToExecute)
178     Вызывает Action->Execute()
180   Вызывает BehaviourNode->OnPassed(this)
```

<a id="sym-894274"></a>

## URCBehaviour::GetDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviour.cpp, строка 185 · function

```
const FText & URCBehaviour::GetDisplayName()
```

Границы Ctags · строки 185–193

```
187 Если (!ensure(BehaviourNodeClass))
189   Возвращает FText::GetEmpty()
192 Возвращает GetDefault<URCBehaviourNode>(BehaviourNodeClass)->DisplayName
```

<a id="sym-894275"></a>

## URCBehaviour::GetBehaviorDescription

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviour.cpp, строка 195 · function

```
const FText & URCBehaviour::GetBehaviorDescription()
```

Границы Ctags · строки 195–203

```
197 Если (!ensure(BehaviourNodeClass))
199   Возвращает FText::GetEmpty()
202 Возвращает GetDefault<URCBehaviourNode>(BehaviourNodeClass)->BehaviorDescription
```

<a id="sym-894276"></a>

## URCBehaviour::UpdateEntityIds

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviour.cpp, строка 206 · function

```
void URCBehaviour::UpdateEntityIds(const TMap<FGuid,FGuid> & InEntityIdMap)
```

AST · строки 206–215

```
208 Если (ActionContainer)
210   Вызывает ActionContainer->ForEachAction([&InEntityIdMap](URCAction* InAction) { InAction->UpdateEntityIds(InEntityIdMap); }, /*bInRecursive*/ true)
```

<a id="sym-894277"></a>

## URCBehaviour::UpdateEntityIds::__anon59acc0420102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviour.cpp, строка 211 · function

```
URCBehaviour::UpdateEntityIds::__anon59acc0420102(URCAction* InAction)
```

Лямбда AST · строки 211–213

```
210 Захват лямбды — [&InEntityIdMap]
212 Вызывает InAction->UpdateEntityIds(InEntityIdMap)
```

<a id="sym-894278"></a>

## URCBehaviourBlueprintNode::Execute_Implementation

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviourBlueprintNode.cpp, строка 5 · function

```
bool URCBehaviourBlueprintNode::Execute_Implementation(URCBehaviour * InBehaviour) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5–8

```
7 Возвращает false
```

<a id="sym-894279"></a>

## URCBehaviourBlueprintNode::PreExecute_Implementation

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviourBlueprintNode.cpp, строка 10 · function

```
void URCBehaviourBlueprintNode::PreExecute_Implementation(URCBehaviour * InBehaviour) const
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-894280"></a>

## URCBehaviourBlueprintNode::IsSupported_Implementation

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviourBlueprintNode.cpp, строка 14 · function

```
bool URCBehaviourBlueprintNode::IsSupported_Implementation(URCBehaviour * InBehaviour) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 14–17

```
16 Возвращает false
```

<a id="sym-894281"></a>

## URCBehaviourBlueprintNode::OnPassed_Implementation

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviourBlueprintNode.cpp, строка 19 · function

```
void URCBehaviourBlueprintNode::OnPassed_Implementation(URCBehaviour * InBehaviour) const
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-894282"></a>

## URCBehaviourNode::PreExecute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviourNode.cpp, строка 8 · function

```
void URCBehaviourNode::PreExecute(URCBehaviour * InBehaviour) const
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-894283"></a>

## URCBehaviourNode::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviourNode.cpp, строка 12 · function

```
bool URCBehaviourNode::Execute(URCBehaviour * InBehaviour) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 12–15

```
14 Возвращает false
```

<a id="sym-894284"></a>

## URCBehaviourNode::IsSupported

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviourNode.cpp, строка 17 · function

```
bool URCBehaviourNode::IsSupported(URCBehaviour * InBehaviour) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–20

```
19 Возвращает false
```

<a id="sym-894285"></a>

## URCBehaviourNode::OnPassed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviourNode.cpp, строка 22 · function

```
void URCBehaviourNode::OnPassed(URCBehaviour * InBehaviour) const
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-894286"></a>

## URCBehaviourNode::GetBehaviourClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviourNode.cpp, строка 26 · function

```
UClass * URCBehaviourNode::GetBehaviourClass() const
```

Возвращает результат URCBehaviour::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает URCBehaviour::StaticClass()
```

<a id="sym-894287"></a>

## URCBehaviourNode::GetIsSupportedCallback

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviourNode.cpp, строка 31 · function

```
TFunction<bool (const TPair<EPropertyBagPropertyType,UObject * >)> URCBehaviourNode::GetIsSupportedCallback(URCBehaviour * InBehaviour)
```

AST · строки 31–49

```
33 Возвращает [InBehaviour](const TPair<EPropertyBagPropertyType, UObject*> InPair) { if (const URCController* RCController = InBehaviour->ControllerWeakPtr.Get()) { EPropertyBagPropertyType ValueType = RCController->GetValueType(); if (ValueType == EPropertyBagPropertyType::Enum && InPair.Key == EPropertyBagPropertyType::Enum) { return true; } return ValueType == InPair.Key && RCController->GetValueTypeObjectWeakPtr() == InPair.Value; } return false; }
```

<a id="sym-894288"></a>

## URCBehaviourNode::GetIsSupportedCallback::__anonee027ec80102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Behaviour/RCBehaviourNode.cpp, строка 34 · function

```
URCBehaviourNode::GetIsSupportedCallback::__anonee027ec80102(const TPair<EPropertyBagPropertyType, UObject*> InPair)
```

Лямбда AST · строки 34–48

```
33 Захват лямбды — [InBehaviour]
35 Если (const URCController* RCController = InBehaviour->ControllerWeakPtr.Get())
37   Объявляет — EPropertyBagPropertyType ValueType = RCController->GetValueType();
39   Если (ValueType == EPropertyBagPropertyType::Enum && InPair.Key == EPropertyBagPropertyType::Enum)
41     Возвращает true
44   Возвращает ValueType == InPair.Key && RCController->GetValueTypeObjectWeakPtr() == InPair.Value
47 Возвращает false
```

<a id="sym-894289"></a>

## URCController::UpdateEntityIds

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCController.cpp, строка 13 · function

```
void URCController::UpdateEntityIds(const TMap<FGuid,FGuid> & InEntityIdMap)
```

AST · строки 13–24

```
15 Перебор — for (URCBehaviour* Behaviour : Behaviors)
17   Если (Behaviour)
19     Вызывает Behaviour->UpdateEntityIds(InEntityIdMap)
23 Вызывает Super::UpdateEntityIds(InEntityIdMap)
```

<a id="sym-894290"></a>

## URCController::PostEditUndo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCController.cpp, строка 27 · function

```
void URCController::PostEditUndo()
```

AST · строки 27–32

```
29 Вызывает Super::PostEditUndo()
31 Вызывает OnBehaviourListModified.Broadcast()
```

<a id="sym-894291"></a>

## URCController::AddBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCController.cpp, строка 35 · function

```
URCBehaviour * URCController::AddBehaviour(TSubclassOf<URCBehaviourNode> InBehaviourNodeClass)
```

AST · строки 35–49

```
37 Объявляет — URCBehaviour* NewBehaviour = CreateBehaviour(InBehaviourNodeClass);
38 Если (!ensure(NewBehaviour))
40   Возвращает nullptr
44 Вызывает NewBehaviour->Initialize()
46 Вызывает Behaviors.Add(NewBehaviour)
48 Возвращает NewBehaviour
```

<a id="sym-894292"></a>

## URCController::CreateBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCController.cpp, строка 51 · function

```
URCBehaviour * URCController::CreateBehaviour(TSubclassOf<URCBehaviourNode> InBehaviourNodeClass)
```

AST · строки 51–67

```
53 Объявляет — const URCBehaviourNode* DefaultBehaviourNode = Cast<URCBehaviourNode>(InBehaviourNodeClass->GetDefaultObject());
55 Объявляет — URCBehaviour* NewBehaviour = NewObject<URCBehaviour>(this, DefaultBehaviourNode->GetBehaviourClass(), NAME_None, RF_Transactional);
56 Записывает в NewBehaviour->BehaviourNodeClass значение InBehaviourNodeClass
57 Записывает в NewBehaviour->Id значение FGuid::NewGuid()
58 Записывает в NewBehaviour->ActionContainer->PresetWeakPtr значение PresetWeakPtr
59 Записывает в NewBehaviour->ControllerWeakPtr значение this
61 Если (!DefaultBehaviourNode->IsSupported(NewBehaviour))
63   Возвращает nullptr
66 Возвращает NewBehaviour
```

<a id="sym-894293"></a>

## URCController::CreateBehaviourWithoutCheck

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCController.cpp, строка 69 · function

```
URCBehaviour * URCController::CreateBehaviourWithoutCheck(TSubclassOf<URCBehaviourNode> InBehaviourNodeClass)
```

AST · строки 69–80

```
71 Объявляет — const URCBehaviourNode* DefaultBehaviourNode = Cast<URCBehaviourNode>(InBehaviourNodeClass->GetDefaultObject());
73 Объявляет — URCBehaviour* NewBehaviour = NewObject<URCBehaviour>(this, DefaultBehaviourNode->GetBehaviourClass(), NAME_None, RF_Transactional);
74 Записывает в NewBehaviour->BehaviourNodeClass значение InBehaviourNodeClass
75 Записывает в NewBehaviour->Id значение FGuid::NewGuid()
76 Записывает в NewBehaviour->ActionContainer->PresetWeakPtr значение PresetWeakPtr
77 Записывает в NewBehaviour->ControllerWeakPtr значение this
79 Возвращает NewBehaviour
```

<a id="sym-894294"></a>

## URCController::RemoveBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCController.cpp, строка 82 · function

```
int32 URCController::RemoveBehaviour(URCBehaviour * InBehaviour)
```

Возвращает результат Behaviors.Remove с аргументами InBehaviour. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает Behaviors.Remove(InBehaviour)
```

<a id="sym-894295"></a>

## URCController::RemoveBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCController.cpp, строка 87 · function

```
int32 URCController::RemoveBehaviour(const FGuid InBehaviourId)
```

AST · строки 87–102

```
89 Объявляет — int32 RemovedCount = 0;
91 Цикл — for (TArray<TObjectPtr<URCBehaviour>>::TIterator BehaviourIt(Behaviors); BehaviourIt; ++BehaviourIt)
93   Объявляет — const URCBehaviour* Behaviour = *BehaviourIt;
94   Если (Behaviour && Behaviour->Id == InBehaviourId)
96     Вызывает BehaviourIt.RemoveCurrent()
97     Операция — RemovedCount++
101 Возвращает RemovedCount
```

<a id="sym-894296"></a>

## URCController::HasBehavior

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCController.cpp, строка 104 · function

```
bool URCController::HasBehavior(const URCBehaviour * InBehavior) const
```

AST · строки 104–107

```
106 Возвращает InBehavior && Behaviors.Contains(InBehavior)
```

<a id="sym-894297"></a>

## URCController::EmptyBehaviours

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCController.cpp, строка 109 · function

```
void URCController::EmptyBehaviours()
```

Передаёт управление Behaviors.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает Behaviors.Empty()
```

<a id="sym-894298"></a>

## URCController::ExecuteBehaviours

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCController.cpp, строка 114 · function

```
void URCController::ExecuteBehaviours(const bool bIsPreChange)
```

AST · строки 114–131

```
116 Перебор — for (URCBehaviour* Behaviour : Behaviors)
118   Если (!Behaviour || !Behaviour->bIsEnabled)
120     Переходит к следующей итерации — continue;
123   Если (bIsPreChange && !Behaviour->bExecuteBehavioursDuringPreChange)
125     Переходит к следующей итерации — continue;
128   Вызывает Behaviour->Execute()
```

<a id="sym-894299"></a>

## URCController::OnPreChangePropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCController.cpp, строка 133 · function

```
void URCController::OnPreChangePropertyValue()
```

AST · строки 133–137

```
135 Объявляет — constexpr bool bIsPreChange = true;
136 Вызывает ExecuteBehaviours(bIsPreChange)
```

<a id="sym-894300"></a>

## URCController::OnModifyPropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCController.cpp, строка 139 · function

```
void URCController::OnModifyPropertyValue()
```

Передаёт управление ExecuteBehaviours без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает ExecuteBehaviours()
```

<a id="sym-894301"></a>

## URCController::DuplicateBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCController.cpp, строка 144 · function

```
URCBehaviour * URCController::DuplicateBehaviour(URCController * InController,URCBehaviour * InBehaviour)
```

AST · строки 144–153

```
146 Объявляет — URCBehaviour* NewBehaviour = DuplicateObject<URCBehaviour>(InBehaviour, InController);
148 Записывает в NewBehaviour->ControllerWeakPtr значение InController
150 Вызывает InController->Behaviors.Add(NewBehaviour)
152 Возвращает NewBehaviour
```

<a id="sym-894302"></a>

## URCController::ReorderBehaviorItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCController.cpp, строка 155 · function

```
bool URCController::ReorderBehaviorItems(URCBehaviour * InDroppedOnBehavior,bool bInBelowItem,TArray<URCBehaviour * > InDroppedBehaviors)
```

AST · строки 155–201

```
157 Если (!Behaviors.Contains(InDroppedOnBehavior) || InDroppedBehaviors.IsEmpty())
159   Возвращает false
162 Объявляет — TArray<URCBehaviour*> NewBehaviors;
164 Объявляет — auto AddDroppedItems = [this, &InDroppedBehaviors, &NewBehaviors] { for (URCBehaviour* Behavior : InDroppedBehaviors) { if (Behavior) { if (Behaviors.Contains(Behavior)) { NewBehaviors.Add(Behavior); } } } };
178 Перебор — for (URCBehaviour* Behavior : Behaviors)
180   Если (Behavior == InDroppedOnBehavior && !bInBelowItem)
182     Вызывает AddDroppedItems()
185   Если (!InDroppedBehaviors.Contains(Behavior))
187     Вызывает NewBehaviors.Add(Behavior)
190   Если (Behavior == InDroppedOnBehavior && bInBelowItem)
192     Вызывает AddDroppedItems()
196 Записывает в Behaviors значение NewBehaviors
198 Вызывает OnBehaviourListModified.Broadcast()
200 Возвращает true
```

<a id="sym-894303"></a>

## URCController::ReorderBehaviorItems::__anon18add6000102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCController.cpp, строка 165 · function

```
URCController::ReorderBehaviorItems::__anon18add6000102
```

Лямбда AST · строки 165–176

```
164 Захват лямбды — [this, &InDroppedBehaviors, &NewBehaviors]
166 Перебор — for (URCBehaviour* Behavior : InDroppedBehaviors)
168   Если (Behavior)
170     Если (Behaviors.Contains(Behavior))
172       Вызывает NewBehaviors.Add(Behavior)
```

<a id="sym-894304"></a>

## URCController::UpdateEntityUsage

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCController.cpp, строка 203 · function

```
void URCController::UpdateEntityUsage(const URemoteControlPreset * InPreset,TMap<FGuid,TSet<UObject * >> & InEntityToBehavior) const
```

AST · строки 203–219

```
205 Объявляет — URemoteControlPreset* Preset = PresetWeakPtr.Get();
207 Если (!Preset || Preset != InPreset || !Preset->HasController(this))
209   Завершает вызов без значения
212 Перебор — for (URCBehaviour* Behaviour : Behaviors)
214   Если (Behaviour)
216     Вызывает Behaviour->UpdateEntityUsage(this, InEntityToBehavior)
```

<a id="sym-894305"></a>

## URCController::PostLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCController.cpp, строка 221 · function

```
void URCController::PostLoad()
```

AST с фрагментами · строки 221–234

```
223 Вызывает Super::PostLoad()
225 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!Behaviours.IsEmpty())
229 Записывает в Behaviors значение Behaviours.Array()
230 Вызывает Behaviours.Empty()
233 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-894306"></a>

## URCControllerContainer::UpdateEntityIds

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCControllerContainer.cpp, строка 11 · function

```
void URCControllerContainer::UpdateEntityIds(const TMap<FGuid,FGuid> & InEntityIdMap)
```

AST · строки 11–25

```
13 Перебор — for (URCActionContainer* ActionContainer : SharedActionContainers)
15   Если (ActionContainer)
17     Вызывает ActionContainer->ForEachAction([&InEntityIdMap](URCAction* InAction) { InAction->UpdateEntityIds(InEntityIdMap); }, /*bInRecursive*/ true)
24 Вызывает Super::UpdateEntityIds(InEntityIdMap)
```

<a id="sym-894307"></a>

## URCControllerContainer::UpdateEntityIds::__anone5b3b3230102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCControllerContainer.cpp, строка 18 · function

```
URCControllerContainer::UpdateEntityIds::__anone5b3b3230102(URCAction* InAction)
```

Лямбда AST · строки 18–20

```
17 Захват лямбды — [&InEntityIdMap]
19 Вызывает InAction->UpdateEntityIds(InEntityIdMap)
```

<a id="sym-894308"></a>

## URCControllerContainer::AddProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCControllerContainer.cpp, строка 27 · function

```
URCVirtualPropertyInContainer * URCControllerContainer::AddProperty(const FName & InPropertyName,TSubclassOf<URCVirtualPropertyInContainer> InPropertyClass,const EPropertyBagPropertyType InValueType,UObject * InValueTypeObject,TArray<FPropertyBagPropertyDescMetaData> MetaData)
```

AST · строки 27–45

```
29 Если (InValueType == EPropertyBagPropertyType::String)
33   Вызывает MetaData.Add(FPropertyBagPropertyDescMetaData(FName("MultiLine"), TEXT("true")))
35 Иначе
35   Если (InValueType == EPropertyBagPropertyType::Struct)
38     Если (InValueTypeObject == TBaseStructure<FColor>::Get())
40       Вызывает MetaData.Add(FPropertyBagPropertyDescMetaData(FName("OnlyUpdateOnInteractionEnd"), TEXT("true")))
44 Возвращает Super::AddProperty(InPropertyName, InPropertyClass, InValueType, InValueTypeObject, MetaData)
```

<a id="sym-894309"></a>

## URCControllerContainer::GetControllerFromChangeEvent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCControllerContainer.cpp, строка 48 · function

```
URCController * URCControllerContainer::GetControllerFromChangeEvent(const FPropertyChangedEvent & Event)
```

AST · строки 48–60

```
50 Если (const FProperty* FinalProperty = (Event.Property == Event.MemberProperty) ? Event.Property : Event.MemberProperty)
52   Объявляет — const FName PropertyName = FinalProperty->GetFName();
54   Объявляет — URCVirtualPropertyBase* VirtualProperty = GetVirtualProperty(PropertyName);
56   Возвращает Cast<URCController>(VirtualProperty)
59 Возвращает nullptr
```

<a id="sym-894310"></a>

## URCControllerContainer::OnPreChangePropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCControllerContainer.cpp, строка 62 · function

```
void URCControllerContainer::OnPreChangePropertyValue(const FPropertyChangedEvent & Event)
```

AST · строки 62–70

```
64 Если (URCController* Controller = GetControllerFromChangeEvent(Event))
66   Вызывает Controller->OnPreChangePropertyValue()
69 Вызывает Super::OnPreChangePropertyValue(Event)
```

<a id="sym-894311"></a>

## URCControllerContainer::OnModifyPropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCControllerContainer.cpp, строка 72 · function

```
void URCControllerContainer::OnModifyPropertyValue(const FPropertyChangedEvent & Event)
```

AST · строки 72–80

```
74 Если (URCController* Controller = GetControllerFromChangeEvent(Event))
76   Вызывает Controller->OnModifyPropertyValue()
79 Вызывает Super::OnModifyPropertyValue(Event)
```

<a id="sym-894312"></a>

## UE::RCControllers::Private::CanCreateControllerFromStruct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCControllerUtilities.cpp, строка 19 · function

```
bool UE::RCControllers::Private::CanCreateControllerFromStruct(const UScriptStruct * InStruct)
```

AST · строки 19–26

```
21 Возвращает InStruct == TBaseStructure<FVector>::Get() || InStruct == TBaseStructure<FVector2D>::Get() || InStruct == TBaseStructure<FRotator>::Get() || InStruct == TBaseStructure<FColor>::Get() || InStruct == TBaseStructure<FLinearColor>::Get()
```

<a id="sym-894313"></a>

## UE::RCControllers::Private::CanCreateControllerFromClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCControllerUtilities.cpp, строка 32 · function

```
bool UE::RCControllers::Private::CanCreateControllerFromClass(const UClass * InClass)
```

AST · строки 32–37

```
34 Возвращает InClass == UTexture::StaticClass() || InClass == UStaticMesh::StaticClass() || InClass == UMaterialInterface::StaticClass()
```

<a id="sym-894314"></a>

## UE::RCControllers::CanCreateControllerFromPropertyDesc

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCControllerUtilities.cpp, строка 40 · function

```
bool UE::RCControllers::CanCreateControllerFromPropertyDesc(const FPropertyBagPropertyDesc & InPropertyDesc)
```

AST · строки 40–78

```
42 Выбор ветви — switch (InPropertyDesc.ValueType)
44   Ветка EPropertyBagPropertyType::Enum
45     Если (const UEnum* Enum = Cast<UEnum>(InPropertyDesc.ValueTypeObject))
47       Объявляет — const int64 MaxEnumValue = Enum->GetMaxEnumValue();
48       Объявляет — const uint32 NeededBits = FMath::RoundUpToPowerOfTwo(MaxEnumValue);
51       Возвращает NeededBits <= 256
53     Выходит из ближайшего цикла или switch — break;
55   Ветка EPropertyBagPropertyType::Struct
56     Если (const UScriptStruct* ScriptStruct = Cast<UScriptStruct>(InPropertyDesc.ValueTypeObject))
58       Возвращает Private::CanCreateControllerFromStruct(ScriptStruct)
60     Выходит из ближайшего цикла или switch — break;
62   Ветка EPropertyBagPropertyType::Object
63   Ветка EPropertyBagPropertyType::SoftObject
64   Ветка EPropertyBagPropertyType::Class
65   Ветка EPropertyBagPropertyType::SoftClass
66     Если (const UClass* Class = Cast<UClass>(InPropertyDesc.ValueTypeObject))
68       Возвращает Private::CanCreateControllerFromClass(Class)
70     Выходит из ближайшего цикла или switch — break;
72   Ветка default
74     Возвращает true
77 Возвращает false
```

<a id="sym-894315"></a>

## UE::RCControllers::CanCreateControllerFromEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCControllerUtilities.cpp, строка 80 · function

```
bool UE::RCControllers::CanCreateControllerFromEntity(const TSharedPtr<const FRemoteControlProperty> & InPropertyEntity)
```

AST · строки 80–88

```
82 Если (!InPropertyEntity.IsValid() || !InPropertyEntity->IsEditable() || InPropertyEntity->FieldType != EExposedFieldType::Property)
85   Возвращает false
87 Возвращает UE::RCControllers::CanCreateControllerFromProperty(InPropertyEntity->GetProperty())
```

<a id="sym-894316"></a>

## UE::RCControllers::CanCreateControllerFromProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCControllerUtilities.cpp, строка 90 · function

```
bool UE::RCControllers::CanCreateControllerFromProperty(const FProperty * InProperty)
```

AST · строки 90–93

```
92 Возвращает InProperty && CanCreateControllerFromPropertyDesc(FPropertyBagPropertyDesc(NAME_None, InProperty))
```

<a id="sym-894317"></a>

## UE::RCCustomControllers::IsCustomController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCCustomControllerUtilities.cpp, строка 24 · function

```
bool UE::RCCustomControllers::IsCustomController(const URCVirtualPropertyBase * InController)
```

Границы Ctags · строки 24–27

```
26 Возвращает !InController->GetMetadataValue(CustomControllerNameKey).IsEmpty()
```

<a id="sym-894318"></a>

## UE::RCCustomControllers::GetCustomControllerTypeName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCCustomControllerUtilities.cpp, строка 29 · function

```
FString UE::RCCustomControllers::GetCustomControllerTypeName(const URCVirtualPropertyBase * InController)
```

Возвращает результат InController->GetMetadataValue с аргументами CustomControllerNameKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 29–32

```
31 Возвращает InController->GetMetadataValue(CustomControllerNameKey)
```

<a id="sym-894319"></a>

## UE::RCCustomControllers::IsValidCustomController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCCustomControllerUtilities.cpp, строка 34 · function

```
bool UE::RCCustomControllers::IsValidCustomController(const FName & InCustomControllerTypeName)
```

Границы Ctags · строки 34–37

```
36 Возвращает CustomControllerTypes.Contains(InCustomControllerTypeName.ToString())
```

<a id="sym-894320"></a>

## UE::RCCustomControllers::GetCustomControllerType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCCustomControllerUtilities.cpp, строка 39 · function

```
EPropertyBagPropertyType UE::RCCustomControllers::GetCustomControllerType(const FName & InCustomControllerTypeName)
```

Границы Ctags · строки 39–47

```
41 Если (IsValidCustomController(InCustomControllerTypeName))
43   Возвращает CustomControllerTypes[InCustomControllerTypeName.ToString()]
46 Возвращает EPropertyBagPropertyType::None
```

<a id="sym-894321"></a>

## UE::RCCustomControllers::GetCustomControllerType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCCustomControllerUtilities.cpp, строка 49 · function

```
EPropertyBagPropertyType UE::RCCustomControllers::GetCustomControllerType(const FString & InCustomControllerTypeName)
```

Границы Ctags · строки 49–52

```
51 Возвращает GetCustomControllerType(FName(InCustomControllerTypeName))
```

<a id="sym-894322"></a>

## UE::RCCustomControllers::GetCustomControllerMetaData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCCustomControllerUtilities.cpp, строка 54 · function

```
TMap<FName,FString> UE::RCCustomControllers::GetCustomControllerMetaData(const FString & InCustomControllerTypeName)
```

Границы Ctags · строки 54–62

```
56 Объявляет — TMap<FName, FString> OutMetaData;
57 Вызывает OutMetaData.Emplace(UE::RCCustomControllers::CustomControllerNameKey, InCustomControllerTypeName)
61 Возвращает OutMetaData
```

<a id="sym-894323"></a>

## UE::RCCustomControllers::GetUniqueNameForController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCCustomControllerUtilities.cpp, строка 64 · function

```
FName UE::RCCustomControllers::GetUniqueNameForController(const URCVirtualPropertyInContainer * InController)
```

Границы Ctags · строки 64–95

```
66 Объявляет — const FString& CustomTypeName = UE::RCCustomControllers::GetCustomControllerTypeName(InController);
67 Если (!CustomTypeName.IsEmpty())
69   Если (InController->ContainerWeakPtr.IsValid())
71     Объявляет — URCVirtualPropertyContainerBase* Container = InController->ContainerWeakPtr.Get();
73     Объявляет — int32 Index = 0;
74     Объявляет — const FString InitialName = CustomTypeName;
75     Объявляет — FString FinalName = InitialName;
77     Перебор — for (const TObjectPtr<URCVirtualPropertyBase>& VirtualProperty : Container->VirtualProperties)
79       Если (VirtualProperty->DisplayName == FinalName)
81         Операция — Index++
82         Если (Index > 0)
84           Записывает в FinalName значение InitialName + TEXT("_") + FString::FromInt(Index++)
89     Возвращает FName(FinalName)
94 Возвращает FName(CustomTypeName)
```

<a id="sym-894324"></a>

## UE::RCCustomControllers::GetEntitiesControlledByController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCCustomControllerUtilities.cpp, строка 97 · function

```
bool UE::RCCustomControllers::GetEntitiesControlledByController(const URemoteControlPreset * InRemoteControlPreset,const URCVirtualPropertyBase * InVirtualProperty,TSet<FGuid> & OutEntityIds)
```

Границы Ctags · строки 97–151

```
99 Если (!InRemoteControlPreset)
101   Возвращает false
104 Объявляет — const URCController* Controller = Cast<URCController>(InVirtualProperty);
106 Если (!IsValid(Controller))
108   Возвращает false
111 Перебор — for (const URCBehaviour* Behavior : Controller->GetBehaviors())
113   Если (!Behavior)
115     Переходит к следующей итерации — continue;
119   Если (const URCSetAssetByPathBehaviour* SetAssetByPathBehavior = Cast<URCSetAssetByPathBehaviour>(Behavior))
121     Вызывает OutEntityIds.Add(SetAssetByPathBehavior->GetTargetEntityId())
124   Перебор — for (const URCAction* Action : Behavior->ActionContainer->GetActions())
126     Если (!Action)
128       Переходит к следующей итерации — continue;
131     Если (const URCPropertyIdAction* IdentityAction = Cast<URCPropertyIdAction>(Action))
133       Если (const URemoteControlPropertyIdRegistry* IdentityRegistry = InRemoteControlPreset->GetPropertyIdRegistry())
135         Вызывает OutEntityIds.Append(IdentityRegistry->GetEntityIdsForPropertyId(IdentityAction->PropertyId))
138         Перебор — for (const TPair<FPropertyIdContainerKey, TObjectPtr<URCVirtualPropertySelfContainer>>& PropertyContainer : IdentityAction->PropertySelfContainer)
140           Вызывает OutEntityIds.Append(IdentityRegistry->GetEntityIdsForPropertyId(PropertyContainer.Key.PropertyId))
144     Иначе
146       Вызывает OutEntityIds.Add(Action->ExposedFieldId)
150 Возвращает true
```

<a id="sym-894325"></a>

## UE::RCCustomControllers::GetControllersOfEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCCustomControllerUtilities.cpp, строка 153 · function

```
bool UE::RCCustomControllers::GetControllersOfEntity(const URemoteControlPreset * InRemoteControlPreset,const FGuid & InEntity,TSet<const URCVirtualPropertyBase * > & OutControllers)
```

Границы Ctags · строки 153–238

```
155 Если (!InRemoteControlPreset)
157   Возвращает false
160 Если (URCVirtualPropertyContainerBase* ControllerContainer = InRemoteControlPreset->GetControllerContainer())
162   Перебор — for (const URCVirtualPropertyBase* VirtualProperty : ControllerContainer->VirtualProperties)
164     Если (const URCController* Controller = Cast<URCController>(VirtualProperty))
166       Объявляет — bool bFoundEntity = false;
168       Перебор — for (const URCBehaviour* Behavior : Controller->GetBehaviors())
170         Если (!Behavior)
172           Переходит к следующей итерации — continue;
176         Если (const URCSetAssetByPathBehaviour* SetAssetByPathBehavior = Cast<URCSetAssetByPathBehaviour>(Behavior))
178           Если (SetAssetByPathBehavior->GetTargetEntityId() == InEntity)
180             Записывает в bFoundEntity значение true
181             Выходит из ближайшего цикла или switch — break;
185         Если (!bFoundEntity)
187           Перебор — for (const URCAction* Action : Behavior->ActionContainer->GetActions())
189             Если (!Action)
191               Переходит к следующей итерации — continue;
194             Если (const URCPropertyIdAction* IdentityAction = Cast<URCPropertyIdAction>(Action))
196               Если (const URemoteControlPropertyIdRegistry* IdentityRegistry = InRemoteControlPreset->GetPropertyIdRegistry())
198                 Если (IdentityRegistry->GetEntityIdsForPropertyId(IdentityAction->PropertyId).Contains(InEntity))
200                   Записывает в bFoundEntity значение true
201                   Выходит из ближайшего цикла или switch — break;
205                 Перебор — for (const TPair<FPropertyIdContainerKey, TObjectPtr<URCVirtualPropertySelfContainer>>& PropertyContainer : IdentityAction->PropertySelfContainer)
207                   Если (IdentityRegistry->GetEntityIdsForPropertyId(PropertyContainer.Key.PropertyId).Contains(InEntity))
209                     Записывает в bFoundEntity значение true
210                     Выходит из ближайшего цикла или switch — break;
215             Иначе
215               Если (Action->ExposedFieldId == InEntity)
217                 Записывает в bFoundEntity значение true
218                 Выходит из ближайшего цикла или switch — break;
223         Если (bFoundEntity)
225           Выходит из ближайшего цикла или switch — break;
229       Если (bFoundEntity)
231         Вызывает OutControllers.Add(Controller)
237 Возвращает true
```

<a id="sym-894326"></a>

## FRCStatelessEventController::IsStatelessEventController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Controller/RCStatelessEventController.cpp, строка 8 · function

```
bool FRCStatelessEventController::IsStatelessEventController(const URCVirtualPropertyBase * InController)
```

AST · строки 8–23

```
10 Если (InController->GetValueType() != EPropertyBagPropertyType::Struct)
12   Возвращает false
15 Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(InController->GetProperty());
17 Если (!StructProperty)
19   Возвращает false
22 Возвращает StructProperty->Struct == FRCStatelessEventController::StaticStruct()
```

<a id="sym-894327"></a>

## FRemoteControlLogicModule::StartupModule

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/RemoteControlLogicModule.cpp, строка 15 · function

```
void FRemoteControlLogicModule::StartupModule()
```

Передаёт управление URemoteControlPreset::OnPostInitPropertiesRemoteControlPreset.AddRaw с аргументами this, &FRemoteControlLogicModule::OnPostInitPropertiesRemoteControlPreset. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает URemoteControlPreset::OnPostInitPropertiesRemoteControlPreset.AddRaw(this, &FRemoteControlLogicModule::OnPostInitPropertiesRemoteControlPreset)
```

<a id="sym-894328"></a>

## FRemoteControlLogicModule::ShutdownModule

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/RemoteControlLogicModule.cpp, строка 20 · function

```
void FRemoteControlLogicModule::ShutdownModule()
```

Передаёт управление URemoteControlPreset::OnPostInitPropertiesRemoteControlPreset.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает URemoteControlPreset::OnPostInitPropertiesRemoteControlPreset.RemoveAll(this)
```

<a id="sym-894329"></a>

## FRemoteControlLogicModule::OnPostInitPropertiesRemoteControlPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/RemoteControlLogicModule.cpp, строка 27 · function

```
void FRemoteControlLogicModule::OnPostInitPropertiesRemoteControlPreset(URemoteControlPreset * InPreset) const
```

AST · строки 27–37

```
30 Если (InPreset && !InPreset->IsControllerContainerValid())
32   Объявляет — URCControllerContainer* ControllerContainer = NewObject<URCControllerContainer>(InPreset, NAME_None, RF_Transactional);
33   Записывает в ControllerContainer->PresetWeakPtr значение InPreset
35   Вызывает InPreset->SetControllerContainer(ControllerContainer)
```

<a id="sym-894330"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/RemoteControlLogicModule.cpp, строка 40 · prototype

```
IMPLEMENT_MODULE(FRemoteControlLogicModule,RemoteControlLogic)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-894331"></a>

## FRCSignatureControllerAction::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Signature/RCSignatureControllerAction.cpp, строка 10 · function

```
void FRCSignatureControllerAction::Initialize(const FRCSignatureField & InField)
```

AST · строки 10–13

```
12 Записывает в ControllerName значение InField.FieldPath.GetFieldName()
```

<a id="sym-894332"></a>

## FRCSignatureControllerAction::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Signature/RCSignatureControllerAction.cpp, строка 15 · function

```
bool FRCSignatureControllerAction::Execute(const FRCSignatureActionContext & InContext) const
```

AST · строки 15–34

```
17 Объявляет — bool bControllerAdded;
18 Объявляет — URCController* Controller = FindOrAddController(InContext, &bControllerAdded);
19 Если (!Controller)
21   Возвращает false
24 Объявляет — bool bControllerModified = ExecuteControllerAction(InContext, Controller);
27 Если (bControllerAdded || bControllerModified)
29   Вызывает InContext.Preset->OnVirtualPropertyContainerModified().Broadcast()
30   Возвращает true
33 Возвращает false
```

<a id="sym-894333"></a>

## FRCSignatureControllerAction::GetIcon

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Signature/RCSignatureControllerAction.cpp, строка 37 · function

```
FRCSignatureActionIcon FRCSignatureControllerAction::GetIcon() const
```

AST · строки 37–43

```
39 Объявляет — FRCSignatureActionIcon Icon;
40 Записывает в Icon.StyleSetName значение TEXT("EditorStyle")
41 Записывает в Icon.StyleName значение TEXT("GraphEditor.StateMachine_16x")
42 Возвращает Icon
```

<a id="sym-894334"></a>

## FRCSignatureControllerAction::FindOrAddController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Signature/RCSignatureControllerAction.cpp, строка 46 · function

```
URCController * FRCSignatureControllerAction::FindOrAddController(const FRCSignatureActionContext & InContext,bool * bOutControllerAdded) const
```

AST · строки 46–93

```
48 Объявляет — bool bControllerAdded = false;
50 Объявляет — FName ControllerNameToUse = ControllerName;
52 Если (ControllerNameToUse.IsNone())
54   Записывает в ControllerNameToUse значение InContext.Property->FieldName
57 Объявляет — URCController* Controller = Cast<URCController>(InContext.Preset->GetController(ControllerNameToUse));
59 Если (Controller && !IsControllerCompatible(InContext, Controller))
62   Записывает в Controller значение nullptr
66 Если (!Controller && bCreateControllerIfNotFound)
68   Объявляет — FPropertyBagPropertyDesc Desc;
70   Если (MakeControllerDesc(InContext, Desc))
72     Записывает в Controller значение CastChecked<URCController>(InContext.Preset->AddController(URCController::StaticClass(), Desc.ValueType, const_cast<UObject*>(Desc.ValueTypeObject.Get()), ControllerNameToUse))
73     Записывает в Controller->DisplayIndex значение InContext.Preset->GetNextControllerDisplayIndex()
75     Ветка препроцессора — #if WITH_EDITOR
76       Перебор — for (const FPropertyBagPropertyDescMetaData& MetaData : Desc.MetaData)
78         Вызывает Controller->SetMetadataValue(MetaData.Key, MetaData.Value)
82     Записывает в bControllerAdded значение true
83     Вызывает OnControllerCreated(InContext, Controller)
87 Если (bOutControllerAdded)
89   Записывает в *bOutControllerAdded значение bControllerAdded
92 Возвращает Controller
```

<a id="sym-894335"></a>

## FRCSignatureControllerAction::FindActionInBehavior

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Signature/RCSignatureControllerAction.cpp, строка 95 · function

```
URCAction * FRCSignatureControllerAction::FindActionInBehavior(const FRCSignatureActionContext & InContext,const URCBehaviour & InBehavior) const
```

AST · строки 95–102

```
97 Если (InBehavior.ActionContainer)
99   Возвращает InBehavior.ActionContainer->FindActionByFieldId(InContext.Property->GetId())
101 Возвращает nullptr
```

<a id="sym-894336"></a>

## FRCSignatureControllerAction::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Signature/RCSignatureControllerAction.h, строка 19 · prototype

```
void FRCSignatureControllerAction::Initialize(const FRCSignatureField & InField)
```

[Разбор связанной реализации](symbols-0895.md#sym-894331)

Комментарий исходника

```
~ Begin FRCSignatureAction
```

<a id="sym-894337"></a>

## FRCSignatureControllerAction::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Signature/RCSignatureControllerAction.h, строка 20 · prototype

```
bool FRCSignatureControllerAction::Execute(const FRCSignatureActionContext & InContext) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894332)

<a id="sym-894338"></a>

## FRCSignatureControllerAction::GetIcon

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Signature/RCSignatureControllerAction.h, строка 22 · prototype

```
FRCSignatureActionIcon FRCSignatureControllerAction::GetIcon() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894333)

<a id="sym-894339"></a>

## FRCSignatureControllerAction::IsControllerCompatible

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Signature/RCSignatureControllerAction.h, строка 32 · function

```
bool FRCSignatureControllerAction::IsControllerCompatible(const FRCSignatureActionContext & InContext,URCController * InController) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–35

```
34 Возвращает false
```

<a id="sym-894340"></a>

## FRCSignatureControllerAction::MakeControllerDesc

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Signature/RCSignatureControllerAction.h, строка 43 · function

```
bool FRCSignatureControllerAction::MakeControllerDesc(const FRCSignatureActionContext & InContext,FPropertyBagPropertyDesc & OutDesc) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–46

```
45 Возвращает false
```

<a id="sym-894341"></a>

## FRCSignatureControllerAction::OnControllerCreated

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Signature/RCSignatureControllerAction.h, строка 53 · function

```
void FRCSignatureControllerAction::OnControllerCreated(const FRCSignatureActionContext & InContext,URCController * InController) const
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-894342"></a>

## FRCSignatureControllerAction::ExecuteControllerAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Signature/RCSignatureControllerAction.h, строка 63 · function

```
bool FRCSignatureControllerAction::ExecuteControllerAction(const FRCSignatureActionContext & InContext,URCController * InController) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–66

```
65 Возвращает false
```

<a id="sym-894343"></a>

## FRCSignatureControllerAction::FindOrAddController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Signature/RCSignatureControllerAction.h, строка 68 · prototype

```
URCController * FRCSignatureControllerAction::FindOrAddController(const FRCSignatureActionContext & InContext,bool * bOutControllerAdded=nullptr) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894334)

<a id="sym-894344"></a>

## FRCSignatureControllerAction::FindActionInBehavior

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Signature/RCSignatureControllerAction.h, строка 70 · prototype

```
URCAction * FRCSignatureControllerAction::FindActionInBehavior(const FRCSignatureActionContext & InContext,const URCBehaviour & InBehavior) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894335)

<a id="sym-894345"></a>

## FRCSignatureControllerBindAction::IsSupported

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Signature/RCSignatureControllerBindAction.cpp, строка 17 · function

```
bool FRCSignatureControllerBindAction::IsSupported(const FRCSignatureField & InField) const
```

Возвращает результат UE::RCControllers::CanCreateControllerFromPropertyDesc с аргументами InField.PropertyDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает UE::RCControllers::CanCreateControllerFromPropertyDesc(InField.PropertyDesc)
```

<a id="sym-894346"></a>

## FRCSignatureControllerBindAction::IsControllerCompatible

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Signature/RCSignatureControllerBindAction.cpp, строка 22 · function

```
bool FRCSignatureControllerBindAction::IsControllerCompatible(const FRCSignatureActionContext & InContext,URCController * InController) const
```

AST · строки 22–25

```
24 Возвращает URCBehaviourBind::CanHaveActionForField(InController, InContext.Property.ToSharedRef(), /*bAllowNumericInputAsStrings*/true)
```

<a id="sym-894347"></a>

## FRCSignatureControllerBindAction::MakeControllerDesc

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Signature/RCSignatureControllerBindAction.cpp, строка 27 · function

```
bool FRCSignatureControllerBindAction::MakeControllerDesc(const FRCSignatureActionContext & InContext,FPropertyBagPropertyDesc & OutDesc) const
```

AST · строки 27–70

```
29 Объявляет — EPropertyBagPropertyType ValueType = EPropertyBagPropertyType::None;
30 Объявляет — UObject* ValueTypeObject = nullptr;
32 Если (!URCBehaviourBind::GetPropertyBagTypeFromFieldProperty(InContext.Property->GetProperty(), ValueType, ValueTypeObject))
34   Возвращает false
37 Ветка препроцессора — #if WITH_EDITOR
38   Объявляет — FString CustomControllerName;
42   Если (ValueTypeObject == UTexture::StaticClass() || ValueTypeObject == UTexture2D::StaticClass())
44     Если (ValueType == EPropertyBagPropertyType::String)
46       Записывает в ValueTypeObject значение nullptr
47       Записывает в CustomControllerName значение UE::RCCustomControllers::CustomTextureControllerName
52 Записывает в OutDesc.ValueType значение ValueType
53 Записывает в OutDesc.ValueTypeObject значение ValueTypeObject
55 Ветка препроцессора — #if WITH_EDITOR
57   Если (!CustomControllerName.IsEmpty())
59     Объявляет — const TMap<FName, FString>& CustomControllerMetaData = UE::RCCustomControllers::GetCustomControllerMetaData(CustomControllerName);
60     Вызывает OutDesc.MetaData.Reserve(CustomControllerMetaData.Num())
62     Перебор — for (const TPair<FName, FString>& MetaData : CustomControllerMetaData)
64       Вызывает OutDesc.MetaData.Emplace(MetaData.Key, MetaData.Value)
69 Возвращает true
```

<a id="sym-894348"></a>

## FRCSignatureControllerBindAction::OnControllerCreated

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Signature/RCSignatureControllerBindAction.cpp, строка 72 · function

```
void FRCSignatureControllerBindAction::OnControllerCreated(const FRCSignatureActionContext & InContext,URCController * InController) const
```

AST · строки 72–77

```
76 Вызывает URCBehaviourBind::CopyPropertyValueToController(InController, InContext.Property.ToSharedRef())
```

<a id="sym-894349"></a>

## FRCSignatureControllerBindAction::ExecuteControllerAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Signature/RCSignatureControllerBindAction.cpp, строка 79 · function

```
bool FRCSignatureControllerBindAction::ExecuteControllerAction(const FRCSignatureActionContext & InContext,URCController * InController) const
```

AST · строки 79–127

```
81 Объявляет — TSharedRef<FRemoteControlProperty> RCProperty = InContext.Property.ToSharedRef();
86 Объявляет — const bool bRequiresNumericConversion = !URCBehaviourBind::CanHaveActionForField(InController, RCProperty, /*bAllowNumericInputAsStrings*/false);
88 Объявляет — URCBehaviourBind* BindBehavior = nullptr;
90 Перебор — for (URCBehaviour* Behavior : InController->GetBehaviors())
92   Объявляет — URCBehaviourBind* CurrentBindBehavior = Cast<URCBehaviourBind>(Behavior);
97   Если (CurrentBindBehavior && (!bRequiresNumericConversion || CurrentBindBehavior->AreNumericInputsAllowedAsStrings()))
99     Записывает в BindBehavior значение CurrentBindBehavior
100     Выходит из ближайшего цикла или switch — break;
104 Если (!BindBehavior)
106   Записывает в BindBehavior значение Cast<URCBehaviourBind>(InController->AddBehaviour(URCBehaviourBindNode::StaticClass()))
109   Вызывает BindBehavior->SetAllowNumericInputAsStrings(bRequiresNumericConversion)
112 Если (!ensure(BindBehavior))
114   Возвращает false
117 Объявляет — URCAction* BindAction = FindActionInBehavior(InContext, *BindBehavior);
118 Если (!BindAction)
120   Записывает в BindAction значение BindBehavior->AddPropertyBindAction(RCProperty)
123 Вызывает check(BindAction)
124 Вызывает BindAction->Execute()
126 Возвращает true
```

<a id="sym-894350"></a>

## FRCSignatureControllerBindAction::IsSupported

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Signature/RCSignatureControllerBindAction.h, строка 14 · prototype

```
bool FRCSignatureControllerBindAction::IsSupported(const FRCSignatureField & InField) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894345)

Комментарий исходника

```
~ Begin FRCSignatureAction
```

<a id="sym-894351"></a>

## FRCSignatureControllerBindAction::IsControllerCompatible

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Signature/RCSignatureControllerBindAction.h, строка 18 · prototype

```
bool FRCSignatureControllerBindAction::IsControllerCompatible(const FRCSignatureActionContext & InContext,URCController * InController) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894346)

Комментарий исходника

```
~ Begin FRCSignatureControllerAction
```

<a id="sym-894352"></a>

## FRCSignatureControllerBindAction::MakeControllerDesc

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Signature/RCSignatureControllerBindAction.h, строка 19 · prototype

```
bool FRCSignatureControllerBindAction::MakeControllerDesc(const FRCSignatureActionContext & InContext,FPropertyBagPropertyDesc & OutDesc) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894347)

<a id="sym-894353"></a>

## FRCSignatureControllerBindAction::OnControllerCreated

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Signature/RCSignatureControllerBindAction.h, строка 20 · prototype

```
void FRCSignatureControllerBindAction::OnControllerCreated(const FRCSignatureActionContext & InContext,URCController * InController) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894348)

<a id="sym-894354"></a>

## FRCSignatureControllerBindAction::ExecuteControllerAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Signature/RCSignatureControllerBindAction.h, строка 21 · prototype

```
bool FRCSignatureControllerBindAction::ExecuteControllerAction(const FRCSignatureActionContext & InContext,URCController * InController) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894349)

<a id="sym-894355"></a>

## URemoteControlLogicTestData::TestIntFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Tests/RemoteControlLogicTestData.h, строка 22 · function

```
void URemoteControlLogicTestData::TestIntFunction()
```

AST · строки 22–25

```
24 Операция — TestInt++
```

<a id="sym-894356"></a>

## FRemoteControlLogicTest::RunTest

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Private/Tests/RemoteControlLogicTests.cpp, строка 27 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRemoteControlLogicTest,"Plugins.RemoteControl.Logic.Runtime",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FRemoteControlLogicTest::RunTest(const FString & Parameters)
```

AST · строки 27–180

```
30 Объявляет — TStrongObjectPtr<URemoteControlPreset> Preset{ NewObject<URemoteControlPreset>() };
31 Объявляет — TStrongObjectPtr<URemoteControlLogicTestData> TestObject{ NewObject<URemoteControlLogicTestData>() };
34 Объявляет — const int32 TestIntValue = TestObject->TestInt;
38 Объявляет — const TSharedRef<FRemoteControlProperty> RCProp1 = Preset->ExposeProperty(TestObject.Get(), FRCFieldPathInfo{GET_TEST_PROP(Color)->GetName()}).Pin().ToSharedRef();
42 Объявляет — UFunction* TestIntFunction = TestObject->GetClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(URemoteControlLogicTestData, TestIntFunction));
43 Объявляет — const TSharedRef<FRemoteControlFunction> RCFunc1 = Preset->ExposeFunction(TestObject.Get(), TestIntFunction).Pin().ToSharedRef();
47 Объявляет — URCController* FloatController = Cast<URCController>(Preset->AddController(URCController::StaticClass(), EPropertyBagPropertyType::Float, nullptr, TEXT("FloatController")) );
49 Объявляет — URCController* FloatController1 = Cast<URCController>(Preset->AddController(URCController::StaticClass(), EPropertyBagPropertyType::Float, nullptr, TEXT("FloatController1")) );
51 Объявляет — URCController* BoolController = Cast<URCController>(Preset->AddController(URCController::StaticClass(), EPropertyBagPropertyType::Bool, nullptr, TEXT("BoolController")));
53 Объявляет — URCController* IntController = Cast<URCController>(Preset->AddController(URCController::StaticClass(), EPropertyBagPropertyType::Int32, nullptr, TEXT("IntController")));
55 Объявляет — URCController* StrController = Cast<URCController>(Preset->AddController(URCController::StaticClass(), EPropertyBagPropertyType::String, nullptr, TEXT("StrController")));
57 Объявляет — URCController* VectorStructController = Cast<URCController>(Preset->AddController(URCController::StaticClass(), EPropertyBagPropertyType::Struct, TBaseStructure<FVector>::Get(), TEXT("VectorProperty")));
60 Объявляет — constexpr float FloatValue = 0.65f;
61 Вызывает TestTrue(TEXT("Should Set Float"), FloatController->SetValueFloat(FloatValue) == true)
64 Объявляет — const FVector VectorValue = FVector(5.f, 6.f, 7.f);
65 Вызывает TestTrue(TEXT("Should Set Float"), VectorStructController->SetValueVector(VectorValue) == true)
67 Объявляет — FVector OutVectorValue = FVector(0.f);
68 Вызывает TestTrue(TEXT("Should Set Float"), VectorStructController->GetValueVector(OutVectorValue) == true)
69 Вызывает TestEqual(TEXT("Vectors should be the same"), VectorValue, OutVectorValue)
73 Объявляет — URCBehaviour* FloatControllerBehaviour = FloatController->AddBehaviour(URCBehaviourConditionalNode::StaticClass());
74 Объявляет — URCBehaviourConditional* ConditionalBehaviour = Cast<URCBehaviourConditional>(FloatControllerBehaviour);
75 Объявляет — float IsEqualBehaviourFloatValue = 0.f;
81 Объявляет — const URCBehaviour* IntControllerBehaviour = FloatController->AddBehaviour(URCBehaviourOnValueChangedNode::StaticClass());
82 Объявляет — const URCBehaviour* StrControllerBehaviour = StrController->AddBehaviour(URCBehaviourBindNode::StaticClass());
86 Объявляет — URCPropertyAction* FloatControllerBehaviourAction = Cast<URCPropertyAction> (FloatControllerBehaviour->ActionContainer->AddAction(RCProp1));
88 Объявляет — FColor OutColorValue = FColor();
89 Вызывает TestTrue(TEXT("Should Get Color"), FloatControllerBehaviourAction->PropertySelfContainer->GetValueColor(OutColorValue) == true)
90 Вызывает TestEqual(TEXT("Action value should be equal expose property value"), OutColorValue, TestObject->Color)
93 Объявляет — constexpr FColor SecColorValue(5,4,3,2);
94 Вызывает TestTrue(TEXT("Should Set Color"), FloatControllerBehaviourAction->PropertySelfContainer->SetValueColor(SecColorValue))
97 Объявляет — URCFunctionAction* FloatControllerBehaviourAction1 = Cast<URCFunctionAction>(FloatControllerBehaviour->ActionContainer->AddAction(RCFunc1));
98 Объявляет — URCPropertyAction* StrControllerBehaviourAction = Cast<URCPropertyAction> (StrControllerBehaviour->ActionContainer->AddAction(RCProp1));
99 Объявляет — FColor StringControllerColorValue(7,8,9,10);
100 Вызывает TestTrue(TEXT("Should Set Color"), StrControllerBehaviourAction->PropertySelfContainer->SetValueColor(StringControllerColorValue))
103 Объявляет — FRCBehaviourCondition ConditionProp;
104 Записывает в ConditionProp.ConditionType значение ERCBehaviourConditionType::IsEqual
105 Записывает в ConditionProp.Comparand значение NewObject<URCVirtualPropertySelfContainer>()
106 Вызывает ConditionProp.Comparand->AddProperty(FName(TEXT("Prop_Condition")), EPropertyBagPropertyType::Float)
107 Вызывает ConditionProp.Comparand->SetValueFloat(0.65f)
108 Вызывает ConditionalBehaviour->Conditions.Add(FloatControllerBehaviourAction, ConditionProp)
109 Объявляет — FRCBehaviourCondition ConditionFunc;
110 Записывает в ConditionFunc.ConditionType значение ERCBehaviourConditionType::IsEqual
111 Записывает в ConditionFunc.Comparand значение NewObject<URCVirtualPropertySelfContainer>()
112 Вызывает ConditionFunc.Comparand->AddProperty(FName(TEXT("Func_Condition")), EPropertyBagPropertyType::Float)
113 Вызывает ConditionFunc.Comparand->SetValueFloat(0.65f)
114 Вызывает ConditionalBehaviour->Conditions.Add(FloatControllerBehaviourAction1, ConditionFunc)
117 Объявляет — URCAction* StrControllerBehaviourAction1 = StrControllerBehaviour->ActionContainer->AddAction(RCProp1);
122 Объявляет — FRCObjectReference ObjectRef;
123 Вызывает IRemoteControlModule::Get().ResolveObjectProperty(ERCAccess::READ_ACCESS, RCProp1->GetBoundObjects()[0], RCProp1->FieldPathInfo.ToString(), ObjectRef)
124 Объявляет — const uint8* RCProp1ValuePtr = RCProp1->GetProperty()->ContainerPtrToValuePtr<uint8>(ObjectRef.ContainerAdress);
125 Вызывает FMemory::Memcpy(&OutColorValue, RCProp1ValuePtr, RCProp1->GetProperty()->GetSize())
126 Вызывает TestNotEqual(TEXT("The exposed property should not be updated before behaviour"), OutColorValue, SecColorValue)
129 Вызывает FloatController->ExecuteBehaviours()
132 Вызывает FMemory::Memcpy(&OutColorValue, RCProp1ValuePtr, RCProp1->GetProperty()->GetSize())
133 Вызывает TestEqual(TEXT("The exposed property should be updated after behaviour"), OutColorValue, SecColorValue)
136 Вызывает TestEqual(TEXT("The after calling test function TestInt should be =+ 1"), TestIntValue + 1, TestObject->TestInt)
139 Вызывает StrController->ExecuteBehaviours()
140 Вызывает FMemory::Memcpy(&OutColorValue, RCProp1ValuePtr, RCProp1->GetProperty()->GetSize())
141 Вызывает TestEqual(TEXT("The exposed property should be updated after behaviour"), OutColorValue, StringControllerColorValue)
144 Объявляет — int32 ActionNum = FloatControllerBehaviour->GetNumActions();
145 Вызывает FloatControllerBehaviour->ActionContainer->RemoveAction(FloatControllerBehaviourAction1)
146 Вызывает FloatControllerBehaviour->ActionContainer->RemoveAction(RCProp1->GetId())
147 Вызывает TestEqual(TEXT("After remove 2 action the count should be =-2"), FloatControllerBehaviour->GetNumActions(), ActionNum - 2)
148 Вызывает FloatControllerBehaviour->ActionContainer->EmptyActions()
149 Вызывает TestEqual(TEXT("After exmpty actions the count should be = 0"), FloatControllerBehaviour->GetNumActions(), 0)
152 Записывает в ActionNum значение StrControllerBehaviour->GetNumActions()
153 Вызывает StrControllerBehaviour->ActionContainer->RemoveAction(StrControllerBehaviourAction)
154 Вызывает TestEqual(TEXT("After empty actions the count should be = 0"), StrControllerBehaviour->GetNumActions(), 0)
157 Объявляет — const int32 BehaviourNum = FloatController->GetBehaviors().Num();
158 Вызывает FloatController->RemoveBehaviour(FloatControllerBehaviour)
159 Вызывает FloatController->RemoveBehaviour(IntControllerBehaviour->Id)
160 Вызывает TestEqual(TEXT("After empty 2 behaviours the count should be =-2"), FloatController->GetBehaviors().Num(), BehaviourNum - 2)
161 Вызывает FloatController->EmptyBehaviours()
162 Вызывает TestEqual(TEXT("After empty actions the count should be = 0"), FloatController->GetBehaviors().Num(), 0)
165 Объявляет — const int32 NumPropertiesBeforeRemove = Preset->GetNumControllers();
166 Объявляет — float OutFloatValue = 0.f;
167 Объявляет — float OutFloatValue1 = 0.f;
168 Вызывает FloatController->GetValueFloat(OutFloatValue)
169 Вызывает Preset->RemoveController(FloatController1->PropertyName)
170 Вызывает FloatController->GetValueFloat(OutFloatValue1)
171 Вызывает TestEqual(TEXT("After remove properties the old value should be the same"), OutFloatValue1, OutFloatValue)
172 Вызывает Preset->RemoveController(FloatController->PropertyName)
173 Вызывает Preset->RemoveController(BoolController->PropertyName)
174 Вызывает Preset->RemoveController(IntController->PropertyName)
175 Вызывает TestEqual(TEXT("After remove 4 properties the count should be =-4"), Preset->GetNumControllers(), NumPropertiesBeforeRemove - 4)
176 Вызывает Preset->ResetControllers()
177 Вызывает TestEqual(TEXT("After empty controllers could should be equal 0"), Preset->GetNumControllers(), 0)
179 Возвращает true
```

<a id="sym-894357"></a>

## UE::RCCustomBindActionUtilities::LoadTextureFromPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/Bind/RCCustomBindActionUtilities.h, строка 12 · prototype

```
UTexture2D * UE::RCCustomBindActionUtilities::LoadTextureFromPath(const FString & InPath)
```

[Разбор связанной реализации](symbols-0895.md#sym-894061)

<a id="sym-894358"></a>

## UE::RCCustomBindActionUtilities::SetTexturePropertyFromPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/Bind/RCCustomBindActionUtilities.h, строка 18 · prototype

```
void UE::RCCustomBindActionUtilities::SetTexturePropertyFromPath(const TSharedRef<FRemoteControlProperty> & InRemoteControlEntityAsProperty,const FString & InPath)
```

[Разбор связанной реализации](symbols-0895.md#sym-894062)

Комментарий исходника

```
Loads the texture found at the specified path, and uses it to set a Texture value in the specified RC Property
Useful e.g. for Custom External Texture Controller
```

<a id="sym-894359"></a>

## URCPropertyBindAction::URCPropertyBindAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/Bind/RCPropertyBindAction.h, строка 19 · prototype

```
URCPropertyBindAction::URCPropertyBindAction()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-894360"></a>

## URCPropertyBindAction::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/Bind/RCPropertyBindAction.h, строка 22 · prototype

```
void URCPropertyBindAction::Execute() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894097)

Комментарий исходника

```
~ Begin URCAction interface
```

<a id="sym-894361"></a>

## URCSetAssetByPathActionNew::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/Path/RCSetAssetByPathActionNew.h, строка 23 · prototype

```
void URCSetAssetByPathActionNew::Execute() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894098)

Комментарий исходника

```
~ Begin URCAction interface
```

<a id="sym-894362"></a>

## URCSetAssetByPathActionNew::GetSetAssetByPathBehavior

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/Path/RCSetAssetByPathActionNew.h, строка 26 · prototype

```
URCSetAssetByPathBehaviorNew * URCSetAssetByPathActionNew::GetSetAssetByPathBehavior() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894099)

<a id="sym-894363"></a>

## URCSetAssetByPathActionNew::IsInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/Path/RCSetAssetByPathActionNew.h, строка 29 · prototype

```
bool URCSetAssetByPathActionNew::IsInternal() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894100)

Комментарий исходника

```
Internal -> Asset. External -> File. External is only supported by textures.
```

<a id="sym-894364"></a>

## URCSetAssetByPathActionNew::GetPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/Path/RCSetAssetByPathActionNew.h, строка 33 · prototype

```
FString URCSetAssetByPathActionNew::GetPath() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894101)

Комментарий исходника

```
Gets the path to the asset.
```

<a id="sym-894365"></a>

## URCSetAssetByPathActionNew::UpdateInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/Path/RCSetAssetByPathActionNew.h, строка 36 · prototype

```
bool URCSetAssetByPathActionNew::UpdateInternal()
```

[Разбор связанной реализации](symbols-0895.md#sym-894102)

Комментарий исходника

```
Updates property with a existing asset.
```

<a id="sym-894366"></a>

## URCSetAssetByPathActionNew::UpdateExternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/Path/RCSetAssetByPathActionNew.h, строка 39 · prototype

```
bool URCSetAssetByPathActionNew::UpdateExternal()
```

[Разбор связанной реализации](symbols-0895.md#sym-894104)

Комментарий исходника

```
Updates property with an imported, external texture.
```

<a id="sym-894367"></a>

## URCSetAssetByPathActionNew::SetInternalAsset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/Path/RCSetAssetByPathActionNew.h, строка 42 · prototype

```
bool URCSetAssetByPathActionNew::SetInternalAsset(UObject * InSetterObject)
```

[Разбор связанной реализации](symbols-0895.md#sym-894107)

Комментарий исходника

```
Auxiliary Function which sets the given InSetterObject Asset onto the Exposed Property.
```

<a id="sym-894368"></a>

## URCSetAssetByPathActionNew::SetExternalAsset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/Path/RCSetAssetByPathActionNew.h, строка 45 · prototype

```
bool URCSetAssetByPathActionNew::SetExternalAsset(const FString & InExternalPath)
```

[Разбор связанной реализации](symbols-0895.md#sym-894109)

Комментарий исходника

```
Given an External Path towards a external location, loads the asset associated and places it onto an object
```

<a id="sym-894369"></a>

## URCSetAssetByPathActionNew::SetTextureFromPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/Path/RCSetAssetByPathActionNew.h, строка 48 · prototype

```
bool URCSetAssetByPathActionNew::SetTextureFromPath(TSharedPtr<FRemoteControlProperty> InRCPropertyToSet,const FString & InFileName)
```

[Разбор связанной реализации](symbols-0895.md#sym-894106)

Комментарий исходника

```
Auxiliary Function to apply a Texture onto a given Property
```

<a id="sym-894370"></a>

## URCAction::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCAction.h, строка 21 · function

```
void URCAction::Execute() const
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-894371"></a>

## URCAction::GetExposedFieldLabel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCAction.h, строка 23 · prototype

```
FName URCAction::GetExposedFieldLabel() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894145)

<a id="sym-894372"></a>

## URCAction::CopyTo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCAction.h, строка 25 · function

```
void URCAction::CopyTo(URCAction * Action)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-894373"></a>

## URCAction::GetParentBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCAction.h, строка 28 · prototype

```
URCBehaviour * URCAction::GetParentBehaviour() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894137)

Комментарий исходника

```
Returns the parent Behaviour associated with this Action
```

<a id="sym-894374"></a>

## URCAction::NotifyActionValueChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCAction.h, строка 31 · prototype

```
void URCAction::NotifyActionValueChanged()
```

[Разбор связанной реализации](symbols-0895.md#sym-894140)

Комментарий исходника

```
Invoked when this Action item value change
```

<a id="sym-894375"></a>

## URCAction::UpdateEntityIds

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCAction.h, строка 37 · prototype

```
void URCAction::UpdateEntityIds(const TMap<FGuid,FGuid> & InEntityIdMap)
```

[Разбор связанной реализации](symbols-0895.md#sym-894138)

Комментарий исходника

```
@brief Called internally when entity Ids are renewed.
@param InEntityIdMap Map of old Id to new Id.
```

<a id="sym-894376"></a>

## URCAction::UpdateEntityUsage

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCAction.h, строка 39 · prototype

```
void URCAction::UpdateEntityUsage(const URCBehaviour * InBehavior,TMap<FGuid,TSet<UObject * >> & InEntityToBehavior) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894139)

<a id="sym-894377"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCActionContainer.h, строка 25 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnActionsListModified)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActionsListModified). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-894378"></a>

## URCActionContainer::ExecuteActions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCActionContainer.h, строка 37 · prototype

```
void URCActionContainer::ExecuteActions()
```

[Разбор связанной реализации](symbols-0895.md#sym-894113)

Комментарий исходника

```
Execute container actions
```

<a id="sym-894379"></a>

## URCActionContainer::GetDefaultActionUniquenessTest

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCActionContainer.h, строка 39 · prototype

```
TRCActionUniquenessTest URCActionContainer::GetDefaultActionUniquenessTest(const TSharedRef<const FRemoteControlField> InRemoteControlField)
```

[Разбор связанной реализации](symbols-0895.md#sym-894114)

<a id="sym-894380"></a>

## URCActionContainer::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCActionContainer.h, строка 42 · prototype

```
URCAction * URCActionContainer::AddAction()
```

[Разбор связанной реализации](symbols-0895.md#sym-894116)

Комментарий исходника

```
Add remote control identity action.
```

<a id="sym-894381"></a>

## URCActionContainer::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCActionContainer.h, строка 45 · prototype

```
URCAction * URCActionContainer::AddAction(FName InFieldId)
```

[Разбор связанной реализации](symbols-0895.md#sym-894117)

Комментарий исходника

```
Add remote control identity action.
```

<a id="sym-894382"></a>

## URCActionContainer::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCActionContainer.h, строка 48 · prototype

```
URCAction * URCActionContainer::AddAction(const TSharedRef<const FRemoteControlField> InRemoteControlField)
```

[Разбор связанной реализации](symbols-0895.md#sym-894118)

Комментарий исходника

```
Add remote control property action
```

<a id="sym-894383"></a>

## URCActionContainer::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCActionContainer.h, строка 51 · prototype

```
URCAction * URCActionContainer::AddAction(TRCActionUniquenessTest InUniquenessTest,const TSharedRef<const FRemoteControlField> InRemoteControlField)
```

[Разбор связанной реализации](symbols-0895.md#sym-894119)

Комментарий исходника

```
Add remote control property action
```

<a id="sym-894384"></a>

## URCActionContainer::FindActionByFieldId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCActionContainer.h, строка 54 · prototype

```
URCAction * URCActionContainer::FindActionByFieldId(const FGuid InFieldId) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894129)

Комментарий исходника

```
Find Action by given exposed filed id
```

<a id="sym-894385"></a>

## URCActionContainer::FindActionByField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCActionContainer.h, строка 57 · prototype

```
URCAction * URCActionContainer::FindActionByField(const TSharedRef<const FRemoteControlField> InRemoteControlField) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894130)

Комментарий исходника

```
Find Action by given remote control field
```

<a id="sym-894386"></a>

## URCActionContainer::RemoveAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCActionContainer.h, строка 60 · prototype

```
int32 URCActionContainer::RemoveAction(const FGuid InExposedFieldId)
```

[Разбор связанной реализации](symbols-0895.md#sym-894131)

Комментарий исходника

```
Remove action by exposed field Id
```

<a id="sym-894387"></a>

## URCActionContainer::RemoveAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCActionContainer.h, строка 63 · prototype

```
int32 URCActionContainer::RemoveAction(URCAction * InAction)
```

[Разбор связанной реализации](symbols-0895.md#sym-894132)

Комментарий исходника

```
Remove Action by given action UObject
```

<a id="sym-894388"></a>

## URCActionContainer::EmptyActions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCActionContainer.h, строка 66 · prototype

```
void URCActionContainer::EmptyActions()
```

[Разбор связанной реализации](symbols-0895.md#sym-894133)

Комментарий исходника

```
Empty action set
```

<a id="sym-894389"></a>

## URCActionContainer::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCActionContainer.h, строка 69 · prototype

```
void URCActionContainer::AddAction(URCAction * NewAction)
```

[Разбор связанной реализации](symbols-0895.md#sym-894127)

Комментарий исходника

```
Register a newly created Action with the Action container, provides Undo/Redo support.
```

<a id="sym-894390"></a>

## URCActionContainer::GetActions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCActionContainer.h, строка 72 · function

```
const TSet<TObjectPtr<URCAction>> & URCActionContainer::GetActions() const
```

Границы Ctags · строки 72–72

```
72 Возвращает Actions
```

<a id="sym-894391"></a>

## URCActionContainer::GetPropertyActions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCActionContainer.h, строка 75 · prototype

```
TArray<const URCPropertyAction * > URCActionContainer::GetPropertyActions() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894122)

Комментарий исходника

```
Retrieves all the Property Actions present in this container
```

<a id="sym-894392"></a>

## URCActionContainer::PostEditUndo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCActionContainer.h, строка 80 · prototype

```
void URCActionContainer::PostEditUndo()
```

[Разбор связанной реализации](symbols-0895.md#sym-894128)

Комментарий исходника

```
Called after applying a transaction to the object. Used to broadcast Undo related container changes to UI
```

<a id="sym-894393"></a>

## URCActionContainer::GetParentBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCActionContainer.h, строка 96 · prototype

```
URCBehaviour * URCActionContainer::GetParentBehaviour()
```

[Разбор связанной реализации](symbols-0895.md#sym-894120)

Комментарий исходника

```
Derive the parent Behaviour holding this Action Container
```

<a id="sym-894394"></a>

## URCActionContainer::ForEachAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCActionContainer.h, строка 99 · prototype

```
void URCActionContainer::ForEachAction(TFunctionRef<void (URCAction *)> InActionFunction,bool bInRecursive)
```

[Разбор связанной реализации](symbols-0895.md#sym-894121)

Комментарий исходника

```
Call the given function on all actions of the container.
```

<a id="sym-894395"></a>

## URCActionContainer::UpdateEntityUsage

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCActionContainer.h, строка 101 · prototype

```
void URCActionContainer::UpdateEntityUsage(const URCBehaviour * InBehavior,TMap<FGuid,TSet<UObject * >> & InEntityToBehavior) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894134)

<a id="sym-894396"></a>

## URCActionContainer::AddPropertyAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCActionContainer.h, строка 105 · prototype

```
URCPropertyAction * URCActionContainer::AddPropertyAction(const TSharedRef<const FRemoteControlProperty> InRemoteControlProperty)
```

[Разбор связанной реализации](symbols-0895.md#sym-894125)

Комментарий исходника

```
Add remote control property action
```

<a id="sym-894397"></a>

## URCActionContainer::AddFunctionAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCActionContainer.h, строка 108 · prototype

```
URCFunctionAction * URCActionContainer::AddFunctionAction(const TSharedRef<const FRemoteControlFunction> InRemoteControlFunction)
```

[Разбор связанной реализации](symbols-0895.md#sym-894126)

Комментарий исходника

```
Add remote control property function
```

<a id="sym-894398"></a>

## URCFunctionAction::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCFunctionAction.h, строка 18 · prototype

```
void URCFunctionAction::Execute() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894135)

Комментарий исходника

```
~ Begin URCAction Interface
```

<a id="sym-894399"></a>

## URCPropertyAction::URCPropertyAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCPropertyAction.h, строка 21 · prototype

```
URCPropertyAction::URCPropertyAction()
```

[Разбор связанной реализации](symbols-0895.md#sym-894136)

<a id="sym-894400"></a>

## URCPropertyAction::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCPropertyAction.h, строка 24 · prototype

```
void URCPropertyAction::Execute() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894141)

Комментарий исходника

```
~ Begin URCAction interface
```

<a id="sym-894401"></a>

## URCPropertyAction::UpdateEntityIds

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCPropertyAction.h, строка 25 · prototype

```
void URCPropertyAction::UpdateEntityIds(const TMap<FGuid,FGuid> & InEntityIdMap)
```

[Разбор связанной реализации](symbols-0895.md#sym-894142)

<a id="sym-894402"></a>

## URCPropertyAction::GetProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCPropertyAction.h, строка 29 · prototype

```
FProperty * URCPropertyAction::GetProperty() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894143)

Комментарий исходника

```
Returns the FProperty underlying this Action
```

<a id="sym-894403"></a>

## URCPropertyAction::UpdateValueBasedOnRCProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCPropertyAction.h, строка 32 · prototype

```
void URCPropertyAction::UpdateValueBasedOnRCProperty() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894144)

Комментарий исходника

```
Update the value of this Action with the current value of the RC property it is bound to
```

<a id="sym-894404"></a>

## URCPropertyAction::GetRemoteControlProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCPropertyAction.h, строка 39 · prototype

```
TSharedPtr<FRemoteControlProperty> URCPropertyAction::GetRemoteControlProperty() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894146)

<a id="sym-894405"></a>

## FPropertyIdContainerKey::FPropertyIdContainerKey

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCPropertyIdAction.h, строка 19 · function

```
FPropertyIdContainerKey::FPropertyIdContainerKey()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-894406"></a>

## FPropertyIdContainerKey::FPropertyIdContainerKey

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCPropertyIdAction.h, строка 21 · function

```
FPropertyIdContainerKey::FPropertyIdContainerKey(FName InPropertyId,FName InContainerName)
```

AST · строки 21–24

```
22 Инициализирует — : PropertyId(InPropertyId) , ContainerName(InContainerName)
24 Пустое тело функции.
```

<a id="sym-894407"></a>

## GetTypeHash

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCPropertyIdAction.h, строка 35 · function

```
uint32 GetTypeHash(const FPropertyIdContainerKey & InKey)
```

AST · строки 35–38

```
37 Возвращает HashCombine(GetTypeHash(InKey.PropertyId), GetTypeHash(InKey.ContainerName))
```

<a id="sym-894408"></a>

## FPropertyIdContainerKey::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCPropertyIdAction.h, строка 41 · function

```
bool FPropertyIdContainerKey::operator ==(const FPropertyIdContainerKey & InOtherKey) const
```

AST · строки 41–44

```
43 Возвращает PropertyId == InOtherKey.PropertyId && ContainerName == InOtherKey.ContainerName
```

<a id="sym-894409"></a>

## FPropertyIdContainerKey::operator <

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCPropertyIdAction.h, строка 46 · function

```
bool FPropertyIdContainerKey::operator <(const FPropertyIdContainerKey & InOtherKey) const
```

AST · строки 46–49

```
48 Возвращает PropertyId.Compare(InOtherKey.PropertyId) < 0
```

<a id="sym-894410"></a>

## URCPropertyIdAction::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCPropertyIdAction.h, строка 63 · prototype

```
void URCPropertyIdAction::Execute() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894148)

Комментарий исходника

```
~ BEGIN : URCAction Interface
```

<a id="sym-894411"></a>

## URCPropertyIdAction::UpdateEntityIds

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCPropertyIdAction.h, строка 64 · prototype

```
void URCPropertyIdAction::UpdateEntityIds(const TMap<FGuid,FGuid> & InEntityIdMap)
```

[Разбор связанной реализации](symbols-0895.md#sym-894149)

<a id="sym-894412"></a>

## URCPropertyIdAction::PostLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCPropertyIdAction.h, строка 68 · prototype

```
void URCPropertyIdAction::PostLoad()
```

[Разбор связанной реализации](symbols-0895.md#sym-894150)

Комментарий исходника

```
~ BEGIN : UObject Interface
```

<a id="sym-894413"></a>

## URCPropertyIdAction::PostEditChangeChainProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCPropertyIdAction.h, строка 70 · prototype

```
void URCPropertyIdAction::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0895.md#sym-894151)

<a id="sym-894414"></a>

## URCPropertyIdAction::UpdatePropertyId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCPropertyIdAction.h, строка 74 · prototype

```
void URCPropertyIdAction::UpdatePropertyId()
```

[Разбор связанной реализации](symbols-0895.md#sym-894152)

<a id="sym-894415"></a>

## URCPropertyIdAction::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCPropertyIdAction.h, строка 76 · prototype

```
void URCPropertyIdAction::Initialize()
```

[Разбор связанной реализации](symbols-0895.md#sym-894154)

<a id="sym-894416"></a>

## URCPropertyIdAction::OnEntityUnexposed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Action/RCPropertyIdAction.h, строка 78 · prototype

```
void URCPropertyIdAction::OnEntityUnexposed(URemoteControlPreset * InPreset,const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-0895.md#sym-894155)

<a id="sym-894417"></a>

## URCBehaviourBind::URCBehaviourBind

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Bind/RCBehaviourBind.h, строка 27 · prototype

```
URCBehaviourBind::URCBehaviourBind()
```

[Разбор связанной реализации](symbols-0895.md#sym-894156)

<a id="sym-894418"></a>

## URCBehaviourBind::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Bind/RCBehaviourBind.h, строка 30 · prototype

```
void URCBehaviourBind::Initialize()
```

[Разбор связанной реализации](symbols-0895.md#sym-894157)

Комментарий исходника

```
~ Begin URCBehaviour interface
```

<a id="sym-894419"></a>

## URCBehaviourBind::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Bind/RCBehaviourBind.h, строка 33 · prototype

```
URCAction * URCBehaviourBind::AddAction(const TSharedRef<const FRemoteControlField> InRemoteControlField)
```

[Разбор связанной реализации](symbols-0895.md#sym-894159)

Комментарий исходника

```
Add a Logic action using a remote control field as input
```

<a id="sym-894420"></a>

## URCBehaviourBind::CanHaveActionForField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Bind/RCBehaviourBind.h, строка 36 · prototype

```
bool URCBehaviourBind::CanHaveActionForField(const TSharedPtr<FRemoteControlField> InRemoteControlField) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894160)

Комментарий исходника

```
Whether we can create an action pertaining to a given remote control field for the current behaviour
```

<a id="sym-894421"></a>

## URCBehaviourBind::SupportPropertyId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Bind/RCBehaviourBind.h, строка 39 · function

```
bool URCBehaviourBind::SupportPropertyId() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-894422"></a>

## URCBehaviourBind::CanHaveActionForField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Bind/RCBehaviourBind.h, строка 43 · prototype

```
bool URCBehaviourBind::CanHaveActionForField(URCController * InController,TSharedRef<const FRemoteControlField> InRemoteControlField,const bool bInAllowNumericInputAsStrings)
```

[Разбор связанной реализации](symbols-0895.md#sym-894164)

Комментарий исходника

```
Contains behaviour-independent validation logic for determining whether a Remote Controller property can be bound to a given Controller
```

<a id="sym-894423"></a>

## URCBehaviourBind::CopyPropertyValueToController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Bind/RCBehaviourBind.h, строка 47 · prototype

```
bool URCBehaviourBind::CopyPropertyValueToController(URCController * InController,TSharedRef<const FRemoteControlProperty> InRemoteControlProperty)
```

[Разбор связанной реализации](symbols-0895.md#sym-894166)

Комментарий исходника

```
Transfers the value of a given Remote Control Property to a Controller.
Used for Auto Bind workflow where matching Controller types for bind are automatically created from a given Remote Control Property
```

<a id="sym-894424"></a>

## URCBehaviourBind::AddPropertyBindAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Bind/RCBehaviourBind.h, строка 50 · prototype

```
URCPropertyBindAction * URCBehaviourBind::AddPropertyBindAction(const TSharedRef<const FRemoteControlProperty> InRemoteControlProperty)
```

[Разбор связанной реализации](symbols-0895.md#sym-894158)

Комментарий исходника

```
Add an action specifically for Bind Behaviour
```

<a id="sym-894425"></a>

## URCBehaviourBind::GetPropertyBagTypeFromFieldProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Bind/RCBehaviourBind.h, строка 57 · prototype

```
bool URCBehaviourBind::GetPropertyBagTypeFromFieldProperty(const FProperty * InProperty,EPropertyBagPropertyType & OutPropertyBagType,UObject * & OutStructObject)
```

[Разбор связанной реализации](symbols-0895.md#sym-894165)

Комментарий исходника

```
GetPropertyBagTypeFromFieldProperty

Given a Remote Control Exposed Property type this function determines the appropriate EPropertyBagType and struct object required (if any) 
In the Logic realm we use a single type like (eg: String / Int) to represent various related types (String/Name/Text, Int32, Int64, etc)
For this reason explicit mapping conversion is required between a given FProperty type and the desired Controller (Property Bag) type
```

<a id="sym-894426"></a>

## URCBehaviourBind::AreNumericInputsAllowedAsStrings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Bind/RCBehaviourBind.h, строка 61 · function

```
bool URCBehaviourBind::AreNumericInputsAllowedAsStrings() const
```

AST · строки 61–61

```
61 Возвращает bAllowNumericInputAsStrings
```

<a id="sym-894427"></a>

## URCBehaviourBind::SetAllowNumericInputAsStrings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Bind/RCBehaviourBind.h, строка 62 · function

```
void URCBehaviourBind::SetAllowNumericInputAsStrings(bool Value)
```

Выполняет присваивание bAllowNumericInputAsStrings из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–62

```
62 Записывает в bAllowNumericInputAsStrings значение Value
```

<a id="sym-894428"></a>

## URCBehaviourBindNode::URCBehaviourBindNode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Bind/RCBehaviourBindNode.h, строка 18 · prototype

```
URCBehaviourBindNode::URCBehaviourBindNode()
```

[Разбор связанной реализации](symbols-0895.md#sym-894167)

<a id="sym-894429"></a>

## URCBehaviourBindNode::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Bind/RCBehaviourBindNode.h, строка 22 · prototype

```
bool URCBehaviourBindNode::Execute(URCBehaviour * InBehaviour) const
```

Явное объявление · строки 22–22

```
22 Событие URCBehaviourBindNode::Execute допускает переопределение в Blueprint. Нативная точка реализации — Execute_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0895.md#sym-894168)

<a id="sym-894430"></a>

## URCBehaviourBindNode::IsSupported

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Bind/RCBehaviourBindNode.h, строка 25 · prototype

```
bool URCBehaviourBindNode::IsSupported(URCBehaviour * InBehaviour) const
```

Явное объявление · строки 25–25

```
25 Событие URCBehaviourBindNode::IsSupported допускает переопределение в Blueprint. Нативная точка реализации — IsSupported_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0895.md#sym-894169)

<a id="sym-894431"></a>

## URCBehaviourBindNode::OnPassed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Bind/RCBehaviourBindNode.h, строка 28 · prototype

```
void URCBehaviourBindNode::OnPassed(URCBehaviour * InBehaviour) const
```

Явное объявление · строки 28–28

```
28 Событие URCBehaviourBindNode::OnPassed допускает переопределение в Blueprint. Нативная точка реализации — OnPassed_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0895.md#sym-894171)

<a id="sym-894432"></a>

## URCBehaviourBindNode::GetBehaviourClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Bind/RCBehaviourBindNode.h, строка 30 · prototype

```
UClass * URCBehaviourBindNode::GetBehaviourClass() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894170)

<a id="sym-894433"></a>

## FRCBehaviourCondition::FRCBehaviourCondition

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Conditional/RCBehaviourConditional.h, строка 38 · function

```
FRCBehaviourCondition::FRCBehaviourCondition()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-894434"></a>

## FRCBehaviourCondition::FRCBehaviourCondition

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Conditional/RCBehaviourConditional.h, строка 39 · function

```
FRCBehaviourCondition::FRCBehaviourCondition(const ERCBehaviourConditionType InConditionType,const TObjectPtr<URCVirtualPropertySelfContainer> InComparand)
```

AST · строки 39–40

```
40 Инициализирует — : ConditionType(InConditionType), Comparand(InComparand)
40 Пустое тело функции.
```

<a id="sym-894435"></a>

## URCBehaviourConditional::URCBehaviourConditional

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Conditional/RCBehaviourConditional.h, строка 63 · prototype

```
URCBehaviourConditional::URCBehaviourConditional()
```

[Разбор связанной реализации](symbols-0895.md#sym-894172)

<a id="sym-894436"></a>

## URCBehaviourConditional::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Conditional/RCBehaviourConditional.h, строка 66 · prototype

```
void URCBehaviourConditional::Initialize()
```

[Разбор связанной реализации](symbols-0895.md#sym-894173)

Комментарий исходника

```
~ Begin URCBehaviour interface
```

<a id="sym-894437"></a>

## URCBehaviourConditional::DuplicateAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Conditional/RCBehaviourConditional.h, строка 69 · prototype

```
URCAction * URCBehaviourConditional::DuplicateAction(URCAction * InAction,URCBehaviour * InBehaviour)
```

[Разбор связанной реализации](symbols-0895.md#sym-894174)

Комментарий исходника

```
Duplicates an Action belonging to us into a given target behaviour
```

<a id="sym-894438"></a>

## URCBehaviourConditional::NotifyActionValueChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Conditional/RCBehaviourConditional.h, строка 72 · prototype

```
void URCBehaviourConditional::NotifyActionValueChanged(URCAction * InChangedAction)
```

[Разбор связанной реализации](symbols-0895.md#sym-894180)

Комментарий исходника

```
Called when an action value changed
```

<a id="sym-894439"></a>

## URCBehaviourConditional::OnActionAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Conditional/RCBehaviourConditional.h, строка 78 · prototype

```
void URCBehaviourConditional::OnActionAdded(URCAction * Action,const ERCBehaviourConditionType InConditionType,const TObjectPtr<URCVirtualPropertySelfContainer> InComparand)
```

[Разбор связанной реализации](symbols-0895.md#sym-894175)

Комментарий исходника

```
~ OnActionAdded ~
Invoked after a new condition action has just been created.
Used to link the newly created action with its condition data
```

<a id="sym-894440"></a>

## URCBehaviourConditional::AddConditionalAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Conditional/RCBehaviourConditional.h, строка 81 · prototype

```
URCAction * URCBehaviourConditional::AddConditionalAction(const TSharedRef<const FRemoteControlField> InRemoteControlField,const ERCBehaviourConditionType InConditionType,const TObjectPtr<URCVirtualPropertySelfContainer> InComparand)
```

[Разбор связанной реализации](symbols-0895.md#sym-894176)

Комментарий исходника

```
Add a Logic action using a remote control field as input
```

<a id="sym-894441"></a>

## URCBehaviourConditional::CanHaveActionForField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Conditional/RCBehaviourConditional.h, строка 84 · prototype

```
bool URCBehaviourConditional::CanHaveActionForField(const TSharedPtr<FRemoteControlField> InRemoteControlField) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894178)

Комментарий исходника

```
Whether we can create an action pertaining to a given remote control field for the current behaviour
```

<a id="sym-894442"></a>

## URCBehaviourConditional::SupportPropertyId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Conditional/RCBehaviourConditional.h, строка 87 · function

```
bool URCBehaviourConditional::SupportPropertyId() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–87

```
87 Возвращает true
```

<a id="sym-894443"></a>

## URCBehaviourConditional::GetConditionTypeAsText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Conditional/RCBehaviourConditional.h, строка 90 · prototype

```
FText URCBehaviourConditional::GetConditionTypeAsText(ERCBehaviourConditionType ConditionType) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894179)

Комментарий исходника

```
User-friendly text representation of a condition enum. Used to display comparator info in the Actions table
```

<a id="sym-894444"></a>

## URCBehaviourConditional::ExecuteInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Conditional/RCBehaviourConditional.h, строка 95 · prototype

```
void URCBehaviourConditional::ExecuteInternal(const TSet<TObjectPtr<URCAction>> & InActionsToExecute)
```

[Разбор связанной реализации](symbols-0895.md#sym-894181)

Комментарий исходника

```
Execute all the action if not provided a valid Action otherwise will only execute the given action
```

<a id="sym-894445"></a>

## URCBehaviourConditionalNode::URCBehaviourConditionalNode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Conditional/RCBehaviourConditionalNode.h, строка 18 · prototype

```
URCBehaviourConditionalNode::URCBehaviourConditionalNode()
```

[Разбор связанной реализации](symbols-0895.md#sym-894182)

<a id="sym-894446"></a>

## URCBehaviourConditionalNode::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Conditional/RCBehaviourConditionalNode.h, строка 22 · prototype

```
bool URCBehaviourConditionalNode::Execute(URCBehaviour * InBehaviour) const
```

Явное объявление · строки 22–22

```
22 Событие URCBehaviourConditionalNode::Execute допускает переопределение в Blueprint. Нативная точка реализации — Execute_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0895.md#sym-894183)

<a id="sym-894447"></a>

## URCBehaviourConditionalNode::IsSupported

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Conditional/RCBehaviourConditionalNode.h, строка 25 · prototype

```
bool URCBehaviourConditionalNode::IsSupported(URCBehaviour * InBehaviour) const
```

Явное объявление · строки 25–25

```
25 Событие URCBehaviourConditionalNode::IsSupported допускает переопределение в Blueprint. Нативная точка реализации — IsSupported_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0895.md#sym-894184)

<a id="sym-894448"></a>

## URCBehaviourConditionalNode::OnPassed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Conditional/RCBehaviourConditionalNode.h, строка 28 · prototype

```
void URCBehaviourConditionalNode::OnPassed(URCBehaviour * InBehaviour) const
```

Явное объявление · строки 28–28

```
28 Событие URCBehaviourConditionalNode::OnPassed допускает переопределение в Blueprint. Нативная точка реализации — OnPassed_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0895.md#sym-894186)

<a id="sym-894449"></a>

## URCBehaviourConditionalNode::GetBehaviourClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Conditional/RCBehaviourConditionalNode.h, строка 30 · prototype

```
UClass * URCBehaviourConditionalNode::GetBehaviourClass() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894185)

<a id="sym-894450"></a>

## URCBehaviorSetAssetByPathNodeNew::URCBehaviorSetAssetByPathNodeNew

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathNodeNew.h, строка 17 · prototype

```
URCBehaviorSetAssetByPathNodeNew::URCBehaviorSetAssetByPathNodeNew()
```

[Разбор связанной реализации](symbols-0895.md#sym-894187)

<a id="sym-894451"></a>

## URCBehaviorSetAssetByPathNodeNew::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathNodeNew.h, строка 21 · prototype

```
bool URCBehaviorSetAssetByPathNodeNew::Execute(URCBehaviour * InBehavior) const
```

Явное объявление · строки 21–21

```
21 Событие URCBehaviorSetAssetByPathNodeNew::Execute допускает переопределение в Blueprint. Нативная точка реализации — Execute_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0895.md#sym-894188)

<a id="sym-894452"></a>

## URCBehaviorSetAssetByPathNodeNew::IsSupported

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathNodeNew.h, строка 24 · prototype

```
bool URCBehaviorSetAssetByPathNodeNew::IsSupported(URCBehaviour * InBehavior) const
```

Явное объявление · строки 24–24

```
24 Событие URCBehaviorSetAssetByPathNodeNew::IsSupported допускает переопределение в Blueprint. Нативная точка реализации — IsSupported_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0895.md#sym-894189)

<a id="sym-894453"></a>

## URCBehaviorSetAssetByPathNodeNew::GetBehaviourClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathNodeNew.h, строка 26 · prototype

```
UClass * URCBehaviorSetAssetByPathNodeNew::GetBehaviourClass() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894190)

<a id="sym-894454"></a>

## URCBehaviourSetAssetByPathNode::URCBehaviourSetAssetByPathNode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathNode.h, строка 17 · prototype

```
URCBehaviourSetAssetByPathNode::URCBehaviourSetAssetByPathNode()
```

[Разбор связанной реализации](symbols-0895.md#sym-894191)

<a id="sym-894455"></a>

## URCBehaviourSetAssetByPathNode::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathNode.h, строка 21 · prototype

```
bool URCBehaviourSetAssetByPathNode::Execute(URCBehaviour * InBehaviour) const
```

Явное объявление · строки 21–21

```
21 Событие URCBehaviourSetAssetByPathNode::Execute допускает переопределение в Blueprint. Нативная точка реализации — Execute_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0895.md#sym-894192)

<a id="sym-894456"></a>

## URCBehaviourSetAssetByPathNode::IsSupported

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathNode.h, строка 24 · prototype

```
bool URCBehaviourSetAssetByPathNode::IsSupported(URCBehaviour * InBehaviour) const
```

Явное объявление · строки 24–24

```
24 Событие URCBehaviourSetAssetByPathNode::IsSupported допускает переопределение в Blueprint. Нативная точка реализации — IsSupported_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0895.md#sym-894193)

<a id="sym-894457"></a>

## URCBehaviourSetAssetByPathNode::GetBehaviourClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathNode.h, строка 26 · prototype

```
UClass * URCBehaviourSetAssetByPathNode::GetBehaviourClass() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894194)

<a id="sym-894458"></a>

## FRCAssetPathElementNew::FRCAssetPathElementNew

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviorNew.h, строка 34 · function

```
FRCAssetPathElementNew::FRCAssetPathElementNew()
```

AST · строки 34–37

```
35 Инициализирует — : bIsInput(false) , Path(TEXT(""))
37 Пустое тело функции.
```

<a id="sym-894459"></a>

## FRCAssetPathElementNew::FRCAssetPathElementNew

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviorNew.h, строка 39 · function

```
FRCAssetPathElementNew::FRCAssetPathElementNew(bool bInIsInput,const FString & InPath)
```

AST · строки 39–42

```
40 Инициализирует — : bIsInput(bInIsInput) , Path(InPath)
42 Пустое тело функции.
```

<a id="sym-894460"></a>

## FRCSetAssetPathNew::FRCSetAssetPathNew

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviorNew.h, строка 57 · function

```
FRCSetAssetPathNew::FRCSetAssetPathNew()
```

Передаёт управление AssetPath.AddDefaulted без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–61

```
60 Вызывает AssetPath.AddDefaulted()
```

<a id="sym-894461"></a>

## FRCSetAssetPathNew::~FRCSetAssetPathNew

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviorNew.h, строка 62 · prototype

```
FRCSetAssetPathNew::~FRCSetAssetPathNew()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-894462"></a>

## FRCSetAssetPathNew::FRCSetAssetPathNew

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviorNew.h, строка 63 · prototype

```
FRCSetAssetPathNew::FRCSetAssetPathNew(const FRCSetAssetPathNew &)
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-894463"></a>

## FRCSetAssetPathNew::FRCSetAssetPathNew

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviorNew.h, строка 64 · prototype

```
FRCSetAssetPathNew::FRCSetAssetPathNew(FRCSetAssetPathNew &&)
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-894464"></a>

## FRCSetAssetPathNew::operator =

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviorNew.h, строка 65 · prototype

```
FRCSetAssetPathNew & FRCSetAssetPathNew::operator =(const FRCSetAssetPathNew &)
```

Явное объявление · строки 65–65

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-894465"></a>

## FRCSetAssetPathNew::operator =

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviorNew.h, строка 66 · prototype

```
FRCSetAssetPathNew & FRCSetAssetPathNew::operator =(FRCSetAssetPathNew &&)
```

Явное объявление · строки 66–66

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-894466"></a>

## URCSetAssetByPathBehaviorNew::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviorNew.h, строка 92 · prototype

```
void URCSetAssetByPathBehaviorNew::Initialize()
```

[Разбор связанной реализации](symbols-0895.md#sym-894196)

Комментарий исходника

```
Add default entries to the path.
```

<a id="sym-894467"></a>

## URCSetAssetByPathBehaviorNew::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviorNew.h, строка 94 · prototype

```
URCAction * URCSetAssetByPathBehaviorNew::AddAction(const TSharedRef<const FRemoteControlField> InRemoteControlField)
```

[Разбор связанной реализации](symbols-0895.md#sym-894197)

Комментарий исходника

```
Add a Logic action using a remote control field as input
```

<a id="sym-894468"></a>

## URCSetAssetByPathBehaviorNew::SupportPropertyId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviorNew.h, строка 95 · function

```
bool URCSetAssetByPathBehaviorNew::SupportPropertyId() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 95–95

```
95 Возвращает false
```

<a id="sym-894469"></a>

## URCSetAssetByPathBehaviorNew::CanHaveActionForField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviorNew.h, строка 98 · prototype

```
bool URCSetAssetByPathBehaviorNew::CanHaveActionForField(const TSharedPtr<FRemoteControlField> InRemoteControlField) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894198)

<a id="sym-894470"></a>

## URCSetAssetByPathBehaviorNew::GetCurrentPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviorNew.h, строка 103 · prototype

```
FString URCSetAssetByPathBehaviorNew::GetCurrentPath() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894199)

Комментарий исходника

```
Returns the Path as the completed version, including Token Inputs.
```

<a id="sym-894471"></a>

## URCSetAssetByPathBehaviorNew::GetPathElements

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviorNew.h, строка 109 · prototype

```
TArray<FRCSetAssetByPathBehaviorNewPathElement> URCSetAssetByPathBehaviorNew::GetPathElements() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894200)

Комментарий исходника

```
Returns an array of path elements, indicating whether the element was sourced from a controller and 
the controller itself, if it is still valid.
```

<a id="sym-894472"></a>

## URCSetAssetByPathBehaviorNew::RefreshPathArray

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviorNew.h, строка 112 · prototype

```
void URCSetAssetByPathBehaviorNew::RefreshPathArray()
```

[Разбор связанной реализации](symbols-0895.md#sym-894201)

Комментарий исходника

```
Called whenever a change has occured in the Slate
```

<a id="sym-894473"></a>

## URCSetAssetByPathBehaviorNew::AddPropertyBindAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviorNew.h, строка 115 · prototype

```
URCSetAssetByPathActionNew * URCSetAssetByPathBehaviorNew::AddPropertyBindAction(const TSharedRef<const FRemoteControlProperty> InRemoteControlProperty)
```

[Разбор связанной реализации](symbols-0895.md#sym-894195)

Комментарий исходника

```
Add an action specifically for Set Asset By Path Behaviour
```

<a id="sym-894474"></a>

## FPendingFileRequest::FPendingFileRequest

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.h, строка 31 · function

```
FPendingFileRequest::FPendingFileRequest(const FString & InFileName=FString (TEXT ("")))
```

AST · строки 31–34

```
32 Инициализирует — : FileName(InFileName)
33 Пустое тело функции.
```

<a id="sym-894475"></a>

## FPendingFileRequest::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.h, строка 39 · function

```
bool FPendingFileRequest::operator ==(const FPendingFileRequest & Other) const
```

Результат определяет оператор == для левого операнда FileName и правого операнда Other.FileName.

AST · строки 39–42

```
41 Возвращает FileName == Other.FileName
```

<a id="sym-894476"></a>

## FRCAssetPathElement::FRCAssetPathElement

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.h, строка 53 · function

```
FRCAssetPathElement::FRCAssetPathElement()
```

AST · строки 53–56

```
54 Инициализирует — : bIsInput(false) , Path(TEXT(""))
56 Пустое тело функции.
```

<a id="sym-894477"></a>

## FRCAssetPathElement::FRCAssetPathElement

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.h, строка 58 · function

```
FRCAssetPathElement::FRCAssetPathElement(bool bInIsInput,const FString & InPath)
```

AST · строки 58–61

```
59 Инициализирует — : bIsInput(bInIsInput) , Path(InPath)
61 Пустое тело функции.
```

<a id="sym-894478"></a>

## FRCSetAssetPath::FRCSetAssetPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.h, строка 78 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FRCSetAssetPath::FRCSetAssetPath()
```

Передаёт управление AssetPath.AddDefaulted без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–82

```
81 Вызывает AssetPath.AddDefaulted()
```

<a id="sym-894479"></a>

## FRCSetAssetPath::~FRCSetAssetPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.h, строка 83 · prototype

```
FRCSetAssetPath::~FRCSetAssetPath()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-894480"></a>

## FRCSetAssetPath::FRCSetAssetPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.h, строка 84 · prototype

```
FRCSetAssetPath::FRCSetAssetPath(const FRCSetAssetPath &)
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-894481"></a>

## FRCSetAssetPath::FRCSetAssetPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.h, строка 85 · prototype

```
FRCSetAssetPath::FRCSetAssetPath(FRCSetAssetPath &&)
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-894482"></a>

## FRCSetAssetPath::operator =

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.h, строка 86 · prototype

```
FRCSetAssetPath & FRCSetAssetPath::operator =(const FRCSetAssetPath &)
```

Явное объявление · строки 86–86

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-894483"></a>

## FRCSetAssetPath::operator =

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.h, строка 87 · prototype

```
FRCSetAssetPath & FRCSetAssetPath::operator =(FRCSetAssetPath &&)
```

Явное объявление · строки 87–87

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-894484"></a>

## URCSetAssetByPathBehaviour::URCSetAssetByPathBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.h, строка 108 · prototype

```
URCSetAssetByPathBehaviour::URCSetAssetByPathBehaviour()
```

[Разбор связанной реализации](symbols-0895.md#sym-894202)

<a id="sym-894485"></a>

## URCSetAssetByPathBehaviour::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.h, строка 111 · prototype

```
void URCSetAssetByPathBehaviour::Initialize()
```

[Разбор связанной реализации](symbols-0895.md#sym-894203)

Комментарий исходника

```
~ Begin URCBehaviour interface
```

<a id="sym-894486"></a>

## URCSetAssetByPathBehaviour::SupportPropertyId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.h, строка 112 · function

```
bool URCSetAssetByPathBehaviour::SupportPropertyId() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 112–112

```
112 Возвращает false
```

<a id="sym-894487"></a>

## URCSetAssetByPathBehaviour::UpdateEntityIds

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.h, строка 113 · prototype

```
void URCSetAssetByPathBehaviour::UpdateEntityIds(const TMap<FGuid,FGuid> & InEntityIdMap)
```

[Разбор связанной реализации](symbols-0895.md#sym-894204)

<a id="sym-894488"></a>

## URCSetAssetByPathBehaviour::PostLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.h, строка 116 · prototype

```
void URCSetAssetByPathBehaviour::PostLoad()
```

[Разбор связанной реализации](symbols-0895.md#sym-894205)

<a id="sym-894489"></a>

## URCSetAssetByPathBehaviour::SetAssetByPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.h, строка 119 · prototype

```
bool URCSetAssetByPathBehaviour::SetAssetByPath(const FString & AssetPath,const FString & DefaultString)
```

[Разбор связанной реализации](symbols-0895.md#sym-894206)

Комментарий исходника

```
Given an Input Path, sets the Target Exposed Property to the Asset.
```

<a id="sym-894490"></a>

## URCSetAssetByPathBehaviour::GetSupportedClasses

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.h, строка 122 · prototype

```
TArray<UClass * > URCSetAssetByPathBehaviour::GetSupportedClasses() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894214)

Комментарий исходника

```
List of Supported Assets SetAssetByPath Logic Behaviour can set and change.
```

<a id="sym-894491"></a>

## URCSetAssetByPathBehaviour::GetCurrentPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.h, строка 125 · prototype

```
FString URCSetAssetByPathBehaviour::GetCurrentPath()
```

[Разбор связанной реализации](symbols-0895.md#sym-894215)

Комментарий исходника

```
Returns the Path as the completed version, including Token Inputs.
```

<a id="sym-894492"></a>

## URCSetAssetByPathBehaviour::SetTargetEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.h, строка 128 · prototype

```
void URCSetAssetByPathBehaviour::SetTargetEntity(const TSharedPtr<const FRemoteControlEntity> & InEntity)
```

[Разбор связанной реализации](symbols-0895.md#sym-894216)

Комментарий исходника

```
Sets the target entity upon which the asset will be set upon.
```

<a id="sym-894493"></a>

## URCSetAssetByPathBehaviour::GetTargetEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.h, строка 131 · prototype

```
TWeakPtr<const FRemoteControlEntity> URCSetAssetByPathBehaviour::GetTargetEntity() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894217)

Комментарий исходника

```
Returns a Pointer to the current Target Entity
```

<a id="sym-894494"></a>

## URCSetAssetByPathBehaviour::GetTargetEntityId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.h, строка 134 · prototype

```
const FGuid & URCSetAssetByPathBehaviour::GetTargetEntityId() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894218)

Комментарий исходника

```
Returns the current Target Entity Id
```

<a id="sym-894495"></a>

## URCSetAssetByPathBehaviour::UpdateTargetEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.h, строка 137 · prototype

```
void URCSetAssetByPathBehaviour::UpdateTargetEntity()
```

[Разбор связанной реализации](symbols-0895.md#sym-894225)

Комментарий исходника

```
Auxiliary Function to apply to update the Target Texture
```

<a id="sym-894496"></a>

## URCSetAssetByPathBehaviour::RefreshPathArray

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.h, строка 140 · prototype

```
void URCSetAssetByPathBehaviour::RefreshPathArray()
```

[Разбор связанной реализации](symbols-0895.md#sym-894226)

Комментарий исходника

```
Called whenever a change has occured in the Slate
```

<a id="sym-894497"></a>

## URCSetAssetByPathBehaviour::SetInternalAsset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.h, строка 169 · prototype

```
bool URCSetAssetByPathBehaviour::SetInternalAsset(UObject * SetterObject)
```

[Разбор связанной реализации](symbols-0895.md#sym-894211)

Комментарий исходника

```
Auxiliary Function which sets the given SetterObject Asset onto the Exposed Asset with the given PropertyString name.
```

<a id="sym-894498"></a>

## URCSetAssetByPathBehaviour::SetExternalAsset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.h, строка 172 · prototype

```
bool URCSetAssetByPathBehaviour::SetExternalAsset(FString InExternalPath)
```

[Разбор связанной реализации](symbols-0895.md#sym-894219)

Комментарий исходника

```
Given an External Path towards a external location, loads the asset associated and places it onto an object
```

<a id="sym-894499"></a>

## URCSetAssetByPathBehaviour::SetTextureAsset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.h, строка 175 · prototype

```
bool URCSetAssetByPathBehaviour::SetTextureAsset(TSharedPtr<FRemoteControlProperty> InRemoteControlPropertyPtr,UTexture * InObject)
```

[Разбор связанной реализации](symbols-0895.md#sym-894224)

Комментарий исходника

```
Auxiliary Function to apply a Texture onto a given Property
```

<a id="sym-894500"></a>

## URCSetAssetByPathBehaviour::SetTextureFromPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.h, строка 178 · prototype

```
bool URCSetAssetByPathBehaviour::SetTextureFromPath(TSharedPtr<FRemoteControlProperty> TexturePtr,FString & FileName)
```

[Разбор связанной реализации](symbols-0895.md#sym-894227)

Комментарий исходника

```
Auxiliary Function to apply a Texture onto a given Property
```

<a id="sym-894501"></a>

## URCSetAssetByPathBehaviour::ReadFileHttpHandler

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/Path/RCSetAssetByPathBehaviour.h, строка 181 · prototype

```
void URCSetAssetByPathBehaviour::ReadFileHttpHandler(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,TSharedPtr<FRemoteControlProperty> InRCPropertyToSet)
```

[Разбор связанной реализации](symbols-0895.md#sym-894228)

Комментарий исходника

```
Http Request Process Handler
```

<a id="sym-894502"></a>

## URCBehaviourOnValueChangedNode::URCBehaviourOnValueChangedNode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RCBehaviourOnValueChangedNode.h, строка 20 · prototype

```
URCBehaviourOnValueChangedNode::URCBehaviourOnValueChangedNode()
```

[Разбор связанной реализации](symbols-0895.md#sym-894229)

<a id="sym-894503"></a>

## URCBehaviourOnValueChangedNode::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RCBehaviourOnValueChangedNode.h, строка 24 · prototype

```
bool URCBehaviourOnValueChangedNode::Execute(URCBehaviour * InBehaviour) const
```

Явное объявление · строки 24–24

```
24 Событие URCBehaviourOnValueChangedNode::Execute допускает переопределение в Blueprint. Нативная точка реализации — Execute_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0895.md#sym-894230)

<a id="sym-894504"></a>

## URCBehaviourOnValueChangedNode::IsSupported

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RCBehaviourOnValueChangedNode.h, строка 27 · prototype

```
bool URCBehaviourOnValueChangedNode::IsSupported(URCBehaviour * InBehaviour) const
```

Явное объявление · строки 27–27

```
27 Событие URCBehaviourOnValueChangedNode::IsSupported допускает переопределение в Blueprint. Нативная точка реализации — IsSupported_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0895.md#sym-894231)

<a id="sym-894505"></a>

## URCBehaviourRangeMapNode::URCBehaviourRangeMapNode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RangeMap/RCBehaviourRangeMapNode.h, строка 18 · prototype

```
URCBehaviourRangeMapNode::URCBehaviourRangeMapNode()
```

[Разбор связанной реализации](symbols-0895.md#sym-894232)

<a id="sym-894506"></a>

## URCBehaviourRangeMapNode::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RangeMap/RCBehaviourRangeMapNode.h, строка 22 · prototype

```
bool URCBehaviourRangeMapNode::Execute(URCBehaviour * InBehaviour) const
```

Явное объявление · строки 22–22

```
22 Событие URCBehaviourRangeMapNode::Execute допускает переопределение в Blueprint. Нативная точка реализации — Execute_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0895.md#sym-894233)

<a id="sym-894507"></a>

## URCBehaviourRangeMapNode::IsSupported

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RangeMap/RCBehaviourRangeMapNode.h, строка 25 · prototype

```
bool URCBehaviourRangeMapNode::IsSupported(URCBehaviour * InBehaviour) const
```

Явное объявление · строки 25–25

```
25 Событие URCBehaviourRangeMapNode::IsSupported допускает переопределение в Blueprint. Нативная точка реализации — IsSupported_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0895.md#sym-894234)

<a id="sym-894508"></a>

## URCBehaviourRangeMapNode::OnPassed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RangeMap/RCBehaviourRangeMapNode.h, строка 28 · prototype

```
void URCBehaviourRangeMapNode::OnPassed(URCBehaviour * InBehaviour) const
```

Явное объявление · строки 28–28

```
28 Событие URCBehaviourRangeMapNode::OnPassed допускает переопределение в Blueprint. Нативная точка реализации — OnPassed_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0895.md#sym-894236)

<a id="sym-894509"></a>

## URCBehaviourRangeMapNode::GetBehaviourClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RangeMap/RCBehaviourRangeMapNode.h, строка 30 · prototype

```
UClass * URCBehaviourRangeMapNode::GetBehaviourClass() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894235)

<a id="sym-894510"></a>

## FRCRangeMapInput::FRCRangeMapInput

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.h, строка 17 · function

```
FRCRangeMapInput::FRCRangeMapInput()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-894511"></a>

## FRCRangeMapInput::FRCRangeMapInput

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.h, строка 18 · function

```
FRCRangeMapInput::FRCRangeMapInput(URCVirtualPropertySelfContainer * InSelfContainer,URCVirtualPropertySelfContainer * InPropertyValue)
```

AST · строки 18–21

```
19 Инициализирует — : InputProperty(InSelfContainer), PropertyValue(InPropertyValue)
20 Пустое тело функции.
```

<a id="sym-894512"></a>

## FRCRangeMapInput::GetInputValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.h, строка 32 · prototype

```
bool FRCRangeMapInput::GetInputValue(double & OutValue) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894243)

Комментарий исходника

```
Returns the Step value from the virtual property, safely
```

<a id="sym-894513"></a>

## FRCRangeMapInput::SetInputValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.h, строка 35 · prototype

```
bool FRCRangeMapInput::SetInputValue(double InValue) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894242)

Комментарий исходника

```
Set the Step value for the virtual property, return true if successful
```

<a id="sym-894514"></a>

## URCRangeMapBehaviour::URCRangeMapBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.h, строка 56 · prototype

```
URCRangeMapBehaviour::URCRangeMapBehaviour()
```

[Разбор связанной реализации](symbols-0895.md#sym-894237)

<a id="sym-894515"></a>

## URCRangeMapBehaviour::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.h, строка 59 · prototype

```
void URCRangeMapBehaviour::Initialize()
```

[Разбор связанной реализации](symbols-0895.md#sym-894238)

Комментарий исходника

```
~ Begin URCBehaviour interface
```

<a id="sym-894516"></a>

## URCRangeMapBehaviour::DuplicateAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.h, строка 62 · prototype

```
URCAction * URCRangeMapBehaviour::DuplicateAction(URCAction * InAction,URCBehaviour * InBehaviour)
```

[Разбор связанной реализации](symbols-0895.md#sym-894249)

Комментарий исходника

```
Duplicates an Action belonging to us into a given target behaviour
```

<a id="sym-894517"></a>

## URCRangeMapBehaviour::NotifyActionValueChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.h, строка 65 · prototype

```
void URCRangeMapBehaviour::NotifyActionValueChanged(URCAction * InChangedAction)
```

[Разбор связанной реализации](symbols-0895.md#sym-894245)

Комментарий исходника

```
Called when an action value changed
```

<a id="sym-894518"></a>

## URCRangeMapBehaviour::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.h, строка 69 · prototype

```
void URCRangeMapBehaviour::Refresh()
```

[Разбор связанной реализации](symbols-0895.md#sym-894240)

Комментарий исходника

```
Refresh function being called whenever either the Controller or the Properties of the Behaviour Details Panel change
```

<a id="sym-894519"></a>

## URCRangeMapBehaviour::OnActionAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.h, строка 72 · prototype

```
void URCRangeMapBehaviour::OnActionAdded(URCAction * Action,URCVirtualPropertySelfContainer * InPropertyValue)
```

[Разбор связанной реализации](symbols-0895.md#sym-894252)

Комментарий исходника

```
Called whenever a new action is added into the ActionContainer. Will add a FRCRangeMapInput into RangeMapActionContainer corresponding to the Action.
```

<a id="sym-894520"></a>

## URCRangeMapBehaviour::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.h, строка 75 · prototype

```
URCAction * URCRangeMapBehaviour::AddAction(const TSharedRef<const FRemoteControlField> InRemoteControlField)
```

[Разбор связанной реализации](symbols-0895.md#sym-894250)

Комментарий исходника

```
Adds an Action to the ActionContainer, whilst making sure that it is unique.
```

<a id="sym-894521"></a>

## URCRangeMapBehaviour::CanHaveActionForField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.h, строка 78 · prototype

```
bool URCRangeMapBehaviour::CanHaveActionForField(const TSharedPtr<FRemoteControlField> InRemoteControlField) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894255)

Комментарий исходника

```
Checks whether or not one of the following fields can be added to the AddAction Menu. Makes sure they're unique.
```

<a id="sym-894522"></a>

## URCRangeMapBehaviour::SupportPropertyId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.h, строка 81 · function

```
bool URCRangeMapBehaviour::SupportPropertyId() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 81–81

```
81 Возвращает false
```

<a id="sym-894523"></a>

## URCRangeMapBehaviour::GetValueForAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.h, строка 84 · prototype

```
bool URCRangeMapBehaviour::GetValueForAction(const URCAction * InAction,double & OutValue)
```

[Разбор связанной реализации](symbols-0895.md#sym-894244)

Комментарий исходника

```
Returns the Step value associated with a given Action
```

<a id="sym-894524"></a>

## URCRangeMapBehaviour::ExecuteInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.h, строка 89 · prototype

```
void URCRangeMapBehaviour::ExecuteInternal(const TSet<TObjectPtr<URCAction>> & InActionsToExecute)
```

[Разбор связанной реализации](symbols-0895.md#sym-894246)

Комментарий исходника

```
Execute all the action if not provided a valid Action otherwise will only execute the given action
```

<a id="sym-894525"></a>

## URCRangeMapBehaviour::IsSupportedActionLerpType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.h, строка 104 · prototype

```
bool URCRangeMapBehaviour::IsSupportedActionLerpType(TObjectPtr<URCAction> InAction) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894239)

Комментарий исходника

```
Boolean Function to help differentiate Custom Actions
```

<a id="sym-894526"></a>

## URCRangeMapBehaviour::GetNearestActionByThreshold

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.h, строка 107 · prototype

```
bool URCRangeMapBehaviour::GetNearestActionByThreshold(TTuple<URCAction *,bool> & OutTuple)
```

[Разбор связанной реализации](symbols-0895.md#sym-894241)

Комментарий исходника

```
Return the nearest Action and whether or not the distance between is less than the threshold.
```

<a id="sym-894527"></a>

## URCRangeMapBehaviour::GetLerpActions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.h, строка 110 · prototype

```
void URCRangeMapBehaviour::GetLerpActions(TMap<FGuid,TArray<URCAction * >> & OutNumericActionsByField,const TSet<TObjectPtr<URCAction>> & InActionsToExecute)
```

[Разбор связанной реализации](symbols-0895.md#sym-894247)

Комментарий исходника

```
Returns a Map of Numeric Actions, mapped by a double value, bound to a given FieldId
```

<a id="sym-894528"></a>

## URCRangeMapBehaviour::GetRangeValuePairsForLerp

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.h, строка 113 · prototype

```
bool URCRangeMapBehaviour::GetRangeValuePairsForLerp(TMap<FGuid,TTuple<URCAction *,URCAction * >> & OutPairs,const TSet<TObjectPtr<URCAction>> & InActionsToExecute)
```

[Разбор связанной реализации](symbols-0895.md#sym-894253)

Комментарий исходника

```
Gives out all pairs per Unique Exposed Field, which are applicable for Lerp.
```

<a id="sym-894529"></a>

## URCRangeMapBehaviour::GetNonLerpActions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.h, строка 116 · prototype

```
TMap<double,URCAction * > URCRangeMapBehaviour::GetNonLerpActions()
```

[Разбор связанной реализации](symbols-0895.md#sym-894254)

Комментарий исходника

```
Gives out all Actions which do not fall under as being able to Lerp. Used for Executing them based on Threshold and Distance
```

<a id="sym-894530"></a>

## URCRangeMapBehaviour::ApplyLerpOnStruct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.h, строка 119 · prototype

```
void URCRangeMapBehaviour::ApplyLerpOnStruct(const FRCRangeMapInput * MinRangeInput,const FRCRangeMapInput * MaxRangeInput,const double & InputAlpha,const FGuid & FieldId)
```

[Разбор связанной реализации](symbols-0895.md#sym-894256)

Комментарий исходника

```
Auxiliary Function used to calculate and apply the Lerp on Structs, like FVectors or FRotators.
```

<a id="sym-894531"></a>

## URCRangeMapBehaviour::IsActionUnique

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/Builtin/RangeMap/RCRangeMapBehaviour.h, строка 122 · prototype

```
bool URCRangeMapBehaviour::IsActionUnique(const TSharedRef<const FRemoteControlField> InRemoteControlField,const double & InValue,const TSet<TObjectPtr<URCAction>> & InActions)
```

[Разбор связанной реализации](symbols-0895.md#sym-894257)

Комментарий исходника

```
Returns whether or not an Action created with a given RemoteControlField can be considered unique.
```

<a id="sym-894532"></a>

## URCBehaviour::URCBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviour.h, строка 37 · prototype

```
URCBehaviour::URCBehaviour()
```

[Разбор связанной реализации](symbols-0895.md#sym-894258)

<a id="sym-894533"></a>

## URCBehaviour::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviour.h, строка 40 · function

```
void URCBehaviour::Initialize()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-894534"></a>

## URCBehaviour::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviour.h, строка 43 · prototype

```
void URCBehaviour::Execute()
```

[Разбор связанной реализации](symbols-0895.md#sym-894259)

Комментарий исходника

```
Execute the behaviour
```

<a id="sym-894535"></a>

## URCBehaviour::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviour.h, строка 46 · prototype

```
URCAction * URCBehaviour::AddAction()
```

[Разбор связанной реализации](symbols-0895.md#sym-894261)

Комментарий исходника

```
Add a Logic action as an identity action.
```

<a id="sym-894536"></a>

## URCBehaviour::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviour.h, строка 49 · prototype

```
URCAction * URCBehaviour::AddAction(FName InFieldId)
```

[Разбор связанной реализации](symbols-0895.md#sym-894262)

Комментарий исходника

```
Add a Logic action as an identity action.
```

<a id="sym-894537"></a>

## URCBehaviour::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviour.h, строка 52 · prototype

```
URCAction * URCBehaviour::AddAction(const TSharedRef<const FRemoteControlField> InRemoteControlField)
```

[Разбор связанной реализации](symbols-0895.md#sym-894263)

Комментарий исходника

```
Add a Logic action using a remote control field as input
```

<a id="sym-894538"></a>

## URCBehaviour::DuplicateAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviour.h, строка 55 · prototype

```
URCAction * URCBehaviour::DuplicateAction(URCAction * InAction,URCBehaviour * InBehaviour)
```

[Разбор связанной реализации](symbols-0895.md#sym-894264)

Комментарий исходника

```
Duplicates an Action belonging to us into a given target behaviour
```

<a id="sym-894539"></a>

## URCBehaviour::GetNumActions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviour.h, строка 58 · prototype

```
int32 URCBehaviour::GetNumActions() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894265)

Комментарий исходника

```
Get number of action associated with behaviour
```

<a id="sym-894540"></a>

## URCBehaviour::HasAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviour.h, строка 60 · prototype

```
bool URCBehaviour::HasAction(const URCAction * InAction) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894266)

<a id="sym-894541"></a>

## URCBehaviour::CanHaveActionForField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviour.h, строка 63 · prototype

```
bool URCBehaviour::CanHaveActionForField(const TSharedPtr<FRemoteControlField> InRemoteControlField) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894267)

Комментарий исходника

```
Whether we can create an action pertaining to a given remote control field for the current behaviour
```

<a id="sym-894542"></a>

## URCBehaviour::SupportPropertyId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviour.h, строка 66 · function

```
bool URCBehaviour::SupportPropertyId() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–66

```
66 Возвращает true
```

<a id="sym-894543"></a>

## URCBehaviour::GetOverrideBehaviourBlueprintClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviour.h, строка 71 · prototype

```
UClass * URCBehaviour::GetOverrideBehaviourBlueprintClass() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894268)

Комментарий исходника

```
Return blueprint class associated with behaviour if exists
```

<a id="sym-894544"></a>

## URCBehaviour::GetBlueprint

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviour.h, строка 77 · prototype

```
UBlueprint * URCBehaviour::GetBlueprint() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894269)

Комментарий исходника

```
Return blueprint instance associated with behaviour if exists
```

<a id="sym-894545"></a>

## URCBehaviour::SetOverrideBehaviourBlueprintClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviour.h, строка 83 · prototype

```
void URCBehaviour::SetOverrideBehaviourBlueprintClass(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-0895.md#sym-894270)

Комментарий исходника

```
Set blueprint class for this behaviour
```

<a id="sym-894546"></a>

## URCBehaviour::GetDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviour.h, строка 87 · prototype

```
const FText & URCBehaviour::GetDisplayName()
```

[Разбор связанной реализации](symbols-0895.md#sym-894274)

Комментарий исходника

```
Get Display Name for this Behaviour
```

<a id="sym-894547"></a>

## URCBehaviour::GetBehaviorDescription

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviour.h, строка 90 · prototype

```
const FText & URCBehaviour::GetBehaviorDescription()
```

[Разбор связанной реализации](symbols-0895.md#sym-894275)

Комментарий исходника

```
Get Description for this Behaviour
```

<a id="sym-894548"></a>

## URCBehaviour::UpdateEntityIds

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviour.h, строка 97 · prototype

```
void URCBehaviour::UpdateEntityIds(const TMap<FGuid,FGuid> & InEntityIdMap)
```

[Разбор связанной реализации](symbols-0895.md#sym-894276)

Комментарий исходника

```
@brief Called internally when entity Ids are renewed.
@param InEntityIdMap Map of old Id to new Id.
```

<a id="sym-894549"></a>

## URCBehaviour::NotifyActionValueChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviour.h, строка 100 · function

```
void URCBehaviour::NotifyActionValueChanged(URCAction * InChangedAction)
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-894550"></a>

## URCBehaviour::GetBehaviourNode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviour.h, строка 107 · prototype

```
URCBehaviourNode * URCBehaviour::GetBehaviourNode()
```

[Разбор связанной реализации](symbols-0895.md#sym-894271)

Комментарий исходника

```
It created the node if it called first time
If BehaviourNodeClass changes it creates new instance
Or just return cached one
```

<a id="sym-894551"></a>

## URCBehaviour::UpdateEntityUsage

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviour.h, строка 109 · prototype

```
void URCBehaviour::UpdateEntityUsage(const URCController * InController,TMap<FGuid,TSet<UObject * >> & InEntityToBehavior) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894272)

<a id="sym-894552"></a>

## URCBehaviour::ExecuteInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviour.h, строка 113 · prototype

```
void URCBehaviour::ExecuteInternal(const TSet<TObjectPtr<URCAction>> & InActionsToExecute)
```

[Разбор связанной реализации](symbols-0895.md#sym-894273)

Комментарий исходника

```
Execute all the action if not provided a valid Action otherwise will only execute the given action
```

<a id="sym-894553"></a>

## URCBehaviour::ExecuteSingleAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviour.h, строка 116 · prototype

```
void URCBehaviour::ExecuteSingleAction(URCAction * InAction)
```

[Разбор связанной реализации](symbols-0895.md#sym-894260)

Комментарий исходника

```
Execute the given Action
```

<a id="sym-894554"></a>

## URCBehaviourBlueprintNode::IsSupported

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviourBlueprintNode.h, строка 18 · prototype

```
bool URCBehaviourBlueprintNode::IsSupported(URCBehaviour * InBehaviour) const
```

Явное объявление · строки 18–18

```
18 Событие URCBehaviourBlueprintNode::IsSupported допускает переопределение в Blueprint. Нативная точка реализации — IsSupported_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0895.md#sym-894280)

<a id="sym-894555"></a>

## URCBehaviourBlueprintNode::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviourBlueprintNode.h, строка 21 · prototype

```
bool URCBehaviourBlueprintNode::Execute(URCBehaviour * InBehaviour) const
```

Явное объявление · строки 21–21

```
21 Событие URCBehaviourBlueprintNode::Execute допускает переопределение в Blueprint. Нативная точка реализации — Execute_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0895.md#sym-894278)

<a id="sym-894556"></a>

## URCBehaviourBlueprintNode::PreExecute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviourBlueprintNode.h, строка 24 · prototype

```
void URCBehaviourBlueprintNode::PreExecute(URCBehaviour * InBehaviour) const
```

Явное объявление · строки 24–24

```
24 Событие URCBehaviourBlueprintNode::PreExecute допускает переопределение в Blueprint. Нативная точка реализации — PreExecute_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0895.md#sym-894279)

<a id="sym-894557"></a>

## URCBehaviourBlueprintNode::OnPassed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviourBlueprintNode.h, строка 27 · prototype

```
void URCBehaviourBlueprintNode::OnPassed(URCBehaviour * InBehaviour) const
```

Явное объявление · строки 27–27

```
27 Событие URCBehaviourBlueprintNode::OnPassed допускает переопределение в Blueprint. Нативная точка реализации — OnPassed_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0895.md#sym-894281)

<a id="sym-894558"></a>

## URCBehaviourNode::IsSupported

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviourNode.h, строка 26 · prototype

```
bool URCBehaviourNode::IsSupported(URCBehaviour * InBehaviour) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894284)

Комментарий исходника

```
Whether node supported based on input handle

@param InBehaviour Remote Control Behaviour
```

<a id="sym-894559"></a>

## URCBehaviourNode::PreExecute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviourNode.h, строка 33 · prototype

```
void URCBehaviourNode::PreExecute(URCBehaviour * InBehaviour) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894282)

Комментарий исходника

```
Called before behaviour event

@param InBehaviour Remote Control Behaviour
```

<a id="sym-894560"></a>

## URCBehaviourNode::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviourNode.h, строка 40 · prototype

```
bool URCBehaviourNode::Execute(URCBehaviour * InBehaviour) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894283)

Комментарий исходника

```
Execute behaviour event

@param InBehaviour Remote Control Behaviour
```

<a id="sym-894561"></a>

## URCBehaviourNode::OnPassed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviourNode.h, строка 47 · prototype

```
void URCBehaviourNode::OnPassed(URCBehaviour * InBehaviour) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894285)

Комментарий исходника

```
Called if executed with true

@param InBehaviour Remote Control Behaviour
```

<a id="sym-894562"></a>

## URCBehaviourNode::GetBehaviourClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviourNode.h, строка 50 · prototype

```
UClass * URCBehaviourNode::GetBehaviourClass() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894286)

Комментарий исходника

```
Get the Behaviour class for this Behaviour node
```

<a id="sym-894563"></a>

## URCBehaviourNode::GetIsSupportedCallback

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Behaviour/RCBehaviourNode.h, строка 68 · prototype

```
TFunction<bool (const TPair<EPropertyBagPropertyType,UObject * >)> URCBehaviourNode::GetIsSupportedCallback(URCBehaviour * InBehaviour)
```

[Разбор связанной реализации](symbols-0895.md#sym-894287)

Комментарий исходника

```
Return supported check callback
```

<a id="sym-894564"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCController.h, строка 11 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnBehaviourListModified)
```

Явное объявление · строки 11–11

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBehaviourListModified). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-894565"></a>

## URCController::UpdateEntityIds

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCController.h, строка 24 · prototype

```
void URCController::UpdateEntityIds(const TMap<FGuid,FGuid> & InEntityIdMap)
```

[Разбор связанной реализации](symbols-0895.md#sym-894289)

Комментарий исходника

```
~ Begin URCVirtualPropertyBase
```

<a id="sym-894566"></a>

## URCController::PostEditUndo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCController.h, строка 29 · prototype

```
void URCController::PostEditUndo()
```

[Разбор связанной реализации](symbols-0895.md#sym-894290)

Комментарий исходника

```
Called after applying a transaction to the object. Used to broadcast Undo related container changes to UI Used to broadcast Undo related container changes to UI
```

<a id="sym-894567"></a>

## URCController::AddBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCController.h, строка 33 · prototype

```
URCBehaviour * URCController::AddBehaviour(TSubclassOf<URCBehaviourNode> InBehaviourNodeClass)
```

[Разбор связанной реализации](symbols-0895.md#sym-894291)

Комментарий исходника

```
Create and add behaviour to behaviour set
```

<a id="sym-894568"></a>

## URCController::CreateBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCController.h, строка 36 · prototype

```
URCBehaviour * URCController::CreateBehaviour(TSubclassOf<URCBehaviourNode> InBehaviourNodeClass)
```

[Разбор связанной реализации](symbols-0895.md#sym-894292)

Комментарий исходника

```
Create new behaviour
```

<a id="sym-894569"></a>

## URCController::CreateBehaviourWithoutCheck

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCController.h, строка 39 · prototype

```
URCBehaviour * URCController::CreateBehaviourWithoutCheck(TSubclassOf<URCBehaviourNode> InBehaviourNodeClass)
```

[Разбор связанной реализации](symbols-0895.md#sym-894293)

Комментарий исходника

```
Create new behaviour without checking if supported
```

<a id="sym-894570"></a>

## URCController::RemoveBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCController.h, строка 42 · prototype

```
int32 URCController::RemoveBehaviour(URCBehaviour * InBehaviour)
```

[Разбор связанной реализации](symbols-0895.md#sym-894294)

Комментарий исходника

```
Remove the behaviour by behaviour UObject pointer
```

<a id="sym-894571"></a>

## URCController::RemoveBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCController.h, строка 45 · prototype

```
int32 URCController::RemoveBehaviour(const FGuid InBehaviourId)
```

[Разбор связанной реализации](symbols-0895.md#sym-894295)

Комментарий исходника

```
Remove the behaviour by behaviour id
```

<a id="sym-894572"></a>

## URCController::HasBehavior

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCController.h, строка 48 · prototype

```
bool URCController::HasBehavior(const URCBehaviour * InBehavior) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894296)

Комментарий исходника

```
Returns true if the behaviour exist in this controller.
```

<a id="sym-894573"></a>

## URCController::EmptyBehaviours

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCController.h, строка 51 · prototype

```
void URCController::EmptyBehaviours()
```

[Разбор связанной реализации](symbols-0895.md#sym-894297)

Комментарий исходника

```
Removes all behaviours.
```

<a id="sym-894574"></a>

## URCController::ExecuteBehaviours

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCController.h, строка 54 · prototype

```
void URCController::ExecuteBehaviours(const bool bIsPreChange=false)
```

[Разбор связанной реализации](symbols-0895.md#sym-894298)

Комментарий исходника

```
Execute all behaviours for this controller.
```

<a id="sym-894575"></a>

## URCController::OnPreChangePropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCController.h, строка 57 · prototype

```
void URCController::OnPreChangePropertyValue()
```

[Разбор связанной реализации](symbols-0895.md#sym-894299)

Комментарий исходника

```
Pre-change notification for Controllers. Triggered while the user is scrubbing a float or vector slider in the UI
```

<a id="sym-894576"></a>

## URCController::OnModifyPropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCController.h, строка 60 · prototype

```
void URCController::OnModifyPropertyValue()
```

[Разбор связанной реализации](symbols-0895.md#sym-894300)

Комментарий исходника

```
Handles modifications to controller value; evaluates all behaviours
```

<a id="sym-894577"></a>

## URCController::GetBehaviors

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCController.h, строка 62 · function

```
TConstArrayView<TObjectPtr<URCBehaviour>> URCController::GetBehaviors() const
```

AST · строки 62–65

```
64 Возвращает Behaviors
```

<a id="sym-894578"></a>

## URCController::DuplicateBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCController.h, строка 68 · prototype

```
URCBehaviour * URCController::DuplicateBehaviour(URCController * InController,URCBehaviour * InBehaviour)
```

[Разбор связанной реализации](symbols-0895.md#sym-894301)

Комментарий исходника

```
Duplicates an existing behaviour and adds it to the behaviour set of a given Controller
```

<a id="sym-894579"></a>

## URCController::ReorderBehaviorItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCController.h, строка 71 · prototype

```
bool URCController::ReorderBehaviorItems(URCBehaviour * InDroppedOnBehavior,bool bInBelowItem,TArray<URCBehaviour * > InDroppedBehaviors)
```

[Разбор связанной реализации](symbols-0895.md#sym-894302)

Комментарий исходника

```
Rearranges the behaviors based on the dropped behaviours.
```

<a id="sym-894580"></a>

## URCController::UpdateEntityUsage

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCController.h, строка 77 · prototype

```
void URCController::UpdateEntityUsage(const URemoteControlPreset * InPreset,TMap<FGuid,TSet<UObject * >> & InEntityToBehavior) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894304)

Комментарий исходника

```
~ Begin URCVirtualPropertyBase
```

<a id="sym-894581"></a>

## URCController::PostLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCController.h, строка 81 · prototype

```
void URCController::PostLoad()
```

[Разбор связанной реализации](symbols-0895.md#sym-894305)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-894582"></a>

## URCControllerContainer::UpdateEntityIds

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCControllerContainer.h, строка 21 · prototype

```
void URCControllerContainer::UpdateEntityIds(const TMap<FGuid,FGuid> & InEntityIdMap)
```

[Разбор связанной реализации](symbols-0895.md#sym-894306)

Комментарий исходника

```
~ Begin URCVirtualPropertyContainerBase
```

<a id="sym-894583"></a>

## URCControllerContainer::AddProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCControllerContainer.h, строка 25 · prototype

```
URCVirtualPropertyInContainer * URCControllerContainer::AddProperty(const FName & InPropertyName,TSubclassOf<URCVirtualPropertyInContainer> InPropertyClass,const EPropertyBagPropertyType InValueType,UObject * InValueTypeObject=nullptr,TArray<FPropertyBagPropertyDescMetaData> MetaData=TArray<FPropertyBagPropertyDescMetaData> ())
```

[Разбор связанной реализации](symbols-0895.md#sym-894308)

Комментарий исходника

```
Adds a new Controller to this container
```

<a id="sym-894584"></a>

## URCControllerContainer::GetControllerFromChangeEvent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCControllerContainer.h, строка 30 · prototype

```
URCController * URCControllerContainer::GetControllerFromChangeEvent(const FPropertyChangedEvent & Event)
```

[Разбор связанной реализации](symbols-0895.md#sym-894309)

Комментарий исходника

```
Fetches the Controller underlying a given a Property Changed Event
```

<a id="sym-894585"></a>

## URCControllerContainer::OnPreChangePropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCControllerContainer.h, строка 33 · prototype

```
void URCControllerContainer::OnPreChangePropertyValue(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0895.md#sym-894310)

Комментарий исходника

```
Delegate when the value is being scrubbed in UI
```

<a id="sym-894586"></a>

## URCControllerContainer::OnModifyPropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCControllerContainer.h, строка 36 · prototype

```
void URCControllerContainer::OnModifyPropertyValue(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0895.md#sym-894311)

Комментарий исходника

```
Delegate when object changed
```

<a id="sym-894587"></a>

## UE::RCControllers::CanCreateControllerFromPropertyDesc

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCControllerUtilities.h, строка 18 · prototype

```
bool UE::RCControllers::CanCreateControllerFromPropertyDesc(const FPropertyBagPropertyDesc & InPropertyDesc)
```

[Разбор связанной реализации](symbols-0895.md#sym-894314)

Комментарий исходника

```
Determines whether a controller can be created from a given property desc explicitly
Explicit meaning that it won't use IsChildOf or recurse up its Super Types for Object/Struct properties
```

<a id="sym-894588"></a>

## UE::RCControllers::CanCreateControllerFromEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCControllerUtilities.h, строка 24 · prototype

```
bool UE::RCControllers::CanCreateControllerFromEntity(const TSharedPtr<const FRemoteControlProperty> & InPropertyEntity)
```

[Разбор связанной реализации](symbols-0895.md#sym-894315)

Комментарий исходника

```
Determines whether a controller can be created from a given property entity explicitly
Explicit meaning that it won't use IsChildOf or recurse up its Super Types for Object/Struct properties
```

<a id="sym-894589"></a>

## UE::RCControllers::CanCreateControllerFromProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCControllerUtilities.h, строка 30 · prototype

```
bool UE::RCControllers::CanCreateControllerFromProperty(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0895.md#sym-894316)

Комментарий исходника

```
Determines whether a controller can be created from a given property type explicitly
Explicit meaning that it won't use IsChildOf or recurse up its Super Types for Object/Struct properties
```

<a id="sym-894590"></a>

## UE::RCCustomControllers::IsCustomController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCCustomControllerUtilities.h, строка 15 · prototype

```
bool UE::RCCustomControllers::IsCustomController(const URCVirtualPropertyBase * InController)
```

[Разбор связанной реализации](symbols-0895.md#sym-894317)

Комментарий исходника

```
Checks if the passed virtual property has Custom Controller metadata available
```

<a id="sym-894591"></a>

## UE::RCCustomControllers::IsValidCustomController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCCustomControllerUtilities.h, строка 18 · prototype

```
bool UE::RCCustomControllers::IsValidCustomController(const FName & InCustomControllerTypeName)
```

[Разбор связанной реализации](symbols-0895.md#sym-894319)

Комментарий исходника

```
Checks if the specified Custom Controller Type Name exists (e.g. is not a made up type)
```

<a id="sym-894592"></a>

## UE::RCCustomControllers::GetCustomControllerTypeName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCCustomControllerUtilities.h, строка 21 · prototype

```
FString UE::RCCustomControllers::GetCustomControllerTypeName(const URCVirtualPropertyBase * InController)
```

[Разбор связанной реализации](symbols-0895.md#sym-894318)

Комментарий исходника

```
Returns the Custom Controller Type Name (e.g. Asset Path). Empty string if Controller is not a custom one.
```

<a id="sym-894593"></a>

## UE::RCCustomControllers::CustomControllerExecutesOnLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCCustomControllerUtilities.h, строка 24 · function

```
bool UE::RCCustomControllers::CustomControllerExecutesOnLoad(const URCVirtualPropertyBase * InController)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-894594"></a>

## UE::RCCustomControllers::CustomControllerExecutesOnLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCCustomControllerUtilities.h, строка 27 · function

```
bool UE::RCCustomControllers::CustomControllerExecutesOnLoad(const FName & InCustomControllerTypeName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-894595"></a>

## UE::RCCustomControllers::GetCustomControllerType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCCustomControllerUtilities.h, строка 30 · prototype

```
EPropertyBagPropertyType UE::RCCustomControllers::GetCustomControllerType(const FName & InCustomControllerTypeName)
```

[Разбор связанной реализации](symbols-0895.md#sym-894320)

Комментарий исходника

```
Returns the type associated to the specified Custom Controller Type Name
```

<a id="sym-894596"></a>

## UE::RCCustomControllers::GetCustomControllerType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCCustomControllerUtilities.h, строка 33 · prototype

```
EPropertyBagPropertyType UE::RCCustomControllers::GetCustomControllerType(const FString & InCustomControllerTypeName)
```

[Разбор связанной реализации](symbols-0895.md#sym-894321)

Комментарий исходника

```
Returns the type associated to the specified Custom Controller Type Name
```

<a id="sym-894597"></a>

## UE::RCCustomControllers::GetCustomControllerMetaData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCCustomControllerUtilities.h, строка 35 · prototype

```
TMap<FName,FString> UE::RCCustomControllers::GetCustomControllerMetaData(const FString & InCustomControllerTypeName)
```

[Разбор связанной реализации](symbols-0895.md#sym-894322)

<a id="sym-894598"></a>

## UE::RCCustomControllers::GetUniqueNameForController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCCustomControllerUtilities.h, строка 41 · prototype

```
FName UE::RCCustomControllers::GetUniqueNameForController(const URCVirtualPropertyInContainer * InController)
```

[Разбор связанной реализации](symbols-0895.md#sym-894323)

Комментарий исходника

```
Generates a unique name for a Custom Controller, based on its Custom Type Name
Useful when creating a new controller.
```

<a id="sym-894599"></a>

## UE::RCCustomControllers::GetEntitiesControlledByController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCCustomControllerUtilities.h, строка 43 · prototype

```
bool UE::RCCustomControllers::GetEntitiesControlledByController(const URemoteControlPreset * InRemoteControlPreset,const URCVirtualPropertyBase * InVirtualProperty,TSet<FGuid> & OutEntityIds)
```

[Разбор связанной реализации](symbols-0895.md#sym-894324)

<a id="sym-894600"></a>

## UE::RCCustomControllers::GetControllersOfEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCCustomControllerUtilities.h, строка 45 · prototype

```
bool UE::RCCustomControllers::GetControllersOfEntity(const URemoteControlPreset * InRemoteControlPreset,const FGuid & InEntity,TSet<const URCVirtualPropertyBase * > & OutControllers)
```

[Разбор связанной реализации](symbols-0895.md#sym-894325)

<a id="sym-894601"></a>

## FRCStatelessEventController::IsStatelessEventController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/Public/Controller/RCStatelessEventController.h, строка 17 · prototype

```
bool FRCStatelessEventController::IsStatelessEventController(const URCVirtualPropertyBase * InController)
```

[Разбор связанной реализации](symbols-0895.md#sym-894326)

<a id="sym-894602"></a>

## RemoteControlMultiUserUtils::HandleTransactionFiltering

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlMultiUser/Private/RemoteControlMultiUserModule.cpp, строка 13 · function

```
ETransactionFilterResult RemoteControlMultiUserUtils::HandleTransactionFiltering(const FConcertTransactionFilterArgs & FilterArgs)
```

AST · строки 13–26

```
16 Объявляет — static const FName ExposeRegistryName = "RemoteControlExposeRegistry";
17 Объявляет — UObject* ObjectToFilter = FilterArgs.ObjectToFilter;
18 Если (Cast<URemoteControlPreset>(ObjectToFilter) != nullptr || (ObjectToFilter && ObjectToFilter->GetClass()->GetFName() == ExposeRegistryName) || (ObjectToFilter && ObjectToFilter->IsA<URemoteControlBinding>()))
22   Возвращает ETransactionFilterResult::IncludeObject
25 Возвращает ETransactionFilterResult::UseDefault
```

<a id="sym-894603"></a>

## FRemoteControlMultiUserModule::StartupModule

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlMultiUser/Private/RemoteControlMultiUserModule.cpp, строка 29 · function

```
void FRemoteControlMultiUserModule::StartupModule()
```

AST · строки 29–36

```
31 Если (IConcertSyncClientModule::IsAvailable())
33   Объявляет — IConcertClientTransactionBridge& TransactionBridge = IConcertSyncClientModule::Get().GetTransactionBridge();
34   Вызывает TransactionBridge.RegisterTransactionFilter( TEXT("RemoteControlTransactionFilter"), FOnFilterTransactionDelegate::CreateStatic(&RemoteControlMultiUserUtils::HandleTransactionFiltering))
```

<a id="sym-894604"></a>

## FRemoteControlMultiUserModule::ShutdownModule

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlMultiUser/Private/RemoteControlMultiUserModule.cpp, строка 38 · function

```
void FRemoteControlMultiUserModule::ShutdownModule()
```

AST · строки 38–45

```
40 Если (IConcertSyncClientModule::IsAvailable())
42   Объявляет — IConcertClientTransactionBridge& TransactionBridge = IConcertSyncClientModule::Get().GetTransactionBridge();
43   Вызывает TransactionBridge.UnregisterTransactionFilter( TEXT("RemoteControlTransactionFilter"))
```

<a id="sym-894605"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlMultiUser/Private/RemoteControlMultiUserModule.cpp, строка 47 · prototype

```
IMPLEMENT_MODULE(FRemoteControlMultiUserModule,RemoteControlMultiUser)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-894606"></a>

## FRemoteControlMultiUserModule::StartupModule

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlMultiUser/Private/RemoteControlMultiUserModule.h, строка 15 · prototype

```
void FRemoteControlMultiUserModule::StartupModule()
```

[Разбор связанной реализации](symbols-0895.md#sym-894603)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-894607"></a>

## FRemoteControlMultiUserModule::ShutdownModule

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlMultiUser/Private/RemoteControlMultiUserModule.h, строка 16 · prototype

```
void FRemoteControlMultiUserModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0895.md#sym-894604)

<a id="sym-894608"></a>

## FRemoteControlProtocol::FRemoteControlProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocol.cpp, строка 15 · function

```
FRemoteControlProtocol::FRemoteControlProtocol(const FName InProtocolName)
```

AST · строки 15–20

```
16 Инициализирует — : ProtocolName(InProtocolName)
18 Вызывает FCoreDelegates::OnBeginFrame.AddRaw(this, &FRemoteControlProtocol::OnBeginFrame)
19 Вызывает FCoreDelegates::OnEndFrame.AddRaw(this, &FRemoteControlProtocol::OnEndFrame)
```

<a id="sym-894609"></a>

## FRemoteControlProtocol::~FRemoteControlProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocol.cpp, строка 22 · function

```
FRemoteControlProtocol::~FRemoteControlProtocol()
```

AST · строки 22–26

```
24 Вызывает FCoreDelegates::OnBeginFrame.RemoveAll(this)
25 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
```

<a id="sym-894610"></a>

## FRemoteControlProtocol::Init

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocol.cpp, строка 28 · function

```
void FRemoteControlProtocol::Init()
```

AST · строки 28–35

```
30 Ветка препроцессора — #if WITH_EDITOR
32   Вызывает RegisterColumns()
```

<a id="sym-894611"></a>

## FRemoteControlProtocol::CreateNewProtocolEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocol.cpp, строка 37 · function

```
FRemoteControlProtocolEntityPtr FRemoteControlProtocol::CreateNewProtocolEntity(FProperty * InProperty,URemoteControlPreset * InOwner,FGuid InPropertyId) const
```

AST · строки 37–44

```
39 Объявляет — FRemoteControlProtocolEntityPtr NewDataPtr = MakeShared<TStructOnScope<FRemoteControlProtocolEntity>>();
40 Вызывает NewDataPtr->InitializeFrom(FStructOnScope(GetProtocolScriptStruct()))
41 Вызывает (*NewDataPtr)->Init(InOwner, InPropertyId)
43 Возвращает NewDataPtr
```

<a id="sym-894612"></a>

## FRemoteControlProtocol::QueueValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocol.cpp, строка 46 · function

```
void FRemoteControlProtocol::QueueValue(const FRemoteControlProtocolEntityPtr InProtocolEntity,const double InProtocolValue)
```

Передаёт управление EntityValuesToApply.Add с аргументами InProtocolEntity, InProtocolValue. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает EntityValuesToApply.Add(InProtocolEntity, InProtocolValue)
```

<a id="sym-894613"></a>

## FRemoteControlProtocol::OnBeginFrame

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocol.cpp, строка 51 · function

```
void FRemoteControlProtocol::OnBeginFrame()
```

AST · строки 51–57

```
53 Объявляет — using namespace UE::RemoteControl;
54 Вызывает ProtocolEntityProcessor::ProcessEntities(EntityValuesToApply)
56 Вызывает EntityValuesToApply.Reset()
```

<a id="sym-894614"></a>

## FRemoteControlProtocol::GetRegisteredColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocol.cpp, строка 61 · function

```
FProtocolColumnPtr FRemoteControlProtocol::GetRegisteredColumn(const FName & ByColumnName) const
```

AST · строки 61–72

```
63 Перебор — for (const FProtocolColumnPtr& ProtocolColumn : RegisteredColumns)
65   Если (ProtocolColumn->ColumnName == ByColumnName)
67     Возвращает ProtocolColumn.ToSharedRef()
71 Возвращает nullptr
```

<a id="sym-894615"></a>

## FRemoteControlProtocol::GetRegisteredColumns

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocol.cpp, строка 74 · function

```
void FRemoteControlProtocol::GetRegisteredColumns(TSet<FName> & OutColumns)
```

AST · строки 74–80

```
76 Перебор — for (const FProtocolColumnPtr& ProtocolColumn : RegisteredColumns)
78   Вызывает OutColumns.Add(ProtocolColumn->ColumnName)
```

<a id="sym-894616"></a>

## FRemoteControlProtocol::CreateProtocolComparator

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocol.cpp, строка 84 · function

```
TFunction<bool (FRemoteControlProtocolEntityWeakPtr InProtocolEntityWeakPtr)> FRemoteControlProtocol::CreateProtocolComparator(FGuid InPropertyId)
```

AST · строки 84–95

```
86 Возвращает [InPropertyId](FRemoteControlProtocolEntityWeakPtr InProtocolEntityWeakPtr) -> bool { if (FRemoteControlProtocolEntityPtr ProtocolEntityPtr = InProtocolEntityWeakPtr.Pin()) { return InPropertyId == (*ProtocolEntityPtr)->GetPropertyId(); } return false; }
```

<a id="sym-894617"></a>

## FRemoteControlProtocol::CreateProtocolComparator::__anon08e75d570102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocol.cpp, строка 87 · function

```
bool FRemoteControlProtocol::CreateProtocolComparator::__anon08e75d570102(FRemoteControlProtocolEntityWeakPtr InProtocolEntityWeakPtr)
```

Лямбда AST · строки 87–94

```
86 Захват лямбды — [InPropertyId]
88 Если (FRemoteControlProtocolEntityPtr ProtocolEntityPtr = InProtocolEntityWeakPtr.Pin())
90   Возвращает InPropertyId == (*ProtocolEntityPtr)->GetPropertyId()
93 Возвращает false
```

<a id="sym-894618"></a>

## IRemoteControlProtocol::GetRangeInputTemplateProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocol.cpp, строка 97 · function

```
FProperty * IRemoteControlProtocol::GetRangeInputTemplateProperty() const
```

AST · строки 97–111

```
99 Объявляет — FProperty* RangeInputTemplateProperty = nullptr;
100 Если (UScriptStruct* ProtocolScriptStruct = GetProtocolScriptStruct())
102   Записывает в RangeInputTemplateProperty значение ProtocolScriptStruct->FindPropertyByName("RangeInputTemplate")
105 Если (!ensure(RangeInputTemplateProperty))
107   Вызывает UE_LOGF(LogRemoteControlProtocol, Warning, "Could not find RangeInputTemplate Property for this Protocol. Please either add this named property to the ProtocolScriptStruct implementation, or override IRemoteControlProtocol::GetRangeTemplateType.")
110 Возвращает RangeInputTemplateProperty
```

<a id="sym-894619"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocolModule.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogRemoteControlProtocol)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-894620"></a>

## FRemoteControlProtocolModule::StartupModule

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocolModule.cpp, строка 19 · function

```
void FRemoteControlProtocolModule::StartupModule()
```

AST · строки 19–28

```
21 Записывает в bRCProtocolsDisable значение FParse::Param(FCommandLine::Get(), TEXT("RCProtocolsDisable"))
23 Если (!bRCProtocolsDisable)
26   Вызывает URemoteControlPreset::OnPostLoadRemoteControlPreset.AddRaw(this, &FRemoteControlProtocolModule::OnPostLoadRemoteControlPreset)
```

<a id="sym-894621"></a>

## FRemoteControlProtocolModule::ShutdownModule

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocolModule.cpp, строка 30 · function

```
void FRemoteControlProtocolModule::ShutdownModule()
```

AST · строки 30–37

```
32 Если (!bRCProtocolsDisable)
34   Вызывает EmptyProtocols()
35   Вызывает URemoteControlPreset::OnPostLoadRemoteControlPreset.RemoveAll(this)
```

<a id="sym-894622"></a>

## FRemoteControlProtocolModule::GetProtocolNames

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocolModule.cpp, строка 39 · function

```
TArray<FName> FRemoteControlProtocolModule::GetProtocolNames() const
```

AST · строки 39–45

```
41 Объявляет — TArray<FName> ProtocolNames;
42 Вызывает Protocols.GenerateKeyArray(ProtocolNames)
43 Вызывает ProtocolNames.Sort(FNameLexicalLess())
44 Возвращает ProtocolNames
```

<a id="sym-894623"></a>

## FRemoteControlProtocolModule::GetProtocolByName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocolModule.cpp, строка 47 · function

```
TSharedPtr<IRemoteControlProtocol> FRemoteControlProtocolModule::GetProtocolByName(FName InProtocolName) const
```

AST · строки 47–55

```
49 Если (const TSharedRef<IRemoteControlProtocol>* ProtocolPtr = Protocols.Find(InProtocolName))
51   Возвращает *ProtocolPtr
54 Возвращает nullptr
```

<a id="sym-894624"></a>

## FRemoteControlProtocolModule::AddProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocolModule.cpp, строка 57 · function

```
bool FRemoteControlProtocolModule::AddProtocol(FName InProtocolName,TSharedRef<IRemoteControlProtocol> InProtocol)
```

AST · строки 57–85

```
59 Если (bRCProtocolsDisable)
61   Возвращает false
64 Ветка препроцессора — #if WITH_EDITOR
65   Если (FEngineAnalytics::IsAvailable())
67     Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
68     Если (UScriptStruct* ScriptStruct = InProtocol->GetProtocolScriptStruct())
70       Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("ProtocolType"), ScriptStruct->GetName()))
72     Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("ProtocolName"), InProtocolName.ToString()))
73     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("RemoteControl.AddProtocol"), EventAttributes)
77 Вызывает InProtocol->Init()
80 Вызывает checkf(InProtocol->GetRangeInputTemplateProperty(), TEXT("ScriptStruct for Protocol %s did not have the required RangeInputTemplate Property."), *InProtocolName.ToString())
82 Вызывает Protocols.Add(InProtocolName, MoveTemp(InProtocol))
84 Возвращает true
```

<a id="sym-894625"></a>

## FRemoteControlProtocolModule::RemoveProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocolModule.cpp, строка 87 · function

```
void FRemoteControlProtocolModule::RemoveProtocol(FName InProtocolName,TSharedRef<IRemoteControlProtocol> InProtocol)
```

AST · строки 87–95

```
89 Если (TSharedRef<IRemoteControlProtocol>* Protocol = Protocols.Find(InProtocolName))
91   Вызывает (*Protocol)->UnbindAll()
94 Вызывает Protocols.Remove(InProtocolName)
```

<a id="sym-894626"></a>

## FRemoteControlProtocolModule::EmptyProtocols

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocolModule.cpp, строка 97 · function

```
void FRemoteControlProtocolModule::EmptyProtocols()
```

AST · строки 97–105

```
99 Перебор — for (TPair<FName, TSharedRef<IRemoteControlProtocol>>& ProtocolPair : Protocols)
101   Вызывает ProtocolPair.Value->UnbindAll()
104 Вызывает Protocols.Empty()
```

<a id="sym-894627"></a>

## FRemoteControlProtocolModule::ApplyProtocolBindings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocolModule.cpp, строка 107 · function

```
void FRemoteControlProtocolModule::ApplyProtocolBindings(URemoteControlPreset * InPreset) const
```

AST · строки 107–132

```
109 Если (!InPreset)
111   Завершает вызов без значения
114 Перебор — for (TWeakPtr<FRemoteControlProperty> ExposedPropertyWeakPtr : InPreset->GetExposedEntities<FRemoteControlProperty>())
116   Если (TSharedPtr<FRemoteControlProperty> ExposedPropertyPtr = ExposedPropertyWeakPtr.Pin())
118     Перебор — for (const FRemoteControlProtocolBinding& Binding : ExposedPropertyPtr->ProtocolBindings)
121       Если (const TSharedPtr<IRemoteControlProtocol> Protocol = GetProtocolByName(Binding.GetProtocolName()))
123         Если (TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> ProtocolEntity = Binding.GetRemoteControlProtocolEntityPtr())
125           Вызывает Protocol->Unbind(ProtocolEntity)
126           Вызывает Protocol->Bind(ProtocolEntity)
```

<a id="sym-894628"></a>

## FRemoteControlProtocolModule::UnapplyProtocolBindings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocolModule.cpp, строка 134 · function

```
void FRemoteControlProtocolModule::UnapplyProtocolBindings(URemoteControlPreset * InPreset) const
```

AST · строки 134–155

```
136 Если (!InPreset)
138   Завершает вызов без значения
141 Перебор — for (TWeakPtr<FRemoteControlProperty> ExposedPropertyWeakPtr : InPreset->GetExposedEntities<FRemoteControlProperty>())
143   Если (TSharedPtr<FRemoteControlProperty> ExposedPropertyPtr = ExposedPropertyWeakPtr.Pin())
145     Перебор — for (const FRemoteControlProtocolBinding& Binding : ExposedPropertyPtr->ProtocolBindings)
148       Если (const TSharedPtr<IRemoteControlProtocol> Protocol = GetProtocolByName(Binding.GetProtocolName()))
150         Вызывает Protocol->Unbind(Binding.GetRemoteControlProtocolEntityPtr())
```

<a id="sym-894629"></a>

## FRemoteControlProtocolModule::OnPostLoadRemoteControlPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocolModule.cpp, строка 157 · function

```
void FRemoteControlProtocolModule::OnPostLoadRemoteControlPreset(URemoteControlPreset * InPreset) const
```

AST · строки 157–166

```
160 Если (!ensure(InPreset) || GIsCookerLoadingPackage)
162   Завершает вызов без значения
165 Вызывает ApplyProtocolBindings(InPreset)
```

<a id="sym-894630"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocolModule.cpp, строка 168 · prototype

```
IMPLEMENT_MODULE(FRemoteControlProtocolModule,RemoteControlProtocol)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-894631"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocolModule.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRemoteControlProtocol,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-894632"></a>

## FRemoteControlProtocolModule::StartupModule

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocolModule.h, строка 15 · prototype

```
void FRemoteControlProtocolModule::StartupModule()
```

[Разбор связанной реализации](symbols-0895.md#sym-894620)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-894633"></a>

## FRemoteControlProtocolModule::ShutdownModule

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocolModule.h, строка 16 · prototype

```
void FRemoteControlProtocolModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0895.md#sym-894621)

<a id="sym-894634"></a>

## FRemoteControlProtocolModule::GetProtocolNum

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocolModule.h, строка 20 · function

```
int32 FRemoteControlProtocolModule::GetProtocolNum() const
```

Возвращает результат Protocols.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает Protocols.Num()
```

<a id="sym-894635"></a>

## FRemoteControlProtocolModule::GetProtocolNames

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocolModule.h, строка 21 · prototype

```
TArray<FName> FRemoteControlProtocolModule::GetProtocolNames() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894622)

<a id="sym-894636"></a>

## FRemoteControlProtocolModule::GetProtocolByName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocolModule.h, строка 22 · prototype

```
TSharedPtr<IRemoteControlProtocol> FRemoteControlProtocolModule::GetProtocolByName(FName InProtocolName) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894623)

<a id="sym-894637"></a>

## FRemoteControlProtocolModule::AddProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocolModule.h, строка 23 · prototype

```
bool FRemoteControlProtocolModule::AddProtocol(FName InProtocolName,TSharedRef<IRemoteControlProtocol> InProtocol)
```

[Разбор связанной реализации](symbols-0895.md#sym-894624)

<a id="sym-894638"></a>

## FRemoteControlProtocolModule::RemoveProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocolModule.h, строка 24 · prototype

```
void FRemoteControlProtocolModule::RemoveProtocol(FName InProtocolName,TSharedRef<IRemoteControlProtocol> InProtocol)
```

[Разбор связанной реализации](symbols-0895.md#sym-894625)

<a id="sym-894639"></a>

## FRemoteControlProtocolModule::EmptyProtocols

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocolModule.h, строка 25 · prototype

```
void FRemoteControlProtocolModule::EmptyProtocols()
```

[Разбор связанной реализации](symbols-0895.md#sym-894626)

<a id="sym-894640"></a>

## FRemoteControlProtocolModule::IsRCProtocolsDisable

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocolModule.h, строка 26 · function

```
bool FRemoteControlProtocolModule::IsRCProtocolsDisable() const
```

AST · строки 26–26

```
26 Возвращает bRCProtocolsDisable
```

<a id="sym-894641"></a>

## FRemoteControlProtocolModule::ApplyProtocolBindings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocolModule.h, строка 27 · prototype

```
void FRemoteControlProtocolModule::ApplyProtocolBindings(URemoteControlPreset * InPreset) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894627)

<a id="sym-894642"></a>

## FRemoteControlProtocolModule::UnapplyProtocolBindings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocolModule.h, строка 28 · prototype

```
void FRemoteControlProtocolModule::UnapplyProtocolBindings(URemoteControlPreset * InPreset) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894628)

<a id="sym-894643"></a>

## FRemoteControlProtocolModule::OnPostLoadRemoteControlPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/RemoteControlProtocolModule.h, строка 33 · prototype

```
void FRemoteControlProtocolModule::OnPostLoadRemoteControlPreset(URemoteControlPreset * InPreset) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894629)

Комментарий исходника

```
Called when remote control preset loaded
```

<a id="sym-894644"></a>

## UE::RemoteControlProtocol::Private::GetPropertyDimension

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/Signature/RCSignatureProtocolAction.cpp, строка 12 · function

```
uint8 UE::RemoteControlProtocol::Private::GetPropertyDimension(const UScriptStruct * InPropertyStruct)
```

AST · строки 12–28

```
14 Если (!InPropertyStruct)
16   Возвращает 1
19 Объявляет — uint8 Dimensions = 0;
20 Объявляет — const FProperty* Property = InPropertyStruct->PropertyLink;
22 Цикл с условием — while (Property)
24   Операция — ++Dimensions
25   Записывает в Property значение Property->PropertyLinkNext
27 Возвращает Dimensions
```

<a id="sym-894645"></a>

## UE::RemoteControlProtocol::Private::SetMappingRange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/Signature/RCSignatureProtocolAction.cpp, строка 32 · function

```
void UE::RemoteControlProtocol::Private::SetMappingRange(const FRemoteControlProtocolEntity & InEntity,const IRemoteControlProtocol & InProtocol,FRemoteControlProtocolMapping & InOutMinMapping,FRemoteControlProtocolMapping & InOutMaxMapping)
```

AST · строки 32–103

```
37 Объявляет — const FNumericProperty* NumericProperty = CastField<FNumericProperty>(InProtocol.GetRangeInputTemplateProperty());
38 Если (!NumericProperty)
40   Завершает вызов без значения
43 Объявляет — FName RangePropertyTypeName = InEntity.GetRangePropertyName();
44 Объявляет — const uint8 RangePropertySize = InEntity.GetRangePropertySize();
46 Если (NumericProperty->IsInteger())
48   Объявляет — int64 IntMin = RemoteControlTypeUtilities::GetDefaultRangeValueMin<int64>(NumericProperty);
49   Объявляет — int64 IntMax = RemoteControlTypeUtilities::GetDefaultRangeValueMax<int64>(NumericProperty);
51   Если (RangePropertyTypeName == NAME_UInt32Property && RangePropertySize > 0)
53     Если (RangePropertySize == sizeof(uint8))
55       Записывает в IntMin значение RemoteControlTypeUtilities::GetDefaultRangeValueMin<uint8>(NumericProperty)
56       Записывает в IntMax значение RemoteControlTypeUtilities::GetDefaultRangeValueMax<uint8>(NumericProperty)
57       Записывает в RangePropertyTypeName значение NAME_ByteProperty
59     Иначе
59       Если (RangePropertySize == sizeof(uint16))
61         Записывает в IntMin значение RemoteControlTypeUtilities::GetDefaultRangeValueMin<uint16>(NumericProperty)
62         Записывает в IntMax значение RemoteControlTypeUtilities::GetDefaultRangeValueMax<uint16>(NumericProperty)
63         Записывает в RangePropertyTypeName значение NAME_UInt16Property
65       Иначе
65         Если (RangePropertySize == sizeof(uint64))
67           Записывает в IntMin значение RemoteControlTypeUtilities::GetDefaultRangeValueMin<uint64>(NumericProperty)
68           Записывает в IntMax значение RemoteControlTypeUtilities::GetDefaultRangeValueMax<uint64>(NumericProperty)
69           Записывает в RangePropertyTypeName значение NAME_UInt64Property
72   Если (RangePropertyTypeName == NAME_ByteProperty)
74     Вызывает InOutMinMapping.SetRangeValue<uint8>(IntMin)
75     Вызывает InOutMaxMapping.SetRangeValue<uint8>(IntMax)
77   Иначе
77     Если (RangePropertyTypeName == NAME_UInt16Property)
79       Вызывает InOutMinMapping.SetRangeValue<uint16>(IntMin)
80       Вызывает InOutMaxMapping.SetRangeValue<uint16>(IntMax)
82     Иначе
82       Если (RangePropertyTypeName == NAME_UInt32Property)
84         Вызывает InOutMinMapping.SetRangeValue<uint32>(IntMin)
85         Вызывает InOutMaxMapping.SetRangeValue<uint32>(IntMax)
87       Иначе
87         Если (RangePropertyTypeName == NAME_UInt64Property)
89           Вызывает InOutMinMapping.SetRangeValue<uint64>(IntMin)
90           Вызывает InOutMaxMapping.SetRangeValue<uint64>(IntMax)
93 Иначе
93   Если (NumericProperty->IsFloatingPoint())
95     Объявляет — const float FloatMin = RemoteControlTypeUtilities::GetDefaultRangeValueMin<float>(NumericProperty);
96     Объявляет — const float FloatMax = RemoteControlTypeUtilities::GetDefaultRangeValueMax<float>(NumericProperty);
97     Если (RangePropertyTypeName == NAME_FloatProperty)
99       Вызывает InOutMinMapping.SetRangeValue<float>(FloatMin)
100       Вызывает InOutMaxMapping.SetRangeValue<float>(FloatMax)
```

<a id="sym-894646"></a>

## UE::RemoteControlProtocol::Private::FRelativeOperation::CalculateAdditive

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/Signature/RCSignatureProtocolAction.cpp, строка 108 · function

```
InCppType UE::RemoteControlProtocol::Private::FRelativeOperation::CalculateAdditive(const InCppType & InPropertyValue,const InCppType & InMappingValue)
```

AST · строки 108–111

```
110 Возвращает InPropertyValue + InMappingValue
```

<a id="sym-894647"></a>

## UE::RemoteControlProtocol::Private::FRelativeOperation::CalculateScalar

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/Signature/RCSignatureProtocolAction.cpp, строка 113 · function

```
InCppType UE::RemoteControlProtocol::Private::FRelativeOperation::CalculateScalar(const InCppType & InPropertyValue,const InCppType & InMappingValue)
```

AST · строки 113–116

```
115 Возвращает InPropertyValue * InMappingValue
```

<a id="sym-894648"></a>

## UE::RemoteControlProtocol::Private::FRelativeOperation::CalculateAdditive

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/Signature/RCSignatureProtocolAction.cpp, строка 122 · function

```
FRotator UE::RemoteControlProtocol::Private::FRelativeOperation::CalculateAdditive(const FRotator & InPropertyValue,const FRotator & InMappingValue)
```

AST · строки 122–125

```
124 Возвращает InPropertyValue + InMappingValue
```

<a id="sym-894649"></a>

## UE::RemoteControlProtocol::Private::FRelativeOperation::CalculateScalar

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/Signature/RCSignatureProtocolAction.cpp, строка 128 · function

```
FRotator UE::RemoteControlProtocol::Private::FRelativeOperation::CalculateScalar(const FRotator & InPropertyValue,const FRotator & InMappingValue)
```

AST · строки 128–131

```
130 Возвращает InMappingValue
```

<a id="sym-894650"></a>

## UE::RemoteControlProtocol::Private::FRelativeOperation::CalculateAdditive

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/Signature/RCSignatureProtocolAction.cpp, строка 137 · function

```
FColor UE::RemoteControlProtocol::Private::FRelativeOperation::CalculateAdditive(const FColor & InPropertyValue,const FColor & InMappingValue)
```

AST · строки 137–141

```
139 Возвращает FRelativeOperation<FLinearColor>::CalculateAdditive(InPropertyValue, InMappingValue) .ToFColor(/*bSRGB*/true)
```

<a id="sym-894651"></a>

## UE::RemoteControlProtocol::Private::FRelativeOperation::CalculateScalar

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/Signature/RCSignatureProtocolAction.cpp, строка 143 · function

```
FColor UE::RemoteControlProtocol::Private::FRelativeOperation::CalculateScalar(const FColor & InPropertyValue,const FColor & InMappingValue)
```

AST · строки 143–147

```
145 Возвращает FRelativeOperation<FLinearColor>::CalculateScalar(InPropertyValue, InMappingValue) .ToFColor(/*bSRGB*/true)
```

<a id="sym-894652"></a>

## UE::RemoteControlProtocol::Private::FMappingTypeHelper::FMappingTypeHelper

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/Signature/RCSignatureProtocolAction.cpp, строка 152 · function

```
UE::RemoteControlProtocol::Private::FMappingTypeHelper::FMappingTypeHelper(const FRCSignatureActionContext & InContext,ERCSignatureProtocolActionMappingSpace InMappingType)
```

AST · строки 152–156

```
153 Инициализирует — : PropertyHandle(InContext.Property.IsValid() ? InContext.Property->GetPropertyHandle() : nullptr) , MappingType(InMappingType)
155 Пустое тело функции.
```

<a id="sym-894653"></a>

## UE::RemoteControlProtocol::Private::FMappingTypeHelper::TryApply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/Signature/RCSignatureProtocolAction.cpp, строка 158 · function

```
bool UE::RemoteControlProtocol::Private::FMappingTypeHelper::TryApply(FRemoteControlProtocolMapping & InOutMapping)
```

AST · строки 158–186

```
160 Если (!PropertyHandle.IsValid())
162   Возвращает false
166 Если (MappingType == ERCSignatureProtocolActionMappingSpace::Absolute)
168   Возвращает false
171 Возвращает TryApply<double>(InOutMapping) || TryApply<float>(InOutMapping) || TryApply<FVector>(InOutMapping) || TryApply<FVector4>(InOutMapping) || TryApply<FRotator>(InOutMapping) || TryApply<FColor>(InOutMapping) || TryApply<FLinearColor>(InOutMapping) || TryApply<int8>(InOutMapping) || TryApply<uint8>(InOutMapping) || TryApply<int32>(InOutMapping) || TryApply<uint32>(InOutMapping) || TryApply<int16>(InOutMapping) || TryApply<uint16>(InOutMapping) || TryApply<int64>(InOutMapping) || TryApply<uint64>(InOutMapping)
```

<a id="sym-894654"></a>

## UE::RemoteControlProtocol::Private::FMappingTypeHelper::TryApply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/Signature/RCSignatureProtocolAction.cpp, строка 190 · function

```
bool UE::RemoteControlProtocol::Private::FMappingTypeHelper::TryApply(FRemoteControlProtocolMapping & InOutMapping) const
```

AST · строки 190–216

```
192 Объявляет — InCppType PropertyValue;
193 Если (!PropertyHandle->GetValue(PropertyValue) || !InOutMapping.CanGetMappingValueAsPrimitive<InCppType>())
196   Возвращает false
199 Объявляет — const InCppType MappingValue = InOutMapping.GetMappingValueAsPrimitive<InCppType>();
201 Выбор ветви — switch (MappingType)
203   Ветка ERCSignatureProtocolActionMappingSpace::Additive
204     Вызывает InOutMapping.SetMappingValueAsPrimitive(FRelativeOperation<InCppType>::CalculateAdditive(PropertyValue, MappingValue))
205     Выходит из ближайшего цикла или switch — break;
207   Ветка ERCSignatureProtocolActionMappingSpace::Multiply
208     Вызывает InOutMapping.SetMappingValueAsPrimitive(FRelativeOperation<InCppType>::CalculateScalar(PropertyValue, MappingValue))
209     Выходит из ближайшего цикла или switch — break;
211   Ветка default
212     Вызывает checkNoEntry()
215 Возвращает true
```

<a id="sym-894655"></a>

## FRCSignatureProtocolAction::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/Signature/RCSignatureProtocolAction.cpp, строка 223 · function

```
void FRCSignatureProtocolAction::Initialize(const FRCSignatureField & InField)
```

AST · строки 223–263

```
225 Записывает в MinMappingDesc значение InField.PropertyDesc
226 Записывает в MaxMappingDesc значение InField.PropertyDesc
228 Записывает в MinMappingDesc.Name значение TEXT("Min")
229 Записывает в MaxMappingDesc.Name значение TEXT("Max")
231 Ветка препроцессора — #if WITH_EDITORONLY_DATA
234   Объявляет — static const TSet<FName, DefaultKeyFuncs<FName>, TFixedSetAllocator<2>> MetaDataToRemove = { TEXT("DisplayName"), TEXT("Tooltip"), };
240   Вызывает MinMappingDesc.MetaData.RemoveAll( [](const FPropertyBagPropertyDescMetaData& InMetaData) { return MetaDataToRemove.Contains(InMetaData.Key); })
247   Записывает в MaxMappingDesc.MetaData значение MinMappingDesc.MetaData
250 Записывает в PropertyDimension значение UE::RemoteControlProtocol::Private::GetPropertyDimension(GetPropertyStruct())
252 Объявляет — TArray<FName> ProtocolNames = IRemoteControlProtocolModule::Get().GetProtocolNames();
253 Если (!ProtocolNames.IsEmpty())
255   Если (ProtocolName.IsNone())
257     Записывает в ProtocolName значение ProtocolNames[0]
259   Вызывает UpdateProtocolEntity()
262 Вызывает UpdateMappingType()
```

<a id="sym-894656"></a>

## FRCSignatureProtocolAction::Initialize::__anon8926bdf00102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/Signature/RCSignatureProtocolAction.cpp, строка 242 · function

```
FRCSignatureProtocolAction::Initialize::__anon8926bdf00102(const FPropertyBagPropertyDescMetaData& InMetaData)
```

Лямбда AST · строки 242–244

```
241 Захват лямбды — []
243 Возвращает MetaDataToRemove.Contains(InMetaData.Key)
```

<a id="sym-894657"></a>

## FRCSignatureProtocolAction::IsSupported

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/Signature/RCSignatureProtocolAction.cpp, строка 265 · function

```
bool FRCSignatureProtocolAction::IsSupported(const FRCSignatureField & InField) const
```

AST · строки 265–269

```
267 Возвращает InField.PropertyDesc.ValueType == EPropertyBagPropertyType::Struct || InField.PropertyDesc.IsNumericType()
```

<a id="sym-894658"></a>

## FRCSignatureProtocolAction::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/Signature/RCSignatureProtocolAction.cpp, строка 271 · function

```
bool FRCSignatureProtocolAction::Execute(const FRCSignatureActionContext & InContext) const
```

AST · строки 271–307

```
273 Объявляет — TSharedPtr<IRemoteControlProtocol> Protocol = GetProtocol();
274 Если (!Protocol.IsValid())
276   Возвращает false
279 Если (PropertyDimension == 1)
281   Вызывает InContext.Property->ProtocolBindings.Empty(1)
282   Вызывает CreateProtocolEntity(InContext, *Protocol, 0xFF)
283   Возвращает true
286 Если (bSingleProtocolChannel)
288   Вызывает InContext.Property->ProtocolBindings.Empty(1)
289   Вызывает CreateProtocolEntity(InContext, *Protocol, OverrideMask)
291 Иначе
293   Вызывает InContext.Property->ProtocolBindings.Empty(PropertyDimension)
296   Цикл — for (uint8 Dimension = 0; Dimension < PropertyDimension; ++Dimension)
298     Объявляет — const uint8 Mask = 1 << Dimension;
299     Если (Mask & OverrideMask)
301       Вызывает CreateProtocolEntity(InContext, *Protocol, Mask)
306 Возвращает true
```

<a id="sym-894659"></a>

## FRCSignatureProtocolAction::PostEditChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/Signature/RCSignatureProtocolAction.cpp, строка 310 · function

```
void FRCSignatureProtocolAction::PostEditChange(const FPropertyChangedEvent & InPropertyChangedEvent,FEditPropertyChain * InPropertyThatChanged)
```

AST · строки 310–317

```
312 Если (InPropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(FRCSignatureProtocolAction, ProtocolName))
314   Вызывает UpdateProtocolEntity()
316 Вызывает UpdateMappingType()
```

<a id="sym-894660"></a>

## FRCSignatureProtocolAction::GetIcon

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/Signature/RCSignatureProtocolAction.cpp, строка 319 · function

```
FRCSignatureActionIcon FRCSignatureProtocolAction::GetIcon() const
```

AST · строки 319–325

```
321 Объявляет — FRCSignatureActionIcon Icon;
322 Записывает в Icon.StyleSetName значение TEXT("EditorStyle")
323 Записывает в Icon.StyleName значение TEXT("LevelEditor.Tabs.StatsViewer")
324 Возвращает Icon
```

<a id="sym-894661"></a>

## FRCSignatureProtocolAction::UpdateProtocolEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/Signature/RCSignatureProtocolAction.cpp, строка 328 · function

```
void FRCSignatureProtocolAction::UpdateProtocolEntity()
```

AST · строки 328–343

```
330 Объявляет — const TSharedPtr<IRemoteControlProtocol> Protocol = GetProtocol();
331 Если (!Protocol.IsValid())
333   Завершает вызов без значения
336 Объявляет — const UScriptStruct* ProtocolStruct = Protocol->GetProtocolScriptStruct();
338 Вызывает check(ProtocolStruct && ProtocolStruct->IsChildOf(FRemoteControlProtocolEntity::StaticStruct()))
339 Если (ProtocolStruct != ProtocolEntity.GetScriptStruct())
341   Вызывает ProtocolEntity.InitializeAsScriptStruct(ProtocolStruct, /*StructMemory*/nullptr)
```

<a id="sym-894662"></a>

## FRCSignatureProtocolAction::UpdateMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/Signature/RCSignatureProtocolAction.cpp, строка 345 · function

```
void FRCSignatureProtocolAction::UpdateMappingType()
```

AST · строки 345–352

```
347 Если (!Mappings.FindPropertyDescByName(MinMappingDesc.Name) || !Mappings.FindPropertyDescByName(MaxMappingDesc.Name))
349   Вызывает Mappings.Reset()
350   Вызывает Mappings.AddProperties({ MinMappingDesc, MaxMappingDesc })
```

<a id="sym-894663"></a>

## FRCSignatureProtocolAction::GetProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/Signature/RCSignatureProtocolAction.cpp, строка 354 · function

```
TSharedPtr<IRemoteControlProtocol> FRCSignatureProtocolAction::GetProtocol() const
```

AST · строки 354–357

```
356 Возвращает IRemoteControlProtocolModule::Get().GetProtocolByName(ProtocolName)
```

<a id="sym-894664"></a>

## FRCSignatureProtocolAction::CreateProtocolEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/Signature/RCSignatureProtocolAction.cpp, строка 359 · function

```
void FRCSignatureProtocolAction::CreateProtocolEntity(const FRCSignatureActionContext & InContext,IRemoteControlProtocol & InProtocol,uint8 InMask) const
```

AST · строки 359–383

```
361 Объявляет — const FGuid EntityId = InContext.Property->GetId();
362 Объявляет — FProperty* Property = InContext.Property->GetProperty();
364 Объявляет — TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> NewEntity = InProtocol.CreateNewProtocolEntity(Property , InContext.Preset , EntityId);
368 Если (const UScriptStruct* ScriptStruct = Cast<UScriptStruct>(NewEntity->GetStruct()))
370   Вызывает check(ProtocolEntity.GetScriptStruct() == ScriptStruct)
371   Вызывает ScriptStruct->CopyScriptStruct(NewEntity->Get(), ProtocolEntity.GetPtr())
373 Вызывает NewEntity->CastChecked<FRemoteControlProtocolEntity>()->Init(InContext.Preset, EntityId)
375 Объявляет — FRemoteControlProtocolBinding ProtocolBinding(ProtocolName, EntityId, NewEntity, FGuid::NewGuid());
376 Вызывает AddMappings(InContext, InProtocol, /*InOut*/ProtocolBinding)
378 Вызывает (*NewEntity)->ClearMask(RC_AllMasks)
379 Вызывает (*NewEntity)->EnableMask(static_cast<ERCMask>(InMask))
381 Вызывает InProtocol.Bind(NewEntity)
382 Вызывает InContext.Property->ProtocolBindings.Emplace(MoveTemp(ProtocolBinding))
```

<a id="sym-894665"></a>

## FRCSignatureProtocolAction::AddMappings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/Signature/RCSignatureProtocolAction.cpp, строка 385 · function

```
void FRCSignatureProtocolAction::AddMappings(const FRCSignatureActionContext & InContext,const IRemoteControlProtocol & InProtocol,FRemoteControlProtocolBinding & InOutBinding) const
```

AST · строки 385–420

```
389 Объявляет — const FRemoteControlProtocolEntity& ProtocolEntityRef = ProtocolEntity.Get();
391 Объявляет — FProperty* Property = InContext.Property->GetProperty();
393 Объявляет — const uint8 RangePropertySize = ProtocolEntityRef.GetRangePropertySize();
395 Объявляет — FRemoteControlProtocolMapping MinMapping(Property, RangePropertySize);
396 Объявляет — FRemoteControlProtocolMapping MaxMapping(Property, RangePropertySize);
398 Вызывает UE::RemoteControlProtocol::Private::SetMappingRange(ProtocolEntity.Get(), InProtocol, MinMapping, MaxMapping)
400 Объявляет — const uint8* MappingValue = Mappings.GetValue().GetMemory();
402 Объявляет — UE::RemoteControlProtocol::Private::FMappingTypeHelper MappingHelper(InContext, MappingSpace);
404 Если (const FPropertyBagPropertyDesc* Desc = Mappings.FindPropertyDescByName(MinMappingDesc.Name))
406   Объявляет — const uint8* MinValue = MappingValue + Desc->CachedProperty->GetOffset_ForInternal();
407   Вызывает MinMapping.SetRawMappingData(InContext.Preset, Property, MinValue)
408   Вызывает MappingHelper.TryApply(MinMapping)
411 Если (const FPropertyBagPropertyDesc* Desc = Mappings.FindPropertyDescByName(MaxMappingDesc.Name))
413   Объявляет — const uint8* MaxValue = MappingValue + Desc->CachedProperty->GetOffset_ForInternal();
414   Вызывает MaxMapping.SetRawMappingData(InContext.Preset, Property, MaxValue)
415   Вызывает MappingHelper.TryApply(MaxMapping)
418 Вызывает InOutBinding.AddMapping(MinMapping)
419 Вызывает InOutBinding.AddMapping(MaxMapping)
```

<a id="sym-894666"></a>

## FRCSignatureProtocolAction::GetPropertyStruct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Private/Signature/RCSignatureProtocolAction.cpp, строка 422 · function

```
const UScriptStruct * FRCSignatureProtocolAction::GetPropertyStruct() const
```

AST · строки 422–425

```
424 Возвращает Cast<UScriptStruct>(MinMappingDesc.ValueTypeObject)
```

<a id="sym-894667"></a>

## FProtocolColumn::FProtocolColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/IRemoteControlProtocol.h, строка 34 · prototype

```
FProtocolColumn::FProtocolColumn()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-894668"></a>

## FProtocolColumn::FProtocolColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/IRemoteControlProtocol.h, строка 36 · function

```
FProtocolColumn::FProtocolColumn(const FName & InColumnName,const FText & InDisplayText,float InColumnSize)
```

AST · строки 36–41

```
37 Инициализирует — : ColumnName(InColumnName) , DisplayText(InDisplayText) , ColumnSize(InColumnSize)
40 Пустое тело функции.
```

<a id="sym-894669"></a>

## GetTypeHash

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/IRemoteControlProtocol.h, строка 43 · function

```
uint32 GetTypeHash(const FProtocolColumn & OtherColumn)
```

Возвращает результат GetTypeHash с аргументами OtherColumn.ColumnName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает GetTypeHash(OtherColumn.ColumnName)
```

<a id="sym-894670"></a>

## FProtocolColumn::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/IRemoteControlProtocol.h, строка 48 · function

```
bool FProtocolColumn::operator ==(const FProtocolColumn & OtherColumn)
```

Результат определяет оператор == для левого операнда ColumnName и правого операнда OtherColumn.ColumnName.

AST · строки 48–51

```
50 Возвращает ColumnName == OtherColumn.ColumnName
```

<a id="sym-894671"></a>

## FProtocolColumn::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/IRemoteControlProtocol.h, строка 53 · function

```
bool FProtocolColumn::operator ==(const FProtocolColumn & OtherColumn) const
```

Результат определяет оператор == для левого операнда ColumnName и правого операнда OtherColumn.ColumnName.

AST · строки 53–56

```
55 Возвращает ColumnName == OtherColumn.ColumnName
```

<a id="sym-894672"></a>

## IRemoteControlProtocol::~IRemoteControlProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/IRemoteControlProtocol.h, строка 80 · function

```
IRemoteControlProtocol::~IRemoteControlProtocol()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-894673"></a>

## IRemoteControlProtocol::Init

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/IRemoteControlProtocol.h, строка 83 · prototype

```
void IRemoteControlProtocol::Init()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-894674"></a>

## IRemoteControlProtocol::CreateNewProtocolEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/IRemoteControlProtocol.h, строка 92 · prototype

```
FRemoteControlProtocolEntityPtr IRemoteControlProtocol::CreateNewProtocolEntity(FProperty * InProperty,URemoteControlPreset * InOwner,FGuid InPropertyId) const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-894675"></a>

## IRemoteControlProtocol::GetProtocolScriptStruct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/IRemoteControlProtocol.h, строка 95 · prototype

```
UScriptStruct * IRemoteControlProtocol::GetProtocolScriptStruct() const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-894676"></a>

## IRemoteControlProtocol::GetRangeInputTemplateProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/IRemoteControlProtocol.h, строка 98 · prototype

```
FProperty * IRemoteControlProtocol::GetRangeInputTemplateProperty() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894618)

Комментарий исходника

```
Get range input template Property
```

<a id="sym-894677"></a>

## IRemoteControlProtocol::Bind

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/IRemoteControlProtocol.h, строка 104 · prototype

```
void IRemoteControlProtocol::Bind(FRemoteControlProtocolEntityPtr InEntityPtr)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-894678"></a>

## IRemoteControlProtocol::Unbind

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/IRemoteControlProtocol.h, строка 110 · prototype

```
void IRemoteControlProtocol::Unbind(FRemoteControlProtocolEntityPtr InEntityPtr)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-894679"></a>

## IRemoteControlProtocol::UnbindAll

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/IRemoteControlProtocol.h, строка 113 · prototype

```
void IRemoteControlProtocol::UnbindAll()
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-894680"></a>

## IRemoteControlProtocol::OnBeginFrame

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/IRemoteControlProtocol.h, строка 116 · function

```
void IRemoteControlProtocol::OnBeginFrame()
```

Границы Ctags · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-894681"></a>

## IRemoteControlProtocol::OnEndFrame

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/IRemoteControlProtocol.h, строка 119 · function

```
void IRemoteControlProtocol::OnEndFrame()
```

Границы Ctags · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-894682"></a>

## IRemoteControlProtocol::QueueValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/IRemoteControlProtocol.h, строка 128 · prototype

```
void IRemoteControlProtocol::QueueValue(const FRemoteControlProtocolEntityPtr InProtocolEntity,const double InProtocolValue)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-894683"></a>

## IRemoteControlProtocol::GetRegisteredColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/IRemoteControlProtocol.h, строка 133 · prototype

```
FProtocolColumnPtr IRemoteControlProtocol::GetRegisteredColumn(const FName & ByColumnName) const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-894684"></a>

## IRemoteControlProtocol::GetRegisteredColumns

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/IRemoteControlProtocol.h, строка 136 · prototype

```
void IRemoteControlProtocol::GetRegisteredColumns(TSet<FName> & OutColumns)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-894685"></a>

## IRemoteControlProtocolModule::Get

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/IRemoteControlProtocolModule.h, строка 24 · function

```
IRemoteControlProtocolModule & IRemoteControlProtocolModule::Get()
```

Границы Ctags · строки 24–28

```
26 Объявляет — static const FName ModuleName = "RemoteControlProtocol";
27 Возвращает FModuleManager::LoadModuleChecked<IRemoteControlProtocolModule>(ModuleName)
```

<a id="sym-894686"></a>

## IRemoteControlProtocolModule::GetProtocolNum

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/IRemoteControlProtocolModule.h, строка 31 · prototype

```
int32 IRemoteControlProtocolModule::GetProtocolNum() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-894687"></a>

## IRemoteControlProtocolModule::GetProtocolNames

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/IRemoteControlProtocolModule.h, строка 34 · prototype

```
TArray<FName> IRemoteControlProtocolModule::GetProtocolNames() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-894688"></a>

## IRemoteControlProtocolModule::GetProtocolByName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/IRemoteControlProtocolModule.h, строка 37 · prototype

```
TSharedPtr<IRemoteControlProtocol> IRemoteControlProtocolModule::GetProtocolByName(FName InProtocolName) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-894689"></a>

## IRemoteControlProtocolModule::AddProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/IRemoteControlProtocolModule.h, строка 45 · prototype

```
bool IRemoteControlProtocolModule::AddProtocol(FName InProtocolName,TSharedRef<IRemoteControlProtocol> InProtocol)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-894690"></a>

## IRemoteControlProtocolModule::RemoveProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/IRemoteControlProtocolModule.h, строка 52 · prototype

```
void IRemoteControlProtocolModule::RemoveProtocol(FName InProtocolName,TSharedRef<IRemoteControlProtocol> InProtocol)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-894691"></a>

## IRemoteControlProtocolModule::ApplyProtocolBindings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/IRemoteControlProtocolModule.h, строка 55 · prototype

```
void IRemoteControlProtocolModule::ApplyProtocolBindings(URemoteControlPreset * InPreset) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-894692"></a>

## IRemoteControlProtocolModule::UnapplyProtocolBindings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/IRemoteControlProtocolModule.h, строка 58 · prototype

```
void IRemoteControlProtocolModule::UnapplyProtocolBindings(URemoteControlPreset * InPreset) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-894693"></a>

## IRemoteControlProtocolModule::EmptyProtocols

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/IRemoteControlProtocolModule.h, строка 61 · prototype

```
void IRemoteControlProtocolModule::EmptyProtocols()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-894694"></a>

## IRemoteControlProtocolModule::IsRCProtocolsDisable

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/IRemoteControlProtocolModule.h, строка 64 · prototype

```
bool IRemoteControlProtocolModule::IsRCProtocolsDisable() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-894695"></a>

## FRemoteControlProtocol::FRemoteControlProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/RemoteControlProtocol.h, строка 19 · prototype

```
FRemoteControlProtocol::FRemoteControlProtocol(FName InProtocolName)
```

Вхождение вызова · строки 19–19

```
19 В теле другой функции вызывается FRemoteControlProtocol(FName InProtocolName). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-894696"></a>

## FRemoteControlProtocol::~FRemoteControlProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/RemoteControlProtocol.h, строка 20 · prototype

```
FRemoteControlProtocol::~FRemoteControlProtocol()
```

[Разбор связанной реализации](symbols-0895.md#sym-894609)

<a id="sym-894697"></a>

## FRemoteControlProtocol::Init

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/RemoteControlProtocol.h, строка 23 · prototype

```
void FRemoteControlProtocol::Init()
```

[Разбор связанной реализации](symbols-0895.md#sym-894610)

Комментарий исходника

```
~ Begin IRemoteControlProtocol interface
```

<a id="sym-894698"></a>

## FRemoteControlProtocol::CreateNewProtocolEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/RemoteControlProtocol.h, строка 24 · prototype

```
FRemoteControlProtocolEntityPtr FRemoteControlProtocol::CreateNewProtocolEntity(FProperty * InProperty,URemoteControlPreset * InOwner,FGuid InPropertyId) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894611)

<a id="sym-894699"></a>

## FRemoteControlProtocol::QueueValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/RemoteControlProtocol.h, строка 25 · prototype

```
void FRemoteControlProtocol::QueueValue(const FRemoteControlProtocolEntityPtr InProtocolEntity,const double InProtocolValue)
```

[Разбор связанной реализации](symbols-0895.md#sym-894612)

<a id="sym-894700"></a>

## FRemoteControlProtocol::OnBeginFrame

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/RemoteControlProtocol.h, строка 26 · prototype

```
void FRemoteControlProtocol::OnBeginFrame()
```

[Разбор связанной реализации](symbols-0895.md#sym-894613)

<a id="sym-894701"></a>

## FRemoteControlProtocol::GetRegisteredColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/RemoteControlProtocol.h, строка 30 · prototype

```
FProtocolColumnPtr FRemoteControlProtocol::GetRegisteredColumn(const FName & ByColumnName) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894614)

<a id="sym-894702"></a>

## FRemoteControlProtocol::GetRegisteredColumns

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/RemoteControlProtocol.h, строка 32 · prototype

```
void FRemoteControlProtocol::GetRegisteredColumns(TSet<FName> & OutColumns)
```

[Разбор связанной реализации](symbols-0895.md#sym-894615)

<a id="sym-894703"></a>

## FRemoteControlProtocol::CreateProtocolComparator

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/RemoteControlProtocol.h, строка 43 · prototype

```
TFunction<bool (FRemoteControlProtocolEntityWeakPtr InProtocolEntityWeakPtr)> FRemoteControlProtocol::CreateProtocolComparator(FGuid InPropertyId)
```

[Разбор связанной реализации](symbols-0895.md#sym-894616)

Комментарий исходника

```
Helper function for comparing the Protocol Entity with given Property Id inside returned lambda
@param InPropertyId Property unique Id
@return Lambda function with ProtocolEntityWeakPtr as argument
```

<a id="sym-894704"></a>

## FRemoteControlProtocol::RegisterColumns

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/RemoteControlProtocol.h, строка 50 · function

```
void FRemoteControlProtocol::RegisterColumns()
```

Границы Ctags · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-894705"></a>

## FRCSignatureProtocolAction::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/Signature/RCSignatureProtocolAction.h, строка 28 · prototype

```
void FRCSignatureProtocolAction::Initialize(const FRCSignatureField & InField)
```

[Разбор связанной реализации](symbols-0895.md#sym-894655)

Комментарий исходника

```
~ Begin FRCSignatureAction
```

<a id="sym-894706"></a>

## FRCSignatureProtocolAction::IsSupported

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/Signature/RCSignatureProtocolAction.h, строка 29 · prototype

```
bool FRCSignatureProtocolAction::IsSupported(const FRCSignatureField & InField) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894657)

<a id="sym-894707"></a>

## FRCSignatureProtocolAction::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/Signature/RCSignatureProtocolAction.h, строка 30 · prototype

```
bool FRCSignatureProtocolAction::Execute(const FRCSignatureActionContext & InContext) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894658)

<a id="sym-894708"></a>

## FRCSignatureProtocolAction::PostEditChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/Signature/RCSignatureProtocolAction.h, строка 32 · prototype

```
void FRCSignatureProtocolAction::PostEditChange(const FPropertyChangedEvent & InPropertyChangedEvent,FEditPropertyChain * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0895.md#sym-894659)

<a id="sym-894709"></a>

## FRCSignatureProtocolAction::GetIcon

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/Signature/RCSignatureProtocolAction.h, строка 33 · prototype

```
FRCSignatureActionIcon FRCSignatureProtocolAction::GetIcon() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894660)

<a id="sym-894710"></a>

## FRCSignatureProtocolAction::UpdateProtocolEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/Signature/RCSignatureProtocolAction.h, строка 37 · prototype

```
void FRCSignatureProtocolAction::UpdateProtocolEntity()
```

[Разбор связанной реализации](symbols-0895.md#sym-894661)

<a id="sym-894711"></a>

## FRCSignatureProtocolAction::UpdateMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/Signature/RCSignatureProtocolAction.h, строка 39 · prototype

```
void FRCSignatureProtocolAction::UpdateMappingType()
```

[Разбор связанной реализации](symbols-0895.md#sym-894662)

<a id="sym-894712"></a>

## FRCSignatureProtocolAction::GetProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/Signature/RCSignatureProtocolAction.h, строка 41 · prototype

```
TSharedPtr<IRemoteControlProtocol> FRCSignatureProtocolAction::GetProtocol() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894663)

<a id="sym-894713"></a>

## FRCSignatureProtocolAction::CreateProtocolEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/Signature/RCSignatureProtocolAction.h, строка 43 · prototype

```
void FRCSignatureProtocolAction::CreateProtocolEntity(const FRCSignatureActionContext & InContext,IRemoteControlProtocol & InProtocol,uint8 InMask) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894664)

<a id="sym-894714"></a>

## FRCSignatureProtocolAction::AddMappings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/Signature/RCSignatureProtocolAction.h, строка 45 · prototype

```
void FRCSignatureProtocolAction::AddMappings(const FRCSignatureActionContext & InContext,const IRemoteControlProtocol & InProtocol,FRemoteControlProtocolBinding & InOutBinding) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894665)

<a id="sym-894715"></a>

## FRCSignatureProtocolAction::GetPropertyStruct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/Public/Signature/RCSignatureProtocolAction.h, строка 47 · prototype

```
const UScriptStruct * FRCSignatureProtocolAction::GetPropertyStruct() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894666)

<a id="sym-894716"></a>

## UE::RemoteControlProtocolWidgets::Private::CreateProtocolPicker

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Customizations/RCSignatureProtocolActionCustomization.cpp, строка 16 · function

```
TSharedRef<SWidget> UE::RemoteControlProtocolWidgets::Private::CreateProtocolPicker(const TSharedRef<IPropertyHandle> & InProtocolNameHandle)
```

AST · строки 16–51

```
18 Объявляет — const TSharedRef<TArray<FName>> ProtocolOptions = MakeShared<TArray<FName>>();
20 Объявляет — FName CurrentValue;
21 Вызывает InProtocolNameHandle->GetValue(CurrentValue)
23 Возвращает SNew(SComboBox<FName>) .OptionsSource(&*ProtocolOptions) // ProtocolOptions is captured by copy in a lambda below, keeping it valid .InitiallySelectedItem(CurrentValue) .OnComboBoxOpening_Lambda([ProtocolOptions]() { *ProtocolOptions = IRemoteControlProtocolModule::Get().GetProtocolNames(); }) .OnGenerateWidget_Lambda([](FName InName) { return SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::FromName(InName)); }) .OnSelectionChanged_Lambda([InProtocolNameHandle](FName InName, ESelectInfo::Type) { InProtocolNameHandle->SetValue(InName); }) .Content() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([InProtocolNameHandle]()->FText { FName CurrentValue; InProtocolNameHandle->GetValue(CurrentValue); return FText::FromName(CurrentValue); }) ]
```

<a id="sym-894717"></a>

## UE::RemoteControlProtocolWidgets::Private::CreateProtocolPicker::__anon13bbc5ba0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Customizations/RCSignatureProtocolActionCustomization.cpp, строка 27 · function

```
UE::RemoteControlProtocolWidgets::Private::CreateProtocolPicker::__anon13bbc5ba0102()
```

Лямбда AST · строки 27–29

```
26 Захват лямбды — [ProtocolOptions]
28 Записывает в *ProtocolOptions значение IRemoteControlProtocolModule::Get().GetProtocolNames()
```

<a id="sym-894718"></a>

## UE::RemoteControlProtocolWidgets::Private::CreateProtocolPicker::__anon13bbc5ba0202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Customizations/RCSignatureProtocolActionCustomization.cpp, строка 31 · function

```
UE::RemoteControlProtocolWidgets::Private::CreateProtocolPicker::__anon13bbc5ba0202(FName InName)
```

Лямбда AST · строки 31–35

```
30 Захват лямбды — []
32 Возвращает SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::FromName(InName))
```

<a id="sym-894719"></a>

## UE::RemoteControlProtocolWidgets::Private::CreateProtocolPicker::__anon13bbc5ba0302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Customizations/RCSignatureProtocolActionCustomization.cpp, строка 37 · function

```
UE::RemoteControlProtocolWidgets::Private::CreateProtocolPicker::__anon13bbc5ba0302(FName InName, ESelectInfo::Type)
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — [InProtocolNameHandle]
38 Вызывает InProtocolNameHandle->SetValue(InName)
```

<a id="sym-894720"></a>

## UE::RemoteControlProtocolWidgets::Private::CreateProtocolPicker::__anon13bbc5ba0402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Customizations/RCSignatureProtocolActionCustomization.cpp, строка 45 · function

```
FText UE::RemoteControlProtocolWidgets::Private::CreateProtocolPicker::__anon13bbc5ba0402()
```

Лямбда AST · строки 45–49

```
44 Захват лямбды — [InProtocolNameHandle]
46 Объявляет — FName CurrentValue;
47 Вызывает InProtocolNameHandle->GetValue(CurrentValue)
48 Возвращает FText::FromName(CurrentValue)
```

<a id="sym-894721"></a>

## FRCSignatureProtocolActionCustomization::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Customizations/RCSignatureProtocolActionCustomization.cpp, строка 54 · function

```
TSharedRef<IDetailCustomization> FRCSignatureProtocolActionCustomization::MakeInstance()
```

AST · строки 54–57

```
56 Возвращает MakeShared<FRCSignatureProtocolActionCustomization>()
```

<a id="sym-894722"></a>

## FRCSignatureProtocolActionCustomization::CustomizeDetails

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Customizations/RCSignatureProtocolActionCustomization.cpp, строка 59 · function

```
void FRCSignatureProtocolActionCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 59–96

```
61 Объявляет — const TSharedRef<IPropertyHandle> ProtocolNameHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(FRCSignatureProtocolAction, ProtocolName));
62 Объявляет — const TSharedRef<IPropertyHandle> ProtocolEntityHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(FRCSignatureProtocolAction, ProtocolEntity));
63 Объявляет — const TSharedRef<IPropertyHandle> OverrideMaskHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(FRCSignatureProtocolAction, OverrideMask));
64 Объявляет — const TSharedRef<IPropertyHandle> SingleProtocolChannelHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(FRCSignatureProtocolAction, bSingleProtocolChannel));
66 Вызывает InDetailBuilder.HideProperty(ProtocolNameHandle)
67 Вызывает InDetailBuilder.HideProperty(ProtocolEntityHandle)
68 Вызывает InDetailBuilder.HideProperty(OverrideMaskHandle)
69 Вызывает InDetailBuilder.HideProperty(SingleProtocolChannelHandle)
71 Объявляет — IDetailCategoryBuilder& ProtocolCategory = InDetailBuilder.EditCategory(TEXT("Protocol"));
73 Операция — ProtocolCategory.AddProperty(ProtocolNameHandle) .CustomWidget() .NameContent() [ ProtocolNameHandle->CreatePropertyNameWidget() ] .ValueContent() [ UE::RemoteControlProtocolWidgets::Private::CreateProtocolPicker(ProtocolNameHandle) ]
84 Вызывает ProtocolCategory.AddProperty(ProtocolEntityHandle)
85 Операция — ProtocolCategory.AddProperty(OverrideMaskHandle) .CustomWidget() .NameContent() [ OverrideMaskHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SRCSignatureProtocolMaskProperty, OverrideMaskHandle, GetProtocolActions(InDetailBuilder)) ]
95 Вызывает ProtocolCategory.AddProperty(SingleProtocolChannelHandle)
```

<a id="sym-894723"></a>

## FRCSignatureProtocolActionCustomization::GetProtocolActions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Customizations/RCSignatureProtocolActionCustomization.cpp, строка 98 · function

```
TArray<const FRCSignatureProtocolAction *,TInlineAllocator<1>> FRCSignatureProtocolActionCustomization::GetProtocolActions(IDetailLayoutBuilder & InDetailBuilder) const
```

AST · строки 98–122

```
100 Объявляет — TArray<const FRCSignatureProtocolAction*, TInlineAllocator<1>> ProtocolActions;
102 Объявляет — const UScriptStruct* ProtocolActionStruct = FRCSignatureProtocolAction::StaticStruct();
104 Объявляет — TArray<TSharedPtr<FStructOnScope>> StructOnScopes;
105 Вызывает InDetailBuilder.GetStructsBeingCustomized(StructOnScopes)
107 Если (!StructOnScopes.IsEmpty())
109   Вызывает ProtocolActions.Reserve(StructOnScopes.Num())
110   Перебор — for (const TSharedPtr<FStructOnScope>& StructOnScope : StructOnScopes)
112     Если (StructOnScope.IsValid())
114       Объявляет — const UStruct* ScriptStruct = StructOnScope->GetStruct();
115       Вызывает check(ScriptStruct == ProtocolActionStruct)
116       Вызывает ProtocolActions.Add(reinterpret_cast<const FRCSignatureProtocolAction*>(StructOnScope->GetStructMemory()))
121 Возвращает ProtocolActions
```

<a id="sym-894724"></a>

## FRCSignatureProtocolActionCustomization::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Customizations/RCSignatureProtocolActionCustomization.h, строка 12 · prototype

```
TSharedRef<IDetailCustomization> FRCSignatureProtocolActionCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0895.md#sym-894721)

<a id="sym-894725"></a>

## FRCSignatureProtocolActionCustomization::CustomizeDetails

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Customizations/RCSignatureProtocolActionCustomization.h, строка 15 · prototype

```
void FRCSignatureProtocolActionCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0895.md#sym-894722)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-894726"></a>

## FRCSignatureProtocolActionCustomization::GetProtocolActions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Customizations/RCSignatureProtocolActionCustomization.h, строка 19 · prototype

```
TArray<const FRCSignatureProtocolAction *,TInlineAllocator<1>> FRCSignatureProtocolActionCustomization::GetProtocolActions(IDetailLayoutBuilder & InDetailBuilder) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894723)

<a id="sym-894727"></a>

## TRemoteControlProtocolCommandChange::DECLARE_DELEGATE_TwoParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ProtocolCommandChange.h, строка 14 · prototype

```
TRemoteControlProtocolCommandChange::DECLARE_DELEGATE_TwoParams(FOnUndoRedoDelegate,URemoteControlPreset *,const ChangeArgsType &)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnUndoRedoDelegate,URemoteControlPreset *,const ChangeArgsType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-894728"></a>

## TRemoteControlProtocolCommandChange::TRemoteControlProtocolCommandChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ProtocolCommandChange.h, строка 16 · prototype

```
TRemoteControlProtocolCommandChange::TRemoteControlProtocolCommandChange(URemoteControlPreset * InPreset,ChangeArgsType && InChangeArgs,FOnUndoRedoDelegate && InOnApply,FOnUndoRedoDelegate && InOnRevert)
```

[Разбор связанной реализации](symbols-0895.md#sym-894732)

<a id="sym-894729"></a>

## TRemoteControlProtocolCommandChange::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ProtocolCommandChange.h, строка 18 · prototype

```
void TRemoteControlProtocolCommandChange::Apply(UObject * InObject)
```

[Разбор связанной реализации](symbols-0895.md#sym-894733)

<a id="sym-894730"></a>

## TRemoteControlProtocolCommandChange::Revert

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ProtocolCommandChange.h, строка 19 · prototype

```
void TRemoteControlProtocolCommandChange::Revert(UObject * InObject)
```

[Разбор связанной реализации](symbols-0895.md#sym-894734)

<a id="sym-894731"></a>

## TRemoteControlProtocolCommandChange::ToString

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ProtocolCommandChange.h, строка 20 · function

```
FString TRemoteControlProtocolCommandChange::ToString() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает TEXT("")
```

<a id="sym-894732"></a>

## TRemoteControlProtocolCommandChange::TRemoteControlProtocolCommandChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ProtocolCommandChange.h, строка 30 · function

```
TRemoteControlProtocolCommandChange::TRemoteControlProtocolCommandChange(URemoteControlPreset * InPreset,ChangeArgsType && InChangeArgs,FOnUndoRedoDelegate && InOnApply,FOnUndoRedoDelegate && InOnRevert)
```

AST · строки 30–35

```
31 Инициализирует — : PresetPtr(InPreset) , ChangeArgs(MoveTemp(InChangeArgs)) , OnApply(MoveTemp(InOnApply)) , OnRevert(MoveTemp(InOnRevert))
35 Пустое тело функции.
```

<a id="sym-894733"></a>

## TRemoteControlProtocolCommandChange::Apply

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ProtocolCommandChange.h, строка 38 · function

```
void TRemoteControlProtocolCommandChange::Apply(UObject * InObject)
```

AST · строки 38–44

```
40 Если (URemoteControlPreset* Preset = PresetPtr.Get())
42   Вызывает OnApply.ExecuteIfBound(Preset, ChangeArgs)
```

<a id="sym-894734"></a>

## TRemoteControlProtocolCommandChange::Revert

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ProtocolCommandChange.h, строка 47 · function

```
void TRemoteControlProtocolCommandChange::Revert(UObject * InObject)
```

AST · строки 47–53

```
49 Если (URemoteControlPreset* Preset = PresetPtr.Get())
51   Вызывает OnRevert.ExecuteIfBound(Preset, ChangeArgs)
```

<a id="sym-894735"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogRemoteControlProtocolWidgets)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-894736"></a>

## FRemoteControlProtocolWidgetsModule::StartupModule

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.cpp, строка 18 · function

```
void FRemoteControlProtocolWidgetsModule::StartupModule()
```

AST · строки 18–25

```
20 Вызывает FProtocolPanelStyle::Initialize()
22 Вызывает RegisterPropertyEditorCustomizations()
24 Вызывает OnActiveProtocolChanged().AddRaw(this, &FRemoteControlProtocolWidgetsModule::SetActiveProtocolName)
```

<a id="sym-894737"></a>

## FRemoteControlProtocolWidgetsModule::ShutdownModule

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.cpp, строка 27 · function

```
void FRemoteControlProtocolWidgetsModule::ShutdownModule()
```

AST · строки 27–34

```
29 Вызывает FProtocolPanelStyle::Shutdown()
31 Вызывает UnregisterPropertyEditorCustomizations()
33 Вызывает OnActiveProtocolChanged().RemoveAll(this)
```

<a id="sym-894738"></a>

## FRemoteControlProtocolWidgetsModule::AddProtocolBinding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.cpp, строка 36 · function

```
void FRemoteControlProtocolWidgetsModule::AddProtocolBinding(const FName InProtocolName)
```

AST · строки 36–44

```
38 Если (!RCProtocolBindingList.IsValid())
40   Завершает вызов без значения
43 Вызывает RCProtocolBindingList->AddProtocolBinding(InProtocolName)
```

<a id="sym-894739"></a>

## FRemoteControlProtocolWidgetsModule::GenerateDetailsForEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.cpp, строка 46 · function

```
TSharedRef<SWidget> FRemoteControlProtocolWidgetsModule::GenerateDetailsForEntity(URemoteControlPreset * InPreset,const FGuid & InFieldId,const EExposedFieldType & InFieldType)
```

AST · строки 46–73

```
48 Вызывает check(InPreset)
50 Вызывает ResetProtocolBindingList()
52 Если (!InFieldId.IsValid())
54   Возвращает SNullWidget::NullWidget
58 Если (const UScriptStruct* PropertyStruct = InPreset->GetExposedEntityType(InFieldId))
60   Если (PropertyStruct->IsChildOf(FRemoteControlProperty::StaticStruct()))
62     Объявляет — TSharedRef<FProtocolEntityViewModel> EntityViewModel = FProtocolEntityViewModel::Create(InPreset, InFieldId);
64     Вызывает EntityViewModel->OnBindingAdded().AddRaw(this, &FRemoteControlProtocolWidgetsModule::OnBindingAdded)
66     Вызывает EntityViewModel->OnBindingRemoved().AddRaw(this, &FRemoteControlProtocolWidgetsModule::OnBindingRemoved)
68     Возвращает SAssignNew(RCProtocolBindingList, SRCProtocolBindingList, EntityViewModel)
72 Возвращает SNullWidget::NullWidget
```

<a id="sym-894740"></a>

## FRemoteControlProtocolWidgetsModule::ResetProtocolBindingList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.cpp, строка 75 · function

```
void FRemoteControlProtocolWidgetsModule::ResetProtocolBindingList()
```

Выполняет присваивание RCProtocolBindingList из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–78

```
77 Записывает в RCProtocolBindingList значение nullptr
```

<a id="sym-894741"></a>

## FRemoteControlProtocolWidgetsModule::GetProtocolBindingList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.cpp, строка 80 · function

```
TSharedPtr<IRCProtocolBindingList> FRemoteControlProtocolWidgetsModule::GetProtocolBindingList() const
```

AST · строки 80–83

```
82 Возвращает RCProtocolBindingList
```

<a id="sym-894742"></a>

## FRemoteControlProtocolWidgetsModule::GetSelectedProtocolName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.cpp, строка 85 · function

```
const FName FRemoteControlProtocolWidgetsModule::GetSelectedProtocolName() const
```

AST · строки 85–88

```
87 Возвращает ActiveProtocolName
```

<a id="sym-894743"></a>

## FRemoteControlProtocolWidgetsModule::OnProtocolBindingAddedOrRemoved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.cpp, строка 90 · function

```
FOnProtocolBindingAddedOrRemoved & FRemoteControlProtocolWidgetsModule::OnProtocolBindingAddedOrRemoved()
```

Границы Ctags · строки 90–93

```
92 Возвращает OnProtocolBindingAddedOrRemovedDelegate
```

<a id="sym-894744"></a>

## FRemoteControlProtocolWidgetsModule::OnActiveProtocolChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.cpp, строка 95 · function

```
FOnActiveProtocolChanged & FRemoteControlProtocolWidgetsModule::OnActiveProtocolChanged()
```

Границы Ctags · строки 95–98

```
97 Возвращает OnActiveProtocolChangedDelegate
```

<a id="sym-894745"></a>

## FRemoteControlProtocolWidgetsModule::OnBindingAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.cpp, строка 100 · function

```
void FRemoteControlProtocolWidgetsModule::OnBindingAdded(TSharedRef<FProtocolBindingViewModel> InBindingViewModel)
```

Передаёт управление OnProtocolBindingAddedOrRemovedDelegate.Broadcast с аргументами ERCProtocolBinding::Added. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает OnProtocolBindingAddedOrRemovedDelegate.Broadcast(ERCProtocolBinding::Added)
```

<a id="sym-894746"></a>

## FRemoteControlProtocolWidgetsModule::OnBindingRemoved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.cpp, строка 105 · function

```
void FRemoteControlProtocolWidgetsModule::OnBindingRemoved(FGuid InBindingId)
```

Передаёт управление OnProtocolBindingAddedOrRemovedDelegate.Broadcast с аргументами ERCProtocolBinding::Removed. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает OnProtocolBindingAddedOrRemovedDelegate.Broadcast(ERCProtocolBinding::Removed)
```

<a id="sym-894747"></a>

## FRemoteControlProtocolWidgetsModule::SetActiveProtocolName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.cpp, строка 110 · function

```
void FRemoteControlProtocolWidgetsModule::SetActiveProtocolName(const FName InProtocolName)
```

AST · строки 110–131

```
112 Если (ActiveProtocolName == InProtocolName)
114   Завершает вызов без значения
117 Записывает в ActiveProtocolName значение InProtocolName
119 Объявляет — URemoteControlProtocolWidgetsSettings* Settings = GetMutableDefault<URemoteControlProtocolWidgetsSettings>();
121 Записывает в Settings->PreferredProtocol значение ActiveProtocolName
123 Вызывает Settings->PostEditChange()
125 Вызывает Settings->SaveConfig()
127 Если (RCProtocolBindingList.IsValid())
129   Вызывает RCProtocolBindingList->Refresh()
```

<a id="sym-894748"></a>

## FRemoteControlProtocolWidgetsModule::RegisterPropertyEditorCustomizations

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.cpp, строка 133 · function

```
void FRemoteControlProtocolWidgetsModule::RegisterPropertyEditorCustomizations()
```

AST · строки 133–139

```
135 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
137 Вызывает PropertyEditorModule.RegisterCustomClassLayout(FRCSignatureProtocolAction::StaticStruct()->GetFName() , FOnGetDetailCustomizationInstance::CreateStatic(&FRCSignatureProtocolActionCustomization::MakeInstance))
```

<a id="sym-894749"></a>

## FRemoteControlProtocolWidgetsModule::UnregisterPropertyEditorCustomizations

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.cpp, строка 141 · function

```
void FRemoteControlProtocolWidgetsModule::UnregisterPropertyEditorCustomizations()
```

AST · строки 141–152

```
143 Если (!UObjectInitialized())
145   Завершает вызов без значения
148 Если (FPropertyEditorModule* PropertyEditorModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
150   Вызывает PropertyEditorModule->UnregisterCustomClassLayout(FRCSignatureProtocolAction::StaticStruct()->GetFName())
```

<a id="sym-894750"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.cpp, строка 154 · prototype

```
IMPLEMENT_MODULE(FRemoteControlProtocolWidgetsModule,RemoteControlProtocolWidgets)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-894751"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRemoteControlProtocolWidgets,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-894752"></a>

## FRemoteControlProtocolWidgetsModule::StartupModule

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.h, строка 19 · prototype

```
void FRemoteControlProtocolWidgetsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0895.md#sym-894736)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-894753"></a>

## FRemoteControlProtocolWidgetsModule::ShutdownModule

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.h, строка 20 · prototype

```
void FRemoteControlProtocolWidgetsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0895.md#sym-894737)

<a id="sym-894754"></a>

## FRemoteControlProtocolWidgetsModule::AddProtocolBinding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.h, строка 24 · prototype

```
void FRemoteControlProtocolWidgetsModule::AddProtocolBinding(const FName InProtocolName)
```

[Разбор связанной реализации](symbols-0895.md#sym-894738)

Комментарий исходника

```
~ Begin IRemoteControlProtocolWidgetsModule Interface
```

<a id="sym-894755"></a>

## FRemoteControlProtocolWidgetsModule::GenerateDetailsForEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.h, строка 25 · prototype

```
TSharedRef<SWidget> FRemoteControlProtocolWidgetsModule::GenerateDetailsForEntity(URemoteControlPreset * InPreset,const FGuid & InFieldId,const EExposedFieldType & InFieldType)
```

[Разбор связанной реализации](symbols-0895.md#sym-894739)

<a id="sym-894756"></a>

## FRemoteControlProtocolWidgetsModule::ResetProtocolBindingList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.h, строка 26 · prototype

```
void FRemoteControlProtocolWidgetsModule::ResetProtocolBindingList()
```

[Разбор связанной реализации](symbols-0895.md#sym-894740)

<a id="sym-894757"></a>

## FRemoteControlProtocolWidgetsModule::GetProtocolBindingList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.h, строка 27 · prototype

```
TSharedPtr<IRCProtocolBindingList> FRemoteControlProtocolWidgetsModule::GetProtocolBindingList() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894741)

<a id="sym-894758"></a>

## FRemoteControlProtocolWidgetsModule::GetSelectedProtocolName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.h, строка 28 · prototype

```
const FName FRemoteControlProtocolWidgetsModule::GetSelectedProtocolName() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894742)

<a id="sym-894759"></a>

## FRemoteControlProtocolWidgetsModule::OnProtocolBindingAddedOrRemoved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.h, строка 29 · prototype

```
FOnProtocolBindingAddedOrRemoved & FRemoteControlProtocolWidgetsModule::OnProtocolBindingAddedOrRemoved()
```

[Разбор связанной реализации](symbols-0895.md#sym-894743)

<a id="sym-894760"></a>

## FRemoteControlProtocolWidgetsModule::OnActiveProtocolChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.h, строка 30 · prototype

```
FOnActiveProtocolChanged & FRemoteControlProtocolWidgetsModule::OnActiveProtocolChanged()
```

[Разбор связанной реализации](symbols-0895.md#sym-894744)

<a id="sym-894761"></a>

## FRemoteControlProtocolWidgetsModule::OnBindingAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.h, строка 36 · prototype

```
void FRemoteControlProtocolWidgetsModule::OnBindingAdded(TSharedRef<FProtocolBindingViewModel> InBindingViewModel)
```

[Разбор связанной реализации](symbols-0895.md#sym-894745)

Комментарий исходника

```
Called when binding is added.
```

<a id="sym-894762"></a>

## FRemoteControlProtocolWidgetsModule::OnBindingRemoved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.h, строка 39 · prototype

```
void FRemoteControlProtocolWidgetsModule::OnBindingRemoved(FGuid InBindingId)
```

[Разбор связанной реализации](symbols-0895.md#sym-894746)

Комментарий исходника

```
Called when binding is removed.
```

<a id="sym-894763"></a>

## FRemoteControlProtocolWidgetsModule::SetActiveProtocolName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.h, строка 42 · prototype

```
void FRemoteControlProtocolWidgetsModule::SetActiveProtocolName(const FName InProtocolName)
```

[Разбор связанной реализации](symbols-0895.md#sym-894747)

Комментарий исходника

```
Sets the selected protocol in the list and user setting.
```

<a id="sym-894764"></a>

## FRemoteControlProtocolWidgetsModule::RegisterPropertyEditorCustomizations

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.h, строка 44 · prototype

```
void FRemoteControlProtocolWidgetsModule::RegisterPropertyEditorCustomizations()
```

[Разбор связанной реализации](symbols-0895.md#sym-894748)

<a id="sym-894765"></a>

## FRemoteControlProtocolWidgetsModule::UnregisterPropertyEditorCustomizations

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/RemoteControlProtocolWidgetsModule.h, строка 45 · prototype

```
void FRemoteControlProtocolWidgetsModule::UnregisterPropertyEditorCustomizations()
```

[Разбор связанной реализации](symbols-0895.md#sym-894749)

<a id="sym-894766"></a>

## FProtocolPanelStyle::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Styling/ProtocolPanelStyle.cpp, строка 20 · function

```
void FProtocolPanelStyle::Initialize()
```

AST · строки 20–35

```
22 Если (StyleSet.IsValid())
24   Завершает вызов без значения
27 Записывает в StyleSet значение MakeShared<FSlateStyleSet>(GetStyleSetName())
28 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
29 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
32 Вызывает SetupWidgetStyles(StyleSet.ToSharedRef())
34 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-894767"></a>

## FProtocolPanelStyle::Shutdown

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Styling/ProtocolPanelStyle.cpp, строка 37 · function

```
void FProtocolPanelStyle::Shutdown()
```

AST · строки 37–45

```
39 Если (StyleSet.IsValid())
41   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
42   Вызывает ensure(StyleSet.IsUnique())
43   Вызывает StyleSet.Reset()
```

<a id="sym-894768"></a>

## FProtocolPanelStyle::Get

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Styling/ProtocolPanelStyle.cpp, строка 47 · function

```
TSharedPtr<ISlateStyle> FProtocolPanelStyle::Get()
```

AST · строки 47–50

```
49 Возвращает StyleSet
```

<a id="sym-894769"></a>

## FProtocolPanelStyle::GetStyleSetName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Styling/ProtocolPanelStyle.cpp, строка 52 · function

```
FName FProtocolPanelStyle::GetStyleSetName()
```

AST · строки 52–56

```
54 Объявляет — static const FName ProtocolPanelStyleName(TEXT("ProtocolPanelStyle"));
55 Возвращает ProtocolPanelStyleName
```

<a id="sym-894770"></a>

## FProtocolPanelStyle::InContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Styling/ProtocolPanelStyle.cpp, строка 58 · function

```
FString FProtocolPanelStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 58–62

```
60 Объявляет — static const FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("RemoteControl"))->GetBaseDir() + TEXT("/Resources");
61 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-894771"></a>

## FProtocolPanelStyle::SetupWidgetStyles

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Styling/ProtocolPanelStyle.cpp, строка 64 · function

```
void FProtocolPanelStyle::SetupWidgetStyles(TSharedRef<FSlateStyleSet> InStyle)
```

AST · строки 64–94

```
66 Объявляет — const ISlateStyle& AppStyle = FAppStyle::Get();
69 Объявляет — FSlateBrush ContentAreaBrushDark = BOX_BRUSH("Common/DarkGroupBorder", FMargin(4.f / 16.f), FLinearColor(0.5f, 0.5f, 0.5f, 1.f));
70 Объявляет — FSlateBrush ContentAreaBrushLight = BOX_BRUSH("Common/LightGroupBorder", FMargin(4.f / 16.f));
72 Объявляет — FCheckBoxStyle MaskButtonStyle = AppStyle.GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox");
73 Вызывает MaskButtonStyle.SetCheckBoxType(ESlateCheckBoxType::ToggleButton)
74 Вызывает MaskButtonStyle.SetPadding(0.f)
77 Объявляет — const FStyleFonts& StyleFonts = FStyleFonts::Get();
79 Объявляет — const FTextBlockStyle& PlainTextStyle = AppStyle.GetWidgetStyle<FTextBlockStyle>("NormalText");
81 Объявляет — const FTextBlockStyle BoldTextStyle = FTextBlockStyle(PlainTextStyle).SetFont(StyleFonts.NormalBold);
83 Объявляет — FProtocolWidgetStyle ProtocolMaskWidgetStyle = FProtocolWidgetStyle() .SetContentAreaBrush(FSlateColorBrush(FStyleColors::Panel)) .SetContentAreaBrushDark(ContentAreaBrushDark) .SetContentAreaBrushLight(ContentAreaBrushLight) .SetMaskButtonStyle(MaskButtonStyle) .SetBoldTextStyle(BoldTextStyle) .SetPlainTextStyle(PlainTextStyle);
93 Вызывает StyleSet->Set("ProtocolsPanel.Widgets.Mask", ProtocolMaskWidgetStyle)
```

<a id="sym-894772"></a>

## FProtocolPanelStyle::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Styling/ProtocolPanelStyle.h, строка 19 · prototype

```
void FProtocolPanelStyle::Initialize()
```

[Разбор связанной реализации](symbols-0895.md#sym-894766)

Комментарий исходника

```
Initialize the style set.
```

<a id="sym-894773"></a>

## FProtocolPanelStyle::Shutdown

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Styling/ProtocolPanelStyle.h, строка 24 · prototype

```
void FProtocolPanelStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0895.md#sym-894767)

Комментарий исходника

```
Shutdown the style set.
```

<a id="sym-894774"></a>

## FProtocolPanelStyle::Get

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Styling/ProtocolPanelStyle.h, строка 29 · prototype

```
TSharedPtr<ISlateStyle> FProtocolPanelStyle::Get()
```

[Разбор связанной реализации](symbols-0895.md#sym-894768)

Комментарий исходника

```
Static getter for the style set.
```

<a id="sym-894775"></a>

## FProtocolPanelStyle::GetStyleSetName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Styling/ProtocolPanelStyle.h, строка 34 · prototype

```
FName FProtocolPanelStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0895.md#sym-894769)

Комментарий исходника

```
Static getter for the style set name.
```

<a id="sym-894776"></a>

## FProtocolPanelStyle::InContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Styling/ProtocolPanelStyle.h, строка 39 · prototype

```
FString FProtocolPanelStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0895.md#sym-894770)

Комментарий исходника

```
Get a path to the module's resources folder.
```

<a id="sym-894777"></a>

## FProtocolPanelStyle::SetupWidgetStyles

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Styling/ProtocolPanelStyle.h, строка 42 · prototype

```
void FProtocolPanelStyle::SetupWidgetStyles(TSharedRef<FSlateStyleSet> InStyle)
```

[Разбор связанной реализации](symbols-0895.md#sym-894771)

Комментарий исходника

```
Initializes Protocol Widget Styles.
```

<a id="sym-894778"></a>

## FProtocolWidgetStyle::FProtocolWidgetStyle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Styling/ProtocolStyles.cpp, строка 5 · function

```
FProtocolWidgetStyle::FProtocolWidgetStyle()
```

AST · строки 5–9

```
6 Инициализирует — : BoldTextStyle(FTextBlockStyle::GetDefault()) , PlainTextStyle(FTextBlockStyle::GetDefault())
8 Пустое тело функции.
```

<a id="sym-894779"></a>

## FProtocolWidgetStyle::GetDefault

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Styling/ProtocolStyles.cpp, строка 13 · function

```
const FProtocolWidgetStyle & FProtocolWidgetStyle::GetDefault()
```

Границы Ctags · строки 13–17

```
15 Объявляет — static FProtocolWidgetStyle Default;
16 Возвращает Default
```

<a id="sym-894780"></a>

## FProtocolWidgetStyle::GetResources

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Styling/ProtocolStyles.cpp, строка 19 · function

```
void FProtocolWidgetStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

AST · строки 19–25

```
21 Вызывает MaskButtonStyle.GetResources(OutBrushes)
22 Вызывает OutBrushes.Add(&ContentAreaBrush)
23 Вызывает OutBrushes.Add(&ContentAreaBrushDark)
24 Вызывает OutBrushes.Add(&ContentAreaBrushLight)
```

<a id="sym-894781"></a>

## FProtocolWidgetStyle::FProtocolWidgetStyle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Styling/ProtocolStyles.h, строка 22 · prototype

```
GENERATED_USTRUCT_BODY () FProtocolWidgetStyle::FProtocolWidgetStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-894782"></a>

## FProtocolWidgetStyle::~FProtocolWidgetStyle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Styling/ProtocolStyles.h, строка 23 · function

```
FProtocolWidgetStyle::~FProtocolWidgetStyle()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-894783"></a>

## FProtocolWidgetStyle::GetResources

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Styling/ProtocolStyles.h, строка 26 · prototype

```
void FProtocolWidgetStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894780)

Комментарий исходника

```
~ Begin : FSlateWidgetStyle
```

<a id="sym-894784"></a>

## FProtocolWidgetStyle::GetTypeName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Styling/ProtocolStyles.h, строка 29 · function

```
const FName FProtocolWidgetStyle::GetTypeName() const
```

AST · строки 29–29

```
29 Возвращает TypeName
```

<a id="sym-894785"></a>

## FProtocolWidgetStyle::GetDefault

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Styling/ProtocolStyles.h, строка 31 · prototype

```
const FProtocolWidgetStyle & FProtocolWidgetStyle::GetDefault()
```

[Разбор связанной реализации](symbols-0895.md#sym-894779)

<a id="sym-894786"></a>

## FProtocolWidgetStyle::SetBoldTextStyle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Styling/ProtocolStyles.h, строка 37 · function

```
FProtocolWidgetStyle & FProtocolWidgetStyle::SetBoldTextStyle(const FTextBlockStyle & InBoldTextStyle)
```

Границы Ctags · строки 37–37

```
37 Записывает в BoldTextStyle значение InBoldTextStyle
37 Возвращает *this
```

<a id="sym-894787"></a>

## FProtocolWidgetStyle::SetContentAreaBrush

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Styling/ProtocolStyles.h, строка 42 · function

```
FProtocolWidgetStyle & FProtocolWidgetStyle::SetContentAreaBrush(const FSlateBrush & InContentAreaBrush)
```

Границы Ctags · строки 42–42

```
42 Записывает в ContentAreaBrush значение InContentAreaBrush
42 Возвращает *this
```

<a id="sym-894788"></a>

## FProtocolWidgetStyle::SetContentAreaBrushDark

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Styling/ProtocolStyles.h, строка 47 · function

```
FProtocolWidgetStyle & FProtocolWidgetStyle::SetContentAreaBrushDark(const FSlateBrush & InContentAreaBrushDark)
```

Границы Ctags · строки 47–47

```
47 Записывает в ContentAreaBrushDark значение InContentAreaBrushDark
47 Возвращает *this
```

<a id="sym-894789"></a>

## FProtocolWidgetStyle::SetContentAreaBrushLight

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Styling/ProtocolStyles.h, строка 52 · function

```
FProtocolWidgetStyle & FProtocolWidgetStyle::SetContentAreaBrushLight(const FSlateBrush & InContentAreaBrushLight)
```

Границы Ctags · строки 52–52

```
52 Записывает в ContentAreaBrushLight значение InContentAreaBrushLight
52 Возвращает *this
```

<a id="sym-894790"></a>

## FProtocolWidgetStyle::SetMaskButtonStyle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Styling/ProtocolStyles.h, строка 57 · function

```
FProtocolWidgetStyle & FProtocolWidgetStyle::SetMaskButtonStyle(const FCheckBoxStyle & InMaskButtonStyle)
```

Границы Ctags · строки 57–57

```
57 Записывает в MaskButtonStyle значение InMaskButtonStyle
57 Возвращает *this
```

<a id="sym-894791"></a>

## FProtocolWidgetStyle::SetPlainTextStyle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Styling/ProtocolStyles.h, строка 62 · function

```
FProtocolWidgetStyle & FProtocolWidgetStyle::SetPlainTextStyle(const FTextBlockStyle & InPlainTextStyle)
```

Границы Ctags · строки 62–62

```
62 Записывает в PlainTextStyle значение InPlainTextStyle
62 Возвращает *this
```

<a id="sym-894792"></a>

## Commands::AddRangeMappingInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 30 · prototype

```
FGuid Commands::AddRangeMappingInternal(URemoteControlPreset * InPreset,const FAddRemoveRangeArgs & InArgs)
```

[Разбор связанной реализации](symbols-0895.md#sym-894794)

<a id="sym-894793"></a>

## Commands::RemoveRangeMappingInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 31 · prototype

```
bool Commands::RemoveRangeMappingInternal(URemoteControlPreset * InPreset,const FAddRemoveRangeArgs & InArgs)
```

[Разбор связанной реализации](symbols-0895.md#sym-894797)

<a id="sym-894794"></a>

## Commands::AddRangeMappingInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 33 · function

```
FGuid Commands::AddRangeMappingInternal(URemoteControlPreset * InPreset,const FAddRemoveRangeArgs & InArgs)
```

AST · строки 33–100

```
35 Объявляет — TArray<FGuid> NewRangeIds;
36 Вызывает NewRangeIds.Reserve(1)
38 Если (const TSharedPtr<FRemoteControlProperty> RCProperty = InPreset->GetExposedEntity<FRemoteControlProperty>(InArgs.EntityId).Pin())
40   Объявляет — FRemoteControlProtocolBinding* ProtocolBinding = RCProperty->ProtocolBindings.FindByHash(GetTypeHash(InArgs.BindingId), InArgs.BindingId);
43   Если (!ProtocolBinding)
45     Возвращает FGuid()
48   Объявляет — const TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> EntityPtr = ProtocolBinding->GetRemoteControlProtocolEntityPtr();
51   Если (InArgs.RangeIds.Num() > 0)
54     Цикл — for (int32 Idx = 0; Idx < InArgs.RangeIds.Num(); ++Idx)
56       Объявляет — FGuid RangeId = InArgs.RangeIds[Idx];
57       Записывает в RangeId значение RangeId.IsValid() ? RangeId : FGuid::NewGuid()
59       Объявляет — const FRemoteControlProtocolMapping RangesData(RCProperty->GetProperty(), (*EntityPtr)->GetRangePropertySize(), RangeId);
60       Вызывает ProtocolBinding->AddMapping(RangesData)
61       Вызывает NewRangeIds.Add(RangesData.GetId())
64   Иначе
66     Объявляет — const FRemoteControlProtocolMapping RangesData(RCProperty->GetProperty(), (*EntityPtr)->GetRangePropertySize(), InArgs.RangeId.IsValid() ? InArgs.RangeId : FGuid::NewGuid());
67     Вызывает ProtocolBinding->AddMapping(RangesData)
69     Вызывает NewRangeIds.Add(RangesData.GetId())
72   Операция — using FCommandChange = TRemoteControlProtocolCommandChange<Commands::FAddRemoveRangeArgs>;
73   Операция — using FOnChange = FCommandChange::FOnUndoRedoDelegate;
74   Если (GUndo)
77     Объявляет — FAddRemoveRangeArgs Args = InArgs;
78     Записывает в Args.RangeId значение NewRangeIds[0]
79     Записывает в Args.RangeIds значение NewRangeIds
82     Вызывает GUndo->StoreUndo(InPreset, MakeUnique<FCommandChange>( InPreset, MoveTemp(Args), FOnChange::CreateLambda([](URemoteControlPreset* InPreset, const Commands::FAddRemoveRangeArgs& InChangeArgs) { Commands::AddRangeMappingInternal(InPreset, InChangeArgs); }), FOnChange::CreateLambda([](URemoteControlPreset* InPreset, const Commands::FAddRemoveRangeArgs& InChangeArgs) { Commands::RemoveRangeMappingInternal(InPreset, InChangeArgs); }) ) )
99 Возвращает NewRangeIds[0]
```

<a id="sym-894795"></a>

## Commands::AddRangeMappingInternal::__anon506f4b160102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 87 · function

```
Commands::AddRangeMappingInternal::__anon506f4b160102(URemoteControlPreset* InPreset, const Commands::FAddRemoveRangeArgs& InChangeArgs)
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — []
88 Вызывает Commands::AddRangeMappingInternal(InPreset, InChangeArgs)
```

<a id="sym-894796"></a>

## Commands::AddRangeMappingInternal::__anon506f4b160202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 91 · function

```
Commands::AddRangeMappingInternal::__anon506f4b160202(URemoteControlPreset* InPreset, const Commands::FAddRemoveRangeArgs& InChangeArgs)
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — []
92 Вызывает Commands::RemoveRangeMappingInternal(InPreset, InChangeArgs)
```

<a id="sym-894797"></a>

## Commands::RemoveRangeMappingInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 102 · function

```
bool Commands::RemoveRangeMappingInternal(URemoteControlPreset * InPreset,const FAddRemoveRangeArgs & InArgs)
```

AST · строки 102–150

```
104 Если (const TSharedPtr<FRemoteControlProperty> RCProperty = InPreset->GetExposedEntity<FRemoteControlProperty>(InArgs.EntityId).Pin())
106   Объявляет — FRemoteControlProtocolBinding* ProtocolBinding = RCProperty->ProtocolBindings.FindByHash(GetTypeHash(InArgs.BindingId), InArgs.BindingId);
109   Если (!ProtocolBinding)
111     Возвращает false
114   Объявляет — int32 NumRemoved = 0;
115   Если (InArgs.RangeId.IsValid())
117     Записывает в NumRemoved значение ProtocolBinding->RemoveMapping(InArgs.RangeId)
119   Иначе
119     Если (InArgs.RangeIds.Num() > 0)
121       Вызывает ProtocolBinding->ClearMappings()
122       Записывает в NumRemoved значение 1
125   Операция — using FCommandChange = TRemoteControlProtocolCommandChange<Commands::FAddRemoveRangeArgs>;
126   Операция — using FOnChange = FCommandChange::FOnUndoRedoDelegate;
127   Если (GUndo)
130     Вызывает GUndo->StoreUndo(InPreset, MakeUnique<FCommandChange>( InPreset, CopyTemp(InArgs), FOnChange::CreateLambda([](URemoteControlPreset* InPreset, const Commands::FAddRemoveRangeArgs& InChangeArgs) { Commands::RemoveRangeMappingInternal(InPreset, InChangeArgs); }), FOnChange::CreateLambda([](URemoteControlPreset* InPreset, const Commands::FAddRemoveRangeArgs& InChangeArgs) { Commands::AddRangeMappingInternal(InPreset, InChangeArgs); }) ) )
146   Возвращает NumRemoved > 0
149 Возвращает false
```

<a id="sym-894798"></a>

## Commands::RemoveRangeMappingInternal::__anon506f4b160302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 135 · function

```
Commands::RemoveRangeMappingInternal::__anon506f4b160302(URemoteControlPreset* InPreset, const Commands::FAddRemoveRangeArgs& InChangeArgs)
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — []
136 Вызывает Commands::RemoveRangeMappingInternal(InPreset, InChangeArgs)
```

<a id="sym-894799"></a>

## Commands::RemoveRangeMappingInternal::__anon506f4b160402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 139 · function

```
Commands::RemoveRangeMappingInternal::__anon506f4b160402(URemoteControlPreset* InPreset, const Commands::FAddRemoveRangeArgs& InChangeArgs)
```

Лямбда AST · строки 139–141

```
138 Захват лямбды — []
140 Вызывает Commands::AddRangeMappingInternal(InPreset, InChangeArgs)
```

<a id="sym-894800"></a>

## FProtocolBindingViewModel::Create

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 162 · function

```
TSharedRef<FProtocolBindingViewModel> FProtocolBindingViewModel::Create(const TSharedRef<FProtocolEntityViewModel> & InParentViewModel,const TSharedRef<FRemoteControlProtocolBinding> & InBinding)
```

AST · строки 162–168

```
164 Объявляет — TSharedRef<FProtocolBindingViewModel> ViewModel = MakeShared<FProtocolBindingViewModel>(FPrivateToken{}, InParentViewModel, InBinding);
165 Вызывает ViewModel->Initialize()
167 Возвращает ViewModel
```

<a id="sym-894801"></a>

## FProtocolBindingViewModel::FProtocolBindingViewModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 170 · function

```
FProtocolBindingViewModel::FProtocolBindingViewModel(FPrivateToken,const TSharedRef<FProtocolEntityViewModel> & InParentViewModel,const TSharedRef<FRemoteControlProtocolBinding> & InBinding)
```

AST · строки 170–178

```
171 Инициализирует — : Preset(InParentViewModel->Preset) , ParentViewModel(InParentViewModel) , Property(InParentViewModel->Property) , PropertyId(InParentViewModel->PropertyId) , BindingId(InBinding->GetId())
177 Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-894802"></a>

## FProtocolBindingViewModel::~FProtocolBindingViewModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 180 · function

```
FProtocolBindingViewModel::~FProtocolBindingViewModel()
```

AST · строки 180–185

```
182 Вызывает ParentViewModel.Reset()
183 Вызывает Ranges.Reset()
184 Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-894803"></a>

## FProtocolBindingViewModel::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 187 · function

```
void FProtocolBindingViewModel::Initialize()
```

AST · строки 187–205

```
189 Объявляет — const FRemoteControlProtocolBinding* Binding = GetBinding();
191 Если (Binding)
193   Объявляет — const FProperty* MappingProperty = GetProperty().Get();
194   Если (!MappingProperty || !RemoteControlTypeUtilities::IsSupportedMappingType(MappingProperty))
196     Завершает вызов без значения
199   Вызывает Ranges.Empty(Ranges.Num())
200   Вызывает GetBinding()->ForEachMapping([&](FRemoteControlProtocolMapping& InMapping) { Ranges.Emplace(FProtocolRangeViewModel::Create(SharedThis(this), InMapping.GetId())); })
```

<a id="sym-894804"></a>

## FProtocolBindingViewModel::Initialize::__anon506f4b160502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 201 · function

```
FProtocolBindingViewModel::Initialize::__anon506f4b160502(FRemoteControlProtocolMapping& InMapping)
```

Лямбда AST · строки 201–203

```
200 Захват лямбды — [&]
202 Вызывает Ranges.Emplace(FProtocolRangeViewModel::Create(SharedThis(this), InMapping.GetId()))
```

<a id="sym-894805"></a>

## FProtocolBindingViewModel::AddRangeMapping

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 207 · function

```
FGuid FProtocolBindingViewModel::AddRangeMapping()
```

AST · строки 207–219

```
209 Вызывает check(IsValid())
211 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddRangeMapping", "Add protocol binding range mapping"));
212 Вызывает GetPreset()->MarkPackageDirty()
214 Объявляет — TSharedPtr<FProtocolRangeViewModel>& NewRangeViewModel = AddRangeMappingInternal();
216 Вызывает OnRangeMappingAddedDelegate.Broadcast(NewRangeViewModel.ToSharedRef())
218 Возвращает NewRangeViewModel->GetId()
```

<a id="sym-894806"></a>

## FProtocolBindingViewModel::AddRangeMappingInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 222 · function

```
TSharedPtr<FProtocolRangeViewModel> & FProtocolBindingViewModel::AddRangeMappingInternal()
```

Границы Ctags · строки 222–227

```
224 Объявляет — const FGuid RangeId = Commands::AddRangeMappingInternal(Preset.Get(), {ParentViewModel.Pin()->GetId(), GetId(), FGuid()});
225 Объявляет — TSharedPtr<FProtocolRangeViewModel>& NewRangeViewModel = Ranges.Add_GetRef(FProtocolRangeViewModel::Create(AsShared(), RangeId));
226 Возвращает NewRangeViewModel
```

<a id="sym-894807"></a>

## FProtocolBindingViewModel::PostUndo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 229 · function

```
void FProtocolBindingViewModel::PostUndo(bool bSuccess)
```

AST · строки 229–234

```
232 Вызывает Initialize()
233 Вызывает OnChangedDelegate.Broadcast()
```

<a id="sym-894808"></a>

## FProtocolBindingViewModel::RemoveRangeMapping

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 236 · function

```
void FProtocolBindingViewModel::RemoveRangeMapping(const FGuid & InId)
```

AST · строки 236–258

```
238 Вызывает check(IsValid())
240 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveRangeMapping", "Remove protocol binding range mapping"));
241 Вызывает check(GUndo != nullptr)
242 Вызывает GetPreset()->MarkPackageDirty()
244 Если (Commands::RemoveRangeMappingInternal(Preset.Get(), Commands::FAddRemoveRangeArgs{ParentViewModel.Pin()->GetId(), GetId(), InId}))
246   Объявляет — const int32 NumItemsRemoved = Ranges.RemoveAll([&](const TSharedPtr<FProtocolRangeViewModel>& InRange) { return InRange->GetId() == InId; });
251   Если (NumItemsRemoved <= 0)
253     Завершает вызов без значения
256   Вызывает OnRangeMappingRemovedDelegate.Broadcast(InId)
```

<a id="sym-894809"></a>

## FProtocolBindingViewModel::RemoveRangeMapping::__anon506f4b160602

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 247 · function

```
FProtocolBindingViewModel::RemoveRangeMapping::__anon506f4b160602(const TSharedPtr<FProtocolRangeViewModel>& InRange)
```

Лямбда AST · строки 247–249

```
246 Захват лямбды — [&]
248 Возвращает InRange->GetId() == InId
```

<a id="sym-894810"></a>

## FProtocolBindingViewModel::RemoveAllRangeMappings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 260 · function

```
void FProtocolBindingViewModel::RemoveAllRangeMappings()
```

AST · строки 260–293

```
262 Вызывает check(IsValid())
265 Если (Ranges.Num() == 0)
267   Завершает вызов без значения
270 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveAllRangeMappings", "Remove all protocol binding range mappings"));
271 Вызывает check(GUndo != nullptr)
272 Вызывает GetPreset()->MarkPackageDirty()
274 Объявляет — TArray<FGuid> AllRangeIds;
275 Вызывает AllRangeIds.Reserve(Ranges.Num())
276 Вызывает Algo::Transform(Ranges, AllRangeIds, [](const TSharedPtr<FProtocolRangeViewModel>& InRange) { return InRange->GetId(); })
281 Если (Commands::RemoveRangeMappingInternal(Preset.Get(), Commands::FAddRemoveRangeArgs{ParentViewModel.Pin()->GetId(), GetId(), {}, AllRangeIds}))
283   Объявляет — const int32 NumItemsRemoved = Ranges.Num();
284   Вызывает Ranges.Empty()
286   Если (NumItemsRemoved <= 0)
288     Завершает вызов без значения
291   Вызывает OnRangeMappingsRemovedDelegate.Broadcast()
```

<a id="sym-894811"></a>

## FProtocolBindingViewModel::RemoveAllRangeMappings::__anon506f4b160702

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 277 · function

```
FProtocolBindingViewModel::RemoveAllRangeMappings::__anon506f4b160702(const TSharedPtr<FProtocolRangeViewModel>& InRange)
```

Лямбда AST · строки 277–279

```
276 Захват лямбды — []
278 Возвращает InRange->GetId()
```

<a id="sym-894812"></a>

## FProtocolBindingViewModel::AddDefaultRangeMappings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 295 · function

```
void FProtocolBindingViewModel::AddDefaultRangeMappings()
```

AST · строки 295–541

```
297 Вызывает check(IsValid())
299 Объявляет — const TSharedPtr<FProtocolRangeViewModel> MinItem = AddRangeMappingInternal();
300 Объявляет — const TSharedPtr<FProtocolRangeViewModel> MaxItem = AddRangeMappingInternal();
302 Объявляет — FName RangePropertyTypeName = GetBinding()->GetRemoteControlProtocolEntityPtr()->Get()->GetRangePropertyName();
303 Объявляет — FProperty* RangeProperty = GetProtocol()->GetRangeInputTemplateProperty();
304 Объявляет — const uint8 RangePropertySize = GetBinding()->GetRemoteControlProtocolEntityPtr()->Get()->GetRangePropertySize();
308 Если (const FNumericProperty* NumericProperty = CastField<FNumericProperty>(RangeProperty))
310   Если (NumericProperty->IsInteger())
312     Объявляет — int64 IntMin = RemoteControlTypeUtilities::GetDefaultRangeValueMin<int64>(NumericProperty);
313     Объявляет — int64 IntMax = RemoteControlTypeUtilities::GetDefaultRangeValueMax<int64>(NumericProperty);
316     Если (RangePropertyTypeName == NAME_UInt32Property && RangePropertySize > 0)
318       Если (RangePropertySize == sizeof(uint8))
320         Записывает в IntMin значение RemoteControlTypeUtilities::GetDefaultRangeValueMin<uint8>(NumericProperty)
321         Записывает в IntMax значение RemoteControlTypeUtilities::GetDefaultRangeValueMax<uint8>(NumericProperty)
322         Записывает в RangePropertyTypeName значение NAME_ByteProperty
324       Иначе
324         Если (RangePropertySize == sizeof(uint16))
326           Записывает в IntMin значение RemoteControlTypeUtilities::GetDefaultRangeValueMin<uint16>(NumericProperty)
327           Записывает в IntMax значение RemoteControlTypeUtilities::GetDefaultRangeValueMax<uint16>(NumericProperty)
328           Записывает в RangePropertyTypeName значение NAME_UInt16Property
330         Иначе
330           Если (RangePropertySize == sizeof(uint64))
332             Записывает в IntMin значение RemoteControlTypeUtilities::GetDefaultRangeValueMin<uint64>(NumericProperty)
333             Записывает в IntMax значение RemoteControlTypeUtilities::GetDefaultRangeValueMax<uint64>(NumericProperty)
334             Записывает в RangePropertyTypeName значение NAME_UInt64Property
338     Если (RangePropertyTypeName == NAME_ByteProperty)
340       Вызывает MinItem->SetInputValue<uint8>(IntMin)
341       Вызывает MaxItem->SetInputValue<uint8>(IntMax)
343     Иначе
343       Если (RangePropertyTypeName == NAME_UInt16Property)
345         Вызывает MinItem->SetInputValue<uint16>(IntMin)
346         Вызывает MaxItem->SetInputValue<uint16>(IntMax)
348       Иначе
348         Если (RangePropertyTypeName == NAME_UInt32Property)
350           Вызывает MinItem->SetInputValue<uint32>(IntMin)
351           Вызывает MaxItem->SetInputValue<uint32>(IntMax)
353         Иначе
353           Если (RangePropertyTypeName == NAME_UInt64Property)
355             Вызывает MinItem->SetInputValue<uint64>(IntMin)
356             Вызывает MaxItem->SetInputValue<uint64>(IntMax)
359   Иначе
359     Если (NumericProperty->IsFloatingPoint())
361       Объявляет — const float FloatMin = RemoteControlTypeUtilities::GetDefaultRangeValueMin<float>(RangeProperty);
362       Объявляет — const float FloatMax = RemoteControlTypeUtilities::GetDefaultRangeValueMax<float>(RangeProperty);
364       Если (RangePropertyTypeName == NAME_FloatProperty)
366         Вызывает MinItem->SetInputValue<float>(FloatMin)
367         Вызывает MaxItem->SetInputValue<float>(FloatMax)
373 Объявляет — const FProperty* MappingProperty = GetProperty().Get();
374 Если (!MappingProperty)
376   Завершает вызов без значения
379 Объявляет — FName MappingPropertyTypeName = MappingProperty->GetClass()->GetFName();
380 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(MappingProperty))
382   Записывает в MappingPropertyTypeName значение StructProperty->Struct->GetFName()
387 Если (const FNumericProperty* NumericProperty = CastField<FNumericProperty>(MappingProperty))
389   Если (NumericProperty->IsInteger())
391     Объявляет — const int64 IntMin = RemoteControlTypeUtilities::GetDefaultMappingValueMin<int64>(NumericProperty);
392     Объявляет — const int64 IntMax = RemoteControlTypeUtilities::GetDefaultMappingValueMax<int64>(NumericProperty);
394     Если (MappingPropertyTypeName == NAME_ByteProperty)
396       Вызывает MinItem->SetOutputValue<uint8>(IntMin)
397       Вызывает MaxItem->SetOutputValue<uint8>(IntMax)
399     Иначе
399       Если (MappingPropertyTypeName == NAME_Int8Property)
401         Вызывает MinItem->SetOutputValue<int8>(IntMin)
402         Вызывает MaxItem->SetOutputValue<int8>(IntMax)
404       Иначе
404         Если (MappingPropertyTypeName == NAME_Int16Property)
406           Вызывает MinItem->SetOutputValue<int16>(IntMin)
407           Вызывает MaxItem->SetOutputValue<int16>(IntMax)
409         Иначе
409           Если (RangePropertyTypeName == NAME_UInt16Property)
411             Вызывает MinItem->SetOutputValue<uint16>(IntMin)
412             Вызывает MaxItem->SetOutputValue<uint16>(IntMax)
414           Иначе
414             Если (MappingPropertyTypeName == NAME_Int32Property)
416               Вызывает MinItem->SetOutputValue<int32>(IntMin)
417               Вызывает MaxItem->SetOutputValue<int32>(IntMax)
419             Иначе
419               Если (RangePropertyTypeName == NAME_UInt32Property)
421                 Вызывает MinItem->SetOutputValue<uint32>(IntMin)
422                 Вызывает MaxItem->SetOutputValue<uint32>(IntMax)
424               Иначе
424                 Если (MappingPropertyTypeName == NAME_Int64Property)
426                   Вызывает MinItem->SetOutputValue<int64>(IntMin)
427                   Вызывает MaxItem->SetOutputValue<int64>(IntMax)
429                 Иначе
429                   Если (MappingPropertyTypeName == NAME_UInt64Property)
431                     Вызывает MinItem->SetOutputValue<uint64>(IntMin)
432                     Вызывает MaxItem->SetOutputValue<uint64>(IntMax)
435   Иначе
435     Если (NumericProperty->IsFloatingPoint())
437       Объявляет — const double FloatMin = RemoteControlTypeUtilities::GetDefaultMappingValueMin<double>(MappingProperty);
438       Объявляет — const double FloatMax = RemoteControlTypeUtilities::GetDefaultMappingValueMax<double>(MappingProperty);
440       Если (MappingPropertyTypeName == NAME_FloatProperty)
442         Вызывает MinItem->SetOutputValue<float>(FloatMin)
443         Вызывает MaxItem->SetOutputValue<float>(FloatMax)
445       Иначе
445         Если (MappingPropertyTypeName == NAME_DoubleProperty)
447           Вызывает MinItem->SetOutputValue<double>(FloatMin)
448           Вызывает MaxItem->SetOutputValue<double>(FloatMax)
452 Иначе
454   Если (MappingPropertyTypeName == NAME_BoolProperty)
456     Вызывает MinItem->SetOutputValue<bool>(RemoteControlTypeUtilities::GetDefaultMappingValueMin<bool>(MappingProperty))
457     Вызывает MaxItem->SetOutputValue<bool>(RemoteControlTypeUtilities::GetDefaultMappingValueMax<bool>(MappingProperty))
460   Иначе
460     Если (MappingPropertyTypeName == NAME_StrProperty)
462       Операция — using Type = TRCTypeNameToType<NAME_StrProperty>::Type;
463       Вызывает MinItem->SetOutputValue<Type>(RemoteControlTypeUtilities::GetDefaultMappingValueMin<Type>(MappingProperty))
464       Вызывает MaxItem->SetOutputValue<Type>(RemoteControlTypeUtilities::GetDefaultMappingValueMax<Type>(MappingProperty))
466     Иначе
466       Если (MappingPropertyTypeName == NAME_NameProperty)
468         Операция — using Type = TRCTypeNameToType<NAME_NameProperty>::Type;
469         Вызывает MinItem->SetOutputValue<Type>(RemoteControlTypeUtilities::GetDefaultMappingValueMin<Type>(MappingProperty))
470         Вызывает MaxItem->SetOutputValue<Type>(RemoteControlTypeUtilities::GetDefaultMappingValueMax<Type>(MappingProperty))
472       Иначе
472         Если (MappingPropertyTypeName == NAME_TextProperty)
474           Операция — using Type = TRCTypeNameToType<NAME_TextProperty>::Type;
475           Вызывает MinItem->SetOutputValue<Type>(RemoteControlTypeUtilities::GetDefaultMappingValueMin<Type>(MappingProperty))
476           Вызывает MaxItem->SetOutputValue<Type>(RemoteControlTypeUtilities::GetDefaultMappingValueMax<Type>(MappingProperty))
479         Иначе
479           Если (MappingPropertyTypeName == NAME_Vector)
481             Вызывает MinItem->SetOutputValue<FVector>(RemoteControlTypeUtilities::GetDefaultMappingValueMin<FVector>(MappingProperty))
482             Вызывает MaxItem->SetOutputValue<FVector>(RemoteControlTypeUtilities::GetDefaultMappingValueMax<FVector>(MappingProperty))
484           Иначе
484             Если (MappingPropertyTypeName == NAME_Vector2D)
486               Операция — using Type = TRCTypeNameToType<NAME_Vector2D>::Type;
487               Вызывает MinItem->SetOutputValue<Type>(RemoteControlTypeUtilities::GetDefaultMappingValueMin<Type>(MappingProperty))
488               Вызывает MaxItem->SetOutputValue<Type>(RemoteControlTypeUtilities::GetDefaultMappingValueMax<Type>(MappingProperty))
490             Иначе
490               Если (MappingPropertyTypeName == NAME_Vector4)
492                 Операция — using Type = TRCTypeNameToType<NAME_Vector4>::Type;
493                 Вызывает MinItem->SetOutputValue<Type>(RemoteControlTypeUtilities::GetDefaultMappingValueMin<Type>(MappingProperty))
494                 Вызывает MaxItem->SetOutputValue<Type>(RemoteControlTypeUtilities::GetDefaultMappingValueMax<Type>(MappingProperty))
496               Иначе
496                 Если (MappingPropertyTypeName == NAME_Rotator)
498                   Операция — using Type = TRCTypeNameToType<NAME_Rotator>::Type;
499                   Вызывает MinItem->SetOutputValue<Type>(RemoteControlTypeUtilities::GetDefaultMappingValueMin<Type>(MappingProperty))
500                   Вызывает MaxItem->SetOutputValue<Type>(RemoteControlTypeUtilities::GetDefaultMappingValueMax<Type>(MappingProperty))
502                 Иначе
502                   Если (MappingPropertyTypeName == NAME_Color)
504                     Операция — using Type = TRCTypeNameToType<NAME_Color>::Type;
505                     Вызывает MinItem->SetOutputValue<Type>(RemoteControlTypeUtilities::GetDefaultMappingValueMin<Type>(MappingProperty))
506                     Вызывает MaxItem->SetOutputValue<Type>(RemoteControlTypeUtilities::GetDefaultMappingValueMax<Type>(MappingProperty))
508                   Иначе
508                     Если (MappingPropertyTypeName == NAME_LinearColor)
510                       Операция — using Type = TRCTypeNameToType<NAME_LinearColor>::Type;
511                       Вызывает MinItem->SetOutputValue<Type>(RemoteControlTypeUtilities::GetDefaultMappingValueMin<Type>(MappingProperty))
512                       Вызывает MaxItem->SetOutputValue<Type>(RemoteControlTypeUtilities::GetDefaultMappingValueMax<Type>(MappingProperty))
514                     Иначе
514                       Если (MappingPropertyTypeName == NAME_Transform)
516                         Операция — using Type = TRCTypeNameToType<NAME_Transform>::Type;
517                         Вызывает MinItem->SetOutputValue<Type>(RemoteControlTypeUtilities::GetDefaultMappingValueMin<Type>(MappingProperty))
518                         Вызывает MaxItem->SetOutputValue<Type>(RemoteControlTypeUtilities::GetDefaultMappingValueMax<Type>(MappingProperty))
520                       Иначе
520                         Если (MappingPropertyTypeName == NAME_Quat)
522                           Операция — using Type = TRCTypeNameToType<NAME_Quat>::Type;
523                           Вызывает MinItem->SetOutputValue<Type>(RemoteControlTypeUtilities::GetDefaultMappingValueMin<Type>(MappingProperty))
524                           Вызывает MaxItem->SetOutputValue<Type>(RemoteControlTypeUtilities::GetDefaultMappingValueMax<Type>(MappingProperty))
526                         Иначе
526                           Если (MappingPropertyTypeName == NAME_IntPoint)
528                             Операция — using Type = TRCTypeNameToType<NAME_IntPoint>::Type;
529                             Вызывает MinItem->SetOutputValue<Type>(RemoteControlTypeUtilities::GetDefaultMappingValueMin<Type>(MappingProperty))
530                             Вызывает MaxItem->SetOutputValue<Type>(RemoteControlTypeUtilities::GetDefaultMappingValueMax<Type>(MappingProperty))
532                           Иначе
534                             Вызывает UE_LOGF(LogRemoteControlProtocolWidgets, Warning, "AddDefaultRangeMappings type: %ls for default value resolution.", *MappingPropertyTypeName.ToString())
539 Вызывает MinItem->CopyFromCurrentPropertyValue()
```

<a id="sym-894813"></a>

## FProtocolBindingViewModel::GetBinding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 543 · function

```
FRemoteControlProtocolBinding * FProtocolBindingViewModel::GetBinding() const
```

AST · строки 543–554

```
545 Вызывает check(IsValid())
547 Если (const TSharedPtr<FRemoteControlProperty> RCProperty = Preset->GetExposedEntity<FRemoteControlProperty>(PropertyId).Pin())
549   Возвращает RCProperty->ProtocolBindings.FindByHash(GetTypeHash(BindingId), BindingId)
553 Возвращает nullptr
```

<a id="sym-894814"></a>

## FProtocolBindingViewModel::GetProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 556 · function

```
TSharedPtr<IRemoteControlProtocol> FProtocolBindingViewModel::GetProtocol() const
```

AST · строки 556–565

```
559 Если (!GetBinding())
561   Возвращает nullptr
564 Возвращает IRemoteControlProtocolModule::Get().GetProtocolByName(GetBinding()->GetProtocolName())
```

<a id="sym-894815"></a>

## FProtocolBindingViewModel::GetRangesMapping

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 567 · function

```
FRemoteControlProtocolMapping * FProtocolBindingViewModel::GetRangesMapping(const FGuid & InRangeId) const
```

AST · строки 567–579

```
569 Вызывает check(IsValid())
571 Если (FRemoteControlProtocolBinding* Binding = GetBinding())
573   Объявляет — FRemoteControlProtocolMapping* Mapping = Binding->FindMapping(InRangeId);
574   Вызывает ensure(Mapping && InRangeId == Mapping->GetId())
575   Возвращает Mapping
578 Возвращает nullptr
```

<a id="sym-894816"></a>

## FProtocolBindingViewModel::Remove

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 581 · function

```
void FProtocolBindingViewModel::Remove() const
```

AST · строки 581–584

```
583 Вызывает ParentViewModel.Pin()->RemoveBinding(GetId())
```

<a id="sym-894817"></a>

## FProtocolBindingViewModel::GetChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 586 · function

```
bool FProtocolBindingViewModel::GetChildren(TArray<TSharedPtr<IRCTreeNodeViewModel>> & OutChildren)
```

AST · строки 586–591

```
588 Объявляет — const TArray<TSharedPtr<FProtocolRangeViewModel>> Children = GetRanges();
589 Вызывает OutChildren.Append(Children)
590 Возвращает Children.Num() > 0
```

<a id="sym-894818"></a>

## FProtocolBindingViewModel::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 593 · function

```
bool FProtocolBindingViewModel::IsValid(FText & OutMessage)
```

AST · строки 593–678

```
596 Вызывает check(IsValid())
598 Объявляет — EValidity Result = EValidity::Ok;
599 Объявляет — TUniquePtr<FString> AdditionalMessage = MakeUnique<FString>();
601 Если (Ranges.Num() <= 1)
603   Записывает в Result значение EValidity::LessThanTwoRanges
607 Если (Result == EValidity::Ok)
609   Если (Algo::AnyOf(Ranges, [](const TSharedPtr<FProtocolRangeViewModel>& InRangeViewModel) { return !InRangeViewModel->GetCurrentValidity(); }))
614     Записывает в Result значение EValidity::InvalidChild
619 Если (Result == EValidity::Ok)
621   Объявляет — const FRemoteControlProtocolBinding* ProtocolBinding = GetBinding();
623   Если (ProtocolBinding == nullptr)
625     Возвращает false
628   Объявляет — const TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> ProtocolEntity = ProtocolBinding->GetRemoteControlProtocolEntityPtr();
630   Объявляет — FString DuplicateBindings;
633   Перебор — for (TWeakPtr<FRemoteControlField> ExposedFieldWeakPtr : GetPreset()->GetExposedEntities<FRemoteControlField>())
635     Объявляет — const TSharedPtr<FRemoteControlField> ExposedField = ExposedFieldWeakPtr.Pin();
638     Если (ExposedField->GetId() == PropertyId)
640       Переходит к следующей итерации — continue;
643     Перебор — for (FRemoteControlProtocolBinding& Binding : ExposedField->ProtocolBindings)
646       Если (Binding.GetProtocolName() == GetBinding()->GetProtocolName())
648         Объявляет — const TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> OtherProtocolEntity = Binding.GetRemoteControlProtocolEntityPtr();
649         Если (OtherProtocolEntity->Get()->IsSame(ProtocolEntity->Get()))
651           Записывает в Result значение EValidity::DuplicateInput
652           Вызывает DuplicateBindings.Appendf(TEXT("•	%s"), *ExposedField->FieldPathInfo.ToString())
653           Вызывает DuplicateBindings.Append(TEXT("\n"))
659   Если (DuplicateBindings.Len() > 0)
661     Вызывает AdditionalMessage.Reset(new FString(MoveTemp(DuplicateBindings)))
665 Записывает в CurrentValidity значение Result
666 Записывает в OutMessage значение ValidityMessages[CurrentValidity]
668 Если (AdditionalMessage)
670   Объявляет — FTextBuilder TextBuilder;
671   Вызывает TextBuilder.AppendLine(OutMessage)
672   Вызывает TextBuilder.AppendLine(FText::FromString(*AdditionalMessage))
674   Записывает в OutMessage значение TextBuilder.ToText()
677 Возвращает CurrentValidity == EValidity::Ok
```

<a id="sym-894819"></a>

## FProtocolBindingViewModel::IsValid::__anon506f4b160802

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 610 · function

```
FProtocolBindingViewModel::IsValid::__anon506f4b160802(const TSharedPtr<FProtocolRangeViewModel>& InRangeViewModel)
```

Лямбда AST · строки 610–612

```
609 Захват лямбды — []
611 Возвращает !InRangeViewModel->GetCurrentValidity()
```

<a id="sym-894820"></a>

## FProtocolBindingViewModel::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 680 · function

```
bool FProtocolBindingViewModel::IsValid() const
```

AST · строки 680–685

```
682 Возвращает Preset.IsValid() && PropertyId.IsValid() && BindingId.IsValid()
```

<a id="sym-894821"></a>

## FProtocolBindingViewModel::NotifyChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.cpp, строка 687 · function

```
void FProtocolBindingViewModel::NotifyChanged() const
```

AST · строки 687–691

```
689 Вызывает check(IsValid())
690 Вызывает OnChangedDelegate.Broadcast()
```

<a id="sym-894822"></a>

## FProtocolBindingViewModel::Create

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 40 · prototype

```
TSharedRef<FProtocolBindingViewModel> FProtocolBindingViewModel::Create(const TSharedRef<FProtocolEntityViewModel> & InParentViewModel,const TSharedRef<FRemoteControlProtocolBinding> & InBinding)
```

[Разбор связанной реализации](symbols-0895.md#sym-894800)

Комментарий исходника

```
Create a new ViewModel for the given Entity and Protocol Binding.
```

<a id="sym-894823"></a>

## FProtocolBindingViewModel::AddRangeMapping

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 44 · prototype

```
FGuid FProtocolBindingViewModel::AddRangeMapping()
```

[Разбор связанной реализации](symbols-0895.md#sym-894805)

Комментарий исходника

```
Add a new RangeMapping.
```

<a id="sym-894824"></a>

## FProtocolBindingViewModel::RemoveRangeMapping

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 47 · prototype

```
void FProtocolBindingViewModel::RemoveRangeMapping(const FGuid & InId)
```

[Разбор связанной реализации](symbols-0895.md#sym-894808)

Комментарий исходника

```
Remove a RangeMapping by Id.
```

<a id="sym-894825"></a>

## FProtocolBindingViewModel::RemoveAllRangeMappings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 50 · prototype

```
void FProtocolBindingViewModel::RemoveAllRangeMappings()
```

[Разбор связанной реализации](symbols-0895.md#sym-894810)

Комментарий исходника

```
Removes all RangeMappings.
```

<a id="sym-894826"></a>

## FProtocolBindingViewModel::AddDefaultRangeMappings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 53 · prototype

```
void FProtocolBindingViewModel::AddDefaultRangeMappings()
```

[Разбор связанной реализации](symbols-0895.md#sym-894812)

Комментарий исходника

```
Creates default range mappings depending on the input and output types.
```

<a id="sym-894827"></a>

## FProtocolBindingViewModel::GetId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 56 · function

```
const FGuid & FProtocolBindingViewModel::GetId() const
```

Границы Ctags · строки 56–56

```
56 Возвращает BindingId
```

<a id="sym-894828"></a>

## FProtocolBindingViewModel::GetPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 59 · function

```
TWeakObjectPtr<URemoteControlPreset> FProtocolBindingViewModel::GetPreset() const
```

AST · строки 59–59

```
59 Возвращает Preset
```

<a id="sym-894829"></a>

## FProtocolBindingViewModel::GetProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 62 · function

```
TWeakFieldPtr<FProperty> FProtocolBindingViewModel::GetProperty() const
```

AST · строки 62–62

```
62 Возвращает Property
```

<a id="sym-894830"></a>

## FProtocolBindingViewModel::GetBinding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 65 · prototype

```
FRemoteControlProtocolBinding * FProtocolBindingViewModel::GetBinding() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894813)

Комментарий исходника

```
Get the underlying protocol binding instance.
```

<a id="sym-894831"></a>

## FProtocolBindingViewModel::GetProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 68 · prototype

```
TSharedPtr<IRemoteControlProtocol> FProtocolBindingViewModel::GetProtocol() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894814)

Комментарий исходника

```
Get the bound protocol.
```

<a id="sym-894832"></a>

## FProtocolBindingViewModel::GetProtocolName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 71 · function

```
FText FProtocolBindingViewModel::GetProtocolName() const
```

AST · строки 71–71

```
71 Возвращает FText::FromName(GetBinding()->GetProtocolName())
```

<a id="sym-894833"></a>

## FProtocolBindingViewModel::GetRanges

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 74 · function

```
const TArray<TSharedPtr<FProtocolRangeViewModel>> & FProtocolBindingViewModel::GetRanges() const
```

Границы Ctags · строки 74–74

```
74 Возвращает Ranges
```

<a id="sym-894834"></a>

## FProtocolBindingViewModel::GetRangesMapping

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 77 · prototype

```
FRemoteControlProtocolMapping * FProtocolBindingViewModel::GetRangesMapping(const FGuid & InRangeId) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894815)

Комментарий исходника

```
Get the underlying RangeMapping.
```

<a id="sym-894835"></a>

## FProtocolBindingViewModel::Remove

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 80 · prototype

```
void FProtocolBindingViewModel::Remove() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894816)

Комментарий исходника

```
Removes this Protocol Binding.
```

<a id="sym-894836"></a>

## FProtocolBindingViewModel::GetChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 83 · prototype

```
bool FProtocolBindingViewModel::GetChildren(TArray<TSharedPtr<IRCTreeNodeViewModel>> & OutChildren)
```

[Разбор связанной реализации](symbols-0895.md#sym-894817)

Комментарий исходника

```
Get logical children of this ViewModel
```

<a id="sym-894837"></a>

## FProtocolBindingViewModel::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 86 · prototype

```
bool FProtocolBindingViewModel::IsValid(FText & OutMessage)
```

[Разбор связанной реализации](symbols-0895.md#sym-894818)

Комментарий исходника

```
Checks (non-critical, fixable) validity
```

<a id="sym-894838"></a>

## FProtocolBindingViewModel::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 89 · prototype

```
bool FProtocolBindingViewModel::IsValid() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894820)

Комментарий исходника

```
Checks validity of this ViewModel
```

<a id="sym-894839"></a>

## FProtocolBindingViewModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 92 · prototype

```
FProtocolBindingViewModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRangeMappingAdded,TSharedRef<FProtocolRangeViewModel>)
```

Явное объявление · строки 92–92

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRangeMappingAdded,TSharedRef<FProtocolRangeViewModel>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-894840"></a>

## FProtocolBindingViewModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 93 · prototype

```
FProtocolBindingViewModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRangeMappingRemoved,FGuid)
```

Явное объявление · строки 93–93

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRangeMappingRemoved,FGuid). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-894841"></a>

## FProtocolBindingViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 94 · prototype

```
FProtocolBindingViewModel::DECLARE_MULTICAST_DELEGATE(FOnRangeMappingsRemoved)
```

Явное объявление · строки 94–94

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRangeMappingsRemoved). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-894842"></a>

## FProtocolBindingViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 95 · prototype

```
FProtocolBindingViewModel::DECLARE_MULTICAST_DELEGATE(FOnChanged)
```

Явное объявление · строки 95–95

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-894843"></a>

## FProtocolBindingViewModel::OnRangeMappingAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 98 · function

```
FOnRangeMappingAdded & FProtocolBindingViewModel::OnRangeMappingAdded()
```

Границы Ctags · строки 98–98

```
98 Возвращает OnRangeMappingAddedDelegate
```

<a id="sym-894844"></a>

## FProtocolBindingViewModel::OnRangeMappingRemoved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 101 · function

```
FOnRangeMappingRemoved & FProtocolBindingViewModel::OnRangeMappingRemoved()
```

Границы Ctags · строки 101–101

```
101 Возвращает OnRangeMappingRemovedDelegate
```

<a id="sym-894845"></a>

## FProtocolBindingViewModel::OnRangeMappingsRemoved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 104 · function

```
FOnRangeMappingsRemoved & FProtocolBindingViewModel::OnRangeMappingsRemoved()
```

Границы Ctags · строки 104–104

```
104 Возвращает OnRangeMappingsRemovedDelegate
```

<a id="sym-894846"></a>

## FProtocolBindingViewModel::OnChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 107 · function

```
FOnChanged & FProtocolBindingViewModel::OnChanged()
```

Границы Ctags · строки 107–107

```
107 Возвращает OnChangedDelegate
```

<a id="sym-894847"></a>

## FProtocolBindingViewModel::NotifyChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 110 · prototype

```
void FProtocolBindingViewModel::NotifyChanged() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894821)

Комментарий исходника

```
Allows the view to notify the ViewModel of a change (ie. from SDetailsView)
```

<a id="sym-894848"></a>

## FProtocolBindingViewModel::FPrivateToken::FPrivateToken

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 116 · prototype

```
FProtocolBindingViewModel::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-894849"></a>

## FProtocolBindingViewModel::FProtocolBindingViewModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 119 · function

```
FProtocolBindingViewModel::FProtocolBindingViewModel(FPrivateToken)
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-894850"></a>

## FProtocolBindingViewModel::FProtocolBindingViewModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 120 · prototype

```
FProtocolBindingViewModel::FProtocolBindingViewModel(FPrivateToken,const TSharedRef<FProtocolEntityViewModel> & InParentViewModel,const TSharedRef<FRemoteControlProtocolBinding> & InBinding)
```

[Разбор связанной реализации](symbols-0895.md#sym-894801)

<a id="sym-894851"></a>

## FProtocolBindingViewModel::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 123 · prototype

```
void FProtocolBindingViewModel::Initialize()
```

[Разбор связанной реализации](symbols-0895.md#sym-894803)

<a id="sym-894852"></a>

## FProtocolBindingViewModel::AddRangeMappingInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 125 · prototype

```
TSharedPtr<FProtocolRangeViewModel> & FProtocolBindingViewModel::AddRangeMappingInternal()
```

[Разбор связанной реализации](symbols-0895.md#sym-894806)

<a id="sym-894853"></a>

## FProtocolBindingViewModel::PostUndo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 128 · prototype

```
void FProtocolBindingViewModel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0895.md#sym-894807)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-894854"></a>

## FProtocolBindingViewModel::PostRedo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolBindingViewModel.h, строка 129 · function

```
void FProtocolBindingViewModel::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 129–129

```
129 Вызывает PostUndo(bSuccess)
```

<a id="sym-894855"></a>

## Commands::AddProtocolInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.cpp, строка 31 · prototype

```
TSharedPtr<FRemoteControlProtocolBinding> Commands::AddProtocolInternal(URemoteControlPreset * InPreset,const FAddRemoveProtocolArgs & InArgs)
```

[Разбор связанной реализации](symbols-0895.md#sym-894857)

<a id="sym-894856"></a>

## Commands::RemoveProtocolInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.cpp, строка 32 · prototype

```
FName Commands::RemoveProtocolInternal(URemoteControlPreset * InPreset,const FAddRemoveProtocolArgs & InArgs)
```

[Разбор связанной реализации](symbols-0895.md#sym-894860)

<a id="sym-894857"></a>

## Commands::AddProtocolInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.cpp, строка 34 · function

```
TSharedPtr<FRemoteControlProtocolBinding> Commands::AddProtocolInternal(URemoteControlPreset * InPreset,const FAddRemoveProtocolArgs & InArgs)
```

AST · строки 34–78

```
36 Объявляет — const TSharedPtr<IRemoteControlProtocol> Protocol = IRemoteControlProtocolModule::Get().GetProtocolByName(InArgs.ProtocolName);
37 Если (Protocol.IsValid())
39   Если (const TSharedPtr<FRemoteControlProperty> RCProperty = InPreset->GetExposedEntity<FRemoteControlProperty>(InArgs.EntityId).Pin())
41     Объявляет — const FRemoteControlProtocolEntityPtr RemoteControlProtocolEntityPtr = Protocol->CreateNewProtocolEntity(RCProperty->GetProperty(), InPreset, InArgs.EntityId);
43     Объявляет — FRemoteControlProtocolBinding ProtocolBinding(InArgs.ProtocolName, InArgs.EntityId, RemoteControlProtocolEntityPtr, InArgs.BindingId.IsValid() ? InArgs.BindingId : FGuid::NewGuid());
44     Вызывает Protocol->Bind(ProtocolBinding.GetRemoteControlProtocolEntityPtr())
45     Вызывает RCProperty->ProtocolBindings.Emplace(MoveTemp(ProtocolBinding))
47     Объявляет — TSharedPtr<FRemoteControlProtocolBinding> NewBinding = MakeShared<FRemoteControlProtocolBinding>(ProtocolBinding);
49     Операция — using FCommandChange = TRemoteControlProtocolCommandChange<Commands::FAddRemoveProtocolArgs>;
50     Операция — using FOnChange = FCommandChange::FOnUndoRedoDelegate;
51     Если (GUndo)
53       Объявляет — FAddRemoveProtocolArgs Args = InArgs;
55       Записывает в Args.BindingId значение NewBinding->GetId()
57       Вызывает GUndo->StoreUndo(InPreset, MakeUnique<FCommandChange>( InPreset, MoveTemp(Args), FOnChange::CreateLambda([](URemoteControlPreset* InPreset, const Commands::FAddRemoveProtocolArgs& InChangeArgs) { Commands::AddProtocolInternal(InPreset, InChangeArgs); }), FOnChange::CreateLambda([](URemoteControlPreset* InPreset, const Commands::FAddRemoveProtocolArgs& InChangeArgs) { Commands::RemoveProtocolInternal(InPreset, InChangeArgs); }) ) )
73     Возвращает NewBinding
77 Возвращает nullptr
```

<a id="sym-894858"></a>

## Commands::AddProtocolInternal::__anonb80629180102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.cpp, строка 62 · function

```
Commands::AddProtocolInternal::__anonb80629180102(URemoteControlPreset* InPreset, const Commands::FAddRemoveProtocolArgs& InChangeArgs)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — []
63 Вызывает Commands::AddProtocolInternal(InPreset, InChangeArgs)
```

<a id="sym-894859"></a>

## Commands::AddProtocolInternal::__anonb80629180202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.cpp, строка 66 · function

```
Commands::AddProtocolInternal::__anonb80629180202(URemoteControlPreset* InPreset, const Commands::FAddRemoveProtocolArgs& InChangeArgs)
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — []
67 Вызывает Commands::RemoveProtocolInternal(InPreset, InChangeArgs)
```

<a id="sym-894860"></a>

## Commands::RemoveProtocolInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.cpp, строка 80 · function

```
FName Commands::RemoveProtocolInternal(URemoteControlPreset * InPreset,const FAddRemoveProtocolArgs & InArgs)
```

AST · строки 80–144

```
82 Если (const TSharedPtr<FRemoteControlProperty> RCProperty = InPreset->GetExposedEntity<FRemoteControlProperty>(InArgs.EntityId).Pin())
84   Объявляет — const FRemoteControlProtocolBinding* FoundElement = RCProperty->ProtocolBindings.FindByHash(GetTypeHash(InArgs.BindingId), InArgs.BindingId);
85   Если (FoundElement)
88     Если (const TSharedPtr<IRemoteControlProtocol> Protocol = IRemoteControlProtocolModule::Get().GetProtocolByName(FoundElement->GetProtocolName()))
90       Если (TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> RCProtocolEntityPtr = FoundElement->GetRemoteControlProtocolEntityPtr())
92         Объявляет — const ERCBindingStatus BindingStatus = (*RCProtocolEntityPtr)->GetBindingStatus();
94         Объявляет — IRemoteControlProtocolWidgetsModule& RCProtocolWidgetsModule = IRemoteControlProtocolWidgetsModule::Get();
96         Если (BindingStatus == ERCBindingStatus::Bound)
98           Если (TSharedPtr<IRCProtocolBindingList> RCProtocolBindingList = RCProtocolWidgetsModule.GetProtocolBindingList())
100             Вызывает RCProtocolBindingList->OnStopRecording(RCProtocolEntityPtr)
104         Вызывает (*RCProtocolEntityPtr)->ResetDefaultBindingState()
106         Вызывает Protocol->Unbind(RCProtocolEntityPtr)
110     Вызывает RCProperty->ProtocolBindings.RemoveByHash(GetTypeHash(InArgs.BindingId), InArgs.BindingId)
112     Объявляет — const FName RemovedProtocolName = FoundElement->GetProtocolName();
113     Если (RemovedProtocolName != NAME_None)
115       Операция — using FCommandChange = TRemoteControlProtocolCommandChange<Commands::FAddRemoveProtocolArgs>;
116       Операция — using FOnChange = FCommandChange::FOnUndoRedoDelegate;
117       Если (GUndo)
119         Объявляет — FAddRemoveProtocolArgs Args = InArgs;
120         Записывает в Args.ProtocolName значение RemovedProtocolName
122         Вызывает GUndo->StoreUndo(InPreset, MakeUnique<FCommandChange>( InPreset, MoveTemp(Args), FOnChange::CreateLambda([](URemoteControlPreset* InPreset, const Commands::FAddRemoveProtocolArgs& InChangeArgs) { Commands::RemoveProtocolInternal(InPreset, InChangeArgs); }), FOnChange::CreateLambda([](URemoteControlPreset* InPreset, const Commands::FAddRemoveProtocolArgs& InChangeArgs) { Commands::AddProtocolInternal(InPreset, InChangeArgs); }) ) )
139     Возвращает RemovedProtocolName
143 Возвращает NAME_None
```

<a id="sym-894861"></a>

## Commands::RemoveProtocolInternal::__anonb80629180302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.cpp, строка 127 · function

```
Commands::RemoveProtocolInternal::__anonb80629180302(URemoteControlPreset* InPreset, const Commands::FAddRemoveProtocolArgs& InChangeArgs)
```

Лямбда AST · строки 127–129

```
126 Захват лямбды — []
128 Вызывает Commands::RemoveProtocolInternal(InPreset, InChangeArgs)
```

<a id="sym-894862"></a>

## Commands::RemoveProtocolInternal::__anonb80629180402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.cpp, строка 131 · function

```
Commands::RemoveProtocolInternal::__anonb80629180402(URemoteControlPreset* InPreset, const Commands::FAddRemoveProtocolArgs& InChangeArgs)
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — []
132 Вызывает Commands::AddProtocolInternal(InPreset, InChangeArgs)
```

<a id="sym-894863"></a>

## FProtocolEntityViewModel::Create

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.cpp, строка 156 · function

```
TSharedRef<FProtocolEntityViewModel> FProtocolEntityViewModel::Create(URemoteControlPreset * InPreset,const FGuid & InEntityId)
```

AST · строки 156–162

```
158 Объявляет — TSharedRef<FProtocolEntityViewModel> ViewModel = MakeShared<FProtocolEntityViewModel>(FPrivateToken{}, InPreset, InEntityId);
159 Вызывает ViewModel->Initialize()
161 Возвращает ViewModel
```

<a id="sym-894864"></a>

## FProtocolEntityViewModel::FProtocolEntityViewModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.cpp, строка 164 · function

```
FProtocolEntityViewModel::FProtocolEntityViewModel(FPrivateToken,URemoteControlPreset * InPreset,const FGuid & InEntityId)
```

AST · строки 164–172

```
165 Инициализирует — : Preset(InPreset) , PropertyId(InEntityId)
168 Вызывает check(Preset != nullptr)
169 Вызывает check(Preset->IsExposed(InEntityId))
171 Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-894865"></a>

## FProtocolEntityViewModel::~FProtocolEntityViewModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.cpp, строка 174 · function

```
FProtocolEntityViewModel::~FProtocolEntityViewModel()
```

AST · строки 174–178

```
176 Вызывает Bindings.Reset()
177 Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-894866"></a>

## FProtocolEntityViewModel::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.cpp, строка 180 · function

```
void FProtocolEntityViewModel::Initialize()
```

AST · строки 180–205

```
182 Вызывает Preset->OnEntityUnexposed().AddSP(this, &FProtocolEntityViewModel::OnEntityUnexposed)
184 Вызывает Bindings.Empty(Bindings.Num())
185 Если (const TSharedPtr<FRemoteControlProperty> RCProperty = Preset->GetExposedEntity<FRemoteControlProperty>(PropertyId).Pin())
187   Записывает в Property значение RCProperty->GetProperty()
188   Перебор — for(FRemoteControlProtocolBinding& Binding : RCProperty->ProtocolBindings)
190     Объявляет — const TSharedPtr<IRemoteControlProtocol> Protocol = IRemoteControlProtocolModule::Get().GetProtocolByName(Binding.GetProtocolName());
192     Если (Protocol.IsValid())
194       Объявляет — const TSharedPtr<FProtocolBindingViewModel>& BindingViewModel = Bindings.Add_GetRef(FProtocolBindingViewModel::Create(SharedThis(this), MakeShared<FRemoteControlProtocolBinding>(Binding)));
196       Если (BindingViewModel->GetRanges().IsEmpty())
198         Вызывает BindingViewModel->AddDefaultRangeMappings()
201       Вызывает Protocol->Bind(Binding.GetRemoteControlProtocolEntityPtr())
```

<a id="sym-894867"></a>

## FProtocolEntityViewModel::OnEntityUnexposed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.cpp, строка 207 · function

```
void FProtocolEntityViewModel::OnEntityUnexposed(URemoteControlPreset * InPreset,const FGuid & InEntityId)
```

AST · строки 207–226

```
210 Если (InPreset && InEntityId.IsValid())
212   Если (GetId() == InEntityId)
214     Перебор — for (const TSharedPtr<FProtocolBindingViewModel>& Binding : Bindings)
216       Если (Binding.IsValid())
218         Вызывает RemoveProtocolInternal(InPreset, Commands::FAddRemoveProtocolArgs{GetId(), NAME_None, Binding->GetId()})
222     Вызывает Bindings.Empty()
223     Вызывает OnChanged().Broadcast()
```

<a id="sym-894868"></a>

## FProtocolEntityViewModel::CanAddBinding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.cpp, строка 230 · function

```
bool FProtocolEntityViewModel::CanAddBinding(const FName & InProtocolName,FText & OutMessage)
```

AST · строки 230–248

```
232 Вызывает check(IsValid())
235 Если (InProtocolName == NAME_None)
237   Возвращает false
240 Если (RemoteControlTypeUtilities::IsSupportedMappingType(GetProperty().Get()))
242   Возвращает true
246 Записывает в OutMessage значение FText::Format(LOCTEXT("UnsupportedTypeForBinding", "Unsupported Type \"{0}\" for Protocol Binding"), GetProperty()->GetClass()->GetDisplayNameText())
247 Возвращает false
```

<a id="sym-894869"></a>

## FProtocolEntityViewModel::AddBinding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.cpp, строка 250 · function

```
TSharedPtr<FProtocolBindingViewModel> FProtocolEntityViewModel::AddBinding(const FName & InProtocolName)
```

AST · строки 250–270

```
252 Вызывает check(IsValid())
254 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddProtocolBinding", "Add Protocol Binding"));
255 Вызывает Preset->MarkPackageDirty()
257 Объявляет — const FGuid CommandId = FGuid::NewGuid();
258 Объявляет — const TSharedPtr<FRemoteControlProtocolBinding> ProtocolBinding = Commands::AddProtocolInternal(Preset.Get(), Commands::FAddRemoveProtocolArgs{GetId(), InProtocolName});
259 Если (ProtocolBinding.IsValid())
261   Объявляет — TSharedPtr<FProtocolBindingViewModel>& NewBindingViewModel = Bindings.Add_GetRef(FProtocolBindingViewModel::Create(AsShared(), ProtocolBinding.ToSharedRef()));
262   Вызывает NewBindingViewModel->AddDefaultRangeMappings()
264   Вызывает OnBindingAddedDelegate.Broadcast(NewBindingViewModel.ToSharedRef())
266   Возвращает NewBindingViewModel
269 Возвращает nullptr
```

<a id="sym-894870"></a>

## FProtocolEntityViewModel::RemoveBinding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.cpp, строка 272 · function

```
void FProtocolEntityViewModel::RemoveBinding(const FGuid & InBindingId)
```

AST · строки 272–292

```
274 Вызывает check(IsValid())
276 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveProtocolBinding", "Remove Protocol Binding"));
277 Вызывает Preset->MarkPackageDirty()
279 Вызывает Commands::RemoveProtocolInternal(Preset.Get(), Commands::FAddRemoveProtocolArgs{GetId(), NAME_None, InBindingId})
281 Объявляет — const int32 NumItemsRemoved = Bindings.RemoveAll([&](const TSharedPtr<FProtocolBindingViewModel>& InBinding) { return InBinding->GetId() == InBindingId; });
286 Если (NumItemsRemoved <= 0)
288   Завершает вызов без значения
291 Вызывает OnBindingRemovedDelegate.Broadcast(InBindingId)
```

<a id="sym-894871"></a>

## FProtocolEntityViewModel::RemoveBinding::__anonb80629180502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.cpp, строка 282 · function

```
FProtocolEntityViewModel::RemoveBinding::__anonb80629180502(const TSharedPtr<FProtocolBindingViewModel>& InBinding)
```

Лямбда AST · строки 282–284

```
281 Захват лямбды — [&]
283 Возвращает InBinding->GetId() == InBindingId
```

<a id="sym-894872"></a>

## FProtocolEntityViewModel::GetProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.cpp, строка 294 · function

```
TWeakFieldPtr<FProperty> FProtocolEntityViewModel::GetProperty()
```

AST · строки 294–302

```
296 Если (!Property.IsValid())
298   Вызывает Initialize()
301 Возвращает Property
```

<a id="sym-894873"></a>

## FProtocolEntityViewModel::GetFilteredBindings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.cpp, строка 304 · function

```
TArray<TSharedPtr<FProtocolBindingViewModel>> FProtocolEntityViewModel::GetFilteredBindings(const TSet<FName> & InHiddenProtocolTypeNames)
```

AST · строки 304–327

```
306 Вызывает check(IsValid())
308 Если (InHiddenProtocolTypeNames.Num() == 0)
310   Возвращает GetBindings()
313 Объявляет — TArray<TSharedPtr<FProtocolBindingViewModel>> FilteredBindings;
314 Перебор — for(const TSharedPtr<FProtocolBindingViewModel>& Binding : Bindings)
317   Если (Algo::NoneOf(InHiddenProtocolTypeNames, [&Binding](const FName& InHiddenTypeName) { return InHiddenTypeName == Binding->GetBinding()->GetProtocolName(); }))
322     Вызывает FilteredBindings.Add(Binding)
326 Возвращает FilteredBindings
```

<a id="sym-894874"></a>

## FProtocolEntityViewModel::GetFilteredBindings::__anonb80629180602

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.cpp, строка 318 · function

```
FProtocolEntityViewModel::GetFilteredBindings::__anonb80629180602(const FName& InHiddenTypeName)
```

Лямбда AST · строки 318–320

```
317 Захват лямбды — [&Binding]
319 Возвращает InHiddenTypeName == Binding->GetBinding()->GetProtocolName()
```

<a id="sym-894875"></a>

## FProtocolEntityViewModel::IsBound

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.cpp, строка 329 · function

```
bool FProtocolEntityViewModel::IsBound() const
```

AST · строки 329–334

```
331 Возвращает Preset.IsValid() && Preset->GetExposedEntity<FRemoteControlField>(PropertyId).IsValid() && Preset->GetExposedEntity<FRemoteControlField>(PropertyId).Pin()->IsBound()
```

<a id="sym-894876"></a>

## FProtocolEntityViewModel::GetChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.cpp, строка 336 · function

```
bool FProtocolEntityViewModel::GetChildren(TArray<TSharedPtr<IRCTreeNodeViewModel>> & OutChildren)
```

AST · строки 336–343

```
338 Объявляет — const URemoteControlProtocolWidgetsSettings* Settings = GetDefault<URemoteControlProtocolWidgetsSettings>();
340 Объявляет — const TArray<TSharedPtr<FProtocolBindingViewModel>> Children = GetFilteredBindings(Settings->HiddenProtocolTypeNames);
341 Вызывает OutChildren.Append(Children)
342 Возвращает Children.Num() > 0
```

<a id="sym-894877"></a>

## FProtocolEntityViewModel::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.cpp, строка 345 · function

```
bool FProtocolEntityViewModel::IsValid(FText & OutMessage)
```

AST · строки 345–383

```
348 Вызывает check(IsValid())
350 Объявляет — EValidity Result = EValidity::Ok;
353 Если (!IsBound())
355   Записывает в Result значение EValidity::Unbound
359 Если (Result == EValidity::Ok)
361   Объявляет — FText Unused;
362   Если (!CanAddBinding(NAME_All, Unused))
364     Записывает в Result значение EValidity::UnsupportedType
369 Если (Result == EValidity::Ok)
371   Если (Algo::AnyOf(Bindings, [](const TSharedPtr<FProtocolBindingViewModel>& InBindingViewModel) { return !InBindingViewModel->GetCurrentValidity(); }))
376     Записывает в Result значение EValidity::InvalidChild
380 Записывает в OutMessage значение ValidityMessages[Result]
381 Записывает в CurrentValidity значение Result
382 Возвращает Result == EValidity::Ok
```

<a id="sym-894878"></a>

## FProtocolEntityViewModel::IsValid::__anonb80629180702

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.cpp, строка 372 · function

```
FProtocolEntityViewModel::IsValid::__anonb80629180702(const TSharedPtr<FProtocolBindingViewModel>& InBindingViewModel)
```

Лямбда AST · строки 372–374

```
371 Захват лямбды — []
373 Возвращает !InBindingViewModel->GetCurrentValidity()
```

<a id="sym-894879"></a>

## FProtocolEntityViewModel::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.cpp, строка 385 · function

```
bool FProtocolEntityViewModel::IsValid() const
```

AST · строки 385–389

```
387 Возвращает Preset.IsValid() && PropertyId.IsValid()
```

<a id="sym-894880"></a>

## FProtocolEntityViewModel::GetPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.cpp, строка 391 · function

```
URemoteControlPreset * FProtocolEntityViewModel::GetPreset() const
```

Возвращает результат Preset.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает Preset.Get()
```

<a id="sym-894881"></a>

## FProtocolEntityViewModel::PostUndo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.cpp, строка 396 · function

```
void FProtocolEntityViewModel::PostUndo(bool bSuccess)
```

AST · строки 396–403

```
398 Вызывает check(IsValid())
401 Вызывает Initialize()
402 Вызывает OnChangedDelegate.Broadcast()
```

<a id="sym-894882"></a>

## FProtocolEntityViewModel::Create

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.h, строка 35 · prototype

```
TSharedRef<FProtocolEntityViewModel> FProtocolEntityViewModel::Create(URemoteControlPreset * InPreset,const FGuid & InEntityId)
```

[Разбор связанной реализации](symbols-0895.md#sym-894863)

Комментарий исходника

```
Create a new ViewModel for the given Preset and EntityId
```

<a id="sym-894883"></a>

## FProtocolEntityViewModel::CanAddBinding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.h, строка 39 · prototype

```
bool FProtocolEntityViewModel::CanAddBinding(const FName & InProtocolName,FText & OutMessage)
```

[Разбор связанной реализации](symbols-0895.md#sym-894868)

Комментарий исходника

```
Check if the bound entity type is supported by Protocol Binding
```

<a id="sym-894884"></a>

## FProtocolEntityViewModel::AddBinding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.h, строка 42 · prototype

```
TSharedPtr<FProtocolBindingViewModel> FProtocolEntityViewModel::AddBinding(const FName & InProtocolName)
```

[Разбор связанной реализации](symbols-0895.md#sym-894869)

Комментарий исходника

```
Add a new Protocol Binding
```

<a id="sym-894885"></a>

## FProtocolEntityViewModel::RemoveBinding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.h, строка 45 · prototype

```
void FProtocolEntityViewModel::RemoveBinding(const FGuid & InBindingId)
```

[Разбор связанной реализации](symbols-0895.md#sym-894870)

Комментарий исходника

```
Remove a Protocol Binding by Id
```

<a id="sym-894886"></a>

## FProtocolEntityViewModel::GetId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.h, строка 48 · function

```
const FGuid & FProtocolEntityViewModel::GetId() const
```

Границы Ctags · строки 48–48

```
48 Возвращает PropertyId
```

<a id="sym-894887"></a>

## FProtocolEntityViewModel::GetProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.h, строка 51 · prototype

```
TWeakFieldPtr<FProperty> FProtocolEntityViewModel::GetProperty()
```

[Разбор связанной реализации](symbols-0895.md#sym-894872)

Комментарий исходника

```
Get the bound FProperty
```

<a id="sym-894888"></a>

## FProtocolEntityViewModel::GetBindings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.h, строка 54 · function

```
const TArray<TSharedPtr<FProtocolBindingViewModel>> & FProtocolEntityViewModel::GetBindings() const
```

Границы Ctags · строки 54–54

```
54 Возвращает Bindings
```

<a id="sym-894889"></a>

## FProtocolEntityViewModel::GetFilteredBindings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.h, строка 57 · prototype

```
TArray<TSharedPtr<FProtocolBindingViewModel>> FProtocolEntityViewModel::GetFilteredBindings(const TSet<FName> & InHiddenProtocolTypeNames)
```

[Разбор связанной реализации](symbols-0895.md#sym-894873)

Комментарий исходника

```
Get the Protocol Binding ViewModels, filtered by the provided list of hidden protocol type names
```

<a id="sym-894890"></a>

## FProtocolEntityViewModel::IsBound

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.h, строка 60 · prototype

```
bool FProtocolEntityViewModel::IsBound() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894875)

Комментарий исходника

```
Checks if this entity is bound to one or more objects.
```

<a id="sym-894891"></a>

## FProtocolEntityViewModel::GetChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.h, строка 63 · prototype

```
bool FProtocolEntityViewModel::GetChildren(TArray<TSharedPtr<IRCTreeNodeViewModel>> & OutChildren)
```

[Разбор связанной реализации](symbols-0895.md#sym-894876)

Комментарий исходника

```
Get logical children of this ViewModel
```

<a id="sym-894892"></a>

## FProtocolEntityViewModel::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.h, строка 66 · prototype

```
bool FProtocolEntityViewModel::IsValid(FText & OutMessage)
```

[Разбор связанной реализации](symbols-0895.md#sym-894877)

Комментарий исходника

```
Checks (non-critical, fixable) validity
```

<a id="sym-894893"></a>

## FProtocolEntityViewModel::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.h, строка 69 · prototype

```
bool FProtocolEntityViewModel::IsValid() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894879)

Комментарий исходника

```
Checks validity of this ViewModel
```

<a id="sym-894894"></a>

## FProtocolEntityViewModel::GetPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.h, строка 72 · prototype

```
URemoteControlPreset * FProtocolEntityViewModel::GetPreset() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894880)

Комментарий исходника

```
Returns the preset of this view model or nullptr if there is no outer preset
```

<a id="sym-894895"></a>

## FProtocolEntityViewModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.h, строка 75 · prototype

```
FProtocolEntityViewModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnBindingAdded,TSharedRef<FProtocolBindingViewModel>)
```

Явное объявление · строки 75–75

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBindingAdded,TSharedRef<FProtocolBindingViewModel>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-894896"></a>

## FProtocolEntityViewModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.h, строка 76 · prototype

```
FProtocolEntityViewModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnBindingRemoved,FGuid)
```

Явное объявление · строки 76–76

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBindingRemoved,FGuid). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-894897"></a>

## FProtocolEntityViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.h, строка 77 · prototype

```
FProtocolEntityViewModel::DECLARE_MULTICAST_DELEGATE(FOnChanged)
```

Явное объявление · строки 77–77

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-894898"></a>

## FProtocolEntityViewModel::OnBindingAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.h, строка 79 · function

```
FOnBindingAdded & FProtocolEntityViewModel::OnBindingAdded()
```

Границы Ctags · строки 79–79

```
79 Возвращает OnBindingAddedDelegate
```

<a id="sym-894899"></a>

## FProtocolEntityViewModel::OnBindingRemoved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.h, строка 80 · function

```
FOnBindingRemoved & FProtocolEntityViewModel::OnBindingRemoved()
```

Границы Ctags · строки 80–80

```
80 Возвращает OnBindingRemovedDelegate
```

<a id="sym-894900"></a>

## FProtocolEntityViewModel::OnChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.h, строка 83 · function

```
FOnChanged & FProtocolEntityViewModel::OnChanged()
```

Границы Ctags · строки 83–83

```
83 Возвращает OnChangedDelegate
```

<a id="sym-894901"></a>

## FProtocolEntityViewModel::FPrivateToken::FPrivateToken

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.h, строка 87 · prototype

```
FProtocolEntityViewModel::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-894902"></a>

## FProtocolEntityViewModel::FProtocolEntityViewModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.h, строка 90 · function

```
FProtocolEntityViewModel::FProtocolEntityViewModel(FPrivateToken)
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-894903"></a>

## FProtocolEntityViewModel::FProtocolEntityViewModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.h, строка 91 · prototype

```
FProtocolEntityViewModel::FProtocolEntityViewModel(FPrivateToken,URemoteControlPreset * InPreset,const FGuid & InEntityId)
```

[Разбор связанной реализации](symbols-0895.md#sym-894864)

<a id="sym-894904"></a>

## FProtocolEntityViewModel::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.h, строка 94 · prototype

```
void FProtocolEntityViewModel::Initialize()
```

[Разбор связанной реализации](symbols-0895.md#sym-894866)

<a id="sym-894905"></a>

## FProtocolEntityViewModel::OnEntityUnexposed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.h, строка 97 · prototype

```
void FProtocolEntityViewModel::OnEntityUnexposed(URemoteControlPreset * InPreset,const FGuid & InEntityId)
```

[Разбор связанной реализации](symbols-0895.md#sym-894867)

Комментарий исходника

```
Respond when entity is unexposed
```

<a id="sym-894906"></a>

## FProtocolEntityViewModel::PostUndo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.h, строка 100 · prototype

```
void FProtocolEntityViewModel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0895.md#sym-894881)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-894907"></a>

## FProtocolEntityViewModel::PostRedo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolEntityViewModel.h, строка 101 · function

```
void FProtocolEntityViewModel::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 101–101

```
101 Вызывает PostUndo(bSuccess)
```

<a id="sym-894908"></a>

## FProtocolRangeViewModel::Create

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.cpp, строка 20 · function

```
TSharedRef<FProtocolRangeViewModel> FProtocolRangeViewModel::Create(const TSharedRef<FProtocolBindingViewModel> & InParentViewModel,const FGuid & InRangeId)
```

AST · строки 20–26

```
22 Объявляет — TSharedRef<FProtocolRangeViewModel> ViewModel = MakeShared<FProtocolRangeViewModel>(FPrivateToken{}, InParentViewModel, InRangeId);
23 Вызывает ViewModel->Initialize()
25 Возвращает ViewModel
```

<a id="sym-894909"></a>

## FProtocolRangeViewModel::FProtocolRangeViewModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.cpp, строка 28 · function

```
FProtocolRangeViewModel::FProtocolRangeViewModel(FPrivateToken,const TSharedRef<FProtocolBindingViewModel> & InParentViewModel,const FGuid & InRangeId)
```

AST · строки 28–35

```
29 Инициализирует — : Preset(InParentViewModel->Preset) , ParentViewModel(InParentViewModel) , RangeId(InRangeId)
33 Вызывает GEditor->RegisterForUndo(this)
34 Вызывает InParentViewModel->OnChanged().AddRaw(this, &FProtocolRangeViewModel::OnParentChanged)
```

<a id="sym-894910"></a>

## FProtocolRangeViewModel::~FProtocolRangeViewModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.cpp, строка 37 · function

```
FProtocolRangeViewModel::~FProtocolRangeViewModel()
```

AST · строки 37–45

```
39 Если (ParentViewModel.IsValid())
41   Вызывает ParentViewModel.Pin()->OnChanged().RemoveAll(this)
44 Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-894911"></a>

## FProtocolRangeViewModel::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.cpp, строка 47 · function

```
void FProtocolRangeViewModel::Initialize()
```

AST · строки 47–69

```
50 Если (const FProperty* Property = GetInputProperty())
52   Объявляет — URCPropertyContainerBase* PropertyContainer = PropertyContainers::CreateContainerForProperty(GetTransientPackage(), Property);
53   Если (PropertyContainer)
55     Вызывает InputProxyPropertyContainer.Reset(PropertyContainer)
56     Вызывает UpdateInputValueRange()
61 Если (const FProperty* Property = GetProperty().Get())
63   Объявляет — URCPropertyContainerBase* PropertyContainer = PropertyContainers::CreateContainerForProperty(GetTransientPackage(), Property);
64   Если (PropertyContainer)
66     Вызывает OutputProxyPropertyContainer.Reset(PropertyContainer)
```

<a id="sym-894912"></a>

## FProtocolRangeViewModel::UpdateInputValueRange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.cpp, строка 71 · function

```
void FProtocolRangeViewModel::UpdateInputValueRange()
```

AST · строки 71–155

```
73 Вызывает check(IsValid())
76 Если (!InputProxyPropertyContainer.IsValid() || !ParentViewModel.IsValid())
78   Завершает вызов без значения
81 Если (const FProperty* Property = GetInputProperty())
84   Объявляет — const uint8 NewRangeTypeSize = GetBinding()->GetRemoteControlProtocolEntityPtr()->Get()->GetRangePropertySize();
85   Объявляет — FProperty* PropertyInContainer = InputProxyPropertyContainer->GetValueProperty();
86   Объявляет — int64 NewRangeMaxValue = 0;
89   Объявляет — static const FName RCSetKey = TEXT("RCSetClampMax");
91   Если (const FNumericProperty* NumericProperty = CastField<FNumericProperty>(Property))
94     Если (NumericProperty->IsInteger())
96       Объявляет — const FString RangeMaxValueStr = GetBinding()->GetRemoteControlProtocolEntityPtr()->Get()->GetRangePropertyMaxValue();
97       Если (!RangeMaxValueStr.IsEmpty())
99         Вызывает FDefaultValueHelper::ParseInt64(RangeMaxValueStr, NewRangeMaxValue)
100         Записывает в NewRangeMaxValue значение FCString::Atoi64(*RangeMaxValueStr)
103       Иначе
103         Если (NewRangeTypeSize < 4)
105           Записывает в NewRangeMaxValue значение (static_cast<int64>(1) << (NewRangeTypeSize * 8)) - 1
107         Иначе
109           Записывает в NewRangeMaxValue значение TNumericLimits<uint32>::Max()
112       Если (PreviousRangeMaxValue == 0)
114         Записывает в PreviousRangeMaxValue значение NewRangeMaxValue
117       Если (PreviousRangeMaxValue == NewRangeMaxValue)
119         Завершает вызов без значения
122       Записывает в PreviousRangeMaxValue значение RemoteControlTypeUtilities::GetMetadataValue( NumericProperty, RemoteControlTypeUtilities::ClampMaxKey, RemoteControlTypeUtilities::GetMetadataValue(NumericProperty, RCSetKey, PreviousRangeMaxValue))
128       Объявляет — const uint32* PreviousValue = InputProxyPropertyContainer->GetValue<uint32>();
129       Объявляет — const float PreviousValueNormalized = static_cast<float>(*PreviousValue) / static_cast<float>(PreviousRangeMaxValue);
131       Объявляет — const uint32 NewValue = static_cast<uint32>(static_cast<double>(NewRangeMaxValue) * PreviousValueNormalized);
133       Объявляет — FScopedTransaction Transaction(LOCTEXT("SetPresetProtocolInputData", "Set Preset protocol binding input data"));
134       Вызывает InputProxyPropertyContainer->SetValue(NewValue)
137       Если (NewRangeMaxValue > 16777216)
139         Вызывает PropertyInContainer->RemoveMetaData(RemoteControlTypeUtilities::ClampMaxKey)
140         Вызывает PropertyInContainer->RemoveMetaData(RCSetKey)
142       Иначе
144         Объявляет — FString ClampMaxStr;
145         Вызывает ClampMaxStr.AppendInt(NewRangeMaxValue)
146         Вызывает PropertyInContainer->SetMetaData(RemoteControlTypeUtilities::ClampMaxKey, *ClampMaxStr)
147         Вызывает PropertyInContainer->SetMetaData(RCSetKey, *ClampMaxStr)
153   Записывает в PreviousRangeMaxValue значение NewRangeMaxValue
```

<a id="sym-894913"></a>

## FProtocolRangeViewModel::CopyInputValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.cpp, строка 157 · function

```
void FProtocolRangeViewModel::CopyInputValue(const TSharedPtr<IPropertyHandle> & InDstHandle) const
```

AST · строки 157–165

```
159 Вызывает check(IsValid())
161 Если (FRemoteControlProtocolMapping* RangesData = GetRangesData())
163   Вызывает RangesData->CopyRawRangeData<FProperty>(InDstHandle)
```

<a id="sym-894914"></a>

## FProtocolRangeViewModel::SetInputData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.cpp, строка 167 · function

```
void FProtocolRangeViewModel::SetInputData(const TSharedPtr<IPropertyHandle> & InSrcHandle) const
```

AST · строки 167–175

```
169 Вызывает check(IsValid())
171 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetPresetProtocolInputData", "Set Preset protocol binding input data"));
172 Вызывает Preset->Modify()
174 Вызывает GetRangesData()->SetRawRangeData<FProperty>(InSrcHandle)
```

<a id="sym-894915"></a>

## FProtocolRangeViewModel::CopyOutputValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.cpp, строка 177 · function

```
void FProtocolRangeViewModel::CopyOutputValue(const TSharedPtr<IPropertyHandle> & InDstHandle) const
```

AST · строки 177–182

```
179 Вызывает check(IsValid())
181 Вызывает GetRangesData()->CopyRawMappingData<FProperty>(InDstHandle)
```

<a id="sym-894916"></a>

## FProtocolRangeViewModel::SetOutputData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.cpp, строка 184 · function

```
void FProtocolRangeViewModel::SetOutputData(const TSharedPtr<IPropertyHandle> & InSrcHandle) const
```

AST · строки 184–192

```
186 Вызывает check(IsValid())
188 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetPresetProtocolOutputData", "Set Preset protocol binding output data"));
189 Вызывает Preset->Modify()
191 Вызывает GetRangesData()->SetRawMappingData<FProperty>(InSrcHandle)
```

<a id="sym-894917"></a>

## FProtocolRangeViewModel::SetOutputData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.cpp, строка 194 · function

```
void FProtocolRangeViewModel::SetOutputData(const FRCFieldResolvedData & InResolvedData) const
```

AST · строки 194–215

```
196 Вызывает check(IsValid())
197 Вызывает check(InResolvedData.IsValid())
199 Если (InputProxyPropertyContainer.IsValid() && OutputProxyPropertyContainer.IsValid())
201   Объявляет — const bool bShouldActuallyTransact = !GIsTransacting;
202   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetPresetProtocolOutputData", "Set Preset protocol binding output data"), bShouldActuallyTransact);
203   Вызывает OutputProxyPropertyContainer.Get()->Modify()
205   Объявляет — void* SrcPropertyData = InResolvedData.Field->ContainerPtrToValuePtr<void>(InResolvedData.ContainerAddress);
206   Вызывает OutputProxyPropertyContainer->SetValue((uint8*)SrcPropertyData, RemoteControlTypeUtilities::GetPropertySize(InResolvedData.Field, SrcPropertyData))
208   Вызывает Preset->Modify()
210   Объявляет — FProperty* DstProperty = OutputProxyPropertyContainer->GetValueProperty();
211   Объявляет — void* DstPropertyData = DstProperty->ContainerPtrToValuePtr<void>(OutputProxyPropertyContainer.Get());
213   Вызывает GetRangesData()->SetRawMappingData(Preset.Get(), DstProperty, DstPropertyData)
```

<a id="sym-894918"></a>

## FProtocolRangeViewModel::GetInputProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.cpp, строка 217 · function

```
FProperty * FProtocolRangeViewModel::GetInputProperty() const
```

AST · строки 217–222

```
219 Вызывает check(ParentViewModel.IsValid())
221 Возвращает ParentViewModel.Pin()->GetProtocol()->GetRangeInputTemplateProperty()
```

<a id="sym-894919"></a>

## FProtocolRangeViewModel::GetInputContainer

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.cpp, строка 224 · function

```
UObject * FProtocolRangeViewModel::GetInputContainer() const
```

AST · строки 224–227

```
226 Возвращает InputProxyPropertyContainer.IsValid() ? InputProxyPropertyContainer.Get() : nullptr
```

<a id="sym-894920"></a>

## FProtocolRangeViewModel::GetInputTypeName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.cpp, строка 229 · function

```
FName FProtocolRangeViewModel::GetInputTypeName() const
```

AST · строки 229–234

```
231 Вызывает check(IsValid())
233 Возвращает GetBinding()->GetRemoteControlProtocolEntityPtr()->Get()->GetRangePropertyName()
```

<a id="sym-894921"></a>

## FProtocolRangeViewModel::GetOutputContainer

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.cpp, строка 236 · function

```
UObject * FProtocolRangeViewModel::GetOutputContainer() const
```

AST · строки 236–239

```
238 Возвращает OutputProxyPropertyContainer.IsValid() ? OutputProxyPropertyContainer.Get() : nullptr
```

<a id="sym-894922"></a>

## FProtocolRangeViewModel::CopyFromCurrentPropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.cpp, строка 241 · function

```
void FProtocolRangeViewModel::CopyFromCurrentPropertyValue() const
```

AST · строки 241–265

```
243 Вызывает check(IsValid())
246 Объявляет — const TSharedPtr<const FRemoteControlField> ExposedEntity = GetPreset()->GetExposedEntity<FRemoteControlField>(GetBinding()->GetPropertyId()).Pin();
247 Объявляет — FRCFieldPathInfo FieldPathInfo = ExposedEntity->FieldPathInfo;
250 Перебор — for (UObject* BoundObject : ExposedEntity->GetBoundObjects())
252   Если (BoundObject)
254     Если (FieldPathInfo.Resolve(BoundObject))
256       Объявляет — const FRCFieldResolvedData ResolvedData = FieldPathInfo.GetResolvedData();
257       Если (ResolvedData.IsValid())
259         Вызывает SetOutputData(ResolvedData)
262     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-894923"></a>

## FProtocolRangeViewModel::Remove

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.cpp, строка 267 · function

```
void FProtocolRangeViewModel::Remove() const
```

AST · строки 267–270

```
269 Вызывает ParentViewModel.Pin()->RemoveRangeMapping(GetId())
```

<a id="sym-894924"></a>

## FProtocolRangeViewModel::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.cpp, строка 272 · function

```
bool FProtocolRangeViewModel::IsValid(FText & OutMessage)
```

AST · строки 272–309

```
275 Вызывает check(IsValid())
277 Объявляет — EValidity Result = EValidity::Ok;
280 Если (!InputProxyPropertyContainer.IsValid() || !OutputProxyPropertyContainer.IsValid())
282   Записывает в Result значение EValidity::UnsupportedType
286 Если (Result == EValidity::Ok)
289   Перебор — for (const TSharedPtr<FProtocolRangeViewModel>& RangeViewModel : ParentViewModel.Pin()->GetRanges())
292     Если (RangeViewModel->GetId() == this->GetId())
294       Переходит к следующей итерации — continue;
297     Если (RangeViewModel->IsInputSame(this))
300       Записывает в Result значение EValidity::DuplicateInput
301       Выходит из ближайшего цикла или switch — break;
306 Записывает в OutMessage значение ValidityMessages[Result]
307 Записывает в CurrentValidity значение Result
308 Возвращает Result == EValidity::Ok
```

<a id="sym-894925"></a>

## FProtocolRangeViewModel::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.cpp, строка 311 · function

```
bool FProtocolRangeViewModel::IsValid() const
```

AST · строки 311–316

```
313 Возвращает ParentViewModel.IsValid() && Preset.IsValid() && RangeId.IsValid()
```

<a id="sym-894926"></a>

## FProtocolRangeViewModel::PostUndo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.cpp, строка 318 · function

```
void FProtocolRangeViewModel::PostUndo(bool bSuccess)
```

Передаёт управление OnChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 318–321

```
320 Вызывает OnChangedDelegate.Broadcast()
```

<a id="sym-894927"></a>

## FProtocolRangeViewModel::OnParentChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.cpp, строка 323 · function

```
void FProtocolRangeViewModel::OnParentChanged()
```

AST · строки 323–335

```
325 Вызывает check(IsValid())
328 Если (!GetBinding())
330   Завершает вызов без значения
333 Вызывает UpdateInputValueRange()
334 Вызывает OnChangedDelegate.Broadcast()
```

<a id="sym-894928"></a>

## FProtocolRangeViewModel::IsInputSame

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.cpp, строка 337 · function

```
bool FProtocolRangeViewModel::IsInputSame(const FProtocolRangeViewModel * InOther) const
```

AST · строки 337–356

```
339 Вызывает check(InOther)
340 Вызывает check(IsValid())
342 Если (InputProxyPropertyContainer.IsValid() && InOther->InputProxyPropertyContainer.IsValid())
344   Объявляет — FProperty* InputProperty = InputProxyPropertyContainer->GetValueProperty();
345   Объявляет — TArray<uint8> ValueData;
347   Вызывает InputProxyPropertyContainer->GetValue(ValueData)
348   Объявляет — TArray<uint8> OtherValueData;
350   Вызывает InOther->InputProxyPropertyContainer->GetValue(OtherValueData)
352   Возвращает InputProperty->Identical(ValueData.GetData(), OtherValueData.GetData())
355 Возвращает false
```

<a id="sym-894929"></a>

## FProtocolRangeViewModel::Create

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 44 · prototype

```
TSharedRef<FProtocolRangeViewModel> FProtocolRangeViewModel::Create(const TSharedRef<FProtocolBindingViewModel> & InParentViewModel,const FGuid & InRangeId)
```

[Разбор связанной реализации](symbols-0895.md#sym-894908)

Комментарий исходника

```
Create a new ViewModel for the given Protocol Binding and Range Id
```

<a id="sym-894930"></a>

## FProtocolRangeViewModel::CopyInputValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 48 · prototype

```
void FProtocolRangeViewModel::CopyInputValue(const TSharedPtr<IPropertyHandle> & InDstHandle) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894913)

Комментарий исходника

```
Copy the input to the given PropertyHandle
```

<a id="sym-894931"></a>

## FProtocolRangeViewModel::SetInputData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 51 · prototype

```
void FProtocolRangeViewModel::SetInputData(const TSharedPtr<IPropertyHandle> & InSrcHandle) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894914)

Комментарий исходника

```
Set input from raw data
```

<a id="sym-894932"></a>

## FProtocolRangeViewModel::SetInputValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 55 · function

```
void FProtocolRangeViewModel::SetInputValue(ValueType InValue,bool bWithTransaction=false)
```

AST · строки 55–66

```
57 Вызывает check(IsValid())
59 Если (bWithTransaction)
61   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetInputValue", "Set Input Value"));
62   Вызывает Preset->Modify()
65 Вызывает GetRangesData()->SetRangeValue(InValue)
```

<a id="sym-894933"></a>

## FProtocolRangeViewModel::CopyOutputValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 69 · prototype

```
void FProtocolRangeViewModel::CopyOutputValue(const TSharedPtr<IPropertyHandle> & InDstHandle) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894915)

Комментарий исходника

```
Copy the output to the given PropertyHandle
```

<a id="sym-894934"></a>

## FProtocolRangeViewModel::SetOutputData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 72 · prototype

```
void FProtocolRangeViewModel::SetOutputData(const TSharedPtr<IPropertyHandle> & InSrcHandle) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894916)

Комментарий исходника

```
Set underlying output from raw data
```

<a id="sym-894935"></a>

## FProtocolRangeViewModel::SetOutputData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 75 · prototype

```
void FProtocolRangeViewModel::SetOutputData(const FRCFieldResolvedData & InResolvedData) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894917)

Комментарий исходника

```
Set underlying output from resolved data
```

<a id="sym-894936"></a>

## FProtocolRangeViewModel::SetOutputValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 79 · function

```
void FProtocolRangeViewModel::SetOutputValue(ValueType InValue,bool bWithTransaction=false)
```

AST · строки 79–90

```
81 Вызывает check(IsValid())
83 Если (bWithTransaction)
85   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetOutputValue", "Set Output Value"));
86   Вызывает Preset->Modify()
89 Вызывает GetRangesData()->SetMappingValueAsPrimitive(InValue)
```

<a id="sym-894937"></a>

## FProtocolRangeViewModel::GetId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 93 · function

```
const FGuid & FProtocolRangeViewModel::GetId() const
```

Границы Ctags · строки 93–93

```
93 Возвращает RangeId
```

<a id="sym-894938"></a>

## FProtocolRangeViewModel::GetBindingId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 96 · function

```
const FGuid & FProtocolRangeViewModel::GetBindingId() const
```

Границы Ctags · строки 96–96

```
96 Возвращает GetBinding()->GetId()
```

<a id="sym-894939"></a>

## FProtocolRangeViewModel::GetPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 99 · function

```
const URemoteControlPreset * FProtocolRangeViewModel::GetPreset() const
```

Возвращает результат Preset.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает Preset.Get()
```

<a id="sym-894940"></a>

## FProtocolRangeViewModel::GetInputTypeName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 102 · prototype

```
FName FProtocolRangeViewModel::GetInputTypeName() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894920)

Комментарий исходника

```
Get the input TypeName
```

<a id="sym-894941"></a>

## FProtocolRangeViewModel::GetInputProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 105 · prototype

```
FProperty * FProtocolRangeViewModel::GetInputProperty() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894918)

Комментарий исходника

```
Get the range input FProperty
```

<a id="sym-894942"></a>

## FProtocolRangeViewModel::GetInputContainer

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 108 · prototype

```
UObject * FProtocolRangeViewModel::GetInputContainer() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894919)

Комментарий исходника

```
Get the containing object of the input property, or nullptr if it doesn't exist
```

<a id="sym-894943"></a>

## FProtocolRangeViewModel::GetProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 111 · function

```
TWeakFieldPtr<FProperty> FProtocolRangeViewModel::GetProperty() const
```

AST · строки 111–111

```
111 Возвращает ParentViewModel.Pin()->GetProperty()
```

<a id="sym-894944"></a>

## FProtocolRangeViewModel::GetOutputContainer

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 114 · prototype

```
UObject * FProtocolRangeViewModel::GetOutputContainer() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894921)

Комментарий исходника

```
Get the containing object of the output property, or nullptr if it doesn't exist
```

<a id="sym-894945"></a>

## FProtocolRangeViewModel::CopyFromCurrentPropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 117 · prototype

```
void FProtocolRangeViewModel::CopyFromCurrentPropertyValue() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894922)

Комментарий исходника

```
Copies current property value to this range's output value.
```

<a id="sym-894946"></a>

## FProtocolRangeViewModel::Remove

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 120 · prototype

```
void FProtocolRangeViewModel::Remove() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894923)

Комментарий исходника

```
Removes this Range Mapping
```

<a id="sym-894947"></a>

## FProtocolRangeViewModel::GetChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 123 · function

```
bool FProtocolRangeViewModel::GetChildren(TArray<TSharedPtr<IRCTreeNodeViewModel>> & OutChildren)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 123–123

```
123 Возвращает false
```

<a id="sym-894948"></a>

## FProtocolRangeViewModel::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 126 · prototype

```
bool FProtocolRangeViewModel::IsValid(FText & OutMessage)
```

[Разбор связанной реализации](symbols-0895.md#sym-894924)

Комментарий исходника

```
Checks (non-critical, fixable) validity
```

<a id="sym-894949"></a>

## FProtocolRangeViewModel::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 129 · prototype

```
bool FProtocolRangeViewModel::IsValid() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894925)

Комментарий исходника

```
Checks validity of this ViewModel
```

<a id="sym-894950"></a>

## FProtocolRangeViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 132 · prototype

```
FProtocolRangeViewModel::DECLARE_MULTICAST_DELEGATE(FOnChanged)
```

Явное объявление · строки 132–132

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-894951"></a>

## FProtocolRangeViewModel::OnChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 135 · function

```
FOnChanged & FProtocolRangeViewModel::OnChanged()
```

Границы Ctags · строки 135–135

```
135 Возвращает OnChangedDelegate
```

<a id="sym-894952"></a>

## FProtocolRangeViewModel::FPrivateToken::FPrivateToken

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 139 · prototype

```
FProtocolRangeViewModel::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-894953"></a>

## FProtocolRangeViewModel::FProtocolRangeViewModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 144 · function

```
FProtocolRangeViewModel::FProtocolRangeViewModel(FPrivateToken)
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-894954"></a>

## FProtocolRangeViewModel::FProtocolRangeViewModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 145 · prototype

```
FProtocolRangeViewModel::FProtocolRangeViewModel(FPrivateToken,const TSharedRef<FProtocolBindingViewModel> & InParentViewModel,const FGuid & InRangeId)
```

[Разбор связанной реализации](symbols-0895.md#sym-894909)

<a id="sym-894955"></a>

## FProtocolRangeViewModel::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 148 · prototype

```
void FProtocolRangeViewModel::Initialize()
```

[Разбор связанной реализации](symbols-0895.md#sym-894911)

<a id="sym-894956"></a>

## FProtocolRangeViewModel::UpdateInputValueRange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 151 · prototype

```
void FProtocolRangeViewModel::UpdateInputValueRange()
```

[Разбор связанной реализации](symbols-0895.md#sym-894912)

Комментарий исходника

```
Updates the input range value clamping (in case the type/precision has changed).
```

<a id="sym-894957"></a>

## FProtocolRangeViewModel::GetRangesData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 153 · function

```
FRemoteControlProtocolMapping * FProtocolRangeViewModel::GetRangesData() const
```

AST · строки 153–153

```
153 Возвращает ParentViewModel.Pin()->GetRangesMapping(RangeId)
```

<a id="sym-894958"></a>

## FProtocolRangeViewModel::GetBinding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 154 · function

```
FRemoteControlProtocolBinding * FProtocolRangeViewModel::GetBinding() const
```

AST · строки 154–154

```
154 Возвращает ParentViewModel.Pin()->GetBinding()
```

<a id="sym-894959"></a>

## FProtocolRangeViewModel::PostUndo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 157 · prototype

```
void FProtocolRangeViewModel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0895.md#sym-894926)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-894960"></a>

## FProtocolRangeViewModel::PostRedo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 158 · function

```
void FProtocolRangeViewModel::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 158–158

```
158 Вызывает PostUndo(bSuccess)
```

<a id="sym-894961"></a>

## FProtocolRangeViewModel::OnParentChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 162 · prototype

```
void FProtocolRangeViewModel::OnParentChanged()
```

[Разбор связанной реализации](symbols-0895.md#sym-894927)

Комментарий исходника

```
Parent ViewModel changed.
```

<a id="sym-894962"></a>

## FProtocolRangeViewModel::IsInputSame

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/ProtocolRangeViewModel.h, строка 166 · prototype

```
bool FProtocolRangeViewModel::IsInputSame(const FProtocolRangeViewModel * InOther) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894928)

Комментарий исходника

```
Checks if the input value is the same as that of the other provided ViewModel.
```

<a id="sym-894963"></a>

## TRCValidatableViewModel::~TRCValidatableViewModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/RCViewModelCommon.h, строка 17 · prototype

```
TRCValidatableViewModel::~TRCValidatableViewModel()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-894964"></a>

## TRCValidatableViewModel::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/RCViewModelCommon.h, строка 20 · prototype

```
bool TRCValidatableViewModel::IsValid(FText & OutMessage)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-894965"></a>

## TRCValidatableViewModel::GetCurrentValidity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/RCViewModelCommon.h, строка 23 · function

```
bool TRCValidatableViewModel::GetCurrentValidity() const
```

Результат определяет оператор <= для левого операнда CurrentValidity и правого операнда EValidity::Ok.

AST · строки 23–23

```
23 Возвращает CurrentValidity <= EValidity::Ok
```

<a id="sym-894966"></a>

## IRCTreeNodeViewModel::~IRCTreeNodeViewModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/RCViewModelCommon.h, строка 34 · prototype

```
IRCTreeNodeViewModel::~IRCTreeNodeViewModel()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-894967"></a>

## IRCTreeNodeViewModel::GetChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/ViewModels/RCViewModelCommon.h, строка 38 · prototype

```
bool IRCTreeNodeViewModel::GetChildren(TArray<TSharedPtr<IRCTreeNodeViewModel>> & OutChildren)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-894968"></a>

## SRCProtocolBindingMask::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolBindingMask.cpp, строка 11 · function

```
void SRCProtocolBindingMask::Construct(const FArguments & InArgs,const TSharedRef<FProtocolBindingViewModel> & InViewModel)
```

AST · строки 11–28

```
13 Записывает в ViewModel значение InViewModel
15 Объявляет — const bool bHasOptionalMask = HasOptionalMask();
17 Объявляет — const bool bCanBeMasked = CanBeMasked();
19 Вызывает SRCProtocolMaskTriplet::Construct(SRCProtocolMaskTriplet::FArguments() .MaskA(ERCMask::MaskA) .MaskB(ERCMask::MaskB) .MaskC(ERCMask::MaskC) .OptionalMask(ERCMask::MaskD) .MaskingType(GetMaskingType()) .CanBeMasked(bCanBeMasked) .EnableOptionalMask(bHasOptionalMask) )
```

<a id="sym-894969"></a>

## SRCProtocolBindingMask::CanBeMasked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolBindingMask.cpp, строка 30 · function

```
bool SRCProtocolBindingMask::CanBeMasked() const
```

AST · строки 30–41

```
32 Если (ViewModel.IsValid())
34   Если (const FProperty* Property = ViewModel->GetProperty().Get())
36     Возвращает IRemoteControlModule::Get().SupportsMasking(Property)
40 Возвращает false
```

<a id="sym-894970"></a>

## SRCProtocolBindingMask::GetMaskingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolBindingMask.cpp, строка 43 · function

```
EMaskingType SRCProtocolBindingMask::GetMaskingType()
```

AST · строки 43–60

```
45 Если (CanBeMasked())
47   Если (const FProperty* Property = ViewModel->GetProperty().Get())
49     Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
51       Если (const EMaskingType* StructToMaskingType = FRemoteControlProtocolMasking::GetStructsToMaskingTypes().Find(StructProperty->Struct))
53         Возвращает *StructToMaskingType
59 Возвращает EMaskingType::Unsupported
```

<a id="sym-894971"></a>

## SRCProtocolBindingMask::HasOptionalMask

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolBindingMask.cpp, строка 62 · function

```
bool SRCProtocolBindingMask::HasOptionalMask() const
```

AST · строки 62–76

```
64 Если (ViewModel.IsValid())
66   Если (const FProperty* Property = ViewModel->GetProperty().Get())
68     Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
70       Возвращает FRemoteControlProtocolMasking::GetOptionalMaskStructs().Contains(StructProperty->Struct)
75 Возвращает false
```

<a id="sym-894972"></a>

## SRCProtocolBindingMask::IsMaskEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolBindingMask.cpp, строка 78 · function

```
ECheckBoxState SRCProtocolBindingMask::IsMaskEnabled(ERCMask InMaskBit) const
```

AST · строки 78–92

```
80 Если (ViewModel.IsValid())
82   Если (const FRemoteControlProtocolBinding* RCProtocolBinding = ViewModel->GetBinding())
84     Если (TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> RCProtocolEntity = RCProtocolBinding->GetRemoteControlProtocolEntityPtr())
86       Возвращает (*RCProtocolEntity)->HasMask((ERCMask)InMaskBit) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
91 Возвращает SRCProtocolMaskTriplet::IsMaskEnabled(InMaskBit)
```

<a id="sym-894973"></a>

## SRCProtocolBindingMask::SetMaskEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolBindingMask.cpp, строка 94 · function

```
void SRCProtocolBindingMask::SetMaskEnabled(ECheckBoxState NewState,ERCMask NewMaskBit)
```

AST · строки 94–122

```
96 Если (ViewModel.IsValid())
98   Если (URemoteControlPreset* Preset = ViewModel->GetPreset().Get())
100     Вызывает Preset->Modify()
103   Если (const FRemoteControlProtocolBinding* RCProtocolBinding = ViewModel->GetBinding())
105     Если (TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> RCProtocolEntity = RCProtocolBinding->GetRemoteControlProtocolEntityPtr())
107       Если (NewState == ECheckBoxState::Checked)
109         Вызывает (*RCProtocolEntity)->EnableMask((ERCMask)NewMaskBit)
111       Иначе
113         Вызывает (*RCProtocolEntity)->ClearMask((ERCMask)NewMaskBit)
117   Иначе
119     Вызывает SRCProtocolMaskTriplet::SetMaskEnabled(NewState, NewMaskBit)
```

<a id="sym-894974"></a>

## SRCProtocolBindingMask::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolBindingMask.h, строка 17 · function

```
SRCProtocolBindingMask::SLATE_BEGIN_ARGS(SRCProtocolBindingMask)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-894975"></a>

## SRCProtocolBindingMask::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolBindingMask.h, строка 20 · prototype

```
SRCProtocolBindingMask::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-894976"></a>

## SRCProtocolBindingMask::CanBeMasked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolBindingMask.h, строка 28 · prototype

```
bool SRCProtocolBindingMask::CanBeMasked() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894969)

Комментарий исходника

```
~ Begin : IHasMaskExtensibility Interface
```

<a id="sym-894977"></a>

## SRCProtocolBindingMask::GetMaskingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolBindingMask.h, строка 29 · prototype

```
EMaskingType SRCProtocolBindingMask::GetMaskingType()
```

[Разбор связанной реализации](symbols-0895.md#sym-894970)

<a id="sym-894978"></a>

## SRCProtocolBindingMask::HasOptionalMask

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolBindingMask.h, строка 30 · prototype

```
bool SRCProtocolBindingMask::HasOptionalMask() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894971)

<a id="sym-894979"></a>

## SRCProtocolBindingMask::IsMaskEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolBindingMask.h, строка 34 · prototype

```
ECheckBoxState SRCProtocolBindingMask::IsMaskEnabled(ERCMask InMaskBit) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894972)

Комментарий исходника

```
~ Begin : SRCProtocolMaskTriplet Interface
```

<a id="sym-894980"></a>

## SRCProtocolBindingMask::SetMaskEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolBindingMask.h, строка 35 · prototype

```
void SRCProtocolBindingMask::SetMaskEnabled(ECheckBoxState NewState,ERCMask NewMaskBit)
```

[Разбор связанной реализации](symbols-0895.md#sym-894973)

<a id="sym-894981"></a>

## SRCProtocolMask::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolMask.cpp, строка 9 · function

```
void SRCProtocolMask::Construct(const FArguments & InArgs,TWeakPtr<FRemoteControlField> InField)
```

AST · строки 9–26

```
11 Записывает в WeakField значение MoveTemp(InField)
13 Объявляет — const bool bHasOptionalMask = HasOptionalMask();
15 Объявляет — const bool bCanBeMasked = CanBeMasked();
17 Вызывает SRCProtocolMaskTriplet::Construct(SRCProtocolMaskTriplet::FArguments() .MaskA(ERCMask::MaskA) .MaskB(ERCMask::MaskB) .MaskC(ERCMask::MaskC) .OptionalMask(ERCMask::MaskD) .MaskingType(GetMaskingType()) .CanBeMasked(bCanBeMasked) .EnableOptionalMask(bHasOptionalMask) )
```

<a id="sym-894982"></a>

## SRCProtocolMask::CanBeMasked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolMask.cpp, строка 28 · function

```
bool SRCProtocolMask::CanBeMasked() const
```

AST с фрагментами · строки 28–37

```
30 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
35 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return false;
```

<a id="sym-894983"></a>

## SRCProtocolMask::GetMaskingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolMask.cpp, строка 39 · function

```
EMaskingType SRCProtocolMask::GetMaskingType()
```

AST · строки 39–59

```
41 Если (CanBeMasked())
43   Если (TSharedPtr<FRemoteControlField> RCField = WeakField.Pin())
45     Если (TSharedPtr<FRemoteControlProperty> RCProperty = StaticCastSharedPtr<FRemoteControlProperty>(RCField))
47       Если (const FStructProperty* StructProperty = CastField<FStructProperty>(RCProperty->GetProperty()))
49         Если (const EMaskingType* StructToMaskingType = FRemoteControlProtocolMasking::GetStructsToMaskingTypes().Find(StructProperty->Struct))
51           Возвращает *StructToMaskingType
58 Возвращает EMaskingType::Unsupported
```

<a id="sym-894984"></a>

## SRCProtocolMask::HasOptionalMask

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolMask.cpp, строка 61 · function

```
bool SRCProtocolMask::HasOptionalMask() const
```

AST · строки 61–75

```
63 Если (TSharedPtr<FRemoteControlField> RCField = WeakField.Pin())
65   Если (TSharedPtr<FRemoteControlProperty> RCProperty = StaticCastSharedPtr<FRemoteControlProperty>(RCField))
67     Если (const FStructProperty* StructProperty = CastField<FStructProperty>(RCProperty->GetProperty()))
69       Возвращает FRemoteControlProtocolMasking::GetOptionalMaskStructs().Contains(StructProperty->Struct)
74 Возвращает false
```

<a id="sym-894985"></a>

## SRCProtocolMask::IsMaskEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolMask.cpp, строка 77 · function

```
ECheckBoxState SRCProtocolMask::IsMaskEnabled(ERCMask InMaskBit) const
```

AST с фрагментами · строки 77–87

```
79 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
84 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return SRCProtocolMaskTriplet::IsMaskEnabled(InMaskBit);
```

<a id="sym-894986"></a>

## SRCProtocolMask::SetMaskEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolMask.cpp, строка 89 · function

```
void SRCProtocolMask::SetMaskEnabled(ECheckBoxState NewState,ERCMask NewMaskBit)
```

AST с фрагментами · строки 89–108

```
91 Если (TSharedPtr<FRemoteControlField> RCField = WeakField.Pin())
93   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (NewState == ECheckBoxState::Checked)
96   Вызывает RCField->EnableMask((ERCMask)NewMaskBit)
98   Операция — else { RCField->ClearMask((ERCMask)NewMaskBit)
102 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-894987"></a>

## SRCProtocolMaskButton::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolMaskButton.cpp, строка 21 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SRCProtocolMaskButton::Construct(const FArguments & InArgs)
```

AST · строки 21–82

```
23 Записывает в WidgetStyle значение &FProtocolPanelStyle::Get()->GetWidgetStyle<FProtocolWidgetStyle>("ProtocolsPanel.Widgets.Mask")
25 Записывает в MaskBit значение InArgs._MaskBit
27 Записывает в MaskColor значение InArgs._MaskColor
29 Записывает в MaskedState значение ECheckBoxState::Unchecked
31 Записывает в IsInMaskedState значение InArgs._IsMasked
33 Записывает в OnMaskStateChanged значение InArgs._OnMasked
35 Записывает в DefaultLabel значение FText::Format(LOCTEXT("DefaultMaskLabel", "{0}"), { InArgs._DefaultLabel.IsSet() ? InArgs._DefaultLabel.Get() : FText::FromString(TEXT("[LabelMissing]")) })
37 Записывает в OptionalToolTipText значение InArgs._ToolTip.IsSet() ? TAttribute<FText>() : InArgs._OptionalTooltip.IsSet() ? InArgs._OptionalTooltip.Get() : TAttribute<FText>()
40 Вызывает SBorder::Construct(SBorder::FArguments() .Padding(0.f) .BorderImage(&WidgetStyle->ContentAreaBrushDark) .Content() [ SAssignNew(Mask, SCheckBox) .Style(&WidgetStyle->MaskButtonStyle) .IsChecked(this, &SRCProtocolMaskButton::IsMaskEnabled) .OnCheckStateChanged(this, &SRCProtocolMaskButton::SetMaskEnabled) .HAlign(HAlign_Center) .ToolTip(InArgs._ToolTip) .ToolTipText(this, &SRCProtocolMaskButton::HandleMaskTooltip) [ SNew(SOverlay) +SOverlay::Slot() .HAlign(HAlign_Fill) .Padding(0.f, 2.f, 0.f, 0.f) [ SNew(SBorder) .BorderImage(&WidgetStyle->ContentAreaBrushLight) .BorderBackgroundColor(MaskColor) ] +SOverlay::Slot() .HAlign(HAlign_Center) .Padding(0.f, 0.f, 0.f, 2.f) [ SAssignNew(MaskBorder, SBorder) .BorderImage(&WidgetStyle->ContentAreaBrushDark) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(FMargin(8.f, 2.f)) [ SAssignNew(MaskLabel, STextBlock) .Text(DefaultLabel.Get()) .TextStyle(&WidgetStyle->PlainTextStyle) ] ] ] ] )
```

<a id="sym-894988"></a>

## SRCProtocolMaskButton::IsMasked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolMaskButton.cpp, строка 86 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION bool SRCProtocolMaskButton::IsMasked() const
```

AST · строки 86–94

```
88 Если (Mask.IsValid())
90   Возвращает Mask->IsChecked()
93 Возвращает false
```

<a id="sym-894989"></a>

## SRCProtocolMaskButton::ToggleMaskedState

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolMaskButton.cpp, строка 96 · function

```
void SRCProtocolMaskButton::ToggleMaskedState(bool bSoftToggle)
```

AST · строки 96–109

```
98 Если (bSoftToggle && MaskLabel.IsValid())
100   Вызывает MaskLabel->SetTextStyle(&WidgetStyle->BoldTextStyle)
101   Вызывает MaskLabel->SetColorAndOpacity(FLinearColor::White)
102   Вызывает MaskBorder->SetBorderBackgroundColor(MaskColor)
103   Вызывает MaskBorder->SetBorderImage(&WidgetStyle->ContentAreaBrushLight)
105 Иначе
105   Если (Mask.IsValid())
107     Вызывает Mask->ToggleCheckedState()
```

<a id="sym-894990"></a>

## SRCProtocolMaskButton::HandleMaskTooltip

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolMaskButton.cpp, строка 111 · function

```
FText SRCProtocolMaskButton::HandleMaskTooltip() const
```

AST · строки 111–119

```
113 Если (OptionalToolTipText.Get().IsEmpty())
115   Возвращает FText::Format(LOCTEXT("DefaultMaskTooltip", "{0} {1}"), { IsMasked() ? UnmaskText : MaskText, DefaultLabel.Get() })
118 Возвращает OptionalToolTipText.Get()
```

<a id="sym-894991"></a>

## SRCProtocolMaskButton::IsMaskEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolMaskButton.cpp, строка 121 · function

```
ECheckBoxState SRCProtocolMaskButton::IsMaskEnabled() const
```

AST · строки 121–129

```
123 Если (IsInMaskedState.IsBound())
125   Возвращает IsInMaskedState.Execute(MaskBit)
128 Возвращает MaskedState.Get(ECheckBoxState::Unchecked)
```

<a id="sym-894992"></a>

## SRCProtocolMaskButton::SetMaskEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolMaskButton.cpp, строка 131 · function

```
void SRCProtocolMaskButton::SetMaskEnabled(ECheckBoxState NewState)
```

AST · строки 131–153

```
133 Объявляет — const bool bIsChecked = NewState == ECheckBoxState::Checked && MaskLabel.IsValid();
135 Записывает в MaskedState значение NewState
137 Если (bIsChecked)
139   Вызывает MaskLabel->SetTextStyle(&WidgetStyle->BoldTextStyle)
140   Вызывает MaskLabel->SetColorAndOpacity(FLinearColor::White)
141   Вызывает MaskBorder->SetBorderBackgroundColor(MaskColor)
142   Вызывает MaskBorder->SetBorderImage(&WidgetStyle->ContentAreaBrushLight)
144 Иначе
146   Вызывает MaskLabel->SetTextStyle(&WidgetStyle->PlainTextStyle)
147   Вызывает MaskLabel->SetColorAndOpacity(FSlateColor::UseForeground())
148   Вызывает MaskBorder->SetBorderBackgroundColor(FLinearColor::White)
149   Вызывает MaskBorder->SetBorderImage(&WidgetStyle->ContentAreaBrushDark)
152 Вызывает OnMaskStateChanged.ExecuteIfBound(NewState, MaskBit)
```

<a id="sym-894993"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolMaskButton.h, строка 14 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(ECheckBoxState,FIsMasked,ERCMask)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (ECheckBoxState,FIsMasked,ERCMask). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-894994"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolMaskButton.h, строка 17 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnMaskStateChanged,ECheckBoxState,ERCMask)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMaskStateChanged,ECheckBoxState,ERCMask). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-894995"></a>

## SRCProtocolMaskButton::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolMaskButton.h, строка 25 · function

```
SRCProtocolMaskButton::SLATE_BEGIN_ARGS(SRCProtocolMaskButton)
```

AST · строки 25–30

```
26 Инициализирует — : _MaskBit() , _MaskColor() , _DefaultLabel() , _OptionalTooltip()
30 Пустое тело функции.
```

<a id="sym-894996"></a>

## SRCProtocolMaskButton::SLATE_ARGUMENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolMaskButton.h, строка 32 · prototype

```
SRCProtocolMaskButton::SLATE_ARGUMENT(ERCMask,MaskBit)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-894997"></a>

## SRCProtocolMaskButton::GetMaskBit

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolMaskButton.h, строка 52 · function

```
ERCMask SRCProtocolMaskButton::GetMaskBit() const
```

AST · строки 52–55

```
54 Возвращает MaskBit
```

<a id="sym-894998"></a>

## SRCProtocolMaskButton::IsMasked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolMaskButton.h, строка 62 · prototype

```
bool SRCProtocolMaskButton::IsMasked() const
```

Комментарий исходника

```
Returns true if the mask is currently enabled

@return	True if masked, otherwise false
```

<a id="sym-894999"></a>

## SRCProtocolMaskButton::ToggleMaskedState

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolMaskButton.h, строка 67 · prototype

```
void SRCProtocolMaskButton::ToggleMaskedState(bool bSoftToggle=false)
```

[Разбор связанной реализации](symbols-0895.md#sym-894989)

Комментарий исходника

```
Toggles the masked state for this mask button, fire events as needed
```

<a id="sym-895000"></a>

## SRCProtocolMaskButton::HandleMaskTooltip

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolMaskButton.h, строка 74 · prototype

```
FText SRCProtocolMaskButton::HandleMaskTooltip() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894990)

Комментарий исходника

```
Retrieves the tooltip of the mask button based on its state.
```

