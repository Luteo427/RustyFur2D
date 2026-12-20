# Записи 870001–871000

[По модулям](README.md) · [Предыдущий том](symbols-0870.md) · [Следующий том](symbols-0872.md)

<a id="sym-870001"></a>

## FDMXEntityFixturePatchCache::GetNormalizedAttributeValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatchCache.h, строка 63 · prototype

```
const float * FDMXEntityFixturePatchCache::GetNormalizedAttributeValue(const FDMXAttributeName & AttributeName) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869369)

Комментарий исходника

```
Returns the raw attribute value for the specified Attribute Name. Returns nullptr if the attribute cannot be found
```

<a id="sym-870002"></a>

## FDMXEntityFixturePatchCache::GetAllNormalizedAttributeValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatchCache.h, строка 66 · prototype

```
const FDMXNormalizedAttributeValueMap * FDMXEntityFixturePatchCache::GetAllNormalizedAttributeValues() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869370)

Комментарий исходника

```
Returns all raw attribute values. Returns nullptr if there is no data
```

<a id="sym-870003"></a>

## FDMXEntityFixturePatchCache::GetDistributedCellIndex

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatchCache.h, строка 69 · prototype

```
int32 FDMXEntityFixturePatchCache::GetDistributedCellIndex(const FIntPoint & CellCoordinate) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869371)

Комментарий исходника

```
Returns a pixel mapping distribution ordered Cell Index from a Cell Coordinate, or INDEX_NONE if not a valid index
```

<a id="sym-870004"></a>

## FDMXEntityFixturePatchCache::GetDistributedCellIndex

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatchCache.h, строка 72 · prototype

```
int32 FDMXEntityFixturePatchCache::GetDistributedCellIndex(int32 CellIndex) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869372)

Комментарий исходника

```
Returns a pixel mapping distribution ordered Cell Index from a Cell Coordinate, or INDEX_NONE if not a valid index
```

<a id="sym-870005"></a>

## FDMXEntityFixturePatchCache::GetRawMatrixAttributeValueFromCell

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatchCache.h, строка 75 · prototype

```
const int32 * FDMXEntityFixturePatchCache::GetRawMatrixAttributeValueFromCell(int32 CellIndex,const FDMXAttributeName & AttributeName) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869373)

Комментарий исходника

```
Returns the raw attribute value for the specified Attribute Name. Returns nullptr if the attribute cannot be found.
```

<a id="sym-870006"></a>

## FDMXEntityFixturePatchCache::GetAllRawMatrixAttributeValuesFromCell

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatchCache.h, строка 78 · prototype

```
const TMap<FDMXAttributeName,int32> * FDMXEntityFixturePatchCache::GetAllRawMatrixAttributeValuesFromCell(int32 CellIndex) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869374)

Комментарий исходника

```
Returns the all raw attribute values for the specified Cell. Returns nullptr if the attribute cannot be found.
```

<a id="sym-870007"></a>

## FDMXEntityFixturePatchCache::GetAllRawMatrixAttributeValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatchCache.h, строка 81 · prototype

```
const TArray<TMap<FDMXAttributeName,int32>> * FDMXEntityFixturePatchCache::GetAllRawMatrixAttributeValues() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869375)

Комментарий исходника

```
Returns all raw matrix attribute values. Returns nullptr if the attribute cannot be accessed or if there is no data.
```

<a id="sym-870008"></a>

## FDMXEntityFixturePatchCache::GetNormalizedMatrixAttributeValueFromCell

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatchCache.h, строка 84 · prototype

```
const float * FDMXEntityFixturePatchCache::GetNormalizedMatrixAttributeValueFromCell(int32 CellIndex,const FDMXAttributeName & AttributeName) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869376)

Комментарий исходника

```
Returns the normalized attribute value for the specified Attribute Name. Returns nullptr if the attribute cannot be found.
```

<a id="sym-870009"></a>

## FDMXEntityFixturePatchCache::GetAllNormalizedMatrixAttributeValuesFromCell

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatchCache.h, строка 87 · prototype

```
const FDMXNormalizedAttributeValueMap * FDMXEntityFixturePatchCache::GetAllNormalizedMatrixAttributeValuesFromCell(int32 CellIndex) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869377)

Комментарий исходника

```
Returns the all raw attribute values for the specified Cell. Returns nullptr if the attribute cannot be found.
```

<a id="sym-870010"></a>

## FDMXEntityFixturePatchCache::GetAllNormalizedMatrixAttributeValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatchCache.h, строка 90 · prototype

```
const TArray<FDMXNormalizedAttributeValueMap> * FDMXEntityFixturePatchCache::GetAllNormalizedMatrixAttributeValues() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869378)

Комментарий исходника

```
Returns all raw matrix attribute values. Returns nullptr if the attribute cannot be accessed or if there is no data.
```

<a id="sym-870011"></a>

## FDMXEntityFixturePatchCache::GetFunctions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatchCache.h, строка 96 · function

```
const TArray<FDMXFixtureFunction> & FDMXEntityFixturePatchCache::GetFunctions() const
```

Границы Ctags · строки 96–96

```
96 Возвращает Mode.Functions
```

<a id="sym-870012"></a>

## FDMXEntityFixturePatchCache::GetCellAttributes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatchCache.h, строка 99 · function

```
const TArray<FDMXFixtureCellAttribute> & FDMXEntityFixturePatchCache::GetCellAttributes() const
```

Границы Ctags · строки 99–99

```
99 Возвращает FixtureMatrix.CellAttributes
```

<a id="sym-870013"></a>

## FDMXEntityFixturePatchCache::GetMatrixStartingChannelAbsolute

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatchCache.h, строка 102 · function

```
const int32 FDMXEntityFixturePatchCache::GetMatrixStartingChannelAbsolute() const
```

AST · строки 102–102

```
102 Возвращает DataIndex + MatrixOffset + 1
```

<a id="sym-870014"></a>

## FDMXEntityFixturePatchCache::GetMatrixNumXCells

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatchCache.h, строка 105 · function

```
int32 FDMXEntityFixturePatchCache::GetMatrixNumXCells() const
```

AST · строки 105–105

```
105 Возвращает FixtureMatrix.XCells
```

<a id="sym-870015"></a>

## FDMXEntityFixturePatchCache::GetMatrixNumYCells

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatchCache.h, строка 108 · function

```
int32 FDMXEntityFixturePatchCache::GetMatrixNumYCells() const
```

AST · строки 108–108

```
108 Возвращает FixtureMatrix.YCells
```

<a id="sym-870016"></a>

## FDMXEntityFixturePatchCache::GetCellSize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatchCache.h, строка 111 · function

```
int32 FDMXEntityFixturePatchCache::GetCellSize() const
```

AST · строки 111–111

```
111 Возвращает CellDataSize
```

<a id="sym-870017"></a>

## FDMXEntityFixturePatchCache::GetChannelSpan

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatchCache.h, строка 114 · function

```
int32 FDMXEntityFixturePatchCache::GetChannelSpan() const
```

AST · строки 114–114

```
114 Возвращает DataSize
```

<a id="sym-870018"></a>

## FDMXEntityFixturePatchCache::GetAttributeNames

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatchCache.h, строка 117 · prototype

```
TArray<FDMXAttributeName> FDMXEntityFixturePatchCache::GetAttributeNames() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869379)

Комментарий исходника

```
Returns the attributes of the mode's function, without matrix attributes
```

<a id="sym-870019"></a>

## FDMXEntityFixturePatchCache::GetCellAttributeNames

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatchCache.h, строка 120 · prototype

```
TArray<FDMXAttributeName> FDMXEntityFixturePatchCache::GetCellAttributeNames() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869380)

Комментарий исходника

```
Returns the attribute names of the fixture matrix' cell attributes, without common function attributes
```

<a id="sym-870020"></a>

## FDMXFixtureFunction::FDMXFixtureFunction

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 49 · function

```
FDMXFixtureFunction::FDMXFixtureFunction()
```

AST · строки 49–51

```
50 Инициализирует — : Attribute()
51 Пустое тело функции.
```

<a id="sym-870021"></a>

## FDMXFixtureFunction::PostSerialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 54 · prototype

```
void FDMXFixtureFunction::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0870.md#sym-869381)

Комментарий исходника

```
Implementing Serialize to convert UClass to FFieldClass
```

<a id="sym-870022"></a>

## FDMXFixtureFunction::GetNumChannels

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 57 · function

```
uint8 FDMXFixtureFunction::GetNumChannels() const
```

AST · строки 57–57

```
57 Возвращает static_cast<uint8>(DataType) + 1
```

<a id="sym-870023"></a>

## FDMXFixtureFunction::GetLastChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 60 · prototype

```
int32 FDMXFixtureFunction::GetLastChannel() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869382)

Комментарий исходника

```
Returns the last channel of the Function
```

<a id="sym-870024"></a>

## FDMXFixtureFunction::GetPhysicalDefaultValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 64 · function

```
double FDMXFixtureFunction::GetPhysicalDefaultValue() const
```

AST · строки 64–64

```
64 Возвращает PhysicalDefaultValue
```

<a id="sym-870025"></a>

## FDMXFixtureFunction::GetPhysicalUnit

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 67 · function

```
EDMXGDTFPhysicalUnit FDMXFixtureFunction::GetPhysicalUnit() const
```

AST · строки 67–67

```
67 Возвращает PhysicalUnit
```

<a id="sym-870026"></a>

## FDMXFixtureFunction::GetPhysicalFrom

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 70 · function

```
double FDMXFixtureFunction::GetPhysicalFrom() const
```

AST · строки 70–70

```
70 Возвращает PhysicalFrom
```

<a id="sym-870027"></a>

## FDMXFixtureFunction::GetPhysicalTo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 73 · function

```
double FDMXFixtureFunction::GetPhysicalTo() const
```

AST · строки 73–73

```
73 Возвращает PhysicalTo
```

<a id="sym-870028"></a>

## FDMXFixtureFunction::SetPhysicalUnit

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 76 · function

```
void FDMXFixtureFunction::SetPhysicalUnit(EDMXGDTFPhysicalUnit NewPhysicalUnit)
```

Выполняет присваивание PhysicalUnit из NewPhysicalUnit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–76

```
76 Записывает в PhysicalUnit значение NewPhysicalUnit
```

<a id="sym-870029"></a>

## FDMXFixtureFunction::SetPhysicalDefaultValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 79 · prototype

```
void FDMXFixtureFunction::SetPhysicalDefaultValue(double InPhysicalDefaultValue)
```

[Разбор связанной реализации](symbols-0870.md#sym-869383)

Комментарий исходника

```
Sets the Physical Default Value of the Function.
```

<a id="sym-870030"></a>

## FDMXFixtureFunction::SetPhysicalValueRange

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 82 · prototype

```
void FDMXFixtureFunction::SetPhysicalValueRange(double InPhysicalFrom,double InPhysicalTo)
```

[Разбор связанной реализации](symbols-0870.md#sym-869384)

Комментарий исходника

```
Sets the Physical Default Value range of the Function.
```

<a id="sym-870031"></a>

## FDMXFixtureFunction::UpdatePhysicalDefaultValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 85 · prototype

```
void FDMXFixtureFunction::UpdatePhysicalDefaultValue()
```

[Разбор связанной реализации](symbols-0870.md#sym-869385)

Комментарий исходника

```
Updated the Physica Default Value of the Function by the Default Value.
```

<a id="sym-870032"></a>

## FDMXFixtureFunction::GetPhysicalDefaultValuePropertyName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 88 · function

```
FName FDMXFixtureFunction::GetPhysicalDefaultValuePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXFixtureFunction, PhysicalDefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает GET_MEMBER_NAME_CHECKED(FDMXFixtureFunction, PhysicalDefaultValue)
```

<a id="sym-870033"></a>

## FDMXFixtureFunction::GetPhysicalUnitPropertyName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 89 · function

```
FName FDMXFixtureFunction::GetPhysicalUnitPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXFixtureFunction, PhysicalUnit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает GET_MEMBER_NAME_CHECKED(FDMXFixtureFunction, PhysicalUnit)
```

<a id="sym-870034"></a>

## FDMXFixtureFunction::GetPhysicalFromPropertyName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 90 · function

```
FName FDMXFixtureFunction::GetPhysicalFromPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXFixtureFunction, PhysicalFrom. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает GET_MEMBER_NAME_CHECKED(FDMXFixtureFunction, PhysicalFrom)
```

<a id="sym-870035"></a>

## FDMXFixtureFunction::GetPhysicalToPropertyName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 91 · function

```
FName FDMXFixtureFunction::GetPhysicalToPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXFixtureFunction, PhysicalTo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает GET_MEMBER_NAME_CHECKED(FDMXFixtureFunction, PhysicalTo)
```

<a id="sym-870036"></a>

## FDMXFixtureFunction::FDMXFixtureFunction

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 159 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FDMXFixtureFunction::FDMXFixtureFunction(const FDMXFixtureFunction &)
```

Явное объявление · строки 159–159

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-870037"></a>

## FDMXFixtureFunction::FDMXFixtureFunction

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 160 · prototype

```
FDMXFixtureFunction::FDMXFixtureFunction(FDMXFixtureFunction &&)
```

Явное объявление · строки 160–160

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-870038"></a>

## FDMXFixtureFunction::operator =

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 161 · prototype

```
FDMXFixtureFunction & FDMXFixtureFunction::operator =(const FDMXFixtureFunction &)
```

Явное объявление · строки 161–161

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-870039"></a>

## FDMXFixtureFunction::operator =

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 162 · prototype

```
FDMXFixtureFunction & FDMXFixtureFunction::operator =(FDMXFixtureFunction &&)
```

Явное объявление · строки 162–162

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-870040"></a>

## FDMXFixtureCellAttribute::FDMXFixtureCellAttribute

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 194 · function

```
FDMXFixtureCellAttribute::FDMXFixtureCellAttribute()
```

AST · строки 194–200

```
195 Инициализирует — : Attribute() , Description() , DefaultValue(0) , DataType(EDMXFixtureSignalFormat::E8Bit) , bUseLSBMode(false)
200 Пустое тело функции.
```

<a id="sym-870041"></a>

## FDMXFixtureCellAttribute::GetNumChannels

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 203 · function

```
uint8 FDMXFixtureCellAttribute::GetNumChannels() const
```

AST · строки 203–203

```
203 Возвращает static_cast<uint8>(DataType) + 1
```

<a id="sym-870042"></a>

## FDMXFixtureMatrix::FDMXFixtureMatrix

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 249 · prototype

```
FDMXFixtureMatrix::FDMXFixtureMatrix()
```

[Разбор связанной реализации](symbols-0870.md#sym-869386)

Комментарий исходника

```
Constructor
```

<a id="sym-870043"></a>

## FDMXFixtureMatrix::GetNumChannels

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 252 · prototype

```
int32 FDMXFixtureMatrix::GetNumChannels() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869387)

Комментарий исходника

```
Returns the number of channels of the Matrix
```

<a id="sym-870044"></a>

## FDMXFixtureMatrix::GetLastChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 255 · prototype

```
int32 FDMXFixtureMatrix::GetLastChannel() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869388)

Комментарий исходника

```
Returns the last channel of the Matrix
```

<a id="sym-870045"></a>

## FDMXCell::FDMXCell

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 286 · function

```
FDMXCell::FDMXCell()
```

AST · строки 286–289

```
287 Инициализирует — : CellID(0) , Coordinate(FIntPoint (-1,-1))
289 Пустое тело функции.
```

<a id="sym-870046"></a>

## FDMXFixtureMode::AddOrInsertFunction

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 324 · prototype

```
int32 FDMXFixtureMode::AddOrInsertFunction(int32 IndexOfFunction,FDMXFixtureFunction InFunction)
```

[Разбор связанной реализации](symbols-0870.md#sym-869389)

Комментарий исходника

```
DEPRECATED 5.0
```

<a id="sym-870047"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 350 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FDataTypeChangeDelegate,const UDMXEntityFixtureType *,const FDMXFixtureMode &)
```

Явное объявление · строки 350–350

```
Объявляет многоадресный делегат. Аргументы объявления — (FDataTypeChangeDelegate,const UDMXEntityFixtureType *,const FDMXFixtureMode &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-870048"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 353 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FDMXOnFixtureTypeChangedDelegate,const UDMXEntityFixtureType *)
```

Явное объявление · строки 353–353

```
Объявляет многоадресный делегат. Аргументы объявления — (FDMXOnFixtureTypeChangedDelegate,const UDMXEntityFixtureType *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-870049"></a>

## UDMXEntityFixtureType::UDMXEntityFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 366 · prototype

```
UDMXEntityFixtureType::UDMXEntityFixtureType()
```

[Разбор связанной реализации](symbols-0870.md#sym-869390)

<a id="sym-870050"></a>

## UDMXEntityFixtureType::CreateFixtureTypeInLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 370 · prototype

```
UDMXEntityFixtureType * UDMXEntityFixtureType::CreateFixtureTypeInLibrary(FDMXEntityFixtureTypeConstructionParams ConstructionParams,const FString & DesiredName=TEXT (""),bool bMarkDMXLibraryDirty=true)
```

[Разбор связанной реализации](symbols-0870.md#sym-869391)

Комментарий исходника

```
Creates a new Fixture Type in the DMX Library
```

<a id="sym-870051"></a>

## UDMXEntityFixtureType::RemoveFixtureTypeFromLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 374 · prototype

```
void UDMXEntityFixtureType::RemoveFixtureTypeFromLibrary(FDMXEntityFixtureTypeRef FixtureTypeRef)
```

[Разбор связанной реализации](symbols-0870.md#sym-869392)

Комментарий исходника

```
Removes a Fixture Type from a DMX Library
```

<a id="sym-870052"></a>

## UDMXEntityFixtureType::Serialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 377 · prototype

```
void UDMXEntityFixtureType::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0870.md#sym-869393)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-870053"></a>

## UDMXEntityFixtureType::Modify

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 379 · prototype

```
bool UDMXEntityFixtureType::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0870.md#sym-869394)

<a id="sym-870054"></a>

## UDMXEntityFixtureType::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 380 · prototype

```
void UDMXEntityFixtureType::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0870.md#sym-869395)

<a id="sym-870055"></a>

## UDMXEntityFixtureType::PostEditChangeChainProperty

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 381 · prototype

```
void UDMXEntityFixtureType::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

[Разбор связанной реализации](symbols-0870.md#sym-869396)

<a id="sym-870056"></a>

## UDMXEntityFixtureType::PostEditUndo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 382 · prototype

```
void UDMXEntityFixtureType::PostEditUndo()
```

[Разбор связанной реализации](symbols-0870.md#sym-869397)

<a id="sym-870057"></a>

## UDMXEntityFixtureType::GetCleanGDTFFileNameSynchronous

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 393 · prototype

```
FString UDMXEntityFixtureType::GetCleanGDTFFileNameSynchronous(bool bWithExtension) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869398)

Комментарий исходника

```
Acquires the GDTF file name of this Fixture Type. If bWithExtension is true, appends the .gdtf extension

Note this is a slow operation that will load the GDTF Source if required and look up the filename from asset import data.
For Fixture Types that do not stem from an imported GDTF, a filename is generated based on the Fixture Type name.
```

<a id="sym-870058"></a>

## UDMXEntityFixtureType::SetModesFromDMXImport

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 397 · prototype

```
void UDMXEntityFixtureType::SetModesFromDMXImport(UDMXImport * DMXImportAsset)
```

[Разбор связанной реализации](symbols-0870.md#sym-869399)

<a id="sym-870059"></a>

## UDMXEntityFixtureType::GetOnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 401 · prototype

```
FDMXOnFixtureTypeChangedDelegate & UDMXEntityFixtureType::GetOnFixtureTypeChanged()
```

[Разбор связанной реализации](symbols-0870.md#sym-869401)

Комментарий исходника

```
Returns a delegate that is and should be broadcast whenever a Fixture Type changed
```

<a id="sym-870060"></a>

## UDMXEntityFixtureType::AddMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 434 · prototype

```
int32 UDMXEntityFixtureType::AddMode(FString BaseModeName=FString ("Mode"))
```

[Разбор связанной реализации](symbols-0870.md#sym-869402)

Комментарий исходника

```
Adds a Mode to the Modes Array

@param(optional)						The Base Mode Name when generating a name

@return								The Index of the newly added Mode.
```

<a id="sym-870061"></a>

## UDMXEntityFixtureType::DuplicateModes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 442 · prototype

```
void UDMXEntityFixtureType::DuplicateModes(TArray<int32> InModeIndicesToDuplicate,TArray<int32> & OutNewModeIndices)
```

[Разбор связанной реализации](symbols-0870.md#sym-869403)

Комментарий исходника

```
Duplicates the Modes at specified Indices 

@param InModeIndices					The indicies of the Modes to duplicate
@param OutNewModeIndices				The indices of the newly created Modes.
```

<a id="sym-870062"></a>

## UDMXEntityFixtureType::RemoveModes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 445 · prototype

```
void UDMXEntityFixtureType::RemoveModes(const TArray<int32> & ModeIndicesToDelete)
```

[Разбор связанной реализации](symbols-0870.md#sym-869404)

Комментарий исходника

```
Deletes the Modes at specified Indices
```

<a id="sym-870063"></a>

## UDMXEntityFixtureType::SetModeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 453 · prototype

```
void UDMXEntityFixtureType::SetModeName(int32 InModeIndex,const FString & InDesiredModeName,FString & OutUniqueModeName)
```

[Разбор связанной реализации](symbols-0870.md#sym-869405)

Комментарий исходника

```
Sets a Mode Name for specified Mode 

@param InModeIndex					The index of the Mode in the Modes array
@param InDesiredModeName				The desired Name that should be set
@param OutUniqueModeName				The unique Name that was set
```

<a id="sym-870064"></a>

## UDMXEntityFixtureType::SetFixtureMatrixEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 460 · prototype

```
void UDMXEntityFixtureType::SetFixtureMatrixEnabled(int32 ModeIndex,bool bEnableMatrix)
```

[Разбор связанной реализации](symbols-0870.md#sym-869407)

Комментарий исходника

```
Enables or disables the Matrix, reorders Function channels accordingly

@param ModeIndex						The index of the Mode for which the Matrix should be enabled or disabled.
@param bEnableMatrix					Whether to enable or disable the Matrix
```

<a id="sym-870065"></a>

## UDMXEntityFixtureType::UpdateChannelSpan

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 467 · prototype

```
void UDMXEntityFixtureType::UpdateChannelSpan(int32 ModeIndex)
```

[Разбор связанной реализации](symbols-0870.md#sym-869408)

Комментарий исходника

```
Updates the channel span of the Mode.

@param ModeIndex						The Index of the Mode for which the Channel Span should be updated.
```

<a id="sym-870066"></a>

## UDMXEntityFixtureType::AlignFunctionChannels

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 470 · prototype

```
void UDMXEntityFixtureType::AlignFunctionChannels(int32 InModeIndex)
```

[Разбор связанной реализации](symbols-0870.md#sym-869409)

Комментарий исходника

```
Aligns alls channels of the functions in the Mode to be consecutive
```

<a id="sym-870067"></a>

## UDMXEntityFixtureType::AddFunction

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 480 · prototype

```
int32 UDMXEntityFixtureType::AddFunction(int32 InModeIndex)
```

[Разбор связанной реализации](symbols-0870.md#sym-869410)

Комментарий исходника

```
Adds a new Function to the Mode's Functions array

@param InModeIndex					The index of the Mode, that will have the Function added to its Functions array.
@return								The Index of the newly added Function.
```

<a id="sym-870068"></a>

## UDMXEntityFixtureType::InsertFunction

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 490 · prototype

```
int32 UDMXEntityFixtureType::InsertFunction(int32 InModeIndex,int32 InInsertAtIndex,FDMXFixtureFunction & InOutNewFunction)
```

[Разбор связанной реализации](symbols-0870.md#sym-869412)

Комментарий исходника

```
Inserts a Function to the Mode's Function Array

@param InModeIndex					The index of the Mode, that will have the Function added to its Functions array.
@param InInsertAtIndex				If a valid Index, the Function will be inserted at this Index, and subsequent Function's Channels will be reodered after it.
@param InOutNewFunction				The function that will be inserted.
@return								The Index of the newly added Function.
```

<a id="sym-870069"></a>

## UDMXEntityFixtureType::DuplicateFunctions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 499 · prototype

```
void UDMXEntityFixtureType::DuplicateFunctions(int32 InModeIndex,const TArray<int32> & InFunctionIndicesToDuplicate,TArray<int32> & OutNewFunctionIndices)
```

[Разбор связанной реализации](symbols-0870.md#sym-869414)

Комментарий исходника

```
Adds a Function to the Mode's Function Array

@param InModeIndex					The index of the Mode in which the Functions to duplicate reside.
@param InFunctionIndicesToDuplicate	The indices of the Functions to duplicate.
@param OutNewFunctionIndices			The Function indices where the newly added Functions reside
```

<a id="sym-870070"></a>

## UDMXEntityFixtureType::RemoveFunctions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 507 · prototype

```
void UDMXEntityFixtureType::RemoveFunctions(int32 ModeIndex,TArray<int32> FunctionIndicesToDelete)
```

[Разбор связанной реализации](symbols-0870.md#sym-869415)

Комментарий исходника

```
Removes Functions from the Mode's Function Array

@param InModeIndex					The index of the Mode in which the Functions to remove reside
@param FunctionIndicesToDelete		The indices of the Functions to remove.
```

<a id="sym-870071"></a>

## UDMXEntityFixtureType::ReorderFunction

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 516 · prototype

```
void UDMXEntityFixtureType::ReorderFunction(int32 ModeIndex,int32 FunctionToReorderIndex,int32 InsertAtIndex)
```

[Разбор связанной реализации](symbols-0870.md#sym-869417)

Комментарий исходника

```
Reorders a function to reside at the Insert At Index, subsequently reorders other affected Functions

@param ModeIndex						The Index of the Mode in which the Functions reside
@param FunctionIndex					The Index of the Function that is reorderd
@param InsertAtIndex					The Index of the Function where the function is inserted.
```

<a id="sym-870072"></a>

## UDMXEntityFixtureType::SetFunctionName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 525 · prototype

```
void UDMXEntityFixtureType::SetFunctionName(int32 InModeIndex,int32 InFunctionIndex,const FString & InDesiredFunctionName,FString & OutUniqueFunctionName)
```

[Разбор связанной реализации](symbols-0870.md#sym-869418)

Комментарий исходника

```
Sets a Mode Name for specified Mode

@param InModeIndex					The index of the Mode in the Modes array
@param InFunctionIndex				The index of the Function in the Mode's Function array
@param DesiredFunctionName			The desired Name that should be set
@param OutUniqueFunctionName			The unique Name that was set
```

<a id="sym-870073"></a>

## UDMXEntityFixtureType::SetFunctionStartingChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 534 · prototype

```
void UDMXEntityFixtureType::SetFunctionStartingChannel(int32 InModeIndex,int32 InFunctionIndex,int32 InDesiredStartingChannel,int32 & OutStartingChannel)
```

[Разбор связанной реализации](symbols-0870.md#sym-869420)

Комментарий исходника

```
Sets a Starting Channel for the Function, aligns it to other functions

@param InModeIndex					The index of the Mode in the Modes array
@param InFunctionIndex				The index of the Function in the Mode's Function array
@param InDesiredStartingChannel		The desired Starting Channel that should be set
@param OutStartingChannel			The resulting Starting Channel that was set
```

<a id="sym-870074"></a>

## UDMXEntityFixtureType::ClampFunctionDefautValueByDataType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 543 · prototype

```
void UDMXEntityFixtureType::ClampFunctionDefautValueByDataType(int32 ModeIndex,int32 FunctionIndex)
```

[Разбор связанной реализации](symbols-0870.md#sym-869423)

Комментарий исходника

```
Clamps the Default Value of the Function by its Data Type

@param ModeIndex						The Index of the Mode in which the Functions reside
@param FunctionIndex					The Index of the Function for which the Default Value is clamped
```

<a id="sym-870075"></a>

## UDMXEntityFixtureType::AddCellAttribute

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 548 · prototype

```
void UDMXEntityFixtureType::AddCellAttribute(int32 ModeIndex)
```

[Разбор связанной реализации](symbols-0870.md#sym-869424)

Комментарий исходника

```
Adds a new cell attribute to the Mode
```

<a id="sym-870076"></a>

## UDMXEntityFixtureType::RemoveCellAttribute

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 551 · prototype

```
void UDMXEntityFixtureType::RemoveCellAttribute(int32 ModeIndex,int32 CellAttributeIndex)
```

[Разбор связанной реализации](symbols-0870.md#sym-869425)

Комментарий исходника

```
Removes a cell attribute from the Mode
```

<a id="sym-870077"></a>

## UDMXEntityFixtureType::ReorderMatrix

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 560 · prototype

```
void UDMXEntityFixtureType::ReorderMatrix(int32 ModeIndex,int32 InsertAtFunctionIndex)
```

[Разбор связанной реализации](symbols-0870.md#sym-869426)

Комментарий исходника

```
Reorders the Fixture Matrix to reside after a function, subsequently reorders other affected Functions

@param FixtureType					The Fixture Type in which the Functions reside
@param ModeIndex						The Index of the Mode in which the Functions reside
@param InsertAfterFunctionIndex		The Index of the Function after which the Matrix is inserted. If an invalid index is specified, the Matrix will added after the last Function Channel.
```

<a id="sym-870078"></a>

## UDMXEntityFixtureType::UpdateYCellsFromXCells

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 567 · prototype

```
void UDMXEntityFixtureType::UpdateYCellsFromXCells(int32 ModeIndex)
```

[Разбор связанной реализации](symbols-0870.md#sym-869427)

Комментарий исходника

```
Updates the channel span of the Mode.

@param ModeIndex						The Index of the Mode for which the YCells should be updated
```

<a id="sym-870079"></a>

## UDMXEntityFixtureType::UpdateXCellsFromYCells

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 574 · prototype

```
void UDMXEntityFixtureType::UpdateXCellsFromYCells(int32 ModeIndex)
```

[Разбор связанной реализации](symbols-0870.md#sym-869428)

Комментарий исходника

```
Updates the channel span of the Mode.

@param ModeIndex						The Index of the Mode for which the XCells should be updated
```

<a id="sym-870080"></a>

## UDMXEntityFixtureType::FunctionValueToBytes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 580 · prototype

```
void UDMXEntityFixtureType::FunctionValueToBytes(const FDMXFixtureFunction & InFunction,uint32 InValue,uint8 * OutBytes)
```

[Разбор связанной реализации](symbols-0870.md#sym-869429)

Комментарий исходника

```
~ Conversions to/from Bytes, Int and Normalized Float values.
```

<a id="sym-870081"></a>

## UDMXEntityFixtureType::IntToBytes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 581 · prototype

```
void UDMXEntityFixtureType::IntToBytes(EDMXFixtureSignalFormat InSignalFormat,bool bUseLSB,uint32 InValue,uint8 * OutBytes)
```

[Разбор связанной реализации](symbols-0870.md#sym-869430)

<a id="sym-870082"></a>

## UDMXEntityFixtureType::BytesToFunctionValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 583 · prototype

```
uint32 UDMXEntityFixtureType::BytesToFunctionValue(const FDMXFixtureFunction & InFunction,const uint8 * InBytes)
```

[Разбор связанной реализации](symbols-0870.md#sym-869431)

<a id="sym-870083"></a>

## UDMXEntityFixtureType::BytesToInt

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 584 · prototype

```
uint32 UDMXEntityFixtureType::BytesToInt(EDMXFixtureSignalFormat InSignalFormat,bool bUseLSB,const uint8 * InBytes)
```

[Разбор связанной реализации](symbols-0870.md#sym-869432)

<a id="sym-870084"></a>

## UDMXEntityFixtureType::FunctionNormalizedValueToBytes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 586 · prototype

```
void UDMXEntityFixtureType::FunctionNormalizedValueToBytes(const FDMXFixtureFunction & InFunction,float InValue,uint8 * OutBytes)
```

[Разбор связанной реализации](symbols-0870.md#sym-869433)

<a id="sym-870085"></a>

## UDMXEntityFixtureType::NormalizedValueToBytes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 587 · prototype

```
void UDMXEntityFixtureType::NormalizedValueToBytes(EDMXFixtureSignalFormat InSignalFormat,bool bUseLSB,float InValue,uint8 * OutBytes)
```

[Разбор связанной реализации](symbols-0870.md#sym-869434)

<a id="sym-870086"></a>

## UDMXEntityFixtureType::BytesToFunctionNormalizedValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 589 · prototype

```
float UDMXEntityFixtureType::BytesToFunctionNormalizedValue(const FDMXFixtureFunction & InFunction,const uint8 * InBytes)
```

[Разбор связанной реализации](symbols-0870.md#sym-869435)

<a id="sym-870087"></a>

## UDMXEntityFixtureType::BytesToNormalizedValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixtureType.h, строка 590 · prototype

```
float UDMXEntityFixtureType::BytesToNormalizedValue(EDMXFixtureSignalFormat InSignalFormat,bool bUseLSB,const uint8 * InBytes)
```

[Разбор связанной реализации](symbols-0870.md#sym-869436)

<a id="sym-870088"></a>

## FDMXEntityReference::FDMXEntityReference

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityReference.h, строка 40 · prototype

```
FDMXEntityReference::FDMXEntityReference()
```

[Разбор связанной реализации](symbols-0870.md#sym-869437)

Комментарий исходника

```
Construct with invalid values by default
```

<a id="sym-870089"></a>

## FDMXEntityReference::FDMXEntityReference

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityReference.h, строка 43 · prototype

```
FDMXEntityReference::FDMXEntityReference(UDMXEntity * InEntity)
```

[Разбор связанной реализации](symbols-0870.md#sym-869438)

Комментарий исходника

```
Construct as a reference to an existing Entity and its type as EntityType
```

<a id="sym-870090"></a>

## FDMXEntityReference::SetEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityReference.h, строка 46 · prototype

```
void FDMXEntityReference::SetEntity(UDMXEntity * NewEntity)
```

[Разбор связанной реализации](symbols-0870.md#sym-869439)

Комментарий исходника

```
Set the Entity and DMX Library this struct represents
```

<a id="sym-870091"></a>

## FDMXEntityReference::GetEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityReference.h, строка 49 · prototype

```
UDMXEntity * FDMXEntityReference::GetEntity() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869440)

Комментарий исходника

```
Get the Entity referenced by this struct or nullptr if none was set.
```

<a id="sym-870092"></a>

## FDMXEntityReference::GetEntityType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityReference.h, строка 52 · prototype

```
TSubclassOf<UDMXEntity> FDMXEntityReference::GetEntityType() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869441)

Комментарий исходника

```
Get the type of entity this reference points to
```

<a id="sym-870093"></a>

## FDMXEntityReference::operator ==

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityReference.h, строка 56 · prototype

```
bool FDMXEntityReference::operator ==(const FDMXEntityReference & Other) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869442)

Комментарий исходника

```
Comparison operators
```

<a id="sym-870094"></a>

## FDMXEntityReference::operator !=

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityReference.h, строка 57 · prototype

```
bool FDMXEntityReference::operator !=(const FDMXEntityReference & Other) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869443)

<a id="sym-870095"></a>

## GetTypeHash

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityReference.h, строка 60 · function

```
uint32 GetTypeHash(const FDMXEntityReference & EntityRef)
```

AST · строки 60–74

```
63 Объявляет — const uint64* EntityId64 = reinterpret_cast<const uint64*>(&EntityRef.EntityId);
66 Объявляет — uint64 ToHash[] = { reinterpret_cast<uintptr_t>(ToRawPtr(EntityRef.DMXLibrary)), static_cast<uint64>(EntityId64[0]), static_cast<uint64>(EntityId64[1]) };
73 Возвращает CityHash64(reinterpret_cast<char*>(&ToHash), sizeof(ToHash))
```

<a id="sym-870096"></a>

## FDMXEntityControllerRef::FDMXEntityControllerRef

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityReference.h, строка 101 · prototype

```
FDMXEntityControllerRef::FDMXEntityControllerRef()
```

[Разбор связанной реализации](symbols-0870.md#sym-869444)

<a id="sym-870097"></a>

## FDMXEntityControllerRef::FDMXEntityControllerRef

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityReference.h, строка 102 · prototype

```
FDMXEntityControllerRef::FDMXEntityControllerRef(UDMXEntityController * InController)
```

[Разбор связанной реализации](symbols-0870.md#sym-869445)

<a id="sym-870098"></a>

## FDMXEntityControllerRef::GetController

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityReference.h, строка 105 · prototype

```
UDMXEntityController * FDMXEntityControllerRef::GetController() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869446)

Комментарий исходника

```
Specialized GetEntity() to return it already cast
```

<a id="sym-870099"></a>

## FDMXEntityFixtureTypeRef::FDMXEntityFixtureTypeRef

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityReference.h, строка 119 · prototype

```
FDMXEntityFixtureTypeRef::FDMXEntityFixtureTypeRef()
```

Вхождение вызова · строки 119–119

```
119 В теле другой функции вызывается FDMXEntityFixtureTypeRef(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-870100"></a>

## FDMXEntityFixtureTypeRef::FDMXEntityFixtureTypeRef

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityReference.h, строка 120 · prototype

```
FDMXEntityFixtureTypeRef::FDMXEntityFixtureTypeRef(UDMXEntityFixtureType * InFixtureType)
```

[Разбор связанной реализации](symbols-0870.md#sym-869448)

<a id="sym-870101"></a>

## FDMXEntityFixtureTypeRef::GetFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityReference.h, строка 123 · prototype

```
UDMXEntityFixtureType * FDMXEntityFixtureTypeRef::GetFixtureType() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869449)

Комментарий исходника

```
Specialized GetEntity() to return it already cast
```

<a id="sym-870102"></a>

## FDMXEntityFixturePatchRef::FDMXEntityFixturePatchRef

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityReference.h, строка 137 · prototype

```
FDMXEntityFixturePatchRef::FDMXEntityFixturePatchRef()
```

[Разбор связанной реализации](symbols-0870.md#sym-869450)

<a id="sym-870103"></a>

## FDMXEntityFixturePatchRef::FDMXEntityFixturePatchRef

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityReference.h, строка 138 · prototype

```
FDMXEntityFixturePatchRef::FDMXEntityFixturePatchRef(UDMXEntityFixturePatch * InFixturePatch)
```

[Разбор связанной реализации](symbols-0870.md#sym-869451)

<a id="sym-870104"></a>

## FDMXEntityFixturePatchRef::GetFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityReference.h, строка 141 · prototype

```
UDMXEntityFixturePatch * FDMXEntityFixturePatchRef::GetFixturePatch() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869452)

Комментарий исходника

```
Specialized GetEntity() to return it already cast
```

<a id="sym-870105"></a>

## UDMXEntityReferenceConversions::Conv_ControllerRefToObj

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityReference.h, строка 154 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UDMXEntityController * UDMXEntityReferenceConversions::Conv_ControllerRefToObj(const FDMXEntityControllerRef & InControllerRef)
```

[Разбор связанной реализации](symbols-0870.md#sym-869453)

<a id="sym-870106"></a>

## UDMXEntityReferenceConversions::Conv_FixtureTypeRefToObj

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityReference.h, строка 158 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UDMXEntityFixtureType * UDMXEntityReferenceConversions::Conv_FixtureTypeRefToObj(const FDMXEntityFixtureTypeRef & InFixtureTypeRef)
```

[Разбор связанной реализации](symbols-0870.md#sym-869454)

<a id="sym-870107"></a>

## UDMXEntityReferenceConversions::Conv_FixturePatchRefToObj

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityReference.h, строка 161 · prototype

```
UDMXEntityFixturePatch * UDMXEntityReferenceConversions::Conv_FixturePatchRefToObj(const FDMXEntityFixturePatchRef & InFixturePatchRef)
```

[Разбор связанной реализации](symbols-0870.md#sym-869455)

<a id="sym-870108"></a>

## UDMXEntityReferenceConversions::Conv_ControllerObjToRef

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityReference.h, строка 165 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FDMXEntityControllerRef UDMXEntityReferenceConversions::Conv_ControllerObjToRef(UDMXEntityController * InController)
```

[Разбор связанной реализации](symbols-0870.md#sym-869456)

<a id="sym-870109"></a>

## UDMXEntityReferenceConversions::Conv_FixtureTypeObjToRef

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityReference.h, строка 169 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FDMXEntityFixtureTypeRef UDMXEntityReferenceConversions::Conv_FixtureTypeObjToRef(UDMXEntityFixtureType * InFixtureType)
```

[Разбор связанной реализации](symbols-0870.md#sym-869457)

<a id="sym-870110"></a>

## UDMXEntityReferenceConversions::Conv_FixturePatchObjToRef

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityReference.h, строка 172 · prototype

```
FDMXEntityFixturePatchRef UDMXEntityReferenceConversions::Conv_FixturePatchObjToRef(UDMXEntityFixturePatch * InFixturePatch)
```

[Разбор связанной реализации](symbols-0870.md#sym-869458)

<a id="sym-870111"></a>

## UDMXGDTFAssetImportData::GetFilePathAndName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXGDTFAssetImportData.h, строка 23 · function

```
const FString & UDMXGDTFAssetImportData::GetFilePathAndName() const
```

Границы Ctags · строки 23–23

```
23 Возвращает FilePathAndName
```

<a id="sym-870112"></a>

## UDMXGDTFAssetImportData::SetSourceFile

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXGDTFAssetImportData.h, строка 27 · prototype

```
void UDMXGDTFAssetImportData::SetSourceFile(const FString & InFilePathAndName)
```

[Разбор связанной реализации](symbols-0870.md#sym-869459)

Комментарий исходника

```
Creates new asset GDTF Asset Import Data from the File. Returns the GDTF Asset Import Data or nullptr if not a valid GDTF File
```

<a id="sym-870113"></a>

## UDMXGDTFAssetImportData::GetRawSourceData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXGDTFAssetImportData.h, строка 31 · function

```
const TArray64<uint8> & UDMXGDTFAssetImportData::GetRawSourceData() const
```

Границы Ctags · строки 31–31

```
31 Возвращает RawSourceData.ByteArray
```

<a id="sym-870114"></a>

## UDMXGDTFAssetImportData::PostLoad

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXGDTFAssetImportData.h, строка 35 · prototype

```
void UDMXGDTFAssetImportData::PostLoad()
```

[Разбор связанной реализации](symbols-0870.md#sym-869460)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-870115"></a>

## UE::DMX::DMXImport::Private::GetEnumValueFromString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXImport.h, строка 13 · function

```
EnumType UE::DMX::DMXImport::Private::GetEnumValueFromString(const FString & String)
```

AST · строки 13–16

```
15 Возвращает static_cast<EnumType>(StaticEnum<EnumType>()->GetValueByName(FName(*String)))
```

<a id="sym-870116"></a>

## UE::DMX::DMXImport::Private::ParseColorCIE

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXImport.h, строка 19 · prototype

```
FDMXColorCIE UE::DMX::DMXImport::Private::ParseColorCIE(const FString & InColor)
```

Реализация для этой записи пока не установлена.

<a id="sym-870117"></a>

## UE::DMX::DMXImport::Private::ParseMatrix

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXImport.h, строка 22 · prototype

```
FMatrix UE::DMX::DMXImport::Private::ParseMatrix(FString && InMatrixStr)
```

Реализация для этой записи пока не установлена.

<a id="sym-870118"></a>

## FDMXColorCIE::FDMXColorCIE

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXImport.h, строка 30 · function

```
FDMXColorCIE::FDMXColorCIE()
```

AST · строки 30–34

```
31 Инициализирует — : X(0.f) , Y(0.f) , YY(0)
34 Пустое тело функции.
```

<a id="sym-870119"></a>

## UDMXImport::CreateNewObject

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXImport.h, строка 116 · function

```
TType * UDMXImport::CreateNewObject()
```

AST · строки 116–120

```
118 Объявляет — FName NewName = MakeUniqueObjectName(this, TType::StaticClass());
119 Возвращает NewObject<TType>(this, TType::StaticClass(), NewName, RF_Public)
```

<a id="sym-870120"></a>

## UDMXImportGDTF::UDMXImportGDTF

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXImportGDTF.h, строка 28 · prototype

```
UDMXImportGDTF::UDMXImportGDTF()
```

[Разбор связанной реализации](symbols-0870.md#sym-869463)

Комментарий исходника

```
Constructor
```

<a id="sym-870121"></a>

## UDMXImportGDTF::PostLoad

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXImportGDTF.h, строка 31 · prototype

```
void UDMXImportGDTF::PostLoad()
```

[Разбор связанной реализации](symbols-0870.md#sym-869464)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-870122"></a>

## UDMXImportGDTF::LoadGDTF

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXImportGDTF.h, строка 35 · prototype

```
UDMXGDTF * UDMXImportGDTF::LoadGDTF() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869465)

Комментарий исходника

```
Loads the GDTF stored in this object
```

<a id="sym-870123"></a>

## UDMXImportGDTF::GetDMXModes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXImportGDTF.h, строка 41 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS class UDMXImportGDTFDMXModes * UDMXImportGDTF::GetDMXModes() const
```

AST · строки 41–41

```
41 Возвращает Cast<UDMXImportGDTFDMXModes>(DMXModes_DEPRECATED)
```

<a id="sym-870124"></a>

## UDMXImportGDTF::GetGDTFAssetImportData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXImportGDTF.h, строка 51 · function

```
UDMXGDTFAssetImportData * UDMXImportGDTF::GetGDTFAssetImportData() const
```

AST · строки 51–51

```
51 Возвращает GDTFAssetImportData
```

<a id="sym-870125"></a>

## UDMXImportGDTF::GetActorClass

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXImportGDTF.h, строка 55 · function

```
const TSoftClassPtr<AActor> & UDMXImportGDTF::GetActorClass() const
```

Границы Ctags · строки 55–55

```
55 Возвращает ActorClass
```

<a id="sym-870126"></a>

## FDMXImportGDTFGeometryBase::FDMXImportGDTFGeometryBase

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXImportGDTF.h, строка 431 · function

```
FDMXImportGDTFGeometryBase::FDMXImportGDTFGeometryBase()
```

AST · строки 431–432

```
432 Пустое тело функции.
```

<a id="sym-870127"></a>

## FDMXImportGDTFDMXValue::FDMXImportGDTFDMXValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXImportGDTF.h, строка 680 · function

```
FDMXImportGDTFDMXValue::FDMXImportGDTFDMXValue()
```

AST · строки 680–684

```
681 Инициализирует — : Value(0) , ValueSize(1)
683 Пустое тело функции.
```

<a id="sym-870128"></a>

## FDMXImportGDTFDMXValue::FDMXImportGDTFDMXValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXImportGDTF.h, строка 686 · prototype

```
FDMXImportGDTFDMXValue::FDMXImportGDTFDMXValue(const FString & InDMXValueStr)
```

[Разбор связанной реализации](symbols-0870.md#sym-869470)

<a id="sym-870129"></a>

## FDMXImportGDTFDMXChannel::ParseOffset

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXImportGDTF.h, строка 814 · prototype

```
bool FDMXImportGDTFDMXChannel::ParseOffset(const FString & InOffsetStr)
```

[Разбор связанной реализации](symbols-0870.md#sym-869471)

Комментарий исходника

```
Parses the offset of the channel. Returns false if no valid offset is specified
```

<a id="sym-870130"></a>

## UDMXImportGDTFAttributeDefinitions::FindFeature

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXImportGDTF.h, строка 936 · prototype

```
bool UDMXImportGDTFAttributeDefinitions::FindFeature(const FString & InQuery,FDMXImportGDTFFeature & OutFeature) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869466)

<a id="sym-870131"></a>

## UDMXImportGDTFAttributeDefinitions::FindAtributeByName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXImportGDTF.h, строка 938 · prototype

```
bool UDMXImportGDTFAttributeDefinitions::FindAtributeByName(const FName & InName,FDMXImportGDTFAttribute & OutAttribute) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869467)

<a id="sym-870132"></a>

## UDMXImportGDTFWheels::FindWeelByName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXImportGDTF.h, строка 962 · prototype

```
bool UDMXImportGDTFWheels::FindWeelByName(const FName & InName,FDMXImportGDTFWheel & OutWheel) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869468)

<a id="sym-870133"></a>

## UDMXImportGDTFPhysicalDescriptions::FindEmitterByName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXImportGDTF.h, строка 980 · prototype

```
bool UDMXImportGDTFPhysicalDescriptions::FindEmitterByName(const FName & InName,FDMXImportGDTFEmitter & OutEmitter) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869469)

<a id="sym-870134"></a>

## UDMXImportGDTFDMXModes::GetDMXChannelFunctions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXImportGDTF.h, строка 1041 · prototype

```
TArray<FDMXImportGDTFChannelFunction> UDMXImportGDTFDMXModes::GetDMXChannelFunctions(const FDMXImportGDTFDMXMode & InMode)
```

[Разбор связанной реализации](symbols-0870.md#sym-869472)

<a id="sym-870135"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 39 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FDMXOnEntityArrayChangedDelegate,class UDMXLibrary *,TArray<UDMXEntity * >)
```

Явное объявление · строки 39–39

```
Объявляет многоадресный делегат. Аргументы объявления — (FDMXOnEntityArrayChangedDelegate,class UDMXLibrary *,TArray<UDMXEntity * >). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-870136"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 42 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnEntitiesUpdated_DEPRECATED,class UDMXLibrary *)
```

Явное объявление · строки 42–42

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEntitiesUpdated_DEPRECATED,class UDMXLibrary *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-870137"></a>

## UDMXLibrary::UDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 60 · prototype

```
UDMXLibrary::UDMXLibrary()
```

[Разбор связанной реализации](symbols-0870.md#sym-869473)

Комментарий исходника

```
Constructor
```

<a id="sym-870138"></a>

## UDMXLibrary::PostInitProperties

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 64 · prototype

```
void UDMXLibrary::PostInitProperties()
```

[Разбор связанной реализации](symbols-0870.md#sym-869474)

Комментарий исходника

```
~Begin UObject Interface
```

<a id="sym-870139"></a>

## UDMXLibrary::Serialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 65 · prototype

```
void UDMXLibrary::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0870.md#sym-869475)

<a id="sym-870140"></a>

## UDMXLibrary::PostLoad

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 66 · prototype

```
void UDMXLibrary::PostLoad()
```

[Разбор связанной реализации](symbols-0870.md#sym-869476)

<a id="sym-870141"></a>

## UDMXLibrary::PostDuplicate

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 67 · prototype

```
void UDMXLibrary::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0870.md#sym-869478)

<a id="sym-870142"></a>

## UDMXLibrary::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 70 · prototype

```
void UDMXLibrary::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0870.md#sym-869479)

<a id="sym-870143"></a>

## UDMXLibrary::RegisterEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 75 · prototype

```
void UDMXLibrary::RegisterEntity(UDMXEntity * Entity)
```

[Разбор связанной реализации](symbols-0870.md#sym-869481)

Комментарий исходника

```
Registers an Entity with this Library
```

<a id="sym-870144"></a>

## UDMXLibrary::UnregisterEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 78 · prototype

```
void UDMXLibrary::UnregisterEntity(UDMXEntity * Entity)
```

[Разбор связанной реализации](symbols-0870.md#sym-869482)

Комментарий исходника

```
Unregisters an Entity from this Library
```

<a id="sym-870145"></a>

## UDMXLibrary::GetOrCreateEntityObject

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 82 · prototype

```
UDMXEntity * UDMXLibrary::GetOrCreateEntityObject(const FString & InName,TSubclassOf<UDMXEntity> DMXEntityClass)
```

[Разбор связанной реализации](symbols-0870.md#sym-869483)

<a id="sym-870146"></a>

## UDMXLibrary::FindEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 88 · prototype

```
UDMXEntity * UDMXLibrary::FindEntity(const FString & InSearchName) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869484)

Комментарий исходника

```
Returns an Entity named InSearchName. If none exists, return nullptr
This is not very reliable since Entities of different types can have the same name.
```

<a id="sym-870147"></a>

## UDMXLibrary::FindEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 94 · prototype

```
UDMXEntity * UDMXLibrary::FindEntity(const FGuid & Id)
```

[Разбор связанной реализации](symbols-0870.md#sym-869486)

Комментарий исходника

```
Returns an Entity with the passed in ID.
The most reliable method since Entities ID are always unique.
```

<a id="sym-870148"></a>

## UDMXLibrary::FindEntityIndex

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 100 · prototype

```
int32 UDMXLibrary::FindEntityIndex(UDMXEntity * InEntity) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869487)

Комментарий исходника

```
The finds the index of an existing entity.
@return The index of the entity or INDEX_NONE if not found or the Entity doesn't belong to this Library.
```

<a id="sym-870149"></a>

## UDMXLibrary::AddEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 104 · prototype

```
void UDMXLibrary::AddEntity(UDMXEntity * InEntity)
```

[Разбор связанной реализации](symbols-0870.md#sym-869488)

Комментарий исходника

```
Adds an Entity to the library
```

<a id="sym-870150"></a>

## UDMXLibrary::SetEntityIndex

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 107 · prototype

```
void UDMXLibrary::SetEntityIndex(UDMXEntity * InEntity,const int32 NewIndex)
```

[Разбор связанной реализации](symbols-0870.md#sym-869489)

Комментарий исходника

```
Move an Entity to a specific index in the Entities Array.
```

<a id="sym-870151"></a>

## UDMXLibrary::RemoveEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 111 · prototype

```
void UDMXLibrary::RemoveEntity(const FString & EntityName)
```

[Разбор связанной реализации](symbols-0870.md#sym-869490)

Комментарий исходника

```
Removes an Entity from this DMX Library searching it by name.
```

<a id="sym-870152"></a>

## UDMXLibrary::RemoveEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 115 · prototype

```
void UDMXLibrary::RemoveEntity(UDMXEntity * InEntity)
```

[Разбор связанной реализации](symbols-0870.md#sym-869492)

Комментарий исходника

```
Removes an Entity from this DMX Library.
```

<a id="sym-870153"></a>

## UDMXLibrary::RemoveAllEntities

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 119 · prototype

```
void UDMXLibrary::RemoveAllEntities()
```

[Разбор связанной реализации](symbols-0870.md#sym-869493)

Комментарий исходника

```
Empties this DMX Library array of Entities
```

<a id="sym-870154"></a>

## UDMXLibrary::GetEntities

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 122 · prototype

```
const TArray<UDMXEntity * > & UDMXLibrary::GetEntities() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869494)

Комментарий исходника

```
Returns all Entities in this DMX Library
```

<a id="sym-870155"></a>

## UDMXLibrary::GetEntitiesOfType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 125 · prototype

```
TArray<UDMXEntity * > UDMXLibrary::GetEntitiesOfType(TSubclassOf<UDMXEntity> InEntityClass) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869495)

Комментарий исходника

```
Get an array with entities from the specified UClass, but not typecast.
```

<a id="sym-870156"></a>

## UDMXLibrary::GetEntitiesTypeCast

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 129 · function

```
TArray<EntityType * > UDMXLibrary::GetEntitiesTypeCast() const
```

AST · строки 129–140

```
131 Объявляет — TArray<EntityType*> TypeCastEntities;
132 Перебор — for (UDMXEntity* Entity : Entities)
134   Если (EntityType* EntityCast = Cast<EntityType>(Entity))
136     Вызывает TypeCastEntities.Add(EntityCast)
139 Возвращает TypeCastEntities
```

<a id="sym-870157"></a>

## UDMXLibrary::ForEachEntityOfType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 147 · function

```
void UDMXLibrary::ForEachEntityOfType(TFunction<void (EntityType *)> Predicate) const
```

AST · строки 147–156

```
149 Перебор — for (UDMXEntity* Entity : Entities)
151   Если (EntityType* EntityCast = Cast<EntityType>(Entity))
153     Вызывает Predicate(EntityCast)
```

<a id="sym-870158"></a>

## UDMXLibrary::ForEachEntityOfTypeWithBreak

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 163 · function

```
void UDMXLibrary::ForEachEntityOfTypeWithBreak(TFunction<bool (EntityType *)> Predicate) const
```

AST · строки 163–175

```
165 Перебор — for (UDMXEntity* Entity : Entities)
167   Если (EntityType* EntityCast = Cast<EntityType>(Entity))
169     Если (!Predicate(EntityCast))
171       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-870159"></a>

## UDMXLibrary::ForEachEntityOfType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 182 · prototype

```
void UDMXLibrary::ForEachEntityOfType(TSubclassOf<UDMXEntity> InEntityClass,TFunction<void (UDMXEntity *)> Predicate) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869498)

Комментарий исходника

```
Calls Predicate on all Entities of the passed in type.
This is the version without break.
Casting is left to the caller.
```

<a id="sym-870160"></a>

## UDMXLibrary::ForEachEntityOfTypeWithBreak

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 189 · prototype

```
void UDMXLibrary::ForEachEntityOfTypeWithBreak(TSubclassOf<UDMXEntity> InEntityClass,TFunction<bool (UDMXEntity *)> Predicate) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869497)

Комментарий исходника

```
Calls Predicate on all Entities of the passed in type.
Return false from the predicate to break the iteration loop or true to keep iterating.
Casting is left to the caller.
```

<a id="sym-870161"></a>

## UDMXLibrary::GetOnEntitiesAdded

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 192 · prototype

```
FDMXOnEntityArrayChangedDelegate & UDMXLibrary::GetOnEntitiesAdded()
```

[Разбор связанной реализации](symbols-0870.md#sym-869499)

Комментарий исходника

```
Returns a delegate that is broadcast when entities were added to the library
```

<a id="sym-870162"></a>

## UDMXLibrary::GetOnEntitiesRemoved

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 195 · prototype

```
FDMXOnEntityArrayChangedDelegate & UDMXLibrary::GetOnEntitiesRemoved()
```

[Разбор связанной реализации](symbols-0870.md#sym-869500)

Комментарий исходника

```
Returns a delegate that is broadcast when entities were removed from the library
```

<a id="sym-870163"></a>

## UDMXLibrary::GetOnEntitiesUpdated

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 199 · prototype

```
FOnEntitiesUpdated_DEPRECATED & UDMXLibrary::GetOnEntitiesUpdated()
```

[Разбор связанной реализации](symbols-0870.md#sym-869501)

<a id="sym-870164"></a>

## UDMXLibrary::GetAllLocalUniversesIDsInPorts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 202 · prototype

```
TSet<int32> UDMXLibrary::GetAllLocalUniversesIDsInPorts() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869502)

Комментарий исходника

```
Returns all local Universe IDs in Ports
```

<a id="sym-870165"></a>

## UDMXLibrary::GetInputPorts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 205 · function

```
const TSet<FDMXInputPortSharedRef> & UDMXLibrary::GetInputPorts() const
```

Границы Ctags · строки 205–205

```
205 Возвращает InputPorts
```

<a id="sym-870166"></a>

## UDMXLibrary::GetOutputPorts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 208 · function

```
const TSet<FDMXOutputPortSharedRef> & UDMXLibrary::GetOutputPorts() const
```

Границы Ctags · строки 208–208

```
208 Возвращает OutputPorts
```

<a id="sym-870167"></a>

## UDMXLibrary::GenerateAllPortsSet

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 211 · prototype

```
TSet<FDMXPortSharedRef> UDMXLibrary::GenerateAllPortsSet() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869503)

Комментарий исходника

```
Returns all ports as a set, slower than GetInputPorts and GetOutputPorts.
```

<a id="sym-870168"></a>

## UDMXLibrary::UpdatePorts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 214 · prototype

```
void UDMXLibrary::UpdatePorts()
```

[Разбор связанной реализации](symbols-0870.md#sym-869504)

Комментарий исходника

```
Updates the ports from what's set in the Input and Output Port References arrays
```

<a id="sym-870169"></a>

## UDMXLibrary::SetMVRGeneralSceneDescription

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 221 · prototype

```
void UDMXLibrary::SetMVRGeneralSceneDescription(UDMXMVRGeneralSceneDescription * NewGeneralSceneDescription)
```

[Разбор связанной реализации](symbols-0870.md#sym-869511)

Комментарий исходника

```
Sets the MVR General Scene Description of the Library. 
Note, this will not add any patches that occur in the new General Scene Description. 
Note, this will not remove any patches that do not occur in the new General Scene Description.
```

<a id="sym-870170"></a>

## UDMXLibrary::UpdateGeneralSceneDescription

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 225 · prototype

```
UDMXMVRGeneralSceneDescription * UDMXLibrary::UpdateGeneralSceneDescription()
```

[Разбор связанной реализации](symbols-0870.md#sym-869512)

Комментарий исходника

```
Updates the General Scene Description to reflect the Library
```

<a id="sym-870171"></a>

## UDMXLibrary::GetLazyGeneralSceneDescription

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 233 · function

```
UDMXMVRGeneralSceneDescription * UDMXLibrary::GetLazyGeneralSceneDescription() const
```

AST · строки 233–233

```
233 Возвращает GeneralSceneDescription
```

<a id="sym-870172"></a>

## UDMXLibrary::GetLastAddedEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 236 · function

```
TWeakObjectPtr<UDMXEntity> UDMXLibrary::GetLastAddedEntity() const
```

AST · строки 236–236

```
236 Возвращает LastAddedEntity
```

<a id="sym-870173"></a>

## UDMXLibrary::GetPortReferencesPropertyName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 239 · function

```
FName UDMXLibrary::GetPortReferencesPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXLibrary, PortReferences. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–239

```
239 Возвращает GET_MEMBER_NAME_CHECKED(UDMXLibrary, PortReferences)
```

<a id="sym-870174"></a>

## UDMXLibrary::GetEntitiesPropertyName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 240 · function

```
FName UDMXLibrary::GetEntitiesPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXLibrary, Entities. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–240

```
240 Возвращает GET_MEMBER_NAME_CHECKED(UDMXLibrary, Entities)
```

<a id="sym-870175"></a>

## UDMXLibrary::GetGeneralSceneDescriptionPropertyName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 241 · function

```
FName UDMXLibrary::GetGeneralSceneDescriptionPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXLibrary, GeneralSceneDescription. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–241

```
241 Возвращает GET_MEMBER_NAME_CHECKED(UDMXLibrary, GeneralSceneDescription)
```

<a id="sym-870176"></a>

## UDMXLibrary::UpgradeFromControllersToPorts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXLibrary.h, строка 250 · prototype

```
void UDMXLibrary::UpgradeFromControllersToPorts()
```

[Разбор связанной реализации](symbols-0870.md#sym-869513)

Комментарий исходника

```
Upgrades libraries that use controllers (before 4.27) to use ports instead (from 4.27 on). 
Creates corresponding ports if they do not exist yet.
```

<a id="sym-870177"></a>

## UDMXMVRAssetImportData::GetFilePathAndName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRAssetImportData.h, строка 24 · function

```
const FString & UDMXMVRAssetImportData::GetFilePathAndName() const
```

Границы Ctags · строки 24–24

```
24 Возвращает FilePathAndName
```

<a id="sym-870178"></a>

## UDMXMVRAssetImportData::SetSourceFile

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRAssetImportData.h, строка 28 · prototype

```
void UDMXMVRAssetImportData::SetSourceFile(const FString & InFilePathAndName)
```

[Разбор связанной реализации](symbols-0870.md#sym-869522)

Комментарий исходника

```
Sets the source file and initializes members from it
```

<a id="sym-870179"></a>

## UDMXMVRAssetImportData::GetRawSourceData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRAssetImportData.h, строка 31 · function

```
const TArray64<uint8> & UDMXMVRAssetImportData::GetRawSourceData() const
```

Границы Ctags · строки 31–31

```
31 Возвращает RawSourceData.ByteArray
```

<a id="sym-870180"></a>

## UDMXMVRAssetImportData::PostLoad

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRAssetImportData.h, строка 36 · prototype

```
void UDMXMVRAssetImportData::PostLoad()
```

[Разбор связанной реализации](symbols-0870.md#sym-869523)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-870181"></a>

## UDMXMVRAssetUserData::GetMVRAssetUserData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRAssetUserData.h, строка 20 · prototype

```
UDMXMVRAssetUserData * UDMXMVRAssetUserData::GetMVRAssetUserData(const AActor & Actor)
```

[Разбор связанной реализации](symbols-0870.md#sym-869524)

Комментарий исходника

```
Returns MVR Asset User Data for the Actor, or nullptr if there is no asset user data
```

<a id="sym-870182"></a>

## UDMXMVRAssetUserData::GetMVRAssetUserDataValueForKey

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRAssetUserData.h, строка 23 · prototype

```
FString UDMXMVRAssetUserData::GetMVRAssetUserDataValueForKey(const AActor & Actor,const FName Key)
```

[Разбор связанной реализации](symbols-0870.md#sym-869525)

Комментарий исходника

```
Returns the Value in Meta data given a Key, or an empty String if the Key doesn't exist
```

<a id="sym-870183"></a>

## UDMXMVRAssetUserData::SetMVRAssetUserDataValueForKey

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRAssetUserData.h, строка 26 · prototype

```
bool UDMXMVRAssetUserData::SetMVRAssetUserDataValueForKey(AActor & InOutActor,FName InKey,const FString & InValue)
```

[Разбор связанной реализации](symbols-0870.md#sym-869526)

Комментарий исходника

```
Sets the Value for Key in Meta Data. Creates the Key if it doesn't exist.
```

<a id="sym-870184"></a>

## FDMXMVRFixtureActorLibrary::FDMXMVRFixtureActorLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRFixtureActorLibrary.h, строка 23 · prototype

```
FDMXMVRFixtureActorLibrary::FDMXMVRFixtureActorLibrary()
```

[Разбор связанной реализации](symbols-0870.md#sym-869537)

Комментарий исходника

```
Constructor
```

<a id="sym-870185"></a>

## FDMXMVRFixtureActorLibrary::FindMostAppropriateActorClassForPatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRFixtureActorLibrary.h, строка 26 · prototype

```
UClass * FDMXMVRFixtureActorLibrary::FindMostAppropriateActorClassForPatch(const UDMXEntityFixturePatch * Patch) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869539)

Комментарий исходника

```
Returns the Actor that can represent the patch best
```

<a id="sym-870186"></a>

## FDMXMVRFixtureActorLibrary::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRFixtureActorLibrary.h, строка 30 · prototype

```
void FDMXMVRFixtureActorLibrary::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0870.md#sym-869540)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-870187"></a>

## FDMXMVRFixtureActorLibrary::GetReferencerName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRFixtureActorLibrary.h, строка 31 · function

```
FString FDMXMVRFixtureActorLibrary::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDMXMVRFixtureActorLibrary". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает TEXT("FDMXMVRFixtureActorLibrary")
```

<a id="sym-870188"></a>

## UDMXMVRGeneralSceneDescription::UDMXMVRGeneralSceneDescription

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRGeneralSceneDescription.h, строка 50 · prototype

```
UDMXMVRGeneralSceneDescription::UDMXMVRGeneralSceneDescription()
```

[Разбор связанной реализации](symbols-0870.md#sym-869541)

Комментарий исходника

```
Constructor
```

<a id="sym-870189"></a>

## UDMXMVRGeneralSceneDescription::GetFixtureNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRGeneralSceneDescription.h, строка 53 · prototype

```
void UDMXMVRGeneralSceneDescription::GetFixtureNodes(TArray<UDMXMVRFixtureNode * > & OutFixtureNodes) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869542)

Комментарий исходника

```
Gets the MVR Fixture Nodes in this General Scene Description
```

<a id="sym-870190"></a>

## UDMXMVRGeneralSceneDescription::FindFixtureNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRGeneralSceneDescription.h, строка 56 · prototype

```
UDMXMVRFixtureNode * UDMXMVRGeneralSceneDescription::FindFixtureNode(const FGuid & FixtureUUID) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869543)

Комментарий исходника

```
Returns the Fixture Node corresponding to the UUID, or nullptr if it cannot be found
```

<a id="sym-870191"></a>

## UDMXMVRGeneralSceneDescription::CreateFromXmlFile

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRGeneralSceneDescription.h, строка 60 · prototype

```
UDMXMVRGeneralSceneDescription * UDMXMVRGeneralSceneDescription::CreateFromXmlFile(TSharedRef<FXmlFile> GeneralSceneDescriptionXml,UObject * Outer,FName Name=NAME_None,EObjectFlags Flags=RF_NoFlags)
```

[Разбор связанной реализации](symbols-0870.md#sym-869544)

Комментарий исходника

```
Creates an MVR General Scene Description from an Xml File
```

<a id="sym-870192"></a>

## UDMXMVRGeneralSceneDescription::CreateFromDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRGeneralSceneDescription.h, строка 63 · prototype

```
UDMXMVRGeneralSceneDescription * UDMXMVRGeneralSceneDescription::CreateFromDMXLibrary(const UDMXLibrary & DMXLibrary,UObject * Outer,FName Name=NAME_None,EObjectFlags Flags=RF_NoFlags)
```

[Разбор связанной реализации](symbols-0870.md#sym-869545)

Комментарий исходника

```
Creates an MVR General Scene Description from a DMX Library
```

<a id="sym-870193"></a>

## UDMXMVRGeneralSceneDescription::WriteDMXLibraryToGeneralSceneDescription

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRGeneralSceneDescription.h, строка 67 · prototype

```
void UDMXMVRGeneralSceneDescription::WriteDMXLibraryToGeneralSceneDescription(const UDMXLibrary & DMXLibrary)
```

[Разбор связанной реализации](symbols-0870.md#sym-869546)

Комментарий исходника

```
DEPRECATED 5.5
```

<a id="sym-870194"></a>

## UDMXMVRGeneralSceneDescription::WriteDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRGeneralSceneDescription.h, строка 75 · prototype

```
void UDMXMVRGeneralSceneDescription::WriteDMXLibrary(const UDMXLibrary & DMXLibrary,FDMXMVRGeneralSceneDescriptionWorldParams WorldParams=FDMXMVRGeneralSceneDescriptionWorldParams ())
```

[Разбор связанной реализации](symbols-0870.md#sym-869547)

Комментарий исходника

```
Writes the Library to the General Scene Description, effectively removing inexisting and adding
new MVR Fixtures, according to what MVR Fixture UUIDs the Fixture Patches of the Library contain.

If world params are specified, considers these.
```

<a id="sym-870195"></a>

## UDMXMVRGeneralSceneDescription::RemoveFixtureNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRGeneralSceneDescription.h, строка 78 · prototype

```
void UDMXMVRGeneralSceneDescription::RemoveFixtureNode(const FGuid & FixtureUUID)
```

[Разбор связанной реализации](symbols-0870.md#sym-869550)

Комментарий исходника

```
Removes a fixture node from the General Scene Description.
```

<a id="sym-870196"></a>

## UDMXMVRGeneralSceneDescription::CanCreateXmlFile

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRGeneralSceneDescription.h, строка 81 · prototype

```
bool UDMXMVRGeneralSceneDescription::CanCreateXmlFile(FText & OutReason) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869551)

Комментарий исходника

```
Returns true if an Xml File can be created. Gives a reason if no MVR can be exported
```

<a id="sym-870197"></a>

## UDMXMVRGeneralSceneDescription::CreateXmlFile

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRGeneralSceneDescription.h, строка 84 · prototype

```
TSharedPtr<FXmlFile> UDMXMVRGeneralSceneDescription::CreateXmlFile() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869552)

Комментарий исходника

```
Creates an General Scene Description Xml File from this.
```

<a id="sym-870198"></a>

## UDMXMVRGeneralSceneDescription::GetMVRAssetImportData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRGeneralSceneDescription.h, строка 87 · function

```
UDMXMVRAssetImportData * UDMXMVRGeneralSceneDescription::GetMVRAssetImportData() const
```

AST · строки 87–87

```
87 Возвращает MVRAssetImportData
```

<a id="sym-870199"></a>

## UDMXMVRGeneralSceneDescription::WriteFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRGeneralSceneDescription.h, строка 98 · prototype

```
void UDMXMVRGeneralSceneDescription::WriteFixturePatch(const UDMXEntityFixturePatch & FixturePatch,const FTransform & Transform,const FGuid & MultiPatchUUID=FGuid ())
```

[Разбор связанной реализации](symbols-0870.md#sym-869553)

Комментарий исходника

```
Writes the Fixture Patch to the General Scene Description.

Optionally a transform can be specified for the patch.

Optionally a MultiPatch UUID can be passed so the patch is added as a multi patch.
When a MultiPatch UUID is provided, the parent with related UUID is expected to exist already.
```

<a id="sym-870200"></a>

## UDMXMVRGeneralSceneDescription::SanetizeFixtureNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRGeneralSceneDescription.h, строка 101 · prototype

```
void UDMXMVRGeneralSceneDescription::SanetizeFixtureNode(UDMXMVRFixtureNode & FixtureNode)
```

[Разбор связанной реализации](symbols-0870.md#sym-869556)

Комментарий исходника

```
Makes sure the node has a unique MVR UUID and Fixture ID
```

<a id="sym-870201"></a>

## UDMXMVRGeneralSceneDescription::ParseGeneralSceneDescriptionXml

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRGeneralSceneDescription.h, строка 104 · prototype

```
bool UDMXMVRGeneralSceneDescription::ParseGeneralSceneDescriptionXml(const TSharedRef<FXmlFile> & GeneralSceneDescriptionXml)
```

[Разбор связанной реализации](symbols-0870.md#sym-869560)

Комментарий исходника

```
Parses a General Scene Description Xml File. Only ment to be used for initialization (ensured)
```

<a id="sym-870202"></a>

## UDMXMVRGeneralSceneDescription::GetDMXComponentToActorMap

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRGeneralSceneDescription.h, строка 107 · prototype

```
TMap<const UDMXComponent *,const AActor * > UDMXMVRGeneralSceneDescription::GetDMXComponentToActorMap(const UWorld * World) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869561)

Комментарий исходника

```
Returns a map of DMX components with their actor from a world
```

<a id="sym-870203"></a>

## UDMXMVRGeneralSceneDescription::GetNumericalFixtureIDsInUse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRGeneralSceneDescription.h, строка 111 · prototype

```
TArray<int32> UDMXMVRGeneralSceneDescription::GetNumericalFixtureIDsInUse(const UDMXLibrary & DMXLibrary)
```

[Разбор связанной реализации](symbols-0870.md#sym-869564)

Комментарий исходника

```
Returns the Fixture IDs currently in use, as number, sorted from lowest to highest
```

<a id="sym-870204"></a>

## ADMXMVRSceneActor::ADMXMVRSceneActor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 54 · prototype

```
ADMXMVRSceneActor::ADMXMVRSceneActor()
```

[Разбор связанной реализации](symbols-0870.md#sym-869566)

<a id="sym-870205"></a>

## ADMXMVRSceneActor::~ADMXMVRSceneActor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 55 · prototype

```
ADMXMVRSceneActor::~ADMXMVRSceneActor()
```

[Разбор связанной реализации](symbols-0870.md#sym-869567)

<a id="sym-870206"></a>

## ADMXMVRSceneActor::Serialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 58 · prototype

```
void ADMXMVRSceneActor::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0870.md#sym-869568)

Комментарий исходника

```
~ Begin AActor interface
```

<a id="sym-870207"></a>

## ADMXMVRSceneActor::PostLoad

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 59 · prototype

```
void ADMXMVRSceneActor::PostLoad()
```

[Разбор связанной реализации](symbols-0870.md#sym-869569)

<a id="sym-870208"></a>

## ADMXMVRSceneActor::PostRegisterAllComponents

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 60 · prototype

```
void ADMXMVRSceneActor::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0870.md#sym-869570)

<a id="sym-870209"></a>

## ADMXMVRSceneActor::PreEditChange

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 62 · prototype

```
void ADMXMVRSceneActor::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0870.md#sym-869571)

<a id="sym-870210"></a>

## ADMXMVRSceneActor::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 63 · prototype

```
void ADMXMVRSceneActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0870.md#sym-869572)

<a id="sym-870211"></a>

## ADMXMVRSceneActor::SetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 67 · prototype

```
void ADMXMVRSceneActor::SetDMXLibrary(UDMXLibrary * NewDMXLibrary)
```

[Разбор связанной реализации](symbols-0870.md#sym-869575)

Комментарий исходника

```
Sets the dmx library for this MVR actor. Should only be called once, further calls will have no effect and hit an ensure condition
```

<a id="sym-870212"></a>

## ADMXMVRSceneActor::RefreshFromDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 70 · prototype

```
void ADMXMVRSceneActor::RefreshFromDMXLibrary()
```

[Разбор связанной реализации](symbols-0870.md#sym-869576)

Комментарий исходника

```
Refreshes the scene from the DMX Library
```

<a id="sym-870213"></a>

## ADMXMVRSceneActor::GetActorsSpawnedForFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 73 · prototype

```
TArray<AActor * > ADMXMVRSceneActor::GetActorsSpawnedForFixtureType(const UDMXEntityFixtureType * FixtureType) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869577)

Комментарий исходника

```
Returns an array of actors that are currently spawned in the scene for the specified Fixture Type
```

<a id="sym-870214"></a>

## ADMXMVRSceneActor::GetActorsSpawnedForGDTF

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 77 · prototype

```
TArray<AActor * > ADMXMVRSceneActor::GetActorsSpawnedForGDTF(const UDMXImportGDTF * GDTF) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869578)

Комментарий исходника

```
Returns an array of actors that are currently spawned in the scene for specified GDTF
```

<a id="sym-870215"></a>

## ADMXMVRSceneActor::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 81 · function

```
UDMXLibrary * ADMXMVRSceneActor::GetDMXLibrary() const
```

AST · строки 81–81

```
81 Возвращает DMXLibrary
```

<a id="sym-870216"></a>

## ADMXMVRSceneActor::GetRelatedActors

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 84 · function

```
const TArray<TSoftObjectPtr<AActor>> & ADMXMVRSceneActor::GetRelatedActors() const
```

Границы Ctags · строки 84–84

```
84 Возвращает RelatedActors
```

<a id="sym-870217"></a>

## ADMXMVRSceneActor::GetDMXLibraryPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 98 · function

```
FName ADMXMVRSceneActor::GetDMXLibraryPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами ADMXMVRSceneActor, DMXLibrary. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает GET_MEMBER_NAME_CHECKED(ADMXMVRSceneActor, DMXLibrary)
```

<a id="sym-870218"></a>

## ADMXMVRSceneActor::GetRelatedAcctorsPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 99 · function

```
FName ADMXMVRSceneActor::GetRelatedAcctorsPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами ADMXMVRSceneActor, RelatedActors. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает GET_MEMBER_NAME_CHECKED(ADMXMVRSceneActor, RelatedActors)
```

<a id="sym-870219"></a>

## ADMXMVRSceneActor::GetFixtureTypeToActorClassesPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 100 · function

```
FName ADMXMVRSceneActor::GetFixtureTypeToActorClassesPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами ADMXMVRSceneActor, FixtureTypeToActorClasses. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает GET_MEMBER_NAME_CHECKED(ADMXMVRSceneActor, FixtureTypeToActorClasses)
```

<a id="sym-870220"></a>

## ADMXMVRSceneActor::GetMVRSceneRootPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 101 · function

```
FName ADMXMVRSceneActor::GetMVRSceneRootPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами ADMXMVRSceneActor, MVRSceneRoot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает GET_MEMBER_NAME_CHECKED(ADMXMVRSceneActor, MVRSceneRoot)
```

<a id="sym-870221"></a>

## ADMXMVRSceneActor::GetGDTFToDefaultActorClassesPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 104 · function

```
FName ADMXMVRSceneActor::GetGDTFToDefaultActorClassesPropertyNameChecked()
```

AST с фрагментами · строки 104–108

```
105 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(ADMXMVRSceneActor, GDTFToDefaultActorClasses_DEPRECATED);
107 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-870222"></a>

## ADMXMVRSceneActor::EnsureMVRUUIDsForRelatedActors

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 113 · prototype

```
void ADMXMVRSceneActor::EnsureMVRUUIDsForRelatedActors()
```

[Разбор связанной реализации](symbols-0870.md#sym-869579)

Комментарий исходника

```
Set MVR UUIDs for related Actors
```

<a id="sym-870223"></a>

## ADMXMVRSceneActor::UpdateFixtureTypeToDefaultActorClasses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 117 · prototype

```
void ADMXMVRSceneActor::UpdateFixtureTypeToDefaultActorClasses(const TSharedRef<FDMXMVRFixtureActorLibrary> & MVRFixtureActorLibrary)
```

[Разбор связанной реализации](symbols-0870.md#sym-869580)

Комментарий исходника

```
Updates the FixtureTypeToDefaultActorClasses map so it only contains those entries present both in the DMX Library and the MVR Scene
```

<a id="sym-870224"></a>

## ADMXMVRSceneActor::GetFixturePatchFromActor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 121 · prototype

```
UDMXEntityFixturePatch * ADMXMVRSceneActor::GetFixturePatchFromActor(AActor * Actor) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869573)

Комментарий исходника

```
Gets the Fixture Patch of an Actor, or nullptr if the Fixture Patch cannot be retrieved anymore
```

<a id="sym-870225"></a>

## ADMXMVRSceneActor::SetFixturePatchOnActor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 124 · prototype

```
void ADMXMVRSceneActor::SetFixturePatchOnActor(AActor * Actor,UDMXEntityFixturePatch * FixturePatch)
```

[Разбор связанной реализации](symbols-0870.md#sym-869574)

Комментарий исходника

```
Sets the Fixture Patch on an Actor if possible or fails silently
```

<a id="sym-870226"></a>

## ADMXMVRSceneActor::OnMapChange

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 128 · prototype

```
void ADMXMVRSceneActor::OnMapChange(uint32 MapChangeFlags)
```

[Разбор связанной реализации](symbols-0870.md#sym-869582)

Комментарий исходника

```
Called when a sub-level is loaded
```

<a id="sym-870227"></a>

## ADMXMVRSceneActor::OnActorDeleted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 131 · prototype

```
void ADMXMVRSceneActor::OnActorDeleted(AActor * DeletedActor)
```

[Разбор связанной реализации](symbols-0870.md#sym-869583)

Комментарий исходника

```
Called when an actor got deleted in editor
```

<a id="sym-870228"></a>

## ADMXMVRSceneActor::OnAssetPostImport

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 134 · prototype

```
void ADMXMVRSceneActor::OnAssetPostImport(UFactory * InFactory,UObject * ActorAdded)
```

[Разбор связанной реализации](symbols-0870.md#sym-869584)

Комментарий исходника

```
Called when an asset was imported
```

<a id="sym-870229"></a>

## ADMXMVRSceneActor::HandleDefaultActorClassForFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 137 · prototype

```
void ADMXMVRSceneActor::HandleDefaultActorClassForFixtureTypeChanged()
```

[Разбор связанной реализации](symbols-0870.md#sym-869585)

Комментарий исходника

```
Replaces related Actors that use the Default Actor Class for the Fixture Type with an instance of the new Default Actor Class
```

<a id="sym-870230"></a>

## ADMXMVRSceneActor::SpawnMVRActor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 140 · prototype

```
AActor * ADMXMVRSceneActor::SpawnMVRActor(const TSubclassOf<AActor> & ActorClass,UDMXEntityFixturePatch * FixturePatch,const FTransform & Transform,AActor * Template=nullptr)
```

[Разбор связанной реализации](symbols-0870.md#sym-869587)

Комментарий исходника

```
Spawns an MVR Actor in this Scene. Returns the newly spawned Actor, or nullptr if no Actor could be spawned.
```

<a id="sym-870231"></a>

## ADMXMVRSceneActor::ReplaceMVRActor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 143 · prototype

```
AActor * ADMXMVRSceneActor::ReplaceMVRActor(AActor * ActorToReplace,const TSubclassOf<AActor> & ClassOfNewActor)
```

[Разбор связанной реализации](symbols-0870.md#sym-869588)

Комментарий исходника

```
Replaces an MVR Actor in this Scene with another. Returns the newly spawned Actor, or nullptr if no Actor could be spawned.
```

<a id="sym-870232"></a>

## ADMXMVRSceneActor::UpgradeToFixtureTypeToActorClasses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRSceneActor.h, строка 146 · prototype

```
void ADMXMVRSceneActor::UpgradeToFixtureTypeToActorClasses()
```

[Разбор связанной реализации](symbols-0870.md#sym-869590)

Комментарий исходника

```
Upgrades this Actor created before 5.5 to use the FixtureTypeToActorClasses array instead of the deprecated GDTFToDefaultActorClasses array
```

<a id="sym-870233"></a>

## FDMXMVRVersion::GetMajorVersionAsString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRVersion.h, строка 15 · prototype

```
const FString FDMXMVRVersion::GetMajorVersionAsString()
```

[Разбор связанной реализации](symbols-0870.md#sym-869592)

<a id="sym-870234"></a>

## FDMXMVRVersion::GetMinorVersionAsString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRVersion.h, строка 16 · prototype

```
const FString FDMXMVRVersion::GetMinorVersionAsString()
```

[Разбор связанной реализации](symbols-0870.md#sym-869593)

<a id="sym-870235"></a>

## FDMXMVRVersion::IsLatest

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/DMXMVRVersion.h, строка 19 · function

```
bool FDMXMVRVersion::IsLatest(int32 InMajorVersion,int32 InMinorVersion)
```

AST · строки 19–24

```
21 Возвращает InMajorVersion == MajorVersion && InMinorVersion == MinorVersion
```

<a id="sym-870236"></a>

## UDMXMVRChildListNode::InitializeFromChildListXmlNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRChildListNode.h, строка 24 · prototype

```
void UDMXMVRChildListNode::InitializeFromChildListXmlNode(const FXmlNode & ChildListXmlNode)
```

[Разбор связанной реализации](symbols-0870.md#sym-869594)

Комментарий исходника

```
Initializes the Child List Node and its Children from a Child List Xml Node. Does not merge, clears previous entries.
```

<a id="sym-870237"></a>

## UDMXMVRChildListNode::CreateXmlNodeInParent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRChildListNode.h, строка 27 · prototype

```
void UDMXMVRChildListNode::CreateXmlNodeInParent(FXmlNode & ParentNode) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869595)

Комментарий исходника

```
Creates a DMX Xml Node as per MVR standard in parent, or logs warnings if no compliant Node can be created.
```

<a id="sym-870238"></a>

## UDMXMVRChildListNode::GetFixtureNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRChildListNode.h, строка 30 · prototype

```
void UDMXMVRChildListNode::GetFixtureNodes(TArray<UDMXMVRFixtureNode * > & OutFixtureNodes) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869596)

Комментарий исходника

```
Returns the Fixture Nodes contained in this Layer. Note, does not clear the array.
```

<a id="sym-870239"></a>

## UDMXMVRChildListNode::Contains

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRChildListNode.h, строка 33 · prototype

```
bool UDMXMVRChildListNode::Contains(UDMXMVRParametricObjectNodeBase * ParametricObjectNode)
```

[Разбор связанной реализации](symbols-0870.md#sym-869597)

Комментарий исходника

```
Returns true if the Parametric Object Node is contained in this Child List
```

<a id="sym-870240"></a>

## UDMXMVRChildListNode::FindParametricObjectNodeByUUID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRChildListNode.h, строка 36 · prototype

```
TObjectPtr<UDMXMVRParametricObjectNodeBase> * UDMXMVRChildListNode::FindParametricObjectNodeByUUID(const FGuid & UUID)
```

[Разбор связанной реализации](symbols-0870.md#sym-869598)

Комментарий исходника

```
Returns a pointer ot the Parametric Object Node that corresponds to the UUID, or nullptr if there is no corresponding Parametric Object Node
```

<a id="sym-870241"></a>

## UDMXMVRChildListNode::CreateParametricObject

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRChildListNode.h, строка 40 · function

```
ParametricObjectNodeClass * UDMXMVRChildListNode::CreateParametricObject()
```

AST · строки 40–46

```
42 Объявляет — ParametricObjectNodeClass* NewParametricObject = NewObject<ParametricObjectNodeClass>(this);
43 Вызывает ParametricObjectNodes.Add(NewParametricObject)
45 Возвращает NewParametricObject
```

<a id="sym-870242"></a>

## UDMXMVRChildListNode::RemoveParametricObject

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRChildListNode.h, строка 49 · prototype

```
bool UDMXMVRChildListNode::RemoveParametricObject(UDMXMVRParametricObjectNodeBase * ParametricObjectNodeToRemove)
```

[Разбор связанной реализации](symbols-0870.md#sym-869600)

Комментарий исходника

```
Removes a Parametric Object Child from the Child List. Returns true if the Parametric Object Node was contained and Removed
```

<a id="sym-870243"></a>

## UDMXMVRChildListNode::GetParametricObjectNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRChildListNode.h, строка 52 · function

```
const TArray<TObjectPtr<UDMXMVRParametricObjectNodeBase>> & UDMXMVRChildListNode::GetParametricObjectNodes() const
```

Границы Ctags · строки 52–52

```
52 Возвращает ParametricObjectNodes
```

<a id="sym-870244"></a>

## FDMXMVRFixtureAddresses::FDMXMVRFixtureAddresses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRFixtureNode.h, строка 24 · function

```
FDMXMVRFixtureAddresses::FDMXMVRFixtureAddresses()
```

AST · строки 24–27

```
25 Инициализирует — : Universe(1) , Address(1)
27 Пустое тело функции.
```

<a id="sym-870245"></a>

## FDMXMVRFixtureAddresses::FDMXMVRFixtureAddresses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRFixtureNode.h, строка 29 · function

```
FDMXMVRFixtureAddresses::FDMXMVRFixtureAddresses(int32 InUniverse,int32 InAddress)
```

AST · строки 29–32

```
30 Инициализирует — : Universe(InUniverse) , Address(InAddress)
32 Пустое тело функции.
```

<a id="sym-870246"></a>

## FDMXMVRFixtureAddresses::CreateXmlNodeInParent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRFixtureNode.h, строка 35 · prototype

```
void FDMXMVRFixtureAddresses::CreateXmlNodeInParent(FXmlNode & ParentNode) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869618)

Комментарий исходника

```
Creates a DMX Xml Node as per MVR standard in parent, or logs warnings if no compliant Node can be created.
```

<a id="sym-870247"></a>

## FDMXMVRFixtureMapping::CreateXmlNodeInParent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRFixtureNode.h, строка 51 · prototype

```
void FDMXMVRFixtureMapping::CreateXmlNodeInParent(FXmlNode & ParentNode) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869620)

Комментарий исходника

```
Creates a DMX Xml Node as per MVR standard in parent, or logs warnings if no compliant Node can be created.
```

<a id="sym-870248"></a>

## operator <<

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRFixtureNode.h, строка 86 · function

```
FArchive & operator <<(FArchive & Ar,FDMXMVRFixtureGobo & Gobo)
```

Границы Ctags · строки 86–92

```
88 Операция — Ar << Gobo.Value
89 Операция — Ar << Gobo.Rotation
91 Возвращает Ar
```

<a id="sym-870249"></a>

## FDMXOptionalMVRFixtureGobo::CreateXmlNodeInParent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRFixtureNode.h, строка 101 · prototype

```
void FDMXOptionalMVRFixtureGobo::CreateXmlNodeInParent(FXmlNode & ParentNode) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869619)

Комментарий исходника

```
Creates a DMX Xml Node as per MVR standard in parent, or logs warnings if no compliant Node can be created.
```

<a id="sym-870250"></a>

## FDMXOptionalMVRFixtureGobo::Serialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRFixtureNode.h, строка 105 · function

```
bool FDMXOptionalMVRFixtureGobo::Serialize(FArchive & Ar)
```

AST · строки 105–109

```
107 Операция — Ar << Value
108 Возвращает true
```

<a id="sym-870251"></a>

## operator ==

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRFixtureNode.h, строка 111 · function

```
bool operator ==(const FDMXOptionalMVRFixtureGobo & A,const FDMXOptionalMVRFixtureGobo & B)
```

AST · строки 111–124

```
113 Объявляет — const bool bBothSet = A.Value.IsSet() && B.Value.IsSet();
114 Если (bBothSet)
116   Возвращает A.Value.GetValue().Value == B.Value.GetValue().Value && A.Value.GetValue().Rotation == B.Value.GetValue().Rotation
120 Иначе
122   Возвращает A.Value.IsSet() == B.Value.IsSet()
```

<a id="sym-870252"></a>

## operator !=

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRFixtureNode.h, строка 126 · function

```
bool operator !=(const FDMXOptionalMVRFixtureGobo & A,const FDMXOptionalMVRFixtureGobo & B)
```

AST · строки 126–129

```
128 Возвращает !(A == B)
```

<a id="sym-870253"></a>

## UDMXMVRFixtureNode::InitializeFromFixtureXmlNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRFixtureNode.h, строка 153 · prototype

```
bool UDMXMVRFixtureNode::InitializeFromFixtureXmlNode(const FXmlNode & FixtureXmlNode)
```

[Разбор связанной реализации](symbols-0870.md#sym-869621)

Комментарий исходника

```
Initializes the Fixture Node and its Children from a Fixture Xml Node. Does not merge, clears previous entries.
```

<a id="sym-870254"></a>

## UDMXMVRFixtureNode::CreateXmlNodeInParent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRFixtureNode.h, строка 156 · prototype

```
void UDMXMVRFixtureNode::CreateXmlNodeInParent(FXmlNode & ParentNode) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869622)

Комментарий исходника

```
~Begin UDMXMVRParametricObjectNodeBase Interface
```

<a id="sym-870255"></a>

## UDMXMVRFixtureNode::IsValid

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRFixtureNode.h, строка 160 · prototype

```
bool UDMXMVRFixtureNode::IsValid(bool bLogInvalidReason) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869623)

Комментарий исходника

```
Returns true if the data is sufficient to fullfill the mvr standard. If bLogInvalidReason is set to true, logs the reason for the fixture being invalid
```

<a id="sym-870256"></a>

## UDMXMVRFixtureNode::SetUniverseID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRFixtureNode.h, строка 206 · function

```
void UDMXMVRFixtureNode::SetUniverseID(int32 UniverseID)
```

AST · строки 206–206

```
206 Записывает в Addresses.Universe значение UniverseID - 1
```

<a id="sym-870257"></a>

## UDMXMVRFixtureNode::GetUniverseID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRFixtureNode.h, строка 209 · function

```
int32 UDMXMVRFixtureNode::GetUniverseID() const
```

AST · строки 209–209

```
209 Возвращает Addresses.Universe + 1
```

<a id="sym-870258"></a>

## UDMXMVRFixtureNode::SetStartingChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRFixtureNode.h, строка 212 · function

```
void UDMXMVRFixtureNode::SetStartingChannel(int32 Address)
```

Выполняет присваивание Addresses.Address из Address. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 212–212

```
212 Записывает в Addresses.Address значение Address
```

<a id="sym-870259"></a>

## UDMXMVRFixtureNode::GetStartingChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRFixtureNode.h, строка 215 · function

```
int32 UDMXMVRFixtureNode::GetStartingChannel() const
```

AST · строки 215–215

```
215 Возвращает Addresses.Address
```

<a id="sym-870260"></a>

## UDMXMVRGroupObjectNode::UDMXMVRGroupObjectNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRGroupObjectNode.h, строка 29 · prototype

```
UDMXMVRGroupObjectNode::UDMXMVRGroupObjectNode()
```

[Разбор связанной реализации](symbols-0870.md#sym-869624)

Комментарий исходника

```
Constructor
```

<a id="sym-870261"></a>

## UDMXMVRGroupObjectNode::InitializeFromGroupObjectXmlNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRGroupObjectNode.h, строка 32 · prototype

```
void UDMXMVRGroupObjectNode::InitializeFromGroupObjectXmlNode(const FXmlNode & GroupObjectXmlNode)
```

[Разбор связанной реализации](symbols-0870.md#sym-869625)

Комментарий исходника

```
Initializes the Child List Node and its Children from a Group Object Xml Node. Does not merge, clears previous entries.
```

<a id="sym-870262"></a>

## UDMXMVRGroupObjectNode::CreateXmlNodeInParent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRGroupObjectNode.h, строка 35 · prototype

```
void UDMXMVRGroupObjectNode::CreateXmlNodeInParent(FXmlNode & ParentNode) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869626)

Комментарий исходника

```
~Begin UDMXMVRParametricObjectNodeBase Interface
```

<a id="sym-870263"></a>

## UDMXMVRGroupObjectNode::GetFixtureNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRGroupObjectNode.h, строка 39 · prototype

```
void UDMXMVRGroupObjectNode::GetFixtureNodes(TArray<UDMXMVRFixtureNode * > & OutFixtureNodes) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869627)

Комментарий исходника

```
Returns the Fixture Nodes contained in this Layer. Note, does not clear the array.
```

<a id="sym-870264"></a>

## UDMXMVRGroupObjectNode::Contains

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRGroupObjectNode.h, строка 42 · prototype

```
bool UDMXMVRGroupObjectNode::Contains(UDMXMVRParametricObjectNodeBase * ParametricObjectNode)
```

[Разбор связанной реализации](symbols-0870.md#sym-869628)

Комментарий исходника

```
Returns true if the Parametric Object Node is contained in this Group Object Node
```

<a id="sym-870265"></a>

## UDMXMVRGroupObjectNode::FindParametricObjectNodeByUUID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRGroupObjectNode.h, строка 45 · prototype

```
TObjectPtr<UDMXMVRParametricObjectNodeBase> * UDMXMVRGroupObjectNode::FindParametricObjectNodeByUUID(const FGuid & InUUID)
```

[Разбор связанной реализации](symbols-0870.md#sym-869629)

Комментарий исходника

```
Returns a pointer ot the Parametric Object Node that corresponds to the UUID, or nullptr if there is no corresponding Parametric Object Node
```

<a id="sym-870266"></a>

## UDMXMVRGroupObjectNode::RemoveParametricObjectNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRGroupObjectNode.h, строка 48 · prototype

```
bool UDMXMVRGroupObjectNode::RemoveParametricObjectNode(UDMXMVRParametricObjectNodeBase * ParametricObjectNode)
```

[Разбор связанной реализации](symbols-0870.md#sym-869630)

Комментарий исходника

```
Removes the Parametric Object Node from Child List. Returns true if the Node was removed.
```

<a id="sym-870267"></a>

## UDMXMVRGroupObjectNode::GetChildListNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRGroupObjectNode.h, строка 51 · function

```
UDMXMVRChildListNode * UDMXMVRGroupObjectNode::GetChildListNode() const
```

AST · строки 51–51

```
51 Возвращает ChildListNode
```

<a id="sym-870268"></a>

## UDMXMVRLayerNode::UDMXMVRLayerNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRLayerNode.h, строка 27 · prototype

```
UDMXMVRLayerNode::UDMXMVRLayerNode()
```

[Разбор связанной реализации](symbols-0870.md#sym-869631)

Комментарий исходника

```
Constructor
```

<a id="sym-870269"></a>

## UDMXMVRLayerNode::InitializeFromLayerXmlNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRLayerNode.h, строка 30 · prototype

```
void UDMXMVRLayerNode::InitializeFromLayerXmlNode(const FXmlNode & LayerXmlNode)
```

[Разбор связанной реализации](symbols-0870.md#sym-869632)

Комментарий исходника

```
Initializes the Layer Node and its Children from a Layer Xml Node. Does not merge, clears previous entries.
```

<a id="sym-870270"></a>

## UDMXMVRLayerNode::CreateXmlNodeInParent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRLayerNode.h, строка 33 · prototype

```
void UDMXMVRLayerNode::CreateXmlNodeInParent(FXmlNode & ParentNode) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869633)

Комментарий исходника

```
Creates a DMX Xml Node as per MVR standard in parent, or logs warnings if no compliant Node can be created.
```

<a id="sym-870271"></a>

## UDMXMVRLayerNode::GetFixtureNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRLayerNode.h, строка 36 · prototype

```
void UDMXMVRLayerNode::GetFixtureNodes(TArray<UDMXMVRFixtureNode * > & OutFixtureNodes) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869634)

Комментарий исходника

```
Returns the Fixture Nodes contained in this Layer. Note, does not clear the array.
```

<a id="sym-870272"></a>

## UDMXMVRLayerNode::Contains

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRLayerNode.h, строка 39 · prototype

```
bool UDMXMVRLayerNode::Contains(UDMXMVRParametricObjectNodeBase * ParametricObjectNode)
```

[Разбор связанной реализации](symbols-0870.md#sym-869635)

Комментарий исходника

```
Returns true if the Parametric Object Node is contained in this layer
```

<a id="sym-870273"></a>

## UDMXMVRLayerNode::FindParametricObjectNodeByUUID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRLayerNode.h, строка 42 · prototype

```
TObjectPtr<UDMXMVRParametricObjectNodeBase> * UDMXMVRLayerNode::FindParametricObjectNodeByUUID(const FGuid & InUUID) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869636)

Комментарий исходника

```
Returns a pointer ot the Parametric Object Node that corresponds to the UUID, or nullptr if there is no corresponding Parametric Object Node
```

<a id="sym-870274"></a>

## UDMXMVRLayerNode::GetChildListNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRLayerNode.h, строка 45 · function

```
UDMXMVRChildListNode * UDMXMVRLayerNode::GetChildListNode() const
```

AST · строки 45–45

```
45 Возвращает ChildListNode
```

<a id="sym-870275"></a>

## UDMXMVRLayersNode::InitializeFromLayersXmlNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRLayersNode.h, строка 26 · prototype

```
void UDMXMVRLayersNode::InitializeFromLayersXmlNode(const FXmlNode & LayersXmlNode)
```

[Разбор связанной реализации](symbols-0870.md#sym-869637)

Комментарий исходника

```
Initializes the Layers Node and its Children from a Layers Xml Node. Does not merge, clears previous entries.
```

<a id="sym-870276"></a>

## UDMXMVRLayersNode::CreateXmlNodeInParent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRLayersNode.h, строка 29 · prototype

```
void UDMXMVRLayersNode::CreateXmlNodeInParent(FXmlNode & ParentNode) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869638)

Комментарий исходника

```
Creates a DMX Xml Node as per MVR standard in parent, or logs warnings if no compliant Node can be created.
```

<a id="sym-870277"></a>

## UDMXMVRLayersNode::GetFixtureNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRLayersNode.h, строка 32 · prototype

```
void UDMXMVRLayersNode::GetFixtureNodes(TArray<UDMXMVRFixtureNode * > & OutFixtureNodes) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869639)

Комментарий исходника

```
Returns the Fixture Nodes contained in this Layer. Note, does not clear the array.
```

<a id="sym-870278"></a>

## UDMXMVRLayersNode::FindParametricObjectNodeByUUID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRLayersNode.h, строка 35 · prototype

```
TObjectPtr<UDMXMVRParametricObjectNodeBase> * UDMXMVRLayersNode::FindParametricObjectNodeByUUID(const FGuid & UUID) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869640)

Комментарий исходника

```
Returns a pointer ot the Parametric Object Node that corresponds to the UUID, or nullptr if there is no corresponding Parametric Object Node
```

<a id="sym-870279"></a>

## UDMXMVRLayersNode::CreateLayer

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRLayersNode.h, строка 38 · prototype

```
UDMXMVRLayerNode * UDMXMVRLayersNode::CreateLayer()
```

[Разбор связанной реализации](symbols-0870.md#sym-869641)

Комментарий исходника

```
Creates a new Layer. Returns the newly created Layer
```

<a id="sym-870280"></a>

## UDMXMVRLayersNode::RemoveLayer

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRLayersNode.h, строка 41 · prototype

```
void UDMXMVRLayersNode::RemoveLayer(UDMXMVRLayerNode * LayerNodeToRemove)
```

[Разбор связанной реализации](symbols-0870.md#sym-869642)

Комментарий исходника

```
Removes a Layer. Ensures the Layer is contained in the Layers of this Node
```

<a id="sym-870281"></a>

## UDMXMVRLayersNode::GetLayerNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRLayersNode.h, строка 44 · function

```
const TArray<UDMXMVRLayerNode * > & UDMXMVRLayersNode::GetLayerNodes() const
```

Границы Ctags · строки 44–44

```
44 Возвращает LayerNodes
```

<a id="sym-870282"></a>

## UDMXMVRParametricObjectNodeBase::UDMXMVRParametricObjectNodeBase

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRParametricObjectNodeBase.h, строка 28 · prototype

```
UDMXMVRParametricObjectNodeBase::UDMXMVRParametricObjectNodeBase()
```

[Разбор связанной реализации](symbols-0870.md#sym-869643)

Комментарий исходника

```
Constructor
```

<a id="sym-870283"></a>

## UDMXMVRParametricObjectNodeBase::CreateXmlNodeInParent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRParametricObjectNodeBase.h, строка 31 · prototype

```
void UDMXMVRParametricObjectNodeBase::CreateXmlNodeInParent(FXmlNode & ParentNode) const
```

Явное объявление · строки 31–31

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-870284"></a>

## UDMXMVRParametricObjectNodeBase::GetLayer

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRParametricObjectNodeBase.h, строка 34 · prototype

```
UDMXMVRLayerNode * UDMXMVRParametricObjectNodeBase::GetLayer()
```

[Разбор связанной реализации](symbols-0870.md#sym-869644)

Комментарий исходника

```
Returns the Layer this Node resides in
```

<a id="sym-870285"></a>

## UDMXMVRParametricObjectNodeBase::GetLayer

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRParametricObjectNodeBase.h, строка 37 · prototype

```
const UDMXMVRLayerNode * UDMXMVRParametricObjectNodeBase::GetLayer() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869645)

Комментарий исходника

```
Returns the Layer this Node resides in
```

<a id="sym-870286"></a>

## UDMXMVRParametricObjectNodeBase::GetGroup

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRParametricObjectNodeBase.h, строка 40 · prototype

```
UDMXMVRGroupObjectNode * UDMXMVRParametricObjectNodeBase::GetGroup()
```

[Разбор связанной реализации](symbols-0870.md#sym-869646)

Комментарий исходника

```
Returns the Group this Node resides in, or null if not in a Group
```

<a id="sym-870287"></a>

## UDMXMVRParametricObjectNodeBase::GetGroup

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRParametricObjectNodeBase.h, строка 43 · prototype

```
const UDMXMVRGroupObjectNode * UDMXMVRParametricObjectNodeBase::GetGroup() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869647)

Комментарий исходника

```
Returns the Group this Node resides in, or null if not in a Group
```

<a id="sym-870288"></a>

## UDMXMVRParametricObjectNodeBase::GetTransformAbsolute

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRParametricObjectNodeBase.h, строка 46 · prototype

```
FTransform UDMXMVRParametricObjectNodeBase::GetTransformAbsolute() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869648)

Комментарий исходника

```
Gets the Transform in the absolute coordinate system
```

<a id="sym-870289"></a>

## UDMXMVRParametricObjectNodeBase::SetTransformAbsolute

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRParametricObjectNodeBase.h, строка 49 · prototype

```
void UDMXMVRParametricObjectNodeBase::SetTransformAbsolute(FTransform NewTransform)
```

[Разбор связанной реализации](symbols-0870.md#sym-869649)

Комментарий исходника

```
Sets the Transform in the absolute coordinate system
```

<a id="sym-870290"></a>

## UDMXMVRRootNode::UDMXMVRRootNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRRootNode.h, строка 32 · prototype

```
UDMXMVRRootNode::UDMXMVRRootNode()
```

[Разбор связанной реализации](symbols-0870.md#sym-869650)

Комментарий исходника

```
Constructor
```

<a id="sym-870291"></a>

## UDMXMVRRootNode::InitializeFromGeneralSceneDescriptionXml

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRRootNode.h, строка 39 · prototype

```
bool UDMXMVRRootNode::InitializeFromGeneralSceneDescriptionXml(const TSharedRef<FXmlFile> & GeneralSceneDescriptionXml)
```

[Разбор связанной реализации](symbols-0870.md#sym-869651)

Комментарий исходника

```
Initializes the Object and its children from a General Scene Description Xml File. 
Does not merge, clears previous entries. 
Returns false if not a valid MVR General Scene Description Xml
```

<a id="sym-870292"></a>

## UDMXMVRRootNode::CreateXmlFile

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRRootNode.h, строка 42 · prototype

```
TSharedPtr<FXmlFile> UDMXMVRRootNode::CreateXmlFile()
```

[Разбор связанной реализации](symbols-0870.md#sym-869652)

Комментарий исходника

```
Creates a DMX Xml Node as per MVR standard, returns nullptr if the Xml File cannot be created.
```

<a id="sym-870293"></a>

## UDMXMVRRootNode::GetFixtureNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRRootNode.h, строка 45 · prototype

```
void UDMXMVRRootNode::GetFixtureNodes(TArray<UDMXMVRFixtureNode * > & OutFixtureNodes) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869653)

Комментарий исходника

```
Returns the Fixture Nodes contained in this Layer. Note, does not clear the array.
```

<a id="sym-870294"></a>

## UDMXMVRRootNode::GetOrCreateFirstChildListNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRRootNode.h, строка 48 · prototype

```
UDMXMVRChildListNode & UDMXMVRRootNode::GetOrCreateFirstChildListNode()
```

[Разбор связанной реализации](symbols-0870.md#sym-869654)

Комментарий исходника

```
Returns the first Child List Node in the Scene
```

<a id="sym-870295"></a>

## UDMXMVRRootNode::FindParametricObjectNodeByUUID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRRootNode.h, строка 51 · prototype

```
TObjectPtr<UDMXMVRParametricObjectNodeBase> * UDMXMVRRootNode::FindParametricObjectNodeByUUID(const FGuid & UUID) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869655)

Комментарий исходника

```
Returns a pointer ot the Parametric Object Node that corresponds to the UUID, or nullptr if there is no corresponding Parametric Object Node
```

<a id="sym-870296"></a>

## UDMXMVRRootNode::RemoveParametricObjectNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRRootNode.h, строка 54 · prototype

```
bool UDMXMVRRootNode::RemoveParametricObjectNode(UDMXMVRParametricObjectNodeBase * ParametricObjectNode)
```

[Разбор связанной реализации](symbols-0870.md#sym-869656)

Комментарий исходника

```
Removes the Parametric Object Node from the General Scene Description. Returns true if the Node was removed.
```

<a id="sym-870297"></a>

## UDMXMVRRootNode::GetSceneNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRRootNode.h, строка 57 · function

```
UDMXMVRSceneNode * UDMXMVRRootNode::GetSceneNode() const
```

AST · строки 57–57

```
57 Возвращает SceneNode
```

<a id="sym-870298"></a>

## UDMXMVRSceneNode::UDMXMVRSceneNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRSceneNode.h, строка 27 · prototype

```
UDMXMVRSceneNode::UDMXMVRSceneNode()
```

[Разбор связанной реализации](symbols-0870.md#sym-869657)

Комментарий исходника

```
Constructor
```

<a id="sym-870299"></a>

## UDMXMVRSceneNode::InitializeFromSceneXmlNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRSceneNode.h, строка 30 · prototype

```
void UDMXMVRSceneNode::InitializeFromSceneXmlNode(const FXmlNode & SceneXmlNode)
```

[Разбор связанной реализации](symbols-0870.md#sym-869658)

Комментарий исходника

```
Initializes the Scene Node andd its Children from a Scene Xml Node. Does not merge, clears previous entries.
```

<a id="sym-870300"></a>

## UDMXMVRSceneNode::CreateXmlNodeInParent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRSceneNode.h, строка 33 · prototype

```
void UDMXMVRSceneNode::CreateXmlNodeInParent(FXmlNode & ParentNode) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869659)

Комментарий исходника

```
Creates a DMX Xml Node as per MVR standard in parent, or logs warnings if no compliant Node can be created.
```

<a id="sym-870301"></a>

## UDMXMVRSceneNode::GetLayersNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRSceneNode.h, строка 36 · function

```
UDMXMVRLayersNode * UDMXMVRSceneNode::GetLayersNode() const
```

AST · строки 36–36

```
36 Возвращает LayersNode
```

<a id="sym-870302"></a>

## UDMXMVRUnrealEngineDataNode::CreateXmlNodeInParent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRUnrealEngineDataNode.h, строка 24 · prototype

```
void UDMXMVRUnrealEngineDataNode::CreateXmlNodeInParent(FXmlNode & ParentNode) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869660)

Комментарий исходника

```
Creates a DMX Xml Node as per MVR standard in parent, or logs warnings if no compliant Node can be created.
```

<a id="sym-870303"></a>

## UDMXMVRUserDataNode::UDMXMVRUserDataNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRUserDataNode.h, строка 24 · prototype

```
UDMXMVRUserDataNode::UDMXMVRUserDataNode()
```

[Разбор связанной реализации](symbols-0870.md#sym-869661)

Комментарий исходника

```
Constructor
```

<a id="sym-870304"></a>

## UDMXMVRUserDataNode::CreateXmlNodeInParent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/MVR/Types/DMXMVRUserDataNode.h, строка 27 · prototype

```
void UDMXMVRUserDataNode::CreateXmlNodeInParent(FXmlNode & ParentNode) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869662)

Комментарий исходника

```
Creates a DMX Xml Node as per MVR standard in parent, or logs warnings if no compliant Node can be created.
```

<a id="sym-870305"></a>

## UDMXModulator::Modulate

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Modulators/DMXModulator.h, строка 28 · prototype

```
void UDMXModulator::Modulate(UDMXEntityFixturePatch * FixturePatch,const TMap<FDMXAttributeName,float> & InNormalizedAttributeValues,TMap<FDMXAttributeName,float> & OutNormalizedAttributeValues)
```

Явное объявление · строки 28–28

```
28 Событие UDMXModulator::Modulate допускает переопределение в Blueprint. Нативная точка реализации — Modulate_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0871.md#sym-870306)

<a id="sym-870306"></a>

## UDMXModulator::Modulate_Implementation

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Modulators/DMXModulator.h, строка 29 · function

```
void UDMXModulator::Modulate_Implementation(UDMXEntityFixturePatch * FixturePatch,const TMap<FDMXAttributeName,float> & InNormalizedAttributeValues,TMap<FDMXAttributeName,float> & OutNormalizedAttributeValues)
```

Границы Ctags · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-870307"></a>

## UDMXModulator::ModulateMatrix

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Modulators/DMXModulator.h, строка 32 · prototype

```
void UDMXModulator::ModulateMatrix(UDMXEntityFixturePatch * FixturePatch,const TArray<FDMXNormalizedAttributeValueMap> & InNormalizedMatrixAttributeValues,TArray<FDMXNormalizedAttributeValueMap> & OutNormalizedMatrixAttributeValues)
```

Явное объявление · строки 32–32

```
32 Событие UDMXModulator::ModulateMatrix допускает переопределение в Blueprint. Нативная точка реализации — ModulateMatrix_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0871.md#sym-870308)

<a id="sym-870308"></a>

## UDMXModulator::ModulateMatrix_Implementation

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Modulators/DMXModulator.h, строка 33 · function

```
void UDMXModulator::ModulateMatrix_Implementation(UDMXEntityFixturePatch * FixturePatch,const TArray<FDMXNormalizedAttributeValueMap> & InNormalizedMatrixAttributeValues,TArray<FDMXNormalizedAttributeValueMap> & OutNormalizedMatrixAttributeValues)
```

Границы Ctags · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-870309"></a>

## FDMXFixtureFunctionChannel::IsCellFunction

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 47 · function

```
bool FDMXFixtureFunctionChannel::IsCellFunction() const
```

AST · строки 47–47

```
47 Возвращает CellCoordinate.X != -1 && CellCoordinate.Y != -1
```

<a id="sym-870310"></a>

## FDMXFixturePatchChannel::SetFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 74 · prototype

```
void FDMXFixturePatchChannel::SetFixturePatch(UDMXEntityFixturePatch * InPatch)
```

[Разбор связанной реализации](symbols-0870.md#sym-869684)

<a id="sym-870311"></a>

## FDMXFixturePatchChannel::UpdateNumberOfChannels

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 77 · prototype

```
void FDMXFixturePatchChannel::UpdateNumberOfChannels(bool bResetDefaultValues=false)
```

[Разбор связанной реализации](symbols-0870.md#sym-869685)

Комментарий исходника

```
Makes sure the number of Float Channels matches the number of functions in the selected Patch mode
```

<a id="sym-870312"></a>

## FDMXCachedFunctionChannelInfo::FDMXCachedFunctionChannelInfo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 95 · prototype

```
FDMXCachedFunctionChannelInfo::FDMXCachedFunctionChannelInfo()
```

Явное объявление · строки 95–95

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-870313"></a>

## FDMXCachedFunctionChannelInfo::FDMXCachedFunctionChannelInfo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 97 · prototype

```
FDMXCachedFunctionChannelInfo::FDMXCachedFunctionChannelInfo(const TArray<FDMXFixturePatchChannel> & FixturePatchChannels,int32 InPatchChannelIndex,int32 InFunctionChannelIndex)
```

[Разбор связанной реализации](symbols-0870.md#sym-869686)

<a id="sym-870314"></a>

## FDMXCachedFunctionChannelInfo::TryGetFunctionChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 100 · prototype

```
const FDMXFixtureFunctionChannel * FDMXCachedFunctionChannelInfo::TryGetFunctionChannel(const TArray<FDMXFixturePatchChannel> & FixturePatchChannels) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869689)

Комментарий исходника

```
Returns the function channel, or nullptr if it got moved or deleted
```

<a id="sym-870315"></a>

## FDMXCachedFunctionChannelInfo::NeedsInitialization

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 102 · function

```
bool FDMXCachedFunctionChannelInfo::NeedsInitialization() const
```

AST · строки 102–102

```
102 Возвращает bNeedsInitialization
```

<a id="sym-870316"></a>

## FDMXCachedFunctionChannelInfo::NeedsEvaluation

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 104 · function

```
bool FDMXCachedFunctionChannelInfo::NeedsEvaluation() const
```

AST · строки 104–104

```
104 Возвращает bNeedsEvaluation
```

<a id="sym-870317"></a>

## FDMXCachedFunctionChannelInfo::GetUniverseID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 106 · function

```
int32 FDMXCachedFunctionChannelInfo::GetUniverseID() const
```

AST · строки 106–106

```
106 Возвращает UniverseID
```

<a id="sym-870318"></a>

## FDMXCachedFunctionChannelInfo::GetStartingChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 108 · function

```
int32 FDMXCachedFunctionChannelInfo::GetStartingChannel() const
```

AST · строки 108–108

```
108 Возвращает StartingChannel
```

<a id="sym-870319"></a>

## FDMXCachedFunctionChannelInfo::GetSignalFormat

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 110 · function

```
EDMXFixtureSignalFormat FDMXCachedFunctionChannelInfo::GetSignalFormat() const
```

AST · строки 110–110

```
110 Возвращает SignalFormat
```

<a id="sym-870320"></a>

## FDMXCachedFunctionChannelInfo::ShouldUseLSBMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 112 · function

```
bool FDMXCachedFunctionChannelInfo::ShouldUseLSBMode() const
```

AST · строки 112–112

```
112 Возвращает bLSBMode
```

<a id="sym-870321"></a>

## FDMXCachedFunctionChannelInfo::GetMatrixCellChannelsAbsoluteNoSorting

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 119 · prototype

```
void FDMXCachedFunctionChannelInfo::GetMatrixCellChannelsAbsoluteNoSorting(UDMXEntityFixturePatch * FixturePatch,const FIntPoint & CellCoordinate,TMap<FName,int32> & OutAttributeToAbsoluteChannelMap) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869690)

Комментарий исходника

```
Gets the cell channels, but unlike subsystem's methods doesn't sort channels by pixel mapping distribution.
If the cell coordinate would be sorted here, it would be sorted on receive again causing doubly sorting.
```

<a id="sym-870322"></a>

## UMovieSceneDMXLibrarySection::UMovieSceneDMXLibrarySection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 150 · prototype

```
UMovieSceneDMXLibrarySection::UMovieSceneDMXLibrarySection()
```

[Разбор связанной реализации](symbols-0870.md#sym-869691)

<a id="sym-870323"></a>

## UMovieSceneDMXLibrarySection::Serialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 154 · prototype

```
void UMovieSceneDMXLibrarySection::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0870.md#sym-869692)

Комментарий исходника

```
Begin UObject interface
```

<a id="sym-870324"></a>

## UMovieSceneDMXLibrarySection::PostLoad

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 155 · prototype

```
void UMovieSceneDMXLibrarySection::PostLoad()
```

[Разбор связанной реализации](symbols-0870.md#sym-869693)

<a id="sym-870325"></a>

## UMovieSceneDMXLibrarySection::PostEditImport

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 156 · prototype

```
void UMovieSceneDMXLibrarySection::PostEditImport()
```

[Разбор связанной реализации](symbols-0870.md#sym-869694)

<a id="sym-870326"></a>

## UMovieSceneDMXLibrarySection::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 158 · prototype

```
void UMovieSceneDMXLibrarySection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0870.md#sym-869695)

<a id="sym-870327"></a>

## UMovieSceneDMXLibrarySection::RefreshChannels

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 163 · prototype

```
void UMovieSceneDMXLibrarySection::RefreshChannels()
```

[Разбор связанной реализации](symbols-0870.md#sym-869696)

Комментарий исходника

```
Refreshes the channels. Useful e.g. when underlying DMX Library changes
```

<a id="sym-870328"></a>

## UMovieSceneDMXLibrarySection::AddFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 177 · prototype

```
void UMovieSceneDMXLibrarySection::AddFixturePatch(UDMXEntityFixturePatch * InPatch)
```

[Разбор связанной реализации](symbols-0870.md#sym-869697)

Комментарий исходника

```
Adds a single patch to the section
```

<a id="sym-870329"></a>

## UMovieSceneDMXLibrarySection::AddFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 181 · prototype

```
void UMovieSceneDMXLibrarySection::AddFixturePatches(const TArray<FDMXEntityFixturePatchRef> & InFixturePatchRefs)
```

[Разбор связанной реализации](symbols-0870.md#sym-869698)

Комментарий исходника

```
Adds all patches to the secion
```

<a id="sym-870330"></a>

## UMovieSceneDMXLibrarySection::RemoveFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 185 · prototype

```
void UMovieSceneDMXLibrarySection::RemoveFixturePatch(UDMXEntityFixturePatch * InPatch)
```

[Разбор связанной реализации](symbols-0870.md#sym-869699)

Комментарий исходника

```
Remove all Functions of a Fixture Patch
```

<a id="sym-870331"></a>

## UMovieSceneDMXLibrarySection::RemoveFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 188 · prototype

```
void UMovieSceneDMXLibrarySection::RemoveFixturePatch(const FName & InPatchName)
```

[Разбор связанной реализации](symbols-0870.md#sym-869701)

Комментарий исходника

```
Remove all Functions of a Fixture Patch, searching it by name
```

<a id="sym-870332"></a>

## UMovieSceneDMXLibrarySection::ContainsFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 192 · prototype

```
bool UMovieSceneDMXLibrarySection::ContainsFixturePatch(UDMXEntityFixturePatch * InPatch) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869702)

Комментарий исходника

```
Check if this Section animates a Fixture Patch's Functions
```

<a id="sym-870333"></a>

## UMovieSceneDMXLibrarySection::SetFixturePatchActiveMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 196 · prototype

```
void UMovieSceneDMXLibrarySection::SetFixturePatchActiveMode(UDMXEntityFixturePatch * InPatch,int32 InActiveMode)
```

[Разбор связанной реализации](symbols-0870.md#sym-869704)

Комментарий исходника

```
Sets the active mode for a Fixture Patch
```

<a id="sym-870334"></a>

## UMovieSceneDMXLibrarySection::ToggleFixturePatchChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 203 · prototype

```
void UMovieSceneDMXLibrarySection::ToggleFixturePatchChannel(UDMXEntityFixturePatch * InPatch,int32 InChannelIndex)
```

[Разбор связанной реализации](symbols-0870.md#sym-869705)

Комментарий исходника

```
Toggle the visibility and evaluation of a Fixture Patch's Function.
When invisible, the Function won't send its data to DMX Protocol.
```

<a id="sym-870335"></a>

## UMovieSceneDMXLibrarySection::ToggleFixturePatchChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 210 · prototype

```
void UMovieSceneDMXLibrarySection::ToggleFixturePatchChannel(const FName & InPatchName,const FName & InChannelName)
```

[Разбор связанной реализации](symbols-0870.md#sym-869706)

Комментарий исходника

```
Toggle the visibility and evaluation of a Fixture Patch's Function searching
both the Patch and Function by name.
When invisible, the Function won't send its data to DMX Protocol.
```

<a id="sym-870336"></a>

## UMovieSceneDMXLibrarySection::GetFixturePatchChannelEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 214 · prototype

```
bool UMovieSceneDMXLibrarySection::GetFixturePatchChannelEnabled(UDMXEntityFixturePatch * InPatch,int32 InChannelIndex) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869707)

Комментарий исходника

```
Returns whether a Fixture Patch's Function curve channel is currently enabled
```

<a id="sym-870337"></a>

## UMovieSceneDMXLibrarySection::GetFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 218 · prototype

```
TArray<UDMXEntityFixturePatch * > UMovieSceneDMXLibrarySection::GetFixturePatches() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869708)

Комментарий исходника

```
Get a list of the Fixture Patches being animated by this Section
```

<a id="sym-870338"></a>

## UMovieSceneDMXLibrarySection::GetPatchChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 221 · prototype

```
FDMXFixturePatchChannel * UMovieSceneDMXLibrarySection::GetPatchChannel(UDMXEntityFixturePatch * Patch)
```

[Разбор связанной реализации](symbols-0870.md#sym-869709)

Комментарий исходника

```
Returns the channel for specified patch or nullptr if the patch is not in use
```

<a id="sym-870339"></a>

## UMovieSceneDMXLibrarySection::GetNumPatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 225 · function

```
int32 UMovieSceneDMXLibrarySection::GetNumPatches() const
```

Возвращает результат FixturePatchChannels.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–225

```
225 Возвращает FixturePatchChannels.Num()
```

<a id="sym-870340"></a>

## UMovieSceneDMXLibrarySection::GetFixturePatchChannels

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 227 · function

```
const TArray<FDMXFixturePatchChannel> & UMovieSceneDMXLibrarySection::GetFixturePatchChannels() const
```

Границы Ctags · строки 227–227

```
227 Возвращает FixturePatchChannels
```

<a id="sym-870341"></a>

## UMovieSceneDMXLibrarySection::GetMutableFixturePatchChannels

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 229 · function

```
TArray<FDMXFixturePatchChannel> & UMovieSceneDMXLibrarySection::GetMutableFixturePatchChannels()
```

Границы Ctags · строки 229–229

```
229 Возвращает FixturePatchChannels
```

<a id="sym-870342"></a>

## UMovieSceneDMXLibrarySection::SetIsRecording

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 235 · function

```
void UMovieSceneDMXLibrarySection::SetIsRecording(bool bNewState)
```

Выполняет присваивание bIsRecording из bNewState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 235–235

```
235 Записывает в bIsRecording значение bNewState
```

<a id="sym-870343"></a>

## UMovieSceneDMXLibrarySection::GetIsRecording

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 241 · function

```
bool UMovieSceneDMXLibrarySection::GetIsRecording() const
```

AST · строки 241–241

```
241 Возвращает bIsRecording
```

<a id="sym-870344"></a>

## UMovieSceneDMXLibrarySection::RebuildPlaybackCache

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 244 · prototype

```
void UMovieSceneDMXLibrarySection::RebuildPlaybackCache() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869711)

Комментарий исходника

```
Precaches data for playback
```

<a id="sym-870345"></a>

## UMovieSceneDMXLibrarySection::EvaluateAndSendDMX

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 247 · prototype

```
void UMovieSceneDMXLibrarySection::EvaluateAndSendDMX(const FFrameTime & InFrameTime) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869712)

Комментарий исходника

```
Evaluates DMX at given fame time and sends it
```

<a id="sym-870346"></a>

## UMovieSceneDMXLibrarySection::SendDMXForChannelsToInitialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 251 · prototype

```
void UMovieSceneDMXLibrarySection::SendDMXForChannelsToInitialize() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869713)

Комментарий исходника

```
Sends DMX for channels that need initialization (one time evaluation) only
```

<a id="sym-870347"></a>

## UMovieSceneDMXLibrarySection::UpdateChannelProxy

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibrarySection.h, строка 254 · prototype

```
void UMovieSceneDMXLibrarySection::UpdateChannelProxy(bool bResetDefaultChannelValues=false)
```

[Разбор связанной реализации](symbols-0870.md#sym-869714)

Комментарий исходника

```
Update the displayed Patches and Function channels in the section
```

<a id="sym-870348"></a>

## FMovieSceneDMXLibraryTemplate::FMovieSceneDMXLibraryTemplate

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibraryTemplate.h, строка 25 · function

```
FMovieSceneDMXLibraryTemplate::FMovieSceneDMXLibraryTemplate()
```

AST · строки 25–25

```
25 Инициализирует — : Section(nullptr)
25 Пустое тело функции.
```

<a id="sym-870349"></a>

## FMovieSceneDMXLibraryTemplate::FMovieSceneDMXLibraryTemplate

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibraryTemplate.h, строка 26 · prototype

```
FMovieSceneDMXLibraryTemplate::FMovieSceneDMXLibraryTemplate(const UMovieSceneDMXLibrarySection & InSection)
```

[Разбор связанной реализации](symbols-0870.md#sym-869726)

<a id="sym-870350"></a>

## FMovieSceneDMXLibraryTemplate::SetupOverrides

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibraryTemplate.h, строка 29 · function

```
void FMovieSceneDMXLibraryTemplate::SetupOverrides()
```

Передаёт управление EnableOverrides с аргументами RequiresSetupFlag. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает EnableOverrides(RequiresSetupFlag)
```

<a id="sym-870351"></a>

## FMovieSceneDMXLibraryTemplate::GetScriptStructImpl

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibraryTemplate.h, строка 34 · function

```
UScriptStruct & FMovieSceneDMXLibraryTemplate::GetScriptStructImpl() const
```

Границы Ctags · строки 34–34

```
34 Возвращает *StaticStruct()
```

<a id="sym-870352"></a>

## FMovieSceneDMXLibraryTemplate::Setup

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibraryTemplate.h, строка 35 · prototype

```
void FMovieSceneDMXLibraryTemplate::Setup(FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869727)

<a id="sym-870353"></a>

## FMovieSceneDMXLibraryTemplate::Evaluate

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibraryTemplate.h, строка 36 · prototype

```
void FMovieSceneDMXLibraryTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869728)

<a id="sym-870354"></a>

## UMovieSceneDMXLibraryTrack::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibraryTrack.h, строка 23 · function

```
UDMXLibrary * UMovieSceneDMXLibraryTrack::GetDMXLibrary() const
```

AST · строки 23–23

```
23 Возвращает Library
```

<a id="sym-870355"></a>

## UMovieSceneDMXLibraryTrack::SetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibraryTrack.h, строка 24 · prototype

```
void UMovieSceneDMXLibraryTrack::SetDMXLibrary(UDMXLibrary * InLibrary)
```

[Разбор связанной реализации](symbols-0870.md#sym-869730)

<a id="sym-870356"></a>

## UMovieSceneDMXLibraryTrack::UMovieSceneDMXLibraryTrack

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibraryTrack.h, строка 27 · prototype

```
UMovieSceneDMXLibraryTrack::UMovieSceneDMXLibraryTrack()
```

[Разбор связанной реализации](symbols-0870.md#sym-869731)

<a id="sym-870357"></a>

## UMovieSceneDMXLibraryTrack::CreateNewSection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibraryTrack.h, строка 30 · prototype

```
UMovieSceneSection * UMovieSceneDMXLibraryTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0870.md#sym-869732)

Комментарий исходника

```
~Begin UMovieSceneTrack Interface
```

<a id="sym-870358"></a>

## UMovieSceneDMXLibraryTrack::AddSection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibraryTrack.h, строка 31 · prototype

```
void UMovieSceneDMXLibraryTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0870.md#sym-869733)

<a id="sym-870359"></a>

## UMovieSceneDMXLibraryTrack::RemoveSection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibraryTrack.h, строка 32 · prototype

```
void UMovieSceneDMXLibraryTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0870.md#sym-869734)

<a id="sym-870360"></a>

## UMovieSceneDMXLibraryTrack::RemoveSectionAt

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibraryTrack.h, строка 33 · prototype

```
void UMovieSceneDMXLibraryTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0870.md#sym-869735)

<a id="sym-870361"></a>

## UMovieSceneDMXLibraryTrack::GetAllSections

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibraryTrack.h, строка 34 · prototype

```
const TArray<UMovieSceneSection * > & UMovieSceneDMXLibraryTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869736)

<a id="sym-870362"></a>

## UMovieSceneDMXLibraryTrack::IsEmpty

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibraryTrack.h, строка 35 · prototype

```
bool UMovieSceneDMXLibraryTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869737)

<a id="sym-870363"></a>

## UMovieSceneDMXLibraryTrack::HasSection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibraryTrack.h, строка 36 · prototype

```
bool UMovieSceneDMXLibraryTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869738)

<a id="sym-870364"></a>

## UMovieSceneDMXLibraryTrack::RemoveAllAnimationData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibraryTrack.h, строка 37 · prototype

```
void UMovieSceneDMXLibraryTrack::RemoveAllAnimationData()
```

[Разбор связанной реализации](symbols-0870.md#sym-869739)

<a id="sym-870365"></a>

## UMovieSceneDMXLibraryTrack::SupportsType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibraryTrack.h, строка 38 · prototype

```
bool UMovieSceneDMXLibraryTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869740)

<a id="sym-870366"></a>

## UMovieSceneDMXLibraryTrack::SupportsMultipleRows

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibraryTrack.h, строка 39 · prototype

```
bool UMovieSceneDMXLibraryTrack::SupportsMultipleRows() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869741)

<a id="sym-870367"></a>

## UMovieSceneDMXLibraryTrack::CreateTemplateForSection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Sequencer/MovieSceneDMXLibraryTrack.h, строка 40 · prototype

```
FMovieSceneEvalTemplatePtr UMovieSceneDMXLibraryTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869742)

<a id="sym-870368"></a>

## ADMXFixtureActor::ADMXFixtureActor

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActor.cpp, строка 15 · function

```
ADMXFixtureActor::ADMXFixtureActor()
```

AST · строки 15–53

```
17 Записывает в Base значение CreateDefaultSubobject<USceneComponent>(TEXT("Base"))
18 Записывает в RootComponent значение Base
20 Записывает в Yoke значение CreateDefaultSubobject<USceneComponent>(TEXT("Yoke"))
21 Вызывает Yoke->SetupAttachment(Base)
23 Записывает в Head значение CreateDefaultSubobject<USceneComponent>(TEXT("Head"))
24 Вызывает Head->SetupAttachment(Yoke)
26 Записывает в PointLight значение CreateDefaultSubobject<UPointLightComponent>(TEXT("Fixture PointLight"))
27 Вызывает PointLight->SetupAttachment(Head)
28 Вызывает PointLight->SetCastShadows(false)
29 Записывает в PointLight->bAffectsWorld значение false
31 Записывает в SpotLight значение CreateDefaultSubobject<USpotLightComponent>(TEXT("Fixture SpotLight"))
32 Вызывает SpotLight->SetupAttachment(Head)
33 Вызывает SpotLight->SetCastShadows(false)
34 Записывает в SpotLight->bAffectsWorld значение true
36 Записывает в OcclusionDirection значение CreateDefaultSubobject<UArrowComponent>(TEXT("Occlusion"))
37 Вызывает OcclusionDirection->SetupAttachment(Head)
40 Записывает в LightIntensityMax значение 2000
41 Записывает в LightDistanceMax значение 1000
42 Записывает в LightColorTemp значение 6500
43 Записывает в SpotlightIntensityScale значение 1.0f
44 Записывает в PointlightIntensityScale значение 1.0f
45 Записывает в LightCastShadow значение false
46 Записывает в UseDynamicOcclusion значение false
47 Записывает в LensRadius значение 10.0f
48 Записывает в QualityLevel значение EDMXFixtureQualityLevel::HighQuality
49 Записывает в ZoomQuality значение 1.0f
50 Записывает в BeamQuality значение 1.0f
51 Записывает в DisableLights значение false
52 Записывает в HasBeenInitialized значение false
```

<a id="sym-870369"></a>

## ADMXFixtureActor::OnMVRGetSupportedDMXAttributes_Implementation

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActor.cpp, строка 55 · function

```
void ADMXFixtureActor::OnMVRGetSupportedDMXAttributes_Implementation(TArray<FName> & OutAttributeNames,TArray<FName> & OutMatrixAttributeNames) const
```

AST · строки 55–64

```
57 Перебор — for (UDMXFixtureComponent* DMXFixtureComponent : TInlineComponentArray<UDMXFixtureComponent*>(this))
59   Объявляет — TArray<FName> SupportedAttributeNamesOfComponent;
60   Вызывает DMXFixtureComponent->GetSupportedDMXAttributes(SupportedAttributeNamesOfComponent)
62   Вызывает OutAttributeNames.Append(SupportedAttributeNamesOfComponent)
```

<a id="sym-870370"></a>

## ADMXFixtureActor::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActor.cpp, строка 67 · function

```
void ADMXFixtureActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 67–75

```
69 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
71 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
73   Вызывает FeedFixtureData()
```

<a id="sym-870371"></a>

## ADMXFixtureActor::InitializeFixture

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActor.cpp, строка 78 · function

```
void ADMXFixtureActor::InitializeFixture(UStaticMeshComponent * StaticMeshLens,UStaticMeshComponent * StaticMeshBeam)
```

AST · строки 78–126

```
80 Вызывает GetComponents(StaticMeshComponents)
83 Записывает в DynamicMaterialLens значение UMaterialInstanceDynamic::Create(LensMaterialInstance, nullptr)
84 Записывает в DynamicMaterialBeam значение UMaterialInstanceDynamic::Create(BeamMaterialInstance, nullptr)
85 Записывает в DynamicMaterialSpotLight значение UMaterialInstanceDynamic::Create(SpotLightMaterialInstance, nullptr)
86 Записывает в DynamicMaterialPointLight значение UMaterialInstanceDynamic::Create(PointLightMaterialInstance, nullptr)
89 Если (StaticMeshLens)
95   Объявляет — FBoxSphereBounds Bounds = StaticMeshLens->Bounds;
96   Записывает в LensRadius значение Bounds.SphereRadius * 0.9f
100 Вызывает FeedFixtureData()
103 Если (StaticMeshLens)
105   Вызывает StaticMeshLens->SetMaterial(0, DynamicMaterialLens)
109 Если (StaticMeshBeam)
111   Вызывает StaticMeshBeam->SetMaterial(0, DynamicMaterialBeam)
112   Вызывает StaticMeshBeam->SetWorldScale3D(FVector(1, 1, 1))
116 Вызывает SpotLight->SetMaterial(0, DynamicMaterialSpotLight)
117 Вызывает PointLight->SetMaterial(0, DynamicMaterialPointLight)
120 Перебор — for (UDMXFixtureComponent* DMXComponent : TInlineComponentArray<UDMXFixtureComponent*>(this))
122   Вызывает DMXComponent->Initialize()
125 Записывает в HasBeenInitialized значение true
```

<a id="sym-870372"></a>

## ADMXFixtureActor::UpdateSpotLightIntensity

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActor.cpp, строка 128 · function

```
void ADMXFixtureActor::UpdateSpotLightIntensity()
```

AST · строки 128–133

```
130 Объявляет — const float SterdianRatio = UE_PI * 2.f * (1.f - SpotLight->GetCosHalfConeAngle());
132 Вызывает SpotLight->SetIntensity(LightIntensityMax * SpotlightIntensityScale * (1.f / SterdianRatio))
```

<a id="sym-870373"></a>

## ADMXFixtureActor::FeedFixtureData

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActor.cpp, строка 135 · function

```
void ADMXFixtureActor::FeedFixtureData()
```

AST · строки 135–189

```
139 Выбор ветви — switch (QualityLevel)
141   Ветка (EDMXFixtureQualityLevel::LowQuality)
142     Записывает в ZoomQuality значение 1.0f
143     Записывает в BeamQuality значение 4.0f
144     Выходит из ближайшего цикла или switch — break;
145   Ветка (EDMXFixtureQualityLevel::MediumQuality)
146     Записывает в ZoomQuality значение 1.0f
147     Записывает в BeamQuality значение 2.0f
148     Выходит из ближайшего цикла или switch — break;
149   Ветка (EDMXFixtureQualityLevel::HighQuality)
150     Записывает в ZoomQuality значение 1.0f
151     Записывает в BeamQuality значение 1.0f
152     Выходит из ближайшего цикла или switch — break;
153   Ветка (EDMXFixtureQualityLevel::UltraQuality)
154     Записывает в ZoomQuality значение 2.0f
155     Записывает в BeamQuality значение 0.33f
156     Выходит из ближайшего цикла или switch — break;
160 Если (QualityLevel == EDMXFixtureQualityLevel::Custom)
162   Записывает в ZoomQuality значение FMath::Clamp(ZoomQuality, 1.0f, 4.0f)
163   Записывает в BeamQuality значение FMath::Clamp(BeamQuality, 0.2f, 4.0f)
166 Если (DynamicMaterialBeam)
168   Вызывает DynamicMaterialBeam->SetScalarParameterValue("DMX Quality Level", BeamQuality)
169   Вызывает DynamicMaterialBeam->SetScalarParameterValue("DMX Max Light Distance", LightDistanceMax)
170   Вызывает DynamicMaterialBeam->SetScalarParameterValue("DMX Max Light Intensity", LightIntensityMax * SpotlightIntensityScale)
173 Если (DynamicMaterialLens)
175   Вызывает DynamicMaterialLens->SetScalarParameterValue("DMX Max Light Intensity", LightIntensityMax * SpotlightIntensityScale)
176   Вызывает DynamicMaterialBeam->SetScalarParameterValue("DMX Lens Radius", LensRadius)
180 Вызывает UpdateSpotLightIntensity()
181 Вызывает SpotLight->SetTemperature(LightColorTemp)
182 Вызывает SpotLight->SetCastShadows(LightCastShadow)
183 Вызывает SpotLight->SetAttenuationRadius(LightDistanceMax)
185 Вызывает PointLight->SetIntensity(LightIntensityMax * PointlightIntensityScale)
186 Вызывает PointLight->SetTemperature(LightColorTemp)
187 Вызывает PointLight->SetCastShadows(LightCastShadow)
188 Вызывает PointLight->SetAttenuationRadius(LightDistanceMax)
```

<a id="sym-870374"></a>

## ADMXFixtureActor::SetLightIntensityMax

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActor.cpp, строка 191 · function

```
void ADMXFixtureActor::SetLightIntensityMax(float NewLightIntensityMax)
```

AST · строки 191–207

```
193 Записывает в LightIntensityMax значение NewLightIntensityMax
195 Если (DynamicMaterialBeam)
197   Вызывает DynamicMaterialBeam->SetScalarParameterValue("DMX Max Light Intensity", LightIntensityMax * SpotlightIntensityScale)
200 Если (DynamicMaterialLens)
202   Вызывает DynamicMaterialLens->SetScalarParameterValue("DMX Max Light Intensity", LightIntensityMax * SpotlightIntensityScale)
205 Вызывает SpotLight->SetIntensity(LightIntensityMax * SpotlightIntensityScale)
206 Вызывает PointLight->SetIntensity(LightIntensityMax * PointlightIntensityScale)
```

<a id="sym-870375"></a>

## ADMXFixtureActor::SetLightDistanceMax

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActor.cpp, строка 209 · function

```
void ADMXFixtureActor::SetLightDistanceMax(float NewLightDistanceMax)
```

AST · строки 209–220

```
211 Записывает в LightDistanceMax значение NewLightDistanceMax
213 Если (DynamicMaterialBeam)
215   Вызывает DynamicMaterialBeam->SetScalarParameterValue("DMX Max Light Distance", LightDistanceMax)
218 Вызывает SpotLight->SetAttenuationRadius(LightDistanceMax)
219 Вызывает PointLight->SetAttenuationRadius(LightDistanceMax)
```

<a id="sym-870376"></a>

## ADMXFixtureActor::SetLightColorTemp

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActor.cpp, строка 222 · function

```
void ADMXFixtureActor::SetLightColorTemp(float NewLightColorTemp)
```

AST · строки 222–228

```
224 Записывает в LightColorTemp значение NewLightColorTemp
226 Вызывает SpotLight->SetTemperature(LightColorTemp)
227 Вызывает PointLight->SetTemperature(LightColorTemp)
```

<a id="sym-870377"></a>

## ADMXFixtureActor::SetSpotlightIntensityScale

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActor.cpp, строка 230 · function

```
void ADMXFixtureActor::SetSpotlightIntensityScale(float NewSpotlightIntensityScale)
```

AST · строки 230–245

```
232 Записывает в SpotlightIntensityScale значение NewSpotlightIntensityScale
234 Если (DynamicMaterialBeam)
236   Вызывает DynamicMaterialBeam->SetScalarParameterValue("DMX Max Light Intensity", LightIntensityMax * SpotlightIntensityScale)
239 Если (DynamicMaterialLens)
241   Вызывает DynamicMaterialLens->SetScalarParameterValue("DMX Max Light Intensity", LightIntensityMax * SpotlightIntensityScale)
244 Вызывает UpdateSpotLightIntensity()
```

<a id="sym-870378"></a>

## ADMXFixtureActor::SetPointlightIntensityScale

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActor.cpp, строка 247 · function

```
void ADMXFixtureActor::SetPointlightIntensityScale(float NewPointlightIntensityScale)
```

AST · строки 247–252

```
249 Записывает в PointlightIntensityScale значение NewPointlightIntensityScale
251 Вызывает PointLight->SetIntensity(LightIntensityMax * PointlightIntensityScale)
```

<a id="sym-870379"></a>

## ADMXFixtureActor::SetLightCastShadow

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActor.cpp, строка 254 · function

```
void ADMXFixtureActor::SetLightCastShadow(bool bLightShouldCastShadow)
```

AST · строки 254–260

```
256 Записывает в LightCastShadow значение bLightShouldCastShadow
258 Вызывает SpotLight->SetCastShadows(bLightShouldCastShadow)
259 Вызывает PointLight->SetCastShadows(bLightShouldCastShadow)
```

<a id="sym-870380"></a>

## ADMXFixtureActor::PushNormalizedValuesPerAttribute

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActor.cpp, строка 262 · function

```
void ADMXFixtureActor::PushNormalizedValuesPerAttribute(const FDMXNormalizedAttributeValueMap & ValuePerAttribute)
```

AST · строки 262–270

```
264 Вызывает SCOPE_CYCLE_COUNTER(STAT_FixtureActorPushNormalizedValuesPerAttribute)
266 Если (HasBeenInitialized)
268   Вызывает Super::PushNormalizedValuesPerAttribute(ValuePerAttribute)
```

<a id="sym-870381"></a>

## ADMXFixtureActorBase::ADMXFixtureActorBase

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActorBase.cpp, строка 14 · function

```
ADMXFixtureActorBase::ADMXFixtureActorBase()
```

AST · строки 14–23

```
16 Записывает в PrimaryActorTick.bCanEverTick значение true
18 Ветка препроцессора — #if WITH_EDITORONLY_DATA
19   Записывает в bRunConstructionScriptOnDrag значение false
22 Записывает в DMX значение CreateDefaultSubobject<UDMXComponent>(TEXT("DMX"))
```

<a id="sym-870382"></a>

## ADMXFixtureActorBase::InterpolateDMXComponents

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActorBase.cpp, строка 25 · function

```
void ADMXFixtureActorBase::InterpolateDMXComponents(float DeltaSeconds)
```

AST · строки 25–58

```
28 Объявляет — TInlineComponentArray<UDMXFixtureComponent*> DMXComponents;
29 Вызывает GetComponents<UDMXFixtureComponent>(DMXComponents)
31 Перебор — for (auto& DMXComponent : DMXComponents)
33   Если (DMXComponent->bIsEnabled && DMXComponent->bUseInterpolation && DMXComponent->IsRegistered())
35     Перебор — for (auto& Cell : DMXComponent->Cells)
37       Записывает в DMXComponent->CurrentCell значение &Cell
38       Перебор — for (auto& ChannelInterp : Cell.ChannelInterpolation)
40         Если (ChannelInterp.IsUpdating)
43           Вызывает ChannelInterp.Travel(DeltaSeconds)
46           Вызывает DMXComponent->InterpolateComponent(DeltaSeconds)
49           Если (ChannelInterp.IsInterpolationDone())
51             Вызывает ChannelInterp.EndInterpolation()
```

<a id="sym-870383"></a>

## ADMXFixtureActorBase::PushNormalizedValuesPerAttribute

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActorBase.cpp, строка 60 · function

```
void ADMXFixtureActorBase::PushNormalizedValuesPerAttribute(const FDMXNormalizedAttributeValueMap & ValuePerAttribute)
```

AST · строки 60–71

```
62 Вызывает SCOPE_CYCLE_COUNTER(STAT_BaseFixtureActorPushNormalizedValuesPerAttribute)
64 Перебор — for (UDMXFixtureComponent* DMXComponent : TInlineComponentArray<UDMXFixtureComponent*>(this))
66   Если (DMXComponent->bIsEnabled)
68     Вызывает DMXComponent->PushNormalizedValuesPerAttribute(ValuePerAttribute)
```

<a id="sym-870384"></a>

## __anon19bc42a80111::UpdateMatrixTexture

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActorMatrix.cpp, строка 25 · function

```
void __anon19bc42a80111::UpdateMatrixTexture(uint8 * MatrixData,UTexture2D * DynamicTexture,int32 MipIndex,uint32 NumRegions,const FUpdateTextureRegion2D & Region,uint32 SrcPitch,uint32 SrcBpp)
```

AST · строки 25–46

```
27 Если (DynamicTexture->GetResource())
29   Вызывает ENQUEUE_RENDER_COMMAND(UpdateTextureRegionsData)( [=](FRHICommandListImmediate& RHICmdList) { FTexture2DResource* Resource = (FTexture2DResource*)DynamicTexture->GetResource(); RHICmdList.UpdateTexture2D( Resource->GetTexture2DRHI(), MipIndex, Region, SrcPitch, MatrixData + Region.SrcY * SrcPitch + Region.SrcX * SrcBpp ); })
```

<a id="sym-870385"></a>

## __anon19bc42a80111::UpdateMatrixTexture::__anon19bc42a80202

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActorMatrix.cpp, строка 31 · function

```
__anon19bc42a80111::UpdateMatrixTexture::__anon19bc42a80202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 31–43

```
30 Захват лямбды — [=]
32 Объявляет — FTexture2DResource* Resource = (FTexture2DResource*)DynamicTexture->GetResource();
33 Вызывает RHICmdList.UpdateTexture2D( Resource->GetTexture2DRHI(), MipIndex, Region, SrcPitch, MatrixData + Region.SrcY * SrcPitch + Region.SrcX * SrcBpp )
```

<a id="sym-870386"></a>

## ADMXFixtureActorMatrix::ADMXFixtureActorMatrix

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActorMatrix.cpp, строка 49 · function

```
ADMXFixtureActorMatrix::ADMXFixtureActorMatrix()
```

AST · строки 49–65

```
51 Записывает в MatrixHead значение CreateDefaultSubobject<UProceduralMeshComponent>(TEXT("MatrixHead"))
52 Вызывает MatrixHead->SetupAttachment(Head)
54 Вызывает SpotLight->SetInnerConeAngle(65)
55 Вызывает SpotLight->SetOuterConeAngle(80)
57 Записывает в MatrixHeight значение 100
58 Записывает в MatrixWidth значение 100
59 Записывает в MatrixDepth значение 10
61 Записывает в NbrTextureRows значение 1
62 Записывает в XCells значение 1
63 Записывает в YCells значение 1
64 Записывает в MatrixDataSize значение 0
```

<a id="sym-870387"></a>

## ADMXFixtureActorMatrix::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActorMatrix.cpp, строка 68 · function

```
void ADMXFixtureActorMatrix::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 68–72

```
70 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
71 Вызывает FeedFixtureData()
```

<a id="sym-870388"></a>

## ADMXFixtureActorMatrix::OnMVRGetSupportedDMXAttributes_Implementation

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActorMatrix.cpp, строка 75 · function

```
void ADMXFixtureActorMatrix::OnMVRGetSupportedDMXAttributes_Implementation(TArray<FName> & OutAttributeNames,TArray<FName> & OutMatrixAttributeNames) const
```

AST · строки 75–105

```
77 Вызывает Super::OnMVRGetSupportedDMXAttributes_Implementation(OutAttributeNames, OutMatrixAttributeNames)
79 Перебор — for (UDMXFixtureComponent* DMXComponent : TInlineComponentArray<UDMXFixtureComponent*>(this))
81   Если (UDMXFixtureComponentColor* ColorComponent = Cast<UDMXFixtureComponentColor>(DMXComponent))
83     Вызывает OutMatrixAttributeNames.Add(ColorComponent->DMXChannel1.Name)
84     Вызывает OutMatrixAttributeNames.Add(ColorComponent->DMXChannel2.Name)
85     Вызывает OutMatrixAttributeNames.Add(ColorComponent->DMXChannel3.Name)
86     Вызывает OutMatrixAttributeNames.Add(ColorComponent->DMXChannel4.Name)
88   Иначе
88     Если (UDMXFixtureComponentSingle* SingleComponent = Cast<UDMXFixtureComponentSingle>(DMXComponent))
91       Если (SingleComponent->DMXChannel.Name.Name == FName("Dimmer"))
93         Вызывает OutMatrixAttributeNames.Add(FName("Dimmer"))
95       Иначе
95         Если (SingleComponent->DMXChannel.Name.Name == FName("Pan"))
97           Вызывает OutMatrixAttributeNames.Add(FName("Pan"))
99         Иначе
99           Если (SingleComponent->DMXChannel.Name.Name == FName("Tilt"))
101             Вызывает OutMatrixAttributeNames.Add(FName("Tilt"))
```

<a id="sym-870389"></a>

## ADMXFixtureActorMatrix::InitializeMatrixFixture

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActorMatrix.cpp, строка 107 · function

```
void ADMXFixtureActorMatrix::InitializeMatrixFixture()
```

AST · строки 107–220

```
109 Объявляет — UDMXEntityFixturePatch* FixturePatch = DMX->GetFixturePatch();
110 Если (FixturePatch)
112   Вызывает GetComponents(StaticMeshComponents)
115   Записывает в DynamicMaterialLens значение UMaterialInstanceDynamic::Create(LensMaterialInstance, nullptr)
116   Записывает в DynamicMaterialBeam значение UMaterialInstanceDynamic::Create(BeamMaterialInstance, nullptr)
117   Записывает в DynamicMaterialSpotLight значение UMaterialInstanceDynamic::Create(SpotLightMaterialInstance, nullptr)
118   Записывает в DynamicMaterialPointLight значение UMaterialInstanceDynamic::Create(PointLightMaterialInstance, nullptr)
120   Объявляет — float Quality = 1.0f;
121   Выбор ветви — switch (QualityLevel)
123     Ветка (EDMXFixtureQualityLevel::LowQuality)
123       Записывает в Quality значение 0.25f
123       Выходит из ближайшего цикла или switch — break;
124     Ветка (EDMXFixtureQualityLevel::MediumQuality)
124       Записывает в Quality значение 0.5f
124       Выходит из ближайшего цикла или switch — break;
125     Ветка (EDMXFixtureQualityLevel::HighQuality)
125       Записывает в Quality значение 1.0f
125       Выходит из ближайшего цикла или switch — break;
126     Ветка (EDMXFixtureQualityLevel::UltraQuality)
126       Записывает в Quality значение 2.0f
126       Выходит из ближайшего цикла или switch — break;
127     Ветка default
127       Записывает в Quality значение 1.0f
131   Объявляет — FDMXFixtureMatrix MatrixProperties;
132   Вызывает FixturePatch->GetMatrixProperties(MatrixProperties)
133   Записывает в XCells значение MatrixProperties.XCells
134   Записывает в YCells значение MatrixProperties.YCells
137   Объявляет — constexpr int DMXUniverseSize = DMX_UNIVERSE_SIZE;
139   Записывает в XCells значение FMath::Max(XCells, 1)
140   Записывает в YCells значение FMath::Max(YCells, 1)
141   Записывает в XCells значение FMath::Min(XCells, DMXUniverseSize)
142   Записывает в YCells значение FMath::Min(YCells, DMXUniverseSize)
144   Объявляет — int NbrCells = XCells * YCells;
147   Записывает в NbrTextureRows значение 2
148   Записывает в MatrixDataSize значение NbrCells * 4 * NbrTextureRows
150   Вызывает MatrixData.Reset(MatrixDataSize)
151   Вызывает MatrixData.AddZeroed(MatrixDataSize)
152   Цикл — for (int i = 0; i < MatrixDataSize; i++)
154     Записывает в MatrixData[i] значение 128
158   Вызывает GenerateMatrixMesh()
161   Объявляет — int TextureWidth = NbrCells;
162   Объявляет — int TextureHeight = NbrTextureRows;
163   Записывает в MatrixDataTexture значение UTexture2D::CreateTransient(TextureWidth, TextureHeight, EPixelFormat::PF_B8G8R8A8)
164   Записывает в MatrixDataTexture->SRGB значение 0
165   Записывает в MatrixDataTexture->bNoTiling значение true
166   Записывает в MatrixDataTexture->Filter значение TextureFilter::TF_Nearest
167   Записывает в MatrixDataTexture->AddressX значение TextureAddress::TA_Clamp
168   Записывает в MatrixDataTexture->AddressY значение TextureAddress::TA_Clamp
169   Записывает в MatrixDataTexture->CompressionSettings значение TextureCompressionSettings::TC_VectorDisplacementmap
170   Вызывает MatrixDataTexture->UpdateResource()
172   Записывает в TextureRegion значение FUpdateTextureRegion2D(0, 0, 0, 0, TextureWidth, TextureHeight)
175   Вызывает FeedFixtureData()
178   Вызывает SpotLight->SetMaterial(0, DynamicMaterialSpotLight)
179   Вызывает PointLight->SetMaterial(0, DynamicMaterialPointLight)
182   Если (DynamicMaterialLens)
184     Вызывает DynamicMaterialLens->SetScalarParameterValue("XCells", XCells)
185     Вызывает DynamicMaterialLens->SetScalarParameterValue("YCells", YCells)
186     Вызывает DynamicMaterialLens->SetScalarParameterValue("CellWidth", MatrixWidth / XCells)
187     Вызывает DynamicMaterialLens->SetScalarParameterValue("CellHeight", MatrixHeight / YCells)
188     Вызывает DynamicMaterialLens->SetTextureParameterValue("MatrixData", MatrixDataTexture)
189     Вызывает MatrixHead->SetMaterial(0, DynamicMaterialLens)
193   Если (DynamicMaterialBeam)
195     Объявляет — int NbrSamples = FMath::CeilToInt(Quality * 4);
196     Вызывает DynamicMaterialBeam->SetScalarParameterValue("NbrSamples", NbrSamples)
197     Вызывает DynamicMaterialBeam->SetScalarParameterValue("XCells", XCells)
198     Вызывает DynamicMaterialBeam->SetScalarParameterValue("YCells", YCells)
199     Вызывает DynamicMaterialBeam->SetScalarParameterValue("CellWidth", MatrixWidth / XCells)
200     Вызывает DynamicMaterialBeam->SetScalarParameterValue("CellHeight", MatrixHeight / YCells)
201     Вызывает DynamicMaterialBeam->SetTextureParameterValue("MatrixData", MatrixDataTexture)
202     Вызывает MatrixHead->SetMaterial(1, DynamicMaterialBeam)
206   Перебор — for (UDMXFixtureComponent* DMXComponent : TInlineComponentArray<UDMXFixtureComponent*>(this))
208     Вызывает DMXComponent->Initialize()
211   Вызывает SetDefaultMatrixFixtureState()
212   Вызывает UpdateDynamicTexture()
214   Записывает в HasBeenInitialized значение true
216 Иначе
218   Записывает в HasBeenInitialized значение false
```

<a id="sym-870390"></a>

## ADMXFixtureActorMatrix::UpdateMatrixData

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActorMatrix.cpp, строка 225 · function

```
void ADMXFixtureActorMatrix::UpdateMatrixData(int32 RowIndex,int32 CellIndex,int32 ChannelIndex,float Value)
```

AST · строки 225–232

```
227 Объявляет — int32 Index = (RowIndex * XCells * YCells * 4) + (CellIndex * 4) + ChannelIndex;
228 Если (Index < MatrixDataSize)
230   Записывает в MatrixData[Index] значение FMath::RoundToInt(Value * 255)
```

<a id="sym-870391"></a>

## ADMXFixtureActorMatrix::PushFixtureMatrixCellData

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActorMatrix.cpp, строка 235 · function

```
void ADMXFixtureActorMatrix::PushFixtureMatrixCellData(TArray<FDMXCell> Cells)
```

AST · строки 235–339

```
237 Вызывает SCOPE_CYCLE_COUNTER(STAT_FixtureActorMatrixPushFixtureMatrixCellData)
239 Если (HasBeenInitialized)
242   Объявляет — UDMXEntityFixturePatch* FixturePatch = DMX->GetFixturePatch();
244   Если (FixturePatch)
246     Цикл — for (int32 CellIndex = 0; CellIndex < Cells.Num(); CellIndex++)
248       Объявляет — TMap<FDMXAttributeName, float> NormalizedValuePerAttribute;
249       Вызывает FixturePatch->GetNormalizedMatrixCellValues(Cells[CellIndex].Coordinate, NormalizedValuePerAttribute)
251       Перебор — for (UDMXFixtureComponent* DMXComponent : TInlineComponentArray<UDMXFixtureComponent*>(this))
253         Если (DMXComponent->bIsEnabled && DMXComponent->bUsingMatrixData)
256           Если (bIgnorePixelMappingDistributionOfFixturePatch)
258             Вызывает DMXComponent->SetCurrentCell(Cells[CellIndex].CellID - 1)
260           Иначе
262             Вызывает DMXComponent->SetCurrentCell(CellIndex)
265           Если (UDMXFixtureComponentColor* ColorComponent = Cast<UDMXFixtureComponentColor>(DMXComponent))
268             Если (FLinearColor* CurrentTargetColorPtr = ColorComponent->CurrentTargetColorRef)
270               Объявляет — const float* FirstTargetValuePtr = NormalizedValuePerAttribute.Find(ColorComponent->DMXChannel1);
271               Объявляет — const float* SecondTargetValuePtr = NormalizedValuePerAttribute.Find(ColorComponent->DMXChannel2);
272               Объявляет — const float* ThirdTargetValuePtr = NormalizedValuePerAttribute.Find(ColorComponent->DMXChannel3);
273               Объявляет — const float* FourthTargetValuePtr = NormalizedValuePerAttribute.Find(ColorComponent->DMXChannel4);
276               Объявляет — const float r = (FirstTargetValuePtr) ? *FirstTargetValuePtr : CurrentTargetColorPtr->R;
277               Объявляет — const float g = (SecondTargetValuePtr) ? *SecondTargetValuePtr : CurrentTargetColorPtr->G;
278               Объявляет — const float b = (ThirdTargetValuePtr) ? *ThirdTargetValuePtr : CurrentTargetColorPtr->B;
279               Объявляет — const float a = (FourthTargetValuePtr) ? *FourthTargetValuePtr : CurrentTargetColorPtr->A;
281               Объявляет — FLinearColor NewTargetColor(r, g, b, a);
282               Если (ColorComponent->IsColorValid(NewTargetColor))
284                 Вызывает ColorComponent->SetTargetColor(NewTargetColor)
287                 Вызывает UpdateMatrixData(0, CellIndex, 0, NewTargetColor.B)
288                 Вызывает UpdateMatrixData(0, CellIndex, 1, NewTargetColor.G)
289                 Вызывает UpdateMatrixData(0, CellIndex, 2, NewTargetColor.R)
290                 Вызывает UpdateMatrixData(0, CellIndex, 3, NewTargetColor.A)
294           Иначе
294             Если (UDMXFixtureComponentSingle* SingleComponent = Cast<UDMXFixtureComponentSingle>(DMXComponent))
297               Объявляет — float* D1 = NormalizedValuePerAttribute.Find(SingleComponent->DMXChannel.Name.Name);
298               Если (D1)
300                 Если (SingleComponent->DMXChannel.Name.Name == FName("Dimmer"))
302                   Объявляет — const float TargetValue = SingleComponent->NormalizedToAbsoluteValue(*D1);
303                   Если (SingleComponent->IsTargetValid(TargetValue))
305                     Вызывает UpdateMatrixData(0, CellIndex, 3, TargetValue)
308                 Иначе
308                   Если (SingleComponent->DMXChannel.Name.Name == FName("Pan"))
310                     Объявляет — const float TargetValue = SingleComponent->NormalizedToAbsoluteValue(*D1);
311                     Если (SingleComponent->IsTargetValid(TargetValue))
313                       Вызывает UpdateMatrixData(1, CellIndex, 0, TargetValue)
316                   Иначе
316                     Если (SingleComponent->DMXChannel.Name.Name == FName("Tilt"))
318                       Объявляет — const float TargetValue = SingleComponent->NormalizedToAbsoluteValue(*D1);
319                       Если (SingleComponent->IsTargetValid(TargetValue))
321                         Вызывает UpdateMatrixData(1, CellIndex, 1, TargetValue)
332   Вызывает UpdateDynamicTexture()
335   Объявляет — FLinearColor MatrixAverageColor = GetMatrixAverageColor();
336   Вызывает SpotLight->SetLightColor(MatrixAverageColor, false)
337   Вызывает SpotLight->SetIntensity(LightIntensityMax * MatrixAverageColor.A)
```

<a id="sym-870392"></a>

## ADMXFixtureActorMatrix::GetMatrixAverageColor

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActorMatrix.cpp, строка 341 · function

```
FLinearColor ADMXFixtureActorMatrix::GetMatrixAverageColor()
```

AST · строки 341–354

```
343 Объявляет — FLinearColor AverageColor(0,0,0,0);
344 Объявляет — int NbrCells = XCells * YCells;
345 Цикл — for (int i = 0; i < NbrCells; i++)
347   Обновляет AverageColor.B операцией += с (float)MatrixData[i*4] / 255.0f
348   Обновляет AverageColor.G операцией += с (float)MatrixData[(i*4) + 1] / 255.0f
349   Обновляет AverageColor.R операцией += с (float)MatrixData[(i*4) + 2] / 255.0f
350   Обновляет AverageColor.A операцией += с (float)MatrixData[(i*4) + 3] / 255.0f
352 Записывает в AverageColor значение AverageColor / NbrCells
353 Возвращает AverageColor
```

<a id="sym-870393"></a>

## ADMXFixtureActorMatrix::UpdateDynamicTexture

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActorMatrix.cpp, строка 356 · function

```
void ADMXFixtureActorMatrix::UpdateDynamicTexture()
```

AST · строки 356–363

```
358 Если (MatrixDataTexture)
360   Объявляет — int NbrCells = XCells * YCells;
361   Вызывает UpdateMatrixTexture(MatrixData.GetData(), MatrixDataTexture, 0, 1, TextureRegion, NbrCells * 4, 4)
```

<a id="sym-870394"></a>

## ADMXFixtureActorMatrix::GenerateMatrixMesh

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActorMatrix.cpp, строка 373 · function

```
void ADMXFixtureActorMatrix::GenerateMatrixMesh()
```

AST · строки 373–379

```
375 Вызывает MatrixHead->ClearAllMeshSections()
376 Вызывает GenerateMatrixCells()
377 Вызывает GenerateMatrixBeam()
378 Вызывает MatrixHead->SetRelativeLocation(FVector(MatrixWidth*-0.5f, MatrixHeight * -0.5f, MatrixDepth * 0.5f))
```

<a id="sym-870395"></a>

## ADMXFixtureActorMatrix::SetDefaultMatrixFixtureState

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActorMatrix.cpp, строка 381 · function

```
void ADMXFixtureActorMatrix::SetDefaultMatrixFixtureState()
```

AST · строки 381–446

```
383 Если (UDMXEntityFixturePatch* FixturePatch = DMX->GetFixturePatch())
385   Объявляет — TArray<FDMXCell> Cells;
386   Вызывает FixturePatch->GetAllMatrixCells(Cells)
388   Объявляет — TArray<UDMXFixtureComponent*> DMXComponents;
389   Вызывает GetComponents(DMXComponents)
391   Цикл — for (int CurrentCellIndex = 0; CurrentCellIndex < Cells.Num(); CurrentCellIndex++)
393     Объявляет — const FDMXCell& Cell = Cells[CurrentCellIndex];
395     Перебор — for (UDMXFixtureComponent* DMXComponent : DMXComponents)
397       Если (DMXComponent->bIsEnabled && DMXComponent->bUsingMatrixData)
400         Вызывает DMXComponent->SetCurrentCell(CurrentCellIndex)
402         Если (UDMXFixtureComponentColor* ColorComponent = Cast<UDMXFixtureComponentColor>(DMXComponent))
405           Объявляет — FLinearColor DefaultColor = FLinearColor::Black;
406           Если (ColorComponent->IsColorValid(DefaultColor))
408             Вызывает ColorComponent->SetTargetColor(DefaultColor)
411             Вызывает UpdateMatrixData(0, CurrentCellIndex, 0, DefaultColor.B)
412             Вызывает UpdateMatrixData(0, CurrentCellIndex, 1, DefaultColor.G)
413             Вызывает UpdateMatrixData(0, CurrentCellIndex, 2, DefaultColor.R)
414             Вызывает UpdateMatrixData(0, CurrentCellIndex, 3, DefaultColor.A)
417         Иначе
417           Если (UDMXFixtureComponentSingle* SingleComponent = Cast<UDMXFixtureComponentSingle>(DMXComponent))
420             Объявляет — float TargetValue = SingleComponent->DMXChannel.DefaultValue;
421             Вызывает SingleComponent->SetTargetValue(TargetValue)
422             Вызывает SingleComponent->SetValueNoInterp(TargetValue)
424           Иначе
424             Если (UDMXFixtureComponentDouble* DoubleComponent = Cast<UDMXFixtureComponentDouble>(DMXComponent))
427               Объявляет — float Channel1TargetValue = DoubleComponent->DMXChannel1.DefaultValue;
428               Объявляет — float Channel2TargetValue = DoubleComponent->DMXChannel2.DefaultValue;
429               Вызывает DoubleComponent->SetTargetValue(0, Channel1TargetValue)
430               Вызывает DoubleComponent->SetChannel1ValueNoInterp(Channel1TargetValue)
431               Вызывает DoubleComponent->SetTargetValue(1, Channel2TargetValue)
432               Вызывает DoubleComponent->SetChannel2ValueNoInterp(Channel2TargetValue)
439   Вызывает UpdateDynamicTexture()
442   Объявляет — FLinearColor MatrixAverageColor = GetMatrixAverageColor();
443   Вызывает SpotLight->SetLightColor(MatrixAverageColor, false)
444   Вызывает SpotLight->SetIntensity(LightIntensityMax * MatrixAverageColor.A)
```

<a id="sym-870396"></a>

## ADMXFixtureActorMatrix::GenerateEditorMatrixMesh

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActorMatrix.cpp, строка 448 · function

```
void ADMXFixtureActorMatrix::GenerateEditorMatrixMesh()
```

AST · строки 448–477

```
450 Если (DMX && !GWorld->HasBegunPlay())
452   Если (UDMXEntityFixturePatch* FixturePatch = DMX->GetFixturePatch())
454     Объявляет — FDMXFixtureMatrix MatrixProperties;
455     Вызывает FixturePatch->GetMatrixProperties(MatrixProperties)
456     Записывает в XCells значение MatrixProperties.XCells
457     Записывает в YCells значение MatrixProperties.YCells
460     Объявляет — constexpr int DMXUniverseSize = DMX_UNIVERSE_SIZE;
462     Записывает в XCells значение FMath::Max(XCells, 1)
463     Записывает в YCells значение FMath::Max(YCells, 1)
464     Записывает в XCells значение FMath::Min(XCells, DMXUniverseSize)
465     Записывает в YCells значение FMath::Min(YCells, DMXUniverseSize)
467     Вызывает MatrixHead->ClearAllMeshSections()
468     Вызывает GenerateMatrixCells()
469     Вызывает GenerateMatrixBeam()
470     Вызывает MatrixHead->SetRelativeLocation(FVector(MatrixWidth * -0.5f, MatrixHeight * -0.5f, MatrixDepth * 0.5f))
473     Вызывает MatrixHead->SetMaterial(0, LensMaterialInstance)
474     Вызывает MatrixHead->SetMaterial(1, BeamMaterialInstance)
```

<a id="sym-870397"></a>

## ADMXFixtureActorMatrix::GenerateMatrixCells

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActorMatrix.cpp, строка 479 · function

```
void ADMXFixtureActorMatrix::GenerateMatrixCells()
```

AST · строки 479–599

```
482 Вызывает Vertices.Reset()
483 Вызывает Triangles.Reset()
484 Вызывает Normals.Reset()
485 Вызывает Tangents.Reset()
486 Вызывает UV0.Reset()
487 Вызывает UV1.Reset()
488 Вызывает UV2.Reset()
489 Вызывает Colors.Reset()
490 Записывает в QuadIndexCount значение 0
493 Объявляет — FVector TopLeftPosition(0, 1, 0);
494 Объявляет — FVector BottomLeftPosition(0, 0, 0);
495 Объявляет — FVector BottomRightPosition(1, 0, 0);
496 Объявляет — FVector TopRightPosition(1, 1, 0);
499 Объявляет — FVector2D TopLeftUV(0, 1);
500 Объявляет — FVector2D BottomLeftUV(0, 0);
501 Объявляет — FVector2D BottomRightUV(1, 0);
502 Объявляет — FVector2D TopRightUV(1, 1);
504 Объявляет — FProcMeshTangent Tangent = FProcMeshTangent(1.0f, 0.0f, 0.0f);
507 Объявляет — FVector Normal = FVector::CrossProduct(TopLeftPosition-BottomRightPosition, TopLeftPosition-TopRightPosition).GetSafeNormal();
510 Объявляет — float QuadWidth = MatrixWidth / XCells;
511 Объявляет — float QuadHeight = MatrixHeight / YCells;
512 Объявляет — float RowOffset = 0;
513 Объявляет — float ColumnOffset = 0;
514 Цикл — for (int RowIndex = 0; RowIndex < YCells; RowIndex++)
516   Записывает в RowOffset значение RowIndex * QuadHeight
517   Цикл — for (int ColumnIndex = 0; ColumnIndex < XCells; ColumnIndex++)
519     Записывает в ColumnOffset значение ColumnIndex * QuadWidth
521     Объявляет — FVector P1 = TopLeftPosition;
522     Записывает в P1.X значение (P1.X*QuadWidth) + ColumnOffset
523     Записывает в P1.Y значение (P1.Y*QuadHeight) + RowOffset
525     Объявляет — FVector P2 = BottomLeftPosition;
526     Записывает в P2.X значение (P2.X * QuadWidth) + ColumnOffset
527     Записывает в P2.Y значение (P2.Y * QuadHeight) + RowOffset
529     Объявляет — FVector P3 = BottomRightPosition;
530     Записывает в P3.X значение (P3.X * QuadWidth) + ColumnOffset
531     Записывает в P3.Y значение (P3.Y * QuadHeight) + RowOffset
533     Объявляет — FVector P4= TopRightPosition;
534     Записывает в P4.X значение (P4.X * QuadWidth) + ColumnOffset
535     Записывает в P4.Y значение (P4.Y * QuadHeight) + RowOffset
537     Вызывает Vertices.Add(P1)
538     Вызывает Vertices.Add(P2)
539     Вызывает Vertices.Add(P3)
540     Вызывает Vertices.Add(P4)
542     Объявляет — int IndexOffset = QuadIndexCount * 4;
543     Вызывает Triangles.Add(0 + IndexOffset)
544     Вызывает Triangles.Add(2 + IndexOffset)
545     Вызывает Triangles.Add(1 + IndexOffset)
546     Вызывает Triangles.Add(0 + IndexOffset)
547     Вызывает Triangles.Add(3 + IndexOffset)
548     Вызывает Triangles.Add(2 + IndexOffset)
550     Цикл — for (int i = 0; i < 4; i++)
552       Вызывает Normals.Add(Normal)
553       Вызывает Tangents.Add(Tangent)
554       Вызывает Colors.Add(FColor(255, 255, 255))
558     Вызывает UV0.Add(TopLeftUV)
559     Вызывает UV0.Add(BottomLeftUV)
560     Вызывает UV0.Add(BottomRightUV)
561     Вызывает UV0.Add(TopRightUV)
573     Объявляет — uint8 HighByte = FMath::Floor(QuadIndexCount / 256.0f);
574     Объявляет — uint8 LowByte = QuadIndexCount % 256;
575     Вызывает UV1.Add(FVector2D(HighByte, LowByte))
576     Вызывает UV1.Add(FVector2D(HighByte, LowByte))
577     Вызывает UV1.Add(FVector2D(HighByte, LowByte))
578     Вызывает UV1.Add(FVector2D(HighByte, LowByte))
581     Вызывает UV2.Add(FVector2D(1, 1))
582     Вызывает UV2.Add(FVector2D(1, 1))
583     Вызывает UV2.Add(FVector2D(1, 1))
584     Вызывает UV2.Add(FVector2D(1, 1))
586     Операция — QuadIndexCount++
591 Объявляет — FVector MatrixTopLeftPosition(0, 0, 0);
592 Объявляет — FVector MatrixBottomLeftPosition(0, QuadHeight*YCells, 0);
593 Объявляет — FVector MatrixBottomRightPosition(MatrixWidth, QuadHeight*YCells, 0);
594 Объявляет — FVector MatrixTopRightPosition(MatrixWidth, 0, 0);
595 Вызывает GenerateMatrixChassis(MatrixTopLeftPosition, MatrixBottomLeftPosition, MatrixBottomRightPosition, MatrixTopRightPosition)
598 Вызывает MatrixHead->CreateMeshSection(0, Vertices, Triangles, Normals, UV0, UV1, UV2, UV0, Colors, Tangents, false)
```

<a id="sym-870398"></a>

## ADMXFixtureActorMatrix::GenerateMatrixBeam

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActorMatrix.cpp, строка 602 · function

```
void ADMXFixtureActorMatrix::GenerateMatrixBeam()
```

AST · строки 602–718

```
605 Вызывает Vertices.Reset()
606 Вызывает Triangles.Reset()
607 Вызывает Normals.Reset()
608 Вызывает Tangents.Reset()
609 Вызывает UV0.Reset()
610 Вызывает UV1.Reset()
611 Вызывает UV2.Reset()
612 Вызывает Colors.Reset()
614 Объявляет — float Quality = 1.0f;
615 Выбор ветви — switch (QualityLevel)
617   Ветка (EDMXFixtureQualityLevel::LowQuality)
617     Записывает в Quality значение 0.25f
617     Выходит из ближайшего цикла или switch — break;
618   Ветка (EDMXFixtureQualityLevel::MediumQuality)
618     Записывает в Quality значение 0.5f
618     Выходит из ближайшего цикла или switch — break;
619   Ветка (EDMXFixtureQualityLevel::HighQuality)
619     Записывает в Quality значение 1.0f
619     Выходит из ближайшего цикла или switch — break;
620   Ветка (EDMXFixtureQualityLevel::UltraQuality)
620     Записывает в Quality значение 2.0f
620     Выходит из ближайшего цикла или switch — break;
621   Ветка default
621     Записывает в Quality значение 1.0f
624 Объявляет — int NbrSamples = FMath::CeilToInt(Quality * 4);
627 Объявляет — FVector TopLeftDirection(-1, 1, 0);
628 Объявляет — FVector BottomLeftDirection(-1,-1, 0);
629 Объявляет — FVector BottomRightDirection(1, -1, 0);
630 Объявляет — FVector TopRightDirection(1, 1, 0);
633 Объявляет — FVector2D TopLeftUV(0, 1);
634 Объявляет — FVector2D BottomLeftUV(0, 0);
635 Объявляет — FVector2D BottomRightUV(1, 0);
636 Объявляет — FVector2D TopRightUV(1, 1);
639 Объявляет — FProcMeshTangent Tangent = FProcMeshTangent(1.0f, 0.0f, 0.0f);
640 Объявляет — FVector Normal = FVector(0, 0, 1);
643 Объявляет — float MaxDistance = FMath::Sqrt(MatrixWidth * MatrixHeight) * 0.33f;
644 Записывает в MaxDistance значение FMath::Min(MaxDistance, 50.0f)
646 Объявляет — float QuadDistance = MaxDistance / NbrSamples;
647 Объявляет — float QuadWidth = MatrixWidth / XCells;
648 Объявляет — float QuadHeight = MatrixHeight / YCells;
649 Объявляет — float StartX = QuadWidth * 0.5f;
650 Объявляет — float StartY = QuadHeight * 0.5f;
651 Объявляет — float RowOffset = 0;
652 Объявляет — float ColumnOffset = 0;
653 Объявляет — float QuadScaleIncrement = 1.5f / NbrSamples;
654 Объявляет — float QuadScale = 1.0f;
655 Объявляет — FVector QuadSize(QuadWidth*0.5f, QuadHeight*0.5f, 0);
657 Объявляет — int QuadCount = 0;
658 Цикл — for (int SampleIndex = 0; SampleIndex < NbrSamples; SampleIndex++)
660   Объявляет — int QuadIndex = 0;
661   Обновляет QuadScale операцией += с QuadScaleIncrement
662   Цикл — for (int RowIndex = 0; RowIndex < YCells; RowIndex++)
664     Записывает в RowOffset значение RowIndex * QuadHeight
665     Цикл — for (int ColumnIndex = 0; ColumnIndex < XCells; ColumnIndex++)
667       Записывает в ColumnOffset значение ColumnIndex * QuadWidth
671       Объявляет — uint8 HighByte = FMath::Floor(QuadIndex / 256.0f);
672       Объявляет — uint8 LowByte = QuadIndex % 256;
675       Объявляет — FVector CenterPosition(StartX + ColumnOffset, StartY + RowOffset, 1.0f + (QuadDistance * SampleIndex));
676       Объявляет — FVector P1 = CenterPosition + (TopLeftDirection * QuadSize * QuadScale);
677       Объявляет — FVector P2 = CenterPosition + (BottomLeftDirection * QuadSize * QuadScale);
678       Объявляет — FVector P3 = CenterPosition + (BottomRightDirection * QuadSize * QuadScale);
679       Объявляет — FVector P4 = CenterPosition + (TopRightDirection * QuadSize * QuadScale);
681       Вызывает Vertices.Add(P1)
682       Вызывает Vertices.Add(P2)
683       Вызывает Vertices.Add(P3)
684       Вызывает Vertices.Add(P4)
687       Объявляет — int IndexOffset = QuadCount * 4;
688       Вызывает Triangles.Add(0 + IndexOffset)
689       Вызывает Triangles.Add(2 + IndexOffset)
690       Вызывает Triangles.Add(1 + IndexOffset)
691       Вызывает Triangles.Add(0 + IndexOffset)
692       Вызывает Triangles.Add(3 + IndexOffset)
693       Вызывает Triangles.Add(2 + IndexOffset)
695       Цикл — for (int i = 0; i < 4; i++)
697         Вызывает Normals.Add(Normal)
698         Вызывает Tangents.Add(Tangent)
699         Вызывает Colors.Add(FColor(255, 255, 255))
700         Вызывает UV1.Add(FVector2D(HighByte, LowByte))
701         Вызывает UV2.Add(FVector2D(1, 1))
705       Вызывает UV0.Add(TopLeftUV)
706       Вызывает UV0.Add(BottomLeftUV)
707       Вызывает UV0.Add(BottomRightUV)
708       Вызывает UV0.Add(TopRightUV)
710       Операция — QuadIndex++
711       Операция — QuadCount++
717 Вызывает MatrixHead->CreateMeshSection(1, Vertices, Triangles, Normals, UV0, UV1, UV2, UV0, Colors, Tangents, false)
```

<a id="sym-870399"></a>

## ADMXFixtureActorMatrix::GenerateMatrixChassis

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActorMatrix.cpp, строка 720 · function

```
void ADMXFixtureActorMatrix::GenerateMatrixChassis(FVector TL,FVector BL,FVector BR,FVector TR)
```

AST · строки 720–756

```
723 Объявляет — FVector Depth(0, 0, MatrixDepth);
724 Объявляет — FProcMeshTangent Tangent = FProcMeshTangent(1.0f, 0.0f, 0.0f);
727 Вызывает AddQuad(TL-Depth, BL-Depth, BR-Depth, TR-Depth, Tangent)
730 Объявляет — FVector P1 = BL;
731 Объявляет — FVector P2 = BL - Depth;
732 Объявляет — FVector P3 = BR - Depth;
733 Объявляет — FVector P4 = BR;
734 Вызывает AddQuad(P1, P4, P3, P2, Tangent)
737 Записывает в P1 значение TL
738 Записывает в P2 значение TL - Depth
739 Записывает в P3 значение BL - Depth
740 Записывает в P4 значение BL
741 Вызывает AddQuad(P1, P4, P3, P2, Tangent)
744 Записывает в P1 значение TR
745 Записывает в P2 значение TR - Depth
746 Записывает в P3 значение TL - Depth
747 Записывает в P4 значение TL
748 Вызывает AddQuad(P1, P4, P3, P2, Tangent)
751 Записывает в P1 значение BR
752 Записывает в P2 значение BR - Depth
753 Записывает в P3 значение TR - Depth
754 Записывает в P4 значение TR
755 Вызывает AddQuad(P1, P4, P3, P2, Tangent)
```

<a id="sym-870400"></a>

## ADMXFixtureActorMatrix::AddQuad

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureActorMatrix.cpp, строка 758 · function

```
void ADMXFixtureActorMatrix::AddQuad(FVector TL,FVector BL,FVector BR,FVector TR,FProcMeshTangent Tangent)
```

AST · строки 758–785

```
760 Вызывает Vertices.Add(TL)
761 Вызывает Vertices.Add(BL)
762 Вызывает Vertices.Add(BR)
763 Вызывает Vertices.Add(TR)
765 Объявляет — int IndexOffset = QuadIndexCount * 4;
766 Вызывает Triangles.Add(0 + IndexOffset)
767 Вызывает Triangles.Add(2 + IndexOffset)
768 Вызывает Triangles.Add(1 + IndexOffset)
769 Вызывает Triangles.Add(0 + IndexOffset)
770 Вызывает Triangles.Add(3 + IndexOffset)
771 Вызывает Triangles.Add(2 + IndexOffset)
773 Объявляет — FVector Normal = FVector::CrossProduct(TL-BR, TL-TR).GetSafeNormal();
774 Цикл — for (int i = 0; i < 4; i++)
776   Вызывает Normals.Add(Normal)
777   Вызывает Tangents.Add(Tangent)
778   Вызывает Colors.Add(FColor(255, 255, 255))
779   Вызывает UV0.Add(FVector2D(0, 0))
780   Вызывает UV1.Add(FVector2D(0, 0))
781   Вызывает UV2.Add(FVector2D(0, 0))
784 Операция — QuadIndexCount++
```

<a id="sym-870401"></a>

## UDMXFixtureComponent::UDMXFixtureComponent

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponent.cpp, строка 14 · function

```
UDMXFixtureComponent::UDMXFixtureComponent()
```

Выполняет присваивание PrimaryComponentTick.bCanEverTick из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 14–17

```
16 Записывает в PrimaryComponentTick.bCanEverTick значение false
```

<a id="sym-870402"></a>

## UDMXFixtureComponent::InitCells

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponent.cpp, строка 19 · function

```
void UDMXFixtureComponent::InitCells(int NumCells)
```

AST · строки 19–26

```
21 Вызывает Cells.Init(FCell(), NumCells)
22 Перебор — for (FCell& Cell : Cells)
24   Вызывает Cell.ChannelInterpolation.Init(FInterpolationData(), 1)
```

<a id="sym-870403"></a>

## UDMXFixtureComponent::Initialize

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponent.cpp, строка 28 · function

```
void UDMXFixtureComponent::Initialize()
```

AST · строки 28–50

```
30 Объявляет — ADMXFixtureActorMatrix* ParentMatrixFixture = Cast<ADMXFixtureActorMatrix>(GetOwner());
31 Если (ParentMatrixFixture)
33   Записывает в bUsingMatrixData значение true
36   Объявляет — int nCells = ParentMatrixFixture->XCells * ParentMatrixFixture->YCells;
37   Вызывает InitCells(nCells)
39   Если (nCells > 0)
41     Записывает в CurrentCell значение &Cells[0]
44 Иначе
47   Вызывает InitCells(1)
48   Записывает в CurrentCell значение &Cells[0]
```

<a id="sym-870404"></a>

## UDMXFixtureComponent::SetCurrentCell

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponent.cpp, строка 52 · function

```
void UDMXFixtureComponent::SetCurrentCell(int Index)
```

AST · строки 52–58

```
54 Если (Cells.IsValidIndex(Index))
56   Записывает в CurrentCell значение &Cells[Index]
```

<a id="sym-870405"></a>

## UDMXFixtureComponent::ApplySpeedScale

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponent.cpp, строка 60 · function

```
void UDMXFixtureComponent::ApplySpeedScale()
```

AST · строки 60–69

```
62 Перебор — for (auto& Cell : Cells)
64   Перебор — for (auto& ChannelInterp : Cell.ChannelInterpolation)
66     Записывает в ChannelInterp.InterpolationScale значение InterpolationScale
```

<a id="sym-870406"></a>

## UDMXFixtureComponent::GetParentFixtureActor

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponent.cpp, строка 71 · function

```
ADMXFixtureActor * UDMXFixtureComponent::GetParentFixtureActor()
```

AST · строки 71–83

```
73 Объявляет — AActor* Parent = GetOwner();
74 Если (Parent)
76   Объявляет — ADMXFixtureActor* ParentFixtureActor = Cast<ADMXFixtureActor>(Parent);
77   Возвращает ParentFixtureActor
79 Иначе
81   Возвращает nullptr
```

<a id="sym-870407"></a>

## UDMXFixtureComponent::GetTextureCenterColors

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponent.cpp, строка 87 · function

```
TArray<FLinearColor> UDMXFixtureComponent::GetTextureCenterColors(UTexture2D * Texture,int NumCells,bool bUpdateTextureResource)
```

AST · строки 87–141

```
89 Объявляет — TArray<FLinearColor> PixelColorArray;
90 Вызывает PixelColorArray.SetNumZeroed(NumCells, EAllowShrinking::Yes)
91 Если (Texture)
93   Если (bUpdateTextureResource)
95     Вызывает Texture->UpdateResource()
98   Объявляет — FRenderCommandFence Fence;
99   Вызывает ENQUEUE_RENDER_COMMAND(GetPixelColors) ( [Texture, &PixelColorArray, NumCells](FRHICommandListImmediate& RHICmdList) { FTexture2DResource* uTex2DRes = (FTexture2DResource*)Texture->GetResource(); if (uTex2DRes) { FIntVector Size = uTex2DRes->TextureRHI->GetSizeXYZ(); TArray<FColor> Data; FIntRect Rect(0, 0, Size.X, Size.Y); RHICmdList.ReadSurfaceData(uTex2DRes->TextureRHI, Rect, Data, FReadSurfaceDataFlags()); // sample pixel in the middle of each 'cell' TArray<FLinearColor> Out; int32 V = FMath::FloorToInt(Size.Y * 0.5f) - 1; for (int32 i = 0; i < NumCells; i++) { int32 U = (((i / float(NumCells)) + (0.5f / NumCells)) * Size.X) - 1; Out.Add(Data[V * Size.X + U]); } PixelColorArray = std::move(Out); } } )
126   Вызывает Fence.BeginFence()
127   Вызывает Fence.Wait()
132 Перебор — for (auto& Pixel : PixelColorArray)
134   Записывает в Pixel.R значение FMath::Pow(Pixel.R, 0.4545f)
135   Записывает в Pixel.G значение FMath::Pow(Pixel.G, 0.4545f)
136   Записывает в Pixel.B значение FMath::Pow(Pixel.B, 0.4545f)
140 Возвращает PixelColorArray
```

<a id="sym-870408"></a>

## UDMXFixtureComponent::GetTextureCenterColors::__anon69a954cd0102

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponent.cpp, строка 102 · function

```
UDMXFixtureComponent::GetTextureCenterColors::__anon69a954cd0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 102–122

```
101 Захват лямбды — [Texture, &PixelColorArray, NumCells]
103 Объявляет — FTexture2DResource* uTex2DRes = (FTexture2DResource*)Texture->GetResource();
104 Если (uTex2DRes)
106   Объявляет — FIntVector Size = uTex2DRes->TextureRHI->GetSizeXYZ();
107   Объявляет — TArray<FColor> Data;
108   Объявляет — FIntRect Rect(0, 0, Size.X, Size.Y);
109   Вызывает RHICmdList.ReadSurfaceData(uTex2DRes->TextureRHI, Rect, Data, FReadSurfaceDataFlags())
112   Объявляет — TArray<FLinearColor> Out;
113   Объявляет — int32 V = FMath::FloorToInt(Size.Y * 0.5f) - 1;
114   Цикл — for (int32 i = 0; i < NumCells; i++)
116     Объявляет — int32 U = (((i / float(NumCells)) + (0.5f / NumCells)) * Size.X) - 1;
117     Вызывает Out.Add(Data[V * Size.X + U])
120   Записывает в PixelColorArray значение std::move(Out)
```

<a id="sym-870409"></a>

## UDMXFixtureComponentColor::UDMXFixtureComponentColor

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentColor.cpp, строка 8 · function

```
UDMXFixtureComponentColor::UDMXFixtureComponentColor()
```

AST · строки 8–12

```
9 Инициализирует — : CurrentTargetColorRef(nullptr)
11 Записывает в PrimaryComponentTick.bCanEverTick значение false
```

<a id="sym-870410"></a>

## UDMXFixtureComponentColor::PushNormalizedValuesPerAttribute

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentColor.cpp, строка 14 · function

```
void UDMXFixtureComponentColor::PushNormalizedValuesPerAttribute(const FDMXNormalizedAttributeValueMap & ValuePerAttribute)
```

AST · строки 14–35

```
16 Если (FLinearColor* CurrentTargetColorPtr = CurrentTargetColorRef)
18   Объявляет — const float* FirstTargetValuePtr = ValuePerAttribute.Map.Find(DMXChannel1);
19   Объявляет — const float* SecondTargetValuePtr = ValuePerAttribute.Map.Find(DMXChannel2);
20   Объявляет — const float* ThirdTargetValuePtr = ValuePerAttribute.Map.Find(DMXChannel3);
21   Объявляет — const float* FourthTargetValuePtr = ValuePerAttribute.Map.Find(DMXChannel4);
24   Объявляет — const float r = (FirstTargetValuePtr) ? *FirstTargetValuePtr : CurrentTargetColorPtr->R;
25   Объявляет — const float g = (SecondTargetValuePtr) ? *SecondTargetValuePtr : CurrentTargetColorPtr->G;
26   Объявляет — const float b = (ThirdTargetValuePtr) ? *ThirdTargetValuePtr : CurrentTargetColorPtr->B;
27   Объявляет — const float a = (FourthTargetValuePtr) ? *FourthTargetValuePtr : CurrentTargetColorPtr->A;
29   Объявляет — FLinearColor NewTargetColor(r, g, b, a);
30   Если (IsColorValid(NewTargetColor))
32     Вызывает SetTargetColor(NewTargetColor)
```

<a id="sym-870411"></a>

## UDMXFixtureComponentColor::GetSupportedDMXAttributes_Implementation

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentColor.cpp, строка 37 · function

```
void UDMXFixtureComponentColor::GetSupportedDMXAttributes_Implementation(TArray<FName> & OutAttributeNames)
```

AST · строки 37–46

```
39 Если (bIsEnabled)
41   Вызывает OutAttributeNames.Add(DMXChannel1.Name)
42   Вызывает OutAttributeNames.Add(DMXChannel2.Name)
43   Вызывает OutAttributeNames.Add(DMXChannel3.Name)
44   Вызывает OutAttributeNames.Add(DMXChannel4.Name)
```

<a id="sym-870412"></a>

## UDMXFixtureComponentColor::Initialize

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentColor.cpp, строка 48 · function

```
void UDMXFixtureComponentColor::Initialize()
```

AST · строки 48–60

```
50 Вызывает Super::Initialize()
52 Объявляет — const FLinearColor& DefaultColor = FLinearColor::White;
53 Вызывает TargetColorArray.Init(DefaultColor, Cells.Num())
55 Записывает в CurrentTargetColorRef значение &TargetColorArray[0]
57 Вызывает InitializeComponent()
59 Вызывает SetColorNoInterp(DefaultColor)
```

<a id="sym-870413"></a>

## UDMXFixtureComponentColor::SetCurrentCell

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentColor.cpp, строка 62 · function

```
void UDMXFixtureComponentColor::SetCurrentCell(int Index)
```

AST · строки 62–70

```
64 Если (CurrentTargetColorRef && TargetColorArray.IsValidIndex(Index) && Index < TargetColorArray.Num())
68   Записывает в CurrentTargetColorRef значение &TargetColorArray[Index]
```

<a id="sym-870414"></a>

## UDMXFixtureComponentColor::IsColorValid

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentColor.cpp, строка 72 · function

```
bool UDMXFixtureComponentColor::IsColorValid(const FLinearColor & NewColor) const
```

AST · строки 72–81

```
74 Если (CurrentTargetColorRef && !CurrentTargetColorRef->Equals(NewColor, SkipThreshold))
77   Возвращает true
80 Возвращает false
```

<a id="sym-870415"></a>

## UDMXFixtureComponentColor::SetTargetColor

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentColor.cpp, строка 83 · function

```
void UDMXFixtureComponentColor::SetTargetColor(const FLinearColor & NewColor)
```

AST · строки 83–96

```
85 Если (CurrentTargetColorRef && IsColorValid(NewColor))
89   Записывает в CurrentTargetColorRef->R значение NewColor.R
90   Записывает в CurrentTargetColorRef->G значение NewColor.G
91   Записывает в CurrentTargetColorRef->B значение NewColor.B
92   Записывает в CurrentTargetColorRef->A значение NewColor.A
94   Вызывает SetColorNoInterp(NewColor)
```

<a id="sym-870416"></a>

## UDMXFixtureComponentDouble::UDMXFixtureComponentDouble

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentDouble.cpp, строка 10 · function

```
UDMXFixtureComponentDouble::UDMXFixtureComponentDouble()
```

Выполняет присваивание PrimaryComponentTick.bCanEverTick из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10–13

```
12 Записывает в PrimaryComponentTick.bCanEverTick значение false
```

<a id="sym-870417"></a>

## UDMXFixtureComponentDouble::PushNormalizedValuesPerAttribute

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentDouble.cpp, строка 15 · function

```
void UDMXFixtureComponentDouble::PushNormalizedValuesPerAttribute(const FDMXNormalizedAttributeValueMap & ValuePerAttribute)
```

AST · строки 15–34

```
17 Объявляет — const float* FirstTargetValuePtr = ValuePerAttribute.Map.Find(DMXChannel1.Name);
18 Если (FirstTargetValuePtr)
20   Объявляет — const float Channel1RemappedValue = NormalizedToAbsoluteValue(0, *FirstTargetValuePtr);
22   Объявляет — constexpr int32 FirstChannelIndex = 0;
23   Вызывает SetTargetValue(FirstChannelIndex, Channel1RemappedValue)
26 Объявляет — const float* SecondTargetValuePtr = ValuePerAttribute.Map.Find(DMXChannel2.Name);
27 Если (SecondTargetValuePtr)
29   Объявляет — const float Channel2RemappedValue = NormalizedToAbsoluteValue(1, *SecondTargetValuePtr);
31   Объявляет — constexpr int32 SecondChannelIndex = 1;
32   Вызывает SetTargetValue(SecondChannelIndex, Channel2RemappedValue)
```

<a id="sym-870418"></a>

## UDMXFixtureComponentDouble::GetSupportedDMXAttributes_Implementation

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentDouble.cpp, строка 36 · function

```
void UDMXFixtureComponentDouble::GetSupportedDMXAttributes_Implementation(TArray<FName> & OutAttributeNames)
```

AST · строки 36–43

```
38 Если (bIsEnabled)
40   Вызывает OutAttributeNames.Add(DMXChannel1.Name.Name)
41   Вызывает OutAttributeNames.Add(DMXChannel2.Name.Name)
```

<a id="sym-870419"></a>

## UDMXFixtureComponentDouble::Initialize

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentDouble.cpp, строка 45 · function

```
void UDMXFixtureComponentDouble::Initialize()
```

AST · строки 45–75

```
47 Вызывает Super::Initialize()
50 Перебор — for (auto& Cell : Cells)
53   Вызывает Cell.ChannelInterpolation.Init(FInterpolationData(), 2)
56   Записывает в Cell.ChannelInterpolation[0].InterpolationScale значение InterpolationScale
57   Записывает в Cell.ChannelInterpolation[1].InterpolationScale значение InterpolationScale
60   Записывает в Cell.ChannelInterpolation[0].RangeValue значение FMath::Abs(DMXChannel1.MaxValue - DMXChannel1.MinValue)
61   Записывает в Cell.ChannelInterpolation[1].RangeValue значение FMath::Abs(DMXChannel2.MaxValue - DMXChannel2.MinValue)
64   Записывает в Cell.ChannelInterpolation[0].CurrentValue значение DMXChannel1.DefaultValue
65   Записывает в Cell.ChannelInterpolation[1].CurrentValue значение DMXChannel2.DefaultValue
67   Записывает в Cell.ChannelInterpolation[0].TargetValue значение DMXChannel1.DefaultValue
68   Записывает в Cell.ChannelInterpolation[1].TargetValue значение DMXChannel2.DefaultValue
71 Вызывает InitializeComponent()
73 Вызывает SetChannel1ValueNoInterp(DMXChannel1.DefaultValue)
74 Вызывает SetChannel2ValueNoInterp(DMXChannel2.DefaultValue)
```

<a id="sym-870420"></a>

## UDMXFixtureComponentDouble::GetDMXInterpolatedStep

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentDouble.cpp, строка 77 · function

```
float UDMXFixtureComponentDouble::GetDMXInterpolatedStep(int32 ChannelIndex) const
```

AST · строки 77–86

```
79 Если (CurrentCell && CurrentCell->ChannelInterpolation.Num() == 2)
81   Объявляет — const FInterpolationData& InterpolationData = ChannelIndex == 0 ? CurrentCell->ChannelInterpolation[0] : CurrentCell->ChannelInterpolation[1];
82   Возвращает InterpolationData.CurrentSpeed * InterpolationData.Direction
85 Возвращает 0.f
```

<a id="sym-870421"></a>

## UDMXFixtureComponentDouble::GetDMXInterpolatedValue

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentDouble.cpp, строка 88 · function

```
float UDMXFixtureComponentDouble::GetDMXInterpolatedValue(int32 ChannelIndex) const
```

AST · строки 88–97

```
90 Если (CurrentCell && CurrentCell->ChannelInterpolation.Num() == 2)
92   Объявляет — const FInterpolationData& InterpolationData = ChannelIndex == 0 ? CurrentCell->ChannelInterpolation[0] : CurrentCell->ChannelInterpolation[1];
93   Возвращает InterpolationData.CurrentValue
96 Возвращает 0.f
```

<a id="sym-870422"></a>

## UDMXFixtureComponentDouble::GetDMXTargetValue

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentDouble.cpp, строка 99 · function

```
float UDMXFixtureComponentDouble::GetDMXTargetValue(int32 ChannelIndex) const
```

AST · строки 99–109

```
101 Если (CurrentCell && CurrentCell->ChannelInterpolation.Num() == 2)
103   Объявляет — const FInterpolationData& InterpolationData = ChannelIndex == 0 ? CurrentCell->ChannelInterpolation[0] : CurrentCell->ChannelInterpolation[1];
105   Возвращает InterpolationData.TargetValue
108 Возвращает 0.f
```

<a id="sym-870423"></a>

## UDMXFixtureComponentDouble::IsDMXInterpolationDone

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentDouble.cpp, строка 111 · function

```
bool UDMXFixtureComponentDouble::IsDMXInterpolationDone(int32 ChannelIndex) const
```

AST · строки 111–121

```
113 Если (CurrentCell && CurrentCell->ChannelInterpolation.Num() == 2)
115   Объявляет — const FInterpolationData& InterpolationData = ChannelIndex == 0 ? CurrentCell->ChannelInterpolation[0] : CurrentCell->ChannelInterpolation[1];
117   Возвращает InterpolationData.IsInterpolationDone()
120 Возвращает 0.f
```

<a id="sym-870424"></a>

## UDMXFixtureComponentDouble::NormalizedToAbsoluteValue

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentDouble.cpp, строка 123 · function

```
float UDMXFixtureComponentDouble::NormalizedToAbsoluteValue(int32 ChannelIndex,float Alpha) const
```

AST · строки 123–135

```
125 Если (CurrentCell && CurrentCell->ChannelInterpolation.Num() == 2)
127   Объявляет — const FDMXChannelData& ChannelData = ChannelIndex == 0 ? DMXChannel1 : DMXChannel2;
129   Объявляет — const float AbsoluteValue = FMath::Lerp(ChannelData.MinValue, ChannelData.MaxValue, Alpha);
131   Возвращает AbsoluteValue
134 Возвращает 0.f
```

<a id="sym-870425"></a>

## UDMXFixtureComponentDouble::IsTargetValid

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentDouble.cpp, строка 137 · function

```
bool UDMXFixtureComponentDouble::IsTargetValid(int32 ChannelIndex,float Target)
```

AST · строки 137–147

```
139 Если (CurrentCell && CurrentCell->ChannelInterpolation.Num() == 2)
141   Объявляет — const FInterpolationData& InterpolationData = ChannelIndex == 0 ? CurrentCell->ChannelInterpolation[0] : CurrentCell->ChannelInterpolation[1];
143   Возвращает InterpolationData.IsTargetValid(Target, SkipThreshold)
146 Возвращает false
```

<a id="sym-870426"></a>

## UDMXFixtureComponentDouble::SetTargetValue

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentDouble.cpp, строка 149 · function

```
void UDMXFixtureComponentDouble::SetTargetValue(int32 ChannelIndex,float AbsoluteValue)
```

AST · строки 149–194

```
151 Если (CurrentCell && CurrentCell->ChannelInterpolation.Num() == 2 && IsTargetValid(ChannelIndex, AbsoluteValue))
155   Объявляет — FInterpolationData& InterpolationData = ChannelIndex == 0 ? CurrentCell->ChannelInterpolation[0] : CurrentCell->ChannelInterpolation[1];
157   Если (bUseInterpolation)
159     Если (InterpolationData.bFirstValueWasSet)
162       Вызывает InterpolationData.Push(AbsoluteValue)
164     Иначе
167       Вызывает InterpolationData.SetValueNoInterp(AbsoluteValue)
168       Записывает в InterpolationData.bFirstValueWasSet значение true
170       Если (ChannelIndex == 0)
172         Вызывает SetChannel1ValueNoInterp(AbsoluteValue)
174       Иначе
176         Вызывает SetChannel2ValueNoInterp(AbsoluteValue)
180   Иначе
182     Вызывает InterpolationData.SetValueNoInterp(AbsoluteValue)
184     Если (ChannelIndex == 0)
186       Вызывает SetChannel1ValueNoInterp(AbsoluteValue)
188     Иначе
190       Вызывает SetChannel2ValueNoInterp(AbsoluteValue)
```

<a id="sym-870427"></a>

## UDMXFixtureComponentSingle::UDMXFixtureComponentSingle

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentSingle.cpp, строка 10 · function

```
UDMXFixtureComponentSingle::UDMXFixtureComponentSingle()
```

Выполняет присваивание PrimaryComponentTick.bCanEverTick из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10–13

```
12 Записывает в PrimaryComponentTick.bCanEverTick значение false
```

<a id="sym-870428"></a>

## UDMXFixtureComponentSingle::PushNormalizedValuesPerAttribute

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentSingle.cpp, строка 15 · function

```
void UDMXFixtureComponentSingle::PushNormalizedValuesPerAttribute(const FDMXNormalizedAttributeValueMap & ValuePerAttribute)
```

AST · строки 15–23

```
17 Объявляет — const float* TargetValuePtr = ValuePerAttribute.Map.Find(DMXChannel.Name);
18 Если (TargetValuePtr)
20   Объявляет — const float RemappedValue = NormalizedToAbsoluteValue(*TargetValuePtr);
21   Вызывает SetTargetValue(RemappedValue)
```

<a id="sym-870429"></a>

## UDMXFixtureComponentSingle::GetSupportedDMXAttributes_Implementation

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentSingle.cpp, строка 25 · function

```
void UDMXFixtureComponentSingle::GetSupportedDMXAttributes_Implementation(TArray<FName> & OutAttributeNames)
```

AST · строки 25–31

```
27 Если (bIsEnabled)
29   Вызывает OutAttributeNames.Add(DMXChannel.Name.Name)
```

<a id="sym-870430"></a>

## UDMXFixtureComponentSingle::Initialize

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentSingle.cpp, строка 33 · function

```
void UDMXFixtureComponentSingle::Initialize()
```

AST · строки 33–59

```
35 Вызывает Super::Initialize()
38 Перебор — for (auto& Cell : Cells)
41   Вызывает Cell.ChannelInterpolation.Init(FInterpolationData(), 1)
44   Записывает в Cell.ChannelInterpolation[0].InterpolationScale значение InterpolationScale
47   Записывает в Cell.ChannelInterpolation[0].RangeValue значение FMath::Abs(DMXChannel.MaxValue - DMXChannel.MinValue)
50   Записывает в Cell.ChannelInterpolation[0].CurrentValue значение DMXChannel.DefaultValue
51   Записывает в Cell.ChannelInterpolation[0].TargetValue значение DMXChannel.DefaultValue
53   Вызывает Cell.ChannelInterpolation[0].StartTravel(DMXChannel.DefaultValue)
56 Вызывает InitializeComponent()
58 Вызывает SetValueNoInterp(DMXChannel.DefaultValue)
```

<a id="sym-870431"></a>

## UDMXFixtureComponentSingle::GetDMXInterpolatedStep

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentSingle.cpp, строка 61 · function

```
float UDMXFixtureComponentSingle::GetDMXInterpolatedStep() const
```

AST · строки 61–69

```
63 Если (CurrentCell && CurrentCell->ChannelInterpolation.Num() == 1)
65   Возвращает (CurrentCell->ChannelInterpolation[0].CurrentSpeed * CurrentCell->ChannelInterpolation[0].Direction)
68 Возвращает 0.f
```

<a id="sym-870432"></a>

## UDMXFixtureComponentSingle::GetDMXInterpolatedValue

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentSingle.cpp, строка 71 · function

```
float UDMXFixtureComponentSingle::GetDMXInterpolatedValue() const
```

AST · строки 71–79

```
73 Если (CurrentCell && CurrentCell->ChannelInterpolation.Num() == 1)
75   Возвращает CurrentCell->ChannelInterpolation[0].CurrentValue
78 Возвращает 0.f
```

<a id="sym-870433"></a>

## UDMXFixtureComponentSingle::GetDMXTargetValue

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentSingle.cpp, строка 81 · function

```
float UDMXFixtureComponentSingle::GetDMXTargetValue() const
```

AST · строки 81–89

```
83 Если (CurrentCell && CurrentCell->ChannelInterpolation.Num() == 1)
85   Возвращает CurrentCell->ChannelInterpolation[0].TargetValue
88 Возвращает 0.f
```

<a id="sym-870434"></a>

## UDMXFixtureComponentSingle::IsDMXInterpolationDone

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentSingle.cpp, строка 91 · function

```
bool UDMXFixtureComponentSingle::IsDMXInterpolationDone() const
```

AST · строки 91–99

```
93 Если (CurrentCell && CurrentCell->ChannelInterpolation.Num() == 1)
95   Возвращает CurrentCell->ChannelInterpolation[0].IsInterpolationDone()
98 Возвращает true
```

<a id="sym-870435"></a>

## UDMXFixtureComponentSingle::NormalizedToAbsoluteValue

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentSingle.cpp, строка 101 · function

```
float UDMXFixtureComponentSingle::NormalizedToAbsoluteValue(float Alpha) const
```

AST · строки 101–111

```
103 Если (CurrentCell && CurrentCell->ChannelInterpolation.Num() == 1)
105   Объявляет — const float AbsoluteValue = FMath::Lerp(DMXChannel.MinValue, DMXChannel.MaxValue, Alpha);
107   Возвращает AbsoluteValue
110 Возвращает 0.f
```

<a id="sym-870436"></a>

## UDMXFixtureComponentSingle::IsTargetValid

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentSingle.cpp, строка 113 · function

```
bool UDMXFixtureComponentSingle::IsTargetValid(float Target)
```

AST · строки 113–121

```
115 Если (CurrentCell && CurrentCell->ChannelInterpolation.Num() == 1)
117   Возвращает CurrentCell->ChannelInterpolation[0].IsTargetValid(Target, SkipThreshold)
120 Возвращает false
```

<a id="sym-870437"></a>

## UDMXFixtureComponentSingle::SetTargetValue

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixtureComponentSingle.cpp, строка 123 · function

```
void UDMXFixtureComponentSingle::SetTargetValue(float AbsoluteValue)
```

AST · строки 123–153

```
125 Если (CurrentCell && CurrentCell->ChannelInterpolation.Num() == 1 && IsTargetValid(AbsoluteValue))
129   Если (bUseInterpolation)
131     Если (CurrentCell->ChannelInterpolation[0].bFirstValueWasSet)
134       Вызывает CurrentCell->ChannelInterpolation[0].Push(AbsoluteValue)
136     Иначе
139       Вызывает CurrentCell->ChannelInterpolation[0].SetValueNoInterp(AbsoluteValue)
140       Записывает в CurrentCell->ChannelInterpolation[0].bFirstValueWasSet значение true
142       Вызывает SetValueNoInterp(AbsoluteValue)
145   Иначе
147     Вызывает CurrentCell->ChannelInterpolation[0].SetValueNoInterp(AbsoluteValue)
150     Вызывает SetValueNoInterp(AbsoluteValue)
```

<a id="sym-870438"></a>

## FDMXFixturesModule::StartupModule

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixturesModule.cpp, строка 7 · function

```
void FDMXFixturesModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-870439"></a>

## FDMXFixturesModule::ShutdownModule

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Private/DMXFixturesModule.cpp, строка 12 · function

```
void FDMXFixturesModule::ShutdownModule()
```

AST · строки 12–16

```
13 Пустое тело функции.
```

<a id="sym-870440"></a>

## ADMXFixtureActor::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActor.h, строка 43 · prototype

```
void ADMXFixtureActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870370)

<a id="sym-870441"></a>

## ADMXFixtureActor::ADMXFixtureActor

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActor.h, строка 48 · prototype

```
ADMXFixtureActor::ADMXFixtureActor()
```

[Разбор связанной реализации](symbols-0871.md#sym-870368)

<a id="sym-870442"></a>

## ADMXFixtureActor::OnMVRGetSupportedDMXAttributes_Implementation

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActor.h, строка 51 · prototype

```
void ADMXFixtureActor::OnMVRGetSupportedDMXAttributes_Implementation(TArray<FName> & OutAttributeNames,TArray<FName> & OutMatrixAttributeNames) const
```

[Разбор связанной реализации](symbols-0871.md#sym-870369)

Комментарий исходника

```
~ Begin DMXMVRFixtureActorInterface interface
```

<a id="sym-870443"></a>

## ADMXFixtureActor::FeedFixtureData

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActor.h, строка 56 · prototype

```
void ADMXFixtureActor::FeedFixtureData()
```

[Разбор связанной реализации](symbols-0871.md#sym-870373)

<a id="sym-870444"></a>

## ADMXFixtureActor::InitializeFixture

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActor.h, строка 85 · prototype

```
void ADMXFixtureActor::InitializeFixture(UStaticMeshComponent * StaticMeshLens,UStaticMeshComponent * StaticMeshBeam)
```

[Разбор связанной реализации](symbols-0871.md#sym-870371)

<a id="sym-870445"></a>

## ADMXFixtureActor::PushNormalizedValuesPerAttribute

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActor.h, строка 88 · prototype

```
void ADMXFixtureActor::PushNormalizedValuesPerAttribute(const FDMXNormalizedAttributeValueMap & ValuePerAttributeMap)
```

[Разбор связанной реализации](symbols-0871.md#sym-870380)

Комментарий исходника

```
Pushes DMX Values to the Fixture. Expects normalized values in the range of 0.0f - 1.0f
```

<a id="sym-870446"></a>

## ADMXFixtureActor::UpdateSpotLightIntensity

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActor.h, строка 97 · prototype

```
void ADMXFixtureActor::UpdateSpotLightIntensity()
```

[Разбор связанной реализации](symbols-0871.md#sym-870372)

Комментарий исходника

```
Updates the spotlight intensity. 
Considers light intensity max, the spotlight intensity scale and the cone angle to compute the intensity. 
Should be used instead of setting the intensity of the spotlight directly.
```

<a id="sym-870447"></a>

## ADMXFixtureActor::SetLightIntensityMax

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActor.h, строка 101 · prototype

```
void ADMXFixtureActor::SetLightIntensityMax(float NewLightIntensityMax)
```

[Разбор связанной реализации](symbols-0871.md#sym-870374)

Комментарий исходника

```
Sets the a new max light intensity
```

<a id="sym-870448"></a>

## ADMXFixtureActor::SetLightDistanceMax

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActor.h, строка 105 · prototype

```
void ADMXFixtureActor::SetLightDistanceMax(float NewLightDistanceMax)
```

[Разбор связанной реализации](symbols-0871.md#sym-870375)

Комментарий исходника

```
Sets a new max light distance
```

<a id="sym-870449"></a>

## ADMXFixtureActor::SetLightColorTemp

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActor.h, строка 109 · prototype

```
void ADMXFixtureActor::SetLightColorTemp(float NewLightColorTemp)
```

[Разбор связанной реализации](symbols-0871.md#sym-870376)

Комментарий исходника

```
Sets a new light color temperature
```

<a id="sym-870450"></a>

## ADMXFixtureActor::SetSpotlightIntensityScale

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActor.h, строка 113 · prototype

```
void ADMXFixtureActor::SetSpotlightIntensityScale(float NewSpotlightIntensityScale)
```

[Разбор связанной реализации](symbols-0871.md#sym-870377)

Комментарий исходника

```
Sets a new spotlight intensity scale
```

<a id="sym-870451"></a>

## ADMXFixtureActor::SetPointlightIntensityScale

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActor.h, строка 117 · prototype

```
void ADMXFixtureActor::SetPointlightIntensityScale(float NewPointlightIntensityScale)
```

[Разбор связанной реализации](symbols-0871.md#sym-870378)

Комментарий исходника

```
Sets a new pointlight intensity scale
```

<a id="sym-870452"></a>

## ADMXFixtureActor::SetLightCastShadow

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActor.h, строка 121 · prototype

```
void ADMXFixtureActor::SetLightCastShadow(bool bLightShouldCastShadow)
```

[Разбор связанной реализации](symbols-0871.md#sym-870379)

Комментарий исходника

```
Sets if the light should cast shadows
```

<a id="sym-870453"></a>

## ADMXFixtureActorBase::ADMXFixtureActorBase

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActorBase.h, строка 20 · prototype

```
ADMXFixtureActorBase::ADMXFixtureActorBase()
```

[Разбор связанной реализации](symbols-0871.md#sym-870381)

<a id="sym-870454"></a>

## ADMXFixtureActorBase::PushNormalizedValuesPerAttribute

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActorBase.h, строка 24 · prototype

```
void ADMXFixtureActorBase::PushNormalizedValuesPerAttribute(const FDMXNormalizedAttributeValueMap & ValuePerAttributeMap)
```

[Разбор связанной реализации](symbols-0871.md#sym-870383)

Комментарий исходника

```
Pushes DMX Values to the Fixture. Expects normalized values in the range of 0.0f - 1.0f
```

<a id="sym-870455"></a>

## ADMXFixtureActorBase::InterpolateDMXComponents

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActorBase.h, строка 27 · prototype

```
void ADMXFixtureActorBase::InterpolateDMXComponents(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0871.md#sym-870382)

<a id="sym-870456"></a>

## ADMXFixtureActorMatrix::ADMXFixtureActorMatrix

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActorMatrix.h, строка 20 · prototype

```
ADMXFixtureActorMatrix::ADMXFixtureActorMatrix()
```

[Разбор связанной реализации](symbols-0871.md#sym-870386)

<a id="sym-870457"></a>

## ADMXFixtureActorMatrix::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActorMatrix.h, строка 25 · prototype

```
void ADMXFixtureActorMatrix::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870387)

<a id="sym-870458"></a>

## ADMXFixtureActorMatrix::OnMVRGetSupportedDMXAttributes_Implementation

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActorMatrix.h, строка 30 · prototype

```
void ADMXFixtureActorMatrix::OnMVRGetSupportedDMXAttributes_Implementation(TArray<FName> & OutAttributeNames,TArray<FName> & OutMatrixAttributeNames) const
```

[Разбор связанной реализации](symbols-0871.md#sym-870388)

Комментарий исходника

```
~ Begin DMXGDTFActorInterface interface
```

<a id="sym-870459"></a>

## ADMXFixtureActorMatrix::GenerateMatrixMesh

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActorMatrix.h, строка 59 · prototype

```
void ADMXFixtureActorMatrix::GenerateMatrixMesh()
```

[Разбор связанной реализации](symbols-0871.md#sym-870394)

<a id="sym-870460"></a>

## ADMXFixtureActorMatrix::GenerateMatrixCells

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActorMatrix.h, строка 60 · prototype

```
void ADMXFixtureActorMatrix::GenerateMatrixCells()
```

[Разбор связанной реализации](symbols-0871.md#sym-870397)

<a id="sym-870461"></a>

## ADMXFixtureActorMatrix::GenerateMatrixBeam

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActorMatrix.h, строка 61 · prototype

```
void ADMXFixtureActorMatrix::GenerateMatrixBeam()
```

[Разбор связанной реализации](symbols-0871.md#sym-870398)

<a id="sym-870462"></a>

## ADMXFixtureActorMatrix::GenerateMatrixChassis

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActorMatrix.h, строка 62 · prototype

```
void ADMXFixtureActorMatrix::GenerateMatrixChassis(FVector TL,FVector BL,FVector BR,FVector TR)
```

[Разбор связанной реализации](symbols-0871.md#sym-870399)

<a id="sym-870463"></a>

## ADMXFixtureActorMatrix::AddQuad

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActorMatrix.h, строка 63 · prototype

```
void ADMXFixtureActorMatrix::AddQuad(FVector TL,FVector BL,FVector BR,FVector TR,FProcMeshTangent Tangent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870400)

<a id="sym-870464"></a>

## ADMXFixtureActorMatrix::UpdateDynamicTexture

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActorMatrix.h, строка 64 · prototype

```
void ADMXFixtureActorMatrix::UpdateDynamicTexture()
```

[Разбор связанной реализации](symbols-0871.md#sym-870393)

<a id="sym-870465"></a>

## ADMXFixtureActorMatrix::GetMatrixAverageColor

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActorMatrix.h, строка 65 · prototype

```
FLinearColor ADMXFixtureActorMatrix::GetMatrixAverageColor()
```

[Разбор связанной реализации](symbols-0871.md#sym-870392)

<a id="sym-870466"></a>

## ADMXFixtureActorMatrix::UpdateMatrixData

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActorMatrix.h, строка 66 · prototype

```
void ADMXFixtureActorMatrix::UpdateMatrixData(int32 RowIndex,int32 CellIndex,int32 ChannelIndex,float Value)
```

[Разбор связанной реализации](symbols-0871.md#sym-870390)

<a id="sym-870467"></a>

## ADMXFixtureActorMatrix::PushFixtureMatrixCellData

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActorMatrix.h, строка 69 · prototype

```
void ADMXFixtureActorMatrix::PushFixtureMatrixCellData(TArray<FDMXCell> MatrixPixelData)
```

[Разбор связанной реализации](symbols-0871.md#sym-870391)

<a id="sym-870468"></a>

## ADMXFixtureActorMatrix::InitializeMatrixFixture

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActorMatrix.h, строка 72 · prototype

```
void ADMXFixtureActorMatrix::InitializeMatrixFixture()
```

[Разбор связанной реализации](symbols-0871.md#sym-870389)

<a id="sym-870469"></a>

## ADMXFixtureActorMatrix::GenerateEditorMatrixMesh

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActorMatrix.h, строка 75 · prototype

```
void ADMXFixtureActorMatrix::GenerateEditorMatrixMesh()
```

[Разбор связанной реализации](symbols-0871.md#sym-870396)

<a id="sym-870470"></a>

## ADMXFixtureActorMatrix::SetDefaultMatrixFixtureState

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureActorMatrix.h, строка 79 · prototype

```
void ADMXFixtureActorMatrix::SetDefaultMatrixFixtureState()
```

[Разбор связанной реализации](symbols-0871.md#sym-870395)

Комментарий исходника

```
Sets the matrix fixture in a defaulted state using default values of its Fixture Components
```

<a id="sym-870471"></a>

## UDMXFixtureComponent::InitCells

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponent.h, строка 44 · prototype

```
void UDMXFixtureComponent::InitCells(int NumCells)
```

[Разбор связанной реализации](symbols-0871.md#sym-870402)

Комментарий исходника

```
Initializes the cells for the fixture
```

<a id="sym-870472"></a>

## UDMXFixtureComponent::UDMXFixtureComponent

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponent.h, строка 47 · prototype

```
UDMXFixtureComponent::UDMXFixtureComponent()
```

[Разбор связанной реализации](symbols-0871.md#sym-870401)

<a id="sym-870473"></a>

## UDMXFixtureComponent::Initialize

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponent.h, строка 51 · prototype

```
void UDMXFixtureComponent::Initialize()
```

[Разбор связанной реализации](symbols-0871.md#sym-870403)

Комментарий исходника

```
Initializes the component
```

<a id="sym-870474"></a>

## UDMXFixtureComponent::SetCurrentCell

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponent.h, строка 54 · prototype

```
void UDMXFixtureComponent::SetCurrentCell(int Index)
```

[Разбор связанной реализации](symbols-0871.md#sym-870404)

Комментарий исходника

```
Sets the cell that is currently active
```

<a id="sym-870475"></a>

## UDMXFixtureComponent::PushNormalizedValuesPerAttribute

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponent.h, строка 57 · prototype

```
void UDMXFixtureComponent::PushNormalizedValuesPerAttribute(const FDMXNormalizedAttributeValueMap & ValuePerAttribute)
```

Явное объявление · строки 57–57

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-870476"></a>

## UDMXFixtureComponent::GetParentFixtureActor

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponent.h, строка 81 · prototype

```
class:ADMXFixtureActor * UDMXFixtureComponent::GetParentFixtureActor()
```

[Разбор связанной реализации](symbols-0871.md#sym-870406)

Комментарий исходника

```
If attached to a DMX Fixture Actor, returns the parent fixture actor.
```

<a id="sym-870477"></a>

## UDMXFixtureComponent::GetTextureCenterColors

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponent.h, строка 88 · prototype

```
TArray<FLinearColor> UDMXFixtureComponent::GetTextureCenterColors(UTexture2D * TextureAtlas,int numTextures,bool bUpdateTextureResource=true)
```

[Разбор связанной реализации](symbols-0871.md#sym-870407)

Комментарий исходника

```
Reads pixel color in the middle of each "Texture" and output linear colors. 
Note, this function locks the GPU to read the color and is slow to call, even if Update TextureResource is not enabled.
```

<a id="sym-870478"></a>

## UDMXFixtureComponent::InterpolateComponent

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponent.h, строка 92 · prototype

```
void UDMXFixtureComponent::InterpolateComponent(float DeltaSeconds)
```

Явное объявление · строки 92–92

```
92 Объявляет событие UDMXFixtureComponent::InterpolateComponent для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-870479"></a>

## UDMXFixtureComponent::InitializeComponent

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponent.h, строка 96 · prototype

```
void UDMXFixtureComponent::InitializeComponent()
```

Явное объявление · строки 96–96

```
96 Объявляет событие UDMXFixtureComponent::InitializeComponent для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-870480"></a>

## UDMXFixtureComponent::GetSupportedDMXAttributes

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponent.h, строка 100 · prototype

```
void UDMXFixtureComponent::GetSupportedDMXAttributes(TArray<FName> & OutAttributeNames)
```

Явное объявление · строки 100–100

```
100 Событие UDMXFixtureComponent::GetSupportedDMXAttributes допускает переопределение в Blueprint. Нативная точка реализации — GetSupportedDMXAttributes_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0871.md#sym-870481)

<a id="sym-870481"></a>

## UDMXFixtureComponent::GetSupportedDMXAttributes_Implementation

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponent.h, строка 101 · function

```
void UDMXFixtureComponent::GetSupportedDMXAttributes_Implementation(TArray<FName> & OutAttributeNames)
```

Границы Ctags · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-870482"></a>

## UDMXFixtureComponent::ApplySpeedScale

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponent.h, строка 104 · prototype

```
void UDMXFixtureComponent::ApplySpeedScale()
```

[Разбор связанной реализации](symbols-0871.md#sym-870405)

Комментарий исходника

```
Applies the speed scale property
```

<a id="sym-870483"></a>

## UDMXFixtureComponent::SetBitResolution

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponent.h, строка 117 · function

```
void UDMXFixtureComponent::SetBitResolution(TMap<FDMXAttributeName,EDMXFixtureSignalFormat> AttributeNameToSignalFormatMap)
```

Границы Ctags · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-870484"></a>

## UDMXFixtureComponent::SetRangeValue

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponent.h, строка 120 · function

```
void UDMXFixtureComponent::SetRangeValue()
```

Границы Ctags · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-870485"></a>

## UDMXFixtureComponentColor::UDMXFixtureComponentColor

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentColor.h, строка 19 · prototype

```
UDMXFixtureComponentColor::UDMXFixtureComponentColor()
```

[Разбор связанной реализации](symbols-0871.md#sym-870409)

<a id="sym-870486"></a>

## UDMXFixtureComponentColor::PushNormalizedValuesPerAttribute

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentColor.h, строка 22 · prototype

```
void UDMXFixtureComponentColor::PushNormalizedValuesPerAttribute(const FDMXNormalizedAttributeValueMap & ValuePerAttribute)
```

[Разбор связанной реализации](symbols-0871.md#sym-870410)

Комментарий исходника

```
~ Begin DMXFixtureComponent interface
```

<a id="sym-870487"></a>

## UDMXFixtureComponentColor::GetSupportedDMXAttributes_Implementation

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentColor.h, строка 23 · prototype

```
void UDMXFixtureComponentColor::GetSupportedDMXAttributes_Implementation(TArray<FName> & OutAttributeNames)
```

[Разбор связанной реализации](symbols-0871.md#sym-870411)

<a id="sym-870488"></a>

## UDMXFixtureComponentColor::Initialize

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentColor.h, строка 39 · prototype

```
void UDMXFixtureComponentColor::Initialize()
```

[Разбор связанной реализации](symbols-0871.md#sym-870412)

Комментарий исходника

```
Initializes the interpolation range of the channels
```

<a id="sym-870489"></a>

## UDMXFixtureComponentColor::SetCurrentCell

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentColor.h, строка 42 · prototype

```
void UDMXFixtureComponentColor::SetCurrentCell(int Index)
```

[Разбор связанной реализации](symbols-0871.md#sym-870413)

Комментарий исходника

```
Sets the current cell
```

<a id="sym-870490"></a>

## UDMXFixtureComponentColor::IsColorValid

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentColor.h, строка 45 · prototype

```
bool UDMXFixtureComponentColor::IsColorValid(const FLinearColor & NewColor) const
```

[Разбор связанной реализации](symbols-0871.md#sym-870414)

Комментарий исходника

```
True if the color is valid for the component
```

<a id="sym-870491"></a>

## UDMXFixtureComponentColor::SetTargetColor

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentColor.h, строка 48 · prototype

```
void UDMXFixtureComponentColor::SetTargetColor(const FLinearColor & NewColor)
```

[Разбор связанной реализации](symbols-0871.md#sym-870415)

Комментарий исходника

```
Sets the target color for the current cell
```

<a id="sym-870492"></a>

## UDMXFixtureComponentColor::SetColorNoInterp

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentColor.h, строка 52 · prototype

```
void UDMXFixtureComponentColor::SetColorNoInterp(const FLinearColor & NewColor)
```

Явное объявление · строки 52–52

```
52 Объявляет событие UDMXFixtureComponentColor::SetColorNoInterp для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-870493"></a>

## UDMXFixtureComponentColor::SetComponent

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentColor.h, строка 65 · function

```
void UDMXFixtureComponentColor::SetComponent(FLinearColor NewColor)
```

Передаёт управление SetColorNoInterp с аргументами NewColor. Сам вызов записан как отдельная инструкция.

AST · строки 65–65

```
65 Вызывает SetColorNoInterp(NewColor)
```

<a id="sym-870494"></a>

## UDMXFixtureComponentDouble::UDMXFixtureComponentDouble

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentDouble.h, строка 16 · prototype

```
UDMXFixtureComponentDouble::UDMXFixtureComponentDouble()
```

[Разбор связанной реализации](symbols-0871.md#sym-870416)

<a id="sym-870495"></a>

## UDMXFixtureComponentDouble::PushNormalizedValuesPerAttribute

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentDouble.h, строка 19 · prototype

```
void UDMXFixtureComponentDouble::PushNormalizedValuesPerAttribute(const FDMXNormalizedAttributeValueMap & ValuePerAttribute)
```

[Разбор связанной реализации](symbols-0871.md#sym-870417)

Комментарий исходника

```
~ Begin DMXFixtureComponent interface
```

<a id="sym-870496"></a>

## UDMXFixtureComponentDouble::GetSupportedDMXAttributes_Implementation

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentDouble.h, строка 20 · prototype

```
void UDMXFixtureComponentDouble::GetSupportedDMXAttributes_Implementation(TArray<FName> & OutAttributeNames)
```

[Разбор связанной реализации](symbols-0871.md#sym-870418)

<a id="sym-870497"></a>

## UDMXFixtureComponentDouble::Initialize

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentDouble.h, строка 32 · prototype

```
void UDMXFixtureComponentDouble::Initialize()
```

[Разбор связанной реализации](symbols-0871.md#sym-870419)

Комментарий исходника

```
Initializes the interpolation range of the channels
```

<a id="sym-870498"></a>

## UDMXFixtureComponentDouble::GetDMXInterpolatedStep

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentDouble.h, строка 36 · prototype

```
float UDMXFixtureComponentDouble::GetDMXInterpolatedStep(int32 ChannelIndex) const
```

[Разбор связанной реализации](symbols-0871.md#sym-870420)

Комментарий исходника

```
Gets the interpolation delta value (step) for this frame
```

<a id="sym-870499"></a>

## UDMXFixtureComponentDouble::GetDMXInterpolatedValue

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentDouble.h, строка 40 · prototype

```
float UDMXFixtureComponentDouble::GetDMXInterpolatedValue(int32 ChannelIndex) const
```

[Разбор связанной реализации](symbols-0871.md#sym-870421)

Комментарий исходника

```
Gets the current interpolated value
```

<a id="sym-870500"></a>

## UDMXFixtureComponentDouble::GetDMXTargetValue

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentDouble.h, строка 44 · prototype

```
float UDMXFixtureComponentDouble::GetDMXTargetValue(int32 ChannelIndex) const
```

[Разбор связанной реализации](symbols-0871.md#sym-870422)

Комментарий исходника

```
Gets the target value towards which the component interpolates
```

<a id="sym-870501"></a>

## UDMXFixtureComponentDouble::IsDMXInterpolationDone

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentDouble.h, строка 48 · prototype

```
bool UDMXFixtureComponentDouble::IsDMXInterpolationDone(int32 ChannelIndex) const
```

[Разбор связанной реализации](symbols-0871.md#sym-870423)

Комментарий исходника

```
True if the target value is reached and no interpolation is required
```

<a id="sym-870502"></a>

## UDMXFixtureComponentDouble::NormalizedToAbsoluteValue

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentDouble.h, строка 51 · prototype

```
float UDMXFixtureComponentDouble::NormalizedToAbsoluteValue(int32 ChannelIndex,float Alpha) const
```

[Разбор связанной реализации](symbols-0871.md#sym-870424)

Комментарий исходника

```
Maps the normalized value to the compoenent's value range
```

<a id="sym-870503"></a>

## UDMXFixtureComponentDouble::IsTargetValid

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentDouble.h, строка 54 · prototype

```
bool UDMXFixtureComponentDouble::IsTargetValid(int32 ChannelIndex,float Target)
```

[Разбор связанной реализации](symbols-0871.md#sym-870425)

Комментарий исходника

```
Returns true, if the target value is valid
```

<a id="sym-870504"></a>

## UDMXFixtureComponentDouble::SetTargetValue

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentDouble.h, строка 57 · prototype

```
void UDMXFixtureComponentDouble::SetTargetValue(int32 ChannelIndex,float Value)
```

[Разбор связанной реализации](symbols-0871.md#sym-870426)

Комментарий исходника

```
Sets the target value for specified channel index. Interpolates to the value if bUseInterpolation is true.
```

<a id="sym-870505"></a>

## UDMXFixtureComponentDouble::SetChannel1ValueNoInterp

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentDouble.h, строка 61 · prototype

```
void UDMXFixtureComponentDouble::SetChannel1ValueNoInterp(float Channel1Value)
```

Явное объявление · строки 61–61

```
61 Объявляет событие UDMXFixtureComponentDouble::SetChannel1ValueNoInterp для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-870506"></a>

## UDMXFixtureComponentDouble::SetChannel2ValueNoInterp

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentDouble.h, строка 65 · prototype

```
void UDMXFixtureComponentDouble::SetChannel2ValueNoInterp(float Channel2Value)
```

Явное объявление · строки 65–65

```
65 Объявляет событие UDMXFixtureComponentDouble::SetChannel2ValueNoInterp для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-870507"></a>

## UDMXFixtureComponentDouble::Push

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentDouble.h, строка 73 · function

```
void UDMXFixtureComponentDouble::Push(int32 ChannelIndex,float Target)
```

Передаёт управление SetTargetValue с аргументами ChannelIndex, Target. Сам вызов записан как отдельная инструкция.

AST · строки 73–73

```
73 Вызывает SetTargetValue(ChannelIndex, Target)
```

<a id="sym-870508"></a>

## UDMXFixtureComponentDouble::SetTarget

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentDouble.h, строка 76 · function

```
void UDMXFixtureComponentDouble::SetTarget(int32 ChannelIndex,float Target)
```

Передаёт управление SetTargetValue с аргументами ChannelIndex, Target. Сам вызов записан как отдельная инструкция.

AST · строки 76–76

```
76 Вызывает SetTargetValue(ChannelIndex, Target)
```

<a id="sym-870509"></a>

## UDMXFixtureComponentDouble::DMXInterpolatedStep

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentDouble.h, строка 79 · function

```
float UDMXFixtureComponentDouble::DMXInterpolatedStep(int32 ChannelIndex)
```

Возвращает результат GetDMXInterpolatedStep с аргументами ChannelIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает GetDMXInterpolatedStep(ChannelIndex)
```

<a id="sym-870510"></a>

## UDMXFixtureComponentDouble::DMXInterpolatedValue

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentDouble.h, строка 82 · function

```
float UDMXFixtureComponentDouble::DMXInterpolatedValue(int32 ChannelIndex)
```

Возвращает результат GetDMXInterpolatedValue с аргументами ChannelIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает GetDMXInterpolatedValue(ChannelIndex)
```

<a id="sym-870511"></a>

## UDMXFixtureComponentDouble::DMXTargetValue

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentDouble.h, строка 85 · function

```
float UDMXFixtureComponentDouble::DMXTargetValue(int32 ChannelIndex)
```

Возвращает результат GetDMXTargetValue с аргументами ChannelIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает GetDMXTargetValue(ChannelIndex)
```

<a id="sym-870512"></a>

## UDMXFixtureComponentDouble::RemapValue

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentDouble.h, строка 88 · function

```
float UDMXFixtureComponentDouble::RemapValue(int32 ChannelIndex,float Alpha)
```

Возвращает результат NormalizedToAbsoluteValue с аргументами ChannelIndex, Alpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает NormalizedToAbsoluteValue(ChannelIndex, Alpha)
```

<a id="sym-870513"></a>

## UDMXFixtureComponentDouble::SetComponentChannel1

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentDouble.h, строка 91 · function

```
void UDMXFixtureComponentDouble::SetComponentChannel1(float NewValue)
```

Передаёт управление SetChannel1ValueNoInterp с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 91–91

```
91 Вызывает SetChannel1ValueNoInterp(NewValue)
```

<a id="sym-870514"></a>

## UDMXFixtureComponentDouble::SetComponentChannel2

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentDouble.h, строка 94 · function

```
void UDMXFixtureComponentDouble::SetComponentChannel2(float NewValue)
```

Передаёт управление SetChannel2ValueNoInterp с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 94–94

```
94 Вызывает SetChannel2ValueNoInterp(NewValue)
```

<a id="sym-870515"></a>

## UDMXFixtureComponentSingle::UDMXFixtureComponentSingle

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentSingle.h, строка 16 · prototype

```
UDMXFixtureComponentSingle::UDMXFixtureComponentSingle()
```

[Разбор связанной реализации](symbols-0871.md#sym-870427)

<a id="sym-870516"></a>

## UDMXFixtureComponentSingle::PushNormalizedValuesPerAttribute

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentSingle.h, строка 19 · prototype

```
void UDMXFixtureComponentSingle::PushNormalizedValuesPerAttribute(const FDMXNormalizedAttributeValueMap & ValuePerAttribute)
```

[Разбор связанной реализации](symbols-0871.md#sym-870428)

Комментарий исходника

```
~ Begin DMXFixtureComponent interface
```

<a id="sym-870517"></a>

## UDMXFixtureComponentSingle::GetSupportedDMXAttributes_Implementation

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentSingle.h, строка 20 · prototype

```
void UDMXFixtureComponentSingle::GetSupportedDMXAttributes_Implementation(TArray<FName> & OutAttributeNames)
```

[Разбор связанной реализации](symbols-0871.md#sym-870429)

<a id="sym-870518"></a>

## UDMXFixtureComponentSingle::Initialize

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentSingle.h, строка 27 · prototype

```
void UDMXFixtureComponentSingle::Initialize()
```

[Разбор связанной реализации](symbols-0871.md#sym-870430)

Комментарий исходника

```
Initializes the interpolation range of the channels
```

<a id="sym-870519"></a>

## UDMXFixtureComponentSingle::GetDMXInterpolatedStep

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentSingle.h, строка 31 · prototype

```
float UDMXFixtureComponentSingle::GetDMXInterpolatedStep() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870431)

Комментарий исходника

```
Gets the interpolation delta value (step) for this frame
```

<a id="sym-870520"></a>

## UDMXFixtureComponentSingle::GetDMXInterpolatedValue

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentSingle.h, строка 35 · prototype

```
float UDMXFixtureComponentSingle::GetDMXInterpolatedValue() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870432)

Комментарий исходника

```
Gets the current interpolated value
```

<a id="sym-870521"></a>

## UDMXFixtureComponentSingle::GetDMXTargetValue

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentSingle.h, строка 39 · prototype

```
float UDMXFixtureComponentSingle::GetDMXTargetValue() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870433)

Комментарий исходника

```
Gets the target value towards which the component interpolates
```

<a id="sym-870522"></a>

## UDMXFixtureComponentSingle::IsDMXInterpolationDone

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentSingle.h, строка 43 · prototype

```
bool UDMXFixtureComponentSingle::IsDMXInterpolationDone() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870434)

Комментарий исходника

```
True if the target value is reached and no interpolation is required
```

<a id="sym-870523"></a>

## UDMXFixtureComponentSingle::NormalizedToAbsoluteValue

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentSingle.h, строка 46 · prototype

```
float UDMXFixtureComponentSingle::NormalizedToAbsoluteValue(float Alpha) const
```

[Разбор связанной реализации](symbols-0871.md#sym-870435)

Комментарий исходника

```
Maps the normalized value to the compoenent's value range
```

<a id="sym-870524"></a>

## UDMXFixtureComponentSingle::IsTargetValid

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentSingle.h, строка 49 · prototype

```
bool UDMXFixtureComponentSingle::IsTargetValid(float Target)
```

[Разбор связанной реализации](symbols-0871.md#sym-870436)

Комментарий исходника

```
Retuns true if the target differs from the previous target, and when interpolating, from the current value
```

<a id="sym-870525"></a>

## UDMXFixtureComponentSingle::SetTargetValue

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentSingle.h, строка 52 · prototype

```
void UDMXFixtureComponentSingle::SetTargetValue(float AbsoluteValue)
```

[Разбор связанной реализации](symbols-0871.md#sym-870437)

Комментарий исходника

```
Sets the target value. Interpolates to the value if bUseInterpolation is true. Expects the value to be in value range of the component
```

<a id="sym-870526"></a>

## UDMXFixtureComponentSingle::SetValueNoInterp

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentSingle.h, строка 56 · prototype

```
void UDMXFixtureComponentSingle::SetValueNoInterp(float NewValue)
```

Явное объявление · строки 56–56

```
56 Объявляет событие UDMXFixtureComponentSingle::SetValueNoInterp для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-870527"></a>

## UDMXFixtureComponentSingle::Push

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentSingle.h, строка 64 · function

```
void UDMXFixtureComponentSingle::Push(float Target)
```

Передаёт управление SetTargetValue с аргументами Target. Сам вызов записан как отдельная инструкция.

AST · строки 64–64

```
64 Вызывает SetTargetValue(Target)
```

<a id="sym-870528"></a>

## UDMXFixtureComponentSingle::SetTarget

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentSingle.h, строка 67 · function

```
void UDMXFixtureComponentSingle::SetTarget(float Target)
```

Передаёт управление SetTargetValue с аргументами Target. Сам вызов записан как отдельная инструкция.

AST · строки 67–67

```
67 Вызывает SetTargetValue(Target)
```

<a id="sym-870529"></a>

## UDMXFixtureComponentSingle::DMXInterpolatedStep

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentSingle.h, строка 70 · function

```
float UDMXFixtureComponentSingle::DMXInterpolatedStep()
```

Возвращает результат GetDMXInterpolatedStep без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает GetDMXInterpolatedStep()
```

<a id="sym-870530"></a>

## UDMXFixtureComponentSingle::DMXInterpolatedValue

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentSingle.h, строка 73 · function

```
float UDMXFixtureComponentSingle::DMXInterpolatedValue()
```

Возвращает результат GetDMXInterpolatedValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает GetDMXInterpolatedValue()
```

<a id="sym-870531"></a>

## UDMXFixtureComponentSingle::DMXTargetValue

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentSingle.h, строка 76 · function

```
float UDMXFixtureComponentSingle::DMXTargetValue()
```

Возвращает результат GetDMXTargetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает GetDMXTargetValue()
```

<a id="sym-870532"></a>

## UDMXFixtureComponentSingle::RemapValue

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentSingle.h, строка 79 · function

```
float UDMXFixtureComponentSingle::RemapValue(float Alpha)
```

Возвращает результат NormalizedToAbsoluteValue с аргументами Alpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает NormalizedToAbsoluteValue(Alpha)
```

<a id="sym-870533"></a>

## UDMXFixtureComponentSingle::SetComponent

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixtureComponentSingle.h, строка 82 · function

```
void UDMXFixtureComponentSingle::SetComponent(float NewValue)
```

Передаёт управление SetValueNoInterp с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 82–82

```
82 Вызывает SetValueNoInterp(NewValue)
```

<a id="sym-870534"></a>

## FDMXFixturesModule::StartupModule

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixturesModule.h, строка 14 · prototype

```
void FDMXFixturesModule::StartupModule()
```

[Разбор связанной реализации](symbols-0871.md#sym-870438)

<a id="sym-870535"></a>

## FDMXFixturesModule::ShutdownModule

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixturesModule.h, строка 15 · prototype

```
void FDMXFixturesModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0871.md#sym-870439)

<a id="sym-870536"></a>

## FDMXFixturesModule::Get

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixturesModule.h, строка 17 · function

```
FDMXFixturesModule & FDMXFixturesModule::Get()
```

Границы Ctags · строки 17–20

```
19 Возвращает FModuleManager::LoadModuleChecked< FDMXFixturesModule >("DMXFixtures")
```

<a id="sym-870537"></a>

## FDMXFixturesModule::IsAvailable

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXFixturesModule.h, строка 22 · function

```
bool FDMXFixturesModule::IsAvailable()
```

AST · строки 22–25

```
24 Возвращает FModuleManager::Get().IsModuleLoaded("DMXFixtures")
```

<a id="sym-870538"></a>

## FInterpolationData::FInterpolationData

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXInterpolation.h, строка 31 · function

```
FInterpolationData::FInterpolationData()
```

AST · строки 31–51

```
33 Записывает в IsUpdating значение false
34 Записывает в InterpolationScale значение 1.0f
35 Записывает в RangeValue значение 1.0f
36 Записывает в TargetValue значение 0.0f
37 Записывает в CurrentValue значение 0.0f
38 Записывает в Direction значение 0.0f
39 Записывает в TotalTravel значение 0.0f
40 Записывает в ToTravel значение 0.0f
41 Записывает в PreviousT значение 0.0f
42 Записывает в PreviousStep значение 0.0f
43 Записывает в CurrentSpeed значение 0.0f
44 Записывает в SpeedMinimum значение 50.0f
45 Записывает в AccelerationThreshold значение 0.5f
46 Записывает в SpeedIncMin значение 15.0f
47 Записывает в SpeedIncMid значение 20.0f
48 Записывает в SpeedIncMax значение 30.0f
50 Записывает в bFirstValueWasSet значение false
```

<a id="sym-870539"></a>

## FInterpolationData::IsTargetValid

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXInterpolation.h, строка 53 · function

```
bool FInterpolationData::IsTargetValid(float Value,float SkipThreshold) const
```

AST · строки 53–56

```
55 Возвращает FMath::Abs(TargetValue - Value) >= SkipThreshold
```

<a id="sym-870540"></a>

## FInterpolationData::SetValueNoInterp

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXInterpolation.h, строка 58 · function

```
void FInterpolationData::SetValueNoInterp(float NewValue)
```

AST · строки 58–62

```
60 Записывает в CurrentValue значение NewValue
61 Записывает в TargetValue значение NewValue
```

<a id="sym-870541"></a>

## FInterpolationData::IsInterpolationDone

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXInterpolation.h, строка 64 · function

```
bool FInterpolationData::IsInterpolationDone() const
```

Результат определяет оператор < для левого операнда ToTravel и правого операнда 0.05f.

AST · строки 64–67

```
66 Возвращает ToTravel < 0.05f
```

<a id="sym-870542"></a>

## FInterpolationData::EndInterpolation

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXInterpolation.h, строка 69 · function

```
void FInterpolationData::EndInterpolation()
```

AST · строки 69–79

```
71 Записывает в CurrentValue значение TargetValue
72 Записывает в Direction значение 0.0f
73 Записывает в TotalTravel значение 0.0f
74 Записывает в ToTravel значение 0.0f
75 Записывает в PreviousT значение 0.0f
76 Записывает в PreviousStep значение 0.0f
77 Записывает в AccelerationThreshold значение 0.5f
78 Записывает в IsUpdating значение false
```

<a id="sym-870543"></a>

## FInterpolationData::StartTravel

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXInterpolation.h, строка 81 · function

```
void FInterpolationData::StartTravel(float NewTarget)
```

AST · строки 81–90

```
83 Записывает в IsUpdating значение true
84 Записывает в Direction значение (TargetValue < NewTarget) ? 1.0f : -1.0f
85 Объявляет — float Travel = FMath::Abs(TargetValue - NewTarget);
86 Записывает в TotalTravel значение Travel
87 Записывает в ToTravel значение Travel
88 Записывает в CurrentSpeed значение SpeedIncMid * InterpolationScale
89 Записывает в TargetValue значение NewTarget
```

<a id="sym-870544"></a>

## FInterpolationData::UpdateTravel

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXInterpolation.h, строка 92 · function

```
void FInterpolationData::UpdateTravel(float NewTarget)
```

AST · строки 92–117

```
94 Объявляет — float TravelDelta = (TargetValue - NewTarget) * Direction * -1.0f;
95 Если (CurrentValue * Direction < NewTarget * Direction)
98   Записывает в TotalTravel значение FMath::Max(TotalTravel + TravelDelta, 0.0f)
99   Записывает в ToTravel значение FMath::Max(ToTravel + TravelDelta, 0.0f)
100   Записывает в TargetValue значение NewTarget
103   Объявляет — float CurrentT = UKismetMathLibrary::SafeDivide(TotalTravel - ToTravel, TotalTravel);
104   Обновляет CurrentT операцией *= с 1.1f
105   Записывает в AccelerationThreshold значение FMath::Clamp(CurrentT, 0.5f, 0.9f)
107 Иначе
110   Объявляет — float Travel = FMath::Abs(NewTarget - CurrentValue);
111   Записывает в TotalTravel значение Travel
112   Записывает в ToTravel значение Travel
113   Обновляет Direction операцией *= с -1.0f
114   Записывает в TargetValue значение NewTarget
115   Записывает в CurrentSpeed значение 0.0f
```

<a id="sym-870545"></a>

## FInterpolationData::Travel

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXInterpolation.h, строка 120 · function

```
void FInterpolationData::Travel(float DeltaSeconds)
```

AST · строки 120–152

```
122 Записывает в TotalTravel значение FMath::Max(TotalTravel, 0.0f)
123 Записывает в ToTravel значение FMath::Max(ToTravel, 0.0f)
125 Объявляет — float CurrentT = UKismetMathLibrary::SafeDivide(TotalTravel - ToTravel, TotalTravel);
126 Записывает в CurrentT значение FMath::Clamp(CurrentT, 0.0f, 1.0f)
128 Объявляет — float CurrentStep = FMath::SmoothStep(0.0f, 1.0f, CurrentT);
129 Объявляет — float Derivative = UKismetMathLibrary::SafeDivide(CurrentStep - PreviousStep, CurrentT - PreviousT);
130 Объявляет — float TravelAlpha = FMath::Clamp(TotalTravel / RangeValue, 0.0f, 1.0f);
131 Объявляет — float A = FMath::Lerp(SpeedIncMin * InterpolationScale, SpeedIncMid * InterpolationScale, TravelAlpha);
132 Объявляет — float SpeedInc = FMath::Lerp(A, SpeedIncMax * InterpolationScale, Derivative);
134 Если (CurrentT < AccelerationThreshold)
137   Записывает в CurrentSpeed значение FMath::Max(CurrentSpeed + SpeedInc, 0.0f)
139 Иначе
142   Записывает в CurrentSpeed значение FMath::Max(CurrentSpeed - SpeedInc, SpeedMinimum * InterpolationScale)
146 Записывает в PreviousStep значение CurrentStep
147 Записывает в PreviousT значение CurrentT
150 Записывает в CurrentValue значение CurrentValue + (CurrentSpeed * DeltaSeconds * Direction)
151 Записывает в ToTravel значение ToTravel - FMath::Abs(CurrentSpeed * DeltaSeconds)
```

<a id="sym-870546"></a>

## FInterpolationData::Push

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/Public/DMXInterpolation.h, строка 154 · function

```
void FInterpolationData::Push(float NewTarget)
```

AST · строки 154–164

```
156 Если (IsUpdating)
158   Вызывает UpdateTravel(NewTarget)
160 Иначе
162   Вызывает StartTravel(NewTarget)
```

<a id="sym-870547"></a>

## UDMXGDTF::InitializeFromData

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/DMXGDTF.cpp, строка 10 · function

```
void UDMXGDTF::InitializeFromData(const TArray64<uint8> & Data)
```

AST · строки 10–37

```
12 Объявляет — using namespace UE::DMX::GDTF;
14 Объявляет — const TSharedRef<FDMXZipper> Zip = MakeShared<FDMXZipper>();
15 Если (!Zip->LoadFromData(Data))
17   Завершает вызов без значения
20 Объявляет — TArray64<uint8> DescriptionXmlData;
21 Если (!Zip->GetFileContent(TEXT("Description.xml"), DescriptionXmlData))
23   Завершает вызов без значения
26 Объявляет — FString DescriptionXmlString;
27 Вызывает FFileHelper::BufferToString(DescriptionXmlString, DescriptionXmlData.GetData(), DescriptionXmlData.Num())
29 Объявляет — const TSharedRef<FXmlFile> XmlFile = MakeShared<FXmlFile>();
30 Если (!XmlFile->LoadFile(DescriptionXmlString, EConstructMethod::ConstructFromBuffer))
32   Завершает вызов без значения
35 Записывает в Description значение MakeShared<FDMXGDTFDescription>()
36 Вызывает Description->InitializeFromDescriptionXml(XmlFile)
```

<a id="sym-870548"></a>

## UDMXGDTF::InitializeFromFixtureType

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/DMXGDTF.cpp, строка 39 · function

```
void UDMXGDTF::InitializeFromFixtureType(const TSharedRef<FDMXGDTFFixtureType> & InFixtureType)
```

AST · строки 39–43

```
41 Записывает в Description значение MakeShared<FDMXGDTFDescription>()
42 Вызывает Description->InitializeFromFixtureType(InFixtureType)
```

<a id="sym-870549"></a>

## UDMXGDTF::ExportAsXml

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/DMXGDTF.cpp, строка 45 · function

```
TSharedPtr<FXmlFile> UDMXGDTF::ExportAsXml() const
```

Возвращает результат Description->ExportAsXml без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает Description->ExportAsXml()
```

<a id="sym-870550"></a>

## FDMXGDTFColorCIE1931xyY::ToString

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/DMXGDTFColorCIE1931xyY.cpp, строка 5 · function

```
FString FDMXGDTFColorCIE1931xyY::ToString() const
```

AST · строки 5–13

```
7 Объявляет — constexpr int32 SignificantDigits = 6;
8 Объявляет — const FString XString = FString::SanitizeFloat(X, SignificantDigits);
9 Объявляет — const FString YString = FString::SanitizeFloat(Y, SignificantDigits);
10 Объявляет — const FString ZString = FString::SanitizeFloat(YY, SignificantDigits);
12 Возвращает FString::Printf(TEXT("%s,%s,%s"), *XString, *YString, *ZString)
```

<a id="sym-870551"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/DMXGDTFLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(LogDMXGDTF,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-870552"></a>

## UE::DMX::GDTF::FDMXGDTFActivationGroup::FDMXGDTFActivationGroup

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/AttributeDefinitions/DMXGDTFActivationGroup.cpp, строка 10 · function

```
UE::DMX::GDTF::FDMXGDTFActivationGroup::FDMXGDTFActivationGroup(const TSharedRef<FDMXGDTFAttributeDefinitions> & InAttributeDefinitions)
```

AST · строки 10–12

```
11 Инициализирует — : OuterAttributeDefinitions(InAttributeDefinitions)
12 Пустое тело функции.
```

<a id="sym-870553"></a>

## UE::DMX::GDTF::FDMXGDTFActivationGroup::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/AttributeDefinitions/DMXGDTFActivationGroup.cpp, строка 14 · function

```
void UE::DMX::GDTF::FDMXGDTFActivationGroup::Initialize(const FXmlNode & XmlNode)
```

AST · строки 14–18

```
16 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Name"), Name)
```

<a id="sym-870554"></a>

## UE::DMX::GDTF::FDMXGDTFActivationGroup::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/AttributeDefinitions/DMXGDTFActivationGroup.cpp, строка 20 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFActivationGroup::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 20–26

```
22 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Name"), Name);
25 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870555"></a>

## UE::DMX::GDTF::FDMXGDTFAttribute::FDMXGDTFAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/AttributeDefinitions/DMXGDTFAttribute.cpp, строка 13 · function

```
UE::DMX::GDTF::FDMXGDTFAttribute::FDMXGDTFAttribute(const TSharedRef<FDMXGDTFAttributeDefinitions> & InAttributeDefinitions)
```

AST · строки 13–15

```
14 Инициализирует — : OuterAttributeDefinitions(InAttributeDefinitions)
15 Пустое тело функции.
```

<a id="sym-870556"></a>

## UE::DMX::GDTF::FDMXGDTFAttribute::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/AttributeDefinitions/DMXGDTFAttribute.cpp, строка 17 · function

```
void UE::DMX::GDTF::FDMXGDTFAttribute::Initialize(const FXmlNode & XmlNode)
```

AST · строки 17–28

```
19 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Name"), Name) .GetAttribute(TEXT("Pretty"), Pretty) .GetAttribute(TEXT("PhysicalUnit"), PhysicalUnit) .GetAttribute(TEXT("ActivationGroup"), ActivationGroup) .GetAttribute(TEXT("Feature"), Feature) .GetAttribute(TEXT("MainAttribute"), MainAttribute) .GetAttribute(TEXT("Color"), Color) .CreateChildren(TEXT("SubphysicalUnit"), SubpyhsicalUnitArray)
```

<a id="sym-870557"></a>

## UE::DMX::GDTF::FDMXGDTFAttribute::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/AttributeDefinitions/DMXGDTFAttribute.cpp, строка 30 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFAttribute::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 30–47

```
32 Объявляет — const FString DefaultActivationGroup = TEXT("");
33 Объявляет — const FString DefaultMainAttribute = TEXT("");
34 Объявляет — const FDMXGDTFColorCIE1931xyY DefaultColor = { 0.f, 0.f, 0.f };
36 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Name"), Name) .SetAttribute(TEXT("Pretty"), Pretty) .SetAttribute(TEXT("PhysicalUnit"), PhysicalUnit) .SetAttribute(TEXT("ActivationGroup"), ActivationGroup, DefaultActivationGroup) .SetAttribute(TEXT("Feature"), Feature) .SetAttribute(TEXT("MainAttribute"), MainAttribute, DefaultMainAttribute) .SetAttribute(TEXT("Color"), Color, DefaultColor) .AppendChildren(TEXT("SubphysicalUnit"), SubpyhsicalUnitArray);
46 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870558"></a>

## UE::DMX::GDTF::FDMXGDTFAttribute::ResolveActivationGroup

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/AttributeDefinitions/DMXGDTFAttribute.cpp, строка 49 · function

```
TSharedPtr<FDMXGDTFActivationGroup> UE::DMX::GDTF::FDMXGDTFAttribute::ResolveActivationGroup() const
```

AST · строки 49–57

```
51 Если (const TSharedPtr<FDMXGDTFAttributeDefinitions> AttributeDefinitions = OuterAttributeDefinitions.Pin())
53   Возвращает AttributeDefinitions->FindActivationGroup(ActivationGroup)
56 Возвращает nullptr
```

<a id="sym-870559"></a>

## UE::DMX::GDTF::FDMXGDTFAttribute::ResolveFeature

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/AttributeDefinitions/DMXGDTFAttribute.cpp, строка 59 · function

```
TSharedPtr<FDMXGDTFFeature> UE::DMX::GDTF::FDMXGDTFAttribute::ResolveFeature() const
```

AST · строки 59–72

```
61 Если (const TSharedPtr<FDMXGDTFAttributeDefinitions> AttributeDefinitions = OuterAttributeDefinitions.Pin())
63   Объявляет — TArray<FString> Link;
64   Вызывает Feature.ParseIntoArray(Link, TEXT("."))
65   Если (Link.Num() == 2)
67     Возвращает AttributeDefinitions->FindFeature(Link[0], Link[1])
71 Возвращает nullptr
```

<a id="sym-870560"></a>

## UE::DMX::GDTF::FDMXGDTFAttribute::ResolveMainAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/AttributeDefinitions/DMXGDTFAttribute.cpp, строка 74 · function

```
TSharedPtr<FDMXGDTFAttribute> UE::DMX::GDTF::FDMXGDTFAttribute::ResolveMainAttribute() const
```

AST · строки 74–82

```
76 Если (const TSharedPtr<FDMXGDTFAttributeDefinitions> AttributeDefinitions = OuterAttributeDefinitions.Pin())
78   Возвращает AttributeDefinitions->FindAttribute(MainAttribute)
81 Возвращает nullptr
```

<a id="sym-870561"></a>

## UE::DMX::GDTF::FDMXGDTFAttributeDefinitions::FDMXGDTFAttributeDefinitions

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/AttributeDefinitions/DMXGDTFAttributeDefinitions.cpp, строка 15 · function

```
UE::DMX::GDTF::FDMXGDTFAttributeDefinitions::FDMXGDTFAttributeDefinitions(const TSharedRef<FDMXGDTFFixtureType> & InFixtureType)
```

AST · строки 15–16

```
16 Пустое тело функции.
```

<a id="sym-870562"></a>

## UE::DMX::GDTF::FDMXGDTFAttributeDefinitions::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/AttributeDefinitions/DMXGDTFAttributeDefinitions.cpp, строка 18 · function

```
void UE::DMX::GDTF::FDMXGDTFAttributeDefinitions::Initialize(const FXmlNode & XmlNode)
```

AST · строки 18–24

```
20 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .CreateChildCollection(TEXT("ActivationGroups"), TEXT("ActivationGroup"), ActivationGroups) .CreateChildCollection(TEXT("FeatureGroups"), TEXT("FeatureGroup"), FeatureGroups) .CreateChildCollection(TEXT("Attributes"), TEXT("Attribute"), Attributes)
```

<a id="sym-870563"></a>

## UE::DMX::GDTF::FDMXGDTFAttributeDefinitions::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/AttributeDefinitions/DMXGDTFAttributeDefinitions.cpp, строка 26 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFAttributeDefinitions::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 26–34

```
28 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .AppendChildCollection(TEXT("ActivationGroups"), TEXT("ActivationGroup"), ActivationGroups) .AppendChildCollection(TEXT("FeatureGroups"), TEXT("FeatureGroup"), FeatureGroups) .AppendChildCollection(TEXT("Attributes"), TEXT("Attribute"), Attributes);
33 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870564"></a>

## UE::DMX::GDTF::FDMXGDTFAttributeDefinitions::FindActivationGroup

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/AttributeDefinitions/DMXGDTFAttributeDefinitions.cpp, строка 36 · function

```
TSharedPtr<FDMXGDTFActivationGroup> UE::DMX::GDTF::FDMXGDTFAttributeDefinitions::FindActivationGroup(const FString & ActivationGroupName) const
```

AST · строки 36–44

```
38 Если (const TSharedPtr<FDMXGDTFActivationGroup>* ActivationGroupPtr = Algo::FindBy(ActivationGroups, ActivationGroupName, &FDMXGDTFActivationGroup::Name))
40   Возвращает *ActivationGroupPtr
43 Возвращает nullptr
```

<a id="sym-870565"></a>

## UE::DMX::GDTF::FDMXGDTFAttributeDefinitions::FindAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/AttributeDefinitions/DMXGDTFAttributeDefinitions.cpp, строка 46 · function

```
TSharedPtr<FDMXGDTFAttribute> UE::DMX::GDTF::FDMXGDTFAttributeDefinitions::FindAttribute(const FString & AttributeName) const
```

AST · строки 46–54

```
48 Если (const TSharedPtr<FDMXGDTFAttribute>* AttributePtr = Algo::FindBy(Attributes, AttributeName, &FDMXGDTFAttribute::Name))
50   Возвращает *AttributePtr
53 Возвращает nullptr
```

<a id="sym-870566"></a>

## UE::DMX::GDTF::FDMXGDTFAttributeDefinitions::FindFeature

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/AttributeDefinitions/DMXGDTFAttributeDefinitions.cpp, строка 56 · function

```
TSharedPtr<FDMXGDTFFeature> UE::DMX::GDTF::FDMXGDTFAttributeDefinitions::FindFeature(const FString & FeatureGroupName,const FString & FeatureName) const
```

AST · строки 56–67

```
58 Если (const TSharedPtr<FDMXGDTFFeatureGroup>* FeatureGroupPtr = Algo::FindBy(FeatureGroups, FeatureGroupName, &FDMXGDTFFeatureGroup::Name))
60   Если (const TSharedPtr<FDMXGDTFFeature>* FeaturePtr = Algo::FindBy((*FeatureGroupPtr)->FeatureArray, FeatureName, &FDMXGDTFFeature::Name))
62     Возвращает *FeaturePtr
66 Возвращает nullptr
```

<a id="sym-870567"></a>

## UE::DMX::GDTF::FDMXGDTFFeature::FDMXGDTFFeature

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/AttributeDefinitions/DMXGDTFFeature.cpp, строка 10 · function

```
UE::DMX::GDTF::FDMXGDTFFeature::FDMXGDTFFeature(const TSharedRef<FDMXGDTFFeatureGroup> & InFeatureGroup)
```

AST · строки 10–12

```
11 Инициализирует — : OuterFeatureGroup(InFeatureGroup)
12 Пустое тело функции.
```

<a id="sym-870568"></a>

## UE::DMX::GDTF::FDMXGDTFFeature::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/AttributeDefinitions/DMXGDTFFeature.cpp, строка 14 · function

```
void UE::DMX::GDTF::FDMXGDTFFeature::Initialize(const FXmlNode & XmlNode)
```

AST · строки 14–18

```
16 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Name"), Name)
```

<a id="sym-870569"></a>

## UE::DMX::GDTF::FDMXGDTFFeature::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/AttributeDefinitions/DMXGDTFFeature.cpp, строка 20 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFFeature::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 20–26

```
22 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Name"), Name);
25 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870570"></a>

## UE::DMX::GDTF::FDMXGDTFFeatureGroup::FDMXGDTFFeatureGroup

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/AttributeDefinitions/DMXGDTFFeatureGroup.cpp, строка 11 · function

```
UE::DMX::GDTF::FDMXGDTFFeatureGroup::FDMXGDTFFeatureGroup(const TSharedRef<FDMXGDTFAttributeDefinitions> & InAttributeDefinitions)
```

AST · строки 11–13

```
12 Инициализирует — : OuterAttributeDefinitions(InAttributeDefinitions)
13 Пустое тело функции.
```

<a id="sym-870571"></a>

## UE::DMX::GDTF::FDMXGDTFFeatureGroup::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/AttributeDefinitions/DMXGDTFFeatureGroup.cpp, строка 15 · function

```
void UE::DMX::GDTF::FDMXGDTFFeatureGroup::Initialize(const FXmlNode & XmlNode)
```

AST · строки 15–21

```
17 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Name"), Name) .GetAttribute(TEXT("Pretty"), Pretty) .CreateChildren(TEXT("Feature"), FeatureArray)
```

<a id="sym-870572"></a>

## UE::DMX::GDTF::FDMXGDTFFeatureGroup::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/AttributeDefinitions/DMXGDTFFeatureGroup.cpp, строка 23 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFFeatureGroup::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 23–31

```
25 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Name"), Name) .SetAttribute(TEXT("Pretty"), Pretty) .AppendChildren(TEXT("Feature"), FeatureArray);
30 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870573"></a>

## UE::DMX::GDTF::FDMXGDTFSubphysicalUnit::FDMXGDTFSubphysicalUnit

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/AttributeDefinitions/DMXGDTFSubphysicalUnit.cpp, строка 11 · function

```
UE::DMX::GDTF::FDMXGDTFSubphysicalUnit::FDMXGDTFSubphysicalUnit(const TSharedRef<FDMXGDTFAttribute> & InAttribute)
```

AST · строки 11–13

```
12 Инициализирует — : OuterAttribute(InAttribute)
13 Пустое тело функции.
```

<a id="sym-870574"></a>

## UE::DMX::GDTF::FDMXGDTFSubphysicalUnit::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/AttributeDefinitions/DMXGDTFSubphysicalUnit.cpp, строка 15 · function

```
void UE::DMX::GDTF::FDMXGDTFSubphysicalUnit::Initialize(const FXmlNode & XmlNode)
```

AST · строки 15–22

```
17 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Type"), Type) .GetAttribute(TEXT("PhysicalUnit"), PhysicalUnit) .GetAttribute(TEXT("PhysicalFrom"), PhysicalFrom) .GetAttribute(TEXT("PhysicalTo"), PhysicalTo)
```

<a id="sym-870575"></a>

## UE::DMX::GDTF::FDMXGDTFSubphysicalUnit::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/AttributeDefinitions/DMXGDTFSubphysicalUnit.cpp, строка 24 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFSubphysicalUnit::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 24–33

```
26 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Type"), Type) .SetAttribute(TEXT("PhysicalUnit"), PhysicalUnit) .SetAttribute(TEXT("PhysicalFrom"), PhysicalFrom) .SetAttribute(TEXT("PhysicalTo"), PhysicalTo);
32 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870576"></a>

## UE::DMX::GDTF::FDMXGDTFDescription::InitializeFromDescriptionXml

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXGDTFDescription.cpp, строка 13 · function

```
void UE::DMX::GDTF::FDMXGDTFDescription::InitializeFromDescriptionXml(const TSharedRef<FXmlFile> & DescriptionXml)
```

AST · строки 13–69

```
16 Объявляет — FXmlNode* RootNode = DescriptionXml->GetRootNode();
17 Если (!RootNode)
19   Вызывает UE_LOGF(LogDMXGDTF, Warning, "Cannot parse GDTF file. Description node is invalid.")
20   Завершает вызов без значения
23 Объявляет — constexpr TCHAR DataVersionAttributeName[] = TEXT("DataVersion");
24 Объявляет — const FString DataVersionString = RootNode->GetAttribute(DataVersionAttributeName);
26 Объявляет — TArray<FString> MajorAndMinorVerison;
27 Вызывает DataVersionString.ParseIntoArray(MajorAndMinorVerison, TEXT("."), true)
29 Объявляет — int32 MajorVersion;
30 Если (!MajorAndMinorVerison.IsValidIndex(0) || !LexTryParseString<int32>(MajorVersion, *MajorAndMinorVerison[0]))
33   Вызывает UE_LOGF(LogDMXGDTF, Warning, "Invalid GDTF Description.xml. Major Version is not numerical or not set.")
34   Завершает вызов без значения
37 Объявляет — int32 MinorVersion;
38 Если (!MajorAndMinorVerison.IsValidIndex(1) || !LexTryParseString<int32>(MinorVersion, *MajorAndMinorVerison[1]))
41   Вызывает UE_LOGF(LogDMXGDTF, Warning, "Invalid GDTF Description.xml. Minor Version is not numerical or not set.")
42   Завершает вызов без значения
46 Если (FDMXGDTFVersion::MajorVersion < MajorVersion || (FDMXGDTFVersion::MajorVersion == MajorVersion && FDMXGDTFVersion::MinorVersion < MinorVersion))
49   Объявляет — const FText VerMajorText = FText::FromString(MajorAndMinorVerison[0]);
50   Объявляет — const FText VerMinorText = FText::FromString(MajorAndMinorVerison[1]);
51   Объявляет — const FText EngineMajorVerText = FText::FromString(FDMXGDTFVersion::GetMajorVersionAsString());
52   Объявляет — const FText EngineMinorVerText = FText::FromString(FDMXGDTFVersion::GetMinorVersionAsString());
54   Объявляет — const EAppReturnType::Type DialogResult = FMessageDialog::Open(EAppMsgType::YesNo, FText::Format(NSLOCTEXT("UDMXGDTFDescription", "TryLoadGDTFWithVersionNewThanEngineDialog", "Warning: Version '{0}.{1}' of GDTF is newer than the GDTF Version supported by the Engine, '{2}.{3}'. Do you want to try to load the GDTF anyway (not recommended)?"), VerMajorText, VerMinorText, EngineMajorVerText, EngineMinorVerText));
55   Если (DialogResult == EAppReturnType::Yes)
57     Завершает вызов без значения
62 Объявляет — constexpr TCHAR NodeName_FixtureType[] = TEXT("FixtureType");
63 Объявляет — FXmlNode* FixtureTypeXmlNode = RootNode->FindChildNode(NodeName_FixtureType);
64 Если (FixtureTypeXmlNode)
66   Записывает в FixtureType значение MakeShared<FDMXGDTFFixtureType>()
67   Вызывает FixtureType->Initialize(*FixtureTypeXmlNode)
```

<a id="sym-870577"></a>

## UE::DMX::GDTF::FDMXGDTFDescription::InitializeFromFixtureType

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXGDTFDescription.cpp, строка 71 · function

```
void UE::DMX::GDTF::FDMXGDTFDescription::InitializeFromFixtureType(const TSharedRef<FDMXGDTFFixtureType> & InFixtureType)
```

Выполняет присваивание FixtureType из InFixtureType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–74

```
73 Записывает в FixtureType значение InFixtureType
```

<a id="sym-870578"></a>

## UE::DMX::GDTF::FDMXGDTFDescription::ExportAsXml

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXGDTFDescription.cpp, строка 76 · function

```
TSharedPtr<FXmlFile> UE::DMX::GDTF::FDMXGDTFDescription::ExportAsXml() const
```

AST · строки 76–109

```
79 Если (!FixtureType.IsValid())
81   Возвращает nullptr
85 Объявляет — const FString Buffer = "<?xml version=\"1.0\" encoding=\"UTF - 8\" standalone=\"no\" ?>\n<GDTF>\n</GDTF>";
87 Объявляет — TSharedRef<FXmlFile> XmlFile = MakeShared<FXmlFile>();
88 Объявляет — const bool bCreatedNewFile = XmlFile->LoadFile(Buffer, EConstructMethod::ConstructFromBuffer);
90 Объявляет — FXmlNode* RootNode = XmlFile->GetRootNode();
91 Если (!ensureAlwaysMsgf(bCreatedNewFile && RootNode, TEXT("Failed to create a GDTF description.xml. Cannot export GDTF.")))
93   Возвращает nullptr
95 Вызывает check(RootNode)
98 Объявляет — constexpr TCHAR DataVersionAttributeName[] = TEXT("DataVersion");
99 Объявляет — TArray<FXmlAttribute> Attributes = { FXmlAttribute(DataVersionAttributeName, FDMXGDTFVersion::GetAsString()), };
103 Вызывает RootNode->SetAttributes(Attributes)
106 Вызывает FixtureType->CreateXmlNode(*RootNode)
108 Возвращает XmlFile
```

<a id="sym-870579"></a>

## UE::DMX::GDTF::FDMXGDTFFixtureType::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXGDTFFixtureType.cpp, строка 19 · function

```
void UE::DMX::GDTF::FDMXGDTFFixtureType::Initialize(const FXmlNode & InXmlNode)
```

AST · строки 19–47

```
21 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), InXmlNode) .GetAttribute(TEXT("Name"), Name) .GetAttribute(TEXT("ShortName"), ShortName) .GetAttribute(TEXT("LongName"), LongName) .GetAttribute(TEXT("Manufacturer"), Manufacturer) .GetAttribute(TEXT("Description"), Description) .GetAttribute(TEXT("FixtureTypeID"), FixtureTypeID) .GetAttribute(TEXT("Thumbnail"), Thumbnail) .GetAttribute(TEXT("ThumbnailOffsetX"), ThumbnailOffsetX) .GetAttribute(TEXT("ThumbnailOffsetY"), ThumbnailOffsetY) .GetAttribute(TEXT("RefFT"), RefFT) .GetAttribute(TEXT("CanHaveChildren"), bCanHaveChildren, [](const FString& StringValue) { // Parse as boolean. If field is empty, default to true. return StringValue.IsEmpty() || StringValue == TEXT("Yes"); }) .CreateRequiredChild(TEXT("AttributeDefinitions"), AttributeDefinitions) .CreateChildCollection(TEXT("Wheels"), TEXT("Wheel"), Wheels) .CreateOptionalChild(TEXT("PhysicalDescriptions"), PhysicalDescriptions) .CreateChildCollection(TEXT("Models"), TEXT("Model"), Models) .CreateOptionalChild(TEXT("Geometries"), GeometryCollect) .CreateChildCollection(TEXT("DMXModes"), TEXT("DMXMode"), DMXModes) .CreateChildCollection(TEXT("Revisions"), TEXT("Revision"), Revisions) .CreateChildCollection(TEXT("FTPresets"), TEXT("FTPreset"), FTPresets) .CreateOptionalChild(TEXT("Protocols"), Protocols)
```

<a id="sym-870580"></a>

## UE::DMX::GDTF::FDMXGDTFFixtureType::Initialize::__anon4bb8578b0102

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXGDTFFixtureType.cpp, строка 34 · function

```
UE::DMX::GDTF::FDMXGDTFFixtureType::Initialize::__anon4bb8578b0102(const FString& StringValue)
```

Лямбда AST · строки 34–37

```
33 Захват лямбды — []
36 Возвращает StringValue.IsEmpty() || StringValue == TEXT("Yes")
```

<a id="sym-870581"></a>

## UE::DMX::GDTF::FDMXGDTFFixtureType::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXGDTFFixtureType.cpp, строка 49 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFFixtureType::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 49–77

```
51 Объявляет — const int32 DefaultThumbnailOffsetX = 0;
52 Объявляет — const int32 DefaultThumbnailOffsetY = 0;
54 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Name"), Name) .SetAttribute(TEXT("ShortName"), ShortName) .SetAttribute(TEXT("LongName"), LongName) .SetAttribute(TEXT("Manufacturer"), Manufacturer) .SetAttribute(TEXT("Description"), Description) .SetAttribute(TEXT("FixtureTypeID"), FixtureTypeID) .SetAttribute(TEXT("Thumbnail"), Thumbnail) .SetAttribute(TEXT("ThumbnailOffsetX"), ThumbnailOffsetX, DefaultThumbnailOffsetX) .SetAttribute(TEXT("ThumbnailOffsetY"), ThumbnailOffsetY, DefaultThumbnailOffsetY) .SetAttribute(TEXT("RefFT"), RefFT) .SetAttribute(TEXT("CanHaveChildren"), bCanHaveChildren ? TEXT("Yes") : TEXT("No")) .AppendRequiredChild(TEXT("AttributeDefinitions"), AttributeDefinitions) .AppendChildCollection(TEXT("Wheels"), TEXT("Wheel"), Wheels) .AppendOptionalChild(TEXT("PhysicalDescriptions"), PhysicalDescriptions) .AppendChildCollection(TEXT("Models"), TEXT("Model"), Models) .AppendOptionalChild(TEXT("Geometries"), GeometryCollect) .AppendChildCollection(TEXT("DMXModes"), TEXT("DMXMode"), DMXModes) .AppendChildCollection(TEXT("FTPresets"), TEXT("FTPreset"), FTPresets) .AppendChildCollection(TEXT("Revisions"), TEXT("Revision"), Revisions) .AppendOptionalChild(TEXT("Protocols"), Protocols);
76 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870582"></a>

## UE::DMX::GDTF::FDMXGDTFVersion::GetMajorVersionAsString

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXGDTFVersion.cpp, строка 7 · function

```
const FString UE::DMX::GDTF::FDMXGDTFVersion::GetMajorVersionAsString()
```

Возвращает результат FString::FromInt с аргументами FDMXGDTFVersion::MajorVersion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает FString::FromInt(FDMXGDTFVersion::MajorVersion)
```

<a id="sym-870583"></a>

## UE::DMX::GDTF::FDMXGDTFVersion::GetMinorVersionAsString

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXGDTFVersion.cpp, строка 12 · function

```
const FString UE::DMX::GDTF::FDMXGDTFVersion::GetMinorVersionAsString()
```

Возвращает результат FString::FromInt с аргументами FDMXGDTFVersion::MinorVersion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает FString::FromInt(FDMXGDTFVersion::MinorVersion)
```

<a id="sym-870584"></a>

## UE::DMX::GDTF::FDMXGDTFVersion::GetAsString

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXGDTFVersion.cpp, строка 17 · function

```
const FString UE::DMX::GDTF::FDMXGDTFVersion::GetAsString()
```

AST · строки 17–20

```
19 Возвращает GetMajorVersionAsString() + TEXT(".") + GetMinorVersionAsString()
```

<a id="sym-870585"></a>

## UE::DMX::GDTF::FDMXGDTFChannelFunction::FDMXGDTFChannelFunction

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFChannelFunction.cpp, строка 25 · function

```
UE::DMX::GDTF::FDMXGDTFChannelFunction::FDMXGDTFChannelFunction(const TSharedRef<FDMXGDTFLogicalChannel> & InLogicalChannel)
```

AST · строки 25–27

```
26 Инициализирует — : OuterLogicalChannel(InLogicalChannel)
27 Пустое тело функции.
```

<a id="sym-870586"></a>

## UE::DMX::GDTF::FDMXGDTFChannelFunction::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFChannelFunction.cpp, строка 29 · function

```
void UE::DMX::GDTF::FDMXGDTFChannelFunction::Initialize(const FXmlNode & XmlNode)
```

AST · строки 29–66

```
31 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Name"), Name) .GetAttribute(TEXT("Attribute"), Attribute) .GetAttribute(TEXT("OriginalAttribute"), OriginalAttribute) .GetAttribute(TEXT("DMXFrom"), DMXFrom) .GetAttribute(TEXT("Default"), Default, this, &FDMXGDTFChannelFunction::ParseDefault, &XmlNode) .GetAttribute(TEXT("PhysicalFrom"), PhysicalFrom) .GetAttribute(TEXT("PhysicalTo"), PhysicalTo) .GetAttribute(TEXT("RealFade"), RealFade) .GetAttribute(TEXT("RealAcceleration"), RealAcceleration) .GetAttribute(TEXT("Wheel"), Wheel) .GetAttribute(TEXT("Emitter"), Emitter) .GetAttribute(TEXT("Filter"), Filter) .GetAttribute(TEXT("ColorSpace"), ColorSpace) .GetAttribute(TEXT("Gamut"), Gamut) .GetAttribute(TEXT("ModeMaster"), ModeMaster) .GetAttribute(TEXT("ModeFrom"), ModeFrom) .GetAttribute(TEXT("ModeTo"), ModeTo) .GetAttribute(TEXT("DMXProfile"), DMXProfile) .GetAttribute(TEXT("Min"), Min) .GetAttribute(TEXT("Max"), Max) .GetAttribute(TEXT("CustomName"), CustomName) .CreateChildren(TEXT("ChannelSet"), ChannelSetArray) .CreateChildren(TEXT("SubchannelSet"), SubchannelSetArray)
57 Если (Min != PhysicalFrom)
59   Записывает в Min значение PhysicalFrom
62 Если (Max != PhysicalTo)
64   Записывает в Max значение PhysicalTo
```

<a id="sym-870587"></a>

## UE::DMX::GDTF::FDMXGDTFChannelFunction::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFChannelFunction.cpp, строка 68 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFChannelFunction::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 68–104

```
70 Объявляет — const FString DefaultLink = TEXT("");
71 Объявляет — const FDMXGDTFDMXValue DefaultDefault = FDMXGDTFDMXValue(0);
72 Объявляет — const FDMXGDTFDMXValue DefaultModeFrom = FDMXGDTFDMXValue(0);
73 Объявляет — const FDMXGDTFDMXValue DefaultModeTo = FDMXGDTFDMXValue(0);
74 Объявляет — const float DefaultMin = PhysicalFrom;
75 Объявляет — const float DefaultMax = PhysicalTo;
76 Объявляет — const FString DefaultCustomName = TEXT("");
78 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Name"), Name) .SetAttribute(TEXT("Attribute"), Attribute) .SetAttribute(TEXT("OriginalAttribute"), OriginalAttribute) .SetAttribute(TEXT("DMXFrom"), DMXFrom) .SetAttribute(TEXT("Default"), Default) .SetAttribute(TEXT("PhysicalFrom"), PhysicalFrom) .SetAttribute(TEXT("PhysicalTo"), PhysicalTo) .SetAttribute(TEXT("RealFade"), RealFade) .SetAttribute(TEXT("RealAcceleration"), RealAcceleration) .SetAttribute(TEXT("Wheel"), Wheel, DefaultLink) .SetAttribute(TEXT("Emitter"), Emitter, DefaultLink) .SetAttribute(TEXT("Filter"), Filter, DefaultLink) .SetAttribute(TEXT("ColorSpace"), ColorSpace, DefaultLink) .SetAttribute(TEXT("Gamut"), Gamut, DefaultLink) .SetAttribute(TEXT("ModeMaster"), ModeMaster, DefaultLink) .SetAttribute(TEXT("ModeFrom"), ModeFrom, DefaultModeFrom) .SetAttribute(TEXT("ModeTo"), ModeTo, DefaultModeTo) .SetAttribute(TEXT("DMXProfile"), DMXProfile, DefaultLink) .SetAttribute(TEXT("Min"), Min, DefaultMin) .SetAttribute(TEXT("Max"), Max, DefaultMax) .SetAttribute(TEXT("CustomName"), CustomName, DefaultCustomName) .AppendChildren(TEXT("ChannelSet"), ChannelSetArray) .AppendChildren(TEXT("SubchannelSet"), SubchannelSetArray);
103 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870588"></a>

## UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFChannelFunction.cpp, строка 106 · function

```
TSharedPtr<FDMXGDTFAttribute> UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveAttribute() const
```

AST · строки 106–112

```
108 Объявляет — const TSharedPtr<FDMXGDTFFixtureType> FixtureType = GetFixtureType().Pin();
109 Объявляет — const TSharedPtr<FDMXGDTFAttributeDefinitions> AttributeDefinitions = FixtureType.IsValid() ? FixtureType->AttributeDefinitions : nullptr;
111 Возвращает AttributeDefinitions.IsValid() ? AttributeDefinitions->FindAttribute(Attribute) : nullptr
```

<a id="sym-870589"></a>

## UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveWheel

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFChannelFunction.cpp, строка 114 · function

```
TSharedPtr<FDMXGDTFWheel> UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveWheel() const
```

AST · строки 114–126

```
116 Если (const TSharedPtr<FDMXGDTFFixtureType> FixtureType = GetFixtureType().Pin())
118   Объявляет — const TSharedPtr<FDMXGDTFWheel>* WheelPtr = Algo::FindBy(FixtureType->Wheels, Wheel, &FDMXGDTFWheel::Name);
119   Если (WheelPtr)
121     Возвращает *WheelPtr
125 Возвращает nullptr
```

<a id="sym-870590"></a>

## UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveEmitter

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFChannelFunction.cpp, строка 128 · function

```
TSharedPtr<FDMXGDTFEmitter> UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveEmitter() const
```

AST · строки 128–140

```
130 Объявляет — const TSharedPtr<FDMXGDTFFixtureType> FixtureType = GetFixtureType().Pin();
131 Объявляет — const TSharedPtr<FDMXGDTFPhysicalDescriptions> PhysicalDescriptions = FixtureType.IsValid() ? FixtureType->PhysicalDescriptions : nullptr;
132 Если (PhysicalDescriptions.IsValid())
134   Если (const TSharedPtr<FDMXGDTFEmitter>* EmitterPtr = Algo::FindBy(PhysicalDescriptions->Emitters, Emitter, &FDMXGDTFEmitter::Name))
136     Возвращает *EmitterPtr
139 Возвращает nullptr
```

<a id="sym-870591"></a>

## UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveFilter

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFChannelFunction.cpp, строка 142 · function

```
TSharedPtr<FDMXGDTFFilter> UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveFilter() const
```

AST · строки 142–154

```
144 Объявляет — const TSharedPtr<FDMXGDTFFixtureType> FixtureType = GetFixtureType().Pin();
145 Объявляет — const TSharedPtr<FDMXGDTFPhysicalDescriptions> PhysicalDescriptions = FixtureType.IsValid() ? FixtureType->PhysicalDescriptions : nullptr;
146 Если (PhysicalDescriptions.IsValid())
148   Если (const TSharedPtr<FDMXGDTFFilter>* FilterPtr = Algo::FindBy(PhysicalDescriptions->Filters, Filter, &FDMXGDTFFilter::Name))
150     Возвращает *FilterPtr
153 Возвращает nullptr
```

<a id="sym-870592"></a>

## UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveColorSpace

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFChannelFunction.cpp, строка 156 · function

```
TSharedPtr<FDMXGDTFColorSpace> UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveColorSpace() const
```

AST · строки 156–165

```
158 Объявляет — const TSharedPtr<FDMXGDTFFixtureType> FixtureType = GetFixtureType().Pin();
159 Объявляет — const TSharedPtr<FDMXGDTFPhysicalDescriptions> PhysicalDescriptions = FixtureType.IsValid() ? FixtureType->PhysicalDescriptions : nullptr;
160 Если (PhysicalDescriptions.IsValid())
162   Возвращает PhysicalDescriptions->ColorSpaces
164 Возвращает nullptr
```

<a id="sym-870593"></a>

## UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveGamut

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFChannelFunction.cpp, строка 167 · function

```
TSharedPtr<FDMXGDTFGamut> UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveGamut() const
```

AST · строки 167–179

```
169 Объявляет — const TSharedPtr<FDMXGDTFFixtureType> FixtureType = GetFixtureType().Pin();
170 Объявляет — const TSharedPtr<FDMXGDTFPhysicalDescriptions> PhysicalDescriptions = FixtureType.IsValid() ? FixtureType->PhysicalDescriptions : nullptr;
171 Если (PhysicalDescriptions.IsValid())
173   Если (const TSharedPtr<FDMXGDTFGamut>* GamutPtr = Algo::FindBy(PhysicalDescriptions->Gamuts, Gamut, &FDMXGDTFGamut::Name))
175     Возвращает *GamutPtr
178 Возвращает nullptr
```

<a id="sym-870594"></a>

## UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveDMXProfile

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFChannelFunction.cpp, строка 181 · function

```
TSharedPtr<FDMXGDTFDMXProfile> UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveDMXProfile() const
```

AST · строки 181–193

```
183 Объявляет — const TSharedPtr<FDMXGDTFFixtureType> FixtureType = GetFixtureType().Pin();
184 Объявляет — const TSharedPtr<FDMXGDTFPhysicalDescriptions> PhysicalDescriptions = FixtureType.IsValid() ? FixtureType->PhysicalDescriptions : nullptr;
185 Если (PhysicalDescriptions.IsValid())
187   Если (const TSharedPtr<FDMXGDTFDMXProfile>* DMXProfilePtr = Algo::FindBy(PhysicalDescriptions->DMXProfiles, DMXProfile, &FDMXGDTFDMXProfile::Name))
189     Возвращает *DMXProfilePtr
192 Возвращает nullptr
```

<a id="sym-870595"></a>

## UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveModeMaster

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFChannelFunction.cpp, строка 195 · function

```
void UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveModeMaster(TSharedPtr<FDMXGDTFDMXChannel> & OutDMXChannel,TSharedPtr<FDMXGDTFChannelFunction> & OutChannelFunction) const
```

AST · строки 195–204

```
197 Объявляет — const TSharedPtr<FDMXGDTFLogicalChannel> LogicalChannel = OuterLogicalChannel.Pin();
198 Объявляет — const TSharedPtr<FDMXGDTFDMXChannel> DMXChannel = LogicalChannel.IsValid() ? LogicalChannel->OuterDMXChannel.Pin() : nullptr;
199 Объявляет — const TSharedPtr<FDMXGDTFDMXMode> DMXMode = DMXChannel.IsValid() ? DMXChannel->OuterDMXMode.Pin() : nullptr;
200 Если (DMXMode.IsValid())
202   Возвращает DMXMode->ResolveChannel(ModeMaster, OutDMXChannel, OutChannelFunction)
```

<a id="sym-870596"></a>

## UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveModePrimary

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFChannelFunction.cpp, строка 206 · function

```
void UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveModePrimary(TSharedPtr<FDMXGDTFDMXChannel> & OutDMXChannel,TSharedPtr<FDMXGDTFChannelFunction> & OutChannelFunction) const
```

Передаёт управление ResolveModeMaster с аргументами OutDMXChannel, OutChannelFunction. Сам вызов записан как отдельная инструкция.

AST · строки 206–209

```
208 Вызывает ResolveModeMaster(OutDMXChannel, OutChannelFunction)
```

<a id="sym-870597"></a>

## UE::DMX::GDTF::FDMXGDTFChannelFunction::ParseDefault

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFChannelFunction.cpp, строка 211 · function

```
FDMXGDTFDMXValue UE::DMX::GDTF::FDMXGDTFChannelFunction::ParseDefault(const FString & Value,const FXmlNode * XmlNode) const
```

AST с фрагментами · строки 211–231

```
213 Если (!Value.IsEmpty())
215   Возвращает FDMXGDTFDMXValue(*Value)
217 Иначе
217   Если (Algo::FindBy(XmlNode->GetAttributes(), TEXT("Default"), &FXmlAttribute::GetValue) == nullptr)
221     Объявляет — const TSharedPtr<FDMXGDTFDMXChannel> DMXChannel = OuterLogicalChannel.IsValid() ? OuterLogicalChannel.Pin()->OuterDMXChannel.Pin() : nullptr;
222     Если (ensureMsgf(DMXChannel.IsValid(), TEXT("Invalid node, node does not reside in a valid DMX channel.")))
224       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return DMXChannel->Default;
226       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
230 Возвращает FDMXGDTFDMXValue()
```

<a id="sym-870598"></a>

## UE::DMX::GDTF::FDMXGDTFChannelRelation::FDMXGDTFChannelRelation

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFChannelRelation.cpp, строка 12 · function

```
UE::DMX::GDTF::FDMXGDTFChannelRelation::FDMXGDTFChannelRelation(const TSharedRef<FDMXGDTFDMXMode> & InDMXMode)
```

AST · строки 12–14

```
13 Инициализирует — : OuterDMXMode(InDMXMode)
14 Пустое тело функции.
```

<a id="sym-870599"></a>

## UE::DMX::GDTF::FDMXGDTFChannelRelation::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFChannelRelation.cpp, строка 16 · function

```
void UE::DMX::GDTF::FDMXGDTFChannelRelation::Initialize(const FXmlNode & XmlNode)
```

AST · строки 16–23

```
18 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Name"), Name) .GetAttribute(TEXT("Master"), Master) .GetAttribute(TEXT("Follower"), Follower) .GetAttribute(TEXT("Type"), Type)
```

<a id="sym-870600"></a>

## UE::DMX::GDTF::FDMXGDTFChannelRelation::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFChannelRelation.cpp, строка 25 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFChannelRelation::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 25–34

```
27 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Name"), Name) .SetAttribute(TEXT("Master"), Master) .SetAttribute(TEXT("Follower"), Follower) .SetAttribute(TEXT("Type"), Type);
33 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870601"></a>

## UE::DMX::GDTF::FDMXGDTFChannelRelation::ResolveMaster

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFChannelRelation.cpp, строка 36 · function

```
TSharedPtr<FDMXGDTFDMXChannel> UE::DMX::GDTF::FDMXGDTFChannelRelation::ResolveMaster() const
```

AST · строки 36–48

```
38 Если (const TSharedPtr<FDMXGDTFDMXMode> DMXMode = OuterDMXMode.Pin())
40   Объявляет — TSharedPtr<FDMXGDTFDMXChannel> DMXChannel;
41   Объявляет — TSharedPtr<FDMXGDTFChannelFunction> Dummy;
42   Вызывает DMXMode->ResolveChannel(Master, DMXChannel, Dummy)
44   Возвращает DMXChannel
47 Возвращает nullptr
```

<a id="sym-870602"></a>

## UE::DMX::GDTF::FDMXGDTFChannelRelation::ResolveFollower

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFChannelRelation.cpp, строка 50 · function

```
TSharedPtr<FDMXGDTFChannelFunction> UE::DMX::GDTF::FDMXGDTFChannelRelation::ResolveFollower() const
```

AST · строки 50–62

```
52 Если (const TSharedPtr<FDMXGDTFDMXMode> DMXMode = OuterDMXMode.Pin())
54   Объявляет — TSharedPtr<FDMXGDTFDMXChannel> Dummy;
55   Объявляет — TSharedPtr<FDMXGDTFChannelFunction> ChannelFunction;
56   Вызывает DMXMode->ResolveChannel(Master, Dummy, ChannelFunction)
58   Возвращает ChannelFunction
61 Возвращает nullptr
```

<a id="sym-870603"></a>

## UE::DMX::GDTF::FDMXGDTFChannelSet::FDMXGDTFChannelSet

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFChannelSet.cpp, строка 10 · function

```
UE::DMX::GDTF::FDMXGDTFChannelSet::FDMXGDTFChannelSet(const TSharedRef<FDMXGDTFChannelFunction> & InChannelFunction)
```

AST · строки 10–12

```
11 Инициализирует — : OuterChannelFunction(InChannelFunction)
12 Пустое тело функции.
```

<a id="sym-870604"></a>

## UE::DMX::GDTF::FDMXGDTFChannelSet::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFChannelSet.cpp, строка 14 · function

```
void UE::DMX::GDTF::FDMXGDTFChannelSet::Initialize(const FXmlNode & XmlNode)
```

AST · строки 14–22

```
16 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Name"), Name) .GetAttribute(TEXT("DMXFrom"), DMXFrom) .GetAttribute(TEXT("PhysicalFrom"), PhysicalFrom) .GetAttribute(TEXT("PhysicalTo"), PhysicalTo) .GetAttribute(TEXT("WheelSlotIndex"), WheelSlotIndex)
```

<a id="sym-870605"></a>

## UE::DMX::GDTF::FDMXGDTFChannelSet::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFChannelSet.cpp, строка 24 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFChannelSet::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 24–37

```
26 Объявляет — const float DefaultPhysicalFrom = 0.f;
27 Объявляет — const float DefaultPhysicalTo = 1.f;
29 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Name"), Name) .SetAttribute(TEXT("DMXFrom"), DMXFrom) .SetAttribute(TEXT("PhysicalFrom"), PhysicalFrom, DefaultPhysicalFrom) .SetAttribute(TEXT("PhysicalTo"), PhysicalTo, DefaultPhysicalTo) .SetAttribute(TEXT("WheelSlotIndex"), WheelSlotIndex);
36 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870606"></a>

## UE::DMX::GDTF::FDMXGDTFDMXChannel::FDMXGDTFDMXChannel

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFDMXChannel.cpp, строка 19 · function

```
UE::DMX::GDTF::FDMXGDTFDMXChannel::FDMXGDTFDMXChannel(const TSharedRef<FDMXGDTFDMXMode> & InDMXMode)
```

AST · строки 19–21

```
20 Инициализирует — : OuterDMXMode(InDMXMode)
21 Пустое тело функции.
```

<a id="sym-870607"></a>

## UE::DMX::GDTF::FDMXGDTFDMXChannel::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFDMXChannel.cpp, строка 23 · function

```
void UE::DMX::GDTF::FDMXGDTFDMXChannel::Initialize(const FXmlNode & XmlNode)
```

AST с фрагментами · строки 23–37

```
25 Объявляет — constexpr bool bOnlyTopLevelGeoemtry = false;
27 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("DMXBreak"), DMXBreak) .GetAttribute(TEXT("Offset"), Offset, this, &FDMXGDTFDMXChannel::ParseOffset) .GetAttribute(TEXT("InitialFunction"), InitialFunction) .GetAttribute(TEXT("Highlight"), Highlight) .GetAttribute(TEXT("Geometry"), Geometry)
33 Вызывает PRAGMA_DISABLE_DEPRECATION_WARNINGS .GetAttribute(TEXT("Default"), Default)
35 Вызывает PRAGMA_ENABLE_DEPRECATION_WARNINGS .CreateChildren(TEXT("LogicalChannel"), LogicalChannelArray)
```

<a id="sym-870608"></a>

## UE::DMX::GDTF::FDMXGDTFDMXChannel::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFDMXChannel.cpp, строка 39 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFDMXChannel::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 39–76

```
41 Объявляет — const FString DefaultInitialFunction = TEXT("");
43 Объявляет — FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this);
46 Если (DMXBreak < 0)
48   Вызывает ChildBuilder .SetAttribute(TEXT("DMXBreak"), TEXT("Overwrite"))
51 Иначе
53   Вызывает ChildBuilder .SetAttribute(TEXT("DMXBreak"), DMXBreak)
57 Вызывает ChildBuilder .SetAttribute(TEXT("Offset"), Offset) .SetAttribute(TEXT("InitialFunction"), InitialFunction, DefaultInitialFunction) .SetAttribute(TEXT("Geometry"), Geometry) .AppendChildren(TEXT("LogicalChannel"), LogicalChannelArray)
64 Если (Highlight.IsSet())
66   Вызывает ChildBuilder .SetAttribute(TEXT("Highlight"), Highlight)
69 Иначе
71   Вызывает ChildBuilder .SetAttribute(TEXT("Highlight"), TEXT("None"))
75 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870609"></a>

## UE::DMX::GDTF::FDMXGDTFDMXChannel::ResolveInitialFunction

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFDMXChannel.cpp, строка 78 · function

```
TSharedPtr<FDMXGDTFChannelFunction> UE::DMX::GDTF::FDMXGDTFDMXChannel::ResolveInitialFunction() const
```

AST · строки 78–104

```
80 Если (InitialFunction.IsEmpty() && !LogicalChannelArray.IsEmpty() && LogicalChannelArray[0].IsValid())
83   Возвращает LogicalChannelArray[0]->ChannelFunctionArray.IsEmpty() ? nullptr : LogicalChannelArray[0]->ChannelFunctionArray[0]
86 Если (const TSharedPtr<FDMXGDTFDMXMode> DMXMode = OuterDMXMode.Pin())
88   Объявляет — TSharedPtr<FDMXGDTFDMXChannel> Dummy;
89   Объявляет — TSharedPtr<FDMXGDTFChannelFunction> ChannelFunction;
90   Вызывает DMXMode->ResolveChannel(InitialFunction, Dummy, ChannelFunction)
92   Если (ChannelFunction.IsValid())
94     Возвращает ChannelFunction
96   Иначе
96     Если (!LogicalChannelArray.IsEmpty() && LogicalChannelArray[0].IsValid())
99       Возвращает LogicalChannelArray[0]->ChannelFunctionArray.IsEmpty() ? nullptr : LogicalChannelArray[0]->ChannelFunctionArray[0]
103 Возвращает nullptr
```

<a id="sym-870610"></a>

## UE::DMX::GDTF::FDMXGDTFDMXChannel::ResolveGeometry

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFDMXChannel.cpp, строка 106 · function

```
TSharedPtr<FDMXGDTFGeometry> UE::DMX::GDTF::FDMXGDTFDMXChannel::ResolveGeometry() const
```

AST · строки 106–113

```
108 Объявляет — const TSharedPtr<FDMXGDTFDMXMode> DMXMode = OuterDMXMode.Pin();
109 Объявляет — const TSharedPtr<FDMXGDTFGeometry> TopLevelGeometry = DMXMode.IsValid() ? DMXMode->ResolveGeometry() : nullptr;
110 Объявляет — const TSharedPtr<FDMXGDTFGeometry> GeometryNode = TopLevelGeometry.IsValid() ? TopLevelGeometry->FindGeometryByName(*Geometry.ToString()) : nullptr;
112 Возвращает GeometryNode
```

<a id="sym-870611"></a>

## UE::DMX::GDTF::FDMXGDTFDMXChannel::ResolveGeometryReferences

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFDMXChannel.cpp, строка 115 · function

```
TArray<TSharedPtr<FDMXGDTFGeometryReference>> UE::DMX::GDTF::FDMXGDTFDMXChannel::ResolveGeometryReferences() const
```

AST · строки 115–141

```
117 Объявляет — const TSharedPtr<FDMXGDTFDMXMode> DMXMode = OuterDMXMode.Pin();
118 Объявляет — const TSharedPtr<FDMXGDTFGeometry> TopLevelGeometry = DMXMode.IsValid() ? DMXMode->ResolveGeometry() : nullptr;
120 Объявляет — TArray<TSharedPtr<FDMXGDTFGeometryReference>> AllGeometryReferences;
121 Если (TopLevelGeometry.IsValid())
123   Объявляет — TArray<TSharedPtr<FDMXGDTFGeometry>> Geometries;
124   Вызывает TopLevelGeometry->GetGeometriesRecursive(Geometries, AllGeometryReferences)
127 Объявляет — TArray<TSharedPtr<FDMXGDTFGeometryReference>> GeometryReferences;
128 Вызывает Algo::TransformIf(AllGeometryReferences, GeometryReferences, [this](const TSharedPtr<FDMXGDTFGeometryReference>& GeometryReference) { return GeometryReference.IsValid() && GeometryReference->Geometry == Geometry; }, [](const TSharedPtr<FDMXGDTFGeometryReference>& GeometryReference) { return GeometryReference; })
140 Возвращает GeometryReferences
```

<a id="sym-870612"></a>

## UE::DMX::GDTF::FDMXGDTFDMXChannel::ResolveGeometryReferences::__anonbb133ad40102

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFDMXChannel.cpp, строка 130 · function

```
UE::DMX::GDTF::FDMXGDTFDMXChannel::ResolveGeometryReferences::__anonbb133ad40102(const TSharedPtr<FDMXGDTFGeometryReference>& GeometryReference)
```

Лямбда AST · строки 130–134

```
129 Захват лямбды — [this]
131 Возвращает GeometryReference.IsValid() && GeometryReference->Geometry == Geometry
```

<a id="sym-870613"></a>

## UE::DMX::GDTF::FDMXGDTFDMXChannel::ResolveGeometryReferences::__anonbb133ad40202

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFDMXChannel.cpp, строка 136 · function

```
UE::DMX::GDTF::FDMXGDTFDMXChannel::ResolveGeometryReferences::__anonbb133ad40202(const TSharedPtr<FDMXGDTFGeometryReference>& GeometryReference)
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — []
137 Возвращает GeometryReference
```

<a id="sym-870614"></a>

## UE::DMX::GDTF::FDMXGDTFDMXChannel::ParseOffset

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFDMXChannel.cpp, строка 143 · function

```
TArray<uint32> UE::DMX::GDTF::FDMXGDTFDMXChannel::ParseOffset(const FString & GDTFString) const
```

AST · строки 143–159

```
145 Объявляет — TArray<FString> Substrings;
146 Вызывает GDTFString.ParseIntoArray(Substrings, TEXT(","))
148 Объявляет — TArray<uint32> Result;
149 Перебор — for (const FString& Substring : Substrings)
151   Объявляет — uint32 Value;
152   Если (LexTryParseString(Value, *Substring))
154     Вызывает Result.Add(Value)
158 Возвращает Result
```

<a id="sym-870615"></a>

## UE::DMX::GDTF::FDMXGDTFDMXMode::FDMXGDTFDMXMode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFDMXMode.cpp, строка 19 · function

```
UE::DMX::GDTF::FDMXGDTFDMXMode::FDMXGDTFDMXMode(const TSharedRef<FDMXGDTFFixtureType> & InFixtureType)
```

AST · строки 19–21

```
20 Инициализирует — : OuterFixtureType(InFixtureType)
21 Пустое тело функции.
```

<a id="sym-870616"></a>

## UE::DMX::GDTF::FDMXGDTFDMXMode::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFDMXMode.cpp, строка 23 · function

```
void UE::DMX::GDTF::FDMXGDTFDMXMode::Initialize(const FXmlNode & XmlNode)
```

AST · строки 23–32

```
25 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Name"), Name) .GetAttribute(TEXT("Description"), Description) .GetAttribute(TEXT("Geometry"), Geometry) .CreateChildCollection(TEXT("DMXChannels"), TEXT("DMXChannel"), DMXChannels) .CreateChildCollection(TEXT("Relations"), TEXT("Relation"), Relations) .CreateChildCollection(TEXT("FTMacros"), TEXT("FTMacro"), FTMacros)
```

<a id="sym-870617"></a>

## UE::DMX::GDTF::FDMXGDTFDMXMode::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFDMXMode.cpp, строка 34 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFDMXMode::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 34–45

```
36 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Name"), Name) .SetAttribute(TEXT("Description"), Description) .SetAttribute(TEXT("Geometry"), Geometry) .AppendChildCollection(TEXT("DMXChannels"), TEXT("DMXChannel"), DMXChannels) .AppendChildCollection(TEXT("Relations"), TEXT("Relation"), Relations) .AppendChildCollection(TEXT("FTMacros"), TEXT("FTMacro"), FTMacros);
44 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870618"></a>

## UE::DMX::GDTF::FDMXGDTFDMXMode::ResolveGeometry

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFDMXMode.cpp, строка 47 · function

```
TSharedPtr<FDMXGDTFGeometry> UE::DMX::GDTF::FDMXGDTFDMXMode::ResolveGeometry() const
```

AST · строки 47–54

```
49 Объявляет — const TSharedPtr<FDMXGDTFFixtureType> FixtureType = GetFixtureType().Pin();
50 Объявляет — const TSharedPtr<FDMXGDTFGeometryCollect> GeometryCollect = FixtureType.IsValid() ? FixtureType->GeometryCollect : nullptr;
51 Объявляет — const TSharedPtr<FDMXGDTFGeometry> GeometryNode = GeometryCollect.IsValid() ? GeometryCollect->FindGeometryByName(*Geometry.ToString()) : nullptr;
53 Возвращает GeometryNode
```

<a id="sym-870619"></a>

## UE::DMX::GDTF::FDMXGDTFDMXMode::ResolveChannel

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFDMXMode.cpp, строка 56 · function

```
void UE::DMX::GDTF::FDMXGDTFDMXMode::ResolveChannel(const FString & Link,TSharedPtr<FDMXGDTFDMXChannel> & OutDMXChannel,TSharedPtr<FDMXGDTFChannelFunction> & OutChannelFunction) const
```

AST · строки 56–99

```
58 Если (Link.IsEmpty())
60   Завершает вызов без значения
63 Объявляет — TArray<FString> LinkArray;
64 Вызывает Link.ParseIntoArray(LinkArray, TEXT("."))
65 Если (Link.IsEmpty())
67   Завершает вызов без значения
70 Объявляет — TArray<FString> GeometryAndAttribute;
71 Вызывает LinkArray[0].ParseIntoArray(GeometryAndAttribute, TEXT("_"))
72 Если (GeometryAndAttribute.Num() != 2 || LinkArray[1] != GeometryAndAttribute[1])
75   Завершает вызов без значения
78 Объявляет — const FString& GeometryName = GeometryAndAttribute[0];
79 Объявляет — const FString& AttributeName = GeometryAndAttribute[1];
80 Объявляет — const FString& ChannelFunctionName = LinkArray[2];
82 Если (const TSharedPtr<FDMXGDTFDMXChannel>* DMXChannelPtr = Algo::FindBy(DMXChannels, GeometryName, &FDMXGDTFDMXChannel::Geometry))
84   Если (const TSharedPtr<FDMXGDTFLogicalChannel>* LogicalChannelPtr = Algo::FindBy((*DMXChannelPtr)->LogicalChannelArray, AttributeName, &FDMXGDTFLogicalChannel::Attribute))
86     Если (LinkArray.Num() == 1)
88       Записывает в OutDMXChannel значение *DMXChannelPtr
90     Иначе
90       Если (LinkArray.Num() == 3)
92         Если (const TSharedPtr<FDMXGDTFChannelFunction>* ChannelFunctionPtr = Algo::FindBy((*LogicalChannelPtr)->ChannelFunctionArray, ChannelFunctionName, &FDMXGDTFChannelFunction::Name))
94           Записывает в OutChannelFunction значение *ChannelFunctionPtr
```

<a id="sym-870620"></a>

## UE::DMX::GDTF::FDMXGDTFDMXValue::FDMXGDTFDMXValue

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFDMXValue.cpp, строка 9 · function

```
UE::DMX::GDTF::FDMXGDTFDMXValue::FDMXGDTFDMXValue(const TCHAR * InStringValue)
```

AST · строки 9–40

```
11 Объявляет — const FString StringValue = InStringValue;
12 Если (StringValue.IsEmpty() || StringValue == TEXT("None"))
14   Завершает вызов без значения
17 Объявляет — TArray<FString> Substrings;
18 Вызывает StringValue.ParseIntoArray(Substrings, TEXT("/"))
20 Если (Substrings.Num() != 2)
22   Завершает вызов без значения
25 Если (!LexTryParseString(Value, *Substrings[0]))
27   Завершает вызов без значения
30 Если (Substrings[1].EndsWith(TEXT("s")))
32   Записывает в bByteMirroring значение false
33   Вызывает Substrings[1].RemoveFromEnd(TEXT("s"))
36 Если (!LexTryParseString(NumBytes, *Substrings[1]))
38   Завершает вызов без значения
```

<a id="sym-870621"></a>

## UE::DMX::GDTF::FDMXGDTFDMXValue::FDMXGDTFDMXValue

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFDMXValue.cpp, строка 42 · function

```
UE::DMX::GDTF::FDMXGDTFDMXValue::FDMXGDTFDMXValue(const uint32 InValue,const int32 InNumBytes,const bool bInByteMirroring)
```

AST · строки 42–46

```
43 Инициализирует — : Value(InValue) , NumBytes(InNumBytes) , bByteMirroring(bInByteMirroring)
46 Пустое тело функции.
```

<a id="sym-870622"></a>

## UE::DMX::GDTF::FDMXGDTFDMXValue::Get

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFDMXValue.cpp, строка 48 · function

```
bool UE::DMX::GDTF::FDMXGDTFDMXValue::Get(const TSharedRef<FDMXGDTFDMXChannel> & InDMXChannel,uint32 & OutValue) const
```

AST · строки 48–58

```
50 Если (IsSet())
52   Записывает в OutValue значение 0
53   Возвращает false
56 Записывает в OutValue значение GetChecked(InDMXChannel)
57 Возвращает true
```

<a id="sym-870623"></a>

## UE::DMX::GDTF::FDMXGDTFDMXValue::GetChecked

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFDMXValue.cpp, строка 60 · function

```
uint32 UE::DMX::GDTF::FDMXGDTFDMXValue::GetChecked(const TSharedRef<FDMXGDTFDMXChannel> & InDMXChannel) const
```

AST · строки 60–81

```
62 Если (IsSet())
64   Объявляет — const uint8 WordSize = InDMXChannel->Offset.Num();
66   Если (WordSize == NumBytes)
68     Возвращает Value
70   Иначе
70     Если (bByteMirroring)
72       Возвращает static_cast<uint64>(Value) * GetMax(WordSize) / GetMax(NumBytes)
74     Иначе
77       Возвращает Value << NumBytes * 8
80 Возвращает 0
```

<a id="sym-870624"></a>

## UE::DMX::GDTF::FDMXGDTFDMXValue::AsString

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFDMXValue.cpp, строка 83 · function

```
FString UE::DMX::GDTF::FDMXGDTFDMXValue::AsString() const
```

AST · строки 83–95

```
85 Если (IsSet())
87   Возвращает bByteMirroring ? FString::Printf(TEXT("%u/%u"), Value, NumBytes) : FString::Printf(TEXT("%u/%us"), Value, NumBytes)
91 Иначе
93   Возвращает TEXT("0/1")
```

<a id="sym-870625"></a>

## UE::DMX::GDTF::FDMXGDTFDMXValue::Reset

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFDMXValue.cpp, строка 97 · function

```
void UE::DMX::GDTF::FDMXGDTFDMXValue::Reset()
```

Выполняет присваивание NumBytes из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–100

```
99 Записывает в NumBytes значение 0
```

<a id="sym-870626"></a>

## UE::DMX::GDTF::FDMXGDTFDMXValue::IsSet

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFDMXValue.cpp, строка 102 · function

```
bool UE::DMX::GDTF::FDMXGDTFDMXValue::IsSet() const
```

Результат определяет оператор != для левого операнда NumBytes и правого операнда 0.

AST · строки 102–105

```
104 Возвращает NumBytes != 0
```

<a id="sym-870627"></a>

## UE::DMX::GDTF::FDMXGDTFDMXValue::GetMax

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFDMXValue.cpp, строка 107 · function

```
uint32 UE::DMX::GDTF::FDMXGDTFDMXValue::GetMax(uint8 WordSize) const
```

AST · строки 107–122

```
109 Выбор ветви — switch (WordSize)
111   Ветка 1
112     Возвращает 0xFF
113   Ветка 2
114     Возвращает 0xFFFF
115   Ветка 3
116     Возвращает 0xFFFFFF
117   Ветка 4
118     Возвращает 0xFFFFFFFF
119 Операция — ;
121 Возвращает 0
```

<a id="sym-870628"></a>

## UE::DMX::GDTF::FDMXGDTFFTMacro::FDMXGDTFFTMacro

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFFTMacro.cpp, строка 12 · function

```
UE::DMX::GDTF::FDMXGDTFFTMacro::FDMXGDTFFTMacro(const TSharedRef<FDMXGDTFDMXMode> & InDMXMode)
```

AST · строки 12–14

```
13 Инициализирует — : OuterDMXMode(InDMXMode)
14 Пустое тело функции.
```

<a id="sym-870629"></a>

## UE::DMX::GDTF::FDMXGDTFFTMacro::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFFTMacro.cpp, строка 16 · function

```
void UE::DMX::GDTF::FDMXGDTFFTMacro::Initialize(const FXmlNode & XmlNode)
```

AST · строки 16–22

```
18 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Name"), Name) .GetAttribute(TEXT("ChannelFunction"), ChannelFunction) .CreateChildren(TEXT("MacroDMX"), MacroDMXArray)
```

<a id="sym-870630"></a>

## UE::DMX::GDTF::FDMXGDTFFTMacro::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFFTMacro.cpp, строка 24 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFFTMacro::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 24–34

```
26 Объявляет — const FString DefaultChannelFunction = TEXT("");
28 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Name"), Name) .SetAttribute(TEXT("ChannelFunction"), ChannelFunction, DefaultChannelFunction) .AppendChildren(TEXT("MacroDMX"), MacroDMXArray);
33 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870631"></a>

## UE::DMX::GDTF::FDMXGDTFFTMacro::ResolveChannelFunction

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFFTMacro.cpp, строка 36 · function

```
TSharedPtr<FDMXGDTFChannelFunction> UE::DMX::GDTF::FDMXGDTFFTMacro::ResolveChannelFunction() const
```

AST · строки 36–48

```
38 Если (const TSharedPtr<FDMXGDTFDMXMode> DMXMode = OuterDMXMode.Pin())
40   Объявляет — TSharedPtr<class FDMXGDTFDMXChannel> Dummy;
41   Объявляет — TSharedPtr<FDMXGDTFChannelFunction> ResolvedChannelFunction;
42   Вызывает DMXMode->ResolveChannel(ChannelFunction, Dummy, ResolvedChannelFunction)
44   Возвращает ResolvedChannelFunction
47 Возвращает nullptr
```

<a id="sym-870632"></a>

## UE::DMX::GDTF::FDMXGDTFLogicalChannel::FDMXGDTFLogicalChannel

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFLogicalChannel.cpp, строка 15 · function

```
UE::DMX::GDTF::FDMXGDTFLogicalChannel::FDMXGDTFLogicalChannel(const TSharedRef<FDMXGDTFDMXChannel> & InDMXChannel)
```

AST · строки 15–17

```
16 Инициализирует — : OuterDMXChannel(InDMXChannel)
17 Пустое тело функции.
```

<a id="sym-870633"></a>

## UE::DMX::GDTF::FDMXGDTFLogicalChannel::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFLogicalChannel.cpp, строка 19 · function

```
void UE::DMX::GDTF::FDMXGDTFLogicalChannel::Initialize(const FXmlNode & XmlNode)
```

AST · строки 19–28

```
21 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Attribute"), Attribute) .GetAttribute(TEXT("Snap"), Snap, this, &FDMXGDTFLogicalChannel::ParseSnap) .GetAttribute(TEXT("Master"), Master, this, &FDMXGDTFLogicalChannel::ParseMaster) .GetAttribute(TEXT("MibFade"), MibFade) .GetAttribute(TEXT("DMXChangeTimeLimit"), DMXChangeTimeLimit) .CreateChildren(TEXT("ChannelFunction"), ChannelFunctionArray)
```

<a id="sym-870634"></a>

## UE::DMX::GDTF::FDMXGDTFLogicalChannel::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFLogicalChannel.cpp, строка 30 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFLogicalChannel::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 30–41

```
32 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Attribute"), Attribute) .SetAttribute(TEXT("Snap"), Snap) .SetAttribute(TEXT("Master"), Master) .SetAttribute(TEXT("MibFade"), MibFade) .SetAttribute(TEXT("DMXChangeTimeLimit"), DMXChangeTimeLimit) .AppendChildren(TEXT("ChannelFunction"), ChannelFunctionArray);
40 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870635"></a>

## UE::DMX::GDTF::FDMXGDTFLogicalChannel::ResolveAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFLogicalChannel.cpp, строка 43 · function

```
TSharedPtr<FDMXGDTFAttribute> UE::DMX::GDTF::FDMXGDTFLogicalChannel::ResolveAttribute() const
```

AST · строки 43–57

```
45 Объявляет — const TSharedPtr<FDMXGDTFFixtureType> FixtureType = GetFixtureType().Pin();
46 Объявляет — const TSharedPtr<FDMXGDTFAttributeDefinitions> AttributeDefinitions = FixtureType.IsValid() ? FixtureType->AttributeDefinitions : nullptr;
47 Если (AttributeDefinitions.IsValid())
49   Объявляет — const TSharedPtr<FDMXGDTFAttribute>* AttributePtr = Algo::FindBy(AttributeDefinitions->Attributes, Attribute, &FDMXGDTFAttribute::Name);
50   Если (AttributePtr)
52     Возвращает *AttributePtr
56 Возвращает nullptr
```

<a id="sym-870636"></a>

## UE::DMX::GDTF::FDMXGDTFLogicalChannel::ParseSnap

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFLogicalChannel.cpp, строка 59 · function

```
EDMXGDTFLogicalChannelSnap UE::DMX::GDTF::FDMXGDTFLogicalChannel::ParseSnap(const FString & GDTFString) const
```

AST · строки 59–79

```
61 Объявляет — const FTopLevelAssetPath SnapEnumPath(TEXT("/Script/DMXGDTF"), TEXT("EDMXGDTFLogicalChannelSnap"));
62 Объявляет — const UEnum* SnapUEnum = FindObject<UEnum>(SnapEnumPath);
63 Если (!ensureMsgf(SnapUEnum, TEXT("Cannot find enum for snap. Reflected enum no longer exists.")))
65   Возвращает EDMXGDTFLogicalChannelSnap::No
69 Перебор — for (EDMXGDTFLogicalChannelSnap EnumElement : TEnumRange<EDMXGDTFLogicalChannelSnap>())
71   Если (SnapUEnum->GetNameStringByValue((int64)EnumElement) == GDTFString)
73     Возвращает EnumElement
77 Вызывает UE_LOGF(LogDMXGDTF, Warning, "Could not find definition for snap '%ls'.", *GDTFString)
78 Возвращает EDMXGDTFLogicalChannelSnap::No
```

<a id="sym-870637"></a>

## UE::DMX::GDTF::FDMXGDTFLogicalChannel::ParseMaster

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFLogicalChannel.cpp, строка 81 · function

```
EDMXGDTFLogicalChannelMaster UE::DMX::GDTF::FDMXGDTFLogicalChannel::ParseMaster(const FString & GDTFString) const
```

AST · строки 81–101

```
83 Объявляет — const FTopLevelAssetPath MasterEnumPath(TEXT("/Script/DMXGDTF"), TEXT("EDMXGDTFLogicalChannelMaster"));
84 Объявляет — const UEnum* MasterUEnum = FindObject<UEnum>(MasterEnumPath);
85 Если (!ensureMsgf(MasterUEnum, TEXT("Cannot find enum for snap. Reflected enum no longer exists.")))
87   Возвращает EDMXGDTFLogicalChannelMaster::None
91 Перебор — for (EDMXGDTFLogicalChannelMaster EnumElement : TEnumRange<EDMXGDTFLogicalChannelMaster>())
93   Если (MasterUEnum->GetNameStringByValue((int64)EnumElement) == GDTFString)
95     Возвращает EnumElement
99 Вызывает UE_LOGF(LogDMXGDTF, Warning, "Could not find definition for snap '%ls'.", *GDTFString)
100 Возвращает EDMXGDTFLogicalChannelMaster::None
```

<a id="sym-870638"></a>

## UE::DMX::GDTF::FDMXGDTFMacroDMX::FDMXGDTFMacroDMX

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFMacroDMX.cpp, строка 11 · function

```
UE::DMX::GDTF::FDMXGDTFMacroDMX::FDMXGDTFMacroDMX(const TSharedRef<FDMXGDTFFTMacro> & InFTMacro)
```

AST · строки 11–13

```
12 Инициализирует — : OuterFTMacro(InFTMacro)
13 Пустое тело функции.
```

<a id="sym-870639"></a>

## UE::DMX::GDTF::FDMXGDTFMacroDMX::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFMacroDMX.cpp, строка 15 · function

```
void UE::DMX::GDTF::FDMXGDTFMacroDMX::Initialize(const FXmlNode & XmlNode)
```

AST · строки 15–19

```
17 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .CreateChildren(TEXT("MacroDMXStep"), MacroDMXStepArray)
```

<a id="sym-870640"></a>

## UE::DMX::GDTF::FDMXGDTFMacroDMX::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFMacroDMX.cpp, строка 21 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFMacroDMX::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 21–27

```
23 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .AppendChildren(TEXT("MacroDMXStep"), MacroDMXStepArray);
26 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870641"></a>

## UE::DMX::GDTF::FDMXGDTFMacroDMXStep::FDMXGDTFMacroDMXStep

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFMacroDMXStep.cpp, строка 11 · function

```
UE::DMX::GDTF::FDMXGDTFMacroDMXStep::FDMXGDTFMacroDMXStep(const TSharedRef<FDMXGDTFMacroDMX> & InMacroDMX)
```

AST · строки 11–13

```
12 Инициализирует — : OuterMacroDMX(InMacroDMX)
13 Пустое тело функции.
```

<a id="sym-870642"></a>

## UE::DMX::GDTF::FDMXGDTFMacroDMXStep::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFMacroDMXStep.cpp, строка 15 · function

```
void UE::DMX::GDTF::FDMXGDTFMacroDMXStep::Initialize(const FXmlNode & XmlNode)
```

AST · строки 15–20

```
17 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Duration"), Duration) .CreateChildren(TEXT("MacroDMXValue"), MacroDMXValueArray)
```

<a id="sym-870643"></a>

## UE::DMX::GDTF::FDMXGDTFMacroDMXStep::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFMacroDMXStep.cpp, строка 22 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFMacroDMXStep::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 22–29

```
24 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Duration"), Duration) .AppendChildren(TEXT("MacroDMXValue"), MacroDMXValueArray);
28 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870644"></a>

## UE::DMX::GDTF::FDMXGDTFMacroDMXValue::FDMXGDTFMacroDMXValue

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFMacroDMXValue.cpp, строка 15 · function

```
UE::DMX::GDTF::FDMXGDTFMacroDMXValue::FDMXGDTFMacroDMXValue(const TSharedRef<FDMXGDTFMacroDMXStep> & InMacroDMXStep)
```

AST · строки 15–17

```
16 Инициализирует — : OuterMacroDMXStep(InMacroDMXStep)
17 Пустое тело функции.
```

<a id="sym-870645"></a>

## UE::DMX::GDTF::FDMXGDTFMacroDMXValue::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFMacroDMXValue.cpp, строка 19 · function

```
void UE::DMX::GDTF::FDMXGDTFMacroDMXValue::Initialize(const FXmlNode & XmlNode)
```

AST · строки 19–24

```
21 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("DMXValue"), DMXValue) .GetAttribute(TEXT("DMXChannel"), DMXChannel)
```

<a id="sym-870646"></a>

## UE::DMX::GDTF::FDMXGDTFMacroDMXValue::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFMacroDMXValue.cpp, строка 26 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFMacroDMXValue::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 26–33

```
28 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("DMXValue"), DMXValue) .SetAttribute(TEXT("DMXChannel"), DMXChannel);
32 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870647"></a>

## UE::DMX::GDTF::FDMXGDTFMacroDMXValue::ResolveDMXChannel

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFMacroDMXValue.cpp, строка 35 · function

```
TSharedPtr<FDMXGDTFDMXChannel> UE::DMX::GDTF::FDMXGDTFMacroDMXValue::ResolveDMXChannel() const
```

AST · строки 35–50

```
37 Объявляет — const TSharedPtr<FDMXGDTFMacroDMX> MacroDMX = OuterMacroDMXStep.IsValid() ? OuterMacroDMXStep.Pin()->OuterMacroDMX.Pin() : nullptr;
38 Объявляет — const TSharedPtr<FDMXGDTFFTMacro> FTMacro = MacroDMX.IsValid() ? MacroDMX->OuterFTMacro.Pin() : nullptr;
39 Объявляет — const TSharedPtr<FDMXGDTFDMXMode> DMXMode = FTMacro.IsValid() ? FTMacro->OuterDMXMode.Pin() : nullptr;
40 Если (DMXMode.IsValid())
42   Объявляет — TSharedPtr<class FDMXGDTFDMXChannel> ResolvedDMXChannel;
43   Объявляет — TSharedPtr<FDMXGDTFChannelFunction> Dummy;
44   Вызывает DMXMode->ResolveChannel(DMXChannel, ResolvedDMXChannel, Dummy)
46   Возвращает ResolvedDMXChannel
49 Возвращает nullptr
```

<a id="sym-870648"></a>

## UE::DMX::GDTF::FDMXGDTFSubchannelSet::FDMXGDTFSubchannelSet

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFSubchannelSet.cpp, строка 17 · function

```
UE::DMX::GDTF::FDMXGDTFSubchannelSet::FDMXGDTFSubchannelSet(const TSharedRef<FDMXGDTFChannelFunction> & InChannelFunction)
```

AST · строки 17–19

```
18 Инициализирует — : OuterChannelFunction(InChannelFunction)
19 Пустое тело функции.
```

<a id="sym-870649"></a>

## UE::DMX::GDTF::FDMXGDTFSubchannelSet::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFSubchannelSet.cpp, строка 21 · function

```
void UE::DMX::GDTF::FDMXGDTFSubchannelSet::Initialize(const FXmlNode & XmlNode)
```

AST · строки 21–29

```
23 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Name"), Name) .GetAttribute(TEXT("PhysicalFrom"), PhysicalFrom) .GetAttribute(TEXT("PhysicalTo"), PhysicalTo) .GetAttribute(TEXT("SubphyiscalUnit"), SubphyiscalUnit) .GetAttribute(TEXT("DMXProfile"), DMXProfile)
```

<a id="sym-870650"></a>

## UE::DMX::GDTF::FDMXGDTFSubchannelSet::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFSubchannelSet.cpp, строка 31 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFSubchannelSet::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 31–44

```
33 Объявляет — const float DefaultPhysicalFrom = 0.f;
34 Объявляет — const float DefaultPhysicalTo = 1.f;
36 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Name"), Name) .SetAttribute(TEXT("PhysicalFrom"), PhysicalFrom, DefaultPhysicalFrom) .SetAttribute(TEXT("PhysicalTo"), PhysicalTo, DefaultPhysicalTo) .SetAttribute(TEXT("SubphyiscalUnit"), SubphyiscalUnit) .SetAttribute(TEXT("DMXProfile"), DMXProfile);
43 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870651"></a>

## UE::DMX::GDTF::FDMXGDTFSubchannelSet::ResolveSubphysicalUnit

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFSubchannelSet.cpp, строка 45 · function

```
TSharedPtr<FDMXGDTFSubphysicalUnit> UE::DMX::GDTF::FDMXGDTFSubchannelSet::ResolveSubphysicalUnit() const
```

AST · строки 45–77

```
47 Объявляет — TArray<FString> Link;
48 Вызывает SubphyiscalUnit.ParseIntoArray(Link, TEXT("."))
49 Если (Link.Num() != 2)
51   Возвращает nullptr
54 Объявляет — const TSharedPtr<FDMXGDTFFixtureType> FixtureType = GetFixtureType().Pin();
55 Объявляет — const TSharedPtr<FDMXGDTFAttributeDefinitions> AttributeDefinitions = FixtureType.IsValid() ? FixtureType->AttributeDefinitions : nullptr;
56 Если (AttributeDefinitions.IsValid())
58   Объявляет — const TSharedPtr<FDMXGDTFAttribute>* AttributePtr = Algo::FindBy(AttributeDefinitions->Attributes, Link[0], &FDMXGDTFAttribute::Name);
59   Если (AttributePtr)
61     Объявляет — const UEnum* UEnumObject = StaticEnum<EDMXGDTFSubphysicalUnit>();
62     Объявляет — int64 Index = UEnumObject->GetValueByName(*Link[1]);
63     Если (Index != INDEX_NONE)
65       Объявляет — const EDMXGDTFSubphysicalUnit SubphysicalUnitEnum = static_cast<EDMXGDTFSubphysicalUnit>(Index);
66       Объявляет — const TSharedPtr<FDMXGDTFSubphysicalUnit>* SubphysicalUnitPtr = Algo::FindBy((*AttributePtr)->SubpyhsicalUnitArray, SubphysicalUnitEnum, &FDMXGDTFSubphysicalUnit::Type);
68       Если (SubphysicalUnitPtr)
70         Возвращает *SubphysicalUnitPtr
76 Возвращает nullptr
```

<a id="sym-870652"></a>

## UE::DMX::GDTF::FDMXGDTFSubchannelSet::ResolveDMXProfile

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/DMXModes/DMXGDTFSubchannelSet.cpp, строка 79 · function

```
TSharedPtr<FDMXGDTFDMXProfile> UE::DMX::GDTF::FDMXGDTFSubchannelSet::ResolveDMXProfile() const
```

AST · строки 79–93

```
81 Объявляет — const TSharedPtr<FDMXGDTFFixtureType> FixtureType = GetFixtureType().Pin();
82 Объявляет — const TSharedPtr<FDMXGDTFPhysicalDescriptions> PhysicalDescriptions = FixtureType.IsValid() ? FixtureType->PhysicalDescriptions : nullptr;
83 Если (PhysicalDescriptions.IsValid())
85   Объявляет — const TSharedPtr<FDMXGDTFDMXProfile>* DMXProfilePtr = Algo::FindBy(PhysicalDescriptions->DMXProfiles, DMXProfile, &FDMXGDTFDMXProfile::Name);
86   Если (DMXProfilePtr)
88     Возвращает *DMXProfilePtr
92 Возвращает nullptr
```

<a id="sym-870653"></a>

## UE::DMX::GDTF::FDMXGDTFFTPreset::FDMXGDTFFTPreset

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/FTPreset/DMXGDTFFTPreset.cpp, строка 11 · function

```
UE::DMX::GDTF::FDMXGDTFFTPreset::FDMXGDTFFTPreset(const TSharedRef<FDMXGDTFFixtureType> & InFixtureType)
```

AST · строки 11–13

```
12 Инициализирует — : OuterFixtureType(InFixtureType)
13 Пустое тело функции.
```

<a id="sym-870654"></a>

## UE::DMX::GDTF::FDMXGDTFFTPreset::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/FTPreset/DMXGDTFFTPreset.cpp, строка 15 · function

```
void UE::DMX::GDTF::FDMXGDTFFTPreset::Initialize(const FXmlNode & XmlNode)
```

AST · строки 15–18

```
17 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode)
```

<a id="sym-870655"></a>

## UE::DMX::GDTF::FDMXGDTFFTPreset::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/FTPreset/DMXGDTFFTPreset.cpp, строка 20 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFFTPreset::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 20–25

```
22 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this);
24 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870656"></a>

## UE::DMX::GDTF::FDMXGDTFBeamGeometry::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFBeamGeometry.cpp, строка 13 · function

```
void UE::DMX::GDTF::FDMXGDTFBeamGeometry::Initialize(const FXmlNode & XmlNode)
```

AST · строки 13–30

```
15 Вызывает FDMXGDTFGeometry::Initialize(XmlNode)
17 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("LampType"), LampType) .GetAttribute(TEXT("PowerConsumption"), PowerConsumption) .GetAttribute(TEXT("LuminousFlux"), LuminousFlux) .GetAttribute(TEXT("ColorTemperature"), ColorTemperature) .GetAttribute(TEXT("BeamAngle"), BeamAngle) .GetAttribute(TEXT("FieldAngle"), FieldAngle) .GetAttribute(TEXT("ThrowRatio"), ThrowRatio) .GetAttribute(TEXT("RectangleRatio"), RectangleRatio) .GetAttribute(TEXT("BeamRadius"), BeamRadius) .GetAttribute(TEXT("BeamType"), BeamType) .GetAttribute(TEXT("ColorRenderingIndex"), ColorRenderingIndex) .GetAttribute(TEXT("EmitterSpectrum"), EmitterSpectrum)
```

<a id="sym-870657"></a>

## UE::DMX::GDTF::FDMXGDTFBeamGeometry::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFBeamGeometry.cpp, строка 32 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFBeamGeometry::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 32–55

```
34 Объявляет — const float DefaultThrowRatio = 1.f;
35 Объявляет — const float DefaultRecatangleRatio = 1.7777f;
36 Объявляет — const FString DefaultEmitterSpectrum = TEXT("");
38 Объявляет — FXmlNode* AppendToNode = FDMXGDTFGeometry::CreateXmlNode(Parent);
40 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this, AppendToNode) .SetAttribute(TEXT("LampType"), LampType) .SetAttribute(TEXT("PowerConsumption"), PowerConsumption) .SetAttribute(TEXT("LuminousFlux"), LuminousFlux) .SetAttribute(TEXT("ColorTemperature"), ColorTemperature) .SetAttribute(TEXT("BeamAngle"), BeamAngle) .SetAttribute(TEXT("FieldAngle"), FieldAngle) .SetAttribute(TEXT("ThrowRatio"), ThrowRatio, DefaultThrowRatio) .SetAttribute(TEXT("RectangleRatio"), RectangleRatio, DefaultRecatangleRatio) .SetAttribute(TEXT("BeamRadius"), BeamRadius) .SetAttribute(TEXT("BeamType"), BeamType) .SetAttribute(TEXT("ColorRenderingIndex"), ColorRenderingIndex) .SetAttribute(TEXT("EmitterSpectrum"), EmitterSpectrum, DefaultEmitterSpectrum);
54 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870658"></a>

## UE::DMX::GDTF::FDMXGDTFBeamGeometry::ResolveEmitterSpectrum

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFBeamGeometry.cpp, строка 57 · function

```
TSharedPtr<FDMXGDTFEmitter> UE::DMX::GDTF::FDMXGDTFBeamGeometry::ResolveEmitterSpectrum() const
```

AST · строки 57–69

```
59 Объявляет — const TSharedPtr<FDMXGDTFFixtureType> FixtureType = GetFixtureType().Pin();
60 Объявляет — const TSharedPtr<FDMXGDTFPhysicalDescriptions> PhysicalDescriptions = FixtureType.IsValid() ? FixtureType->PhysicalDescriptions : nullptr;
61 Если (PhysicalDescriptions.IsValid())
63   Если (const TSharedPtr<FDMXGDTFEmitter>* EmitterPtr = Algo::FindBy(PhysicalDescriptions->Emitters, EmitterSpectrum, &FDMXGDTFEmitter::Name))
65     Возвращает *EmitterPtr
68 Возвращает nullptr
```

<a id="sym-870659"></a>

## UE::DMX::GDTF::FDMXGDTFDisplayGeometry::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFDisplayGeometry.cpp, строка 10 · function

```
void UE::DMX::GDTF::FDMXGDTFDisplayGeometry::Initialize(const FXmlNode & XmlNode)
```

AST · строки 10–16

```
12 Вызывает FDMXGDTFGeometry::Initialize(XmlNode)
14 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Texture"), Texture)
```

<a id="sym-870660"></a>

## UE::DMX::GDTF::FDMXGDTFDisplayGeometry::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFDisplayGeometry.cpp, строка 18 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFDisplayGeometry::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 18–26

```
20 Объявляет — FXmlNode* AppendToNode = FDMXGDTFGeometry::CreateXmlNode(Parent);
22 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this, AppendToNode) .SetAttribute(TEXT("Texture"), Texture);
25 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870661"></a>

## UE::DMX::GDTF::FDMXGDTFGeometry::FDMXGDTFGeometry

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFGeometry.cpp, строка 13 · function

```
UE::DMX::GDTF::FDMXGDTFGeometry::FDMXGDTFGeometry(const TSharedRef<FDMXGDTFGeometryCollectBase> & InGeometryCollect)
```

AST · строки 13–15

```
14 Инициализирует — : OuterGeometryCollect(InGeometryCollect)
15 Пустое тело функции.
```

<a id="sym-870662"></a>

## UE::DMX::GDTF::FDMXGDTFGeometry::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFGeometry.cpp, строка 17 · function

```
void UE::DMX::GDTF::FDMXGDTFGeometry::Initialize(const FXmlNode & XmlNode)
```

AST · строки 17–25

```
19 Вызывает FDMXGDTFGeometryCollectBase::Initialize(XmlNode)
21 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Name"), Name) .GetAttribute(TEXT("Model"), Model) .GetAttribute(TEXT("Position"), Position)
```

<a id="sym-870663"></a>

## UE::DMX::GDTF::FDMXGDTFGeometry::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFGeometry.cpp, строка 27 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFGeometry::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 27–39

```
29 Объявляет — const FString DefaultModel = TEXT("");
31 Объявляет — FXmlNode* AppendToNode = FDMXGDTFGeometryCollectBase::CreateXmlNode(Parent);
33 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this, AppendToNode) .SetAttribute(TEXT("Name"), Name) .SetAttribute(TEXT("Model"), Model, DefaultModel) .SetAttribute(TEXT("Position"), Position, EDMXGDTFMatrixType::Matrix4x4);
38 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870664"></a>

## UE::DMX::GDTF::FDMXGDTFGeometry::FindGeometryByName

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFGeometry.cpp, строка 41 · function

```
TSharedPtr<FDMXGDTFGeometry> UE::DMX::GDTF::FDMXGDTFGeometry::FindGeometryByName(const TCHAR * InName) const
```

AST · строки 41–51

```
43 Если (InName == Name)
46   Объявляет — FDMXGDTFGeometry* NonConstThis = const_cast<FDMXGDTFGeometry*>(this);
47   Возвращает StaticCastSharedRef<FDMXGDTFGeometry>(NonConstThis->AsShared())
50 Возвращает FDMXGDTFGeometryCollectBase::FindGeometryByName(InName)
```

<a id="sym-870665"></a>

## UE::DMX::GDTF::FDMXGDTFGeometry::ResolveModel

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFGeometry.cpp, строка 53 · function

```
TSharedPtr<FDMXGDTFModel> UE::DMX::GDTF::FDMXGDTFGeometry::ResolveModel() const
```

AST · строки 53–65

```
55 Если (const TSharedPtr<FDMXGDTFFixtureType> FixtureType = GetFixtureType().Pin())
57   Объявляет — const TSharedPtr<FDMXGDTFModel>* ModelPtr = Algo::FindBy(FixtureType->Models, Model, &FDMXGDTFModel::Name);
58   Если (ModelPtr)
60     Возвращает *ModelPtr
64 Возвращает nullptr
```

<a id="sym-870666"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryBreak::FDMXGDTFGeometryBreak

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFGeometryBreak.cpp, строка 10 · function

```
UE::DMX::GDTF::FDMXGDTFGeometryBreak::FDMXGDTFGeometryBreak(const TSharedRef<FDMXGDTFGeometryReference> & InGeometryReference)
```

AST · строки 10–12

```
11 Инициализирует — : OuterGeometryReference(InGeometryReference)
12 Пустое тело функции.
```

<a id="sym-870667"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryBreak::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFGeometryBreak.cpp, строка 14 · function

```
void UE::DMX::GDTF::FDMXGDTFGeometryBreak::Initialize(const FXmlNode & XmlNode)
```

AST · строки 14–19

```
16 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("DMXOffset"), DMXOffset) .GetAttribute(TEXT("DMXBreak"), DMXBreak)
```

<a id="sym-870668"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryBreak::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFGeometryBreak.cpp, строка 21 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFGeometryBreak::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 21–28

```
23 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("DMXOffset"), DMXOffset) .SetAttribute(TEXT("DMXBreak"), DMXBreak);
27 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870669"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryCollect::FDMXGDTFGeometryCollect

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFGeometryCollect.cpp, строка 10 · function

```
UE::DMX::GDTF::FDMXGDTFGeometryCollect::FDMXGDTFGeometryCollect(const TSharedRef<FDMXGDTFFixtureType> & InFixtureType)
```

AST · строки 10–12

```
11 Инициализирует — : OuterFixtureType(InFixtureType)
12 Пустое тело функции.
```

<a id="sym-870670"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryCollect::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFGeometryCollect.cpp, строка 14 · function

```
void UE::DMX::GDTF::FDMXGDTFGeometryCollect::Initialize(const FXmlNode & XmlNode)
```

Передаёт управление FDMXGDTFGeometryCollectBase::Initialize с аргументами XmlNode. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает FDMXGDTFGeometryCollectBase::Initialize(XmlNode)
```

<a id="sym-870671"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryCollect::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFGeometryCollect.cpp, строка 19 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFGeometryCollect::CreateXmlNode(FXmlNode & Parent)
```

Возвращает результат FDMXGDTFGeometryCollectBase::CreateXmlNode с аргументами Parent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FDMXGDTFGeometryCollectBase::CreateXmlNode(Parent)
```

<a id="sym-870672"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFGeometryCollectBase.cpp, строка 29 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::GetXmlTag() const
```

AST · строки 29–33

```
31 Вызывает ensureMsgf(0, TEXT("Unexpected call to FDMXGDTFGeometryCollectBase::GetXmlTag in abstract FDMXGDTFGeometryCollectBase."))
32 Возвращает TEXT("Invalid")
```

<a id="sym-870673"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFGeometryCollectBase.cpp, строка 35 · function

```
void UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::Initialize(const FXmlNode & XmlNode)
```

AST · строки 35–56

```
37 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .CreateChildren(TEXT("Geometry"), GeometryArray) .CreateChildren(TEXT("Axis"), AxisArray) .CreateChildren(TEXT("FilterBeam"), FilterBeamArray) .CreateChildren(TEXT("FilterColor"), FilterColorArray) .CreateChildren(TEXT("FilterGobo"), FilterGoboArray) .CreateChildren(TEXT("FilterShaper"), FilterShaperArray) .CreateChildren(TEXT("Beam"), BeamArray) .CreateChildren(TEXT("MediaServerLayer"), MediaServerLayerArray) .CreateChildren(TEXT("MediaServerCamera"), MediaServerCameraArray) .CreateChildren(TEXT("MediaServerMaster"), MediaServerMasterArray) .CreateChildren(TEXT("Display"), DisplayArray) .CreateChildren(TEXT("GeometryReference"), GeometryReferenceArray) .CreateChildren(TEXT("Laser"), LaserArray) .CreateChildren(TEXT("WiringObject"), WiringObjectArray) .CreateChildren(TEXT("Inventory"), InventoryArray) .CreateChildren(TEXT("Structure"), StructureArray) .CreateChildren(TEXT("Support"), SupportArray) .CreateChildren(TEXT("Magnet"), MagnetArray)
```

<a id="sym-870674"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFGeometryCollectBase.cpp, строка 58 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 58–81

```
60 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .AppendChildren(TEXT("Geometry"), GeometryArray) .AppendChildren(TEXT("Axis"), AxisArray) .AppendChildren(TEXT("FilterBeam"), FilterBeamArray) .AppendChildren(TEXT("FilterColor"), FilterColorArray) .AppendChildren(TEXT("FilterGobo"), FilterGoboArray) .AppendChildren(TEXT("FilterShaper"), FilterShaperArray) .AppendChildren(TEXT("Beam"), BeamArray) .AppendChildren(TEXT("MediaServerLayer"), MediaServerLayerArray) .AppendChildren(TEXT("MediaServerCamera"), MediaServerCameraArray) .AppendChildren(TEXT("MediaServerMaster"), MediaServerMasterArray) .AppendChildren(TEXT("Display"), DisplayArray) .AppendChildren(TEXT("GeometryReference"), GeometryReferenceArray) .AppendChildren(TEXT("Laser"), LaserArray) .AppendChildren(TEXT("WiringObject"), WiringObjectArray) .AppendChildren(TEXT("Inventory"), InventoryArray) .AppendChildren(TEXT("Structure"), StructureArray) .AppendChildren(TEXT("Support"), SupportArray) .AppendChildren(TEXT("Magnet"), MagnetArray);
80 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870675"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::GetGeometriesRecursive

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFGeometryCollectBase.cpp, строка 83 · function

```
void UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::GetGeometriesRecursive(TArray<TSharedPtr<FDMXGDTFGeometry>> & OutGeometries,TArray<TSharedPtr<FDMXGDTFGeometryReference>> & OutGeometryReferences)
```

AST · строки 83–121

```
85 Перебор — for (const TSharedPtr<FDMXGDTFGeometryReference>& GeometryReference : GeometryReferenceArray)
87   Вызывает OutGeometryReferences.Add(GeometryReference)
90 Объявляет — const auto GetChildrenRecursiveLambda = [this, &OutGeometries, &OutGeometryReferences](const auto& Geometries) { for (const TSharedPtr<FDMXGDTFGeometry>& Geometry : Geometries) { if (Geometry.IsValid()) { OutGeometries.Add(Geometry); Geometry->GetGeometriesRecursive(OutGeometries, OutGeometryReferences); } } };
104 Вызывает GetChildrenRecursiveLambda(GeometryArray)
105 Вызывает GetChildrenRecursiveLambda(AxisArray)
106 Вызывает GetChildrenRecursiveLambda(FilterBeamArray)
107 Вызывает GetChildrenRecursiveLambda(FilterColorArray)
108 Вызывает GetChildrenRecursiveLambda(FilterGoboArray)
109 Вызывает GetChildrenRecursiveLambda(FilterShaperArray)
110 Вызывает GetChildrenRecursiveLambda(BeamArray)
111 Вызывает GetChildrenRecursiveLambda(MediaServerLayerArray)
112 Вызывает GetChildrenRecursiveLambda(MediaServerCameraArray)
113 Вызывает GetChildrenRecursiveLambda(MediaServerMasterArray)
114 Вызывает GetChildrenRecursiveLambda(DisplayArray)
115 Вызывает GetChildrenRecursiveLambda(LaserArray)
116 Вызывает GetChildrenRecursiveLambda(WiringObjectArray)
117 Вызывает GetChildrenRecursiveLambda(InventoryArray)
118 Вызывает GetChildrenRecursiveLambda(StructureArray)
119 Вызывает GetChildrenRecursiveLambda(SupportArray)
120 Вызывает GetChildrenRecursiveLambda(MagnetArray)
```

<a id="sym-870676"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::GetGeometriesRecursive::__anon62d4df520102

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFGeometryCollectBase.cpp, строка 91 · function

```
UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::GetGeometriesRecursive::__anon62d4df520102(const auto& Geometries)
```

Лямбда AST · строки 91–101

```
90 Захват лямбды — [this, &OutGeometries, &OutGeometryReferences]
92 Перебор — for (const TSharedPtr<FDMXGDTFGeometry>& Geometry : Geometries)
94   Если (Geometry.IsValid())
96     Вызывает OutGeometries.Add(Geometry)
98     Вызывает Geometry->GetGeometriesRecursive(OutGeometries, OutGeometryReferences)
```

<a id="sym-870677"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::FindGeometryByName

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFGeometryCollectBase.cpp, строка 123 · function

```
TSharedPtr<FDMXGDTFGeometry> UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::FindGeometryByName(const TCHAR * InName) const
```

AST · строки 123–153

```
126 Объявляет — auto FindInArrayLambda = [InName](auto InArray, TSharedPtr<FDMXGDTFGeometry>& OutGeometry) -> bool { auto const* GeometryPtr = Algo::FindBy(InArray, InName, &FDMXGDTFGeometry::Name); OutGeometry = GeometryPtr ? *GeometryPtr : nullptr; return GeometryPtr != nullptr; };
133 Объявляет — TSharedPtr<FDMXGDTFGeometry> Geometry;
134 Если (FindInArrayLambda(GeometryArray, Geometry))
134   Возвращает Geometry
135 Иначе
135   Если (FindInArrayLambda(AxisArray, Geometry))
135     Возвращает Geometry
136   Иначе
136     Если (FindInArrayLambda(FilterBeamArray, Geometry))
136       Возвращает Geometry
137     Иначе
137       Если (FindInArrayLambda(FilterColorArray, Geometry))
137         Возвращает Geometry
138       Иначе
138         Если (FindInArrayLambda(FilterGoboArray, Geometry))
138           Возвращает Geometry
139         Иначе
139           Если (FindInArrayLambda(FilterShaperArray, Geometry))
139             Возвращает Geometry
140           Иначе
140             Если (FindInArrayLambda(BeamArray, Geometry))
140               Возвращает Geometry
141             Иначе
141               Если (FindInArrayLambda(MediaServerLayerArray, Geometry))
141                 Возвращает Geometry
142               Иначе
142                 Если (FindInArrayLambda(MediaServerCameraArray, Geometry))
142                   Возвращает Geometry
143                 Иначе
143                   Если (FindInArrayLambda(MediaServerMasterArray, Geometry))
143                     Возвращает Geometry
144                   Иначе
144                     Если (FindInArrayLambda(DisplayArray, Geometry))
144                       Возвращает Geometry
145                     Иначе
145                       Если (FindInArrayLambda(LaserArray, Geometry))
145                         Возвращает Geometry
146                       Иначе
146                         Если (FindInArrayLambda(WiringObjectArray, Geometry))
146                           Возвращает Geometry
147                         Иначе
147                           Если (FindInArrayLambda(InventoryArray, Geometry))
147                             Возвращает Geometry
148                           Иначе
148                             Если (FindInArrayLambda(StructureArray, Geometry))
148                               Возвращает Geometry
149                             Иначе
149                               Если (FindInArrayLambda(SupportArray, Geometry))
149                                 Возвращает Geometry
150                               Иначе
150                                 Если (FindInArrayLambda(MagnetArray, Geometry))
150                                   Возвращает Geometry
152 Возвращает nullptr
```

<a id="sym-870678"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::FindGeometryByName::__anon62d4df520202

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFGeometryCollectBase.cpp, строка 127 · function

```
bool UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::FindGeometryByName::__anon62d4df520202(auto InArray, TSharedPtr<FDMXGDTFGeometry>& OutGeometry)
```

Лямбда AST · строки 127–131

```
126 Захват лямбды — [InName]
128 Объявляет — auto const* GeometryPtr = Algo::FindBy(InArray, InName, &FDMXGDTFGeometry::Name);
129 Записывает в OutGeometry значение GeometryPtr ? *GeometryPtr : nullptr
130 Возвращает GeometryPtr != nullptr
```

<a id="sym-870679"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::FindGeometryReferenceByName

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFGeometryCollectBase.cpp, строка 155 · function

```
TSharedPtr<FDMXGDTFGeometryReference> UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::FindGeometryReferenceByName(const TCHAR * InName) const
```

AST · строки 155–160

```
157 Объявляет — const TSharedPtr<FDMXGDTFGeometryReference>* GeometryReferencePtr = Algo::FindBy(GeometryReferenceArray, InName, &FDMXGDTFGeometryReference::Name);
159 Возвращает GeometryReferencePtr ? *GeometryReferencePtr : nullptr
```

<a id="sym-870680"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryReference::FDMXGDTFGeometryReference

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFGeometryReference.cpp, строка 16 · function

```
UE::DMX::GDTF::FDMXGDTFGeometryReference::FDMXGDTFGeometryReference(const TSharedRef<FDMXGDTFGeometryCollectBase> & InGeometryCollect)
```

AST · строки 16–18

```
17 Инициализирует — : OuterGeometryCollect(InGeometryCollect)
18 Пустое тело функции.
```

<a id="sym-870681"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryReference::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFGeometryReference.cpp, строка 20 · function

```
void UE::DMX::GDTF::FDMXGDTFGeometryReference::Initialize(const FXmlNode & XmlNode)
```

AST · строки 20–28

```
22 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Name"), Name) .GetAttribute(TEXT("Position"), Position) .CreateChildren(TEXT("Break"), BreakArray) .GetAttribute(TEXT("Geometry"), Geometry) .GetAttribute(TEXT("Model"), Model)
```

<a id="sym-870682"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryReference::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFGeometryReference.cpp, строка 30 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFGeometryReference::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 30–42

```
32 Объявляет — const FName DefaultModel = "";
34 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Name"), Name) .SetAttribute(TEXT("Position"), Position, EDMXGDTFMatrixType::Matrix4x4) .AppendChildren(TEXT("Break"), BreakArray) .SetAttribute(TEXT("Geometry"), Geometry) .SetAttribute(TEXT("Model"), Model, DefaultModel);
41 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870683"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryReference::ResolveGeometry

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFGeometryReference.cpp, строка 44 · function

```
TSharedPtr<FDMXGDTFGeometry> UE::DMX::GDTF::FDMXGDTFGeometryReference::ResolveGeometry() const
```

AST · строки 44–59

```
47 Объявляет — const TSharedPtr<FDMXGDTFFixtureType> FixtureType = GetFixtureType().Pin();
48 Объявляет — const TSharedPtr<FDMXGDTFGeometryCollect> GeometryCollect = FixtureType.IsValid() ? FixtureType->GeometryCollect : nullptr;
49 Если (GeometryCollect.IsValid())
51   Объявляет — const TSharedPtr<FDMXGDTFGeometry>* GeometryPtr = Algo::FindBy(GeometryCollect->GeometryArray, Geometry, &FDMXGDTFGeometry::Name);
52   Если (GeometryPtr)
54     Возвращает *GeometryPtr
58 Возвращает nullptr
```

<a id="sym-870684"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryReference::ResolveModel

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFGeometryReference.cpp, строка 61 · function

```
TSharedPtr<FDMXGDTFModel> UE::DMX::GDTF::FDMXGDTFGeometryReference::ResolveModel() const
```

AST · строки 61–73

```
63 Если (const TSharedPtr<FDMXGDTFFixtureType> FixtureType = GetFixtureType().Pin())
65   Объявляет — const TSharedPtr<FDMXGDTFModel>* ModelPtr = Algo::FindBy(FixtureType->Models, Model, &FDMXGDTFModel::Name);
66   Если (ModelPtr)
68     Возвращает *ModelPtr
72 Возвращает nullptr
```

<a id="sym-870685"></a>

## UE::DMX::GDTF::FDMXGDTFInventoryGeometry::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFInventoryGeometry.cpp, строка 10 · function

```
void UE::DMX::GDTF::FDMXGDTFInventoryGeometry::Initialize(const FXmlNode & XmlNode)
```

AST · строки 10–16

```
12 Вызывает FDMXGDTFGeometry::Initialize(XmlNode)
14 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Cout"), Count)
```

<a id="sym-870686"></a>

## UE::DMX::GDTF::FDMXGDTFInventoryGeometry::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFInventoryGeometry.cpp, строка 18 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFInventoryGeometry::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 18–26

```
20 Объявляет — FXmlNode* AppendToNode = FDMXGDTFGeometry::CreateXmlNode(Parent);
22 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this, AppendToNode) .SetAttribute(TEXT("Cout"), Count);
25 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870687"></a>

## UE::DMX::GDTF::FDMXGDTFLaserGeometry::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFLaserGeometry.cpp, строка 13 · function

```
void UE::DMX::GDTF::FDMXGDTFLaserGeometry::Initialize(const FXmlNode & XmlNode)
```

AST · строки 13–31

```
15 Вызывает FDMXGDTFGeometry::Initialize(XmlNode)
17 Объявляет — using namespace UE::DMX::GDTF;
19 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("ColorType"), ColorType) .GetAttribute(TEXT("Color"), Color) .GetAttribute(TEXT("OutputStrength"), OutputStrength) .GetAttribute(TEXT("BeamDiameter"), BeamDiameter) .GetAttribute(TEXT("Emitter"), Emitter) .GetAttribute(TEXT("BeamDivergenceMin"), BeamDivergenceMin) .GetAttribute(TEXT("BeamDivergenceMax"), BeamDivergenceMax) .GetAttribute(TEXT("ScanAnglePan"), ScanAnglePan) .GetAttribute(TEXT("ScanAngleTilt"), ScanAngleTilt) .GetAttribute(TEXT("ScanSpeed"), ScanSpeed) .CreateChildren(TEXT("Protocol"), ProtocolArray)
```

<a id="sym-870688"></a>

## UE::DMX::GDTF::FDMXGDTFLaserGeometry::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFLaserGeometry.cpp, строка 33 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFLaserGeometry::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 33–51

```
35 Объявляет — FXmlNode* AppendToNode = FDMXGDTFGeometry::CreateXmlNode(Parent);
37 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this, AppendToNode) .SetAttribute(TEXT("ColorType"), ColorType) .SetAttribute(TEXT("Color"), Color) .SetAttribute(TEXT("OutputStrength"), OutputStrength) .SetAttribute(TEXT("BeamDiameter"), BeamDiameter) .SetAttribute(TEXT("Emitter"), Emitter) .SetAttribute(TEXT("BeamDivergenceMin"), BeamDivergenceMin) .SetAttribute(TEXT("BeamDivergenceMax"), BeamDivergenceMax) .SetAttribute(TEXT("ScanAnglePan"), ScanAnglePan) .SetAttribute(TEXT("ScanAngleTilt"), ScanAngleTilt) .SetAttribute(TEXT("ScanSpeed"), ScanSpeed) .AppendChildren(TEXT("Protocol"), ProtocolArray);
50 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870689"></a>

## UE::DMX::GDTF::FDMXGDTFLaserGeometry::ResolveEmitter

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFLaserGeometry.cpp, строка 53 · function

```
TSharedPtr<FDMXGDTFEmitter> UE::DMX::GDTF::FDMXGDTFLaserGeometry::ResolveEmitter() const
```

AST · строки 53–65

```
55 Объявляет — const TSharedPtr<FDMXGDTFFixtureType> FixtureType = GetFixtureType().Pin();
56 Объявляет — const TSharedPtr<FDMXGDTFPhysicalDescriptions> PhysicalDescriptions = FixtureType.IsValid() ? FixtureType->PhysicalDescriptions : nullptr;
57 Если (PhysicalDescriptions.IsValid())
59   Если (const TSharedPtr<FDMXGDTFEmitter>* EmitterPtr = Algo::FindBy(PhysicalDescriptions->Emitters, Emitter, &FDMXGDTFEmitter::Name))
61     Возвращает *EmitterPtr
64 Возвращает nullptr
```

<a id="sym-870690"></a>

## UE::DMX::GDTF::FDMXGDTFLaserProtocol::FDMXGDTFLaserProtocol

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFLaserProtocol.cpp, строка 10 · function

```
UE::DMX::GDTF::FDMXGDTFLaserProtocol::FDMXGDTFLaserProtocol(const TSharedRef<FDMXGDTFLaserGeometry> & InLaserGeometry)
```

AST · строки 10–12

```
11 Инициализирует — : OuterLaserGeometry(InLaserGeometry)
12 Пустое тело функции.
```

<a id="sym-870691"></a>

## UE::DMX::GDTF::FDMXGDTFLaserProtocol::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFLaserProtocol.cpp, строка 14 · function

```
void UE::DMX::GDTF::FDMXGDTFLaserProtocol::Initialize(const FXmlNode & XmlNode)
```

AST · строки 14–18

```
16 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Name"), Name)
```

<a id="sym-870692"></a>

## UE::DMX::GDTF::FDMXGDTFLaserProtocol::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFLaserProtocol.cpp, строка 20 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFLaserProtocol::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 20–26

```
22 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Name"), Name);
25 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870693"></a>

## UE::DMX::GDTF::FDMXGDTFStructureGeometry::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFStructureGeometry.cpp, строка 13 · function

```
void UE::DMX::GDTF::FDMXGDTFStructureGeometry::Initialize(const FXmlNode & XmlNode)
```

AST · строки 13–24

```
15 Вызывает FDMXGDTFGeometry::Initialize(XmlNode)
17 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("StructureType"), StructureType) .GetAttribute(TEXT("CrossSectionType"), CrossSectionType) .GetAttribute(TEXT("CrossSectionHeight"), CrossSectionHeight) .GetAttribute(TEXT("CrossSectionWallThickness"), CrossSectionWallThickness) .GetAttribute(TEXT("TrussCrossSection"), TrussCrossSection) .GetAttribute(TEXT("LinkedGeometry"), LinkedGeometry)
```

<a id="sym-870694"></a>

## UE::DMX::GDTF::FDMXGDTFStructureGeometry::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFStructureGeometry.cpp, строка 26 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFStructureGeometry::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 26–39

```
28 Объявляет — FXmlNode* AppendToNode = FDMXGDTFGeometry::CreateXmlNode(Parent);
30 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this, AppendToNode) .SetAttribute(TEXT("StructureType"), StructureType) .SetAttribute(TEXT("CrossSectionType"), CrossSectionType) .SetAttribute(TEXT("CrossSectionHeight"), CrossSectionHeight) .SetAttribute(TEXT("CrossSectionWallThickness"), CrossSectionWallThickness) .SetAttribute(TEXT("TrussCrossSection"), TrussCrossSection) .SetAttribute(TEXT("LinkedGeometry"), LinkedGeometry);
38 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870695"></a>

## UE::DMX::GDTF::FDMXGDTFStructureGeometry::ResolveLinkedGeometry

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFStructureGeometry.cpp, строка 41 · function

```
TSharedPtr<FDMXGDTFGeometry> UE::DMX::GDTF::FDMXGDTFStructureGeometry::ResolveLinkedGeometry() const
```

AST · строки 41–55

```
43 Объявляет — const TSharedPtr<FDMXGDTFFixtureType> FixtureType = GetFixtureType().Pin();
44 Объявляет — const TSharedPtr<FDMXGDTFGeometryCollect> GeometryCollect = FixtureType.IsValid() ? FixtureType->GeometryCollect : nullptr;
45 Если (GeometryCollect.IsValid())
47   Объявляет — const TSharedPtr<FDMXGDTFGeometry>* LinkedGeometryPtr = Algo::FindBy(GeometryCollect->GeometryArray, LinkedGeometry, &FDMXGDTFGeometry::Name);
48   Если (LinkedGeometryPtr)
50     Возвращает *LinkedGeometryPtr
54 Возвращает nullptr
```

<a id="sym-870696"></a>

## UE::DMX::GDTF::FDMXGDTFSupportGeometry::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFSupportGeometry.cpp, строка 10 · function

```
void UE::DMX::GDTF::FDMXGDTFSupportGeometry::Initialize(const FXmlNode & XmlNode)
```

AST · строки 10–30

```
12 Вызывает FDMXGDTFGeometry::Initialize(XmlNode)
14 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("SupportType"), SupportType) .GetAttribute(TEXT("RopeCrossSection"), RopeCrossSection) .GetAttribute(TEXT("RopeOffset"), RopeOffset) .GetAttribute(TEXT("CapacityX"), CapacityX) .GetAttribute(TEXT("CapacityY"), CapacityY) .GetAttribute(TEXT("CapacityZ"), CapacityZ) .GetAttribute(TEXT("CapacityXX"), CapacityXX) .GetAttribute(TEXT("CapacityYY"), CapacityYY) .GetAttribute(TEXT("CapacityZZ"), CapacityZZ) .GetAttribute(TEXT("ResistanceX"), ResistanceX) .GetAttribute(TEXT("ResistanceY"), ResistanceY) .GetAttribute(TEXT("ResistanceZ"), ResistanceZ) .GetAttribute(TEXT("ResistanceXX"), ResistanceXX) .GetAttribute(TEXT("ResistanceYY"), ResistanceYY) .GetAttribute(TEXT("ResistanceZZ"), ResistanceZZ)
```

<a id="sym-870697"></a>

## UE::DMX::GDTF::FDMXGDTFSupportGeometry::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFSupportGeometry.cpp, строка 32 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFSupportGeometry::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 32–54

```
34 Объявляет — FXmlNode* AppendToNode = FDMXGDTFGeometry::CreateXmlNode(Parent);
36 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this, AppendToNode) .SetAttribute(TEXT("SupportType"), SupportType) .SetAttribute(TEXT("RopeCrossSection"), RopeCrossSection) .SetAttribute(TEXT("RopeOffset"), RopeOffset) .SetAttribute(TEXT("CapacityX"), CapacityX) .SetAttribute(TEXT("CapacityY"), CapacityY) .SetAttribute(TEXT("CapacityZ"), CapacityZ) .SetAttribute(TEXT("CapacityXX"), CapacityXX) .SetAttribute(TEXT("CapacityYY"), CapacityYY) .SetAttribute(TEXT("CapacityZZ"), CapacityZZ) .SetAttribute(TEXT("ResistanceX"), ResistanceX) .SetAttribute(TEXT("ResistanceY"), ResistanceY) .SetAttribute(TEXT("ResistanceZ"), ResistanceZ) .SetAttribute(TEXT("ResistanceXX"), ResistanceXX) .SetAttribute(TEXT("ResistanceYY"), ResistanceYY) .SetAttribute(TEXT("ResistanceZZ"), ResistanceZZ);
53 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870698"></a>

## UE::DMX::GDTF::FDMXGDTFWiringObjectGeometry::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFWiringObjectGeometry.cpp, строка 13 · function

```
void UE::DMX::GDTF::FDMXGDTFWiringObjectGeometry::Initialize(const FXmlNode & XmlNode)
```

AST · строки 13–37

```
15 Вызывает FDMXGDTFGeometry::Initialize(XmlNode)
17 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("ConnectorType"), ConnectorType) .GetAttribute(TEXT("Matrix"), Matrix) .GetAttribute(TEXT("ComponentType"), ComponentType) .GetAttribute(TEXT("SignalType"), SignalType) .GetAttribute(TEXT("PinCount"), PinCount) .GetAttribute(TEXT("ElectricalPayLoad"), ElectricalPayLoad) .GetAttribute(TEXT("VoltageRangeMax"), VoltageRangeMax) .GetAttribute(TEXT("VoltageRangeMin"), VoltageRangeMin) .GetAttribute(TEXT("FrequencyRangeMax"), FrequencyRangeMax) .GetAttribute(TEXT("FrequencyRangeMin"), FrequencyRangeMin) .GetAttribute(TEXT("MaxPayLoad"), MaxPayLoad) .GetAttribute(TEXT("Voltage"), Voltage) .GetAttribute(TEXT("SignalLayer"), SignalLayer) .GetAttribute(TEXT("CosPhi"), CosPhi) .GetAttribute(TEXT("FuseCurrent"), FuseCurrent) .GetAttribute(TEXT("FuseRating"), FuseRating) .GetAttribute(TEXT("Orientation"), Orientation) .GetAttribute(TEXT("WireGroup"), WireGroup) .CreateChildren(TEXT("PinPatch"), PinPatchArray)
```

<a id="sym-870699"></a>

## UE::DMX::GDTF::FDMXGDTFWiringObjectGeometry::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFWiringObjectGeometry.cpp, строка 39 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFWiringObjectGeometry::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 39–67

```
41 Объявляет — const FTransform DefaultMatrix = FTransform::Identity;
43 Объявляет — FXmlNode* AppendToNode = FDMXGDTFGeometry::CreateXmlNode(Parent);
45 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this, AppendToNode) .SetAttribute(TEXT("ConnectorType"), ConnectorType) .SetAttribute(TEXT("Matrix"), Matrix, EDMXGDTFMatrixType::Matrix4x4, DefaultMatrix) .SetAttribute(TEXT("ComponentType"), ComponentType) .SetAttribute(TEXT("SignalType"), SignalType) .SetAttribute(TEXT("PinCount"), PinCount) .SetAttribute(TEXT("ElectricalPayLoad"), ElectricalPayLoad) .SetAttribute(TEXT("VoltageRangeMax"), VoltageRangeMax) .SetAttribute(TEXT("VoltageRangeMin"), VoltageRangeMin) .SetAttribute(TEXT("FrequencyRangeMax"), FrequencyRangeMax) .SetAttribute(TEXT("FrequencyRangeMin"), FrequencyRangeMin) .SetAttribute(TEXT("MaxPayLoad"), MaxPayLoad) .SetAttribute(TEXT("Voltage"), Voltage) .SetAttribute(TEXT("SignalLayer"), SignalLayer) .SetAttribute(TEXT("CosPhi"), CosPhi) .SetAttribute(TEXT("FuseCurrent"), FuseCurrent) .SetAttribute(TEXT("FuseRating"), FuseRating) .SetAttribute(TEXT("Orientation"), Orientation) .SetAttribute(TEXT("WireGroup"), WireGroup) .AppendChildren(TEXT("PinPatch"), PinPatchArray);
66 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870700"></a>

## UE::DMX::GDTF::FDMXGDTFWiringObjectGeometry::ResolveModel

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFWiringObjectGeometry.cpp, строка 69 · function

```
TSharedPtr<FDMXGDTFModel> UE::DMX::GDTF::FDMXGDTFWiringObjectGeometry::ResolveModel() const
```

AST · строки 69–81

```
71 Если (const TSharedPtr<FDMXGDTFFixtureType> FixtureType = GetFixtureType().Pin())
73   Объявляет — const TSharedPtr<FDMXGDTFModel>* ModelPtr = Algo::FindBy(FixtureType->Models, Model, &FDMXGDTFModel::Name);
74   Если (ModelPtr)
76     Возвращает *ModelPtr
80 Возвращает nullptr
```

<a id="sym-870701"></a>

## UE::DMX::GDTF::FDMXGDTFWiringObjectPinPatch::FDMXGDTFWiringObjectPinPatch

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFWiringObjectPinPatch.cpp, строка 12 · function

```
UE::DMX::GDTF::FDMXGDTFWiringObjectPinPatch::FDMXGDTFWiringObjectPinPatch(const TSharedRef<FDMXGDTFWiringObjectGeometry> & InWiringObjectGeometry)
```

AST · строки 12–14

```
13 Инициализирует — : OuterWiringObjectGeometry(InWiringObjectGeometry)
14 Пустое тело функции.
```

<a id="sym-870702"></a>

## UE::DMX::GDTF::FDMXGDTFWiringObjectPinPatch::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFWiringObjectPinPatch.cpp, строка 16 · function

```
void UE::DMX::GDTF::FDMXGDTFWiringObjectPinPatch::Initialize(const FXmlNode & XmlNode)
```

AST · строки 16–22

```
18 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("FromPin"), FromPin) .GetAttribute(TEXT("ToPin"), ToPin) .GetAttribute(TEXT("ToWiringObject"), ToWiringObject)
```

<a id="sym-870703"></a>

## UE::DMX::GDTF::FDMXGDTFWiringObjectPinPatch::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFWiringObjectPinPatch.cpp, строка 24 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFWiringObjectPinPatch::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 24–32

```
26 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("FromPin"), FromPin) .SetAttribute(TEXT("ToPin"), ToPin) .SetAttribute(TEXT("ToWiringObject"), ToWiringObject);
31 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870704"></a>

## UE::DMX::GDTF::FDMXGDTFWiringObjectPinPatch::ResolveToWiringObject

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Geometries/DMXGDTFWiringObjectPinPatch.cpp, строка 34 · function

```
TSharedPtr<FDMXGDTFWiringObjectGeometry> UE::DMX::GDTF::FDMXGDTFWiringObjectPinPatch::ResolveToWiringObject() const
```

AST · строки 34–45

```
36 Объявляет — const TSharedPtr<FDMXGDTFFixtureType> FixtureType = GetFixtureType().Pin();
37 Объявляет — const TSharedPtr<FDMXGDTFGeometryCollectBase> GeometryCollect = FixtureType.IsValid() ? FixtureType->GeometryCollect : nullptr;
38 Если (GeometryCollect.IsValid())
40   Объявляет — constexpr bool bRecursive = true;
41   Возвращает GeometryCollect->ResolveGeometryLink<FDMXGDTFWiringObjectGeometry>(ToWiringObject)
44 Возвращает nullptr
```

<a id="sym-870705"></a>

## UE::DMX::GDTF::FDMXGDTFModel::FDMXGDTFModel

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Models/DMXGDTFModel.cpp, строка 10 · function

```
UE::DMX::GDTF::FDMXGDTFModel::FDMXGDTFModel(const TSharedRef<FDMXGDTFFixtureType> & InFixtureType)
```

AST · строки 10–12

```
11 Инициализирует — : OuterFixtureType(InFixtureType)
12 Пустое тело функции.
```

<a id="sym-870706"></a>

## UE::DMX::GDTF::FDMXGDTFModel::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Models/DMXGDTFModel.cpp, строка 14 · function

```
void UE::DMX::GDTF::FDMXGDTFModel::Initialize(const FXmlNode & XmlNode)
```

AST · строки 14–29

```
16 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Name"), Name) .GetAttribute(TEXT("Length"), Length) .GetAttribute(TEXT("Width"), Width) .GetAttribute(TEXT("Height"), Height) .GetAttribute(TEXT("PrimitiveType"), PrimitiveType) .GetAttribute(TEXT("File"), File) .GetAttribute(TEXT("SVGOffsetX"), SVGOffsetX) .GetAttribute(TEXT("SVGOffsetY"), SVGOffsetY) .GetAttribute(TEXT("SVGSideOffsetX"), SVGSideOffsetX) .GetAttribute(TEXT("SVGSideOffsetY"), SVGSideOffsetY) .GetAttribute(TEXT("SVGFrontOffsetX"), SVGFrontOffsetX) .GetAttribute(TEXT("SVGFrontOffsetY"), SVGFrontOffsetY)
```

<a id="sym-870707"></a>

## UE::DMX::GDTF::FDMXGDTFModel::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Models/DMXGDTFModel.cpp, строка 31 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFModel::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 31–50

```
33 Объявляет — const float DefaultSVGOffsetValue = 0.f;
35 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Name"), Name) .SetAttribute(TEXT("Length"), Length) .SetAttribute(TEXT("Width"), Width) .SetAttribute(TEXT("Height"), Height) .SetAttribute(TEXT("PrimitiveType"), PrimitiveType) .SetAttribute(TEXT("File"), File) .SetAttribute(TEXT("SVGOffsetX"), SVGOffsetX, DefaultSVGOffsetValue) .SetAttribute(TEXT("SVGOffsetY"), SVGOffsetY, DefaultSVGOffsetValue) .SetAttribute(TEXT("SVGSideOffsetX"), SVGSideOffsetX, DefaultSVGOffsetValue) .SetAttribute(TEXT("SVGSideOffsetY"), SVGSideOffsetY, DefaultSVGOffsetValue) .SetAttribute(TEXT("SVGFrontOffsetX"), SVGFrontOffsetX, DefaultSVGOffsetValue) .SetAttribute(TEXT("SVGFrontOffsetY"), SVGFrontOffsetY, DefaultSVGOffsetValue);
49 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870708"></a>

## UE::DMX::GDTF::FDMXGDTFColorRenderingIndex::FDMXGDTFColorRenderingIndex

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFColorRenderingIndex.cpp, строка 10 · function

```
UE::DMX::GDTF::FDMXGDTFColorRenderingIndex::FDMXGDTFColorRenderingIndex(const TSharedRef<FDMXGDTFColorRenderingIndexGroup> & InColorRenderingIndexGroup)
```

AST · строки 10–12

```
11 Инициализирует — : OuterColorRenderingIndexGroup(InColorRenderingIndexGroup)
12 Пустое тело функции.
```

<a id="sym-870709"></a>

## UE::DMX::GDTF::FDMXGDTFColorRenderingIndex::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFColorRenderingIndex.cpp, строка 14 · function

```
void UE::DMX::GDTF::FDMXGDTFColorRenderingIndex::Initialize(const FXmlNode & XmlNode)
```

AST · строки 14–19

```
16 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("CES"), CES, this, &FDMXGDTFColorRenderingIndex::ParseCES) .GetAttribute(TEXT("ColorRenderingIndex"), ColorRenderingIndex)
```

<a id="sym-870710"></a>

## UE::DMX::GDTF::FDMXGDTFColorRenderingIndex::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFColorRenderingIndex.cpp, строка 21 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFColorRenderingIndex::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 21–28

```
23 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("CES"), CES) .SetAttribute(TEXT("ColorRenderingIndex"), ColorRenderingIndex);
27 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870711"></a>

## UE::DMX::GDTF::FDMXGDTFColorRenderingIndex::ParseCES

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFColorRenderingIndex.cpp, строка 30 · function

```
uint8 UE::DMX::GDTF::FDMXGDTFColorRenderingIndex::ParseCES(const FString & GDTFString) const
```

AST · строки 30–44

```
32 Объявляет — const FString CleanString = GDTFString.Replace(TEXT("CES"), TEXT(""));
34 Объявляет — uint8 Result;
35 Если (LexTryParseString(Result, *CleanString))
37   Возвращает Result
39 Иначе
42   Возвращает 1
```

<a id="sym-870712"></a>

## UE::DMX::GDTF::FDMXGDTFColorRenderingIndexGroup::FDMXGDTFColorRenderingIndexGroup

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFColorRenderingIndexGroup.cpp, строка 11 · function

```
UE::DMX::GDTF::FDMXGDTFColorRenderingIndexGroup::FDMXGDTFColorRenderingIndexGroup(const TSharedRef<FDMXGDTFPhysicalDescriptions> & InPhysicalDescriptions)
```

AST · строки 11–13

```
12 Инициализирует — : OuterPhysicalDescriptions(InPhysicalDescriptions)
13 Пустое тело функции.
```

<a id="sym-870713"></a>

## UE::DMX::GDTF::FDMXGDTFColorRenderingIndexGroup::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFColorRenderingIndexGroup.cpp, строка 15 · function

```
void UE::DMX::GDTF::FDMXGDTFColorRenderingIndexGroup::Initialize(const FXmlNode & XmlNode)
```

AST · строки 15–20

```
17 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("ColorTemperature"), ColorTemperature) .CreateChildren(TEXT("CRI"), CRIArray)
```

<a id="sym-870714"></a>

## UE::DMX::GDTF::FDMXGDTFColorRenderingIndexGroup::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFColorRenderingIndexGroup.cpp, строка 22 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFColorRenderingIndexGroup::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 22–29

```
24 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("ColorTemperature"), ColorTemperature) .AppendChildren(TEXT("CRI"), CRIArray);
28 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870715"></a>

## UE::DMX::GDTF::FDMXGDTFColorSpace::FDMXGDTFColorSpace

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFColorSpace.cpp, строка 10 · function

```
UE::DMX::GDTF::FDMXGDTFColorSpace::FDMXGDTFColorSpace(const TSharedRef<FDMXGDTFPhysicalDescriptions> & InPhysicalDescriptions)
```

AST · строки 10–12

```
11 Инициализирует — : OuterPhysicalDescriptions(InPhysicalDescriptions)
12 Пустое тело функции.
```

<a id="sym-870716"></a>

## UE::DMX::GDTF::FDMXGDTFColorSpace::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFColorSpace.cpp, строка 14 · function

```
void UE::DMX::GDTF::FDMXGDTFColorSpace::Initialize(const FXmlNode & XmlNode)
```

AST · строки 14–23

```
16 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Name"), Name) .GetAttribute(TEXT("Mode"), Mode) .GetAttribute(TEXT("Red"), Red) .GetAttribute(TEXT("Green"), Green) .GetAttribute(TEXT("Blue"), Blue) .GetAttribute(TEXT("WhitePoint"), WhitePoint)
```

<a id="sym-870717"></a>

## UE::DMX::GDTF::FDMXGDTFColorSpace::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFColorSpace.cpp, строка 25 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFColorSpace::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 25–39

```
27 Объявляет — const FName DefaultName = "Default";
28 Объявляет — const FDMXGDTFColorCIE1931xyY DefaultColor = { 0.f, 0.f, 0.f };
30 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Name"), Name, DefaultName) .SetAttribute(TEXT("Mode"), Mode) .SetAttribute(TEXT("Red"), Red, DefaultColor) .SetAttribute(TEXT("Green"), Green, DefaultColor) .SetAttribute(TEXT("Blue"), Blue, DefaultColor) .SetAttribute(TEXT("WhitePoint"), WhitePoint, DefaultColor);
38 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870718"></a>

## UE::DMX::GDTF::FDMXGDTFEmitter::FDMXGDTFEmitter

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFEmitter.cpp, строка 11 · function

```
UE::DMX::GDTF::FDMXGDTFEmitter::FDMXGDTFEmitter(const TSharedRef<FDMXGDTFPhysicalDescriptions> & InPhysicalDescriptions)
```

AST · строки 11–13

```
12 Инициализирует — : OuterPhysicalDescriptions(InPhysicalDescriptions)
13 Пустое тело функции.
```

<a id="sym-870719"></a>

## UE::DMX::GDTF::FDMXGDTFEmitter::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFEmitter.cpp, строка 15 · function

```
void UE::DMX::GDTF::FDMXGDTFEmitter::Initialize(const FXmlNode & XmlNode)
```

AST · строки 15–23

```
17 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Name"), Name) .GetAttribute(TEXT("Color"), Color) .GetAttribute(TEXT("DominantWaveLength"), DominantWaveLength) .GetAttribute(TEXT("DiodePart"), DiodePart) .CreateChildren(TEXT("Measurement"), Measurements)
```

<a id="sym-870720"></a>

## UE::DMX::GDTF::FDMXGDTFEmitter::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFEmitter.cpp, строка 25 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFEmitter::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 25–35

```
27 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Name"), Name) .SetAttribute(TEXT("Color"), Color) .SetAttribute(TEXT("DominantWaveLength"), DominantWaveLength) .SetAttribute(TEXT("DiodePart"), DiodePart) .AppendChildren(TEXT("Measurement"), Measurements);
34 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870721"></a>

## UE::DMX::GDTF::FDMXGDTFFilter::FDMXGDTFFilter

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFFilter.cpp, строка 11 · function

```
UE::DMX::GDTF::FDMXGDTFFilter::FDMXGDTFFilter(const TSharedRef<FDMXGDTFPhysicalDescriptions> & InPhysicalDescriptions)
```

AST · строки 11–13

```
12 Инициализирует — : OuterPhysicalDescriptions(InPhysicalDescriptions)
13 Пустое тело функции.
```

<a id="sym-870722"></a>

## UE::DMX::GDTF::FDMXGDTFFilter::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFFilter.cpp, строка 15 · function

```
void UE::DMX::GDTF::FDMXGDTFFilter::Initialize(const FXmlNode & XmlNode)
```

AST · строки 15–21

```
17 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Name"), Name) .GetAttribute(TEXT("Color"), Color) .CreateChildren(TEXT("Measurement"), Measurements)
```

<a id="sym-870723"></a>

## UE::DMX::GDTF::FDMXGDTFFilter::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFFilter.cpp, строка 23 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFFilter::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 23–31

```
25 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Name"), Name) .SetAttribute(TEXT("Color"), Color) .AppendChildren(TEXT("Measurement"), Measurements);
30 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870724"></a>

## UE::DMX::GDTF::FDMXGDTFGamut::FDMXGDTFGamut

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFGamut.cpp, строка 11 · function

```
UE::DMX::GDTF::FDMXGDTFGamut::FDMXGDTFGamut(const TSharedRef<FDMXGDTFPhysicalDescriptions> & InPhysicalDescriptions)
```

AST · строки 11–13

```
12 Инициализирует — : OuterPhysicalDescriptions(InPhysicalDescriptions)
13 Пустое тело функции.
```

<a id="sym-870725"></a>

## UE::DMX::GDTF::FDMXGDTFGamut::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFGamut.cpp, строка 15 · function

```
void UE::DMX::GDTF::FDMXGDTFGamut::Initialize(const FXmlNode & XmlNode)
```

AST · строки 15–20

```
17 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Name"), Name) .GetAttribute(TEXT("Points"), Points, this, &FDMXGDTFGamut::ParsePoints)
```

<a id="sym-870726"></a>

## UE::DMX::GDTF::FDMXGDTFGamut::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFGamut.cpp, строка 22 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFGamut::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 22–29

```
24 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Name"), Name) .SetAttribute(TEXT("Points"), Points);
28 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870727"></a>

## UE::DMX::GDTF::FDMXGDTFGamut::ParsePoints

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFGamut.cpp, строка 31 · function

```
TArray<FDMXGDTFColorCIE1931xyY> UE::DMX::GDTF::FDMXGDTFGamut::ParsePoints(const FString & GDTFString) const
```

AST · строки 31–69

```
33 Объявляет — const FString CleanString = GDTFString.Replace(TEXT("}"), TEXT(""));
35 Объявляет — TArray<FString> Strings;
36 Вызывает GDTFString.ParseIntoArray(Strings, TEXT("{"))
38 Объявляет — TArray<FDMXGDTFColorCIE1931xyY> Result;
39 Перебор — for (const FString& String : Strings)
41   Объявляет — TArray<FString> ComponentStrings;
42   Вызывает String.ParseIntoArray(ComponentStrings, TEXT(","))
44   Если (ComponentStrings.Num() != 3)
46     Вызывает Result.Reset()
48     Вызывает UE_LOGF(LogDMXGDTF, Warning, "Failed to parse gamut points for %ls. Failed to find three components for vector.", *Name.ToString())
49     Выходит из ближайшего цикла или switch — break;
52   Объявляет — FDMXGDTFColorCIE1931xyY Point;
53   Если (LexTryParseString(Point.X, *ComponentStrings[0]) && LexTryParseString(Point.Y, *ComponentStrings[1]) && LexTryParseString(Point.YY, *ComponentStrings[2]))
57     Вызывает Result.Add(Point)
59   Иначе
61     Вызывает Result.Reset()
63     Вызывает UE_LOGF(LogDMXGDTF, Warning, "Failed to parse gamut points for %ls. Failed to convert string to numeric value.", *Name.ToString())
64     Выходит из ближайшего цикла или switch — break;
68 Возвращает Result
```

<a id="sym-870728"></a>

## UE::DMX::GDTF::FDMXGDTFLegHeight::FDMXGDTFLegHeight

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFLegHeight.cpp, строка 10 · function

```
UE::DMX::GDTF::FDMXGDTFLegHeight::FDMXGDTFLegHeight(const TSharedRef<FDMXGDTFProperties> & InProperties)
```

AST · строки 10–12

```
11 Инициализирует — : OuterProperties(InProperties)
12 Пустое тело функции.
```

<a id="sym-870729"></a>

## UE::DMX::GDTF::FDMXGDTFLegHeight::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFLegHeight.cpp, строка 14 · function

```
void UE::DMX::GDTF::FDMXGDTFLegHeight::Initialize(const FXmlNode & XmlNode)
```

AST · строки 14–18

```
16 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Value"), Value)
```

<a id="sym-870730"></a>

## UE::DMX::GDTF::FDMXGDTFLegHeight::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFLegHeight.cpp, строка 20 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFLegHeight::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 20–26

```
22 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Value"), Value);
25 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870731"></a>

## UE::DMX::GDTF::FDMXGDTFMeasurementBase::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFMeasurement.cpp, строка 11 · function

```
void UE::DMX::GDTF::FDMXGDTFMeasurementBase::Initialize(const FXmlNode & XmlNode)
```

AST · строки 11–19

```
13 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Physical"), Physical) .GetAttribute(TEXT("LuminousIntensity"), LuminousIntensity) .GetAttribute(TEXT("Transmission"), Transmission) .GetAttribute(TEXT("InterpolationTo"), InterpolationTo) .CreateChildren(TEXT("MeasurementPoint"), MeasurementPointArray)
```

<a id="sym-870732"></a>

## UE::DMX::GDTF::FDMXGDTFMeasurementBase::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFMeasurement.cpp, строка 21 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFMeasurementBase::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 21–35

```
23 Объявляет — const float DefaultPhysical = 0.f;
24 Объявляет — const float DefaultLuminousIntensity = 0.f;
25 Объявляет — const float DefaultTransmission = 0.f;
27 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Physical"), Physical, DefaultPhysical) .SetAttribute(TEXT("LuminousIntensity"), LuminousIntensity, DefaultLuminousIntensity) .SetAttribute(TEXT("Transmission"), Transmission, DefaultTransmission) .SetAttribute(TEXT("InterpolationTo"), InterpolationTo) .AppendChildren(TEXT("MeasurementPoint"), MeasurementPointArray);
34 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870733"></a>

## UE::DMX::GDTF::FDMXGDTFEmitterMeasurement::FDMXGDTFEmitterMeasurement

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFMeasurement.cpp, строка 37 · function

```
UE::DMX::GDTF::FDMXGDTFEmitterMeasurement::FDMXGDTFEmitterMeasurement(const TSharedRef<FDMXGDTFEmitter> & InEmitter)
```

AST · строки 37–39

```
38 Инициализирует — : OuterEmitter(InEmitter)
39 Пустое тело функции.
```

<a id="sym-870734"></a>

## UE::DMX::GDTF::FDMXGDTFFilterMeasurement::FDMXGDTFFilterMeasurement

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFMeasurement.cpp, строка 41 · function

```
UE::DMX::GDTF::FDMXGDTFFilterMeasurement::FDMXGDTFFilterMeasurement(const TSharedRef<FDMXGDTFFilter> & InFilter)
```

AST · строки 41–43

```
42 Инициализирует — : OuterFilter(InFilter)
43 Пустое тело функции.
```

<a id="sym-870735"></a>

## UE::DMX::GDTF::FDMXGDTFMeasurementPoint::FDMXGDTFMeasurementPoint

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFMeasurementPoint.cpp, строка 10 · function

```
UE::DMX::GDTF::FDMXGDTFMeasurementPoint::FDMXGDTFMeasurementPoint(const TSharedRef<FDMXGDTFMeasurementBase> & InMeasurement)
```

AST · строки 10–12

```
11 Инициализирует — : OuterMeasurement(InMeasurement)
12 Пустое тело функции.
```

<a id="sym-870736"></a>

## UE::DMX::GDTF::FDMXGDTFMeasurementPoint::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFMeasurementPoint.cpp, строка 14 · function

```
void UE::DMX::GDTF::FDMXGDTFMeasurementPoint::Initialize(const FXmlNode & XmlNode)
```

AST · строки 14–19

```
16 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("WaveLength"), WaveLength) .GetAttribute(TEXT("Energy"), Energy)
```

<a id="sym-870737"></a>

## UE::DMX::GDTF::FDMXGDTFMeasurementPoint::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFMeasurementPoint.cpp, строка 21 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFMeasurementPoint::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 21–28

```
23 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("WaveLength"), WaveLength) .SetAttribute(TEXT("Energy"), Energy);
27 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870738"></a>

## UE::DMX::GDTF::FDMXGDTFOperatingTemperature::FDMXGDTFOperatingTemperature

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFOperatingTemperature.cpp, строка 10 · function

```
UE::DMX::GDTF::FDMXGDTFOperatingTemperature::FDMXGDTFOperatingTemperature(const TSharedRef<FDMXGDTFProperties> & InProperties)
```

AST · строки 10–12

```
11 Инициализирует — : OuterProperties(InProperties)
12 Пустое тело функции.
```

<a id="sym-870739"></a>

## UE::DMX::GDTF::FDMXGDTFOperatingTemperature::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFOperatingTemperature.cpp, строка 14 · function

```
void UE::DMX::GDTF::FDMXGDTFOperatingTemperature::Initialize(const FXmlNode & XmlNode)
```

AST · строки 14–19

```
16 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Low"), Low) .GetAttribute(TEXT("High"), High)
```

<a id="sym-870740"></a>

## UE::DMX::GDTF::FDMXGDTFOperatingTemperature::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFOperatingTemperature.cpp, строка 21 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFOperatingTemperature::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 21–28

```
23 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Low"), Low) .SetAttribute(TEXT("High"), High);
27 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870741"></a>

## UE::DMX::GDTF::FDMXGDTFPhysicalDescriptions::FDMXGDTFPhysicalDescriptions

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFPhysicalDescriptions.cpp, строка 17 · function

```
UE::DMX::GDTF::FDMXGDTFPhysicalDescriptions::FDMXGDTFPhysicalDescriptions(const TSharedRef<FDMXGDTFFixtureType> & InFixtureType)
```

AST · строки 17–19

```
18 Инициализирует — : OuterFixtureType(InFixtureType)
19 Пустое тело функции.
```

<a id="sym-870742"></a>

## UE::DMX::GDTF::FDMXGDTFPhysicalDescriptions::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFPhysicalDescriptions.cpp, строка 21 · function

```
void UE::DMX::GDTF::FDMXGDTFPhysicalDescriptions::Initialize(const FXmlNode & XmlNode)
```

AST · строки 21–32

```
23 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .CreateChildCollection(TEXT("Emitters"), TEXT("Emitter"), Emitters) .CreateChildCollection(TEXT("Filters"), TEXT("Filter"), Filters) .CreateOptionalChild(TEXT("ColorSpace"), ColorSpaces) .CreateChildCollection(TEXT("AdditionalColorSpaces"), TEXT("ColorSpace"), AdditionalColorSpaces) .CreateChildCollection(TEXT("Gamuts"), TEXT("Gamut"), Gamuts) .CreateChildCollection(TEXT("DMXProfiles"), TEXT("DMXProfile"), DMXProfiles) .CreateChildCollection(TEXT("CRIs"), TEXT("CRIGroup"), CRIs) .CreateOptionalChild(TEXT("Properties"), Properties)
```

<a id="sym-870743"></a>

## UE::DMX::GDTF::FDMXGDTFPhysicalDescriptions::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFPhysicalDescriptions.cpp, строка 34 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFPhysicalDescriptions::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 34–47

```
36 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .AppendChildCollection(TEXT("Emitters"), TEXT("Emitter"), Emitters) .AppendChildCollection(TEXT("Filters"), TEXT("Filter"), Filters) .AppendOptionalChild(TEXT("ColorSpace"), ColorSpaces) .AppendChildCollection(TEXT("AdditionalColorSpaces"), TEXT("AdditionalColorSpace"), AdditionalColorSpaces) .AppendChildCollection(TEXT("Gamuts"), TEXT("Gamut"), Gamuts) .AppendChildCollection(TEXT("DMXProfiles"), TEXT("DMXProfile"), DMXProfiles) .AppendChildCollection(TEXT("CRIs"), TEXT("CRIGroup"), CRIs) .AppendOptionalChild(TEXT("Properties"), Properties);
46 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870744"></a>

## UE::DMX::GDTF::FDMXGDTFDMXProfile::FDMXGDTFDMXProfile

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFProfile.cpp, строка 11 · function

```
UE::DMX::GDTF::FDMXGDTFDMXProfile::FDMXGDTFDMXProfile(const TSharedRef<FDMXGDTFPhysicalDescriptions> & InPhysicalDescriptions)
```

AST · строки 11–13

```
12 Инициализирует — : OuterPhysicalDescriptions(InPhysicalDescriptions)
13 Пустое тело функции.
```

<a id="sym-870745"></a>

## UE::DMX::GDTF::FDMXGDTFDMXProfile::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFProfile.cpp, строка 15 · function

```
void UE::DMX::GDTF::FDMXGDTFDMXProfile::Initialize(const FXmlNode & XmlNode)
```

AST · строки 15–20

```
17 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Name"), Name) .CreateChildren(TEXT("Point"), PointArray)
```

<a id="sym-870746"></a>

## UE::DMX::GDTF::FDMXGDTFDMXProfile::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFProfile.cpp, строка 22 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFDMXProfile::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 22–29

```
24 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Name"), Name) .AppendChildren(TEXT("Point"), PointArray);
28 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870747"></a>

## UE::DMX::GDTF::FDMXGDTFDMXProfilePoint::FDMXGDTFDMXProfilePoint

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFProfilePoint.cpp, строка 10 · function

```
UE::DMX::GDTF::FDMXGDTFDMXProfilePoint::FDMXGDTFDMXProfilePoint(const TSharedRef<FDMXGDTFDMXProfile> & InDMXProfile)
```

AST · строки 10–12

```
11 Инициализирует — : OuterDMXProfile(InDMXProfile)
12 Пустое тело функции.
```

<a id="sym-870748"></a>

## UE::DMX::GDTF::FDMXGDTFDMXProfilePoint::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFProfilePoint.cpp, строка 14 · function

```
void UE::DMX::GDTF::FDMXGDTFDMXProfilePoint::Initialize(const FXmlNode & XmlNode)
```

AST · строки 14–22

```
16 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("DMXPercentage"), DMXPercentage) .GetAttribute(TEXT("CFC0"), CFC0) .GetAttribute(TEXT("CFC1"), CFC1) .GetAttribute(TEXT("CFC2"), CFC2) .GetAttribute(TEXT("CFC3"), CFC3)
```

<a id="sym-870749"></a>

## UE::DMX::GDTF::FDMXGDTFDMXProfilePoint::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFProfilePoint.cpp, строка 24 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFDMXProfilePoint::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 24–34

```
26 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("DMXPercentage"), DMXPercentage) .SetAttribute(TEXT("CFC0"), CFC0) .SetAttribute(TEXT("CFC1"), CFC1) .SetAttribute(TEXT("CFC2"), CFC2) .SetAttribute(TEXT("CFC3"), CFC3);
33 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870750"></a>

## UE::DMX::GDTF::FDMXGDTFProperties::FDMXGDTFProperties

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFProperties.cpp, строка 13 · function

```
UE::DMX::GDTF::FDMXGDTFProperties::FDMXGDTFProperties(const TSharedRef<FDMXGDTFPhysicalDescriptions> & InPhysicalDescriptions)
```

AST · строки 13–15

```
14 Инициализирует — : OuterPhysicalDescriptions(InPhysicalDescriptions)
15 Пустое тело функции.
```

<a id="sym-870751"></a>

## UE::DMX::GDTF::FDMXGDTFProperties::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFProperties.cpp, строка 17 · function

```
void UE::DMX::GDTF::FDMXGDTFProperties::Initialize(const FXmlNode & XmlNode)
```

AST · строки 17–23

```
19 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .CreateOptionalChild(TEXT("OperatingTemperature"), OperatingTemperature) .CreateOptionalChild(TEXT("Weight"), Weight) .CreateOptionalChild(TEXT("LegHeight"), LegHeight)
```

<a id="sym-870752"></a>

## UE::DMX::GDTF::FDMXGDTFProperties::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFProperties.cpp, строка 25 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFProperties::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 25–33

```
27 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .AppendOptionalChild(TEXT("OperatingTemperature"), OperatingTemperature) .AppendOptionalChild(TEXT("Weight"), Weight) .AppendOptionalChild(TEXT("LegHeight"), LegHeight);
32 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870753"></a>

## UE::DMX::GDTF::FDMXGDTFWeight::FDMXGDTFWeight

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFWeight.cpp, строка 10 · function

```
UE::DMX::GDTF::FDMXGDTFWeight::FDMXGDTFWeight(const TSharedRef<FDMXGDTFProperties> & InProperties)
```

AST · строки 10–12

```
11 Инициализирует — : OuterProperties(InProperties)
12 Пустое тело функции.
```

<a id="sym-870754"></a>

## UE::DMX::GDTF::FDMXGDTFWeight::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFWeight.cpp, строка 14 · function

```
void UE::DMX::GDTF::FDMXGDTFWeight::Initialize(const FXmlNode & XmlNode)
```

AST · строки 14–18

```
16 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Value"), Value)
```

<a id="sym-870755"></a>

## UE::DMX::GDTF::FDMXGDTFWeight::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/PhysicalDescriptions/DMXGDTFWeight.cpp, строка 20 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFWeight::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 20–26

```
22 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Value"), Value);
25 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870756"></a>

## UE::DMX::GDTF::ArtNet::FDMXGDTFProtocolArtNet::FDMXGDTFProtocolArtNet

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Protocols/ArtNet/DMXGDTFProtocolArtNet.cpp, строка 11 · function

```
UE::DMX::GDTF::ArtNet::FDMXGDTFProtocolArtNet::FDMXGDTFProtocolArtNet(const TSharedRef<FDMXGDTFProtocols> & InProtocols)
```

AST · строки 11–13

```
12 Инициализирует — : OuterProtocols(InProtocols)
13 Пустое тело функции.
```

<a id="sym-870757"></a>

## UE::DMX::GDTF::ArtNet::FDMXGDTFProtocolArtNet::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Protocols/ArtNet/DMXGDTFProtocolArtNet.cpp, строка 15 · function

```
void UE::DMX::GDTF::ArtNet::FDMXGDTFProtocolArtNet::Initialize(const FXmlNode & XmlNode)
```

AST · строки 15–19

```
17 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .CreateChildren(TEXT("Map"), Maps)
```

<a id="sym-870758"></a>

## UE::DMX::GDTF::ArtNet::FDMXGDTFProtocolArtNet::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Protocols/ArtNet/DMXGDTFProtocolArtNet.cpp, строка 21 · function

```
FXmlNode * UE::DMX::GDTF::ArtNet::FDMXGDTFProtocolArtNet::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 21–27

```
23 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .AppendChildren(TEXT("Map"), Maps);
26 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870759"></a>

## UE::DMX::GDTF::FDMXGDTFProtocolDMXMapBase::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Protocols/DMXGDTFProtocolDMXMap.cpp, строка 10 · function

```
void UE::DMX::GDTF::FDMXGDTFProtocolDMXMapBase::Initialize(const FXmlNode & XmlNode)
```

AST · строки 10–15

```
12 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Key"), Key) .GetAttribute(TEXT("Value"), Value)
```

<a id="sym-870760"></a>

## UE::DMX::GDTF::FDMXGDTFProtocolDMXMapBase::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Protocols/DMXGDTFProtocolDMXMap.cpp, строка 17 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFProtocolDMXMapBase::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 17–24

```
19 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Key"), Key) .SetAttribute(TEXT("Value"), Value);
23 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870761"></a>

## UE::DMX::GDTF::ArtNet::FDMXGDTFProtocolArtNetDMXMap::FDMXGDTFProtocolArtNetDMXMap

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Protocols/DMXGDTFProtocolDMXMap.cpp, строка 28 · function

```
UE::DMX::GDTF::ArtNet::FDMXGDTFProtocolArtNetDMXMap::FDMXGDTFProtocolArtNetDMXMap(const TSharedRef<ArtNet::FDMXGDTFProtocolArtNet> & InProtocolArtNet)
```

AST · строки 28–30

```
29 Инициализирует — : OuterProtocolArtNet(InProtocolArtNet)
30 Пустое тело функции.
```

<a id="sym-870762"></a>

## UE::DMX::GDTF::SACN::FDMXGDTFProtocolSACNDMXMap::FDMXGDTFProtocolSACNDMXMap

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Protocols/DMXGDTFProtocolDMXMap.cpp, строка 35 · function

```
UE::DMX::GDTF::SACN::FDMXGDTFProtocolSACNDMXMap::FDMXGDTFProtocolSACNDMXMap(const TSharedRef<FDMXGDTFProtocolSACN> & InProtocolSACN)
```

AST · строки 35–37

```
36 Инициализирует — : OuterProtocolSACN(InProtocolSACN)
37 Пустое тело функции.
```

<a id="sym-870763"></a>

## UE::DMX::GDTF::FDMXGDTFProtocols::FDMXGDTFProtocols

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Protocols/DMXGDTFProtocols.cpp, строка 13 · function

```
UE::DMX::GDTF::FDMXGDTFProtocols::FDMXGDTFProtocols(const TSharedRef<FDMXGDTFFixtureType> & InFixtureType)
```

AST · строки 13–15

```
14 Инициализирует — : OuterFixtureType(InFixtureType)
15 Пустое тело функции.
```

<a id="sym-870764"></a>

## UE::DMX::GDTF::FDMXGDTFProtocols::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Protocols/DMXGDTFProtocols.cpp, строка 17 · function

```
void UE::DMX::GDTF::FDMXGDTFProtocols::Initialize(const FXmlNode & XmlNode)
```

AST · строки 17–25

```
19 Объявляет — using namespace RDM;
21 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .CreateOptionalChild(TEXT("FTRDM"), RDM) .CreateOptionalChild(TEXT("ArtNet"), ArtNet) .CreateOptionalChild(TEXT("sACN"), sACN)
```

<a id="sym-870765"></a>

## UE::DMX::GDTF::FDMXGDTFProtocols::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Protocols/DMXGDTFProtocols.cpp, строка 27 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFProtocols::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 27–35

```
29 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .AppendOptionalChild(TEXT("FTRDM"), RDM) .AppendOptionalChild(TEXT("ArtNet"), ArtNet) .AppendOptionalChild(TEXT("sACN"), sACN);
34 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870766"></a>

## UE::DMX::GDTF::RDM::FDMXGDTFDMXPersonality::FDMXGDTFDMXPersonality

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Protocols/RDM/DMXGDTFDMXPersonality.cpp, строка 12 · function

```
UE::DMX::GDTF::RDM::FDMXGDTFDMXPersonality::FDMXGDTFDMXPersonality(const TSharedRef<FDMXGDTFSoftwareVersionID> & InSoftwareVersionID)
```

AST · строки 12–14

```
13 Инициализирует — : OuterSoftwareVersionID(InSoftwareVersionID)
14 Пустое тело функции.
```

<a id="sym-870767"></a>

## UE::DMX::GDTF::RDM::FDMXGDTFDMXPersonality::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Protocols/RDM/DMXGDTFDMXPersonality.cpp, строка 16 · function

```
void UE::DMX::GDTF::RDM::FDMXGDTFDMXPersonality::Initialize(const FXmlNode & XmlNode)
```

AST · строки 16–21

```
18 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Value"), Value, &FParse::HexNumber) .GetAttribute(TEXT("DMXMode"), DMXMode)
```

<a id="sym-870768"></a>

## UE::DMX::GDTF::RDM::FDMXGDTFDMXPersonality::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Protocols/RDM/DMXGDTFDMXPersonality.cpp, строка 23 · function

```
FXmlNode * UE::DMX::GDTF::RDM::FDMXGDTFDMXPersonality::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 23–30

```
25 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Value"), Value) .SetAttribute(TEXT("DMXMode"), DMXMode);
29 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870769"></a>

## UE::DMX::GDTF::RDM::FDMXGDTFDMXPersonality::ResolveDMXMode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Protocols/RDM/DMXGDTFDMXPersonality.cpp, строка 32 · function

```
TSharedPtr<FDMXGDTFDMXMode> UE::DMX::GDTF::RDM::FDMXGDTFDMXPersonality::ResolveDMXMode() const
```

AST · строки 32–43

```
34 Если (TSharedPtr<FDMXGDTFFixtureType> FixtureType = GetFixtureType().Pin())
36   Если (const TSharedPtr<FDMXGDTFDMXMode>* DMXModePtr = Algo::FindBy(FixtureType->DMXModes, DMXMode, &FDMXGDTFDMXMode::Name))
38     Возвращает *DMXModePtr
42 Возвращает nullptr
```

<a id="sym-870770"></a>

## UE::DMX::GDTF::RDM::FDMXGDTFProtocolFTRDM::FDMXGDTFProtocolFTRDM

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Protocols/RDM/DMXGDTFProtocolFTRDM.cpp, строка 11 · function

```
UE::DMX::GDTF::RDM::FDMXGDTFProtocolFTRDM::FDMXGDTFProtocolFTRDM(const TSharedRef<FDMXGDTFProtocols> & InProtocols)
```

AST · строки 11–13

```
12 Инициализирует — : OuterProtocols(InProtocols)
13 Пустое тело функции.
```

<a id="sym-870771"></a>

## UE::DMX::GDTF::RDM::FDMXGDTFProtocolFTRDM::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Protocols/RDM/DMXGDTFProtocolFTRDM.cpp, строка 15 · function

```
void UE::DMX::GDTF::RDM::FDMXGDTFProtocolFTRDM::Initialize(const FXmlNode & XmlNode)
```

AST · строки 15–21

```
17 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("ManufacturerID"), ManufacturerID, &FParse::HexNumber) .GetAttribute(TEXT("DeviceModelID"), DeviceModelID, &FParse::HexNumber) .CreateChildren(TEXT("SoftwareVersionID"), SoftwareVersionIDArray)
```

<a id="sym-870772"></a>

## UE::DMX::GDTF::RDM::FDMXGDTFProtocolFTRDM::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Protocols/RDM/DMXGDTFProtocolFTRDM.cpp, строка 23 · function

```
FXmlNode * UE::DMX::GDTF::RDM::FDMXGDTFProtocolFTRDM::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 23–31

```
25 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("ManufacturerID"), ManufacturerID) .SetAttribute(TEXT("DeviceModelID"), DeviceModelID) .AppendChildren(TEXT("SoftwareVersionID"), SoftwareVersionIDArray);
30 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870773"></a>

## UE::DMX::GDTF::RDM::FDMXGDTFSoftwareVersionID::FDMXGDTFSoftwareVersionID

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Protocols/RDM/DMXGDTFSoftwareVersionID.cpp, строка 11 · function

```
UE::DMX::GDTF::RDM::FDMXGDTFSoftwareVersionID::FDMXGDTFSoftwareVersionID(const TSharedRef<FDMXGDTFProtocolFTRDM> & InProtocolRDM)
```

AST · строки 11–13

```
12 Инициализирует — : OuterProtocolRDM(InProtocolRDM)
13 Пустое тело функции.
```

<a id="sym-870774"></a>

## UE::DMX::GDTF::RDM::FDMXGDTFSoftwareVersionID::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Protocols/RDM/DMXGDTFSoftwareVersionID.cpp, строка 15 · function

```
void UE::DMX::GDTF::RDM::FDMXGDTFSoftwareVersionID::Initialize(const FXmlNode & XmlNode)
```

AST · строки 15–20

```
17 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Value"), Value, &FParse::HexNumber) .CreateChildren(TEXT("DMXPersonality"), DMXPersonalityArray)
```

<a id="sym-870775"></a>

## UE::DMX::GDTF::RDM::FDMXGDTFSoftwareVersionID::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Protocols/RDM/DMXGDTFSoftwareVersionID.cpp, строка 22 · function

```
FXmlNode * UE::DMX::GDTF::RDM::FDMXGDTFSoftwareVersionID::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 22–29

```
24 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Value"), Value) .AppendChildren(TEXT("DMXPersonality"), DMXPersonalityArray);
28 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870776"></a>

## UE::DMX::GDTF::SACN::FDMXGDTFProtocolSACN::FDMXGDTFProtocolSACN

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Protocols/sACN/DMXGDTFProtocolSACN.cpp, строка 11 · function

```
UE::DMX::GDTF::SACN::FDMXGDTFProtocolSACN::FDMXGDTFProtocolSACN(const TSharedRef<FDMXGDTFProtocols> & InProtocols)
```

AST · строки 11–13

```
12 Инициализирует — : OuterProtocols(InProtocols)
13 Пустое тело функции.
```

<a id="sym-870777"></a>

## UE::DMX::GDTF::SACN::FDMXGDTFProtocolSACN::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Protocols/sACN/DMXGDTFProtocolSACN.cpp, строка 15 · function

```
void UE::DMX::GDTF::SACN::FDMXGDTFProtocolSACN::Initialize(const FXmlNode & XmlNode)
```

AST · строки 15–19

```
17 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .CreateChildren(TEXT("Map"), Maps)
```

<a id="sym-870778"></a>

## UE::DMX::GDTF::SACN::FDMXGDTFProtocolSACN::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Protocols/sACN/DMXGDTFProtocolSACN.cpp, строка 21 · function

```
FXmlNode * UE::DMX::GDTF::SACN::FDMXGDTFProtocolSACN::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 21–27

```
23 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .AppendChildren(TEXT("Map"), Maps);
26 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870779"></a>

## UE::DMX::GDTF::FDMXGDTFRevision::FDMXGDTFRevision

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Revisions/DMXGDTFRevision.cpp, строка 10 · function

```
UE::DMX::GDTF::FDMXGDTFRevision::FDMXGDTFRevision(const TSharedRef<FDMXGDTFFixtureType> & InFixtureType)
```

AST · строки 10–12

```
11 Инициализирует — : OuterFixtureType(InFixtureType)
12 Пустое тело функции.
```

<a id="sym-870780"></a>

## UE::DMX::GDTF::FDMXGDTFRevision::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Revisions/DMXGDTFRevision.cpp, строка 14 · function

```
void UE::DMX::GDTF::FDMXGDTFRevision::Initialize(const FXmlNode & XmlNode)
```

AST · строки 14–21

```
16 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Text"), Text) .GetAttribute(TEXT("Date"), Date, this, &FDMXGDTFRevision::ParseDateTime) .GetAttribute(TEXT("UserID"), UserID) .GetAttribute(TEXT("ModifiedBy"), ModifiedBy)
```

<a id="sym-870781"></a>

## UE::DMX::GDTF::FDMXGDTFRevision::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Revisions/DMXGDTFRevision.cpp, строка 23 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFRevision::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 23–32

```
25 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Text"), Text) .SetAttribute(TEXT("Date"), Date) .SetAttribute(TEXT("UserID"), UserID) .SetAttribute(TEXT("ModifiedBy"), ModifiedBy);
31 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870782"></a>

## UE::DMX::GDTF::FDMXGDTFRevision::ParseDateTime

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Revisions/DMXGDTFRevision.cpp, строка 34 · function

```
FDateTime UE::DMX::GDTF::FDMXGDTFRevision::ParseDateTime(const FString & GDTFString) const
```

AST · строки 34–70

```
36 Объявляет — const FRegexPattern DateTimePattern(TEXT("(\\d{4})-(\\d{2})-(\\d{2})T(\\d{2}):(\\d{2}):(\\d{2})"));
37 Объявляет — FRegexMatcher Regex(DateTimePattern, *GDTFString);
38 Если (Regex.FindNext())
40   Объявляет — const FString YearString = Regex.GetCaptureGroup(1);
41   Объявляет — const FString MonthString = Regex.GetCaptureGroup(2);
42   Объявляет — const FString DayString = Regex.GetCaptureGroup(3);
43   Объявляет — const FString HourString = Regex.GetCaptureGroup(4);
44   Объявляет — const FString MinuteString = Regex.GetCaptureGroup(5);
45   Объявляет — const FString SecondString = Regex.GetCaptureGroup(6);
47   Если (!YearString.IsEmpty() || !MonthString.IsEmpty() || !DayString.IsEmpty() || !HourString.IsEmpty() || !MinuteString.IsEmpty() || !SecondString.IsEmpty())
49     Объявляет — int32 Year;
50     Объявляет — int32 Month;
51     Объявляет — int32 Day;
52     Объявляет — int32 Hour;
53     Объявляет — int32 Minute;
54     Объявляет — int32 Second;
55     Объявляет — constexpr int32 Millisecond = 0;
56     Если (LexTryParseString(Year, *YearString) && LexTryParseString(Month, *MonthString) && LexTryParseString(Day, *DayString) && LexTryParseString(Hour, *HourString) && LexTryParseString(Minute, *MinuteString) && LexTryParseString(Second, *SecondString) && FDateTime::Validate(Year, Month, Day, Hour, Minute, Second, Millisecond))
64       Возвращает FDateTime(Year, Month, Day, Hour, Minute, Second, Millisecond)
69 Возвращает FDateTime::MinValue()
```

<a id="sym-870783"></a>

## UE::DMX::GDTF::FDMXGDTFAnimationSystem::FDMXGDTFAnimationSystem

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Wheels/DMXGDTFAnimationSystem.cpp, строка 10 · function

```
UE::DMX::GDTF::FDMXGDTFAnimationSystem::FDMXGDTFAnimationSystem(const TSharedRef<FDMXGDTFWheelSlot> & InWheelSlot)
```

AST · строки 10–12

```
11 Инициализирует — : OuterWheelSlot(InWheelSlot)
12 Пустое тело функции.
```

<a id="sym-870784"></a>

## UE::DMX::GDTF::FDMXGDTFAnimationSystem::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Wheels/DMXGDTFAnimationSystem.cpp, строка 14 · function

```
void UE::DMX::GDTF::FDMXGDTFAnimationSystem::Initialize(const FXmlNode & XmlNode)
```

AST · строки 14–21

```
16 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("P1"), P1) .GetAttribute(TEXT("P2"), P2) .GetAttribute(TEXT("P3"), P3) .GetAttribute(TEXT("Radius"), Radius)
```

<a id="sym-870785"></a>

## UE::DMX::GDTF::FDMXGDTFAnimationSystem::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Wheels/DMXGDTFAnimationSystem.cpp, строка 23 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFAnimationSystem::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 23–32

```
25 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("P1"), P1) .SetAttribute(TEXT("P2"), P2) .SetAttribute(TEXT("P3"), P3) .SetAttribute(TEXT("Radius"), Radius);
31 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870786"></a>

## UE::DMX::GDTF::FDMXGDTFPrismFacet::FDMXGDTFPrismFacet

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Wheels/DMXGDTFPrismFacet.cpp, строка 10 · function

```
UE::DMX::GDTF::FDMXGDTFPrismFacet::FDMXGDTFPrismFacet(const TSharedRef<FDMXGDTFWheelSlot> & InWheelSlot)
```

AST · строки 10–12

```
11 Инициализирует — : OuterWheelSlot(InWheelSlot)
12 Пустое тело функции.
```

<a id="sym-870787"></a>

## UE::DMX::GDTF::FDMXGDTFPrismFacet::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Wheels/DMXGDTFPrismFacet.cpp, строка 14 · function

```
void UE::DMX::GDTF::FDMXGDTFPrismFacet::Initialize(const FXmlNode & XmlNode)
```

AST · строки 14–19

```
16 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Color"), Color) .GetAttribute(TEXT("Rotation"), Rotation)
```

<a id="sym-870788"></a>

## UE::DMX::GDTF::FDMXGDTFPrismFacet::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Wheels/DMXGDTFPrismFacet.cpp, строка 21 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFPrismFacet::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 21–28

```
23 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Color"), Color) .SetAttribute(TEXT("Rotation"), Rotation, EDMXGDTFMatrixType::Matrix3x3);
27 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870789"></a>

## UE::DMX::GDTF::FDMXGDTFWheel::FDMXGDTFWheel

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Wheels/DMXGDTFWheel.cpp, строка 11 · function

```
UE::DMX::GDTF::FDMXGDTFWheel::FDMXGDTFWheel(const TSharedRef<FDMXGDTFFixtureType> & InFixtureType)
```

AST · строки 11–13

```
12 Инициализирует — : OuterFixtureType(InFixtureType)
13 Пустое тело функции.
```

<a id="sym-870790"></a>

## UE::DMX::GDTF::FDMXGDTFWheel::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Wheels/DMXGDTFWheel.cpp, строка 15 · function

```
void UE::DMX::GDTF::FDMXGDTFWheel::Initialize(const FXmlNode & XmlNode)
```

AST · строки 15–20

```
17 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Name"), Name) .CreateChildren(TEXT("Slot"), WheelSlotArray)
```

<a id="sym-870791"></a>

## UE::DMX::GDTF::FDMXGDTFWheel::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Wheels/DMXGDTFWheel.cpp, строка 22 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFWheel::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 22–29

```
24 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Name"), Name) .AppendChildren(TEXT("Slot"), WheelSlotArray);
28 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870792"></a>

## UE::DMX::GDTF::FDMXGDTFWheelSlot::FDMXGDTFWheelSlot

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Wheels/DMXGDTFWheelSlot.cpp, строка 12 · function

```
UE::DMX::GDTF::FDMXGDTFWheelSlot::FDMXGDTFWheelSlot(const TSharedRef<FDMXGDTFWheel> & InWheel)
```

AST · строки 12–14

```
13 Инициализирует — : OuterWheel(InWheel)
14 Пустое тело функции.
```

<a id="sym-870793"></a>

## UE::DMX::GDTF::FDMXGDTFWheelSlot::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Wheels/DMXGDTFWheelSlot.cpp, строка 16 · function

```
void UE::DMX::GDTF::FDMXGDTFWheelSlot::Initialize(const FXmlNode & XmlNode)
```

AST · строки 16–24

```
18 Вызывает FDMXGDTFNodeInitializer(SharedThis(this), XmlNode) .GetAttribute(TEXT("Name"), Name) .GetAttribute(TEXT("Color"), Color) .GetAttribute(TEXT("MediaFileName"), MediaFileName) .CreateChildren(TEXT("Facet"), PrismFacetArray) .CreateOptionalChild(TEXT("AnimationSystem"), AnimationWheel)
```

<a id="sym-870794"></a>

## UE::DMX::GDTF::FDMXGDTFWheelSlot::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/GDTF/Wheels/DMXGDTFWheelSlot.cpp, строка 26 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFWheelSlot::CreateXmlNode(FXmlNode & Parent)
```

AST · строки 26–38

```
28 Объявляет — const FString DefaultMediaFileName = TEXT("");
30 Объявляет — const FDMXGDTFXmlNodeBuilder ChildBuilder = FDMXGDTFXmlNodeBuilder(Parent, *this) .SetAttribute(TEXT("Name"), Name) .SetAttribute(TEXT("Color"), Color) .SetAttribute(TEXT("MediaFileName"), MediaFileName, DefaultMediaFileName) .AppendChildren(TEXT("Facet"), PrismFacetArray) .AppendOptionalChild(TEXT("AnimationSystem"), AnimationWheel);
37 Возвращает ChildBuilder.GetIntermediateXmlNode()
```

<a id="sym-870795"></a>

## UE::DMX::GDTF::FDMXGDTFNodeInitializer::FDMXGDTFNodeInitializer

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFNodeInitializer.h, строка 32 · prototype

```
UE::DMX::GDTF::FDMXGDTFNodeInitializer::FDMXGDTFNodeInitializer()
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-870796"></a>

## UE::DMX::GDTF::FDMXGDTFNodeInitializer::FDMXGDTFNodeInitializer

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFNodeInitializer.h, строка 33 · function

```
UE::DMX::GDTF::FDMXGDTFNodeInitializer::FDMXGDTFNodeInitializer(TSharedRef<NodeType> InUserObject,const FXmlNode & InXmlNode)
```

AST · строки 33–38

```
34 Инициализирует — : UserObject(InUserObject) , XmlNode(InXmlNode)
37 Вызывает ensureMsgf(XmlNode.GetTag() == InUserObject->GetXmlTag(), TEXT("Tag mismatch when trying to initialize GDTF node initializer. Expected tag '%s' but got tag '%s'."), InUserObject->GetXmlTag(), *XmlNode.GetTag())
```

<a id="sym-870797"></a>

## UE::DMX::GDTF::FDMXGDTFNodeInitializer::GetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFNodeInitializer.h, строка 42 · function

```
const FDMXGDTFNodeInitializer & UE::DMX::GDTF::FDMXGDTFNodeInitializer::GetAttribute(const TCHAR * InAttribute,AttributeType & OutValue) const
```

Границы Ctags · строки 42–116

```
44 Объявляет — const FXmlAttribute* AttributePtr = Algo::FindBy(XmlNode.GetAttributes(), InAttribute, &FXmlAttribute::GetTag);
45 Если (!AttributePtr)
47   Возвращает *this
49 Объявляет — const FString StringValue = AttributePtr->GetValue();
51 Если (std::is_same_v<AttributeType, FString> || std::is_same_v<AttributeType, FName>)
53   Записывает в OutValue значение *StringValue
55 Иначе
55   Если (std::is_arithmetic_v<AttributeType>)
57     Объявляет — AttributeType ArithmeticValue;
58     Если (LexTryParseString(ArithmeticValue, *StringValue))
60       Записывает в OutValue значение ArithmeticValue
62     Иначе
62       Если (!StringValue.IsEmpty())
64         Вызывает UE_LOGF(LogDMXGDTF, Warning, "Failed to parse numerical value from XML attribute '%ls' in node '%ls'. String was '%ls'.", InAttribute, UserObject->GetXmlTag(), *StringValue)
67   Иначе
67     Если (std::is_enum_v<AttributeType> && std::is_invocable_v<decltype(&FDMXGDTFNodeInitializer::ParseUEnum<AttributeType>), FDMXGDTFNodeInitializer, const FString&, AttributeType&>)
69       Объявляет — AttributeType EnumValue;
70       Если (ParseUEnum<AttributeType>(StringValue, EnumValue))
72         Записывает в OutValue значение EnumValue
74       Иначе
76         Вызывает UE_LOGF(LogDMXGDTF, Warning, "Failed to parse enum value from XML attribute '%ls' in node '%ls'. String was '%ls'.", InAttribute, UserObject->GetXmlTag(), *StringValue)
79     Иначе
79       Если (std::is_same_v<AttributeType, FVector2D>)
81         Записывает в OutValue значение ParseVector2D(StringValue)
83       Иначе
83         Если (std::is_same_v<AttributeType, FVector>)
85           Записывает в OutValue значение ParseVector(StringValue)
87         Иначе
87           Если (std::is_same_v<AttributeType, FDMXGDTFColorCIE1931xyY>)
89             Записывает в OutValue значение ParseColorCIE(StringValue)
91           Иначе
91             Если (std::is_same_v<AttributeType, FTransform>)
93               Записывает в OutValue значение ParseTransform(StringValue)
95             Иначе
95               Если (std::is_same_v<AttributeType, FGuid>)
97                 Записывает в OutValue значение FGuid(StringValue)
99               Иначе
99                 Если (std::is_same_v<AttributeType, FDMXGDTFDMXAddress>)
101                   Записывает в OutValue значение ParseDMXAddress(StringValue)
103                 Иначе
103                   Если (std::is_same_v<AttributeType, FDMXGDTFDMXValue>)
105                     Записывает в OutValue значение FDMXGDTFDMXValue(*StringValue)
107                   Иначе
109                     Вызывает [] <bool SupportedType = false>() { static_assert(SupportedType, "Unsupported attribute type."); }()
115 Возвращает *this
```

<a id="sym-870798"></a>

## UE::DMX::GDTF::FDMXGDTFNodeInitializer::GetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFNodeInitializer.h, строка 120 · function

```
const FDMXGDTFNodeInitializer & UE::DMX::GDTF::FDMXGDTFNodeInitializer::GetAttribute(const TCHAR * InAttribute,AttributeType & OutValue,TransformType Transform,Args...args) const
```

Границы Ctags · строки 120–131

```
122 Объявляет — const FString StringValue = XmlNode.GetAttribute(InAttribute);
123 Если (StringValue.IsEmpty())
125   Возвращает *this
128 Записывает в OutValue значение (*Transform)(*StringValue, args...)
130 Возвращает *this
```

<a id="sym-870799"></a>

## UE::DMX::GDTF::FDMXGDTFNodeInitializer::GetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFNodeInitializer.h, строка 135 · function

```
const FDMXGDTFNodeInitializer & UE::DMX::GDTF::FDMXGDTFNodeInitializer::GetAttribute(const TCHAR * InAttribute,AttributeType & OutValue,const UserObject * Object,TransformType Transform,Args...args) const
```

Границы Ctags с фрагментами · строки 135–149

```
137 Операция — static_assert(std::is_member_function_pointer_v<TransformType>, "TransformType must be a member function pointer.");
138 Вызывает check(Object)
140 Объявляет — const FString StringValue = XmlNode.GetAttribute(InAttribute);
141 Если (StringValue.IsEmpty())
143   Возвращает *this
146 Записывает в OutValue значение (Object->*Transform)(*StringValue, args...)
148 Возвращает *this
```

<a id="sym-870800"></a>

## UE::DMX::GDTF::FDMXGDTFNodeInitializer::GetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFNodeInitializer.h, строка 153 · function

```
const FDMXGDTFNodeInitializer & UE::DMX::GDTF::FDMXGDTFNodeInitializer::GetAttribute(const TCHAR * InAttribute,AttributeType & OutValue,PredicateType Predicate) const
```

Границы Ctags · строки 153–161

```
155 Объявляет — const FString StringValue = XmlNode.GetAttribute(InAttribute);
156 Если (!StringValue.IsEmpty())
158   Записывает в OutValue значение Predicate(*StringValue)
160 Возвращает *this
```

<a id="sym-870801"></a>

## UE::DMX::GDTF::FDMXGDTFNodeInitializer::CreateChildCollection

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFNodeInitializer.h, строка 165 · function

```
const FDMXGDTFNodeInitializer & UE::DMX::GDTF::FDMXGDTFNodeInitializer::CreateChildCollection(const TCHAR * InCollectTag,const TCHAR * InChildTag,TArray<TSharedPtr<ChildType>> & OutChildren) const
```

Границы Ctags · строки 165–181

```
167 Если (const FXmlNode* CollectNode = XmlNode.FindChildNode(InCollectTag))
169   Вызывает Algo::TransformIf(CollectNode->GetChildrenNodes(), OutChildren, [InChildTag](const FXmlNode* ChildXmlNode) { return ChildXmlNode && ChildXmlNode->GetTag() == InChildTag; }, [this](const FXmlNode* ChildXmlNode) { return ConstructChild<ChildType>(ChildXmlNode); })
180 Возвращает *this
```

<a id="sym-870802"></a>

## UE::DMX::GDTF::FDMXGDTFNodeInitializer::CreateChildCollection::__anond79952aa0102

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFNodeInitializer.h, строка 171 · function

```
UE::DMX::GDTF::FDMXGDTFNodeInitializer::CreateChildCollection::__anond79952aa0102(const FXmlNode* ChildXmlNode)
```

Лямбда AST · строки 171–173

```
170 Захват лямбды — [InChildTag]
172 Возвращает ChildXmlNode && ChildXmlNode->GetTag() == InChildTag
```

<a id="sym-870803"></a>

## UE::DMX::GDTF::FDMXGDTFNodeInitializer::CreateChildCollection::__anond79952aa0202

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFNodeInitializer.h, строка 175 · function

```
UE::DMX::GDTF::FDMXGDTFNodeInitializer::CreateChildCollection::__anond79952aa0202(const FXmlNode* ChildXmlNode)
```

Лямбда AST · строки 175–177

```
174 Захват лямбды — [this]
176 Возвращает ConstructChild<ChildType>(ChildXmlNode)
```

<a id="sym-870804"></a>

## UE::DMX::GDTF::FDMXGDTFNodeInitializer::CreateChildren

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFNodeInitializer.h, строка 185 · function

```
const FDMXGDTFNodeInitializer & UE::DMX::GDTF::FDMXGDTFNodeInitializer::CreateChildren(const TCHAR * InChildTag,TArray<TSharedPtr<ChildType>> & OutChildren) const
```

Границы Ctags · строки 185–198

```
187 Вызывает Algo::TransformIf(XmlNode.GetChildrenNodes(), OutChildren, [InChildTag](const FXmlNode* ChildXmlNode) { return ChildXmlNode && ChildXmlNode->GetTag() == InChildTag; }, [this](const FXmlNode* ChildXmlNode) { return ConstructChild<ChildType>(ChildXmlNode); })
197 Возвращает *this
```

<a id="sym-870805"></a>

## UE::DMX::GDTF::FDMXGDTFNodeInitializer::CreateChildren::__anond79952aa0302

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFNodeInitializer.h, строка 189 · function

```
UE::DMX::GDTF::FDMXGDTFNodeInitializer::CreateChildren::__anond79952aa0302(const FXmlNode* ChildXmlNode)
```

Лямбда AST · строки 189–191

```
188 Захват лямбды — [InChildTag]
190 Возвращает ChildXmlNode && ChildXmlNode->GetTag() == InChildTag
```

<a id="sym-870806"></a>

## UE::DMX::GDTF::FDMXGDTFNodeInitializer::CreateChildren::__anond79952aa0402

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFNodeInitializer.h, строка 193 · function

```
UE::DMX::GDTF::FDMXGDTFNodeInitializer::CreateChildren::__anond79952aa0402(const FXmlNode* ChildXmlNode)
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [this]
194 Возвращает ConstructChild<ChildType>(ChildXmlNode)
```

<a id="sym-870807"></a>

## UE::DMX::GDTF::FDMXGDTFNodeInitializer::CreateOptionalChild

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFNodeInitializer.h, строка 205 · function

```
const FDMXGDTFNodeInitializer & UE::DMX::GDTF::FDMXGDTFNodeInitializer::CreateOptionalChild(const TCHAR * InChildTag,TSharedPtr<ChildType> & OutChild) const
```

Границы Ctags · строки 205–227

```
207 Записывает в OutChild значение nullptr
209 Объявляет — const FXmlNode* ChildXmlNode = XmlNode.FindChildNode(InChildTag);
210 Если (ChildXmlNode)
212   Записывает в OutChild значение ConstructChild<ChildType>(ChildXmlNode)
216 Объявляет — const int32 NumChildren = Algo::CountIf(XmlNode.GetChildrenNodes(), [InChildTag](const FXmlNode* ChildXmlNode) { return ChildXmlNode->GetTag() == InChildTag; });
221 Если (NumChildren > 1)
223   Вызывает UE_LOGF(LogDMXGDTF, Warning, "Trying to parse unique child node '%ls', but found %i child nodes with this tag '%ls'.", InChildTag, NumChildren, InChildTag)
226 Возвращает *this
```

<a id="sym-870808"></a>

## UE::DMX::GDTF::FDMXGDTFNodeInitializer::CreateOptionalChild::__anond79952aa0502

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFNodeInitializer.h, строка 218 · function

```
UE::DMX::GDTF::FDMXGDTFNodeInitializer::CreateOptionalChild::__anond79952aa0502(const FXmlNode* ChildXmlNode)
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — [InChildTag]
219 Возвращает ChildXmlNode->GetTag() == InChildTag
```

<a id="sym-870809"></a>

## UE::DMX::GDTF::FDMXGDTFNodeInitializer::CreateRequiredChild

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFNodeInitializer.h, строка 234 · function

```
const FDMXGDTFNodeInitializer & UE::DMX::GDTF::FDMXGDTFNodeInitializer::CreateRequiredChild(const TCHAR * InChildTag,TSharedPtr<ChildType> & OutChild) const
```

Границы Ctags · строки 234–248

```
237 Вызывает CreateOptionalChild(InChildTag, OutChild)
240 Если (!OutChild.IsValid())
242   Записывает в OutChild значение ConstructChild<ChildType>(nullptr)
244   Вызывает UE_LOGF(LogDMXGDTF, Warning, "Failed to parse non-optional child node '%ls' in '%ls'.", InChildTag, UserObject->GetXmlTag())
247 Возвращает *this
```

<a id="sym-870810"></a>

## UE::DMX::GDTF::FDMXGDTFNodeInitializer::ConstructChild

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFNodeInitializer.h, строка 253 · function

```
TSharedRef<ChildType> UE::DMX::GDTF::FDMXGDTFNodeInitializer::ConstructChild(const FXmlNode * InXmlNode) const
```

AST · строки 253–275

```
255 Объявляет — const TSharedRef<ChildType> NewNode = MakeShared<ChildType>(UserObject);
257 Если (std::is_same_v<NodeType, FDMXGDTFFixtureType>)
260   Записывает в NewNode->WeakFixtureType значение UserObject
262 Иначе
265   Записывает в NewNode->WeakFixtureType значение UserObject->GetFixtureType()
267 Вызывает checkf(NewNode->GetFixtureType().IsValid(), TEXT("Failed to construct node. The fixture type is not valid."))
269 Если (InXmlNode)
271   Вызывает NewNode->Initialize(*InXmlNode)
274 Возвращает NewNode
```

<a id="sym-870811"></a>

## UE::DMX::GDTF::FDMXGDTFNodeInitializer::ParseUEnum

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFNodeInitializer.h, строка 279 · function

```
bool UE::DMX::GDTF::FDMXGDTFNodeInitializer::ParseUEnum(const FString & GDTFString,EnumType & OutEnum) const
```

AST · строки 279–290

```
281 Объявляет — const UEnum* UEnumObject = StaticEnum<EnumType>();
282 Объявляет — int64 Index = UEnumObject->GetValueByName(*GDTFString);
283 Если (Index != INDEX_NONE)
285   Записывает в OutEnum значение static_cast<EnumType>(Index)
286   Возвращает true
289 Возвращает false
```

<a id="sym-870812"></a>

## UE::DMX::GDTF::FDMXGDTFNodeInitializer::ParseVector2D

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFNodeInitializer.h, строка 293 · function

```
FVector2D UE::DMX::GDTF::FDMXGDTFNodeInitializer::ParseVector2D(const FString & GDTFString) const
```

AST · строки 293–319

```
295 Если (GDTFString.IsEmpty())
297   Возвращает FVector2D::ZeroVector
300 Объявляет — TArray<FString> Substrings;
301 Вызывает GDTFString.ParseIntoArray(Substrings, TEXT(","))
303 Если (Substrings.Num() != 2)
305   Вызывает UE_LOGF(LogDMXGDTF, Warning, "Cannot parse GDTF vector 2D. Expected none or two components, but got %i.", Substrings.Num())
306   Возвращает FVector2D::ZeroVector
309 Объявляет — FVector2D Result;
310 Объявляет — bool bSuccess = LexTryParseString(Result.X, *Substrings[0]);
311 Обновляет bSuccess операцией |= с LexTryParseString(Result.Y, *Substrings[1])
312 Если (!bSuccess)
314   Вызывает UE_LOGF(LogDMXGDTF, Warning, "Cannot parse GDTF vector 2D. Failed to parse %ls.", *GDTFString)
315   Возвращает FVector2D::ZeroVector
318 Возвращает Result
```

<a id="sym-870813"></a>

## UE::DMX::GDTF::FDMXGDTFNodeInitializer::ParseVector

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFNodeInitializer.h, строка 322 · function

```
FVector UE::DMX::GDTF::FDMXGDTFNodeInitializer::ParseVector(const FString & GDTFString) const
```

AST · строки 322–351

```
324 Если (GDTFString.IsEmpty())
326   Возвращает FVector::ZeroVector
329 Объявляет — const FString VectorString = GDTFString.Replace(TEXT("{"), TEXT("")).Replace(TEXT("}"), TEXT(""));
331 Объявляет — TArray<FString> Substrings;
332 Вызывает VectorString.ParseIntoArray(Substrings, TEXT(","))
334 Если (Substrings.Num() != 3)
336   Вызывает UE_LOGF(LogDMXGDTF, Warning, "Cannot parse GDTF vector. Expected none or three components, but got %i.", Substrings.Num())
337   Возвращает FVector::ZeroVector
340 Объявляет — FVector Result;
341 Объявляет — bool bSuccess = LexTryParseString(Result.X, *Substrings[0]);
342 Обновляет bSuccess операцией |= с LexTryParseString(Result.Y, *Substrings[1])
343 Обновляет bSuccess операцией |= с LexTryParseString(Result.Z, *Substrings[2])
344 Если (!bSuccess)
346   Вызывает UE_LOGF(LogDMXGDTF, Warning, "Cannot parse GDTF vector 3D. Failed to parse %ls.", *GDTFString)
347   Возвращает FVector::ZeroVector
350 Возвращает Result
```

<a id="sym-870814"></a>

## UE::DMX::GDTF::FDMXGDTFNodeInitializer::ParseColorCIE

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFNodeInitializer.h, строка 354 · function

```
FDMXGDTFColorCIE1931xyY UE::DMX::GDTF::FDMXGDTFNodeInitializer::ParseColorCIE(const FString & GDTFString) const
```

AST · строки 354–381

```
356 Если (GDTFString.IsEmpty())
358   Возвращает FDMXGDTFColorCIE1931xyY()
361 Объявляет — TArray<FString> Substrings;
362 Вызывает GDTFString.ParseIntoArray(Substrings, TEXT(","))
364 Если (Substrings.Num() != 3)
366   Вызывает UE_LOGF(LogDMXGDTF, Warning, "Cannot parse GDTF color. Expected none or three components, but got %i.", Substrings.Num())
367   Возвращает FDMXGDTFColorCIE1931xyY()
370 Объявляет — FDMXGDTFColorCIE1931xyY Result;
371 Объявляет — bool bSuccess = LexTryParseString(Result.X, *Substrings[0]);
372 Обновляет bSuccess операцией |= с LexTryParseString(Result.Y, *Substrings[1])
373 Обновляет bSuccess операцией |= с LexTryParseString(Result.YY, *Substrings[2])
374 Если (!bSuccess)
376   Вызывает UE_LOGF(LogDMXGDTF, Warning, "Cannot parse GDTF color. Failed to parse %ls.", *GDTFString)
377   Возвращает FDMXGDTFColorCIE1931xyY()
380 Возвращает Result
```

<a id="sym-870815"></a>

## UE::DMX::GDTF::FDMXGDTFNodeInitializer::ParseTransform

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFNodeInitializer.h, строка 384 · function

```
FTransform UE::DMX::GDTF::FDMXGDTFNodeInitializer::ParseTransform(const FString & GDTFString) const
```

AST · строки 384–407

```
386 Объявляет — FMatrix GDTFMatrix;
387 Если (!ParseGDTFMatrix(GDTFString, GDTFMatrix))
389   Возвращает FTransform::Identity
393 Объявляет — const FMatrix ColumnMajorGDTFMatrix = GDTFMatrix.GetTransposed();
396 Объявляет — const FMatrix GDTFToUnrealMatrix = FMatrix( FPlane(1.0, 0.0, 0.0, 0.0), FPlane(0.0, 0.0, 1.0, 0.0), FPlane(0.0, 1.0, 0.0, 0.0), FPlane(0.0, 0.0, 0.0, 1.0) );
403 Объявляет — const FMatrix UnrealMatrix = GDTFToUnrealMatrix * ColumnMajorGDTFMatrix * GDTFToUnrealMatrix;
404 Объявляет — const FTransform Transform = FTransform(UnrealMatrix);
406 Возвращает Transform
```

<a id="sym-870816"></a>

## UE::DMX::GDTF::FDMXGDTFNodeInitializer::ParseDMXAddress

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFNodeInitializer.h, строка 410 · function

```
FDMXGDTFDMXAddress UE::DMX::GDTF::FDMXGDTFNodeInitializer::ParseDMXAddress(const FString & GDTFString) const
```

AST · строки 410–447

```
412 Если (GDTFString.IsEmpty())
414   Возвращает FDMXGDTFDMXAddress()
417 Объявляет — const FString CleanString = GDTFString.Replace(TEXT("{"), TEXT("")).Replace(TEXT("}"), TEXT(""));
420 Объявляет — uint64 AbsoluteAddress;
421 Если (LexTryParseString(AbsoluteAddress, *CleanString))
423   Возвращает FDMXGDTFDMXAddress(AbsoluteAddress)
427 Объявляет — TArray<FString> Substrings;
428 Вызывает CleanString.ParseIntoArray(Substrings, TEXT("."))
430 Если (Substrings.Num() == 2)
432   Объявляет — int32 Universe;
433   Объявляет — int32 Channel;
434   Если (LexTryParseString(Universe, *Substrings[0]) && LexTryParseString(Channel, *Substrings[1]))
437     Объявляет — constexpr uint16 UniverseSize = 512;
439     Объявляет — FDMXGDTFDMXAddress Result;
440     Записывает в Result.AbsoluteAddress значение Universe * UniverseSize + Channel - 1
441     Возвращает Result
445 Вызывает UE_LOGF(LogDMXGDTF, Warning, "Failed to parse DMX Address. '%ls' is not a valid GDTF string", *GDTFString)
446 Возвращает FDMXGDTFDMXAddress()
```

<a id="sym-870817"></a>

## UE::DMX::GDTF::FDMXGDTFNodeInitializer::ParseGDTFMatrix

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFNodeInitializer.h, строка 450 · function

```
bool UE::DMX::GDTF::FDMXGDTFNodeInitializer::ParseGDTFMatrix(const FString & InGDTFString,FMatrix & OutMatrix) const
```

AST · строки 450–503

```
452 Если (InGDTFString.IsEmpty())
454   Возвращает false
458 Объявляет — TArray<FString> RowStrings;
460 Объявляет — const FRegexPattern CurlyBracketRegex(TEXT("\\{([^}]+)\\}"), ERegexPatternFlags::CaseInsensitive);
461 Объявляет — FRegexMatcher CurlyBracketMatcher(CurlyBracketRegex, InGDTFString);
462 Цикл с условием — while (CurlyBracketMatcher.FindNext())
464   Вызывает RowStrings.Add(CurlyBracketMatcher.GetCaptureGroup(1))
468 Объявляет — auto GetComponentsFromStringLambda([](const FString& String) { TArray<FString> Substrings; String.ParseIntoArray(Substrings, TEXT(",")); TArray<float> Result; Result.AddZeroed(Substrings.Num()); for (int32 StringIndex = 0; StringIndex < Substrings.Num(); StringIndex++) { LexTryParseString(Result[StringIndex], *Substrings[StringIndex]); } return Result; });
481 Объявляет — const TArray<float> U = GetComponentsFromStringLambda(RowStrings[0]);
482 Объявляет — const TArray<float> V = GetComponentsFromStringLambda(RowStrings[1]);
483 Объявляет — const TArray<float> W = GetComponentsFromStringLambda(RowStrings[2]);
484 Объявляет — const TArray<float> O = RowStrings.IsValidIndex(3) ? GetComponentsFromStringLambda(RowStrings[3]) : TArray<float>({ 0.f, 0.f, 0.f });
487 Объявляет — const uint32 NumRows = RowStrings.Num();
488 Объявляет — const bool bValid = (U.Num() == NumRows && V.Num() == NumRows && W.Num() == NumRows && O.Num() == NumRows);
489 Если (!bValid)
491   Вызывает UE_LOGF(LogDMXGDTF, Warning, "Cannot parse 3x3 or 4x4 matrix from GDTF string '%ls'.", *InGDTFString)
492   Возвращает false
495 Записывает в OutMatrix значение FMatrix( FPlane(U[0], U[1], U[2], U.IsValidIndex(3) ? U[3] : 0.f), FPlane(V[0], V[1], V[2], V.IsValidIndex(3) ? V[3] : 0.f), FPlane(W[0], W[1], W[2], W.IsValidIndex(3) ? W[3] : 0.f), FPlane(O[0], O[1], O[2], O.IsValidIndex(3) ? O[3] : 1.f) )
502 Возвращает true
```

<a id="sym-870818"></a>

## UE::DMX::GDTF::FDMXGDTFNodeInitializer::ParseGDTFMatrix::__anond79952aa0602

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFNodeInitializer.h, строка 469 · function

```
UE::DMX::GDTF::FDMXGDTFNodeInitializer::ParseGDTFMatrix::__anond79952aa0602(const FString& String)
```

Лямбда AST · строки 469–480

```
468 Захват лямбды — []
470 Объявляет — TArray<FString> Substrings;
471 Вызывает String.ParseIntoArray(Substrings, TEXT(","))
473 Объявляет — TArray<float> Result;
474 Вызывает Result.AddZeroed(Substrings.Num())
475 Цикл — for (int32 StringIndex = 0; StringIndex < Substrings.Num(); StringIndex++)
477   Вызывает LexTryParseString(Result[StringIndex], *Substrings[StringIndex])
479 Возвращает Result
```

<a id="sym-870819"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::FDMXGDTFXmlNodeBuilder

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.cpp, строка 10 · function

```
UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::FDMXGDTFXmlNodeBuilder(FXmlNode & InOutParent,const FDMXGDTFNode & InGDTFNode,FXmlNode * AppendToNode)
```

AST · строки 10–23

```
11 Инициализирует — : Parent(InOutParent)
13 Если (AppendToNode)
15   Записывает в NewXmlNode значение AppendToNode
16   Записывает в Attributes значение AppendToNode->GetAttributes()
18 Иначе
20   Вызывает Parent.AppendChildNode(InGDTFNode.GetXmlTag())
21   Записывает в NewXmlNode значение Parent.GetChildrenNodes().Last()
```

<a id="sym-870820"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::~FDMXGDTFXmlNodeBuilder

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.cpp, строка 25 · function

```
UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::~FDMXGDTFXmlNodeBuilder()
```

AST · строки 25–31

```
27 Вызывает check(NewXmlNode)
29 Вызывает Algo::SortBy(Attributes, &FXmlAttribute::GetTag)
30 Вызывает NewXmlNode->SetAttributes(Attributes)
```

<a id="sym-870821"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.cpp, строка 39 · function

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const TCHAR * CharArray,const TOptional<FString> OptionalDefault)
```

Границы Ctags · строки 39–45

```
41 Вызывает SKIP_IF_OPTIONAL_AND_DEFAULT(CharArray)
43 Вызывает Attributes.Add(FXmlAttribute(AttributeName, CharArray))
44 Возвращает *this
```

<a id="sym-870822"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.cpp, строка 47 · function

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const FString & String,const TOptional<FString> OptionalDefault)
```

Границы Ctags · строки 47–53

```
49 Вызывает SKIP_IF_OPTIONAL_AND_DEFAULT(String)
51 Вызывает Attributes.Add(FXmlAttribute(AttributeName, String))
52 Возвращает *this
```

<a id="sym-870823"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.cpp, строка 55 · function

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const FName & Name,const TOptional<FName> OptionalDefault)
```

Границы Ctags · строки 55–63

```
57 Вызывает SKIP_IF_OPTIONAL_AND_DEFAULT(Name)
59 Объявляет — const FString NameAsString = Name.IsNone() ? TEXT("") : Name.ToString();
61 Вызывает Attributes.Add(FXmlAttribute(AttributeName, NameAsString))
62 Возвращает *this
```

<a id="sym-870824"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.cpp, строка 65 · function

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const int32 Integer,const TOptional<int32> OptionalDefault)
```

Границы Ctags · строки 65–71

```
67 Вызывает SKIP_IF_OPTIONAL_AND_DEFAULT(Integer)
69 Вызывает Attributes.Add(FXmlAttribute(AttributeName, *FString::Printf(TEXT("%i"), Integer)))
70 Возвращает *this
```

<a id="sym-870825"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.cpp, строка 73 · function

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const uint32 UnsignedInteger,const TOptional<uint32> OptionalDefault)
```

Границы Ctags · строки 73–79

```
75 Вызывает SKIP_IF_OPTIONAL_AND_DEFAULT(UnsignedInteger)
77 Вызывает Attributes.Add(FXmlAttribute(AttributeName, *FString::Printf(TEXT("%u"), UnsignedInteger)))
78 Возвращает *this
```

<a id="sym-870826"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.cpp, строка 81 · function

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const float Float,const TOptional<float> OptionalDefault)
```

Границы Ctags · строки 81–91

```
83 Если (OptionalDefault.IsSet() && FMath::IsNearlyEqual(Float, OptionalDefault.GetValue(), FLT_EPSILON))
85   Возвращает *this
88 Объявляет — constexpr int32 SignificantDigits = 6;
89 Вызывает Attributes.Add(FXmlAttribute(AttributeName, FString::SanitizeFloat(Float, SignificantDigits)))
90 Возвращает *this
```

<a id="sym-870827"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.cpp, строка 93 · function

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const FGuid & Guid,const TOptional<FGuid> OptionalDefault)
```

Границы Ctags · строки 93–107

```
95 Вызывает SKIP_IF_OPTIONAL_AND_DEFAULT(Guid)
97 Если (Guid.IsValid())
99   Вызывает Attributes.Add(FXmlAttribute(AttributeName, Guid.ToString(EGuidFormats::DigitsWithHyphens)))
101 Иначе
103   Вызывает Attributes.Add(FXmlAttribute(AttributeName, TEXT("")))
106 Возвращает *this
```

<a id="sym-870828"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.cpp, строка 109 · function

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const FVector2D & Vector2,const TOptional<FVector2D> OptionalDefault)
```

Границы Ctags · строки 109–122

```
111 Если (OptionalDefault.IsSet() && Vector2.Equals(OptionalDefault.GetValue(), FLT_EPSILON))
113   Возвращает *this
116 Объявляет — constexpr int32 SignificantDigits = 6;
117 Объявляет — const FString X = FString::SanitizeFloat(Vector2.X, SignificantDigits);
118 Объявляет — const FString Y = FString::SanitizeFloat(Vector2.Y, SignificantDigits);
120 Вызывает Attributes.Add(FXmlAttribute(AttributeName, FString::Printf(TEXT("{%s,%s}"), *X, *Y)))
121 Возвращает *this
```

<a id="sym-870829"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.cpp, строка 124 · function

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const FVector & Vector3,const TOptional<FVector> OptionalDefault)
```

Границы Ctags · строки 124–138

```
126 Если (OptionalDefault.IsSet() && Vector3.Equals(OptionalDefault.GetValue(), FLT_EPSILON))
128   Возвращает *this
131 Объявляет — constexpr int32 SignificantDigits = 6;
132 Объявляет — const FString X = FString::SanitizeFloat(Vector3.X, SignificantDigits);
133 Объявляет — const FString Y = FString::SanitizeFloat(Vector3.Y, SignificantDigits);
134 Объявляет — const FString Z = FString::SanitizeFloat(Vector3.Z, SignificantDigits);
136 Вызывает Attributes.Add(FXmlAttribute(AttributeName, FString::Printf(TEXT("{%s,%s,%s}"), *X, *Y, *Z)))
137 Возвращает *this
```

<a id="sym-870830"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.cpp, строка 140 · function

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const FDMXGDTFDMXValue & DMXValue,const TOptional<FDMXGDTFDMXValue> OptionalDefault)
```

Границы Ctags · строки 140–149

```
142 Если (OptionalDefault.IsSet() && DMXValue == OptionalDefault.GetValue())
144   Возвращает *this
147 Вызывает Attributes.Add(FXmlAttribute(AttributeName, DMXValue.AsString()))
148 Возвращает *this
```

<a id="sym-870831"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.cpp, строка 151 · function

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const FDMXGDTFDMXAddress & GDTFAddress,const TOptional<FDMXGDTFDMXAddress> OptionalDefault)
```

Границы Ctags · строки 151–174

```
153 Если (OptionalDefault.IsSet() && GDTFAddress.AbsoluteAddress == OptionalDefault.GetValue().AbsoluteAddress)
155   Возвращает *this
159 Объявляет — constexpr uint16 UniverseSize = 512;
160 Объявляет — const uint64 AbsoluteAddress = GDTFAddress.GetUniverse() * UniverseSize + GDTFAddress.GetChannel();
161 Если (AbsoluteAddress <= std::numeric_limits<uint32>::max())
163   Вызывает Attributes.Add(FXmlAttribute(AttributeName, FString::Printf(TEXT("%lli"), AbsoluteAddress)))
165 Иначе
167   Объявляет — const FString Universe = FString::FromInt(GDTFAddress.GetUniverse());
168   Объявляет — const FString Channel = FString::FromInt(GDTFAddress.GetChannel());
170   Вызывает Attributes.Add(FXmlAttribute(AttributeName, FString::Printf(TEXT("{%s.%s}"), *Universe, *Channel)))
173 Возвращает *this
```

<a id="sym-870832"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.cpp, строка 176 · function

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const FDateTime & DateTime,const TOptional<FDateTime> OptionalDefault)
```

Границы Ctags · строки 176–190

```
178 Вызывает SKIP_IF_OPTIONAL_AND_DEFAULT(DateTime)
180 Если (FDateTime::Validate(DateTime.GetYear(), DateTime.GetMonth(), DateTime.GetDay(), DateTime.GetHour(), DateTime.GetMinute(), DateTime.GetSecond(), DateTime.GetMillisecond()))
182   Вызывает Attributes.Add(FXmlAttribute(AttributeName, DateTime.ToIso8601()))
184 Иначе
186   Вызывает UE_LOGF(LogDMXGDTF, Warning, "Failed to write DateTime to GDTF description. Current values do not form a valid DateTime")
189 Возвращает *this
```

<a id="sym-870833"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.cpp, строка 192 · function

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const FTransform & Transform,EDMXGDTFMatrixType MatrixType,const TOptional<FTransform> OptionalDefault)
```

Границы Ctags · строки 192–240

```
194 Если (OptionalDefault.IsSet() && OptionalDefault.GetValue().Equals(Transform, FLT_EPSILON))
196   Возвращает *this
199 Объявляет — FMatrix UnrealMatrix = Transform.ToMatrixWithScale();
200 Объявляет — const FMatrix TransposedUnrealMatrix = UnrealMatrix.GetTransposed();
203 Объявляет — const FMatrix GDTFToUnrealMatrix = FMatrix( FPlane(1.0, 0.0, 0.0, 0.0), FPlane(0.0, 0.0, 1.0, 0.0), FPlane(0.0, 1.0, 0.0, 0.0), FPlane(0.0, 0.0, 0.0, 1.0) );
210 Объявляет — FMatrix GDTFMatrix = GDTFToUnrealMatrix * TransposedUnrealMatrix * GDTFToUnrealMatrix;
212 Объявляет — auto Sanetize = [GDTFMatrix](uint8 x, uint8 y) { constexpr int32 SignificantDigits = 6; return FString::SanitizeFloat(GDTFMatrix.M[x][y], SignificantDigits); };
218 Объявляет — FString Attribute;
219 Если (MatrixType == EDMXGDTFMatrixType::Matrix3x3)
222   Обновляет Attribute операцией += с FString::Printf(TEXT("{%s,%s,%s}"), *Sanetize(0, 0), *Sanetize(0, 1), *Sanetize(0, 2))
223   Обновляет Attribute операцией += с FString::Printf(TEXT("{%s,%s,%s}"), *Sanetize(1, 0), *Sanetize(1, 1), *Sanetize(1, 2))
224   Обновляет Attribute операцией += с FString::Printf(TEXT("{%s,%s,%s}"), *Sanetize(2, 0), *Sanetize(2, 1), *Sanetize(2, 2))
226 Иначе
226   Если (MatrixType == EDMXGDTFMatrixType::Matrix4x4)
228     Обновляет Attribute операцией += с FString::Printf(TEXT("{%s,%s,%s,%s}"), *Sanetize(0, 0), *Sanetize(0, 1), *Sanetize(0, 2), *Sanetize(0, 3))
229     Обновляет Attribute операцией += с FString::Printf(TEXT("{%s,%s,%s,%s}"), *Sanetize(1, 0), *Sanetize(1, 1), *Sanetize(1, 2), *Sanetize(1, 3))
230     Обновляет Attribute операцией += с FString::Printf(TEXT("{%s,%s,%s,%s}"), *Sanetize(2, 0), *Sanetize(2, 1), *Sanetize(2, 2), *Sanetize(2, 3))
231     Обновляет Attribute операцией += с FString::Printf(TEXT("{%s,%s,%s,%s}"), *Sanetize(3, 0), *Sanetize(3, 1), *Sanetize(3, 2), *Sanetize(3, 3))
233   Иначе
235     Вызывает checkf(0, TEXT("Unhandled enum value"))
238 Вызывает Attributes.Add(FXmlAttribute(AttributeName, Attribute))
239 Возвращает *this
```

<a id="sym-870834"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute::__anonad5e86d90102

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.cpp, строка 213 · function

```
UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute::__anonad5e86d90102(uint8 x, uint8 y)
```

Лямбда AST · строки 213–216

```
212 Захват лямбды — [GDTFMatrix]
214 Объявляет — constexpr int32 SignificantDigits = 6;
215 Возвращает FString::SanitizeFloat(GDTFMatrix.M[x][y], SignificantDigits)
```

<a id="sym-870835"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.cpp, строка 242 · function

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const FDMXGDTFColorCIE1931xyY & ColorCIE,const TOptional<FDMXGDTFColorCIE1931xyY> OptionalDefault)
```

Границы Ctags · строки 242–248

```
244 Вызывает SKIP_IF_OPTIONAL_AND_DEFAULT(ColorCIE)
246 Вызывает Attributes.Add(FXmlAttribute(AttributeName, ColorCIE.ToString()))
247 Возвращает *this
```

<a id="sym-870836"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.cpp, строка 250 · function

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const TArray<FDMXGDTFColorCIE1931xyY> & ColorArray)
```

Границы Ctags · строки 250–270

```
252 Если (ColorArray.IsEmpty())
254   Возвращает *this
257 Объявляет — FString ColorString;
258 Перебор — for (const FDMXGDTFColorCIE1931xyY& Color : ColorArray)
260   Объявляет — constexpr int32 SignificantDigits = 6;
261   Объявляет — const FString XString = FString::SanitizeFloat(Color.X, SignificantDigits);
262   Объявляет — const FString YString = FString::SanitizeFloat(Color.Y, SignificantDigits);
263   Объявляет — const FString LuminanceString = FString::SanitizeFloat(Color.YY, SignificantDigits);
265   Обновляет ColorString операцией += с FString::Printf(TEXT("{%s,%s,%s}"), *XString, *YString, *LuminanceString)
267 Вызывает Attributes.Add(FXmlAttribute(AttributeName, ColorString))
269 Возвращает *this
```

<a id="sym-870837"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::GetIntermediateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.cpp, строка 272 · function

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::GetIntermediateXmlNode() const
```

AST · строки 272–277

```
274 Вызывает check(NewXmlNode)
276 Возвращает NewXmlNode
```

<a id="sym-870838"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::FDMXGDTFXmlNodeBuilder

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.h, строка 37 · prototype

```
UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::FDMXGDTFXmlNodeBuilder(FXmlNode & InOutParent,const FDMXGDTFNode & InGDTFNode,FXmlNode * AppendToNode=nullptr)
```

[Разбор связанной реализации](symbols-0871.md#sym-870819)

Комментарий исходника

```
Builds a GDTF XML node from an Unreal DMXGDTF node. 

@param InOutParent		The parent XML node the new node is built in
@param InGDTFNode		The DMX GDTF node that from which the XML node is created
@param AppendToNode		(optional) If not nullptr, appends to an existing XML node
```

<a id="sym-870839"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::~FDMXGDTFXmlNodeBuilder

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.h, строка 38 · prototype

```
UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::~FDMXGDTFXmlNodeBuilder()
```

[Разбор связанной реализации](symbols-0871.md#sym-870820)

<a id="sym-870840"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.h, строка 41 · prototype

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const TCHAR * CharArray,const TOptional<FString> OptionalDefault=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-0871.md#sym-870821)

Комментарий исходника

```
Converts a char array to an attribute. If a default value is provided, only sets the attribute if the char array differs from the default value
```

<a id="sym-870841"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.h, строка 44 · prototype

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const FString & String,const TOptional<FString> OptionalDefault=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-0871.md#sym-870822)

Комментарий исходника

```
Converts a string to an attribute. If a default value is provided, only sets the attribute if the string differs from the default value
```

<a id="sym-870842"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.h, строка 47 · prototype

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const FName & Name,const TOptional<FName> OptionalDefault=TOptional<FName> ())
```

[Разбор связанной реализации](symbols-0871.md#sym-870823)

Комментарий исходника

```
Converts a name to an attribute. If a default value is provided, only sets the attribute if the name differs from the default value
```

<a id="sym-870843"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.h, строка 50 · prototype

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const int32 Integer,const TOptional<int32> OptionalDefault=TOptional<int32> ())
```

[Разбор связанной реализации](symbols-0871.md#sym-870824)

Комментарий исходника

```
Converts an integer to an attribute. If a default value is provided, only sets the attribute if the integer differs from the default value
```

<a id="sym-870844"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.h, строка 53 · prototype

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const uint32 UnsignedInteger,const TOptional<uint32> OptionalDefault=TOptional<uint32> ())
```

[Разбор связанной реализации](symbols-0871.md#sym-870825)

Комментарий исходника

```
Converts an unsigned integer to an attribute. If a default value is provided, only sets the attribute if the unsigned integer differs from the default value
```

<a id="sym-870845"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.h, строка 56 · prototype

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const float Float,const TOptional<float> OptionalDefault=TOptional<float> ())
```

[Разбор связанной реализации](symbols-0871.md#sym-870826)

Комментарий исходника

```
Converts a float to an attribute. If a default value is provided, only sets the attribute if the float differs from the default value
```

<a id="sym-870846"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.h, строка 59 · prototype

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const FGuid & Guid,const TOptional<FGuid> OptionalDefault=TOptional<FGuid> ())
```

[Разбор связанной реализации](symbols-0871.md#sym-870827)

Комментарий исходника

```
Converts a guid to an attribute. If a default value is provided, only sets the attribute if the guid differs from the default value
```

<a id="sym-870847"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.h, строка 62 · prototype

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const FVector2D & Vector2,const TOptional<FVector2D> OptionalDefault=TOptional<FVector2D> ())
```

[Разбор связанной реализации](symbols-0871.md#sym-870828)

Комментарий исходника

```
Converts a vector2 to an attribute. If a default value is provided, only sets the attribute if the vector2 differs from the default value
```

<a id="sym-870848"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.h, строка 65 · prototype

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const FVector & Vector3,const TOptional<FVector> OptionalDefault=TOptional<FVector> ())
```

[Разбор связанной реализации](symbols-0871.md#sym-870829)

Комментарий исходника

```
Converts a vector3 to an attribute. If a default value is provided, only sets the attribute if the vector3 differs from the default value
```

<a id="sym-870849"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.h, строка 72 · prototype

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const FTransform & Transform,EDMXGDTFMatrixType MatrixType,const TOptional<FTransform> OptionalDefault=TOptional<FTransform> ())
```

[Разбор связанной реализации](symbols-0871.md#sym-870833)

Комментарий исходника

```
Converts a transform to an attribute. If a default value is provided, only sets the attribute if the transform differs from the default value.

This setter requires to set if a 3x3 or 4x4 matrix should be written.
```

<a id="sym-870850"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.h, строка 75 · prototype

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const FDMXGDTFColorCIE1931xyY & ColorCIE,const TOptional<FDMXGDTFColorCIE1931xyY> OptionalDefault=TOptional<FDMXGDTFColorCIE1931xyY> ())
```

[Разбор связанной реализации](symbols-0871.md#sym-870835)

Комментарий исходника

```
Converts a color to an attribute. If a default value is provided, only sets the attribute if the color differs from the default value
```

<a id="sym-870851"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.h, строка 78 · prototype

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const TArray<FDMXGDTFColorCIE1931xyY> & ColorArray)
```

[Разбор связанной реализации](symbols-0871.md#sym-870836)

Комментарий исходника

```
Converts an array of colors to an attribute. If a default value is provided, only sets the attribute if the array of colors differs from the default value
```

<a id="sym-870852"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.h, строка 81 · prototype

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const FDMXGDTFDMXValue & GDTFValue,const TOptional<FDMXGDTFDMXValue> OptionalDefault=TOptional<FDMXGDTFDMXValue> ())
```

[Разбор связанной реализации](symbols-0871.md#sym-870830)

Комментарий исходника

```
Converts a GDTF value to an attribute. If a default value is provided, only sets the attribute if the GDTF value differs from the default value
```

<a id="sym-870853"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.h, строка 84 · prototype

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const FDMXGDTFDMXAddress & GDTFAddress,const TOptional<FDMXGDTFDMXAddress> OptionalDefault=TOptional<FDMXGDTFDMXAddress> ())
```

[Разбор связанной реализации](symbols-0871.md#sym-870831)

Комментарий исходника

```
Converts a GDTF address to an attribute. If a default value is provided, only sets the attribute if the GDTF address differs from the default value
```

<a id="sym-870854"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.h, строка 87 · prototype

```
FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const FDateTime & DateTime,const TOptional<FDateTime> OptionalDefault=TOptional<FDateTime> ())
```

[Разбор связанной реализации](symbols-0871.md#sym-870832)

Комментарий исходника

```
Converts date time to an attribute. If a default value is provided, only sets the attribute if the date time differs from the default value
```

<a id="sym-870855"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.h, строка 91 · function

```
requires std::is_integral_v<IntegralType> && std::negation_v<std::is_enum<IntegralType>> FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const TArray<IntegralType> ValueArray,const TOptional<FString> OptionalDefault=TOptional<FString> ())
```

Границы Ctags · строки 91–112

```
93 Если (ValueArray.IsEmpty() && OptionalDefault.IsSet())
95   Вызывает Attributes.Add(FXmlAttribute(AttributeName, OptionalDefault.GetValue()))
96   Возвращает *this
99 Объявляет — FString String;
100 Перебор — for (const IntegralType& Value : ValueArray)
102   Обновляет String операцией += с FString::FromInt(Value)
104   Если (Value != ValueArray.Last())
106     Обновляет String операцией += с TEXT(",")
110 Вызывает Attributes.Add(FXmlAttribute(AttributeName, String))
111 Возвращает *this
```

<a id="sym-870856"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.h, строка 119 · function

```
requires std::is_enum_v<EnumType> && std::is_invocable_v<decltype(& StaticEnum<EnumType>) > && std::negation_v<std::is_integral<EnumType>> FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::SetAttribute(const FString & AttributeName,const EnumType & EnumValue,const TOptional<EnumType> OptionalDefault=TOptional<EnumType> ())
```

Границы Ctags · строки 119–139

```
121 Если (OptionalDefault.IsSet() && OptionalDefault.GetValue() == EnumValue)
123   Возвращает *this
126 Объявляет — const UEnum* EnumClass = StaticEnum<EnumType>();
127 Вызывает check(EnumClass)
128 Объявляет — const FString StringValue = EnumClass->GetNameStringByValue(static_cast<int64>(EnumValue));
129 Если (!StringValue.IsEmpty())
131   Вызывает Attributes.Add(FXmlAttribute(AttributeName, StringValue))
133 Иначе
135   Вызывает UE_LOGF(LogDMXGDTF, Warning, "Failed to convert UEnum value to string with UEnum '%ls'", *EnumClass->GetName())
138 Возвращает *this
```

<a id="sym-870857"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::AppendRequiredChild

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.h, строка 142 · function

```
requires std::is_base_of_v<FDMXGDTFNode,NodeType> FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::AppendRequiredChild(const TCHAR * ChildTag,const TSharedPtr<NodeType> & ChildNode)
```

Границы Ctags · строки 142–158

```
144 Вызывает check(NewXmlNode)
146 Если (ChildNode.IsValid() && ensureMsgf(ChildNode->GetXmlTag() == ChildTag, TEXT("Tag mismatch when trying to build GDTF XML node. Expected tag '%s' but got tag '%s'."), *Parent.GetTag(), ChildTag))
149   Вызывает ChildNode->CreateXmlNode(*NewXmlNode)
151 Иначе
153   Вызывает UE_LOGF(LogDMXGDTF, Warning, "Invalid non-optional child node '%ls' in '%ls'. Generating a default node instead.", ChildTag, *Parent.GetTag())
154   Вызывает Parent.AppendChildNode(ChildTag)
157 Возвращает *this
```

<a id="sym-870858"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::AppendOptionalChild

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.h, строка 161 · function

```
requires std::is_base_of_v<FDMXGDTFNode,NodeType> FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::AppendOptionalChild(const TCHAR * ChildTag,const TSharedPtr<NodeType> & ChildNode)
```

Границы Ctags · строки 161–171

```
163 Вызывает check(NewXmlNode)
165 Если (ChildNode.IsValid())
167   Вызывает ChildNode->CreateXmlNode(*NewXmlNode)
170 Возвращает *this
```

<a id="sym-870859"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::AppendChildren

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.h, строка 174 · function

```
requires std::is_base_of_v<FDMXGDTFNode,NodeType> FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::AppendChildren(const TCHAR * ChildTag,const TArray<TSharedPtr<NodeType>> & ChildNodes)
```

Границы Ctags · строки 174–187

```
176 Вызывает check(NewXmlNode)
178 Перебор — for (const TSharedPtr<NodeType>& ChildNode : ChildNodes)
180   Если (ChildNode.IsValid())
182     Вызывает ChildNode->CreateXmlNode(*NewXmlNode)
186 Возвращает *this
```

<a id="sym-870860"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::AppendChildCollection

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.h, строка 190 · function

```
requires std::is_base_of_v<FDMXGDTFNode,NodeType> FDMXGDTFXmlNodeBuilder & UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::AppendChildCollection(const TCHAR * CollectName,const TCHAR * ChildTag,const TArray<TSharedPtr<NodeType>> & ChildNodes)
```

Границы Ctags · строки 190–203

```
192 Вызывает check(NewXmlNode)
194 Вызывает NewXmlNode->AppendChildNode(CollectName)
195 Объявляет — FXmlNode* CollectNode = NewXmlNode->GetChildrenNodes().Last();
196 Вызывает checkf(CollectNode, TEXT("Failed to create child collect in %s"), *Parent.GetTag())
198 Перебор — for (const TSharedPtr<NodeType>& ChildNode : ChildNodes)
200   Вызывает ChildNode->CreateXmlNode(*CollectNode)
202 Возвращает *this
```

<a id="sym-870861"></a>

## UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::GetIntermediateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Private/Serialization/DMXGDTFXmlNodeBuilder.h, строка 206 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFXmlNodeBuilder::GetIntermediateXmlNode() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870837)

Комментарий исходника

```
Returns the intermediate XML node. Note the node will exist, but will not yet contain the XML data
```

<a id="sym-870862"></a>

## UDMXGDTF::InitializeFromData

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/DMXGDTF.h, строка 33 · prototype

```
void UDMXGDTF::InitializeFromData(const TArray64<uint8> & Data)
```

[Разбор связанной реализации](symbols-0871.md#sym-870547)

Комментарий исходника

```
Initializes this object from .gdtf file data. Returns true on success.
```

<a id="sym-870863"></a>

## UDMXGDTF::InitializeFromFixtureType

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/DMXGDTF.h, строка 36 · prototype

```
void UDMXGDTF::InitializeFromFixtureType(const TSharedRef<FDMXGDTFFixtureType> & InFixtureType)
```

[Разбор связанной реализации](symbols-0871.md#sym-870548)

Комментарий исходника

```
Initializes this object from a GDTF fixture type.
```

<a id="sym-870864"></a>

## UDMXGDTF::ExportAsXml

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/DMXGDTF.h, строка 39 · prototype

```
TSharedPtr<FXmlFile> UDMXGDTF::ExportAsXml() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870549)

Комментарий исходника

```
Exports an XML file. Returns the XML file or nullptr if no XML file could be generated
```

<a id="sym-870865"></a>

## UDMXGDTF::GetDescription

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/DMXGDTF.h, строка 42 · function

```
TSharedPtr<FDMXGDTFDescription> UDMXGDTF::GetDescription() const
```

AST · строки 42–42

```
42 Возвращает Description
```

<a id="sym-870866"></a>

## FDMXGDTFColorCIE1931xyY::ToString

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/DMXGDTFColorCIE1931xyY.h, строка 13 · prototype

```
FString FDMXGDTFColorCIE1931xyY::ToString() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870550)

<a id="sym-870867"></a>

## operator ==

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/DMXGDTFColorCIE1931xyY.h, строка 27 · function

```
bool operator ==(const FDMXGDTFColorCIE1931xyY & A,const FDMXGDTFColorCIE1931xyY & B)
```

AST · строки 27–30

```
29 Возвращает A.X == B.X && A.Y == B.Y && A.YY == B.YY
```

<a id="sym-870868"></a>

## operator !=

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/DMXGDTFColorCIE1931xyY.h, строка 32 · function

```
bool operator !=(const FDMXGDTFColorCIE1931xyY & A,const FDMXGDTFColorCIE1931xyY & B)
```

AST · строки 32–35

```
34 Возвращает !(A == B)
```

<a id="sym-870869"></a>

## operator <<

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/DMXGDTFColorCIE1931xyY.h, строка 37 · function

```
FArchive & operator <<(FArchive & Ar,FDMXGDTFColorCIE1931xyY & ColorCIE1931)
```

Границы Ctags · строки 37–43

```
39 Операция — Ar << ColorCIE1931.X
40 Операция — Ar << ColorCIE1931.Y
41 Операция — Ar << ColorCIE1931.YY
42 Возвращает Ar
```

<a id="sym-870870"></a>

## UE::DMX::GDTF::FDMXGDTFActivationGroup::FDMXGDTFActivationGroup

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFActivationGroup.h, строка 16 · prototype

```
UE::DMX::GDTF::FDMXGDTFActivationGroup::FDMXGDTFActivationGroup(const TSharedRef<FDMXGDTFAttributeDefinitions> & InAttributeDefinitions)
```

[Разбор связанной реализации](symbols-0871.md#sym-870552)

<a id="sym-870871"></a>

## UE::DMX::GDTF::FDMXGDTFActivationGroup::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFActivationGroup.h, строка 19 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFActivationGroup::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "ActivationGroup". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает TEXT("ActivationGroup")
```

<a id="sym-870872"></a>

## UE::DMX::GDTF::FDMXGDTFActivationGroup::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFActivationGroup.h, строка 20 · prototype

```
void UE::DMX::GDTF::FDMXGDTFActivationGroup::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870553)

<a id="sym-870873"></a>

## UE::DMX::GDTF::FDMXGDTFActivationGroup::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFActivationGroup.h, строка 21 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFActivationGroup::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870554)

<a id="sym-870874"></a>

## UE::DMX::GDTF::FDMXGDTFAttribute::FDMXGDTFAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFAttribute.h, строка 23 · prototype

```
UE::DMX::GDTF::FDMXGDTFAttribute::FDMXGDTFAttribute(const TSharedRef<FDMXGDTFAttributeDefinitions> & InAttributeDefinitions)
```

[Разбор связанной реализации](symbols-0871.md#sym-870555)

<a id="sym-870875"></a>

## UE::DMX::GDTF::FDMXGDTFAttribute::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFAttribute.h, строка 26 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFAttribute::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Attribute". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает TEXT("Attribute")
```

<a id="sym-870876"></a>

## UE::DMX::GDTF::FDMXGDTFAttribute::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFAttribute.h, строка 27 · prototype

```
void UE::DMX::GDTF::FDMXGDTFAttribute::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870556)

<a id="sym-870877"></a>

## UE::DMX::GDTF::FDMXGDTFAttribute::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFAttribute.h, строка 28 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFAttribute::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870557)

<a id="sym-870878"></a>

## UE::DMX::GDTF::FDMXGDTFAttribute::ResolveActivationGroup

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFAttribute.h, строка 59 · prototype

```
TSharedPtr<FDMXGDTFActivationGroup> UE::DMX::GDTF::FDMXGDTFAttribute::ResolveActivationGroup() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870558)

Комментарий исходника

```
Resolves the linked activation group. Returns the activation group or nullptr if no activation group is linked
```

<a id="sym-870879"></a>

## UE::DMX::GDTF::FDMXGDTFAttribute::ResolveFeature

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFAttribute.h, строка 62 · prototype

```
TSharedPtr<FDMXGDTFFeature> UE::DMX::GDTF::FDMXGDTFAttribute::ResolveFeature() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870559)

Комментарий исходника

```
Resolves the linked feature. Returns the feature or nullptr if no feature is linked
```

<a id="sym-870880"></a>

## UE::DMX::GDTF::FDMXGDTFAttribute::ResolveMainAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFAttribute.h, строка 65 · prototype

```
TSharedPtr<FDMXGDTFAttribute> UE::DMX::GDTF::FDMXGDTFAttribute::ResolveMainAttribute() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870560)

Комментарий исходника

```
Resolves the linked main attribute. Returns the main attribute or nullptr if no main attribute is linked
```

<a id="sym-870881"></a>

## UE::DMX::GDTF::FDMXGDTFAttributeDefinitions::FDMXGDTFAttributeDefinitions

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFAttributeDefinitions.h, строка 20 · prototype

```
UE::DMX::GDTF::FDMXGDTFAttributeDefinitions::FDMXGDTFAttributeDefinitions(const TSharedRef<FDMXGDTFFixtureType> & InFixtureType)
```

[Разбор связанной реализации](symbols-0871.md#sym-870561)

<a id="sym-870882"></a>

## UE::DMX::GDTF::FDMXGDTFAttributeDefinitions::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFAttributeDefinitions.h, строка 23 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFAttributeDefinitions::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "AttributeDefinitions". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает TEXT("AttributeDefinitions")
```

<a id="sym-870883"></a>

## UE::DMX::GDTF::FDMXGDTFAttributeDefinitions::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFAttributeDefinitions.h, строка 24 · prototype

```
void UE::DMX::GDTF::FDMXGDTFAttributeDefinitions::Initialize(const FXmlNode & InXmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870562)

<a id="sym-870884"></a>

## UE::DMX::GDTF::FDMXGDTFAttributeDefinitions::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFAttributeDefinitions.h, строка 25 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFAttributeDefinitions::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870563)

<a id="sym-870885"></a>

## UE::DMX::GDTF::FDMXGDTFAttributeDefinitions::FindActivationGroup

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFAttributeDefinitions.h, строка 53 · prototype

```
TSharedPtr<FDMXGDTFActivationGroup> UE::DMX::GDTF::FDMXGDTFAttributeDefinitions::FindActivationGroup(const FString & Name) const
```

[Разбор связанной реализации](symbols-0871.md#sym-870564)

Комментарий исходника

```
Finds an activation group by name. Returns the activation group or nullptr if the activation group cannot be found
```

<a id="sym-870886"></a>

## UE::DMX::GDTF::FDMXGDTFAttributeDefinitions::FindAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFAttributeDefinitions.h, строка 56 · prototype

```
TSharedPtr<FDMXGDTFAttribute> UE::DMX::GDTF::FDMXGDTFAttributeDefinitions::FindAttribute(const FString & Name) const
```

[Разбор связанной реализации](symbols-0871.md#sym-870565)

Комментарий исходника

```
Finds an attribute by name. Returns the attribute or nullptr if the attribute cannot be found
```

<a id="sym-870887"></a>

## UE::DMX::GDTF::FDMXGDTFAttributeDefinitions::FindFeature

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFAttributeDefinitions.h, строка 59 · prototype

```
TSharedPtr<FDMXGDTFFeature> UE::DMX::GDTF::FDMXGDTFAttributeDefinitions::FindFeature(const FString & FeatureGroupName,const FString & FeatureName) const
```

[Разбор связанной реализации](symbols-0871.md#sym-870566)

Комментарий исходника

```
Finds a feature by name. Returns the feature or nullptr if the feature cannot be found
```

<a id="sym-870888"></a>

## UE::DMX::GDTF::FDMXGDTFFeature::FDMXGDTFFeature

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFFeature.h, строка 16 · prototype

```
UE::DMX::GDTF::FDMXGDTFFeature::FDMXGDTFFeature(const TSharedRef<FDMXGDTFFeatureGroup> & InFeatureGroup)
```

[Разбор связанной реализации](symbols-0871.md#sym-870567)

<a id="sym-870889"></a>

## UE::DMX::GDTF::FDMXGDTFFeature::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFFeature.h, строка 19 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFFeature::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Feature". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает TEXT("Feature")
```

<a id="sym-870890"></a>

## UE::DMX::GDTF::FDMXGDTFFeature::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFFeature.h, строка 20 · prototype

```
void UE::DMX::GDTF::FDMXGDTFFeature::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870568)

<a id="sym-870891"></a>

## UE::DMX::GDTF::FDMXGDTFFeature::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFFeature.h, строка 21 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFFeature::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870569)

<a id="sym-870892"></a>

## UE::DMX::GDTF::FDMXGDTFFeatureGroup::FDMXGDTFFeatureGroup

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFFeatureGroup.h, строка 17 · prototype

```
UE::DMX::GDTF::FDMXGDTFFeatureGroup::FDMXGDTFFeatureGroup(const TSharedRef<FDMXGDTFAttributeDefinitions> & InAttributeDefinitions)
```

[Разбор связанной реализации](symbols-0871.md#sym-870570)

<a id="sym-870893"></a>

## UE::DMX::GDTF::FDMXGDTFFeatureGroup::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFFeatureGroup.h, строка 20 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFFeatureGroup::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "FeatureGroup". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает TEXT("FeatureGroup")
```

<a id="sym-870894"></a>

## UE::DMX::GDTF::FDMXGDTFFeatureGroup::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFFeatureGroup.h, строка 21 · prototype

```
void UE::DMX::GDTF::FDMXGDTFFeatureGroup::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870571)

<a id="sym-870895"></a>

## UE::DMX::GDTF::FDMXGDTFFeatureGroup::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFFeatureGroup.h, строка 22 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFFeatureGroup::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870572)

<a id="sym-870896"></a>

## ENUM_RANGE_BY_COUNT

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFPhysicalUnit.h, строка 46 · prototype

```
ENUM_RANGE_BY_COUNT(EDMXGDTFPhysicalUnit,EDMXGDTFPhysicalUnit::MaxEnumValue)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-870897"></a>

## ENUM_RANGE_BY_COUNT

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFSubphysicalUnit.h, строка 37 · prototype

```
ENUM_RANGE_BY_COUNT(EDMXGDTFSubphysicalUnit,EDMXGDTFSubphysicalUnit::MaxEnumValue)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-870898"></a>

## UE::DMX::GDTF::FDMXGDTFSubphysicalUnit::FDMXGDTFSubphysicalUnit

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFSubphysicalUnit.h, строка 48 · prototype

```
UE::DMX::GDTF::FDMXGDTFSubphysicalUnit::FDMXGDTFSubphysicalUnit(const TSharedRef<FDMXGDTFAttribute> & InAttribute)
```

[Разбор связанной реализации](symbols-0871.md#sym-870573)

<a id="sym-870899"></a>

## UE::DMX::GDTF::FDMXGDTFSubphysicalUnit::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFSubphysicalUnit.h, строка 51 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFSubphysicalUnit::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "SubphysicalUnit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает TEXT("SubphysicalUnit")
```

<a id="sym-870900"></a>

## UE::DMX::GDTF::FDMXGDTFSubphysicalUnit::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFSubphysicalUnit.h, строка 52 · prototype

```
void UE::DMX::GDTF::FDMXGDTFSubphysicalUnit::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870574)

<a id="sym-870901"></a>

## UE::DMX::GDTF::FDMXGDTFSubphysicalUnit::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/AttributeDefinitions/DMXGDTFSubphysicalUnit.h, строка 53 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFSubphysicalUnit::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870575)

<a id="sym-870902"></a>

## UE::DMX::GDTF::FDMXGDTFDescription::InitializeFromDescriptionXml

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXGDTFDescription.h, строка 26 · prototype

```
void UE::DMX::GDTF::FDMXGDTFDescription::InitializeFromDescriptionXml(const TSharedRef<FXmlFile> & DescriptionXml)
```

[Разбор связанной реализации](symbols-0871.md#sym-870576)

Комментарий исходника

```
Initializes this node and its chilren from a GDTF Description.xml
```

<a id="sym-870903"></a>

## UE::DMX::GDTF::FDMXGDTFDescription::InitializeFromFixtureType

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXGDTFDescription.h, строка 29 · prototype

```
void UE::DMX::GDTF::FDMXGDTFDescription::InitializeFromFixtureType(const TSharedRef<FDMXGDTFFixtureType> & InFixtureType)
```

[Разбор связанной реализации](symbols-0871.md#sym-870577)

Комментарий исходника

```
Initializes this object from a GDTF fixture type.
```

<a id="sym-870904"></a>

## UE::DMX::GDTF::FDMXGDTFDescription::ExportAsXml

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXGDTFDescription.h, строка 32 · prototype

```
TSharedPtr<FXmlFile> UE::DMX::GDTF::FDMXGDTFDescription::ExportAsXml() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870578)

Комментарий исходника

```
Exports an Xml file from the node tree in this description. Returns the XML file or nullptr if not a valid XML
```

<a id="sym-870905"></a>

## UE::DMX::GDTF::FDMXGDTFDescription::GetFixtureType

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXGDTFDescription.h, строка 35 · function

```
TSharedPtr<FDMXGDTFFixtureType> UE::DMX::GDTF::FDMXGDTFDescription::GetFixtureType() const
```

AST · строки 35–35

```
35 Возвращает FixtureType
```

<a id="sym-870906"></a>

## UE::DMX::GDTF::FDMXGDTFFixtureType::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXGDTFFixtureType.h, строка 27 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFFixtureType::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "FixtureType". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает TEXT("FixtureType")
```

<a id="sym-870907"></a>

## UE::DMX::GDTF::FDMXGDTFFixtureType::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXGDTFFixtureType.h, строка 28 · prototype

```
void UE::DMX::GDTF::FDMXGDTFFixtureType::Initialize(const FXmlNode & InXmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870579)

<a id="sym-870908"></a>

## UE::DMX::GDTF::FDMXGDTFFixtureType::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXGDTFFixtureType.h, строка 29 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFFixtureType::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870581)

<a id="sym-870909"></a>

## UE::DMX::GDTF::FDMXGDTFNode::~FDMXGDTFNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXGDTFNode.h, строка 23 · function

```
UE::DMX::GDTF::FDMXGDTFNode::~FDMXGDTFNode()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-870910"></a>

## UE::DMX::GDTF::FDMXGDTFNode::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXGDTFNode.h, строка 26 · prototype

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFNode::GetXmlTag() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-870911"></a>

## UE::DMX::GDTF::FDMXGDTFNode::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXGDTFNode.h, строка 29 · prototype

```
void UE::DMX::GDTF::FDMXGDTFNode::Initialize(const FXmlNode & InXmlNode)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-870912"></a>

## UE::DMX::GDTF::FDMXGDTFNode::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXGDTFNode.h, строка 32 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFNode::CreateXmlNode(FXmlNode & Parent)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-870913"></a>

## UE::DMX::GDTF::FDMXGDTFNode::GetFixtureType

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXGDTFNode.h, строка 35 · function

```
TWeakPtr<FDMXGDTFFixtureType> UE::DMX::GDTF::FDMXGDTFNode::GetFixtureType() const
```

AST · строки 35–35

```
35 Возвращает WeakFixtureType
```

<a id="sym-870914"></a>

## UE::DMX::GDTF::FDMXGDTFVersion::GetMajorVersionAsString

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXGDTFVersion.h, строка 17 · prototype

```
const FString UE::DMX::GDTF::FDMXGDTFVersion::GetMajorVersionAsString()
```

[Разбор связанной реализации](symbols-0871.md#sym-870582)

<a id="sym-870915"></a>

## UE::DMX::GDTF::FDMXGDTFVersion::GetMinorVersionAsString

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXGDTFVersion.h, строка 18 · prototype

```
const FString UE::DMX::GDTF::FDMXGDTFVersion::GetMinorVersionAsString()
```

[Разбор связанной реализации](symbols-0871.md#sym-870583)

<a id="sym-870916"></a>

## UE::DMX::GDTF::FDMXGDTFVersion::GetAsString

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXGDTFVersion.h, строка 21 · prototype

```
const FString UE::DMX::GDTF::FDMXGDTFVersion::GetAsString()
```

[Разбор связанной реализации](symbols-0871.md#sym-870584)

Комментарий исходника

```
Returns the max supported major and minor version as string, in the format of 'Major.Minor', e.g. "1.2"
```

<a id="sym-870917"></a>

## UE::DMX::GDTF::FDMXGDTFChannelFunction::FDMXGDTFChannelFunction

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFChannelFunction.h, строка 30 · prototype

```
UE::DMX::GDTF::FDMXGDTFChannelFunction::FDMXGDTFChannelFunction(const TSharedRef<FDMXGDTFLogicalChannel> & InLogicalChannel)
```

[Разбор связанной реализации](symbols-0871.md#sym-870585)

<a id="sym-870918"></a>

## UE::DMX::GDTF::FDMXGDTFChannelFunction::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFChannelFunction.h, строка 33 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFChannelFunction::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "ChannelFunction". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает TEXT("ChannelFunction")
```

<a id="sym-870919"></a>

## UE::DMX::GDTF::FDMXGDTFChannelFunction::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFChannelFunction.h, строка 34 · prototype

```
void UE::DMX::GDTF::FDMXGDTFChannelFunction::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870586)

<a id="sym-870920"></a>

## UE::DMX::GDTF::FDMXGDTFChannelFunction::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFChannelFunction.h, строка 35 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFChannelFunction::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870587)

<a id="sym-870921"></a>

## UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFChannelFunction.h, строка 118 · prototype

```
TSharedPtr<FDMXGDTFAttribute> UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveAttribute() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870588)

Комментарий исходника

```
Resolves the linked attribute. Returns the attribute, or nullptr if no attribute is linked
```

<a id="sym-870922"></a>

## UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveWheel

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFChannelFunction.h, строка 121 · prototype

```
TSharedPtr<FDMXGDTFWheel> UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveWheel() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870589)

Комментарий исходника

```
Resolves the linked wheel. Returns the wheel, or nullptr if no wheel is linked
```

<a id="sym-870923"></a>

## UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveEmitter

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFChannelFunction.h, строка 124 · prototype

```
TSharedPtr<FDMXGDTFEmitter> UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveEmitter() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870590)

Комментарий исходника

```
Resolves the linked emitter. Returns the emitter, or nullptr if no emitter is linked
```

<a id="sym-870924"></a>

## UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveFilter

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFChannelFunction.h, строка 127 · prototype

```
TSharedPtr<FDMXGDTFFilter> UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveFilter() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870591)

Комментарий исходника

```
Resolves the linked filter. Returns the filter, or nullptr if no filter is linked
```

<a id="sym-870925"></a>

## UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveColorSpace

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFChannelFunction.h, строка 130 · prototype

```
TSharedPtr<FDMXGDTFColorSpace> UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveColorSpace() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870592)

Комментарий исходника

```
Resolves the linked color space. Returns the color space, or nullptr if no color space is linked
```

<a id="sym-870926"></a>

## UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveGamut

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFChannelFunction.h, строка 133 · prototype

```
TSharedPtr<FDMXGDTFGamut> UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveGamut() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870593)

Комментарий исходника

```
Resolves the linked gamut. Returns the gamut, or nullptr if no gamut is linked
```

<a id="sym-870927"></a>

## UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveModeMaster

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFChannelFunction.h, строка 139 · prototype

```
void UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveModeMaster(TSharedPtr<FDMXGDTFDMXChannel> & OutDMXChannel,TSharedPtr<FDMXGDTFChannelFunction> & OutChannelFunction) const
```

[Разбор связанной реализации](symbols-0871.md#sym-870595)

Комментарий исходника

```
Resolves the linked mode master. May be either a DMX channel or a DMX channel function.
Returns the mode master, or nullptr if no mode master is linked.
```

<a id="sym-870928"></a>

## UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveModePrimary

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFChannelFunction.h, строка 142 · prototype

```
void UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveModePrimary(TSharedPtr<FDMXGDTFDMXChannel> & OutDMXChannel,TSharedPtr<FDMXGDTFChannelFunction> & OutChannelFunction) const
```

[Разбор связанной реализации](symbols-0871.md#sym-870596)

Комментарий исходника

```
Same as resolve mode master but using inclusive language
```

<a id="sym-870929"></a>

## UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveDMXProfile

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFChannelFunction.h, строка 145 · prototype

```
TSharedPtr<FDMXGDTFDMXProfile> UE::DMX::GDTF::FDMXGDTFChannelFunction::ResolveDMXProfile() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870594)

Комментарий исходника

```
Resolves the linked DMX profile. Returns the DMX profile, or nullptr if no DMX profile is linked
```

<a id="sym-870930"></a>

## UE::DMX::GDTF::FDMXGDTFChannelFunction::ParseDefault

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFChannelFunction.h, строка 148 · prototype

```
FDMXGDTFDMXValue UE::DMX::GDTF::FDMXGDTFChannelFunction::ParseDefault(const FString & Value,const FXmlNode * XmlNode) const
```

[Разбор связанной реализации](symbols-0871.md#sym-870597)

Комментарий исходника

```
Parses the default value. Useful to parse legacy GDTFs that store the default in the DMX channel node
```

<a id="sym-870931"></a>

## ENUM_RANGE_BY_COUNT

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFChannelRelation.h, строка 20 · prototype

```
ENUM_RANGE_BY_COUNT(EDMXGDTFChannelRelationType,EDMXGDTFChannelRelationType::MaxEnumValue)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-870932"></a>

## UE::DMX::GDTF::FDMXGDTFChannelRelation::FDMXGDTFChannelRelation

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFChannelRelation.h, строка 33 · prototype

```
UE::DMX::GDTF::FDMXGDTFChannelRelation::FDMXGDTFChannelRelation(const TSharedRef<FDMXGDTFDMXMode> & InDMXMode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870598)

<a id="sym-870933"></a>

## UE::DMX::GDTF::FDMXGDTFChannelRelation::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFChannelRelation.h, строка 36 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFChannelRelation::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Relation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает TEXT("Relation")
```

<a id="sym-870934"></a>

## UE::DMX::GDTF::FDMXGDTFChannelRelation::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFChannelRelation.h, строка 37 · prototype

```
void UE::DMX::GDTF::FDMXGDTFChannelRelation::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870599)

<a id="sym-870935"></a>

## UE::DMX::GDTF::FDMXGDTFChannelRelation::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFChannelRelation.h, строка 38 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFChannelRelation::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870600)

<a id="sym-870936"></a>

## UE::DMX::GDTF::FDMXGDTFChannelRelation::ResolveMaster

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFChannelRelation.h, строка 57 · prototype

```
TSharedPtr<FDMXGDTFDMXChannel> UE::DMX::GDTF::FDMXGDTFChannelRelation::ResolveMaster() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870601)

Комментарий исходника

```
Resolves the linked master. Returns the master, or nullptr if no master is linked
```

<a id="sym-870937"></a>

## UE::DMX::GDTF::FDMXGDTFChannelRelation::ResolveFollower

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFChannelRelation.h, строка 60 · prototype

```
TSharedPtr<FDMXGDTFChannelFunction> UE::DMX::GDTF::FDMXGDTFChannelRelation::ResolveFollower() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870602)

Комментарий исходника

```
Resolves the linked follower. Returns the follower, or nullptr if no follower is linked
```

<a id="sym-870938"></a>

## UE::DMX::GDTF::FDMXGDTFChannelSet::FDMXGDTFChannelSet

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFChannelSet.h, строка 17 · prototype

```
UE::DMX::GDTF::FDMXGDTFChannelSet::FDMXGDTFChannelSet(const TSharedRef<FDMXGDTFChannelFunction> & InChannelFunction)
```

[Разбор связанной реализации](symbols-0871.md#sym-870603)

<a id="sym-870939"></a>

## UE::DMX::GDTF::FDMXGDTFChannelSet::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFChannelSet.h, строка 20 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFChannelSet::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "ChannelSet". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает TEXT("ChannelSet")
```

<a id="sym-870940"></a>

## UE::DMX::GDTF::FDMXGDTFChannelSet::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFChannelSet.h, строка 21 · prototype

```
void UE::DMX::GDTF::FDMXGDTFChannelSet::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870604)

<a id="sym-870941"></a>

## UE::DMX::GDTF::FDMXGDTFChannelSet::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFChannelSet.h, строка 22 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFChannelSet::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870605)

<a id="sym-870942"></a>

## UE::DMX::GDTF::FDMXGDTFDMXChannel::FDMXGDTFDMXChannel

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXChannel.h, строка 25 · prototype

```
UE::DMX::GDTF::FDMXGDTFDMXChannel::FDMXGDTFDMXChannel(const TSharedRef<FDMXGDTFDMXMode> & InDMXMode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870606)

<a id="sym-870943"></a>

## UE::DMX::GDTF::FDMXGDTFDMXChannel::FDMXGDTFDMXChannel

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXChannel.h, строка 29 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::DMX::GDTF::FDMXGDTFDMXChannel::FDMXGDTFDMXChannel(const FDMXGDTFDMXChannel & Node)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-870944"></a>

## UE::DMX::GDTF::FDMXGDTFDMXChannel::operator =

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXChannel.h, строка 30 · prototype

```
FDMXGDTFDMXChannel & UE::DMX::GDTF::FDMXGDTFDMXChannel::operator =(const FDMXGDTFDMXChannel & Node)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-870945"></a>

## UE::DMX::GDTF::FDMXGDTFDMXChannel::FDMXGDTFDMXChannel

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXChannel.h, строка 31 · prototype

```
UE::DMX::GDTF::FDMXGDTFDMXChannel::FDMXGDTFDMXChannel(FDMXGDTFDMXChannel && Node)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-870946"></a>

## UE::DMX::GDTF::FDMXGDTFDMXChannel::operator =

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXChannel.h, строка 32 · prototype

```
FDMXGDTFDMXChannel & UE::DMX::GDTF::FDMXGDTFDMXChannel::operator =(FDMXGDTFDMXChannel && Node)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-870947"></a>

## UE::DMX::GDTF::FDMXGDTFDMXChannel::~FDMXGDTFDMXChannel

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXChannel.h, строка 33 · prototype

```
UE::DMX::GDTF::FDMXGDTFDMXChannel::~FDMXGDTFDMXChannel()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-870948"></a>

## UE::DMX::GDTF::FDMXGDTFDMXChannel::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXChannel.h, строка 37 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const TCHAR * UE::DMX::GDTF::FDMXGDTFDMXChannel::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "DMXChannel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает TEXT("DMXChannel")
```

<a id="sym-870949"></a>

## UE::DMX::GDTF::FDMXGDTFDMXChannel::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXChannel.h, строка 38 · prototype

```
void UE::DMX::GDTF::FDMXGDTFDMXChannel::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870607)

<a id="sym-870950"></a>

## UE::DMX::GDTF::FDMXGDTFDMXChannel::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXChannel.h, строка 39 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFDMXChannel::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870608)

<a id="sym-870951"></a>

## UE::DMX::GDTF::FDMXGDTFDMXChannel::ResolveInitialFunction

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXChannel.h, строка 85 · prototype

```
TSharedPtr<FDMXGDTFChannelFunction> UE::DMX::GDTF::FDMXGDTFDMXChannel::ResolveInitialFunction() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870609)

Комментарий исходника

```
Resolves the linked initial function. Returns the initial function, or nullptr if no initial function is linked
```

<a id="sym-870952"></a>

## UE::DMX::GDTF::FDMXGDTFDMXChannel::ResolveGeometry

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXChannel.h, строка 93 · prototype

```
TSharedPtr<FDMXGDTFGeometry> UE::DMX::GDTF::FDMXGDTFDMXChannel::ResolveGeometry() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870610)

Комментарий исходника

```
Resolves the linked geometry. Returns the geometry, or nullptr if no geometry is linked. 
To resolve as geometry references, see ResolveGeometryReferences.

Note, GDTFs of older version directly reference a model as geometry. Such models are not considered.
```

<a id="sym-870953"></a>

## UE::DMX::GDTF::FDMXGDTFDMXChannel::ResolveGeometryReferences

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXChannel.h, строка 96 · prototype

```
TArray<TSharedPtr<FDMXGDTFGeometryReference>> UE::DMX::GDTF::FDMXGDTFDMXChannel::ResolveGeometryReferences() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870611)

Комментарий исходника

```
Resolves the linked geometry as geometry references. Returns geometry references or an empty array, if no linked geometry references could be found.
```

<a id="sym-870954"></a>

## UE::DMX::GDTF::FDMXGDTFDMXChannel::ParseOffset

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXChannel.h, строка 100 · prototype

```
TArray<uint32> UE::DMX::GDTF::FDMXGDTFDMXChannel::ParseOffset(const FString & GDTFString) const
```

[Разбор связанной реализации](symbols-0871.md#sym-870614)

Комментарий исходника

```
Converts a GDTF string to an array of offsets
```

<a id="sym-870955"></a>

## UE::DMX::GDTF::FDMXGDTFDMXMode::FDMXGDTFDMXMode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXMode.h, строка 21 · prototype

```
UE::DMX::GDTF::FDMXGDTFDMXMode::FDMXGDTFDMXMode(const TSharedRef<FDMXGDTFFixtureType> & InFixtureType)
```

[Разбор связанной реализации](symbols-0871.md#sym-870615)

<a id="sym-870956"></a>

## UE::DMX::GDTF::FDMXGDTFDMXMode::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXMode.h, строка 24 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFDMXMode::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "DMXMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает TEXT("DMXMode")
```

<a id="sym-870957"></a>

## UE::DMX::GDTF::FDMXGDTFDMXMode::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXMode.h, строка 25 · prototype

```
void UE::DMX::GDTF::FDMXGDTFDMXMode::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870616)

<a id="sym-870958"></a>

## UE::DMX::GDTF::FDMXGDTFDMXMode::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXMode.h, строка 26 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFDMXMode::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870617)

<a id="sym-870959"></a>

## UE::DMX::GDTF::FDMXGDTFDMXMode::ResolveGeometry

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXMode.h, строка 51 · prototype

```
TSharedPtr<FDMXGDTFGeometry> UE::DMX::GDTF::FDMXGDTFDMXMode::ResolveGeometry() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870618)

Комментарий исходника

```
Resolves the Geometry for this mode
```

<a id="sym-870960"></a>

## UE::DMX::GDTF::FDMXGDTFDMXMode::ResolveChannel

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXMode.h, строка 54 · prototype

```
void UE::DMX::GDTF::FDMXGDTFDMXMode::ResolveChannel(const FString & Link,TSharedPtr<FDMXGDTFDMXChannel> & OutDMXChannel,TSharedPtr<FDMXGDTFChannelFunction> & OutChannelFunction) const
```

[Разбор связанной реализации](symbols-0871.md#sym-870619)

Комментарий исходника

```
Resolves a DMX channel or channel function
```

<a id="sym-870961"></a>

## UE::DMX::GDTF::FDMXGDTFDMXValue::FDMXGDTFDMXValue

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXValue.h, строка 19 · prototype

```
UE::DMX::GDTF::FDMXGDTFDMXValue::FDMXGDTFDMXValue()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-870962"></a>

## UE::DMX::GDTF::FDMXGDTFDMXValue::FDMXGDTFDMXValue

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXValue.h, строка 20 · prototype

```
UE::DMX::GDTF::FDMXGDTFDMXValue::FDMXGDTFDMXValue(const TCHAR * InValue)
```

[Разбор связанной реализации](symbols-0871.md#sym-870620)

<a id="sym-870963"></a>

## UE::DMX::GDTF::FDMXGDTFDMXValue::FDMXGDTFDMXValue

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXValue.h, строка 21 · prototype

```
UE::DMX::GDTF::FDMXGDTFDMXValue::FDMXGDTFDMXValue(const uint32 InValue,const int32 InNumBytes,const bool bInByteMirroring=true)
```

[Разбор связанной реализации](symbols-0871.md#sym-870621)

<a id="sym-870964"></a>

## UE::DMX::GDTF::FDMXGDTFDMXValue::Get

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXValue.h, строка 24 · prototype

```
bool UE::DMX::GDTF::FDMXGDTFDMXValue::Get(const TSharedRef<FDMXGDTFDMXChannel> & InDMXChannel,uint32 & OutValue) const
```

[Разбор связанной реализации](symbols-0871.md#sym-870622)

Комментарий исходника

```
Gets the DMX value in the resolution of the specified DMX channel. Returns false if the DMX Value has special value "None"
```

<a id="sym-870965"></a>

## UE::DMX::GDTF::FDMXGDTFDMXValue::GetChecked

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXValue.h, строка 27 · prototype

```
uint32 UE::DMX::GDTF::FDMXGDTFDMXValue::GetChecked(const TSharedRef<FDMXGDTFDMXChannel> & InDMXChannel) const
```

[Разбор связанной реализации](symbols-0871.md#sym-870623)

Комментарий исходника

```
Gets the DMX value in the resolution of the specified DMX channel, only valid when not IsSet (checked).
```

<a id="sym-870966"></a>

## UE::DMX::GDTF::FDMXGDTFDMXValue::AsString

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXValue.h, строка 30 · prototype

```
FString UE::DMX::GDTF::FDMXGDTFDMXValue::AsString() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870624)

Комментарий исходника

```
Returns the DMX value as string. If the DMX value is not set, returns 0/1.
```

<a id="sym-870967"></a>

## UE::DMX::GDTF::FDMXGDTFDMXValue::Reset

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXValue.h, строка 33 · prototype

```
void UE::DMX::GDTF::FDMXGDTFDMXValue::Reset()
```

[Разбор связанной реализации](symbols-0871.md#sym-870625)

Комментарий исходника

```
Resets the DMX value
```

<a id="sym-870968"></a>

## UE::DMX::GDTF::FDMXGDTFDMXValue::IsSet

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXValue.h, строка 36 · prototype

```
bool UE::DMX::GDTF::FDMXGDTFDMXValue::IsSet() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870626)

Комментарий исходника

```
Returns true if the DMX Value is set.
```

<a id="sym-870969"></a>

## UE::DMX::GDTF::FDMXGDTFDMXValue::operator ==

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXValue.h, строка 38 · function

```
bool UE::DMX::GDTF::FDMXGDTFDMXValue::operator ==(const FDMXGDTFDMXValue & Other) const
```

Результат определяет оператор == для левого операнда Value и правого операнда Other.Value.

AST · строки 38–38

```
38 Возвращает Value == Other.Value
```

<a id="sym-870970"></a>

## UE::DMX::GDTF::FDMXGDTFDMXValue::operator !=

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXValue.h, строка 39 · function

```
bool UE::DMX::GDTF::FDMXGDTFDMXValue::operator !=(const FDMXGDTFDMXValue & Other) const
```

Результат определяет оператор != для левого операнда Value и правого операнда Other.Value.

AST · строки 39–39

```
39 Возвращает Value != Other.Value
```

<a id="sym-870971"></a>

## UE::DMX::GDTF::FDMXGDTFDMXValue::GetMax

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFDMXValue.h, строка 44 · prototype

```
uint32 UE::DMX::GDTF::FDMXGDTFDMXValue::GetMax(uint8 WordSize) const
```

[Разбор связанной реализации](symbols-0871.md#sym-870627)

Комментарий исходника

```
Returns the Max value of WordSize
```

<a id="sym-870972"></a>

## UE::DMX::GDTF::FDMXGDTFFTMacro::FDMXGDTFFTMacro

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFFTMacro.h, строка 18 · prototype

```
UE::DMX::GDTF::FDMXGDTFFTMacro::FDMXGDTFFTMacro(const TSharedRef<FDMXGDTFDMXMode> & InDMXMode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870628)

<a id="sym-870973"></a>

## UE::DMX::GDTF::FDMXGDTFFTMacro::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFFTMacro.h, строка 21 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFFTMacro::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "FTMacro". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает TEXT("FTMacro")
```

<a id="sym-870974"></a>

## UE::DMX::GDTF::FDMXGDTFFTMacro::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFFTMacro.h, строка 22 · prototype

```
void UE::DMX::GDTF::FDMXGDTFFTMacro::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870629)

<a id="sym-870975"></a>

## UE::DMX::GDTF::FDMXGDTFFTMacro::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFFTMacro.h, строка 23 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFFTMacro::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870630)

<a id="sym-870976"></a>

## UE::DMX::GDTF::FDMXGDTFFTMacro::ResolveChannelFunction

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFFTMacro.h, строка 39 · prototype

```
TSharedPtr<FDMXGDTFChannelFunction> UE::DMX::GDTF::FDMXGDTFFTMacro::ResolveChannelFunction() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870631)

Комментарий исходника

```
Resolves the linked channel function. Returns the channel function, or nullptr if no channel function is linked
```

<a id="sym-870977"></a>

## ENUM_RANGE_BY_COUNT

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFLogicalChannel.h, строка 26 · prototype

```
ENUM_RANGE_BY_COUNT(EDMXGDTFLogicalChannelSnap,EDMXGDTFLogicalChannelSnap::MaxEnumValue)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-870978"></a>

## ENUM_RANGE_BY_COUNT

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFLogicalChannel.h, строка 43 · prototype

```
ENUM_RANGE_BY_COUNT(EDMXGDTFLogicalChannelMaster,EDMXGDTFLogicalChannelMaster::MaxEnumValue)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-870979"></a>

## UE::DMX::GDTF::FDMXGDTFLogicalChannel::FDMXGDTFLogicalChannel

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFLogicalChannel.h, строка 62 · prototype

```
UE::DMX::GDTF::FDMXGDTFLogicalChannel::FDMXGDTFLogicalChannel(const TSharedRef<FDMXGDTFDMXChannel> & InDMXChannel)
```

[Разбор связанной реализации](symbols-0871.md#sym-870632)

<a id="sym-870980"></a>

## UE::DMX::GDTF::FDMXGDTFLogicalChannel::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFLogicalChannel.h, строка 65 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFLogicalChannel::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "LogicalChannel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает TEXT("LogicalChannel")
```

<a id="sym-870981"></a>

## UE::DMX::GDTF::FDMXGDTFLogicalChannel::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFLogicalChannel.h, строка 66 · prototype

```
void UE::DMX::GDTF::FDMXGDTFLogicalChannel::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870633)

<a id="sym-870982"></a>

## UE::DMX::GDTF::FDMXGDTFLogicalChannel::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFLogicalChannel.h, строка 67 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFLogicalChannel::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870634)

<a id="sym-870983"></a>

## UE::DMX::GDTF::FDMXGDTFLogicalChannel::ResolveAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFLogicalChannel.h, строка 96 · prototype

```
TSharedPtr<FDMXGDTFAttribute> UE::DMX::GDTF::FDMXGDTFLogicalChannel::ResolveAttribute() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870635)

Комментарий исходника

```
Resolves the linked attribute. Returns the attribute, or nullptr if no attribute is linked
```

<a id="sym-870984"></a>

## UE::DMX::GDTF::FDMXGDTFLogicalChannel::ParseSnap

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFLogicalChannel.h, строка 100 · prototype

```
EDMXGDTFLogicalChannelSnap UE::DMX::GDTF::FDMXGDTFLogicalChannel::ParseSnap(const FString & GDTFString) const
```

[Разбор связанной реализации](symbols-0871.md#sym-870636)

Комментарий исходника

```
Converts a string to a snap enum value. Logs invalid string values.
```

<a id="sym-870985"></a>

## UE::DMX::GDTF::FDMXGDTFLogicalChannel::ParseMaster

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFLogicalChannel.h, строка 103 · prototype

```
EDMXGDTFLogicalChannelMaster UE::DMX::GDTF::FDMXGDTFLogicalChannel::ParseMaster(const FString & GDTFString) const
```

[Разбор связанной реализации](symbols-0871.md#sym-870637)

Комментарий исходника

```
Converts a string to a master enum value. Logs invalid string values.
```

<a id="sym-870986"></a>

## UE::DMX::GDTF::FDMXGDTFMacroDMX::FDMXGDTFMacroDMX

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFMacroDMX.h, строка 17 · prototype

```
UE::DMX::GDTF::FDMXGDTFMacroDMX::FDMXGDTFMacroDMX(const TSharedRef<FDMXGDTFFTMacro> & InFTMacro)
```

[Разбор связанной реализации](symbols-0871.md#sym-870638)

<a id="sym-870987"></a>

## UE::DMX::GDTF::FDMXGDTFMacroDMX::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFMacroDMX.h, строка 20 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFMacroDMX::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "MacroDMX". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает TEXT("MacroDMX")
```

<a id="sym-870988"></a>

## UE::DMX::GDTF::FDMXGDTFMacroDMX::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFMacroDMX.h, строка 21 · prototype

```
void UE::DMX::GDTF::FDMXGDTFMacroDMX::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870639)

<a id="sym-870989"></a>

## UE::DMX::GDTF::FDMXGDTFMacroDMX::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFMacroDMX.h, строка 22 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFMacroDMX::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870640)

<a id="sym-870990"></a>

## UE::DMX::GDTF::FDMXGDTFMacroDMXStep::FDMXGDTFMacroDMXStep

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFMacroDMXStep.h, строка 17 · prototype

```
UE::DMX::GDTF::FDMXGDTFMacroDMXStep::FDMXGDTFMacroDMXStep(const TSharedRef<FDMXGDTFMacroDMX> & InMacroDMX)
```

[Разбор связанной реализации](symbols-0871.md#sym-870641)

<a id="sym-870991"></a>

## UE::DMX::GDTF::FDMXGDTFMacroDMXStep::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFMacroDMXStep.h, строка 20 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFMacroDMXStep::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "MacroDMXStep". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает TEXT("MacroDMXStep")
```

<a id="sym-870992"></a>

## UE::DMX::GDTF::FDMXGDTFMacroDMXStep::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFMacroDMXStep.h, строка 21 · prototype

```
void UE::DMX::GDTF::FDMXGDTFMacroDMXStep::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870642)

<a id="sym-870993"></a>

## UE::DMX::GDTF::FDMXGDTFMacroDMXStep::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFMacroDMXStep.h, строка 22 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFMacroDMXStep::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870643)

<a id="sym-870994"></a>

## UE::DMX::GDTF::FDMXGDTFMacroDMXValue::FDMXGDTFMacroDMXValue

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFMacroDMXValue.h, строка 17 · prototype

```
UE::DMX::GDTF::FDMXGDTFMacroDMXValue::FDMXGDTFMacroDMXValue(const TSharedRef<FDMXGDTFMacroDMXStep> & InMacroDMXStep)
```

[Разбор связанной реализации](symbols-0871.md#sym-870644)

<a id="sym-870995"></a>

## UE::DMX::GDTF::FDMXGDTFMacroDMXValue::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFMacroDMXValue.h, строка 20 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFMacroDMXValue::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "DMXValue". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает TEXT("DMXValue")
```

<a id="sym-870996"></a>

## UE::DMX::GDTF::FDMXGDTFMacroDMXValue::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFMacroDMXValue.h, строка 21 · prototype

```
void UE::DMX::GDTF::FDMXGDTFMacroDMXValue::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870645)

<a id="sym-870997"></a>

## UE::DMX::GDTF::FDMXGDTFMacroDMXValue::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFMacroDMXValue.h, строка 22 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFMacroDMXValue::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870646)

<a id="sym-870998"></a>

## UE::DMX::GDTF::FDMXGDTFMacroDMXValue::ResolveDMXChannel

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFMacroDMXValue.h, строка 35 · prototype

```
TSharedPtr<FDMXGDTFDMXChannel> UE::DMX::GDTF::FDMXGDTFMacroDMXValue::ResolveDMXChannel() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870647)

Комментарий исходника

```
Resolves the linked DMX channel. Returns the DMX channel, or nullptr if no DMX channel is linked
```

<a id="sym-870999"></a>

## UE::DMX::GDTF::FDMXGDTFSubchannelSet::FDMXGDTFSubchannelSet

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFSubchannelSet.h, строка 19 · prototype

```
UE::DMX::GDTF::FDMXGDTFSubchannelSet::FDMXGDTFSubchannelSet(const TSharedRef<FDMXGDTFChannelFunction> & InChannelFunction)
```

[Разбор связанной реализации](symbols-0871.md#sym-870648)

<a id="sym-871000"></a>

## UE::DMX::GDTF::FDMXGDTFSubchannelSet::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFSubchannelSet.h, строка 22 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFSubchannelSet::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "SubchannelSet". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает TEXT("SubchannelSet")
```

