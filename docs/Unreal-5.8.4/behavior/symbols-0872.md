# Записи 871001–872000

[По модулям](README.md) · [Предыдущий том](symbols-0871.md) · [Следующий том](symbols-0873.md)

<a id="sym-871001"></a>

## UE::DMX::GDTF::FDMXGDTFSubchannelSet::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFSubchannelSet.h, строка 23 · prototype

```
void UE::DMX::GDTF::FDMXGDTFSubchannelSet::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870649)

<a id="sym-871002"></a>

## UE::DMX::GDTF::FDMXGDTFSubchannelSet::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFSubchannelSet.h, строка 24 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFSubchannelSet::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870650)

<a id="sym-871003"></a>

## UE::DMX::GDTF::FDMXGDTFSubchannelSet::ResolveSubphysicalUnit

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFSubchannelSet.h, строка 46 · prototype

```
TSharedPtr<FDMXGDTFSubphysicalUnit> UE::DMX::GDTF::FDMXGDTFSubchannelSet::ResolveSubphysicalUnit() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870651)

Комментарий исходника

```
Resolves the linked subphysical unit. Returns the subphysical unit, or nullptr if no subphysical unit is linked
```

<a id="sym-871004"></a>

## UE::DMX::GDTF::FDMXGDTFSubchannelSet::ResolveDMXProfile

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/DMXModes/DMXGDTFSubchannelSet.h, строка 49 · prototype

```
TSharedPtr<FDMXGDTFDMXProfile> UE::DMX::GDTF::FDMXGDTFSubchannelSet::ResolveDMXProfile() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870652)

Комментарий исходника

```
Resolves the linked DMX profile. Returns the DMX profile, or nullptr if no DMX profile is linked
```

<a id="sym-871005"></a>

## UE::DMX::GDTF::FDMXGDTFFTPreset::FDMXGDTFFTPreset

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/FTPresets/DMXGDTFFTPreset.h, строка 16 · prototype

```
UE::DMX::GDTF::FDMXGDTFFTPreset::FDMXGDTFFTPreset(const TSharedRef<FDMXGDTFFixtureType> & InFixtureType)
```

[Разбор связанной реализации](symbols-0871.md#sym-870653)

<a id="sym-871006"></a>

## UE::DMX::GDTF::FDMXGDTFFTPreset::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/FTPresets/DMXGDTFFTPreset.h, строка 19 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFFTPreset::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "FTPreset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает TEXT("FTPreset")
```

<a id="sym-871007"></a>

## UE::DMX::GDTF::FDMXGDTFFTPreset::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/FTPresets/DMXGDTFFTPreset.h, строка 20 · prototype

```
void UE::DMX::GDTF::FDMXGDTFFTPreset::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870654)

<a id="sym-871008"></a>

## UE::DMX::GDTF::FDMXGDTFFTPreset::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/FTPresets/DMXGDTFFTPreset.h, строка 21 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFFTPreset::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870655)

<a id="sym-871009"></a>

## UE::DMX::GDTF::FDMXGDTFAxisGeometry::FDMXGDTFAxisGeometry

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFAxisGeometry.h, строка 16 · function

```
UE::DMX::GDTF::FDMXGDTFAxisGeometry::FDMXGDTFAxisGeometry(const TSharedRef<FDMXGDTFGeometryCollectBase> & InGeometryCollect)
```

AST · строки 16–18

```
17 Инициализирует — : FDMXGDTFGeometry(InGeometryCollect)
18 Пустое тело функции.
```

<a id="sym-871010"></a>

## UE::DMX::GDTF::FDMXGDTFAxisGeometry::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFAxisGeometry.h, строка 21 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFAxisGeometry::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Axis". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает TEXT("Axis")
```

<a id="sym-871011"></a>

## ENUM_RANGE_BY_COUNT

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFBeamGeometry.h, строка 25 · prototype

```
ENUM_RANGE_BY_COUNT(EDMXGDTFBeamGeometryLampType,EDMXGDTFBeamGeometryLampType::MaxEnumValue)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-871012"></a>

## ENUM_RANGE_BY_COUNT

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFBeamGeometry.h, строка 52 · prototype

```
ENUM_RANGE_BY_COUNT(EDMXGDTFBeamGeometryBeamType,EDMXGDTFBeamGeometryBeamType::MaxEnumValue)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-871013"></a>

## UE::DMX::GDTF::FDMXGDTFBeamGeometry::FDMXGDTFBeamGeometry

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFBeamGeometry.h, строка 67 · function

```
UE::DMX::GDTF::FDMXGDTFBeamGeometry::FDMXGDTFBeamGeometry(const TSharedRef<FDMXGDTFGeometryCollectBase> & InGeometryCollect)
```

AST · строки 67–69

```
68 Инициализирует — : FDMXGDTFGeometry(InGeometryCollect)
69 Пустое тело функции.
```

<a id="sym-871014"></a>

## UE::DMX::GDTF::FDMXGDTFBeamGeometry::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFBeamGeometry.h, строка 72 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFBeamGeometry::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Beam". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает TEXT("Beam")
```

<a id="sym-871015"></a>

## UE::DMX::GDTF::FDMXGDTFBeamGeometry::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFBeamGeometry.h, строка 73 · prototype

```
void UE::DMX::GDTF::FDMXGDTFBeamGeometry::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870656)

<a id="sym-871016"></a>

## UE::DMX::GDTF::FDMXGDTFBeamGeometry::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFBeamGeometry.h, строка 74 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFBeamGeometry::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870657)

<a id="sym-871017"></a>

## UE::DMX::GDTF::FDMXGDTFBeamGeometry::ResolveEmitterSpectrum

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFBeamGeometry.h, строка 131 · prototype

```
TSharedPtr<FDMXGDTFEmitter> UE::DMX::GDTF::FDMXGDTFBeamGeometry::ResolveEmitterSpectrum() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870658)

Комментарий исходника

```
Resolves the linked emitter spectrum. Returns the emitter spectrum, or nullptr if no emitter spectrum is linked
```

<a id="sym-871018"></a>

## UE::DMX::GDTF::FDMXGDTFDMXAddress::FDMXGDTFDMXAddress

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFDMXAddress.h, строка 12 · prototype

```
UE::DMX::GDTF::FDMXGDTFDMXAddress::FDMXGDTFDMXAddress()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-871019"></a>

## UE::DMX::GDTF::FDMXGDTFDMXAddress::FDMXGDTFDMXAddress

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFDMXAddress.h, строка 14 · function

```
UE::DMX::GDTF::FDMXGDTFDMXAddress::FDMXGDTFDMXAddress(int64 InAbsoluteAddress)
```

AST · строки 14–16

```
15 Инициализирует — : AbsoluteAddress(InAbsoluteAddress)
16 Пустое тело функции.
```

<a id="sym-871020"></a>

## UE::DMX::GDTF::FDMXGDTFDMXAddress::FDMXGDTFDMXAddress

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFDMXAddress.h, строка 18 · function

```
UE::DMX::GDTF::FDMXGDTFDMXAddress::FDMXGDTFDMXAddress(int32 InUniverse,int32 InChannel)
```

AST · строки 18–21

```
20 Записывает в AbsoluteAddress значение InUniverse * UniverseSize + InChannel - 1
```

<a id="sym-871021"></a>

## UE::DMX::GDTF::FDMXGDTFDMXAddress::GetUniverse

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFDMXAddress.h, строка 23 · function

```
int32 UE::DMX::GDTF::FDMXGDTFDMXAddress::GetUniverse() const
```

AST · строки 23–23

```
23 Возвращает AbsoluteAddress / UniverseSize
```

<a id="sym-871022"></a>

## UE::DMX::GDTF::FDMXGDTFDMXAddress::GetChannel

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFDMXAddress.h, строка 25 · function

```
int32 UE::DMX::GDTF::FDMXGDTFDMXAddress::GetChannel() const
```

AST · строки 25–25

```
25 Возвращает AbsoluteAddress % UniverseSize
```

<a id="sym-871023"></a>

## UE::DMX::GDTF::FDMXGDTFDisplayGeometry::FDMXGDTFDisplayGeometry

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFDisplayGeometry.h, строка 14 · function

```
UE::DMX::GDTF::FDMXGDTFDisplayGeometry::FDMXGDTFDisplayGeometry(const TSharedRef<FDMXGDTFGeometryCollectBase> & InGeometryCollect)
```

AST · строки 14–16

```
15 Инициализирует — : FDMXGDTFGeometry(InGeometryCollect)
16 Пустое тело функции.
```

<a id="sym-871024"></a>

## UE::DMX::GDTF::FDMXGDTFDisplayGeometry::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFDisplayGeometry.h, строка 19 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFDisplayGeometry::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Display". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает TEXT("Display")
```

<a id="sym-871025"></a>

## UE::DMX::GDTF::FDMXGDTFDisplayGeometry::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFDisplayGeometry.h, строка 20 · prototype

```
void UE::DMX::GDTF::FDMXGDTFDisplayGeometry::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870659)

<a id="sym-871026"></a>

## UE::DMX::GDTF::FDMXGDTFDisplayGeometry::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFDisplayGeometry.h, строка 21 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFDisplayGeometry::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870660)

<a id="sym-871027"></a>

## UE::DMX::GDTF::FDMXGDTFFilterBeamGeometry::FDMXGDTFFilterBeamGeometry

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFFilterBeamGeometry.h, строка 14 · function

```
UE::DMX::GDTF::FDMXGDTFFilterBeamGeometry::FDMXGDTFFilterBeamGeometry(const TSharedRef<FDMXGDTFGeometryCollectBase> & InGeometryCollect)
```

AST · строки 14–16

```
15 Инициализирует — : FDMXGDTFGeometry(InGeometryCollect)
16 Пустое тело функции.
```

<a id="sym-871028"></a>

## UE::DMX::GDTF::FDMXGDTFFilterBeamGeometry::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFFilterBeamGeometry.h, строка 19 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFFilterBeamGeometry::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "FilterBeam". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает TEXT("FilterBeam")
```

<a id="sym-871029"></a>

## UE::DMX::GDTF::FDMXGDTFFilterColorGeometry::FDMXGDTFFilterColorGeometry

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFFilterColorGeometry.h, строка 14 · function

```
UE::DMX::GDTF::FDMXGDTFFilterColorGeometry::FDMXGDTFFilterColorGeometry(const TSharedRef<FDMXGDTFGeometryCollectBase> & InGeometryCollect)
```

AST · строки 14–16

```
15 Инициализирует — : FDMXGDTFGeometry(InGeometryCollect)
16 Пустое тело функции.
```

<a id="sym-871030"></a>

## UE::DMX::GDTF::FDMXGDTFFilterColorGeometry::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFFilterColorGeometry.h, строка 19 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFFilterColorGeometry::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "FilterColor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает TEXT("FilterColor")
```

<a id="sym-871031"></a>

## UE::DMX::GDTF::FDMXGDTFFilterGoboGeometry::FDMXGDTFFilterGoboGeometry

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFFilterGoboGeometry.h, строка 14 · function

```
UE::DMX::GDTF::FDMXGDTFFilterGoboGeometry::FDMXGDTFFilterGoboGeometry(const TSharedRef<FDMXGDTFGeometryCollectBase> & InGeometryCollect)
```

AST · строки 14–16

```
15 Инициализирует — : FDMXGDTFGeometry(InGeometryCollect)
16 Пустое тело функции.
```

<a id="sym-871032"></a>

## UE::DMX::GDTF::FDMXGDTFFilterGoboGeometry::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFFilterGoboGeometry.h, строка 19 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFFilterGoboGeometry::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "FilterGobo". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает TEXT("FilterGobo")
```

<a id="sym-871033"></a>

## UE::DMX::GDTF::FDMXGDTFFilterShaperGeometry::FDMXGDTFFilterShaperGeometry

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFFilterShaperGeometry.h, строка 14 · function

```
UE::DMX::GDTF::FDMXGDTFFilterShaperGeometry::FDMXGDTFFilterShaperGeometry(const TSharedRef<FDMXGDTFGeometryCollectBase> & InGeometryCollect)
```

AST · строки 14–16

```
15 Инициализирует — : FDMXGDTFGeometry(InGeometryCollect)
16 Пустое тело функции.
```

<a id="sym-871034"></a>

## UE::DMX::GDTF::FDMXGDTFFilterShaperGeometry::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFFilterShaperGeometry.h, строка 19 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFFilterShaperGeometry::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "FilterShaper". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает TEXT("FilterShaper")
```

<a id="sym-871035"></a>

## UE::DMX::GDTF::FDMXGDTFGeometry::FDMXGDTFGeometry

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFGeometry.h, строка 21 · prototype

```
UE::DMX::GDTF::FDMXGDTFGeometry::FDMXGDTFGeometry(const TSharedRef<FDMXGDTFGeometryCollectBase> & InGeometryCollect)
```

[Разбор связанной реализации](symbols-0871.md#sym-870661)

<a id="sym-871036"></a>

## UE::DMX::GDTF::FDMXGDTFGeometry::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFGeometry.h, строка 24 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFGeometry::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Geometry". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает TEXT("Geometry")
```

<a id="sym-871037"></a>

## UE::DMX::GDTF::FDMXGDTFGeometry::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFGeometry.h, строка 25 · prototype

```
void UE::DMX::GDTF::FDMXGDTFGeometry::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870662)

<a id="sym-871038"></a>

## UE::DMX::GDTF::FDMXGDTFGeometry::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFGeometry.h, строка 26 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFGeometry::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870663)

<a id="sym-871039"></a>

## UE::DMX::GDTF::FDMXGDTFGeometry::FindGeometryByName

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFGeometry.h, строка 30 · prototype

```
TSharedPtr<FDMXGDTFGeometry> UE::DMX::GDTF::FDMXGDTFGeometry::FindGeometryByName(const TCHAR * InName) const
```

[Разбор связанной реализации](symbols-0871.md#sym-870664)

Комментарий исходника

```
~ Begin DMXGDTFGeometryCollectBase interface
```

<a id="sym-871040"></a>

## UE::DMX::GDTF::FDMXGDTFGeometry::ResolveModel

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFGeometry.h, строка 52 · prototype

```
TSharedPtr<FDMXGDTFModel> UE::DMX::GDTF::FDMXGDTFGeometry::ResolveModel() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870665)

Комментарий исходника

```
Resolves the linked model. Returns the model, or nullptr if no model is linked
```

<a id="sym-871041"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryBreak::FDMXGDTFGeometryBreak

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFGeometryBreak.h, строка 17 · prototype

```
UE::DMX::GDTF::FDMXGDTFGeometryBreak::FDMXGDTFGeometryBreak(const TSharedRef<FDMXGDTFGeometryReference> & InGeometryReference)
```

[Разбор связанной реализации](symbols-0871.md#sym-870666)

<a id="sym-871042"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryBreak::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFGeometryBreak.h, строка 20 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFGeometryBreak::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Break". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает TEXT("Break")
```

<a id="sym-871043"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryBreak::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFGeometryBreak.h, строка 21 · prototype

```
void UE::DMX::GDTF::FDMXGDTFGeometryBreak::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870667)

<a id="sym-871044"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryBreak::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFGeometryBreak.h, строка 22 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFGeometryBreak::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870668)

<a id="sym-871045"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryCollect::FDMXGDTFGeometryCollect

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFGeometryCollect.h, строка 19 · prototype

```
UE::DMX::GDTF::FDMXGDTFGeometryCollect::FDMXGDTFGeometryCollect(const TSharedRef<FDMXGDTFFixtureType> & InFixtureType)
```

[Разбор связанной реализации](symbols-0871.md#sym-870669)

<a id="sym-871046"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryCollect::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFGeometryCollect.h, строка 22 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFGeometryCollect::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Geometries". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает TEXT("Geometries")
```

<a id="sym-871047"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryCollect::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFGeometryCollect.h, строка 23 · prototype

```
void UE::DMX::GDTF::FDMXGDTFGeometryCollect::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870670)

<a id="sym-871048"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryCollect::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFGeometryCollect.h, строка 24 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFGeometryCollect::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870671)

<a id="sym-871049"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFGeometryCollectBase.h, строка 37 · prototype

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::GetXmlTag() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870672)

Комментарий исходника

```
~ Begin FDMXGDTFNode interface
```

<a id="sym-871050"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFGeometryCollectBase.h, строка 38 · prototype

```
void UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870673)

<a id="sym-871051"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFGeometryCollectBase.h, строка 39 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870674)

<a id="sym-871052"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::GetGeometriesRecursive

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFGeometryCollectBase.h, строка 97 · prototype

```
void UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::GetGeometriesRecursive(TArray<TSharedPtr<FDMXGDTFGeometry>> & OutGeometries,TArray<TSharedPtr<FDMXGDTFGeometryReference>> & OutGeometryReferences)
```

[Разбор связанной реализации](symbols-0871.md#sym-870675)

Комментарий исходника

```
Returns all child geometries. Does not include self.
```

<a id="sym-871053"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::FindGeometryByName

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFGeometryCollectBase.h, строка 100 · prototype

```
TSharedPtr<FDMXGDTFGeometry> UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::FindGeometryByName(const TCHAR * InName) const
```

[Разбор связанной реализации](symbols-0871.md#sym-870677)

Комментарий исходника

```
Finds the geometry by name.
```

<a id="sym-871054"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::FindGeometryReferenceByName

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFGeometryCollectBase.h, строка 103 · prototype

```
TSharedPtr<FDMXGDTFGeometryReference> UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::FindGeometryReferenceByName(const TCHAR * InName) const
```

[Разбор связанной реализации](symbols-0871.md#sym-870679)

Комментарий исходника

```
Finds geometry references by name.
```

<a id="sym-871055"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::ResolveGeometryLink

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFGeometryCollectBase.h, строка 111 · function

```
TSharedPtr<GeometryType> UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::ResolveGeometryLink(const FString & Link) const
```

AST · строки 111–138

```
113 Объявляет — TArray<FString> LinkArray;
114 Вызывает Link.ParseIntoArray(LinkArray, TEXT("."))
116 Объявляет — TSharedPtr<const FDMXGDTFGeometryCollectBase> NextGeometryCollect = StaticCastSharedRef<const FDMXGDTFGeometryCollectBase>(SharedThis(this));
117 Перебор — for (const FString& GeometryName : LinkArray)
119   Если (&LinkArray.Last() == &GeometryName)
121     Объявляет — TArray<TSharedPtr<GeometryType>> FinalGeometryArray;
122     Вызывает NextGeometryCollect->GetGeometriesOfType<GeometryType>(FinalGeometryArray)
123     Объявляет — const TSharedPtr<GeometryType>* GeometryPtr = Algo::FindBy(FinalGeometryArray, GeometryName, &GeometryType::Name);
124     Если (GeometryPtr)
126       Возвращает *GeometryPtr
130   Объявляет — const TSharedPtr<FDMXGDTFGeometry> Geometry = NextGeometryCollect->FindGeometryByName(*GeometryName);
131   Если (Geometry.IsValid())
133     Записывает в NextGeometryCollect значение StaticCastSharedPtr<const FDMXGDTFGeometryCollectBase>(Geometry)
137 Возвращает nullptr
```

<a id="sym-871056"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::GetGeometriesOfType

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFGeometryCollectBase.h, строка 148 · function

```
void UE::DMX::GDTF::FDMXGDTFGeometryCollectBase::GetGeometriesOfType(TArray<TSharedPtr<GeometryType>> & OutArray) const
```

AST · строки 148–229

```
150 Если (std::is_same_v<GeometryType, FDMXGDTFGeometry>)
152   Записывает в OutArray значение GeometryArray
154 Иначе
154   Если (std::is_same_v<GeometryType, FDMXGDTFAxisGeometry>)
156     Записывает в OutArray значение AxisArray
158   Иначе
158     Если (std::is_same_v<GeometryType, FDMXGDTFFilterBeamGeometry>)
160       Записывает в OutArray значение FilterBeamArray
162     Иначе
162       Если (std::is_same_v<GeometryType, FDMXGDTFFilterColorGeometry>)
164         Записывает в OutArray значение FilterColorArray
166       Иначе
166         Если (std::is_same_v<GeometryType, FDMXGDTFFilterGoboGeometry>)
168           Записывает в OutArray значение FilterGoboArray
170         Иначе
170           Если (std::is_same_v<GeometryType, FDMXGDTFFilterShaperGeometry>)
172             Записывает в OutArray значение FilterShaperArray
174           Иначе
174             Если (std::is_same_v<GeometryType, FDMXGDTFBeamGeometry>)
176               Записывает в OutArray значение BeamArray
178             Иначе
178               Если (std::is_same_v<GeometryType, FDMXGDTFMediaServerLayerGeometry>)
180                 Записывает в OutArray значение MediaServerLayerArray
182               Иначе
182                 Если (std::is_same_v<GeometryType, FDMXGDTFMediaServerCameraGeometry>)
184                   Записывает в OutArray значение MediaServerCameraArray
186                 Иначе
186                   Если (std::is_same_v<GeometryType, FDMXGDTFMediaServerMasterGeometry>)
188                     Записывает в OutArray значение MediaServerMasterArray
190                   Иначе
190                     Если (std::is_same_v<GeometryType, FDMXGDTFDisplayGeometry>)
192                       Записывает в OutArray значение DisplayArray
194                     Иначе
194                       Если (std::is_same_v<GeometryType, FDMXGDTFGeometryReference>)
196                         Записывает в OutArray значение GeometryReferenceArray
198                       Иначе
198                         Если (std::is_same_v<GeometryType, FDMXGDTFLaserGeometry>)
200                           Записывает в OutArray значение LaserArray
202                         Иначе
202                           Если (std::is_same_v<GeometryType, FDMXGDTFWiringObjectGeometry>)
204                             Записывает в OutArray значение WiringObjectArray
206                           Иначе
206                             Если (std::is_same_v<GeometryType, FDMXGDTFInventoryGeometry>)
208                               Записывает в OutArray значение InventoryArray
210                             Иначе
210                               Если (std::is_same_v<GeometryType, FDMXGDTFStructureGeometry>)
212                                 Записывает в OutArray значение StructureArray
214                               Иначе
214                                 Если (std::is_same_v<GeometryType, FDMXGDTFSupportGeometry>)
216                                   Записывает в OutArray значение SupportArray
218                                 Иначе
218                                   Если (std::is_same_v<GeometryType, FDMXGDTFMagnetGeometry>)
220                                     Записывает в OutArray значение MagnetArray
222                                   Иначе
224                                     Вызывает [] <bool SupportedType = false>() { static_assert(SupportedType, "Unsupported geometry type."); }()
```

<a id="sym-871057"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryReference::FDMXGDTFGeometryReference

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFGeometryReference.h, строка 23 · prototype

```
UE::DMX::GDTF::FDMXGDTFGeometryReference::FDMXGDTFGeometryReference(const TSharedRef<FDMXGDTFGeometryCollectBase> & InGeometryCollect)
```

[Разбор связанной реализации](symbols-0871.md#sym-870680)

<a id="sym-871058"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryReference::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFGeometryReference.h, строка 26 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFGeometryReference::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "GeometryReference". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает TEXT("GeometryReference")
```

<a id="sym-871059"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryReference::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFGeometryReference.h, строка 27 · prototype

```
void UE::DMX::GDTF::FDMXGDTFGeometryReference::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870681)

<a id="sym-871060"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryReference::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFGeometryReference.h, строка 28 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFGeometryReference::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870682)

<a id="sym-871061"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryReference::ResolveGeometry

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFGeometryReference.h, строка 63 · prototype

```
TSharedPtr<FDMXGDTFGeometry> UE::DMX::GDTF::FDMXGDTFGeometryReference::ResolveGeometry() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870683)

Комментарий исходника

```
Resolves the linked geometry. Returns the geometry, or nullptr if no geometry is linked
```

<a id="sym-871062"></a>

## UE::DMX::GDTF::FDMXGDTFGeometryReference::ResolveModel

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFGeometryReference.h, строка 66 · prototype

```
TSharedPtr<FDMXGDTFModel> UE::DMX::GDTF::FDMXGDTFGeometryReference::ResolveModel() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870684)

Комментарий исходника

```
Resolves the linked model. Returns the model, or nullptr if no model is linked
```

<a id="sym-871063"></a>

## UE::DMX::GDTF::FDMXGDTFInventoryGeometry::FDMXGDTFInventoryGeometry

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFInventoryGeometry.h, строка 14 · function

```
UE::DMX::GDTF::FDMXGDTFInventoryGeometry::FDMXGDTFInventoryGeometry(const TSharedRef<FDMXGDTFGeometryCollectBase> & InGeometryCollect)
```

AST · строки 14–16

```
15 Инициализирует — : FDMXGDTFGeometry(InGeometryCollect)
16 Пустое тело функции.
```

<a id="sym-871064"></a>

## UE::DMX::GDTF::FDMXGDTFInventoryGeometry::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFInventoryGeometry.h, строка 19 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFInventoryGeometry::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Inventory". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает TEXT("Inventory")
```

<a id="sym-871065"></a>

## UE::DMX::GDTF::FDMXGDTFInventoryGeometry::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFInventoryGeometry.h, строка 20 · prototype

```
void UE::DMX::GDTF::FDMXGDTFInventoryGeometry::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870685)

<a id="sym-871066"></a>

## UE::DMX::GDTF::FDMXGDTFInventoryGeometry::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFInventoryGeometry.h, строка 21 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFInventoryGeometry::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870686)

<a id="sym-871067"></a>

## ENUM_RANGE_BY_COUNT

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFLaserGeometry.h, строка 21 · prototype

```
ENUM_RANGE_BY_COUNT(EDMXLaserGeometryColorType,EDMXLaserGeometryColorType::MaxEnumValue)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-871068"></a>

## UE::DMX::GDTF::FDMXGDTFLaserGeometry::FDMXGDTFLaserGeometry

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFLaserGeometry.h, строка 33 · function

```
UE::DMX::GDTF::FDMXGDTFLaserGeometry::FDMXGDTFLaserGeometry(const TSharedRef<FDMXGDTFGeometryCollectBase> & InGeometryCollect)
```

AST · строки 33–35

```
34 Инициализирует — : FDMXGDTFGeometry(InGeometryCollect)
35 Пустое тело функции.
```

<a id="sym-871069"></a>

## UE::DMX::GDTF::FDMXGDTFLaserGeometry::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFLaserGeometry.h, строка 38 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFLaserGeometry::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Laser". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает TEXT("Laser")
```

<a id="sym-871070"></a>

## UE::DMX::GDTF::FDMXGDTFLaserGeometry::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFLaserGeometry.h, строка 39 · prototype

```
void UE::DMX::GDTF::FDMXGDTFLaserGeometry::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870687)

<a id="sym-871071"></a>

## UE::DMX::GDTF::FDMXGDTFLaserGeometry::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFLaserGeometry.h, строка 40 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFLaserGeometry::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870688)

<a id="sym-871072"></a>

## UE::DMX::GDTF::FDMXGDTFLaserGeometry::ResolveEmitter

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFLaserGeometry.h, строка 77 · prototype

```
TSharedPtr<FDMXGDTFEmitter> UE::DMX::GDTF::FDMXGDTFLaserGeometry::ResolveEmitter() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870689)

Комментарий исходника

```
Resolves the linked emitter. Returns the emitter, or nullptr if no emitter is linked
```

<a id="sym-871073"></a>

## UE::DMX::GDTF::FDMXGDTFLaserProtocol::FDMXGDTFLaserProtocol

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFLaserProtocol.h, строка 16 · prototype

```
UE::DMX::GDTF::FDMXGDTFLaserProtocol::FDMXGDTFLaserProtocol(const TSharedRef<FDMXGDTFLaserGeometry> & InLaserGeometry)
```

[Разбор связанной реализации](symbols-0871.md#sym-870690)

<a id="sym-871074"></a>

## UE::DMX::GDTF::FDMXGDTFLaserProtocol::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFLaserProtocol.h, строка 19 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFLaserProtocol::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Protocol". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает TEXT("Protocol")
```

<a id="sym-871075"></a>

## UE::DMX::GDTF::FDMXGDTFLaserProtocol::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFLaserProtocol.h, строка 20 · prototype

```
void UE::DMX::GDTF::FDMXGDTFLaserProtocol::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870691)

<a id="sym-871076"></a>

## UE::DMX::GDTF::FDMXGDTFLaserProtocol::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFLaserProtocol.h, строка 21 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFLaserProtocol::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870692)

<a id="sym-871077"></a>

## UE::DMX::GDTF::FDMXGDTFMagnetGeometry::FDMXGDTFMagnetGeometry

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFMagnetGeometry.h, строка 14 · function

```
UE::DMX::GDTF::FDMXGDTFMagnetGeometry::FDMXGDTFMagnetGeometry(const TSharedRef<FDMXGDTFGeometryCollectBase> & InGeometryCollect)
```

AST · строки 14–16

```
15 Инициализирует — : FDMXGDTFGeometry(InGeometryCollect)
16 Пустое тело функции.
```

<a id="sym-871078"></a>

## UE::DMX::GDTF::FDMXGDTFMagnetGeometry::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFMagnetGeometry.h, строка 19 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFMagnetGeometry::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Magnet". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает TEXT("Magnet")
```

<a id="sym-871079"></a>

## UE::DMX::GDTF::FDMXGDTFMediaServerCameraGeometry::FDMXGDTFMediaServerCameraGeometry

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFMediaServerCameraGeometry.h, строка 14 · function

```
UE::DMX::GDTF::FDMXGDTFMediaServerCameraGeometry::FDMXGDTFMediaServerCameraGeometry(const TSharedRef<FDMXGDTFGeometryCollectBase> & InGeometryCollect)
```

AST · строки 14–16

```
15 Инициализирует — : FDMXGDTFGeometry(InGeometryCollect)
16 Пустое тело функции.
```

<a id="sym-871080"></a>

## UE::DMX::GDTF::FDMXGDTFMediaServerLayerGeometry::FDMXGDTFMediaServerLayerGeometry

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFMediaServerLayerGeometry.h, строка 14 · function

```
UE::DMX::GDTF::FDMXGDTFMediaServerLayerGeometry::FDMXGDTFMediaServerLayerGeometry(const TSharedRef<FDMXGDTFGeometryCollectBase> & InGeometryCollect)
```

AST · строки 14–16

```
15 Инициализирует — : FDMXGDTFGeometry(InGeometryCollect)
16 Пустое тело функции.
```

<a id="sym-871081"></a>

## UE::DMX::GDTF::FDMXGDTFMediaServerLayerGeometry::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFMediaServerLayerGeometry.h, строка 19 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFMediaServerLayerGeometry::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "MediaServerLayer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает TEXT("MediaServerLayer")
```

<a id="sym-871082"></a>

## UE::DMX::GDTF::FDMXGDTFMediaServerMasterGeometry::FDMXGDTFMediaServerMasterGeometry

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFMediaServerMasterGeometry.h, строка 14 · function

```
UE::DMX::GDTF::FDMXGDTFMediaServerMasterGeometry::FDMXGDTFMediaServerMasterGeometry(const TSharedRef<FDMXGDTFGeometryCollectBase> & InGeometryCollect)
```

AST · строки 14–16

```
15 Инициализирует — : FDMXGDTFGeometry(InGeometryCollect)
16 Пустое тело функции.
```

<a id="sym-871083"></a>

## UE::DMX::GDTF::FDMXGDTFMediaServerMasterGeometry::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFMediaServerMasterGeometry.h, строка 19 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFMediaServerMasterGeometry::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "MediaServerMaster". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает TEXT("MediaServerMaster")
```

<a id="sym-871084"></a>

## ENUM_RANGE_BY_COUNT

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFStructureGeometry.h, строка 22 · prototype

```
ENUM_RANGE_BY_COUNT(EDMXGDTFStructureGeometryType,EDMXGDTFStructureGeometryType::MaxEnumValue)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-871085"></a>

## ENUM_RANGE_BY_COUNT

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFStructureGeometry.h, строка 35 · prototype

```
ENUM_RANGE_BY_COUNT(EDMXGDTFStructureGeometryCrossSectionType,EDMXGDTFStructureGeometryCrossSectionType::MaxEnumValue)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-871086"></a>

## UE::DMX::GDTF::FDMXGDTFStructureGeometry::FDMXGDTFStructureGeometry

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFStructureGeometry.h, строка 44 · function

```
UE::DMX::GDTF::FDMXGDTFStructureGeometry::FDMXGDTFStructureGeometry(const TSharedRef<FDMXGDTFGeometryCollectBase> & InGeometryCollect)
```

AST · строки 44–46

```
45 Инициализирует — : FDMXGDTFGeometry(InGeometryCollect)
46 Пустое тело функции.
```

<a id="sym-871087"></a>

## UE::DMX::GDTF::FDMXGDTFStructureGeometry::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFStructureGeometry.h, строка 49 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFStructureGeometry::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Structure". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает TEXT("Structure")
```

<a id="sym-871088"></a>

## UE::DMX::GDTF::FDMXGDTFStructureGeometry::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFStructureGeometry.h, строка 50 · prototype

```
void UE::DMX::GDTF::FDMXGDTFStructureGeometry::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870693)

<a id="sym-871089"></a>

## UE::DMX::GDTF::FDMXGDTFStructureGeometry::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFStructureGeometry.h, строка 51 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFStructureGeometry::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870694)

<a id="sym-871090"></a>

## UE::DMX::GDTF::FDMXGDTFStructureGeometry::ResolveLinkedGeometry

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFStructureGeometry.h, строка 73 · prototype

```
TSharedPtr<FDMXGDTFGeometry> UE::DMX::GDTF::FDMXGDTFStructureGeometry::ResolveLinkedGeometry() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870695)

Комментарий исходника

```
Resolves the linked geometry. Returns the geometry, or nullptr if no geometry is linked
```

<a id="sym-871091"></a>

## ENUM_RANGE_BY_COUNT

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFSupportGeometry.h, строка 21 · prototype

```
ENUM_RANGE_BY_COUNT(EDMXGDTFGeometrySupportType,EDMXGDTFGeometrySupportType::MaxEnumValue)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-871092"></a>

## UE::DMX::GDTF::FDMXGDTFSupportGeometry::FDMXGDTFSupportGeometry

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFSupportGeometry.h, строка 30 · function

```
UE::DMX::GDTF::FDMXGDTFSupportGeometry::FDMXGDTFSupportGeometry(const TSharedRef<FDMXGDTFGeometryCollectBase> & InGeometryCollect)
```

AST · строки 30–32

```
31 Инициализирует — : FDMXGDTFGeometry(InGeometryCollect)
32 Пустое тело функции.
```

<a id="sym-871093"></a>

## UE::DMX::GDTF::FDMXGDTFSupportGeometry::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFSupportGeometry.h, строка 35 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFSupportGeometry::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Support". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает TEXT("Support")
```

<a id="sym-871094"></a>

## UE::DMX::GDTF::FDMXGDTFSupportGeometry::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFSupportGeometry.h, строка 36 · prototype

```
void UE::DMX::GDTF::FDMXGDTFSupportGeometry::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870696)

<a id="sym-871095"></a>

## UE::DMX::GDTF::FDMXGDTFSupportGeometry::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFSupportGeometry.h, строка 37 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFSupportGeometry::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870697)

<a id="sym-871096"></a>

## ENUM_RANGE_BY_COUNT

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFWiringObjectGeometry.h, строка 32 · prototype

```
ENUM_RANGE_BY_COUNT(EDMXWiringObjectGeometryComponentType,EDMXWiringObjectGeometryComponentType::MaxEnumValue)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-871097"></a>

## ENUM_RANGE_BY_COUNT

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFWiringObjectGeometry.h, строка 47 · prototype

```
ENUM_RANGE_BY_COUNT(EDMXWiringObjectGeometryFuseRating,EDMXWiringObjectGeometryFuseRating::MaxEnumValue)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-871098"></a>

## ENUM_RANGE_BY_COUNT

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFWiringObjectGeometry.h, строка 61 · prototype

```
ENUM_RANGE_BY_COUNT(EDMXWiringObjectGeometryOrientation,EDMXWiringObjectGeometryOrientation::MaxEnumValue)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-871099"></a>

## UE::DMX::GDTF::FDMXGDTFWiringObjectGeometry::FDMXGDTFWiringObjectGeometry

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFWiringObjectGeometry.h, строка 72 · function

```
UE::DMX::GDTF::FDMXGDTFWiringObjectGeometry::FDMXGDTFWiringObjectGeometry(const TSharedRef<FDMXGDTFGeometryCollectBase> & InGeometryCollect)
```

AST · строки 72–74

```
73 Инициализирует — : FDMXGDTFGeometry(InGeometryCollect)
74 Пустое тело функции.
```

<a id="sym-871100"></a>

## UE::DMX::GDTF::FDMXGDTFWiringObjectGeometry::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFWiringObjectGeometry.h, строка 77 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFWiringObjectGeometry::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "WiringObject". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает TEXT("WiringObject")
```

<a id="sym-871101"></a>

## UE::DMX::GDTF::FDMXGDTFWiringObjectGeometry::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFWiringObjectGeometry.h, строка 78 · prototype

```
void UE::DMX::GDTF::FDMXGDTFWiringObjectGeometry::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870698)

<a id="sym-871102"></a>

## UE::DMX::GDTF::FDMXGDTFWiringObjectGeometry::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFWiringObjectGeometry.h, строка 79 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFWiringObjectGeometry::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870699)

<a id="sym-871103"></a>

## UE::DMX::GDTF::FDMXGDTFWiringObjectGeometry::ResolveModel

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFWiringObjectGeometry.h, строка 155 · prototype

```
TSharedPtr<FDMXGDTFModel> UE::DMX::GDTF::FDMXGDTFWiringObjectGeometry::ResolveModel() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870700)

Комментарий исходника

```
Resolves the linked model. Returns the model, or nullptr if no model is linked
```

<a id="sym-871104"></a>

## UE::DMX::GDTF::FDMXGDTFWiringObjectPinPatch::FDMXGDTFWiringObjectPinPatch

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFWiringObjectPinPatch.h, строка 19 · prototype

```
UE::DMX::GDTF::FDMXGDTFWiringObjectPinPatch::FDMXGDTFWiringObjectPinPatch(const TSharedRef<FDMXGDTFWiringObjectGeometry> & InWiringObjectGeometry)
```

[Разбор связанной реализации](symbols-0871.md#sym-870701)

<a id="sym-871105"></a>

## UE::DMX::GDTF::FDMXGDTFWiringObjectPinPatch::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFWiringObjectPinPatch.h, строка 22 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFWiringObjectPinPatch::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "PinPatch". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает TEXT("PinPatch")
```

<a id="sym-871106"></a>

## UE::DMX::GDTF::FDMXGDTFWiringObjectPinPatch::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFWiringObjectPinPatch.h, строка 23 · prototype

```
void UE::DMX::GDTF::FDMXGDTFWiringObjectPinPatch::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870702)

<a id="sym-871107"></a>

## UE::DMX::GDTF::FDMXGDTFWiringObjectPinPatch::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFWiringObjectPinPatch.h, строка 24 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFWiringObjectPinPatch::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870703)

<a id="sym-871108"></a>

## UE::DMX::GDTF::FDMXGDTFWiringObjectPinPatch::ResolveToWiringObject

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Geometries/DMXGDTFWiringObjectPinPatch.h, строка 40 · prototype

```
TSharedPtr<FDMXGDTFWiringObjectGeometry> UE::DMX::GDTF::FDMXGDTFWiringObjectPinPatch::ResolveToWiringObject() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870704)

Комментарий исходника

```
Resolves the linked to wiring object. Returns the to wiring object, or nullptr if no to wiring object is linked
```

<a id="sym-871109"></a>

## ENUM_RANGE_BY_COUNT

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Models/DMXGDTFModel.h, строка 38 · prototype

```
ENUM_RANGE_BY_COUNT(EDMXGDTFModelPrimitiveType,EDMXGDTFModelPrimitiveType::MaxEnumValue)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-871110"></a>

## UE::DMX::GDTF::FDMXGDTFModel::FDMXGDTFModel

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Models/DMXGDTFModel.h, строка 52 · prototype

```
UE::DMX::GDTF::FDMXGDTFModel::FDMXGDTFModel(const TSharedRef<FDMXGDTFFixtureType> & InFixtureType)
```

[Разбор связанной реализации](symbols-0871.md#sym-870705)

<a id="sym-871111"></a>

## UE::DMX::GDTF::FDMXGDTFModel::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Models/DMXGDTFModel.h, строка 55 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFModel::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Model". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает TEXT("Model")
```

<a id="sym-871112"></a>

## UE::DMX::GDTF::FDMXGDTFModel::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Models/DMXGDTFModel.h, строка 56 · prototype

```
void UE::DMX::GDTF::FDMXGDTFModel::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870706)

<a id="sym-871113"></a>

## UE::DMX::GDTF::FDMXGDTFModel::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Models/DMXGDTFModel.h, строка 57 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFModel::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870707)

<a id="sym-871114"></a>

## UE::DMX::GDTF::FDMXGDTFColorRenderingIndex::FDMXGDTFColorRenderingIndex

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFColorRenderingIndex.h, строка 16 · prototype

```
UE::DMX::GDTF::FDMXGDTFColorRenderingIndex::FDMXGDTFColorRenderingIndex(const TSharedRef<FDMXGDTFColorRenderingIndexGroup> & InColorRenderingIndexGroup)
```

[Разбор связанной реализации](symbols-0871.md#sym-870708)

<a id="sym-871115"></a>

## UE::DMX::GDTF::FDMXGDTFColorRenderingIndex::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFColorRenderingIndex.h, строка 19 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFColorRenderingIndex::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "CRI". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает TEXT("CRI")
```

<a id="sym-871116"></a>

## UE::DMX::GDTF::FDMXGDTFColorRenderingIndex::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFColorRenderingIndex.h, строка 20 · prototype

```
void UE::DMX::GDTF::FDMXGDTFColorRenderingIndex::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870709)

<a id="sym-871117"></a>

## UE::DMX::GDTF::FDMXGDTFColorRenderingIndex::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFColorRenderingIndex.h, строка 21 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFColorRenderingIndex::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870710)

<a id="sym-871118"></a>

## UE::DMX::GDTF::FDMXGDTFColorRenderingIndex::ParseCES

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFColorRenderingIndex.h, строка 38 · prototype

```
uint8 UE::DMX::GDTF::FDMXGDTFColorRenderingIndex::ParseCES(const FString & GDTFString) const
```

[Разбор связанной реализации](symbols-0871.md#sym-870711)

Комментарий исходника

```
Parses color sample from a GDTF string
```

<a id="sym-871119"></a>

## UE::DMX::GDTF::FDMXGDTFColorRenderingIndexGroup::FDMXGDTFColorRenderingIndexGroup

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFColorRenderingIndexGroup.h, строка 19 · prototype

```
UE::DMX::GDTF::FDMXGDTFColorRenderingIndexGroup::FDMXGDTFColorRenderingIndexGroup(const TSharedRef<FDMXGDTFPhysicalDescriptions> & InPhysicalDescriptions)
```

[Разбор связанной реализации](symbols-0871.md#sym-870712)

<a id="sym-871120"></a>

## UE::DMX::GDTF::FDMXGDTFColorRenderingIndexGroup::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFColorRenderingIndexGroup.h, строка 22 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFColorRenderingIndexGroup::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "CRIGroup". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает TEXT("CRIGroup")
```

<a id="sym-871121"></a>

## UE::DMX::GDTF::FDMXGDTFColorRenderingIndexGroup::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFColorRenderingIndexGroup.h, строка 23 · prototype

```
void UE::DMX::GDTF::FDMXGDTFColorRenderingIndexGroup::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870713)

<a id="sym-871122"></a>

## UE::DMX::GDTF::FDMXGDTFColorRenderingIndexGroup::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFColorRenderingIndexGroup.h, строка 24 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFColorRenderingIndexGroup::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870714)

<a id="sym-871123"></a>

## ENUM_RANGE_BY_COUNT

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFColorSpace.h, строка 30 · prototype

```
ENUM_RANGE_BY_COUNT(EDMXGDTFColorSpaceMode,EDMXGDTFColorSpaceMode::MaxEnumValue)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-871124"></a>

## UE::DMX::GDTF::FDMXGDTFColorSpace::FDMXGDTFColorSpace

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFColorSpace.h, строка 41 · prototype

```
UE::DMX::GDTF::FDMXGDTFColorSpace::FDMXGDTFColorSpace(const TSharedRef<FDMXGDTFPhysicalDescriptions> & InPhysicalDescriptions)
```

[Разбор связанной реализации](symbols-0871.md#sym-870715)

<a id="sym-871125"></a>

## UE::DMX::GDTF::FDMXGDTFColorSpace::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFColorSpace.h, строка 44 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFColorSpace::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "ColorSpace". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает TEXT("ColorSpace")
```

<a id="sym-871126"></a>

## UE::DMX::GDTF::FDMXGDTFColorSpace::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFColorSpace.h, строка 45 · prototype

```
void UE::DMX::GDTF::FDMXGDTFColorSpace::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870716)

<a id="sym-871127"></a>

## UE::DMX::GDTF::FDMXGDTFColorSpace::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFColorSpace.h, строка 46 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFColorSpace::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870717)

<a id="sym-871128"></a>

## UE::DMX::GDTF::FDMXGDTFDMXProfile::FDMXGDTFDMXProfile

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFDMXProfile.h, строка 19 · prototype

```
UE::DMX::GDTF::FDMXGDTFDMXProfile::FDMXGDTFDMXProfile(const TSharedRef<FDMXGDTFPhysicalDescriptions> & InPhysicalDescriptions)
```

[Разбор связанной реализации](symbols-0871.md#sym-870744)

<a id="sym-871129"></a>

## UE::DMX::GDTF::FDMXGDTFDMXProfile::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFDMXProfile.h, строка 22 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFDMXProfile::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "DMXProfile". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает TEXT("DMXProfile")
```

<a id="sym-871130"></a>

## UE::DMX::GDTF::FDMXGDTFDMXProfile::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFDMXProfile.h, строка 23 · prototype

```
void UE::DMX::GDTF::FDMXGDTFDMXProfile::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870745)

<a id="sym-871131"></a>

## UE::DMX::GDTF::FDMXGDTFDMXProfile::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFDMXProfile.h, строка 24 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFDMXProfile::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870746)

<a id="sym-871132"></a>

## UE::DMX::GDTF::FDMXGDTFDMXProfilePoint::FDMXGDTFDMXProfilePoint

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFDMXProfilePoint.h, строка 23 · prototype

```
UE::DMX::GDTF::FDMXGDTFDMXProfilePoint::FDMXGDTFDMXProfilePoint(const TSharedRef<FDMXGDTFDMXProfile> & InDMXProfile)
```

[Разбор связанной реализации](symbols-0871.md#sym-870747)

<a id="sym-871133"></a>

## UE::DMX::GDTF::FDMXGDTFDMXProfilePoint::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFDMXProfilePoint.h, строка 26 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFDMXProfilePoint::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Point". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает TEXT("Point")
```

<a id="sym-871134"></a>

## UE::DMX::GDTF::FDMXGDTFDMXProfilePoint::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFDMXProfilePoint.h, строка 27 · prototype

```
void UE::DMX::GDTF::FDMXGDTFDMXProfilePoint::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870748)

<a id="sym-871135"></a>

## UE::DMX::GDTF::FDMXGDTFDMXProfilePoint::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFDMXProfilePoint.h, строка 28 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFDMXProfilePoint::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870749)

<a id="sym-871136"></a>

## UE::DMX::GDTF::FDMXGDTFEmitter::FDMXGDTFEmitter

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFEmitter.h, строка 20 · prototype

```
UE::DMX::GDTF::FDMXGDTFEmitter::FDMXGDTFEmitter(const TSharedRef<FDMXGDTFPhysicalDescriptions> & InPhysicalDescriptions)
```

[Разбор связанной реализации](symbols-0871.md#sym-870718)

<a id="sym-871137"></a>

## UE::DMX::GDTF::FDMXGDTFEmitter::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFEmitter.h, строка 23 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFEmitter::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Emitter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает TEXT("Emitter")
```

<a id="sym-871138"></a>

## UE::DMX::GDTF::FDMXGDTFEmitter::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFEmitter.h, строка 24 · prototype

```
void UE::DMX::GDTF::FDMXGDTFEmitter::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870719)

<a id="sym-871139"></a>

## UE::DMX::GDTF::FDMXGDTFEmitter::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFEmitter.h, строка 25 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFEmitter::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870720)

<a id="sym-871140"></a>

## UE::DMX::GDTF::FDMXGDTFFilter::FDMXGDTFFilter

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFFilter.h, строка 20 · prototype

```
UE::DMX::GDTF::FDMXGDTFFilter::FDMXGDTFFilter(const TSharedRef<FDMXGDTFPhysicalDescriptions> & InPhysicalDescriptions)
```

[Разбор связанной реализации](symbols-0871.md#sym-870721)

<a id="sym-871141"></a>

## UE::DMX::GDTF::FDMXGDTFFilter::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFFilter.h, строка 23 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFFilter::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Filter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает TEXT("Filter")
```

<a id="sym-871142"></a>

## UE::DMX::GDTF::FDMXGDTFFilter::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFFilter.h, строка 24 · prototype

```
void UE::DMX::GDTF::FDMXGDTFFilter::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870722)

<a id="sym-871143"></a>

## UE::DMX::GDTF::FDMXGDTFFilter::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFFilter.h, строка 25 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFFilter::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870723)

<a id="sym-871144"></a>

## UE::DMX::GDTF::FDMXGDTFGamut::FDMXGDTFGamut

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFGamut.h, строка 19 · prototype

```
UE::DMX::GDTF::FDMXGDTFGamut::FDMXGDTFGamut(const TSharedRef<FDMXGDTFPhysicalDescriptions> & InPhysicalDescriptions)
```

[Разбор связанной реализации](symbols-0871.md#sym-870724)

<a id="sym-871145"></a>

## UE::DMX::GDTF::FDMXGDTFGamut::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFGamut.h, строка 22 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFGamut::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Gamut". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает TEXT("Gamut")
```

<a id="sym-871146"></a>

## UE::DMX::GDTF::FDMXGDTFGamut::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFGamut.h, строка 23 · prototype

```
void UE::DMX::GDTF::FDMXGDTFGamut::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870725)

<a id="sym-871147"></a>

## UE::DMX::GDTF::FDMXGDTFGamut::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFGamut.h, строка 24 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFGamut::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870726)

<a id="sym-871148"></a>

## UE::DMX::GDTF::FDMXGDTFGamut::ParsePoints

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFGamut.h, строка 38 · prototype

```
TArray<FDMXGDTFColorCIE1931xyY> UE::DMX::GDTF::FDMXGDTFGamut::ParsePoints(const FString & GDTFString) const
```

[Разбор связанной реализации](symbols-0871.md#sym-870727)

Комментарий исходника

```
Parses points from a GDTF string
```

<a id="sym-871149"></a>

## UE::DMX::GDTF::FDMXGDTFLegHeight::FDMXGDTFLegHeight

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFLegHeight.h, строка 16 · prototype

```
UE::DMX::GDTF::FDMXGDTFLegHeight::FDMXGDTFLegHeight(const TSharedRef<FDMXGDTFProperties> & InProperties)
```

[Разбор связанной реализации](symbols-0871.md#sym-870728)

<a id="sym-871150"></a>

## UE::DMX::GDTF::FDMXGDTFLegHeight::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFLegHeight.h, строка 19 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFLegHeight::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "LegHeight". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает TEXT("LegHeight")
```

<a id="sym-871151"></a>

## UE::DMX::GDTF::FDMXGDTFLegHeight::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFLegHeight.h, строка 20 · prototype

```
void UE::DMX::GDTF::FDMXGDTFLegHeight::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870729)

<a id="sym-871152"></a>

## UE::DMX::GDTF::FDMXGDTFLegHeight::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFLegHeight.h, строка 21 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFLegHeight::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870730)

<a id="sym-871153"></a>

## ENUM_RANGE_BY_COUNT

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFMeasurement.h, строка 26 · prototype

```
ENUM_RANGE_BY_COUNT(EDMXGDTFMeasurementInterpolationTo,EDMXGDTFMeasurementInterpolationTo::MaxEnumValue)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-871154"></a>

## UE::DMX::GDTF::FDMXGDTFMeasurementBase::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFMeasurement.h, строка 49 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFMeasurementBase::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Measurement". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает TEXT("Measurement")
```

<a id="sym-871155"></a>

## UE::DMX::GDTF::FDMXGDTFMeasurementBase::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFMeasurement.h, строка 50 · prototype

```
void UE::DMX::GDTF::FDMXGDTFMeasurementBase::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870731)

<a id="sym-871156"></a>

## UE::DMX::GDTF::FDMXGDTFMeasurementBase::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFMeasurement.h, строка 51 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFMeasurementBase::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870732)

<a id="sym-871157"></a>

## UE::DMX::GDTF::FDMXGDTFEmitterMeasurement::FDMXGDTFEmitterMeasurement

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFMeasurement.h, строка 78 · prototype

```
UE::DMX::GDTF::FDMXGDTFEmitterMeasurement::FDMXGDTFEmitterMeasurement(const TSharedRef<FDMXGDTFEmitter> & InEmitter)
```

[Разбор связанной реализации](symbols-0871.md#sym-870733)

<a id="sym-871158"></a>

## UE::DMX::GDTF::FDMXGDTFFilterMeasurement::FDMXGDTFFilterMeasurement

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFMeasurement.h, строка 89 · prototype

```
UE::DMX::GDTF::FDMXGDTFFilterMeasurement::FDMXGDTFFilterMeasurement(const TSharedRef<FDMXGDTFFilter> & InEmitter)
```

[Разбор связанной реализации](symbols-0871.md#sym-870734)

<a id="sym-871159"></a>

## UE::DMX::GDTF::FDMXGDTFMeasurementPoint::FDMXGDTFMeasurementPoint

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFMeasurementPoint.h, строка 21 · prototype

```
UE::DMX::GDTF::FDMXGDTFMeasurementPoint::FDMXGDTFMeasurementPoint(const TSharedRef<FDMXGDTFMeasurementBase> & InMeasurement)
```

[Разбор связанной реализации](symbols-0871.md#sym-870735)

<a id="sym-871160"></a>

## UE::DMX::GDTF::FDMXGDTFMeasurementPoint::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFMeasurementPoint.h, строка 24 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFMeasurementPoint::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "MeasurementPoint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает TEXT("MeasurementPoint")
```

<a id="sym-871161"></a>

## UE::DMX::GDTF::FDMXGDTFMeasurementPoint::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFMeasurementPoint.h, строка 25 · prototype

```
void UE::DMX::GDTF::FDMXGDTFMeasurementPoint::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870736)

<a id="sym-871162"></a>

## UE::DMX::GDTF::FDMXGDTFMeasurementPoint::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFMeasurementPoint.h, строка 26 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFMeasurementPoint::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870737)

<a id="sym-871163"></a>

## UE::DMX::GDTF::FDMXGDTFOperatingTemperature::FDMXGDTFOperatingTemperature

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFOperatingTemperature.h, строка 16 · prototype

```
UE::DMX::GDTF::FDMXGDTFOperatingTemperature::FDMXGDTFOperatingTemperature(const TSharedRef<FDMXGDTFProperties> & InProperties)
```

[Разбор связанной реализации](symbols-0871.md#sym-870738)

<a id="sym-871164"></a>

## UE::DMX::GDTF::FDMXGDTFOperatingTemperature::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFOperatingTemperature.h, строка 19 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFOperatingTemperature::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "OperatingTemperature". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает TEXT("OperatingTemperature")
```

<a id="sym-871165"></a>

## UE::DMX::GDTF::FDMXGDTFOperatingTemperature::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFOperatingTemperature.h, строка 20 · prototype

```
void UE::DMX::GDTF::FDMXGDTFOperatingTemperature::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870739)

<a id="sym-871166"></a>

## UE::DMX::GDTF::FDMXGDTFOperatingTemperature::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFOperatingTemperature.h, строка 21 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFOperatingTemperature::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870740)

<a id="sym-871167"></a>

## UE::DMX::GDTF::FDMXGDTFPhysicalDescriptions::FDMXGDTFPhysicalDescriptions

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFPhysicalDescriptions.h, строка 24 · prototype

```
UE::DMX::GDTF::FDMXGDTFPhysicalDescriptions::FDMXGDTFPhysicalDescriptions(const TSharedRef<FDMXGDTFFixtureType> & InFixtureType)
```

[Разбор связанной реализации](symbols-0871.md#sym-870741)

<a id="sym-871168"></a>

## UE::DMX::GDTF::FDMXGDTFPhysicalDescriptions::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFPhysicalDescriptions.h, строка 27 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFPhysicalDescriptions::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "PhysicalDescriptions". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает TEXT("PhysicalDescriptions")
```

<a id="sym-871169"></a>

## UE::DMX::GDTF::FDMXGDTFPhysicalDescriptions::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFPhysicalDescriptions.h, строка 28 · prototype

```
void UE::DMX::GDTF::FDMXGDTFPhysicalDescriptions::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870742)

<a id="sym-871170"></a>

## UE::DMX::GDTF::FDMXGDTFPhysicalDescriptions::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFPhysicalDescriptions.h, строка 29 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFPhysicalDescriptions::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870743)

<a id="sym-871171"></a>

## UE::DMX::GDTF::FDMXGDTFProperties::FDMXGDTFProperties

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFProperties.h, строка 23 · prototype

```
UE::DMX::GDTF::FDMXGDTFProperties::FDMXGDTFProperties(const TSharedRef<FDMXGDTFPhysicalDescriptions> & InPhysicalDescriptions)
```

[Разбор связанной реализации](symbols-0871.md#sym-870750)

<a id="sym-871172"></a>

## UE::DMX::GDTF::FDMXGDTFProperties::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFProperties.h, строка 26 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFProperties::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Properties". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает TEXT("Properties")
```

<a id="sym-871173"></a>

## UE::DMX::GDTF::FDMXGDTFProperties::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFProperties.h, строка 27 · prototype

```
void UE::DMX::GDTF::FDMXGDTFProperties::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870751)

<a id="sym-871174"></a>

## UE::DMX::GDTF::FDMXGDTFProperties::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFProperties.h, строка 28 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFProperties::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870752)

<a id="sym-871175"></a>

## UE::DMX::GDTF::FDMXGDTFWeight::FDMXGDTFWeight

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFWeight.h, строка 16 · prototype

```
UE::DMX::GDTF::FDMXGDTFWeight::FDMXGDTFWeight(const TSharedRef<FDMXGDTFProperties> & InProperties)
```

[Разбор связанной реализации](symbols-0871.md#sym-870753)

<a id="sym-871176"></a>

## UE::DMX::GDTF::FDMXGDTFWeight::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFWeight.h, строка 19 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFWeight::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Weight". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает TEXT("Weight")
```

<a id="sym-871177"></a>

## UE::DMX::GDTF::FDMXGDTFWeight::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFWeight.h, строка 20 · prototype

```
void UE::DMX::GDTF::FDMXGDTFWeight::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870754)

<a id="sym-871178"></a>

## UE::DMX::GDTF::FDMXGDTFWeight::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/PhysicalDescriptions/DMXGDTFWeight.h, строка 21 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFWeight::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870755)

<a id="sym-871179"></a>

## UE::DMX::GDTF::ArtNet::FDMXGDTFProtocolArtNet::FDMXGDTFProtocolArtNet

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/ArtNet/DMXGDTFProtocolArtNet.h, строка 20 · prototype

```
UE::DMX::GDTF::ArtNet::FDMXGDTFProtocolArtNet::FDMXGDTFProtocolArtNet(const TSharedRef<FDMXGDTFProtocols> & InProtocols)
```

[Разбор связанной реализации](symbols-0871.md#sym-870756)

<a id="sym-871180"></a>

## UE::DMX::GDTF::ArtNet::FDMXGDTFProtocolArtNet::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/ArtNet/DMXGDTFProtocolArtNet.h, строка 23 · function

```
const TCHAR * UE::DMX::GDTF::ArtNet::FDMXGDTFProtocolArtNet::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "FTRDM". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает TEXT("FTRDM")
```

<a id="sym-871181"></a>

## UE::DMX::GDTF::ArtNet::FDMXGDTFProtocolArtNet::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/ArtNet/DMXGDTFProtocolArtNet.h, строка 24 · prototype

```
void UE::DMX::GDTF::ArtNet::FDMXGDTFProtocolArtNet::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870757)

<a id="sym-871182"></a>

## UE::DMX::GDTF::ArtNet::FDMXGDTFProtocolArtNet::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/ArtNet/DMXGDTFProtocolArtNet.h, строка 25 · prototype

```
FXmlNode * UE::DMX::GDTF::ArtNet::FDMXGDTFProtocolArtNet::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870758)

<a id="sym-871183"></a>

## UE::DMX::GDTF::FDMXGDTFProtocolDMXMapBase::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/DMXGDTFProtocolDMXMap.h, строка 18 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFProtocolDMXMapBase::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Protocols". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает TEXT("Protocols")
```

<a id="sym-871184"></a>

## UE::DMX::GDTF::FDMXGDTFProtocolDMXMapBase::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/DMXGDTFProtocolDMXMap.h, строка 19 · prototype

```
void UE::DMX::GDTF::FDMXGDTFProtocolDMXMapBase::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870759)

<a id="sym-871185"></a>

## UE::DMX::GDTF::FDMXGDTFProtocolDMXMapBase::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/DMXGDTFProtocolDMXMap.h, строка 20 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFProtocolDMXMapBase::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870760)

<a id="sym-871186"></a>

## UE::DMX::GDTF::ArtNet::FDMXGDTFProtocolArtNetDMXMap::FDMXGDTFProtocolArtNetDMXMap

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/DMXGDTFProtocolDMXMap.h, строка 38 · prototype

```
UE::DMX::GDTF::ArtNet::FDMXGDTFProtocolArtNetDMXMap::FDMXGDTFProtocolArtNetDMXMap(const TSharedRef<ArtNet::FDMXGDTFProtocolArtNet> & InProtocolArtNet)
```

[Разбор связанной реализации](symbols-0871.md#sym-870761)

<a id="sym-871187"></a>

## UE::DMX::GDTF::SACN::FDMXGDTFProtocolSACNDMXMap::FDMXGDTFProtocolSACNDMXMap

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/DMXGDTFProtocolDMXMap.h, строка 52 · prototype

```
UE::DMX::GDTF::SACN::FDMXGDTFProtocolSACNDMXMap::FDMXGDTFProtocolSACNDMXMap(const TSharedRef<FDMXGDTFProtocolSACN> & InProtocolArtNet)
```

[Разбор связанной реализации](symbols-0871.md#sym-870762)

<a id="sym-871188"></a>

## UE::DMX::GDTF::FDMXGDTFProtocols::FDMXGDTFProtocols

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/DMXGDTFProtocols.h, строка 19 · prototype

```
UE::DMX::GDTF::FDMXGDTFProtocols::FDMXGDTFProtocols(const TSharedRef<FDMXGDTFFixtureType> & InFixtureType)
```

[Разбор связанной реализации](symbols-0871.md#sym-870763)

<a id="sym-871189"></a>

## UE::DMX::GDTF::FDMXGDTFProtocols::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/DMXGDTFProtocols.h, строка 22 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFProtocols::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Protocols". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает TEXT("Protocols")
```

<a id="sym-871190"></a>

## UE::DMX::GDTF::FDMXGDTFProtocols::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/DMXGDTFProtocols.h, строка 23 · prototype

```
void UE::DMX::GDTF::FDMXGDTFProtocols::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870764)

<a id="sym-871191"></a>

## UE::DMX::GDTF::FDMXGDTFProtocols::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/DMXGDTFProtocols.h, строка 24 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFProtocols::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870765)

<a id="sym-871192"></a>

## UE::DMX::GDTF::RDM::FDMXGDTFDMXPersonality::FDMXGDTFDMXPersonality

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/RDM/DMXGDTFDMXPersonality.h, строка 20 · prototype

```
UE::DMX::GDTF::RDM::FDMXGDTFDMXPersonality::FDMXGDTFDMXPersonality(const TSharedRef<FDMXGDTFSoftwareVersionID> & InSoftwareVersionID)
```

[Разбор связанной реализации](symbols-0871.md#sym-870766)

<a id="sym-871193"></a>

## UE::DMX::GDTF::RDM::FDMXGDTFDMXPersonality::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/RDM/DMXGDTFDMXPersonality.h, строка 23 · function

```
const TCHAR * UE::DMX::GDTF::RDM::FDMXGDTFDMXPersonality::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "DMXPersonality". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает TEXT("DMXPersonality")
```

<a id="sym-871194"></a>

## UE::DMX::GDTF::RDM::FDMXGDTFDMXPersonality::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/RDM/DMXGDTFDMXPersonality.h, строка 24 · prototype

```
void UE::DMX::GDTF::RDM::FDMXGDTFDMXPersonality::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870767)

<a id="sym-871195"></a>

## UE::DMX::GDTF::RDM::FDMXGDTFDMXPersonality::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/RDM/DMXGDTFDMXPersonality.h, строка 25 · prototype

```
FXmlNode * UE::DMX::GDTF::RDM::FDMXGDTFDMXPersonality::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870768)

<a id="sym-871196"></a>

## UE::DMX::GDTF::RDM::FDMXGDTFDMXPersonality::ResolveDMXMode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/RDM/DMXGDTFDMXPersonality.h, строка 35 · prototype

```
TSharedPtr<FDMXGDTFDMXMode> UE::DMX::GDTF::RDM::FDMXGDTFDMXPersonality::ResolveDMXMode() const
```

[Разбор связанной реализации](symbols-0871.md#sym-870769)

Комментарий исходника

```
Resolves the linked DMX mode. Returns the DMX mode, or nullptr if no DMX mode is linked.
```

<a id="sym-871197"></a>

## UE::DMX::GDTF::RDM::FDMXGDTFProtocolFTRDM::FDMXGDTFProtocolFTRDM

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/RDM/DMXGDTFProtocolFTRDM.h, строка 18 · prototype

```
UE::DMX::GDTF::RDM::FDMXGDTFProtocolFTRDM::FDMXGDTFProtocolFTRDM(const TSharedRef<FDMXGDTFProtocols> & InProtocols)
```

[Разбор связанной реализации](symbols-0871.md#sym-870770)

<a id="sym-871198"></a>

## UE::DMX::GDTF::RDM::FDMXGDTFProtocolFTRDM::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/RDM/DMXGDTFProtocolFTRDM.h, строка 21 · function

```
const TCHAR * UE::DMX::GDTF::RDM::FDMXGDTFProtocolFTRDM::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "FTRDM". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает TEXT("FTRDM")
```

<a id="sym-871199"></a>

## UE::DMX::GDTF::RDM::FDMXGDTFProtocolFTRDM::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/RDM/DMXGDTFProtocolFTRDM.h, строка 22 · prototype

```
void UE::DMX::GDTF::RDM::FDMXGDTFProtocolFTRDM::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870771)

<a id="sym-871200"></a>

## UE::DMX::GDTF::RDM::FDMXGDTFProtocolFTRDM::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/RDM/DMXGDTFProtocolFTRDM.h, строка 23 · prototype

```
FXmlNode * UE::DMX::GDTF::RDM::FDMXGDTFProtocolFTRDM::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870772)

<a id="sym-871201"></a>

## UE::DMX::GDTF::RDM::FDMXGDTFSoftwareVersionID::FDMXGDTFSoftwareVersionID

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/RDM/DMXGDTFSoftwareVersionID.h, строка 17 · prototype

```
UE::DMX::GDTF::RDM::FDMXGDTFSoftwareVersionID::FDMXGDTFSoftwareVersionID(const TSharedRef<FDMXGDTFProtocolFTRDM> & InProtocolRDM)
```

[Разбор связанной реализации](symbols-0871.md#sym-870773)

<a id="sym-871202"></a>

## UE::DMX::GDTF::RDM::FDMXGDTFSoftwareVersionID::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/RDM/DMXGDTFSoftwareVersionID.h, строка 20 · function

```
const TCHAR * UE::DMX::GDTF::RDM::FDMXGDTFSoftwareVersionID::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "SoftwareVersionID". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает TEXT("SoftwareVersionID")
```

<a id="sym-871203"></a>

## UE::DMX::GDTF::RDM::FDMXGDTFSoftwareVersionID::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/RDM/DMXGDTFSoftwareVersionID.h, строка 21 · prototype

```
void UE::DMX::GDTF::RDM::FDMXGDTFSoftwareVersionID::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870774)

<a id="sym-871204"></a>

## UE::DMX::GDTF::RDM::FDMXGDTFSoftwareVersionID::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/RDM/DMXGDTFSoftwareVersionID.h, строка 22 · prototype

```
FXmlNode * UE::DMX::GDTF::RDM::FDMXGDTFSoftwareVersionID::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870775)

<a id="sym-871205"></a>

## UE::DMX::GDTF::SACN::FDMXGDTFProtocolSACN::FDMXGDTFProtocolSACN

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/sACN/DMXGDTFProtocolSACN.h, строка 20 · prototype

```
UE::DMX::GDTF::SACN::FDMXGDTFProtocolSACN::FDMXGDTFProtocolSACN(const TSharedRef<FDMXGDTFProtocols> & InProtocols)
```

[Разбор связанной реализации](symbols-0871.md#sym-870776)

<a id="sym-871206"></a>

## UE::DMX::GDTF::SACN::FDMXGDTFProtocolSACN::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/sACN/DMXGDTFProtocolSACN.h, строка 23 · function

```
const TCHAR * UE::DMX::GDTF::SACN::FDMXGDTFProtocolSACN::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "sACN". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает TEXT("sACN")
```

<a id="sym-871207"></a>

## UE::DMX::GDTF::SACN::FDMXGDTFProtocolSACN::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/sACN/DMXGDTFProtocolSACN.h, строка 24 · prototype

```
void UE::DMX::GDTF::SACN::FDMXGDTFProtocolSACN::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870777)

<a id="sym-871208"></a>

## UE::DMX::GDTF::SACN::FDMXGDTFProtocolSACN::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Protocols/sACN/DMXGDTFProtocolSACN.h, строка 25 · prototype

```
FXmlNode * UE::DMX::GDTF::SACN::FDMXGDTFProtocolSACN::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870778)

<a id="sym-871209"></a>

## UE::DMX::GDTF::FDMXGDTFRevision::FDMXGDTFRevision

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Revisions/DMXGDTFRevision.h, строка 21 · prototype

```
UE::DMX::GDTF::FDMXGDTFRevision::FDMXGDTFRevision(const TSharedRef<FDMXGDTFFixtureType> & InFixtureType)
```

[Разбор связанной реализации](symbols-0871.md#sym-870779)

<a id="sym-871210"></a>

## UE::DMX::GDTF::FDMXGDTFRevision::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Revisions/DMXGDTFRevision.h, строка 24 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFRevision::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Revision". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает TEXT("Revision")
```

<a id="sym-871211"></a>

## UE::DMX::GDTF::FDMXGDTFRevision::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Revisions/DMXGDTFRevision.h, строка 25 · prototype

```
void UE::DMX::GDTF::FDMXGDTFRevision::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870780)

<a id="sym-871212"></a>

## UE::DMX::GDTF::FDMXGDTFRevision::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Revisions/DMXGDTFRevision.h, строка 26 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFRevision::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870781)

<a id="sym-871213"></a>

## UE::DMX::GDTF::FDMXGDTFRevision::ParseDateTime

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Revisions/DMXGDTFRevision.h, строка 46 · prototype

```
FDateTime UE::DMX::GDTF::FDMXGDTFRevision::ParseDateTime(const FString & GDTFString) const
```

[Разбор связанной реализации](symbols-0871.md#sym-870782)

Комментарий исходника

```
Parses a GDTF string as date time
```

<a id="sym-871214"></a>

## UE::DMX::GDTF::FDMXGDTFAnimationSystem::FDMXGDTFAnimationSystem

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Wheels/DMXGDTFAnimationSystem.h, строка 17 · prototype

```
UE::DMX::GDTF::FDMXGDTFAnimationSystem::FDMXGDTFAnimationSystem(const TSharedRef<FDMXGDTFWheelSlot> & InWheelSlot)
```

[Разбор связанной реализации](symbols-0871.md#sym-870783)

<a id="sym-871215"></a>

## UE::DMX::GDTF::FDMXGDTFAnimationSystem::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Wheels/DMXGDTFAnimationSystem.h, строка 20 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFAnimationSystem::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "AnimationSystem". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает TEXT("AnimationSystem")
```

<a id="sym-871216"></a>

## UE::DMX::GDTF::FDMXGDTFAnimationSystem::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Wheels/DMXGDTFAnimationSystem.h, строка 21 · prototype

```
void UE::DMX::GDTF::FDMXGDTFAnimationSystem::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870784)

<a id="sym-871217"></a>

## UE::DMX::GDTF::FDMXGDTFAnimationSystem::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Wheels/DMXGDTFAnimationSystem.h, строка 22 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFAnimationSystem::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870785)

<a id="sym-871218"></a>

## UE::DMX::GDTF::FDMXGDTFPrismFacet::FDMXGDTFPrismFacet

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Wheels/DMXGDTFPrismFacet.h, строка 19 · prototype

```
UE::DMX::GDTF::FDMXGDTFPrismFacet::FDMXGDTFPrismFacet(const TSharedRef<FDMXGDTFWheelSlot> & InWheelSlot)
```

[Разбор связанной реализации](symbols-0871.md#sym-870786)

<a id="sym-871219"></a>

## UE::DMX::GDTF::FDMXGDTFPrismFacet::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Wheels/DMXGDTFPrismFacet.h, строка 22 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFPrismFacet::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Facet". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает TEXT("Facet")
```

<a id="sym-871220"></a>

## UE::DMX::GDTF::FDMXGDTFPrismFacet::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Wheels/DMXGDTFPrismFacet.h, строка 23 · prototype

```
void UE::DMX::GDTF::FDMXGDTFPrismFacet::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870787)

<a id="sym-871221"></a>

## UE::DMX::GDTF::FDMXGDTFPrismFacet::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Wheels/DMXGDTFPrismFacet.h, строка 24 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFPrismFacet::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870788)

<a id="sym-871222"></a>

## UE::DMX::GDTF::FDMXGDTFWheel::FDMXGDTFWheel

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Wheels/DMXGDTFWheel.h, строка 20 · prototype

```
UE::DMX::GDTF::FDMXGDTFWheel::FDMXGDTFWheel(const TSharedRef<FDMXGDTFFixtureType> & InFixtureType)
```

[Разбор связанной реализации](symbols-0871.md#sym-870789)

<a id="sym-871223"></a>

## UE::DMX::GDTF::FDMXGDTFWheel::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Wheels/DMXGDTFWheel.h, строка 23 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFWheel::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Wheel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает TEXT("Wheel")
```

<a id="sym-871224"></a>

## UE::DMX::GDTF::FDMXGDTFWheel::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Wheels/DMXGDTFWheel.h, строка 24 · prototype

```
void UE::DMX::GDTF::FDMXGDTFWheel::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870790)

<a id="sym-871225"></a>

## UE::DMX::GDTF::FDMXGDTFWheel::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Wheels/DMXGDTFWheel.h, строка 25 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFWheel::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870791)

<a id="sym-871226"></a>

## UE::DMX::GDTF::FDMXGDTFWheelSlot::FDMXGDTFWheelSlot

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Wheels/DMXGDTFWheelSlot.h, строка 20 · prototype

```
UE::DMX::GDTF::FDMXGDTFWheelSlot::FDMXGDTFWheelSlot(const TSharedRef<FDMXGDTFWheel> & InWheel)
```

[Разбор связанной реализации](symbols-0871.md#sym-870792)

<a id="sym-871227"></a>

## UE::DMX::GDTF::FDMXGDTFWheelSlot::GetXmlTag

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Wheels/DMXGDTFWheelSlot.h, строка 23 · function

```
const TCHAR * UE::DMX::GDTF::FDMXGDTFWheelSlot::GetXmlTag() const
```

Возвращает результат TEXT с аргументами "Slot". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает TEXT("Slot")
```

<a id="sym-871228"></a>

## UE::DMX::GDTF::FDMXGDTFWheelSlot::Initialize

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Wheels/DMXGDTFWheelSlot.h, строка 24 · prototype

```
void UE::DMX::GDTF::FDMXGDTFWheelSlot::Initialize(const FXmlNode & XmlNode)
```

[Разбор связанной реализации](symbols-0871.md#sym-870793)

<a id="sym-871229"></a>

## UE::DMX::GDTF::FDMXGDTFWheelSlot::CreateXmlNode

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/Public/GDTF/Wheels/DMXGDTFWheelSlot.h, строка 25 · prototype

```
FXmlNode * UE::DMX::GDTF::FDMXGDTFWheelSlot::CreateXmlNode(FXmlNode & Parent)
```

[Разбор связанной реализации](symbols-0871.md#sym-870794)

<a id="sym-871230"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTFTests/Private/DMXGDTFTests.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY(LogDMXGDTFTests)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-871231"></a>

## UE::DMX::GDTF::FDMXGDTFTestFile::FDMXGDTFTestFile

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTFTests/Private/DMXGDTFTests.cpp, строка 30 · function

```
UE::DMX::GDTF::FDMXGDTFTestFile::FDMXGDTFTestFile(const FString & InFilename,const TArray64<uint8> & InData,const TSharedPtr<FXmlFile> & InXmlFile)
```

AST · строки 30–34

```
31 Инициализирует — : Filename(InFilename) , Data(InData) , XmlFile(InXmlFile)
34 Пустое тело функции.
```

<a id="sym-871232"></a>

## UE::DMX::GDTF::LoadGDTFFiles

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTFTests/Private/DMXGDTFTests.cpp, строка 41 · function

```
TArray<FDMXGDTFTestFile> UE::DMX::GDTF::LoadGDTFFiles(const FString & GDTFContentDir)
```

AST · строки 41–106

```
43 Объявляет — TArray<FString> GDTFFilenames;
44 Объявляет — constexpr bool bFiles = true;
45 Объявляет — constexpr bool bDirectories = false;
46 Вызывает IFileManager::Get().FindFiles(GDTFFilenames, *(GDTFContentDir / TEXT("*")), bFiles, bDirectories)
48 Вызывает GDTFFilenames.RemoveAll([](const FString& Filename) { return !Filename.EndsWith(TEXT(".gdtf")); })
53 Если (GDTFFilenames.IsEmpty())
55   Вызывает UE_LOGF(LogDMXGDTFTests, Warning, "No GDTF files are present in DMXGDTFTests plugin content. Cannot run tests without files.")
56   Вызывает UE_LOGF(LogDMXGDTFTests, Warning, "Put one or more GDTFs into the content folder of the DMXGDTF plugin to test specific GDTFs.")
59 Объявляет — TArray<FDMXGDTFTestFile> Files;
60 Перебор — for (const FString& GDTFFilename : GDTFFilenames)
62   Объявляет — TArray64<uint8> Buffer;
64   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
65   Объявляет — IFileHandle* FileHandle = PlatformFile.OpenRead(*(GDTFContentDir / GDTFFilename));
66   Если (ensureMsgf(FileHandle, TEXT("Cannot open file %s."), *(GDTFContentDir / GDTFFilename)))
68     Объявляет — int64 FileSize = FileHandle->Size();
69     Вызывает Buffer.SetNumUninitialized(FileSize, EAllowShrinking::No)
71     Если (!FileHandle->Read(Buffer.GetData(), FileSize))
73       Вызывает UE_LOGF(LogDMXGDTFTests, Warning, "Cannot open gdtf file '%ls', skipping file.", *GDTFFilename)
74       Переходит к следующей итерации — continue;
77     Объявляет — FDMXZipper Zip;
78     Если (!Zip.LoadFromData(Buffer))
80       Вызывает UE_LOGF(LogDMXGDTFTests, Warning, "Cannot unzip gdtf '%ls', skipping file.", *GDTFFilename)
81       Переходит к следующей итерации — continue;
84     Объявляет — TArray64<uint8> DescriptionXmlData;
85     Если (!Zip.GetFileContent(TEXT("description.xml"), DescriptionXmlData))
87       Вызывает UE_LOGF(LogDMXGDTFTests, Warning, "Cannot find description.xml in gdtf '%ls', skipping file.", *GDTFFilename)
88       Переходит к следующей итерации — continue;
91     Объявляет — FString DescriptionXmlString;
92     Вызывает FFileHelper::BufferToString(DescriptionXmlString, DescriptionXmlData.GetData(), DescriptionXmlData.Num())
94     Объявляет — const TSharedPtr<FXmlFile> XmlFile = MakeShared<FXmlFile>();
95     Если (!XmlFile->LoadFile(DescriptionXmlString, EConstructMethod::ConstructFromBuffer))
97       Вызывает UE_LOGF(LogDMXGDTFTests, Warning, "Cannot read description.xml in '%ls', skipping file.", *GDTFFilename)
98       Переходит к следующей итерации — continue;
101     Вызывает Files.Add(FDMXGDTFTestFile(GDTFFilename, Buffer, XmlFile))
105 Возвращает Files
```

<a id="sym-871233"></a>

## UE::DMX::GDTF::LoadGDTFFiles::__anond222dcf40102

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTFTests/Private/DMXGDTFTests.cpp, строка 49 · function

```
UE::DMX::GDTF::LoadGDTFFiles::__anond222dcf40102(const FString& Filename)
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — []
50 Возвращает !Filename.EndsWith(TEXT(".gdtf"))
```

<a id="sym-871234"></a>

## UE::DMX::GDTF::GenerateTarget

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTFTests/Private/DMXGDTFTests.cpp, строка 108 · function

```
void UE::DMX::GDTF::GenerateTarget(TArray<FDMXGDTFTestFile> & InOutFiles)
```

AST · строки 108–120

```
110 Вызывает UE_LOGF(LogDMXGDTFTests, Log, "Parsing GDTF files:")
111 Перебор — for (FDMXGDTFTestFile& File : InOutFiles)
113   Вызывает UE_LOGF(LogDMXGDTFTests, Log, "		* %ls", *File.Filename)
115   Объявляет — UDMXGDTF* GDTF = NewObject<UDMXGDTF>();
116   Вызывает GDTF->InitializeFromData(File.Data)
118   Записывает в File.XmlFile значение GDTF->ExportAsXml()
```

<a id="sym-871235"></a>

## UE::DMX::GDTF::LexicallyCompareMathObjects

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTFTests/Private/DMXGDTFTests.cpp, строка 123 · function

```
bool UE::DMX::GDTF::LexicallyCompareMathObjects(const FString & InSourceString,const FString & InTargetString,double Tolerance,bool & bOutEquals)
```

AST · строки 123–181

```
125 Записывает в bOutEquals значение true
126 Если (InSourceString.IsEmpty() || InTargetString.IsEmpty())
128   Возвращает false
132 Объявляет — FString CleanSourceString;
133 Объявляет — TArray<FString> MatrixSourceStringArray;
134 Вызывает InSourceString.ParseIntoArray(MatrixSourceStringArray, TEXT("}"))
135 Перебор — for (const FString& MatrixSourceString : MatrixSourceStringArray)
137   Обновляет CleanSourceString операцией += с MatrixSourceString.Replace(TEXT("{"), TEXT(""))
140 Объявляет — FString CleanTargetString;
141 Объявляет — TArray<FString> MatrixTargetStringArray;
142 Вызывает InTargetString.ParseIntoArray(MatrixTargetStringArray, TEXT("}"))
143 Перебор — for (const FString& MatrixTargetString : MatrixTargetStringArray)
145   Обновляет CleanTargetString операцией += с MatrixTargetString.Replace(TEXT("{"), TEXT(""))
148 Объявляет — TArray<FString> SourceStringArray;
149 Вызывает CleanSourceString.ParseIntoArray(SourceStringArray, TEXT(","))
151 Объявляет — TArray<FString> TargetStringArray;
152 Вызывает CleanTargetString.ParseIntoArray(TargetStringArray, TEXT(","))
153 Если (SourceStringArray.Num() != TargetStringArray.Num())
155   Вызывает UE_LOGF(LogDMXGDTFTests, Warning, "Number of components in possible vector do not match, source is '%ls' but target is '%ls'", *InSourceString, *InTargetString)
156   Записывает в bOutEquals значение false
157   Возвращает false
160 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < SourceStringArray.Num(); ComponentIndex++)
162   Объявляет — double SourceComponent;
163   Объявляет — double TargetComponent;
164   Если (LexTryParseString(SourceComponent, *SourceStringArray[ComponentIndex]) && LexTryParseString(TargetComponent, *TargetStringArray[ComponentIndex]))
167     Если (!FMath::IsNearlyEqual(SourceComponent, TargetComponent, Tolerance))
169       Записывает в bOutEquals значение false
170       Выходит из ближайшего цикла или switch — break;
173   Иначе
176     Возвращает false
180 Возвращает true
```

<a id="sym-871236"></a>

## UE::DMX::GDTF::CanOmitCollect

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTFTests/Private/DMXGDTFTests.cpp, строка 184 · function

```
bool UE::DMX::GDTF::CanOmitCollect(const FString & ParetNodeTag,const FString & CollectName)
```

AST · строки 184–195

```
186 Если (ParetNodeTag == TEXT("PhysicalDescriptions"))
188   Возвращает CollectName == TEXT("AdditionalColorSpaces") || CollectName == TEXT("Gamuts") || CollectName == TEXT("FTMacros")
194 Возвращает false
```

<a id="sym-871237"></a>

## UE::DMX::GDTF::CanOmitDerprecatedAttribute

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTFTests/Private/DMXGDTFTests.cpp, строка 197 · function

```
bool UE::DMX::GDTF::CanOmitDerprecatedAttribute(const FXmlNode * Node,const FXmlAttribute & Attribute)
```

AST · строки 197–208

```
199 Вызывает check(Node)
201 Если (Node->GetTag() == TEXT("DMXChannel") && Attribute.GetTag() == TEXT("Default"))
204   Возвращает true
207 Возвращает false
```

<a id="sym-871238"></a>

## UE::DMX::GDTF::CanOmitAttributeWithDefaultValue

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTFTests/Private/DMXGDTFTests.cpp, строка 211 · function

```
bool UE::DMX::GDTF::CanOmitAttributeWithDefaultValue(const FXmlNode * Node,const FXmlAttribute & Attribute)
```

AST · строки 211–300

```
213 Вызывает check(Node)
215 Объявляет — const auto AcceptOmittedDefault([Node, Attribute](const TCHAR* Tag, const TCHAR* AttributeName, const FString& DefaultValue) { if (Node->GetTag() == Tag) { const FXmlAttribute* AttributePtr = Algo::FindByPredicate(Node->GetAttributes(), [AttributeName](const FXmlAttribute& Attribute) { return Attribute.GetTag() == AttributeName; }); // Both omitting or setting the default value is ok. return !AttributePtr || AttributePtr->GetValue() == DefaultValue; } return false; });
230 Объявляет — const auto AcceptOmittedDefaults([Node, Attribute](const TCHAR* Tag, const TCHAR* AttributeName, const TArray<FString>& DefaultValues) { for (const FString& DefaultValue : DefaultValues) { if (Attribute.GetValue() == DefaultValue) { return true; } } return false; });
243 Если (AcceptOmittedDefault(TEXT("FixtureType"), TEXT("CanHaveChildren"), TEXT("Yes")))
245   Возвращает true
249 Если (AcceptOmittedDefaults(TEXT("ColorSpace"), TEXT("Name"), { TEXT("Default"), TEXT("") }))
251   Возвращает true
255 Если (AcceptOmittedDefault(TEXT("DMXMode"), TEXT("Description"), TEXT("")))
257   Возвращает true
261 Если (AcceptOmittedDefault(TEXT("ChannelFunction"), TEXT("ModeFrom"), TEXT("0/1")) || AcceptOmittedDefault(TEXT("ChannelFunction"), TEXT("ModeTo"), TEXT("0/1")) || AcceptOmittedDefault(TEXT("ChannelFunction"), TEXT("CustomName"), TEXT("")))
265   Возвращает true
269 Если (AcceptOmittedDefault(TEXT("ChannelSet"), TEXT("ModeFrom"), TEXT("0/1")) || AcceptOmittedDefault(TEXT("ChannelSet"), TEXT("ModeTo"), TEXT("0/1")))
272   Возвращает true
276 Если (AcceptOmittedDefaults(TEXT("Model"), TEXT("SVGOffsetX"), { TEXT("0"), TEXT("0.000000") }) || AcceptOmittedDefaults(TEXT("Model"), TEXT("SVGOffsetY"), { TEXT("0"), TEXT("0.000000") }) || AcceptOmittedDefaults(TEXT("Model"), TEXT("SVGSideOffsetX"), { TEXT("0"), TEXT("0.000000") }) || AcceptOmittedDefaults(TEXT("Model"), TEXT("SVGSideOffsetY"), { TEXT("0"), TEXT("0.000000") }) || AcceptOmittedDefaults(TEXT("Model"), TEXT("SVGFrontOffsetX"), { TEXT("0"), TEXT("0.000000") }) || AcceptOmittedDefaults(TEXT("Model"), TEXT("SVGFrontOffsetY"), { TEXT("0"), TEXT("0.000000") }))
283   Возвращает true
287 Если (AcceptOmittedDefaults(TEXT("Beam"), TEXT("ThrowRatio"), { TEXT("1"), TEXT("1.000000") }) || AcceptOmittedDefaults(TEXT("Beam"), TEXT("RectangleRatio"), { TEXT("1.7777"), TEXT("1.777700") }))
290   Возвращает true
294 Если (AcceptOmittedDefault(TEXT("Revision"), TEXT("ModifiedBy"), TEXT("")))
296   Возвращает true
299 Возвращает false
```

<a id="sym-871239"></a>

## UE::DMX::GDTF::CanOmitAttributeWithDefaultValue::__anond222dcf40202

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTFTests/Private/DMXGDTFTests.cpp, строка 216 · function

```
UE::DMX::GDTF::CanOmitAttributeWithDefaultValue::__anond222dcf40202(const TCHAR* Tag, const TCHAR* AttributeName, const FString& DefaultValue)
```

Лямбда AST · строки 216–228

```
215 Захват лямбды — [Node, Attribute]
217 Если (Node->GetTag() == Tag)
219   Объявляет — const FXmlAttribute* AttributePtr = Algo::FindByPredicate(Node->GetAttributes(), [AttributeName](const FXmlAttribute& Attribute) { return Attribute.GetTag() == AttributeName; });
225   Возвращает !AttributePtr || AttributePtr->GetValue() == DefaultValue
227 Возвращает false
```

<a id="sym-871240"></a>

## UE::DMX::GDTF::CanOmitAttributeWithDefaultValue::__anond222dcf40202::__anond222dcf40302

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTFTests/Private/DMXGDTFTests.cpp, строка 220 · function

```
UE::DMX::GDTF::CanOmitAttributeWithDefaultValue::__anond222dcf40202::__anond222dcf40302(const FXmlAttribute& Attribute)
```

Лямбда AST · строки 220–222

```
219 Захват лямбды — [AttributeName]
221 Возвращает Attribute.GetTag() == AttributeName
```

<a id="sym-871241"></a>

## UE::DMX::GDTF::CanOmitAttributeWithDefaultValue::__anond222dcf40402

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTFTests/Private/DMXGDTFTests.cpp, строка 231 · function

```
UE::DMX::GDTF::CanOmitAttributeWithDefaultValue::__anond222dcf40402(const TCHAR* Tag, const TCHAR* AttributeName, const TArray<FString>& DefaultValues)
```

Лямбда AST · строки 231–240

```
230 Захват лямбды — [Node, Attribute]
232 Перебор — for (const FString& DefaultValue : DefaultValues)
234   Если (Attribute.GetValue() == DefaultValue)
236     Возвращает true
239 Возвращает false
```

<a id="sym-871242"></a>

## UE::DMX::GDTF::LogChildCountMismatch

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTFTests/Private/DMXGDTFTests.cpp, строка 302 · function

```
void UE::DMX::GDTF::LogChildCountMismatch(const FString & SourceNodeTag,const FString & TargetNodeTag,const TArray<FXmlNode * > & SourceArray,const TArray<FXmlNode * > & TargetArray)
```

AST · строки 302–343

```
304 Если (!ensureMsgf(SourceNodeTag == TargetNodeTag, TEXT("Trying to log a mismatch in child count, but target nodes differ, source is '%s' and target '%s'"), *SourceNodeTag, *TargetNodeTag))
306   Завершает вызов без значения
309 Объявляет — TArray<const FXmlNode*> NodesOnlyPresentInSource;
310 Перебор — for (const FXmlNode* SourceChild : SourceArray)
312   Если (!CanOmitCollect(SourceNodeTag, SourceChild->GetTag()) && Algo::FindBy(TargetArray, SourceChild->GetTag(), &FXmlNode::GetTag) == nullptr)
315     Вызывает NodesOnlyPresentInSource.Add(SourceChild)
319 Объявляет — TArray<const FXmlNode*> NodesOnlyPresentInTarget;
320 Перебор — for (const FXmlNode* TargetChild : TargetArray)
322   Если (!CanOmitCollect(TargetNodeTag, TargetChild->GetTag()) && Algo::FindBy(SourceArray, TargetChild->GetTag(), &FXmlNode::GetTag) == nullptr)
325     Вызывает NodesOnlyPresentInTarget.Add(TargetChild)
329 Если (!NodesOnlyPresentInSource.IsEmpty() || !NodesOnlyPresentInTarget.IsEmpty())
331   Вызывает UE_LOGF(LogDMXGDTFTests, Warning, "Detected child count mismatch with source node '%ls' and target node '%ls':", *SourceNodeTag, *TargetNodeTag)
333   Перебор — for (const FXmlNode* PresentInSource : NodesOnlyPresentInSource)
335     Вызывает UE_LOGF(LogDMXGDTFTests, Warning, "XML node only present in source:     * %ls", *PresentInSource->GetTag())
338   Перебор — for (const FXmlNode* PresentInTarget : NodesOnlyPresentInTarget)
340     Вызывает UE_LOGF(LogDMXGDTFTests, Warning, "XML node only present in target:     * %ls", *PresentInTarget->GetTag())
```

<a id="sym-871243"></a>

## UE::DMX::GDTF::DiffEachChild

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTFTests/Private/DMXGDTFTests.cpp, строка 345 · function

```
bool UE::DMX::GDTF::DiffEachChild(const FXmlNode * SourceStartNode,const FXmlNode * TargetStartNode,TFunctionRef<bool (const FXmlNode *,const FXmlNode *)> DiffPredicate)
```

AST · строки 345–399

```
347 Вызывает check(SourceStartNode && TargetStartNode)
349 Операция — struct FChildGroup { TArray<FXmlNode*> SourceArray; TArray<FXmlNode*> TargetArray; }
355 Объявляет — TMap<FString, FChildGroup> TagToChildGroupMap;
356 Перебор — for (FXmlNode* SourceChild : SourceStartNode->GetChildrenNodes())
358   Вызывает TagToChildGroupMap.FindOrAdd(SourceChild->GetTag()).SourceArray.Add(SourceChild)
360 Перебор — for (FXmlNode* TargetChild : TargetStartNode->GetChildrenNodes())
362   Вызывает TagToChildGroupMap.FindOrAdd(TargetChild->GetTag()).TargetArray.Add(TargetChild)
366 Объявляет — static const TArray<FString> NodesWithoutImplementation = { TEXT("Connectors") };
367 Перебор — for (const FString& NodeWithoutImplementation : NodesWithoutImplementation)
369   Вызывает TagToChildGroupMap.Remove(NodeWithoutImplementation)
372 Объявляет — bool bSuccess = true;
373 Перебор — for (const TTuple<FString, FChildGroup>& TagToChildGroupPair : TagToChildGroupMap)
376   Если (TagToChildGroupPair.Value.SourceArray.Num() != TagToChildGroupPair.Value.TargetArray.Num())
378     Вызывает LogChildCountMismatch(SourceStartNode->GetTag(), TargetStartNode->GetTag(), TagToChildGroupPair.Value.SourceArray, TagToChildGroupPair.Value.TargetArray)
379     Записывает в bSuccess значение false
381     Переходит к следующей итерации — continue;
385   Цикл — for (int32 ChildIndex = 0; ChildIndex < TagToChildGroupPair.Value.SourceArray.Num(); ChildIndex++)
387     Вызывает check(TagToChildGroupPair.Value.SourceArray.IsValidIndex(ChildIndex) && TagToChildGroupPair.Value.TargetArray.IsValidIndex(ChildIndex))
389     Объявляет — FXmlNode* SourceChild = TagToChildGroupPair.Value.SourceArray[ChildIndex];
390     Объявляет — FXmlNode* TargetChild = TagToChildGroupPair.Value.TargetArray[ChildIndex];
392     Обновляет bSuccess операцией &= с DiffPredicate(SourceChild, TargetChild)
394     Обновляет bSuccess операцией &= с DiffEachChild(SourceChild, TargetChild, DiffPredicate)
398 Возвращает bSuccess
```

<a id="sym-871244"></a>

## UE::DMX::GDTF::DiffGDTFs

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTFTests/Private/DMXGDTFTests.cpp, строка 401 · function

```
bool UE::DMX::GDTF::DiffGDTFs(FDMXGDTFTestFile & Source,FDMXGDTFTestFile & Target,const FString & ExportDir)
```

AST · строки 401–506

```
403 Вызывает check(Source.Filename == Target.Filename && Source.XmlFile.IsValid() && Target.XmlFile.IsValid())
405 Объявляет — const FString Filename = Source.Filename;
406 Вызывает UE_LOGF(LogDMXGDTFTests, Log, "Testing GDTF file %ls", *Filename)
408 Объявляет — const FXmlNode* SourceRoot = Source.XmlFile->GetRootNode();
409 Объявляет — const FXmlNode* TargetRoot = Target.XmlFile->GetRootNode();
412 Если (SourceRoot->GetChildrenNodes().Num() != TargetRoot->GetChildrenNodes().Num())
414   Вызывает LogChildCountMismatch(TEXT("RootNode"), TEXT("RootNode"), SourceRoot->GetChildrenNodes(), TargetRoot->GetChildrenNodes())
418 Объявляет — const bool bSuccess = DiffEachChild(SourceRoot, TargetRoot, [](const FXmlNode* Source, const FXmlNode* Target) { check(Source && Target); // Same tags const FString SourceTag = Source->GetTag(); const FString TargetTag = Target->GetTag(); // Same attributes for (const FXmlAttribute& SourceAttribute : Source->GetAttributes()) { const FXmlAttribute* TargetAttributePtr = Algo::FindByPredicate(Target->GetAttributes(), [SourceAttribute](const FXmlAttribute& TargetAttribute) { return SourceAttribute.GetTag() == TargetAttribute.GetTag(); }); if (!TargetAttributePtr) { if (CanOmitDerprecatedAttribute(Source, SourceAttribute) || CanOmitAttributeWithDefaultValue(Source, SourceAttribute)) { return true; } else { UE_LOGF(LogDMXGDTFTests, Warning, "Cannot find attribute '%ls' in target with node '%ls'.", *SourceAttribute.GetTag(), *SourceTag); return false; } } // Equal strings if ((*TargetAttributePtr).GetValue() != SourceAttribute.GetValue()) { // Equal numerical values and n-dimensional vectors with tolerance bool bVectorsEqual = true; bool bMatricesEqual = true; constexpr double NumericalTolerance = 0.01; if (LexicallyCompareMathObjects(*SourceAttribute.GetValue(), *(*TargetAttributePtr).GetValue(), NumericalTolerance, bVectorsEqual)) { if (!bVectorsEqual) { UE_LOGF(LogDMXGDTFTests, Warning, "Source value is '%ls' but target value is '%ls' for attribute '%ls' in node '%ls'.", *SourceAttribute.GetValue(), *(*TargetAttributePtr).GetValue(), *SourceAttribute.GetTag(), *SourceTag); return false; } } else if(!CanOmitDerprecatedAttribute(Source, SourceAttribute) || !CanOmitAttributeWithDefaultValue(Target, *TargetAttributePtr)) { UE_LOGF(LogDMXGDTFTests, Warning, "Source value is '%ls' but target value is '%ls' for attribute '%ls' in node '%ls'.", *SourceAttribute.GetValue(), *(*TargetAttributePtr).GetValue(), *SourceAttribute.GetTag(), *SourceTag); return false; } } } for (const FXmlAttribute& TargetAttribute : Target->GetAttributes()) { const FXmlAttribute* SourceAttributePtr = Algo::FindByPredicate(Source->GetAttributes(), [TargetAttribute](const FXmlAttribute& SourceAttribute) { return TargetAttribute.GetTag() == SourceAttribute.GetTag(); }); if (!SourceAttributePtr && !CanOmitAttributeWithDefaultValue(Target, TargetAttribute)) { UE_LOGF(LogDMXGDTFTests, Warning, "Cannot find attribute '%ls' in source with node '%ls'. Maybe node initializer sets the wrong default.", *TargetAttribute.GetTag(), *TargetTag); return false; } // Value mismatch is already tested above } return true; });
490 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("DMXGDTF"));
491 Если (!ensureMsgf(Plugin, TEXT("Unexpected DMXGDTF plugin is not valid")))
493   Возвращает false
496 Объявляет — const FString PluginContentDir = Plugin->GetContentDir();
497 Если (!ensureMsgf(FPaths::DirectoryExists(PluginContentDir), TEXT("Cannot find content dir for test.")))
499   Возвращает false
502 Вызывает Source.XmlFile->Save(ExportDir + Source.Filename.RightPad(4) + TEXT("_Source.xml"))
503 Вызывает Target.XmlFile->Save(ExportDir + Target.Filename.RightPad(4) + TEXT("_Target.xml"))
505 Возвращает bSuccess
```

<a id="sym-871245"></a>

## UE::DMX::GDTF::DiffGDTFs::__anond222dcf40502

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTFTests/Private/DMXGDTFTests.cpp, строка 419 · function

```
UE::DMX::GDTF::DiffGDTFs::__anond222dcf40502(const FXmlNode* Source, const FXmlNode* Target)
```

Лямбда AST · строки 419–488

```
418 Захват лямбды — []
420 Вызывает check(Source && Target)
423 Объявляет — const FString SourceTag = Source->GetTag();
424 Объявляет — const FString TargetTag = Target->GetTag();
427 Перебор — for (const FXmlAttribute& SourceAttribute : Source->GetAttributes())
429   Объявляет — const FXmlAttribute* TargetAttributePtr = Algo::FindByPredicate(Target->GetAttributes(), [SourceAttribute](const FXmlAttribute& TargetAttribute) { return SourceAttribute.GetTag() == TargetAttribute.GetTag(); });
434   Если (!TargetAttributePtr)
436     Если (CanOmitDerprecatedAttribute(Source, SourceAttribute) || CanOmitAttributeWithDefaultValue(Source, SourceAttribute))
439       Возвращает true
441     Иначе
443       Вызывает UE_LOGF(LogDMXGDTFTests, Warning, "Cannot find attribute '%ls' in target with node '%ls'.", *SourceAttribute.GetTag(), *SourceTag)
444       Возвращает false
449   Если ((*TargetAttributePtr).GetValue() != SourceAttribute.GetValue())
452     Объявляет — bool bVectorsEqual = true;
453     Объявляет — bool bMatricesEqual = true;
454     Объявляет — constexpr double NumericalTolerance = 0.01;
455     Если (LexicallyCompareMathObjects(*SourceAttribute.GetValue(), *(*TargetAttributePtr).GetValue(), NumericalTolerance, bVectorsEqual))
457       Если (!bVectorsEqual)
459         Вызывает UE_LOGF(LogDMXGDTFTests, Warning, "Source value is '%ls' but target value is '%ls' for attribute '%ls' in node '%ls'.", *SourceAttribute.GetValue(), *(*TargetAttributePtr).GetValue(), *SourceAttribute.GetTag(), *SourceTag)
460         Возвращает false
463     Иначе
463       Если (!CanOmitDerprecatedAttribute(Source, SourceAttribute) || !CanOmitAttributeWithDefaultValue(Target, *TargetAttributePtr))
466         Вызывает UE_LOGF(LogDMXGDTFTests, Warning, "Source value is '%ls' but target value is '%ls' for attribute '%ls' in node '%ls'.", *SourceAttribute.GetValue(), *(*TargetAttributePtr).GetValue(), *SourceAttribute.GetTag(), *SourceTag)
467         Возвращает false
472 Перебор — for (const FXmlAttribute& TargetAttribute : Target->GetAttributes())
474   Объявляет — const FXmlAttribute* SourceAttributePtr = Algo::FindByPredicate(Source->GetAttributes(), [TargetAttribute](const FXmlAttribute& SourceAttribute) { return TargetAttribute.GetTag() == SourceAttribute.GetTag(); });
479   Если (!SourceAttributePtr && !CanOmitAttributeWithDefaultValue(Target, TargetAttribute))
481     Вызывает UE_LOGF(LogDMXGDTFTests, Warning, "Cannot find attribute '%ls' in source with node '%ls'. Maybe node initializer sets the wrong default.", *TargetAttribute.GetTag(), *TargetTag)
482     Возвращает false
487 Возвращает true
```

<a id="sym-871246"></a>

## UE::DMX::GDTF::DiffGDTFs::__anond222dcf40502::__anond222dcf40602

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTFTests/Private/DMXGDTFTests.cpp, строка 430 · function

```
UE::DMX::GDTF::DiffGDTFs::__anond222dcf40502::__anond222dcf40602(const FXmlAttribute& TargetAttribute)
```

Лямбда AST · строки 430–432

```
429 Захват лямбды — [SourceAttribute]
431 Возвращает SourceAttribute.GetTag() == TargetAttribute.GetTag()
```

<a id="sym-871247"></a>

## UE::DMX::GDTF::DiffGDTFs::__anond222dcf40502::__anond222dcf40702

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTFTests/Private/DMXGDTFTests.cpp, строка 475 · function

```
UE::DMX::GDTF::DiffGDTFs::__anond222dcf40502::__anond222dcf40702(const FXmlAttribute& SourceAttribute)
```

Лямбда AST · строки 475–477

```
474 Захват лямбды — [TargetAttribute]
476 Возвращает TargetAttribute.GetTag() == SourceAttribute.GetTag()
```

<a id="sym-871248"></a>

## UE::DMX::GDTF::FDMXGDTFAutomationTest::RunTest

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTFTests/Private/DMXGDTFTests.cpp, строка 508 · function

```
bool UE::DMX::GDTF::FDMXGDTFAutomationTest::RunTest(const FString & Parameters)
```

AST · строки 508–559

```
510 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("DMXGDTF"));
511 Если (!Plugin.IsValid())
513   Возвращает false
516 Объявляет — const FString PluginContentDir = Plugin->GetContentDir();
517 Если (!TestTrue("Cannot find content dir for test.", FPaths::DirectoryExists(PluginContentDir)))
519   Возвращает false
522 Объявляет — const TArray<FDMXGDTFTestFile> Files = LoadGDTFFiles(PluginContentDir);
523 Если (Files.IsEmpty())
525   Вызывает AddError(FString::Printf(TEXT("Cannot load GDTF files to run DMX GDTF Tests. See log for details.")))
527   Возвращает false
530 Объявляет — const FString ExportDir = PluginContentDir / TEXT("Results/");
531 Если (IFileManager::Get().DirectoryExists(*ExportDir))
533   Объявляет — constexpr bool bTree = true;
534   Вызывает IFileManager::Get().MakeDirectory(*ExportDir, bTree)
537 Объявляет — TArray<FDMXGDTFTestFile> Source = Files;
538 Объявляет — TArray<FDMXGDTFTestFile> Target = Files;
540 Вызывает GenerateTarget(Target)
542 Объявляет — int32 NumSuccessfulTests = 0;
543 Цикл — for (int32 FileIndex = 0; FileIndex < Source.Num(); FileIndex++)
545   Вызывает AddInfo(FString::Printf(TEXT("*** DMX GDTF Tests: Testing gdtf '%s' ***"), *Source[FileIndex].Filename))
546   Если (DiffGDTFs(Source[FileIndex], Target[FileIndex], ExportDir))
548     Операция — NumSuccessfulTests++
552 Объявляет — constexpr bool bCaptureStack = true;
553 Вызывает AddInfo(TEXT("************************************************************"))
554 Вызывает AddInfo(FString::Printf(TEXT("*** DMX GDTF Tests: Tested %i/%i gdtf files successfully ***"), NumSuccessfulTests, Source.Num()), bCaptureStack)
555 Вызывает AddInfo(FString::Printf(TEXT("*** DMX GDTF Tests: Test results are export to '%s'."), *ExportDir), bCaptureStack)
556 Вызывает AddInfo(TEXT("************************************************************"))
558 Возвращает NumSuccessfulTests == Source.Num()
```

<a id="sym-871249"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTFTests/Private/DMXGDTFTests.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDMXGDTFTests,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-871250"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXZip/Private/DMXZipLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(LogDMXZip,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-871251"></a>

## FDMXZipper::FDMXZipper

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXZip/Private/DMXZipper.cpp, строка 11 · function

```
FDMXZipper::FDMXZipper()
```

AST · строки 11–16

```
13 Записывает в SizeOfCentralDirectory значение 0
14 Записывает в OffsetOfCentralDirectory значение 0
15 Записывает в TotalNumberOfCentralDirectoryRecords значение 0
```

<a id="sym-871252"></a>

## FDMXZipper::LoadFromFile

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXZip/Private/DMXZipper.cpp, строка 18 · function

```
bool FDMXZipper::LoadFromFile(const FString & Filename)
```

AST · строки 18–29

```
21 Вызывает Reader.Empty()
23 Если (!FFileHelper::LoadFileToArray(Reader, *Filename))
25   Возвращает false
28 Возвращает Parse()
```

<a id="sym-871253"></a>

## FDMXZipper::LoadFromData

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXZip/Private/DMXZipper.cpp, строка 31 · function

```
bool FDMXZipper::LoadFromData(const TArray64<uint8> & Data)
```

AST · строки 31–39

```
34 Вызывает Reader.Empty()
36 Вызывает Reader.Append(Data)
38 Возвращает Parse()
```

<a id="sym-871254"></a>

## FDMXZipper::SaveToFile

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXZip/Private/DMXZipper.cpp, строка 41 · function

```
bool FDMXZipper::SaveToFile(const FString & Filename)
```

AST · строки 41–50

```
43 Объявляет — TArray64<uint8> Data;
44 Если (GetData(Data))
46   Возвращает FFileHelper::SaveArrayToFile(Data, *Filename)
49 Возвращает false
```

<a id="sym-871255"></a>

## FDMXZipper::GetData

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXZip/Private/DMXZipper.cpp, строка 52 · function

```
bool FDMXZipper::GetData(TArray64<uint8> & OutData)
```

AST · строки 52–94

```
54 Объявляет — FArrayWriter Writer;
56 Записывает в OffsetOfCentralDirectory значение 0
57 Записывает в SizeOfCentralDirectory значение 0
58 Записывает в TotalNumberOfCentralDirectoryRecords значение 0
60 Перебор — for (const TPair<FString, TPair<TArray64<uint8>, bool>>& Pair : NewFilesToShouldCompressMap)
62   Объявляет — const bool bFileAdded = AddFileInternal(Writer, Pair.Key, Pair.Value.Key, Pair.Value.Value);
63   Если (!bFileAdded)
65     Вызывает UE_LOGF(LogDMXZip, Error, "Cannot save Zip. File '%ls' added no longer exists on disk!", *Pair.Key)
66     Возвращает false
70 Перебор — for (const TPair<FString, uint32>& Pair : OffsetsMap)
73   Если (NewFilesToShouldCompressMap.Contains(Pair.Key))
75     Переходит к следующей итерации — continue;
77   Объявляет — TArray64<uint8> Data;
78   Если (!GetFileContent(Pair.Key, Data))
80     Вызывает UE_LOGF(LogDMXZip, Error, "Cannot save Zip.Failed to read File '%ls' from Zip when saving it.", *Pair.Key)
81     Возвращает false
84   Если (!AddFileInternal(Writer, Pair.Key, Data, true))
86     Возвращает false
90 Вызывает AddEndOfCentralDirectory(Writer)
92 Записывает в OutData значение Writer
93 Возвращает true
```

<a id="sym-871256"></a>

## FDMXZipper::GetFiles

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXZip/Private/DMXZipper.cpp, строка 96 · function

```
TArray<FString> FDMXZipper::GetFiles() const
```

AST · строки 96–101

```
98 Объявляет — TArray<FString> Files;
99 Вызывает OffsetsMap.GetKeys(Files)
100 Возвращает Files
```

<a id="sym-871257"></a>

## FDMXZipper::AddFile

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXZip/Private/DMXZipper.cpp, строка 103 · function

```
void FDMXZipper::AddFile(const FString & RelativeFilePathAndName,const TArray64<uint8> & Data,const bool bCompress)
```

Передаёт управление NewFilesToShouldCompressMap.Add с аргументами RelativeFilePathAndName, { Data, bCompress }. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает NewFilesToShouldCompressMap.Add(RelativeFilePathAndName, { Data, bCompress })
```

<a id="sym-871258"></a>

## FDMXZipper::GetFileContent

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXZip/Private/DMXZipper.cpp, строка 108 · function

```
bool FDMXZipper::GetFileContent(const FString & Filename,TArray64<uint8> & OutData)
```

AST · строки 108–162

```
110 Объявляет — uint32* Offset = OffsetsMap.Find(Filename);
111 Если (!Offset)
113   Возвращает false
116 Объявляет — constexpr uint64 LocalEntryMinSize = 30;
118 Если (*Offset + LocalEntryMinSize > Reader.Num())
120   Возвращает false
123 Объявляет — uint16 Compression = 0;
124 Объявляет — uint32 CompressedSize;
125 Объявляет — uint32 UncompressedSize = 0;
126 Объявляет — uint16 FilenameLen = 0;
127 Объявляет — uint16 ExtraFieldLen = 0;
130 Вызывает Reader.Seek(*Offset + 8)
131 Операция — Reader << Compression
133 Вызывает Reader.Seek(*Offset + 18)
134 Операция — Reader << CompressedSize
135 Операция — Reader << UncompressedSize
136 Операция — Reader << FilenameLen
137 Операция — Reader << ExtraFieldLen
139 Если (*Offset + LocalEntryMinSize + FilenameLen + ExtraFieldLen + CompressedSize > Reader.Num())
141   Возвращает false
144 Если (Compression == 8)
146   Вызывает OutData.AddUninitialized(UncompressedSize)
147   Если (!FCompression::UncompressMemory(NAME_Zlib, OutData.GetData(), UncompressedSize, Reader.GetData() + *Offset + LocalEntryMinSize + FilenameLen + ExtraFieldLen, CompressedSize, COMPRESS_NoFlags, -15))
149     Возвращает false
152 Иначе
152   Если (Compression == 0 && CompressedSize == UncompressedSize)
154     Вызывает OutData.Append(Reader.GetData() + *Offset + LocalEntryMinSize + FilenameLen + ExtraFieldLen, UncompressedSize)
156   Иначе
158     Возвращает false
161 Возвращает true
```

<a id="sym-871259"></a>

## FDMXZipper::FDMXScopedUnzipToTempFile::FDMXScopedUnzipToTempFile

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXZip/Private/DMXZipper.cpp, строка 164 · function

```
FDMXZipper::FDMXScopedUnzipToTempFile::FDMXScopedUnzipToTempFile(const TSharedRef<FDMXZipper> & DMXZipper,const FString & FilenameInZip)
```

Границы Ctags · строки 164–180

```
166 Если (!ensureAlwaysMsgf(DMXZipper->GetFiles().Contains(FilenameInZip), TEXT("Tried to unzip '%s', but zip does not contain the file."), *FilenameInZip))
168   Завершает вызов без значения
170 Объявляет — TArray64<uint8> FileData;
171 Если (!ensureAlwaysMsgf(DMXZipper->GetFileContent(FilenameInZip, FileData), TEXT("Tried to unzip '%s', but zip does not contain the file."), *FilenameInZip))
173   Завершает вызов без значения
176 Объявляет — const FString Directory = FPaths::EngineIntermediateDir() / TEXT("DMX_Temp");
177 Записывает в TempFilePathAndName значение FPaths::ConvertRelativePathToFull(Directory / FilenameInZip)
179 Вызывает FFileHelper::SaveArrayToFile(FileData, *TempFilePathAndName)
```

<a id="sym-871260"></a>

## FDMXZipper::FDMXScopedUnzipToTempFile::~FDMXScopedUnzipToTempFile

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXZip/Private/DMXZipper.cpp, строка 182 · function

```
FDMXZipper::FDMXScopedUnzipToTempFile::~FDMXScopedUnzipToTempFile()
```

Границы Ctags · строки 182–190

```
185 Объявляет — IFileManager& FileManager = IFileManager::Get();
186 Объявляет — constexpr bool bRequireExists = true;
187 Объявляет — constexpr bool bEvenIfReadOnly = false;
188 Объявляет — constexpr bool bQuiet = true;
189 Вызывает ensureAlwaysMsgf(FileManager.Delete(*TempFilePathAndName, bRequireExists, bEvenIfReadOnly, bQuiet), TEXT("Unexpected failed to delete temp file when using FDMXScopedUnzipToTempFile"))
```

<a id="sym-871261"></a>

## FDMXZipper::AddFileInternal

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXZip/Private/DMXZipper.cpp, строка 192 · function

```
bool FDMXZipper::AddFileInternal(FArrayWriter & Writer,const FString & Path,const TArray64<uint8> & Data,const bool bCompress)
```

AST · строки 192–283

```
194 Объявляет — constexpr uint16 DeflateMode = 8;
196 Объявляет — uint32 LocalFileHeaderSignature = 0x04034b50;
197 Объявляет — uint16 VersionNeededToExtract = 0;
198 Объявляет — uint16 GeneralPurposeFlags = 0;
199 Объявляет — uint16 CompressionMethod = bCompress ? DeflateMode : 0;
200 Объявляет — uint16 FileLastModificationTime = 0;
201 Объявляет — uint16 FileLastModificationDate = 0;
202 Объявляет — uint32 Crc = FCrc::MemCrc32(Data.GetData(), Data.Num(), 0);
203 Объявляет — uint32 CompressedSize = Data.Num();
204 Объявляет — uint32 UncompressedSize = Data.Num();
205 Объявляет — uint16 FilenameLength = FCStringUtf8::Strlen(reinterpret_cast<UTF8CHAR*>(TCHAR_TO_UTF8(*Path)));
206 Объявляет — uint16 ExtraFieldLength = 0;
208 Объявляет — TArray64<uint8> CompressedData;
210 Если (bCompress)
212   Объявляет — int32 CompressionBounds = FCompression::CompressMemoryBound(NAME_Zlib, Data.Num());
213   Вызывает CompressedData.AddUninitialized(CompressionBounds)
214   Если (!FCompression::CompressMemory(NAME_Zlib, CompressedData.GetData(), CompressionBounds, Data.GetData(), Data.Num(), COMPRESS_NoFlags, -15))
216     Возвращает false
218   Записывает в CompressedSize значение CompressionBounds
221 Объявляет — uint32 LocalFileEntrySize = 30 + FilenameLength + (bCompress ? CompressedSize : Data.Num());
223 Вызывает Writer.InsertZeroed(OffsetOfCentralDirectory, LocalFileEntrySize)
224 Вызывает Writer.Seek(OffsetOfCentralDirectory)
226 Операция — Writer << LocalFileHeaderSignature
227 Операция — Writer << VersionNeededToExtract
228 Операция — Writer << GeneralPurposeFlags
229 Операция — Writer << CompressionMethod
230 Операция — Writer << FileLastModificationTime
231 Операция — Writer << FileLastModificationDate
232 Операция — Writer << Crc
233 Операция — Writer << CompressedSize
234 Операция — Writer << UncompressedSize
235 Операция — Writer << FilenameLength
236 Операция — Writer << ExtraFieldLength
238 Вызывает Writer.Serialize(TCHAR_TO_UTF8(*Path), FilenameLength)
240 Если (bCompress)
242   Вызывает Writer.Serialize(CompressedData.GetData(), CompressedSize)
244 Иначе
246   Вызывает Writer.Serialize(const_cast<uint8*>(Data.GetData()), Data.Num())
249 Вызывает Writer.InsertZeroed(OffsetOfCentralDirectory + LocalFileEntrySize + SizeOfCentralDirectory, 46 + FilenameLength)
250 Вызывает Writer.Seek(OffsetOfCentralDirectory + LocalFileEntrySize + SizeOfCentralDirectory)
252 Объявляет — uint32 CentralDirectoryFileHeaderSignature = 0x02014b50;
253 Объявляет — uint16 VersionMadeBy = 0;
254 Объявляет — uint16 FileCommentLength = 0;
255 Объявляет — uint16 DiskNumberWhereFileStarts = 0;
256 Объявляет — uint16 InternalFileAttributes = 0;
257 Объявляет — uint32 ExternalFileAttributes = 0;
259 Операция — Writer << CentralDirectoryFileHeaderSignature
260 Операция — Writer << VersionMadeBy
261 Операция — Writer << VersionNeededToExtract
262 Операция — Writer << GeneralPurposeFlags
263 Операция — Writer << CompressionMethod
264 Операция — Writer << FileLastModificationTime
265 Операция — Writer << FileLastModificationDate
266 Операция — Writer << Crc
267 Операция — Writer << CompressedSize
268 Операция — Writer << UncompressedSize
269 Операция — Writer << FilenameLength
270 Операция — Writer << ExtraFieldLength
271 Операция — Writer << FileCommentLength
272 Операция — Writer << DiskNumberWhereFileStarts
273 Операция — Writer << InternalFileAttributes
274 Операция — Writer << ExternalFileAttributes
275 Операция — Writer << OffsetOfCentralDirectory
276 Вызывает Writer.Serialize(TCHAR_TO_UTF8(*Path), FilenameLength)
278 Обновляет OffsetOfCentralDirectory операцией += с LocalFileEntrySize
279 Обновляет SizeOfCentralDirectory операцией += с 46 + FilenameLength
280 Операция — TotalNumberOfCentralDirectoryRecords++
282 Возвращает true
```

<a id="sym-871262"></a>

## FDMXZipper::AddEndOfCentralDirectory

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXZip/Private/DMXZipper.cpp, строка 285 · function

```
void FDMXZipper::AddEndOfCentralDirectory(FArrayWriter & Writer)
```

AST · строки 285–300

```
287 Объявляет — uint32 EndOfCentralDirectoryRecordSignature = 0x06054b50;
288 Объявляет — uint16 NumberOfThisDisk = 0;
289 Объявляет — uint16 DiskWhereCentralDirectoryStarts = 0;
290 Объявляет — uint16 CommentLength = 0;
292 Операция — Writer << EndOfCentralDirectoryRecordSignature
293 Операция — Writer << NumberOfThisDisk
294 Операция — Writer << DiskWhereCentralDirectoryStarts
295 Операция — Writer << TotalNumberOfCentralDirectoryRecords
296 Операция — Writer << TotalNumberOfCentralDirectoryRecords
297 Операция — Writer << SizeOfCentralDirectory
298 Операция — Writer << OffsetOfCentralDirectory
299 Операция — Writer << CommentLength
```

<a id="sym-871263"></a>

## FDMXZipper::Parse

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXZip/Private/DMXZipper.cpp, строка 302 · function

```
bool FDMXZipper::Parse()
```

AST · строки 302–392

```
305 Вызывает Reader.Seek(0)
306 Вызывает OffsetsMap.Empty()
307 Вызывает NewFilesToShouldCompressMap.Empty()
310 Объявляет — TArray<uint8> Magic;
311 Объявляет — bool bIndexFound = false;
312 Объявляет — int64 Index = 0;
313 Цикл — for (Index = Reader.Num() - 1; Index >= 0; Index--)
315   Вызывает Magic.Insert(Reader[Index], 0)
316   Если (Magic.Num() == 4)
318     Если (Magic[0] == 0x50 && Magic[1] == 0x4b && Magic[2] == 0x05 && Magic[3] == 0x06)
320       Записывает в bIndexFound значение true
321       Выходит из ближайшего цикла или switch — break;
323     Вызывает Magic.Pop()
327 Если (!bIndexFound)
329   Возвращает false
332 Объявляет — uint16 DiskEntries = 0;
333 Объявляет — uint16 TotalEntries = 0;
334 Объявляет — uint32 ReaderSizeOfCentralDirectory = 0;
335 Объявляет — uint32 ReaderOffsetOfCentralDirectory = 0;
336 Объявляет — uint16 CommentLen = 0;
338 Объявляет — constexpr uint64 TrailerMinSize = 22;
339 Объявляет — constexpr uint64 CentralDirectoryMinSize = 46;
341 Если (Index + TrailerMinSize > Reader.Num())
343   Возвращает false
347 Вызывает Reader.Seek(Index + 8)
348 Операция — Reader << DiskEntries
349 Операция — Reader << TotalEntries
350 Операция — Reader << ReaderSizeOfCentralDirectory
351 Операция — Reader << ReaderOffsetOfCentralDirectory
352 Операция — Reader << CommentLen
354 Объявляет — uint16 ReaderTotalNumberOfCentralDirectoryRecords = FMath::Min(DiskEntries, TotalEntries);
356 Цикл — for (uint16 DirectoryIndex = 0; DirectoryIndex < ReaderTotalNumberOfCentralDirectoryRecords; DirectoryIndex++)
358   Если (ReaderTotalNumberOfCentralDirectoryRecords + CentralDirectoryMinSize > Reader.Num())
360     Возвращает false
363   Объявляет — uint16 FilenameLen = 0;
364   Объявляет — uint16 ExtraFieldLen = 0;
365   Объявляет — uint16 EntryCommentLen = 0;
366   Объявляет — uint32 EntryOffset = 0;
369   Вызывает Reader.Seek(ReaderOffsetOfCentralDirectory + 28)
370   Операция — Reader << FilenameLen
371   Операция — Reader << ExtraFieldLen
372   Операция — Reader << EntryCommentLen
374   Вызывает Reader.Seek(ReaderOffsetOfCentralDirectory + 42)
375   Операция — Reader << EntryOffset
377   Если (ReaderOffsetOfCentralDirectory + CentralDirectoryMinSize + FilenameLen + ExtraFieldLen + EntryCommentLen > Reader.Num())
379     Возвращает false
382   Объявляет — TArray64<uint8> FilenameBytes;
383   Вызывает FilenameBytes.Append(Reader.GetData() + ReaderOffsetOfCentralDirectory + CentralDirectoryMinSize, FilenameLen)
384   Вызывает FilenameBytes.Add(0)
386   Вызывает OffsetsMap.Add(UTF8_TO_TCHAR(FilenameBytes.GetData()), EntryOffset)
388   Обновляет ReaderOffsetOfCentralDirectory операцией += с CentralDirectoryMinSize + FilenameLen + ExtraFieldLen + EntryCommentLen
391 Возвращает true
```

<a id="sym-871264"></a>

## FDMXZipper::FDMXZipper

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXZip/Public/DMXZipper.h, строка 42 · prototype

```
FDMXZipper::FDMXZipper()
```

[Разбор связанной реализации](symbols-0872.md#sym-871251)

Комментарий исходника

```
Constructor
```

<a id="sym-871265"></a>

## FDMXZipper::LoadFromFile

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXZip/Public/DMXZipper.h, строка 45 · prototype

```
bool FDMXZipper::LoadFromFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-0872.md#sym-871252)

Комментарий исходника

```
Loads the specified zip file
```

<a id="sym-871266"></a>

## FDMXZipper::LoadFromData

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXZip/Public/DMXZipper.h, строка 48 · prototype

```
bool FDMXZipper::LoadFromData(const TArray64<uint8> & Data)
```

[Разбор связанной реализации](symbols-0872.md#sym-871253)

Комментарий исходника

```
Loads the data as zip file
```

<a id="sym-871267"></a>

## FDMXZipper::SaveToFile

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXZip/Public/DMXZipper.h, строка 51 · prototype

```
bool FDMXZipper::SaveToFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-0872.md#sym-871254)

Комментарий исходника

```
Saves the zip to specified Filename
```

<a id="sym-871268"></a>

## FDMXZipper::GetData

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXZip/Public/DMXZipper.h, строка 54 · prototype

```
bool FDMXZipper::GetData(TArray64<uint8> & OutData)
```

[Разбор связанной реализации](symbols-0872.md#sym-871255)

Комментарий исходника

```
Gets the zip as data. Returns true on success
```

<a id="sym-871269"></a>

## FDMXZipper::GetFiles

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXZip/Public/DMXZipper.h, строка 57 · prototype

```
TArray<FString> FDMXZipper::GetFiles() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871256)

Комментарий исходника

```
Returns the File Names in the Zip. Note, may contain relative paths
```

<a id="sym-871270"></a>

## FDMXZipper::AddFile

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXZip/Public/DMXZipper.h, строка 68 · prototype

```
void FDMXZipper::AddFile(const FString & RelativeFilePathAndName,const TArray64<uint8> & Data,const bool bCompress=false)
```

[Разбор связанной реализации](symbols-0872.md#sym-871257)

Комментарий исходника

```
Adds a file to the Zip at its Relative File Path and Name.
Note, files added this way need to exist on disk until SaveToFile is called.

Examples:
AddFile("hello/world.txt", { 'A', 'B', 'C' });
AddFile("test001", { '0', '1', '2', '3', 'X' }, false);
AddFile("a/b/c/d/e/test002", { 80, 90, 100, 110, 111, 112, 113 });
```

<a id="sym-871271"></a>

## FDMXZipper::GetFileContent

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXZip/Public/DMXZipper.h, строка 71 · prototype

```
bool FDMXZipper::GetFileContent(const FString & Filename,TArray64<uint8> & OutData)
```

[Разбор связанной реализации](symbols-0872.md#sym-871258)

Комментарий исходника

```
Gets the Data of a File in the Zip
```

<a id="sym-871272"></a>

## FDMXZipper::FDMXScopedUnzipToTempFile::FDMXScopedUnzipToTempFile

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXZip/Public/DMXZipper.h, строка 76 · prototype

```
FDMXZipper::FDMXScopedUnzipToTempFile::FDMXScopedUnzipToTempFile(const TSharedRef<FDMXZipper> & DMXZipper,const FString & FilenameInZip)
```

[Разбор связанной реализации](symbols-0872.md#sym-871259)

<a id="sym-871273"></a>

## FDMXZipper::FDMXScopedUnzipToTempFile::~FDMXScopedUnzipToTempFile

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXZip/Public/DMXZipper.h, строка 77 · prototype

```
FDMXZipper::FDMXScopedUnzipToTempFile::~FDMXScopedUnzipToTempFile()
```

[Разбор связанной реализации](symbols-0872.md#sym-871260)

<a id="sym-871274"></a>

## FDMXZipper::AddFileInternal

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXZip/Public/DMXZipper.h, строка 85 · prototype

```
bool FDMXZipper::AddFileInternal(FArrayWriter & Writer,const FString & Path,const TArray64<uint8> & Data,const bool bCompress=true)
```

[Разбор связанной реализации](symbols-0872.md#sym-871261)

Комментарий исходника

```
Writes a zipped File to the array writer
```

<a id="sym-871275"></a>

## FDMXZipper::AddEndOfCentralDirectory

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXZip/Public/DMXZipper.h, строка 88 · prototype

```
void FDMXZipper::AddEndOfCentralDirectory(FArrayWriter & Writer)
```

[Разбор связанной реализации](symbols-0872.md#sym-871262)

Комментарий исходника

```
Adds an End of Central Directory entry to the zip
```

<a id="sym-871276"></a>

## FDMXZipper::Parse

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXZip/Public/DMXZipper.h, строка 91 · prototype

```
bool FDMXZipper::Parse()
```

[Разбор связанной реализации](symbols-0872.md#sym-871263)

Комментарий исходника

```
Parses the Zip File
```

<a id="sym-871277"></a>

## IDMXMVRFixtureActorInterface::OnMVRGetSupportedDMXAttributes

Plugins/VirtualProduction/DMX/DMXModularFeatures/Source/DMXFixtureActorInterface/Public/DMXMVRFixtureActorInterface.h, строка 33 · prototype

```
void IDMXMVRFixtureActorInterface::OnMVRGetSupportedDMXAttributes(TArray<FName> & OutAttributeNames,TArray<FName> & OutMatrixAttributeNames) const
```

Явное объявление · строки 33–33

```
33 Событие IDMXMVRFixtureActorInterface::OnMVRGetSupportedDMXAttributes допускает переопределение в Blueprint. Нативная точка реализации — OnMVRGetSupportedDMXAttributes_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-871278"></a>

## DMXPixelMappingVS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Shaders/Private/DMXPixelMapping.usf, строка 13 · function

```
OutputVS DMXPixelMappingVS(InputVS IN)
```

AST · строки 13–21

```
15 Объявляет — OutputVS OUT;
18 Вызывает DrawRectangleForPixelMapping(IN.Position, IN.UV, OUT.Position, OUT.UV.xy)
20 Возвращает OUT
```

<a id="sym-871279"></a>

## DMXPixelMappingPS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Shaders/Private/DMXPixelMapping.usf, строка 34 · function

```
OutputPS DMXPixelMappingPS(OutputVS IN)
```

AST · строки 34–103

```
36 Объявляет — OutputPS OUT;
37 Объявляет — float2 UV = IN.UV.xy;
40 Если (UV.x < 0.f || UV.x > 1.f || UV.y < 0.f || UV.y > 1.f )
46   Записывает в OUT.Color значение float4(0.f, 0.f, 0.f, 1.f)
48 Иначе
51   Записывает в OUT.Color значение Texture2DSample(InputTexture, InputSampler, UV)
54   Ветка препроцессора — #if PIXELBLENDING_QUALITY == PIXELBLENDING_QUALITY_MEDIUM
55     Операция — #define NUM_CELLS 4
56     Объявляет — float2 UVCells[NUM_CELLS];
59     Записывает в UVCells[0] значение UVTopLeftRotated + (UV - UVTopLeftRotated) / 8.f
60     Записывает в UVCells[1] значение UVTopRightRotated + (UV - UVTopRightRotated) / 8.f
61     Записывает в UVCells[2] значение UV + UV - UVCells[0]
62     Записывает в UVCells[3] значение UV + UV - UVCells[1]
64     Цикл — for(uint i = 0; i < NUM_CELLS; ++i)
67       Обновляет OUT.Color операцией += с Texture2DSample(InputTexture, InputSampler, clamp(UVCells[i], 0, 1)) / 4.f
71     Обновляет OUT.Color операцией /= с 2.f
73     Ветка препроцессора — #elif PIXELBLENDING_QUALITY == PIXELBLENDING_QUALITY_HIGH
74       Операция — #define NUM_CELLS 8
75       Объявляет — float2 UVCells[NUM_CELLS];
78       Записывает в UVCells[0] значение UVTopLeftRotated + (UV - UVTopLeftRotated) / 6.f
79       Записывает в UVCells[1] значение UVTopRightRotated + (UV - UVTopRightRotated) / 6.f
80       Записывает в UVCells[2] значение UV + UV - UVCells[0]
81       Записывает в UVCells[3] значение UV + UV - UVCells[1]
82       Записывает в UVCells[4] значение UV + (UVCells[0] - UV + UVCells[1] - UV) / 2.f
83       Записывает в UVCells[5] значение UV + (UVCells[1] - UV + UVCells[2] - UV) / 2.f
84       Записывает в UVCells[6] значение UV + (UVCells[2] - UV + UVCells[3] - UV) / 2.f
85       Записывает в UVCells[7] значение UV + (UVCells[3] - UV + UVCells[0] - UV) / 2.f
87       Цикл — for(uint i = 0; i < NUM_CELLS; ++i)
89         Обновляет OUT.Color операцией += с Texture2DSample(InputTexture, InputSampler, clamp(UVCells[i], 0, 1))
93       Обновляет OUT.Color операцией /= с 9.f
95       Ветка препроцессора — #elif PIXELBLENDING_QUALITY > PIXELBLENDING_QUALITY_HIGH
96         Операция — #error Invalid pixel blending quality level specified.
99   Обновляет OUT.Color операцией *= с Brightness
102 Возвращает OUT
```

<a id="sym-871280"></a>

## DrawRectangleForPixelMapping

Plugins/VirtualProduction/DMX/DMXPixelMapping/Shaders/Private/DMXPixelMapping.ush, строка 50 · function

```
void DrawRectangleForPixelMapping(in float4 InPosition,in float2 InTexCoord,out float4 OutPosition,out float2 OutTexCoord)
```

AST · строки 50–62

```
52 Записывает в OutPosition значение InPosition
54 Записывает в OutPosition.xy значение -1.0f + 2.0f * (DrawRectanglePosScaleBias.zw + (InPosition.xy * DrawRectanglePosScaleBias.xy)) * DrawRectangleInvTargetSizeAndTextureSize.xy
55 Обновляет OutPosition.xy операцией *= с float2(1, -1)
57 Ветка препроцессора — #if VERTEX_UV_STATIC_CALCULATION
58   Записывает в OutTexCoord.xy значение DrawRectangleUVScaleBias.zw + (DrawRectangleUVScaleBias.xy / 2.f)
59   Ветка препроцессора — #else
60     Записывает в OutTexCoord.xy значение (DrawRectangleUVScaleBias.zw + (InTexCoord.xy * DrawRectangleUVScaleBias.xy)) * DrawRectangleInvTargetSizeAndTextureSize.zw
```

<a id="sym-871281"></a>

## FDMXPixelMappingBlueprintGraphModule::StartupModule

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/DMXPixelMappingBlueprintGraphModule.cpp, строка 13 · function

```
void FDMXPixelMappingBlueprintGraphModule::StartupModule()
```

AST · строки 13–17

```
15 Записывает в PixelMappingPinFactory значение MakeShared<FDMXPixelMappingPinFactory>()
16 Вызывает FEdGraphUtilities::RegisterVisualPinFactory(PixelMappingPinFactory)
```

<a id="sym-871282"></a>

## FDMXPixelMappingBlueprintGraphModule::ShutdownModule

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/DMXPixelMappingBlueprintGraphModule.cpp, строка 19 · function

```
void FDMXPixelMappingBlueprintGraphModule::ShutdownModule()
```

Передаёт управление FEdGraphUtilities::UnregisterVisualPinFactory с аргументами PixelMappingPinFactory. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает FEdGraphUtilities::UnregisterVisualPinFactory(PixelMappingPinFactory)
```

<a id="sym-871283"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/DMXPixelMappingBlueprintGraphModule.cpp, строка 29 · prototype

```
IMPLEMENT_MODULE(FDMXPixelMappingBlueprintGraphModule,DMXPixelMappingBlueprintGraph)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-871284"></a>

## FDMXPixelMappingPinFactory::CreatePin

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/DMXPixelMappingPinFactory.cpp, строка 29 · function

```
TSharedPtr<class SGraphPin> FDMXPixelMappingPinFactory::CreatePin(class UEdGraphPin * InPin) const
```

AST · строки 29–36

```
31 Объявляет — UObject* Outer = InPin->GetOuter();
33 Вызывает DMX_PIXEL_MAPPING_ADD_COMPONENT_PIN(RendererComponent)
35 Возвращает FGraphPanelPinFactory::CreatePin(InPin)
```

<a id="sym-871285"></a>

## FDMXPixelMappingPinFactory::CreatePin

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/DMXPixelMappingPinFactory.h, строка 16 · prototype

```
TSharedPtr<class SGraphPin> FDMXPixelMappingPinFactory::CreatePin(class UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0872.md#sym-871284)

Комментарий исходника

```
~ Begin FGraphPanelPinFactory implementation
```

<a id="sym-871286"></a>

## UK2Node_PixelMappingBaseComponent::AllocateDefaultPins

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/K2Node_PixelMappingBaseComponent.cpp, строка 18 · function

```
void UK2Node_PixelMappingBaseComponent::AllocateDefaultPins()
```

AST · строки 18–27

```
20 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
23 Объявляет — UEdGraphPin* InPixelMappingPin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Object, UDMXPixelMapping::StaticClass(), InPixelMappingPinName);
24 Вызывает K2Schema->ConstructBasicPinTooltip(*InPixelMappingPin, LOCTEXT("InPixelMappingPin", "Input Pixel Mapping"), InPixelMappingPin->PinToolTip)
26 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-871287"></a>

## UK2Node_PixelMappingBaseComponent::RefreshGraph

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/K2Node_PixelMappingBaseComponent.cpp, строка 29 · function

```
void UK2Node_PixelMappingBaseComponent::RefreshGraph()
```

AST · строки 29–33

```
31 Объявляет — UEdGraph* Graph = GetGraph();
32 Вызывает Graph->NotifyNodeChanged(this)
```

<a id="sym-871288"></a>

## UK2Node_PixelMappingBaseComponent::GetInPixelMappingPin

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/K2Node_PixelMappingBaseComponent.cpp, строка 35 · function

```
UEdGraphPin * UK2Node_PixelMappingBaseComponent::GetInPixelMappingPin() const
```

AST · строки 35–41

```
37 Объявляет — UEdGraphPin* Pin = FindPinChecked(InPixelMappingPinName);
38 Вызывает check(Pin->Direction == EGPD_Input)
40 Возвращает Pin
```

<a id="sym-871289"></a>

## UK2Node_PixelMappingBaseComponent::GetMenuCategory

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/K2Node_PixelMappingBaseComponent.cpp, строка 43 · function

```
FText UK2Node_PixelMappingBaseComponent::GetMenuCategory() const
```

Возвращает результат FText::FromString с аргументами "DMX". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FText::FromString("DMX")
```

<a id="sym-871290"></a>

## UK2Node_PixelMappingBaseComponent::PreloadRequiredAssets

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/K2Node_PixelMappingBaseComponent.cpp, строка 48 · function

```
void UK2Node_PixelMappingBaseComponent::PreloadRequiredAssets()
```

AST · строки 48–59

```
50 Если (UEdGraphPin* PixelMappingPin = GetPixelMappingPin())
52   Если (UDMXPixelMapping* DMXPixelMapping = Cast<UDMXPixelMapping>(PixelMappingPin->DefaultObject))
55     Вызывает DMXPixelMapping->PreloadWithChildren()
58 Возвращает Super::PreloadRequiredAssets()
```

<a id="sym-871291"></a>

## UK2Node_PixelMappingBaseComponent::ReallocatePinsDuringReconstruction

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/K2Node_PixelMappingBaseComponent.cpp, строка 61 · function

```
void UK2Node_PixelMappingBaseComponent::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

AST · строки 61–73

```
63 Вызывает Super::ReallocatePinsDuringReconstruction(OldPins)
65 Если (UEdGraphPin* PixelMappingPin = GetPixelMappingPin(&OldPins))
67   Если (UDMXPixelMapping* DMXPixelMapping = Cast<UDMXPixelMapping>(PixelMappingPin->DefaultObject))
70     Вызывает DMXPixelMapping->PreloadWithChildren()
```

<a id="sym-871292"></a>

## UK2Node_PixelMappingBaseComponent::GetPixelMappingPin

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/K2Node_PixelMappingBaseComponent.cpp, строка 75 · function

```
UEdGraphPin * UK2Node_PixelMappingBaseComponent::GetPixelMappingPin(const TArray<UEdGraphPin * > * InPinsToSearch) const
```

AST · строки 75–90

```
77 Объявляет — const TArray<UEdGraphPin*>* PinsToSearch = InPinsToSearch ? InPinsToSearch : &Pins;
79 Объявляет — UEdGraphPin* Pin = nullptr;
80 Перебор — for (UEdGraphPin* TestPin : *PinsToSearch)
82   Если (TestPin && TestPin->PinName == InPixelMappingPinName)
84     Записывает в Pin значение TestPin
85     Выходит из ближайшего цикла или switch — break;
88 Вызывает check(Pin == nullptr || Pin->Direction == EGPD_Input)
89 Возвращает Pin
```

<a id="sym-871293"></a>

## UK2Node_PixelMappingBaseComponent::AddBlueprintAction

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/K2Node_PixelMappingBaseComponent.cpp, строка 92 · function

```
void UK2Node_PixelMappingBaseComponent::AddBlueprintAction(UClass * InClass,FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 92–101

```
94 Если (ActionRegistrar.IsOpenForRegistration(InClass))
96   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(InClass);
97   Вызывает check(NodeSpawner != nullptr)
99   Вызывает ActionRegistrar.AddBlueprintAction(InClass, NodeSpawner)
```

<a id="sym-871294"></a>

## UK2Node_PixelMappingBaseComponent::ModifyBlueprint

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/K2Node_PixelMappingBaseComponent.cpp, строка 103 · function

```
void UK2Node_PixelMappingBaseComponent::ModifyBlueprint()
```

AST · строки 103–109

```
105 Если (UBlueprint* BP = GetBlueprint())
107   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(BP)
```

<a id="sym-871295"></a>

## UK2Node_PixelMappingBaseComponent::TryModifyBlueprintOnNameChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/K2Node_PixelMappingBaseComponent.cpp, строка 111 · function

```
void UK2Node_PixelMappingBaseComponent::TryModifyBlueprintOnNameChanged(UDMXPixelMapping * InDMXPixelMapping,UEdGraphPin * InPin)
```

AST · строки 111–126

```
113 Если (!HasAnyFlags(RF_ClassDefaultObject))
115   Объявляет — UEdGraphPin* PixelMappingPin = GetPixelMappingPin();
116   Если (InDMXPixelMapping != nullptr && PixelMappingPin != nullptr && InDMXPixelMapping == PixelMappingPin->DefaultObject)
118     Объявляет — const bool TryRefresh = InPin != nullptr && !InPin->LinkedTo.Num();
119     Объявляет — const FName CurrentName = InPin ? FName(*InPin->GetDefaultAsString()) : NAME_None;
120     Если (TryRefresh && !InDMXPixelMapping->FindComponent(CurrentName))
122       Вызывает ModifyBlueprint()
```

<a id="sym-871296"></a>

## UK2Node_PixelMappingBaseComponent::TryRefreshGraphCheckInputPins

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/K2Node_PixelMappingBaseComponent.cpp, строка 128 · function

```
void UK2Node_PixelMappingBaseComponent::TryRefreshGraphCheckInputPins(UEdGraphPin * TryPixelMappingPin,UEdGraphPin * TryComponentNamePin)
```

AST · строки 128–137

```
130 Если (TryPixelMappingPin && TryPixelMappingPin->PinName == InPixelMappingPinName)
132   Если (TryComponentNamePin)
134     Вызывает RefreshGraph()
```

<a id="sym-871297"></a>

## UK2Node_PixelMappingBaseComponent::ExecuteEarlyValidation

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/K2Node_PixelMappingBaseComponent.cpp, строка 139 · function

```
void UK2Node_PixelMappingBaseComponent::ExecuteEarlyValidation(FCompilerResultsLog & MessageLog,UEdGraphPin * InComponentPin) const
```

AST · строки 139–169

```
141 Объявляет — const UEdGraphPin* PixelMappingPin = GetPixelMappingPin();
143 Если (PixelMappingPin->LinkedTo.Num() == 1)
145   Завершает вызов без значения
148 Объявляет — UDMXPixelMapping* DMXPixelMapping = Cast<UDMXPixelMapping>(PixelMappingPin->DefaultObject);
149 Если (DMXPixelMapping == nullptr)
151   Вызывает MessageLog.Error(*LOCTEXT("NoDMXPixelMapping", "No DMXPixelMapping in @@").ToString(), this)
152   Завершает вызов без значения
155 Если (!InComponentPin->LinkedTo.Num())
157   Объявляет — const FName CurrentName = FName(*InComponentPin->GetDefaultAsString());
158   Если (!DMXPixelMapping->FindComponent(CurrentName))
160     Объявляет — const FString Msg = FText::Format( LOCTEXT("WrongRendererComponent", "'{0}' name is not stored component in '{1}'. @@"), FText::FromString(CurrentName.ToString()), FText::FromString(GetFullNameSafe(DMXPixelMapping)) ).ToString();
165     Вызывает MessageLog.Error(*Msg, this)
166     Завершает вызов без значения
```

<a id="sym-871298"></a>

## UK2Node_PixelMappingBaseComponent::ExecuteExpandNode

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/K2Node_PixelMappingBaseComponent.cpp, строка 171 · function

```
void UK2Node_PixelMappingBaseComponent::ExecuteExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph,const FName & SubsystemFuncitonName,UEdGraphPin * InComponentNamePin,UEdGraphPin * OutComponentPin)
```

AST · строки 171–228

```
173 Объявляет — const UEdGraphSchema_K2* K2Schema = CompilerContext.GetSchema();
176 Объявляет — FName GetPixelMappingSubsystemFunctionName = GET_FUNCTION_NAME_CHECKED(UDMXPixelMappingSubsystem, GetDMXPixelMappingSubsystem_Pure);
177 Объявляет — const UFunction* GetPixelMappingSubsystemFunction = UDMXPixelMappingSubsystem::StaticClass()->FindFunctionByName(GetPixelMappingSubsystemFunctionName);
178 Вызывает check(nullptr != GetPixelMappingSubsystemFunction)
179 Объявляет — UK2Node_CallFunction* PixelMappingSubsystemNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
180 Вызывает PixelMappingSubsystemNode->SetFromFunction(GetPixelMappingSubsystemFunction)
181 Вызывает PixelMappingSubsystemNode->AllocateDefaultPins()
183 Объявляет — UEdGraphPin* PixelMappingSubsystemResult = PixelMappingSubsystemNode->GetReturnValuePin();
186 Объявляет — const UFunction* GetComponentFunction = UDMXPixelMappingSubsystem::StaticClass()->FindFunctionByName(SubsystemFuncitonName);
187 Вызывает check(nullptr != GetComponentFunction)
190 Объявляет — UK2Node_CallFunction* GetMatrixComponentCallFunction = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
191 Вызывает GetMatrixComponentCallFunction->FunctionReference.SetExternalMember(SubsystemFuncitonName, UK2Node_CallFunction::StaticClass())
194 Вызывает GetMatrixComponentCallFunction->SetFromFunction(GetComponentFunction)
195 Вызывает GetMatrixComponentCallFunction->AllocateDefaultPins()
199 Объявляет — UEdGraphPin* FunctionInDMXPixelMappingPin = GetMatrixComponentCallFunction->FindPinChecked(TEXT("InDMXPixelMapping"));
200 Объявляет — UEdGraphPin* FunctionInComponentNamePin = GetMatrixComponentCallFunction->FindPinChecked(TEXT("InComponentName"));
201 Объявляет — UEdGraphPin* FunctionOutMatrixComponentPin = GetMatrixComponentCallFunction->FindPinChecked(UEdGraphSchema_K2::PN_ReturnValue);
202 Объявляет — UEdGraphPin* FunctionSelfPin = GetMatrixComponentCallFunction->FindPinChecked(UEdGraphSchema_K2::PN_Self);
205 Объявляет — UEdGraphPin* InPixelMappingPin = GetInPixelMappingPin();
206 Вызывает K2Schema->TryCreateConnection(FunctionSelfPin, PixelMappingSubsystemResult)
208 Если (InPixelMappingPin->LinkedTo.Num())
210   Вызывает CompilerContext.MovePinLinksToIntermediate(*InPixelMappingPin, *FunctionInDMXPixelMappingPin)
212 Иначе
214   Вызывает K2Schema->TrySetDefaultObject(*FunctionInDMXPixelMappingPin, InPixelMappingPin->DefaultObject)
217 Если (InComponentNamePin->LinkedTo.Num())
219   Вызывает CompilerContext.MovePinLinksToIntermediate(*InComponentNamePin, *FunctionInComponentNamePin)
221 Иначе
223   Вызывает K2Schema->TrySetDefaultValue(*FunctionInComponentNamePin, InComponentNamePin->DefaultValue)
227 Вызывает CompilerContext.MovePinLinksToIntermediate(*OutComponentPin, *FunctionOutMatrixComponentPin)
```

<a id="sym-871299"></a>

## UK2Node_PixelMappingRendererComponent::GetNodeTitle

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/K2Node_PixelMappingRendererComponent.cpp, строка 14 · function

```
FText UK2Node_PixelMappingRendererComponent::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Get DMX Pixel Mapping Renderer Component". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает LOCTEXT("NodeTitle", "Get DMX Pixel Mapping Renderer Component")
```

<a id="sym-871300"></a>

## UK2Node_PixelMappingRendererComponent::AllocateDefaultPins

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/K2Node_PixelMappingRendererComponent.cpp, строка 19 · function

```
void UK2Node_PixelMappingRendererComponent::AllocateDefaultPins()
```

AST · строки 19–33

```
21 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
24 Вызывает Super::AllocateDefaultPins()
27 Объявляет — UEdGraphPin* InRendererComponentPin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Name, InRendererComponentPinName);
28 Вызывает K2Schema->ConstructBasicPinTooltip(*InRendererComponentPin, LOCTEXT("InRendererComponentPin", "Input for Renderer Component"), InRendererComponentPin->PinToolTip)
31 Объявляет — UEdGraphPin* OutputRendererComponentPin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Object, UDMXPixelMappingRendererComponent::StaticClass(), OutRendererComponentPinName);
32 Вызывает K2Schema->ConstructBasicPinTooltip(*OutputRendererComponentPin, LOCTEXT("OutputRendererComponentPin", "Renderer Component"), OutputRendererComponentPin->PinToolTip)
```

<a id="sym-871301"></a>

## UK2Node_PixelMappingRendererComponent::PinDefaultValueChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/K2Node_PixelMappingRendererComponent.cpp, строка 35 · function

```
void UK2Node_PixelMappingRendererComponent::PinDefaultValueChanged(UEdGraphPin * ChangedPin)
```

AST · строки 35–40

```
37 Вызывает Super::PinDefaultValueChanged(ChangedPin)
39 Вызывает TryRefreshGraphCheckInputPins(ChangedPin, GetOutRendererComponentPin())
```

<a id="sym-871302"></a>

## UK2Node_PixelMappingRendererComponent::ExpandNode

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/K2Node_PixelMappingRendererComponent.cpp, строка 42 · function

```
void UK2Node_PixelMappingRendererComponent::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 42–47

```
44 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
46 Вызывает ExecuteExpandNode(CompilerContext, SourceGraph, GET_FUNCTION_NAME_CHECKED(UDMXPixelMappingSubsystem, GetRendererComponent), GetInRendererComponentPin(), GetOutRendererComponentPin())
```

<a id="sym-871303"></a>

## UK2Node_PixelMappingRendererComponent::GetMenuActions

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/K2Node_PixelMappingRendererComponent.cpp, строка 49 · function

```
void UK2Node_PixelMappingRendererComponent::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 49–52

```
51 Вызывает AddBlueprintAction(GetClass(), ActionRegistrar)
```

<a id="sym-871304"></a>

## UK2Node_PixelMappingRendererComponent::GetInRendererComponentPin

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/K2Node_PixelMappingRendererComponent.cpp, строка 54 · function

```
UEdGraphPin * UK2Node_PixelMappingRendererComponent::GetInRendererComponentPin() const
```

AST · строки 54–62

```
56 Если (UEdGraphPin* Pin = FindPin(InRendererComponentPinName))
58   Вызывает check(Pin->Direction == EGPD_Input)
59   Возвращает Pin
61 Возвращает nullptr
```

<a id="sym-871305"></a>

## UK2Node_PixelMappingRendererComponent::GetOutRendererComponentPin

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/K2Node_PixelMappingRendererComponent.cpp, строка 64 · function

```
UEdGraphPin * UK2Node_PixelMappingRendererComponent::GetOutRendererComponentPin() const
```

AST · строки 64–72

```
66 Если (UEdGraphPin* Pin = FindPin(OutRendererComponentPinName))
68   Вызывает check(Pin->Direction == EGPD_Output)
69   Возвращает Pin
71 Возвращает nullptr
```

<a id="sym-871306"></a>

## UK2Node_PixelMappingRendererComponent::EarlyValidation

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/K2Node_PixelMappingRendererComponent.cpp, строка 74 · function

```
void UK2Node_PixelMappingRendererComponent::EarlyValidation(FCompilerResultsLog & MessageLog) const
```

AST · строки 74–79

```
76 Вызывает Super::EarlyValidation(MessageLog)
78 Вызывает ExecuteEarlyValidation(MessageLog, GetInRendererComponentPin())
```

<a id="sym-871307"></a>

## UK2Node_PixelMappingRendererComponent::OnPixelMappingChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/K2Node_PixelMappingRendererComponent.cpp, строка 81 · function

```
void UK2Node_PixelMappingRendererComponent::OnPixelMappingChanged(UDMXPixelMapping * InDMXPixelMapping)
```

AST · строки 81–84

```
83 Вызывает TryModifyBlueprintOnNameChanged(InDMXPixelMapping, GetInRendererComponentPin())
```

<a id="sym-871308"></a>

## SDMXPixelMappingComponentPin::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/Widgets/SDMXPixelMappingComponentPin.h, строка 22 · function

```
SDMXPixelMappingComponentPin::SLATE_BEGIN_ARGS(SDMXPixelMappingComponentPin)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-871309"></a>

## SDMXPixelMappingComponentPin::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/Widgets/SDMXPixelMappingComponentPin.h, строка 23 · function

```
SDMXPixelMappingComponentPin::SLATE_END_ARGS()
```

Границы Ctags · строки 23–32

```
27 Записывает в DMXPixelMappingWeakPtr значение InDMXPixelMapping
29 Записывает в NameTable значение FComponentUserNameTable(InDMXPixelMapping)
31 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-871310"></a>

## SDMXPixelMappingComponentPin::GetDefaultValueWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/Widgets/SDMXPixelMappingComponentPin.h, строка 41 · function

```
TSharedRef<SWidget> SDMXPixelMappingComponentPin::GetDefaultValueWidget()
```

AST · строки 41–85

```
43 Вызывает NameTable.GetUserNames(UserNameList)
46 Объявляет — const FName SelectedComponentName = [&]() { if (GraphPinObj) { FName PreviousSelection = FName(*GraphPinObj->GetDefaultAsString()); if (NameTable.Contains(PreviousSelection)) { return PreviousSelection; } else if (NameTable.Num() > 0) { return NameTable.First().Key; } } return FName(NAME_None); }();
64 Вызывает SetNameToPin(SelectedComponentName)
67 Объявляет — FString UserName = NameTable.GetUserName(SelectedComponentName);
68 Объявляет — const TSharedPtr<FString>* SelectedUserNamePtr = UserNameList.FindByPredicate([UserName](const TSharedPtr<FString>& TestedUserName) { return TestedUserName->Equals(UserName); });
71 Объявляет — const TSharedPtr<FString> SelectedUserName = SelectedUserNamePtr ? *SelectedUserNamePtr : nullptr;
73 Возвращает SAssignNew(ComboBox, SComboBox<TSharedPtr<FString>>) .ContentPadding(FMargin(2.0f, 2.0f, 2.0f, 1.0f)) .OptionsSource(&UserNameList) .InitiallySelectedItem(SelectedUserName) .OnGenerateWidget(this, &SDMXPixelMappingComponentPin::GenerateComboBoxEntry) .OnSelectionChanged(this, &SDMXPixelMappingComponentPin::ComboBoxSelectionChanged) .IsEnabled(this, &SGraphPin::IsEditingEnabled) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) [ SNew(STextBlock) .Text(this, &SDMXPixelMappingComponentPin::GetSelectedUserName) ]
```

<a id="sym-871311"></a>

## SDMXPixelMappingComponentPin::GetDefaultValueWidget::__anon5e2315c80102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/Widgets/SDMXPixelMappingComponentPin.h, строка 47 · function

```
SDMXPixelMappingComponentPin::GetDefaultValueWidget::__anon5e2315c80102()
```

Лямбда AST · строки 47–62

```
46 Захват лямбды — [&]
48 Если (GraphPinObj)
50   Объявляет — FName PreviousSelection = FName(*GraphPinObj->GetDefaultAsString());
52   Если (NameTable.Contains(PreviousSelection))
54     Возвращает PreviousSelection
56   Иначе
56     Если (NameTable.Num() > 0)
58       Возвращает NameTable.First().Key
61 Возвращает FName(NAME_None)
```

<a id="sym-871312"></a>

## SDMXPixelMappingComponentPin::GetDefaultValueWidget::__anon5e2315c80202

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/Widgets/SDMXPixelMappingComponentPin.h, строка 68 · function

```
SDMXPixelMappingComponentPin::GetDefaultValueWidget::__anon5e2315c80202(const TSharedPtr<FString>& TestedUserName)
```

Лямбда AST · строки 68–70

```
68 Захват лямбды — [UserName]
69 Возвращает TestedUserName->Equals(UserName)
```

<a id="sym-871313"></a>

## SDMXPixelMappingComponentPin::ComboBoxSelectionChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/Widgets/SDMXPixelMappingComponentPin.h, строка 93 · function

```
void SDMXPixelMappingComponentPin::ComboBoxSelectionChanged(TSharedPtr<FString> UserNameItem,ESelectInfo::Type SelectInfo)
```

AST · строки 93–102

```
95 Если (GraphPinObj && UserNameItem.IsValid())
97   Объявляет — FString UserName = *UserNameItem.Get();
98   Объявляет — FName ComponentName = NameTable.GetComponentName(UserName);
100   Вызывает SetNameToPin(ComponentName)
```

<a id="sym-871314"></a>

## SDMXPixelMappingComponentPin::GenerateComboBoxEntry

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/Widgets/SDMXPixelMappingComponentPin.h, строка 105 · function

```
TSharedRef<SWidget> SDMXPixelMappingComponentPin::GenerateComboBoxEntry(TSharedPtr<FString> UserName)
```

AST · строки 105–110

```
107 Возвращает SNew(STextBlock) .Text(FText::FromString(*UserName))
```

<a id="sym-871315"></a>

## SDMXPixelMappingComponentPin::GetSelectedUserName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/Widgets/SDMXPixelMappingComponentPin.h, строка 112 · function

```
FText SDMXPixelMappingComponentPin::GetSelectedUserName() const
```

AST · строки 112–121

```
114 Если (GraphPinObj)
116   Объявляет — FName Selection = FName(*GraphPinObj->GetDefaultAsString());
117   Возвращает FText::FromString(NameTable.GetUserName(Selection))
120 Возвращает FText::GetEmpty()
```

<a id="sym-871316"></a>

## SDMXPixelMappingComponentPin::SetNameToPin

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/Widgets/SDMXPixelMappingComponentPin.h, строка 124 · function

```
void SDMXPixelMappingComponentPin::SetNameToPin(const FName & Name)
```

AST · строки 124–137

```
126 Если (const UEdGraphSchema* Schema = (GraphPinObj ? GraphPinObj->GetSchema() : nullptr))
128   Объявляет — FString NameAsString = Name.ToString();
129   Если (GraphPinObj->GetDefaultAsString() != NameAsString)
131     Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangeNameListPinValue", "Change Name List Pin Value"));
132     Вызывает GraphPinObj->Modify()
134     Вызывает Schema->TrySetDefaultValue(*GraphPinObj, NameAsString)
```

<a id="sym-871317"></a>

## SDMXPixelMappingComponentPin::FComponentUserNameTable::FComponentUserNameTable

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/Widgets/SDMXPixelMappingComponentPin.h, строка 151 · function

```
SDMXPixelMappingComponentPin::FComponentUserNameTable::FComponentUserNameTable()
```

AST · строки 151–152

```
152 Пустое тело функции.
```

<a id="sym-871318"></a>

## SDMXPixelMappingComponentPin::FComponentUserNameTable::FComponentUserNameTable

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/Widgets/SDMXPixelMappingComponentPin.h, строка 154 · function

```
SDMXPixelMappingComponentPin::FComponentUserNameTable::FComponentUserNameTable(UDMXPixelMapping * PixelMapping)
```

AST · строки 154–170

```
156 Если (PixelMapping)
158   Объявляет — TArray<TComponentClass*> ComponentArr;
159   Вызывает PixelMapping->GetAllComponentsOfClass<TComponentClass>(ComponentArr)
160   Перебор — for (const TComponentClass* Component : ComponentArr)
162     Если (Component)
165       Объявляет — TTuple<FName, FString> Tuple = TTuple<FName, FString>(Component->GetFName(), Component->GetUserName());
166       Вызывает ComponentUserNameArr.Add(Tuple)
```

<a id="sym-871319"></a>

## SDMXPixelMappingComponentPin::FComponentUserNameTable::Contains

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/Widgets/SDMXPixelMappingComponentPin.h, строка 172 · function

```
bool SDMXPixelMappingComponentPin::FComponentUserNameTable::Contains(const FName & ComponentName) const
```

AST · строки 172–178

```
174 Объявляет — int32 Index = ComponentUserNameArr.IndexOfByPredicate([&ComponentName](const TTuple<FName, FString>& ComponentUserKvp) { return ComponentUserKvp.Key == ComponentName; });
177 Возвращает Index != INDEX_NONE
```

<a id="sym-871320"></a>

## SDMXPixelMappingComponentPin::FComponentUserNameTable::Contains::__anon5e2315c80302

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/Widgets/SDMXPixelMappingComponentPin.h, строка 174 · function

```
SDMXPixelMappingComponentPin::FComponentUserNameTable::Contains::__anon5e2315c80302(const TTuple<FName, FString>& ComponentUserKvp)
```

Лямбда AST · строки 174–176

```
174 Захват лямбды — [&ComponentName]
175 Возвращает ComponentUserKvp.Key == ComponentName
```

<a id="sym-871321"></a>

## SDMXPixelMappingComponentPin::FComponentUserNameTable::GetUserNames

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/Widgets/SDMXPixelMappingComponentPin.h, строка 180 · function

```
void SDMXPixelMappingComponentPin::FComponentUserNameTable::GetUserNames(TArray<TSharedPtr<FString>> & OutUserNames)
```

AST · строки 180–187

```
182 Вызывает OutUserNames.Reset()
183 Перебор — for (const TTuple<FName, FString>& ComponentUserKvp : ComponentUserNameArr)
185   Вызывает OutUserNames.Add(MakeShared<FString>(ComponentUserKvp.Value))
```

<a id="sym-871322"></a>

## SDMXPixelMappingComponentPin::FComponentUserNameTable::GetUserName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/Widgets/SDMXPixelMappingComponentPin.h, строка 189 · function

```
FString SDMXPixelMappingComponentPin::FComponentUserNameTable::GetUserName(const FName & ComponentName) const
```

AST · строки 189–201

```
191 Объявляет — int32 Index = ComponentUserNameArr.IndexOfByPredicate([&ComponentName](const TTuple<FName, FString>& ComponentUserKvp) { return ComponentUserKvp.Key == ComponentName; });
195 Если (Index != INDEX_NONE)
197   Возвращает ComponentUserNameArr[Index].Value
200 Возвращает FString(TEXT("None"))
```

<a id="sym-871323"></a>

## SDMXPixelMappingComponentPin::FComponentUserNameTable::GetUserName::__anon5e2315c80402

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/Widgets/SDMXPixelMappingComponentPin.h, строка 191 · function

```
SDMXPixelMappingComponentPin::FComponentUserNameTable::GetUserName::__anon5e2315c80402(const TTuple<FName, FString>& ComponentUserKvp)
```

Лямбда AST · строки 191–193

```
191 Захват лямбды — [&ComponentName]
192 Возвращает ComponentUserKvp.Key == ComponentName
```

<a id="sym-871324"></a>

## SDMXPixelMappingComponentPin::FComponentUserNameTable::GetComponentName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/Widgets/SDMXPixelMappingComponentPin.h, строка 203 · function

```
FName SDMXPixelMappingComponentPin::FComponentUserNameTable::GetComponentName(const FString & UserName) const
```

AST · строки 203–214

```
205 Перебор — for (const TTuple<FName, FString>& ComponentUserKvp : ComponentUserNameArr)
207   Если (ComponentUserKvp.Value == UserName)
209     Возвращает ComponentUserKvp.Key
213 Возвращает NAME_None
```

<a id="sym-871325"></a>

## SDMXPixelMappingComponentPin::FComponentUserNameTable::Num

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/Widgets/SDMXPixelMappingComponentPin.h, строка 216 · function

```
int32 SDMXPixelMappingComponentPin::FComponentUserNameTable::Num() const
```

Возвращает результат ComponentUserNameArr.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает ComponentUserNameArr.Num()
```

<a id="sym-871326"></a>

## SDMXPixelMappingComponentPin::FComponentUserNameTable::First

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Private/Widgets/SDMXPixelMappingComponentPin.h, строка 221 · function

```
TTuple<FName,FString> SDMXPixelMappingComponentPin::FComponentUserNameTable::First() const
```

AST · строки 221–225

```
223 Вызывает check(ComponentUserNameArr.Num() > 0)
224 Возвращает ComponentUserNameArr[0]
```

<a id="sym-871327"></a>

## UK2Node_PixelMappingBaseComponent::IsNodePure

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Public/K2Node_PixelMappingBaseComponent.h, строка 24 · function

```
bool UK2Node_PixelMappingBaseComponent::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-871328"></a>

## UK2Node_PixelMappingBaseComponent::AllocateDefaultPins

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Public/K2Node_PixelMappingBaseComponent.h, строка 25 · prototype

```
void UK2Node_PixelMappingBaseComponent::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0872.md#sym-871286)

<a id="sym-871329"></a>

## UK2Node_PixelMappingBaseComponent::GetMenuCategory

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Public/K2Node_PixelMappingBaseComponent.h, строка 29 · prototype

```
FText UK2Node_PixelMappingBaseComponent::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871289)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-871330"></a>

## UK2Node_PixelMappingBaseComponent::PreloadRequiredAssets

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Public/K2Node_PixelMappingBaseComponent.h, строка 30 · prototype

```
void UK2Node_PixelMappingBaseComponent::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-0872.md#sym-871290)

<a id="sym-871331"></a>

## UK2Node_PixelMappingBaseComponent::ReallocatePinsDuringReconstruction

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Public/K2Node_PixelMappingBaseComponent.h, строка 31 · prototype

```
void UK2Node_PixelMappingBaseComponent::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-0872.md#sym-871291)

<a id="sym-871332"></a>

## UK2Node_PixelMappingBaseComponent::OnPixelMappingChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Public/K2Node_PixelMappingBaseComponent.h, строка 37 · function

```
void UK2Node_PixelMappingBaseComponent::OnPixelMappingChanged(UDMXPixelMapping * InDMXPixelMapping)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-871333"></a>

## UK2Node_PixelMappingBaseComponent::GetInPixelMappingPin

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Public/K2Node_PixelMappingBaseComponent.h, строка 40 · prototype

```
UEdGraphPin * UK2Node_PixelMappingBaseComponent::GetInPixelMappingPin() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871288)

Комментарий исходника

```
Pixel Mapping Input Pin
```

<a id="sym-871334"></a>

## UK2Node_PixelMappingBaseComponent::GetPixelMappingPin

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Public/K2Node_PixelMappingBaseComponent.h, строка 44 · prototype

```
UEdGraphPin * UK2Node_PixelMappingBaseComponent::GetPixelMappingPin(const TArray<UEdGraphPin * > * InPinsToSearch=nullptr) const
```

[Разбор связанной реализации](symbols-0872.md#sym-871292)

Комментарий исходника

```
Safe method to get Pixel Mapping pin. It skips the checked pointer
```

<a id="sym-871335"></a>

## UK2Node_PixelMappingBaseComponent::AddBlueprintAction

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Public/K2Node_PixelMappingBaseComponent.h, строка 47 · prototype

```
void UK2Node_PixelMappingBaseComponent::AddBlueprintAction(UClass * InClass,FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0872.md#sym-871293)

Комментарий исходника

```
Serves as an extensible way for new nodes
```

<a id="sym-871336"></a>

## UK2Node_PixelMappingBaseComponent::RefreshGraph

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Public/K2Node_PixelMappingBaseComponent.h, строка 50 · prototype

```
void UK2Node_PixelMappingBaseComponent::RefreshGraph()
```

[Разбор связанной реализации](symbols-0872.md#sym-871287)

Комментарий исходника

```
Asking to change blueprint graph
```

<a id="sym-871337"></a>

## UK2Node_PixelMappingBaseComponent::ModifyBlueprint

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Public/K2Node_PixelMappingBaseComponent.h, строка 53 · prototype

```
void UK2Node_PixelMappingBaseComponent::ModifyBlueprint()
```

[Разбор связанной реализации](symbols-0872.md#sym-871294)

Комментарий исходника

```
Mark Blueprint graph as Modified
```

<a id="sym-871338"></a>

## UK2Node_PixelMappingBaseComponent::TryModifyBlueprintOnNameChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Public/K2Node_PixelMappingBaseComponent.h, строка 56 · prototype

```
void UK2Node_PixelMappingBaseComponent::TryModifyBlueprintOnNameChanged(UDMXPixelMapping * InDMXPixelMapping,UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0872.md#sym-871295)

Комментарий исходника

```
Modify blueprint if we have the component name change
```

<a id="sym-871339"></a>

## UK2Node_PixelMappingBaseComponent::TryRefreshGraphCheckInputPins

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Public/K2Node_PixelMappingBaseComponent.h, строка 59 · prototype

```
void UK2Node_PixelMappingBaseComponent::TryRefreshGraphCheckInputPins(UEdGraphPin * TryPixelMappingPin,UEdGraphPin * TryComponentNamePin)
```

[Разбор связанной реализации](symbols-0872.md#sym-871296)

Комментарий исходника

```
Refresh blueprint graph if input pins is valid
```

<a id="sym-871340"></a>

## UK2Node_PixelMappingBaseComponent::ExecuteEarlyValidation

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Public/K2Node_PixelMappingBaseComponent.h, строка 62 · prototype

```
void UK2Node_PixelMappingBaseComponent::ExecuteEarlyValidation(FCompilerResultsLog & MessageLog,UEdGraphPin * InComponentPin) const
```

[Разбор связанной реализации](symbols-0872.md#sym-871297)

Комментарий исходника

```
Execute valisation for the connected pins
```

<a id="sym-871341"></a>

## UK2Node_PixelMappingBaseComponent::ExecuteExpandNode

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Public/K2Node_PixelMappingBaseComponent.h, строка 74 · prototype

```
void UK2Node_PixelMappingBaseComponent::ExecuteExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph,const FName & SubsystemFuncitonName,UEdGraphPin * InComponentNamePin,UEdGraphPin * OutComponentPin)
```

[Разбор связанной реализации](symbols-0872.md#sym-871298)

Комментарий исходника

```
Add Execution for blueprint node
That is the place where we set a compiler and spawn extra node for blueprint execution

@param CompilerContext			Kismet blueprint compiler
@param SourceGraph				Current blueprint graph pointer
@param SubsystemFuncitonName		C++ subsustem function to execute
@param InComponentNamePin		Input component FName pin pointer
@param OutComponentPin			Out component UObject pin
```

<a id="sym-871342"></a>

## UK2Node_PixelMappingRendererComponent::GetNodeTitle

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Public/K2Node_PixelMappingRendererComponent.h, строка 21 · prototype

```
FText UK2Node_PixelMappingRendererComponent::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0872.md#sym-871299)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-871343"></a>

## UK2Node_PixelMappingRendererComponent::AllocateDefaultPins

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Public/K2Node_PixelMappingRendererComponent.h, строка 22 · prototype

```
void UK2Node_PixelMappingRendererComponent::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0872.md#sym-871300)

<a id="sym-871344"></a>

## UK2Node_PixelMappingRendererComponent::PinDefaultValueChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Public/K2Node_PixelMappingRendererComponent.h, строка 23 · prototype

```
void UK2Node_PixelMappingRendererComponent::PinDefaultValueChanged(UEdGraphPin * ChangedPin)
```

[Разбор связанной реализации](symbols-0872.md#sym-871301)

<a id="sym-871345"></a>

## UK2Node_PixelMappingRendererComponent::IsNodePure

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Public/K2Node_PixelMappingRendererComponent.h, строка 27 · function

```
bool UK2Node_PixelMappingRendererComponent::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-871346"></a>

## UK2Node_PixelMappingRendererComponent::ExpandNode

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Public/K2Node_PixelMappingRendererComponent.h, строка 28 · prototype

```
void UK2Node_PixelMappingRendererComponent::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0872.md#sym-871302)

<a id="sym-871347"></a>

## UK2Node_PixelMappingRendererComponent::GetMenuActions

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Public/K2Node_PixelMappingRendererComponent.h, строка 29 · prototype

```
void UK2Node_PixelMappingRendererComponent::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0872.md#sym-871303)

<a id="sym-871348"></a>

## UK2Node_PixelMappingRendererComponent::EarlyValidation

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Public/K2Node_PixelMappingRendererComponent.h, строка 30 · prototype

```
void UK2Node_PixelMappingRendererComponent::EarlyValidation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-0872.md#sym-871306)

<a id="sym-871349"></a>

## UK2Node_PixelMappingRendererComponent::OnPixelMappingChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Public/K2Node_PixelMappingRendererComponent.h, строка 34 · prototype

```
void UK2Node_PixelMappingRendererComponent::OnPixelMappingChanged(UDMXPixelMapping * InDMXPixelMapping)
```

[Разбор связанной реализации](symbols-0872.md#sym-871307)

Комментарий исходника

```
~ Begin UK2Node_PixelMappingBaseComponent Interface
```

<a id="sym-871350"></a>

## UK2Node_PixelMappingRendererComponent::GetInRendererComponentPin

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Public/K2Node_PixelMappingRendererComponent.h, строка 43 · prototype

```
UEdGraphPin * UK2Node_PixelMappingRendererComponent::GetInRendererComponentPin() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871304)

Комментарий исходника

```
Pointer to the input Renderer group pin.
The pin holds the FName of the non Public UObject component.
Since it not possible to save NonPublic UObject references outside uasset it should be used as FName
```

<a id="sym-871351"></a>

## UK2Node_PixelMappingRendererComponent::GetOutRendererComponentPin

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/Public/K2Node_PixelMappingRendererComponent.h, строка 49 · prototype

```
UEdGraphPin * UK2Node_PixelMappingRendererComponent::GetOutRendererComponentPin() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871305)

Комментарий исходника

```
Pointer to the output Renderer group pin.
It dynamically returns a pointer to Renderer Component by input FName of the component.
```

<a id="sym-871352"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingCore/Private/DMXPixelMappingCoreModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,DMXPixelMappingCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-871353"></a>

## FDMXPixelMappingUtils::GetNumChannelsPerCell

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingCore/Private/DMXPixelMappingUtils.cpp, строка 6 · function

```
uint32 FDMXPixelMappingUtils::GetNumChannelsPerCell(EDMXCellFormat InCellFormat)
```

AST · строки 6–30

```
8 Выбор ветви — switch (InCellFormat)
10   Ветка EDMXCellFormat::PF_RG
11   Ветка EDMXCellFormat::PF_RB
12   Ветка EDMXCellFormat::PF_GB
13   Ветка EDMXCellFormat::PF_GR
14   Ветка EDMXCellFormat::PF_BR
15   Ветка EDMXCellFormat::PF_BG
16     Возвращает 2
17   Ветка EDMXCellFormat::PF_RGB
18   Ветка EDMXCellFormat::PF_BRG
19   Ветка EDMXCellFormat::PF_GRB
20   Ветка EDMXCellFormat::PF_GBR
21     Возвращает 3
22   Ветка EDMXCellFormat::PF_RGBA
23   Ветка EDMXCellFormat::PF_GBRA
24   Ветка EDMXCellFormat::PF_BRGA
25   Ветка EDMXCellFormat::PF_GRBA
26     Возвращает 4
29 Возвращает 1
```

<a id="sym-871354"></a>

## FDMXPixelMappingUtils::GetUniverseMaxChannels

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingCore/Private/DMXPixelMappingUtils.cpp, строка 32 · function

```
uint32 FDMXPixelMappingUtils::GetUniverseMaxChannels(EDMXCellFormat InCellFormat,uint32 InStartAddress)
```

AST · строки 32–37

```
34 Объявляет — uint32 NumChannelsPerCell = FDMXPixelMappingUtils::GetNumChannelsPerCell(InCellFormat);
36 Возвращает DMX_MAX_ADDRESS - ((DMX_MAX_ADDRESS - (InStartAddress - 1)) % NumChannelsPerCell)
```

<a id="sym-871355"></a>

## FDMXPixelMappingUtils::CanFitCellIntoChannels

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingCore/Private/DMXPixelMappingUtils.cpp, строка 39 · function

```
bool FDMXPixelMappingUtils::CanFitCellIntoChannels(EDMXCellFormat InCellFormat,uint32 InStartAddress)
```

AST · строки 39–42

```
41 Возвращает (InStartAddress + GetNumChannelsPerCell(InCellFormat) - 1) <= DMX_MAX_ADDRESS
```

<a id="sym-871356"></a>

## FDMXPixelMappingUtils::TextureDistributionSort

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingCore/Public/DMXPixelMappingUtils.h, строка 27 · function

```
void FDMXPixelMappingUtils::TextureDistributionSort(EDMXPixelMappingDistribution InDistribution,const int32 & InNumXPanels,const int32 & InNumYPanels,const TArray<T> & InUnorderedList,TArray<T> & OutSortedList)
```

AST · строки 27–368

```
29 Объявляет — int32 GridSize = InNumXPanels * InNumYPanels;
31 Если (InDistribution == EDMXPixelMappingDistribution::TopLeftToRight)
34   Записывает в OutSortedList значение InUnorderedList
36 Иначе
36   Если (InDistribution == EDMXPixelMappingDistribution::TopLeftToBottom)
38     Цикл — for (int32 XIndex = 0; XIndex < InNumXPanels; ++XIndex)
40       Цикл — for (int32 YIndex = 0; YIndex < InNumYPanels; ++YIndex)
42         Объявляет — int32 Index = (YIndex * InNumXPanels) + XIndex;
43         Вызывает OutSortedList.Add(InUnorderedList[Index])
47   Иначе
47     Если (InDistribution == EDMXPixelMappingDistribution::TopLeftToClockwise)
49       Цикл — for (int32 YIndex = 0; YIndex < InNumYPanels; ++YIndex)
51         Цикл — for (int32 XIndex = 0; XIndex < InNumXPanels; ++XIndex)
53           Если (YIndex % 2 == 0)
55             Вызывает OutSortedList.Add(InUnorderedList[YIndex * InNumXPanels + XIndex])
57           Иначе
59             Вызывает OutSortedList.Add(InUnorderedList[((YIndex + 1) * InNumXPanels) - (XIndex + 1)])
64     Иначе
64       Если (InDistribution == EDMXPixelMappingDistribution::TopLeftToAntiClockwise)
66         Объявляет — int32 Index = 0;
67         Цикл — for (int32 XIndex = 0; XIndex < InNumXPanels; ++XIndex)
69           Цикл — for (int32 YIndex = 0; YIndex < InNumYPanels; ++YIndex)
71             Если (InNumXPanels % 2 == 0)
73               Если (XIndex % 2 == 0)
75                 Записывает в Index значение (YIndex * InNumXPanels) + XIndex
76                 Вызывает OutSortedList.Add(InUnorderedList[Index])
78               Иначе
80                 Записывает в Index значение (InNumXPanels * (InNumYPanels - YIndex - 1)) + XIndex
81                 Вызывает OutSortedList.Add(InUnorderedList[Index])
84             Иначе
86               Если (XIndex % 2 == 0)
88                 Записывает в Index значение (YIndex * InNumXPanels) + XIndex
89                 Вызывает OutSortedList.Add(InUnorderedList[Index])
91               Иначе
93                 Записывает в Index значение (InNumXPanels * (InNumYPanels - YIndex)) - (1 + XIndex)
94                 Вызывает OutSortedList.Add(InUnorderedList[Index])
100       Иначе
100         Если (InDistribution == EDMXPixelMappingDistribution::TopRightToLeft)
102           Цикл — for (int32 YIndex = 0; YIndex < InNumYPanels; ++YIndex)
104             Цикл — for (int32 XIndex = 0; XIndex < InNumXPanels; ++XIndex)
106               Объявляет — int32 Index = ((YIndex + 1) * InNumXPanels) - (XIndex + 1);
107               Вызывает OutSortedList.Add(InUnorderedList[Index])
111         Иначе
111           Если (InDistribution == EDMXPixelMappingDistribution::BottomLeftToTop)
113             Цикл — for (int32 XIndex = 0; XIndex < InNumXPanels; ++XIndex)
115               Цикл — for (int32 YIndex = 0; YIndex < InNumYPanels; ++YIndex)
117                 Объявляет — int32 Index = (InNumXPanels * (InNumYPanels - YIndex)) - (InNumXPanels - XIndex);
118                 Вызывает OutSortedList.Add(InUnorderedList[Index])
122           Иначе
122             Если (InDistribution == EDMXPixelMappingDistribution::TopRightToAntiClockwise)
124               Цикл — for (int32 YIndex = 0; YIndex < InNumYPanels; ++YIndex)
126                 Цикл — for (int32 XIndex = 0; XIndex < InNumXPanels; ++XIndex)
128                   Если ((YIndex % 2) == 0)
130                     Вызывает OutSortedList.Add(InUnorderedList[(InNumXPanels - XIndex - 1) + (YIndex * InNumXPanels)])
132                   Иначе
134                     Вызывает OutSortedList.Add(InUnorderedList[XIndex + YIndex * InNumXPanels])
139             Иначе
139               Если (InDistribution == EDMXPixelMappingDistribution::BottomLeftToClockwise)
141                 Объявляет — int32 Index = 0;
143                 Цикл — for (int32 XIndex = 0; XIndex < InNumXPanels; ++XIndex)
145                   Цикл — for (int32 YIndex = 0; YIndex < InNumYPanels; ++YIndex)
147                     Если ((XIndex % 2) == 0)
149                       Записывает в Index значение (InNumXPanels * (InNumYPanels - YIndex)) - (InNumXPanels - XIndex)
151                       Вызывает OutSortedList.Add(InUnorderedList[Index])
153                     Иначе
155                       Записывает в Index значение ((1 + YIndex) * InNumXPanels) - (InNumXPanels - XIndex)
156                       Вызывает OutSortedList.Add(InUnorderedList[Index])
161               Иначе
161                 Если (InDistribution == EDMXPixelMappingDistribution::BottomLeftToRight)
163                   Цикл — for (int32 YIndex = 0; YIndex < InNumYPanels; ++YIndex)
165                     Цикл — for (int32 XIndex = 0; XIndex < InNumXPanels; ++XIndex)
167                       Объявляет — int32 Index = ((InNumYPanels - YIndex) * InNumXPanels) - (InNumXPanels - XIndex);
169                       Вызывает OutSortedList.Add(InUnorderedList[Index])
173                 Иначе
173                   Если (InDistribution == EDMXPixelMappingDistribution::TopRightToBottom)
175                     Цикл — for (int32 XIndex = 0; XIndex < InNumXPanels; ++XIndex)
177                       Цикл — for (int32 YIndex = 0; YIndex < InNumYPanels; ++YIndex)
179                         Объявляет — int32 Index = ((YIndex + 1) * InNumXPanels) - (XIndex + 1);
180                         Вызывает OutSortedList.Add(InUnorderedList[Index])
184                   Иначе
184                     Если (InDistribution == EDMXPixelMappingDistribution::BottomLeftAntiClockwise)
186                       Объявляет — int32 Index = 0;
187                       Цикл — for (int32 YIndex = 0; YIndex < InNumYPanels; ++YIndex)
189                         Цикл — for (int32 XIndex = 0; XIndex < InNumXPanels; ++XIndex)
191                           Если (InNumYPanels % 2 == 0)
193                             Если (YIndex % 2 == 0)
195                               Записывает в Index значение ((InNumYPanels - YIndex) * InNumXPanels) - (InNumXPanels - XIndex)
197                               Вызывает OutSortedList.Add(InUnorderedList[Index])
199                             Иначе
201                               Записывает в Index значение (InNumXPanels * (InNumYPanels - YIndex)) - (1 + XIndex)
203                               Вызывает OutSortedList.Add(InUnorderedList[Index])
206                           Иначе
208                             Если (YIndex % 2 == 0)
210                               Записывает в Index значение ((InNumYPanels - YIndex) * InNumXPanels) - (InNumXPanels - XIndex)
212                               Вызывает OutSortedList.Add(InUnorderedList[Index])
214                             Иначе
216                               Записывает в Index значение (InNumXPanels - XIndex - 1) + (YIndex * InNumXPanels)
218                               Вызывает OutSortedList.Add(InUnorderedList[Index])
225                     Иначе
225                       Если (InDistribution == EDMXPixelMappingDistribution::TopRightToClockwise)
227                         Объявляет — int32 Index = 0;
229                         Цикл — for (int32 XIndex = 0; XIndex < InNumXPanels; ++XIndex)
231                           Цикл — for (int32 YIndex = 0; YIndex < InNumYPanels; ++YIndex)
233                             Если (InNumXPanels % 2 == 0)
235                               Если (XIndex % 2 == 0)
237                                 Записывает в Index значение ((YIndex + 1) * InNumXPanels) - (XIndex + 1)
238                                 Вызывает OutSortedList.Add(InUnorderedList[Index])
240                               Иначе
242                                 Записывает в Index значение (InNumXPanels * (InNumYPanels - YIndex)) - (XIndex + 1)
243                                 Вызывает OutSortedList.Add(InUnorderedList[Index])
246                             Иначе
248                               Если (XIndex % 2 == 0)
250                                 Записывает в Index значение ((YIndex + 1) * InNumXPanels) - (XIndex + 1)
251                                 Вызывает OutSortedList.Add(InUnorderedList[Index])
253                               Иначе
255                                 Записывает в Index значение (InNumXPanels * (InNumYPanels - YIndex)) - (InNumXPanels - XIndex)
256                                 Вызывает OutSortedList.Add(InUnorderedList[Index])
262                       Иначе
262                         Если (InDistribution == EDMXPixelMappingDistribution::BottomRightToLeft)
264                           Цикл — for (int32 YIndex = 0; YIndex < InNumYPanels; ++YIndex)
266                             Цикл — for (int32 XIndex = 0; XIndex < InNumXPanels; ++XIndex)
268                               Объявляет — int32 Index = (InNumXPanels * (InNumYPanels - YIndex)) - (1 + XIndex);
270                               Вызывает OutSortedList.Add(InUnorderedList[Index])
274                         Иначе
274                           Если (InDistribution == EDMXPixelMappingDistribution::BottomRightToTop)
276                             Цикл — for (int32 XIndex = 0; XIndex < InNumXPanels; ++XIndex)
278                               Цикл — for (int32 YIndex = 0; YIndex < InNumYPanels; ++YIndex)
280                                 Объявляет — int32 Index = (InNumXPanels * InNumYPanels) - ((YIndex * InNumXPanels) + 1 + XIndex);
282                                 Вызывает OutSortedList.Add(InUnorderedList[Index])
286                           Иначе
286                             Если (InDistribution == EDMXPixelMappingDistribution::BottomRightToClockwise)
288                               Объявляет — int32 Index = 0;
290                               Цикл — for (int32 YIndex = 0; YIndex < InNumYPanels; ++YIndex)
292                                 Цикл — for (int32 XIndex = 0; XIndex < InNumXPanels; ++XIndex)
294                                   Если (InNumXPanels % 2 == 0)
296                                     Если (YIndex % 2 == 0)
298                                       Записывает в Index значение (InNumXPanels * (InNumYPanels - YIndex)) - (1 + XIndex)
300                                       Вызывает OutSortedList.Add(InUnorderedList[Index])
302                                     Иначе
304                                       Записывает в Index значение ((InNumYPanels - YIndex) * InNumXPanels) - (InNumXPanels - XIndex)
306                                       Вызывает OutSortedList.Add(InUnorderedList[Index])
309                                   Иначе
311                                     Если (YIndex % 2 == 0)
313                                       Записывает в Index значение ((InNumYPanels - YIndex) * InNumXPanels) - (InNumXPanels - XIndex)
315                                       Вызывает OutSortedList.Add(InUnorderedList[Index])
317                                     Иначе
319                                       Записывает в Index значение (InNumXPanels * (InNumYPanels - YIndex)) - (1 + XIndex)
321                                       Вызывает OutSortedList.Add(InUnorderedList[Index])
327                             Иначе
327                               Если (InDistribution == EDMXPixelMappingDistribution::BottomRightToAntiClockwise)
329                                 Объявляет — int32 Index = 0;
331                                 Цикл — for (int32 XIndex = 0; XIndex < InNumXPanels; ++XIndex)
333                                   Цикл — for (int32 YIndex = 0; YIndex < InNumYPanels; ++YIndex)
335                                     Если (InNumXPanels % 2 == 0)
337                                       Если (XIndex % 2 == 0)
339                                         Записывает в Index значение (InNumXPanels * InNumYPanels) - ((YIndex * InNumXPanels) + 1 + XIndex)
341                                         Вызывает OutSortedList.Add(InUnorderedList[Index])
343                                       Иначе
345                                         Записывает в Index значение (YIndex * InNumXPanels) + (InNumXPanels - (XIndex + 1))
347                                         Вызывает OutSortedList.Add(InUnorderedList[Index])
350                                     Иначе
352                                       Если (XIndex % 2 == 0)
354                                         Записывает в Index значение (InNumXPanels * InNumYPanels) - ((YIndex * InNumXPanels) + 1 + XIndex)
356                                         Вызывает OutSortedList.Add(InUnorderedList[Index])
358                                       Иначе
360                                         Записывает в Index значение ((YIndex + 1) * InNumXPanels) - (XIndex + 1)
362                                         Вызывает OutSortedList.Add(InUnorderedList[Index])
```

<a id="sym-871357"></a>

## FDMXPixelMappingUtils::GetNumChannelsPerCell

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingCore/Public/DMXPixelMappingUtils.h, строка 376 · prototype

```
uint32 FDMXPixelMappingUtils::GetNumChannelsPerCell(EDMXCellFormat InPixelFormat)
```

[Разбор связанной реализации](symbols-0872.md#sym-871353)

Комментарий исходника

```
Calculate amount of the channels

@param					InPixelFormat given pixel format. From 1 up to 4 colors per pixel
@return Amount of the channels
```

<a id="sym-871358"></a>

## FDMXPixelMappingUtils::GetUniverseMaxChannels

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingCore/Public/DMXPixelMappingUtils.h, строка 384 · prototype

```
uint32 FDMXPixelMappingUtils::GetUniverseMaxChannels(EDMXCellFormat InPixelFormat,uint32 InStartAddress)
```

[Разбор связанной реализации](symbols-0872.md#sym-871354)

Комментарий исходника

```
Dynamically calculate amount of the channels based on Pixel Format schema
@param					InPixelFormat given pixel format. From 1 up to 4 colors per pixel
@param					InStartAddress start universe address
@return Max channel value
```

<a id="sym-871359"></a>

## FDMXPixelMappingUtils::CanFitCellIntoChannels

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingCore/Public/DMXPixelMappingUtils.h, строка 392 · prototype

```
bool FDMXPixelMappingUtils::CanFitCellIntoChannels(EDMXCellFormat InPixelFormat,uint32 InStartAddress)
```

[Разбор связанной реализации](symbols-0872.md#sym-871355)

Комментарий исходника

```
Checking is there enough channel space for giver offset
@param					InPixelFormat given pixel format. From 1 up to 4 colors per pixel
@param					InStartAddress start universe address
@return True if it possible to fit at lease one pixel
```

<a id="sym-871360"></a>

## UAssetDefinition_DMXPixelMapping::GetAssetDisplayName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/AssetDefinitions/AssetDefinition_DMXPixelMapping.cpp, строка 11 · function

```
FText UAssetDefinition_DMXPixelMapping::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DMXPixelMapping_AssetName", "DMX Pixel Mapping". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает LOCTEXT("DMXPixelMapping_AssetName", "DMX Pixel Mapping")
```

<a id="sym-871361"></a>

## UAssetDefinition_DMXPixelMapping::GetAssetClass

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/AssetDefinitions/AssetDefinition_DMXPixelMapping.cpp, строка 16 · function

```
TSoftClassPtr<UObject> UAssetDefinition_DMXPixelMapping::GetAssetClass() const
```

Возвращает результат UDMXPixelMapping::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает UDMXPixelMapping::StaticClass()
```

<a id="sym-871362"></a>

## UAssetDefinition_DMXPixelMapping::GetAssetColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/AssetDefinitions/AssetDefinition_DMXPixelMapping.cpp, строка 21 · function

```
FLinearColor UAssetDefinition_DMXPixelMapping::GetAssetColor() const
```

AST · строки 21–24

```
23 Возвращает FColor::Red
```

<a id="sym-871363"></a>

## UAssetDefinition_DMXPixelMapping::GetAssetCategories

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/AssetDefinitions/AssetDefinition_DMXPixelMapping.cpp, строка 26 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DMXPixelMapping::GetAssetCategories() const
```

AST · строки 26–34

```
28 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(FAssetCategoryPath(LOCTEXT("DMXPixelMapping_AssetCategory", "Virtual Production")), LOCTEXT("DMXPixelMapping_CategorySection", "DMX"), ECategoryMenuType::Section) };
33 Возвращает Categories
```

<a id="sym-871364"></a>

## UAssetDefinition_DMXPixelMapping::OpenAssets

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/AssetDefinitions/AssetDefinition_DMXPixelMapping.cpp, строка 36 · function

```
EAssetCommandResult UAssetDefinition_DMXPixelMapping::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 36–55

```
38 Объявляет — EToolkitMode::Type Mode = OpenArgs.ToolkitHost.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
40 Объявляет — TArray<UObject*> Objects = OpenArgs.LoadObjects<UObject>();
41 Перебор — for (UObject* Object : Objects)
43   Если (UDMXPixelMapping* DMXPixelMapping = Cast<UDMXPixelMapping>(Object))
45     Объявляет — TSharedRef<FDMXPixelMappingToolkit> PixelMappingToolkit(MakeShared<FDMXPixelMappingToolkit>());
46     Вызывает PixelMappingToolkit->InitPixelMappingEditor(Mode, OpenArgs.ToolkitHost, DMXPixelMapping)
48   Иначе
50     Вызывает UE_LOGF(LogDMXPixelMappingEditor, Warning, "Wrong object class for pixel mapping editor %ls", *Object->GetClass()->GetFName().ToString())
54 Возвращает EAssetCommandResult::Handled
```

<a id="sym-871365"></a>

## UAssetDefinition_DMXPixelMapping::GetAssetDisplayName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/AssetDefinitions/AssetDefinition_DMXPixelMapping.h, строка 15 · prototype

```
FText UAssetDefinition_DMXPixelMapping::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871360)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-871366"></a>

## UAssetDefinition_DMXPixelMapping::GetAssetClass

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/AssetDefinitions/AssetDefinition_DMXPixelMapping.h, строка 16 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_DMXPixelMapping::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871361)

<a id="sym-871367"></a>

## UAssetDefinition_DMXPixelMapping::GetAssetColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/AssetDefinitions/AssetDefinition_DMXPixelMapping.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_DMXPixelMapping::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871362)

<a id="sym-871368"></a>

## UAssetDefinition_DMXPixelMapping::GetAssetCategories

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/AssetDefinitions/AssetDefinition_DMXPixelMapping.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DMXPixelMapping::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871363)

<a id="sym-871369"></a>

## UAssetDefinition_DMXPixelMapping::OpenAssets

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/AssetDefinitions/AssetDefinition_DMXPixelMapping.h, строка 19 · prototype

```
EAssetCommandResult UAssetDefinition_DMXPixelMapping::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0872.md#sym-871364)

<a id="sym-871370"></a>

## FDMXPixelMappingColorSpaceDetails_RGBCMY::MakeInstance

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingColorSpaceDetails_RGBCMY.cpp, строка 19 · function

```
TSharedRef<IDetailCustomization> FDMXPixelMappingColorSpaceDetails_RGBCMY::MakeInstance()
```

AST · строки 19–22

```
21 Возвращает MakeShared<FDMXPixelMappingColorSpaceDetails_RGBCMY>()
```

<a id="sym-871371"></a>

## FDMXPixelMappingColorSpaceDetails_RGBCMY::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingColorSpaceDetails_RGBCMY.cpp, строка 24 · function

```
void FDMXPixelMappingColorSpaceDetails_RGBCMY::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 24–55

```
27 Записывает в SendCyanHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDMXPixelMappingColorSpace_RGBCMY, bSendCyan))
28 Записывает в SendMagentaHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDMXPixelMappingColorSpace_RGBCMY, bSendMagenta))
29 Записывает в SendYellowHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDMXPixelMappingColorSpace_RGBCMY, bSendYellow))
30 Вызывает SendCyanHandle->MarkHiddenByCustomization()
31 Вызывает SendMagentaHandle->MarkHiddenByCustomization()
32 Вызывает SendYellowHandle->MarkHiddenByCustomization()
34 Объявляет — FDMXAttributeRowData RedAttributeRowData;
35 Записывает в RedAttributeRowData.AttributeHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDMXPixelMappingColorSpace_RGBCMY, RedAttribute))
36 Записывает в RedAttributeRowData.AttributeLabel значение TAttribute<FText>::CreateLambda([this]() { return GetRedAttributeDisplayName(); })
37 Записывает в RedAttributeRowData.IsInvertColorHandle значение SendCyanHandle
38 Записывает в RedAttributeRowData.InvertColorLabel значение LOCTEXT("InvertRedToCyanLabel", "Send Cyan")
39 Вызывает GenerateAttributeRow(DetailBuilder, RedAttributeRowData)
41 Объявляет — FDMXAttributeRowData GreenAttributeRowData;
42 Записывает в GreenAttributeRowData.AttributeHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDMXPixelMappingColorSpace_RGBCMY, GreenAttribute))
43 Записывает в GreenAttributeRowData.AttributeLabel значение TAttribute<FText>::CreateLambda([this]() { return GetGreenAttributeDisplayName(); })
44 Записывает в GreenAttributeRowData.IsInvertColorHandle значение SendMagentaHandle
45 Записывает в GreenAttributeRowData.InvertColorLabel значение LOCTEXT("InvertGreenToMagentaLabel", "Send Magenta")
46 Вызывает GenerateAttributeRow(DetailBuilder, GreenAttributeRowData)
48 Объявляет — FDMXAttributeRowData BlueAttributeRowData;
49 Записывает в BlueAttributeRowData.AttributeHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDMXPixelMappingColorSpace_RGBCMY, BlueAttribute))
50 Записывает в BlueAttributeRowData.AttributeLabel значение TAttribute<FText>::CreateLambda([this]() { return GetBlueAttributeDisplayName(); })
51 Записывает в BlueAttributeRowData.IsInvertColorHandle значение SendYellowHandle
52 Записывает в BlueAttributeRowData.InvertColorLabel значение LOCTEXT("InvertBlueToMagentaLabel", "Send Yellow")
53 Записывает в BlueAttributeRowData.bAppendSeparator значение true
54 Вызывает GenerateAttributeRow(DetailBuilder, BlueAttributeRowData)
```

<a id="sym-871372"></a>

## FDMXPixelMappingColorSpaceDetails_RGBCMY::CustomizeDetails::__anonac896a9f0102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingColorSpaceDetails_RGBCMY.cpp, строка 36 · function

```
FDMXPixelMappingColorSpaceDetails_RGBCMY::CustomizeDetails::__anonac896a9f0102()
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — [this]
36 Возвращает GetRedAttributeDisplayName()
```

<a id="sym-871373"></a>

## FDMXPixelMappingColorSpaceDetails_RGBCMY::CustomizeDetails::__anonac896a9f0202

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingColorSpaceDetails_RGBCMY.cpp, строка 43 · function

```
FDMXPixelMappingColorSpaceDetails_RGBCMY::CustomizeDetails::__anonac896a9f0202()
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — [this]
43 Возвращает GetGreenAttributeDisplayName()
```

<a id="sym-871374"></a>

## FDMXPixelMappingColorSpaceDetails_RGBCMY::CustomizeDetails::__anonac896a9f0302

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingColorSpaceDetails_RGBCMY.cpp, строка 50 · function

```
FDMXPixelMappingColorSpaceDetails_RGBCMY::CustomizeDetails::__anonac896a9f0302()
```

Лямбда AST · строки 50–50

```
50 Захват лямбды — [this]
50 Возвращает GetBlueAttributeDisplayName()
```

<a id="sym-871375"></a>

## FDMXPixelMappingColorSpaceDetails_RGBCMY::GenerateAttributeRow

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingColorSpaceDetails_RGBCMY.cpp, строка 57 · function

```
void FDMXPixelMappingColorSpaceDetails_RGBCMY::GenerateAttributeRow(IDetailLayoutBuilder & DetailBuilder,const FDMXAttributeRowData & AttributeRowData)
```

AST · строки 57–105

```
59 Объявляет — IDetailCategoryBuilder& ColorSpaceCategory = DetailBuilder.EditCategory("RGB");
60 Объявляет — IDetailPropertyRow& Row = ColorSpaceCategory.AddProperty(AttributeRowData.AttributeHandle);
62 Объявляет — TSharedPtr<SWidget> NameWidget;
63 Объявляет — TSharedPtr<SWidget> ValueWidget;
64 Объявляет — FDetailWidgetRow DefaultWidgetRow;
65 Вызывает Row.GetDefaultWidgets(NameWidget, ValueWidget, DefaultWidgetRow)
67 Операция — Row.CustomWidget() .NameContent() [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text(AttributeRowData.AttributeLabel) ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .MinDesiredWidth(120.f) [ ValueWidget.ToSharedRef() ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f, 0.f, 0.f) [ AttributeRowData.IsInvertColorHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text(AttributeRowData.InvertColorLabel) ] ]
```

<a id="sym-871376"></a>

## FDMXPixelMappingColorSpaceDetails_RGBCMY::GetRedAttributeDisplayName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingColorSpaceDetails_RGBCMY.cpp, строка 107 · function

```
FText FDMXPixelMappingColorSpaceDetails_RGBCMY::GetRedAttributeDisplayName() const
```

AST · строки 107–115

```
109 Объявляет — bool bIsCyan = false;
110 Вызывает SendCyanHandle->GetValue(bIsCyan)
112 Возвращает bIsCyan ? LOCTEXT("RedAsCyanAttributeDisplayName", "Cyan Attribute") : LOCTEXT("RedAttributeDisplayName", "Red Attribute")
```

<a id="sym-871377"></a>

## FDMXPixelMappingColorSpaceDetails_RGBCMY::GetGreenAttributeDisplayName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingColorSpaceDetails_RGBCMY.cpp, строка 117 · function

```
FText FDMXPixelMappingColorSpaceDetails_RGBCMY::GetGreenAttributeDisplayName() const
```

AST · строки 117–125

```
119 Объявляет — bool bIsMagenta = false;
120 Вызывает SendMagentaHandle->GetValue(bIsMagenta)
122 Возвращает bIsMagenta ? LOCTEXT("GreenAsMagentaAttributeDisplayName", "Magenta Attribute") : LOCTEXT("GreenAttributeDisplayName", "Green Attribute")
```

<a id="sym-871378"></a>

## FDMXPixelMappingColorSpaceDetails_RGBCMY::GetBlueAttributeDisplayName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingColorSpaceDetails_RGBCMY.cpp, строка 127 · function

```
FText FDMXPixelMappingColorSpaceDetails_RGBCMY::GetBlueAttributeDisplayName() const
```

AST · строки 127–135

```
129 Объявляет — bool bIsYellow = false;
130 Вызывает SendYellowHandle->GetValue(bIsYellow)
132 Возвращает bIsYellow ? LOCTEXT("BlueAsYellowAttributeDisplayName", "Yellow Attribute") : LOCTEXT("BlueAttributeDisplayName", "Blue Attribute")
```

<a id="sym-871379"></a>

## FDMXPixelMappingColorSpaceDetails_RGBCMY::MakeInstance

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingColorSpaceDetails_RGBCMY.h, строка 20 · prototype

```
TSharedRef<IDetailCustomization> FDMXPixelMappingColorSpaceDetails_RGBCMY::MakeInstance()
```

[Разбор связанной реализации](symbols-0872.md#sym-871370)

Комментарий исходника

```
Creates an instance of this customization
```

<a id="sym-871380"></a>

## FDMXPixelMappingColorSpaceDetails_RGBCMY::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingColorSpaceDetails_RGBCMY.h, строка 23 · prototype

```
void FDMXPixelMappingColorSpaceDetails_RGBCMY::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0872.md#sym-871371)

Комментарий исходника

```
~ Begin IDetailCustomization interface
```

<a id="sym-871381"></a>

## FDMXPixelMappingColorSpaceDetails_RGBCMY::GenerateAttributeRow

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingColorSpaceDetails_RGBCMY.h, строка 38 · prototype

```
void FDMXPixelMappingColorSpaceDetails_RGBCMY::GenerateAttributeRow(IDetailLayoutBuilder & DetailBuilder,const FDMXAttributeRowData & AttributeRowData)
```

[Разбор связанной реализации](symbols-0872.md#sym-871375)

Комментарий исходника

```
Generates the row for one of the Attributes
```

<a id="sym-871382"></a>

## FDMXPixelMappingColorSpaceDetails_RGBCMY::GetRedAttributeDisplayName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingColorSpaceDetails_RGBCMY.h, строка 41 · prototype

```
FText FDMXPixelMappingColorSpaceDetails_RGBCMY::GetRedAttributeDisplayName() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871376)

Комментарий исходника

```
Returns the Display Name of the Red Attribute
```

<a id="sym-871383"></a>

## FDMXPixelMappingColorSpaceDetails_RGBCMY::GetGreenAttributeDisplayName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingColorSpaceDetails_RGBCMY.h, строка 44 · prototype

```
FText FDMXPixelMappingColorSpaceDetails_RGBCMY::GetGreenAttributeDisplayName() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871377)

Комментарий исходника

```
Returns the Display Name of the Red Attribute
```

<a id="sym-871384"></a>

## FDMXPixelMappingColorSpaceDetails_RGBCMY::GetBlueAttributeDisplayName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingColorSpaceDetails_RGBCMY.h, строка 47 · prototype

```
FText FDMXPixelMappingColorSpaceDetails_RGBCMY::GetBlueAttributeDisplayName() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871378)

Комментарий исходника

```
Returns the Display Name of the Red Attribute
```

<a id="sym-871385"></a>

## FDMXPixelMappingDetailCustomization_FixtureGroup::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_FixtureGroup.cpp, строка 12 · function

```
void FDMXPixelMappingDetailCustomization_FixtureGroup::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 12–22

```
14 Записывает в PropertyUtilities значение InDetailLayout.GetPropertyUtilities()
17 Вызывает InDetailLayout.HideProperty(GET_MEMBER_NAME_CHECKED(UDMXPixelMappingFixtureGroupComponent, DMXLibrary))
18 Вызывает InDetailLayout.HideProperty(GET_MEMBER_NAME_CHECKED(UDMXPixelMappingFixtureGroupComponent, LayoutScript))
21 Вызывает UDMXPixelMappingBaseComponent::GetOnComponentAdded().AddSP(this, &FDMXPixelMappingDetailCustomization_FixtureGroup::OnComponentAddedOrRemoved)
```

<a id="sym-871386"></a>

## FDMXPixelMappingDetailCustomization_FixtureGroup::OnComponentAddedOrRemoved

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_FixtureGroup.cpp, строка 24 · function

```
void FDMXPixelMappingDetailCustomization_FixtureGroup::OnComponentAddedOrRemoved(UDMXPixelMapping * PixelMapping,UDMXPixelMappingBaseComponent * Component)
```

Передаёт управление PropertyUtilities->RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает PropertyUtilities->RequestRefresh()
```

<a id="sym-871387"></a>

## FDMXPixelMappingDetailCustomization_FixtureGroup::MakeInstance

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_FixtureGroup.h, строка 20 · function

```
TSharedRef<IDetailCustomization> FDMXPixelMappingDetailCustomization_FixtureGroup::MakeInstance(const TWeakPtr<FDMXPixelMappingToolkit> InToolkitWeakPtr)
```

AST · строки 20–23

```
22 Возвращает MakeShared<FDMXPixelMappingDetailCustomization_FixtureGroup>(InToolkitWeakPtr)
```

<a id="sym-871388"></a>

## FDMXPixelMappingDetailCustomization_FixtureGroup::FDMXPixelMappingDetailCustomization_FixtureGroup

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_FixtureGroup.h, строка 26 · function

```
FDMXPixelMappingDetailCustomization_FixtureGroup::FDMXPixelMappingDetailCustomization_FixtureGroup(const TWeakPtr<FDMXPixelMappingToolkit> InToolkitWeakPtr)
```

AST · строки 26–28

```
27 Инициализирует — : ToolkitWeakPtr(InToolkitWeakPtr)
28 Пустое тело функции.
```

<a id="sym-871389"></a>

## FDMXPixelMappingDetailCustomization_FixtureGroup::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_FixtureGroup.h, строка 31 · prototype

```
void FDMXPixelMappingDetailCustomization_FixtureGroup::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0872.md#sym-871385)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-871390"></a>

## FDMXPixelMappingDetailCustomization_FixtureGroup::OnComponentAddedOrRemoved

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_FixtureGroup.h, строка 35 · prototype

```
void FDMXPixelMappingDetailCustomization_FixtureGroup::OnComponentAddedOrRemoved(UDMXPixelMapping * PixelMapping,UDMXPixelMappingBaseComponent * Component)
```

[Разбор связанной реализации](symbols-0872.md#sym-871386)

Комментарий исходника

```
Called when a component was added or removed
```

<a id="sym-871391"></a>

## FDMXPixelMappingDetailCustomization_FixtureGroupItem::FDMXPixelMappingDetailCustomization_FixtureGroupItem

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_FixtureGroupItem.cpp, строка 11 · function

```
FDMXPixelMappingDetailCustomization_FixtureGroupItem::FDMXPixelMappingDetailCustomization_FixtureGroupItem(const TWeakPtr<FDMXPixelMappingToolkit> InToolkitWeakPtr)
```

AST · строки 11–13

```
12 Инициализирует — : ToolkitWeakPtr(InToolkitWeakPtr)
13 Пустое тело функции.
```

<a id="sym-871392"></a>

## FDMXPixelMappingDetailCustomization_FixtureGroupItem::MakeInstance

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_FixtureGroupItem.cpp, строка 15 · function

```
TSharedRef<IDetailCustomization> FDMXPixelMappingDetailCustomization_FixtureGroupItem::MakeInstance(const TWeakPtr<FDMXPixelMappingToolkit> InToolkitWeakPtr)
```

AST · строки 15–18

```
17 Возвращает MakeShared<FDMXPixelMappingDetailCustomization_FixtureGroupItem>(InToolkitWeakPtr)
```

<a id="sym-871393"></a>

## FDMXPixelMappingDetailCustomization_FixtureGroupItem::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_FixtureGroupItem.cpp, строка 20 · function

```
void FDMXPixelMappingDetailCustomization_FixtureGroupItem::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

AST с фрагментами · строки 20–103

```
23 Объявляет — IDetailCategoryBuilder& CategoryBuilder = InDetailLayout.EditCategory("Editor Settings");
25 Записывает в UsePatchColorHandle значение InDetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UDMXPixelMappingOutputDMXComponent, bUsePatchColor), UDMXPixelMappingOutputDMXComponent::StaticClass())
26 Вызывает CategoryBuilder.AddProperty(UsePatchColorHandle)
28 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // The EditorColor property should no longer be publicly accessed. However it's ok to access it here. const FName EditorColorMemberName = GET_MEMBER_NAME_CHECKED(UDMXPixelMappingOutputComponent, EditorColor);
31 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS const TSharedRef<IPropertyHandle> EditorColorHandle = InDetailLayout.GetProperty(EditorColorMemberName, UDMXPixelMappingOutputComponent::StaticClass());
34 Вызывает CategoryBuilder.AddProperty(EditorColorHandle) .EditCondition(TAttribute<bool>::CreateSP(this, &FDMXPixelMappingDetailCustomization_FixtureGroupItem::CanEditEditorColor), FOnBooleanValueChanged())
38 Вызывает InDetailLayout.SortCategories([](const TMap<FName, IDetailCategoryBuilder*>& CategoryMap) { int32 SortOrder = 0; IDetailCategoryBuilder* const* FixturePatchCategoryPtr = CategoryMap.Find("Fixture Patch"); if (FixturePatchCategoryPtr) { (*FixturePatchCategoryPtr)->SetSortOrder(SortOrder++); } IDetailCategoryBuilder* const* ColorSpaceCategoryPtr = CategoryMap.Find("Color Space"); if (ColorSpaceCategoryPtr) { (*ColorSpaceCategoryPtr)->SetSortOrder(SortOrder++); } // Either 'RGB' 'XY' or 'XYZ' is displayed IDetailCategoryBuilder* const* RGBCategoryPtr = CategoryMap.Find("RGB"); if (RGBCategoryPtr) { (*RGBCategoryPtr)->SetSortOrder(SortOrder++); } IDetailCategoryBuilder* const* XYCategoryPtr = CategoryMap.Find("XY"); if (XYCategoryPtr) { (*XYCategoryPtr)->SetSortOrder(SortOrder++); } IDetailCategoryBuilder* const* XYZCategoryPtr = CategoryMap.Find("XYZ"); if (XYZCategoryPtr) { (*XYZCategoryPtr)->SetSortOrder(SortOrder++); } IDetailCategoryBuilder* const* IntensityCategoryPtr = CategoryMap.Find("Luminance"); if (IntensityCategoryPtr) { (*IntensityCategoryPtr)->SetSortOrder(SortOrder++); } IDetailCategoryBuilder* const* QualityCategoryPtr = CategoryMap.Find("Quality"); if (QualityCategoryPtr) { (*QualityCategoryPtr)->SetSortOrder(SortOrder++); } IDetailCategoryBuilder* const* ModulatorsCategoryPtr = CategoryMap.Find("Output Modulators"); if (ModulatorsCategoryPtr) { (*ModulatorsCategoryPtr)->SetSortOrder(SortOrder++); } IDetailCategoryBuilder* const* TransformCategoryPtr = CategoryMap.Find("Transform"); if (TransformCategoryPtr) { (*TransformCategoryPtr)->SetSortOrder(SortOrder++); } IDetailCategoryBuilder* const* EditorSettingsCategoryPtr = CategoryMap.Find("Editor Settings"); if (EditorSettingsCategoryPtr) { (*EditorSettingsCategoryPtr)->SetSortOrder(SortOrder++); } })
```

<a id="sym-871394"></a>

## FDMXPixelMappingDetailCustomization_FixtureGroupItem::CustomizeDetails::__anon7665e5990102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_FixtureGroupItem.cpp, строка 39 · function

```
FDMXPixelMappingDetailCustomization_FixtureGroupItem::CustomizeDetails::__anon7665e5990102(const TMap<FName, IDetailCategoryBuilder*>& CategoryMap)
```

Лямбда AST · строки 39–102

```
38 Захват лямбды — []
40 Объявляет — int32 SortOrder = 0;
42 Объявляет — IDetailCategoryBuilder* const* FixturePatchCategoryPtr = CategoryMap.Find("Fixture Patch");
43 Если (FixturePatchCategoryPtr)
45   Вызывает (*FixturePatchCategoryPtr)->SetSortOrder(SortOrder++)
48 Объявляет — IDetailCategoryBuilder* const* ColorSpaceCategoryPtr = CategoryMap.Find("Color Space");
49 Если (ColorSpaceCategoryPtr)
51   Вызывает (*ColorSpaceCategoryPtr)->SetSortOrder(SortOrder++)
55 Объявляет — IDetailCategoryBuilder* const* RGBCategoryPtr = CategoryMap.Find("RGB");
56 Если (RGBCategoryPtr)
58   Вызывает (*RGBCategoryPtr)->SetSortOrder(SortOrder++)
61 Объявляет — IDetailCategoryBuilder* const* XYCategoryPtr = CategoryMap.Find("XY");
62 Если (XYCategoryPtr)
64   Вызывает (*XYCategoryPtr)->SetSortOrder(SortOrder++)
67 Объявляет — IDetailCategoryBuilder* const* XYZCategoryPtr = CategoryMap.Find("XYZ");
68 Если (XYZCategoryPtr)
70   Вызывает (*XYZCategoryPtr)->SetSortOrder(SortOrder++)
73 Объявляет — IDetailCategoryBuilder* const* IntensityCategoryPtr = CategoryMap.Find("Luminance");
74 Если (IntensityCategoryPtr)
76   Вызывает (*IntensityCategoryPtr)->SetSortOrder(SortOrder++)
79 Объявляет — IDetailCategoryBuilder* const* QualityCategoryPtr = CategoryMap.Find("Quality");
80 Если (QualityCategoryPtr)
82   Вызывает (*QualityCategoryPtr)->SetSortOrder(SortOrder++)
85 Объявляет — IDetailCategoryBuilder* const* ModulatorsCategoryPtr = CategoryMap.Find("Output Modulators");
86 Если (ModulatorsCategoryPtr)
88   Вызывает (*ModulatorsCategoryPtr)->SetSortOrder(SortOrder++)
91 Объявляет — IDetailCategoryBuilder* const* TransformCategoryPtr = CategoryMap.Find("Transform");
92 Если (TransformCategoryPtr)
94   Вызывает (*TransformCategoryPtr)->SetSortOrder(SortOrder++)
97 Объявляет — IDetailCategoryBuilder* const* EditorSettingsCategoryPtr = CategoryMap.Find("Editor Settings");
98 Если (EditorSettingsCategoryPtr)
100   Вызывает (*EditorSettingsCategoryPtr)->SetSortOrder(SortOrder++)
```

<a id="sym-871395"></a>

## FDMXPixelMappingDetailCustomization_FixtureGroupItem::CanEditEditorColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_FixtureGroupItem.cpp, строка 105 · function

```
bool FDMXPixelMappingDetailCustomization_FixtureGroupItem::CanEditEditorColor() const
```

AST · строки 105–114

```
107 Объявляет — bool bUsePatchColor;
108 Если (UsePatchColorHandle->GetValue(bUsePatchColor) == FPropertyAccess::Success)
110   Возвращает !bUsePatchColor
113 Возвращает true
```

<a id="sym-871396"></a>

## FDMXPixelMappingDetailCustomization_FixtureGroupItem::MakeInstance

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_FixtureGroupItem.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FDMXPixelMappingDetailCustomization_FixtureGroupItem::MakeInstance(const TWeakPtr<FDMXPixelMappingToolkit> InToolkitWeakPtr)
```

[Разбор связанной реализации](symbols-0872.md#sym-871392)

<a id="sym-871397"></a>

## FDMXPixelMappingDetailCustomization_FixtureGroupItem::FDMXPixelMappingDetailCustomization_FixtureGroupItem

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_FixtureGroupItem.h, строка 18 · prototype

```
FDMXPixelMappingDetailCustomization_FixtureGroupItem::FDMXPixelMappingDetailCustomization_FixtureGroupItem(const TWeakPtr<FDMXPixelMappingToolkit> InToolkitWeakPtr)
```

[Разбор связанной реализации](symbols-0872.md#sym-871391)

<a id="sym-871398"></a>

## FDMXPixelMappingDetailCustomization_FixtureGroupItem::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_FixtureGroupItem.h, строка 21 · prototype

```
void FDMXPixelMappingDetailCustomization_FixtureGroupItem::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0872.md#sym-871393)

Комментарий исходника

```
~ IDetailCustomization interface begin
```

<a id="sym-871399"></a>

## FDMXPixelMappingDetailCustomization_FixtureGroupItem::CanEditEditorColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_FixtureGroupItem.h, строка 26 · prototype

```
bool FDMXPixelMappingDetailCustomization_FixtureGroupItem::CanEditEditorColor() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871395)

Комментарий исходника

```
Returns true if the EditorColor property is editable
```

<a id="sym-871400"></a>

## FDMXPixelMappingDetailCustomization_Matrix::FDMXPixelMappingDetailCustomization_Matrix

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Matrix.cpp, строка 11 · function

```
FDMXPixelMappingDetailCustomization_Matrix::FDMXPixelMappingDetailCustomization_Matrix(const TWeakPtr<FDMXPixelMappingToolkit> InToolkitWeakPtr)
```

AST · строки 11–13

```
12 Инициализирует — : ToolkitWeakPtr(InToolkitWeakPtr)
13 Пустое тело функции.
```

<a id="sym-871401"></a>

## FDMXPixelMappingDetailCustomization_Matrix::MakeInstance

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Matrix.cpp, строка 15 · function

```
TSharedRef<IDetailCustomization> FDMXPixelMappingDetailCustomization_Matrix::MakeInstance(const TWeakPtr<FDMXPixelMappingToolkit> InToolkitWeakPtr)
```

AST · строки 15–18

```
17 Возвращает MakeShared<FDMXPixelMappingDetailCustomization_Matrix>(InToolkitWeakPtr)
```

<a id="sym-871402"></a>

## FDMXPixelMappingDetailCustomization_Matrix::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Matrix.cpp, строка 20 · function

```
void FDMXPixelMappingDetailCustomization_Matrix::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

AST с фрагментами · строки 20–112

```
23 Вызывает InDetailLayout.HideProperty(GET_MEMBER_NAME_CHECKED(UDMXPixelMappingMatrixComponent, LayoutScript))
26 Объявляет — IDetailCategoryBuilder& CategoryBuilder = InDetailLayout.EditCategory("Editor Settings");
28 Записывает в UsePatchColorHandle значение InDetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UDMXPixelMappingOutputDMXComponent, bUsePatchColor), UDMXPixelMappingOutputDMXComponent::StaticClass())
29 Вызывает CategoryBuilder.AddProperty(UsePatchColorHandle)
31 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // The EditorColor property should no longer be publicly accessed. However it's ok to access it here. const FName EditorColorMemberName = GET_MEMBER_NAME_CHECKED(UDMXPixelMappingOutputComponent, EditorColor);
34 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS const TSharedRef<IPropertyHandle> EditorColorHandle = InDetailLayout.GetProperty(EditorColorMemberName, UDMXPixelMappingOutputComponent::StaticClass());
37 Вызывает CategoryBuilder.AddProperty(EditorColorHandle) .EditCondition(TAttribute<bool>::CreateSP(this, &FDMXPixelMappingDetailCustomization_Matrix::CanEditEditorColor), FOnBooleanValueChanged())
41 Вызывает InDetailLayout.SortCategories([](const TMap<FName, IDetailCategoryBuilder*>& CategoryMap) { int32 SortOrder = 0; IDetailCategoryBuilder* const* FixturePatchCategoryPtr = CategoryMap.Find("Fixture Patch"); if (FixturePatchCategoryPtr) { (*FixturePatchCategoryPtr)->SetSortOrder(SortOrder++); } IDetailCategoryBuilder* const* ColorSpaceCategoryPtr = CategoryMap.Find("Color Space"); if (ColorSpaceCategoryPtr) { (*ColorSpaceCategoryPtr)->SetSortOrder(SortOrder++); } // Either 'RGB' 'XY' or 'XYZ' is displayed IDetailCategoryBuilder* const* RGBCategoryPtr = CategoryMap.Find("RGB"); if (RGBCategoryPtr) { (*RGBCategoryPtr)->SetSortOrder(SortOrder++); } IDetailCategoryBuilder* const* XYCategoryPtr = CategoryMap.Find("XY"); if (XYCategoryPtr) { (*XYCategoryPtr)->SetSortOrder(SortOrder++); } IDetailCategoryBuilder* const* XYZCategoryPtr = CategoryMap.Find("XYZ"); if (XYZCategoryPtr) { (*XYZCategoryPtr)->SetSortOrder(SortOrder++); } IDetailCategoryBuilder* const* IntensityCategoryPtr = CategoryMap.Find("Luminance"); if (IntensityCategoryPtr) { (*IntensityCategoryPtr)->SetSortOrder(SortOrder++); } IDetailCategoryBuilder* const* QualityCategoryPtr = CategoryMap.Find("Quality"); if (QualityCategoryPtr) { (*QualityCategoryPtr)->SetSortOrder(SortOrder++); } IDetailCategoryBuilder* const* ModulatorsCategoryPtr = CategoryMap.Find("Output Modulators"); if (ModulatorsCategoryPtr) { (*ModulatorsCategoryPtr)->SetSortOrder(SortOrder++); } IDetailCategoryBuilder* const* TransformCategoryPtr = CategoryMap.Find("Transform"); if (TransformCategoryPtr) { (*TransformCategoryPtr)->SetSortOrder(SortOrder++); } IDetailCategoryBuilder* const* MatrixCategoryPtr = CategoryMap.Find("Matrix"); if (MatrixCategoryPtr) { (*MatrixCategoryPtr)->SetSortOrder(SortOrder++); } IDetailCategoryBuilder* const* EditorSettingsCategoryPtr = CategoryMap.Find("Editor Settings"); if (EditorSettingsCategoryPtr) { (*EditorSettingsCategoryPtr)->SetSortOrder(SortOrder++); } })
```

<a id="sym-871403"></a>

## FDMXPixelMappingDetailCustomization_Matrix::CustomizeDetails::__anon92ab54eb0102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Matrix.cpp, строка 42 · function

```
FDMXPixelMappingDetailCustomization_Matrix::CustomizeDetails::__anon92ab54eb0102(const TMap<FName, IDetailCategoryBuilder*>& CategoryMap)
```

Лямбда AST · строки 42–111

```
41 Захват лямбды — []
43 Объявляет — int32 SortOrder = 0;
45 Объявляет — IDetailCategoryBuilder* const* FixturePatchCategoryPtr = CategoryMap.Find("Fixture Patch");
46 Если (FixturePatchCategoryPtr)
48   Вызывает (*FixturePatchCategoryPtr)->SetSortOrder(SortOrder++)
51 Объявляет — IDetailCategoryBuilder* const* ColorSpaceCategoryPtr = CategoryMap.Find("Color Space");
52 Если (ColorSpaceCategoryPtr)
54   Вызывает (*ColorSpaceCategoryPtr)->SetSortOrder(SortOrder++)
58 Объявляет — IDetailCategoryBuilder* const* RGBCategoryPtr = CategoryMap.Find("RGB");
59 Если (RGBCategoryPtr)
61   Вызывает (*RGBCategoryPtr)->SetSortOrder(SortOrder++)
64 Объявляет — IDetailCategoryBuilder* const* XYCategoryPtr = CategoryMap.Find("XY");
65 Если (XYCategoryPtr)
67   Вызывает (*XYCategoryPtr)->SetSortOrder(SortOrder++)
70 Объявляет — IDetailCategoryBuilder* const* XYZCategoryPtr = CategoryMap.Find("XYZ");
71 Если (XYZCategoryPtr)
73   Вызывает (*XYZCategoryPtr)->SetSortOrder(SortOrder++)
76 Объявляет — IDetailCategoryBuilder* const* IntensityCategoryPtr = CategoryMap.Find("Luminance");
77 Если (IntensityCategoryPtr)
79   Вызывает (*IntensityCategoryPtr)->SetSortOrder(SortOrder++)
82 Объявляет — IDetailCategoryBuilder* const* QualityCategoryPtr = CategoryMap.Find("Quality");
83 Если (QualityCategoryPtr)
85   Вызывает (*QualityCategoryPtr)->SetSortOrder(SortOrder++)
88 Объявляет — IDetailCategoryBuilder* const* ModulatorsCategoryPtr = CategoryMap.Find("Output Modulators");
89 Если (ModulatorsCategoryPtr)
91   Вызывает (*ModulatorsCategoryPtr)->SetSortOrder(SortOrder++)
94 Объявляет — IDetailCategoryBuilder* const* TransformCategoryPtr = CategoryMap.Find("Transform");
95 Если (TransformCategoryPtr)
97   Вызывает (*TransformCategoryPtr)->SetSortOrder(SortOrder++)
100 Объявляет — IDetailCategoryBuilder* const* MatrixCategoryPtr = CategoryMap.Find("Matrix");
101 Если (MatrixCategoryPtr)
103   Вызывает (*MatrixCategoryPtr)->SetSortOrder(SortOrder++)
106 Объявляет — IDetailCategoryBuilder* const* EditorSettingsCategoryPtr = CategoryMap.Find("Editor Settings");
107 Если (EditorSettingsCategoryPtr)
109   Вызывает (*EditorSettingsCategoryPtr)->SetSortOrder(SortOrder++)
```

<a id="sym-871404"></a>

## FDMXPixelMappingDetailCustomization_Matrix::CanEditEditorColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Matrix.cpp, строка 114 · function

```
bool FDMXPixelMappingDetailCustomization_Matrix::CanEditEditorColor() const
```

AST · строки 114–123

```
116 Объявляет — bool bUsePatchColor;
117 Если (UsePatchColorHandle->GetValue(bUsePatchColor) == FPropertyAccess::Success)
119   Возвращает !bUsePatchColor
122 Возвращает true
```

<a id="sym-871405"></a>

## FDMXPixelMappingDetailCustomization_Matrix::FDMXPixelMappingDetailCustomization_Matrix

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Matrix.h, строка 16 · prototype

```
FDMXPixelMappingDetailCustomization_Matrix::FDMXPixelMappingDetailCustomization_Matrix(const TWeakPtr<FDMXPixelMappingToolkit> InToolkitWeakPtr)
```

[Разбор связанной реализации](symbols-0872.md#sym-871400)

<a id="sym-871406"></a>

## FDMXPixelMappingDetailCustomization_Matrix::MakeInstance

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Matrix.h, строка 18 · prototype

```
TSharedRef<IDetailCustomization> FDMXPixelMappingDetailCustomization_Matrix::MakeInstance(const TWeakPtr<FDMXPixelMappingToolkit> InToolkitWeakPtr)
```

[Разбор связанной реализации](symbols-0872.md#sym-871401)

<a id="sym-871407"></a>

## FDMXPixelMappingDetailCustomization_Matrix::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Matrix.h, строка 21 · prototype

```
void FDMXPixelMappingDetailCustomization_Matrix::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0872.md#sym-871402)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-871408"></a>

## FDMXPixelMappingDetailCustomization_Matrix::CanEditEditorColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Matrix.h, строка 25 · prototype

```
bool FDMXPixelMappingDetailCustomization_Matrix::CanEditEditorColor() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871404)

Комментарий исходника

```
Returns true if the EditorColor property is editable
```

<a id="sym-871409"></a>

## FDMXPixelMappingDetailCustomization_OutputDMX::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_OutputDMX.cpp, строка 18 · function

```
void FDMXPixelMappingDetailCustomization_OutputDMX::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 18–23

```
20 Записывает в PropertyUtilities значение InDetailLayout.GetPropertyUtilities()
22 Вызывает CreateModulatorDetails(InDetailLayout)
```

<a id="sym-871410"></a>

## FDMXPixelMappingDetailCustomization_OutputDMX::CreateModulatorDetails

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_OutputDMX.cpp, строка 25 · function

```
void FDMXPixelMappingDetailCustomization_OutputDMX::CreateModulatorDetails(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 25–115

```
27 Объявляет — IDetailCategoryBuilder& ModualtorsCategory = InDetailLayout.EditCategory("Output Modulators", LOCTEXT("DMXModulatorsCategory", "Output Modulators"), ECategoryPriority::Important);
29 Объявляет — const TSharedPtr<IPropertyHandle> ModulatorClassesHandle = InDetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UDMXPixelMappingOutputDMXComponent, ModulatorClasses));
30 Вызывает ModulatorClassesHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDMXPixelMappingDetailCustomization_OutputDMX::ForceRefresh))
31 Вызывает ModulatorClassesHandle->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDMXPixelMappingDetailCustomization_OutputDMX::ForceRefresh))
33 Вызывает ModualtorsCategory.AddProperty(ModulatorClassesHandle)
35 Объявляет — const TSharedPtr<IPropertyHandle> ModulatorsHandle = InDetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UDMXPixelMappingOutputDMXComponent, Modulators));
36 Вызывает InDetailLayout.HideProperty(ModulatorsHandle)
39 Объявляет — TArray<TWeakObjectPtr<UObject>> CustomizedObjects;
40 Вызывает InDetailLayout.GetObjectsBeingCustomized(CustomizedObjects)
41 Если (CustomizedObjects.Num() > 0)
43   Если (UDMXPixelMappingOutputDMXComponent* FirstOutputDMXComponent = Cast<UDMXPixelMappingOutputDMXComponent>(CustomizedObjects[0].Get()))
45     Цикл — for (int32 IndexModulator = 0; IndexModulator < FirstOutputDMXComponent->Modulators.Num(); IndexModulator++)
47       Объявляет — TArray<UObject*> ModulatorsToEdit;
48       Если (CustomizedObjects.Num() > 1)
50         Объявляет — UClass* ModulatorClass = FirstOutputDMXComponent->Modulators[IndexModulator]->GetClass();
52         Перебор — for (const TWeakObjectPtr<UObject>& CustomizedObject : CustomizedObjects)
54           Если (UDMXPixelMappingOutputDMXComponent* OutputDMXComponent = Cast<UDMXPixelMappingOutputDMXComponent>(CustomizedObject.Get()))
56             Объявляет — const bool bMultiEditableModulator = OutputDMXComponent->Modulators.IsValidIndex(IndexModulator) && OutputDMXComponent->Modulators[IndexModulator] && OutputDMXComponent->Modulators[IndexModulator]->GetClass() == ModulatorClass;
61             Если (bMultiEditableModulator)
63               Вызывает ModulatorsToEdit.Add(OutputDMXComponent->Modulators[IndexModulator])
65             Иначе
68               Вызывает ModulatorsToEdit.Reset()
73       Иначе
73         Если (UDMXModulator* ModulatorOfFirstGroupItem = FirstOutputDMXComponent->Modulators[IndexModulator])
75           Вызывает ModulatorsToEdit.Add(ModulatorOfFirstGroupItem)
79       Если (ModulatorsToEdit.Num() > 0)
81         Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
83         Объявляет — FDetailsViewArgs DetailsViewArgs;
84         Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
85         Записывает в DetailsViewArgs.bLockable значение true
86         Записывает в DetailsViewArgs.bAllowSearch значение false
87         Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
88         Записывает в DetailsViewArgs.bHideSelectionTip значение false
89         Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
91         Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
92         Вызывает DetailsView->SetObjects(ModulatorsToEdit)
94         Операция — ModualtorsCategory.AddCustomRow(FText::GetEmpty()) .WholeRowContent() [ DetailsView ]
100       Иначе
102         Операция — ModualtorsCategory.AddCustomRow(FText::GetEmpty()) .WholeRowContent() [ SNew(STextBlock) .Text(LOCTEXT("ModulatorMultipleValues", "Multiple Values")) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
110         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-871411"></a>

## FDMXPixelMappingDetailCustomization_OutputDMX::ForceRefresh

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_OutputDMX.cpp, строка 117 · function

```
void FDMXPixelMappingDetailCustomization_OutputDMX::ForceRefresh()
```

Передаёт управление PropertyUtilities->ForceRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 117–121

```
120 Вызывает PropertyUtilities->ForceRefresh()
```

<a id="sym-871412"></a>

## FDMXPixelMappingDetailCustomization_OutputDMX::MakeInstance

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_OutputDMX.h, строка 16 · function

```
TSharedRef<IDetailCustomization> FDMXPixelMappingDetailCustomization_OutputDMX::MakeInstance(const TWeakPtr<FDMXPixelMappingToolkit> InToolkitWeakPtr)
```

AST · строки 16–19

```
18 Возвращает MakeShared<FDMXPixelMappingDetailCustomization_OutputDMX>(InToolkitWeakPtr)
```

<a id="sym-871413"></a>

## FDMXPixelMappingDetailCustomization_OutputDMX::FDMXPixelMappingDetailCustomization_OutputDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_OutputDMX.h, строка 22 · function

```
FDMXPixelMappingDetailCustomization_OutputDMX::FDMXPixelMappingDetailCustomization_OutputDMX(const TWeakPtr<FDMXPixelMappingToolkit> InToolkitWeakPtr)
```

AST · строки 22–24

```
23 Инициализирует — : ToolkitWeakPtr(InToolkitWeakPtr)
24 Пустое тело функции.
```

<a id="sym-871414"></a>

## FDMXPixelMappingDetailCustomization_OutputDMX::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_OutputDMX.h, строка 27 · prototype

```
void FDMXPixelMappingDetailCustomization_OutputDMX::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0872.md#sym-871409)

Комментарий исходника

```
~ IDetailCustomization interface begin
```

<a id="sym-871415"></a>

## FDMXPixelMappingDetailCustomization_OutputDMX::CreateModulatorDetails

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_OutputDMX.h, строка 32 · prototype

```
void FDMXPixelMappingDetailCustomization_OutputDMX::CreateModulatorDetails(IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0872.md#sym-871410)

Комментарий исходника

```
Creates Details for the Output Modulators
```

<a id="sym-871416"></a>

## FDMXPixelMappingDetailCustomization_OutputDMX::ForceRefresh

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_OutputDMX.h, строка 35 · prototype

```
void FDMXPixelMappingDetailCustomization_OutputDMX::ForceRefresh()
```

[Разбор связанной реализации](symbols-0872.md#sym-871411)

Комментарий исходника

```
Forces the details to refresh
```

<a id="sym-871417"></a>

## FDMXPixelMappingDetailCustomization_Renderer::FDMXPixelMappingDetailCustomization_Renderer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Renderer.cpp, строка 20 · function

```
FDMXPixelMappingDetailCustomization_Renderer::FDMXPixelMappingDetailCustomization_Renderer(const TWeakPtr<FDMXPixelMappingToolkit> InWeakToolkit)
```

AST · строки 20–22

```
21 Инициализирует — : WeakToolkit(InWeakToolkit)
22 Пустое тело функции.
```

<a id="sym-871418"></a>

## FDMXPixelMappingDetailCustomization_Renderer::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Renderer.cpp, строка 24 · function

```
void FDMXPixelMappingDetailCustomization_Renderer::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 24–93

```
26 Записывает в PropertyUtilities значение DetailLayout.GetPropertyUtilities()
28 Записывает в InputTextureHandle значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UDMXPixelMappingRendererComponent, InputTexture))
29 Записывает в InputMaterialHandle значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UDMXPixelMappingRendererComponent, InputMaterial))
30 Записывает в InputWidgetHandle значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UDMXPixelMappingRendererComponent, InputWidget))
31 Записывает в RendererTypeHandle значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UDMXPixelMappingRendererComponent, RendererType))
35 Объявляет — const TSharedRef<IPropertyHandle> PositionXHandle = DetailLayout.GetProperty(UDMXPixelMappingOutputComponent::GetPositionXPropertyName(), UDMXPixelMappingOutputComponent::StaticClass());
36 Вызывает DetailLayout.HideProperty(PositionXHandle)
37 Объявляет — const TSharedRef<IPropertyHandle> PositionYHandle = DetailLayout.GetProperty(UDMXPixelMappingOutputComponent::GetPositionXPropertyName(), UDMXPixelMappingOutputComponent::StaticClass());
38 Вызывает DetailLayout.HideProperty(PositionYHandle)
40 Объявляет — const TSharedRef<IPropertyHandle> SizeXHandle = DetailLayout.GetProperty(UDMXPixelMappingOutputComponent::GetSizeXPropertyName(), UDMXPixelMappingOutputComponent::StaticClass());
41 Вызывает DetailLayout.HideProperty(SizeXHandle)
42 Объявляет — const TSharedRef<IPropertyHandle> SizeYHandle = DetailLayout.GetProperty(UDMXPixelMappingOutputComponent::GetSizeYPropertyName(), UDMXPixelMappingOutputComponent::StaticClass());
43 Вызывает DetailLayout.HideProperty(SizeYHandle)
45 Объявляет — const TSharedRef<IPropertyHandle> RotationHandle = DetailLayout.GetProperty(UDMXPixelMappingOutputComponent::GetRotationPropertyName(), UDMXPixelMappingOutputComponent::StaticClass());
46 Вызывает DetailLayout.HideProperty(RotationHandle)
48 Объявляет — const TSharedRef<IPropertyHandle> IsLockInDesignerHandle = DetailLayout.GetProperty(UDMXPixelMappingOutputComponent::GetLockInDesignerPropertyName(), UDMXPixelMappingOutputComponent::StaticClass());
49 Вызывает DetailLayout.HideProperty(IsLockInDesignerHandle)
51 Объявляет — const TSharedRef<IPropertyHandle> IsVisibleInDesignerHandle = DetailLayout.GetProperty(UDMXPixelMappingOutputComponent::GetVisibleInDesignerPropertyName(), UDMXPixelMappingOutputComponent::StaticClass());
52 Вызывает DetailLayout.HideProperty(IsVisibleInDesignerHandle)
55 Объявляет — IDetailCategoryBuilder& RenderSettingsCategory = DetailLayout.EditCategory("Render Settings", FText::GetEmpty(), ECategoryPriority::Important);
56 Вызывает RenderSettingsCategory.AddProperty(RendererTypeHandle)
59 Объявляет — TArray<TWeakObjectPtr<UObject>> CustomizedObjects;
60 Вызывает DetailLayout.GetObjectsBeingCustomized(CustomizedObjects)
63 Вызывает CustomizedObjects.Remove(nullptr)
64 Если (CustomizedObjects.Num() == 1)
66   Записывает в WeakRendererComponent значение Cast<UDMXPixelMappingRendererComponent>(CustomizedObjects[0])
69   Вызывает AddInputTextureWarning(RenderSettingsCategory)
72   Вызывает AddMaterialDomainWarning(RenderSettingsCategory)
75   Вызывает RenderSettingsCategory.AddProperty(InputTextureHandle) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([this] { return GetRendererType() == EDMXPixelMappingRendererType::Texture ? EVisibility::Visible : EVisibility::Hidden; })))
81   Вызывает RenderSettingsCategory.AddProperty(InputMaterialHandle) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([this] { return GetRendererType() == EDMXPixelMappingRendererType::Material ? EVisibility::Visible : EVisibility::Hidden; })))
87   Вызывает RenderSettingsCategory.AddProperty(InputWidgetHandle) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([this] { return GetRendererType() == EDMXPixelMappingRendererType::UMG ? EVisibility::Visible : EVisibility::Hidden; })))
```

<a id="sym-871419"></a>

## FDMXPixelMappingDetailCustomization_Renderer::CustomizeDetails::__anon804c5f6d0102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Renderer.cpp, строка 77 · function

```
FDMXPixelMappingDetailCustomization_Renderer::CustomizeDetails::__anon804c5f6d0102
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [this]
78 Возвращает GetRendererType() == EDMXPixelMappingRendererType::Texture ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-871420"></a>

## FDMXPixelMappingDetailCustomization_Renderer::CustomizeDetails::__anon804c5f6d0202

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Renderer.cpp, строка 83 · function

```
FDMXPixelMappingDetailCustomization_Renderer::CustomizeDetails::__anon804c5f6d0202
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — [this]
84 Возвращает GetRendererType() == EDMXPixelMappingRendererType::Material ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-871421"></a>

## FDMXPixelMappingDetailCustomization_Renderer::CustomizeDetails::__anon804c5f6d0302

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Renderer.cpp, строка 89 · function

```
FDMXPixelMappingDetailCustomization_Renderer::CustomizeDetails::__anon804c5f6d0302
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — [this]
90 Возвращает GetRendererType() == EDMXPixelMappingRendererType::UMG ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-871422"></a>

## FDMXPixelMappingDetailCustomization_Renderer::AddInputTextureWarning

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Renderer.cpp, строка 95 · function

```
void FDMXPixelMappingDetailCustomization_Renderer::AddInputTextureWarning(IDetailCategoryBuilder & InCategory)
```

AST · строки 95–107

```
97 Объявляет — const FSlateBrush* WarningIcon = FAppStyle::GetBrush("SettingsEditor.WarningIcon");
99 Операция — InCategory.AddCustomRow(FText::GetEmpty()) .Visibility(TAttribute<EVisibility>(this, &FDMXPixelMappingDetailCustomization_Renderer::GetInputTextureWarningVisibility)) .WholeRowContent() [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(this, &FDMXPixelMappingDetailCustomization_Renderer::GetInputTextureWarningText) ]
```

<a id="sym-871423"></a>

## FDMXPixelMappingDetailCustomization_Renderer::AddMaterialDomainWarning

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Renderer.cpp, строка 109 · function

```
void FDMXPixelMappingDetailCustomization_Renderer::AddMaterialDomainWarning(IDetailCategoryBuilder & InCategory)
```

AST · строки 109–119

```
111 Операция — InCategory.AddCustomRow(FText::GetEmpty()) .Visibility(TAttribute<EVisibility>(this, &FDMXPixelMappingDetailCustomization_Renderer::GetMaterialDomainWarningVisibility)) .WholeRowContent() [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(LOCTEXT("WarningNonUIMaterial", "Selected Material is not UI Material.\nChange Material Domain to User Interface.\nOr select another Material.")) ]
```

<a id="sym-871424"></a>

## FDMXPixelMappingDetailCustomization_Renderer::GetInputTextureWarningVisibility

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Renderer.cpp, строка 122 · function

```
EVisibility FDMXPixelMappingDetailCustomization_Renderer::GetInputTextureWarningVisibility() const
```

AST · строки 122–148

```
124 Объявляет — UDMXPixelMappingRendererComponent* RendererComponent = WeakRendererComponent.Get();
125 Если (!RendererComponent)
127   Возвращает EVisibility::Collapsed
130 Объявляет — const EDMXPixelMappingRendererType RendererType = GetRendererType();
131 Если (RendererType == EDMXPixelMappingRendererType::Texture)
133   Возвращает RendererComponent->InputTexture ? EVisibility::Collapsed : EVisibility::Visible
135 Иначе
135   Если (RendererType == EDMXPixelMappingRendererType::Material)
137     Возвращает RendererComponent->InputMaterial ? EVisibility::Collapsed : EVisibility::Visible
139   Иначе
139     Если (RendererType == EDMXPixelMappingRendererType::UMG)
141       Возвращает RendererComponent->InputWidget ? EVisibility::Collapsed : EVisibility::Visible
143     Иначе
145       Вызывает ensureMsgf(0, TEXT("Renderer type not implemented in FDMXPixelMappingDetailCustomization_Renderer"))
146       Возвращает EVisibility::Collapsed
```

<a id="sym-871425"></a>

## FDMXPixelMappingDetailCustomization_Renderer::GetInputTextureWarningText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Renderer.cpp, строка 150 · function

```
FText FDMXPixelMappingDetailCustomization_Renderer::GetInputTextureWarningText() const
```

AST · строки 150–170

```
152 Объявляет — const EDMXPixelMappingRendererType RendererType = GetRendererType();
153 Если (RendererType == EDMXPixelMappingRendererType::Texture)
155   Возвращает LOCTEXT("WarningCategoryDisplayName.TextureNotSet", "Texture is not set.")
157 Иначе
157   Если (RendererType == EDMXPixelMappingRendererType::Material)
159     Возвращает LOCTEXT("WarningCategoryDisplayName.MaterialNotSet", "Material is not set.")
161   Иначе
161     Если (RendererType == EDMXPixelMappingRendererType::UMG)
163       Возвращает LOCTEXT("WarningCategoryDisplayName.UMGNotSet", "UMG is not set.")
165     Иначе
167       Вызывает ensureMsgf(0, TEXT("Renderer type not implemented in FDMXPixelMappingDetailCustomization_Renderer"))
168       Возвращает FText::GetEmpty()
```

<a id="sym-871426"></a>

## FDMXPixelMappingDetailCustomization_Renderer::GetMaterialDomainWarningVisibility

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Renderer.cpp, строка 172 · function

```
EVisibility FDMXPixelMappingDetailCustomization_Renderer::GetMaterialDomainWarningVisibility() const
```

AST · строки 172–187

```
174 Объявляет — UDMXPixelMappingRendererComponent* RendererComponent = WeakRendererComponent.Get();
175 Если (!RendererComponent || RendererComponent->RendererType != EDMXPixelMappingRendererType::Material)
177   Возвращает EVisibility::Collapsed
180 Объявляет — UMaterial* Material = RendererComponent->InputMaterial ? RendererComponent->InputMaterial->GetMaterial() : nullptr;
181 Если (Material && !Material->IsUIMaterial())
183   Возвращает EVisibility::Visible
186 Возвращает EVisibility::Collapsed
```

<a id="sym-871427"></a>

## FDMXPixelMappingDetailCustomization_Renderer::GetRendererType

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Renderer.cpp, строка 189 · function

```
EDMXPixelMappingRendererType FDMXPixelMappingDetailCustomization_Renderer::GetRendererType() const
```

AST · строки 189–197

```
191 Объявляет — TArray<void*> RawDataArray;
192 Вызывает RendererTypeHandle->AccessRawData(RawDataArray)
194 Возвращает RawDataArray.IsEmpty() ? EDMXPixelMappingRendererType::Texture : *static_cast<EDMXPixelMappingRendererType*>(RawDataArray[0])
```

<a id="sym-871428"></a>

## FDMXPixelMappingDetailCustomization_Renderer::FDMXPixelMappingDetailCustomization_Renderer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Renderer.h, строка 22 · prototype

```
FDMXPixelMappingDetailCustomization_Renderer::FDMXPixelMappingDetailCustomization_Renderer(const TWeakPtr<FDMXPixelMappingToolkit> InWeakToolkit)
```

[Разбор связанной реализации](symbols-0872.md#sym-871417)

<a id="sym-871429"></a>

## FDMXPixelMappingDetailCustomization_Renderer::MakeInstance

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Renderer.h, строка 24 · function

```
TSharedRef<IDetailCustomization> FDMXPixelMappingDetailCustomization_Renderer::MakeInstance(const TWeakPtr<FDMXPixelMappingToolkit> InWeakToolkit)
```

AST · строки 24–27

```
26 Возвращает MakeShared<FDMXPixelMappingDetailCustomization_Renderer>(InWeakToolkit)
```

<a id="sym-871430"></a>

## FDMXPixelMappingDetailCustomization_Renderer::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Renderer.h, строка 30 · prototype

```
void FDMXPixelMappingDetailCustomization_Renderer::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0872.md#sym-871418)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-871431"></a>

## FDMXPixelMappingDetailCustomization_Renderer::AddInputTextureWarning

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Renderer.h, строка 34 · prototype

```
void FDMXPixelMappingDetailCustomization_Renderer::AddInputTextureWarning(IDetailCategoryBuilder & InCategory)
```

[Разбор связанной реализации](symbols-0872.md#sym-871422)

Комментарий исходника

```
Adds a warning if the input texture is not set
```

<a id="sym-871432"></a>

## FDMXPixelMappingDetailCustomization_Renderer::AddMaterialDomainWarning

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Renderer.h, строка 37 · prototype

```
void FDMXPixelMappingDetailCustomization_Renderer::AddMaterialDomainWarning(IDetailCategoryBuilder & InCategory)
```

[Разбор связанной реализации](symbols-0872.md#sym-871423)

Комментарий исходника

```
Add warning for material with domain != MD_UI
```

<a id="sym-871433"></a>

## FDMXPixelMappingDetailCustomization_Renderer::GetInputTextureWarningText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Renderer.h, строка 40 · prototype

```
FText FDMXPixelMappingDetailCustomization_Renderer::GetInputTextureWarningText() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871425)

Комментарий исходника

```
Returns the text displayed if the input texture is not set
```

<a id="sym-871434"></a>

## FDMXPixelMappingDetailCustomization_Renderer::GetInputTextureWarningVisibility

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Renderer.h, строка 43 · prototype

```
EVisibility FDMXPixelMappingDetailCustomization_Renderer::GetInputTextureWarningVisibility() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871424)

Комментарий исходника

```
Returns the visiblity of the input texture warning text
```

<a id="sym-871435"></a>

## FDMXPixelMappingDetailCustomization_Renderer::GetMaterialDomainWarningVisibility

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Renderer.h, строка 46 · prototype

```
EVisibility FDMXPixelMappingDetailCustomization_Renderer::GetMaterialDomainWarningVisibility() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871426)

Комментарий исходника

```
Returns the visibility of the input material domain
```

<a id="sym-871436"></a>

## FDMXPixelMappingDetailCustomization_Renderer::GetRendererType

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingDetailCustomization_Renderer.h, строка 49 · prototype

```
EDMXPixelMappingRendererType FDMXPixelMappingDetailCustomization_Renderer::GetRendererType() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871427)

Комментарий исходника

```
Returns the current renderer type
```

<a id="sym-871437"></a>

## FDMXPixelMappingHorizontalAlignmentCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingHorizontalAlignmentCustomization.cpp, строка 11 · function

```
TSharedRef<class IPropertyTypeCustomization> FDMXPixelMappingHorizontalAlignmentCustomization::MakeInstance()
```

AST · строки 11–14

```
13 Возвращает MakeShared<FDMXPixelMappingHorizontalAlignmentCustomization>()
```

<a id="sym-871438"></a>

## FDMXPixelMappingHorizontalAlignmentCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingHorizontalAlignmentCustomization.cpp, строка 16 · function

```
void FDMXPixelMappingHorizontalAlignmentCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 16–42

```
18 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(0) [ SNew(SSegmentedControl<EHorizontalAlignment>) .Value(this, &FDMXPixelMappingHorizontalAlignmentCustomization::GetAlignment, PropertyHandle) .OnValueChanged(this, &FDMXPixelMappingHorizontalAlignmentCustomization::OnAlignmentChanged, PropertyHandle) +SSegmentedControl<EHorizontalAlignment>::Slot(EHorizontalAlignment::HAlign_Left) .Icon(FAppStyle::GetBrush("HorizontalAlignment_Left")) .ToolTip(LOCTEXT("HAlignLeft", "Left Align Horizontally")) + SSegmentedControl<EHorizontalAlignment>::Slot(EHorizontalAlignment::HAlign_Center) .Icon(FAppStyle::GetBrush("HorizontalAlignment_Center")) .ToolTip(LOCTEXT("HAlignCenter", "Center Align Horizontally")) + SSegmentedControl<EHorizontalAlignment>::Slot(EHorizontalAlignment::HAlign_Right) .Icon(FAppStyle::GetBrush("HorizontalAlignment_Right")) .ToolTip(LOCTEXT("HAlignRight", "Right Align Horizontally")) + SSegmentedControl<EHorizontalAlignment>::Slot(EHorizontalAlignment::HAlign_Fill) .Icon(FAppStyle::GetBrush("HorizontalAlignment_Fill")) .ToolTip(LOCTEXT("HAlignFill", "Fill Horizontally")) ]
```

<a id="sym-871439"></a>

## FDMXPixelMappingHorizontalAlignmentCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingHorizontalAlignmentCustomization.cpp, строка 44 · function

```
void FDMXPixelMappingHorizontalAlignmentCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-871440"></a>

## FDMXPixelMappingHorizontalAlignmentCustomization::GetAlignment

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingHorizontalAlignmentCustomization.cpp, строка 48 · function

```
EHorizontalAlignment FDMXPixelMappingHorizontalAlignmentCustomization::GetAlignment(TSharedRef<IPropertyHandle> PropertyHandle) const
```

AST · строки 48–57

```
50 Объявляет — uint8 Value;
51 Если (PropertyHandle->GetValue(Value) == FPropertyAccess::Result::Success)
53   Возвращает (EHorizontalAlignment)Value
56 Возвращает HAlign_Fill
```

<a id="sym-871441"></a>

## FDMXPixelMappingHorizontalAlignmentCustomization::OnAlignmentChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingHorizontalAlignmentCustomization.cpp, строка 59 · function

```
void FDMXPixelMappingHorizontalAlignmentCustomization::OnAlignmentChanged(EHorizontalAlignment NewAlignment,TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 59–62

```
61 Вызывает PropertyHandle->SetValue((uint8)NewAlignment)
```

<a id="sym-871442"></a>

## FDMXPixelMappingHorizontalAlignmentCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingHorizontalAlignmentCustomization.h, строка 15 · prototype

```
TSharedRef<class IPropertyTypeCustomization> FDMXPixelMappingHorizontalAlignmentCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0872.md#sym-871437)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-871443"></a>

## FDMXPixelMappingHorizontalAlignmentCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingHorizontalAlignmentCustomization.h, строка 18 · prototype

```
void FDMXPixelMappingHorizontalAlignmentCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0872.md#sym-871438)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization interface
```

<a id="sym-871444"></a>

## FDMXPixelMappingHorizontalAlignmentCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingHorizontalAlignmentCustomization.h, строка 19 · prototype

```
void FDMXPixelMappingHorizontalAlignmentCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0872.md#sym-871439)

<a id="sym-871445"></a>

## FDMXPixelMappingHorizontalAlignmentCustomization::GetAlignment

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingHorizontalAlignmentCustomization.h, строка 24 · prototype

```
EHorizontalAlignment FDMXPixelMappingHorizontalAlignmentCustomization::GetAlignment(TSharedRef<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-0872.md#sym-871440)

Комментарий исходника

```
Returns the Aligment
```

<a id="sym-871446"></a>

## FDMXPixelMappingHorizontalAlignmentCustomization::OnAlignmentChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingHorizontalAlignmentCustomization.h, строка 27 · prototype

```
void FDMXPixelMappingHorizontalAlignmentCustomization::OnAlignmentChanged(EHorizontalAlignment NewAlignment,TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0872.md#sym-871441)

Комментарий исходника

```
Called when the Alignment changed
```

<a id="sym-871447"></a>

## FDMXPixelMappingLayoutViewModelDetails::MakeInstance

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingLayoutViewModelDetails.cpp, строка 20 · function

```
TSharedRef<IDetailCustomization> FDMXPixelMappingLayoutViewModelDetails::MakeInstance(const TWeakPtr<FDMXPixelMappingToolkit> InToolkitWeakPtr)
```

AST · строки 20–23

```
22 Возвращает MakeShared<FDMXPixelMappingLayoutViewModelDetails>(InToolkitWeakPtr)
```

<a id="sym-871448"></a>

## FDMXPixelMappingLayoutViewModelDetails::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingLayoutViewModelDetails.cpp, строка 25 · function

```
void FDMXPixelMappingLayoutViewModelDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 25–130

```
27 Записывает в PropertyUtilities значение DetailLayout.GetPropertyUtilities()
29 Объявляет — const TSharedPtr<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin();
30 Объявляет — UDMXPixelMappingLayoutViewModel* ViewModel = GetLayoutViewModel();
31 Если (!Toolkit.IsValid() || !ViewModel)
33   Завершает вызов без значения
36 Объявляет — const TSharedPtr<IPropertyHandle> LayoutScriptClassHandle = DetailLayout.GetProperty(UDMXPixelMappingLayoutViewModel::GetLayoutScriptClassPropertyName());
37 Объявляет — IDetailCategoryBuilder& LayoutScriptCategory = DetailLayout.EditCategory(LayoutScriptClassHandle->GetDefaultCategoryName());
40 Объявляет — const FText ApplyInstantlyTooltip = LOCTEXT("ApplyLayoutScriptWhenLoadedTooltip", "When checked, applies the Layout Script instantly when a new script is selected.");
41 Операция — LayoutScriptCategory.AddCustomRow(FText::GetEmpty()) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("ApplyLayoutScriptWhenLoadedLabel", "Apply New Scripts Instantly")) .ToolTipText(ApplyInstantlyTooltip) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) ] .ValueContent() [ SNew(SCheckBox) .ToolTipText(ApplyInstantlyTooltip) .IsChecked_Lambda([]() { return GetDefault<UDMXPixelMappingEditorSettings>()->DesignerSettings.bApplyLayoutScriptWhenLoaded ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([](ECheckBoxState NewCheckboxState) { UDMXPixelMappingEditorSettings* EditorSettings = GetMutableDefault<UDMXPixelMappingEditorSettings>(); EditorSettings->DesignerSettings.bApplyLayoutScriptWhenLoaded = NewCheckboxState == ECheckBoxState::Checked; EditorSettings->SaveConfig(); }) ]
68 Записывает в AutoApplyHandle значение DetailLayout.GetProperty(UDMXPixelMappingLayoutViewModel::GetAutoApplyPropertyName())
69 Вызывает LayoutScriptCategory.AddProperty(AutoApplyHandle) .Visibility(TAttribute<EVisibility>::CreateSP(this, &FDMXPixelMappingLayoutViewModelDetails::GetAutoApplyPropertyVisiblity))
73 Операция — LayoutScriptCategory.AddCustomRow(FText::GetEmpty()) .Visibility(TAttribute<EVisibility>::CreateSP(this, &FDMXPixelMappingLayoutViewModelDetails::GetApplyLayoutScriptButtonVisibility)) .WholeRowContent() .HAlign(HAlign_Left) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .ForegroundColor(FLinearColor::White) .ContentPadding(FMargin(5.f, 1.f)) .OnClicked(this, &FDMXPixelMappingLayoutViewModelDetails::OnApplyLayoutScriptClicked) .Content() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ApplyLayoutScriptLabel", "Apply Script")) ] ] ]
97 Операция — LayoutScriptCategory .AddCustomRow(FText::GetEmpty()) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("LayouotModeLabel", "Applied to")) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) ] .ValueContent() [ SAssignNew(InfoTextBlock, STextBlock) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) ]
110 Вызывает UpdateInfoText()
113 Объявляет — const TAttribute<EVisibility> LayoutScriptClassVisibilityAttribute = TAttribute<EVisibility>::CreateLambda([this]() { const UDMXPixelMappingLayoutViewModel* const Model = GetLayoutViewModel(); if (Model && Model->GetMode() != EDMXPixelMappingLayoutViewModelMode::LayoutNone) { return EVisibility::Visible; } return EVisibility::Collapsed; });
123 Вызывает LayoutScriptCategory .AddProperty(LayoutScriptClassHandle) .Visibility(LayoutScriptClassVisibilityAttribute)
128 Вызывает ViewModel->OnModelChanged.AddSP(this, &FDMXPixelMappingLayoutViewModelDetails::UpdateInfoText)
129 Вызывает Toolkit->GetOnSelectedComponentsChangedDelegate().AddSP(this, &FDMXPixelMappingLayoutViewModelDetails::UpdateInfoText)
```

<a id="sym-871449"></a>

## FDMXPixelMappingLayoutViewModelDetails::CustomizeDetails::__anona0fc40fb0102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingLayoutViewModelDetails.cpp, строка 54 · function

```
FDMXPixelMappingLayoutViewModelDetails::CustomizeDetails::__anona0fc40fb0102()
```

Лямбда AST · строки 54–58

```
53 Захват лямбды — []
55 Возвращает GetDefault<UDMXPixelMappingEditorSettings>()->DesignerSettings.bApplyLayoutScriptWhenLoaded ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-871450"></a>

## FDMXPixelMappingLayoutViewModelDetails::CustomizeDetails::__anona0fc40fb0202

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingLayoutViewModelDetails.cpp, строка 60 · function

```
FDMXPixelMappingLayoutViewModelDetails::CustomizeDetails::__anona0fc40fb0202(ECheckBoxState NewCheckboxState)
```

Лямбда AST · строки 60–64

```
59 Захват лямбды — []
61 Объявляет — UDMXPixelMappingEditorSettings* EditorSettings = GetMutableDefault<UDMXPixelMappingEditorSettings>();
62 Записывает в EditorSettings->DesignerSettings.bApplyLayoutScriptWhenLoaded значение NewCheckboxState == ECheckBoxState::Checked
63 Вызывает EditorSettings->SaveConfig()
```

<a id="sym-871451"></a>

## FDMXPixelMappingLayoutViewModelDetails::CustomizeDetails::__anona0fc40fb0302

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingLayoutViewModelDetails.cpp, строка 114 · function

```
FDMXPixelMappingLayoutViewModelDetails::CustomizeDetails::__anona0fc40fb0302()
```

Лямбда AST · строки 114–121

```
113 Захват лямбды — [this]
115 Объявляет — const UDMXPixelMappingLayoutViewModel* const Model = GetLayoutViewModel();
116 Если (Model && Model->GetMode() != EDMXPixelMappingLayoutViewModelMode::LayoutNone)
118   Возвращает EVisibility::Visible
120 Возвращает EVisibility::Collapsed
```

<a id="sym-871452"></a>

## FDMXPixelMappingLayoutViewModelDetails::GetAutoApplyPropertyVisiblity

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingLayoutViewModelDetails.cpp, строка 132 · function

```
EVisibility FDMXPixelMappingLayoutViewModelDetails::GetAutoApplyPropertyVisiblity() const
```

AST · строки 132–140

```
134 Если (UDMXPixelMappingLayoutViewModel* LayoutViewModel = GetLayoutViewModel())
136   Возвращает LayoutViewModel->CanApplyLayoutScript() ? EVisibility::Visible : EVisibility::Collapsed
139 Возвращает EVisibility::Collapsed
```

<a id="sym-871453"></a>

## FDMXPixelMappingLayoutViewModelDetails::GetApplyLayoutScriptButtonVisibility

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingLayoutViewModelDetails.cpp, строка 142 · function

```
EVisibility FDMXPixelMappingLayoutViewModelDetails::GetApplyLayoutScriptButtonVisibility() const
```

AST · строки 142–155

```
144 Объявляет — bool bAutoApply;
145 Если (AutoApplyHandle->GetValue(bAutoApply) == FPropertyAccess::Success && !bAutoApply)
148   Если (UDMXPixelMappingLayoutViewModel* LayoutViewModel = GetLayoutViewModel())
150     Возвращает LayoutViewModel->CanApplyLayoutScript() ? EVisibility::Visible : EVisibility::Collapsed
154 Возвращает EVisibility::Collapsed
```

<a id="sym-871454"></a>

## FDMXPixelMappingLayoutViewModelDetails::OnApplyLayoutScriptClicked

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingLayoutViewModelDetails.cpp, строка 157 · function

```
FReply FDMXPixelMappingLayoutViewModelDetails::OnApplyLayoutScriptClicked()
```

AST · строки 157–166

```
159 Если (UDMXPixelMappingLayoutViewModel* LayoutViewModel = GetLayoutViewModel())
161   Объявляет — const FScopedTransaction ApplyLayoutScriptTransaction(LOCTEXT("ApplyLayoutScriptTransaction", "Apply Layout Script"));
162   Вызывает LayoutViewModel->ForceApplyLayoutScript()
165 Возвращает FReply::Handled()
```

<a id="sym-871455"></a>

## FDMXPixelMappingLayoutViewModelDetails::UpdateInfoText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingLayoutViewModelDetails.cpp, строка 168 · function

```
void FDMXPixelMappingLayoutViewModelDetails::UpdateInfoText()
```

AST · строки 168–204

```
170 Если (UDMXPixelMappingLayoutViewModel* LayoutViewModel = GetLayoutViewModel())
172   Объявляет — UDMXPixelMappingOutputComponent* ParentComponent = LayoutViewModel->GetParentComponent();
174   Объявляет — const FText InfoText = [ParentComponent, this]() { const FText ParentComponentNameText = ParentComponent ? FText::FromString(ParentComponent->GetUserName()) : LOCTEXT("InvalidParentName", "Invalid Parent"); const FText ChildrenOfText = LOCTEXT("LayoutChildrenOfText", "Children of {0}"); const UDMXPixelMappingLayoutViewModel* const Model = GetLayoutViewModel(); if (!ParentComponent || !Model || Model->GetMode() == EDMXPixelMappingLayoutViewModelMode::LayoutNone) { return LOCTEXT("NoLayoutCanBeAppliedInfo", "Not applicable to the current selection"); } else if (Model->GetMode() == EDMXPixelMappingLayoutViewModelMode::LayoutRendererComponentChildren) { return FText::Format(ChildrenOfText, ParentComponentNameText); } else if (Model->GetMode() == EDMXPixelMappingLayoutViewModelMode::LayoutFixtureGroupComponentChildren) { return FText::Format(ChildrenOfText, ParentComponentNameText); } else if (Model->GetMode() == EDMXPixelMappingLayoutViewModelMode::LayoutMatrixComponentChildren) { return FText::Format(ChildrenOfText, ParentComponentNameText); } return FText::GetEmpty(); }();
202   Вызывает InfoTextBlock->SetText(InfoText)
```

<a id="sym-871456"></a>

## FDMXPixelMappingLayoutViewModelDetails::UpdateInfoText::__anona0fc40fb0402

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingLayoutViewModelDetails.cpp, строка 175 · function

```
FDMXPixelMappingLayoutViewModelDetails::UpdateInfoText::__anona0fc40fb0402()
```

Лямбда AST · строки 175–200

```
174 Захват лямбды — [ParentComponent, this]
176 Объявляет — const FText ParentComponentNameText = ParentComponent ? FText::FromString(ParentComponent->GetUserName()) : LOCTEXT("InvalidParentName", "Invalid Parent");
180 Объявляет — const FText ChildrenOfText = LOCTEXT("LayoutChildrenOfText", "Children of {0}");
182 Объявляет — const UDMXPixelMappingLayoutViewModel* const Model = GetLayoutViewModel();
183 Если (!ParentComponent || !Model || Model->GetMode() == EDMXPixelMappingLayoutViewModelMode::LayoutNone)
185   Возвращает LOCTEXT("NoLayoutCanBeAppliedInfo", "Not applicable to the current selection")
187 Иначе
187   Если (Model->GetMode() == EDMXPixelMappingLayoutViewModelMode::LayoutRendererComponentChildren)
189     Возвращает FText::Format(ChildrenOfText, ParentComponentNameText)
191   Иначе
191     Если (Model->GetMode() == EDMXPixelMappingLayoutViewModelMode::LayoutFixtureGroupComponentChildren)
193       Возвращает FText::Format(ChildrenOfText, ParentComponentNameText)
195     Иначе
195       Если (Model->GetMode() == EDMXPixelMappingLayoutViewModelMode::LayoutMatrixComponentChildren)
197         Возвращает FText::Format(ChildrenOfText, ParentComponentNameText)
199 Возвращает FText::GetEmpty()
```

<a id="sym-871457"></a>

## FDMXPixelMappingLayoutViewModelDetails::GetLayoutViewModel

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingLayoutViewModelDetails.cpp, строка 206 · function

```
UDMXPixelMappingLayoutViewModel * FDMXPixelMappingLayoutViewModelDetails::GetLayoutViewModel() const
```

AST · строки 206–216

```
208 Объявляет — const TArray<TWeakObjectPtr<UObject>> SelectedObjects = PropertyUtilities->GetSelectedObjects();
210 Если (SelectedObjects.Num() == 1)
212   Возвращает Cast<UDMXPixelMappingLayoutViewModel>(SelectedObjects[0])
215 Возвращает nullptr
```

<a id="sym-871458"></a>

## FDMXPixelMappingLayoutViewModelDetails::MakeInstance

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingLayoutViewModelDetails.h, строка 22 · prototype

```
TSharedRef<IDetailCustomization> FDMXPixelMappingLayoutViewModelDetails::MakeInstance(const TWeakPtr<FDMXPixelMappingToolkit> InToolkitWeakPtr)
```

[Разбор связанной реализации](symbols-0872.md#sym-871447)

Комментарий исходника

```
Creates an instance of this customization
```

<a id="sym-871459"></a>

## FDMXPixelMappingLayoutViewModelDetails::FDMXPixelMappingLayoutViewModelDetails

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingLayoutViewModelDetails.h, строка 25 · function

```
FDMXPixelMappingLayoutViewModelDetails::FDMXPixelMappingLayoutViewModelDetails(const TWeakPtr<FDMXPixelMappingToolkit> InToolkitWeakPtr)
```

AST · строки 25–27

```
26 Инициализирует — : WeakToolkit(InToolkitWeakPtr)
27 Пустое тело функции.
```

<a id="sym-871460"></a>

## FDMXPixelMappingLayoutViewModelDetails::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingLayoutViewModelDetails.h, строка 30 · prototype

```
void FDMXPixelMappingLayoutViewModelDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0872.md#sym-871448)

Комментарий исходника

```
~ Begin IDetailCustomization interface
```

<a id="sym-871461"></a>

## FDMXPixelMappingLayoutViewModelDetails::GetAutoApplyPropertyVisiblity

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingLayoutViewModelDetails.h, строка 35 · prototype

```
EVisibility FDMXPixelMappingLayoutViewModelDetails::GetAutoApplyPropertyVisiblity() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871452)

Комментарий исходника

```
Returns the visibility for the bAutoApply property
```

<a id="sym-871462"></a>

## FDMXPixelMappingLayoutViewModelDetails::GetApplyLayoutScriptButtonVisibility

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingLayoutViewModelDetails.h, строка 38 · prototype

```
EVisibility FDMXPixelMappingLayoutViewModelDetails::GetApplyLayoutScriptButtonVisibility() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871453)

Комментарий исходника

```
Returns the visibility for the 'Apply Layout Script' button
```

<a id="sym-871463"></a>

## FDMXPixelMappingLayoutViewModelDetails::OnApplyLayoutScriptClicked

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingLayoutViewModelDetails.h, строка 41 · prototype

```
FReply FDMXPixelMappingLayoutViewModelDetails::OnApplyLayoutScriptClicked()
```

[Разбор связанной реализации](symbols-0872.md#sym-871454)

Комментарий исходника

```
Called when the apply layout script button was clicked
```

<a id="sym-871464"></a>

## FDMXPixelMappingLayoutViewModelDetails::UpdateInfoText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingLayoutViewModelDetails.h, строка 44 · prototype

```
void FDMXPixelMappingLayoutViewModelDetails::UpdateInfoText()
```

[Разбор связанной реализации](symbols-0872.md#sym-871455)

Комментарий исходника

```
Updates the info text
```

<a id="sym-871465"></a>

## FDMXPixelMappingLayoutViewModelDetails::GetLayoutViewModel

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingLayoutViewModelDetails.h, строка 47 · prototype

```
UDMXPixelMappingLayoutViewModel * FDMXPixelMappingLayoutViewModelDetails::GetLayoutViewModel() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871457)

Комментарий исходника

```
Retuns the object that is being customized
```

<a id="sym-871466"></a>

## UE::DMXPixelMapping::Customizations::FDMXPixelMappingPreprocessRendererDetails::MakeInstance

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingPreprocessRendererDetails.cpp, строка 16 · function

```
TSharedRef<IDetailCustomization> UE::DMXPixelMapping::Customizations::FDMXPixelMappingPreprocessRendererDetails::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShared<FDMXPixelMappingPreprocessRendererDetails>()
```

<a id="sym-871467"></a>

## UE::DMXPixelMapping::Customizations::FDMXPixelMappingPreprocessRendererDetails::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingPreprocessRendererDetails.cpp, строка 21 · function

```
void UE::DMXPixelMapping::Customizations::FDMXPixelMappingPreprocessRendererDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 21–35

```
23 Записывает в PropertyUtilities значение DetailLayout.GetPropertyUtilities()
26 Записывает в FilterMaterialHandle значение DetailLayout.GetProperty(UDMXPixelMappingPreprocessRenderer::GetFilterMaterialMemberNameChecked())
27 Вызывает FilterMaterialHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDMXPixelMappingPreprocessRendererDetails::OnFilterMaterialChanged))
28 Вызывает FilterMaterialHandle->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDMXPixelMappingPreprocessRendererDetails::OnFilterMaterialChanged))
30 Если (!IsBlurDistanceMaterialParameterNameExisting())
32   Объявляет — const TSharedRef<IPropertyHandle> BlurDistanceHandle = DetailLayout.GetProperty(UDMXPixelMappingPreprocessRenderer::GetBlurDistanceMemberNameChecked());
33   Вызывает BlurDistanceHandle->MarkHiddenByCustomization()
```

<a id="sym-871468"></a>

## UE::DMXPixelMapping::Customizations::FDMXPixelMappingPreprocessRendererDetails::IsBlurDistanceMaterialParameterNameExisting

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingPreprocessRendererDetails.cpp, строка 37 · function

```
bool UE::DMXPixelMapping::Customizations::FDMXPixelMappingPreprocessRendererDetails::IsBlurDistanceMaterialParameterNameExisting() const
```

AST · строки 37–72

```
39 Объявляет — const TArray<TWeakObjectPtr<UObject>> EditedObjects = PropertyUtilities->GetSelectedObjects();
41 Перебор — for (TWeakObjectPtr<UObject> EditedObject : EditedObjects)
43   Объявляет — UDMXPixelMappingRendererComponent* RendererComponent = Cast<UDMXPixelMappingRendererComponent>(EditedObject);
44   Если (!RendererComponent)
46     Переходит к следующей итерации — continue;
49   Объявляет — UDMXPixelMappingPreprocessRenderer* PreprocessRenderer = RendererComponent->GetPreprocessRenderer();
50   Если (!ensureMsgf(PreprocessRenderer, TEXT("Missing default subobbject RenderInputTextureProxy in %s"), *RendererComponent->GetName()))
52     Переходит к следующей итерации — continue;
55   Объявляет — UObject* FilterMaterialObject = nullptr;
56   Если (FilterMaterialHandle->GetValue(FilterMaterialObject) != FPropertyAccess::Success)
58     Переходит к следующей итерации — continue;
61   Объявляет — UMaterialInterface* FilterMaterial = Cast<UMaterialInterface>(FilterMaterialObject);
62   Если (!FilterMaterial)
64     Переходит к следующей итерации — continue;
67   Объявляет — FMaterialParameterMetadata ParameterMetadata;
68   Возвращает FilterMaterial->GetParameterValue(EMaterialParameterType::Scalar, FMemoryImageMaterialParameterInfo(PreprocessRenderer->GetBlurDistanceParameterName()), ParameterMetadata)
71 Возвращает false
```

<a id="sym-871469"></a>

## UE::DMXPixelMapping::Customizations::FDMXPixelMappingPreprocessRendererDetails::OnFilterMaterialChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingPreprocessRendererDetails.cpp, строка 74 · function

```
void UE::DMXPixelMapping::Customizations::FDMXPixelMappingPreprocessRendererDetails::OnFilterMaterialChanged()
```

Передаёт управление PropertyUtilities->ForceRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает PropertyUtilities->ForceRefresh()
```

<a id="sym-871470"></a>

## UE::DMXPixelMapping::Customizations::FDMXPixelMappingPreprocessRendererDetails::MakeInstance

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingPreprocessRendererDetails.h, строка 17 · prototype

```
TSharedRef<IDetailCustomization> UE::DMXPixelMapping::Customizations::FDMXPixelMappingPreprocessRendererDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0872.md#sym-871466)

<a id="sym-871471"></a>

## UE::DMXPixelMapping::Customizations::FDMXPixelMappingPreprocessRendererDetails::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingPreprocessRendererDetails.h, строка 20 · prototype

```
void UE::DMXPixelMapping::Customizations::FDMXPixelMappingPreprocessRendererDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0872.md#sym-871467)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-871472"></a>

## UE::DMXPixelMapping::Customizations::FDMXPixelMappingPreprocessRendererDetails::OnFilterMaterialChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingPreprocessRendererDetails.h, строка 24 · prototype

```
void UE::DMXPixelMapping::Customizations::FDMXPixelMappingPreprocessRendererDetails::OnFilterMaterialChanged()
```

[Разбор связанной реализации](symbols-0872.md#sym-871469)

Комментарий исходника

```
Called when the filter material instance dynamic property changed
```

<a id="sym-871473"></a>

## UE::DMXPixelMapping::Customizations::FDMXPixelMappingPreprocessRendererDetails::IsBlurDistanceMaterialParameterNameExisting

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingPreprocessRendererDetails.h, строка 27 · prototype

```
bool UE::DMXPixelMapping::Customizations::FDMXPixelMappingPreprocessRendererDetails::IsBlurDistanceMaterialParameterNameExisting() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871468)

Комментарий исходника

```
Tests if the blur distance parameter name exists on the filter material
```

<a id="sym-871474"></a>

## FDMXPixelMappingVerticalAlignmentCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingVerticalAlignmentCustomization.cpp, строка 11 · function

```
TSharedRef<class IPropertyTypeCustomization> FDMXPixelMappingVerticalAlignmentCustomization::MakeInstance()
```

AST · строки 11–14

```
13 Возвращает MakeShared<FDMXPixelMappingVerticalAlignmentCustomization>()
```

<a id="sym-871475"></a>

## FDMXPixelMappingVerticalAlignmentCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingVerticalAlignmentCustomization.cpp, строка 16 · function

```
void FDMXPixelMappingVerticalAlignmentCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 16–45

```
18 Объявляет — const FMargin OuterPadding(2);
19 Объявляет — const FMargin ContentPadding(2);
21 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(0) [ SNew(SSegmentedControl<EVerticalAlignment>) .Value(this, &FDMXPixelMappingVerticalAlignmentCustomization::GetAlignment, PropertyHandle) .OnValueChanged(this, &FDMXPixelMappingVerticalAlignmentCustomization::OnAlignmentChanged, PropertyHandle) + SSegmentedControl<EVerticalAlignment>::Slot(EVerticalAlignment::VAlign_Top) .Icon(FAppStyle::GetBrush("VerticalAlignment_Top")) .ToolTip(LOCTEXT("VAlignTop", "Top Align Vertically")) + SSegmentedControl<EVerticalAlignment>::Slot(EVerticalAlignment::VAlign_Center) .Icon(FAppStyle::GetBrush("VerticalAlignment_Center")) .ToolTip(LOCTEXT("VAlignCenter", "Center Align Vertically")) + SSegmentedControl<EVerticalAlignment>::Slot(EVerticalAlignment::VAlign_Bottom) .Icon(FAppStyle::GetBrush("VerticalAlignment_Bottom")) .ToolTip(LOCTEXT("VAlignBottom", "Bottom Align Vertically")) + SSegmentedControl<EVerticalAlignment>::Slot(EVerticalAlignment::VAlign_Fill) .Icon(FAppStyle::GetBrush("VerticalAlignment_Fill")) .ToolTip(LOCTEXT("VAlignFill", "Fill Vertically")) ]
```

<a id="sym-871476"></a>

## FDMXPixelMappingVerticalAlignmentCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingVerticalAlignmentCustomization.cpp, строка 47 · function

```
void FDMXPixelMappingVerticalAlignmentCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-871477"></a>

## FDMXPixelMappingVerticalAlignmentCustomization::GetAlignment

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingVerticalAlignmentCustomization.cpp, строка 51 · function

```
EVerticalAlignment FDMXPixelMappingVerticalAlignmentCustomization::GetAlignment(TSharedRef<IPropertyHandle> PropertyHandle) const
```

AST · строки 51–60

```
53 Объявляет — uint8 Value;
54 Если (PropertyHandle->GetValue(Value) == FPropertyAccess::Result::Success)
56   Возвращает (EVerticalAlignment)Value
59 Возвращает VAlign_Fill
```

<a id="sym-871478"></a>

## FDMXPixelMappingVerticalAlignmentCustomization::OnAlignmentChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingVerticalAlignmentCustomization.cpp, строка 62 · function

```
void FDMXPixelMappingVerticalAlignmentCustomization::OnAlignmentChanged(EVerticalAlignment NewAlignment,TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 62–65

```
64 Вызывает PropertyHandle->SetValue((uint8)NewAlignment)
```

<a id="sym-871479"></a>

## FDMXPixelMappingVerticalAlignmentCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingVerticalAlignmentCustomization.h, строка 15 · prototype

```
TSharedRef<class IPropertyTypeCustomization> FDMXPixelMappingVerticalAlignmentCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0872.md#sym-871474)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-871480"></a>

## FDMXPixelMappingVerticalAlignmentCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingVerticalAlignmentCustomization.h, строка 18 · prototype

```
void FDMXPixelMappingVerticalAlignmentCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0872.md#sym-871475)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization interface
```

<a id="sym-871481"></a>

## FDMXPixelMappingVerticalAlignmentCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingVerticalAlignmentCustomization.h, строка 19 · prototype

```
void FDMXPixelMappingVerticalAlignmentCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0872.md#sym-871476)

<a id="sym-871482"></a>

## FDMXPixelMappingVerticalAlignmentCustomization::GetAlignment

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingVerticalAlignmentCustomization.h, строка 24 · prototype

```
EVerticalAlignment FDMXPixelMappingVerticalAlignmentCustomization::GetAlignment(TSharedRef<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-0872.md#sym-871477)

Комментарий исходника

```
Returns the Aligment
```

<a id="sym-871483"></a>

## FDMXPixelMappingVerticalAlignmentCustomization::OnAlignmentChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Customizations/DMXPixelMappingVerticalAlignmentCustomization.h, строка 27 · prototype

```
void FDMXPixelMappingVerticalAlignmentCustomization::OnAlignmentChanged(EVerticalAlignment NewAlignment,TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0872.md#sym-871478)

Комментарий исходника

```
Called when the Alignment changed
```

<a id="sym-871484"></a>

## FDMXPixelMappingComponentReference::FDMXPixelMappingComponentReference

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingComponentReference.h, строка 23 · prototype

```
FDMXPixelMappingComponentReference::FDMXPixelMappingComponentReference()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-871485"></a>

## FDMXPixelMappingComponentReference::FDMXPixelMappingComponentReference

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingComponentReference.h, строка 25 · function

```
FDMXPixelMappingComponentReference::FDMXPixelMappingComponentReference(TSharedPtr<FDMXPixelMappingToolkit> InToolkit,UDMXPixelMappingBaseComponent * InComponent)
```

AST · строки 25–28

```
26 Инициализирует — : ToolkitWeakPtr(InToolkit) , Component(InComponent)
28 Пустое тело функции.
```

<a id="sym-871486"></a>

## FDMXPixelMappingComponentReference::operator ==

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingComponentReference.h, строка 31 · function

```
bool FDMXPixelMappingComponentReference::operator ==(const FDMXPixelMappingComponentReference & Other) const
```

AST · строки 31–39

```
33 Если (IsValid() && Other.IsValid())
35   Возвращает GetComponent() == Other.GetComponent()
38 Возвращает false
```

<a id="sym-871487"></a>

## FDMXPixelMappingComponentReference::operator !=

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingComponentReference.h, строка 42 · function

```
bool FDMXPixelMappingComponentReference::operator !=(const FDMXPixelMappingComponentReference & Other) const
```

AST · строки 42–45

```
44 Возвращает !operator==(Other)
```

<a id="sym-871488"></a>

## FDMXPixelMappingComponentReference::IsValid

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingComponentReference.h, строка 47 · function

```
bool FDMXPixelMappingComponentReference::IsValid() const
```

AST · строки 47–47

```
47 Возвращает Component.Get() != nullptr
```

<a id="sym-871489"></a>

## FDMXPixelMappingComponentReference::GetComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingComponentReference.h, строка 50 · function

```
UDMXPixelMappingBaseComponent * FDMXPixelMappingComponentReference::GetComponent() const
```

Возвращает результат Component.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает Component.Get()
```

<a id="sym-871490"></a>

## GetTypeHash

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingComponentReference.h, строка 52 · function

```
uint32 GetTypeHash(const FDMXPixelMappingComponentReference & ComponentRef)
```

AST · строки 52–55

```
54 Возвращает GetTypeHash(ComponentRef.GetComponent())
```

<a id="sym-871491"></a>

## FDMXPixelMappingEditorCommands::FDMXPixelMappingEditorCommands

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingEditorCommands.cpp, строка 9 · function

```
FDMXPixelMappingEditorCommands::FDMXPixelMappingEditorCommands()
```

AST · строки 9–17

```
10 Инициализирует — : TCommands<FDMXPixelMappingEditorCommands> ( TEXT("DMXPixelMappingEditor"), NSLOCTEXT("Contexts", "DMXPixelMappingEditor", "DMX Pixel Mapping"), NAME_None, FAppStyle::GetAppStyleSetName() )
17 Пустое тело функции.
```

<a id="sym-871492"></a>

## FDMXPixelMappingEditorCommands::RegisterCommands

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingEditorCommands.cpp, строка 19 · function

```
void FDMXPixelMappingEditorCommands::RegisterCommands()
```

AST · строки 19–49

```
21 Вызывает UI_COMMAND(AddMapping, "Add Source", "Adds a new Source Texure, Material or User Widget to the Pixel Map asset.", EUserInterfaceActionType::Button, FInputChord())
22 Вызывает UI_COMMAND(PlayDMX, "Plays DMX", "Plays DMX", EUserInterfaceActionType::Button, FInputChord())
23 Вызывает UI_COMMAND(PauseDMX, "Pause DMX", "Pauses playing DMX", EUserInterfaceActionType::Button, FInputChord())
24 Вызывает UI_COMMAND(ResumeDMX, "Resume DMX", "Resumes playing DMX after being paused", EUserInterfaceActionType::Button, FInputChord())
25 Вызывает UI_COMMAND(StopDMX, "Stop DMX", "Stops playing DMX.", EUserInterfaceActionType::Button, FInputChord())
26 Вызывает UI_COMMAND(TogglePlayPauseDMX, "Toggle Play/Pause DMX", "Toggles between playing and pausing DMX", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::SpaceBar))
27 Вызывает UI_COMMAND(TogglePlayStopDMX, "Toggle Play/Stop DMX", "Toggles between playing and stopping DMX", EUserInterfaceActionType::Button, FInputChord(EKeys::SpaceBar))
29 Вызывает UI_COMMAND(EditorStopSendsZeroValues, "Stop Sends Zero Values", "When stop is clicked in the editor, zero values are sent to all patches in use", EUserInterfaceActionType::RadioButton, FInputChord())
30 Вызывает UI_COMMAND(EditorStopSendsDefaultValues, "Stop Sends Default Values", "When stop is clicked in the editor, default values are sent to all patches in use", EUserInterfaceActionType::RadioButton, FInputChord())
31 Вызывает UI_COMMAND(EditorStopKeepsLastValues, "Stop Keeps Last Values", "When stop is clicked in the editor, pixel mapping leaves the last sent values untouched", EUserInterfaceActionType::RadioButton, FInputChord())
33 Вызывает UI_COMMAND(EnableResizeMode, "Resize Mode", "Resizes components when transform handles are being dragged", EUserInterfaceActionType::RadioButton, FInputChord())
34 Вызывает UI_COMMAND(EnableRotateMode, "Rotate Mode", "Rotates components when transform handles are being dragged", EUserInterfaceActionType::RadioButton, FInputChord())
36 Вызывает UI_COMMAND(ToggleGridSnapping, "Toggle Grid Snapping", "Enables/disables grid snapping", EUserInterfaceActionType::Button, FInputChord())
38 Вызывает UI_COMMAND(SizeGroupToTexture, "Size Group to Texture", "Sizes the selected group to Texture.", EUserInterfaceActionType::Button, FInputChord())
39 Вызывает UI_COMMAND(FlipGroupHorizontally, "Flip Group Horizontally", "Flips children of selected group along its relative Y-Axis.", EUserInterfaceActionType::Button, FInputChord())
40 Вызывает UI_COMMAND(FlipGroupVertically, "Flip Group Verticaclly", "Flips children of selected group along its relative X-Axis.", EUserInterfaceActionType::Button, FInputChord())
42 Вызывает UI_COMMAND(ToggleScaleChildrenWithParent, "Scale Children with Parent", "Sets if children are scaled with their parent, when the parent is resized.", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Alt, EKeys::Q))
43 Вызывает UI_COMMAND(ToggleAlwaysSelectGroup, "Always select Group", "Sets if the parent is selected, if a child is clicked.", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Alt, EKeys::W))
44 Вызывает UI_COMMAND(ToggleShowMatrixCells, "Show Matrix Cells", "Sets if matrix cells are displayed. Can be turned off for better editor performance when pixel mapping large quantities of fixtures.", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Alt, EKeys::A))
45 Вызывает UI_COMMAND(ToggleShowComponentNames, "Show Component Names", "Sets if the name of components are displayed. Can be turned off for better editor performance when pixel mapping large quantities of fixtures.", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Alt, EKeys::S))
46 Вызывает UI_COMMAND(ToggleShowPatchInfo, "Show Patch Info", "Sets if information about the pach is displayed. Can be turned off for better editor performance when pixel mapping large quantities of fixtures.", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Alt, EKeys::D))
47 Вызывает UI_COMMAND(ToggleShowCellIDs, "Show Cell IDs", "Sets if the cell IDs of matrix cells are displayed. Can be turned off for better editor performance when pixel mapping large quantities of fixtures.", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Alt, EKeys::F))
48 Вызывает UI_COMMAND(ToggleShowPivot, "Show Pivot", "Sets if the pivot is displayed for selected components.", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-871493"></a>

## FDMXPixelMappingEditorCommands::FDMXPixelMappingEditorCommands

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingEditorCommands.h, строка 13 · prototype

```
FDMXPixelMappingEditorCommands::FDMXPixelMappingEditorCommands()
```

[Разбор связанной реализации](symbols-0872.md#sym-871491)

<a id="sym-871494"></a>

## FDMXPixelMappingEditorCommands::RegisterCommands

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingEditorCommands.h, строка 15 · prototype

```
void FDMXPixelMappingEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0872.md#sym-871492)

<a id="sym-871495"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingEditorLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDMXPixelMappingEditor,All,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-871496"></a>

## FDMXPixelMappingEditorModule::StartupModule

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingEditorModule.cpp, строка 19 · function

```
void FDMXPixelMappingEditorModule::StartupModule()
```

AST · строки 19–35

```
21 Записывает в MenuExtensibilityManager значение MakeShared<FExtensibilityManager>()
22 Записывает в ToolBarExtensibilityManager значение MakeShared<FExtensibilityManager>()
25 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
26 Записывает в DMXPixelMappingCategory значение AssetTools.RegisterAdvancedAssetCategory("VirtualProduction", LOCTEXT("VirtualProductionCategory", "Virtual Production"))
28 Вызывает FDMXPixelMappingEditorCommands::Register()
32 Вызывает FDMXPixelMappingEditorStyle::Get()
34 Вызывает UThumbnailManager::Get().RegisterCustomRenderer(UDMXPixelMapping::StaticClass(), UDMXPixelMappingThumbnailRendering::StaticClass())
```

<a id="sym-871497"></a>

## FDMXPixelMappingEditorModule::ShutdownModule

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingEditorModule.cpp, строка 37 · function

```
void FDMXPixelMappingEditorModule::ShutdownModule()
```

AST · строки 37–54

```
39 Если (FModuleManager::Get().IsModuleLoaded("AssetTools"))
41   Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
42   Перебор — for (TSharedPtr<IAssetTypeActions> Action : CreatedAssetTypeActions)
44     Вызывает AssetTools.UnregisterAssetTypeActions(Action.ToSharedRef())
48 Если (UObjectInitialized() && GIsEditor)
50   Вызывает UThumbnailManager::Get().UnregisterCustomRenderer(UDMXPixelMapping::StaticClass())
53 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
```

<a id="sym-871498"></a>

## FDMXPixelMappingEditorModule::GetCommands

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingEditorModule.cpp, строка 56 · function

```
const FDMXPixelMappingEditorCommands & FDMXPixelMappingEditorModule::GetCommands() const
```

Возвращает результат FDMXPixelMappingEditorCommands::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 56–59

```
58 Возвращает FDMXPixelMappingEditorCommands::Get()
```

<a id="sym-871499"></a>

## FDMXPixelMappingEditorModule::RegisterAssetTypeAction

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingEditorModule.cpp, строка 61 · function

```
void FDMXPixelMappingEditorModule::RegisterAssetTypeAction(IAssetTools & AssetTools,TSharedRef<IAssetTypeActions> Action)
```

AST · строки 61–65

```
63 Вызывает AssetTools.RegisterAssetTypeActions(Action)
64 Вызывает CreatedAssetTypeActions.Add(Action)
```

<a id="sym-871500"></a>

## FDMXPixelMappingEditorModule::StartupModule

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingEditorModule.h, строка 21 · prototype

```
void FDMXPixelMappingEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0872.md#sym-871496)

Комментарий исходника

```
~ Begin IModuleInterface implementation
```

<a id="sym-871501"></a>

## FDMXPixelMappingEditorModule::ShutdownModule

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingEditorModule.h, строка 22 · prototype

```
void FDMXPixelMappingEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0872.md#sym-871497)

<a id="sym-871502"></a>

## FDMXPixelMappingEditorModule::GetMenuExtensibilityManager

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingEditorModule.h, строка 26 · function

```
TSharedPtr<FExtensibilityManager> FDMXPixelMappingEditorModule::GetMenuExtensibilityManager()
```

AST · строки 26–26

```
26 Возвращает MenuExtensibilityManager
```

<a id="sym-871503"></a>

## FDMXPixelMappingEditorModule::GetToolBarExtensibilityManager

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingEditorModule.h, строка 30 · function

```
TSharedPtr<FExtensibilityManager> FDMXPixelMappingEditorModule::GetToolBarExtensibilityManager()
```

AST · строки 30–30

```
30 Возвращает ToolBarExtensibilityManager
```

<a id="sym-871504"></a>

## FDMXPixelMappingEditorModule::GetCommands

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingEditorModule.h, строка 34 · prototype

```
const FDMXPixelMappingEditorCommands & FDMXPixelMappingEditorModule::GetCommands() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871498)

Комментарий исходника

```
Get Editor toolkit commands
```

<a id="sym-871505"></a>

## FDMXPixelMappingEditorModule::GetAssetCategory

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingEditorModule.h, строка 37 · function

```
EAssetTypeCategories::Type FDMXPixelMappingEditorModule::GetAssetCategory()
```

AST · строки 37–37

```
37 Возвращает DMXPixelMappingCategory
```

<a id="sym-871506"></a>

## FDMXPixelMappingEditorModule::RegisterAssetTypeAction

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingEditorModule.h, строка 40 · prototype

```
void FDMXPixelMappingEditorModule::RegisterAssetTypeAction(IAssetTools & AssetTools,TSharedRef<IAssetTypeActions> Action)
```

[Разбор связанной реализации](symbols-0872.md#sym-871499)

<a id="sym-871507"></a>

## FDMXPixelMappingEditorStyle::FDMXPixelMappingEditorStyle

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingEditorStyle.cpp, строка 17 · function

```
FDMXPixelMappingEditorStyle::FDMXPixelMappingEditorStyle()
```

AST · строки 17–55

```
18 Инициализирует — : FSlateStyleSet("DMXPixelMappingEditorStyle")
20 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("DMXPixelMapping"));
21 Если (Plugin.IsValid())
23   Вызывает SetContentRoot(FPaths::Combine(Plugin->GetBaseDir(), TEXT("Content/Slate")))
25 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
27 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
28 Объявляет — const FVector2D Icon12x12(12.0f, 12.0f);
29 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
30 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
31 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
32 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
36 Вызывает Set("ClassIcon.DMXPixelMapping", new IMAGE_BRUSH_SVG("DMXPixelMapping_16", Icon16x16))
37 Вызывает Set("ClassThumbnail.DMXPixelMapping", new IMAGE_BRUSH_SVG("DMXPixelMapping_64", Icon64x64))
42 Вызывает Set("Icons.AddSource", new CORE_IMAGE_BRUSH("Icons/PlusSymbol_12x", Icon12x12))
47 Объявляет — FSlateBrush* ComponentBorderBrush = new FSlateBrush();
48 Записывает в ComponentBorderBrush->Margin значение FMargin(2.f)
49 Записывает в ComponentBorderBrush->DrawAs значение ESlateBrushDrawType::Border
50 Записывает в ComponentBorderBrush->TintColor значение FLinearColor::White
51 Вызывает Set("DMXPixelMappingEditor.ComponentBorder", ComponentBorderBrush)
54 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-871508"></a>

## FDMXPixelMappingEditorStyle::~FDMXPixelMappingEditorStyle

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingEditorStyle.cpp, строка 57 · function

```
FDMXPixelMappingEditorStyle::~FDMXPixelMappingEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-871509"></a>

## FDMXPixelMappingEditorStyle::Get

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingEditorStyle.cpp, строка 62 · function

```
const ISlateStyle & FDMXPixelMappingEditorStyle::Get()
```

Границы Ctags · строки 62–66

```
64 Объявляет — static const FDMXPixelMappingEditorStyle Inst;
65 Возвращает Inst
```

<a id="sym-871510"></a>

## FDMXPixelMappingEditorStyle::FDMXPixelMappingEditorStyle

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingEditorStyle.h, строка 12 · prototype

```
FDMXPixelMappingEditorStyle::FDMXPixelMappingEditorStyle()
```

[Разбор связанной реализации](symbols-0872.md#sym-871507)

<a id="sym-871511"></a>

## FDMXPixelMappingEditorStyle::~FDMXPixelMappingEditorStyle

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingEditorStyle.h, строка 14 · prototype

```
FDMXPixelMappingEditorStyle::~FDMXPixelMappingEditorStyle()
```

[Разбор связанной реализации](symbols-0872.md#sym-871508)

<a id="sym-871512"></a>

## FDMXPixelMappingEditorStyle::Get

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingEditorStyle.h, строка 17 · prototype

```
const ISlateStyle & FDMXPixelMappingEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0872.md#sym-871509)

Комментарий исходника

```
@return The Slate style set for pixel mapping editor widgets
```

<a id="sym-871513"></a>

## FDMXPixelMappingEditorUtils::AddRenderer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingEditorUtils.cpp, строка 19 · function

```
UDMXPixelMappingRendererComponent * FDMXPixelMappingEditorUtils::AddRenderer(UDMXPixelMapping * InPixelMapping)
```

AST · строки 19–47

```
21 Если (InPixelMapping == nullptr)
23   Вызывает UE_LOGF(LogDMXPixelMappingEditor, Warning, "Cannot find PixelMapping in AddRenderer call. PixelMapping is nullptr.")
25   Возвращает nullptr
28 Если (InPixelMapping->RootComponent == nullptr)
30   Вызывает UE_LOGF(LogDMXPixelMappingEditor, Warning, "Cannot find RootComponent in AddRenderer call. RootComponent is nullptr.")
32   Возвращает nullptr
36 Объявляет — UDMXPixelMappingBaseComponent* RootComponent = InPixelMapping->RootComponent;
39 Объявляет — UDMXPixelMappingBaseComponent* DefaultComponent = UDMXPixelMappingRendererComponent::StaticClass()->GetDefaultObject<UDMXPixelMappingRendererComponent>();
40 Объявляет — FName UniqueName = MakeUniqueObjectName(RootComponent, UDMXPixelMappingRendererComponent::StaticClass(), FName(TEXT("OutputMapping")));
43 Объявляет — UDMXPixelMappingRendererComponent* Component = NewObject<UDMXPixelMappingRendererComponent>(RootComponent, UDMXPixelMappingRendererComponent::StaticClass(), UniqueName, RF_Transactional);
44 Вызывает RootComponent->AddChild(Component)
46 Возвращает Component
```

<a id="sym-871514"></a>

## FDMXPixelMappingEditorUtils::GetArrangedWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingEditorUtils.cpp, строка 49 · function

```
bool FDMXPixelMappingEditorUtils::GetArrangedWidget(TSharedRef<SWidget> InWidget,FArrangedWidget & OutArrangedWidget)
```

AST · строки 49–67

```
51 Объявляет — TSharedPtr<SWindow> WidgetWindow = FSlateApplication::Get().FindWidgetWindow(InWidget);
52 Если (!WidgetWindow.IsValid())
54   Возвращает false
57 Объявляет — TSharedRef<SWindow> CurrentWindowRef = WidgetWindow.ToSharedRef();
59 Объявляет — FWidgetPath WidgetPath;
60 Если (FSlateApplication::Get().GeneratePathToWidgetUnchecked(InWidget, WidgetPath))
62   Записывает в OutArrangedWidget значение WidgetPath.FindArrangedWidget(InWidget).Get(FArrangedWidget::GetNullWidget())
63   Возвращает true
66 Возвращает false
```

<a id="sym-871515"></a>

## FDMXPixelMappingEditorUtils::GetTargetComponentFromDragDropEvent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingEditorUtils.cpp, строка 69 · function

```
UDMXPixelMappingBaseComponent * FDMXPixelMappingEditorUtils::GetTargetComponentFromDragDropEvent(const TWeakPtr<FDMXPixelMappingToolkit> & WeakToolkit,const FDragDropEvent & DragDropEvent)
```

AST · строки 69–83

```
71 Если (TSharedPtr<FDMXPixelMappingToolkit> ToolkitPtr = WeakToolkit.Pin())
73   Объявляет — TSharedPtr<FDMXPixelMappingDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FDMXPixelMappingDragDropOp>();
74   Если (DragDropOp.IsValid())
76     Объявляет — UDMXPixelMappingBaseComponent* Target = (DragDropOp->Parent.IsValid()) ? DragDropOp->Parent.Get() : ToolkitPtr->GetActiveRendererComponent();
78     Возвращает Target
82 Возвращает nullptr
```

<a id="sym-871516"></a>

## FDMXPixelMappingEditorUtils::AddRenderer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingEditorUtils.h, строка 29 · prototype

```
UDMXPixelMappingRendererComponent * FDMXPixelMappingEditorUtils::AddRenderer(UDMXPixelMapping * InPixelMapping)
```

[Разбор связанной реализации](symbols-0872.md#sym-871513)

Комментарий исходника

```
Add renderer to Pixel Mapping object

@param InDMXPixelMapping		Pixel Mapping object

@return Render Component pointer
```

<a id="sym-871517"></a>

## FDMXPixelMappingEditorUtils::GetArrangedWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingEditorUtils.h, строка 39 · prototype

```
bool FDMXPixelMappingEditorUtils::GetArrangedWidget(TSharedRef<SWidget> InWidget,FArrangedWidget & OutArrangedWidget)
```

[Разбор связанной реализации](symbols-0872.md#sym-871514)

Комментарий исходника

```
Returns the arranged widget of a widget.

@param InWidget				The widget to get the arranged widget from
@param OutArrangedWidget		The arranged widget

@return						True if the arranged widget could be acquired
```

<a id="sym-871518"></a>

## FDMXPixelMappingEditorUtils::GetTargetComponentFromDragDropEvent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingEditorUtils.h, строка 49 · prototype

```
UDMXPixelMappingBaseComponent * FDMXPixelMappingEditorUtils::GetTargetComponentFromDragDropEvent(const TWeakPtr<FDMXPixelMappingToolkit> & WeakToolkit,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0872.md#sym-871515)

Комментарий исходника

```
Returns the target component from a drag drop event

@param WeakToolkit			The toolkit in use
@param DragDropEvent			The DragDropEvent to consider.

@return						The component that is target of the drag drop op
```

<a id="sym-871519"></a>

## UDMXPixelMappingThumbnailRendering::CanVisualizeAsset

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingThumbnailRendering.cpp, строка 10 · function

```
bool UDMXPixelMappingThumbnailRendering::CanVisualizeAsset(UObject * Object)
```

AST · строки 10–13

```
12 Возвращает GetThumbnailTextureFromObject(Object) != nullptr
```

<a id="sym-871520"></a>

## UDMXPixelMappingThumbnailRendering::GetThumbnailSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingThumbnailRendering.cpp, строка 15 · function

```
void UDMXPixelMappingThumbnailRendering::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

AST · строки 15–28

```
17 Объявляет — UTexture* ObjectTexture = GetThumbnailTextureFromObject(Object);
18 Если (ObjectTexture && ObjectTexture->GetResource())
20   Записывает в OutWidth значение Zoom * ObjectTexture->GetResource()->GetSizeX()
21   Записывает в OutHeight значение Zoom * ObjectTexture->GetResource()->GetSizeY()
23 Иначе
25   Записывает в OutWidth значение 0
26   Записывает в OutHeight значение 0
```

<a id="sym-871521"></a>

## UDMXPixelMappingThumbnailRendering::Draw

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingThumbnailRendering.cpp, строка 30 · function

```
void UDMXPixelMappingThumbnailRendering::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 30–37

```
32 Если (UTexture* Texture = GetThumbnailTextureFromObject(Object))
34   Вызывает Texture->WaitForPendingInitOrStreaming()
35   Вызывает Canvas->DrawTile(X, Y, Width, Height, 0.0f, 0.0f, 1.0f, 1.0f, FLinearColor::White, Texture->GetResource(), false)
```

<a id="sym-871522"></a>

## UDMXPixelMappingThumbnailRendering::GetThumbnailTextureFromObject

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingThumbnailRendering.cpp, строка 39 · function

```
UTexture * UDMXPixelMappingThumbnailRendering::GetThumbnailTextureFromObject(UObject * Object) const
```

AST · строки 39–43

```
41 Объявляет — UDMXPixelMapping* DMXPixelMapping = Cast<UDMXPixelMapping>(Object);
42 Возвращает DMXPixelMapping ? DMXPixelMapping->ThumbnailImage : nullptr
```

<a id="sym-871523"></a>

## UDMXPixelMappingThumbnailRendering::CanVisualizeAsset

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingThumbnailRendering.h, строка 22 · prototype

```
bool UDMXPixelMappingThumbnailRendering::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-0872.md#sym-871519)

Комментарий исходника

```
~ Begin UThumbnailRenderer interface.
```

<a id="sym-871524"></a>

## UDMXPixelMappingThumbnailRendering::GetThumbnailSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingThumbnailRendering.h, строка 23 · prototype

```
void UDMXPixelMappingThumbnailRendering::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

[Разбор связанной реализации](symbols-0872.md#sym-871520)

<a id="sym-871525"></a>

## UDMXPixelMappingThumbnailRendering::Draw

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingThumbnailRendering.h, строка 24 · prototype

```
void UDMXPixelMappingThumbnailRendering::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-0872.md#sym-871521)

<a id="sym-871526"></a>

## UDMXPixelMappingThumbnailRendering::GetThumbnailTextureFromObject

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingThumbnailRendering.h, строка 25 · prototype

```
UTexture * UDMXPixelMappingThumbnailRendering::GetThumbnailTextureFromObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-0872.md#sym-871522)

<a id="sym-871527"></a>

## FDMXPixelMappingToolbar::FDMXPixelMappingToolbar

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingToolbar.cpp, строка 16 · function

```
FDMXPixelMappingToolbar::FDMXPixelMappingToolbar(TSharedPtr<FDMXPixelMappingToolkit> InToolkit)
```

AST · строки 16–18

```
17 Инициализирует — : WeakToolkit(InToolkit)
18 Пустое тело функции.
```

<a id="sym-871528"></a>

## FDMXPixelMappingToolbar::ExtendToolbar

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingToolbar.cpp, строка 20 · function

```
void FDMXPixelMappingToolbar::ExtendToolbar()
```

AST · строки 20–108

```
22 Объявляет — const TSharedPtr<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin();
23 Если (!Toolkit.IsValid())
25   Завершает вызов без значения
28 Объявляет — FName ParentName;
29 Объявляет — const FName MenuName = Toolkit->GetToolMenuToolbarName(ParentName);
31 Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->ExtendMenu(MenuName);
32 Объявляет — const FToolMenuInsert SectionInsertLocation("Asset", EToolMenuInsertType::After);
36 Объявляет — FToolMenuSection& RenderSection = ToolMenu->AddSection("Render");
38 Объявляет — FToolMenuEntry AddMappingMenuEntry = FToolMenuEntry::InitToolBarButton( FDMXPixelMappingEditorCommands::Get().AddMapping, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDMXPixelMappingEditorStyle::Get().GetStyleSetName(), "Icons.AddSource"), FName(TEXT("Add Source")));
45 Вызывает RenderSection.AddEntry(AddMappingMenuEntry)
50 Объявляет — FToolMenuSection& PlaySection = ToolMenu->AddSection("Play");
52 Вызывает PlaySection.AddSeparator(NAME_None)
55 Объявляет — FToolMenuEntry PlayMenuEntry = FToolMenuEntry::InitToolBarButton( FDMXPixelMappingEditorCommands::Get().PlayDMX, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.PlayDMX"));
61 Записывает в PlayMenuEntry.StyleNameOverride значение FName("Toolbar.BackplateLeftPlay")
62 Вызывает PlaySection.AddEntry(PlayMenuEntry)
65 Объявляет — FToolMenuEntry PauseMenuEntry = FToolMenuEntry::InitToolBarButton( FDMXPixelMappingEditorCommands::Get().PauseDMX, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.PauseDMX"));
71 Записывает в PauseMenuEntry.StyleNameOverride значение FName("Toolbar.BackplateLeft")
72 Вызывает PlaySection.AddEntry(PauseMenuEntry)
75 Объявляет — FToolMenuEntry ResumeMenuEntry = FToolMenuEntry::InitToolBarButton( FDMXPixelMappingEditorCommands::Get().ResumeDMX, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.ResumeDMX"));
81 Записывает в ResumeMenuEntry.StyleNameOverride значение FName("Toolbar.BackplateLeftPlay")
82 Вызывает PlaySection.AddEntry(ResumeMenuEntry)
85 Объявляет — FToolMenuEntry StopMenuEntry = FToolMenuEntry::InitToolBarButton( FDMXPixelMappingEditorCommands::Get().StopDMX, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.StopDMX"));
91 Записывает в StopMenuEntry.StyleNameOverride значение FName("Toolbar.BackplateCenterStop")
92 Вызывает PlaySection.AddEntry(StopMenuEntry)
95 Объявляет — FToolMenuEntry PlaybackSettingsComboEntry = FToolMenuEntry::InitComboButton( "PlaybackSettings", FToolUIActionChoice(), FOnGetContent::CreateSP(this, &FDMXPixelMappingToolbar::GeneratePlaybackSettingsMenu, MenuName), LOCTEXT("PlaybackSettingsLabel", "DMX Playback Settings"), LOCTEXT("PlaybackSettingsToolTip", "Change DMX Playback Settings"));
102 Записывает в PlaybackSettingsComboEntry.StyleNameOverride значение FName("Toolbar.BackplateRightCombo")
103 Вызывает PlaySection.AddEntry(PlaybackSettingsComboEntry)
105 Объявляет — FToolMenuEntry BackPlateRightSeparaterEntry = PlaySection.AddSeparator(NAME_None);
106 Записывает в BackPlateRightSeparaterEntry.StyleNameOverride значение FName("Toolbar.BackplateRight")
```

<a id="sym-871529"></a>

## FDMXPixelMappingToolbar::GeneratePlaybackSettingsMenu

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingToolbar.cpp, строка 110 · function

```
TSharedRef<SWidget> FDMXPixelMappingToolbar::GeneratePlaybackSettingsMenu(FName ParentMenuName) const
```

AST · строки 110–130

```
112 Объявляет — const TSharedPtr<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin();
113 Если (!Toolkit.IsValid())
115   Возвращает SNullWidget::NullWidget
118 Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
119 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, Toolkit->GetToolkitCommands());
121 Вызывает MenuBuilder.BeginSection("ResetDMXModeSection")
123 Вызывает MenuBuilder.AddMenuEntry(FDMXPixelMappingEditorCommands::Get().EditorStopSendsDefaultValues)
124 Вызывает MenuBuilder.AddMenuEntry(FDMXPixelMappingEditorCommands::Get().EditorStopSendsZeroValues)
125 Вызывает MenuBuilder.AddMenuEntry(FDMXPixelMappingEditorCommands::Get().EditorStopKeepsLastValues)
127 Вызывает MenuBuilder.EndSection()
129 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-871530"></a>

## FDMXPixelMappingToolbar::FDMXPixelMappingToolbar

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingToolbar.h, строка 16 · prototype

```
FDMXPixelMappingToolbar::FDMXPixelMappingToolbar(TSharedPtr<FDMXPixelMappingToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0872.md#sym-871527)

<a id="sym-871531"></a>

## FDMXPixelMappingToolbar::~FDMXPixelMappingToolbar

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingToolbar.h, строка 17 · function

```
FDMXPixelMappingToolbar::~FDMXPixelMappingToolbar()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-871532"></a>

## FDMXPixelMappingToolbar::ExtendToolbar

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingToolbar.h, строка 20 · prototype

```
void FDMXPixelMappingToolbar::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0872.md#sym-871528)

Комментарий исходника

```
Extends the PixelMapping asset editor toolkit toolbar
```

<a id="sym-871533"></a>

## FDMXPixelMappingToolbar::GeneratePlaybackSettingsMenu

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DMXPixelMappingToolbar.h, строка 24 · prototype

```
TSharedRef<SWidget> FDMXPixelMappingToolbar::GeneratePlaybackSettingsMenu(FName ParentMenuName) const
```

[Разбор связанной реализации](symbols-0872.md#sym-871529)

Комментарий исходника

```
Generates the playback settings submenu
```

<a id="sym-871534"></a>

## FDMXPixelMappingDragDropOp::~FDMXPixelMappingDragDropOp

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DragDrop/DMXPixelMappingDragDropOp.cpp, строка 15 · function

```
FDMXPixelMappingDragDropOp::~FDMXPixelMappingDragDropOp()
```

Передаёт управление GEditor->EndTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–19

```
18 Вызывает GEditor->EndTransaction()
```

<a id="sym-871535"></a>

## FDMXPixelMappingDragDropOp::New

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DragDrop/DMXPixelMappingDragDropOp.cpp, строка 21 · function

```
TSharedRef<FDMXPixelMappingDragDropOp> FDMXPixelMappingDragDropOp::New(const TSharedRef<FDMXPixelMappingToolkit> & InToolkit,const FVector2D & InGraphSpaceDragOffset,const TArray<TSharedPtr<FDMXPixelMappingComponentTemplate>> & InTemplates,UDMXPixelMappingBaseComponent * InParent)
```

AST · строки 21–38

```
23 Объявляет — TSharedRef<FDMXPixelMappingDragDropOp> Operation = MakeShared<FDMXPixelMappingDragDropOp>();
25 Записывает в Operation->WeakToolkit значение InToolkit
26 Записывает в Operation->Templates значение InTemplates
27 Записывает в Operation->bWasCreatedAsTemplate значение true
28 Записывает в Operation->Parent значение InParent
29 Записывает в Operation->GraphSpaceDragOffset значение InGraphSpaceDragOffset
31 Вызывает Operation->Construct()
32 Вызывает Operation->SetDecoratorVisibility(false)
35 Записывает в Operation->TransactionIndex значение GEditor->BeginTransaction(FText::Format(LOCTEXT("DragDropTemplateTransaction", "PixelMapping: Add {0}|plural(one=Component, other=Components)"), InTemplates.Num()))
37 Возвращает Operation
```

<a id="sym-871536"></a>

## FDMXPixelMappingDragDropOp::New

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DragDrop/DMXPixelMappingDragDropOp.cpp, строка 40 · function

```
TSharedRef<FDMXPixelMappingDragDropOp> FDMXPixelMappingDragDropOp::New(const TSharedRef<FDMXPixelMappingToolkit> & InToolkit,const FVector2D & InGraphSpaceDragOffset,const TArray<TWeakObjectPtr<UDMXPixelMappingBaseComponent>> & InDraggedComponents)
```

AST · строки 40–57

```
42 Объявляет — TSharedRef<FDMXPixelMappingDragDropOp> Operation = MakeShared<FDMXPixelMappingDragDropOp>();
44 Записывает в Operation->WeakToolkit значение InToolkit
45 Записывает в Operation->bWasCreatedAsTemplate значение false
46 Вызывает Operation->SetDraggedComponents(InDraggedComponents)
47 Записывает в Operation->GraphSpaceDragOffset значение InGraphSpaceDragOffset
48 Записывает в Operation->GroupChildDragDropHelper значение FDMXPixelMappingGroupChildDragDropHelper::Create(Operation)
50 Вызывает Operation->Construct()
51 Вызывает Operation->SetDecoratorVisibility(false)
54 Записывает в Operation->TransactionIndex значение GEditor->BeginTransaction(FText::Format(LOCTEXT("DragDropComponentTransaction", "PixelMapping: Drag {0}|plural(one=Component, other=Components)"), InDraggedComponents.Num()))
56 Возвращает Operation
```

<a id="sym-871537"></a>

## FDMXPixelMappingDragDropOp::SetDraggedComponents

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DragDrop/DMXPixelMappingDragDropOp.cpp, строка 59 · function

```
void FDMXPixelMappingDragDropOp::SetDraggedComponents(const TArray<TWeakObjectPtr<UDMXPixelMappingBaseComponent>> & InDraggedComponents)
```

AST · строки 59–66

```
61 Записывает в DraggedComponents значение InDraggedComponents
62 Вызывает Templates.Reset()
65 Записывает в GroupChildDragDropHelper значение FDMXPixelMappingGroupChildDragDropHelper::Create(AsShared())
```

<a id="sym-871538"></a>

## FDMXPixelMappingDragDropOp::LayoutOutputComponents

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DragDrop/DMXPixelMappingDragDropOp.cpp, строка 68 · function

```
void FDMXPixelMappingDragDropOp::LayoutOutputComponents(const FVector2D & GraphSpacePosition)
```

AST · строки 68–99

```
70 Объявляет — UDMXPixelMappingOutputComponent* FirstComponent = DraggedComponents.IsEmpty() ? nullptr : Cast<UDMXPixelMappingOutputComponent>(DraggedComponents[0]);
71 Если (!FirstComponent)
73   Завершает вызов без значения
77 Объявляет — const FVector2D OldPositionRotated = FirstComponent->GetPositionRotated();
78 Объявляет — const FVector2D DesiredPositionRotated = FVector2D(GraphSpacePosition - GraphSpaceDragOffset);
79 Объявляет — const FVector2D NewPositionRotated = ComputeGridSnapPosition(DesiredPositionRotated);
82 Объявляет — const FVector2D Translation = NewPositionRotated - OldPositionRotated;
83 Перебор — for (const TWeakObjectPtr<UDMXPixelMappingBaseComponent>& Component : DraggedComponents)
85   Если (UDMXPixelMappingOutputComponent* OutputComponent = Cast<UDMXPixelMappingOutputComponent>(Component.Get()))
87     Вызывает OutputComponent->PreEditChange(nullptr)
89     Если (ensureMsgf(OutputComponent->GetClass() != UDMXPixelMappingMatrixComponent::StaticClass(), TEXT("Matrix components cannot be laid out with FDMXPixelMappingDragDropOp::LayoutOutputComponents. Please use FGroupChildDragDropHelper instead (see FDMXPixelMappingDragDropOp::GetGroupChildDragDropHelper().")))
92       Вызывает OutputComponent->Modify()
93       Вызывает OutputComponent->SetPosition(OutputComponent->GetPosition() + Translation)
96     Вызывает OutputComponent->PostEditChange()
```

<a id="sym-871539"></a>

## FDMXPixelMappingDragDropOp::ComputeGridSnapPosition

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DragDrop/DMXPixelMappingDragDropOp.cpp, строка 101 · function

```
FVector2D FDMXPixelMappingDragDropOp::ComputeGridSnapPosition(const FVector2D & DesiredPosition) const
```

AST · строки 101–140

```
103 Объявляет — const UDMXPixelMapping* PixelMapping = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetDMXPixelMapping() : nullptr;
104 Если (!PixelMapping || DraggedComponents.IsEmpty() || PixelMapping->SnapGridColumns == 0 || PixelMapping->SnapGridRows == 0)
106   Возвращает DesiredPosition
109 Объявляет — UDMXPixelMappingOutputComponent* FirstComponent = Cast<UDMXPixelMappingOutputComponent>(DraggedComponents[0].Get());
110 Если (!FirstComponent)
112   Возвращает DesiredPosition
115 Объявляет — UDMXPixelMappingRendererComponent* RendererOfFirstComponent = FirstComponent->GetRendererComponent();
116 Если (!RendererOfFirstComponent)
118   Возвращает DesiredPosition
122 Объявляет — const bool bIsAxisAligned = FMath::IsNearlyZero(FMath::Abs(FMath::Fmod(FirstComponent->GetRotation(), 90.f)));
123 Если (!PixelMapping->bGridSnappingEnabled)
125   Возвращает DesiredPosition
128 Объявляет — const FVector2D CellSize = [PixelMapping, RendererOfFirstComponent]() { const FVector2D TextureSize = RendererOfFirstComponent->GetSize(); return TextureSize / FVector2D(PixelMapping->SnapGridColumns, PixelMapping->SnapGridRows); }();
134 Объявляет — const int32 Column = FMath::RoundHalfToZero(DesiredPosition.X / CellSize.X);
135 Объявляет — const int32 Row = FMath::RoundHalfToZero(DesiredPosition.Y / CellSize.Y);
137 Объявляет — const FVector2D GridSnapPosition = FVector2D(Column, Row) * CellSize;
139 Возвращает GridSnapPosition
```

<a id="sym-871540"></a>

## FDMXPixelMappingDragDropOp::ComputeGridSnapPosition::__anon72894b840102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DragDrop/DMXPixelMappingDragDropOp.cpp, строка 129 · function

```
FDMXPixelMappingDragDropOp::ComputeGridSnapPosition::__anon72894b840102()
```

Лямбда AST · строки 129–132

```
128 Захват лямбды — [PixelMapping, RendererOfFirstComponent]
130 Объявляет — const FVector2D TextureSize = RendererOfFirstComponent->GetSize();
131 Возвращает TextureSize / FVector2D(PixelMapping->SnapGridColumns, PixelMapping->SnapGridRows)
```

<a id="sym-871541"></a>

## FDMXPixelMappingDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DragDrop/DMXPixelMappingDragDropOp.h, строка 21 · prototype

```
FDMXPixelMappingDragDropOp::DRAG_DROP_OPERATOR_TYPE(FDMXPixelMappingDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-871542"></a>

## FDMXPixelMappingDragDropOp::New

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DragDrop/DMXPixelMappingDragDropOp.h, строка 27 · prototype

```
TSharedRef<FDMXPixelMappingDragDropOp> FDMXPixelMappingDragDropOp::New(const TSharedRef<FDMXPixelMappingToolkit> & InToolkit,const FVector2D & InGraphSpaceDragOffset,const TArray<TSharedPtr<FDMXPixelMappingComponentTemplate>> & InTemplates,UDMXPixelMappingBaseComponent * InParent)
```

[Разбор связанной реализации](symbols-0872.md#sym-871535)

Комментарий исходника

```
Constructs the drag drop operation.
```

<a id="sym-871543"></a>

## FDMXPixelMappingDragDropOp::New

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DragDrop/DMXPixelMappingDragDropOp.h, строка 30 · prototype

```
TSharedRef<FDMXPixelMappingDragDropOp> FDMXPixelMappingDragDropOp::New(const TSharedRef<FDMXPixelMappingToolkit> & InToolkit,const FVector2D & InGraphSpaceDragOffset,const TArray<TWeakObjectPtr<UDMXPixelMappingBaseComponent>> & InDraggedComponents)
```

[Разбор связанной реализации](symbols-0872.md#sym-871536)

Комментарий исходника

```
Constructs the drag drop operation. Note, the component that initiated the drag drop op has to be the first element in the InDraggedComponents array.
```

<a id="sym-871544"></a>

## FDMXPixelMappingDragDropOp::SetDraggedComponents

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DragDrop/DMXPixelMappingDragDropOp.h, строка 33 · prototype

```
void FDMXPixelMappingDragDropOp::SetDraggedComponents(const TArray<TWeakObjectPtr<UDMXPixelMappingBaseComponent>> & InDraggedComponents)
```

[Разбор связанной реализации](symbols-0872.md#sym-871537)

Комментарий исходника

```
Sets dragged components. Clears the template, preventing from the template being used more than once.
```

<a id="sym-871545"></a>

## FDMXPixelMappingDragDropOp::LayoutOutputComponents

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DragDrop/DMXPixelMappingDragDropOp.h, строка 39 · prototype

```
void FDMXPixelMappingDragDropOp::LayoutOutputComponents(const FVector2D & GraphSpacePosition)
```

[Разбор связанной реализации](symbols-0872.md#sym-871538)

Комментарий исходника

```
Lays out the draged output components at given locations. Requires the first in the selection to have specified the drag offset 
Note, doesn't work with matrix components, use GroupChildHelper from this class instead for that.
```

<a id="sym-871546"></a>

## FDMXPixelMappingDragDropOp::WasCreatedAsTemplate

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DragDrop/DMXPixelMappingDragDropOp.h, строка 42 · function

```
bool FDMXPixelMappingDragDropOp::WasCreatedAsTemplate() const
```

AST · строки 42–42

```
42 Возвращает bWasCreatedAsTemplate
```

<a id="sym-871547"></a>

## FDMXPixelMappingDragDropOp::GetGroupChildDragDropHelper

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DragDrop/DMXPixelMappingDragDropOp.h, строка 52 · function

```
const TSharedPtr<FDMXPixelMappingGroupChildDragDropHelper> & FDMXPixelMappingDragDropOp::GetGroupChildDragDropHelper() const
```

Границы Ctags · строки 52–52

```
52 Возвращает GroupChildDragDropHelper
```

<a id="sym-871548"></a>

## FDMXPixelMappingDragDropOp::GetDraggedComponents

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DragDrop/DMXPixelMappingDragDropOp.h, строка 55 · function

```
const TArray<TWeakObjectPtr<UDMXPixelMappingBaseComponent>> & FDMXPixelMappingDragDropOp::GetDraggedComponents() const
```

Границы Ctags · строки 55–55

```
55 Возвращает DraggedComponents
```

<a id="sym-871549"></a>

## FDMXPixelMappingDragDropOp::GetTemplates

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DragDrop/DMXPixelMappingDragDropOp.h, строка 58 · function

```
const TArray<TSharedPtr<FDMXPixelMappingComponentTemplate>> & FDMXPixelMappingDragDropOp::GetTemplates() const
```

Границы Ctags · строки 58–58

```
58 Возвращает Templates
```

<a id="sym-871550"></a>

## FDMXPixelMappingDragDropOp::ComputeGridSnapPosition

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DragDrop/DMXPixelMappingDragDropOp.h, строка 61 · prototype

```
FVector2D FDMXPixelMappingDragDropOp::ComputeGridSnapPosition(const FVector2D & DesiredPosition) const
```

[Разбор связанной реализации](symbols-0872.md#sym-871539)

Комментарий исходника

```
Utiltity that returns the grid snapped position from a desired position.
```

<a id="sym-871551"></a>

## FDMXPixelMappingGroupChildDragDropHelper::Create

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DragDrop/DMXPixelMappingGroupChildDragDropHelper.cpp, строка 13 · function

```
TSharedPtr<FDMXPixelMappingGroupChildDragDropHelper> FDMXPixelMappingGroupChildDragDropHelper::Create(TSharedRef<FDragDropOperation> InPixelMappingDragDropOp)
```

AST · строки 13–67

```
15 Объявляет — TSharedRef<FDMXPixelMappingGroupChildDragDropHelper> NewHelper = MakeShared<FDMXPixelMappingGroupChildDragDropHelper>();
17 Объявляет — TSharedRef<FDMXPixelMappingDragDropOp> DragDropOp = StaticCastSharedRef<FDMXPixelMappingDragDropOp>(InPixelMappingDragDropOp);
18 Записывает в NewHelper->WeakPixelMappingDragDropOp значение DragDropOp
21 Если (DragDropOp->GetDraggedComponents().Num() == 0)
23   Возвращает nullptr
27 Объявляет — UDMXPixelMappingFixtureGroupComponent* ParentGroupComponent = Cast<UDMXPixelMappingFixtureGroupComponent>(DragDropOp->GetDraggedComponents()[0]->GetParent());
28 Если (!ParentGroupComponent)
30   Возвращает nullptr
32 Записывает в NewHelper->WeakParentGroupComponent значение ParentGroupComponent
33 Записывает в NewHelper->ParentPosition значение ParentGroupComponent->GetPositionRotated()
34 Записывает в NewHelper->ParentSize значение ParentGroupComponent->GetSize()
36 Перебор — for (const TWeakObjectPtr<UDMXPixelMappingBaseComponent>& BaseComponent : DragDropOp->GetDraggedComponents())
38   Если (UDMXPixelMappingMatrixCellComponent* MatrixCellComponent = Cast<UDMXPixelMappingMatrixCellComponent>(BaseComponent.Get()))
41     Переходит к следующей итерации — continue;
44   Объявляет — UDMXPixelMappingOutputComponent* OutputComponent = [BaseComponent]() -> UDMXPixelMappingOutputComponent* { // Either a matrices or group items if ((BaseComponent.IsValid() && BaseComponent->GetClass() == UDMXPixelMappingFixtureGroupItemComponent::StaticClass()) || (BaseComponent.IsValid() && BaseComponent->GetClass() == UDMXPixelMappingMatrixComponent::StaticClass())) { return Cast<UDMXPixelMappingOutputComponent>(BaseComponent); } return nullptr; }();
58   Если (!OutputComponent || OutputComponent->GetParent() != ParentGroupComponent)
60     Возвращает nullptr
63   Вызывает NewHelper->WeakChildComponents.Add(OutputComponent)
66 Возвращает NewHelper
```

<a id="sym-871552"></a>

## FDMXPixelMappingGroupChildDragDropHelper::Create::__anon445466d60102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DragDrop/DMXPixelMappingGroupChildDragDropHelper.cpp, строка 45 · function

```
UDMXPixelMappingOutputComponent * FDMXPixelMappingGroupChildDragDropHelper::Create::__anon445466d60102()
```

Лямбда AST · строки 45–54

```
44 Захват лямбды — [BaseComponent]
47 Если ((BaseComponent.IsValid() && BaseComponent->GetClass() == UDMXPixelMappingFixtureGroupItemComponent::StaticClass()) || (BaseComponent.IsValid() && BaseComponent->GetClass() == UDMXPixelMappingMatrixComponent::StaticClass()))
50   Возвращает Cast<UDMXPixelMappingOutputComponent>(BaseComponent)
53 Возвращает nullptr
```

<a id="sym-871553"></a>

## FDMXPixelMappingGroupChildDragDropHelper::LayoutComponents

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DragDrop/DMXPixelMappingGroupChildDragDropHelper.cpp, строка 69 · function

```
void FDMXPixelMappingGroupChildDragDropHelper::LayoutComponents(const FVector2D & Position,bool bAlignCells)
```

AST · строки 69–79

```
71 Если (bAlignCells)
73   Вызывает LayoutAligned(Position)
75 Иначе
77   Вызывает LayoutUnaligned(Position)
```

<a id="sym-871554"></a>

## FDMXPixelMappingGroupChildDragDropHelper::LayoutAligned

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DragDrop/DMXPixelMappingGroupChildDragDropHelper.cpp, строка 81 · function

```
void FDMXPixelMappingGroupChildDragDropHelper::LayoutAligned(const FVector2D & GraphSpacePosition)
```

AST · строки 81–146

```
83 Объявляет — TSharedPtr<FDMXPixelMappingDragDropOp> DragDropOp = WeakPixelMappingDragDropOp.Pin();
84 Объявляет — UDMXPixelMappingFixtureGroupComponent* GroupComponent = WeakParentGroupComponent.Get();
85 Если (!DragDropOp.IsValid() || !GroupComponent)
87   Завершает вызов без значения
90 Объявляет — FVector2D NextPosition = GraphSpacePosition - DragDropOp->GraphSpaceDragOffset;
91 Объявляет — float RowHeight = 0.f;
93 Перебор — for (const TWeakObjectPtr<UDMXPixelMappingOutputComponent>& WeakChildComponent : WeakChildComponents)
95   Если (UDMXPixelMappingOutputComponent* ChildComponent = WeakChildComponent.Get())
97     Вызывает ChildComponent->PreEditChange(nullptr)
99     Объявляет — constexpr bool bModifyChildrenRecursive = true;
100     Вызывает ChildComponent->ForEachChild([](UDMXPixelMappingBaseComponent* Component) { Component->Modify(); }, bModifyChildrenRecursive)
105     Если (GroupComponent->IsOverPosition(NextPosition) && GroupComponent->IsOverPosition(NextPosition + ChildComponent->GetSize()))
108       Вызывает ChildComponent->SetPositionRotated(NextPosition)
110       Записывает в RowHeight значение FMath::Max(ChildComponent->GetSize().Y, RowHeight)
111       Записывает в NextPosition значение FVector2D(NextPosition.X + ChildComponent->GetSize().X, NextPosition.Y)
113     Иначе
116       Объявляет — FVector2D NewRowPosition = FVector2D(GraphSpacePosition.X, NextPosition.Y + RowHeight);
118       Объявляет — const FVector2D NextPositionOnNewRow = FVector2D(NewRowPosition.X + ChildComponent->GetSize().X, NewRowPosition.Y);
119       Если (GroupComponent->IsOverPosition(NextPositionOnNewRow) && GroupComponent->IsOverPosition(NextPositionOnNewRow + ChildComponent->GetSize()))
122         Вызывает ChildComponent->SetPositionRotated(NewRowPosition)
124         Записывает в NextPosition значение FVector2D(NewRowPosition.X + ChildComponent->GetSize().X, NewRowPosition.Y)
125         Записывает в RowHeight значение ChildComponent->GetSize().Y
127       Иначе
129         Вызывает ChildComponent->SetPositionRotated(NextPosition)
131         Записывает в NextPosition значение FVector2D(NextPosition.X + ChildComponent->GetSize().X, NextPosition.Y)
136 Объявляет — const FVector2D GridSnapPosition = DragDropOp->ComputeGridSnapPosition(GroupComponent->GetPositionRotated());
137 Вызывает GroupComponent->SetPositionRotated(GridSnapPosition)
139 Перебор — for (const TWeakObjectPtr<UDMXPixelMappingOutputComponent>& WeakChildComponent : WeakChildComponents)
141   Если (UDMXPixelMappingOutputComponent* ChildComponent = WeakChildComponent.Get())
143     Вызывает ChildComponent->PostEditChange()
```

<a id="sym-871555"></a>

## FDMXPixelMappingGroupChildDragDropHelper::LayoutAligned::__anon445466d60202

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DragDrop/DMXPixelMappingGroupChildDragDropHelper.cpp, строка 101 · function

```
FDMXPixelMappingGroupChildDragDropHelper::LayoutAligned::__anon445466d60202(UDMXPixelMappingBaseComponent* Component)
```

Лямбда AST · строки 101–103

```
100 Захват лямбды — []
102 Вызывает Component->Modify()
```

<a id="sym-871556"></a>

## FDMXPixelMappingGroupChildDragDropHelper::LayoutUnaligned

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DragDrop/DMXPixelMappingGroupChildDragDropHelper.cpp, строка 148 · function

```
void FDMXPixelMappingGroupChildDragDropHelper::LayoutUnaligned(const FVector2D & GraphSpacePosition)
```

AST · строки 148–180

```
150 Объявляет — TSharedPtr<FDMXPixelMappingDragDropOp> DragDropOp = WeakPixelMappingDragDropOp.Pin();
151 Если (!DragDropOp.IsValid() || WeakChildComponents.IsEmpty())
153   Завершает вызов без значения
156 Объявляет — UDMXPixelMappingOutputComponent* FirstComponent = WeakChildComponents[0].Get();
157 Если (!FirstComponent)
159   Завершает вызов без значения
163 Объявляет — const FVector2D Anchor = FirstComponent->GetPositionRotated();
164 Объявляет — const FVector2D AnchorOffset = Anchor - FirstComponent->GetPositionRotated();
166 Объявляет — const FVector2D DesiredPosition = GraphSpacePosition - AnchorOffset - DragDropOp->GraphSpaceDragOffset;
167 Объявляет — const FVector2D GridSnapPosition = DragDropOp->ComputeGridSnapPosition(DesiredPosition);
170 Объявляет — const FVector2D Translation = GridSnapPosition - Anchor;
171 Перебор — for (const TWeakObjectPtr<UDMXPixelMappingOutputComponent>& WeakOutputComponent : WeakChildComponents)
173   Если (UDMXPixelMappingOutputComponent* ChildComponent = WeakOutputComponent.Get())
175     Вызывает ChildComponent->Modify()
177     Вызывает ChildComponent->SetPosition(ChildComponent->GetPosition() + Translation)
```

<a id="sym-871557"></a>

## FDMXPixelMappingGroupChildDragDropHelper::Create

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DragDrop/DMXPixelMappingGroupChildDragDropHelper.h, строка 23 · prototype

```
TSharedPtr<FDMXPixelMappingGroupChildDragDropHelper> FDMXPixelMappingGroupChildDragDropHelper::Create(TSharedRef<FDragDropOperation> InPixelMappingDragDropOp)
```

[Разбор связанной реализации](symbols-0872.md#sym-871551)

Комментарий исходника

```
Creates a new helper, returns the helper or nullptr if it cannot be created from the drag drop op
```

<a id="sym-871558"></a>

## FDMXPixelMappingGroupChildDragDropHelper::LayoutComponents

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DragDrop/DMXPixelMappingGroupChildDragDropHelper.h, строка 26 · prototype

```
void FDMXPixelMappingGroupChildDragDropHelper::LayoutComponents(const FVector2D & GraphSpacePosition,bool bAlignCells)
```

[Разбор связанной реализации](symbols-0872.md#sym-871553)

Комментарий исходника

```
Lays out the widgets
```

<a id="sym-871559"></a>

## FDMXPixelMappingGroupChildDragDropHelper::GetChildComponents

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DragDrop/DMXPixelMappingGroupChildDragDropHelper.h, строка 29 · function

```
TArray<TWeakObjectPtr<UDMXPixelMappingOutputComponent>> FDMXPixelMappingGroupChildDragDropHelper::GetChildComponents() const
```

AST · строки 29–29

```
29 Возвращает WeakChildComponents
```

<a id="sym-871560"></a>

## FDMXPixelMappingGroupChildDragDropHelper::LayoutAligned

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DragDrop/DMXPixelMappingGroupChildDragDropHelper.h, строка 33 · prototype

```
void FDMXPixelMappingGroupChildDragDropHelper::LayoutAligned(const FVector2D & GraphSpacePosition)
```

[Разбор связанной реализации](symbols-0872.md#sym-871554)

Комментарий исходника

```
Helper that lays out cells aligned
```

<a id="sym-871561"></a>

## FDMXPixelMappingGroupChildDragDropHelper::LayoutUnaligned

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/DragDrop/DMXPixelMappingGroupChildDragDropHelper.h, строка 36 · prototype

```
void FDMXPixelMappingGroupChildDragDropHelper::LayoutUnaligned(const FVector2D & GraphSpacePosition)
```

[Разбор связанной реализации](symbols-0872.md#sym-871556)

Комментарий исходника

```
Helper that lays out cells unaligned
```

<a id="sym-871562"></a>

## UDMXPixelMappingActorFactory::UDMXPixelMappingActorFactory

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Factories/DMXPixelMappingActorFactory.cpp, строка 14 · function

```
UDMXPixelMappingActorFactory::UDMXPixelMappingActorFactory()
```

AST · строки 14–18

```
16 Записывает в DisplayName значение LOCTEXT("DMXPixelMappingActorFactoryDisplayName", "Pixel Mapping Actor")
17 Записывает в NewActorClass значение ADMXPixelMappingActor::StaticClass()
```

<a id="sym-871563"></a>

## UDMXPixelMappingActorFactory::CanCreateActorFrom

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Factories/DMXPixelMappingActorFactory.cpp, строка 20 · function

```
bool UDMXPixelMappingActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 20–32

```
22 Если (AssetData.IsValid())
24   Объявляет — const UClass* AssetClass = AssetData.GetClass();
25   Если (AssetClass && AssetClass == UDMXPixelMapping::StaticClass())
27     Возвращает true
31 Возвращает false
```

<a id="sym-871564"></a>

## UDMXPixelMappingActorFactory::SpawnActor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Factories/DMXPixelMappingActorFactory.cpp, строка 34 · function

```
AActor * UDMXPixelMappingActorFactory::SpawnActor(UObject * Asset,ULevel * InLevel,const FTransform & Transform,const FActorSpawnParameters & InSpawnParams)
```

AST · строки 34–76

```
36 Объявляет — UDMXPixelMapping* PixelMapping = Cast<UDMXPixelMapping>(Asset);
37 Если (!PixelMapping)
39   Возвращает nullptr
42 Если (InSpawnParams.ObjectFlags & RF_Transient)
45   Объявляет — FActorSpawnParameters SpawnInfo(InSpawnParams);
46   Записывает в SpawnInfo.OverrideLevel значение InLevel
47   Объявляет — AStaticMeshActor* DragActor = Cast<AStaticMeshActor>(InLevel->GetWorld()->SpawnActor(AStaticMeshActor::StaticClass(), &Transform, SpawnInfo));
48   Вызывает DragActor->GetStaticMeshComponent()->SetStaticMesh(Cast< UStaticMesh >(FSoftObjectPath(TEXT("StaticMesh'/Engine/EditorMeshes/EditorSphere.EditorSphere'")).TryLoad()))
49   Вызывает DragActor->SetActorScale3D(FVector(0.1f))
51   Возвращает DragActor
53 Иначе
55   Если (!InLevel)
57     Возвращает nullptr
60   Объявляет — UWorld* World = InLevel->GetWorld();
61   Если (!World)
63     Возвращает nullptr
66   Объявляет — ADMXPixelMappingActor* PixelMappingActor = World->SpawnActor<ADMXPixelMappingActor>(ADMXPixelMappingActor::StaticClass());
67   Если (PixelMappingActor)
69     Вызывает PixelMappingActor->SetPixelMapping(PixelMapping)
71     Возвращает PixelMappingActor
75 Возвращает nullptr
```

<a id="sym-871565"></a>

## UDMXPixelMappingActorFactory::UDMXPixelMappingActorFactory

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Factories/DMXPixelMappingActorFactory.h, строка 23 · prototype

```
UDMXPixelMappingActorFactory::UDMXPixelMappingActorFactory()
```

[Разбор связанной реализации](symbols-0872.md#sym-871562)

Комментарий исходника

```
Constructor
```

<a id="sym-871566"></a>

## UDMXPixelMappingActorFactory::CanCreateActorFrom

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Factories/DMXPixelMappingActorFactory.h, строка 26 · prototype

```
bool UDMXPixelMappingActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0872.md#sym-871563)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-871567"></a>

## UDMXPixelMappingActorFactory::SpawnActor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Factories/DMXPixelMappingActorFactory.h, строка 27 · prototype

```
AActor * UDMXPixelMappingActorFactory::SpawnActor(UObject * Asset,ULevel * InLevel,const FTransform & Transform,const FActorSpawnParameters & InSpawnParams)
```

[Разбор связанной реализации](symbols-0872.md#sym-871564)

<a id="sym-871568"></a>

## UDMXPixelMappingFactoryNew::UDMXPixelMappingFactoryNew

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Factories/DMXPixelMappingFactoryNew.cpp, строка 13 · function

```
UDMXPixelMappingFactoryNew::UDMXPixelMappingFactoryNew()
```

AST · строки 13–25

```
18 Записывает в SupportedClass значение UDMXPixelMapping::StaticClass()
21 Записывает в bCreateNew значение true
24 Записывает в bEditAfterNew значение true
```

<a id="sym-871569"></a>

## UDMXPixelMappingFactoryNew::FactoryCreateNew

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Factories/DMXPixelMappingFactoryNew.cpp, строка 27 · function

```
UObject * UDMXPixelMappingFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 27–41

```
29 Вызывает check(Class->IsChildOf(UDMXPixelMapping::StaticClass()))
30 Вызывает ensure(0 != (RF_Public & Flags))
32 Объявляет — UDMXPixelMapping* DMXPixelMapping = NewObject<UDMXPixelMapping>(InParent, Class, Name, Flags);
35 Вызывает DMXPixelMapping->CreateOrLoadObjects()
38 Вызывает FDMXPixelMappingEditorUtils::AddRenderer(DMXPixelMapping)
40 Возвращает DMXPixelMapping
```

<a id="sym-871570"></a>

## UDMXPixelMappingFactoryNew::GetDisplayName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Factories/DMXPixelMappingFactoryNew.cpp, строка 43 · function

```
FText UDMXPixelMappingFactoryNew::GetDisplayName() const
```

AST · строки 43–56

```
46 Если (UClass* LocalSupportedClass = GetSupportedClass())
48   Если (const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(LocalSupportedClass))
50     Возвращает AssetDefinition->GetAssetDisplayName()
55 Возвращает FText()
```

<a id="sym-871571"></a>

## UDMXPixelMappingFactoryNew::GetMenuCategories

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Factories/DMXPixelMappingFactoryNew.cpp, строка 58 · function

```
uint32 UDMXPixelMappingFactoryNew::GetMenuCategories() const
```

AST · строки 58–61

```
60 Возвращает uint32(FDMXPixelMappingEditorModule::GetAssetCategory())
```

<a id="sym-871572"></a>

## UDMXPixelMappingFactoryNew::UDMXPixelMappingFactoryNew

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Factories/DMXPixelMappingFactoryNew.h, строка 15 · prototype

```
UDMXPixelMappingFactoryNew::UDMXPixelMappingFactoryNew()
```

[Разбор связанной реализации](symbols-0872.md#sym-871568)

<a id="sym-871573"></a>

## UDMXPixelMappingFactoryNew::FactoryCreateNew

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Factories/DMXPixelMappingFactoryNew.h, строка 19 · prototype

```
UObject * UDMXPixelMappingFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0872.md#sym-871569)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-871574"></a>

## UDMXPixelMappingFactoryNew::GetDisplayName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Factories/DMXPixelMappingFactoryNew.h, строка 20 · prototype

```
FText UDMXPixelMappingFactoryNew::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871570)

<a id="sym-871575"></a>

## UDMXPixelMappingFactoryNew::GetMenuCategories

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Factories/DMXPixelMappingFactoryNew.h, строка 21 · prototype

```
uint32 UDMXPixelMappingFactoryNew::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871571)

<a id="sym-871576"></a>

## FDMXPixelMappingToolkit::FDMXPixelMappingToolkit

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 56 · function

```
FDMXPixelMappingToolkit::FDMXPixelMappingToolkit()
```

AST · строки 56–62

```
57 Инициализирует — : AnalyticsProvider("PixelMappingEditor")
59 Записывает в EditorSettingsDump значение TArray<uint8, TFixedAllocator<sizeof(UDMXPixelMappingEditorSettings)>>(reinterpret_cast<const uint8*>(GetDefault<UDMXPixelMappingEditorSettings>()), (int32)sizeof(UDMXPixelMappingEditorSettings))
61 Записывает в Selection значение NewObject<UDMXPixelMappingToolkitSelection>(GetTransientPackage(), NAME_None, RF_Transactional)
```

<a id="sym-871577"></a>

## FDMXPixelMappingToolkit::~FDMXPixelMappingToolkit

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 64 · function

```
FDMXPixelMappingToolkit::~FDMXPixelMappingToolkit()
```

AST · строки 64–71

```
67 Если (IsPlayingDMX())
69   Вызывает StopPlayingDMX()
```

<a id="sym-871578"></a>

## FDMXPixelMappingToolkit::InitPixelMappingEditor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 73 · function

```
void FDMXPixelMappingToolkit::InitPixelMappingEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UDMXPixelMapping * InDMXPixelMapping)
```

AST с фрагментами · строки 73–206

```
75 Вызывает check(InDMXPixelMapping)
78 Если (InDMXPixelMapping->GetLinkerCustomVersion(FDMXPixelMappingMainStreamObjectVersion::GUID) < FDMXPixelMappingMainStreamObjectVersion::PerPixelMappingResetDMXMode)
80   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InDMXPixelMapping->SetResetDMXMode(GetDefault<UDMXPixelMappingEditorSettings>()->EditorResetDMXMode);
82   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
85 Вызывает InDMXPixelMapping->DestroyInvalidComponents()
88 Вызывает InDMXPixelMapping->CreateOrLoadObjects()
91 Вызывает UDMXPixelMappingBaseComponent::GetOnComponentAdded().AddSP(this, &FDMXPixelMappingToolkit::OnComponentAddedOrRemoved)
92 Вызывает UDMXPixelMappingBaseComponent::GetOnComponentRemoved().AddSP(this, &FDMXPixelMappingToolkit::OnComponentAddedOrRemoved)
93 Вызывает UDMXPixelMappingBaseComponent::GetOnComponentRenamed().AddSP(this, &FDMXPixelMappingToolkit::OnComponentRenamed)
95 Вызывает SetupCommands()
97 Вызывает CreateInternalViews()
99 Объявляет — TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_PixelMapping_Layout_2.0") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(.25f) ->Split ( FTabManager::NewStack() ->AddTab(DMXLibraryViewTabID, ETabState::OpenedTab) ->SetSizeCoefficient(.382f) ) ->Split ( FTabManager::NewStack() ->AddTab(HierarchyViewTabID, ETabState::OpenedTab) ->SetSizeCoefficient(.618f) ) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(.5f) ->Split ( FTabManager::NewStack() ->AddTab(DesignerViewTabID, ETabState::OpenedTab) ->SetSizeCoefficient(.75f) ) ->Split ( FTabManager::NewStack() ->AddTab(PreviewViewTabID, ETabState::OpenedTab) ->SetSizeCoefficient(.25f) ) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(.25f) ->Split ( FTabManager::NewStack() ->AddTab(DetailsViewTabID, ETabState::OpenedTab) ->SetSizeCoefficient(.618f) ) ->Split ( FTabManager::NewStack() ->AddTab(LayoutViewTabID, ETabState::OpenedTab) ->SetSizeCoefficient(.382f) ) ) ) );
164 Объявляет — constexpr bool bCreateDefaultStandaloneMenu = true;
165 Объявляет — constexpr bool bCreateDefaultToolbar = true;
166 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, FDMXPixelMappingEditorModule::DMXPixelMappingEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, InDMXPixelMapping)
170 Вызывает ExtendToolbar()
171 Вызывает RegenerateMenusAndToolbars()
174 Если (UDMXPixelMappingRootComponent* RootComponent = InDMXPixelMapping->GetRootComponent())
176   Объявляет — UDMXPixelMappingBaseComponent* const* FirstRendererComponentPtr = Algo::FindByPredicate(InDMXPixelMapping->GetRootComponent()->GetChildren(), [](UDMXPixelMappingBaseComponent* Component) { return Component && Component->GetClass() == UDMXPixelMappingRendererComponent::StaticClass(); });
180   Если (FirstRendererComponentPtr)
182     Объявляет — UDMXPixelMappingBaseComponent* const* FirstFixtureGroupComponentPtr = Algo::FindByPredicate((*FirstRendererComponentPtr)->GetChildren(), [](UDMXPixelMappingBaseComponent* Component) { return Component && Component->GetClass() == UDMXPixelMappingFixtureGroupComponent::StaticClass(); });
187     Если (UDMXPixelMappingBaseComponent* const* ComponentToSelectPtr = FirstFixtureGroupComponentPtr ? FirstFixtureGroupComponentPtr : FirstRendererComponentPtr)
191       Объявляет — const FDMXPixelMappingComponentReference ComponentReference(StaticCastSharedRef<FDMXPixelMappingToolkit>(AsShared()), *ComponentToSelectPtr);
192       Вызывает SelectComponents(TSet<FDMXPixelMappingComponentReference>({ ComponentReference }))
198 Вызывает HierarchyView->RequestRefresh()
201 Объявляет — const UDMXPixelMappingEditorSettings* EditorSettings = GetDefault<UDMXPixelMappingEditorSettings>();
202 Записывает в InDMXPixelMapping->bEditorScaleChildrenWithParent значение EditorSettings->DesignerSettings.bScaleChildrenWithParent
205 Вызывает UPackage::PreSavePackageWithContextEvent.AddSP(this, &FDMXPixelMappingToolkit::PreSavePackage)
```

<a id="sym-871579"></a>

## FDMXPixelMappingToolkit::InitPixelMappingEditor::__anonb341a55e0102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 177 · function

```
FDMXPixelMappingToolkit::InitPixelMappingEditor::__anonb341a55e0102(UDMXPixelMappingBaseComponent* Component)
```

Лямбда AST · строки 177–179

```
176 Захват лямбды — []
178 Возвращает Component && Component->GetClass() == UDMXPixelMappingRendererComponent::StaticClass()
```

<a id="sym-871580"></a>

## FDMXPixelMappingToolkit::InitPixelMappingEditor::__anonb341a55e0202

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 183 · function

```
FDMXPixelMappingToolkit::InitPixelMappingEditor::__anonb341a55e0202(UDMXPixelMappingBaseComponent* Component)
```

Лямбда AST · строки 183–185

```
182 Захват лямбды — []
184 Возвращает Component && Component->GetClass() == UDMXPixelMappingFixtureGroupComponent::StaticClass()
```

<a id="sym-871581"></a>

## FDMXPixelMappingToolkit::RegisterTabSpawners

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 208 · function

```
void FDMXPixelMappingToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 208–244

```
210 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_TextureEditor", "DMX Pixel Mapping Editor"))
211 Объявляет — TSharedRef<FWorkspaceItem> WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
213 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
215 Вызывает InTabManager->RegisterTabSpawner(DMXLibraryViewTabID, FOnSpawnTab::CreateSP(this, &FDMXPixelMappingToolkit::SpawnTab_DMXLibraryView)) .SetDisplayName(LOCTEXT("Tab_DMXLibraryView", "DMX Library")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FDMXPixelMappingEditorStyle::Get().GetStyleSetName(), "ClassIcon.DMXPixelMapping"))
220 Вызывает InTabManager->RegisterTabSpawner(HierarchyViewTabID, FOnSpawnTab::CreateSP(this, &FDMXPixelMappingToolkit::SpawnTab_HierarchyView)) .SetDisplayName(LOCTEXT("Tab_HierarchyView", "Hierarchy")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Kismet.Tabs.Components"))
225 Вызывает InTabManager->RegisterTabSpawner(DesignerViewTabID, FOnSpawnTab::CreateSP(this, &FDMXPixelMappingToolkit::SpawnTab_DesignerView)) .SetDisplayName(LOCTEXT("Tab_DesignerView", "Designer")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"))
230 Вызывает InTabManager->RegisterTabSpawner(PreviewViewTabID, FOnSpawnTab::CreateSP(this, &FDMXPixelMappingToolkit::SpawnTab_PreviewView)) .SetDisplayName(LOCTEXT("Tab_PreviewView", "Preview")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FDMXPixelMappingEditorStyle::Get().GetStyleSetName(), "Icons.Preview"))
235 Вызывает InTabManager->RegisterTabSpawner(DetailsViewTabID, FOnSpawnTab::CreateSP(this, &FDMXPixelMappingToolkit::SpawnTab_DetailsView)) .SetDisplayName(LOCTEXT("Tab_DetailsView", "Details")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Details"))
240 Вызывает InTabManager->RegisterTabSpawner(LayoutViewTabID, FOnSpawnTab::CreateSP(this, &FDMXPixelMappingToolkit::SpawnTab_LayoutView)) .SetDisplayName(LOCTEXT("Tab_LayoutView", "Layout")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Layout"))
```

<a id="sym-871582"></a>

## FDMXPixelMappingToolkit::UnregisterTabSpawners

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 246 · function

```
void FDMXPixelMappingToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 246–255

```
248 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
250 Вызывает InTabManager->UnregisterTabSpawner(HierarchyViewTabID)
251 Вызывает InTabManager->UnregisterTabSpawner(DesignerViewTabID)
252 Вызывает InTabManager->UnregisterTabSpawner(PreviewViewTabID)
253 Вызывает InTabManager->UnregisterTabSpawner(DetailsViewTabID)
254 Вызывает InTabManager->UnregisterTabSpawner(LayoutViewTabID)
```

<a id="sym-871583"></a>

## FDMXPixelMappingToolkit::GetBaseToolkitName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 257 · function

```
FText FDMXPixelMappingToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "DMX Pixel Mapping". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает LOCTEXT("AppLabel", "DMX Pixel Mapping")
```

<a id="sym-871584"></a>

## FDMXPixelMappingToolkit::GetToolkitFName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 262 · function

```
FName FDMXPixelMappingToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "DMX Pixel Mapping". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает FName("DMX Pixel Mapping")
```

<a id="sym-871585"></a>

## FDMXPixelMappingToolkit::GetWorldCentricTabPrefix

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 267 · function

```
FString FDMXPixelMappingToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 267–270

```
269 Возвращает LOCTEXT("WorldCentricTabPrefix", "DMX Pixel Mapping ").ToString()
```

<a id="sym-871586"></a>

## FDMXPixelMappingToolkit::Tick

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 272 · function

```
void FDMXPixelMappingToolkit::Tick(float DeltaTime)
```

AST · строки 272–300

```
274 Объявляет — UDMXPixelMapping* PixelMapping = GetDMXPixelMapping();
275 Если (!PixelMapping)
277   Завершает вызов без значения
280 Объявляет — UDMXPixelMappingRootComponent* RootComponent = PixelMapping->RootComponent;
281 Если (!ensure(RootComponent))
283   Завершает вызов без значения
287 Вызывает RootComponent->Render()
290 Если (FMemory::Memcmp(EditorSettingsDump.GetData(), GetDefault<UDMXPixelMappingEditorSettings>(), sizeof(UDMXPixelMappingEditorSettings)) != 0)
292   Объявляет — UDMXPixelMappingEditorSettings* EditorSettings = GetMutableDefault<UDMXPixelMappingEditorSettings>();
293   Вызывает EditorSettings->OnEditorSettingsChanged.Broadcast()
295   Записывает в EditorSettingsDump значение TArray<uint8, TFixedAllocator<sizeof(UDMXPixelMappingEditorSettings)>>(reinterpret_cast<const uint8*>(GetDefault<UDMXPixelMappingEditorSettings>()), (int32)sizeof(UDMXPixelMappingEditorSettings))
298   Записывает в PixelMapping->bEditorScaleChildrenWithParent значение EditorSettings->DesignerSettings.bScaleChildrenWithParent
```

<a id="sym-871587"></a>

## FDMXPixelMappingToolkit::GetStatId

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 302 · function

```
TStatId FDMXPixelMappingToolkit::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FDMXPixelMappingToolkit, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 302–305

```
304 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FDMXPixelMappingToolkit, STATGROUP_Tickables)
```

<a id="sym-871588"></a>

## FDMXPixelMappingToolkit::GetDMXPixelMapping

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 307 · function

```
UDMXPixelMapping * FDMXPixelMappingToolkit::GetDMXPixelMapping() const
```

AST · строки 307–310

```
309 Возвращает HasEditingObject() ? Cast<UDMXPixelMapping>(GetEditingObject()) : nullptr
```

<a id="sym-871589"></a>

## FDMXPixelMappingToolkit::GetReferenceFromComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 312 · function

```
FDMXPixelMappingComponentReference FDMXPixelMappingToolkit::GetReferenceFromComponent(UDMXPixelMappingBaseComponent * InComponent)
```

AST · строки 312–315

```
314 Возвращает FDMXPixelMappingComponentReference(SharedThis(this), InComponent)
```

<a id="sym-871590"></a>

## FDMXPixelMappingToolkit::GetActiveRendererComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 317 · function

```
UDMXPixelMappingRendererComponent * FDMXPixelMappingToolkit::GetActiveRendererComponent() const
```

AST · строки 317–322

```
319 Вызывает checkf(Selection, TEXT("Unexpected invalid selection object in pixel mapping toolkit."))
321 Возвращает Selection->ActiveRendererComponent.Get()
```

<a id="sym-871591"></a>

## FDMXPixelMappingToolkit::SetActiveRenderComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 324 · function

```
void FDMXPixelMappingToolkit::SetActiveRenderComponent(UDMXPixelMappingRendererComponent * InComponent)
```

AST · строки 324–330

```
326 Вызывает checkf(Selection, TEXT("Unexpected invalid selection object in pixel mapping toolkit."))
328 Вызывает Selection->Modify()
329 Записывает в Selection->ActiveRendererComponent значение InComponent
```

<a id="sym-871592"></a>

## FDMXPixelMappingToolkit::MakeComponentArray

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 333 · function

```
TArray<ComponentType> FDMXPixelMappingToolkit::MakeComponentArray(const TSet<FDMXPixelMappingComponentReference> & Components) const
```

AST · строки 333–343

```
335 Объявляет — TArray<ComponentType> Result;
336 Перебор — for (const FDMXPixelMappingComponentReference& Component : Components)
338   Если (ComponentType* CastedComponent = Cast<ComponentType>(Component))
340     Вызывает Result.Add(CastedComponent)
```

<a id="sym-871593"></a>

## FDMXPixelMappingToolkit::SelectComponents

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 345 · function

```
void FDMXPixelMappingToolkit::SelectComponents(const TSet<FDMXPixelMappingComponentReference> & InSelectedComponents)
```

AST · строки 345–398

```
347 Вызывает checkf(Selection, TEXT("Unexpected invalid selection object in pixel mapping toolkit."))
350 Вызывает Selection->Modify()
351 Вызывает Selection->Components.Reset()
352 Вызывает ActiveOutputComponents.Reset()
354 Вызывает Selection->Components.Append(InSelectedComponents)
356 Перебор — for (const FDMXPixelMappingComponentReference& ComponentReference : Selection->Components)
358   Если (UDMXPixelMappingRootComponent* RootComponent = Cast<UDMXPixelMappingRootComponent>(ComponentReference.GetComponent()))
360     Переходит к следующей итерации — continue;
362   Иначе
362     Если (UDMXPixelMappingRendererComponent* RendererComponent = Cast<UDMXPixelMappingRendererComponent>(ComponentReference.GetComponent()))
364       Вызывает SetActiveRenderComponent(RendererComponent)
366     Иначе
368       Если (UDMXPixelMappingRendererComponent* RendererComponentParent = ComponentReference.GetComponent() ? ComponentReference.GetComponent()->GetFirstParentByClass<UDMXPixelMappingRendererComponent>(ComponentReference.GetComponent()) : nullptr)
370         Вызывает SetActiveRenderComponent(RendererComponentParent)
374   Если (UDMXPixelMappingOutputComponent* OutputComponent = Cast<UDMXPixelMappingOutputComponent>(ComponentReference.GetComponent()))
376     Вызывает ActiveOutputComponents.Add(OutputComponent)
381 Объявляет — TArray<UDMXPixelMappingOutputComponent*> SelectedOutputComponents;
382 Вызывает Algo::TransformIf(Selection->Components, SelectedOutputComponents, [](const FDMXPixelMappingComponentReference& ComponentReference) { return ComponentReference.GetComponent() && ComponentReference.GetComponent()->IsA(UDMXPixelMappingOutputComponent::StaticClass()); }, [](const FDMXPixelMappingComponentReference& ComponentReference) { return CastChecked<UDMXPixelMappingOutputComponent>(ComponentReference.GetComponent()); })
391 Вызывает Algo::SortBy(SelectedOutputComponents, &UDMXPixelMappingOutputComponent::GetZOrder)
392 Перебор — for (UDMXPixelMappingOutputComponent* SelectedComponent : SelectedOutputComponents)
394   Вызывает SelectedComponent->ZOrderTopmost()
397 Вызывает OnSelectedComponentsChangedDelegate.Broadcast()
```

<a id="sym-871594"></a>

## FDMXPixelMappingToolkit::SelectComponents::__anonb341a55e0302

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 384 · function

```
FDMXPixelMappingToolkit::SelectComponents::__anonb341a55e0302(const FDMXPixelMappingComponentReference& ComponentReference)
```

Лямбда AST · строки 384–386

```
383 Захват лямбды — []
385 Возвращает ComponentReference.GetComponent() && ComponentReference.GetComponent()->IsA(UDMXPixelMappingOutputComponent::StaticClass())
```

<a id="sym-871595"></a>

## FDMXPixelMappingToolkit::SelectComponents::__anonb341a55e0402

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 388 · function

```
FDMXPixelMappingToolkit::SelectComponents::__anonb341a55e0402(const FDMXPixelMappingComponentReference& ComponentReference)
```

Лямбда AST · строки 388–390

```
387 Захват лямбды — []
389 Возвращает CastChecked<UDMXPixelMappingOutputComponent>(ComponentReference.GetComponent())
```

<a id="sym-871596"></a>

## FDMXPixelMappingToolkit::IsComponentSelected

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 400 · function

```
bool FDMXPixelMappingToolkit::IsComponentSelected(UDMXPixelMappingBaseComponent * Component) const
```

AST · строки 400–410

```
402 Перебор — for (const FDMXPixelMappingComponentReference& ComponentReference : Selection->Components)
404   Если (Component && Component == ComponentReference.GetComponent())
406     Возвращает true
409 Возвращает false
```

<a id="sym-871597"></a>

## FDMXPixelMappingToolkit::AddRenderer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 412 · function

```
void FDMXPixelMappingToolkit::AddRenderer()
```

AST · строки 412–429

```
414 Объявляет — UDMXPixelMapping* PixelMapping = GetDMXPixelMapping();
415 Объявляет — UDMXPixelMappingRootComponent* RootComponent = PixelMapping ? PixelMapping->GetRootComponent() : nullptr;
416 Если (RootComponent)
418   Объявляет — const FScopedTransaction AddMappingTransaction(LOCTEXT("AddMappingTransaction", "Add Mapping to Pixel Mapping"));
420   Вызывает RootComponent->PreEditChange(UDMXPixelMappingBaseComponent::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDMXPixelMappingBaseComponent, Children)))
421   Объявляет — UDMXPixelMappingRendererComponent* NewRendererComponent = FDMXPixelMappingEditorUtils::AddRenderer(PixelMapping);
422   Вызывает RootComponent->PostEditChange()
424   Вызывает SetActiveRenderComponent(NewRendererComponent)
426   Объявляет — const FDMXPixelMappingComponentReference ComponentReference(StaticCastSharedRef<FDMXPixelMappingToolkit>(AsShared()), NewRendererComponent);
427   Вызывает SelectComponents({ ComponentReference } )
```

<a id="sym-871598"></a>

## FDMXPixelMappingToolkit::PlayDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 431 · function

```
void FDMXPixelMappingToolkit::PlayDMX()
```

AST · строки 431–438

```
433 Объявляет — UDMXPixelMapping* PixelMapping = GetDMXPixelMapping();
434 Если (PixelMapping)
436   Вызывает PixelMapping->StartSendingDMX()
```

<a id="sym-871599"></a>

## FDMXPixelMappingToolkit::PauseDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 440 · function

```
void FDMXPixelMappingToolkit::PauseDMX()
```

AST · строки 440–447

```
442 Объявляет — UDMXPixelMapping* PixelMapping = GetDMXPixelMapping();
443 Если (PixelMapping)
445   Вызывает PixelMapping->PauseSendingDMX()
```

<a id="sym-871600"></a>

## FDMXPixelMappingToolkit::StopPlayingDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 449 · function

```
void FDMXPixelMappingToolkit::StopPlayingDMX()
```

AST · строки 449–456

```
451 Объявляет — UDMXPixelMapping* PixelMapping = GetDMXPixelMapping();
452 Если (PixelMapping)
454   Вызывает PixelMapping->StopSendingDMX()
```

<a id="sym-871601"></a>

## FDMXPixelMappingToolkit::TogglePlayPauseDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 458 · function

```
void FDMXPixelMappingToolkit::TogglePlayPauseDMX()
```

AST · строки 458–469

```
460 Объявляет — UDMXPixelMapping* PixelMapping = GetDMXPixelMapping();
461 Если (PixelMapping && PixelMapping->IsSendingDMX())
463   Вызывает PixelMapping->PauseSendingDMX()
465 Иначе
465   Если (PixelMapping)
467     Вызывает PixelMapping->StartSendingDMX()
```

<a id="sym-871602"></a>

## FDMXPixelMappingToolkit::TogglePlayStopDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 471 · function

```
void FDMXPixelMappingToolkit::TogglePlayStopDMX()
```

AST · строки 471–482

```
473 Объявляет — UDMXPixelMapping* PixelMapping = GetDMXPixelMapping();
474 Если (PixelMapping && PixelMapping->IsSendingDMX())
476   Вызывает PixelMapping->StopSendingDMX()
478 Иначе
478   Если (PixelMapping)
480     Вызывает PixelMapping->StartSendingDMX()
```

<a id="sym-871603"></a>

## FDMXPixelMappingToolkit::SetEditorResetDMXMode

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 484 · function

```
void FDMXPixelMappingToolkit::SetEditorResetDMXMode(EDMXPixelMappingResetDMXMode NewMode)
```

AST · строки 484–490

```
486 Если (UDMXPixelMapping* PixelMapping = GetDMXPixelMapping())
488   Вызывает PixelMapping->SetResetDMXMode(NewMode)
```

<a id="sym-871604"></a>

## FDMXPixelMappingToolkit::UpdateBlueprintNodes

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 492 · function

```
void FDMXPixelMappingToolkit::UpdateBlueprintNodes() const
```

AST · строки 492–501

```
494 Если (UDMXPixelMapping* PixelMapping = GetDMXPixelMapping())
496   Цикл — for (TObjectIterator<UK2Node_PixelMappingBaseComponent> It(RF_Transient | RF_ClassDefaultObject, /** bIncludeDerivedClasses */ true, /** InternalExcludeFlags */ EInternalObjectFlags::Garbage); It; ++It)
498     Вызывает It->OnPixelMappingChanged(PixelMapping)
```

<a id="sym-871605"></a>

## FDMXPixelMappingToolkit::SaveThumbnailImage

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 503 · function

```
void FDMXPixelMappingToolkit::SaveThumbnailImage()
```

AST · строки 503–571

```
505 Объявляет — UDMXPixelMapping* PixelMapping = GetDMXPixelMapping();
506 Объявляет — UDMXPixelMappingRendererComponent* RendererComponent = GetActiveRendererComponent();
507 Если (!PixelMapping || !RendererComponent)
509   Завершает вызов без значения
513 Объявляет — UTexture* InputTexture = RendererComponent ? RendererComponent->GetRenderedInputTexture() : nullptr;
514 Если (InputTexture)
516   Вызывает InputTexture->WaitForPendingInitOrStreaming()
520 Объявляет — using namespace UE::DMXPixelMapping::Rendering;
521 Объявляет — const TArray<TSharedRef<FPixelMapRenderElement>> RenderElements = RendererComponent->GetPixelMapRenderElements();
523 Объявляет — const bool bIsEmptyMapping = !InputTexture || !InputTexture->GetResource() || RenderElements.IsEmpty();
524 Если (bIsEmptyMapping)
526   Записывает в PixelMapping->ThumbnailImage значение nullptr
527   Завершает вызов без значения
531 Объявляет — UTextureRenderTarget2D* RenderTarget = NewObject<UTextureRenderTarget2D>();
533 Объявляет — constexpr uint32 ThumbnailSize = 64;
534 Вызывает RenderTarget->InitAutoFormat(ThumbnailSize, ThumbnailSize)
536 Объявляет — constexpr FHitProxyConsumer* HitProxyConsumer = nullptr;
537 Объявляет — FCanvas Canvas(RenderTarget->GameThread_GetRenderTargetResource(), HitProxyConsumer, FGameTime(), GMaxRHIFeatureLevel);
538 Вызывает Canvas.Clear(FColor::Black)
540 Если (!InputTexture || !InputTexture->GetResource())
542   Завершает вызов без значения
545 Перебор — for (const TSharedRef<FPixelMapRenderElement>& Element : RenderElements)
547   Объявляет — const FVector2D UV = Element->GetParameters().UV;
548   Объявляет — const FVector2D UVSize = Element->GetParameters().UVSize;
550   Объявляет — constexpr uint32 Margin = 12;
551   Объявляет — constexpr uint32 ThumbnailSizeWithoutMargin = ThumbnailSize - Margin * 2.f;
552   Объявляет — const FVector2D NormalizedMargin = FVector2D(Margin) / FVector2D(ThumbnailSize);
554   Объявляет — const FVector2D Position = FVector2D(Margin) + UV * FIntPoint(ThumbnailSizeWithoutMargin, ThumbnailSizeWithoutMargin);
555   Объявляет — const FVector2D Size = UVSize * FVector2D(ThumbnailSizeWithoutMargin, ThumbnailSizeWithoutMargin);
557   Объявляет — FCanvasTileItem TileItem(Position, Size, Element->GetColor());
558   Записывает в TileItem.BlendMode значение ESimpleElementBlendMode::SE_BLEND_MAX
559   Записывает в TileItem.PivotPoint значение FVector2D(0.5, 0.5)
560   Записывает в TileItem.Rotation значение FRotator(0.0, Element->GetParameters().Rotation, 0.0)
561   Вызывает Canvas.DrawItem(TileItem)
563 Вызывает Canvas.Flush_GameThread()
566 Если (IsValid(RenderTarget))
568   Записывает в PixelMapping->ThumbnailImage значение NewObject<UTexture2D>(PixelMapping)
569   Вызывает RenderTarget->UpdateTexture(PixelMapping->ThumbnailImage)
```

<a id="sym-871606"></a>

## FDMXPixelMappingToolkit::CreateComponentsFromTemplates

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 573 · function

```
TArray<UDMXPixelMappingBaseComponent * > FDMXPixelMappingToolkit::CreateComponentsFromTemplates(UDMXPixelMappingRootComponent * RootComponent,UDMXPixelMappingBaseComponent * Target,const TArray<TSharedPtr<FDMXPixelMappingComponentTemplate>> & Templates)
```

AST · строки 573–627

```
575 Объявляет — TArray<UDMXPixelMappingBaseComponent*> NewComponents;
576 Если (Templates.Num() > 0)
578   Объявляет — TGuardValue Guard(bAddingComponents, true);
580   Если (ensureMsgf(RootComponent && Target, TEXT("Tried to create components from template but RootComponent or Target were invalid.")))
582     Объявляет — const float NumSteps = Templates.Num();
583     Объявляет — FScopedSlowTask Task(NumSteps, LOCTEXT("CreateComponentsFromTemplatesSlowTask", "Creating Components..."));
584     Вызывает Task.MakeDialogDelayed(.5f)
586     Перебор — for (const TSharedPtr<FDMXPixelMappingComponentTemplate>& Template : Templates)
588       Вызывает Task.EnterProgressFrame()
590       Если (UDMXPixelMappingBaseComponent* NewComponent = Template->CreateComponent<UDMXPixelMappingBaseComponent>(RootComponent))
592         Вызывает NewComponents.Add(NewComponent)
594         Вызывает Target->Modify()
595         Вызывает NewComponent->Modify()
597         Вызывает Target->AddChild(NewComponent)
600         Объявляет — UDMXPixelMappingOutputComponent* NewOutputComponent = Cast<UDMXPixelMappingOutputComponent>(NewComponent);
601         Объявляет — const UDMXPixelMappingOutputComponent* ParentOutputComponent = NewOutputComponent ? Cast<UDMXPixelMappingOutputComponent>(NewOutputComponent->GetParent()) : nullptr;
602         Объявляет — const UDMXPixelMappingFixtureGroupComponent* GroupComponent = ParentOutputComponent ? Cast<UDMXPixelMappingFixtureGroupComponent>(ParentOutputComponent) : nullptr;
603         Объявляет — const UDMXLibrary* DMXLibrary = GroupComponent ? GroupComponent->DMXLibrary.Get() : nullptr;
604         Если (NewOutputComponent && GroupComponent && DMXLibrary)
606           Объявляет — const TArray<UDMXEntityFixturePatch*> FixturePatches = DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
607           Объявляет — const int32 Columns = FMath::RoundFromZero(FMath::Sqrt((float)FixturePatches.Num()));
608           Объявляет — const int32 Rows = FMath::RoundFromZero((float)FixturePatches.Num() / Columns);
609           Объявляет — const FVector2D Size = FVector2D(GroupComponent->GetSize().X / Columns, GroupComponent->GetSize().Y / Rows);
611           Вызывает NewOutputComponent->SetSize(Size)
615         Если (NewOutputComponent && ParentOutputComponent)
617           Вызывает NewOutputComponent->SetRotation(ParentOutputComponent->GetRotation())
623   Вызывает UpdateBlueprintNodes()
626 Возвращает NewComponents
```

<a id="sym-871607"></a>

## FDMXPixelMappingToolkit::DeleteSelectedComponents

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 629 · function

```
void FDMXPixelMappingToolkit::DeleteSelectedComponents()
```

AST · строки 629–673

```
631 Вызывает checkf(Selection, TEXT("Unexpected invalid selection object in pixel mapping toolkit."))
633 Если (Selection->Components.IsEmpty())
635   Завершает вызов без значения
638 Объявляет — TGuardValue Guard(bRemovingComponents, true);
640 Объявляет — TSet<FDMXPixelMappingComponentReference> ParentComponentReferences;
641 Перебор — for (const FDMXPixelMappingComponentReference& SelectedComponentReference : Selection->Components)
643   Объявляет — UDMXPixelMappingBaseComponent* SelectedComponent = SelectedComponentReference.GetComponent();
644   Если (SelectedComponent)
646     Объявляет — constexpr bool bModifyChildrenRecursively = true;
647     Вызывает SelectedComponent->ForEachChild([](UDMXPixelMappingBaseComponent* ChildComponent) { ChildComponent->Modify(); }, bModifyChildrenRecursively)
652     Объявляет — UDMXPixelMappingBaseComponent* ParentComponent = SelectedComponent->GetParent();
653     Если (ParentComponent)
655       Вызывает ParentComponent->Modify()
656       Вызывает SelectedComponent->Modify()
658       Вызывает ParentComponent->RemoveChild(SelectedComponent)
660       Объявляет — const bool bParentComponentIsBeingRemoved = Algo::FindBy(Selection->Components, ParentComponent, &FDMXPixelMappingComponentReference::GetComponent) != nullptr;
661       Если (!bParentComponentIsBeingRemoved)
663         Вызывает ParentComponentReferences.Add(FDMXPixelMappingComponentReference(StaticCastSharedRef<FDMXPixelMappingToolkit>(AsShared()), ParentComponent))
670 Вызывает SelectComponents(ParentComponentReferences)
672 Вызывает UpdateBlueprintNodes()
```

<a id="sym-871608"></a>

## FDMXPixelMappingToolkit::DeleteSelectedComponents::__anonb341a55e0502

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 648 · function

```
FDMXPixelMappingToolkit::DeleteSelectedComponents::__anonb341a55e0502(UDMXPixelMappingBaseComponent* ChildComponent)
```

Лямбда AST · строки 648–650

```
647 Захват лямбды — []
649 Вызывает ChildComponent->Modify()
```

<a id="sym-871609"></a>

## FDMXPixelMappingToolkit::CanPerformCommandsOnGroup

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 675 · function

```
bool FDMXPixelMappingToolkit::CanPerformCommandsOnGroup() const
```

AST · строки 675–679

```
677 Объявляет — const UDMXPixelMappingFixtureGroupComponent* FixtureGroupComponent = GetFixtureGroupFromSelection();
678 Возвращает FixtureGroupComponent != nullptr
```

<a id="sym-871610"></a>

## FDMXPixelMappingToolkit::FlipGroup

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 681 · function

```
void FDMXPixelMappingToolkit::FlipGroup(EOrientation Orientation,bool bTransacted)
```

AST · строки 681–727

```
683 Если (!ensureMsgf(CanPerformCommandsOnGroup(), TEXT("Trying to flip cells without previously testing CanPerformCommandsOnGroup.")))
685   Завершает вызов без значения
688 Объявляет — UDMXPixelMappingFixtureGroupComponent* FixtureGroupComponent = GetFixtureGroupFromSelection();
689 Если (!FixtureGroupComponent)
691   Завершает вызов без значения
694 Объявляет — TSharedPtr<FScopedTransaction> FilpCellsTransaction;
695 Если (bTransacted)
697   Объявляет — const FText TransactionText = FText::Format(LOCTEXT("FilpCellsTransaction", "Flip Group {0}"), Orientation == EOrientation::Orient_Horizontal ? LOCTEXT("FlipHorizontalText", "Horizontally") : LOCTEXT("FlipVerticalText", "Vertically"));
701   Записывает в FilpCellsTransaction значение MakeShared<FScopedTransaction>(TransactionText)
704 Объявляет — const double RestoreRotation = FixtureGroupComponent->GetRotation();
705 Вызывает FixtureGroupComponent->SetRotation(0.0)
707 Объявляет — const FVector2D Center = FixtureGroupComponent->GetPosition() + FixtureGroupComponent->GetSize() / 2.f;
709 Объявляет — constexpr bool bRecursive = false;
710 Вызывает FixtureGroupComponent->ForEachChildOfClass<UDMXPixelMappingOutputComponent>([&Center, Orientation](UDMXPixelMappingOutputComponent* Child) { const FVector2D ChildPivotOffset = Child->GetSize() / 2.f; const FVector2D ChildCenter = Child->GetPosition() + Child->GetSize() / 2.f; const FVector2D NewPositionBothAxes = Center + Center - ChildCenter - ChildPivotOffset; if (Orientation == EOrientation::Orient_Horizontal) { Child->SetPosition(FVector2D(NewPositionBothAxes.X, Child->GetPosition().Y)); } else { Child->SetPosition(FVector2D(Child->GetPosition().X, NewPositionBothAxes.Y)); } }, bRecursive)
726 Вызывает FixtureGroupComponent->SetRotation(RestoreRotation)
```

<a id="sym-871611"></a>

## FDMXPixelMappingToolkit::FlipGroup::__anonb341a55e0602

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 711 · function

```
FDMXPixelMappingToolkit::FlipGroup::__anonb341a55e0602(UDMXPixelMappingOutputComponent* Child)
```

Лямбда AST · строки 711–723

```
710 Захват лямбды — [&Center, Orientation]
712 Объявляет — const FVector2D ChildPivotOffset = Child->GetSize() / 2.f;
713 Объявляет — const FVector2D ChildCenter = Child->GetPosition() + Child->GetSize() / 2.f;
714 Объявляет — const FVector2D NewPositionBothAxes = Center + Center - ChildCenter - ChildPivotOffset;
715 Если (Orientation == EOrientation::Orient_Horizontal)
717   Вызывает Child->SetPosition(FVector2D(NewPositionBothAxes.X, Child->GetPosition().Y))
719 Иначе
721   Вызывает Child->SetPosition(FVector2D(Child->GetPosition().X, NewPositionBothAxes.Y))
```

<a id="sym-871612"></a>

## FDMXPixelMappingToolkit::SizeGroupToTexture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 729 · function

```
void FDMXPixelMappingToolkit::SizeGroupToTexture(bool bTransacted)
```

AST · строки 729–764

```
731 Если (!ensureMsgf(CanPerformCommandsOnGroup(), TEXT("Trying to size selected component to texture without previously testing CanPerformCommandsOnGroup.")))
733   Завершает вызов без значения
736 Объявляет — UDMXPixelMappingFixtureGroupComponent* FixtureGroupComponent = GetFixtureGroupFromSelection();
737 Если (!FixtureGroupComponent)
739   Завершает вызов без значения
742 Объявляет — const UDMXPixelMappingRendererComponent* RendererComponent = GetActiveRendererComponent();
743 Если (!RendererComponent)
745   Завершает вызов без значения
748 Объявляет — const FVector2D TextureSize = RendererComponent->GetSize();
749 Если (TextureSize == FVector2D::ZeroVector)
751   Завершает вызов без значения
754 Объявляет — TSharedPtr<FScopedTransaction> SizeGroupToTextureTransaction;
755 Если (bTransacted)
757   Записывает в SizeGroupToTextureTransaction значение MakeShared<FScopedTransaction>(LOCTEXT("SizeGroupToTextureTransaction", "Size Group to Texture"))
760 Вызывает FixtureGroupComponent->Modify()
761 Вызывает FixtureGroupComponent->SetRotation(0.0)
762 Вызывает FixtureGroupComponent->SetPosition(FVector2D::ZeroVector)
763 Вызывает FixtureGroupComponent->SetSize(TextureSize)
```

<a id="sym-871613"></a>

## FDMXPixelMappingToolkit::SetTransformHandleMode

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 766 · function

```
void FDMXPixelMappingToolkit::SetTransformHandleMode(EDMXPixelMappingTransformHandleMode NewTransformHandleMode)
```

Выполняет присваивание TransformHandleMode из NewTransformHandleMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 766–769

```
768 Записывает в TransformHandleMode значение NewTransformHandleMode
```

<a id="sym-871614"></a>

## FDMXPixelMappingToolkit::ToggleGridSnapping

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 771 · function

```
void FDMXPixelMappingToolkit::ToggleGridSnapping()
```

AST · строки 771–780

```
773 Если (UDMXPixelMapping* PixelMapping = GetDMXPixelMapping())
775   Объявляет — const FScopedTransaction AddMappingTransaction(LOCTEXT("ToggleGridSnappingTransaction", "Toggle Grid Snapping"));
776   Вызывает PixelMapping->PreEditChange(UDMXPixelMapping::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDMXPixelMapping, bGridSnappingEnabled)))
777   Записывает в PixelMapping->bGridSnappingEnabled значение !PixelMapping->bGridSnappingEnabled
778   Вызывает PixelMapping->PostEditChange()
```

<a id="sym-871615"></a>

## FDMXPixelMappingToolkit::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 782 · function

```
void FDMXPixelMappingToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Selection. Сам вызов записан как отдельная инструкция.

AST · строки 782–785

```
784 Вызывает Collector.AddReferencedObject(Selection)
```

<a id="sym-871616"></a>

## FDMXPixelMappingToolkit::GetReferencerName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 787 · function

```
FString FDMXPixelMappingToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDMXPixelMappingToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 787–790

```
789 Возвращает TEXT("FDMXPixelMappingToolkit")
```

<a id="sym-871617"></a>

## FDMXPixelMappingToolkit::PostUndo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 792 · function

```
void FDMXPixelMappingToolkit::PostUndo(bool bSuccess)
```

AST · строки 792–809

```
794 Объявляет — UDMXPixelMapping* PixelMapping = GetDMXPixelMapping();
795 Объявляет — UDMXPixelMappingRootComponent* RootComponent = PixelMapping ? PixelMapping->GetRootComponent() : nullptr;
796 Если (!RootComponent)
798   Завершает вызов без значения
801 Объявляет — constexpr bool bRecursive = false;
802 Вызывает RootComponent->ForEachChild([](UDMXPixelMappingBaseComponent* Component) { if (UDMXPixelMappingRendererComponent* RendererComponent = Cast<UDMXPixelMappingRendererComponent>(Component)) { RendererComponent->UpdatePreprocessRenderer(); } }, bRecursive)
```

<a id="sym-871618"></a>

## FDMXPixelMappingToolkit::PostUndo::__anonb341a55e0702

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 803 · function

```
FDMXPixelMappingToolkit::PostUndo::__anonb341a55e0702(UDMXPixelMappingBaseComponent* Component)
```

Лямбда AST · строки 803–808

```
802 Захват лямбды — []
804 Если (UDMXPixelMappingRendererComponent* RendererComponent = Cast<UDMXPixelMappingRendererComponent>(Component))
806   Вызывает RendererComponent->UpdatePreprocessRenderer()
```

<a id="sym-871619"></a>

## FDMXPixelMappingToolkit::PostRedo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 811 · function

```
void FDMXPixelMappingToolkit::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 811–815

```
814 Вызывает PostUndo(bSuccess)
```

<a id="sym-871620"></a>

## FDMXPixelMappingToolkit::OnComponentAddedOrRemoved

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 817 · function

```
void FDMXPixelMappingToolkit::OnComponentAddedOrRemoved(UDMXPixelMapping * PixelMapping,UDMXPixelMappingBaseComponent * Component)
```

AST · строки 817–823

```
819 Если (!bAddingComponents && !bRemovingComponents)
821   Вызывает UpdateBlueprintNodes()
```

<a id="sym-871621"></a>

## FDMXPixelMappingToolkit::OnComponentRenamed

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 825 · function

```
void FDMXPixelMappingToolkit::OnComponentRenamed(UDMXPixelMappingBaseComponent * Component)
```

Передаёт управление UpdateBlueprintNodes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 825–828

```
827 Вызывает UpdateBlueprintNodes()
```

<a id="sym-871622"></a>

## FDMXPixelMappingToolkit::SpawnTab_DMXLibraryView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 830 · function

```
TSharedRef<SDockTab> FDMXPixelMappingToolkit::SpawnTab_DMXLibraryView(const FSpawnTabArgs & Args)
```

AST · строки 830–841

```
832 Вызывает check(Args.GetTabId() == DMXLibraryViewTabID)
834 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("DMXLibraryViewTabID", "DMXLibrary")) [ DMXLibraryView.ToSharedRef() ];
840 Возвращает SpawnedTab
```

<a id="sym-871623"></a>

## FDMXPixelMappingToolkit::SpawnTab_HierarchyView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 843 · function

```
TSharedRef<SDockTab> FDMXPixelMappingToolkit::SpawnTab_HierarchyView(const FSpawnTabArgs & Args)
```

AST · строки 843–854

```
845 Вызывает check(Args.GetTabId() == HierarchyViewTabID)
847 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("HierarchyViewTabID", "Hierarchy")) [ HierarchyView.ToSharedRef() ];
853 Возвращает SpawnedTab
```

<a id="sym-871624"></a>

## FDMXPixelMappingToolkit::SpawnTab_DesignerView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 856 · function

```
TSharedRef<SDockTab> FDMXPixelMappingToolkit::SpawnTab_DesignerView(const FSpawnTabArgs & Args)
```

AST · строки 856–867

```
858 Вызывает check(Args.GetTabId() == DesignerViewTabID)
860 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("DesignerViewTabID", "Designer")) [ DesignerView.ToSharedRef() ];
866 Возвращает SpawnedTab
```

<a id="sym-871625"></a>

## FDMXPixelMappingToolkit::SpawnTab_PreviewView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 869 · function

```
TSharedRef<SDockTab> FDMXPixelMappingToolkit::SpawnTab_PreviewView(const FSpawnTabArgs & Args)
```

AST · строки 869–880

```
871 Вызывает check(Args.GetTabId() == PreviewViewTabID)
873 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("PreviewViewTabID", "Preview")) [ PreviewView.ToSharedRef() ];
879 Возвращает SpawnedTab
```

<a id="sym-871626"></a>

## FDMXPixelMappingToolkit::SpawnTab_DetailsView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 882 · function

```
TSharedRef<SDockTab> FDMXPixelMappingToolkit::SpawnTab_DetailsView(const FSpawnTabArgs & Args)
```

AST · строки 882–893

```
884 Вызывает check(Args.GetTabId() == DetailsViewTabID)
886 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("DetailsViewTabID", "Details")) [ DetailsView.ToSharedRef() ];
892 Возвращает SpawnedTab
```

<a id="sym-871627"></a>

## FDMXPixelMappingToolkit::SpawnTab_LayoutView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 895 · function

```
TSharedRef<SDockTab> FDMXPixelMappingToolkit::SpawnTab_LayoutView(const FSpawnTabArgs & Args)
```

AST · строки 895–906

```
897 Вызывает check(Args.GetTabId() == LayoutViewTabID)
899 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("LayoutViewTabID", "Layout")) [ LayoutView.ToSharedRef() ];
905 Возвращает SpawnedTab
```

<a id="sym-871628"></a>

## FDMXPixelMappingToolkit::CreateInternalViews

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 908 · function

```
void FDMXPixelMappingToolkit::CreateInternalViews()
```

AST · строки 908–916

```
910 Вызывает GetOrCreateDMXLibraryView()
911 Вызывает GetOrCreateHierarchyView()
912 Вызывает GetOrCreateDesignerView()
913 Вызывает GetOrCreatePreviewView()
914 Вызывает GetOrCreateDetailsView()
915 Вызывает GetOrCreateLayoutView()
```

<a id="sym-871629"></a>

## FDMXPixelMappingToolkit::PreSavePackage

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 918 · function

```
void FDMXPixelMappingToolkit::PreSavePackage(class UPackage * Package,FObjectPreSaveContext Context)
```

AST · строки 918–928

```
920 Если (!Context.IsCooking())
922   Объявляет — UDMXPixelMapping* PixelMapping = GetDMXPixelMapping();
923   Если (PixelMapping && PixelMapping->GetPackage() == Package)
925     Вызывает SaveThumbnailImage()
```

<a id="sym-871630"></a>

## FDMXPixelMappingToolkit::RenameComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 930 · function

```
void FDMXPixelMappingToolkit::RenameComponent(const FName & CurrentObjectName,const FString & DesiredObjectName) const
```

AST · строки 930–954

```
932 Объявляет — const UDMXPixelMapping* PixelMapping = GetDMXPixelMapping();
933 Если (!PixelMapping)
935   Завершает вызов без значения
938 Объявляет — UDMXPixelMappingBaseComponent* ComponentToRename = PixelMapping->FindComponent(CurrentObjectName);
939 Если (!ensureMsgf(ComponentToRename, TEXT("Cannot find component '%s' to rename."), *CurrentObjectName.ToString()))
941   Завершает вызов без значения
944 Объявляет — const FName DesiredDisplayName = MakeObjectNameFromDisplayLabel(DesiredObjectName, ComponentToRename->GetFName());
945 Объявляет — UDMXPixelMappingBaseComponent* ExistingComponent = PixelMapping->FindComponent(DesiredDisplayName);
947 Объявляет — const FName UniqueName = ExistingComponent ? MakeUniqueObjectName(ComponentToRename->GetOuter(), ComponentToRename->GetClass(), DesiredDisplayName) : DesiredDisplayName;
951 Вызывает ComponentToRename->Modify()
952 Вызывает ComponentToRename->Rename(*UniqueName.ToString())
953 Вызывает UpdateBlueprintNodes()
```

<a id="sym-871631"></a>

## FDMXPixelMappingToolkit::GetSelectedComponents

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 956 · function

```
const TSet<FDMXPixelMappingComponentReference> & FDMXPixelMappingToolkit::GetSelectedComponents() const
```

Границы Ctags · строки 956–961

```
958 Вызывает checkf(Selection, TEXT("Unexpected invalid selection object in pixel mapping toolkit."))
960 Возвращает Selection->Components
```

<a id="sym-871632"></a>

## FDMXPixelMappingToolkit::GetOrCreateDMXLibraryView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 963 · function

```
TSharedRef<SDMXPixelMappingDMXLibraryView> FDMXPixelMappingToolkit::GetOrCreateDMXLibraryView()
```

AST · строки 963–971

```
965 Если (!DMXLibraryView.IsValid())
967   Записывает в DMXLibraryView значение SNew(SDMXPixelMappingDMXLibraryView, SharedThis(this))
970 Возвращает DMXLibraryView.ToSharedRef()
```

<a id="sym-871633"></a>

## FDMXPixelMappingToolkit::GetOrCreateHierarchyView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 973 · function

```
TSharedRef<SDMXPixelMappingHierarchyView> FDMXPixelMappingToolkit::GetOrCreateHierarchyView()
```

AST · строки 973–981

```
975 Если (!HierarchyView.IsValid())
977   Записывает в HierarchyView значение SNew(SDMXPixelMappingHierarchyView, SharedThis(this))
980 Возвращает HierarchyView.ToSharedRef()
```

<a id="sym-871634"></a>

## FDMXPixelMappingToolkit::GetOrCreateDesignerView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 983 · function

```
TSharedRef<SDMXPixelMappingDesignerView> FDMXPixelMappingToolkit::GetOrCreateDesignerView()
```

AST · строки 983–991

```
985 Если (!DesignerView.IsValid())
987   Записывает в DesignerView значение SNew(SDMXPixelMappingDesignerView, SharedThis(this))
990 Возвращает DesignerView.ToSharedRef()
```

<a id="sym-871635"></a>

## FDMXPixelMappingToolkit::GetOrCreatePreviewView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 993 · function

```
TSharedRef<SDMXPixelMappingPreviewView> FDMXPixelMappingToolkit::GetOrCreatePreviewView()
```

AST · строки 993–1001

```
995 Если (!PreviewView.IsValid())
997   Записывает в PreviewView значение SNew(SDMXPixelMappingPreviewView, SharedThis(this))
1000 Возвращает PreviewView.ToSharedRef()
```

<a id="sym-871636"></a>

## FDMXPixelMappingToolkit::GetOrCreateDetailsView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 1003 · function

```
TSharedRef<SDMXPixelMappingDetailsView> FDMXPixelMappingToolkit::GetOrCreateDetailsView()
```

AST · строки 1003–1011

```
1005 Если (!DetailsView.IsValid())
1007   Записывает в DetailsView значение SNew(SDMXPixelMappingDetailsView, SharedThis(this))
1010 Возвращает DetailsView.ToSharedRef()
```

<a id="sym-871637"></a>

## FDMXPixelMappingToolkit::GetOrCreateLayoutView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 1013 · function

```
TSharedRef<SDMXPixelMappingLayoutView> FDMXPixelMappingToolkit::GetOrCreateLayoutView()
```

AST · строки 1013–1021

```
1015 Если (!LayoutView.IsValid())
1017   Записывает в LayoutView значение SNew(SDMXPixelMappingLayoutView, SharedThis(this))
1020 Возвращает LayoutView.ToSharedRef()
```

<a id="sym-871638"></a>

## FDMXPixelMappingToolkit::IsPlayingDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 1023 · function

```
bool FDMXPixelMappingToolkit::IsPlayingDMX() const
```

AST · строки 1023–1028

```
1025 Объявляет — const UDMXPixelMapping* PixelMapping = GetDMXPixelMapping();
1027 Возвращает PixelMapping && PixelMapping->IsSendingDMX()
```

<a id="sym-871639"></a>

## FDMXPixelMappingToolkit::SetupCommands

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 1047 · function

```
void FDMXPixelMappingToolkit::SetupCommands()
```

AST · строки 1047–1222

```
1050 Записывает в DesignerCommandList значение MakeShareable(new FUICommandList)
1051 Вызывает DesignerCommandList->MapAction(FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &FDMXPixelMappingToolkit::DeleteSelectedComponents) )
1056 Вызывает GetToolkitCommands()->MapAction( FDMXPixelMappingEditorCommands::Get().AddMapping, FExecuteAction::CreateSP(this, &FDMXPixelMappingToolkit::AddRenderer) )
1061 Вызывает GetToolkitCommands()->MapAction( FDMXPixelMappingEditorCommands::Get().PlayDMX, FExecuteAction::CreateSP(this, &FDMXPixelMappingToolkit::PlayDMX), FCanExecuteAction::CreateLambda([this] { const UDMXPixelMapping* PixelMapping = GetDMXPixelMapping(); const bool bIsSendingDMX = PixelMapping && PixelMapping->IsSendingDMX(); const bool bIsPaused = PixelMapping && PixelMapping->IsPaused(); return !bIsSendingDMX && !bIsPaused; }), FIsActionChecked(), FIsActionButtonVisible::CreateLambda([this] { const UDMXPixelMapping* PixelMapping = GetDMXPixelMapping(); const bool bIsSendingDMX = PixelMapping && PixelMapping->IsSendingDMX(); const bool bIsPaused = PixelMapping && PixelMapping->IsPaused(); return !bIsSendingDMX && !bIsPaused; }) )
1083 Вызывает GetToolkitCommands()->MapAction( FDMXPixelMappingEditorCommands::Get().PauseDMX, FExecuteAction::CreateSP(this, &FDMXPixelMappingToolkit::PauseDMX), FCanExecuteAction::CreateLambda([this] { const UDMXPixelMapping* PixelMapping = GetDMXPixelMapping(); const bool bIsSendingDMX = PixelMapping && PixelMapping->IsSendingDMX(); return bIsSendingDMX; }), FIsActionChecked(), FIsActionButtonVisible::CreateLambda([this] { const UDMXPixelMapping* PixelMapping = GetDMXPixelMapping(); const bool bIsSendingDMX = PixelMapping && PixelMapping->IsSendingDMX(); return bIsSendingDMX; }) )
1103 Вызывает GetToolkitCommands()->MapAction( FDMXPixelMappingEditorCommands::Get().ResumeDMX, FExecuteAction::CreateSP(this, &FDMXPixelMappingToolkit::PlayDMX), FCanExecuteAction::CreateLambda([this] { const UDMXPixelMapping* PixelMapping = GetDMXPixelMapping(); const bool bIsSendingDMX = PixelMapping && PixelMapping->IsSendingDMX(); const bool bIsPaused = PixelMapping && PixelMapping->IsPaused(); return !bIsSendingDMX && bIsPaused; }), FIsActionChecked(), FIsActionButtonVisible::CreateLambda([this] { const UDMXPixelMapping* PixelMapping = GetDMXPixelMapping(); const bool bIsSendingDMX = PixelMapping && PixelMapping->IsSendingDMX(); const bool bIsPaused = PixelMapping && PixelMapping->IsPaused(); return !bIsSendingDMX && bIsPaused; }) )
1125 Вызывает GetToolkitCommands()->MapAction( FDMXPixelMappingEditorCommands::Get().StopDMX, FExecuteAction::CreateSP(this, &FDMXPixelMappingToolkit::StopPlayingDMX), FCanExecuteAction::CreateLambda([this] { const UDMXPixelMapping* PixelMapping = GetDMXPixelMapping(); const bool bIsSendingDMX = PixelMapping && PixelMapping->IsSendingDMX(); const bool bIsPaused = PixelMapping && PixelMapping->IsPaused(); return bIsSendingDMX || bIsPaused; }) )
1138 Вызывает GetToolkitCommands()->MapAction( FDMXPixelMappingEditorCommands::Get().TogglePlayPauseDMX, FExecuteAction::CreateSP(this, &FDMXPixelMappingToolkit::TogglePlayPauseDMX) )
1143 Вызывает GetToolkitCommands()->MapAction( FDMXPixelMappingEditorCommands::Get().TogglePlayStopDMX, FExecuteAction::CreateSP(this, &FDMXPixelMappingToolkit::TogglePlayStopDMX) )
1148 Вызывает GetToolkitCommands()->MapAction( FDMXPixelMappingEditorCommands::Get().EditorStopSendsDefaultValues, FExecuteAction::CreateSP(this, &FDMXPixelMappingToolkit::SetEditorResetDMXMode, EDMXPixelMappingResetDMXMode::SendDefaultValues), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &FDMXPixelMappingToolkit::GetEditorResetDMXModeCheckboxState, EDMXPixelMappingResetDMXMode::SendDefaultValues) )
1155 Вызывает GetToolkitCommands()->MapAction( FDMXPixelMappingEditorCommands::Get().EditorStopSendsZeroValues, FExecuteAction::CreateSP(this, &FDMXPixelMappingToolkit::SetEditorResetDMXMode, EDMXPixelMappingResetDMXMode::SendZeroValues), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &FDMXPixelMappingToolkit::GetEditorResetDMXModeCheckboxState, EDMXPixelMappingResetDMXMode::SendZeroValues) )
1162 Вызывает GetToolkitCommands()->MapAction( FDMXPixelMappingEditorCommands::Get().EditorStopKeepsLastValues, FExecuteAction::CreateSP(this, &FDMXPixelMappingToolkit::SetEditorResetDMXMode, EDMXPixelMappingResetDMXMode::DoNotSendValues), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &FDMXPixelMappingToolkit::GetEditorResetDMXModeCheckboxState, EDMXPixelMappingResetDMXMode::DoNotSendValues) )
1169 Вызывает GetToolkitCommands()->MapAction( FDMXPixelMappingEditorCommands::Get().EnableResizeMode, FExecuteAction::CreateSP(this, &FDMXPixelMappingToolkit::SetTransformHandleMode, EDMXPixelMappingTransformHandleMode::Resize), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &FDMXPixelMappingToolkit::GetTransformHandleModeCheckboxState, EDMXPixelMappingTransformHandleMode::Resize) )
1176 Вызывает GetToolkitCommands()->MapAction( FDMXPixelMappingEditorCommands::Get().EnableRotateMode, FExecuteAction::CreateSP(this, &FDMXPixelMappingToolkit::SetTransformHandleMode, EDMXPixelMappingTransformHandleMode::Rotate), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &FDMXPixelMappingToolkit::GetTransformHandleModeCheckboxState, EDMXPixelMappingTransformHandleMode::Rotate) )
1183 Вызывает GetToolkitCommands()->MapAction( FDMXPixelMappingEditorCommands::Get().ToggleGridSnapping, FExecuteAction::CreateSP(this, &FDMXPixelMappingToolkit::ToggleGridSnapping) )
1189 Объявляет — constexpr bool bTransact = true;
1190 Вызывает GetToolkitCommands()->MapAction( FDMXPixelMappingEditorCommands::Get().FlipGroupHorizontally, FExecuteAction::CreateSP(this, &FDMXPixelMappingToolkit::FlipGroup, EOrientation::Orient_Horizontal, bTransact), FCanExecuteAction::CreateSP(this, &FDMXPixelMappingToolkit::CanPerformCommandsOnGroup), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &FDMXPixelMappingToolkit::CanPerformCommandsOnGroup) )
1198 Вызывает GetToolkitCommands()->MapAction( FDMXPixelMappingEditorCommands::Get().FlipGroupVertically, FExecuteAction::CreateSP(this, &FDMXPixelMappingToolkit::FlipGroup, EOrientation::Orient_Vertical, bTransact), FCanExecuteAction::CreateSP(this, &FDMXPixelMappingToolkit::CanPerformCommandsOnGroup), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &FDMXPixelMappingToolkit::CanPerformCommandsOnGroup) )
1206 Вызывает GetToolkitCommands()->MapAction( FDMXPixelMappingEditorCommands::Get().SizeGroupToTexture, FExecuteAction::CreateSP(this, &FDMXPixelMappingToolkit::SizeGroupToTexture, bTransact), FCanExecuteAction::CreateSP(this, &FDMXPixelMappingToolkit::CanPerformCommandsOnGroup), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &FDMXPixelMappingToolkit::CanPerformCommandsOnGroup) )
1214 Объявляет — UDMXPixelMappingEditorSettings* EditorSettings = GetMutableDefault<UDMXPixelMappingEditorSettings>();
1215 Вызывает UE_DMX_MAP_EDITOR_SETTING_TO_TOGGLE_COMMAND(EditorSettings, DesignerSettings, bScaleChildrenWithParent, ToggleScaleChildrenWithParent)
1216 Вызывает UE_DMX_MAP_EDITOR_SETTING_TO_TOGGLE_COMMAND(EditorSettings, DesignerSettings, bAlwaysSelectGroup, ToggleAlwaysSelectGroup)
1217 Вызывает UE_DMX_MAP_EDITOR_SETTING_TO_TOGGLE_COMMAND(EditorSettings, DesignerSettings, bShowMatrixCells, ToggleShowMatrixCells)
1218 Вызывает UE_DMX_MAP_EDITOR_SETTING_TO_TOGGLE_COMMAND(EditorSettings, DesignerSettings, bShowComponentNames, ToggleShowComponentNames)
1219 Вызывает UE_DMX_MAP_EDITOR_SETTING_TO_TOGGLE_COMMAND(EditorSettings, DesignerSettings, bShowPatchInfo, ToggleShowPatchInfo)
1220 Вызывает UE_DMX_MAP_EDITOR_SETTING_TO_TOGGLE_COMMAND(EditorSettings, DesignerSettings, bShowCellIDs, ToggleShowCellIDs)
1221 Вызывает UE_DMX_MAP_EDITOR_SETTING_TO_TOGGLE_COMMAND(EditorSettings, DesignerSettings, bShowPivot, ToggleShowPivot)
```

<a id="sym-871640"></a>

## FDMXPixelMappingToolkit::SetupCommands::__anonb341a55e0802

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 1065 · function

```
FDMXPixelMappingToolkit::SetupCommands::__anonb341a55e0802
```

Лямбда AST · строки 1065–1071

```
1064 Захват лямбды — [this]
1066 Объявляет — const UDMXPixelMapping* PixelMapping = GetDMXPixelMapping();
1067 Объявляет — const bool bIsSendingDMX = PixelMapping && PixelMapping->IsSendingDMX();
1068 Объявляет — const bool bIsPaused = PixelMapping && PixelMapping->IsPaused();
1070 Возвращает !bIsSendingDMX && !bIsPaused
```

<a id="sym-871641"></a>

## FDMXPixelMappingToolkit::SetupCommands::__anonb341a55e0902

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 1074 · function

```
FDMXPixelMappingToolkit::SetupCommands::__anonb341a55e0902
```

Лямбда AST · строки 1074–1080

```
1073 Захват лямбды — [this]
1075 Объявляет — const UDMXPixelMapping* PixelMapping = GetDMXPixelMapping();
1076 Объявляет — const bool bIsSendingDMX = PixelMapping && PixelMapping->IsSendingDMX();
1077 Объявляет — const bool bIsPaused = PixelMapping && PixelMapping->IsPaused();
1079 Возвращает !bIsSendingDMX && !bIsPaused
```

<a id="sym-871642"></a>

## FDMXPixelMappingToolkit::SetupCommands::__anonb341a55e0a02

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 1087 · function

```
FDMXPixelMappingToolkit::SetupCommands::__anonb341a55e0a02
```

Лямбда AST · строки 1087–1092

```
1086 Захват лямбды — [this]
1088 Объявляет — const UDMXPixelMapping* PixelMapping = GetDMXPixelMapping();
1089 Объявляет — const bool bIsSendingDMX = PixelMapping && PixelMapping->IsSendingDMX();
1091 Возвращает bIsSendingDMX
```

<a id="sym-871643"></a>

## FDMXPixelMappingToolkit::SetupCommands::__anonb341a55e0b02

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 1095 · function

```
FDMXPixelMappingToolkit::SetupCommands::__anonb341a55e0b02
```

Лямбда AST · строки 1095–1100

```
1094 Захват лямбды — [this]
1096 Объявляет — const UDMXPixelMapping* PixelMapping = GetDMXPixelMapping();
1097 Объявляет — const bool bIsSendingDMX = PixelMapping && PixelMapping->IsSendingDMX();
1099 Возвращает bIsSendingDMX
```

<a id="sym-871644"></a>

## FDMXPixelMappingToolkit::SetupCommands::__anonb341a55e0c02

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 1107 · function

```
FDMXPixelMappingToolkit::SetupCommands::__anonb341a55e0c02
```

Лямбда AST · строки 1107–1113

```
1106 Захват лямбды — [this]
1108 Объявляет — const UDMXPixelMapping* PixelMapping = GetDMXPixelMapping();
1109 Объявляет — const bool bIsSendingDMX = PixelMapping && PixelMapping->IsSendingDMX();
1110 Объявляет — const bool bIsPaused = PixelMapping && PixelMapping->IsPaused();
1112 Возвращает !bIsSendingDMX && bIsPaused
```

<a id="sym-871645"></a>

## FDMXPixelMappingToolkit::SetupCommands::__anonb341a55e0d02

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 1116 · function

```
FDMXPixelMappingToolkit::SetupCommands::__anonb341a55e0d02
```

Лямбда AST · строки 1116–1122

```
1115 Захват лямбды — [this]
1117 Объявляет — const UDMXPixelMapping* PixelMapping = GetDMXPixelMapping();
1118 Объявляет — const bool bIsSendingDMX = PixelMapping && PixelMapping->IsSendingDMX();
1119 Объявляет — const bool bIsPaused = PixelMapping && PixelMapping->IsPaused();
1121 Возвращает !bIsSendingDMX && bIsPaused
```

<a id="sym-871646"></a>

## FDMXPixelMappingToolkit::SetupCommands::__anonb341a55e0e02

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 1129 · function

```
FDMXPixelMappingToolkit::SetupCommands::__anonb341a55e0e02
```

Лямбда AST · строки 1129–1135

```
1128 Захват лямбды — [this]
1130 Объявляет — const UDMXPixelMapping* PixelMapping = GetDMXPixelMapping();
1131 Объявляет — const bool bIsSendingDMX = PixelMapping && PixelMapping->IsSendingDMX();
1132 Объявляет — const bool bIsPaused = PixelMapping && PixelMapping->IsPaused();
1134 Возвращает bIsSendingDMX || bIsPaused
```

<a id="sym-871647"></a>

## FDMXPixelMappingToolkit::ExtendToolbar

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 1225 · function

```
void FDMXPixelMappingToolkit::ExtendToolbar()
```

AST · строки 1225–1235

```
1227 Записывает в Toolbar значение MakeShared<FDMXPixelMappingToolbar>(SharedThis(this))
1229 Вызывает Toolbar->ExtendToolbar()
1232 Объявляет — FDMXPixelMappingEditorModule& DMXPixelMappingEditorModule = FModuleManager::LoadModuleChecked<FDMXPixelMappingEditorModule>("DMXPixelMappingEditor");
1233 Вызывает AddMenuExtender(DMXPixelMappingEditorModule.GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
1234 Вызывает AddToolbarExtender(DMXPixelMappingEditorModule.GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
```

<a id="sym-871648"></a>

## FDMXPixelMappingToolkit::GetEditorResetDMXModeCheckboxState

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 1237 · function

```
ECheckBoxState FDMXPixelMappingToolkit::GetEditorResetDMXModeCheckboxState(EDMXPixelMappingResetDMXMode CompareMode) const
```

AST · строки 1237–1245

```
1239 Если (UDMXPixelMapping* PixelMapping = GetDMXPixelMapping())
1241   Возвращает PixelMapping->GetResetDMXMode() == CompareMode ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
1244 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-871649"></a>

## FDMXPixelMappingToolkit::GetTransformHandleModeCheckboxState

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 1247 · function

```
ECheckBoxState FDMXPixelMappingToolkit::GetTransformHandleModeCheckboxState(EDMXPixelMappingTransformHandleMode CompareTransformHandleMode) const
```

AST · строки 1247–1250

```
1249 Возвращает CompareTransformHandleMode == TransformHandleMode ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-871650"></a>

## FDMXPixelMappingToolkit::GetFixtureGroupFromSelection

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.cpp, строка 1252 · function

```
UDMXPixelMappingFixtureGroupComponent * FDMXPixelMappingToolkit::GetFixtureGroupFromSelection() const
```

AST · строки 1252–1296

```
1254 Вызывает checkf(Selection, TEXT("Unexpected invalid selection object in pixel mapping toolkit."))
1256 Объявляет — TArray<UDMXPixelMappingFixtureGroupComponent*> FixtureGroupComponents;
1257 Перебор — for (const FDMXPixelMappingComponentReference& ComponentReference : Selection->Components)
1259   Объявляет — UDMXPixelMappingBaseComponent* Component = ComponentReference.GetComponent();
1260   Если (!Component)
1262     Переходит к следующей итерации — continue;
1265   Объявляет — UDMXPixelMappingFixtureGroupComponent* FixtureGroupComponent = nullptr;
1266   Если (Component->GetClass() == UDMXPixelMappingFixtureGroupComponent::StaticClass())
1268     Записывает в FixtureGroupComponent значение Cast<UDMXPixelMappingFixtureGroupComponent>(Component)
1270   Если ((Component->GetClass() == UDMXPixelMappingFixtureGroupItemComponent::StaticClass() || Component->GetClass() == UDMXPixelMappingMatrixComponent::StaticClass()) && Component->GetParent())
1274     Записывает в FixtureGroupComponent значение Cast<UDMXPixelMappingFixtureGroupComponent>(Component->GetParent())
1276   Иначе
1276     Если (Component->GetClass() == UDMXPixelMappingMatrixCellComponent::StaticClass() && Component->GetParent() && Component->GetParent()->GetParent())
1280       Записывает в FixtureGroupComponent значение Cast<UDMXPixelMappingFixtureGroupComponent>(Component->GetParent()->GetParent())
1283   Если (FixtureGroupComponent)
1285     Вызывает FixtureGroupComponents.AddUnique(FixtureGroupComponent)
1290 Если (FixtureGroupComponents.Num() == 1)
1292   Возвращает FixtureGroupComponents[0]
1295 Возвращает nullptr
```

<a id="sym-871651"></a>

## FDMXPixelMappingToolkit::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 72 · function

```
FDMXPixelMappingToolkit::DECLARE_MULTICAST_DELEGATE(FOnSelectedComponentsChangedDelegate)
```

Границы Ctags · строки 72–73

```
73 Возвращает OnSelectedComponentsChangedDelegate
```

<a id="sym-871652"></a>

## FDMXPixelMappingToolkit::FDMXPixelMappingToolkit

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 76 · prototype

```
FDMXPixelMappingToolkit::FDMXPixelMappingToolkit()
```

[Разбор связанной реализации](symbols-0872.md#sym-871576)

<a id="sym-871653"></a>

## FDMXPixelMappingToolkit::~FDMXPixelMappingToolkit

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 77 · prototype

```
FDMXPixelMappingToolkit::~FDMXPixelMappingToolkit()
```

[Разбор связанной реализации](symbols-0872.md#sym-871577)

<a id="sym-871654"></a>

## FDMXPixelMappingToolkit::InitPixelMappingEditor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 86 · prototype

```
void FDMXPixelMappingToolkit::InitPixelMappingEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UDMXPixelMapping * InDMXPixelMapping)
```

[Разбор связанной реализации](symbols-0872.md#sym-871578)

Комментарий исходника

```
Initilaizes the pixel mapping editor.

@param Mode				The Toolkit Mode.
@param					THe Toolkit Host.
@param UDMXPixelMapping	The Pixel Mapping object that is being edited.
```

<a id="sym-871655"></a>

## FDMXPixelMappingToolkit::RegisterTabSpawners

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 90 · prototype

```
void FDMXPixelMappingToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0872.md#sym-871581)

Комментарий исходника

```
~ Begin FAssetEditorToolkit Interface
```

<a id="sym-871656"></a>

## FDMXPixelMappingToolkit::UnregisterTabSpawners

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 91 · prototype

```
void FDMXPixelMappingToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0872.md#sym-871582)

<a id="sym-871657"></a>

## FDMXPixelMappingToolkit::GetBaseToolkitName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 95 · prototype

```
FText FDMXPixelMappingToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871583)

Комментарий исходника

```
~ Begin IToolkit Interface
```

<a id="sym-871658"></a>

## FDMXPixelMappingToolkit::GetToolkitFName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 96 · prototype

```
FName FDMXPixelMappingToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871584)

<a id="sym-871659"></a>

## FDMXPixelMappingToolkit::GetWorldCentricTabColorScale

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 97 · function

```
FLinearColor FDMXPixelMappingToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.0f, 0.2f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает FLinearColor(0.0f, 0.0f, 0.2f, 0.5f)
```

<a id="sym-871660"></a>

## FDMXPixelMappingToolkit::GetWorldCentricTabPrefix

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 98 · prototype

```
FString FDMXPixelMappingToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871585)

<a id="sym-871661"></a>

## FDMXPixelMappingToolkit::Tick

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 102 · prototype

```
void FDMXPixelMappingToolkit::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0872.md#sym-871586)

Комментарий исходника

```
~ Begin FTickableEditorObject interface
```

<a id="sym-871662"></a>

## FDMXPixelMappingToolkit::IsTickable

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 103 · function

```
bool FDMXPixelMappingToolkit::IsTickable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–103

```
103 Возвращает true
```

<a id="sym-871663"></a>

## FDMXPixelMappingToolkit::GetStatId

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 104 · prototype

```
TStatId FDMXPixelMappingToolkit::GetStatId() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871587)

<a id="sym-871664"></a>

## FDMXPixelMappingToolkit::GetDMXPixelMapping

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 107 · prototype

```
UDMXPixelMapping * FDMXPixelMappingToolkit::GetDMXPixelMapping() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871588)

<a id="sym-871665"></a>

## FDMXPixelMappingToolkit::GetReferenceFromComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 109 · prototype

```
FDMXPixelMappingComponentReference FDMXPixelMappingToolkit::GetReferenceFromComponent(UDMXPixelMappingBaseComponent * InComponent)
```

[Разбор связанной реализации](symbols-0872.md#sym-871589)

<a id="sym-871666"></a>

## FDMXPixelMappingToolkit::GetActiveRendererComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 111 · prototype

```
UDMXPixelMappingRendererComponent * FDMXPixelMappingToolkit::GetActiveRendererComponent() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871590)

<a id="sym-871667"></a>

## FDMXPixelMappingToolkit::GetDesignerCommandList

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 113 · function

```
const TSharedPtr<FUICommandList> & FDMXPixelMappingToolkit::GetDesignerCommandList() const
```

Границы Ctags · строки 113–113

```
113 Возвращает DesignerCommandList
```

<a id="sym-871668"></a>

## FDMXPixelMappingToolkit::GetSelectedComponents

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 115 · prototype

```
const TSet<FDMXPixelMappingComponentReference> & FDMXPixelMappingToolkit::GetSelectedComponents() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871631)

<a id="sym-871669"></a>

## FDMXPixelMappingToolkit::GetOrCreateDMXLibraryView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 118 · prototype

```
TSharedRef<SDMXPixelMappingDMXLibraryView> FDMXPixelMappingToolkit::GetOrCreateDMXLibraryView()
```

[Разбор связанной реализации](symbols-0872.md#sym-871632)

Комментарий исходника

```
Gets or creates the DMX Library View for this Pixel Mapping instance
```

<a id="sym-871670"></a>

## FDMXPixelMappingToolkit::GetOrCreateHierarchyView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 121 · prototype

```
TSharedRef<SDMXPixelMappingHierarchyView> FDMXPixelMappingToolkit::GetOrCreateHierarchyView()
```

[Разбор связанной реализации](symbols-0872.md#sym-871633)

Комментарий исходника

```
Gets or creates the Hierarchy View for this Pixel Mapping instance
```

<a id="sym-871671"></a>

## FDMXPixelMappingToolkit::GetOrCreateDesignerView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 124 · prototype

```
TSharedRef<SDMXPixelMappingDesignerView> FDMXPixelMappingToolkit::GetOrCreateDesignerView()
```

[Разбор связанной реализации](symbols-0872.md#sym-871634)

Комментарий исходника

```
Gets or creates the Designer View for this Pixel Mapping instance
```

<a id="sym-871672"></a>

## FDMXPixelMappingToolkit::GetOrCreatePreviewView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 127 · prototype

```
TSharedRef<SDMXPixelMappingPreviewView> FDMXPixelMappingToolkit::GetOrCreatePreviewView()
```

[Разбор связанной реализации](symbols-0872.md#sym-871635)

Комментарий исходника

```
Gets or creates the Preview View for this Pixel Mapping instance
```

<a id="sym-871673"></a>

## FDMXPixelMappingToolkit::GetOrCreateDetailsView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 130 · prototype

```
TSharedRef<SDMXPixelMappingDetailsView> FDMXPixelMappingToolkit::GetOrCreateDetailsView()
```

[Разбор связанной реализации](symbols-0872.md#sym-871636)

Комментарий исходника

```
Gets or creates the Details View for this Pixel Mapping instance
```

<a id="sym-871674"></a>

## FDMXPixelMappingToolkit::GetOrCreateLayoutView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 133 · prototype

```
TSharedRef<SDMXPixelMappingLayoutView> FDMXPixelMappingToolkit::GetOrCreateLayoutView()
```

[Разбор связанной реализации](symbols-0872.md#sym-871637)

Комментарий исходника

```
Gets or creates the Layout View for this Pixel Mapping instance
```

<a id="sym-871675"></a>

## FDMXPixelMappingToolkit::IsPlayingDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 136 · prototype

```
bool FDMXPixelMappingToolkit::IsPlayingDMX() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871638)

Комментарий исходника

```
Returns true if the pixel mapping asset is currently playing DMX
```

<a id="sym-871676"></a>

## FDMXPixelMappingToolkit::SetActiveRenderComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 138 · prototype

```
void FDMXPixelMappingToolkit::SetActiveRenderComponent(UDMXPixelMappingRendererComponent * InComponent)
```

[Разбор связанной реализации](symbols-0872.md#sym-871591)

<a id="sym-871677"></a>

## FDMXPixelMappingToolkit::MakeComponentArray

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 142 · prototype

```
TArray<ComponentType> FDMXPixelMappingToolkit::MakeComponentArray(const TSet<FDMXPixelMappingComponentReference> & Components) const
```

[Разбор связанной реализации](symbols-0872.md#sym-871592)

Комментарий исходника

```
Creates an array of components given specifed component references
```

<a id="sym-871678"></a>

## FDMXPixelMappingToolkit::SelectComponents

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 144 · prototype

```
void FDMXPixelMappingToolkit::SelectComponents(const TSet<FDMXPixelMappingComponentReference> & Components)
```

[Разбор связанной реализации](symbols-0872.md#sym-871593)

<a id="sym-871679"></a>

## FDMXPixelMappingToolkit::IsComponentSelected

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 147 · prototype

```
bool FDMXPixelMappingToolkit::IsComponentSelected(UDMXPixelMappingBaseComponent * Component) const
```

[Разбор связанной реализации](symbols-0872.md#sym-871596)

Комментарий исходника

```
Returns true if the component is selected
```

<a id="sym-871680"></a>

## FDMXPixelMappingToolkit::AddRenderer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 150 · prototype

```
void FDMXPixelMappingToolkit::AddRenderer()
```

[Разбор связанной реализации](symbols-0872.md#sym-871597)

Комментарий исходника

```
Adds a renderer to the pixel mapping. Sets it as active renderer if a new renderer was created
```

<a id="sym-871681"></a>

## FDMXPixelMappingToolkit::RenameComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 153 · prototype

```
void FDMXPixelMappingToolkit::RenameComponent(const FName & PreviousObjectName,const FString & DesiredObjectName) const
```

[Разбор связанной реализации](symbols-0872.md#sym-871630)

<a id="sym-871682"></a>

## FDMXPixelMappingToolkit::CreateComponentsFromTemplates

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 159 · prototype

```
TArray<UDMXPixelMappingBaseComponent * > FDMXPixelMappingToolkit::CreateComponentsFromTemplates(UDMXPixelMappingRootComponent * RootComponent,UDMXPixelMappingBaseComponent * Target,const TArray<TSharedPtr<FDMXPixelMappingComponentTemplate>> & Templates)
```

[Разбор связанной реализации](symbols-0872.md#sym-871606)

Комментарий исходника

```
Creates components from the template. Returns the new components.
If many component were created, the first component is the topmost parent.
```

<a id="sym-871683"></a>

## FDMXPixelMappingToolkit::DeleteSelectedComponents

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 162 · prototype

```
void FDMXPixelMappingToolkit::DeleteSelectedComponents()
```

[Разбор связанной реализации](symbols-0872.md#sym-871607)

Комментарий исходника

```
Deletes the selected Components
```

<a id="sym-871684"></a>

## FDMXPixelMappingToolkit::CanPerformCommandsOnGroup

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 165 · prototype

```
bool FDMXPixelMappingToolkit::CanPerformCommandsOnGroup() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871609)

Комментарий исходника

```
Returns true if the current selection yields a fixture group on which commands can be performed on, e.g. SizeGroupToTexture
```

<a id="sym-871685"></a>

## FDMXPixelMappingToolkit::FlipGroup

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 168 · prototype

```
void FDMXPixelMappingToolkit::FlipGroup(EOrientation Orientation,bool bTransacted)
```

[Разбор связанной реализации](symbols-0872.md#sym-871610)

Комментарий исходника

```
Flips children of a group either horizontally or vertically
```

<a id="sym-871686"></a>

## FDMXPixelMappingToolkit::SizeGroupToTexture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 171 · prototype

```
void FDMXPixelMappingToolkit::SizeGroupToTexture(bool bTransacted)
```

[Разбор связанной реализации](symbols-0872.md#sym-871612)

Комментарий исходника

```
Sizes the component to the render target of the pixelmapping asset
```

<a id="sym-871687"></a>

## FDMXPixelMappingToolkit::ToggleGridSnapping

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 174 · prototype

```
void FDMXPixelMappingToolkit::ToggleGridSnapping()
```

[Разбор связанной реализации](symbols-0872.md#sym-871614)

Комментарий исходника

```
Toggles between grid snapping enabled and disabled
```

<a id="sym-871688"></a>

## FDMXPixelMappingToolkit::SetTransformHandleMode

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 177 · prototype

```
void FDMXPixelMappingToolkit::SetTransformHandleMode(EDMXPixelMappingTransformHandleMode NewTransformHandleMode)
```

[Разбор связанной реализации](symbols-0872.md#sym-871613)

Комментарий исходника

```
Sets how transform handles operate
```

<a id="sym-871689"></a>

## FDMXPixelMappingToolkit::GetTransformHandleMode

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 180 · function

```
EDMXPixelMappingTransformHandleMode FDMXPixelMappingToolkit::GetTransformHandleMode() const
```

AST · строки 180–180

```
180 Возвращает TransformHandleMode
```

<a id="sym-871690"></a>

## FDMXPixelMappingToolkit::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 184 · prototype

```
void FDMXPixelMappingToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0872.md#sym-871615)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-871691"></a>

## FDMXPixelMappingToolkit::GetReferencerName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 185 · prototype

```
FString FDMXPixelMappingToolkit::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871616)

<a id="sym-871692"></a>

## FDMXPixelMappingToolkit::PostUndo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 190 · prototype

```
void FDMXPixelMappingToolkit::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0872.md#sym-871617)

Комментарий исходника

```
~ Begin FSelfRegisteringEditorUndoClient interface
```

<a id="sym-871693"></a>

## FDMXPixelMappingToolkit::PostRedo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 191 · prototype

```
void FDMXPixelMappingToolkit::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0872.md#sym-871619)

<a id="sym-871694"></a>

## FDMXPixelMappingToolkit::OnComponentAddedOrRemoved

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 195 · prototype

```
void FDMXPixelMappingToolkit::OnComponentAddedOrRemoved(UDMXPixelMapping * PixelMapping,UDMXPixelMappingBaseComponent * Component)
```

[Разбор связанной реализации](symbols-0872.md#sym-871620)

Комментарий исходника

```
Called when a component was added to the pixel mapping
```

<a id="sym-871695"></a>

## FDMXPixelMappingToolkit::OnComponentRenamed

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 198 · prototype

```
void FDMXPixelMappingToolkit::OnComponentRenamed(UDMXPixelMappingBaseComponent * Component)
```

[Разбор связанной реализации](symbols-0872.md#sym-871621)

Комментарий исходника

```
Called when a component object was renamed
```

<a id="sym-871696"></a>

## FDMXPixelMappingToolkit::PlayDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 201 · prototype

```
void FDMXPixelMappingToolkit::PlayDMX()
```

[Разбор связанной реализации](symbols-0872.md#sym-871598)

Комментарий исходника

```
Starts to play DMX on editor tick
```

<a id="sym-871697"></a>

## FDMXPixelMappingToolkit::PauseDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 204 · prototype

```
void FDMXPixelMappingToolkit::PauseDMX()
```

[Разбор связанной реализации](symbols-0872.md#sym-871599)

Комментарий исходника

```
Pauses playing DMX. Current DMX values will still be sent at a lower rate.
```

<a id="sym-871698"></a>

## FDMXPixelMappingToolkit::StopPlayingDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 207 · prototype

```
void FDMXPixelMappingToolkit::StopPlayingDMX()
```

[Разбор связанной реализации](symbols-0872.md#sym-871600)

Комментарий исходника

```
Stops playing DMX
```

<a id="sym-871699"></a>

## FDMXPixelMappingToolkit::TogglePlayPauseDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 210 · prototype

```
void FDMXPixelMappingToolkit::TogglePlayPauseDMX()
```

[Разбор связанной реализации](symbols-0872.md#sym-871601)

Комментарий исходника

```
Toggles between playing and pausing DMX
```

<a id="sym-871700"></a>

## FDMXPixelMappingToolkit::TogglePlayStopDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 213 · prototype

```
void FDMXPixelMappingToolkit::TogglePlayStopDMX()
```

[Разбор связанной реализации](symbols-0872.md#sym-871602)

Комментарий исходника

```
Toggles between playing and stopping DMX
```

<a id="sym-871701"></a>

## FDMXPixelMappingToolkit::SetEditorResetDMXMode

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 216 · prototype

```
void FDMXPixelMappingToolkit::SetEditorResetDMXMode(EDMXPixelMappingResetDMXMode NewMode)
```

[Разбор связанной реализации](symbols-0872.md#sym-871603)

Комментарий исходника

```
Sets the reset DMX mode used by the editor
```

<a id="sym-871702"></a>

## FDMXPixelMappingToolkit::UpdateBlueprintNodes

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 219 · prototype

```
void FDMXPixelMappingToolkit::UpdateBlueprintNodes() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871604)

Комментарий исходника

```
Updates blueprint nodes
```

<a id="sym-871703"></a>

## FDMXPixelMappingToolkit::SaveThumbnailImage

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 222 · prototype

```
void FDMXPixelMappingToolkit::SaveThumbnailImage()
```

[Разбор связанной реализации](symbols-0872.md#sym-871605)

Комментарий исходника

```
Saves a thumbnail image for the pixel mapping asset
```

<a id="sym-871704"></a>

## FDMXPixelMappingToolkit::SpawnTab_DMXLibraryView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 225 · prototype

```
TSharedRef<SDockTab> FDMXPixelMappingToolkit::SpawnTab_DMXLibraryView(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0872.md#sym-871622)

Комментарий исходника

```
Spawns the DMX Library View
```

<a id="sym-871705"></a>

## FDMXPixelMappingToolkit::SpawnTab_HierarchyView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 228 · prototype

```
TSharedRef<SDockTab> FDMXPixelMappingToolkit::SpawnTab_HierarchyView(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0872.md#sym-871623)

Комментарий исходника

```
Spawns the Hierarchy View
```

<a id="sym-871706"></a>

## FDMXPixelMappingToolkit::SpawnTab_DesignerView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 231 · prototype

```
TSharedRef<SDockTab> FDMXPixelMappingToolkit::SpawnTab_DesignerView(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0872.md#sym-871624)

Комментарий исходника

```
Spawns the Designer View
```

<a id="sym-871707"></a>

## FDMXPixelMappingToolkit::SpawnTab_PreviewView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 234 · prototype

```
TSharedRef<SDockTab> FDMXPixelMappingToolkit::SpawnTab_PreviewView(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0872.md#sym-871625)

Комментарий исходника

```
Spawns the Preview View
```

<a id="sym-871708"></a>

## FDMXPixelMappingToolkit::SpawnTab_DetailsView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 237 · prototype

```
TSharedRef<SDockTab> FDMXPixelMappingToolkit::SpawnTab_DetailsView(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0872.md#sym-871626)

Комментарий исходника

```
Spawns the Details View
```

<a id="sym-871709"></a>

## FDMXPixelMappingToolkit::SpawnTab_LayoutView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 240 · prototype

```
TSharedRef<SDockTab> FDMXPixelMappingToolkit::SpawnTab_LayoutView(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0872.md#sym-871627)

Комментарий исходника

```
Spawns the Layout View
```

<a id="sym-871710"></a>

## FDMXPixelMappingToolkit::SetupCommands

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 242 · prototype

```
void FDMXPixelMappingToolkit::SetupCommands()
```

[Разбор связанной реализации](symbols-0872.md#sym-871639)

<a id="sym-871711"></a>

## FDMXPixelMappingToolkit::ExtendToolbar

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 244 · prototype

```
void FDMXPixelMappingToolkit::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0872.md#sym-871647)

<a id="sym-871712"></a>

## FDMXPixelMappingToolkit::CreateInternalViews

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 246 · prototype

```
void FDMXPixelMappingToolkit::CreateInternalViews()
```

[Разбор связанной реализации](symbols-0872.md#sym-871628)

<a id="sym-871713"></a>

## FDMXPixelMappingToolkit::PreSavePackage

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 249 · prototype

```
void FDMXPixelMappingToolkit::PreSavePackage(class UPackage * Package,FObjectPreSaveContext Context)
```

[Разбор связанной реализации](symbols-0872.md#sym-871629)

Комментарий исходника

```
Called before any package was saved
```

<a id="sym-871714"></a>

## FDMXPixelMappingToolkit::GetEditorResetDMXModeCheckboxState

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 252 · prototype

```
ECheckBoxState FDMXPixelMappingToolkit::GetEditorResetDMXModeCheckboxState(EDMXPixelMappingResetDMXMode CompareMode) const
```

[Разбор связанной реализации](symbols-0872.md#sym-871648)

Комментарий исходника

```
Returns the check box state for the compared reset DMX mode
```

<a id="sym-871715"></a>

## FDMXPixelMappingToolkit::GetTransformHandleModeCheckboxState

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 255 · prototype

```
ECheckBoxState FDMXPixelMappingToolkit::GetTransformHandleModeCheckboxState(EDMXPixelMappingTransformHandleMode CompareTransformHandleMode) const
```

[Разбор связанной реализации](symbols-0872.md#sym-871649)

Комментарий исходника

```
Returns the checkbox state for a transform handle mode, checked if the mode equals the current mode.
```

<a id="sym-871716"></a>

## FDMXPixelMappingToolkit::GetFixtureGroupFromSelection

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Toolkits/DMXPixelMappingToolkit.h, строка 261 · prototype

```
UDMXPixelMappingFixtureGroupComponent * FDMXPixelMappingToolkit::GetFixtureGroupFromSelection() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871650)

Комментарий исходника

```
Returns the fixture group from a selection. Returns the parent group if the primary selection is a child of a group.
Returns the primary fixture group in selection or nullptr if no fixture group can be deduced from selection.
```

<a id="sym-871717"></a>

## UDMXPixelMappingDMXLibraryViewModel::CreateAndSetNewFixtureGroup

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.cpp, строка 26 · function

```
void UDMXPixelMappingDMXLibraryViewModel::CreateAndSetNewFixtureGroup(TWeakPtr<FDMXPixelMappingToolkit> InWeakToolkit)
```

AST · строки 26–86

```
28 Если (!InWeakToolkit.IsValid())
30   Завершает вызов без значения
32 Записывает в WeakToolkit значение InWeakToolkit
33 Объявляет — const TSharedRef<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin().ToSharedRef();
35 Объявляет — UDMXPixelMappingRootComponent* RootComponent = GetPixelMappingRootComponent();
36 Объявляет — UDMXPixelMappingRendererComponent* ActiveRendererComponent = Toolkit->GetActiveRendererComponent();
37 Если (!ensureMsgf(RootComponent && ActiveRendererComponent, TEXT("Cannot add a new fixture group to pixel mapping, root component is invalid or there is no active renderer component")))
39   Завершает вызов без значения
42 Объявляет — const FScopedTransaction AddNewFixtureGroupTransaction(LOCTEXT("AddNewFixtureGroupTransaction", "Add Fixture Group to Pixel Mapping"));
43 Вызывает RootComponent->Modify()
45 Объявляет — const TArray<UDMXPixelMappingFixtureGroupComponent*> OtherFixtureGroupComponents = GetFixtureGroupComponentsOfSameLibrary();
47 Объявляет — const TSharedRef<FDMXPixelMappingComponentTemplate> Template = MakeShared<FDMXPixelMappingComponentTemplate>(UDMXPixelMappingFixtureGroupComponent::StaticClass());
48 Объявляет — const TArray<UDMXPixelMappingBaseComponent*> NewComponents = WeakToolkit.Pin()->CreateComponentsFromTemplates(RootComponent, ActiveRendererComponent, TArray<TSharedPtr<FDMXPixelMappingComponentTemplate>>{ Template });
49 Если (!ensureMsgf(NewComponents.Num() == 1 && NewComponents[0]->GetClass() == UDMXPixelMappingFixtureGroupComponent::StaticClass(), TEXT("Cannot find newly added Fixture Group Component.")))
51   Завершает вызов без значения
55 Объявляет — UDMXPixelMappingFixtureGroupComponent* NewFixtureGroupComponent = CastChecked<UDMXPixelMappingFixtureGroupComponent>(NewComponents[0]);
56 Вызывает SelectFixtureGroupComponent(NewFixtureGroupComponent)
58 Если (OtherFixtureGroupComponents.IsEmpty())
61   Если (Toolkit->CanPerformCommandsOnGroup())
63     Объявляет — constexpr bool bTransacted = false;
64     Вызывает Toolkit->SizeGroupToTexture(bTransacted)
67 Иначе
70   Объявляет — const UDMXPixelMappingFixtureGroupComponent* const* MostOffsetOtherPtr = Algo::MaxElementBy(OtherFixtureGroupComponents, [](const UDMXPixelMappingFixtureGroupComponent* Other) { return Other->GetPosition().Length(); });
75   Вызывает checkf(MostOffsetOtherPtr, TEXT("No result from array that was tested to not be empty."))
77   Объявляет — FVector2D NewSize = ActiveRendererComponent->GetSize();
78   Объявляет — FVector2D NewPosition = (*MostOffsetOtherPtr)->GetPosition() + FVector2D(FMath::Max(1.f, NewSize.X / 16), FMath::Max(1.f, NewSize.Y / 16));
80   Вызывает NewFixtureGroupComponent->SetPosition(NewPosition)
81   Вызывает NewFixtureGroupComponent->SetSize(NewSize)
82   Вызывает NewFixtureGroupComponent->ZOrderTopmost()
85 Вызывает UpdateFixtureGroupFromSelection(InWeakToolkit)
```

<a id="sym-871718"></a>

## UDMXPixelMappingDMXLibraryViewModel::CreateAndSetNewFixtureGroup::__anon9d861b080102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.cpp, строка 72 · function

```
UDMXPixelMappingDMXLibraryViewModel::CreateAndSetNewFixtureGroup::__anon9d861b080102(const UDMXPixelMappingFixtureGroupComponent* Other)
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — []
73 Возвращает Other->GetPosition().Length()
```

<a id="sym-871719"></a>

## UDMXPixelMappingDMXLibraryViewModel::UpdateFixtureGroupFromSelection

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.cpp, строка 88 · function

```
void UDMXPixelMappingDMXLibraryViewModel::UpdateFixtureGroupFromSelection(TWeakPtr<FDMXPixelMappingToolkit> InWeakToolkit)
```

AST · строки 88–124

```
90 Если (!InWeakToolkit.IsValid())
92   Завершает вызов без значения
94 Записывает в WeakToolkit значение InWeakToolkit
95 Объявляет — const TSharedRef<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin().ToSharedRef();
98 Объявляет — const TSet<FDMXPixelMappingComponentReference>& SelectedComponents = Toolkit->GetSelectedComponents();
99 Объявляет — TArray<UDMXPixelMappingFixtureGroupComponent*> FixtureGroupComponents;
100 Перебор — for (const FDMXPixelMappingComponentReference& ComponentReference : SelectedComponents)
102   Цикл — for (UDMXPixelMappingBaseComponent* Component = ComponentReference.GetComponent(); Component != nullptr; Component = Component->GetParent())
104     Если (Component->GetClass() == UDMXPixelMappingFixtureGroupComponent::StaticClass())
106       Вызывает FixtureGroupComponents.AddUnique(CastChecked<UDMXPixelMappingFixtureGroupComponent>(Component))
112 Если (FixtureGroupComponents.IsEmpty() || FixtureGroupComponents.Num() > 1)
114   Записывает в DMXLibrary значение nullptr
115   Записывает в WeakFixtureGroupComponent значение nullptr
116   Записывает в bMoreThanOneFixtureGroupSelected значение !FixtureGroupComponents.IsEmpty()
118 Иначе
120   Записывает в DMXLibrary значение FixtureGroupComponents[0]->DMXLibrary
121   Записывает в WeakFixtureGroupComponent значение FixtureGroupComponents[0]
122   Записывает в bMoreThanOneFixtureGroupSelected значение false
```

<a id="sym-871720"></a>

## UDMXPixelMappingDMXLibraryViewModel::SetNewComponentsUsePatchColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.cpp, строка 126 · function

```
void UDMXPixelMappingDMXLibraryViewModel::SetNewComponentsUsePatchColor(bool bUsePatchColor)
```

AST · строки 126–133

```
128 Объявляет — UDMXPixelMapping* PixelMapping = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetDMXPixelMapping() : nullptr;
129 Если (PixelMapping)
131   Записывает в PixelMapping->bNewComponentsUsePatchColor значение bUsePatchColor
```

<a id="sym-871721"></a>

## UDMXPixelMappingDMXLibraryViewModel::ShouldNewComponentsUsePatchColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.cpp, строка 135 · function

```
bool UDMXPixelMappingDMXLibraryViewModel::ShouldNewComponentsUsePatchColor() const
```

AST · строки 135–139

```
137 Объявляет — const UDMXPixelMapping* PixelMapping = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetDMXPixelMapping() : nullptr;
138 Возвращает PixelMapping ? PixelMapping->bNewComponentsUsePatchColor : false
```

<a id="sym-871722"></a>

## UDMXPixelMappingDMXLibraryViewModel::AddFixturePatchesEnsured

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.cpp, строка 141 · function

```
void UDMXPixelMappingDMXLibraryViewModel::AddFixturePatchesEnsured(const TArray<UDMXEntityFixturePatch * > & FixturePatches)
```

AST · строки 141–232

```
143 Объявляет — const TSharedPtr<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin();
144 Если (FixturePatches.IsEmpty() || !Toolkit.IsValid())
146   Завершает вызов без значения
150 Объявляет — UDMXLibrary* CommonDMXLibrary = FixturePatches[0] ? FixturePatches[0]->GetParentLibrary() : nullptr;
151 Если (!ensureMsgf(WeakFixtureGroupComponent.IsValid() && CommonDMXLibrary && CommonDMXLibrary == WeakFixtureGroupComponent->DMXLibrary, TEXT("Cannot add Fixture Patches to a Fixture Group that doesn't use the Library of the patches")))
153   Завершает вызов без значения
155 Объявляет — UDMXPixelMappingFixtureGroupComponent* FixtureGroupComponent = WeakFixtureGroupComponent.Get();
158 Объявляет — const UDMXEntityFixturePatch* const * FixturePatchOfDifferentLibraryPtr = Algo::FindByPredicate(FixturePatches, [CommonDMXLibrary](const UDMXEntityFixturePatch* FixturePatch) { return FixturePatch && FixturePatch->GetParentLibrary() != CommonDMXLibrary; });
162 Если (!ensureMsgf(!FixturePatchOfDifferentLibraryPtr, TEXT("Cannot add Fixture Patches to Pixel Mapping. Patches don't share a common library")))
164   Объявляет — const FString PreviousDMXLibraryName = CommonDMXLibrary->GetName();
165   Объявляет — const FString FixturePatchOfOtherLibraryName = (*FixturePatchOfDifferentLibraryPtr) ? (*FixturePatchOfDifferentLibraryPtr)->GetName() : TEXT("Invalid Fixture Patch");
166   Объявляет — const FString OtherLibraryName = (*FixturePatchOfDifferentLibraryPtr) && (*FixturePatchOfDifferentLibraryPtr)->GetParentLibrary() ? (*FixturePatchOfDifferentLibraryPtr)->GetParentLibrary()->GetName() : TEXT("Invalid DMX Library");
168   Вызывает UE_LOGF(LogDMXPixelMappingEditor, Warning, "Expected DMX Library '%ls', but Fixture Patch '%ls' uses DMX Library '%ls'", *PreviousDMXLibraryName, *FixturePatchOfOtherLibraryName, *OtherLibraryName)
169   Завершает вызов без значения
172 Объявляет — UDMXPixelMappingRootComponent* RootComponent = GetPixelMappingRootComponent();
173 Если (!ensureMsgf(RootComponent, TEXT("Unexpected Pixel Mappinng without root component. Cannot add Fixture Patches to Pixel Mapping.")))
175   Завершает вызов без значения
178 Объявляет — const float NumSteps = FixturePatches.Num();
179 Объявляет — FScopedSlowTask Task(NumSteps, LOCTEXT("AddFixturePatchesSlowTask", "Updating Pixel Mapping Editor..."));
180 Вызывает Task.MakeDialogDelayed(.5f)
182 Объявляет — TArray<TSharedPtr<FDMXPixelMappingComponentTemplate>> Templates;
183 Перебор — for (UDMXEntityFixturePatch* FixturePatch : FixturePatches)
185   Вызывает Task.EnterProgressFrame()
187   Если (!FixturePatch)
189     Переходит к следующей итерации — continue;
192   Объявляет — UDMXEntityFixtureType* FixtureType = FixturePatch->GetFixtureType();
193   Объявляет — const FDMXFixtureMode* ActiveModePtr = FixturePatch->GetActiveMode();
194   Если (FixtureType && ActiveModePtr)
196     Объявляет — const FDMXEntityFixturePatchRef FixturePatchRef(FixturePatch);
197     Если (ActiveModePtr->bFixtureMatrixEnabled)
199       Объявляет — const TSharedRef<FDMXPixelMappingComponentTemplate> FixturePatchMatrixTemplate = MakeShared<FDMXPixelMappingComponentTemplate>(UDMXPixelMappingMatrixComponent::StaticClass(), FixturePatchRef);
200       Вызывает Templates.Add(FixturePatchMatrixTemplate)
202     Иначе
204       Объявляет — const TSharedRef<FDMXPixelMappingComponentTemplate> FixturePatchItemTemplate = MakeShared<FDMXPixelMappingComponentTemplate>(UDMXPixelMappingFixtureGroupItemComponent::StaticClass(), FixturePatchRef);
205       Вызывает Templates.Add(FixturePatchItemTemplate)
210 Объявляет — const TArray<UDMXPixelMappingBaseComponent*> NewComponents = Toolkit->CreateComponentsFromTemplates(RootComponent, FixtureGroupComponent, Templates);
213 Объявляет — const TArray<UDMXEntityFixturePatch*> FixturePatchesInLibrary = CommonDMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
214 Объявляет — bool bLayoutEvenOverParent = FixturePatchesInLibrary.Num() > 1 && FixturePatchesInLibrary.Num() == FixturePatches.Num();
215 Если (bLayoutEvenOverParent)
217   Вызывает LayoutEvenOverParent(NewComponents)
219 Иначе
221   Вызывает LayoutAfterLastPatch(NewComponents)
225 Объявляет — TSet<FDMXPixelMappingComponentReference> ComponentReferencesToSelect;
226 Вызывает Algo::Transform(NewComponents, ComponentReferencesToSelect, [Toolkit](UDMXPixelMappingBaseComponent* Component) { return FDMXPixelMappingComponentReference(Toolkit, Component); })
231 Вызывает Toolkit->SelectComponents(ComponentReferencesToSelect)
```

<a id="sym-871723"></a>

## UDMXPixelMappingDMXLibraryViewModel::AddFixturePatchesEnsured::__anon9d861b080202

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.cpp, строка 159 · function

```
UDMXPixelMappingDMXLibraryViewModel::AddFixturePatchesEnsured::__anon9d861b080202(const UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — [CommonDMXLibrary]
160 Возвращает FixturePatch && FixturePatch->GetParentLibrary() != CommonDMXLibrary
```

<a id="sym-871724"></a>

## UDMXPixelMappingDMXLibraryViewModel::AddFixturePatchesEnsured::__anon9d861b080302

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.cpp, строка 228 · function

```
UDMXPixelMappingDMXLibraryViewModel::AddFixturePatchesEnsured::__anon9d861b080302(UDMXPixelMappingBaseComponent* Component)
```

Лямбда AST · строки 228–230

```
227 Захват лямбды — [Toolkit]
229 Возвращает FDMXPixelMappingComponentReference(Toolkit, Component)
```

<a id="sym-871725"></a>

## UDMXPixelMappingDMXLibraryViewModel::SaveFixturePatchListDescriptor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.cpp, строка 234 · function

```
void UDMXPixelMappingDMXLibraryViewModel::SaveFixturePatchListDescriptor(const FDMXReadOnlyFixturePatchListDescriptor & NewDescriptor)
```

AST · строки 234–238

```
236 Записывает в FixturePatchListDescriptor значение NewDescriptor
237 Вызывает SaveConfig()
```

<a id="sym-871726"></a>

## UDMXPixelMappingDMXLibraryViewModel::PostUndo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.cpp, строка 240 · function

```
void UDMXPixelMappingDMXLibraryViewModel::PostUndo(bool bSuccess)
```

Передаёт управление UpdateDMXLibraryFromComponent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 240–243

```
242 Вызывает UpdateDMXLibraryFromComponent()
```

<a id="sym-871727"></a>

## UDMXPixelMappingDMXLibraryViewModel::PostRedo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.cpp, строка 245 · function

```
void UDMXPixelMappingDMXLibraryViewModel::PostRedo(bool bSuccess)
```

Передаёт управление UpdateDMXLibraryFromComponent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 245–248

```
247 Вызывает UpdateDMXLibraryFromComponent()
```

<a id="sym-871728"></a>

## UDMXPixelMappingDMXLibraryViewModel::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.cpp, строка 250 · function

```
void UDMXPixelMappingDMXLibraryViewModel::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 250–269

```
252 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
254 Объявляет — TGuardValue<bool> ChangingPropertiesGuard(bChangingProperties, true);
256 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingDMXLibraryViewModel, DMXLibrary))
258   Если (WeakFixtureGroupComponent.IsValid())
260     Вызывает WeakFixtureGroupComponent->PreEditChange(UDMXPixelMappingFixtureGroupComponent::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDMXPixelMappingFixtureGroupComponent, DMXLibrary)))
261     Записывает в WeakFixtureGroupComponent->DMXLibrary значение DMXLibrary
262     Вызывает WeakFixtureGroupComponent->PostEditChange()
264     Вызывает RemoveInvalidPatches()
266     Вызывает OnDMXLibraryChanged.Broadcast()
```

<a id="sym-871729"></a>

## UDMXPixelMappingDMXLibraryViewModel::UpdateDMXLibraryFromComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.cpp, строка 271 · function

```
void UDMXPixelMappingDMXLibraryViewModel::UpdateDMXLibraryFromComponent()
```

AST · строки 271–285

```
273 Если (bChangingProperties)
275   Завершает вызов без значения
278 Объявляет — UDMXPixelMappingFixtureGroupComponent* FixtureGroupComponent = WeakFixtureGroupComponent.Get();
279 Если (FixtureGroupComponent)
281   Вызывает Modify()
282   Записывает в DMXLibrary значение FixtureGroupComponent->DMXLibrary
283   Вызывает RemoveInvalidPatches()
```

<a id="sym-871730"></a>

## UDMXPixelMappingDMXLibraryViewModel::RemoveInvalidPatches

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.cpp, строка 287 · function

```
void UDMXPixelMappingDMXLibraryViewModel::RemoveInvalidPatches()
```

AST · строки 287–312

```
289 Если (UDMXPixelMappingFixtureGroupComponent* FixtureGroupComponent = WeakFixtureGroupComponent.Get())
291   Объявляет — TArray<UDMXPixelMappingBaseComponent*> CachedChildren(WeakFixtureGroupComponent->Children);
292   Перебор — for (UDMXPixelMappingBaseComponent* ChildComponent : CachedChildren)
294     Если (UDMXPixelMappingFixtureGroupItemComponent* ChildGroupItem = Cast<UDMXPixelMappingFixtureGroupItemComponent>(ChildComponent))
296       Если (ChildGroupItem->FixturePatchRef.GetFixturePatch() && ChildGroupItem->FixturePatchRef.GetFixturePatch()->GetParentLibrary() != FixtureGroupComponent->DMXLibrary)
299         Вызывает FixtureGroupComponent->RemoveChild(ChildGroupItem)
302     Иначе
302       Если (UDMXPixelMappingMatrixComponent* ChildMatrix = Cast<UDMXPixelMappingMatrixComponent>(ChildComponent))
304         Если (ChildMatrix->FixturePatchRef.GetFixturePatch() && ChildMatrix->FixturePatchRef.GetFixturePatch()->GetParentLibrary() != FixtureGroupComponent->DMXLibrary)
307           Вызывает FixtureGroupComponent->RemoveChild(ChildMatrix)
310   Операция — ;
```

<a id="sym-871731"></a>

## UDMXPixelMappingDMXLibraryViewModel::LayoutEvenOverParent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.cpp, строка 314 · function

```
void UDMXPixelMappingDMXLibraryViewModel::LayoutEvenOverParent(const TArray<UDMXPixelMappingBaseComponent * > Components)
```

AST · строки 314–349

```
316 Объявляет — UDMXPixelMappingFixtureGroupComponent* FixtureGroupComponent = WeakFixtureGroupComponent.Get();
317 Если (!ensureMsgf(FixtureGroupComponent, TEXT("Cannot layout fixture group items over fixture group component. Fixture group component is invalid")))
319   Завершает вызов без значения
322 Объявляет — const double RestoreRotation = FixtureGroupComponent->GetRotation();
323 Вызывает FixtureGroupComponent->SetRotation(0.0)
325 Объявляет — const int32 Columns = FMath::RoundFromZero(FMath::Sqrt((float)Components.Num()));
326 Объявляет — const int32 Rows = FMath::RoundFromZero((float)Components.Num() / Columns);
327 Объявляет — const FVector2D Size = FVector2D(FixtureGroupComponent->GetSize().X / Columns, FixtureGroupComponent->GetSize().Y / Rows);
329 Объявляет — const FVector2D ParentPosition = FixtureGroupComponent->GetPosition();
330 Объявляет — int32 Column = -1;
331 Объявляет — int32 Row = 0;
332 Перебор — for (UDMXPixelMappingBaseComponent* Component : Components)
334   Если (UDMXPixelMappingOutputComponent* OutputComponent = Cast<UDMXPixelMappingOutputComponent>(Component))
336     Операция — Column++
337     Если (Column >= Columns)
339       Записывает в Column значение 0
340       Операция — Row++
342     Объявляет — const FVector2D Position = ParentPosition + FVector2D(Column * Size.X, Row * Size.Y);
343     Вызывает OutputComponent->SetPosition(Position)
344     Вызывает OutputComponent->SetSize(Size)
348 Вызывает FixtureGroupComponent->SetRotation(RestoreRotation)
```

<a id="sym-871732"></a>

## UDMXPixelMappingDMXLibraryViewModel::LayoutAfterLastPatch

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.cpp, строка 351 · function

```
void UDMXPixelMappingDMXLibraryViewModel::LayoutAfterLastPatch(const TArray<UDMXPixelMappingBaseComponent * > Components)
```

AST · строки 351–438

```
353 Если (Components.IsEmpty() || !DMXLibrary)
355   Завершает вызов без значения
357 Объявляет — const TArray<UDMXEntityFixturePatch*> Patches = DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
358 Если (Patches.IsEmpty())
360   Завершает вызов без значения
363 Объявляет — UDMXPixelMappingOutputComponent* FirstComponentToLayout = Cast<UDMXPixelMappingOutputComponent>(Components[0]);
365 Объявляет — UDMXPixelMappingFixtureGroupComponent* FixtureGroupComponent = WeakFixtureGroupComponent.Get();
366 Если (!ensureMsgf(FixtureGroupComponent, TEXT("Cannot layout fixture group items over fixture group component. Fixture group component is invalid")))
368   Завершает вызов без значения
371 Объявляет — const double RestoreRotation = FixtureGroupComponent->GetRotation();
372 Вызывает FixtureGroupComponent->SetRotation(0.0)
375 Объявляет — TArray<UDMXPixelMappingBaseComponent*> OtherComponentsInGroup;
376 Перебор — for (UDMXPixelMappingBaseComponent* Child : FixtureGroupComponent->GetChildren())
378   Если (!Components.Contains(Child))
380     Вызывает OtherComponentsInGroup.Add(Child)
385 Объявляет — FVector2D NextPosition = FixtureGroupComponent->GetPosition();
386 Перебор — for (UDMXPixelMappingBaseComponent* OtherComponent : OtherComponentsInGroup)
388   Если (UDMXPixelMappingOutputComponent* OtherOutputComponent = Cast<UDMXPixelMappingOutputComponent>(OtherComponent))
390     Записывает в NextPosition.X значение FMath::Max(NextPosition.X, OtherOutputComponent->GetPosition().X + OtherOutputComponent->GetSize().X)
391     Если (NextPosition.X + FirstComponentToLayout->GetSize().X > FixtureGroupComponent->GetPosition().X + FixtureGroupComponent->GetSize().X)
393       Записывает в NextPosition.X значение FixtureGroupComponent->GetPosition().X
394       Обновляет NextPosition.Y операцией += с FirstComponentToLayout->GetSize().Y
400 Объявляет — float RowHeight = 0.f;
401 Перебор — for (UDMXPixelMappingBaseComponent* Component : Components)
403   Если (UDMXPixelMappingOutputComponent* OutputComponent = Cast<UDMXPixelMappingOutputComponent>(Component))
405     Записывает в NextPosition значение NextPosition - FLT_EPSILON * 2.f
406     Вызывает OutputComponent->SetPosition(NextPosition)
408     Если (OutputComponent->IsOverParent())
410       Записывает в RowHeight значение FMath::Max(OutputComponent->GetSize().Y, RowHeight)
411       Записывает в NextPosition значение FVector2D(NextPosition.X + OutputComponent->GetSize().X, NextPosition.Y)
413     Иначе
416       Объявляет — FVector2D NewRowPosition = FVector2D(FixtureGroupComponent->GetPosition().X, NextPosition.Y + RowHeight);
417       Объявляет — const FVector2D NextPositionOnNewRow = FVector2D(NewRowPosition.X + OutputComponent->GetSize().X, NewRowPosition.Y);
419       Вызывает OutputComponent->SetPosition(NextPositionOnNewRow)
421       Если (OutputComponent->IsOverParent())
423         Записывает в NextPosition значение FVector2D(NewRowPosition.X + OutputComponent->GetSize().X, NewRowPosition.Y)
424         Записывает в RowHeight значение OutputComponent->GetSize().Y
426       Иначе
429         Вызывает OutputComponent->SetPosition(NextPosition)
431         Записывает в NextPosition значение FVector2D(NextPosition.X + OutputComponent->GetSize().X, NextPosition.Y)
437 Вызывает FixtureGroupComponent->SetRotation(RestoreRotation)
```

<a id="sym-871733"></a>

## UDMXPixelMappingDMXLibraryViewModel::SelectFixtureGroupComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.cpp, строка 440 · function

```
void UDMXPixelMappingDMXLibraryViewModel::SelectFixtureGroupComponent(UDMXPixelMappingFixtureGroupComponent * FixtureGroupComponent)
```

AST · строки 440–448

```
442 Если (const TSharedPtr<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin())
444   Объявляет — const FDMXPixelMappingComponentReference ComponentRefToSelect(Toolkit, FixtureGroupComponent);
445   Объявляет — const TSet<FDMXPixelMappingComponentReference> NewSelection{ ComponentRefToSelect };
446   Вызывает Toolkit->SelectComponents(NewSelection)
```

<a id="sym-871734"></a>

## UDMXPixelMappingDMXLibraryViewModel::GetPixelMappingRootComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.cpp, строка 450 · function

```
UDMXPixelMappingRootComponent * UDMXPixelMappingDMXLibraryViewModel::GetPixelMappingRootComponent() const
```

AST · строки 450–456

```
452 Объявляет — const TSharedPtr<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.IsValid() ? WeakToolkit.Pin() : nullptr;
453 Объявляет — UDMXPixelMapping* PixelMapping = Toolkit.IsValid() ? Toolkit->GetDMXPixelMapping() : nullptr;
455 Возвращает PixelMapping ? PixelMapping->GetRootComponent() : nullptr
```

<a id="sym-871735"></a>

## UDMXPixelMappingDMXLibraryViewModel::GetFixtureGroupComponentsOfSameLibrary

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.cpp, строка 458 · function

```
TArray<UDMXPixelMappingFixtureGroupComponent * > UDMXPixelMappingDMXLibraryViewModel::GetFixtureGroupComponentsOfSameLibrary() const
```

AST · строки 458–474

```
460 Объявляет — TArray<UDMXPixelMappingFixtureGroupComponent*> FixtureGroupComponents;
461 Объявляет — UDMXPixelMappingRendererComponent* RendererComponent = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetActiveRendererComponent() : nullptr;
462 Если (RendererComponent)
464   Перебор — for (UDMXPixelMappingBaseComponent* Child : RendererComponent->GetChildren())
466     Если (UDMXPixelMappingFixtureGroupComponent* GroupComponent = Cast<UDMXPixelMappingFixtureGroupComponent>(Child))
468       Вызывает FixtureGroupComponents.Add(GroupComponent)
473 Возвращает FixtureGroupComponents
```

<a id="sym-871736"></a>

## UDMXPixelMappingDMXLibraryViewModel::CreateAndSetNewFixtureGroup

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.h, строка 33 · prototype

```
void UDMXPixelMappingDMXLibraryViewModel::CreateAndSetNewFixtureGroup(TWeakPtr<FDMXPixelMappingToolkit> InWeakToolkit)
```

[Разбор связанной реализации](symbols-0872.md#sym-871717)

Комментарий исходника

```
Adds a fixture group to pixel mapping. Sets it for this model
```

<a id="sym-871737"></a>

## UDMXPixelMappingDMXLibraryViewModel::UpdateFixtureGroupFromSelection

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.h, строка 36 · prototype

```
void UDMXPixelMappingDMXLibraryViewModel::UpdateFixtureGroupFromSelection(TWeakPtr<FDMXPixelMappingToolkit> InWeakToolkit)
```

[Разбор связанной реализации](symbols-0872.md#sym-871719)

Комментарий исходника

```
Sets the fixture group for this model from what's currently selected. Note only single selection is supported as of 5.3
```

<a id="sym-871738"></a>

## UDMXPixelMappingDMXLibraryViewModel::SetNewComponentsUsePatchColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.h, строка 39 · prototype

```
void UDMXPixelMappingDMXLibraryViewModel::SetNewComponentsUsePatchColor(bool bUsePatchColor)
```

[Разбор связанной реализации](symbols-0872.md#sym-871720)

Комментарий исходника

```
Sets if new components should use the patch color
```

<a id="sym-871739"></a>

## UDMXPixelMappingDMXLibraryViewModel::ShouldNewComponentsUsePatchColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.h, строка 42 · prototype

```
bool UDMXPixelMappingDMXLibraryViewModel::ShouldNewComponentsUsePatchColor() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871721)

Комментарий исходника

```
Returns true if new components should use the patch color
```

<a id="sym-871740"></a>

## UDMXPixelMappingDMXLibraryViewModel::AddFixturePatchesEnsured

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.h, строка 45 · prototype

```
void UDMXPixelMappingDMXLibraryViewModel::AddFixturePatchesEnsured(const TArray<UDMXEntityFixturePatch * > & FixturePatches)
```

[Разбор связанной реализации](symbols-0872.md#sym-871722)

Комментарий исходника

```
Adds specified fixture patches to the pixel mapping. Ensures all patches are of the same library as the one of the current group.
```

<a id="sym-871741"></a>

## UDMXPixelMappingDMXLibraryViewModel::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.h, строка 48 · function

```
UDMXLibrary * UDMXPixelMappingDMXLibraryViewModel::GetDMXLibrary() const
```

AST · строки 48–48

```
48 Возвращает DMXLibrary
```

<a id="sym-871742"></a>

## UDMXPixelMappingDMXLibraryViewModel::GetFixtureGroupComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.h, строка 51 · function

```
UDMXPixelMappingFixtureGroupComponent * UDMXPixelMappingDMXLibraryViewModel::GetFixtureGroupComponent() const
```

Возвращает результат WeakFixtureGroupComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает WeakFixtureGroupComponent.Get()
```

<a id="sym-871743"></a>

## UDMXPixelMappingDMXLibraryViewModel::IsMoreThanOneFixtureGroupSelected

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.h, строка 54 · function

```
bool UDMXPixelMappingDMXLibraryViewModel::IsMoreThanOneFixtureGroupSelected() const
```

AST · строки 54–54

```
54 Возвращает bMoreThanOneFixtureGroupSelected
```

<a id="sym-871744"></a>

## UDMXPixelMappingDMXLibraryViewModel::GetFixturePatchListDescriptor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.h, строка 57 · function

```
const FDMXReadOnlyFixturePatchListDescriptor & UDMXPixelMappingDMXLibraryViewModel::GetFixturePatchListDescriptor() const
```

Границы Ctags · строки 57–57

```
57 Возвращает FixturePatchListDescriptor
```

<a id="sym-871745"></a>

## UDMXPixelMappingDMXLibraryViewModel::SaveFixturePatchListDescriptor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.h, строка 60 · prototype

```
void UDMXPixelMappingDMXLibraryViewModel::SaveFixturePatchListDescriptor(const FDMXReadOnlyFixturePatchListDescriptor & NewDescriptor)
```

[Разбор связанной реализации](symbols-0872.md#sym-871725)

Комментарий исходника

```
Saves the fixture patch list descriptor
```

<a id="sym-871746"></a>

## UDMXPixelMappingDMXLibraryViewModel::PostUndo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.h, строка 67 · prototype

```
void UDMXPixelMappingDMXLibraryViewModel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0872.md#sym-871726)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-871747"></a>

## UDMXPixelMappingDMXLibraryViewModel::PostRedo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.h, строка 68 · prototype

```
void UDMXPixelMappingDMXLibraryViewModel::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0872.md#sym-871727)

<a id="sym-871748"></a>

## UDMXPixelMappingDMXLibraryViewModel::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.h, строка 72 · prototype

```
void UDMXPixelMappingDMXLibraryViewModel::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0872.md#sym-871728)

Комментарий исходника

```
Begin UObject interface
```

<a id="sym-871749"></a>

## UDMXPixelMappingDMXLibraryViewModel::UpdateDMXLibraryFromComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.h, строка 77 · prototype

```
void UDMXPixelMappingDMXLibraryViewModel::UpdateDMXLibraryFromComponent()
```

[Разбор связанной реализации](symbols-0872.md#sym-871729)

Комментарий исходника

```
Updates the DMX Library from the component
```

<a id="sym-871750"></a>

## UDMXPixelMappingDMXLibraryViewModel::RemoveInvalidPatches

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.h, строка 80 · prototype

```
void UDMXPixelMappingDMXLibraryViewModel::RemoveInvalidPatches()
```

[Разбор связанной реализации](symbols-0872.md#sym-871730)

Комментарий исходника

```
Removes invalid patches from pixel mapping
```

<a id="sym-871751"></a>

## UDMXPixelMappingDMXLibraryViewModel::SelectFixtureGroupComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.h, строка 83 · prototype

```
void UDMXPixelMappingDMXLibraryViewModel::SelectFixtureGroupComponent(UDMXPixelMappingFixtureGroupComponent * FixtureGroupComponent)
```

[Разбор связанной реализации](symbols-0872.md#sym-871733)

Комментарий исходника

```
Selects the fixture group component
```

<a id="sym-871752"></a>

## UDMXPixelMappingDMXLibraryViewModel::LayoutEvenOverParent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.h, строка 86 · prototype

```
void UDMXPixelMappingDMXLibraryViewModel::LayoutEvenOverParent(const TArray<UDMXPixelMappingBaseComponent * > Components)
```

[Разбор связанной реализации](symbols-0872.md#sym-871731)

Комментарий исходника

```
Layouts components evenly over the parent group
```

<a id="sym-871753"></a>

## UDMXPixelMappingDMXLibraryViewModel::LayoutAfterLastPatch

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.h, строка 89 · prototype

```
void UDMXPixelMappingDMXLibraryViewModel::LayoutAfterLastPatch(const TArray<UDMXPixelMappingBaseComponent * > Components)
```

[Разбор связанной реализации](symbols-0872.md#sym-871732)

Комментарий исходника

```
Layouts components after the last patch in the parent group
```

<a id="sym-871754"></a>

## UDMXPixelMappingDMXLibraryViewModel::GetPixelMappingRootComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.h, строка 92 · prototype

```
UDMXPixelMappingRootComponent * UDMXPixelMappingDMXLibraryViewModel::GetPixelMappingRootComponent() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871734)

Комментарий исходника

```
Returns the root component of the pixel mapping
```

<a id="sym-871755"></a>

## UDMXPixelMappingDMXLibraryViewModel::GetFixtureGroupComponentsOfSameLibrary

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingDMXLibraryViewModel.h, строка 95 · prototype

```
TArray<UDMXPixelMappingFixtureGroupComponent * > UDMXPixelMappingDMXLibraryViewModel::GetFixtureGroupComponentsOfSameLibrary() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871735)

Комментарий исходника

```
Gets all fixture groups that use the same library as the current fixture group in use
```

<a id="sym-871756"></a>

## FDMXPixelMappingHierarchyItem::CreateNew

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.cpp, строка 16 · function

```
TSharedRef<FDMXPixelMappingHierarchyItem> FDMXPixelMappingHierarchyItem::CreateNew(TWeakPtr<FDMXPixelMappingToolkit> InToolkit)
```

AST · строки 16–22

```
18 Объявляет — const TSharedRef<FDMXPixelMappingHierarchyItem> NewObject = MakeShareable(new FDMXPixelMappingHierarchyItem(InToolkit));
19 Вызывает NewObject->Initialize()
21 Возвращает NewObject
```

<a id="sym-871757"></a>

## FDMXPixelMappingHierarchyItem::GetItemAndChildrenRecursive

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.cpp, строка 24 · function

```
TArray<TSharedPtr<FDMXPixelMappingHierarchyItem>> FDMXPixelMappingHierarchyItem::GetItemAndChildrenRecursive()
```

AST · строки 24–35

```
26 Объявляет — TArray<TSharedPtr<FDMXPixelMappingHierarchyItem>> Result;
27 Вызывает Result.Add(AsShared())
29 Перебор — for (const TSharedPtr<FDMXPixelMappingHierarchyItem>& Item : Children)
31   Вызывает Result.Append(Item->GetItemAndChildrenRecursive())
34 Возвращает Result
```

<a id="sym-871758"></a>

## FDMXPixelMappingHierarchyItem::HasEditorColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.cpp, строка 37 · function

```
bool FDMXPixelMappingHierarchyItem::HasEditorColor() const
```

AST · строки 37–40

```
39 Возвращает WeakComponent.Get() ? WeakComponent->IsA(UDMXPixelMappingOutputDMXComponent::StaticClass()) : false
```

<a id="sym-871759"></a>

## FDMXPixelMappingHierarchyItem::GetEditorColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.cpp, строка 42 · function

```
FLinearColor FDMXPixelMappingHierarchyItem::GetEditorColor() const
```

AST · строки 42–49

```
44 Если (UDMXPixelMappingOutputDMXComponent* OutputComponent = Cast<UDMXPixelMappingOutputDMXComponent>(WeakComponent.Get()))
46   Возвращает OutputComponent->GetEditorColor()
48 Возвращает FLinearColor::Red
```

<a id="sym-871760"></a>

## FDMXPixelMappingHierarchyItem::GetComponentNameText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.cpp, строка 51 · function

```
FText FDMXPixelMappingHierarchyItem::GetComponentNameText() const
```

AST · строки 51–56

```
53 Возвращает WeakComponent.IsValid() ? FText::FromString(WeakComponent->GetUserName()) : FText::GetEmpty()
```

<a id="sym-871761"></a>

## FDMXPixelMappingHierarchyItem::GetFixtureIDText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.cpp, строка 58 · function

```
FText FDMXPixelMappingHierarchyItem::GetFixtureIDText() const
```

AST · строки 58–66

```
60 Объявляет — const UDMXPixelMappingOutputDMXComponent* OutputDMXComponent = Cast<UDMXPixelMappingOutputDMXComponent>(WeakComponent.Get());
61 Объявляет — const UDMXEntityFixturePatch* FixturePatch = OutputDMXComponent ? OutputDMXComponent->FixturePatchRef.GetFixturePatch() : nullptr;
63 Возвращает FixturePatch ? FText::FromString(FString::FromInt(FixturePatch->GetFixtureID())) : FText::GetEmpty()
```

<a id="sym-871762"></a>

## FDMXPixelMappingHierarchyItem::GetPatchText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.cpp, строка 68 · function

```
FText FDMXPixelMappingHierarchyItem::GetPatchText() const
```

AST · строки 68–79

```
70 Если (UDMXPixelMappingOutputDMXComponent* OutputDMXComponent = Cast<UDMXPixelMappingOutputDMXComponent>(WeakComponent.Get()))
72   Если (UDMXEntityFixturePatch* FixturePatch = OutputDMXComponent->FixturePatchRef.GetFixturePatch())
74     Объявляет — const FString PatchString = FString::FromInt(FixturePatch->GetUniverseID()) + TEXT(".") + FString::FromInt(FixturePatch->GetStartingChannel());
75     Возвращает FText::FromString(PatchString)
78 Возвращает FText::GetEmpty()
```

<a id="sym-871763"></a>

## FDMXPixelMappingHierarchyItem::GetAbsoluteChannel

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.cpp, строка 81 · function

```
int64 FDMXPixelMappingHierarchyItem::GetAbsoluteChannel() const
```

AST · строки 81–91

```
83 Если (UDMXPixelMappingOutputDMXComponent* OutputDMXComponent = Cast<UDMXPixelMappingOutputDMXComponent>(WeakComponent.Get()))
85   Если (UDMXEntityFixturePatch* FixturePatch = OutputDMXComponent->FixturePatchRef.GetFixturePatch())
87     Возвращает FixturePatch->GetUniverseID() * DMX_UNIVERSE_SIZE + FixturePatch->GetStartingChannel()
90 Возвращает -1
```

<a id="sym-871764"></a>

## FDMXPixelMappingHierarchyItem::IsExpanded

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.cpp, строка 93 · function

```
bool FDMXPixelMappingHierarchyItem::IsExpanded() const
```

AST · строки 93–101

```
95 Если (UDMXPixelMappingBaseComponent* BaseComponent = Cast<UDMXPixelMappingBaseComponent>(WeakComponent.Get()))
97   Возвращает BaseComponent->bExpanded
100 Возвращает false
```

<a id="sym-871765"></a>

## FDMXPixelMappingHierarchyItem::SetIsExpanded

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.cpp, строка 103 · function

```
void FDMXPixelMappingHierarchyItem::SetIsExpanded(bool bExpanded)
```

AST · строки 103–111

```
105 Объявляет — UDMXPixelMappingBaseComponent* BaseComponent = Cast<UDMXPixelMappingBaseComponent>(WeakComponent.Get());
106 Если (BaseComponent && BaseComponent->bExpanded != bExpanded)
108   Вызывает BaseComponent->Modify()
109   Записывает в BaseComponent->bExpanded значение bExpanded
```

<a id="sym-871766"></a>

## FDMXPixelMappingHierarchyItem::ReverseChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.cpp, строка 113 · function

```
void FDMXPixelMappingHierarchyItem::ReverseChildren()
```

Передаёт управление Algo::Reverse с аргументами Children. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает Algo::Reverse(Children)
```

<a id="sym-871767"></a>

## FDMXPixelMappingHierarchyItem::FDMXPixelMappingHierarchyItem

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.cpp, строка 118 · function

```
FDMXPixelMappingHierarchyItem::FDMXPixelMappingHierarchyItem(TWeakPtr<FDMXPixelMappingToolkit> InToolkit)
```

AST · строки 118–132

```
119 Инициализирует — : WeakToolkit(InToolkit)
121 Объявляет — const TSharedPtr<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin();
122 Если (!Toolkit.IsValid())
124   Завершает вызов без значения
127 Объявляет — UDMXPixelMapping* DMXPixelMapping = Toolkit->GetDMXPixelMapping();
128 Если (DMXPixelMapping && DMXPixelMapping->RootComponent)
130   Записывает в WeakComponent значение DMXPixelMapping->RootComponent
```

<a id="sym-871768"></a>

## FDMXPixelMappingHierarchyItem::FDMXPixelMappingHierarchyItem

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.cpp, строка 134 · function

```
FDMXPixelMappingHierarchyItem::FDMXPixelMappingHierarchyItem(TWeakPtr<FDMXPixelMappingToolkit> InToolkit,UDMXPixelMappingBaseComponent * InComponent)
```

AST · строки 134–137

```
135 Инициализирует — : WeakComponent(InComponent) , WeakToolkit(InToolkit)
137 Пустое тело функции.
```

<a id="sym-871769"></a>

## FDMXPixelMappingHierarchyItem::Initialize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.cpp, строка 139 · function

```
void FDMXPixelMappingHierarchyItem::Initialize()
```

Передаёт управление BuildChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает BuildChildren()
```

<a id="sym-871770"></a>

## FDMXPixelMappingHierarchyItem::BuildChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.cpp, строка 144 · function

```
void FDMXPixelMappingHierarchyItem::BuildChildren(UDMXPixelMappingBaseComponent * ParentPixelMappingComponent)
```

AST · строки 144–163

```
146 Объявляет — const TSharedPtr<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin();
147 Объявляет — UDMXPixelMappingBaseComponent* Component = WeakComponent.Get();
148 Если (!Toolkit.IsValid() || !Component)
150   Завершает вызов без значения
153 Перебор — for (UDMXPixelMappingBaseComponent* ChildComponent : Component->GetChildren())
155   Если (ChildComponent)
157     Объявляет — const TSharedRef<FDMXPixelMappingHierarchyItem> ChildItem = MakeShareable(new FDMXPixelMappingHierarchyItem(Toolkit, ChildComponent));
158     Вызывает ChildItem->Initialize()
160     Вызывает Children.Add(ChildItem)
```

<a id="sym-871771"></a>

## FDMXPixelMappingHierarchyItem::CreateNew

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.h, строка 23 · prototype

```
TSharedRef<FDMXPixelMappingHierarchyItem> FDMXPixelMappingHierarchyItem::CreateNew(TWeakPtr<FDMXPixelMappingToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0872.md#sym-871756)

Комментарий исходника

```
Creates a new instance
```

<a id="sym-871772"></a>

## FDMXPixelMappingHierarchyItem::GetItemAndChildrenRecursive

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.h, строка 26 · prototype

```
TArray<TSharedPtr<FDMXPixelMappingHierarchyItem>> FDMXPixelMappingHierarchyItem::GetItemAndChildrenRecursive()
```

[Разбор связанной реализации](symbols-0872.md#sym-871757)

Комментарий исходника

```
Returns this item and all its children
```

<a id="sym-871773"></a>

## FDMXPixelMappingHierarchyItem::HasEditorColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.h, строка 29 · prototype

```
bool FDMXPixelMappingHierarchyItem::HasEditorColor() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871758)

Комментарий исходника

```
Returns true if this row has an editor color
```

<a id="sym-871774"></a>

## FDMXPixelMappingHierarchyItem::GetEditorColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.h, строка 32 · prototype

```
FLinearColor FDMXPixelMappingHierarchyItem::GetEditorColor() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871759)

Комментарий исходника

```
Returns the editor color. Optional return value is only set if the component can display an editor color
```

<a id="sym-871775"></a>

## FDMXPixelMappingHierarchyItem::GetComponentNameText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.h, строка 35 · prototype

```
FText FDMXPixelMappingHierarchyItem::GetComponentNameText() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871760)

Комментарий исходника

```
Returns the component name
```

<a id="sym-871776"></a>

## FDMXPixelMappingHierarchyItem::GetFixtureIDText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.h, строка 38 · prototype

```
FText FDMXPixelMappingHierarchyItem::GetFixtureIDText() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871761)

Комментарий исходника

```
Returns the fixture ID text
```

<a id="sym-871777"></a>

## FDMXPixelMappingHierarchyItem::GetPatchText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.h, строка 41 · prototype

```
FText FDMXPixelMappingHierarchyItem::GetPatchText() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871762)

Комментарий исходника

```
Returns the patch text
```

<a id="sym-871778"></a>

## FDMXPixelMappingHierarchyItem::GetAbsoluteChannel

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.h, строка 44 · prototype

```
int64 FDMXPixelMappingHierarchyItem::GetAbsoluteChannel() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871763)

Комментарий исходника

```
Gets the absolute channel of the patch of the component. Returns -1 if this item doesn't have a patch
```

<a id="sym-871779"></a>

## FDMXPixelMappingHierarchyItem::IsExpanded

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.h, строка 47 · prototype

```
bool FDMXPixelMappingHierarchyItem::IsExpanded() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871764)

Комментарий исходника

```
Returns true if this item is expanded
```

<a id="sym-871780"></a>

## FDMXPixelMappingHierarchyItem::SetIsExpanded

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.h, строка 50 · prototype

```
void FDMXPixelMappingHierarchyItem::SetIsExpanded(bool bExpanded)
```

[Разбор связанной реализации](symbols-0872.md#sym-871765)

Комментарий исходника

```
Sets if the item is expanded
```

<a id="sym-871781"></a>

## FDMXPixelMappingHierarchyItem::StableSortChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.h, строка 54 · function

```
void FDMXPixelMappingHierarchyItem::StableSortChildren(ProjectionType Projection)
```

Передаёт управление Algo::StableSortBy с аргументами Children, Projection. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает Algo::StableSortBy(Children, Projection)
```

<a id="sym-871782"></a>

## FDMXPixelMappingHierarchyItem::ReverseChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.h, строка 60 · prototype

```
void FDMXPixelMappingHierarchyItem::ReverseChildren()
```

[Разбор связанной реализации](symbols-0872.md#sym-871766)

Комментарий исходника

```
Reverses the children of this item
```

<a id="sym-871783"></a>

## FDMXPixelMappingHierarchyItem::GetComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.h, строка 63 · function

```
UDMXPixelMappingBaseComponent * FDMXPixelMappingHierarchyItem::GetComponent() const
```

Возвращает результат WeakComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает WeakComponent.Get()
```

<a id="sym-871784"></a>

## FDMXPixelMappingHierarchyItem::GetChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.h, строка 66 · function

```
TArray<TSharedPtr<FDMXPixelMappingHierarchyItem>> FDMXPixelMappingHierarchyItem::GetChildren() const
```

AST · строки 66–66

```
66 Возвращает Children
```

<a id="sym-871785"></a>

## FDMXPixelMappingHierarchyItem::FDMXPixelMappingHierarchyItem

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.h, строка 73 · prototype

```
FDMXPixelMappingHierarchyItem::FDMXPixelMappingHierarchyItem(TWeakPtr<FDMXPixelMappingToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0872.md#sym-871767)

Комментарий исходника

```
Constructs this item from the root component of the toolkit
```

<a id="sym-871786"></a>

## FDMXPixelMappingHierarchyItem::FDMXPixelMappingHierarchyItem

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.h, строка 76 · prototype

```
FDMXPixelMappingHierarchyItem::FDMXPixelMappingHierarchyItem(TWeakPtr<FDMXPixelMappingToolkit> InToolkit,UDMXPixelMappingBaseComponent * InComponentReference)
```

[Разбор связанной реализации](symbols-0872.md#sym-871768)

Комментарий исходника

```
Constructst this item from the specified component in the component hierarchy
```

<a id="sym-871787"></a>

## FDMXPixelMappingHierarchyItem::Initialize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.h, строка 79 · prototype

```
void FDMXPixelMappingHierarchyItem::Initialize()
```

[Разбор связанной реализации](symbols-0872.md#sym-871769)

Комментарий исходника

```
Common initializer for constructors
```

<a id="sym-871788"></a>

## FDMXPixelMappingHierarchyItem::BuildChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.h, строка 82 · prototype

```
void FDMXPixelMappingHierarchyItem::BuildChildren(UDMXPixelMappingBaseComponent * ParentPixelMappingComponent=nullptr)
```

[Разбор связанной реализации](symbols-0872.md#sym-871770)

Комментарий исходника

```
Builds the Children member. If ParentPixelMappingComponent uses the root component as parent
```

<a id="sym-871789"></a>

## FDMXPixelMappingHierarchyItem::OnFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.h, строка 85 · prototype

```
void FDMXPixelMappingHierarchyItem::OnFixturePatchChanged(const UDMXEntityFixturePatch * FixturePatch)
```

Комментарий исходника

```
Called when a fixture patch changed
```

<a id="sym-871790"></a>

## FDMXPixelMappingHierarchyItem::UpdateFixtureID

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingHierarchyItem.h, строка 88 · prototype

```
void FDMXPixelMappingHierarchyItem::UpdateFixtureID()
```

Комментарий исходника

```
Updates the optional fixture ID
```

<a id="sym-871791"></a>

## UDMXPixelMappingLayoutViewModel::PreEditChange

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.cpp, строка 19 · function

```
void UDMXPixelMappingLayoutViewModel::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 19–27

```
21 Вызывает Super::PreEditChange(PropertyAboutToChange)
23 Если (PropertyAboutToChange && PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingLayoutViewModel, LayoutScriptClass))
25   Записывает в PreEditChangeLayoutScriptClass значение LayoutScriptClass
```

<a id="sym-871792"></a>

## UDMXPixelMappingLayoutViewModel::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.cpp, строка 29 · function

```
void UDMXPixelMappingLayoutViewModel::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 29–38

```
31 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
33 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
34 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingLayoutViewModel, LayoutScriptClass))
36   Вызывает OnLayoutScriptClassChanged()
```

<a id="sym-871793"></a>

## UDMXPixelMappingLayoutViewModel::SetToolkit

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.cpp, строка 40 · function

```
void UDMXPixelMappingLayoutViewModel::SetToolkit(const TSharedRef<FDMXPixelMappingToolkit> & InToolkit)
```

AST · строки 40–55

```
42 Записывает в WeakToolkit значение InToolkit
44 Вызывает RefreshComponents()
45 Вызывает RefreshLayoutScriptClass()
47 Объявляет — const FDMXPixelMappingDesignerSettings& DesignerSettings = GetDefault<UDMXPixelMappingEditorSettings>()->DesignerSettings;
48 Если (DesignerSettings.bApplyLayoutScriptWhenLoaded)
50   Объявляет — FScopedTransaction ApplyLayoutScriptTransactionDirect(LOCTEXT("ApplyLayoutScriptTransactionDirect", "Apply Layout Script"));
51   Вызывает ForceApplyLayoutScript()
54 Вызывает InToolkit->GetOnSelectedComponentsChangedDelegate().AddUObject(this, &UDMXPixelMappingLayoutViewModel::OnSelectedComponentsChanged)
```

<a id="sym-871794"></a>

## UDMXPixelMappingLayoutViewModel::GetMode

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.cpp, строка 57 · function

```
EDMXPixelMappingLayoutViewModelMode UDMXPixelMappingLayoutViewModel::GetMode() const
```

AST · строки 57–76

```
62 Если (FixtureGroupComponents.Num() == 1)
64   Возвращает EDMXPixelMappingLayoutViewModelMode::LayoutFixtureGroupComponentChildren
66 Иначе
66   Если (MatrixComponents.Num() == 1 && FixtureGroupComponents.IsEmpty())
68     Возвращает EDMXPixelMappingLayoutViewModelMode::LayoutMatrixComponentChildren
70   Иначе
70     Если (RendererComponent.IsValid() && FixtureGroupComponents.IsEmpty() && MatrixComponents.IsEmpty())
72       Возвращает EDMXPixelMappingLayoutViewModelMode::LayoutRendererComponentChildren
75 Возвращает EDMXPixelMappingLayoutViewModelMode::LayoutNone
```

<a id="sym-871795"></a>

## UDMXPixelMappingLayoutViewModel::GetLayoutScriptsObjectsSlow

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.cpp, строка 78 · function

```
TArray<UObject * > UDMXPixelMappingLayoutViewModel::GetLayoutScriptsObjectsSlow() const
```

AST · строки 78–112

```
80 Объявляет — TArray<UObject*> Result;
82 Объявляет — const EDMXPixelMappingLayoutViewModelMode LayoutMode = GetMode();
83 Если (LayoutMode == EDMXPixelMappingLayoutViewModelMode::LayoutRendererComponentChildren)
85   Если (RendererComponent.IsValid())
87     Вызывает Result.Add(RendererComponent->LayoutScript)
90 Иначе
90   Если (LayoutMode == EDMXPixelMappingLayoutViewModelMode::LayoutFixtureGroupComponentChildren)
92     Перебор — for (TWeakObjectPtr<UDMXPixelMappingFixtureGroupComponent> FixtureGroup : FixtureGroupComponents)
94       Если (FixtureGroup.IsValid() && FixtureGroup->LayoutScript)
96         Вызывает Result.Add(FixtureGroup->LayoutScript)
100   Иначе
100     Если (LayoutMode == EDMXPixelMappingLayoutViewModelMode::LayoutMatrixComponentChildren)
102       Перебор — for (TWeakObjectPtr<UDMXPixelMappingMatrixComponent> Matrix : MatrixComponents)
104         Если (Matrix.IsValid() && Matrix->LayoutScript)
106           Вызывает Result.Add(Matrix->LayoutScript)
111 Возвращает Result
```

<a id="sym-871796"></a>

## UDMXPixelMappingLayoutViewModel::CanApplyLayoutScript

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.cpp, строка 114 · function

```
bool UDMXPixelMappingLayoutViewModel::CanApplyLayoutScript() const
```

AST · строки 114–120

```
116 Объявляет — const EDMXPixelMappingLayoutViewModelMode LayoutMode = GetMode();
117 Возвращает LayoutScriptClass.IsValid() && LayoutMode != EDMXPixelMappingLayoutViewModelMode::LayoutNone
```

<a id="sym-871797"></a>

## UDMXPixelMappingLayoutViewModel::RequestApplyLayoutScript

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.cpp, строка 122 · function

```
void UDMXPixelMappingLayoutViewModel::RequestApplyLayoutScript()
```

AST · строки 122–128

```
124 Если (!ApplyLayoutScriptTimerHandle.IsValid())
126   Записывает в ApplyLayoutScriptTimerHandle значение GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateUObject(this, &UDMXPixelMappingLayoutViewModel::ForceApplyLayoutScript))
```

<a id="sym-871798"></a>

## UDMXPixelMappingLayoutViewModel::ForceApplyLayoutScript

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.cpp, строка 130 · function

```
void UDMXPixelMappingLayoutViewModel::ForceApplyLayoutScript()
```

AST · строки 130–151

```
132 Вызывает ApplyLayoutScriptTimerHandle.Invalidate()
134 Объявляет — const EDMXPixelMappingLayoutViewModelMode LayoutMode = GetMode();
135 Если (LayoutMode == EDMXPixelMappingLayoutViewModelMode::LayoutRendererComponentChildren)
137   Вызывает LayoutRendererComponentChildren()
139 Иначе
139   Если (LayoutMode == EDMXPixelMappingLayoutViewModelMode::LayoutFixtureGroupComponentChildren)
141     Вызывает LayoutFixtureGroupComponentChildren()
143   Иначе
143     Если (LayoutMode == EDMXPixelMappingLayoutViewModelMode::LayoutMatrixComponentChildren)
145       Вызывает LayoutMatrixComponentChildren()
147     Иначе
149       Вызывает ensureAlwaysMsgf(LayoutMode == EDMXPixelMappingLayoutViewModelMode::LayoutNone, TEXT("Unhandled Layout Type, layout cannot be applied"))
```

<a id="sym-871799"></a>

## UDMXPixelMappingLayoutViewModel::GetParentComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.cpp, строка 153 · function

```
UDMXPixelMappingOutputComponent * UDMXPixelMappingLayoutViewModel::GetParentComponent() const
```

AST · строки 153–186

```
156 Объявляет — const EDMXPixelMappingLayoutViewModelMode LayoutMode = GetMode();
157 Если (LayoutMode == EDMXPixelMappingLayoutViewModelMode::LayoutRendererComponentChildren)
159   Если (!ensureMsgf(RendererComponent.IsValid(), TEXT("GetMode no longer matches assumed conditions.")))
161     Возвращает nullptr
164   Возвращает RendererComponent.Get()
166 Иначе
166   Если (LayoutMode == EDMXPixelMappingLayoutViewModelMode::LayoutFixtureGroupComponentChildren)
168     Если (!ensureMsgf(FixtureGroupComponents.Num() == 1, TEXT("GetMode no longer matches assumed conditions.")))
170       Возвращает nullptr
173     Возвращает FixtureGroupComponents[0].Get()
175   Иначе
175     Если (LayoutMode == EDMXPixelMappingLayoutViewModelMode::LayoutMatrixComponentChildren)
177       Если (!ensureMsgf(MatrixComponents.Num() == 1 && FixtureGroupComponents.IsEmpty(), TEXT("GetMode no longer matches assumed conditions.")))
179         Возвращает nullptr
182       Возвращает MatrixComponents[0].Get()
185 Возвращает nullptr
```

<a id="sym-871800"></a>

## UDMXPixelMappingLayoutViewModel::PostUndo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.cpp, строка 188 · function

```
void UDMXPixelMappingLayoutViewModel::PostUndo(bool bSuccess)
```

AST · строки 188–194

```
190 Вызывает RefreshComponents()
191 Вызывает RefreshLayoutScriptClass()
193 Вызывает OnModelChanged.Broadcast()
```

<a id="sym-871801"></a>

## UDMXPixelMappingLayoutViewModel::PostRedo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.cpp, строка 196 · function

```
void UDMXPixelMappingLayoutViewModel::PostRedo(bool bSuccess)
```

AST · строки 196–202

```
198 Вызывает RefreshComponents()
199 Вызывает RefreshLayoutScriptClass()
201 Вызывает OnModelChanged.Broadcast()
```

<a id="sym-871802"></a>

## UDMXPixelMappingLayoutViewModel::LayoutRendererComponentChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.cpp, строка 204 · function

```
void UDMXPixelMappingLayoutViewModel::LayoutRendererComponentChildren()
```

AST · строки 204–234

```
206 Объявляет — const EDMXPixelMappingLayoutViewModelMode LayoutMode = GetMode();
207 Если (!ensureMsgf(LayoutMode == EDMXPixelMappingLayoutViewModelMode::LayoutRendererComponentChildren, TEXT("Trying to layout children of Renderer Components, but the current selection does not support this.")))
209   Завершает вызов без значения
212 Если (!RendererComponent.IsValid())
214   Завершает вызов без значения
217 Вызывает InitializeLayoutScript(RendererComponent.Get(), RendererComponent->LayoutScript)
219 Объявляет — TArray<FDMXPixelMappingLayoutToken> InLayoutTokens;
220 Перебор — for (UDMXPixelMappingBaseComponent* ChildComponentBase : RendererComponent->GetChildren())
222   Если (UDMXPixelMappingOutputComponent* ChildComponent = Cast<UDMXPixelMappingOutputComponent>(ChildComponentBase))
224     Вызывает InLayoutTokens.Add(FDMXPixelMappingLayoutToken(ChildComponent))
228 Объявляет — TArray<FDMXPixelMappingLayoutToken> OutLayoutTokens;
229 Вызывает RendererComponent->LayoutScript->Layout(InLayoutTokens, OutLayoutTokens)
231 Вызывает RendererComponent->PreEditChange(UDMXPixelMappingRendererComponent::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDMXPixelMappingRendererComponent, LayoutScript)))
232 Вызывает ApplyLayoutTokens(OutLayoutTokens)
233 Вызывает RendererComponent->PostEditChange()
```

<a id="sym-871803"></a>

## UDMXPixelMappingLayoutViewModel::LayoutFixtureGroupComponentChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.cpp, строка 236 · function

```
void UDMXPixelMappingLayoutViewModel::LayoutFixtureGroupComponentChildren()
```

AST · строки 236–278

```
238 Объявляет — const EDMXPixelMappingLayoutViewModelMode LayoutMode = GetMode();
239 Если (!ensureMsgf(!FixtureGroupComponents.IsEmpty() && LayoutMode == EDMXPixelMappingLayoutViewModelMode::LayoutFixtureGroupComponentChildren, TEXT("Trying to layout children of Fixture Group Components, but the current selection does not support this.")))
241   Завершает вызов без значения
244 Перебор — for (TWeakObjectPtr<UDMXPixelMappingFixtureGroupComponent> WeakFixtureGroupComponent : FixtureGroupComponents)
246   Если (UDMXPixelMappingFixtureGroupComponent* FixtureGroupComponent = WeakFixtureGroupComponent.Get())
248     Если (!ensureMsgf(FixtureGroupComponent->LayoutScript, TEXT("Missing layout script when trying to apply layout script to Fixture Group Component.")))
250       Переходит к следующей итерации — continue;
254     Объявляет — const double RestoreRotation = FixtureGroupComponent->GetRotation();
255     Вызывает FixtureGroupComponent->SetRotation(0.0)
257     Вызывает InitializeLayoutScript(FixtureGroupComponent, FixtureGroupComponent->LayoutScript)
259     Объявляет — TArray<FDMXPixelMappingLayoutToken> InLayoutTokens;
260     Перебор — for (UDMXPixelMappingBaseComponent* ChildComponent : FixtureGroupComponent->GetChildren())
262       Если (UDMXPixelMappingOutputComponent* ChildOutputComponent = Cast<UDMXPixelMappingOutputComponent>(ChildComponent))
264         Вызывает InLayoutTokens.Add(FDMXPixelMappingLayoutToken(ChildOutputComponent))
268     Объявляет — TArray<FDMXPixelMappingLayoutToken> OutLayoutTokens;
269     Вызывает FixtureGroupComponent->LayoutScript->Layout(InLayoutTokens, OutLayoutTokens)
271     Вызывает FixtureGroupComponent->PreEditChange(UDMXPixelMappingFixtureGroupComponent::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDMXPixelMappingFixtureGroupComponent, LayoutScript)))
272     Вызывает ApplyLayoutTokens(OutLayoutTokens)
273     Вызывает FixtureGroupComponent->PostEditChange()
275     Вызывает FixtureGroupComponent->SetRotation(RestoreRotation)
```

<a id="sym-871804"></a>

## UDMXPixelMappingLayoutViewModel::LayoutMatrixComponentChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.cpp, строка 280 · function

```
void UDMXPixelMappingLayoutViewModel::LayoutMatrixComponentChildren()
```

AST · строки 280–322

```
282 Объявляет — const EDMXPixelMappingLayoutViewModelMode LayoutMode = GetMode();
283 Если (!ensureMsgf(!MatrixComponents.IsEmpty() && LayoutMode == EDMXPixelMappingLayoutViewModelMode::LayoutMatrixComponentChildren, TEXT("Trying to layout children of Fixture Group Components, but the current selection does not support this.")))
285   Завершает вызов без значения
288 Перебор — for (TWeakObjectPtr<UDMXPixelMappingMatrixComponent> WeakMatrixComponent : MatrixComponents)
290   Если (UDMXPixelMappingMatrixComponent* MatrixComponent = WeakMatrixComponent.Get())
292     Если (!ensureMsgf(MatrixComponent->LayoutScript, TEXT("Missing layout script when trying to apply layout script to Matrix Component.")))
294       Переходит к следующей итерации — continue;
298     Объявляет — const double RestoreRotation = MatrixComponent->GetRotation();
299     Вызывает MatrixComponent->SetRotation(0.0)
301     Вызывает InitializeLayoutScript(MatrixComponent, MatrixComponent->LayoutScript)
303     Объявляет — TArray<FDMXPixelMappingLayoutToken> InLayoutTokens;
304     Перебор — for (UDMXPixelMappingBaseComponent* ChildComponent : MatrixComponent->GetChildren())
306       Если (UDMXPixelMappingOutputComponent* ChildOutputComponent = Cast<UDMXPixelMappingOutputComponent>(ChildComponent))
308         Вызывает InLayoutTokens.Add(FDMXPixelMappingLayoutToken(ChildOutputComponent))
312     Объявляет — TArray<FDMXPixelMappingLayoutToken> OutLayoutTokens;
313     Вызывает MatrixComponent->LayoutScript->Layout(InLayoutTokens, OutLayoutTokens)
315     Вызывает MatrixComponent->PreEditChange(UDMXPixelMappingMatrixComponent::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDMXPixelMappingMatrixComponent, LayoutScript)))
316     Вызывает ApplyLayoutTokens(OutLayoutTokens)
317     Вызывает MatrixComponent->PostEditChange()
319     Вызывает MatrixComponent->SetRotation(RestoreRotation)
```

<a id="sym-871805"></a>

## UDMXPixelMappingLayoutViewModel::ApplyLayoutTokens

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.cpp, строка 324 · function

```
void UDMXPixelMappingLayoutViewModel::ApplyLayoutTokens(const TArray<FDMXPixelMappingLayoutToken> & LayoutTokens) const
```

AST · строки 324–347

```
326 Перебор — for (const FDMXPixelMappingLayoutToken& LayoutToken : LayoutTokens)
328   Если (UDMXPixelMappingOutputComponent* OutputComponent = LayoutToken.Component.Get())
330     Объявляет — FVector2D Size(LayoutToken.SizeX, LayoutToken.SizeY);
331     Если (LayoutToken.SizeX <= 0.f || LayoutToken.SizeY <= 0.f)
333       Вызывает UE_LOGF(LogDMXPixelMappingEditor, Warning, "Trying to apply layout script. But layout defines a component size <= 0. This is not supported. Setting a small size instead.")
334       Записывает в Size.X значение FMath::Max(UE_SMALL_NUMBER, LayoutToken.SizeX)
335       Записывает в Size.Y значение FMath::Max(UE_SMALL_NUMBER, LayoutToken.SizeY)
338     Вызывает OutputComponent->Modify()
340     Вызывает OutputComponent->SetPosition(FVector2D(LayoutToken.PositionX, LayoutToken.PositionY))
341     Вызывает OutputComponent->SetSize(Size)
344     Вызывает OutputComponent->SetRotation(LayoutToken.RelativeRotation)
```

<a id="sym-871806"></a>

## UDMXPixelMappingLayoutViewModel::OnLayoutScriptClassChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.cpp, строка 349 · function

```
void UDMXPixelMappingLayoutViewModel::OnLayoutScriptClassChanged()
```

AST · строки 349–364

```
351 Если (PreEditChangeLayoutScriptClass != LayoutScriptClass)
353   Вызывает InstantiateLayoutScripts()
356   Вызывает OnModelChanged.Broadcast()
359 Объявляет — const FDMXPixelMappingDesignerSettings& DesignerSettings = GetDefault<UDMXPixelMappingEditorSettings>()->DesignerSettings;
360 Если (DesignerSettings.bApplyLayoutScriptWhenLoaded && LayoutScriptClass)
362   Вызывает ForceApplyLayoutScript()
```

<a id="sym-871807"></a>

## UDMXPixelMappingLayoutViewModel::OnSelectedComponentsChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.cpp, строка 366 · function

```
void UDMXPixelMappingLayoutViewModel::OnSelectedComponentsChanged()
```

AST · строки 366–373

```
368 Вызывает RefreshComponents()
369 Вызывает RefreshLayoutScriptClass()
370 Вызывает InstantiateLayoutScripts()
372 Вызывает OnModelChanged.Broadcast()
```

<a id="sym-871808"></a>

## UDMXPixelMappingLayoutViewModel::InstantiateLayoutScripts

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.cpp, строка 375 · function

```
void UDMXPixelMappingLayoutViewModel::InstantiateLayoutScripts()
```

AST · строки 375–457

```
377 Если (!RendererComponent.IsValid())
379   Завершает вызов без значения
382 Объявляет — UClass* StrongLayoutScriptClass = LayoutScriptClass.Get();
383 Объявляет — const EDMXPixelMappingLayoutViewModelMode LayoutMode = GetMode();
384 Если (LayoutMode == EDMXPixelMappingLayoutViewModelMode::LayoutRendererComponentChildren)
386   Если (RendererComponent.IsValid() && (!RendererComponent->LayoutScript || RendererComponent->LayoutScript->GetClass() != StrongLayoutScriptClass))
389     Если (StrongLayoutScriptClass)
391       Объявляет — const FName UniqueName = MakeUniqueObjectName(RendererComponent.Get(), UDMXPixelMappingLayoutScript::StaticClass());
392       Записывает в RendererComponent->LayoutScript значение NewObject<UDMXPixelMappingLayoutScript>(RendererComponent.Get(), StrongLayoutScriptClass, UniqueName, RF_Transactional | RF_Public)
393       Вызывает InitializeLayoutScript(RendererComponent.Get(), RendererComponent->LayoutScript)
395     Иначе
397       Записывает в RendererComponent->LayoutScript значение nullptr
401 Иначе
401   Если (LayoutMode == EDMXPixelMappingLayoutViewModelMode::LayoutFixtureGroupComponentChildren)
403     Объявляет — const float NumSteps = FixtureGroupComponents.Num();
404     Объявляет — FScopedSlowTask Task(NumSteps, LOCTEXT("InstantiateLayoutScripts", "Updating Pixel Mapping Editor..."));
405     Вызывает Task.MakeDialogDelayed(.5f)
407     Перебор — for (TWeakObjectPtr<UDMXPixelMappingFixtureGroupComponent> FixtureGroupComponent : FixtureGroupComponents)
409       Вызывает Task.EnterProgressFrame()
411       Если (FixtureGroupComponent.IsValid() && (!FixtureGroupComponent->LayoutScript || FixtureGroupComponent->LayoutScript->GetClass() != StrongLayoutScriptClass))
414         Если (StrongLayoutScriptClass)
416           Объявляет — const FName UniqueName = MakeUniqueObjectName(FixtureGroupComponent.Get(), UDMXPixelMappingLayoutScript::StaticClass());
417           Записывает в FixtureGroupComponent->LayoutScript значение NewObject<UDMXPixelMappingLayoutScript>(FixtureGroupComponent.Get(), StrongLayoutScriptClass, UniqueName, RF_Transactional | RF_Public)
418           Вызывает InitializeLayoutScript(FixtureGroupComponent.Get(), FixtureGroupComponent->LayoutScript)
420         Иначе
422           Записывает в FixtureGroupComponent->LayoutScript значение nullptr
427   Иначе
427     Если (LayoutMode == EDMXPixelMappingLayoutViewModelMode::LayoutMatrixComponentChildren)
429       Объявляет — const float NumSteps = MatrixComponents.Num();
430       Объявляет — FScopedSlowTask Task(NumSteps, LOCTEXT("InstantiateLayoutScripts", "Updating Pixel Mapping Editor..."));
431       Вызывает Task.MakeDialogDelayed(.5f)
433       Перебор — for (TWeakObjectPtr<UDMXPixelMappingMatrixComponent> MatrixComponent : MatrixComponents)
435         Вызывает Task.EnterProgressFrame()
437         Если (MatrixComponent.IsValid() && (!MatrixComponent->LayoutScript || MatrixComponent->LayoutScript->GetClass() != StrongLayoutScriptClass))
440           Если (StrongLayoutScriptClass)
442             Объявляет — const FName UniqueName = MakeUniqueObjectName(MatrixComponent.Get(), UDMXPixelMappingLayoutScript::StaticClass());
443             Записывает в MatrixComponent->LayoutScript значение NewObject<UDMXPixelMappingLayoutScript>(MatrixComponent.Get(), StrongLayoutScriptClass, UniqueName, RF_Transactional | RF_Public)
444             Вызывает InitializeLayoutScript(MatrixComponent.Get(), MatrixComponent->LayoutScript)
446           Иначе
448             Записывает в MatrixComponent->LayoutScript значение nullptr
453     Иначе
455       Вызывает ensureMsgf(LayoutMode == EDMXPixelMappingLayoutViewModelMode::LayoutNone, TEXT("Unhandled Layout Type, layout cannot be applied"))
```

<a id="sym-871809"></a>

## UDMXPixelMappingLayoutViewModel::InitializeLayoutScript

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.cpp, строка 459 · function

```
void UDMXPixelMappingLayoutViewModel::InitializeLayoutScript(UDMXPixelMappingOutputComponent * OutputComponent,UDMXPixelMappingLayoutScript * LayoutScript)
```

AST · строки 459–471

```
461 Если (!ensureMsgf(OutputComponent && LayoutScript && OutputComponent->GetRendererComponent(), TEXT("Invalid component, layout script or renderer component when trying to initialize layut script. layout cannot be applied")))
463   Завершает вызов без значения
466 Вызывает LayoutScript->SetNumTokens(OutputComponent->GetChildren().Num())
467 Вызывает LayoutScript->SetParentComponentPosition(OutputComponent->GetPosition())
468 Вызывает LayoutScript->SetParentComponentSize(OutputComponent->GetSize())
469 Вызывает LayoutScript->SetParentComponentRotation(OutputComponent->GetRotation())
470 Вызывает LayoutScript->SetTextureSize(OutputComponent->GetRendererComponent()->GetSize())
```

<a id="sym-871810"></a>

## UDMXPixelMappingLayoutViewModel::RefreshComponents

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.cpp, строка 473 · function

```
void UDMXPixelMappingLayoutViewModel::RefreshComponents()
```

AST · строки 473–525

```
476 Записывает в RendererComponent значение nullptr
477 Вызывает FixtureGroupComponents.Reset()
478 Вызывает MatrixComponents.Reset()
481 Объявляет — const TSharedPtr<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin();
482 Если (!Toolkit.IsValid())
484   Завершает вызов без значения
487 Записывает в RendererComponent значение Toolkit->GetActiveRendererComponent()
488 Если (!RendererComponent.IsValid())
490   Завершает вызов без значения
493 Объявляет — const TSet<FDMXPixelMappingComponentReference> ComponentsToLayout = Toolkit->GetSelectedComponents();
495 Перебор — for (const FDMXPixelMappingComponentReference& ComponentReference : ComponentsToLayout)
497   Если (UDMXPixelMappingBaseComponent* Component = ComponentReference.GetComponent())
499     Если (UDMXPixelMappingFixtureGroupComponent* FixtureGroupComponent = Cast<UDMXPixelMappingFixtureGroupComponent>(Component))
501       Вызывает FixtureGroupComponents.Add(FixtureGroupComponent)
503     Иначе
503       Если (UDMXPixelMappingFixtureGroupItemComponent* FixtureGroupItemComponent = Cast<UDMXPixelMappingFixtureGroupItemComponent>(Component))
506         Если (UDMXPixelMappingFixtureGroupComponent* ParentFixtureGroupComponent = Cast<UDMXPixelMappingFixtureGroupComponent>(FixtureGroupItemComponent->GetParent()))
508           Вызывает FixtureGroupComponents.AddUnique(ParentFixtureGroupComponent)
511       Иначе
511         Если (UDMXPixelMappingMatrixComponent* MatrixComponent = Cast<UDMXPixelMappingMatrixComponent>(Component))
513           Вызывает MatrixComponents.Add(MatrixComponent)
515         Иначе
515           Если (UDMXPixelMappingMatrixCellComponent* MatrixCellComponent = Cast<UDMXPixelMappingMatrixCellComponent>(Component))
518             Если (UDMXPixelMappingMatrixComponent* ParentMatrixComponent = Cast<UDMXPixelMappingMatrixComponent>(MatrixCellComponent->GetParent()))
520               Вызывает MatrixComponents.AddUnique(ParentMatrixComponent)
```

<a id="sym-871811"></a>

## UDMXPixelMappingLayoutViewModel::RefreshLayoutScriptClass

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.cpp, строка 527 · function

```
void UDMXPixelMappingLayoutViewModel::RefreshLayoutScriptClass()
```

AST · строки 527–585

```
529 Записывает в LayoutScriptClass значение nullptr
531 Объявляет — const EDMXPixelMappingLayoutViewModelMode LayoutMode = GetMode();
532 Если (LayoutMode == EDMXPixelMappingLayoutViewModelMode::LayoutRendererComponentChildren)
534   Если (RendererComponent.IsValid() && RendererComponent->LayoutScript)
536     Записывает в LayoutScriptClass значение RendererComponent->LayoutScript->GetClass()
539 Иначе
539   Если (LayoutMode == EDMXPixelMappingLayoutViewModelMode::LayoutFixtureGroupComponentChildren)
541     Перебор — for (TWeakObjectPtr<UDMXPixelMappingFixtureGroupComponent> FixtureGroup : FixtureGroupComponents)
543       Если (!FixtureGroup.IsValid())
545         Переходит к следующей итерации — continue;
548       Если (FixtureGroup->LayoutScript && LayoutScriptClass && FixtureGroup->LayoutScript->GetClass() != LayoutScriptClass)
551         Записывает в LayoutScriptClass значение nullptr
552         Завершает вызов без значения
554       Иначе
554         Если (FixtureGroup->LayoutScript)
556           Записывает в LayoutScriptClass значение FixtureGroup->LayoutScript->GetClass()
560   Иначе
560     Если (LayoutMode == EDMXPixelMappingLayoutViewModelMode::LayoutMatrixComponentChildren)
562       Перебор — for (TWeakObjectPtr<UDMXPixelMappingMatrixComponent> Matrix : MatrixComponents)
564         Если (!Matrix.IsValid())
566           Переходит к следующей итерации — continue;
569         Если (Matrix->LayoutScript && LayoutScriptClass && Matrix->LayoutScript->GetClass() != LayoutScriptClass)
572           Записывает в LayoutScriptClass значение nullptr
573           Завершает вызов без значения
575         Иначе
575           Если (Matrix->LayoutScript)
577             Записывает в LayoutScriptClass значение Matrix->LayoutScript->GetClass()
581     Иначе
583       Вызывает ensureMsgf(LayoutMode == EDMXPixelMappingLayoutViewModelMode::LayoutNone, TEXT("Unhandled Layout Type, layout cannot be applied"))
```

<a id="sym-871812"></a>

## UDMXPixelMappingLayoutViewModel::PreEditChange

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.h, строка 37 · prototype

```
void UDMXPixelMappingLayoutViewModel::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0872.md#sym-871791)

<a id="sym-871813"></a>

## UDMXPixelMappingLayoutViewModel::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.h, строка 38 · prototype

```
void UDMXPixelMappingLayoutViewModel::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0872.md#sym-871792)

<a id="sym-871814"></a>

## UDMXPixelMappingLayoutViewModel::SetToolkit

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.h, строка 43 · prototype

```
void UDMXPixelMappingLayoutViewModel::SetToolkit(const TSharedRef<FDMXPixelMappingToolkit> & InToolkit)
```

[Разбор связанной реализации](symbols-0872.md#sym-871793)

Комментарий исходника

```
Sets the toolkit from which the model sources
```

<a id="sym-871815"></a>

## UDMXPixelMappingLayoutViewModel::GetMode

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.h, строка 46 · prototype

```
EDMXPixelMappingLayoutViewModelMode UDMXPixelMappingLayoutViewModel::GetMode() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871794)

Комментарий исходника

```
Returns the mode in which this model currently can work in
```

<a id="sym-871816"></a>

## UDMXPixelMappingLayoutViewModel::GetLayoutScriptsObjectsSlow

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.h, строка 49 · prototype

```
TArray<UObject * > UDMXPixelMappingLayoutViewModel::GetLayoutScriptsObjectsSlow() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871795)

Комментарий исходника

```
Returns the Layout Scripts of relevant components. Looks up each relevant component and returns its script.
```

<a id="sym-871817"></a>

## UDMXPixelMappingLayoutViewModel::CanApplyLayoutScript

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.h, строка 52 · prototype

```
bool UDMXPixelMappingLayoutViewModel::CanApplyLayoutScript() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871796)

Комментарий исходника

```
Returns true if a layout script can be applied.
```

<a id="sym-871818"></a>

## UDMXPixelMappingLayoutViewModel::RequestApplyLayoutScript

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.h, строка 55 · prototype

```
void UDMXPixelMappingLayoutViewModel::RequestApplyLayoutScript()
```

[Разбор связанной реализации](symbols-0872.md#sym-871797)

Комментарий исходника

```
Applies the layouts script on the next tick. Test if CanApplyLayoutScript before calling (ensured).
```

<a id="sym-871819"></a>

## UDMXPixelMappingLayoutViewModel::ForceApplyLayoutScript

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.h, строка 58 · prototype

```
void UDMXPixelMappingLayoutViewModel::ForceApplyLayoutScript()
```

[Разбор связанной реализации](symbols-0872.md#sym-871798)

Комментарий исходника

```
Applies the layouts script. Test if CanApplyLayoutScript before calling (ensured).
```

<a id="sym-871820"></a>

## UDMXPixelMappingLayoutViewModel::ShouldAutoApplyLayoutScript

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.h, строка 61 · function

```
bool UDMXPixelMappingLayoutViewModel::ShouldAutoApplyLayoutScript() const
```

AST · строки 61–61

```
61 Возвращает bAutoApply
```

<a id="sym-871821"></a>

## UDMXPixelMappingLayoutViewModel::GetParentComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.h, строка 64 · prototype

```
UDMXPixelMappingOutputComponent * UDMXPixelMappingLayoutViewModel::GetParentComponent() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871799)

Комментарий исходника

```
Returns the parent of the components being laid out
```

<a id="sym-871822"></a>

## UDMXPixelMappingLayoutViewModel::GetAutoApplyPropertyName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.h, строка 70 · function

```
FName UDMXPixelMappingLayoutViewModel::GetAutoApplyPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXPixelMappingLayoutViewModel, bAutoApply. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает GET_MEMBER_NAME_CHECKED(UDMXPixelMappingLayoutViewModel, bAutoApply)
```

<a id="sym-871823"></a>

## UDMXPixelMappingLayoutViewModel::GetLayoutScriptClassPropertyName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.h, строка 71 · function

```
FName UDMXPixelMappingLayoutViewModel::GetLayoutScriptClassPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXPixelMappingLayoutViewModel, LayoutScriptClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает GET_MEMBER_NAME_CHECKED(UDMXPixelMappingLayoutViewModel, LayoutScriptClass)
```

<a id="sym-871824"></a>

## UDMXPixelMappingLayoutViewModel::PostUndo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.h, строка 75 · prototype

```
void UDMXPixelMappingLayoutViewModel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0872.md#sym-871800)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-871825"></a>

## UDMXPixelMappingLayoutViewModel::PostRedo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.h, строка 76 · prototype

```
void UDMXPixelMappingLayoutViewModel::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0872.md#sym-871801)

<a id="sym-871826"></a>

## UDMXPixelMappingLayoutViewModel::LayoutRendererComponentChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.h, строка 81 · prototype

```
void UDMXPixelMappingLayoutViewModel::LayoutRendererComponentChildren()
```

[Разбор связанной реализации](symbols-0872.md#sym-871802)

Комментарий исходника

```
Lays out children of the Renderer Component
```

<a id="sym-871827"></a>

## UDMXPixelMappingLayoutViewModel::LayoutFixtureGroupComponentChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.h, строка 84 · prototype

```
void UDMXPixelMappingLayoutViewModel::LayoutFixtureGroupComponentChildren()
```

[Разбор связанной реализации](symbols-0872.md#sym-871803)

Комментарий исходника

```
Lays out children of the Fixture Group Components
```

<a id="sym-871828"></a>

## UDMXPixelMappingLayoutViewModel::LayoutMatrixComponentChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.h, строка 87 · prototype

```
void UDMXPixelMappingLayoutViewModel::LayoutMatrixComponentChildren()
```

[Разбор связанной реализации](symbols-0872.md#sym-871804)

Комментарий исходника

```
Lays out children of the Matrixx Components
```

<a id="sym-871829"></a>

## UDMXPixelMappingLayoutViewModel::ApplyLayoutTokens

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.h, строка 90 · prototype

```
void UDMXPixelMappingLayoutViewModel::ApplyLayoutTokens(const TArray<FDMXPixelMappingLayoutToken> & LayoutTokens) const
```

[Разбор связанной реализации](symbols-0872.md#sym-871805)

Комментарий исходника

```
Applies the layout of the specified tokens
```

<a id="sym-871830"></a>

## UDMXPixelMappingLayoutViewModel::OnLayoutScriptClassChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.h, строка 93 · prototype

```
void UDMXPixelMappingLayoutViewModel::OnLayoutScriptClassChanged()
```

[Разбор связанной реализации](symbols-0872.md#sym-871806)

Комментарий исходника

```
Called when the Layout Script Class of this Model changed
```

<a id="sym-871831"></a>

## UDMXPixelMappingLayoutViewModel::OnSelectedComponentsChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.h, строка 96 · prototype

```
void UDMXPixelMappingLayoutViewModel::OnSelectedComponentsChanged()
```

[Разбор связанной реализации](symbols-0872.md#sym-871807)

Комментарий исходника

```
Called when selected Components changed
```

<a id="sym-871832"></a>

## UDMXPixelMappingLayoutViewModel::InstantiateLayoutScripts

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.h, строка 99 · prototype

```
void UDMXPixelMappingLayoutViewModel::InstantiateLayoutScripts()
```

[Разбор связанной реализации](symbols-0872.md#sym-871808)

Комментарий исходника

```
Instantiates layout scripts for relevant components
```

<a id="sym-871833"></a>

## UDMXPixelMappingLayoutViewModel::InitializeLayoutScript

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.h, строка 102 · prototype

```
void UDMXPixelMappingLayoutViewModel::InitializeLayoutScript(UDMXPixelMappingOutputComponent * OutputComponent,UDMXPixelMappingLayoutScript * LayoutScript)
```

[Разбор связанной реализации](symbols-0872.md#sym-871809)

Комментарий исходника

```
Initializes memeber of the Layout Script in specified Component
```

<a id="sym-871834"></a>

## UDMXPixelMappingLayoutViewModel::RefreshComponents

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.h, строка 105 · prototype

```
void UDMXPixelMappingLayoutViewModel::RefreshComponents()
```

[Разбор связанной реализации](symbols-0872.md#sym-871810)

Комментарий исходника

```
Refreshes components from what's currently selected in the Pixel Mapping Toolkit
```

<a id="sym-871835"></a>

## UDMXPixelMappingLayoutViewModel::RefreshLayoutScriptClass

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingLayoutViewModel.h, строка 108 · prototype

```
void UDMXPixelMappingLayoutViewModel::RefreshLayoutScriptClass()
```

[Разбор связанной реализации](symbols-0872.md#sym-871811)

Комментарий исходника

```
Refreshes the Layout Script Class
```

<a id="sym-871836"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::FDMXPixelMappingOutputComponentModel

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.cpp, строка 23 · function

```
UE::DMX::FDMXPixelMappingOutputComponentModel::FDMXPixelMappingOutputComponentModel(const TSharedRef<FDMXPixelMappingToolkit> & InToolkit,TWeakObjectPtr<UDMXPixelMappingOutputComponent> InOutputComponent)
```

AST · строки 23–37

```
24 Инициализирует — : WeakToolkit(InToolkit)
26 Если (!InOutputComponent.IsValid())
28   Завершает вызов без значения
30 Записывает в OutputComponent значение InOutputComponent.Get()
32 Вызывает UpdateFixtureNode()
33 Записывает в bSelected значение InToolkit->GetSelectedComponents().Contains(FDMXPixelMappingComponentReference(InToolkit, OutputComponent))
36 Вызывает InToolkit->GetOnSelectedComponentsChangedDelegate().AddRaw(this, &FDMXPixelMappingOutputComponentModel::OnSelectedComponentsChanged)
```

<a id="sym-871837"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::~FDMXPixelMappingOutputComponentModel

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.cpp, строка 39 · function

```
UE::DMX::FDMXPixelMappingOutputComponentModel::~FDMXPixelMappingOutputComponentModel()
```

AST · строки 39–45

```
41 Если (TSharedPtr<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin())
43   Вызывает Toolkit->GetOnSelectedComponentsChangedDelegate().RemoveAll(this)
```

<a id="sym-871838"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::GetPosition

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.cpp, строка 47 · function

```
FVector2D UE::DMX::FDMXPixelMappingOutputComponentModel::GetPosition() const
```

AST · строки 47–54

```
49 Если (OutputComponent)
51   Возвращает OutputComponent->GetPosition()
53 Возвращает FVector2D::ZeroVector
```

<a id="sym-871839"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::GetSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.cpp, строка 56 · function

```
FVector2D UE::DMX::FDMXPixelMappingOutputComponentModel::GetSize() const
```

AST · строки 56–63

```
58 Если (OutputComponent)
60   Возвращает OutputComponent->GetSize()
62 Возвращает FVector2D::ZeroVector
```

<a id="sym-871840"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::GetQuaternion

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.cpp, строка 65 · function

```
FQuat2D UE::DMX::FDMXPixelMappingOutputComponentModel::GetQuaternion() const
```

AST · строки 65–73

```
67 Если (OutputComponent)
69   Объявляет — const FQuat2D Quat(FMath::DegreesToRadians(OutputComponent->GetRotation()));
70   Возвращает Quat
72 Возвращает FQuat2D()
```

<a id="sym-871841"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::GetName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.cpp, строка 75 · function

```
FText UE::DMX::FDMXPixelMappingOutputComponentModel::GetName() const
```

AST · строки 75–83

```
77 Если (OutputComponent)
79   Возвращает FText::FromString(OutputComponent->GetUserName())
82 Возвращает FText::GetEmpty()
```

<a id="sym-871842"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::ShouldDraw

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.cpp, строка 85 · function

```
bool UE::DMX::FDMXPixelMappingOutputComponentModel::ShouldDraw() const
```

AST · строки 85–100

```
87 Если (OutputComponent)
89   Объявляет — const bool bIsVisble = OutputComponent->IsVisible();
90   Если (UDMXPixelMappingMatrixCellComponent* CellComponent = Cast<UDMXPixelMappingMatrixCellComponent>(OutputComponent))
92     Объявляет — const FDMXPixelMappingDesignerSettings& DesignerSettings = GetDefault<UDMXPixelMappingEditorSettings>()->DesignerSettings;
93     Возвращает bIsVisble && DesignerSettings.bShowMatrixCells
96   Возвращает bIsVisble
99 Возвращает true
```

<a id="sym-871843"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::ShouldDrawName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.cpp, строка 102 · function

```
bool UE::DMX::FDMXPixelMappingOutputComponentModel::ShouldDrawName() const
```

AST · строки 102–110

```
104 Объявляет — const FDMXPixelMappingDesignerSettings& DesignerSettings = GetDefault<UDMXPixelMappingEditorSettings>()->DesignerSettings;
106 Возвращает DesignerSettings.bShowComponentNames && OutputComponent && OutputComponent->GetClass() != UDMXPixelMappingMatrixCellComponent::StaticClass()
```

<a id="sym-871844"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::ShouldDrawNameAbove

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.cpp, строка 112 · function

```
bool UE::DMX::FDMXPixelMappingOutputComponentModel::ShouldDrawNameAbove() const
```

AST · строки 112–116

```
114 Возвращает OutputComponent && OutputComponent->GetClass() == UDMXPixelMappingFixtureGroupComponent::StaticClass()
```

<a id="sym-871845"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::ShouldDrawCellID

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.cpp, строка 118 · function

```
bool UE::DMX::FDMXPixelMappingOutputComponentModel::ShouldDrawCellID() const
```

AST · строки 118–126

```
120 Объявляет — const FDMXPixelMappingDesignerSettings& DesignerSettings = GetDefault<UDMXPixelMappingEditorSettings>()->DesignerSettings;
122 Возвращает DesignerSettings.bShowCellIDs && OutputComponent && OutputComponent->GetClass() == UDMXPixelMappingMatrixCellComponent::StaticClass()
```

<a id="sym-871846"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::ShouldDrawPatchInfo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.cpp, строка 128 · function

```
bool UE::DMX::FDMXPixelMappingOutputComponentModel::ShouldDrawPatchInfo() const
```

AST · строки 128–135

```
130 Объявляет — const FDMXPixelMappingDesignerSettings& DesignerSettings = GetDefault<UDMXPixelMappingEditorSettings>()->DesignerSettings;
132 Возвращает DesignerSettings.bShowPatchInfo && GetFixturePatch() != nullptr
```

<a id="sym-871847"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::ShouldDrawPivot

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.cpp, строка 137 · function

```
bool UE::DMX::FDMXPixelMappingOutputComponentModel::ShouldDrawPivot() const
```

AST · строки 137–144

```
139 Объявляет — const FDMXPixelMappingDesignerSettings& DesignerSettings = GetDefault<UDMXPixelMappingEditorSettings>()->DesignerSettings;
141 Возвращает bSelected && DesignerSettings.bShowPivot
```

<a id="sym-871848"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::GetAddressesText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.cpp, строка 146 · function

```
FText UE::DMX::FDMXPixelMappingOutputComponentModel::GetAddressesText() const
```

AST · строки 146–156

```
148 Если (const UDMXEntityFixturePatch* FixturePatch = GetFixturePatch())
150   Объявляет — const FString AddressesString = FString::Printf(TEXT("%i.%i"), FixturePatch->GetUniverseID(), FixturePatch->GetStartingChannel());
152   Возвращает FText::Format(LOCTEXT("PatchTextWithLabel", "Patch: {0}"), FText::FromString(AddressesString))
155 Возвращает FText::GetEmpty()
```

<a id="sym-871849"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::GetFixtureIDText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.cpp, строка 158 · function

```
FText UE::DMX::FDMXPixelMappingOutputComponentModel::GetFixtureIDText() const
```

AST · строки 158–167

```
160 Если (UDMXMVRFixtureNode* FixtureNode = WeakFixtureNode.Get())
162   Объявляет — const FText FixtureIDText = FixtureNode->FixtureID.IsEmpty() ? LOCTEXT("NoFixtureID", "<not set>") : FText::FromString(FixtureNode->FixtureID);
163   Возвращает FText::Format(LOCTEXT("FixtureIDTextWithLabel", "FID: {0}"), FixtureIDText)
166 Возвращает FText::GetEmpty()
```

<a id="sym-871850"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::GetCellIDText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.cpp, строка 169 · function

```
FText UE::DMX::FDMXPixelMappingOutputComponentModel::GetCellIDText() const
```

AST · строки 169–177

```
171 Если (UDMXPixelMappingMatrixCellComponent* MatrixCell = Cast<UDMXPixelMappingMatrixCellComponent>(OutputComponent))
173   Возвращает FText::FromString(FString::FromInt(MatrixCell->CellID))
176 Возвращает FText::GetEmpty()
```

<a id="sym-871851"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::GetColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.cpp, строка 179 · function

```
FLinearColor UE::DMX::FDMXPixelMappingOutputComponentModel::GetColor() const
```

AST · строки 179–198

```
181 Если (OutputComponent)
183   Если (OutputComponent->IsOverParent())
185     Если (bSelected)
187       Возвращает OutputComponent->GetEditorColor()
189     Иначе
191       Объявляет — const float Opacity = OutputComponent->GetEditorColor().A * .5f;
192       Возвращает OutputComponent->GetEditorColor().CopyWithNewOpacity(Opacity)
197 Возвращает FLinearColor::Red
```

<a id="sym-871852"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::Equals

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.cpp, строка 200 · function

```
bool UE::DMX::FDMXPixelMappingOutputComponentModel::Equals(UDMXPixelMappingBaseComponent * Other) const
```

AST · строки 200–203

```
202 Возвращает OutputComponent && OutputComponent == Other
```

<a id="sym-871853"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.cpp, строка 205 · function

```
void UE::DMX::FDMXPixelMappingOutputComponentModel::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами OutputComponent. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает Collector.AddReferencedObject(OutputComponent)
```

<a id="sym-871854"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::OnSelectedComponentsChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.cpp, строка 210 · function

```
void UE::DMX::FDMXPixelMappingOutputComponentModel::OnSelectedComponentsChanged()
```

AST · строки 210–222

```
212 Объявляет — TSharedPtr<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin();
213 Если (!Toolkit.IsValid())
215   Завершает вызов без значения
218 Если (OutputComponent)
220   Записывает в bSelected значение Toolkit->GetSelectedComponents().Contains(FDMXPixelMappingComponentReference(Toolkit, OutputComponent))
```

<a id="sym-871855"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::GetFixturePatch

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.cpp, строка 224 · function

```
const UDMXEntityFixturePatch * UE::DMX::FDMXPixelMappingOutputComponentModel::GetFixturePatch() const
```

AST · строки 224–237

```
226 Объявляет — const UDMXEntityFixturePatch* FixturePatch = nullptr;
227 Если (UDMXPixelMappingMatrixComponent* Matrix = Cast<UDMXPixelMappingMatrixComponent>(OutputComponent))
229   Записывает в FixturePatch значение Matrix->FixturePatchRef.GetFixturePatch()
231 Иначе
231   Если (UDMXPixelMappingFixtureGroupItemComponent* GroupItem = Cast<UDMXPixelMappingFixtureGroupItemComponent>(OutputComponent))
233     Записывает в FixturePatch значение GroupItem->FixturePatchRef.GetFixturePatch()
236 Возвращает FixturePatch
```

<a id="sym-871856"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::UpdateFixtureNode

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.cpp, строка 239 · function

```
void UE::DMX::FDMXPixelMappingOutputComponentModel::UpdateFixtureNode()
```

AST · строки 239–269

```
241 Вызывает WeakFixtureNode.Reset()
243 Объявляет — const UDMXEntityFixturePatch* FixturePatch = GetFixturePatch();
244 Если (!FixturePatch)
246   Завершает вызов без значения
249 Объявляет — const FGuid& MVRUUID = FixturePatch->GetMVRFixtureUUID();
250 Если (!MVRUUID.IsValid())
252   Завершает вызов без значения
255 Объявляет — const UDMXLibrary* DMXLibrary = FixturePatch->GetParentLibrary();
256 Если (!DMXLibrary)
258   Завершает вызов без значения
262 Объявляет — UDMXMVRGeneralSceneDescription* GeneralSceneDescription = DMXLibrary->GetLazyGeneralSceneDescription();
263 Если (!GeneralSceneDescription)
265   Завершает вызов без значения
268 Записывает в WeakFixtureNode значение GeneralSceneDescription->FindFixtureNode(MVRUUID)
```

<a id="sym-871857"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::FDMXPixelMappingOutputComponentModel

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.h, строка 28 · prototype

```
UE::DMX::FDMXPixelMappingOutputComponentModel::FDMXPixelMappingOutputComponentModel(const TSharedRef<FDMXPixelMappingToolkit> & InToolkit,TWeakObjectPtr<UDMXPixelMappingOutputComponent> InOutputComponent)
```

[Разбор связанной реализации](symbols-0872.md#sym-871836)

Комментарий исходника

```
Constructor
```

<a id="sym-871858"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::~FDMXPixelMappingOutputComponentModel

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.h, строка 31 · prototype

```
UE::DMX::FDMXPixelMappingOutputComponentModel::~FDMXPixelMappingOutputComponentModel()
```

[Разбор связанной реализации](symbols-0872.md#sym-871837)

Комментарий исходника

```
Destructor
```

<a id="sym-871859"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::GetPosition

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.h, строка 34 · prototype

```
FVector2D UE::DMX::FDMXPixelMappingOutputComponentModel::GetPosition() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871838)

Комментарий исходника

```
Returns the position of the component
```

<a id="sym-871860"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::GetSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.h, строка 37 · prototype

```
FVector2D UE::DMX::FDMXPixelMappingOutputComponentModel::GetSize() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871839)

Комментарий исходника

```
Returns the size of the component
```

<a id="sym-871861"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::GetQuaternion

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.h, строка 40 · prototype

```
FQuat2D UE::DMX::FDMXPixelMappingOutputComponentModel::GetQuaternion() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871840)

Комментарий исходника

```
Returns the rotation, in degrees
```

<a id="sym-871862"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::GetName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.h, строка 43 · prototype

```
FText UE::DMX::FDMXPixelMappingOutputComponentModel::GetName() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871841)

Комментарий исходника

```
Returns the Name of the component
```

<a id="sym-871863"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::ShouldDraw

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.h, строка 46 · prototype

```
bool UE::DMX::FDMXPixelMappingOutputComponentModel::ShouldDraw() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871842)

Комментарий исходника

```
Returns true if a widget ever should be drawn
```

<a id="sym-871864"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::ShouldDrawName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.h, строка 49 · prototype

```
bool UE::DMX::FDMXPixelMappingOutputComponentModel::ShouldDrawName() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871843)

Комментарий исходника

```
Returns true if the name should drawn its name
```

<a id="sym-871865"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::ShouldDrawNameAbove

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.h, строка 52 · prototype

```
bool UE::DMX::FDMXPixelMappingOutputComponentModel::ShouldDrawNameAbove() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871844)

Комментарий исходника

```
Returns true if the name should drawn its name above the widget
```

<a id="sym-871866"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::ShouldDrawCellID

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.h, строка 55 · prototype

```
bool UE::DMX::FDMXPixelMappingOutputComponentModel::ShouldDrawCellID() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871845)

Комментарий исходника

```
Returns true if the cell ID should be shown
```

<a id="sym-871867"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::ShouldDrawPatchInfo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.h, строка 58 · prototype

```
bool UE::DMX::FDMXPixelMappingOutputComponentModel::ShouldDrawPatchInfo() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871846)

Комментарий исходника

```
Returns true if the patch info should be shown
```

<a id="sym-871868"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::ShouldDrawPivot

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.h, строка 61 · prototype

```
bool UE::DMX::FDMXPixelMappingOutputComponentModel::ShouldDrawPivot() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871847)

Комментарий исходника

```
Returns true if the pivot should be shown
```

<a id="sym-871869"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::GetAddressesText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.h, строка 64 · prototype

```
FText UE::DMX::FDMXPixelMappingOutputComponentModel::GetAddressesText() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871848)

Комментарий исходника

```
Returns the addresses of the patch as text
```

<a id="sym-871870"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::GetFixtureIDText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.h, строка 67 · prototype

```
FText UE::DMX::FDMXPixelMappingOutputComponentModel::GetFixtureIDText() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871849)

Комментарий исходника

```
Returns the Fixture ID as text. Empty unless a Matrix and Fixture Group Item component
```

<a id="sym-871871"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::GetCellIDText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.h, строка 70 · prototype

```
FText UE::DMX::FDMXPixelMappingOutputComponentModel::GetCellIDText() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871850)

Комментарий исходника

```
Returns the Cell ID as text. Empty unless a Matrix Cell component.
```

<a id="sym-871872"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::GetColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.h, строка 73 · prototype

```
FLinearColor UE::DMX::FDMXPixelMappingOutputComponentModel::GetColor() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871851)

Комментарий исходника

```
Returns the color of the widget
```

<a id="sym-871873"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::Equals

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.h, строка 76 · prototype

```
bool UE::DMX::FDMXPixelMappingOutputComponentModel::Equals(UDMXPixelMappingBaseComponent * Other) const
```

[Разбор связанной реализации](symbols-0872.md#sym-871852)

Комментарий исходника

```
Returns true if this Model handles the Other component
```

<a id="sym-871874"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.h, строка 80 · prototype

```
void UE::DMX::FDMXPixelMappingOutputComponentModel::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0872.md#sym-871853)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-871875"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::GetReferencerName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.h, строка 81 · function

```
FString UE::DMX::FDMXPixelMappingOutputComponentModel::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDMXPixelMappingOutputComponentModel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает TEXT("FDMXPixelMappingOutputComponentModel")
```

<a id="sym-871876"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::OnSelectedComponentsChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.h, строка 89 · prototype

```
void UE::DMX::FDMXPixelMappingOutputComponentModel::OnSelectedComponentsChanged()
```

[Разбор связанной реализации](symbols-0872.md#sym-871854)

Комментарий исходника

```
Called when selected Components changed
```

<a id="sym-871877"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::GetFixturePatch

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.h, строка 92 · prototype

```
const UDMXEntityFixturePatch * UE::DMX::FDMXPixelMappingOutputComponentModel::GetFixturePatch() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871855)

Комментарий исходника

```
Returns the Fixture Patch of the component, or nullptr if the component does not use a Fixture Patch.
```

<a id="sym-871878"></a>

## UE::DMX::FDMXPixelMappingOutputComponentModel::UpdateFixtureNode

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/ViewModels/DMXPixelMappingOutputComponentModel.h, строка 95 · prototype

```
void UE::DMX::FDMXPixelMappingOutputComponentModel::UpdateFixtureNode()
```

[Разбор связанной реализации](symbols-0872.md#sym-871856)

Комментарий исходника

```
Updates the Fixture Node that correlates to this component
```

<a id="sym-871879"></a>

## FDMXPixelMappingPreviewViewportClient::FDMXPixelMappingPreviewViewportClient

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingPreviewViewportClient.cpp, строка 17 · function

```
FDMXPixelMappingPreviewViewportClient::FDMXPixelMappingPreviewViewportClient(TWeakPtr<FDMXPixelMappingToolkit> InWeakToolkit,TWeakPtr<SDMXPixelMappingPreviewViewport> InWeakViewport)
```

AST · строки 17–20

```
18 Инициализирует — : WeakToolkit(InWeakToolkit) , WeakViewport(InWeakViewport)
20 Пустое тело функции.
```

<a id="sym-871880"></a>

## FDMXPixelMappingPreviewViewportClient::IsDrawingVisibleRectOnly

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingPreviewViewportClient.cpp, строка 22 · function

```
bool FDMXPixelMappingPreviewViewportClient::IsDrawingVisibleRectOnly() const
```

AST · строки 22–43

```
24 Если (!WeakToolkit.IsValid() || !WeakViewport.IsValid())
26   Возвращает false
28 Объявляет — const TSharedRef<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin().ToSharedRef();
29 Объявляет — const TSharedRef<SDMXPixelMappingPreviewView> PreviewView = Toolkit->GetOrCreatePreviewView();
31 Объявляет — UDMXPixelMappingRendererComponent* RendererComponent = Toolkit->GetActiveRendererComponent();
32 Объявляет — UTexture* InputTexture = RendererComponent ? RendererComponent->GetRenderedInputTexture() : nullptr;
33 Если (!InputTexture)
35   Возвращает false
38 Объявляет — const int32 ExcessThreshold = GMaxTextureDimensions / 4;
40 Возвращает InputTexture->GetSurfaceWidth() * PreviewView->GetZoomAmount() > ExcessThreshold || InputTexture->GetSurfaceHeight() * PreviewView->GetZoomAmount() > ExcessThreshold
```

<a id="sym-871881"></a>

## FDMXPixelMappingPreviewViewportClient::GetVisibleTextureBoxGraphSpace

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingPreviewViewportClient.cpp, строка 45 · function

```
FBox2D FDMXPixelMappingPreviewViewportClient::GetVisibleTextureBoxGraphSpace() const
```

AST · строки 45–72

```
47 Если (!WeakToolkit.IsValid())
49   Возвращает FBox2D()
51 Объявляет — const TSharedRef<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin().ToSharedRef();
52 Объявляет — const TSharedRef<SDMXPixelMappingPreviewView> PreviewView = Toolkit->GetOrCreatePreviewView();
54 Объявляет — UDMXPixelMappingRendererComponent* RendererComponent = Toolkit->GetActiveRendererComponent();
55 Объявляет — UTexture* InputTexture = RendererComponent ? RendererComponent->GetRenderedInputTexture() : nullptr;
56 Если (!InputTexture || !InputTexture->GetResource())
58   Возвращает FBox2D()
62 Объявляет — const FVector2D TextureDimensions = FVector2D(InputTexture->GetSurfaceWidth(), InputTexture->GetSurfaceHeight());
63 Объявляет — const FBox2D TextureBox(FVector2D::ZeroVector, TextureDimensions);
66 Объявляет — const FGeometry& GraphGeometry = PreviewView->GetGraphTickSpaceGeometry();
67 Объявляет — const FVector2D GraphSize = GraphGeometry.GetAbsoluteSize() / PreviewView->GetZoomAmount();
68 Объявляет — const FVector2D ViewOffset = PreviewView->GetViewOffset();
69 Объявляет — const FBox2D GraphBox(ViewOffset, ViewOffset + GraphSize);
71 Возвращает TextureBox.Overlap(GraphBox)
```

<a id="sym-871882"></a>

## FDMXPixelMappingPreviewViewportClient::Draw

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingPreviewViewportClient.cpp, строка 74 · function

```
void FDMXPixelMappingPreviewViewportClient::Draw(FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 74–151

```
76 Вызывает check(IsInGameThread())
78 Вызывает Canvas->Clear(FColor::Black)
80 Если (!WeakToolkit.IsValid())
82   Завершает вызов без значения
84 Объявляет — const TSharedRef<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin().ToSharedRef();
86 Объявляет — UDMXPixelMappingRendererComponent* RendererComponent = Toolkit->GetActiveRendererComponent();
87 Объявляет — UTexture* InputTexture = RendererComponent ? RendererComponent->GetRenderedInputTexture() : nullptr;
88 Если (!InputTexture || !InputTexture->GetResource())
90   Завершает вызов без значения
93 Объявляет — const TSharedPtr<SDMXPixelMappingPreviewViewport> ViewportWidget = WeakViewport.Pin();
94 Если (!ViewportWidget.IsValid())
96   Завершает вызов без значения
99 Объявляет — const TSharedPtr<FSceneViewport> SceneViewport = ViewportWidget->GetViewport();
100 Если (!SceneViewport.IsValid())
102   Завершает вызов без значения
106 Объявляет — const bool bDrawVisibleRectOnly = IsDrawingVisibleRectOnly();
108 Объявляет — using namespace UE::DMXPixelMapping::Rendering;
109 Объявляет — const TArray<TSharedRef<FPixelMapRenderElement>> RenderElements = RendererComponent->GetPixelMapRenderElements();
110 Перебор — for (const TSharedRef<FPixelMapRenderElement>& Element : RenderElements)
112   Объявляет — const FVector2D UV = Element->GetParameters().UV;
113   Объявляет — const FVector2D UVSize = Element->GetParameters().UVSize;
115   Если (bDrawVisibleRectOnly)
117     Объявляет — const FVector2D PositionGraphSpace = UV * FVector2D{ InputTexture->GetSurfaceWidth(), InputTexture->GetSurfaceHeight() };
118     Объявляет — const FVector2D SizeGraphSpace = UVSize * FVector2D{ InputTexture->GetSurfaceWidth(), InputTexture->GetSurfaceHeight() };
120     Объявляет — const FBox2D ComponentBox(PositionGraphSpace, PositionGraphSpace + SizeGraphSpace);
121     Объявляет — const FBox2D VisibleTextureBox = GetVisibleTextureBoxGraphSpace();
122     Объявляет — const FBox2D VisibleComponentBox = VisibleTextureBox.Overlap(ComponentBox);
124     Если (ComponentBox.bIsValid)
126       Объявляет — const TSharedRef<SDMXPixelMappingPreviewView> PreviewView = Toolkit->GetOrCreatePreviewView();
127       Объявляет — const FVector2D Position = (VisibleComponentBox.Min - VisibleTextureBox.Min) * PreviewView->GetZoomAmount();
128       Объявляет — const FVector2D Size = VisibleComponentBox.GetSize() * PreviewView->GetZoomAmount();
130       Объявляет — FCanvasTileItem TileItem(Position, Size, Element->GetColor());
131       Записывает в TileItem.BlendMode значение ESimpleElementBlendMode::SE_BLEND_MAX
132       Записывает в TileItem.PivotPoint значение FVector2D(0.5, 0.5)
133       Записывает в TileItem.Rotation значение FRotator(0.0, Element->GetParameters().Rotation, 0.0)
134       Вызывает Canvas->DrawItem(TileItem)
137   Иначе
139     Объявляет — const FVector2D Position = UV * InViewport->GetSizeXY();
140     Объявляет — const FVector2D Size = UVSize * InViewport->GetSizeXY();
142     Объявляет — FCanvasTileItem TileItem(Position, Size, Element->GetColor());
143     Записывает в TileItem.BlendMode значение ESimpleElementBlendMode::SE_BLEND_MAX
144     Записывает в TileItem.PivotPoint значение FVector2D(0.5, 0.5)
145     Записывает в TileItem.Rotation значение FRotator(0.0, Element->GetParameters().Rotation, 0.0)
146     Вызывает Canvas->DrawItem(TileItem)
150 Вызывает Canvas->Flush_GameThread()
```

<a id="sym-871883"></a>

## FDMXPixelMappingPreviewViewportClient::FDMXPixelMappingPreviewViewportClient

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingPreviewViewportClient.h, строка 16 · prototype

```
FDMXPixelMappingPreviewViewportClient::FDMXPixelMappingPreviewViewportClient(TWeakPtr<FDMXPixelMappingToolkit> InWeakToolkit,TWeakPtr<SDMXPixelMappingPreviewViewport> InWeakViewport)
```

[Разбор связанной реализации](symbols-0872.md#sym-871879)

Комментарий исходника

```
Constructor
```

<a id="sym-871884"></a>

## FDMXPixelMappingPreviewViewportClient::IsDrawingVisibleRectOnly

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingPreviewViewportClient.h, строка 19 · prototype

```
bool FDMXPixelMappingPreviewViewportClient::IsDrawingVisibleRectOnly() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871880)

Комментарий исходника

```
If true, the widget draws the visible rect of the source texture
```

<a id="sym-871885"></a>

## FDMXPixelMappingPreviewViewportClient::GetVisibleTextureBoxGraphSpace

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingPreviewViewportClient.h, строка 22 · prototype

```
FBox2D FDMXPixelMappingPreviewViewportClient::GetVisibleTextureBoxGraphSpace() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871881)

Комментарий исходника

```
Returns the visible texture size in graph space
```

<a id="sym-871886"></a>

## FDMXPixelMappingPreviewViewportClient::Draw

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingPreviewViewportClient.h, строка 26 · prototype

```
void FDMXPixelMappingPreviewViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0872.md#sym-871882)

Комментарий исходника

```
~ Begin FViewportClient Interface
```

<a id="sym-871887"></a>

## FDMXPixelMappingSceneViewport::FDMXPixelMappingSceneViewport

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingSceneViewport.h, строка 14 · function

```
FDMXPixelMappingSceneViewport::FDMXPixelMappingSceneViewport(const TSharedPtr<SViewport> & InViewportWidget)
```

AST · строки 14–17

```
15 Инициализирует — : FSceneViewport(InViewportWidget)
16 Пустое тело функции.
```

<a id="sym-871888"></a>

## FDMXPixelMappingSceneViewport::Create

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingSceneViewport.h, строка 19 · function

```
TSharedRef<FDMXPixelMappingSceneViewport> FDMXPixelMappingSceneViewport::Create(const TSharedPtr<FViewportClient> & InViewportClient,const TSharedPtr<SViewport> & InViewportWidget)
```

AST · строки 19–22

```
21 Возвращает FSceneViewport::Create<FDMXPixelMappingSceneViewport>(InViewportClient, InViewportWidget)
```

<a id="sym-871889"></a>

## FDMXPixelMappingSceneViewport::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingSceneViewport.h, строка 25 · function

```
FReply FDMXPixelMappingSceneViewport::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 25–30

```
27 Вызывает FSceneViewport::OnMouseButtonDown(InGeometry, MouseEvent)
29 Возвращает FReply::Unhandled()
```

<a id="sym-871890"></a>

## FDMXPixelMappingSceneViewport::OnMouseButtonUp

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingSceneViewport.h, строка 32 · function

```
FReply FDMXPixelMappingSceneViewport::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 32–37

```
34 Вызывает FSceneViewport::OnMouseButtonDown(InGeometry, MouseEvent)
36 Возвращает FReply::Unhandled()
```

<a id="sym-871891"></a>

## FDMXPixelMappingSceneViewport::OnMouseMove

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingSceneViewport.h, строка 39 · function

```
FReply FDMXPixelMappingSceneViewport::OnMouseMove(const FGeometry & InGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 39–44

```
41 Вызывает FSceneViewport::OnMouseButtonDown(InGeometry, MouseEvent)
43 Возвращает FReply::Unhandled()
```

<a id="sym-871892"></a>

## FDMXPixelMappingSceneViewport::OnMouseWheel

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingSceneViewport.h, строка 46 · function

```
FReply FDMXPixelMappingSceneViewport::OnMouseWheel(const FGeometry & InGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 46–51

```
48 Вызывает FSceneViewport::OnMouseWheel(InGeometry, MouseEvent)
50 Возвращает FReply::Handled()
```

<a id="sym-871893"></a>

## FDMXPixelMappingSceneViewport::OnMouseButtonDoubleClick

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingSceneViewport.h, строка 53 · function

```
FReply FDMXPixelMappingSceneViewport::OnMouseButtonDoubleClick(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 53–58

```
55 Вызывает FSceneViewport::OnMouseButtonDoubleClick(InGeometry, InMouseEvent)
57 Возвращает FReply::Unhandled()
```

<a id="sym-871894"></a>

## FDMXPixelMappingSceneViewport::OnTouchStarted

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingSceneViewport.h, строка 60 · function

```
FReply FDMXPixelMappingSceneViewport::OnTouchStarted(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 60–65

```
62 Вызывает FSceneViewport::OnTouchStarted(MyGeometry, InTouchEvent)
64 Возвращает FReply::Unhandled()
```

<a id="sym-871895"></a>

## FDMXPixelMappingSceneViewport::OnTouchMoved

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingSceneViewport.h, строка 67 · function

```
FReply FDMXPixelMappingSceneViewport::OnTouchMoved(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 67–72

```
69 Вызывает FSceneViewport::OnTouchMoved(MyGeometry, InTouchEvent)
71 Возвращает FReply::Unhandled()
```

<a id="sym-871896"></a>

## FDMXPixelMappingSceneViewport::OnTouchEnded

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingSceneViewport.h, строка 74 · function

```
FReply FDMXPixelMappingSceneViewport::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 74–79

```
76 Вызывает FSceneViewport::OnTouchEnded(MyGeometry, InTouchEvent)
78 Возвращает FReply::Unhandled()
```

<a id="sym-871897"></a>

## FDMXPixelMappingSceneViewport::OnTouchForceChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingSceneViewport.h, строка 81 · function

```
FReply FDMXPixelMappingSceneViewport::OnTouchForceChanged(const FGeometry & MyGeometry,const FPointerEvent & TouchEvent)
```

AST · строки 81–86

```
83 Вызывает FSceneViewport::OnTouchForceChanged(MyGeometry, TouchEvent)
85 Возвращает FReply::Unhandled()
```

<a id="sym-871898"></a>

## FDMXPixelMappingSceneViewport::OnTouchFirstMove

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingSceneViewport.h, строка 88 · function

```
FReply FDMXPixelMappingSceneViewport::OnTouchFirstMove(const FGeometry & MyGeometry,const FPointerEvent & TouchEvent)
```

AST · строки 88–93

```
90 Вызывает FSceneViewport::OnTouchFirstMove(MyGeometry, TouchEvent)
92 Возвращает FReply::Unhandled()
```

<a id="sym-871899"></a>

## FDMXPixelMappingSceneViewport::OnTouchGesture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingSceneViewport.h, строка 95 · function

```
FReply FDMXPixelMappingSceneViewport::OnTouchGesture(const FGeometry & MyGeometry,const FPointerEvent & InGestureEvent)
```

AST · строки 95–100

```
97 Вызывает FSceneViewport::OnTouchGesture(MyGeometry, InGestureEvent)
99 Возвращает FReply::Unhandled()
```

<a id="sym-871900"></a>

## FDMXPixelMappingSceneViewport::OnMotionDetected

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingSceneViewport.h, строка 102 · function

```
FReply FDMXPixelMappingSceneViewport::OnMotionDetected(const FGeometry & MyGeometry,const FMotionEvent & InMotionEvent)
```

AST · строки 102–107

```
104 Вызывает FSceneViewport::OnMotionDetected(MyGeometry, InMotionEvent)
106 Возвращает FReply::Unhandled()
```

<a id="sym-871901"></a>

## FDMXPixelMappingSourceTextureViewportClient::FDMXPixelMappingSourceTextureViewportClient

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingSourceTextureViewportClient.cpp, строка 19 · function

```
FDMXPixelMappingSourceTextureViewportClient::FDMXPixelMappingSourceTextureViewportClient(const TSharedPtr<FDMXPixelMappingToolkit> & InToolkit,TWeakPtr<SDMXPixelMappingSourceTextureViewport> InSourceTextureViewport)
```

AST · строки 19–22

```
20 Инициализирует — : WeakToolkit(InToolkit) , WeakSourceTextureViewport(InSourceTextureViewport)
22 Пустое тело функции.
```

<a id="sym-871902"></a>

## FDMXPixelMappingSourceTextureViewportClient::IsDrawingVisibleRectOnly

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingSourceTextureViewportClient.cpp, строка 24 · function

```
bool FDMXPixelMappingSourceTextureViewportClient::IsDrawingVisibleRectOnly() const
```

AST · строки 24–45

```
26 Если (!WeakToolkit.IsValid())
28   Возвращает false
30 Объявляет — const TSharedRef<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin().ToSharedRef();
31 Объявляет — const TSharedRef<SDMXPixelMappingDesignerView> DesignerView = Toolkit->GetOrCreateDesignerView();
33 Объявляет — UDMXPixelMappingRendererComponent* RendererComponent = Toolkit->GetActiveRendererComponent();
34 Объявляет — UTexture* InputTexture = RendererComponent ? RendererComponent->GetRenderedInputTexture() : nullptr;
35 Если (!InputTexture)
37   Возвращает false
40 Объявляет — const int32 ExcessThreshold = GMaxTextureDimensions / 4;
42 Возвращает InputTexture->GetSurfaceWidth() * DesignerView->GetZoomAmount() > ExcessThreshold || InputTexture->GetSurfaceHeight() * DesignerView->GetZoomAmount() > ExcessThreshold
```

<a id="sym-871903"></a>

## FDMXPixelMappingSourceTextureViewportClient::GetVisibleTextureBoxGraphSpace

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingSourceTextureViewportClient.cpp, строка 47 · function

```
FBox2D FDMXPixelMappingSourceTextureViewportClient::GetVisibleTextureBoxGraphSpace() const
```

AST · строки 47–74

```
49 Если (!WeakToolkit.IsValid())
51   Возвращает FBox2D()
53 Объявляет — const TSharedRef<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin().ToSharedRef();
54 Объявляет — const TSharedRef<SDMXPixelMappingDesignerView> DesignerView = Toolkit->GetOrCreateDesignerView();
56 Объявляет — UDMXPixelMappingRendererComponent* RendererComponent = Toolkit->GetActiveRendererComponent();
57 Объявляет — UTexture* InputTexture = RendererComponent ? RendererComponent->GetRenderedInputTexture() : nullptr;
58 Если (!InputTexture || !InputTexture->GetResource())
60   Возвращает FBox2D()
64 Объявляет — const FVector2D TextureDimensions = FVector2D(InputTexture->GetSurfaceWidth(), InputTexture->GetSurfaceHeight());
65 Объявляет — const FBox2D TextureBox(FVector2D::ZeroVector, TextureDimensions);
68 Объявляет — const FGeometry& GraphGeometry = DesignerView->GetGraphTickSpaceGeometry();
69 Объявляет — const FVector2D GraphSize = GraphGeometry.GetAbsoluteSize() / DesignerView->GetZoomAmount();
70 Объявляет — const FVector2D ViewOffset = DesignerView->GetViewOffset();
71 Объявляет — const FBox2D GraphBox(ViewOffset, ViewOffset + GraphSize);
73 Возвращает TextureBox.Overlap(GraphBox)
```

<a id="sym-871904"></a>

## FDMXPixelMappingSourceTextureViewportClient::Draw

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingSourceTextureViewportClient.cpp, строка 76 · function

```
void FDMXPixelMappingSourceTextureViewportClient::Draw(FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 76–138

```
78 Вызывает Canvas->Clear(FColor::Transparent)
80 Если (!WeakToolkit.IsValid())
82   Завершает вызов без значения
84 Объявляет — const TSharedRef<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin().ToSharedRef();
86 Объявляет — UDMXPixelMapping* PixelMapping = Toolkit->GetDMXPixelMapping();
87 Если (!PixelMapping)
89   Завершает вызов без значения
92 Объявляет — const TSharedRef<SDMXPixelMappingDesignerView> DesignerView = Toolkit->GetOrCreateDesignerView();
93 Объявляет — UDMXPixelMappingRendererComponent* RendererComponent = Toolkit->GetActiveRendererComponent();
94 Объявляет — UTexture* InputTexture = RendererComponent ? RendererComponent->GetRenderedInputTexture() : nullptr;
95 Если (!InputTexture || !InputTexture->GetResource())
97   Завершает вызов без значения
100 Объявляет — const TSharedPtr<SDMXPixelMappingSourceTextureViewport> ViewportWidget = WeakSourceTextureViewport.Pin();
101 Если (!ViewportWidget.IsValid())
103   Завершает вызов без значения
107 Объявляет — const FVector2D TextureDimensions = FVector2D(InputTexture->GetSurfaceWidth(), InputTexture->GetSurfaceHeight());
108 Объявляет — const FBox2D TextureBox(FVector2D::ZeroVector, TextureDimensions);
111 Объявляет — const FBox2D VisibleRect = GetVisibleTextureBoxGraphSpace();
112 Объявляет — const FVector2D UV0 = VisibleRect.Min / TextureBox.GetSize();
113 Объявляет — const FVector2D UV1 = VisibleRect.Max / TextureBox.GetSize();
115 Объявляет — const FLinearColor ColorWithExposure = (FLinearColor::White * PixelMapping->DesignerExposure).CopyWithNewOpacity(1.f);
116 Если (IsDrawingVisibleRectOnly())
118   Объявляет — const TSharedPtr<FSceneViewport> SceneViewport = ViewportWidget->GetViewport();
119   Если (!SceneViewport.IsValid())
121     Завершает вызов без значения
124   Объявляет — FCanvasTileItem TileItem(FVector2D::ZeroVector, InputTexture->GetResource(), SceneViewport->GetSizeXY(), UV0, UV1, ColorWithExposure);
125   Записывает в TileItem.BlendMode значение ESimpleElementBlendMode::SE_BLEND_MAX
127   Записывает в bUseDPIScaling значение false
128   Вызывает Canvas->DrawItem(TileItem)
130 Иначе
132   Объявляет — FCanvasTileItem TileItem(VisibleRect.Min * DesignerView->GetZoomAmount(), InputTexture->GetResource(), VisibleRect.GetSize() * DesignerView->GetZoomAmount(), UV0, UV1, ColorWithExposure);
133   Записывает в TileItem.BlendMode значение ESimpleElementBlendMode::SE_BLEND_MAX
135   Записывает в bUseDPIScaling значение true
136   Вызывает Canvas->DrawItem(TileItem)
```

<a id="sym-871905"></a>

## FDMXPixelMappingSourceTextureViewportClient::UpdateViewportClientWindowDPIScale

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingSourceTextureViewportClient.cpp, строка 140 · function

```
float FDMXPixelMappingSourceTextureViewportClient::UpdateViewportClientWindowDPIScale() const
```

AST · строки 140–153

```
142 Объявляет — float DPIScale = 1.f;
143 Если (WeakSourceTextureViewport.IsValid())
145   Объявляет — TSharedPtr<SWindow> WidgetWindow = FSlateApplication::Get().FindWidgetWindow(WeakSourceTextureViewport.Pin().ToSharedRef());
146   Если (WidgetWindow.IsValid())
148     Записывает в DPIScale значение WidgetWindow->GetNativeWindow()->GetDPIScaleFactor()
152 Возвращает DPIScale
```

<a id="sym-871906"></a>

## FDMXPixelMappingSourceTextureViewportClient::FDMXPixelMappingSourceTextureViewportClient

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingSourceTextureViewportClient.h, строка 16 · prototype

```
FDMXPixelMappingSourceTextureViewportClient::FDMXPixelMappingSourceTextureViewportClient(const TSharedPtr<FDMXPixelMappingToolkit> & Toolkit,TWeakPtr<SDMXPixelMappingSourceTextureViewport> InViewport)
```

[Разбор связанной реализации](symbols-0872.md#sym-871901)

Комментарий исходника

```
Constructor
```

<a id="sym-871907"></a>

## FDMXPixelMappingSourceTextureViewportClient::IsDrawingVisibleRectOnly

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingSourceTextureViewportClient.h, строка 19 · prototype

```
bool FDMXPixelMappingSourceTextureViewportClient::IsDrawingVisibleRectOnly() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871902)

Комментарий исходника

```
If true, the widget draws the visible rect of the source texture
```

<a id="sym-871908"></a>

## FDMXPixelMappingSourceTextureViewportClient::GetVisibleTextureBoxGraphSpace

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingSourceTextureViewportClient.h, строка 22 · prototype

```
FBox2D FDMXPixelMappingSourceTextureViewportClient::GetVisibleTextureBoxGraphSpace() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871903)

Комментарий исходника

```
Returns the visible texture size in graph space
```

<a id="sym-871909"></a>

## FDMXPixelMappingSourceTextureViewportClient::Draw

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingSourceTextureViewportClient.h, строка 26 · prototype

```
void FDMXPixelMappingSourceTextureViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0872.md#sym-871904)

Комментарий исходника

```
~ Begin FViewportClient Interface
```

<a id="sym-871910"></a>

## FDMXPixelMappingSourceTextureViewportClient::ShouldDPIScaleSceneCanvas

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingSourceTextureViewportClient.h, строка 27 · function

```
bool FDMXPixelMappingSourceTextureViewportClient::ShouldDPIScaleSceneCanvas() const
```

AST · строки 27–27

```
27 Возвращает bUseDPIScaling
```

<a id="sym-871911"></a>

## FDMXPixelMappingSourceTextureViewportClient::UpdateViewportClientWindowDPIScale

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Viewports/DMXPixelMappingSourceTextureViewportClient.h, строка 31 · prototype

```
float FDMXPixelMappingSourceTextureViewportClient::UpdateViewportClientWindowDPIScale() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871905)

Комментарий исходника

```
~ Begin FViewport Interface
```

<a id="sym-871912"></a>

## SDMXPixelMappingDMXLibraryView::~SDMXPixelMappingDMXLibraryView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.cpp, строка 35 · function

```
SDMXPixelMappingDMXLibraryView::~SDMXPixelMappingDMXLibraryView()
```

AST · строки 35–41

```
37 Если (ViewModel && FixturePatchList.IsValid())
39   Вызывает ViewModel->SaveFixturePatchListDescriptor(FixturePatchList->MakeListDescriptor())
```

<a id="sym-871913"></a>

## SDMXPixelMappingDMXLibraryView::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.cpp, строка 43 · function

```
void SDMXPixelMappingDMXLibraryView::Construct(const FArguments & InArgs,const TSharedPtr<FDMXPixelMappingToolkit> & InToolkit)
```

AST · строки 43–236

```
45 Записывает в WeakToolkit значение InToolkit
46 Если (!WeakToolkit.IsValid())
48   Завершает вызов без значения
50 Объявляет — const TSharedRef<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin().ToSharedRef();
51 Записывает в ViewModel значение NewObject<UDMXPixelMappingDMXLibraryViewModel>()
53 Объявляет — FDetailsViewArgs DetailsViewArgs;
54 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
55 Записывает в DetailsViewArgs.bHideSelectionTip значение true
56 Записывает в DetailsViewArgs.bAllowSearch значение false
57 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
59 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
60 Записывает в ModelDetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
61 Вызывает ModelDetailsView->SetObject(ViewModel)
63 Объявляет — const TAttribute<bool> AddFixtureGroupEnabledAttribute = TAttribute<bool>::CreateLambda( [this]() { return bRenderComponentContainedInSelection; });
69 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) // Add button + SVerticalBox::Slot() .HAlign(HAlign_Left) .Padding(4.f) .AutoHeight() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .ForegroundColor(FLinearColor::White) .ToolTipText_Lambda([this]() { return bRenderComponentContainedInSelection ? LOCTEXT("AddFixtureGroupTooltip", "Adds a Fixture Group to the Pixel Mapping. In the fixture group, a DMX Library can be selected.") : LOCTEXT("CannotAddFixtureGroupTooltip", "Please select a source texture"); }) .ContentPadding(FMargin(5.0f, 1.0f)) .OnClicked(this, &SDMXPixelMappingDMXLibraryView::OnAddFixtureGroupButtonClicked) .IsEnabled(AddFixtureGroupEnabledAttribute) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.f, 1.f)) [ SNew(SImage) .Image(FAppStyle::GetBrush("Plus")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(2.f, 0.f, 2.f, 0.f)) [ SNew(STextBlock) .Text(LOCTEXT("AddFixtureGroupLabel", "Add Fixture Group")) ] ] ] // Fixture group name + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryTop")) .Padding(4.f) [ SAssignNew(FixtureGroupNameTextBlock, STextBlock) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") ] ] // DMX Library (Model details) + SVerticalBox::Slot() .AutoHeight() [ ModelDetailsView.ToSharedRef() ] // Add Patches + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(AddPatchesWrapBox, SWrapBox) .UseAllottedSize(true) + SWrapBox::Slot() .Padding(4.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .ForegroundColor(FLinearColor::White) .ToolTipText(LOCTEXT("AddSelectedPatchesTooltip", "Adds the selected patches to the Pixel Mapping")) .ContentPadding(FMargin(5.0f, 1.0f)) .OnClicked(this, &SDMXPixelMappingDMXLibraryView::OnAddSelectedPatchesClicked) .Content() [ SNew(STextBlock) .Text(LOCTEXT("AddSelectedPatchesLabel", "Add Selected Patches")) ] ] + SWrapBox::Slot() .Padding(8.f, 4.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .ForegroundColor(FLinearColor::White) .ToolTipText(LOCTEXT("AddAllPatchesTooltip", "Adds all patches to the Pixel Mapping")) .ContentPadding(FMargin(5.0f, 1.0f)) .OnClicked(this, &SDMXPixelMappingDMXLibraryView::OnAddAllPatchesClicked) .Content() [ SNew(STextBlock) .Text(LOCTEXT("AddAllPatchesLabel", "Add All Patches")) ] ] + SWrapBox::Slot() .Padding(8.f, 4.f) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked(this, &SDMXPixelMappingDMXLibraryView::GetUsePatchColorCheckState) .OnCheckStateChanged(this, &SDMXPixelMappingDMXLibraryView::OnUsePatchColorCheckStateChanged) [ SNew(STextBlock) .Text(LOCTEXT("UsePatchColorCheckBoxLabel", "Use Patch Color")) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) ] ] ] // The fixture patch list + SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(FMargin(8.f, 2.f, 2.f, 0.f)) [ SAssignNew(ListOrAllPatchesAddedSwitcher, SWidgetSwitcher) // Fixture patch list + SWidgetSwitcher::Slot() [ SAssignNew(FixturePatchList, SDMXPixelMappingFixturePatchList, Toolkit, ViewModel) ] // All patches added info box + SWidgetSwitcher::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SAssignNew(AllPatchesAddedTextBlock, STextBlock) .Text(LOCTEXT("AllPatchesAddedHint", "All Patches added to Pixel Mapping")) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) ] ] ] ] ]
222 Вызывает ForceRefresh()
225 Вызывает ViewModel->OnDMXLibraryChanged.AddSP(this, &SDMXPixelMappingDMXLibraryView::RequestRefresh)
226 Вызывает UDMXLibrary::GetOnEntitiesAdded().AddSP(this, &SDMXPixelMappingDMXLibraryView::OnEntityAddedOrRemoved)
227 Вызывает UDMXLibrary::GetOnEntitiesRemoved().AddSP(this, &SDMXPixelMappingDMXLibraryView::OnEntityAddedOrRemoved)
228 Вызывает UDMXPixelMappingBaseComponent::GetOnComponentAdded().AddSP(this, &SDMXPixelMappingDMXLibraryView::OnComponentAddedOrRemoved)
229 Вызывает UDMXPixelMappingBaseComponent::GetOnComponentRemoved().AddSP(this, &SDMXPixelMappingDMXLibraryView::OnComponentAddedOrRemoved)
232 Вызывает Toolkit->GetOnSelectedComponentsChangedDelegate().AddSP(this, &SDMXPixelMappingDMXLibraryView::OnComponentSelected)
235 Вызывает OnComponentSelected()
```

<a id="sym-871914"></a>

## SDMXPixelMappingDMXLibraryView::Construct::__anon2c566e790102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.cpp, строка 65 · function

```
SDMXPixelMappingDMXLibraryView::Construct::__anon2c566e790102()
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — [this]
66 Возвращает bRenderComponentContainedInSelection
```

<a id="sym-871915"></a>

## SDMXPixelMappingDMXLibraryView::Construct::__anon2c566e790202

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.cpp, строка 86 · function

```
SDMXPixelMappingDMXLibraryView::Construct::__anon2c566e790202()
```

Лямбда AST · строки 86–90

```
85 Захват лямбды — [this]
87 Возвращает bRenderComponentContainedInSelection ? LOCTEXT("AddFixtureGroupTooltip", "Adds a Fixture Group to the Pixel Mapping. In the fixture group, a DMX Library can be selected.") : LOCTEXT("CannotAddFixtureGroupTooltip", "Please select a source texture")
```

<a id="sym-871916"></a>

## SDMXPixelMappingDMXLibraryView::RequestRefresh

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.cpp, строка 238 · function

```
void SDMXPixelMappingDMXLibraryView::RequestRefresh()
```

AST · строки 238–244

```
240 Если (!RefreshTimerHandle.IsValid())
242   Записывает в RefreshTimerHandle значение GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSP(this, &SDMXPixelMappingDMXLibraryView::ForceRefresh))
```

<a id="sym-871917"></a>

## SDMXPixelMappingDMXLibraryView::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.cpp, строка 246 · function

```
void SDMXPixelMappingDMXLibraryView::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами ViewModel. Сам вызов записан как отдельная инструкция.

AST · строки 246–249

```
248 Вызывает Collector.AddReferencedObject(ViewModel)
```

<a id="sym-871918"></a>

## SDMXPixelMappingDMXLibraryView::PostUndo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.cpp, строка 251 · function

```
void SDMXPixelMappingDMXLibraryView::PostUndo(bool bSuccess)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 251–254

```
253 Вызывает RequestRefresh()
```

<a id="sym-871919"></a>

## SDMXPixelMappingDMXLibraryView::PostRedo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.cpp, строка 256 · function

```
void SDMXPixelMappingDMXLibraryView::PostRedo(bool bSuccess)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 256–259

```
258 Вызывает RequestRefresh()
```

<a id="sym-871920"></a>

## SDMXPixelMappingDMXLibraryView::ForceRefresh

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.cpp, строка 261 · function

```
void SDMXPixelMappingDMXLibraryView::ForceRefresh()
```

AST · строки 261–324

```
263 Вызывает RefreshTimerHandle.Invalidate()
265 Если (ensureMsgf(ViewModel, TEXT("Invalid view model for PixelMapping DMX Library View, cannot display view.")))
267   Вызывает ViewModel->UpdateFixtureGroupFromSelection(WeakToolkit)
270   Объявляет — const UDMXPixelMappingFixtureGroupComponent* EditedFixtureGroup = ViewModel->GetFixtureGroupComponent();
271   Объявляет — const EVisibility DMXLibraryVisibility = EditedFixtureGroup ? EVisibility::Visible : EVisibility::Collapsed;
272   Вызывает ModelDetailsView->SetVisibility(DMXLibraryVisibility)
275   Объявляет — const FText FixtureGroupNameText = [EditedFixtureGroup, this]() { if (EditedFixtureGroup) { return FText::FromString(EditedFixtureGroup->GetUserName()); } else if (ViewModel->IsMoreThanOneFixtureGroupSelected()) { return LOCTEXT("ManyFixtureGroupsSelectedHint", "More than one Fixture Group selected"); } else { return LOCTEXT("NoFixtureGroupSelectedHint", "No Fixture Group selected"); } }();
290   Вызывает FixtureGroupNameTextBlock->SetText(FixtureGroupNameText)
293   Объявляет — UDMXLibrary* DMXLibrary = EditedFixtureGroup ? EditedFixtureGroup->DMXLibrary.Get() : nullptr;
294   Объявляет — const EVisibility FixturePatchListVisibility = DMXLibrary ? EVisibility::Visible : EVisibility::Collapsed;
295   Вызывает FixturePatchList->SetDMXLibrary(DMXLibrary)
298   Объявляет — const TArray<UDMXEntityFixturePatch*> FixturePatchesInDMXLibrary = GetFixturePatchesInDMXLibrary();
299   Объявляет — const TArray<UDMXEntityFixturePatch*> FixturePatchesInPixelMapping = GetFixturePatchesInPixelMapping();
301   Объявляет — TArray<UDMXEntityFixturePatch*> HiddenFixturePatches;
302   Вызывает Algo::CopyIf(FixturePatchesInDMXLibrary, HiddenFixturePatches, [&FixturePatchesInPixelMapping](const UDMXEntityFixturePatch* FixturePatchInDMXLibrary) { return FixturePatchesInPixelMapping.Contains(FixturePatchInDMXLibrary); })
307   Вызывает FixturePatchList->SetExcludedFixturePatches(HiddenFixturePatches)
310   Объявляет — const EVisibility AddFixturePatchOptionsVisibility = FixturePatchesInDMXLibrary.Num() > HiddenFixturePatches.Num() ? EVisibility::Visible : EVisibility::Collapsed;
311   Вызывает AddPatchesWrapBox->SetVisibility(AddFixturePatchOptionsVisibility)
313   Если (AddFixturePatchOptionsVisibility == EVisibility::Visible)
315     Вызывает ListOrAllPatchesAddedSwitcher->SetActiveWidget(FixturePatchList.ToSharedRef())
317   Иначе
319     Вызывает ListOrAllPatchesAddedSwitcher->SetActiveWidget(AllPatchesAddedTextBlock.ToSharedRef())
322   Вызывает FixturePatchList->RequestRefresh()
```

<a id="sym-871921"></a>

## SDMXPixelMappingDMXLibraryView::ForceRefresh::__anon2c566e790302

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.cpp, строка 276 · function

```
SDMXPixelMappingDMXLibraryView::ForceRefresh::__anon2c566e790302()
```

Лямбда AST · строки 276–289

```
275 Захват лямбды — [EditedFixtureGroup, this]
277 Если (EditedFixtureGroup)
279   Возвращает FText::FromString(EditedFixtureGroup->GetUserName())
281 Иначе
281   Если (ViewModel->IsMoreThanOneFixtureGroupSelected())
283     Возвращает LOCTEXT("ManyFixtureGroupsSelectedHint", "More than one Fixture Group selected")
285   Иначе
287     Возвращает LOCTEXT("NoFixtureGroupSelectedHint", "No Fixture Group selected")
```

<a id="sym-871922"></a>

## SDMXPixelMappingDMXLibraryView::ForceRefresh::__anon2c566e790402

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.cpp, строка 304 · function

```
SDMXPixelMappingDMXLibraryView::ForceRefresh::__anon2c566e790402(const UDMXEntityFixturePatch* FixturePatchInDMXLibrary)
```

Лямбда AST · строки 304–306

```
303 Захват лямбды — [&FixturePatchesInPixelMapping]
305 Возвращает FixturePatchesInPixelMapping.Contains(FixturePatchInDMXLibrary)
```

<a id="sym-871923"></a>

## SDMXPixelMappingDMXLibraryView::OnComponentSelected

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.cpp, строка 326 · function

```
void SDMXPixelMappingDMXLibraryView::OnComponentSelected()
```

AST · строки 326–350

```
328 Объявляет — const TSharedPtr<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin();
329 Если (!Toolkit.IsValid())
331   Завершает вызов без значения
334 Записывает в bRenderComponentContainedInSelection значение false
336 Объявляет — const TSet<FDMXPixelMappingComponentReference>& SelectedComponents = Toolkit->GetSelectedComponents();
337 Перебор — for (const FDMXPixelMappingComponentReference& ComponentReference : SelectedComponents)
339   Объявляет — UDMXPixelMappingBaseComponent* Component = ComponentReference.GetComponent();
340   Тело цикла — do
343     Обновляет bRenderComponentContainedInSelection операцией |= с Component->GetClass() == UDMXPixelMappingRendererComponent::StaticClass()
345     Записывает в Component значение Component->GetParent()
340   Условие продолжения — (Component)
349 Вызывает RequestRefresh()
```

<a id="sym-871924"></a>

## SDMXPixelMappingDMXLibraryView::OnEntityAddedOrRemoved

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.cpp, строка 352 · function

```
void SDMXPixelMappingDMXLibraryView::OnEntityAddedOrRemoved(UDMXLibrary * DMXLibrary,TArray<UDMXEntity * > Entities)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 352–355

```
354 Вызывает RequestRefresh()
```

<a id="sym-871925"></a>

## SDMXPixelMappingDMXLibraryView::OnComponentAddedOrRemoved

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.cpp, строка 357 · function

```
void SDMXPixelMappingDMXLibraryView::OnComponentAddedOrRemoved(UDMXPixelMapping * PixelMapping,UDMXPixelMappingBaseComponent * Component)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 357–360

```
359 Вызывает RequestRefresh()
```

<a id="sym-871926"></a>

## SDMXPixelMappingDMXLibraryView::OnAddFixtureGroupButtonClicked

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.cpp, строка 362 · function

```
FReply SDMXPixelMappingDMXLibraryView::OnAddFixtureGroupButtonClicked()
```

AST · строки 362–373

```
364 Если (ensureMsgf(ViewModel, TEXT("Invalid view model for PixelMapping DMX Library View, cannot display view.")))
366   Объявляет — const FScopedTransaction AddFixtureGroupTransaction(LOCTEXT("AddFixtureGroupTransaction", "Add Fixture Group"));
367   Вызывает ViewModel->CreateAndSetNewFixtureGroup(WeakToolkit)
369   Вызывает RequestRefresh()
372 Возвращает FReply::Handled()
```

<a id="sym-871927"></a>

## SDMXPixelMappingDMXLibraryView::OnAddSelectedPatchesClicked

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.cpp, строка 375 · function

```
FReply SDMXPixelMappingDMXLibraryView::OnAddSelectedPatchesClicked()
```

AST · строки 375–392

```
377 Если (WeakToolkit.IsValid() && ensureMsgf(ViewModel, TEXT("Invalid view model for PixelMapping DMX Library View, cannot display view.")))
380   Объявляет — const FScopedTransaction AddSelectedFixturePatchesTransaction(LOCTEXT("AddSelectedFixturePatchesTransaction", "Add Fixture Patches to Pixel Mapping"));
382   Объявляет — const TArray<UDMXEntityFixturePatch*> SelectedFixturePatches = FixturePatchList->GetSelectedFixturePatches();
383   Вызывает ViewModel->AddFixturePatchesEnsured(SelectedFixturePatches)
386   Вызывает FixturePatchList->SelectAfter(SelectedFixturePatches)
388   Вызывает RequestRefresh()
391 Возвращает FReply::Handled()
```

<a id="sym-871928"></a>

## SDMXPixelMappingDMXLibraryView::OnAddAllPatchesClicked

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.cpp, строка 394 · function

```
FReply SDMXPixelMappingDMXLibraryView::OnAddAllPatchesClicked()
```

AST · строки 394–407

```
396 Если (ensureMsgf(ViewModel, TEXT("Invalid view model for PixelMapping DMX Library View, cannot display view.")))
398   Объявляет — const FScopedTransaction AddAllFixturePatchesTransaction(LOCTEXT("AddAllFixturePatchesTransaction", "Add Fixture Patches to Pixel Mapping"));
400   Объявляет — const TArray<UDMXEntityFixturePatch*> FixturePatchesInList = FixturePatchList->GetFixturePatchesInList();
401   Вызывает ViewModel->AddFixturePatchesEnsured(FixturePatchesInList)
403   Вызывает RequestRefresh()
406 Возвращает FReply::Handled()
```

<a id="sym-871929"></a>

## SDMXPixelMappingDMXLibraryView::GetUsePatchColorCheckState

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.cpp, строка 409 · function

```
ECheckBoxState SDMXPixelMappingDMXLibraryView::GetUsePatchColorCheckState() const
```

AST · строки 409–412

```
411 Возвращает ViewModel && ViewModel->ShouldNewComponentsUsePatchColor() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-871930"></a>

## SDMXPixelMappingDMXLibraryView::OnUsePatchColorCheckStateChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.cpp, строка 414 · function

```
void SDMXPixelMappingDMXLibraryView::OnUsePatchColorCheckStateChanged(ECheckBoxState NewCheckState)
```

AST · строки 414–421

```
416 Если (ensureMsgf(ViewModel, TEXT("Invalid view model for PixelMapping DMX Library View, cannot display view.")))
418   Объявляет — const bool bNewPatchesShouldUsePatchColor = NewCheckState == ECheckBoxState::Checked;
419   Вызывает ViewModel->SetNewComponentsUsePatchColor(bNewPatchesShouldUsePatchColor)
```

<a id="sym-871931"></a>

## SDMXPixelMappingDMXLibraryView::GetFixturePatchesInDMXLibrary

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.cpp, строка 423 · function

```
TArray<UDMXEntityFixturePatch * > SDMXPixelMappingDMXLibraryView::GetFixturePatchesInDMXLibrary() const
```

AST · строки 423–432

```
425 Если (!ensureMsgf(ViewModel, TEXT("Invalid view model for PixelMapping DMX Library View, cannot display view.")))
427   Возвращает TArray<UDMXEntityFixturePatch*>()
430 Объявляет — UDMXLibrary* DMXLibrary = ViewModel->GetDMXLibrary();
431 Возвращает DMXLibrary ? DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>() : TArray<UDMXEntityFixturePatch*>()
```

<a id="sym-871932"></a>

## SDMXPixelMappingDMXLibraryView::GetFixturePatchesInPixelMapping

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.cpp, строка 434 · function

```
TArray<UDMXEntityFixturePatch * > SDMXPixelMappingDMXLibraryView::GetFixturePatchesInPixelMapping() const
```

AST · строки 434–467

```
436 Объявляет — TArray<UDMXEntityFixturePatch*> FixturePatchesInPixelMapping;
437 Если (!ensureMsgf(ViewModel, TEXT("Invalid view model for PixelMapping DMX Library View, cannot display view.")))
439   Возвращает FixturePatchesInPixelMapping
442 Объявляет — UDMXPixelMapping* PixelMapping = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetDMXPixelMapping() : nullptr;
443 Объявляет — UDMXLibrary* DMXLibrary = ViewModel->GetDMXLibrary();
445 Если (PixelMapping && DMXLibrary)
447   Вызывает PixelMapping->ForEachComponent([&FixturePatchesInPixelMapping, DMXLibrary](UDMXPixelMappingBaseComponent* Component) { if (UDMXPixelMappingFixtureGroupItemComponent* FixtureGroupItem = Cast<UDMXPixelMappingFixtureGroupItemComponent>(Component)) { if (FixtureGroupItem->FixturePatchRef.DMXLibrary == DMXLibrary) { FixturePatchesInPixelMapping.Add(FixtureGroupItem->FixturePatchRef.GetFixturePatch()); } } else if (UDMXPixelMappingMatrixComponent* Matrix = Cast<UDMXPixelMappingMatrixComponent>(Component)) { if (Matrix->FixturePatchRef.DMXLibrary == DMXLibrary) { FixturePatchesInPixelMapping.Add(Matrix->FixturePatchRef.GetFixturePatch()); } } })
466 Возвращает FixturePatchesInPixelMapping
```

<a id="sym-871933"></a>

## SDMXPixelMappingDMXLibraryView::GetFixturePatchesInPixelMapping::__anon2c566e790502

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.cpp, строка 448 · function

```
SDMXPixelMappingDMXLibraryView::GetFixturePatchesInPixelMapping::__anon2c566e790502(UDMXPixelMappingBaseComponent* Component)
```

Лямбда AST · строки 448–463

```
447 Захват лямбды — [&FixturePatchesInPixelMapping, DMXLibrary]
449 Если (UDMXPixelMappingFixtureGroupItemComponent* FixtureGroupItem = Cast<UDMXPixelMappingFixtureGroupItemComponent>(Component))
451   Если (FixtureGroupItem->FixturePatchRef.DMXLibrary == DMXLibrary)
453     Вызывает FixturePatchesInPixelMapping.Add(FixtureGroupItem->FixturePatchRef.GetFixturePatch())
456 Иначе
456   Если (UDMXPixelMappingMatrixComponent* Matrix = Cast<UDMXPixelMappingMatrixComponent>(Component))
458     Если (Matrix->FixturePatchRef.DMXLibrary == DMXLibrary)
460       Вызывает FixturePatchesInPixelMapping.Add(Matrix->FixturePatchRef.GetFixturePatch())
```

<a id="sym-871934"></a>

## SDMXPixelMappingDMXLibraryView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.h, строка 34 · function

```
SDMXPixelMappingDMXLibraryView::SLATE_BEGIN_ARGS(SDMXPixelMappingDMXLibraryView)
```

AST · строки 34–35

```
35 Пустое тело функции.
```

<a id="sym-871935"></a>

## SDMXPixelMappingDMXLibraryView::~SDMXPixelMappingDMXLibraryView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.h, строка 39 · prototype

```
SLATE_END_ARGS () SDMXPixelMappingDMXLibraryView::~SDMXPixelMappingDMXLibraryView()
```

Реализация для этой записи пока не установлена.

<a id="sym-871936"></a>

## SDMXPixelMappingDMXLibraryView::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.h, строка 42 · prototype

```
void SDMXPixelMappingDMXLibraryView::Construct(const FArguments & InArgs,const TSharedPtr<FDMXPixelMappingToolkit> & InToolkit)
```

[Разбор связанной реализации](symbols-0872.md#sym-871913)

Комментарий исходника

```
Constructs this widget
```

<a id="sym-871937"></a>

## SDMXPixelMappingDMXLibraryView::RequestRefresh

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.h, строка 45 · prototype

```
void SDMXPixelMappingDMXLibraryView::RequestRefresh()
```

[Разбор связанной реализации](symbols-0872.md#sym-871916)

Комментарий исходника

```
Refreshes the widget on the next tick
```

<a id="sym-871938"></a>

## SDMXPixelMappingDMXLibraryView::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.h, строка 49 · prototype

```
void SDMXPixelMappingDMXLibraryView::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0872.md#sym-871917)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-871939"></a>

## SDMXPixelMappingDMXLibraryView::GetReferencerName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.h, строка 50 · function

```
FString SDMXPixelMappingDMXLibraryView::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SDMXPixelMappingDMXLibraryView". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает TEXT("SDMXPixelMappingDMXLibraryView")
```

<a id="sym-871940"></a>

## SDMXPixelMappingDMXLibraryView::PostUndo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.h, строка 57 · prototype

```
void SDMXPixelMappingDMXLibraryView::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0872.md#sym-871918)

Комментарий исходника

```
~ Begin FSelfRegisteringEditorUndoClient interface
```

<a id="sym-871941"></a>

## SDMXPixelMappingDMXLibraryView::PostRedo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.h, строка 58 · prototype

```
void SDMXPixelMappingDMXLibraryView::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0872.md#sym-871919)

<a id="sym-871942"></a>

## SDMXPixelMappingDMXLibraryView::ForceRefresh

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.h, строка 63 · prototype

```
void SDMXPixelMappingDMXLibraryView::ForceRefresh()
```

[Разбор связанной реализации](symbols-0872.md#sym-871920)

Комментарий исходника

```
Refreshes the widget
```

<a id="sym-871943"></a>

## SDMXPixelMappingDMXLibraryView::OnComponentSelected

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.h, строка 66 · prototype

```
void SDMXPixelMappingDMXLibraryView::OnComponentSelected()
```

[Разбор связанной реализации](symbols-0872.md#sym-871923)

Комментарий исходника

```
Called when a component was selected
```

<a id="sym-871944"></a>

## SDMXPixelMappingDMXLibraryView::OnEntityAddedOrRemoved

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.h, строка 69 · prototype

```
void SDMXPixelMappingDMXLibraryView::OnEntityAddedOrRemoved(UDMXLibrary * DMXLibrary,TArray<UDMXEntity * > Entities)
```

[Разбор связанной реализации](symbols-0872.md#sym-871924)

Комментарий исходника

```
Called when an entity was added or removed from the DMX Library
```

<a id="sym-871945"></a>

## SDMXPixelMappingDMXLibraryView::OnComponentAddedOrRemoved

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.h, строка 72 · prototype

```
void SDMXPixelMappingDMXLibraryView::OnComponentAddedOrRemoved(UDMXPixelMapping * PixelMapping,UDMXPixelMappingBaseComponent * Component)
```

[Разбор связанной реализации](symbols-0872.md#sym-871925)

Комментарий исходника

```
Called when a component was added or removed from pixel mapping
```

<a id="sym-871946"></a>

## SDMXPixelMappingDMXLibraryView::OnAddFixtureGroupButtonClicked

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.h, строка 75 · prototype

```
FReply SDMXPixelMappingDMXLibraryView::OnAddFixtureGroupButtonClicked()
```

[Разбор связанной реализации](symbols-0872.md#sym-871926)

Комментарий исходника

```
Called when the 'Add Fixture Group' button was clicked
```

<a id="sym-871947"></a>

## SDMXPixelMappingDMXLibraryView::OnAddSelectedPatchesClicked

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.h, строка 78 · prototype

```
FReply SDMXPixelMappingDMXLibraryView::OnAddSelectedPatchesClicked()
```

[Разбор связанной реализации](symbols-0872.md#sym-871927)

Комментарий исходника

```
Called when the 'Add Selected Patches' button was clicked
```

<a id="sym-871948"></a>

## SDMXPixelMappingDMXLibraryView::OnAddAllPatchesClicked

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.h, строка 81 · prototype

```
FReply SDMXPixelMappingDMXLibraryView::OnAddAllPatchesClicked()
```

[Разбор связанной реализации](symbols-0872.md#sym-871928)

Комментарий исходника

```
Called when the 'Add All Patches' button was clicked
```

<a id="sym-871949"></a>

## SDMXPixelMappingDMXLibraryView::GetUsePatchColorCheckState

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.h, строка 84 · prototype

```
ECheckBoxState SDMXPixelMappingDMXLibraryView::GetUsePatchColorCheckState() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871929)

Комментарий исходника

```
Returns the check state of the 'use patch color' check box
```

<a id="sym-871950"></a>

## SDMXPixelMappingDMXLibraryView::OnUsePatchColorCheckStateChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.h, строка 87 · prototype

```
void SDMXPixelMappingDMXLibraryView::OnUsePatchColorCheckStateChanged(ECheckBoxState NewCheckState)
```

[Разбор связанной реализации](symbols-0872.md#sym-871930)

Комментарий исходника

```
Called when the check state of the 'use patch color' check box changed
```

<a id="sym-871951"></a>

## SDMXPixelMappingDMXLibraryView::GetFixturePatchesInDMXLibrary

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.h, строка 90 · prototype

```
TArray<UDMXEntityFixturePatch * > SDMXPixelMappingDMXLibraryView::GetFixturePatchesInDMXLibrary() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871931)

Комментарий исходника

```
Helper that returns all fixture patches in use in the pixel mapping
```

<a id="sym-871952"></a>

## SDMXPixelMappingDMXLibraryView::GetFixturePatchesInPixelMapping

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDMXLibraryView.h, строка 93 · prototype

```
TArray<UDMXEntityFixturePatch * > SDMXPixelMappingDMXLibraryView::GetFixturePatchesInPixelMapping() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871932)

Комментарий исходника

```
Helper that returns all fixture patches in use in the pixel mapping
```

<a id="sym-871953"></a>

## SDMXPixelMappingDesignerView::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 36 · function

```
void SDMXPixelMappingDesignerView::Construct(const FArguments & InArgs,const TSharedRef<FDMXPixelMappingToolkit> & InToolkit)
```

AST · строки 36–228

```
38 Объявляет — using namespace UE::DMX;
40 Вызывает SDMXPixelMappingSurface::Construct(SDMXPixelMappingSurface::FArguments() .AllowContinousZoomInterpolation(false) .Content() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Graph.TitleBackground"))) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SDMXPixelMappingDesignerView::GetHoveredComponentParentNameText) .TextStyle(FAppStyle::Get(), TEXT("GraphBreadcrumbButtonText")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("BreadcrumbTrail.Delimiter")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SDMXPixelMappingDesignerView::GetHoveredComponentNameText) .TextStyle(FAppStyle::Get(), TEXT("GraphBreadcrumbButtonText")) ] ] ] ] + SVerticalBox::Slot() [ SNew(SGridPanel) .FillColumn(1, 1.0f) .FillRow(1, 1.0f) // Corner + SGridPanel::Slot(0, 0) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("GenericWhiteBox")) .BorderBackgroundColor(FLinearColor(FColor(48, 48, 48))) ] // Top Ruler + SGridPanel::Slot(1, 0) [ SAssignNew(TopRuler, SDMXPixelMappingRuler) .Orientation(Orient_Horizontal) .Visibility(this, &SDMXPixelMappingDesignerView::GetRulerVisibility) ] // Side Ruler + SGridPanel::Slot(0, 1) [ SAssignNew(SideRuler, SDMXPixelMappingRuler) .Orientation(Orient_Vertical) .Visibility(this, &SDMXPixelMappingDesignerView::GetRulerVisibility) ] + SGridPanel::Slot(1, 1) [ SAssignNew(PreviewHitTestRoot, SOverlay) .Visibility(EVisibility::Visible) .Clipping(EWidgetClipping::ClipToBoundsAlways) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(ZoomPan, SDMXPixelMappingZoomPan) .ZoomAmount(this, &SDMXPixelMappingDesignerView::GetZoomAmount) .ViewOffset(this, &SDMXPixelMappingDesignerView::GetViewOffset) .Visibility(this, &SDMXPixelMappingDesignerView::GetZoomPanVisibility) [ SNew(SOverlay) // Viewport + SOverlay::Slot() [ SAssignNew(SourceTextureViewport, SDMXPixelMappingSourceTextureViewport, InToolkit) ] // Designer canvas + SOverlay::Slot() [ SAssignNew(DesignCanvasBorder, SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(0.f) [ SAssignNew(DesignCanvas, SConstraintCanvas) .Visibility(EVisibility::HitTestInvisible) ] ] ] ] // A layer in the overlay where we put all the tools for the user + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(ExtensionWidgetCanvas, SCanvas) .Visibility(this, &SDMXPixelMappingDesignerView::GetExtensionCanvasVisibility) ] // Top toolbar UI + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SHorizontalBox) // Zoom text + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 2.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "Graph.ZoomText") .Text(this, &SDMXPixelMappingDesignerView::GetZoomText) .ColorAndOpacity(this, &SDMXPixelMappingDesignerView::GetZoomTextColorAndOpacity) ] // Cursor position + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 2.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "Graph.ZoomText") .Font(FCoreStyle::GetDefaultFontStyle(TEXT("BoldCondensed"), 14)) .Text(this, &SDMXPixelMappingDesignerView::GetCursorPositionText) .ColorAndOpacity(FLinearColor(1.f, 1.f, 1.f, 0.25f)) .Visibility(this, &SDMXPixelMappingDesignerView::GetCursorPositionTextVisibility) ] // Spacer + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SSpacer) .Size(FVector2D(1, 1)) ] // Toolbar + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 2.0f) [ SNew(SDMXPixelMappingDesignerToolbar, InToolkit) .OnZoomToFitClicked(this, &SDMXPixelMappingDesignerView::OnZoomToFitClicked) ] ] ] ] ] , InToolkit)
220 Вызывает ZoomToFit(true)
223 Вызывает InToolkit->GetOnSelectedComponentsChangedDelegate().AddSP(this, &SDMXPixelMappingDesignerView::OnSelectedComponentsChanged)
226 Вызывает UDMXPixelMappingBaseComponent::GetOnComponentAdded().AddSP(this, &SDMXPixelMappingDesignerView::OnComponentAdded)
227 Вызывает UDMXPixelMappingBaseComponent::GetOnComponentRemoved().AddSP(this, &SDMXPixelMappingDesignerView::OnComponentRemoved)
```

<a id="sym-871954"></a>

## SDMXPixelMappingDesignerView::GetGraphTickSpaceGeometry

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 230 · function

```
const FGeometry & SDMXPixelMappingDesignerView::GetGraphTickSpaceGeometry() const
```

Возвращает результат ZoomPan->GetTickSpaceGeometry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 230–233

```
232 Возвращает ZoomPan->GetTickSpaceGeometry()
```

<a id="sym-871955"></a>

## SDMXPixelMappingDesignerView::OnPaint

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 235 · function

```
int32 SDMXPixelMappingDesignerView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 235–300

```
237 Записывает в LayerId значение SDMXPixelMappingSurface::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
240 Объявляет — const UDMXPixelMapping* PixelMapping = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetDMXPixelMapping() : nullptr;
241 Если (!PixelMapping || !PixelMapping->bGridSnappingEnabled || PixelMapping->SnapGridColor.A == 0.f || !CachedRendererComponent.IsValid())
246   Возвращает LayerId
249 Если (!ensureMsgf(PixelMapping->SnapGridColumns > 0 && PixelMapping->SnapGridRows, TEXT("Invalid snap grid. Cannot draw grid.")))
251   Возвращает LayerId
255 Объявляет — const FVector2D RelativeOrigin = AllottedGeometry.AbsoluteToLocal(GridOrigin);
256 Объявляет — const FVector2D TextureSizeZoomed = CachedRendererComponent->GetSize() * GetZoomAmount();
257 Объявляет — const float LineSpacingX = TextureSizeZoomed.X / PixelMapping->SnapGridColumns;
258 Объявляет — const float LineSpacingY = TextureSizeZoomed.Y / PixelMapping->SnapGridRows;
261 Объявляет — const int32 GridLayer = LayerId + 4;
264 Объявляет — TArray<FVector2D> LinePoints;
265 Вызывает LinePoints.SetNumUninitialized(2)
266 Цикл — for (int32 RowIndex = 0; RowIndex <= PixelMapping->SnapGridRows; RowIndex++)
268   Записывает в LinePoints[0] значение RelativeOrigin + FVector2D(0.f, LineSpacingY * RowIndex)
269   Записывает в LinePoints[1] значение RelativeOrigin + FVector2D(TextureSizeZoomed.X, LineSpacingY * RowIndex)
271   Объявляет — constexpr bool bAntialias = false;
272   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, GridLayer, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, PixelMapping->SnapGridColor, bAntialias)
283 Цикл — for (int32 ColumnIndex = 0; ColumnIndex <= PixelMapping->SnapGridColumns; ColumnIndex++)
285   Записывает в LinePoints[0] значение RelativeOrigin + FVector2D(LineSpacingX * ColumnIndex, 0.f)
286   Записывает в LinePoints[1] значение RelativeOrigin + FVector2D(LineSpacingX * ColumnIndex, TextureSizeZoomed.Y)
288   Объявляет — constexpr bool bAntialias = false;
289   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, GridLayer, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, PixelMapping->SnapGridColor, bAntialias)
299 Возвращает GridLayer
```

<a id="sym-871956"></a>

## SDMXPixelMappingDesignerView::Tick

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 302 · function

```
void SDMXPixelMappingDesignerView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 302–370

```
304 Вызывает SDMXPixelMappingSurface::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
306 Объявляет — const TSharedPtr<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin();
307 Если (!Toolkit.IsValid())
309   Завершает вызов без значения
313 Объявляет — UDMXPixelMappingRendererComponent* RendererComponent = Toolkit->GetActiveRendererComponent();
314 Если (RendererComponent != CachedRendererComponent)
316   Записывает в CachedRendererComponent значение RendererComponent
317   Вызывает RebuildDesigner()
321 Вызывает CachedWidgetGeometry.Reset()
322 Объявляет — FArrangedWidget WindowWidgetGeometry(PreviewHitTestRoot.ToSharedRef(), GetDesignerGeometry());
323 Вызывает PopulateWidgetGeometryCache(WindowWidgetGeometry)
326 Объявляет — FGeometry RootGeometry = CachedWidgetGeometry.FindChecked(SourceTextureViewport.ToSharedRef()).Geometry;
327 Записывает в GridOrigin значение MakeGeometryWindowLocal(RootGeometry).LocalToAbsolute(FVector2D::ZeroVector)
330 Вызывает TopRuler->SetRuling(GridOrigin, 1.0f / GetZoomAmount())
331 Вызывает SideRuler->SetRuling(GridOrigin, 1.0f / GetZoomAmount())
333 Если (IsHovered())
336   Объявляет — FVector2D CursorPos = FSlateApplication::Get().GetCursorPos();
337   Записывает в CursorPos значение MakeGeometryWindowLocal(RootGeometry).LocalToAbsolute(RootGeometry.AbsoluteToLocal(CursorPos))
339   Вызывает TopRuler->SetCursor(CursorPos)
340   Вызывает SideRuler->SetCursor(CursorPos)
342 Иначе
344   Вызывает TopRuler->SetCursor(TOptional<FVector2D>())
345   Вызывает SideRuler->SetCursor(TOptional<FVector2D>())
349 Если (PendingDragDropOp.IsValid())
351   Объявляет — FVector2D GraphSpaceCursorPosition;
352   Если (GetGraphSpaceCursorPosition(GraphSpaceCursorPosition))
355     Если (TSharedPtr<FDMXPixelMappingGroupChildDragDropHelper> GroupChildDragDropHelper = PendingDragDropOp->GetGroupChildDragDropHelper())
358       Объявляет — const bool bAlignComponents = PendingDragDropOp->WasCreatedAsTemplate();
360       Вызывает GroupChildDragDropHelper->LayoutComponents(GraphSpaceCursorPosition, bAlignComponents)
362     Иначе
364       Вызывает PendingDragDropOp->LayoutOutputComponents(GraphSpaceCursorPosition)
368   Вызывает PendingDragDropOp.Reset()
```

<a id="sym-871957"></a>

## SDMXPixelMappingDesignerView::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 372 · function

```
FReply SDMXPixelMappingDesignerView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 372–433

```
374 Вызывает SDMXPixelMappingSurface::OnMouseButtonDown(MyGeometry, MouseEvent)
376 Объявляет — UDMXPixelMappingOutputComponent* ClickedComponent = GetComponentUnderCursor();
377 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && ClickedComponent)
379   Записывает в PendingSelectedComponent значение ClickedComponent
382   Объявляет — const bool bClickedSelectedComponent = [ClickedComponent, this]() { for (const FDMXPixelMappingComponentReference& SelectedComponentRef : GetSelectedComponents()) { if (ClickedComponent == SelectedComponentRef.GetComponent()) { return true; } else if (UDMXPixelMappingMatrixCellComponent* ClickedMatrixCellComponent = Cast<UDMXPixelMappingMatrixCellComponent>(ClickedComponent)) { if (ClickedMatrixCellComponent->GetParent() == SelectedComponentRef.GetComponent()) { return true; } } else if (UDMXPixelMappingFixtureGroupItemComponent* ClickedGroupItemComponent = Cast<UDMXPixelMappingFixtureGroupItemComponent>(ClickedComponent)) { if (ClickedGroupItemComponent->GetParent() == SelectedComponentRef.GetComponent() && ClickedGroupItemComponent->IsLockInDesigner()) { return true; } } } return false; }();
410   Объявляет — const bool bClearPreviousSelection = !MouseEvent.IsShiftDown() && !MouseEvent.IsControlDown() && !bClickedSelectedComponent;
411   Вызывает ResolvePendingSelectedComponents(bClearPreviousSelection)
413   Объявляет — FVector2D GraphSpaceCursorPosition;
414   Если (GetGraphSpaceCursorPosition(GraphSpaceCursorPosition))
416     Записывает в DragAnchor значение GraphSpaceCursorPosition
418     Возвращает FReply::Handled() .PreventThrottling() .SetUserFocus(AsShared(), EFocusCause::Mouse) .CaptureMouse(AsShared()) .DetectDrag(AsShared(), EKeys::LeftMouseButton)
428 Возвращает FReply::Handled() .PreventThrottling() .SetUserFocus(AsShared(), EFocusCause::Mouse) .CaptureMouse(AsShared())
```

<a id="sym-871958"></a>

## SDMXPixelMappingDesignerView::OnMouseButtonDown::__anon47452c2c0102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 383 · function

```
SDMXPixelMappingDesignerView::OnMouseButtonDown::__anon47452c2c0102()
```

Лямбда AST · строки 383–408

```
382 Захват лямбды — [ClickedComponent, this]
384 Перебор — for (const FDMXPixelMappingComponentReference& SelectedComponentRef : GetSelectedComponents())
386   Если (ClickedComponent == SelectedComponentRef.GetComponent())
388     Возвращает true
390   Иначе
390     Если (UDMXPixelMappingMatrixCellComponent* ClickedMatrixCellComponent = Cast<UDMXPixelMappingMatrixCellComponent>(ClickedComponent))
392       Если (ClickedMatrixCellComponent->GetParent() == SelectedComponentRef.GetComponent())
394         Возвращает true
397     Иначе
397       Если (UDMXPixelMappingFixtureGroupItemComponent* ClickedGroupItemComponent = Cast<UDMXPixelMappingFixtureGroupItemComponent>(ClickedComponent))
399         Если (ClickedGroupItemComponent->GetParent() == SelectedComponentRef.GetComponent() && ClickedGroupItemComponent->IsLockInDesigner())
402           Возвращает true
407 Возвращает false
```

<a id="sym-871959"></a>

## SDMXPixelMappingDesignerView::OnMouseButtonUp

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 435 · function

```
FReply SDMXPixelMappingDesignerView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 435–467

```
437 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
440   Записывает в PendingSelectedComponent значение GetComponentUnderCursor()
443   Если (!PendingSelectedComponent.IsValid())
445     Если (TSharedPtr<FDMXPixelMappingToolkit> ToolkitPtr = WeakToolkit.Pin())
447       Если (UDMXPixelMappingRendererComponent* RendererComponent = ToolkitPtr->GetActiveRendererComponent())
449         Записывает в PendingSelectedComponent значение RendererComponent
454   Объявляет — const bool bClearPreviousSelection = !MouseEvent.IsShiftDown() && !MouseEvent.IsControlDown();
455   Вызывает ResolvePendingSelectedComponents(bClearPreviousSelection)
457 Иначе
457   Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && !bIsPanning && !bIsZooming)
461     Вызывает OpenContextMenu()
464 Вызывает SDMXPixelMappingSurface::OnMouseButtonUp(MyGeometry, MouseEvent)
466 Возвращает FReply::Handled().ReleaseMouseCapture()
```

<a id="sym-871960"></a>

## SDMXPixelMappingDesignerView::OnKeyDown

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 469 · function

```
FReply SDMXPixelMappingDesignerView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 469–484

```
471 Если (InKeyEvent.GetKey() == EKeys::Delete)
473   Если (const TSharedPtr<FDMXPixelMappingToolkit> ToolkitPtr = WeakToolkit.Pin())
475     Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("DMXPixelMapping.RemoveComponents", "Remove {0}|plural(one=Component, other=Components)"), ToolkitPtr->GetSelectedComponents().Num()));
477     Вызывает ToolkitPtr->DeleteSelectedComponents()
479     Возвращает FReply::Handled()
483 Возвращает FReply::Unhandled()
```

<a id="sym-871961"></a>

## SDMXPixelMappingDesignerView::OnDragDetected

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 486 · function

```
FReply SDMXPixelMappingDesignerView::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 486–548

```
488 Вызывает SDMXPixelMappingSurface::OnDragDetected(MyGeometry, MouseEvent)
490 Объявляет — const TSet<FDMXPixelMappingComponentReference>& SelectedComponents = GetSelectedComponents();
491 Если (!WeakToolkit.IsValid() || SelectedComponents.IsEmpty())
493   Возвращает FReply::Handled()
495 Объявляет — const TSharedRef<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin().ToSharedRef();
497 Объявляет — TArray<UDMXPixelMappingOutputComponent*> DraggedComponentCandidates;
498 Перебор — for (const FDMXPixelMappingComponentReference& SelectedComponent : SelectedComponents)
500   Если (UDMXPixelMappingOutputComponent* OutputComponent = Cast<UDMXPixelMappingOutputComponent>(SelectedComponent.GetComponent()))
502     Вызывает DraggedComponentCandidates.Add(OutputComponent)
506 Объявляет — TArray<TWeakObjectPtr<UDMXPixelMappingBaseComponent>> DraggedComponents;
507 Перебор — for (UDMXPixelMappingOutputComponent* Candidate : DraggedComponentCandidates)
510   Объявляет — bool bIsChild = false;
511   Цикл — for (TWeakObjectPtr<UDMXPixelMappingBaseComponent> Parent = Candidate->GetParent(); Parent.IsValid(); Parent = Parent->GetParent())
513     Записывает в bIsChild значение DraggedComponentCandidates.ContainsByPredicate([Parent](const UDMXPixelMappingOutputComponent* BaseComponent) { return BaseComponent == Parent.Get(); })
518     Если (bIsChild)
520       Выходит из ближайшего цикла или switch — break;
524   Если (!bIsChild && !Candidate->IsLockInDesigner())
526     Вызывает DraggedComponents.Add(Candidate)
531 Если (DraggedComponents.Num() > 0)
534   Объявляет — UDMXPixelMappingOutputComponent* ClickedComponent = CastChecked<UDMXPixelMappingOutputComponent>(DraggedComponents[0]);
536   Объявляет — const FVector2D GraphSpaceDragOffset = DragAnchor - ClickedComponent->GetPositionRotated();
538   Объявляет — TSharedRef<FDMXPixelMappingDragDropOp> DragDropOp = FDMXPixelMappingDragDropOp::New(Toolkit, GraphSpaceDragOffset, DraggedComponents);
539   Вызывает DragDropOp->SetDecoratorVisibility(false)
542   Записывает в PendingSelectedComponent значение nullptr
544   Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
547 Возвращает FReply::Handled()
```

<a id="sym-871962"></a>

## SDMXPixelMappingDesignerView::OnDragDetected::__anon47452c2c0202

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 514 · function

```
SDMXPixelMappingDesignerView::OnDragDetected::__anon47452c2c0202(const UDMXPixelMappingOutputComponent* BaseComponent)
```

Лямбда AST · строки 514–516

```
513 Захват лямбды — [Parent]
515 Возвращает BaseComponent == Parent.Get()
```

<a id="sym-871963"></a>

## SDMXPixelMappingDesignerView::OnDragEnter

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 550 · function

```
void SDMXPixelMappingDesignerView::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 550–567

```
552 Объявляет — const TSharedPtr<FDMXPixelMappingDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FDMXPixelMappingDragDropOp>();
553 Если (DragDropOp.IsValid())
555   Объявляет — const FGeometry WidgetUnderCursorGeometry = SourceTextureViewport->GetTickSpaceGeometry();
556   Объявляет — const FVector2D ScreenSpacePosition = DragDropEvent.GetScreenSpacePosition();
557   Объявляет — const FVector2D LocalPosition = WidgetUnderCursorGeometry.AbsoluteToLocal(ScreenSpacePosition);
560   Если (DragDropOp->WasCreatedAsTemplate())
562     Вызывает HandleDragEnterFromDetailsOrPalette(DragDropOp)
566 Вызывает SDMXPixelMappingSurface::OnDragEnter(MyGeometry, DragDropEvent)
```

<a id="sym-871964"></a>

## SDMXPixelMappingDesignerView::OnDragLeave

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 569 · function

```
void SDMXPixelMappingDesignerView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 569–597

```
571 Вызывает SDMXPixelMappingSurface::OnDragLeave(DragDropEvent)
573 Объявляет — const TSharedPtr<FDMXPixelMappingDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FDMXPixelMappingDragDropOp>();
574 Если (DragDropOp.IsValid() && WeakToolkit.IsValid())
576   Объявляет — TSharedRef<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin().ToSharedRef();
579   Если (DragDropOp->WasCreatedAsTemplate())
581     Объявляет — TSet<FDMXPixelMappingComponentReference> Parents;
582     Перебор — for (const TWeakObjectPtr<UDMXPixelMappingBaseComponent>& Component : DragDropOp->GetDraggedComponents())
584       Если (Component.IsValid() && Component->GetParent())
586         Вызывает Parents.Add(Toolkit->GetReferenceFromComponent(Component->GetParent()))
587         Вызывает Component->GetParent()->RemoveChild(Component.Get())
592     Вызывает Toolkit->SelectComponents(Parents)
594     Вызывает RebuildDesigner()
```

<a id="sym-871965"></a>

## SDMXPixelMappingDesignerView::OnDragOver

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 599 · function

```
FReply SDMXPixelMappingDesignerView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 599–611

```
601 Вызывает SDMXPixelMappingSurface::OnDragOver(MyGeometry, DragDropEvent)
603 Объявляет — const TSharedPtr<FDMXPixelMappingDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FDMXPixelMappingDragDropOp>();
604 Если (DragDropOp.IsValid())
607   Записывает в PendingDragDropOp значение DragDropOp
610 Возвращает FReply::Handled()
```

<a id="sym-871966"></a>

## SDMXPixelMappingDesignerView::OnDrop

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 613 · function

```
FReply SDMXPixelMappingDesignerView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 613–618

```
615 Вызывает SDMXPixelMappingSurface::OnDrop(MyGeometry, DragDropEvent)
617 Возвращает FReply::Handled().EndDragDrop().SetUserFocus(AsShared())
```

<a id="sym-871967"></a>

## SDMXPixelMappingDesignerView::ComputeAreaBounds

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 620 · function

```
FSlateRect SDMXPixelMappingDesignerView::ComputeAreaBounds() const
```

AST · строки 620–634

```
622 Если (SourceTextureViewport.IsValid())
624   Объявляет — const FVector2D Size { FMath::Max(SourceTextureViewport->GetWidthGraphSpace().Get(), 1.0), FMath::Max(SourceTextureViewport->GetHeightGraphSpace().Get(), 1.0), };
630   Возвращает FSlateRect(0.f, 0.f, Size.X, Size.Y)
633 Возвращает FSlateRect()
```

<a id="sym-871968"></a>

## SDMXPixelMappingDesignerView::GetGraphRulePeriod

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 636 · function

```
int32 SDMXPixelMappingDesignerView::GetGraphRulePeriod() const
```

AST · строки 636–639

```
638 Возвращает 10
```

<a id="sym-871969"></a>

## SDMXPixelMappingDesignerView::GetGridScaleAmount

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 641 · function

```
float SDMXPixelMappingDesignerView::GetGridScaleAmount() const
```

AST · строки 641–644

```
643 Возвращает 1.f
```

<a id="sym-871970"></a>

## SDMXPixelMappingDesignerView::GetGridSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 646 · function

```
int32 SDMXPixelMappingDesignerView::GetGridSize() const
```

AST · строки 646–649

```
648 Возвращает 4
```

<a id="sym-871971"></a>

## SDMXPixelMappingDesignerView::PostUndo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 651 · function

```
void SDMXPixelMappingDesignerView::PostUndo(bool bSuccess)
```

AST · строки 651–662

```
653 Объявляет — const TSharedPtr<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin();
654 Если (!Toolkit.IsValid())
656   Завершает вызов без значения
659 Объявляет — UDMXPixelMappingRendererComponent* RendererComponent = Toolkit->GetActiveRendererComponent();
660 Записывает в CachedRendererComponent значение RendererComponent
661 Вызывает RebuildDesigner()
```

<a id="sym-871972"></a>

## SDMXPixelMappingDesignerView::PostRedo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 664 · function

```
void SDMXPixelMappingDesignerView::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 664–668

```
667 Вызывает PostUndo(bSuccess)
```

<a id="sym-871973"></a>

## SDMXPixelMappingDesignerView::RebuildDesigner

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 670 · function

```
void SDMXPixelMappingDesignerView::RebuildDesigner()
```

AST · строки 670–711

```
672 Объявляет — const TSharedPtr<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin();
673 Если (!Toolkit.IsValid())
675   Завершает вызов без значения
678 Если (DesignCanvas.IsValid())
680   Вызывает DesignCanvas->ClearChildren()
683 Вызывает DesignCanvasBorder->SetContent ( SAssignNew(DesignCanvas, SDMXPixelMappingDesignerCanvas) )
688 Вызывает OutputComponentWidgets.Reset()
689 Если (CachedRendererComponent.IsValid())
691   Объявляет — const TSharedRef<SConstraintCanvas> ComponentCanvas = SNew(SConstraintCanvas);
692   Операция — DesignCanvas->AddSlot() .Alignment(FVector2D::ZeroVector) [ ComponentCanvas ]
698   Вызывает CachedRendererComponent->ForEachChild([this, &Toolkit, &ComponentCanvas](UDMXPixelMappingBaseComponent* Component) { using namespace UE::DMX; if (UDMXPixelMappingOutputComponent* OutputComponent = Cast<UDMXPixelMappingOutputComponent>(Component)) { const TSharedRef<SDMXPixelMappingOutputComponent> ComponentWidget = SNew(SDMXPixelMappingOutputComponent, Toolkit.ToSharedRef(), OutputComponent); ComponentWidget->AddToCanvas(ComponentCanvas); OutputComponentWidgets.Add(ComponentWidget); } }, true)
```

<a id="sym-871974"></a>

## SDMXPixelMappingDesignerView::RebuildDesigner::__anon47452c2c0302

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 699 · function

```
SDMXPixelMappingDesignerView::RebuildDesigner::__anon47452c2c0302(UDMXPixelMappingBaseComponent* Component)
```

Лямбда AST · строки 699–709

```
698 Захват лямбды — [this, &Toolkit, &ComponentCanvas]
700 Объявляет — using namespace UE::DMX;
702 Если (UDMXPixelMappingOutputComponent* OutputComponent = Cast<UDMXPixelMappingOutputComponent>(Component))
704   Объявляет — const TSharedRef<SDMXPixelMappingOutputComponent> ComponentWidget = SNew(SDMXPixelMappingOutputComponent, Toolkit.ToSharedRef(), OutputComponent);
705   Вызывает ComponentWidget->AddToCanvas(ComponentCanvas)
707   Вызывает OutputComponentWidgets.Add(ComponentWidget)
```

<a id="sym-871975"></a>

## SDMXPixelMappingDesignerView::CreateExtensionWidgetsForSelection

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 713 · function

```
void SDMXPixelMappingDesignerView::CreateExtensionWidgetsForSelection()
```

AST · строки 713–749

```
716 Вызывает ClearExtensionWidgets()
719 Объявляет — const TSet<FDMXPixelMappingComponentReference>& SelectedComponents = GetSelectedComponents();
720 Если (SelectedComponents.Num() != 1)
722   Завершает вызов без значения
725 Объявляет — UDMXPixelMappingOutputComponent* OutputComponent = Cast<UDMXPixelMappingOutputComponent>(SelectedComponents.Array()[0].GetComponent());
726 Если (OutputComponent && OutputComponent->GetClass() != UDMXPixelMappingRendererComponent::StaticClass() && OutputComponent->IsVisible() && !OutputComponent->IsLockInDesigner())
732   Объявляет — constexpr float Offset = 0.1f;
733   Объявляет — const TSharedPtr<SDMXPixelMappingDesignerView> Self = SharedThis(this);
734   Вызывает TransformHandles.Add(SNew(SDMXPixelMappingTransformHandle, Self, EDMXPixelMappingTransformDirection::CenterRight, FVector2D(Offset, 0.f)))
735   Вызывает TransformHandles.Add(SNew(SDMXPixelMappingTransformHandle, Self, EDMXPixelMappingTransformDirection::BottomCenter, FVector2D(0.f, Offset)))
736   Вызывает TransformHandles.Add(SNew(SDMXPixelMappingTransformHandle, Self, EDMXPixelMappingTransformDirection::BottomRight, FVector2D(Offset, Offset)))
739   Перебор — for (TSharedPtr<SDMXPixelMappingTransformHandle>& Handle : TransformHandles)
741     Операция — ExtensionWidgetCanvas->AddSlot() .Position(TAttribute<FVector2D>::Create(TAttribute<FVector2D>::FGetter::CreateSP(this, &SDMXPixelMappingDesignerView::GetExtensionPosition, Handle))) .Size(TAttribute<FVector2D>::Create(TAttribute<FVector2D>::FGetter::CreateSP(this, &SDMXPixelMappingDesignerView::GetExtensionSize, Handle))) [ Handle.ToSharedRef() ]
```

<a id="sym-871976"></a>

## SDMXPixelMappingDesignerView::ClearExtensionWidgets

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 751 · function

```
void SDMXPixelMappingDesignerView::ClearExtensionWidgets()
```

Передаёт управление ExtensionWidgetCanvas->ClearChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 751–754

```
753 Вызывает ExtensionWidgetCanvas->ClearChildren()
```

<a id="sym-871977"></a>

## SDMXPixelMappingDesignerView::OpenContextMenu

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 756 · function

```
void SDMXPixelMappingDesignerView::OpenContextMenu()
```

AST · строки 756–816

```
758 Объявляет — const TSharedPtr<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin();
759 Если (!Toolkit.IsValid())
761   Завершает вызов без значения
764 Объявляет — constexpr bool bShouldCloseMenuAfterSelection = true;
765 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseMenuAfterSelection, Toolkit->GetToolkitCommands());
767 Вызывает MenuBuilder.BeginSection("EditorSettings", LOCTEXT("EditorSettingsSection", "Editor Settings"))
769 Вызывает MenuBuilder.AddMenuEntry(FDMXPixelMappingEditorCommands::Get().ToggleAlwaysSelectGroup)
770 Вызывает MenuBuilder.AddMenuEntry(FDMXPixelMappingEditorCommands::Get().ToggleScaleChildrenWithParent)
772 Вызывает MenuBuilder.EndSection()
774 Вызывает MenuBuilder.BeginSection("TransformModes", LOCTEXT("TransformModesSection", "Transform Modes"))
776 Вызывает MenuBuilder.AddMenuEntry(FDMXPixelMappingEditorCommands::Get().EnableResizeMode)
777 Вызывает MenuBuilder.AddMenuEntry(FDMXPixelMappingEditorCommands::Get().EnableRotateMode)
779 Вызывает MenuBuilder.EndSection()
781 Вызывает MenuBuilder.BeginSection("DisplaySettings", LOCTEXT("SettingsSection", "Display Settings"))
783 Вызывает MenuBuilder.AddMenuEntry(FDMXPixelMappingEditorCommands::Get().ToggleShowComponentNames)
784 Вызывает MenuBuilder.AddMenuEntry(FDMXPixelMappingEditorCommands::Get().ToggleShowPatchInfo)
785 Вызывает MenuBuilder.AddMenuEntry(FDMXPixelMappingEditorCommands::Get().ToggleShowMatrixCells)
786 Вызывает MenuBuilder.AddMenuEntry(FDMXPixelMappingEditorCommands::Get().ToggleShowCellIDs)
787 Вызывает MenuBuilder.AddMenuEntry(FDMXPixelMappingEditorCommands::Get().ToggleShowPivot)
789 Вызывает MenuBuilder.EndSection()
791 Если (Toolkit->CanPerformCommandsOnGroup())
793   Вызывает MenuBuilder.BeginSection("FixtureGroupActions", LOCTEXT("FixtureGroupActionsSection", "Fixture Group Actions"))
795   Вызывает MenuBuilder.AddMenuEntry(FDMXPixelMappingEditorCommands::Get().FlipGroupHorizontally)
796   Вызывает MenuBuilder.AddMenuEntry(FDMXPixelMappingEditorCommands::Get().FlipGroupVertically)
797   Вызывает MenuBuilder.AddMenuEntry(FDMXPixelMappingEditorCommands::Get().SizeGroupToTexture)
799   Вызывает MenuBuilder.EndSection()
802 Объявляет — const TSharedRef<SWidget> MenuContent = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ MenuBuilder.MakeWidget() ];
809 Вызывает FSlateApplication::Get().PushMenu( AsShared(), FWidgetPath(), MenuContent, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
```

<a id="sym-871978"></a>

## SDMXPixelMappingDesignerView::GetExtensionCanvasVisibility

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 818 · function

```
EVisibility SDMXPixelMappingDesignerView::GetExtensionCanvasVisibility() const
```

AST · строки 818–832

```
820 Перебор — for (const FDMXPixelMappingComponentReference& Component : GetSelectedComponents())
822   Объявляет — UDMXPixelMappingOutputComponent* OutputComponent = Cast<UDMXPixelMappingOutputComponent>(Component.GetComponent());
824   Если (!OutputComponent || !OutputComponent->IsVisible() || OutputComponent->IsLockInDesigner())
828     Возвращает EVisibility::Hidden
831 Возвращает EVisibility::SelfHitTestInvisible
```

<a id="sym-871979"></a>

## SDMXPixelMappingDesignerView::GetExtensionPosition

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 834 · function

```
FVector2D SDMXPixelMappingDesignerView::GetExtensionPosition(TSharedPtr<SDMXPixelMappingTransformHandle> Handle)
```

AST · строки 834–880

```
836 Объявляет — const FDMXPixelMappingComponentReference& SelectedComponent = GetSelectedComponent();
838 Если (UDMXPixelMappingOutputComponent* OutputComponent = Cast<UDMXPixelMappingOutputComponent>(SelectedComponent.GetComponent()))
840   Объявляет — FGeometry SelectedComponentGeometry;
842   Если (GetComponentGeometry(OutputComponent, SelectedComponentGeometry))
844     Объявляет — const FVector2D LocalPosition = [Handle, &SelectedComponentGeometry]() -> FVector2D { // Get the initial offset based on the location around the selected object. switch (Handle->GetTransformDirection()) { case EDMXPixelMappingTransformDirection::CenterRight: return FVector2D(SelectedComponentGeometry.GetLocalSize().X, SelectedComponentGeometry.GetLocalSize().Y * 0.5f); case EDMXPixelMappingTransformDirection::BottomCenter: return FVector2D(SelectedComponentGeometry.GetLocalSize().X * 0.5f, SelectedComponentGeometry.GetLocalSize().Y); case EDMXPixelMappingTransformDirection::BottomRight: return SelectedComponentGeometry.GetLocalSize(); default: checkNoEntry(); // Unhandled enum value } return FVector2D::ZeroVector; }();
862     Объявляет — const FVector2D SelectedWidgetScale = FVector2D(SelectedComponentGeometry.GetAccumulatedRenderTransform().GetMatrix().GetScale().GetVector());
864     Объявляет — const FVector2D ApplicationScaledOffset = Handle->GetOffset() * GetDesignerGeometry().Scale;
866     Объявляет — const FVector2D LocalOffsetFull = ApplicationScaledOffset / SelectedWidgetScale;
867     Объявляет — const FVector2D PositionFullOffset = GetDesignerGeometry().AbsoluteToLocal(SelectedComponentGeometry.LocalToAbsolute(LocalPosition + LocalOffsetFull));
868     Объявляет — const FVector2D LocalOffsetHalf = (ApplicationScaledOffset / 2.0f) / SelectedWidgetScale;
869     Объявляет — const FVector2D PositionHalfOffset = GetDesignerGeometry().AbsoluteToLocal(SelectedComponentGeometry.LocalToAbsolute(LocalPosition + LocalOffsetHalf));
871     Объявляет — const FVector2D PivotCorrection = PositionHalfOffset - (PositionFullOffset + FVector2D(5.0f, 5.0f));
873     Объявляет — const FVector2D FinalPosition = PositionFullOffset + PivotCorrection;
875     Возвращает FVector2D(FinalPosition)
879 Возвращает FVector2D(0.f, 0.f)
```

<a id="sym-871980"></a>

## SDMXPixelMappingDesignerView::GetExtensionPosition::__anon47452c2c0402

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 845 · function

```
FVector2D SDMXPixelMappingDesignerView::GetExtensionPosition::__anon47452c2c0402()
```

Лямбда AST · строки 845–859

```
844 Захват лямбды — [Handle, &SelectedComponentGeometry]
847 Выбор ветви — switch (Handle->GetTransformDirection())
849   Ветка EDMXPixelMappingTransformDirection::CenterRight
850     Возвращает FVector2D(SelectedComponentGeometry.GetLocalSize().X, SelectedComponentGeometry.GetLocalSize().Y * 0.5f)
851   Ветка EDMXPixelMappingTransformDirection::BottomCenter
852     Возвращает FVector2D(SelectedComponentGeometry.GetLocalSize().X * 0.5f, SelectedComponentGeometry.GetLocalSize().Y)
853   Ветка EDMXPixelMappingTransformDirection::BottomRight
854     Возвращает SelectedComponentGeometry.GetLocalSize()
855   Ветка default
856     Вызывает checkNoEntry()
858 Возвращает FVector2D::ZeroVector
```

<a id="sym-871981"></a>

## SDMXPixelMappingDesignerView::GetExtensionSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 882 · function

```
FVector2D SDMXPixelMappingDesignerView::GetExtensionSize(TSharedPtr<SDMXPixelMappingTransformHandle> Handle)
```

Возвращает результат Handle->GetDesiredSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 882–885

```
884 Возвращает Handle->GetDesiredSize()
```

<a id="sym-871982"></a>

## SDMXPixelMappingDesignerView::GetHoveredComponentNameText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 887 · function

```
FText SDMXPixelMappingDesignerView::GetHoveredComponentNameText() const
```

AST · строки 887–895

```
889 Если (UDMXPixelMappingOutputComponent* ComponentUnderCursor = GetComponentUnderCursor())
891   Возвращает FText::FromString(ComponentUnderCursor->GetUserName())
894 Возвращает FText()
```

<a id="sym-871983"></a>

## SDMXPixelMappingDesignerView::GetHoveredComponentParentNameText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 897 · function

```
FText SDMXPixelMappingDesignerView::GetHoveredComponentParentNameText() const
```

AST · строки 897–908

```
899 Если (UDMXPixelMappingOutputComponent* ComponentUnderCursor = GetComponentUnderCursor())
901   Если (UDMXPixelMappingBaseComponent* ParentOfComponentUnderCursor = ComponentUnderCursor->GetParent())
903     Возвращает FText::FromString(ParentOfComponentUnderCursor->GetUserName())
907 Возвращает FText()
```

<a id="sym-871984"></a>

## SDMXPixelMappingDesignerView::GetRulerVisibility

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 910 · function

```
EVisibility SDMXPixelMappingDesignerView::GetRulerVisibility() const
```

AST · строки 910–913

```
912 Возвращает EVisibility::Visible
```

<a id="sym-871985"></a>

## SDMXPixelMappingDesignerView::GetCursorPositionText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 915 · function

```
FText SDMXPixelMappingDesignerView::GetCursorPositionText() const
```

AST · строки 915–923

```
917 Объявляет — FVector2D CursorPosition;
918 Если (GetGraphSpaceCursorPosition(CursorPosition))
920   Возвращает FText::Format(LOCTEXT("CursorPositionFormat", "{0} x {1}"), FText::AsNumber(FMath::RoundToInt(CursorPosition.X)), FText::AsNumber(FMath::RoundToInt(CursorPosition.Y)))
922 Возвращает FText()
```

<a id="sym-871986"></a>

## SDMXPixelMappingDesignerView::GetCursorPositionTextVisibility

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 925 · function

```
EVisibility SDMXPixelMappingDesignerView::GetCursorPositionTextVisibility() const
```

AST · строки 925–928

```
927 Возвращает IsHovered() ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-871987"></a>

## SDMXPixelMappingDesignerView::GetZoomPanVisibility

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 930 · function

```
EVisibility SDMXPixelMappingDesignerView::GetZoomPanVisibility() const
```

AST · строки 930–941

```
932 Если (UDMXPixelMappingRendererComponent* RendererComponent = CachedRendererComponent.Get())
934   Если (RendererComponent->GetRenderedInputTexture())
936     Возвращает EVisibility::Visible
940 Возвращает EVisibility::Collapsed
```

<a id="sym-871988"></a>

## SDMXPixelMappingDesignerView::OnZoomToFitClicked

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 943 · function

```
FReply SDMXPixelMappingDesignerView::OnZoomToFitClicked()
```

AST · строки 943–947

```
945 Вызывает ZoomToFit(/*bInstantZoom*/ false)
946 Возвращает FReply::Handled()
```

<a id="sym-871989"></a>

## SDMXPixelMappingDesignerView::OnComponentAdded

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 949 · function

```
void SDMXPixelMappingDesignerView::OnComponentAdded(UDMXPixelMapping * PixelMapping,UDMXPixelMappingBaseComponent * Component)
```

Выполняет присваивание CachedRendererComponent из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 949–952

```
951 Записывает в CachedRendererComponent значение nullptr
```

<a id="sym-871990"></a>

## SDMXPixelMappingDesignerView::OnComponentRemoved

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 954 · function

```
void SDMXPixelMappingDesignerView::OnComponentRemoved(UDMXPixelMapping * PixelMapping,UDMXPixelMappingBaseComponent * Component)
```

Выполняет присваивание CachedRendererComponent из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 954–957

```
956 Записывает в CachedRendererComponent значение nullptr
```

<a id="sym-871991"></a>

## SDMXPixelMappingDesignerView::OnSelectedComponentsChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 959 · function

```
void SDMXPixelMappingDesignerView::OnSelectedComponentsChanged()
```

Передаёт управление CreateExtensionWidgetsForSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 959–962

```
961 Вызывает CreateExtensionWidgetsForSelection()
```

<a id="sym-871992"></a>

## SDMXPixelMappingDesignerView::ResolvePendingSelectedComponents

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 964 · function

```
void SDMXPixelMappingDesignerView::ResolvePendingSelectedComponents(bool bClearPreviousSelection)
```

AST · строки 964–999

```
966 Объявляет — const TSharedPtr<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin();
967 Объявляет — const bool bHasPendingSelectedComponent = PendingSelectedComponent.IsValid();
968 Если (Toolkit.IsValid() && bHasPendingSelectedComponent)
971   Объявляет — UDMXPixelMappingMatrixCellComponent* MatrixCellComponent = Cast<UDMXPixelMappingMatrixCellComponent>(PendingSelectedComponent);
972   Если (MatrixCellComponent && MatrixCellComponent->IsLockInDesigner())
974     Записывает в PendingSelectedComponent значение MatrixCellComponent->GetParent()
978   Объявляет — const FDMXPixelMappingDesignerSettings& DesignerSettings = GetDefault<UDMXPixelMappingEditorSettings>()->DesignerSettings;
979   Если (DesignerSettings.bAlwaysSelectGroup)
981     Если (UDMXPixelMappingOutputDMXComponent* OutputDMXComponent = Cast<UDMXPixelMappingOutputDMXComponent>(PendingSelectedComponent))
983       Записывает в PendingSelectedComponent значение OutputDMXComponent->GetParent()
988   Объявляет — TSet<FDMXPixelMappingComponentReference> SelectedComponents;
989   Вызывает SelectedComponents.Add(Toolkit->GetReferenceFromComponent(PendingSelectedComponent.Get()))
991   Если (!bClearPreviousSelection)
993     Вызывает SelectedComponents.Append(Toolkit->GetSelectedComponents())
995   Вызывает Toolkit->SelectComponents(SelectedComponents)
997   Записывает в PendingSelectedComponent значение nullptr
```

<a id="sym-871993"></a>

## SDMXPixelMappingDesignerView::PopulateWidgetGeometryCache

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 1001 · function

```
void SDMXPixelMappingDesignerView::PopulateWidgetGeometryCache(FArrangedWidget & Root)
```

AST · строки 1001–1007

```
1003 Объявляет — const FSlateRect Rect = PreviewHitTestRoot->GetTickSpaceGeometry().GetLayoutBoundingRect();
1004 Объявляет — const FSlateRect PaintRect = PreviewHitTestRoot->GetPaintSpaceGeometry().GetLayoutBoundingRect();
1006 Вызывает PopulateWidgetGeometryCache_Loop(Root)
```

<a id="sym-871994"></a>

## SDMXPixelMappingDesignerView::PopulateWidgetGeometryCache_Loop

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 1009 · function

```
void SDMXPixelMappingDesignerView::PopulateWidgetGeometryCache_Loop(FArrangedWidget & CurrentWidget)
```

AST · строки 1009–1021

```
1011 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::All);
1012 Вызывает CurrentWidget.Widget->ArrangeChildren(CurrentWidget.Geometry, ArrangedChildren)
1014 Вызывает CachedWidgetGeometry.Add(CurrentWidget.Widget, CurrentWidget)
1016 Цикл — for (int32 ChildIndex = 0; ChildIndex < ArrangedChildren.Num(); ++ChildIndex)
1018   Объявляет — FArrangedWidget& SomeChild = ArrangedChildren[ChildIndex];
1019   Вызывает PopulateWidgetGeometryCache_Loop(SomeChild)
```

<a id="sym-871995"></a>

## SDMXPixelMappingDesignerView::GetComponentUnderCursor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 1023 · function

```
UDMXPixelMappingOutputComponent * SDMXPixelMappingDesignerView::GetComponentUnderCursor() const
```

AST · строки 1023–1050

```
1025 Объявляет — UDMXPixelMappingOutputComponent* ComponentUnderCursor = nullptr;
1026 Если (UDMXPixelMappingRendererComponent* RendererComponent = CachedRendererComponent.Get())
1028   Объявляет — FVector2D GraphSpaceCursorPosition;
1029   Если (GetGraphSpaceCursorPosition(GraphSpaceCursorPosition))
1031     Вызывает RendererComponent->ForEachChild([&ComponentUnderCursor, &GraphSpaceCursorPosition](UDMXPixelMappingBaseComponent* InComponent) { if (UDMXPixelMappingOutputComponent* OutputComponent = Cast<UDMXPixelMappingOutputComponent>(InComponent)) { if (!ComponentUnderCursor || ComponentUnderCursor->GetZOrder() <= OutputComponent->GetZOrder()) { if (OutputComponent->IsVisible() && OutputComponent->IsOverPosition(GraphSpaceCursorPosition)) { ComponentUnderCursor = OutputComponent; } } } }, true)
1049 Возвращает ComponentUnderCursor
```

<a id="sym-871996"></a>

## SDMXPixelMappingDesignerView::GetComponentUnderCursor::__anon47452c2c0502

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 1032 · function

```
SDMXPixelMappingDesignerView::GetComponentUnderCursor::__anon47452c2c0502(UDMXPixelMappingBaseComponent* InComponent)
```

Лямбда AST · строки 1032–1045

```
1031 Захват лямбды — [&ComponentUnderCursor, &GraphSpaceCursorPosition]
1033 Если (UDMXPixelMappingOutputComponent* OutputComponent = Cast<UDMXPixelMappingOutputComponent>(InComponent))
1035   Если (!ComponentUnderCursor || ComponentUnderCursor->GetZOrder() <= OutputComponent->GetZOrder())
1038     Если (OutputComponent->IsVisible() && OutputComponent->IsOverPosition(GraphSpaceCursorPosition))
1041       Записывает в ComponentUnderCursor значение OutputComponent
```

<a id="sym-871997"></a>

## SDMXPixelMappingDesignerView::GetSelectedComponents

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 1052 · function

```
TSet<FDMXPixelMappingComponentReference> SDMXPixelMappingDesignerView::GetSelectedComponents() const
```

AST · строки 1052–1060

```
1054 Если (TSharedPtr<FDMXPixelMappingToolkit> ToolkitPtr = WeakToolkit.Pin())
1056   Возвращает ToolkitPtr->GetSelectedComponents()
1059 Возвращает TSet<FDMXPixelMappingComponentReference>()
```

<a id="sym-871998"></a>

## SDMXPixelMappingDesignerView::GetSelectedComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 1062 · function

```
FDMXPixelMappingComponentReference SDMXPixelMappingDesignerView::GetSelectedComponent() const
```

AST · строки 1062–1073

```
1064 Объявляет — const TSet<FDMXPixelMappingComponentReference>& SelectedComponents = GetSelectedComponents();
1067 Если (SelectedComponents.Num() == 1)
1069   Возвращает *(SelectedComponents.FindArbitraryElement())
1072 Возвращает FDMXPixelMappingComponentReference()
```

<a id="sym-871999"></a>

## SDMXPixelMappingDesignerView::GetComponentGeometry

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 1075 · function

```
bool SDMXPixelMappingDesignerView::GetComponentGeometry(FDMXPixelMappingComponentReference InComponentReference,FGeometry & OutGeometry)
```

AST · строки 1075–1083

```
1077 Если (UDMXPixelMappingBaseComponent* ComponentPreview = InComponentReference.GetComponent())
1079   Возвращает GetComponentGeometry(ComponentPreview, OutGeometry)
1082 Возвращает false
```

<a id="sym-872000"></a>

## SDMXPixelMappingDesignerView::GetComponentGeometry

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 1085 · function

```
bool SDMXPixelMappingDesignerView::GetComponentGeometry(UDMXPixelMappingBaseComponent * InBaseComponent,FGeometry & OutGeometry)
```

AST · строки 1085–1107

```
1087 Если (UDMXPixelMappingOutputComponent* OutputComponent = Cast<UDMXPixelMappingOutputComponent>(InBaseComponent))
1089   Объявляет — using namespace UE::DMX;
1090   Объявляет — const TSharedRef<IDMXPixelMappingOutputComponentWidgetInterface>* ComponentViewPtr = Algo::FindByPredicate(OutputComponentWidgets, [InBaseComponent](const TSharedRef<IDMXPixelMappingOutputComponentWidgetInterface>& ComponentWidget) { return ComponentWidget->Equals(InBaseComponent); });
1095   Если (ComponentViewPtr)
1097     Объявляет — const FArrangedWidget* ArrangedWidget = CachedWidgetGeometry.Find((*ComponentViewPtr)->AsWidget());
1098     Если (ArrangedWidget)
1100       Записывает в OutGeometry значение ArrangedWidget->Geometry
1101       Возвращает true
1106 Возвращает false
```

