# Записи 576001–577000

[По модулям](README.md) · [Предыдущий том](symbols-0576.md) · [Следующий том](symbols-0578.md)

<a id="sym-576001"></a>

## PCGClusterElement::FClusteringData::FExpectationMaximizationData::FProbabilityArray::operator []

Plugins/PCG/Source/PCG/Public/Elements/PCGClusterElement.h, строка 136 · function

```
TArrayView<double> PCGClusterElement::FClusteringData::FExpectationMaximizationData::FProbabilityArray::operator [](const int32 Index)
```

AST · строки 136–140

```
138 Вызывает check(Array.IsValidIndex(Index * NumCentroids))
139 Возвращает TArrayView<double>(&Array[Index * NumCentroids], NumCentroids)
```

<a id="sym-576002"></a>

## FPCGClusterElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGClusterElement.h, строка 176 · prototype

```
bool FPCGClusterElement::PrepareDataInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566496)

<a id="sym-576003"></a>

## FPCGClusterElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGClusterElement.h, строка 177 · prototype

```
bool FPCGClusterElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566501)

<a id="sym-576004"></a>

## FPCGClusterElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGClusterElement.h, строка 178 · function

```
bool FPCGClusterElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 178–178

```
178 Возвращает true
```

<a id="sym-576005"></a>

## UPCGCollapseSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapseElement.h, строка 18 · prototype

```
void UPCGCollapseSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0567.md#sym-566503)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-576006"></a>

## UPCGCollapseSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapseElement.h, строка 23 · function

```
FName UPCGCollapseSettings::GetDefaultNodeName() const
```

AST · строки 23–23

```
23 Возвращает FName(TEXT("ToPoint"))
```

<a id="sym-576007"></a>

## UPCGCollapseSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapseElement.h, строка 24 · function

```
FText UPCGCollapseSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGCollapseElement", "NodeTitle", "To Point". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает NSLOCTEXT("PCGCollapseElement", "NodeTitle", "To Point")
```

<a id="sym-576008"></a>

## UPCGCollapseSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapseElement.h, строка 25 · function

```
EPCGSettingsType UPCGCollapseSettings::GetType() const
```

AST · строки 25–25

```
25 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-576009"></a>

## UPCGCollapseSettings::ShouldDrawNodeCompact

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapseElement.h, строка 26 · function

```
bool UPCGCollapseSettings::ShouldDrawNodeCompact() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-576010"></a>

## UPCGCollapseSettings::GetCompactNodeIcon

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapseElement.h, строка 27 · prototype

```
bool UPCGCollapseSettings::GetCompactNodeIcon(FName & OutCompactNodeIcon) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566504)

<a id="sym-576011"></a>

## UPCGCollapseSettings::CanUserEditTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapseElement.h, строка 28 · function

```
bool UPCGCollapseSettings::CanUserEditTitle() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-576012"></a>

## UPCGCollapseSettings::HasExecutionDependencyPin

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapseElement.h, строка 30 · function

```
bool UPCGCollapseSettings::HasExecutionDependencyPin() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-576013"></a>

## UPCGCollapseSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapseElement.h, строка 33 · prototype

```
TArray<FPCGPinProperties> UPCGCollapseSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566505)

<a id="sym-576014"></a>

## UPCGCollapseSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapseElement.h, строка 34 · function

```
TArray<FPCGPinProperties> UPCGCollapseSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-576015"></a>

## UPCGCollapseSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapseElement.h, строка 35 · prototype

```
FPCGElementPtr UPCGCollapseSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566506)

<a id="sym-576016"></a>

## UPCGConvertToPointDataSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapseElement.h, строка 54 · function

```
FName UPCGConvertToPointDataSettings::GetDefaultNodeName() const
```

AST · строки 54–54

```
54 Возвращает FName(TEXT("AttributeSetToPoint"))
```

<a id="sym-576017"></a>

## UPCGConvertToPointDataSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapseElement.h, строка 55 · function

```
FText UPCGConvertToPointDataSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGConvertToPointElement", "NodeTitle", "Attribute Set To Point". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает NSLOCTEXT("PCGConvertToPointElement", "NodeTitle", "Attribute Set To Point")
```

<a id="sym-576018"></a>

## UPCGConvertToPointDataSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapseElement.h, строка 59 · prototype

```
TArray<FPCGPinProperties> UPCGConvertToPointDataSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566507)

<a id="sym-576019"></a>

## FPCGCollapseElement::ShouldComputeFullOutputDataCrc

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapseElement.h, строка 86 · prototype

```
bool FPCGCollapseElement::ShouldComputeFullOutputDataCrc(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566508)

Комментарий исходника

```
Might be sampling spline/landscape or other external data, worth computing a full CRC in case we can halt change propagation/re-executions
```

<a id="sym-576020"></a>

## FPCGCollapseElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapseElement.h, строка 89 · prototype

```
bool FPCGCollapseElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566509)

<a id="sym-576021"></a>

## FPCGCollapseElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapseElement.h, строка 90 · function

```
EPCGElementExecutionLoopMode FPCGCollapseElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 90–90

```
90 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-576022"></a>

## FPCGCollapseElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapseElement.h, строка 91 · function

```
bool FPCGCollapseElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–91

```
91 Возвращает true
```

<a id="sym-576023"></a>

## UPCGCollapsePointsSettings::UPCGCollapsePointsSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapsePoints.h, строка 45 · prototype

```
UPCGCollapsePointsSettings::UPCGCollapsePointsSettings()
```

[Разбор связанной реализации](symbols-0567.md#sym-566521)

<a id="sym-576024"></a>

## UPCGCollapsePointsSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapsePoints.h, строка 49 · function

```
FName UPCGCollapsePointsSettings::GetDefaultNodeName() const
```

AST · строки 49–49

```
49 Возвращает FName(TEXT("CollapsePoints"))
```

<a id="sym-576025"></a>

## UPCGCollapsePointsSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapsePoints.h, строка 50 · function

```
FText UPCGCollapsePointsSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGCollapsePointsElement", "NodeTitle", "Collapse Points". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает NSLOCTEXT("PCGCollapsePointsElement", "NodeTitle", "Collapse Points")
```

<a id="sym-576026"></a>

## UPCGCollapsePointsSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapsePoints.h, строка 51 · function

```
EPCGSettingsType UPCGCollapsePointsSettings::GetType() const
```

AST · строки 51–51

```
51 Возвращает EPCGSettingsType::PointOps
```

<a id="sym-576027"></a>

## UPCGCollapsePointsSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapsePoints.h, строка 52 · prototype

```
FText UPCGCollapsePointsSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566522)

<a id="sym-576028"></a>

## UPCGCollapsePointsSettings::UseSeed

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapsePoints.h, строка 54 · prototype

```
bool UPCGCollapsePointsSettings::UseSeed() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566524)

<a id="sym-576029"></a>

## UPCGCollapsePointsSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapsePoints.h, строка 57 · prototype

```
TArray<FPCGPinProperties> UPCGCollapsePointsSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566523)

<a id="sym-576030"></a>

## UPCGCollapsePointsSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapsePoints.h, строка 58 · function

```
TArray<FPCGPinProperties> UPCGCollapsePointsSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-576031"></a>

## UPCGCollapsePointsSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapsePoints.h, строка 59 · prototype

```
FPCGElementPtr UPCGCollapsePointsSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566525)

<a id="sym-576032"></a>

## FPCGCollapsePointsElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapsePoints.h, строка 177 · prototype

```
bool FPCGCollapsePointsElement::PrepareDataInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566526)

<a id="sym-576033"></a>

## FPCGCollapsePointsElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapsePoints.h, строка 178 · prototype

```
bool FPCGCollapsePointsElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566529)

<a id="sym-576034"></a>

## FPCGCollapsePointsElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGCollapsePoints.h, строка 179 · function

```
bool FPCGCollapsePointsElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 179–179

```
179 Возвращает true
```

<a id="sym-576035"></a>

## UPCGCombinePointsSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGCombinePoints.h, строка 21 · function

```
FName UPCGCombinePointsSettings::GetDefaultNodeName() const
```

AST · строки 21–21

```
21 Возвращает FName(TEXT("CombinePoints"))
```

<a id="sym-576036"></a>

## UPCGCombinePointsSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGCombinePoints.h, строка 22 · function

```
FText UPCGCombinePointsSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGCombinePointsElement", "NodeTitle", "Combine Points". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает NSLOCTEXT("PCGCombinePointsElement", "NodeTitle", "Combine Points")
```

<a id="sym-576037"></a>

## UPCGCombinePointsSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGCombinePoints.h, строка 23 · function

```
FText UPCGCombinePointsSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGCombinePointsElement", "NodeTooltip", "Combines each point to share a singular bound extent.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает NSLOCTEXT("PCGCombinePointsElement", "NodeTooltip", "Combines each point to share a singular bound extent.")
```

<a id="sym-576038"></a>

## UPCGCombinePointsSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGCombinePoints.h, строка 24 · function

```
EPCGSettingsType UPCGCombinePointsSettings::GetType() const
```

AST · строки 24–24

```
24 Возвращает EPCGSettingsType::PointOps
```

<a id="sym-576039"></a>

## UPCGCombinePointsSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCombinePoints.h, строка 29 · function

```
TArray<FPCGPinProperties> UPCGCombinePointsSettings::InputPinProperties() const
```

Возвращает результат Super::DefaultPointInputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает Super::DefaultPointInputPinProperties()
```

<a id="sym-576040"></a>

## UPCGCombinePointsSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCombinePoints.h, строка 30 · function

```
TArray<FPCGPinProperties> UPCGCombinePointsSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-576041"></a>

## UPCGCombinePointsSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGCombinePoints.h, строка 31 · prototype

```
FPCGElementPtr UPCGCombinePointsSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566531)

<a id="sym-576042"></a>

## FPCGCombinePointsElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGCombinePoints.h, строка 51 · prototype

```
bool FPCGCombinePointsElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566532)

<a id="sym-576043"></a>

## FPCGCombinePointsElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGCombinePoints.h, строка 52 · function

```
bool FPCGCombinePointsElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-576044"></a>

## FPCGCombinePointsElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGCombinePoints.h, строка 53 · function

```
EPCGElementExecutionLoopMode FPCGCombinePointsElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 53–53

```
53 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-576045"></a>

## UPCGConvertToAttributeSetSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToAttributeSet.h, строка 18 · function

```
FName UPCGConvertToAttributeSetSettings::GetDefaultNodeName() const
```

AST · строки 18–18

```
18 Возвращает FName(TEXT("PointToAttributeSet"))
```

<a id="sym-576046"></a>

## UPCGConvertToAttributeSetSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToAttributeSet.h, строка 19 · function

```
FText UPCGConvertToAttributeSetSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGConvertToAttributeSetElement", "NodeTitle", "Point To Attribute Set". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("PCGConvertToAttributeSetElement", "NodeTitle", "Point To Attribute Set")
```

<a id="sym-576047"></a>

## UPCGConvertToAttributeSetSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToAttributeSet.h, строка 20 · function

```
FText UPCGConvertToAttributeSetSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGConvertToAttributeSetElement", "NodeTooltip", "Converts point data to an attribute set with one entry per point and the same attributes.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает NSLOCTEXT("PCGConvertToAttributeSetElement", "NodeTooltip", "Converts point data to an attribute set with one entry per point and the same attributes.")
```

<a id="sym-576048"></a>

## UPCGConvertToAttributeSetSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToAttributeSet.h, строка 21 · function

```
EPCGSettingsType UPCGConvertToAttributeSetSettings::GetType() const
```

AST · строки 21–21

```
21 Возвращает EPCGSettingsType::Param
```

<a id="sym-576049"></a>

## UPCGConvertToAttributeSetSettings::ShouldDrawNodeCompact

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToAttributeSet.h, строка 22 · function

```
bool UPCGConvertToAttributeSetSettings::ShouldDrawNodeCompact() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-576050"></a>

## UPCGConvertToAttributeSetSettings::GetCompactNodeIcon

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToAttributeSet.h, строка 23 · prototype

```
bool UPCGConvertToAttributeSetSettings::GetCompactNodeIcon(FName & OutCompactNodeIcon) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566533)

<a id="sym-576051"></a>

## UPCGConvertToAttributeSetSettings::HasExecutionDependencyPin

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToAttributeSet.h, строка 25 · function

```
bool UPCGConvertToAttributeSetSettings::HasExecutionDependencyPin() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-576052"></a>

## UPCGConvertToAttributeSetSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToAttributeSet.h, строка 28 · prototype

```
TArray<FPCGPinProperties> UPCGConvertToAttributeSetSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566534)

<a id="sym-576053"></a>

## UPCGConvertToAttributeSetSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToAttributeSet.h, строка 29 · prototype

```
TArray<FPCGPinProperties> UPCGConvertToAttributeSetSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566535)

<a id="sym-576054"></a>

## UPCGConvertToAttributeSetSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToAttributeSet.h, строка 30 · prototype

```
FPCGElementPtr UPCGConvertToAttributeSetSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566536)

<a id="sym-576055"></a>

## FPCGConvertToAttributeSetElement::ShouldComputeFullOutputDataCrc

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToAttributeSet.h, строка 47 · function

```
bool FPCGConvertToAttributeSetElement::ShouldComputeFullOutputDataCrc(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-576056"></a>

## FPCGConvertToAttributeSetElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToAttributeSet.h, строка 50 · prototype

```
bool FPCGConvertToAttributeSetElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566537)

<a id="sym-576057"></a>

## FPCGConvertToAttributeSetElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToAttributeSet.h, строка 51 · function

```
EPCGElementExecutionLoopMode FPCGConvertToAttributeSetElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 51–51

```
51 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-576058"></a>

## FPCGConvertToAttributeSetElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToAttributeSet.h, строка 52 · function

```
bool FPCGConvertToAttributeSetElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-576059"></a>

## UPCGTagsToAttributeSetSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToAttributeSet.h, строка 64 · function

```
FName UPCGTagsToAttributeSetSettings::GetDefaultNodeName() const
```

AST · строки 64–64

```
64 Возвращает FName(TEXT("TagsToAttributeSet"))
```

<a id="sym-576060"></a>

## UPCGTagsToAttributeSetSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToAttributeSet.h, строка 65 · function

```
FText UPCGTagsToAttributeSetSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGTagsToAttributeSetElement", "NodeTitle", "Data Tags To Attribute Set". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает NSLOCTEXT("PCGTagsToAttributeSetElement", "NodeTitle", "Data Tags To Attribute Set")
```

<a id="sym-576061"></a>

## UPCGTagsToAttributeSetSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToAttributeSet.h, строка 66 · function

```
FText UPCGTagsToAttributeSetSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGTagsToAttributeSetElement", "NodeTooltip", "Extracts the tags on the data to an attribute set.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает NSLOCTEXT("PCGTagsToAttributeSetElement", "NodeTooltip", "Extracts the tags on the data to an attribute set.")
```

<a id="sym-576062"></a>

## UPCGTagsToAttributeSetSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToAttributeSet.h, строка 67 · function

```
EPCGSettingsType UPCGTagsToAttributeSetSettings::GetType() const
```

AST · строки 67–67

```
67 Возвращает EPCGSettingsType::Param
```

<a id="sym-576063"></a>

## UPCGTagsToAttributeSetSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToAttributeSet.h, строка 71 · prototype

```
TArray<FPCGPinProperties> UPCGTagsToAttributeSetSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566538)

<a id="sym-576064"></a>

## UPCGTagsToAttributeSetSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToAttributeSet.h, строка 72 · prototype

```
FPCGElementPtr UPCGTagsToAttributeSetSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566539)

<a id="sym-576065"></a>

## UPCGTagsToAttributeSetSettings::IsGPUFriendly

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToAttributeSet.h, строка 74 · function

```
bool UPCGTagsToAttributeSetSettings::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 74–74

```
74 Возвращает true
```

<a id="sym-576066"></a>

## FPCGTagsToAttributeSetElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToAttributeSet.h, строка 82 · prototype

```
bool FPCGTagsToAttributeSetElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566540)

<a id="sym-576067"></a>

## FPCGTagsToAttributeSetElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToAttributeSet.h, строка 83 · function

```
EPCGElementExecutionLoopMode FPCGTagsToAttributeSetElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 83–83

```
83 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-576068"></a>

## FPCGTagsToAttributeSetElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToAttributeSet.h, строка 84 · function

```
bool FPCGTagsToAttributeSetElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 84–84

```
84 Возвращает true
```

<a id="sym-576069"></a>

## FPCGTagsToAttributeSetElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToAttributeSet.h, строка 85 · function

```
bool FPCGTagsToAttributeSetElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 85–85

```
85 Возвращает true
```

<a id="sym-576070"></a>

## UPCGConvertToDataViewSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToDataView.h, строка 22 · function

```
FName UPCGConvertToDataViewSettings::GetDefaultNodeName() const
```

AST · строки 22–22

```
22 Возвращает FName(TEXT("ConvertToDataView"))
```

<a id="sym-576071"></a>

## UPCGConvertToDataViewSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToDataView.h, строка 23 · function

```
FText UPCGConvertToDataViewSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGConvertToDataViewElement", "NodeTitle", "To Data View". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает NSLOCTEXT("PCGConvertToDataViewElement", "NodeTitle", "To Data View")
```

<a id="sym-576072"></a>

## UPCGConvertToDataViewSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToDataView.h, строка 24 · function

```
FText UPCGConvertToDataViewSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGConvertToDataViewElement", "NodeTooltip", "Construct a view onto the PCG Data, which allows for extraction or conversion of selected internal data.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает NSLOCTEXT("PCGConvertToDataViewElement", "NodeTooltip", "Construct a view onto the PCG Data, which allows for extraction or conversion of selected internal data.")
```

<a id="sym-576073"></a>

## UPCGConvertToDataViewSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToDataView.h, строка 25 · function

```
EPCGSettingsType UPCGConvertToDataViewSettings::GetType() const
```

AST · строки 25–25

```
25 Возвращает EPCGSettingsType::Generic
```

<a id="sym-576074"></a>

## UPCGConvertToDataViewSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToDataView.h, строка 26 · prototype

```
EPCGChangeType UPCGConvertToDataViewSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566541)

<a id="sym-576075"></a>

## UPCGConvertToDataViewSettings::ShouldDrawNodeCompact

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToDataView.h, строка 27 · prototype

```
bool UPCGConvertToDataViewSettings::ShouldDrawNodeCompact() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566542)

<a id="sym-576076"></a>

## UPCGConvertToDataViewSettings::HasExecutionDependencyPin

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToDataView.h, строка 29 · function

```
bool UPCGConvertToDataViewSettings::HasExecutionDependencyPin() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-576077"></a>

## UPCGConvertToDataViewSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToDataView.h, строка 32 · prototype

```
TArray<FPCGPinProperties> UPCGConvertToDataViewSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566543)

<a id="sym-576078"></a>

## UPCGConvertToDataViewSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToDataView.h, строка 33 · prototype

```
TArray<FPCGPinProperties> UPCGConvertToDataViewSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566544)

<a id="sym-576079"></a>

## UPCGConvertToDataViewSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToDataView.h, строка 34 · prototype

```
FPCGElementPtr UPCGConvertToDataViewSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566545)

<a id="sym-576080"></a>

## FPCGConvertToDataViewElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToDataView.h, строка 53 · function

```
bool FPCGConvertToDataViewElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-576081"></a>

## FPCGConvertToDataViewElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToDataView.h, строка 54 · function

```
EPCGElementExecutionLoopMode FPCGConvertToDataViewElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 54–54

```
54 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-576082"></a>

## FPCGConvertToDataViewElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGConvertToDataView.h, строка 55 · prototype

```
bool FPCGConvertToDataViewElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566546)

<a id="sym-576083"></a>

## UPCGConvexHull2DSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGConvexHull2D.h, строка 20 · function

```
FName UPCGConvexHull2DSettings::GetDefaultNodeName() const
```

AST · строки 20–20

```
20 Возвращает FName(TEXT("FindConvexHull2D"))
```

<a id="sym-576084"></a>

## UPCGConvexHull2DSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGConvexHull2D.h, строка 21 · function

```
FText UPCGConvexHull2DSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGConvexHullElement", "NodeTitle", "Find Convex Hull 2D". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает NSLOCTEXT("PCGConvexHullElement", "NodeTitle", "Find Convex Hull 2D")
```

<a id="sym-576085"></a>

## UPCGConvexHull2DSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGConvexHull2D.h, строка 22 · function

```
FText UPCGConvexHull2DSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGConvexHullElement", "NodeTooltip", "Return the 2D convex hull of a set of points on the XY plane.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает NSLOCTEXT("PCGConvexHullElement", "NodeTooltip", "Return the 2D convex hull of a set of points on the XY plane.")
```

<a id="sym-576086"></a>

## UPCGConvexHull2DSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGConvexHull2D.h, строка 23 · function

```
EPCGSettingsType UPCGConvexHull2DSettings::GetType() const
```

AST · строки 23–23

```
23 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-576087"></a>

## UPCGConvexHull2DSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGConvexHull2D.h, строка 28 · function

```
TArray<FPCGPinProperties> UPCGConvexHull2DSettings::InputPinProperties() const
```

Возвращает результат Super::DefaultPointInputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает Super::DefaultPointInputPinProperties()
```

<a id="sym-576088"></a>

## UPCGConvexHull2DSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGConvexHull2D.h, строка 29 · function

```
TArray<FPCGPinProperties> UPCGConvexHull2DSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-576089"></a>

## UPCGConvexHull2DSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGConvexHull2D.h, строка 30 · prototype

```
FPCGElementPtr UPCGConvexHull2DSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566547)

<a id="sym-576090"></a>

## FPCGConvexHull2DElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGConvexHull2D.h, строка 37 · prototype

```
bool FPCGConvexHull2DElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566548)

<a id="sym-576091"></a>

## FPCGConvexHull2DElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGConvexHull2D.h, строка 38 · function

```
EPCGElementExecutionLoopMode FPCGConvexHull2DElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 38–38

```
38 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-576092"></a>

## FPCGConvexHull2DElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGConvexHull2D.h, строка 39 · function

```
bool FPCGConvexHull2DElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-576093"></a>

## UPCGCopyAttributesSettings::UPCGCopyAttributesSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyAttributes.h, строка 41 · prototype

```
UPCGCopyAttributesSettings::UPCGCopyAttributesSettings()
```

[Разбор связанной реализации](symbols-0567.md#sym-566550)

<a id="sym-576094"></a>

## UPCGCopyAttributesSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyAttributes.h, строка 45 · function

```
FName UPCGCopyAttributesSettings::GetDefaultNodeName() const
```

AST · строки 45–45

```
45 Возвращает FName(TEXT("CopyAttributes"))
```

<a id="sym-576095"></a>

## UPCGCopyAttributesSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyAttributes.h, строка 46 · function

```
FText UPCGCopyAttributesSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGMetadataOperationSettings", "NodeTitle", "Copy Attributes". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает NSLOCTEXT("PCGMetadataOperationSettings", "NodeTitle", "Copy Attributes")
```

<a id="sym-576096"></a>

## UPCGCopyAttributesSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyAttributes.h, строка 47 · prototype

```
FText UPCGCopyAttributesSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566554)

<a id="sym-576097"></a>

## UPCGCopyAttributesSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyAttributes.h, строка 48 · function

```
EPCGSettingsType UPCGCopyAttributesSettings::GetType() const
```

AST · строки 48–48

```
48 Возвращает EPCGSettingsType::Metadata
```

<a id="sym-576098"></a>

## UPCGCopyAttributesSettings::ApplyDeprecation

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyAttributes.h, строка 49 · prototype

```
void UPCGCopyAttributesSettings::ApplyDeprecation(UPCGNode * InOutNode)
```

[Разбор связанной реализации](symbols-0567.md#sym-566555)

<a id="sym-576099"></a>

## UPCGCopyAttributesSettings::ApplyDeprecationBeforeUpdatePins

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyAttributes.h, строка 50 · prototype

```
void UPCGCopyAttributesSettings::ApplyDeprecationBeforeUpdatePins(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InputPins,TArray<TObjectPtr<UPCGPin>> & OutputPins)
```

[Разбор связанной реализации](symbols-0567.md#sym-566556)

<a id="sym-576100"></a>

## UPCGCopyAttributesSettings::GetNodeTitleAliases

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyAttributes.h, строка 51 · prototype

```
TArray<FText> UPCGCopyAttributesSettings::GetNodeTitleAliases() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566558)

<a id="sym-576101"></a>

## UPCGCopyAttributesSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyAttributes.h, строка 53 · function

```
bool UPCGCopyAttributesSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-576102"></a>

## UPCGCopyAttributesSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyAttributes.h, строка 54 · prototype

```
FString UPCGCopyAttributesSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566551)

<a id="sym-576103"></a>

## UPCGCopyAttributesSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyAttributes.h, строка 58 · prototype

```
EPCGChangeType UPCGCopyAttributesSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566552)

<a id="sym-576104"></a>

## UPCGCopyAttributesSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyAttributes.h, строка 60 · prototype

```
TArray<FPCGPinProperties> UPCGCopyAttributesSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566559)

<a id="sym-576105"></a>

## UPCGCopyAttributesSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyAttributes.h, строка 61 · prototype

```
TArray<FPCGPinProperties> UPCGCopyAttributesSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566560)

<a id="sym-576106"></a>

## UPCGCopyAttributesSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyAttributes.h, строка 62 · prototype

```
FPCGElementPtr UPCGCopyAttributesSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566553)

<a id="sym-576107"></a>

## FPCGCopyAttributesElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyAttributes.h, строка 96 · prototype

```
bool FPCGCopyAttributesElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566561)

<a id="sym-576108"></a>

## FPCGCopyAttributesElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyAttributes.h, строка 97 · function

```
bool FPCGCopyAttributesElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 97–97

```
97 Возвращает true
```

<a id="sym-576109"></a>

## UPCGCopyPointsSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPoints.h, строка 51 · function

```
FName UPCGCopyPointsSettings::GetDefaultNodeName() const
```

AST · строки 51–51

```
51 Возвращает FName(TEXT("CopyPoints"))
```

<a id="sym-576110"></a>

## UPCGCopyPointsSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPoints.h, строка 52 · function

```
FText UPCGCopyPointsSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGCopyPointSettings", "NodeTitle", "Copy Points". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает NSLOCTEXT("PCGCopyPointSettings", "NodeTitle", "Copy Points")
```

<a id="sym-576111"></a>

## UPCGCopyPointsSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPoints.h, строка 53 · prototype

```
FText UPCGCopyPointsSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566563)

<a id="sym-576112"></a>

## UPCGCopyPointsSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPoints.h, строка 54 · function

```
EPCGSettingsType UPCGCopyPointsSettings::GetType() const
```

AST · строки 54–54

```
54 Возвращает EPCGSettingsType::Sampler
```

<a id="sym-576113"></a>

## UPCGCopyPointsSettings::DisplayExecuteOnGPUSetting

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPoints.h, строка 55 · function

```
bool UPCGCopyPointsSettings::DisplayExecuteOnGPUSetting() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-576114"></a>

## UPCGCopyPointsSettings::CreateKernels

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPoints.h, строка 56 · prototype

```
void UPCGCopyPointsSettings::CreateKernels(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,const UPCGNode * InNode,TArray<UPCGComputeKernel * > & OutKernels,TArray<FPCGKernelEdge> & OutEdges) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566564)

<a id="sym-576115"></a>

## UPCGCopyPointsSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPoints.h, строка 60 · prototype

```
TArray<FPCGPinProperties> UPCGCopyPointsSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566565)

<a id="sym-576116"></a>

## UPCGCopyPointsSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPoints.h, строка 61 · function

```
TArray<FPCGPinProperties> UPCGCopyPointsSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-576117"></a>

## UPCGCopyPointsSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPoints.h, строка 62 · prototype

```
FPCGElementPtr UPCGCopyPointsSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566566)

<a id="sym-576118"></a>

## FPCGCopyPointsElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPoints.h, строка 121 · prototype

```
bool FPCGCopyPointsElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566567)

<a id="sym-576119"></a>

## FPCGCopyPointsElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPoints.h, строка 122 · function

```
bool FPCGCopyPointsElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 122–122

```
122 Возвращает true
```

<a id="sym-576120"></a>

## UPCGCopyPointsAnalysisKernel::IsKernelDataValid

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPointsAnalysisKernel.h, строка 17 · prototype

```
bool UPCGCopyPointsAnalysisKernel::IsKernelDataValid(const UPCGDataBinding * InDataBinding,FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566572)

<a id="sym-576121"></a>

## UPCGCopyPointsAnalysisKernel::ComputeOutputBindingDataDesc

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPointsAnalysisKernel.h, строка 18 · prototype

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGCopyPointsAnalysisKernel::ComputeOutputBindingDataDesc(FName InOutputPinLabel,UPCGDataBinding * InBinding) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566573)

<a id="sym-576122"></a>

## UPCGCopyPointsAnalysisKernel::ComputeThreadCount

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPointsAnalysisKernel.h, строка 19 · prototype

```
int UPCGCopyPointsAnalysisKernel::ComputeThreadCount(const UPCGDataBinding * Binding) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566574)

<a id="sym-576123"></a>

## UPCGCopyPointsAnalysisKernel::GetSourceFilePath

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPointsAnalysisKernel.h, строка 21 · function

```
const TCHAR * UPCGCopyPointsAnalysisKernel::GetSourceFilePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/PCG/Private/Elements/PCGCopyPointsAnalysis.usf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает TEXT("/Plugin/PCG/Private/Elements/PCGCopyPointsAnalysis.usf")
```

<a id="sym-576124"></a>

## UPCGCopyPointsAnalysisKernel::GetEntryPoint

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPointsAnalysisKernel.h, строка 22 · function

```
FString UPCGCopyPointsAnalysisKernel::GetEntryPoint() const
```

Возвращает результат TEXT с аргументами "PCGCopyPointsAnalysisCS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает TEXT("PCGCopyPointsAnalysisCS")
```

<a id="sym-576125"></a>

## UPCGCopyPointsAnalysisKernel::CreateAdditionalInputDataInterfaces

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPointsAnalysisKernel.h, строка 23 · prototype

```
void UPCGCopyPointsAnalysisKernel::CreateAdditionalInputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & OutDataInterfaces) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566575)

<a id="sym-576126"></a>

## UPCGCopyPointsAnalysisKernel::SplitGraphAtOutput

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPointsAnalysisKernel.h, строка 25 · function

```
bool UPCGCopyPointsAnalysisKernel::SplitGraphAtOutput() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-576127"></a>

## UPCGCopyPointsAnalysisKernel::GetKernelAttributeKeys

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPointsAnalysisKernel.h, строка 27 · prototype

```
void UPCGCopyPointsAnalysisKernel::GetKernelAttributeKeys(TArray<FPCGKernelAttributeKey> & OutKeys) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566576)

<a id="sym-576128"></a>

## UPCGCopyPointsAnalysisKernel::GetInputPins

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPointsAnalysisKernel.h, строка 29 · prototype

```
void UPCGCopyPointsAnalysisKernel::GetInputPins(TArray<FPCGPinProperties> & OutPins) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566577)

<a id="sym-576129"></a>

## UPCGCopyPointsAnalysisKernel::GetOutputPins

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPointsAnalysisKernel.h, строка 30 · prototype

```
void UPCGCopyPointsAnalysisKernel::GetOutputPins(TArray<FPCGPinPropertiesGPU> & OutPins) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566578)

<a id="sym-576130"></a>

## UPCGCopyPointsKernel::IsKernelDataValid

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPointsKernel.h, строка 20 · prototype

```
bool UPCGCopyPointsKernel::IsKernelDataValid(const UPCGDataBinding * InDataBinding,FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566579)

Комментарий исходника

```
~ Begin UPCGComputeKernel Interface
```

<a id="sym-576131"></a>

## UPCGCopyPointsKernel::ComputeOutputBindingDataDesc

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPointsKernel.h, строка 21 · prototype

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGCopyPointsKernel::ComputeOutputBindingDataDesc(FName InOutputPinLabel,UPCGDataBinding * InBinding) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566580)

<a id="sym-576132"></a>

## UPCGCopyPointsKernel::ComputeThreadCount

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPointsKernel.h, строка 22 · prototype

```
int UPCGCopyPointsKernel::ComputeThreadCount(const UPCGDataBinding * Binding) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566582)

<a id="sym-576133"></a>

## UPCGCopyPointsKernel::GetSourceFilePath

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPointsKernel.h, строка 24 · function

```
const TCHAR * UPCGCopyPointsKernel::GetSourceFilePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/PCG/Private/Elements/PCGCopyPoints.usf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает TEXT("/Plugin/PCG/Private/Elements/PCGCopyPoints.usf")
```

<a id="sym-576134"></a>

## UPCGCopyPointsKernel::GetEntryPoint

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPointsKernel.h, строка 25 · function

```
FString UPCGCopyPointsKernel::GetEntryPoint() const
```

Возвращает результат TEXT с аргументами "PCGCopyPointsCS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает TEXT("PCGCopyPointsCS")
```

<a id="sym-576135"></a>

## UPCGCopyPointsKernel::CreateAdditionalInputDataInterfaces

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPointsKernel.h, строка 26 · prototype

```
void UPCGCopyPointsKernel::CreateAdditionalInputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & OutDataInterfaces) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566583)

<a id="sym-576136"></a>

## UPCGCopyPointsKernel::GetInputPins

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPointsKernel.h, строка 28 · prototype

```
void UPCGCopyPointsKernel::GetInputPins(TArray<FPCGPinProperties> & OutPins) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566584)

<a id="sym-576137"></a>

## UPCGCopyPointsKernel::GetOutputPins

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPointsKernel.h, строка 29 · prototype

```
void UPCGCopyPointsKernel::GetOutputPins(TArray<FPCGPinPropertiesGPU> & OutPins) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566585)

<a id="sym-576138"></a>

## UPCGCopyPointsKernel::SetMatchBasedOnAttribute

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPointsKernel.h, строка 32 · function

```
void UPCGCopyPointsKernel::SetMatchBasedOnAttribute(bool bInMatchBasedOnAttribute)
```

Выполняет присваивание bMatchBasedOnAttribute из bInMatchBasedOnAttribute. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в bMatchBasedOnAttribute значение bInMatchBasedOnAttribute
```

<a id="sym-576139"></a>

## PCGCopyPointsKernel::IsKernelDataValid

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyPointsKernelShared.h, строка 12 · prototype

```
bool PCGCopyPointsKernel::IsKernelDataValid(const UPCGComputeKernel * InKernel,const UPCGDataBinding * InDataBinding,FPCGContext * InContext=nullptr)
```

[Разбор связанной реализации](symbols-0567.md#sym-566586)

Комментарий исходника

```
Performs data validation common to all copy points kernels.
```

<a id="sym-576140"></a>

## UPCGCopyToRenderTargetSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyToRenderTarget.h, строка 23 · function

```
FName UPCGCopyToRenderTargetSettings::GetDefaultNodeName() const
```

AST · строки 23–23

```
23 Возвращает FName(TEXT("CopyToRenderTarget"))
```

<a id="sym-576141"></a>

## UPCGCopyToRenderTargetSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyToRenderTarget.h, строка 24 · function

```
FText UPCGCopyToRenderTargetSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGCopyToRenderTargetElement", "NodeTitle", "Copy to Render Target". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает NSLOCTEXT("PCGCopyToRenderTargetElement", "NodeTitle", "Copy to Render Target")
```

<a id="sym-576142"></a>

## UPCGCopyToRenderTargetSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyToRenderTarget.h, строка 25 · function

```
FText UPCGCopyToRenderTargetSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGCopyToRenderTargetElement", "NodeTooltip", "Copy texture data into render target assets. Input textures should be 1:1 with the render target assets and must match in extents and format.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает NSLOCTEXT("PCGCopyToRenderTargetElement", "NodeTooltip", "Copy texture data into render target assets. Input textures should be 1:1 with the render target assets and must match in extents and format.")
```

<a id="sym-576143"></a>

## UPCGCopyToRenderTargetSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyToRenderTarget.h, строка 26 · function

```
EPCGSettingsType UPCGCopyToRenderTargetSettings::GetType() const
```

AST · строки 26–26

```
26 Возвращает EPCGSettingsType::InputOutput
```

<a id="sym-576144"></a>

## UPCGCopyToRenderTargetSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyToRenderTarget.h, строка 30 · prototype

```
TArray<FPCGPinProperties> UPCGCopyToRenderTargetSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566588)

<a id="sym-576145"></a>

## UPCGCopyToRenderTargetSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyToRenderTarget.h, строка 31 · prototype

```
TArray<FPCGPinProperties> UPCGCopyToRenderTargetSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566589)

<a id="sym-576146"></a>

## UPCGCopyToRenderTargetSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyToRenderTarget.h, строка 32 · prototype

```
FPCGElementPtr UPCGCopyToRenderTargetSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566590)

<a id="sym-576147"></a>

## UPCGCopyToRenderTargetSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyToRenderTarget.h, строка 35 · prototype

```
EPCGChangeType UPCGCopyToRenderTargetSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566591)

<a id="sym-576148"></a>

## UPCGCopyToRenderTargetSettings::IsGPUFriendly

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyToRenderTarget.h, строка 36 · function

```
bool UPCGCopyToRenderTargetSettings::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-576149"></a>

## FPCGCopyToRenderTargetContext::AddExtraStructReferencedObjects

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyToRenderTarget.h, строка 61 · prototype

```
void FPCGCopyToRenderTargetContext::AddExtraStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0567.md#sym-566592)

<a id="sym-576150"></a>

## FPCGCopyToRenderTargetElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyToRenderTarget.h, строка 72 · prototype

```
bool FPCGCopyToRenderTargetElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566593)

<a id="sym-576151"></a>

## FPCGCopyToRenderTargetElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyToRenderTarget.h, строка 73 · function

```
bool FPCGCopyToRenderTargetElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–73

```
73 Возвращает false
```

<a id="sym-576152"></a>

## FPCGCopyToRenderTargetElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyToRenderTarget.h, строка 76 · prototype

```
bool FPCGCopyToRenderTargetElement::PrepareDataInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566594)

<a id="sym-576153"></a>

## FPCGCopyToRenderTargetElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyToRenderTarget.h, строка 77 · prototype

```
bool FPCGCopyToRenderTargetElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566596)

<a id="sym-576154"></a>

## FPCGCopyToRenderTargetElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/PCGCopyToRenderTarget.h, строка 78 · function

```
bool FPCGCopyToRenderTargetElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–78

```
78 Возвращает true
```

<a id="sym-576155"></a>

## UPCGAddAttributeSettings::UPCGAddAttributeSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 25 · prototype

```
UPCGAddAttributeSettings::UPCGAddAttributeSettings()
```

[Разбор связанной реализации](symbols-0567.md#sym-566605)

<a id="sym-576156"></a>

## UPCGAddAttributeSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 29 · prototype

```
void UPCGAddAttributeSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0567.md#sym-566606)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-576157"></a>

## UPCGAddAttributeSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 34 · prototype

```
FName UPCGAddAttributeSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566607)

<a id="sym-576158"></a>

## UPCGAddAttributeSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 35 · prototype

```
FText UPCGAddAttributeSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566608)

<a id="sym-576159"></a>

## UPCGAddAttributeSettings::ApplyDeprecation

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 36 · prototype

```
void UPCGAddAttributeSettings::ApplyDeprecation(UPCGNode * InOutNode)
```

[Разбор связанной реализации](symbols-0567.md#sym-566609)

<a id="sym-576160"></a>

## UPCGAddAttributeSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 37 · function

```
EPCGSettingsType UPCGAddAttributeSettings::GetType() const
```

AST · строки 37–37

```
37 Возвращает EPCGSettingsType::Param
```

<a id="sym-576161"></a>

## UPCGAddAttributeSettings::IsPinUsedByNodeExecution

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 38 · prototype

```
bool UPCGAddAttributeSettings::IsPinUsedByNodeExecution(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566600)

<a id="sym-576162"></a>

## UPCGAddAttributeSettings::CanEditChange

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 39 · prototype

```
bool UPCGAddAttributeSettings::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566601)

<a id="sym-576163"></a>

## UPCGAddAttributeSettings::ApplyStructuralDeprecation

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 40 · prototype

```
void UPCGAddAttributeSettings::ApplyStructuralDeprecation(UPCGNode * InOutNode)
```

[Разбор связанной реализации](symbols-0567.md#sym-566602)

<a id="sym-576164"></a>

## UPCGAddAttributeSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 42 · function

```
bool UPCGAddAttributeSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-576165"></a>

## UPCGAddAttributeSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 43 · prototype

```
FString UPCGAddAttributeSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566604)

<a id="sym-576166"></a>

## UPCGAddAttributeSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 47 · function

```
EPCGChangeType UPCGAddAttributeSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 47–47

```
47 Возвращает Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic
```

<a id="sym-576167"></a>

## UPCGAddAttributeSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 81 · prototype

```
TArray<FPCGPinProperties> UPCGAddAttributeSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566610)

<a id="sym-576168"></a>

## UPCGAddAttributeSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 82 · prototype

```
TArray<FPCGPinProperties> UPCGAddAttributeSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566611)

<a id="sym-576169"></a>

## UPCGAddAttributeSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 83 · prototype

```
FPCGElementPtr UPCGAddAttributeSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566603)

<a id="sym-576170"></a>

## UPCGCreateAttributeSetSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 94 · prototype

```
void UPCGCreateAttributeSetSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0567.md#sym-566612)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-576171"></a>

## UPCGCreateAttributeSetSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 99 · prototype

```
FName UPCGCreateAttributeSetSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566613)

<a id="sym-576172"></a>

## UPCGCreateAttributeSetSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 100 · prototype

```
FText UPCGCreateAttributeSetSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566614)

<a id="sym-576173"></a>

## UPCGCreateAttributeSetSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 101 · function

```
EPCGSettingsType UPCGCreateAttributeSetSettings::GetType() const
```

AST · строки 101–101

```
101 Возвращает EPCGSettingsType::Param
```

<a id="sym-576174"></a>

## UPCGCreateAttributeSetSettings::GetNodeTitleAliases

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 102 · prototype

```
TArray<FText> UPCGCreateAttributeSetSettings::GetNodeTitleAliases() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566615)

<a id="sym-576175"></a>

## UPCGCreateAttributeSetSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 103 · prototype

```
FText UPCGCreateAttributeSetSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566616)

<a id="sym-576176"></a>

## UPCGCreateAttributeSetSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 104 · prototype

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGCreateAttributeSetSettings::GetPreconfiguredInfo() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566617)

<a id="sym-576177"></a>

## UPCGCreateAttributeSetSettings::GroupPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 105 · function

```
bool UPCGCreateAttributeSetSettings::GroupPreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 105–105

```
105 Возвращает true
```

<a id="sym-576178"></a>

## UPCGCreateAttributeSetSettings::OnlyExposePreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 106 · function

```
bool UPCGCreateAttributeSetSettings::OnlyExposePreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 106–106

```
106 Возвращает false
```

<a id="sym-576179"></a>

## UPCGCreateAttributeSetSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 108 · prototype

```
FString UPCGCreateAttributeSetSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566620)

<a id="sym-576180"></a>

## UPCGCreateAttributeSetSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 109 · prototype

```
void UPCGCreateAttributeSetSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfigureInfo)
```

[Разбор связанной реализации](symbols-0567.md#sym-566621)

<a id="sym-576181"></a>

## UPCGCreateAttributeSetSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 113 · function

```
EPCGChangeType UPCGCreateAttributeSetSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 113–113

```
113 Возвращает Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic
```

<a id="sym-576182"></a>

## UPCGCreateAttributeSetSettings::GetConversionInfo

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 114 · prototype

```
TArray<FPCGPreconfiguredInfo> UPCGCreateAttributeSetSettings::GetConversionInfo() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566622)

<a id="sym-576183"></a>

## UPCGCreateAttributeSetSettings::ConvertNode

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 116 · prototype

```
bool UPCGCreateAttributeSetSettings::ConvertNode(const FPCGPreconfiguredInfo & ConversionInfo)
```

[Разбор связанной реализации](symbols-0567.md#sym-566623)

<a id="sym-576184"></a>

## UPCGCreateAttributeSetSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 132 · prototype

```
TArray<FPCGPinProperties> UPCGCreateAttributeSetSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566618)

<a id="sym-576185"></a>

## UPCGCreateAttributeSetSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 133 · prototype

```
TArray<FPCGPinProperties> UPCGCreateAttributeSetSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566619)

<a id="sym-576186"></a>

## UPCGCreateAttributeSetSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 134 · prototype

```
FPCGElementPtr UPCGCreateAttributeSetSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566624)

<a id="sym-576187"></a>

## FPCGCreateAttributeElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 140 · prototype

```
bool FPCGCreateAttributeElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566626)

<a id="sym-576188"></a>

## FPCGCreateAttributeElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 141 · function

```
bool FPCGCreateAttributeElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 141–141

```
141 Возвращает true
```

<a id="sym-576189"></a>

## FPCGAddAttributeElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 147 · prototype

```
bool FPCGAddAttributeElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566625)

<a id="sym-576190"></a>

## FPCGAddAttributeElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 148 · function

```
EPCGElementExecutionLoopMode FPCGAddAttributeElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 148–148

```
148 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-576191"></a>

## FPCGAddAttributeElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateAttribute.h, строка 149 · function

```
bool FPCGAddAttributeElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 149–149

```
149 Возвращает true
```

<a id="sym-576192"></a>

## UPCGCreateCollisionDataSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateCollisionData.h, строка 19 · prototype

```
void UPCGCreateCollisionDataSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0567.md#sym-566627)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-576193"></a>

## UPCGCreateCollisionDataSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateCollisionData.h, строка 24 · function

```
FName UPCGCreateCollisionDataSettings::GetDefaultNodeName() const
```

AST · строки 24–24

```
24 Возвращает FName(TEXT("CreateCollisionData"))
```

<a id="sym-576194"></a>

## UPCGCreateCollisionDataSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateCollisionData.h, строка 25 · function

```
FText UPCGCreateCollisionDataSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGCreateCollisionDataSettings", "NodeTitle", "Create Collision Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает NSLOCTEXT("PCGCreateCollisionDataSettings", "NodeTitle", "Create Collision Data")
```

<a id="sym-576195"></a>

## UPCGCreateCollisionDataSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateCollisionData.h, строка 26 · prototype

```
FText UPCGCreateCollisionDataSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566628)

<a id="sym-576196"></a>

## UPCGCreateCollisionDataSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateCollisionData.h, строка 27 · function

```
EPCGSettingsType UPCGCreateCollisionDataSettings::GetType() const
```

AST · строки 27–27

```
27 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-576197"></a>

## UPCGCreateCollisionDataSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateCollisionData.h, строка 31 · prototype

```
TArray<FPCGPinProperties> UPCGCreateCollisionDataSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566629)

<a id="sym-576198"></a>

## UPCGCreateCollisionDataSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateCollisionData.h, строка 32 · prototype

```
TArray<FPCGPinProperties> UPCGCreateCollisionDataSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566630)

<a id="sym-576199"></a>

## UPCGCreateCollisionDataSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateCollisionData.h, строка 33 · prototype

```
FPCGElementPtr UPCGCreateCollisionDataSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566631)

<a id="sym-576200"></a>

## FPCGCreateCollisionContext::AddExtraStructReferencedObjects

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateCollisionData.h, строка 70 · prototype

```
void FPCGCreateCollisionContext::AddExtraStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0567.md#sym-566632)

<a id="sym-576201"></a>

## FPCGCreateCollisionDataElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateCollisionData.h, строка 77 · function

```
bool FPCGCreateCollisionDataElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 77–77

```
77 Возвращает true
```

<a id="sym-576202"></a>

## FPCGCreateCollisionDataElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateCollisionData.h, строка 80 · prototype

```
bool FPCGCreateCollisionDataElement::PrepareDataInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566633)

<a id="sym-576203"></a>

## FPCGCreateCollisionDataElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateCollisionData.h, строка 81 · prototype

```
bool FPCGCreateCollisionDataElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566634)

<a id="sym-576204"></a>

## FPCGCreateCollisionDataElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateCollisionData.h, строка 82 · function

```
bool FPCGCreateCollisionDataElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–82

```
82 Возвращает true
```

<a id="sym-576205"></a>

## FPCGCreateCollisionDataElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateCollisionData.h, строка 83 · function

```
EPCGElementExecutionLoopMode FPCGCreateCollisionDataElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 83–83

```
83 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-576206"></a>

## UPCGCreatePointsSettings::UPCGCreatePointsSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePoints.h, строка 28 · prototype

```
UPCGCreatePointsSettings::UPCGCreatePointsSettings()
```

[Разбор связанной реализации](symbols-0567.md#sym-566636)

<a id="sym-576207"></a>

## UPCGCreatePointsSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePoints.h, строка 31 · prototype

```
void UPCGCreatePointsSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0567.md#sym-566637)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-576208"></a>

## UPCGCreatePointsSettings::PostEditChangeChainProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePoints.h, строка 33 · prototype

```
void UPCGCreatePointsSettings::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0567.md#sym-566638)

<a id="sym-576209"></a>

## UPCGCreatePointsSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePoints.h, строка 39 · function

```
FName UPCGCreatePointsSettings::GetDefaultNodeName() const
```

AST · строки 39–39

```
39 Возвращает FName(TEXT("CreatePoints"))
```

<a id="sym-576210"></a>

## UPCGCreatePointsSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePoints.h, строка 40 · function

```
FText UPCGCreatePointsSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGCreatePointsElement", "NodeTitle", "Create Points". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает NSLOCTEXT("PCGCreatePointsElement", "NodeTitle", "Create Points")
```

<a id="sym-576211"></a>

## UPCGCreatePointsSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePoints.h, строка 41 · function

```
FText UPCGCreatePointsSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGCreatePointsElement", "NodeTooltip", "Creates point data from a provided list of points.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает NSLOCTEXT("PCGCreatePointsElement", "NodeTooltip", "Creates point data from a provided list of points.")
```

<a id="sym-576212"></a>

## UPCGCreatePointsSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePoints.h, строка 42 · function

```
EPCGSettingsType UPCGCreatePointsSettings::GetType() const
```

AST · строки 42–42

```
42 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-576213"></a>

## UPCGCreatePointsSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePoints.h, строка 46 · prototype

```
TArray<FPCGPinProperties> UPCGCreatePointsSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566639)

<a id="sym-576214"></a>

## UPCGCreatePointsSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePoints.h, строка 47 · function

```
TArray<FPCGPinProperties> UPCGCreatePointsSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-576215"></a>

## UPCGCreatePointsSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePoints.h, строка 48 · prototype

```
FPCGElementPtr UPCGCreatePointsSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566640)

<a id="sym-576216"></a>

## PCGCreatePointsHelper::GetDependenciesData

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePoints.h, строка 74 · prototype

```
UPCGData * PCGCreatePointsHelper::GetDependenciesData(IPCGGraphExecutionSource * InExecutionSource,EPCGCoordinateSpace InCoordinateSpace,bool bInCullPointsOutsideVolume)
```

[Разбор связанной реализации](symbols-0567.md#sym-566647)

<a id="sym-576217"></a>

## FPCGCreatePointsElement::GetDependenciesCrc

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePoints.h, строка 80 · prototype

```
void FPCGCreatePointsElement::GetDependenciesCrc(const FPCGGetDependenciesCrcParams & InParams,FPCGCrc & OutCrc) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566648)

<a id="sym-576218"></a>

## FPCGCreatePointsElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePoints.h, строка 81 · prototype

```
bool FPCGCreatePointsElement::IsCacheable(const UPCGSettings * InSettings) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566646)

<a id="sym-576219"></a>

## FPCGCreatePointsElement::ShouldComputeFullOutputDataCrc

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePoints.h, строка 82 · function

```
bool FPCGCreatePointsElement::ShouldComputeFullOutputDataCrc(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–82

```
82 Возвращает true
```

<a id="sym-576220"></a>

## FPCGCreatePointsElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePoints.h, строка 85 · prototype

```
bool FPCGCreatePointsElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566641)

<a id="sym-576221"></a>

## UPCGCreatePointsGridSettings::UPCGCreatePointsGridSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePointsGrid.h, строка 33 · prototype

```
UPCGCreatePointsGridSettings::UPCGCreatePointsGridSettings()
```

[Разбор связанной реализации](symbols-0567.md#sym-566649)

<a id="sym-576222"></a>

## UPCGCreatePointsGridSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePointsGrid.h, строка 36 · prototype

```
void UPCGCreatePointsGridSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0567.md#sym-566650)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-576223"></a>

## UPCGCreatePointsGridSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePointsGrid.h, строка 41 · function

```
FName UPCGCreatePointsGridSettings::GetDefaultNodeName() const
```

AST · строки 41–41

```
41 Возвращает FName(TEXT("CreatePointsGrid"))
```

<a id="sym-576224"></a>

## UPCGCreatePointsGridSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePointsGrid.h, строка 42 · function

```
FText UPCGCreatePointsGridSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGCreatePointsGridElement", "NodeTitle", "Create Points Grid". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает NSLOCTEXT("PCGCreatePointsGridElement", "NodeTitle", "Create Points Grid")
```

<a id="sym-576225"></a>

## UPCGCreatePointsGridSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePointsGrid.h, строка 43 · function

```
FText UPCGCreatePointsGridSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGCreatePointsGridElement", "NodeTooltip", "Creates a 2D or 3D grid of points.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает NSLOCTEXT("PCGCreatePointsGridElement", "NodeTooltip", "Creates a 2D or 3D grid of points.")
```

<a id="sym-576226"></a>

## UPCGCreatePointsGridSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePointsGrid.h, строка 44 · function

```
EPCGSettingsType UPCGCreatePointsGridSettings::GetType() const
```

AST · строки 44–44

```
44 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-576227"></a>

## UPCGCreatePointsGridSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePointsGrid.h, строка 48 · prototype

```
TArray<FPCGPinProperties> UPCGCreatePointsGridSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566651)

<a id="sym-576228"></a>

## UPCGCreatePointsGridSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePointsGrid.h, строка 49 · function

```
TArray<FPCGPinProperties> UPCGCreatePointsGridSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-576229"></a>

## UPCGCreatePointsGridSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePointsGrid.h, строка 50 · prototype

```
FPCGElementPtr UPCGCreatePointsGridSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566652)

<a id="sym-576230"></a>

## FPCGCreatePointsGridElement::GetDependenciesCrc

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePointsGrid.h, строка 95 · prototype

```
void FPCGCreatePointsGridElement::GetDependenciesCrc(const FPCGGetDependenciesCrcParams & InParams,FPCGCrc & OutCrc) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566658)

<a id="sym-576231"></a>

## FPCGCreatePointsGridElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePointsGrid.h, строка 96 · function

```
bool FPCGCreatePointsGridElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 96–96

```
96 Возвращает true
```

<a id="sym-576232"></a>

## FPCGCreatePointsGridElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePointsGrid.h, строка 99 · prototype

```
bool FPCGCreatePointsGridElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566653)

<a id="sym-576233"></a>

## UPCGCreatePointsSphereSettings::UPCGCreatePointsSphereSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePointsSphere.h, строка 44 · prototype

```
UPCGCreatePointsSphereSettings::UPCGCreatePointsSphereSettings()
```

[Разбор связанной реализации](symbols-0567.md#sym-566669)

<a id="sym-576234"></a>

## UPCGCreatePointsSphereSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePointsSphere.h, строка 48 · function

```
FName UPCGCreatePointsSphereSettings::GetDefaultNodeName() const
```

AST · строки 48–48

```
48 Возвращает FName(TEXT("CreatePointsSphere"))
```

<a id="sym-576235"></a>

## UPCGCreatePointsSphereSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePointsSphere.h, строка 49 · function

```
FText UPCGCreatePointsSphereSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGCreatePointsSphereElement", "NodeTitle", "Create Points Sphere". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает NSLOCTEXT("PCGCreatePointsSphereElement", "NodeTitle", "Create Points Sphere")
```

<a id="sym-576236"></a>

## UPCGCreatePointsSphereSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePointsSphere.h, строка 50 · function

```
FText UPCGCreatePointsSphereSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGCreatePointsSphereElement", "NodeTooltip", "Generate points on the surface of a sphere.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает NSLOCTEXT("PCGCreatePointsSphereElement", "NodeTooltip", "Generate points on the surface of a sphere.")
```

<a id="sym-576237"></a>

## UPCGCreatePointsSphereSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePointsSphere.h, строка 51 · function

```
EPCGSettingsType UPCGCreatePointsSphereSettings::GetType() const
```

AST · строки 51–51

```
51 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-576238"></a>

## UPCGCreatePointsSphereSettings::UseSeed

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePointsSphere.h, строка 53 · function

```
bool UPCGCreatePointsSphereSettings::UseSeed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-576239"></a>

## UPCGCreatePointsSphereSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePointsSphere.h, строка 56 · function

```
TArray<FPCGPinProperties> UPCGCreatePointsSphereSettings::InputPinProperties() const
```

AST · строки 56–56

```
56 Возвращает {}
```

<a id="sym-576240"></a>

## UPCGCreatePointsSphereSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePointsSphere.h, строка 57 · prototype

```
TArray<FPCGPinProperties> UPCGCreatePointsSphereSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566670)

<a id="sym-576241"></a>

## UPCGCreatePointsSphereSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePointsSphere.h, строка 58 · prototype

```
FPCGElementPtr UPCGCreatePointsSphereSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566671)

<a id="sym-576242"></a>

## FPCGCreatePointsSphereElement::GetDependenciesCrc

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePointsSphere.h, строка 150 · prototype

```
void FPCGCreatePointsSphereElement::GetDependenciesCrc(const FPCGGetDependenciesCrcParams & InParams,FPCGCrc & OutCrc) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566673)

<a id="sym-576243"></a>

## FPCGCreatePointsSphereElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGCreatePointsSphere.h, строка 153 · prototype

```
bool FPCGCreatePointsSphereElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566672)

<a id="sym-576244"></a>

## UPCGCreateSplineSettings::UPCGCreateSplineSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateSpline.h, строка 27 · prototype

```
UPCGCreateSplineSettings::UPCGCreateSplineSettings()
```

[Разбор связанной реализации](symbols-0567.md#sym-566674)

<a id="sym-576245"></a>

## UPCGCreateSplineSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateSpline.h, строка 31 · function

```
FName UPCGCreateSplineSettings::GetDefaultNodeName() const
```

AST · строки 31–31

```
31 Возвращает FName(TEXT("CreateSpline"))
```

<a id="sym-576246"></a>

## UPCGCreateSplineSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateSpline.h, строка 32 · function

```
FText UPCGCreateSplineSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGCreateSplineSettings", "NodeTitle", "Create Spline". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает NSLOCTEXT("PCGCreateSplineSettings", "NodeTitle", "Create Spline")
```

<a id="sym-576247"></a>

## UPCGCreateSplineSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateSpline.h, строка 33 · prototype

```
FText UPCGCreateSplineSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566675)

<a id="sym-576248"></a>

## UPCGCreateSplineSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateSpline.h, строка 34 · function

```
EPCGSettingsType UPCGCreateSplineSettings::GetType() const
```

AST · строки 34–34

```
34 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-576249"></a>

## UPCGCreateSplineSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateSpline.h, строка 38 · function

```
TArray<FPCGPinProperties> UPCGCreateSplineSettings::InputPinProperties() const
```

Возвращает результат Super::DefaultPointInputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает Super::DefaultPointInputPinProperties()
```

<a id="sym-576250"></a>

## UPCGCreateSplineSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateSpline.h, строка 39 · prototype

```
TArray<FPCGPinProperties> UPCGCreateSplineSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566676)

<a id="sym-576251"></a>

## UPCGCreateSplineSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateSpline.h, строка 42 · prototype

```
FPCGElementPtr UPCGCreateSplineSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566677)

<a id="sym-576252"></a>

## FPCGCreateSplineElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateSpline.h, строка 87 · prototype

```
bool FPCGCreateSplineElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566678)

<a id="sym-576253"></a>

## FPCGCreateSplineElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateSpline.h, строка 88 · prototype

```
bool FPCGCreateSplineElement::IsCacheable(const UPCGSettings * InSettings) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566679)

<a id="sym-576254"></a>

## FPCGCreateSplineElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateSpline.h, строка 91 · prototype

```
bool FPCGCreateSplineElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566680)

<a id="sym-576255"></a>

## FPCGCreateSplineElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateSpline.h, строка 92 · function

```
bool FPCGCreateSplineElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 92–92

```
92 Возвращает true
```

<a id="sym-576256"></a>

## FPCGCreateSplineElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateSpline.h, строка 93 · function

```
EPCGElementExecutionLoopMode FPCGCreateSplineElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 93–93

```
93 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-576257"></a>

## UPCGCreateSurfaceFromSplineSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateSurfaceFromSpline.h, строка 23 · function

```
FName UPCGCreateSurfaceFromSplineSettings::GetDefaultNodeName() const
```

AST · строки 23–23

```
23 Возвращает FName(TEXT("CreateSurfaceFromSpline"))
```

<a id="sym-576258"></a>

## UPCGCreateSurfaceFromSplineSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateSurfaceFromSpline.h, строка 24 · function

```
FText UPCGCreateSurfaceFromSplineSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGCreateSurfaceFromSplineElement", "NodeTitle", "Create Surface From Spline". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает NSLOCTEXT("PCGCreateSurfaceFromSplineElement", "NodeTitle", "Create Surface From Spline")
```

<a id="sym-576259"></a>

## UPCGCreateSurfaceFromSplineSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateSurfaceFromSpline.h, строка 25 · prototype

```
FText UPCGCreateSurfaceFromSplineSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566681)

<a id="sym-576260"></a>

## UPCGCreateSurfaceFromSplineSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateSurfaceFromSpline.h, строка 26 · function

```
EPCGSettingsType UPCGCreateSurfaceFromSplineSettings::GetType() const
```

AST · строки 26–26

```
26 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-576261"></a>

## UPCGCreateSurfaceFromSplineSettings::ShouldDrawNodeCompact

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateSurfaceFromSpline.h, строка 27 · function

```
bool UPCGCreateSurfaceFromSplineSettings::ShouldDrawNodeCompact() const
```

AST · строки 27–27

```
27 Возвращает bShouldDrawNodeCompact
```

<a id="sym-576262"></a>

## UPCGCreateSurfaceFromSplineSettings::HasExecutionDependencyPin

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateSurfaceFromSpline.h, строка 29 · function

```
bool UPCGCreateSurfaceFromSplineSettings::HasExecutionDependencyPin() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-576263"></a>

## UPCGCreateSurfaceFromSplineSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateSurfaceFromSpline.h, строка 32 · prototype

```
TArray<FPCGPinProperties> UPCGCreateSurfaceFromSplineSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566682)

<a id="sym-576264"></a>

## UPCGCreateSurfaceFromSplineSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateSurfaceFromSpline.h, строка 33 · prototype

```
TArray<FPCGPinProperties> UPCGCreateSurfaceFromSplineSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566683)

<a id="sym-576265"></a>

## UPCGCreateSurfaceFromSplineSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateSurfaceFromSpline.h, строка 34 · prototype

```
FPCGElementPtr UPCGCreateSurfaceFromSplineSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566684)

<a id="sym-576266"></a>

## FPCGCreateSurfaceFromSplineElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateSurfaceFromSpline.h, строка 47 · prototype

```
bool FPCGCreateSurfaceFromSplineElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566685)

<a id="sym-576267"></a>

## FPCGCreateSurfaceFromSplineElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateSurfaceFromSpline.h, строка 48 · function

```
EPCGElementExecutionLoopMode FPCGCreateSurfaceFromSplineElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 48–48

```
48 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-576268"></a>

## UPCGCreateTargetActor::UPCGCreateTargetActor

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateTargetActor.h, строка 22 · prototype

```
UPCGCreateTargetActor::UPCGCreateTargetActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0567.md#sym-566689)

<a id="sym-576269"></a>

## UPCGCreateTargetActor::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateTargetActor.h, строка 25 · prototype

```
void UPCGCreateTargetActor::PostLoad()
```

[Разбор связанной реализации](symbols-0567.md#sym-566703)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-576270"></a>

## UPCGCreateTargetActor::BeginDestroy

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateTargetActor.h, строка 26 · prototype

```
void UPCGCreateTargetActor::BeginDestroy()
```

[Разбор связанной реализации](symbols-0567.md#sym-566694)

<a id="sym-576271"></a>

## UPCGCreateTargetActor::PreEditChange

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateTargetActor.h, строка 28 · prototype

```
void UPCGCreateTargetActor::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0567.md#sym-566697)

<a id="sym-576272"></a>

## UPCGCreateTargetActor::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateTargetActor.h, строка 29 · prototype

```
void UPCGCreateTargetActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0567.md#sym-566698)

<a id="sym-576273"></a>

## UPCGCreateTargetActor::PreEditUndo

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateTargetActor.h, строка 30 · prototype

```
void UPCGCreateTargetActor::PreEditUndo()
```

[Разбор связанной реализации](symbols-0567.md#sym-566699)

<a id="sym-576274"></a>

## UPCGCreateTargetActor::PostEditUndo

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateTargetActor.h, строка 31 · prototype

```
void UPCGCreateTargetActor::PostEditUndo()
```

[Разбор связанной реализации](symbols-0567.md#sym-566700)

<a id="sym-576275"></a>

## UPCGCreateTargetActor::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateTargetActor.h, строка 37 · function

```
FName UPCGCreateTargetActor::GetDefaultNodeName() const
```

AST · строки 37–37

```
37 Возвращает FName(TEXT("CreateTargetActor"))
```

<a id="sym-576276"></a>

## UPCGCreateTargetActor::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateTargetActor.h, строка 38 · prototype

```
FText UPCGCreateTargetActor::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566686)

<a id="sym-576277"></a>

## UPCGCreateTargetActor::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateTargetActor.h, строка 39 · function

```
EPCGSettingsType UPCGCreateTargetActor::GetType() const
```

AST · строки 39–39

```
39 Возвращает EPCGSettingsType::Spawner
```

<a id="sym-576278"></a>

## UPCGCreateTargetActor::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateTargetActor.h, строка 43 · prototype

```
TArray<FPCGPinProperties> UPCGCreateTargetActor::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566692)

<a id="sym-576279"></a>

## UPCGCreateTargetActor::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateTargetActor.h, строка 44 · prototype

```
TArray<FPCGPinProperties> UPCGCreateTargetActor::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566693)

<a id="sym-576280"></a>

## UPCGCreateTargetActor::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateTargetActor.h, строка 46 · prototype

```
FPCGElementPtr UPCGCreateTargetActor::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566690)

<a id="sym-576281"></a>

## UPCGCreateTargetActor::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateTargetActor.h, строка 48 · prototype

```
EPCGChangeType UPCGCreateTargetActor::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566691)

<a id="sym-576282"></a>

## UPCGCreateTargetActor::OnObjectsReplaced

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateTargetActor.h, строка 51 · prototype

```
void UPCGCreateTargetActor::OnObjectsReplaced(const TMap<UObject *,UObject * > & InOldToNewInstances)
```

[Разбор связанной реализации](symbols-0567.md#sym-566701)

<a id="sym-576283"></a>

## UPCGCreateTargetActor::SetupBlueprintEvent

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateTargetActor.h, строка 52 · prototype

```
void UPCGCreateTargetActor::SetupBlueprintEvent()
```

[Разбор связанной реализации](symbols-0567.md#sym-566695)

<a id="sym-576284"></a>

## UPCGCreateTargetActor::TeardownBlueprintEvent

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateTargetActor.h, строка 53 · prototype

```
void UPCGCreateTargetActor::TeardownBlueprintEvent()
```

[Разбор связанной реализации](symbols-0567.md#sym-566696)

<a id="sym-576285"></a>

## UPCGCreateTargetActor::RefreshTemplateActor

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateTargetActor.h, строка 56 · prototype

```
void UPCGCreateTargetActor::RefreshTemplateActor()
```

[Разбор связанной реализации](symbols-0567.md#sym-566702)

<a id="sym-576286"></a>

## UPCGCreateTargetActor::SetTemplateActorClass

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateTargetActor.h, строка 109 · prototype

```
void UPCGCreateTargetActor::SetTemplateActorClass(const TSubclassOf<AActor> & InTemplateActorClass)
```

[Разбор связанной реализации](symbols-0567.md#sym-566704)

<a id="sym-576287"></a>

## UPCGCreateTargetActor::SetAllowTemplateActorEditing

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateTargetActor.h, строка 110 · prototype

```
void UPCGCreateTargetActor::SetAllowTemplateActorEditing(bool bInAllowTemplateActorEditing)
```

[Разбор связанной реализации](symbols-0567.md#sym-566705)

<a id="sym-576288"></a>

## UPCGCreateTargetActor::GetTemplateActorClass

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateTargetActor.h, строка 111 · function

```
const TSubclassOf<AActor> & UPCGCreateTargetActor::GetTemplateActorClass() const
```

Границы Ctags · строки 111–111

```
111 Возвращает TemplateActorClass
```

<a id="sym-576289"></a>

## UPCGCreateTargetActor::GetAllowTemplateActorEditing

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateTargetActor.h, строка 112 · function

```
bool UPCGCreateTargetActor::GetAllowTemplateActorEditing() const
```

AST · строки 112–112

```
112 Возвращает bAllowTemplateActorEditing
```

<a id="sym-576290"></a>

## FPCGCreateTargetActorElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateTargetActor.h, строка 129 · function

```
bool FPCGCreateTargetActorElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 129–129

```
129 Возвращает true
```

<a id="sym-576291"></a>

## FPCGCreateTargetActorElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateTargetActor.h, строка 130 · function

```
bool FPCGCreateTargetActorElement::IsCacheable(const UPCGSettings * Settings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 130–130

```
130 Возвращает false
```

<a id="sym-576292"></a>

## FPCGCreateTargetActorElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGCreateTargetActor.h, строка 131 · prototype

```
bool FPCGCreateTargetActorElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566706)

<a id="sym-576293"></a>

## UPCGCullPointsOutsideActorBoundsSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGCullPointsOutsideActorBounds.h, строка 27 · function

```
FName UPCGCullPointsOutsideActorBoundsSettings::GetDefaultNodeName() const
```

Возвращает результат TEXT с аргументами "CullPointsOutsideActorBounds". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает TEXT("CullPointsOutsideActorBounds")
```

<a id="sym-576294"></a>

## UPCGCullPointsOutsideActorBoundsSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGCullPointsOutsideActorBounds.h, строка 28 · prototype

```
FText UPCGCullPointsOutsideActorBoundsSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566708)

<a id="sym-576295"></a>

## UPCGCullPointsOutsideActorBoundsSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGCullPointsOutsideActorBounds.h, строка 29 · prototype

```
FText UPCGCullPointsOutsideActorBoundsSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566709)

<a id="sym-576296"></a>

## UPCGCullPointsOutsideActorBoundsSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGCullPointsOutsideActorBounds.h, строка 30 · function

```
EPCGSettingsType UPCGCullPointsOutsideActorBoundsSettings::GetType() const
```

AST · строки 30–30

```
30 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-576297"></a>

## UPCGCullPointsOutsideActorBoundsSettings::DisplayExecuteOnGPUSetting

Plugins/PCG/Source/PCG/Public/Elements/PCGCullPointsOutsideActorBounds.h, строка 31 · function

```
bool UPCGCullPointsOutsideActorBoundsSettings::DisplayExecuteOnGPUSetting() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-576298"></a>

## UPCGCullPointsOutsideActorBoundsSettings::CreateKernels

Plugins/PCG/Source/PCG/Public/Elements/PCGCullPointsOutsideActorBounds.h, строка 32 · prototype

```
void UPCGCullPointsOutsideActorBoundsSettings::CreateKernels(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,const UPCGNode * InNode,TArray<UPCGComputeKernel * > & OutKernels,TArray<FPCGKernelEdge> & OutEdges) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566710)

<a id="sym-576299"></a>

## UPCGCullPointsOutsideActorBoundsSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCullPointsOutsideActorBounds.h, строка 36 · prototype

```
TArray<FPCGPinProperties> UPCGCullPointsOutsideActorBoundsSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566711)

<a id="sym-576300"></a>

## UPCGCullPointsOutsideActorBoundsSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCullPointsOutsideActorBounds.h, строка 37 · prototype

```
TArray<FPCGPinProperties> UPCGCullPointsOutsideActorBoundsSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566712)

<a id="sym-576301"></a>

## UPCGCullPointsOutsideActorBoundsSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGCullPointsOutsideActorBounds.h, строка 38 · prototype

```
FPCGElementPtr UPCGCullPointsOutsideActorBoundsSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566713)

<a id="sym-576302"></a>

## FPCGCullPointsOutsideActorBoundsElement::GetDependenciesCrc

Plugins/PCG/Source/PCG/Public/Elements/PCGCullPointsOutsideActorBounds.h, строка 52 · prototype

```
void FPCGCullPointsOutsideActorBoundsElement::GetDependenciesCrc(const FPCGGetDependenciesCrcParams & InParams,FPCGCrc & OutCrc) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566720)

<a id="sym-576303"></a>

## FPCGCullPointsOutsideActorBoundsElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGCullPointsOutsideActorBounds.h, строка 55 · prototype

```
bool FPCGCullPointsOutsideActorBoundsElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566714)

<a id="sym-576304"></a>

## FPCGCullPointsOutsideActorBoundsElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGCullPointsOutsideActorBounds.h, строка 56 · function

```
EPCGElementExecutionLoopMode FPCGCullPointsOutsideActorBoundsElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 56–56

```
56 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-576305"></a>

## FPCGCullPointsOutsideActorBoundsElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGCullPointsOutsideActorBounds.h, строка 57 · function

```
bool FPCGCullPointsOutsideActorBoundsElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–57

```
57 Возвращает true
```

<a id="sym-576306"></a>

## UPCGDataFromActorSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 38 · function

```
FName UPCGDataFromActorSettings::GetDefaultNodeName() const
```

AST · строки 38–38

```
38 Возвращает FName(TEXT("GetActorData"))
```

<a id="sym-576307"></a>

## UPCGDataFromActorSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 39 · function

```
FText UPCGDataFromActorSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGDataFromActorSettings", "NodeTitle", "Get Actor Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает NSLOCTEXT("PCGDataFromActorSettings", "NodeTitle", "Get Actor Data")
```

<a id="sym-576308"></a>

## UPCGDataFromActorSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 40 · prototype

```
UE_API FText UPCGDataFromActorSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566725)

<a id="sym-576309"></a>

## UPCGDataFromActorSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 41 · function

```
EPCGSettingsType UPCGDataFromActorSettings::GetType() const
```

AST · строки 41–41

```
41 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-576310"></a>

## UPCGDataFromActorSettings::GetStaticTrackedKeys

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 42 · prototype

```
UE_API void UPCGDataFromActorSettings::GetStaticTrackedKeys(FPCGSelectionKeyToSettingsMap & OutKeysToSettings,TArray<TObjectPtr<const UPCGGraph>> & OutVisitedGraphs) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566723)

<a id="sym-576311"></a>

## UPCGDataFromActorSettings::CanDynamicallyTrackKeys

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 43 · function

```
bool UPCGDataFromActorSettings::CanDynamicallyTrackKeys() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-576312"></a>

## UPCGDataFromActorSettings::ApplyDeprecation

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 44 · prototype

```
UE_API void UPCGDataFromActorSettings::ApplyDeprecation(UPCGNode * InOutNode)
```

[Разбор связанной реализации](symbols-0567.md#sym-566724)

<a id="sym-576313"></a>

## UPCGDataFromActorSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 46 · function

```
bool UPCGDataFromActorSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-576314"></a>

## UPCGDataFromActorSettings::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 47 · prototype

```
UE_API FPCGDataTypeIdentifier UPCGDataFromActorSettings::GetCurrentPinTypesID(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566733)

<a id="sym-576315"></a>

## UPCGDataFromActorSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 49 · prototype

```
UE_API FString UPCGDataFromActorSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566731)

<a id="sym-576316"></a>

## UPCGDataFromActorSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 53 · prototype

```
UE_API EPCGChangeType UPCGDataFromActorSettings::GetChangeTypeForProperty(FPropertyChangedEvent & PropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566727)

<a id="sym-576317"></a>

## UPCGDataFromActorSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 55 · prototype

```
UE_API TArray<FPCGPinProperties> UPCGDataFromActorSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566734)

<a id="sym-576318"></a>

## UPCGDataFromActorSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 56 · prototype

```
UE_API TArray<FPCGPinProperties> UPCGDataFromActorSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566735)

<a id="sym-576319"></a>

## UPCGDataFromActorSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 58 · prototype

```
UE_API FPCGElementPtr UPCGDataFromActorSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566732)

<a id="sym-576320"></a>

## UPCGDataFromActorSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 63 · prototype

```
UE_API void UPCGDataFromActorSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0567.md#sym-566730)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-576321"></a>

## UPCGDataFromActorSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 65 · prototype

```
UE_API void UPCGDataFromActorSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0567.md#sym-566726)

<a id="sym-576322"></a>

## UPCGDataFromActorSettings::GetDataFilter

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 71 · function

```
EPCGDataType UPCGDataFromActorSettings::GetDataFilter() const
```

AST · строки 71–71

```
71 Возвращает EPCGDataType::Any
```

<a id="sym-576323"></a>

## UPCGDataFromActorSettings::GetDefaultActorSelectorClass

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 74 · prototype

```
UE_API TSubclassOf<AActor> UPCGDataFromActorSettings::GetDefaultActorSelectorClass() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566728)

Комментарий исходника

```
Override this to change the default value the selector will revert to when changing the actor selection type
```

<a id="sym-576324"></a>

## UPCGDataFromActorSettings::DisplayModeSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 79 · prototype

```
UE_API bool UPCGDataFromActorSettings::DisplayModeSettings() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566729)

<a id="sym-576325"></a>

## FPCGDataFromActorElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 166 · prototype

```
UE_API bool FPCGDataFromActorElement::IsCacheable(const UPCGSettings * InSettings) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566755)

<a id="sym-576326"></a>

## FPCGDataFromActorElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 167 · function

```
bool FPCGDataFromActorElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 167–167

```
167 Возвращает true
```

<a id="sym-576327"></a>

## FPCGDataFromActorElement::GetDependenciesCrc

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 168 · prototype

```
UE_API void FPCGDataFromActorElement::GetDependenciesCrc(const FPCGGetDependenciesCrcParams & InParams,FPCGCrc & OutCrc) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566756)

<a id="sym-576328"></a>

## FPCGDataFromActorElement::ShouldComputeFullOutputDataCrc

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 169 · function

```
bool FPCGDataFromActorElement::ShouldComputeFullOutputDataCrc(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 169–169

```
169 Возвращает true
```

<a id="sym-576329"></a>

## FPCGDataFromActorElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 172 · prototype

```
UE_API bool FPCGDataFromActorElement::PrepareDataInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566736)

<a id="sym-576330"></a>

## FPCGDataFromActorElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 173 · prototype

```
UE_API bool FPCGDataFromActorElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566737)

<a id="sym-576331"></a>

## FPCGDataFromActorElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 174 · function

```
bool FPCGDataFromActorElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 174–174

```
174 Возвращает true
```

<a id="sym-576332"></a>

## FPCGDataFromActorElement::GatherWaitTasks

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 175 · prototype

```
UE_API void FPCGDataFromActorElement::GatherWaitTasks(AActor * FoundActor,FPCGContext * InContext,TArray<FPCGTaskId> & OutWaitTasks) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566745)

<a id="sym-576333"></a>

## FPCGDataFromActorElement::ProcessActors

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 177 · prototype

```
UE_API void FPCGDataFromActorElement::ProcessActors(FPCGContext * Context,const UPCGDataFromActorSettings * Settings,const TArray<AActor * > & FoundActors,TArray<FPCGTaskId> & OutDynamicDependencies) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566746)

<a id="sym-576334"></a>

## FPCGDataFromActorElement::ProcessActors

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 178 · prototype

```
UE_API void FPCGDataFromActorElement::ProcessActors(FPCGContext * Context,const UPCGDataFromActorSettings * Settings,const TArray<AActor * > & FoundActors) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566747)

<a id="sym-576335"></a>

## FPCGDataFromActorElement::ProcessActor

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 179 · prototype

```
UE_API void FPCGDataFromActorElement::ProcessActor(FPCGContext * Context,const UPCGDataFromActorSettings * Settings,AActor * FoundActor) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566752)

<a id="sym-576336"></a>

## FPCGDataFromActorElement::MergeActorsIntoData

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 181 · prototype

```
UE_API void FPCGDataFromActorElement::MergeActorsIntoData(FPCGContext * Context,const UPCGDataFromActorSettings * Settings,const TArray<AActor * > & FoundActors) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566751)

<a id="sym-576337"></a>

## FPCGDataFromActorElement::CreateReferenceData

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromActor.h, строка 182 · prototype

```
UE_API void FPCGDataFromActorElement::CreateReferenceData(FPCGContext * Context,const UPCGDataFromActorSettings * Settings,const TArray<AActor * > & Actors) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566748)

<a id="sym-576338"></a>

## UPCGDataFromTool::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromTool.h, строка 23 · function

```
FName UPCGDataFromTool::GetDefaultNodeName() const
```

AST · строки 23–23

```
23 Возвращает FName(TEXT("GetToolData"))
```

<a id="sym-576339"></a>

## UPCGDataFromTool::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromTool.h, строка 24 · function

```
FText UPCGDataFromTool::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGDataFromTool", "NodeTitle", "Get Tool Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает NSLOCTEXT("PCGDataFromTool", "NodeTitle", "Get Tool Data")
```

<a id="sym-576340"></a>

## UPCGDataFromTool::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromTool.h, строка 25 · prototype

```
FText UPCGDataFromTool::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566758)

<a id="sym-576341"></a>

## UPCGDataFromTool::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromTool.h, строка 26 · function

```
EPCGSettingsType UPCGDataFromTool::GetType() const
```

AST · строки 26–26

```
26 Возвращает EPCGSettingsType::Generic
```

<a id="sym-576342"></a>

## UPCGDataFromTool::CanDynamicallyTrackKeys

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromTool.h, строка 27 · function

```
bool UPCGDataFromTool::CanDynamicallyTrackKeys() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-576343"></a>

## UPCGDataFromTool::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromTool.h, строка 28 · prototype

```
EPCGChangeType UPCGDataFromTool::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566759)

<a id="sym-576344"></a>

## UPCGDataFromTool::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromTool.h, строка 31 · prototype

```
FString UPCGDataFromTool::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566757)

<a id="sym-576345"></a>

## UPCGDataFromTool::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromTool.h, строка 34 · prototype

```
TArray<FPCGPinProperties> UPCGDataFromTool::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566761)

<a id="sym-576346"></a>

## UPCGDataFromTool::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromTool.h, строка 35 · prototype

```
TArray<FPCGPinProperties> UPCGDataFromTool::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566762)

<a id="sym-576347"></a>

## UPCGDataFromTool::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromTool.h, строка 36 · prototype

```
FPCGElementPtr UPCGDataFromTool::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566760)

<a id="sym-576348"></a>

## FPCGDataFromToolElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromTool.h, строка 55 · function

```
bool FPCGDataFromToolElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–55

```
55 Возвращает false
```

<a id="sym-576349"></a>

## FPCGDataFromToolElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromTool.h, строка 57 · function

```
bool FPCGDataFromToolElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–57

```
57 Возвращает true
```

<a id="sym-576350"></a>

## FPCGDataFromToolElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromTool.h, строка 58 · prototype

```
bool FPCGDataFromToolElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566763)

<a id="sym-576351"></a>

## FPCGDataFromToolElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGDataFromTool.h, строка 59 · function

```
bool FPCGDataFromToolElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-576352"></a>

## UPCGDataNumSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGDataNum.h, строка 18 · prototype

```
FName UPCGDataNumSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566764)

<a id="sym-576353"></a>

## UPCGDataNumSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGDataNum.h, строка 19 · prototype

```
FText UPCGDataNumSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566765)

<a id="sym-576354"></a>

## UPCGDataNumSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGDataNum.h, строка 20 · prototype

```
FText UPCGDataNumSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566766)

<a id="sym-576355"></a>

## UPCGDataNumSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGDataNum.h, строка 21 · function

```
EPCGSettingsType UPCGDataNumSettings::GetType() const
```

AST · строки 21–21

```
21 Возвращает EPCGSettingsType::Generic
```

<a id="sym-576356"></a>

## UPCGDataNumSettings::DisplayExecuteOnGPUSetting

Plugins/PCG/Source/PCG/Public/Elements/PCGDataNum.h, строка 22 · function

```
bool UPCGDataNumSettings::DisplayExecuteOnGPUSetting() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-576357"></a>

## UPCGDataNumSettings::CreateKernels

Plugins/PCG/Source/PCG/Public/Elements/PCGDataNum.h, строка 23 · prototype

```
void UPCGDataNumSettings::CreateKernels(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,const UPCGNode * InNode,TArray<UPCGComputeKernel * > & OutKernels,TArray<FPCGKernelEdge> & OutEdges) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566767)

<a id="sym-576358"></a>

## UPCGDataNumSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGDataNum.h, строка 27 · prototype

```
TArray<FPCGPinProperties> UPCGDataNumSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566768)

<a id="sym-576359"></a>

## UPCGDataNumSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGDataNum.h, строка 28 · prototype

```
FPCGElementPtr UPCGDataNumSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566769)

<a id="sym-576360"></a>

## FPCGDataNumElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGDataNum.h, строка 39 · prototype

```
bool FPCGDataNumElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566770)

<a id="sym-576361"></a>

## FPCGDataNumElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGDataNum.h, строка 40 · function

```
bool FPCGDataNumElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-576362"></a>

## FPCGDataNumElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/PCGDataNum.h, строка 41 · function

```
bool FPCGDataNumElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-576363"></a>

## UPCGDataTableRowToParamDataSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGDataTableRowToParamData.h, строка 20 · prototype

```
void UPCGDataTableRowToParamDataSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0567.md#sym-566776)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-576364"></a>

## UPCGDataTableRowToParamDataSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGDataTableRowToParamData.h, строка 25 · function

```
FName UPCGDataTableRowToParamDataSettings::GetDefaultNodeName() const
```

AST · строки 25–25

```
25 Возвращает FName(TEXT("DataTableRowToAttributeSet"))
```

<a id="sym-576365"></a>

## UPCGDataTableRowToParamDataSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGDataTableRowToParamData.h, строка 26 · function

```
FText UPCGDataTableRowToParamDataSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGDataTableRowToParamDataSettings", "NodeTitle", "Data Table Row To Attribute Set". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает NSLOCTEXT("PCGDataTableRowToParamDataSettings", "NodeTitle", "Data Table Row To Attribute Set")
```

<a id="sym-576366"></a>

## UPCGDataTableRowToParamDataSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGDataTableRowToParamData.h, строка 27 · function

```
EPCGSettingsType UPCGDataTableRowToParamDataSettings::GetType() const
```

AST · строки 27–27

```
27 Возвращает EPCGSettingsType::InputOutput
```

<a id="sym-576367"></a>

## UPCGDataTableRowToParamDataSettings::GetStaticTrackedKeys

Plugins/PCG/Source/PCG/Public/Elements/PCGDataTableRowToParamData.h, строка 28 · prototype

```
void UPCGDataTableRowToParamDataSettings::GetStaticTrackedKeys(FPCGSelectionKeyToSettingsMap & OutKeysToSettings,TArray<TObjectPtr<const UPCGGraph>> & OutVisitedGraphs) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566771)

<a id="sym-576368"></a>

## UPCGDataTableRowToParamDataSettings::CanDynamicallyTrackKeys

Plugins/PCG/Source/PCG/Public/Elements/PCGDataTableRowToParamData.h, строка 29 · function

```
bool UPCGDataTableRowToParamDataSettings::CanDynamicallyTrackKeys() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-576369"></a>

## UPCGDataTableRowToParamDataSettings::ApplyDeprecationBeforeUpdatePins

Plugins/PCG/Source/PCG/Public/Elements/PCGDataTableRowToParamData.h, строка 30 · prototype

```
void UPCGDataTableRowToParamDataSettings::ApplyDeprecationBeforeUpdatePins(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InputPins,TArray<TObjectPtr<UPCGPin>> & OutputPins)
```

[Разбор связанной реализации](symbols-0567.md#sym-566772)

<a id="sym-576370"></a>

## UPCGDataTableRowToParamDataSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGDataTableRowToParamData.h, строка 33 · prototype

```
FString UPCGDataTableRowToParamDataSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566777)

<a id="sym-576371"></a>

## UPCGDataTableRowToParamDataSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGDataTableRowToParamData.h, строка 35 · prototype

```
TArray<FPCGPinProperties> UPCGDataTableRowToParamDataSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566775)

<a id="sym-576372"></a>

## UPCGDataTableRowToParamDataSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGDataTableRowToParamData.h, строка 36 · prototype

```
TArray<FPCGPinProperties> UPCGDataTableRowToParamDataSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566774)

<a id="sym-576373"></a>

## UPCGDataTableRowToParamDataSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGDataTableRowToParamData.h, строка 58 · function

```
EPCGChangeType UPCGDataTableRowToParamDataSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 58–58

```
58 Возвращает Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic
```

<a id="sym-576374"></a>

## UPCGDataTableRowToParamDataSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGDataTableRowToParamData.h, строка 60 · prototype

```
FPCGElementPtr UPCGDataTableRowToParamDataSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566773)

<a id="sym-576375"></a>

## FPCGDataTableRowToParamData::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGDataTableRowToParamData.h, строка 69 · function

```
bool FPCGDataTableRowToParamData::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–69

```
69 Возвращает true
```

<a id="sym-576376"></a>

## FPCGDataTableRowToParamData::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGDataTableRowToParamData.h, строка 70 · function

```
bool FPCGDataTableRowToParamData::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–70

```
70 Возвращает false
```

<a id="sym-576377"></a>

## FPCGDataTableRowToParamData::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGDataTableRowToParamData.h, строка 73 · prototype

```
bool FPCGDataTableRowToParamData::PrepareDataInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566778)

<a id="sym-576378"></a>

## FPCGDataTableRowToParamData::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGDataTableRowToParamData.h, строка 74 · prototype

```
bool FPCGDataTableRowToParamData::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566779)

<a id="sym-576379"></a>

## UPCGDebugSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGDebugElement.h, строка 21 · function

```
FName UPCGDebugSettings::GetDefaultNodeName() const
```

AST · строки 21–21

```
21 Возвращает FName(TEXT("Debug"))
```

<a id="sym-576380"></a>

## UPCGDebugSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGDebugElement.h, строка 22 · function

```
FText UPCGDebugSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGDebugSettings", "NodeTitle", "Debug". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает NSLOCTEXT("PCGDebugSettings", "NodeTitle", "Debug")
```

<a id="sym-576381"></a>

## UPCGDebugSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGDebugElement.h, строка 23 · function

```
EPCGSettingsType UPCGDebugSettings::GetType() const
```

AST · строки 23–23

```
23 Возвращает EPCGSettingsType::Debug
```

<a id="sym-576382"></a>

## UPCGDebugSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGDebugElement.h, строка 28 · prototype

```
UE_API TArray<FPCGPinProperties> UPCGDebugSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566781)

<a id="sym-576383"></a>

## UPCGDebugSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGDebugElement.h, строка 29 · prototype

```
UE_API TArray<FPCGPinProperties> UPCGDebugSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566782)

<a id="sym-576384"></a>

## UPCGDebugSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGDebugElement.h, строка 31 · prototype

```
UE_API FPCGElementPtr UPCGDebugSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566780)

<a id="sym-576385"></a>

## FPCGDebugElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGDebugElement.h, строка 42 · function

```
bool FPCGDebugElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-576386"></a>

## FPCGDebugElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGDebugElement.h, строка 43 · function

```
bool FPCGDebugElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-576387"></a>

## FPCGDebugElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGDebugElement.h, строка 46 · prototype

```
bool FPCGDebugElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566783)

<a id="sym-576388"></a>

## FPCGDebugElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGDebugElement.h, строка 47 · function

```
bool FPCGDebugElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-576389"></a>

## UPCGDeleteAttributesSettings::UPCGDeleteAttributesSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteAttributesElement.h, строка 28 · prototype

```
UPCGDeleteAttributesSettings::UPCGDeleteAttributesSettings()
```

[Разбор связанной реализации](symbols-0567.md#sym-566784)

<a id="sym-576390"></a>

## UPCGDeleteAttributesSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteAttributesElement.h, строка 31 · prototype

```
void UPCGDeleteAttributesSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0567.md#sym-566785)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-576391"></a>

## UPCGDeleteAttributesSettings::ApplyDeprecation

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteAttributesElement.h, строка 36 · prototype

```
void UPCGDeleteAttributesSettings::ApplyDeprecation(UPCGNode * InOutNode)
```

[Разбор связанной реализации](symbols-0567.md#sym-566786)

<a id="sym-576392"></a>

## UPCGDeleteAttributesSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteAttributesElement.h, строка 38 · prototype

```
FName UPCGDeleteAttributesSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566787)

<a id="sym-576393"></a>

## UPCGDeleteAttributesSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteAttributesElement.h, строка 39 · prototype

```
FText UPCGDeleteAttributesSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566788)

<a id="sym-576394"></a>

## UPCGDeleteAttributesSettings::GetNodeTitleAliases

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteAttributesElement.h, строка 40 · prototype

```
TArray<FText> UPCGDeleteAttributesSettings::GetNodeTitleAliases() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566789)

<a id="sym-576395"></a>

## UPCGDeleteAttributesSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteAttributesElement.h, строка 41 · function

```
EPCGSettingsType UPCGDeleteAttributesSettings::GetType() const
```

AST · строки 41–41

```
41 Возвращает EPCGSettingsType::Metadata
```

<a id="sym-576396"></a>

## UPCGDeleteAttributesSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteAttributesElement.h, строка 44 · function

```
bool UPCGDeleteAttributesSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-576397"></a>

## UPCGDeleteAttributesSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteAttributesElement.h, строка 45 · prototype

```
FString UPCGDeleteAttributesSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566790)

<a id="sym-576398"></a>

## UPCGDeleteAttributesSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteAttributesElement.h, строка 49 · function

```
EPCGChangeType UPCGDeleteAttributesSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 49–49

```
49 Возвращает Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic
```

<a id="sym-576399"></a>

## UPCGDeleteAttributesSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteAttributesElement.h, строка 51 · prototype

```
TArray<FPCGPinProperties> UPCGDeleteAttributesSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566791)

<a id="sym-576400"></a>

## UPCGDeleteAttributesSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteAttributesElement.h, строка 52 · prototype

```
FPCGElementPtr UPCGDeleteAttributesSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566792)

<a id="sym-576401"></a>

## FPCGDeleteAttributesElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteAttributesElement.h, строка 88 · prototype

```
bool FPCGDeleteAttributesElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566793)

<a id="sym-576402"></a>

## FPCGDeleteAttributesElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteAttributesElement.h, строка 89 · function

```
EPCGElementExecutionLoopMode FPCGDeleteAttributesElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 89–89

```
89 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-576403"></a>

## FPCGDeleteAttributesElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteAttributesElement.h, строка 90 · function

```
bool FPCGDeleteAttributesElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 90–90

```
90 Возвращает true
```

<a id="sym-576404"></a>

## UPCGDeleteTagsSettings::ApplyDeprecation

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteTags.h, строка 25 · prototype

```
void UPCGDeleteTagsSettings::ApplyDeprecation(UPCGNode * InOutNode)
```

[Разбор связанной реализации](symbols-0567.md#sym-566794)

<a id="sym-576405"></a>

## UPCGDeleteTagsSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteTags.h, строка 27 · prototype

```
FName UPCGDeleteTagsSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566795)

<a id="sym-576406"></a>

## UPCGDeleteTagsSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteTags.h, строка 28 · prototype

```
FText UPCGDeleteTagsSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566796)

<a id="sym-576407"></a>

## UPCGDeleteTagsSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteTags.h, строка 29 · function

```
EPCGSettingsType UPCGDeleteTagsSettings::GetType() const
```

AST · строки 29–29

```
29 Возвращает EPCGSettingsType::Generic
```

<a id="sym-576408"></a>

## UPCGDeleteTagsSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteTags.h, строка 32 · function

```
bool UPCGDeleteTagsSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-576409"></a>

## UPCGDeleteTagsSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteTags.h, строка 33 · prototype

```
FString UPCGDeleteTagsSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566797)

<a id="sym-576410"></a>

## UPCGDeleteTagsSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteTags.h, строка 37 · function

```
EPCGChangeType UPCGDeleteTagsSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 37–37

```
37 Возвращает Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic
```

<a id="sym-576411"></a>

## UPCGDeleteTagsSettings::IsGPUFriendly

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteTags.h, строка 38 · function

```
bool UPCGDeleteTagsSettings::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-576412"></a>

## UPCGDeleteTagsSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteTags.h, строка 40 · prototype

```
TArray<FPCGPinProperties> UPCGDeleteTagsSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566798)

<a id="sym-576413"></a>

## UPCGDeleteTagsSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteTags.h, строка 41 · prototype

```
FPCGElementPtr UPCGDeleteTagsSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566799)

<a id="sym-576414"></a>

## FPCGDeleteTagsElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteTags.h, строка 64 · prototype

```
bool FPCGDeleteTagsElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566800)

<a id="sym-576415"></a>

## FPCGDeleteTagsElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteTags.h, строка 65 · function

```
EPCGElementExecutionLoopMode FPCGDeleteTagsElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 65–65

```
65 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-576416"></a>

## FPCGDeleteTagsElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteTags.h, строка 66 · function

```
bool FPCGDeleteTagsElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–66

```
66 Возвращает true
```

<a id="sym-576417"></a>

## FPCGDeleteTagsElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/PCGDeleteTags.h, строка 67 · function

```
bool FPCGDeleteTagsElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–67

```
67 Возвращает true
```

<a id="sym-576418"></a>

## UPCGDensityFilterSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGDensityFilter.h, строка 17 · function

```
FName UPCGDensityFilterSettings::GetDefaultNodeName() const
```

AST · строки 17–17

```
17 Возвращает FName(TEXT("DensityFilter"))
```

<a id="sym-576419"></a>

## UPCGDensityFilterSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGDensityFilter.h, строка 18 · function

```
FText UPCGDensityFilterSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGDensityFilterSettings", "NodeTitle", "Density Filter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("PCGDensityFilterSettings", "NodeTitle", "Density Filter")
```

<a id="sym-576420"></a>

## UPCGDensityFilterSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGDensityFilter.h, строка 19 · function

```
EPCGSettingsType UPCGDensityFilterSettings::GetType() const
```

AST · строки 19–19

```
19 Возвращает EPCGSettingsType::Filter
```

<a id="sym-576421"></a>

## UPCGDensityFilterSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGDensityFilter.h, строка 24 · function

```
TArray<FPCGPinProperties> UPCGDensityFilterSettings::InputPinProperties() const
```

Возвращает результат Super::DefaultPointInputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает Super::DefaultPointInputPinProperties()
```

<a id="sym-576422"></a>

## UPCGDensityFilterSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGDensityFilter.h, строка 25 · function

```
TArray<FPCGPinProperties> UPCGDensityFilterSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-576423"></a>

## UPCGDensityFilterSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGDensityFilter.h, строка 26 · prototype

```
FPCGElementPtr UPCGDensityFilterSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566804)

<a id="sym-576424"></a>

## FPCGDensityFilterElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGDensityFilter.h, строка 57 · prototype

```
bool FPCGDensityFilterElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566805)

<a id="sym-576425"></a>

## FPCGDensityFilterElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGDensityFilter.h, строка 58 · function

```
EPCGElementExecutionLoopMode FPCGDensityFilterElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 58–58

```
58 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-576426"></a>

## FPCGDensityFilterElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGDensityFilter.h, строка 59 · function

```
bool FPCGDensityFilterElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-576427"></a>

## UPCGDensityRemapSettings::UPCGDensityRemapSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGDensityRemapElement.h, строка 16 · prototype

```
UPCGDensityRemapSettings::UPCGDensityRemapSettings()
```

[Разбор связанной реализации](symbols-0567.md#sym-566811)

<a id="sym-576428"></a>

## UPCGDensityRemapSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGDensityRemapElement.h, строка 20 · function

```
FName UPCGDensityRemapSettings::GetDefaultNodeName() const
```

AST · строки 20–20

```
20 Возвращает FName(TEXT("DensityRemap"))
```

<a id="sym-576429"></a>

## UPCGDensityRemapSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGDensityRemapElement.h, строка 21 · function

```
FText UPCGDensityRemapSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGDensityRemapSettings", "NodeTitle", "Density Remap". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает NSLOCTEXT("PCGDensityRemapSettings", "NodeTitle", "Density Remap")
```

<a id="sym-576430"></a>

## UPCGDensityRemapSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGDensityRemapElement.h, строка 22 · function

```
EPCGSettingsType UPCGDensityRemapSettings::GetType() const
```

AST · строки 22–22

```
22 Возвращает EPCGSettingsType::Density
```

<a id="sym-576431"></a>

## UPCGDensityRemapSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGDensityRemapElement.h, строка 26 · function

```
TArray<FPCGPinProperties> UPCGDensityRemapSettings::InputPinProperties() const
```

Возвращает результат Super::DefaultPointInputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает Super::DefaultPointInputPinProperties()
```

<a id="sym-576432"></a>

## UPCGDensityRemapSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGDensityRemapElement.h, строка 27 · function

```
TArray<FPCGPinProperties> UPCGDensityRemapSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-576433"></a>

## UPCGDensityRemapSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGDensityRemapElement.h, строка 28 · prototype

```
FPCGElementPtr UPCGDensityRemapSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566812)

<a id="sym-576434"></a>

## FPCGDensityRemapElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGDensityRemapElement.h, строка 54 · prototype

```
bool FPCGDensityRemapElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566814)

<a id="sym-576435"></a>

## FPCGDensityRemapElement::GetPropertiesToAllocate

Plugins/PCG/Source/PCG/Public/Elements/PCGDensityRemapElement.h, строка 55 · prototype

```
EPCGPointNativeProperties FPCGDensityRemapElement::GetPropertiesToAllocate(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566813)

<a id="sym-576436"></a>

## FPCGDensityRemapElement::ShouldCopyPoints

Plugins/PCG/Source/PCG/Public/Elements/PCGDensityRemapElement.h, строка 56 · function

```
bool FPCGDensityRemapElement::ShouldCopyPoints() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-576437"></a>

## FPCGDensityRemapElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGDensityRemapElement.h, строка 57 · function

```
bool FPCGDensityRemapElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–57

```
57 Возвращает true
```

<a id="sym-576438"></a>

## UPCGDifferenceSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGDifferenceElement.h, строка 24 · function

```
FName UPCGDifferenceSettings::GetDefaultNodeName() const
```

AST · строки 24–24

```
24 Возвращает FName(TEXT("Difference"))
```

<a id="sym-576439"></a>

## UPCGDifferenceSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGDifferenceElement.h, строка 25 · function

```
FText UPCGDifferenceSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGDifferenceSettings", "NodeTitle", "Difference". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает NSLOCTEXT("PCGDifferenceSettings", "NodeTitle", "Difference")
```

<a id="sym-576440"></a>

## UPCGDifferenceSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGDifferenceElement.h, строка 26 · prototype

```
FText UPCGDifferenceSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566816)

<a id="sym-576441"></a>

## UPCGDifferenceSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGDifferenceElement.h, строка 27 · function

```
EPCGSettingsType UPCGDifferenceSettings::GetType() const
```

AST · строки 27–27

```
27 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-576442"></a>

## UPCGDifferenceSettings::ApplyStructuralDeprecation

Plugins/PCG/Source/PCG/Public/Elements/PCGDifferenceElement.h, строка 28 · prototype

```
void UPCGDifferenceSettings::ApplyStructuralDeprecation(UPCGNode * InOutNode)
```

[Разбор связанной реализации](symbols-0567.md#sym-566817)

<a id="sym-576443"></a>

## UPCGDifferenceSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGDifferenceElement.h, строка 30 · prototype

```
FString UPCGDifferenceSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566818)

<a id="sym-576444"></a>

## UPCGDifferenceSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGDifferenceElement.h, строка 33 · prototype

```
TArray<FPCGPinProperties> UPCGDifferenceSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566819)

<a id="sym-576445"></a>

## UPCGDifferenceSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGDifferenceElement.h, строка 34 · prototype

```
TArray<FPCGPinProperties> UPCGDifferenceSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566820)

<a id="sym-576446"></a>

## UPCGDifferenceSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGDifferenceElement.h, строка 35 · prototype

```
FPCGElementPtr UPCGDifferenceSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566821)

<a id="sym-576447"></a>

## FPCGDifferenceElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGDifferenceElement.h, строка 62 · prototype

```
bool FPCGDifferenceElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566822)

<a id="sym-576448"></a>

## FPCGDifferenceElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGDifferenceElement.h, строка 63 · function

```
EPCGElementExecutionLoopMode FPCGDifferenceElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 63–63

```
63 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-576449"></a>

## FPCGDifferenceElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGDifferenceElement.h, строка 64 · function

```
bool FPCGDifferenceElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–64

```
64 Возвращает true
```

<a id="sym-576450"></a>

## UPCGDistanceSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGDistance.h, строка 38 · function

```
FName UPCGDistanceSettings::GetDefaultNodeName() const
```

AST · строки 38–38

```
38 Возвращает FName(TEXT("Distance"))
```

<a id="sym-576451"></a>

## UPCGDistanceSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGDistance.h, строка 39 · function

```
FText UPCGDistanceSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGDistanceSettings", "NodeTitle", "Distance". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает NSLOCTEXT("PCGDistanceSettings", "NodeTitle", "Distance")
```

<a id="sym-576452"></a>

## UPCGDistanceSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGDistance.h, строка 40 · prototype

```
FText UPCGDistanceSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566824)

<a id="sym-576453"></a>

## UPCGDistanceSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGDistance.h, строка 41 · function

```
EPCGSettingsType UPCGDistanceSettings::GetType() const
```

AST · строки 41–41

```
41 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-576454"></a>

## UPCGDistanceSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGDistance.h, строка 45 · prototype

```
TArray<FPCGPinProperties> UPCGDistanceSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566825)

<a id="sym-576455"></a>

## UPCGDistanceSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGDistance.h, строка 46 · prototype

```
TArray<FPCGPinProperties> UPCGDistanceSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566826)

<a id="sym-576456"></a>

## UPCGDistanceSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGDistance.h, строка 47 · prototype

```
FPCGElementPtr UPCGDistanceSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566827)

<a id="sym-576457"></a>

## UPCGDistanceSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGDistance.h, строка 49 · prototype

```
EPCGChangeType UPCGDistanceSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566828)

<a id="sym-576458"></a>

## UPCGDistanceSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGDistance.h, строка 55 · prototype

```
void UPCGDistanceSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0567.md#sym-566829)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-576459"></a>

## FPCGDistanceElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGDistance.h, строка 99 · prototype

```
bool FPCGDistanceElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566831)

<a id="sym-576460"></a>

## FPCGDistanceElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGDistance.h, строка 100 · prototype

```
EPCGElementExecutionLoopMode FPCGDistanceElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566830)

<a id="sym-576461"></a>

## FPCGDistanceElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGDistance.h, строка 101 · function

```
bool FPCGDistanceElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 101–101

```
101 Возвращает true
```

<a id="sym-576462"></a>

## UPCGDownloadFromGPUSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGDownloadFromGPU.h, строка 18 · function

```
FName UPCGDownloadFromGPUSettings::GetDefaultNodeName() const
```

AST · строки 18–18

```
18 Возвращает FName(TEXT("DownloadFromGPU"))
```

<a id="sym-576463"></a>

## UPCGDownloadFromGPUSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGDownloadFromGPU.h, строка 19 · function

```
FText UPCGDownloadFromGPUSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGDownloadFromGPUElement", "NodeTitle", "Download From GPU". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("PCGDownloadFromGPUElement", "NodeTitle", "Download From GPU")
```

<a id="sym-576464"></a>

## UPCGDownloadFromGPUSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGDownloadFromGPU.h, строка 20 · function

```
FText UPCGDownloadFromGPUSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGDownloadFromGPUElement", "NodeTooltip", "Forces a readback of any GPU-resident input data to the CPU. Passthrough for data already on the CPU.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает NSLOCTEXT("PCGDownloadFromGPUElement", "NodeTooltip", "Forces a readback of any GPU-resident input data to the CPU. Passthrough for data already on the CPU.")
```

<a id="sym-576465"></a>

## UPCGDownloadFromGPUSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGDownloadFromGPU.h, строка 21 · function

```
EPCGSettingsType UPCGDownloadFromGPUSettings::GetType() const
```

AST · строки 21–21

```
21 Возвращает EPCGSettingsType::GPU
```

<a id="sym-576466"></a>

## UPCGDownloadFromGPUSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGDownloadFromGPU.h, строка 23 · function

```
bool UPCGDownloadFromGPUSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-576467"></a>

## UPCGDownloadFromGPUSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGDownloadFromGPU.h, строка 26 · prototype

```
TArray<FPCGPinProperties> UPCGDownloadFromGPUSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566838)

<a id="sym-576468"></a>

## UPCGDownloadFromGPUSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGDownloadFromGPU.h, строка 27 · prototype

```
FPCGElementPtr UPCGDownloadFromGPUSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566839)

<a id="sym-576469"></a>

## FPCGDownloadFromGPUElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGDownloadFromGPU.h, строка 34 · prototype

```
bool FPCGDownloadFromGPUElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566840)

<a id="sym-576470"></a>

## FPCGDownloadFromGPUElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGDownloadFromGPU.h, строка 35 · function

```
bool FPCGDownloadFromGPUElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-576471"></a>

## FPCGDownloadFromGPUElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/PCGDownloadFromGPU.h, строка 36 · function

```
bool FPCGDownloadFromGPUElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-576472"></a>

## UPCGDuplicatePointSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGDuplicatePoint.h, строка 20 · function

```
FName UPCGDuplicatePointSettings::GetDefaultNodeName() const
```

AST · строки 20–20

```
20 Возвращает FName(TEXT("DuplicatePoint"))
```

<a id="sym-576473"></a>

## UPCGDuplicatePointSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGDuplicatePoint.h, строка 21 · function

```
FText UPCGDuplicatePointSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGDuplicatePointElement", "NodeTitle", "Duplicate Point". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает NSLOCTEXT("PCGDuplicatePointElement", "NodeTitle", "Duplicate Point")
```

<a id="sym-576474"></a>

## UPCGDuplicatePointSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGDuplicatePoint.h, строка 22 · function

```
FText UPCGDuplicatePointSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGDuplicatePointElement", "NodeTooltip", "Creates duplicates of each point with optional transform offsets.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает NSLOCTEXT("PCGDuplicatePointElement", "NodeTooltip", "Creates duplicates of each point with optional transform offsets.")
```

<a id="sym-576475"></a>

## UPCGDuplicatePointSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGDuplicatePoint.h, строка 23 · function

```
EPCGSettingsType UPCGDuplicatePointSettings::GetType() const
```

AST · строки 23–23

```
23 Возвращает EPCGSettingsType::PointOps
```

<a id="sym-576476"></a>

## UPCGDuplicatePointSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGDuplicatePoint.h, строка 28 · function

```
TArray<FPCGPinProperties> UPCGDuplicatePointSettings::InputPinProperties() const
```

Возвращает результат Super::DefaultPointInputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает Super::DefaultPointInputPinProperties()
```

<a id="sym-576477"></a>

## UPCGDuplicatePointSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGDuplicatePoint.h, строка 29 · function

```
TArray<FPCGPinProperties> UPCGDuplicatePointSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-576478"></a>

## UPCGDuplicatePointSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGDuplicatePoint.h, строка 30 · prototype

```
FPCGElementPtr UPCGDuplicatePointSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566850)

<a id="sym-576479"></a>

## FPCGDuplicatePointElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGDuplicatePoint.h, строка 58 · prototype

```
bool FPCGDuplicatePointElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566851)

<a id="sym-576480"></a>

## FPCGDuplicatePointElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGDuplicatePoint.h, строка 59 · function

```
EPCGElementExecutionLoopMode FPCGDuplicatePointElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 59–59

```
59 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-576481"></a>

## FPCGDuplicatePointElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGDuplicatePoint.h, строка 60 · function

```
bool FPCGDuplicatePointElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–60

```
60 Возвращает true
```

<a id="sym-576482"></a>

## UPCGEditPointsSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGEditPoints.h, строка 21 · function

```
FName UPCGEditPointsSettings::GetDefaultNodeName() const
```

AST · строки 21–21

```
21 Возвращает FName(TEXT("EditPoints"))
```

<a id="sym-576483"></a>

## UPCGEditPointsSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGEditPoints.h, строка 22 · function

```
FText UPCGEditPointsSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGEditPointsElement", "NodeTitle", "Edit Points". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает NSLOCTEXT("PCGEditPointsElement", "NodeTitle", "Edit Points")
```

<a id="sym-576484"></a>

## UPCGEditPointsSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGEditPoints.h, строка 23 · function

```
FText UPCGEditPointsSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGEditPointsElement", "NodeTooltip", "Pass-through node that allows interactive editing of incoming points.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает NSLOCTEXT("PCGEditPointsElement", "NodeTooltip", "Pass-through node that allows interactive editing of incoming points.")
```

<a id="sym-576485"></a>

## UPCGEditPointsSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGEditPoints.h, строка 24 · function

```
EPCGSettingsType UPCGEditPointsSettings::GetType() const
```

AST · строки 24–24

```
24 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-576486"></a>

## UPCGEditPointsSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGEditPoints.h, строка 28 · function

```
TArray<FPCGPinProperties> UPCGEditPointsSettings::InputPinProperties() const
```

Возвращает результат Super::DefaultPointInputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает Super::DefaultPointInputPinProperties()
```

<a id="sym-576487"></a>

## UPCGEditPointsSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGEditPoints.h, строка 29 · function

```
TArray<FPCGPinProperties> UPCGEditPointsSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-576488"></a>

## UPCGEditPointsSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGEditPoints.h, строка 30 · prototype

```
FPCGElementPtr UPCGEditPointsSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566855)

<a id="sym-576489"></a>

## FPCGEditPointsElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGEditPoints.h, строка 37 · function

```
bool FPCGEditPointsElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-576490"></a>

## FPCGEditPointsElement::ShouldComputeFullOutputDataCrc

Plugins/PCG/Source/PCG/Public/Elements/PCGEditPoints.h, строка 38 · function

```
bool FPCGEditPointsElement::ShouldComputeFullOutputDataCrc(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-576491"></a>

## FPCGEditPointsElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGEditPoints.h, строка 41 · prototype

```
bool FPCGEditPointsElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566856)

<a id="sym-576492"></a>

## FPCGEditPointsElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGEditPoints.h, строка 42 · function

```
bool FPCGEditPointsElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-576493"></a>

## UPCGElevationIsolinesSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGElevationIsolines.h, строка 21 · prototype

```
FName UPCGElevationIsolinesSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566857)

<a id="sym-576494"></a>

## UPCGElevationIsolinesSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGElevationIsolines.h, строка 22 · prototype

```
FText UPCGElevationIsolinesSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566858)

<a id="sym-576495"></a>

## UPCGElevationIsolinesSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGElevationIsolines.h, строка 23 · function

```
EPCGSettingsType UPCGElevationIsolinesSettings::GetType() const
```

AST · строки 23–23

```
23 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-576496"></a>

## UPCGElevationIsolinesSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGElevationIsolines.h, строка 27 · prototype

```
TArray<FPCGPinProperties> UPCGElevationIsolinesSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566860)

<a id="sym-576497"></a>

## UPCGElevationIsolinesSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGElevationIsolines.h, строка 28 · prototype

```
TArray<FPCGPinProperties> UPCGElevationIsolinesSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566861)

<a id="sym-576498"></a>

## UPCGElevationIsolinesSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGElevationIsolines.h, строка 29 · prototype

```
FPCGElementPtr UPCGElevationIsolinesSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566859)

<a id="sym-576499"></a>

## FPCGElevationIsolinesElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGElevationIsolines.h, строка 69 · prototype

```
bool FPCGElevationIsolinesElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566862)

<a id="sym-576500"></a>

## FPCGElevationIsolinesElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGElevationIsolines.h, строка 70 · function

```
bool FPCGElevationIsolinesElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–70

```
70 Возвращает true
```

<a id="sym-576501"></a>

## FPCGElevationIsolinesElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGElevationIsolines.h, строка 71 · function

```
EPCGElementExecutionLoopMode FPCGElevationIsolinesElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 71–71

```
71 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-576502"></a>

## FPCGContextBlueprintScope::FPCGContextBlueprintScope

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 21 · prototype

```
FPCGContextBlueprintScope::FPCGContextBlueprintScope(FPCGContext * InContext)
```

[Разбор связанной реализации](symbols-0567.md#sym-566869)

<a id="sym-576503"></a>

## FPCGContextBlueprintScope::~FPCGContextBlueprintScope

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 22 · prototype

```
FPCGContextBlueprintScope::~FPCGContextBlueprintScope()
```

[Разбор связанной реализации](symbols-0567.md#sym-566870)

<a id="sym-576504"></a>

## UPCGBlueprintSettings::UPCGBlueprintSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 37 · prototype

```
UPCGBlueprintSettings::UPCGBlueprintSettings()
```

[Разбор связанной реализации](symbols-0567.md#sym-566871)

<a id="sym-576505"></a>

## UPCGBlueprintSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 43 · function

```
FName UPCGBlueprintSettings::GetDefaultNodeName() const
```

AST · строки 43–43

```
43 Возвращает FName(TEXT("ExecuteBlueprint"))
```

<a id="sym-576506"></a>

## UPCGBlueprintSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 44 · function

```
FText UPCGBlueprintSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGBlueprintSettings", "NodeTitle", "Execute Blueprint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает NSLOCTEXT("PCGBlueprintSettings", "NodeTitle", "Execute Blueprint")
```

<a id="sym-576507"></a>

## UPCGBlueprintSettings::GetNodeTitleColor

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 45 · prototype

```
FLinearColor UPCGBlueprintSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566887)

<a id="sym-576508"></a>

## UPCGBlueprintSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 46 · prototype

```
EPCGSettingsType UPCGBlueprintSettings::GetType() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566888)

<a id="sym-576509"></a>

## UPCGBlueprintSettings::GetStaticTrackedKeys

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 47 · prototype

```
void UPCGBlueprintSettings::GetStaticTrackedKeys(FPCGSelectionKeyToSettingsMap & OutKeysToSettings,TArray<TObjectPtr<const UPCGGraph>> & OutVisitedGraphs) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566889)

<a id="sym-576510"></a>

## UPCGBlueprintSettings::GetJumpTargetForDoubleClick

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 48 · prototype

```
UObject * UPCGBlueprintSettings::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566890)

<a id="sym-576511"></a>

## UPCGBlueprintSettings::ApplyDeprecationBeforeUpdatePins

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 49 · prototype

```
void UPCGBlueprintSettings::ApplyDeprecationBeforeUpdatePins(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InputPins,TArray<TObjectPtr<UPCGPin>> & OutputPins)
```

[Разбор связанной реализации](symbols-0567.md#sym-566891)

<a id="sym-576512"></a>

## UPCGBlueprintSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 50 · prototype

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGBlueprintSettings::GetPreconfiguredInfo() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566892)

<a id="sym-576513"></a>

## UPCGBlueprintSettings::OnlyExposePreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 51 · prototype

```
bool UPCGBlueprintSettings::OnlyExposePreconfiguredSettings() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566893)

<a id="sym-576514"></a>

## UPCGBlueprintSettings::UseSeed

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 53 · function

```
bool UPCGBlueprintSettings::UseSeed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-576515"></a>

## UPCGBlueprintSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 54 · prototype

```
bool UPCGBlueprintSettings::HasDynamicPins() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566885)

<a id="sym-576516"></a>

## UPCGBlueprintSettings::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 55 · prototype

```
FPCGDataTypeIdentifier UPCGBlueprintSettings::GetCurrentPinTypesID(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566886)

<a id="sym-576517"></a>

## UPCGBlueprintSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 57 · prototype

```
void UPCGBlueprintSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & InPreconfiguredsInfo)
```

[Разбор связанной реализации](symbols-0567.md#sym-566894)

<a id="sym-576518"></a>

## UPCGBlueprintSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 58 · prototype

```
FString UPCGBlueprintSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566895)

<a id="sym-576519"></a>

## UPCGBlueprintSettings::HasFlippedTitleLines

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 59 · function

```
bool UPCGBlueprintSettings::HasFlippedTitleLines() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-576520"></a>

## UPCGBlueprintSettings::CanCullTaskIfUnwired

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 61 · function

```
bool UPCGBlueprintSettings::CanCullTaskIfUnwired() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–61

```
61 Возвращает false
```

<a id="sym-576521"></a>

## UPCGBlueprintSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 62 · prototype

```
TArray<FPCGPinProperties> UPCGBlueprintSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566896)

<a id="sym-576522"></a>

## UPCGBlueprintSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 63 · prototype

```
TArray<FPCGPinProperties> UPCGBlueprintSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566897)

<a id="sym-576523"></a>

## UPCGBlueprintSettings::HasOverridableParams

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 66 · function

```
bool UPCGBlueprintSettings::HasOverridableParams() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–66

```
66 Возвращает true
```

<a id="sym-576524"></a>

## UPCGBlueprintSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 68 · prototype

```
FPCGElementPtr UPCGBlueprintSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566898)

<a id="sym-576525"></a>

## UPCGBlueprintSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 70 · function

```
EPCGChangeType UPCGBlueprintSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 70–70

```
70 Возвращает Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic
```

<a id="sym-576526"></a>

## UPCGBlueprintSettings::GatherOverridableParams

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 71 · prototype

```
TArray<FPCGSettingsOverridableParam> UPCGBlueprintSettings::GatherOverridableParams() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566899)

<a id="sym-576527"></a>

## UPCGBlueprintSettings::FixingOverridableParamPropertyClass

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 73 · prototype

```
void UPCGBlueprintSettings::FixingOverridableParamPropertyClass(FPCGSettingsOverridableParam & Param) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566901)

<a id="sym-576528"></a>

## UPCGBlueprintSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 78 · prototype

```
void UPCGBlueprintSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0567.md#sym-566876)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-576529"></a>

## UPCGBlueprintSettings::BeginDestroy

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 79 · prototype

```
void UPCGBlueprintSettings::BeginDestroy()
```

[Разбор связанной реализации](symbols-0567.md#sym-566877)

<a id="sym-576530"></a>

## UPCGBlueprintSettings::PreEditChange

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 81 · prototype

```
void UPCGBlueprintSettings::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0567.md#sym-566878)

<a id="sym-576531"></a>

## UPCGBlueprintSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 82 · prototype

```
void UPCGBlueprintSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0567.md#sym-566879)

<a id="sym-576532"></a>

## UPCGBlueprintSettings::SetElementType

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 88 · prototype

```
void UPCGBlueprintSettings::SetElementType(TSubclassOf<UPCGBlueprintElement> InElementType,UPCGBlueprintElement * & ElementInstance)
```

[Разбор связанной реализации](symbols-0567.md#sym-566882)

Комментарий исходника

```
Deprecated: use SetBlueprintElementType instead.
```

<a id="sym-576533"></a>

## UPCGBlueprintSettings::SetBlueprintElementType

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 91 · prototype

```
void UPCGBlueprintSettings::SetBlueprintElementType(TSubclassOf<UPCGBlueprintBaseElement> InElementType,UPCGBlueprintBaseElement * & ElementInstance)
```

[Разбор связанной реализации](symbols-0567.md#sym-566883)

<a id="sym-576534"></a>

## UPCGBlueprintSettings::GetElementType

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 94 · function

```
TSubclassOf<UPCGBlueprintBaseElement> UPCGBlueprintSettings::GetElementType() const
```

AST · строки 94–94

```
94 Возвращает BlueprintElementType
```

<a id="sym-576535"></a>

## UPCGBlueprintSettings::GetElementInstance

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 98 · function

```
TObjectPtr<UPCGBlueprintBaseElement> UPCGBlueprintSettings::GetElementInstance() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 98–98

```
98 Возвращает nullptr
```

<a id="sym-576536"></a>

## UPCGBlueprintSettings::GetElementObject

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 100 · function

```
TObjectPtr<UPCGBlueprintBaseElement> UPCGBlueprintSettings::GetElementObject() const
```

AST · строки 100–100

```
100 Возвращает BlueprintElementInstance
```

<a id="sym-576537"></a>

## UPCGBlueprintSettings::OnBlueprintChanged

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 122 · function

```
void UPCGBlueprintSettings::OnBlueprintChanged(UBlueprint * InBlueprint)
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-576538"></a>

## UPCGBlueprintSettings::OnBlueprintElementChanged

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 124 · prototype

```
void UPCGBlueprintSettings::OnBlueprintElementChanged(UPCGBlueprintBaseElement * InElement)
```

[Разбор связанной реализации](symbols-0567.md#sym-566881)

<a id="sym-576539"></a>

## UPCGBlueprintSettings::OnObjectsReplaced

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 125 · prototype

```
void UPCGBlueprintSettings::OnObjectsReplaced(const TMap<UObject *,UObject * > & InOldToNewInstances)
```

[Разбор связанной реализации](symbols-0567.md#sym-566880)

<a id="sym-576540"></a>

## UPCGBlueprintSettings::RefreshBlueprintElement

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 128 · prototype

```
void UPCGBlueprintSettings::RefreshBlueprintElement()
```

[Разбор связанной реализации](symbols-0567.md#sym-566884)

<a id="sym-576541"></a>

## UPCGBlueprintSettings::SetupBlueprintEvent

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 129 · prototype

```
void UPCGBlueprintSettings::SetupBlueprintEvent()
```

[Разбор связанной реализации](symbols-0567.md#sym-566872)

<a id="sym-576542"></a>

## UPCGBlueprintSettings::TeardownBlueprintEvent

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 130 · prototype

```
void UPCGBlueprintSettings::TeardownBlueprintEvent()
```

[Разбор связанной реализации](symbols-0567.md#sym-566873)

<a id="sym-576543"></a>

## UPCGBlueprintSettings::SetupBlueprintElementEvent

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 131 · prototype

```
void UPCGBlueprintSettings::SetupBlueprintElementEvent()
```

[Разбор связанной реализации](symbols-0567.md#sym-566874)

<a id="sym-576544"></a>

## UPCGBlueprintSettings::TeardownBlueprintElementEvent

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 132 · prototype

```
void UPCGBlueprintSettings::TeardownBlueprintElementEvent()
```

[Разбор связанной реализации](symbols-0567.md#sym-566875)

<a id="sym-576545"></a>

## FPCGBlueprintExecutionContext::AddExtraStructReferencedObjects

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 140 · prototype

```
void FPCGBlueprintExecutionContext::AddExtraStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0567.md#sym-566908)

<a id="sym-576546"></a>

## FPCGBlueprintExecutionContext::GetExternalContainerForOverridableParam

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 141 · function

```
UObject * FPCGBlueprintExecutionContext::GetExternalContainerForOverridableParam(const FPCGSettingsOverridableParam & InParam)
```

AST · строки 141–141

```
141 Возвращает BlueprintElementInstance
```

<a id="sym-576547"></a>

## FPCGExecuteBlueprintElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 147 · prototype

```
bool FPCGExecuteBlueprintElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566912)

<a id="sym-576548"></a>

## FPCGExecuteBlueprintElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 148 · prototype

```
bool FPCGExecuteBlueprintElement::IsCacheable(const UPCGSettings * InSettings) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566910)

<a id="sym-576549"></a>

## FPCGExecuteBlueprintElement::ShouldComputeFullOutputDataCrc

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 149 · prototype

```
bool FPCGExecuteBlueprintElement::ShouldComputeFullOutputDataCrc(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566911)

<a id="sym-576550"></a>

## FPCGExecuteBlueprintElement::ShouldVerifyIfOutputsAreUsedMultipleTimes

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 151 · function

```
bool FPCGExecuteBlueprintElement::ShouldVerifyIfOutputsAreUsedMultipleTimes(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 151–151

```
151 Возвращает true
```

<a id="sym-576551"></a>

## FPCGExecuteBlueprintElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 154 · prototype

```
bool FPCGExecuteBlueprintElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566902)

<a id="sym-576552"></a>

## FPCGExecuteBlueprintElement::PostExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 155 · prototype

```
void FPCGExecuteBlueprintElement::PostExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566903)

<a id="sym-576553"></a>

## FPCGExecuteBlueprintElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 156 · prototype

```
bool FPCGExecuteBlueprintElement::SupportsBasePointDataInputs(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566913)

<a id="sym-576554"></a>

## FPCGExecuteBlueprintElement::Initialize

Plugins/PCG/Source/PCG/Public/Elements/PCGExecuteBlueprint.h, строка 157 · prototype

```
FPCGContext * FPCGExecuteBlueprintElement::Initialize(const FPCGInitializeElementParams & InParams)
```

[Разбор связанной реализации](symbols-0567.md#sym-566909)

<a id="sym-576555"></a>

## UPCGFilterByAttributeSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByAttribute.h, строка 59 · function

```
FName UPCGFilterByAttributeSettings::GetDefaultNodeName() const
```

AST · строки 59–59

```
59 Возвращает FName(TEXT("FilterDataByAttribute"))
```

<a id="sym-576556"></a>

## UPCGFilterByAttributeSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByAttribute.h, строка 60 · prototype

```
FText UPCGFilterByAttributeSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566922)

<a id="sym-576557"></a>

## UPCGFilterByAttributeSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByAttribute.h, строка 61 · function

```
FText UPCGFilterByAttributeSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGFilterByAttributeElement", "NodeTooltip", "Separates input data by whether they have the specified attribute or not, or on the data attribute value.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает NSLOCTEXT("PCGFilterByAttributeElement", "NodeTooltip", "Separates input data by whether they have the specified attribute or not, or on the data attribute value.")
```

<a id="sym-576558"></a>

## UPCGFilterByAttributeSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByAttribute.h, строка 64 · prototype

```
FString UPCGFilterByAttributeSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566923)

<a id="sym-576559"></a>

## UPCGFilterByAttributeSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByAttribute.h, строка 68 · prototype

```
EPCGChangeType UPCGFilterByAttributeSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566924)

<a id="sym-576560"></a>

## UPCGFilterByAttributeSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByAttribute.h, строка 71 · prototype

```
TArray<FPCGPinProperties> UPCGFilterByAttributeSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566925)

<a id="sym-576561"></a>

## UPCGFilterByAttributeSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByAttribute.h, строка 72 · prototype

```
FPCGElementPtr UPCGFilterByAttributeSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566926)

<a id="sym-576562"></a>

## FPCGFilterByAttributeElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByAttribute.h, строка 117 · prototype

```
bool FPCGFilterByAttributeElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566927)

<a id="sym-576563"></a>

## FPCGFilterByAttributeElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByAttribute.h, строка 118 · function

```
EPCGElementExecutionLoopMode FPCGFilterByAttributeElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 118–118

```
118 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-576564"></a>

## FPCGFilterByAttributeElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByAttribute.h, строка 119 · function

```
bool FPCGFilterByAttributeElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 119–119

```
119 Возвращает true
```

<a id="sym-576565"></a>

## UPCGFilterByIndexSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByIndex.h, строка 18 · prototype

```
FName UPCGFilterByIndexSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566929)

<a id="sym-576566"></a>

## UPCGFilterByIndexSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByIndex.h, строка 19 · prototype

```
FText UPCGFilterByIndexSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566930)

<a id="sym-576567"></a>

## UPCGFilterByIndexSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByIndex.h, строка 20 · prototype

```
FText UPCGFilterByIndexSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566931)

<a id="sym-576568"></a>

## UPCGFilterByIndexSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByIndex.h, строка 23 · prototype

```
FString UPCGFilterByIndexSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566932)

<a id="sym-576569"></a>

## UPCGFilterByIndexSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByIndex.h, строка 27 · function

```
EPCGChangeType UPCGFilterByIndexSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 27–27

```
27 Возвращает Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic
```

<a id="sym-576570"></a>

## UPCGFilterByIndexSettings::IsGPUFriendly

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByIndex.h, строка 28 · function

```
bool UPCGFilterByIndexSettings::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-576571"></a>

## UPCGFilterByIndexSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByIndex.h, строка 30 · prototype

```
FPCGElementPtr UPCGFilterByIndexSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566933)

<a id="sym-576572"></a>

## FPCGFilterByIndexElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByIndex.h, строка 48 · prototype

```
bool FPCGFilterByIndexElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566934)

<a id="sym-576573"></a>

## FPCGFilterByIndexElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByIndex.h, строка 49 · function

```
bool FPCGFilterByIndexElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-576574"></a>

## FPCGFilterByIndexElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByIndex.h, строка 50 · function

```
bool FPCGFilterByIndexElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-576575"></a>

## UPCGFilterByTagSettings::ApplyDeprecation

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByTag.h, строка 25 · prototype

```
void UPCGFilterByTagSettings::ApplyDeprecation(UPCGNode * InOutNode)
```

[Разбор связанной реализации](symbols-0567.md#sym-566935)

<a id="sym-576576"></a>

## UPCGFilterByTagSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByTag.h, строка 27 · prototype

```
FName UPCGFilterByTagSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566936)

<a id="sym-576577"></a>

## UPCGFilterByTagSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByTag.h, строка 28 · prototype

```
FText UPCGFilterByTagSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566937)

<a id="sym-576578"></a>

## UPCGFilterByTagSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByTag.h, строка 29 · prototype

```
FText UPCGFilterByTagSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566938)

<a id="sym-576579"></a>

## UPCGFilterByTagSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByTag.h, строка 32 · prototype

```
FString UPCGFilterByTagSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566939)

<a id="sym-576580"></a>

## UPCGFilterByTagSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByTag.h, строка 36 · function

```
EPCGChangeType UPCGFilterByTagSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 36–36

```
36 Возвращает Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic
```

<a id="sym-576581"></a>

## UPCGFilterByTagSettings::IsGPUFriendly

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByTag.h, строка 37 · function

```
bool UPCGFilterByTagSettings::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-576582"></a>

## UPCGFilterByTagSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByTag.h, строка 39 · prototype

```
FPCGElementPtr UPCGFilterByTagSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566940)

<a id="sym-576583"></a>

## FPCGFilterByTagElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByTag.h, строка 62 · prototype

```
bool FPCGFilterByTagElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566941)

<a id="sym-576584"></a>

## FPCGFilterByTagElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByTag.h, строка 63 · function

```
EPCGElementExecutionLoopMode FPCGFilterByTagElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 63–63

```
63 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-576585"></a>

## FPCGFilterByTagElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByTag.h, строка 64 · function

```
bool FPCGFilterByTagElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–64

```
64 Возвращает true
```

<a id="sym-576586"></a>

## FPCGFilterByTagElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByTag.h, строка 65 · function

```
bool FPCGFilterByTagElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–65

```
65 Возвращает true
```

<a id="sym-576587"></a>

## UPCGFilterByTypeSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByType.h, строка 18 · function

```
FName UPCGFilterByTypeSettings::GetDefaultNodeName() const
```

Возвращает результат TEXT с аргументами "FilterDataByType". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает TEXT("FilterDataByType")
```

<a id="sym-576588"></a>

## UPCGFilterByTypeSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByType.h, строка 19 · prototype

```
FText UPCGFilterByTypeSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566944)

<a id="sym-576589"></a>

## UPCGFilterByTypeSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByType.h, строка 20 · prototype

```
FText UPCGFilterByTypeSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566945)

<a id="sym-576590"></a>

## UPCGFilterByTypeSettings::ShouldDrawNodeCompact

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByType.h, строка 21 · function

```
bool UPCGFilterByTypeSettings::ShouldDrawNodeCompact() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-576591"></a>

## UPCGFilterByTypeSettings::GetCompactNodeIcon

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByType.h, строка 22 · prototype

```
bool UPCGFilterByTypeSettings::GetCompactNodeIcon(FName & OutCompactNodeIcon) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566946)

<a id="sym-576592"></a>

## UPCGFilterByTypeSettings::CanUserEditTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByType.h, строка 23 · function

```
bool UPCGFilterByTypeSettings::CanUserEditTitle() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-576593"></a>

## UPCGFilterByTypeSettings::HasExecutionDependencyPin

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByType.h, строка 25 · function

```
bool UPCGFilterByTypeSettings::HasExecutionDependencyPin() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-576594"></a>

## UPCGFilterByTypeSettings::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByType.h, строка 27 · prototype

```
FPCGDataTypeIdentifier UPCGFilterByTypeSettings::GetCurrentPinTypesID(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566947)

<a id="sym-576595"></a>

## UPCGFilterByTypeSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByType.h, строка 30 · prototype

```
TArray<FPCGPinProperties> UPCGFilterByTypeSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566948)

<a id="sym-576596"></a>

## UPCGFilterByTypeSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByType.h, строка 31 · prototype

```
FPCGElementPtr UPCGFilterByTypeSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566950)

<a id="sym-576597"></a>

## UPCGFilterByTypeSettings::IsGPUFriendly

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByType.h, строка 33 · function

```
bool UPCGFilterByTypeSettings::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-576598"></a>

## FPCGFilterByTypeElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByType.h, строка 48 · prototype

```
bool FPCGFilterByTypeElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566951)

<a id="sym-576599"></a>

## FPCGFilterByTypeElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByType.h, строка 49 · function

```
EPCGElementExecutionLoopMode FPCGFilterByTypeElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 49–49

```
49 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-576600"></a>

## FPCGFilterByTypeElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByType.h, строка 50 · function

```
bool FPCGFilterByTypeElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-576601"></a>

## FPCGFilterByTypeElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterByType.h, строка 51 · function

```
bool FPCGFilterByTypeElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-576602"></a>

## UPCGFilterDataBaseSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterDataBase.h, строка 19 · function

```
EPCGSettingsType UPCGFilterDataBaseSettings::GetType() const
```

AST · строки 19–19

```
19 Возвращает EPCGSettingsType::Filter
```

<a id="sym-576603"></a>

## UPCGFilterDataBaseSettings::ApplyDeprecationBeforeUpdatePins

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterDataBase.h, строка 20 · prototype

```
UE_API void UPCGFilterDataBaseSettings::ApplyDeprecationBeforeUpdatePins(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InputPins,TArray<TObjectPtr<UPCGPin>> & OutputPins)
```

[Разбор связанной реализации](symbols-0567.md#sym-566952)

<a id="sym-576604"></a>

## UPCGFilterDataBaseSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterDataBase.h, строка 23 · function

```
bool UPCGFilterDataBaseSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-576605"></a>

## UPCGFilterDataBaseSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterDataBase.h, строка 26 · prototype

```
UE_API TArray<FPCGPinProperties> UPCGFilterDataBaseSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566953)

<a id="sym-576606"></a>

## UPCGFilterElementsByIndexSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterElementsByIndex.h, строка 18 · function

```
FName UPCGFilterElementsByIndexSettings::GetDefaultNodeName() const
```

AST · строки 18–18

```
18 Возвращает FName(TEXT("FilterElementsByIndex"))
```

<a id="sym-576607"></a>

## UPCGFilterElementsByIndexSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterElementsByIndex.h, строка 19 · function

```
FText UPCGFilterElementsByIndexSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGFilterElementsByIndexElement", "NodeTitle", "Filter Elements By Index". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("PCGFilterElementsByIndexElement", "NodeTitle", "Filter Elements By Index")
```

<a id="sym-576608"></a>

## UPCGFilterElementsByIndexSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterElementsByIndex.h, строка 20 · function

```
FText UPCGFilterElementsByIndexSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGFilterElementsByIndexElement", "NodeTooltip", "Filters points or the elements of an attribute set based on a second input of points, attribute sets, or a user-defined index range expression.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает NSLOCTEXT("PCGFilterElementsByIndexElement", "NodeTooltip", "Filters points or the elements of an attribute set based on a second input of points, attribute sets, or a user-defined index range expression.")
```

<a id="sym-576609"></a>

## UPCGFilterElementsByIndexSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterElementsByIndex.h, строка 21 · function

```
EPCGSettingsType UPCGFilterElementsByIndexSettings::GetType() const
```

AST · строки 21–21

```
21 Возвращает EPCGSettingsType::Filter
```

<a id="sym-576610"></a>

## UPCGFilterElementsByIndexSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterElementsByIndex.h, строка 23 · prototype

```
FString UPCGFilterElementsByIndexSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566957)

<a id="sym-576611"></a>

## UPCGFilterElementsByIndexSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterElementsByIndex.h, строка 24 · function

```
bool UPCGFilterElementsByIndexSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-576612"></a>

## UPCGFilterElementsByIndexSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterElementsByIndex.h, строка 27 · prototype

```
TArray<FPCGPinProperties> UPCGFilterElementsByIndexSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566958)

<a id="sym-576613"></a>

## UPCGFilterElementsByIndexSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterElementsByIndex.h, строка 28 · prototype

```
TArray<FPCGPinProperties> UPCGFilterElementsByIndexSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566959)

<a id="sym-576614"></a>

## UPCGFilterElementsByIndexSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterElementsByIndex.h, строка 29 · prototype

```
FPCGElementPtr UPCGFilterElementsByIndexSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566956)

<a id="sym-576615"></a>

## FPCGFilterElementsByIndexElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterElementsByIndex.h, строка 59 · prototype

```
bool FPCGFilterElementsByIndexElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566960)

<a id="sym-576616"></a>

## FPCGFilterElementsByIndexElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGFilterElementsByIndex.h, строка 60 · function

```
bool FPCGFilterElementsByIndexElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–60

```
60 Возвращает true
```

<a id="sym-576617"></a>

## UPCGGatherSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGGather.h, строка 19 · function

```
FName UPCGGatherSettings::GetDefaultNodeName() const
```

AST · строки 19–19

```
19 Возвращает FName(TEXT("Gather"))
```

<a id="sym-576618"></a>

## UPCGGatherSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGGather.h, строка 20 · function

```
FText UPCGGatherSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGatherSettings", "NodeTitle", "Gather". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает NSLOCTEXT("PCGGatherSettings", "NodeTitle", "Gather")
```

<a id="sym-576619"></a>

## UPCGGatherSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGGather.h, строка 21 · function

```
FText UPCGGatherSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGatherSettings", "NodeTooltip", "Gathers multiple data in a single collection. Can also be used to order execution through the dependency-only pin.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает NSLOCTEXT("PCGGatherSettings", "NodeTooltip", "Gathers multiple data in a single collection. Can also be used to order execution through the dependency-only pin.")
```

<a id="sym-576620"></a>

## UPCGGatherSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGGather.h, строка 22 · function

```
EPCGSettingsType UPCGGatherSettings::GetType() const
```

AST · строки 22–22

```
22 Возвращает EPCGSettingsType::Generic
```

<a id="sym-576621"></a>

## UPCGGatherSettings::ApplyDeprecationBeforeUpdatePins

Plugins/PCG/Source/PCG/Public/Elements/PCGGather.h, строка 23 · prototype

```
void UPCGGatherSettings::ApplyDeprecationBeforeUpdatePins(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InputPins,TArray<TObjectPtr<UPCGPin>> & OutputPins)
```

[Разбор связанной реализации](symbols-0567.md#sym-566962)

<a id="sym-576622"></a>

## UPCGGatherSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGGather.h, строка 26 · function

```
bool UPCGGatherSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-576623"></a>

## UPCGGatherSettings::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Public/Elements/PCGGather.h, строка 27 · prototype

```
FPCGDataTypeIdentifier UPCGGatherSettings::GetCurrentPinTypesID(const UPCGPin * Pin) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566967)

<a id="sym-576624"></a>

## UPCGGatherSettings::StaticInputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGather.h, строка 30 · prototype

```
TArray<FPCGPinProperties> UPCGGatherSettings::StaticInputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566963)

<a id="sym-576625"></a>

## UPCGGatherSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGather.h, строка 31 · prototype

```
TArray<FPCGPinProperties> UPCGGatherSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566964)

<a id="sym-576626"></a>

## UPCGGatherSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGGather.h, строка 32 · prototype

```
FPCGElementPtr UPCGGatherSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566965)

<a id="sym-576627"></a>

## UPCGGatherSettings::IsGPUFriendly

Plugins/PCG/Source/PCG/Public/Elements/PCGGather.h, строка 34 · function

```
bool UPCGGatherSettings::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-576628"></a>

## UPCGGatherSettings::GetDynamicInputPinsBaseLabel

Plugins/PCG/Source/PCG/Public/Elements/PCGGather.h, строка 39 · prototype

```
FName UPCGGatherSettings::GetDynamicInputPinsBaseLabel() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566966)

Комментарий исходника

```
~Begin PCGSettingsWithDynamicInputs interface
```

<a id="sym-576629"></a>

## UPCGGatherSettings::AddDefaultDynamicInputPin

Plugins/PCG/Source/PCG/Public/Elements/PCGGather.h, строка 43 · prototype

```
void UPCGGatherSettings::AddDefaultDynamicInputPin()
```

[Разбор связанной реализации](symbols-0567.md#sym-566969)

<a id="sym-576630"></a>

## FPCGGatherElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGGather.h, строка 51 · prototype

```
bool FPCGGatherElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566971)

<a id="sym-576631"></a>

## FPCGGatherElement::ShouldVerifyIfOutputsAreUsedMultipleTimes

Plugins/PCG/Source/PCG/Public/Elements/PCGGather.h, строка 52 · function

```
bool FPCGGatherElement::ShouldVerifyIfOutputsAreUsedMultipleTimes(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-576632"></a>

## FPCGGatherElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/PCGGather.h, строка 53 · function

```
bool FPCGGatherElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-576633"></a>

## FPCGGatherElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGGather.h, строка 54 · function

```
bool FPCGGatherElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-576634"></a>

## PCGGather::GatherDataForPin

Plugins/PCG/Source/PCG/Public/Elements/PCGGather.h, строка 60 · prototype

```
FPCGDataCollection PCGGather::GatherDataForPin(const FPCGDataCollection & InputData,const FName InputLabel=PCGPinConstants::DefaultInputLabel,const FName OutputLabel=PCGPinConstants::DefaultOutputLabel)
```

[Разбор связанной реализации](symbols-0567.md#sym-566970)

Комментарий исходника

```
Gathers the input data into a single data collection and updates the tags
```

<a id="sym-576635"></a>

## UPCGGenerateLandscapeTexturesSettings::UPCGGenerateLandscapeTexturesSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateLandscapeTextures.h, строка 28 · prototype

```
UPCGGenerateLandscapeTexturesSettings::UPCGGenerateLandscapeTexturesSettings()
```

[Разбор связанной реализации](symbols-0567.md#sym-566977)

<a id="sym-576636"></a>

## UPCGGenerateLandscapeTexturesSettings::Serialize

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateLandscapeTextures.h, строка 31 · prototype

```
void UPCGGenerateLandscapeTexturesSettings::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0567.md#sym-566978)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-576637"></a>

## UPCGGenerateLandscapeTexturesSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateLandscapeTextures.h, строка 36 · function

```
FName UPCGGenerateLandscapeTexturesSettings::GetDefaultNodeName() const
```

AST · строки 36–36

```
36 Возвращает FName(TEXT("GenerateLandscapeTextures"))
```

<a id="sym-576638"></a>

## UPCGGenerateLandscapeTexturesSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateLandscapeTextures.h, строка 37 · function

```
FText UPCGGenerateLandscapeTexturesSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGenerateLandscapeTexturesElement", "NodeTitle", "Generate Landscape Textures". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает NSLOCTEXT("PCGGenerateLandscapeTexturesElement", "NodeTitle", "Generate Landscape Textures")
```

<a id="sym-576639"></a>

## UPCGGenerateLandscapeTexturesSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateLandscapeTextures.h, строка 38 · function

```
FText UPCGGenerateLandscapeTexturesSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGenerateLandscapeTexturesElement", "NodeTooltip", "Generates landscape height texture and grass maps on the GPU.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает NSLOCTEXT("PCGGenerateLandscapeTexturesElement", "NodeTooltip", "Generates landscape height texture and grass maps on the GPU.")
```

<a id="sym-576640"></a>

## UPCGGenerateLandscapeTexturesSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateLandscapeTextures.h, строка 39 · function

```
EPCGSettingsType UPCGGenerateLandscapeTexturesSettings::GetType() const
```

AST · строки 39–39

```
39 Возвращает EPCGSettingsType::GPU
```

<a id="sym-576641"></a>

## UPCGGenerateLandscapeTexturesSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateLandscapeTextures.h, строка 40 · prototype

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGGenerateLandscapeTexturesSettings::GetPreconfiguredInfo() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566979)

<a id="sym-576642"></a>

## UPCGGenerateLandscapeTexturesSettings::OnlyExposePreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateLandscapeTextures.h, строка 41 · function

```
bool UPCGGenerateLandscapeTexturesSettings::OnlyExposePreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-576643"></a>

## UPCGGenerateLandscapeTexturesSettings::GroupPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateLandscapeTextures.h, строка 42 · function

```
bool UPCGGenerateLandscapeTexturesSettings::GroupPreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-576644"></a>

## UPCGGenerateLandscapeTexturesSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateLandscapeTextures.h, строка 44 · prototype

```
FString UPCGGenerateLandscapeTexturesSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566980)

<a id="sym-576645"></a>

## UPCGGenerateLandscapeTexturesSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateLandscapeTextures.h, строка 45 · prototype

```
void UPCGGenerateLandscapeTexturesSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfigureInfo)
```

[Разбор связанной реализации](symbols-0567.md#sym-566981)

<a id="sym-576646"></a>

## UPCGGenerateLandscapeTexturesSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateLandscapeTextures.h, строка 48 · prototype

```
TArray<FPCGPinProperties> UPCGGenerateLandscapeTexturesSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566982)

<a id="sym-576647"></a>

## UPCGGenerateLandscapeTexturesSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateLandscapeTextures.h, строка 49 · prototype

```
TArray<FPCGPinProperties> UPCGGenerateLandscapeTexturesSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566983)

<a id="sym-576648"></a>

## UPCGGenerateLandscapeTexturesSettings::IsInputPinRequiredByExecution

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateLandscapeTextures.h, строка 50 · function

```
bool UPCGGenerateLandscapeTexturesSettings::IsInputPinRequiredByExecution(const UPCGPin * InPin) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-576649"></a>

## UPCGGenerateLandscapeTexturesSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateLandscapeTextures.h, строка 51 · prototype

```
FPCGElementPtr UPCGGenerateLandscapeTexturesSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566984)

<a id="sym-576650"></a>

## UPCGGenerateLandscapeTexturesSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateLandscapeTextures.h, строка 53 · prototype

```
EPCGChangeType UPCGGenerateLandscapeTexturesSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566985)

<a id="sym-576651"></a>

## FPCGGenerateLandscapeTexturesContext::AddExtraStructReferencedObjects

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateLandscapeTextures.h, строка 177 · prototype

```
void FPCGGenerateLandscapeTexturesContext::AddExtraStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0567.md#sym-566986)

<a id="sym-576652"></a>

## FPCGGenerateLandscapeTexturesElement::GetDependenciesCrc

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateLandscapeTextures.h, строка 204 · prototype

```
void FPCGGenerateLandscapeTexturesElement::GetDependenciesCrc(const FPCGGetDependenciesCrcParams & InParams,FPCGCrc & OutCrc) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566987)

<a id="sym-576653"></a>

## FPCGGenerateLandscapeTexturesElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateLandscapeTextures.h, строка 206 · function

```
bool FPCGGenerateLandscapeTexturesElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 206–206

```
206 Возвращает true
```

<a id="sym-576654"></a>

## FPCGGenerateLandscapeTexturesElement::CreateContext

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateLandscapeTextures.h, строка 209 · prototype

```
FPCGContext * FPCGGenerateLandscapeTexturesElement::CreateContext()
```

[Разбор связанной реализации](symbols-0567.md#sym-566988)

<a id="sym-576655"></a>

## FPCGGenerateLandscapeTexturesElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateLandscapeTextures.h, строка 210 · prototype

```
bool FPCGGenerateLandscapeTexturesElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566989)

<a id="sym-576656"></a>

## UPCGGenerateSeedSettings::UPCGGenerateSeedSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateSeedElement.h, строка 24 · prototype

```
UPCGGenerateSeedSettings::UPCGGenerateSeedSettings()
```

[Разбор связанной реализации](symbols-0567.md#sym-566993)

<a id="sym-576657"></a>

## UPCGGenerateSeedSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateSeedElement.h, строка 28 · function

```
FName UPCGGenerateSeedSettings::GetDefaultNodeName() const
```

AST · строки 28–28

```
28 Возвращает FName(TEXT("GenerateSeed"))
```

<a id="sym-576658"></a>

## UPCGGenerateSeedSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateSeedElement.h, строка 29 · function

```
FText UPCGGenerateSeedSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGenerateSeed", "NodeTitle", "Generate Seed". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает NSLOCTEXT("PCGGenerateSeed", "NodeTitle", "Generate Seed")
```

<a id="sym-576659"></a>

## UPCGGenerateSeedSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateSeedElement.h, строка 30 · function

```
FText UPCGGenerateSeedSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGenerateSeed", "NodeTooltip", "Generate a seed attribute ". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает NSLOCTEXT("PCGGenerateSeed", "NodeTooltip", "Generate a seed attribute ")
```

<a id="sym-576660"></a>

## UPCGGenerateSeedSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateSeedElement.h, строка 31 · function

```
EPCGSettingsType UPCGGenerateSeedSettings::GetType() const
```

AST · строки 31–31

```
31 Возвращает EPCGSettingsType::Metadata
```

<a id="sym-576661"></a>

## UPCGGenerateSeedSettings::GetNodeTitleAliases

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateSeedElement.h, строка 32 · function

```
TArray<FText> UPCGGenerateSeedSettings::GetNodeTitleAliases() const
```

AST · строки 32–32

```
32 Возвращает {NSLOCTEXT("PCGGenerateSeed", "NodeTitleAlias", "Seed From Value")}
```

<a id="sym-576662"></a>

## UPCGGenerateSeedSettings::UseSeed

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateSeedElement.h, строка 34 · function

```
bool UPCGGenerateSeedSettings::UseSeed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-576663"></a>

## UPCGGenerateSeedSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateSeedElement.h, строка 35 · function

```
bool UPCGGenerateSeedSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-576664"></a>

## UPCGGenerateSeedSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateSeedElement.h, строка 38 · prototype

```
TArray<FPCGPinProperties> UPCGGenerateSeedSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566994)

<a id="sym-576665"></a>

## UPCGGenerateSeedSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateSeedElement.h, строка 39 · prototype

```
TArray<FPCGPinProperties> UPCGGenerateSeedSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566995)

<a id="sym-576666"></a>

## UPCGGenerateSeedSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateSeedElement.h, строка 40 · prototype

```
FPCGElementPtr UPCGGenerateSeedSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566996)

<a id="sym-576667"></a>

## FPCGGenerateSeedElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateSeedElement.h, строка 68 · prototype

```
bool FPCGGenerateSeedElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566997)

<a id="sym-576668"></a>

## FPCGGenerateSeedElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGGenerateSeedElement.h, строка 69 · function

```
bool FPCGGenerateSeedElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–69

```
69 Возвращает true
```

<a id="sym-576669"></a>

## UPCGGetActorDataLayersSettings::UPCGGetActorDataLayersSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorDataLayers.h, строка 15 · prototype

```
UPCGGetActorDataLayersSettings::UPCGGetActorDataLayersSettings()
```

[Разбор связанной реализации](symbols-0567.md#sym-566999)

<a id="sym-576670"></a>

## UPCGGetActorDataLayersSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorDataLayers.h, строка 19 · function

```
EPCGSettingsType UPCGGetActorDataLayersSettings::GetType() const
```

AST · строки 19–19

```
19 Возвращает EPCGSettingsType::DataLayers
```

<a id="sym-576671"></a>

## UPCGGetActorDataLayersSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorDataLayers.h, строка 20 · function

```
FName UPCGGetActorDataLayersSettings::GetDefaultNodeName() const
```

AST · строки 20–20

```
20 Возвращает FName(TEXT("PCGGetActorDataLayers"))
```

<a id="sym-576672"></a>

## UPCGGetActorDataLayersSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorDataLayers.h, строка 21 · function

```
FText UPCGGetActorDataLayersSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGetActorDataLayersSettings", "NodeTitle", "Get Actor Data Layers". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает NSLOCTEXT("PCGGetActorDataLayersSettings", "NodeTitle", "Get Actor Data Layers")
```

<a id="sym-576673"></a>

## UPCGGetActorDataLayersSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorDataLayers.h, строка 23 · prototype

```
FString UPCGGetActorDataLayersSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567002)

<a id="sym-576674"></a>

## UPCGGetActorDataLayersSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorDataLayers.h, строка 26 · prototype

```
TArray<FPCGPinProperties> UPCGGetActorDataLayersSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-567000)

<a id="sym-576675"></a>

## UPCGGetActorDataLayersSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorDataLayers.h, строка 27 · prototype

```
TArray<FPCGPinProperties> UPCGGetActorDataLayersSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567001)

<a id="sym-576676"></a>

## UPCGGetActorDataLayersSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorDataLayers.h, строка 28 · prototype

```
FPCGElementPtr UPCGGetActorDataLayersSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567003)

<a id="sym-576677"></a>

## FPCGGetActorDataLayersElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorDataLayers.h, строка 44 · function

```
bool FPCGGetActorDataLayersElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-576678"></a>

## FPCGGetActorDataLayersElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorDataLayers.h, строка 45 · function

```
bool FPCGGetActorDataLayersElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-576679"></a>

## FPCGGetActorDataLayersElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorDataLayers.h, строка 47 · prototype

```
bool FPCGGetActorDataLayersElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567004)

<a id="sym-576680"></a>

## FPCGGetActorDataLayersElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorDataLayers.h, строка 48 · function

```
bool FPCGGetActorDataLayersElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-576681"></a>

## UPCGGetActorPropertySettings::UPCGGetActorPropertySettings

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorProperty.h, строка 24 · prototype

```
UPCGGetActorPropertySettings::UPCGGetActorPropertySettings(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0568.md#sym-567005)

<a id="sym-576682"></a>

## UPCGGetActorPropertySettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorProperty.h, строка 27 · prototype

```
void UPCGGetActorPropertySettings::PostLoad()
```

[Разбор связанной реализации](symbols-0568.md#sym-567009)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-576683"></a>

## UPCGGetActorPropertySettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorProperty.h, строка 29 · prototype

```
void UPCGGetActorPropertySettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0568.md#sym-567007)

<a id="sym-576684"></a>

## UPCGGetActorPropertySettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorProperty.h, строка 35 · function

```
FName UPCGGetActorPropertySettings::GetDefaultNodeName() const
```

AST · строки 35–35

```
35 Возвращает FName(TEXT("GetActorProperty"))
```

<a id="sym-576685"></a>

## UPCGGetActorPropertySettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorProperty.h, строка 36 · function

```
FText UPCGGetActorPropertySettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGPropertyToParamDataSettings", "NodeTitle", "Get Actor Property". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает NSLOCTEXT("PCGPropertyToParamDataSettings", "NodeTitle", "Get Actor Property")
```

<a id="sym-576686"></a>

## UPCGGetActorPropertySettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorProperty.h, строка 37 · function

```
EPCGSettingsType UPCGGetActorPropertySettings::GetType() const
```

AST · строки 37–37

```
37 Возвращает EPCGSettingsType::Param
```

<a id="sym-576687"></a>

## UPCGGetActorPropertySettings::GetStaticTrackedKeys

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorProperty.h, строка 38 · prototype

```
void UPCGGetActorPropertySettings::GetStaticTrackedKeys(FPCGSelectionKeyToSettingsMap & OutKeysToSettings,TArray<TObjectPtr<const UPCGGraph>> & OutVisitedGraphs) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567006)

<a id="sym-576688"></a>

## UPCGGetActorPropertySettings::CanDynamicallyTrackKeys

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorProperty.h, строка 39 · function

```
bool UPCGGetActorPropertySettings::CanDynamicallyTrackKeys() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-576689"></a>

## UPCGGetActorPropertySettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorProperty.h, строка 41 · function

```
bool UPCGGetActorPropertySettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-576690"></a>

## UPCGGetActorPropertySettings::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorProperty.h, строка 42 · prototype

```
FPCGDataTypeIdentifier UPCGGetActorPropertySettings::GetCurrentPinTypesID(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567013)

<a id="sym-576691"></a>

## UPCGGetActorPropertySettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorProperty.h, строка 44 · prototype

```
FString UPCGGetActorPropertySettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567010)

<a id="sym-576692"></a>

## UPCGGetActorPropertySettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorProperty.h, строка 45 · prototype

```
TArray<FPCGPinProperties> UPCGGetActorPropertySettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567012)

<a id="sym-576693"></a>

## UPCGGetActorPropertySettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorProperty.h, строка 46 · prototype

```
TArray<FPCGPinProperties> UPCGGetActorPropertySettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567011)

<a id="sym-576694"></a>

## UPCGGetActorPropertySettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorProperty.h, строка 50 · prototype

```
EPCGChangeType UPCGGetActorPropertySettings::GetChangeTypeForProperty(FPropertyChangedEvent & PropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567008)

<a id="sym-576695"></a>

## UPCGGetActorPropertySettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorProperty.h, строка 52 · prototype

```
FPCGElementPtr UPCGGetActorPropertySettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567014)

<a id="sym-576696"></a>

## FPCGGetActorPropertyElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorProperty.h, строка 143 · function

```
bool FPCGGetActorPropertyElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 143–143

```
143 Возвращает true
```

<a id="sym-576697"></a>

## FPCGGetActorPropertyElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorProperty.h, строка 144 · prototype

```
bool FPCGGetActorPropertyElement::IsCacheable(const UPCGSettings * InSettings) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567015)

<a id="sym-576698"></a>

## FPCGGetActorPropertyElement::GetDependenciesCrc

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorProperty.h, строка 145 · prototype

```
void FPCGGetActorPropertyElement::GetDependenciesCrc(const FPCGGetDependenciesCrcParams & InParams,FPCGCrc & OutCrc) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567016)

<a id="sym-576699"></a>

## FPCGGetActorPropertyElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorProperty.h, строка 147 · prototype

```
bool FPCGGetActorPropertyElement::PrepareDataInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567017)

<a id="sym-576700"></a>

## FPCGGetActorPropertyElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorProperty.h, строка 148 · prototype

```
bool FPCGGetActorPropertyElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567018)

<a id="sym-576701"></a>

## FPCGGetActorPropertyElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGGetActorProperty.h, строка 149 · function

```
bool FPCGGetActorPropertyElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 149–149

```
149 Возвращает true
```

<a id="sym-576702"></a>

## UPCGGetBoundsSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGGetBounds.h, строка 20 · function

```
FName UPCGGetBoundsSettings::GetDefaultNodeName() const
```

Возвращает результат TEXT с аргументами "GetBounds". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает TEXT("GetBounds")
```

<a id="sym-576703"></a>

## UPCGGetBoundsSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGGetBounds.h, строка 21 · prototype

```
FText UPCGGetBoundsSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567023)

<a id="sym-576704"></a>

## UPCGGetBoundsSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGGetBounds.h, строка 22 · prototype

```
FText UPCGGetBoundsSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567024)

<a id="sym-576705"></a>

## UPCGGetBoundsSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGGetBounds.h, строка 23 · function

```
EPCGSettingsType UPCGGetBoundsSettings::GetType() const
```

AST · строки 23–23

```
23 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-576706"></a>

## UPCGGetBoundsSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetBounds.h, строка 28 · prototype

```
TArray<FPCGPinProperties> UPCGGetBoundsSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567025)

<a id="sym-576707"></a>

## UPCGGetBoundsSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetBounds.h, строка 29 · prototype

```
TArray<FPCGPinProperties> UPCGGetBoundsSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567026)

<a id="sym-576708"></a>

## UPCGGetBoundsSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGGetBounds.h, строка 30 · prototype

```
FPCGElementPtr UPCGGetBoundsSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567027)

<a id="sym-576709"></a>

## FPCGGetBoundsElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGGetBounds.h, строка 37 · prototype

```
bool FPCGGetBoundsElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567028)

<a id="sym-576710"></a>

## FPCGGetBoundsElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGGetBounds.h, строка 38 · function

```
bool FPCGGetBoundsElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-576711"></a>

## FPCGGetBoundsElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGGetBounds.h, строка 39 · function

```
EPCGElementExecutionLoopMode FPCGGetBoundsElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 39–39

```
39 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-576712"></a>

## UPCGGetClassFromAttributeSettings::UPCGGetClassFromAttributeSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGGetClassFromAttribute.h, строка 22 · prototype

```
UPCGGetClassFromAttributeSettings::UPCGGetClassFromAttributeSettings(const FObjectInitializer & Initializer)
```

[Разбор связанной реализации](symbols-0568.md#sym-567032)

<a id="sym-576713"></a>

## UPCGGetClassFromAttributeSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGGetClassFromAttribute.h, строка 26 · function

```
FName UPCGGetClassFromAttributeSettings::GetDefaultNodeName() const
```

Возвращает результат FName с аргументами "GetClassFromAttribute". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает FName("GetClassFromAttribute")
```

<a id="sym-576714"></a>

## UPCGGetClassFromAttributeSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGGetClassFromAttribute.h, строка 27 · prototype

```
FText UPCGGetClassFromAttributeSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567033)

<a id="sym-576715"></a>

## UPCGGetClassFromAttributeSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGGetClassFromAttribute.h, строка 28 · prototype

```
FText UPCGGetClassFromAttributeSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567034)

<a id="sym-576716"></a>

## UPCGGetClassFromAttributeSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGGetClassFromAttribute.h, строка 29 · function

```
EPCGSettingsType UPCGGetClassFromAttributeSettings::GetType() const
```

AST · строки 29–29

```
29 Возвращает EPCGSettingsType::Param
```

<a id="sym-576717"></a>

## UPCGGetClassFromAttributeSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGGetClassFromAttribute.h, строка 30 · prototype

```
FString UPCGGetClassFromAttributeSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567035)

<a id="sym-576718"></a>

## UPCGGetClassFromAttributeSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGGetClassFromAttribute.h, строка 32 · prototype

```
FPCGElementPtr UPCGGetClassFromAttributeSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567031)

<a id="sym-576719"></a>

## UPCGGetClassFromAttributeSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGGetClassFromAttribute.h, строка 33 · function

```
bool UPCGGetClassFromAttributeSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-576720"></a>

## UPCGGetClassFromAttributeSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetClassFromAttribute.h, строка 36 · prototype

```
TArray<FPCGPinProperties> UPCGGetClassFromAttributeSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567029)

<a id="sym-576721"></a>

## UPCGGetClassFromAttributeSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetClassFromAttribute.h, строка 37 · prototype

```
TArray<FPCGPinProperties> UPCGGetClassFromAttributeSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567030)

<a id="sym-576722"></a>

## FPCGGetClassFromAttributeElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGGetClassFromAttribute.h, строка 65 · prototype

```
bool FPCGGetClassFromAttributeElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567036)

<a id="sym-576723"></a>

## FPCGGetClassFromAttributeElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGGetClassFromAttribute.h, строка 66 · function

```
EPCGElementExecutionLoopMode FPCGGetClassFromAttributeElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 66–66

```
66 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-576724"></a>

## FPCGGetClassFromAttributeElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGGetClassFromAttribute.h, строка 67 · function

```
bool FPCGGetClassFromAttributeElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–67

```
67 Возвращает true
```

<a id="sym-576725"></a>

## UPCGGetConsoleVariableSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetConsoleVariable.h, строка 20 · function

```
TArray<FPCGPinProperties> UPCGGetConsoleVariableSettings::InputPinProperties() const
```

AST · строки 20–20

```
20 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-576726"></a>

## UPCGGetConsoleVariableSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetConsoleVariable.h, строка 21 · prototype

```
TArray<FPCGPinProperties> UPCGGetConsoleVariableSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567037)

<a id="sym-576727"></a>

## UPCGGetConsoleVariableSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGGetConsoleVariable.h, строка 23 · function

```
FName UPCGGetConsoleVariableSettings::GetDefaultNodeName() const
```

AST · строки 23–23

```
23 Возвращает FName(TEXT("GetConsoleVariable"))
```

<a id="sym-576728"></a>

## UPCGGetConsoleVariableSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGGetConsoleVariable.h, строка 24 · function

```
FText UPCGGetConsoleVariableSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGetConsoleVariableElement", "NodeTitle", "Get Console Variable". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает NSLOCTEXT("PCGGetConsoleVariableElement", "NodeTitle", "Get Console Variable")
```

<a id="sym-576729"></a>

## UPCGGetConsoleVariableSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGGetConsoleVariable.h, строка 25 · prototype

```
FText UPCGGetConsoleVariableSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567038)

<a id="sym-576730"></a>

## UPCGGetConsoleVariableSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGGetConsoleVariable.h, строка 26 · function

```
EPCGSettingsType UPCGGetConsoleVariableSettings::GetType() const
```

AST · строки 26–26

```
26 Возвращает EPCGSettingsType::Generic
```

<a id="sym-576731"></a>

## UPCGGetConsoleVariableSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGGetConsoleVariable.h, строка 28 · function

```
FString UPCGGetConsoleVariableSettings::GetAdditionalTitleInformation() const
```

Возвращает результат ConsoleVariableName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает ConsoleVariableName.ToString()
```

<a id="sym-576732"></a>

## UPCGGetConsoleVariableSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGGetConsoleVariable.h, строка 31 · prototype

```
FPCGElementPtr UPCGGetConsoleVariableSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567039)

<a id="sym-576733"></a>

## FPCGGetConsoleVariableElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGGetConsoleVariable.h, строка 45 · prototype

```
bool FPCGGetConsoleVariableElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567040)

<a id="sym-576734"></a>

## FPCGGetConsoleVariableElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGGetConsoleVariable.h, строка 46 · function

```
bool FPCGGetConsoleVariableElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-576735"></a>

## UPCGGetTagsSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGGetDataInfo.h, строка 18 · function

```
FName UPCGGetTagsSettings::GetDefaultNodeName() const
```

AST · строки 18–18

```
18 Возвращает FName(TEXT("GetTags"))
```

<a id="sym-576736"></a>

## UPCGGetTagsSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGGetDataInfo.h, строка 19 · function

```
FText UPCGGetTagsSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGetTagsElement", "NodeTitle", "Get Tags". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("PCGGetTagsElement", "NodeTitle", "Get Tags")
```

<a id="sym-576737"></a>

## UPCGGetTagsSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGGetDataInfo.h, строка 20 · function

```
FText UPCGGetTagsSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGetTagsElement", "NodeTooltip", "Creates an attribute set with one entry per tag". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает NSLOCTEXT("PCGGetTagsElement", "NodeTooltip", "Creates an attribute set with one entry per tag")
```

<a id="sym-576738"></a>

## UPCGGetTagsSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGGetDataInfo.h, строка 21 · function

```
EPCGSettingsType UPCGGetTagsSettings::GetType() const
```

AST · строки 21–21

```
21 Возвращает EPCGSettingsType::Param
```

<a id="sym-576739"></a>

## UPCGGetTagsSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetDataInfo.h, строка 25 · prototype

```
TArray<FPCGPinProperties> UPCGGetTagsSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567041)

<a id="sym-576740"></a>

## UPCGGetTagsSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGGetDataInfo.h, строка 26 · prototype

```
FPCGElementPtr UPCGGetTagsSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567042)

<a id="sym-576741"></a>

## UPCGGetTagsSettings::IsGPUFriendly

Plugins/PCG/Source/PCG/Public/Elements/PCGGetDataInfo.h, строка 28 · function

```
bool UPCGGetTagsSettings::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-576742"></a>

## FPCGGetTagsElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGGetDataInfo.h, строка 45 · prototype

```
bool FPCGGetTagsElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567043)

<a id="sym-576743"></a>

## FPCGGetTagsElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGGetDataInfo.h, строка 46 · function

```
EPCGElementExecutionLoopMode FPCGGetTagsElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 46–46

```
46 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-576744"></a>

## FPCGGetTagsElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGGetDataInfo.h, строка 47 · function

```
bool FPCGGetTagsElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-576745"></a>

## FPCGGetTagsElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/PCGGetDataInfo.h, строка 48 · function

```
bool FPCGGetTagsElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-576746"></a>

## UPCGGetAttributesSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGGetDataInfo.h, строка 60 · function

```
FName UPCGGetAttributesSettings::GetDefaultNodeName() const
```

AST · строки 60–60

```
60 Возвращает FName(TEXT("GetAttributeList"))
```

<a id="sym-576747"></a>

## UPCGGetAttributesSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGGetDataInfo.h, строка 61 · function

```
FText UPCGGetAttributesSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGetAttributesElement", "NodeTitle", "Get Attribute List". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает NSLOCTEXT("PCGGetAttributesElement", "NodeTitle", "Get Attribute List")
```

<a id="sym-576748"></a>

## UPCGGetAttributesSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGGetDataInfo.h, строка 62 · function

```
FText UPCGGetAttributesSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGetAttributesElement", "NodeTooltip", "Creates an attribute set with one entry per attribute on the input data.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает NSLOCTEXT("PCGGetAttributesElement", "NodeTooltip", "Creates an attribute set with one entry per attribute on the input data.")
```

<a id="sym-576749"></a>

## UPCGGetAttributesSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGGetDataInfo.h, строка 63 · function

```
EPCGSettingsType UPCGGetAttributesSettings::GetType() const
```

AST · строки 63–63

```
63 Возвращает EPCGSettingsType::Param
```

<a id="sym-576750"></a>

## UPCGGetAttributesSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetDataInfo.h, строка 67 · prototype

```
TArray<FPCGPinProperties> UPCGGetAttributesSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567044)

<a id="sym-576751"></a>

## UPCGGetAttributesSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGGetDataInfo.h, строка 68 · prototype

```
FPCGElementPtr UPCGGetAttributesSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567045)

<a id="sym-576752"></a>

## FPCGGetAttributesElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGGetDataInfo.h, строка 84 · prototype

```
bool FPCGGetAttributesElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567046)

<a id="sym-576753"></a>

## FPCGGetAttributesElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGGetDataInfo.h, строка 85 · function

```
EPCGElementExecutionLoopMode FPCGGetAttributesElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 85–85

```
85 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-576754"></a>

## FPCGGetAttributesElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGGetDataInfo.h, строка 86 · function

```
bool FPCGGetAttributesElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 86–86

```
86 Возвращает true
```

<a id="sym-576755"></a>

## UPCGGetExecutionContextSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGGetExecutionContext.h, строка 36 · function

```
FName UPCGGetExecutionContextSettings::GetDefaultNodeName() const
```

AST · строки 36–36

```
36 Возвращает FName(TEXT("GetExecutionContext"))
```

<a id="sym-576756"></a>

## UPCGGetExecutionContextSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGGetExecutionContext.h, строка 37 · function

```
FText UPCGGetExecutionContextSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGetExecutionContext", "NodeTitle", "Get Execution Context Info". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает NSLOCTEXT("PCGGetExecutionContext", "NodeTitle", "Get Execution Context Info")
```

<a id="sym-576757"></a>

## UPCGGetExecutionContextSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGGetExecutionContext.h, строка 38 · prototype

```
FText UPCGGetExecutionContextSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567047)

<a id="sym-576758"></a>

## UPCGGetExecutionContextSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGGetExecutionContext.h, строка 39 · function

```
EPCGSettingsType UPCGGetExecutionContextSettings::GetType() const
```

AST · строки 39–39

```
39 Возвращает EPCGSettingsType::Generic
```

<a id="sym-576759"></a>

## UPCGGetExecutionContextSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGGetExecutionContext.h, строка 40 · prototype

```
EPCGChangeType UPCGGetExecutionContextSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567048)

<a id="sym-576760"></a>

## UPCGGetExecutionContextSettings::HasFlippedTitleLines

Plugins/PCG/Source/PCG/Public/Elements/PCGGetExecutionContext.h, строка 43 · function

```
bool UPCGGetExecutionContextSettings::HasFlippedTitleLines() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-576761"></a>

## UPCGGetExecutionContextSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGGetExecutionContext.h, строка 44 · prototype

```
FString UPCGGetExecutionContextSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567050)

<a id="sym-576762"></a>

## UPCGGetExecutionContextSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetExecutionContext.h, строка 47 · function

```
TArray<FPCGPinProperties> UPCGGetExecutionContextSettings::InputPinProperties() const
```

AST · строки 47–47

```
47 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-576763"></a>

## UPCGGetExecutionContextSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetExecutionContext.h, строка 48 · prototype

```
TArray<FPCGPinProperties> UPCGGetExecutionContextSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567049)

<a id="sym-576764"></a>

## UPCGGetExecutionContextSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGGetExecutionContext.h, строка 50 · prototype

```
FPCGElementPtr UPCGGetExecutionContextSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567051)

<a id="sym-576765"></a>

## FPCGGetExecutionContextElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGGetExecutionContext.h, строка 61 · function

```
bool FPCGGetExecutionContextElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–61

```
61 Возвращает false
```

<a id="sym-576766"></a>

## FPCGGetExecutionContextElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGGetExecutionContext.h, строка 64 · prototype

```
bool FPCGGetExecutionContextElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567052)

<a id="sym-576767"></a>

## UPCGGetLoopIndexSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGGetLoopIndex.h, строка 19 · function

```
FName UPCGGetLoopIndexSettings::GetDefaultNodeName() const
```

AST · строки 19–19

```
19 Возвращает FName(TEXT("GetLoopIndex"))
```

<a id="sym-576768"></a>

## UPCGGetLoopIndexSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGGetLoopIndex.h, строка 20 · function

```
FText UPCGGetLoopIndexSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGetLoopIndexElement", "NodeTitle", "Get Loop Index". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает NSLOCTEXT("PCGGetLoopIndexElement", "NodeTitle", "Get Loop Index")
```

<a id="sym-576769"></a>

## UPCGGetLoopIndexSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGGetLoopIndex.h, строка 21 · prototype

```
FText UPCGGetLoopIndexSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567054)

<a id="sym-576770"></a>

## UPCGGetLoopIndexSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGGetLoopIndex.h, строка 22 · function

```
EPCGSettingsType UPCGGetLoopIndexSettings::GetType() const
```

AST · строки 22–22

```
22 Возвращает EPCGSettingsType::Generic
```

<a id="sym-576771"></a>

## UPCGGetLoopIndexSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetLoopIndex.h, строка 26 · function

```
TArray<FPCGPinProperties> UPCGGetLoopIndexSettings::InputPinProperties() const
```

AST · строки 26–26

```
26 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-576772"></a>

## UPCGGetLoopIndexSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetLoopIndex.h, строка 27 · prototype

```
TArray<FPCGPinProperties> UPCGGetLoopIndexSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567055)

<a id="sym-576773"></a>

## UPCGGetLoopIndexSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGGetLoopIndex.h, строка 29 · prototype

```
FPCGElementPtr UPCGGetLoopIndexSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567056)

<a id="sym-576774"></a>

## FPCGGetLoopIndexElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGGetLoopIndex.h, строка 42 · function

```
bool FPCGGetLoopIndexElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-576775"></a>

## FPCGGetLoopIndexElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGGetLoopIndex.h, строка 45 · prototype

```
bool FPCGGetLoopIndexElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567057)

<a id="sym-576776"></a>

## UPCGGetPropertyFromObjectPathSettings::UPCGGetPropertyFromObjectPathSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGGetPropertyFromObjectPath.h, строка 20 · prototype

```
UPCGGetPropertyFromObjectPathSettings::UPCGGetPropertyFromObjectPathSettings()
```

[Разбор связанной реализации](symbols-0568.md#sym-567058)

<a id="sym-576777"></a>

## UPCGGetPropertyFromObjectPathSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGGetPropertyFromObjectPath.h, строка 23 · prototype

```
void UPCGGetPropertyFromObjectPathSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0568.md#sym-567064)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-576778"></a>

## UPCGGetPropertyFromObjectPathSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGGetPropertyFromObjectPath.h, строка 28 · prototype

```
FName UPCGGetPropertyFromObjectPathSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567060)

<a id="sym-576779"></a>

## UPCGGetPropertyFromObjectPathSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGGetPropertyFromObjectPath.h, строка 29 · prototype

```
FText UPCGGetPropertyFromObjectPathSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567061)

<a id="sym-576780"></a>

## UPCGGetPropertyFromObjectPathSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGGetPropertyFromObjectPath.h, строка 30 · function

```
EPCGSettingsType UPCGGetPropertyFromObjectPathSettings::GetType() const
```

AST · строки 30–30

```
30 Возвращает EPCGSettingsType::Param
```

<a id="sym-576781"></a>

## UPCGGetPropertyFromObjectPathSettings::CanEditChange

Plugins/PCG/Source/PCG/Public/Elements/PCGGetPropertyFromObjectPath.h, строка 31 · prototype

```
bool UPCGGetPropertyFromObjectPathSettings::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567063)

<a id="sym-576782"></a>

## UPCGGetPropertyFromObjectPathSettings::IsPinUsedByNodeExecution

Plugins/PCG/Source/PCG/Public/Elements/PCGGetPropertyFromObjectPath.h, строка 32 · prototype

```
bool UPCGGetPropertyFromObjectPathSettings::IsPinUsedByNodeExecution(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567062)

<a id="sym-576783"></a>

## UPCGGetPropertyFromObjectPathSettings::GetStaticTrackedKeys

Plugins/PCG/Source/PCG/Public/Elements/PCGGetPropertyFromObjectPath.h, строка 33 · prototype

```
void UPCGGetPropertyFromObjectPathSettings::GetStaticTrackedKeys(FPCGSelectionKeyToSettingsMap & OutKeysToSettings,TArray<TObjectPtr<const UPCGGraph>> & OutVisitedGraphs) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567059)

<a id="sym-576784"></a>

## UPCGGetPropertyFromObjectPathSettings::CanDynamicallyTrackKeys

Plugins/PCG/Source/PCG/Public/Elements/PCGGetPropertyFromObjectPath.h, строка 34 · function

```
bool UPCGGetPropertyFromObjectPathSettings::CanDynamicallyTrackKeys() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-576785"></a>

## UPCGGetPropertyFromObjectPathSettings::CanCullTaskIfUnwired

Plugins/PCG/Source/PCG/Public/Elements/PCGGetPropertyFromObjectPath.h, строка 36 · function

```
bool UPCGGetPropertyFromObjectPathSettings::CanCullTaskIfUnwired() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-576786"></a>

## UPCGGetPropertyFromObjectPathSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGGetPropertyFromObjectPath.h, строка 37 · prototype

```
FString UPCGGetPropertyFromObjectPathSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567065)

<a id="sym-576787"></a>

## UPCGGetPropertyFromObjectPathSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGGetPropertyFromObjectPath.h, строка 41 · function

```
EPCGChangeType UPCGGetPropertyFromObjectPathSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 41–41

```
41 Возвращает Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic
```

<a id="sym-576788"></a>

## UPCGGetPropertyFromObjectPathSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetPropertyFromObjectPath.h, строка 43 · prototype

```
TArray<FPCGPinProperties> UPCGGetPropertyFromObjectPathSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567067)

<a id="sym-576789"></a>

## UPCGGetPropertyFromObjectPathSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetPropertyFromObjectPath.h, строка 44 · prototype

```
TArray<FPCGPinProperties> UPCGGetPropertyFromObjectPathSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567068)

<a id="sym-576790"></a>

## UPCGGetPropertyFromObjectPathSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGGetPropertyFromObjectPath.h, строка 45 · prototype

```
FPCGElementPtr UPCGGetPropertyFromObjectPathSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567066)

<a id="sym-576791"></a>

## FPCGGetPropertyFromObjectPathElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGGetPropertyFromObjectPath.h, строка 103 · function

```
bool FPCGGetPropertyFromObjectPathElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–103

```
103 Возвращает true
```

<a id="sym-576792"></a>

## FPCGGetPropertyFromObjectPathElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGGetPropertyFromObjectPath.h, строка 108 · function

```
bool FPCGGetPropertyFromObjectPathElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 108–108

```
108 Возвращает false
```

<a id="sym-576793"></a>

## FPCGGetPropertyFromObjectPathElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGGetPropertyFromObjectPath.h, строка 111 · prototype

```
bool FPCGGetPropertyFromObjectPathElement::PrepareDataInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567069)

<a id="sym-576794"></a>

## FPCGGetPropertyFromObjectPathElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGGetPropertyFromObjectPath.h, строка 112 · prototype

```
bool FPCGGetPropertyFromObjectPathElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567070)

<a id="sym-576795"></a>

## UPCGGetResourcePath::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGGetResourcePath.h, строка 19 · function

```
FName UPCGGetResourcePath::GetDefaultNodeName() const
```

AST · строки 19–19

```
19 Возвращает FName(TEXT("GetResourcePath"))
```

<a id="sym-576796"></a>

## UPCGGetResourcePath::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGGetResourcePath.h, строка 20 · function

```
FText UPCGGetResourcePath::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGetResourcePathElement", "NodeTitle", "Get Resource Path". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает NSLOCTEXT("PCGGetResourcePathElement", "NodeTitle", "Get Resource Path")
```

<a id="sym-576797"></a>

## UPCGGetResourcePath::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGGetResourcePath.h, строка 21 · function

```
EPCGSettingsType UPCGGetResourcePath::GetType() const
```

AST · строки 21–21

```
21 Возвращает EPCGSettingsType::Resource
```

<a id="sym-576798"></a>

## UPCGGetResourcePath::HasExecutionDependencyPin

Plugins/PCG/Source/PCG/Public/Elements/PCGGetResourcePath.h, строка 23 · function

```
bool UPCGGetResourcePath::HasExecutionDependencyPin() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-576799"></a>

## UPCGGetResourcePath::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetResourcePath.h, строка 26 · prototype

```
TArray<FPCGPinProperties> UPCGGetResourcePath::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567072)

<a id="sym-576800"></a>

## UPCGGetResourcePath::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetResourcePath.h, строка 27 · prototype

```
TArray<FPCGPinProperties> UPCGGetResourcePath::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567073)

<a id="sym-576801"></a>

## UPCGGetResourcePath::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGGetResourcePath.h, строка 28 · prototype

```
FPCGElementPtr UPCGGetResourcePath::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567074)

<a id="sym-576802"></a>

## UPCGGetResourcePath::IsGPUFriendly

Plugins/PCG/Source/PCG/Public/Elements/PCGGetResourcePath.h, строка 30 · function

```
bool UPCGGetResourcePath::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-576803"></a>

## FPCGGetResourcePathElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGGetResourcePath.h, строка 38 · prototype

```
bool FPCGGetResourcePathElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567075)

<a id="sym-576804"></a>

## FPCGGetResourcePathElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/PCGGetResourcePath.h, строка 39 · function

```
bool FPCGGetResourcePathElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-576805"></a>

## UPCGGetSplineControlPointsSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGGetSplineControlPoints.h, строка 18 · prototype

```
FName UPCGGetSplineControlPointsSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567076)

<a id="sym-576806"></a>

## UPCGGetSplineControlPointsSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGGetSplineControlPoints.h, строка 19 · prototype

```
FText UPCGGetSplineControlPointsSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567077)

<a id="sym-576807"></a>

## UPCGGetSplineControlPointsSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGGetSplineControlPoints.h, строка 20 · prototype

```
FText UPCGGetSplineControlPointsSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567078)

<a id="sym-576808"></a>

## UPCGGetSplineControlPointsSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGGetSplineControlPoints.h, строка 21 · function

```
EPCGSettingsType UPCGGetSplineControlPointsSettings::GetType() const
```

AST · строки 21–21

```
21 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-576809"></a>

## UPCGGetSplineControlPointsSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetSplineControlPoints.h, строка 25 · prototype

```
TArray<FPCGPinProperties> UPCGGetSplineControlPointsSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567080)

<a id="sym-576810"></a>

## UPCGGetSplineControlPointsSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetSplineControlPoints.h, строка 26 · prototype

```
TArray<FPCGPinProperties> UPCGGetSplineControlPointsSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567081)

<a id="sym-576811"></a>

## UPCGGetSplineControlPointsSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGGetSplineControlPoints.h, строка 27 · prototype

```
FPCGElementPtr UPCGGetSplineControlPointsSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567079)

<a id="sym-576812"></a>

## FPCGGetSplineControlPointsElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGGetSplineControlPoints.h, строка 45 · prototype

```
bool FPCGGetSplineControlPointsElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567082)

<a id="sym-576813"></a>

## UPCGGetStaticMeshResourceDataSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGGetStaticMeshResourceData.h, строка 23 · function

```
FName UPCGGetStaticMeshResourceDataSettings::GetDefaultNodeName() const
```

AST · строки 23–23

```
23 Возвращает FName(TEXT("GetStaticMeshResourceData"))
```

<a id="sym-576814"></a>

## UPCGGetStaticMeshResourceDataSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGGetStaticMeshResourceData.h, строка 24 · function

```
FText UPCGGetStaticMeshResourceDataSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGetStaticMeshResourceDataElement", "NodeTitle", "Get Static Mesh Resource Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает NSLOCTEXT("PCGGetStaticMeshResourceDataElement", "NodeTitle", "Get Static Mesh Resource Data")
```

<a id="sym-576815"></a>

## UPCGGetStaticMeshResourceDataSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGGetStaticMeshResourceData.h, строка 25 · function

```
EPCGSettingsType UPCGGetStaticMeshResourceDataSettings::GetType() const
```

AST · строки 25–25

```
25 Возвращает EPCGSettingsType::Resource
```

<a id="sym-576816"></a>

## UPCGGetStaticMeshResourceDataSettings::GetStaticTrackedKeys

Plugins/PCG/Source/PCG/Public/Elements/PCGGetStaticMeshResourceData.h, строка 26 · prototype

```
void UPCGGetStaticMeshResourceDataSettings::GetStaticTrackedKeys(FPCGSelectionKeyToSettingsMap & OutKeysToSettings,TArray<TObjectPtr<const UPCGGraph>> & OutVisitedGraphs) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567086)

<a id="sym-576817"></a>

## UPCGGetStaticMeshResourceDataSettings::CanDynamicallyTrackKeys

Plugins/PCG/Source/PCG/Public/Elements/PCGGetStaticMeshResourceData.h, строка 27 · function

```
bool UPCGGetStaticMeshResourceDataSettings::CanDynamicallyTrackKeys() const
```

AST · строки 27–27

```
27 Возвращает bOverrideFromInput
```

<a id="sym-576818"></a>

## UPCGGetStaticMeshResourceDataSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetStaticMeshResourceData.h, строка 31 · prototype

```
TArray<FPCGPinProperties> UPCGGetStaticMeshResourceDataSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567083)

<a id="sym-576819"></a>

## UPCGGetStaticMeshResourceDataSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetStaticMeshResourceData.h, строка 32 · prototype

```
TArray<FPCGPinProperties> UPCGGetStaticMeshResourceDataSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567084)

<a id="sym-576820"></a>

## UPCGGetStaticMeshResourceDataSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGGetStaticMeshResourceData.h, строка 33 · prototype

```
FPCGElementPtr UPCGGetStaticMeshResourceDataSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567085)

<a id="sym-576821"></a>

## UPCGGetStaticMeshResourceDataSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGGetStaticMeshResourceData.h, строка 36 · prototype

```
EPCGChangeType UPCGGetStaticMeshResourceDataSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567087)

<a id="sym-576822"></a>

## FPCGGetStaticMeshResourceDataElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGGetStaticMeshResourceData.h, строка 57 · prototype

```
bool FPCGGetStaticMeshResourceDataElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567088)

<a id="sym-576823"></a>

## UPCGGetSubgraphDepthSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGGetSubgraphDepth.h, строка 26 · function

```
FName UPCGGetSubgraphDepthSettings::GetDefaultNodeName() const
```

AST · строки 26–26

```
26 Возвращает FName(TEXT("GetSubgraphDepth"))
```

<a id="sym-576824"></a>

## UPCGGetSubgraphDepthSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGGetSubgraphDepth.h, строка 27 · function

```
FText UPCGGetSubgraphDepthSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGetSubgraphDepthElement", "NodeTitle", "Get Subgraph Depth". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает NSLOCTEXT("PCGGetSubgraphDepthElement", "NodeTitle", "Get Subgraph Depth")
```

<a id="sym-576825"></a>

## UPCGGetSubgraphDepthSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGGetSubgraphDepth.h, строка 28 · prototype

```
FText UPCGGetSubgraphDepthSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567089)

<a id="sym-576826"></a>

## UPCGGetSubgraphDepthSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGGetSubgraphDepth.h, строка 29 · function

```
EPCGSettingsType UPCGGetSubgraphDepthSettings::GetType() const
```

AST · строки 29–29

```
29 Возвращает EPCGSettingsType::Generic
```

<a id="sym-576827"></a>

## UPCGGetSubgraphDepthSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGGetSubgraphDepth.h, строка 30 · prototype

```
EPCGChangeType UPCGGetSubgraphDepthSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567090)

<a id="sym-576828"></a>

## UPCGGetSubgraphDepthSettings::HasFlippedTitleLines

Plugins/PCG/Source/PCG/Public/Elements/PCGGetSubgraphDepth.h, строка 33 · function

```
bool UPCGGetSubgraphDepthSettings::HasFlippedTitleLines() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-576829"></a>

## UPCGGetSubgraphDepthSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGGetSubgraphDepth.h, строка 34 · prototype

```
FString UPCGGetSubgraphDepthSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567092)

<a id="sym-576830"></a>

## UPCGGetSubgraphDepthSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetSubgraphDepth.h, строка 37 · function

```
TArray<FPCGPinProperties> UPCGGetSubgraphDepthSettings::InputPinProperties() const
```

AST · строки 37–37

```
37 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-576831"></a>

## UPCGGetSubgraphDepthSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetSubgraphDepth.h, строка 38 · prototype

```
TArray<FPCGPinProperties> UPCGGetSubgraphDepthSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567091)

<a id="sym-576832"></a>

## UPCGGetSubgraphDepthSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGGetSubgraphDepth.h, строка 40 · prototype

```
FPCGElementPtr UPCGGetSubgraphDepthSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567093)

<a id="sym-576833"></a>

## FPCGGetSubgraphDepthElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGGetSubgraphDepth.h, строка 58 · function

```
bool FPCGGetSubgraphDepthElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-576834"></a>

## FPCGGetSubgraphDepthElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGGetSubgraphDepth.h, строка 61 · prototype

```
bool FPCGGetSubgraphDepthElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567094)

<a id="sym-576835"></a>

## UPCGGetTexture2DArrayDataSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGGetTexture2DArrayData.h, строка 24 · function

```
FName UPCGGetTexture2DArrayDataSettings::GetDefaultNodeName() const
```

AST · строки 24–24

```
24 Возвращает FName(TEXT("GetTexture2DArrayData"))
```

<a id="sym-576836"></a>

## UPCGGetTexture2DArrayDataSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGGetTexture2DArrayData.h, строка 25 · function

```
FText UPCGGetTexture2DArrayDataSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGetTexture2DArrayDataElement", "NodeTitle", "Get Texture 2D Array Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает NSLOCTEXT("PCGGetTexture2DArrayDataElement", "NodeTitle", "Get Texture 2D Array Data")
```

<a id="sym-576837"></a>

## UPCGGetTexture2DArrayDataSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGGetTexture2DArrayData.h, строка 26 · function

```
FText UPCGGetTexture2DArrayDataSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGetTexture2DArrayDataElement", "NodeTooltip", "Creates texture 2D array data from a soft object path.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает NSLOCTEXT("PCGGetTexture2DArrayDataElement", "NodeTooltip", "Creates texture 2D array data from a soft object path.")
```

<a id="sym-576838"></a>

## UPCGGetTexture2DArrayDataSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGGetTexture2DArrayData.h, строка 27 · function

```
EPCGSettingsType UPCGGetTexture2DArrayDataSettings::GetType() const
```

AST · строки 27–27

```
27 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-576839"></a>

## UPCGGetTexture2DArrayDataSettings::GetStaticTrackedKeys

Plugins/PCG/Source/PCG/Public/Elements/PCGGetTexture2DArrayData.h, строка 28 · prototype

```
void UPCGGetTexture2DArrayDataSettings::GetStaticTrackedKeys(FPCGSelectionKeyToSettingsMap & OutKeysToSettings,TArray<TObjectPtr<const UPCGGraph>> & OutVisitedGraphs) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567095)

<a id="sym-576840"></a>

## UPCGGetTexture2DArrayDataSettings::CanDynamicallyTrackKeys

Plugins/PCG/Source/PCG/Public/Elements/PCGGetTexture2DArrayData.h, строка 29 · function

```
bool UPCGGetTexture2DArrayDataSettings::CanDynamicallyTrackKeys() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-576841"></a>

## UPCGGetTexture2DArrayDataSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetTexture2DArrayData.h, строка 33 · function

```
TArray<FPCGPinProperties> UPCGGetTexture2DArrayDataSettings::InputPinProperties() const
```

AST · строки 33–33

```
33 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-576842"></a>

## UPCGGetTexture2DArrayDataSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetTexture2DArrayData.h, строка 34 · prototype

```
TArray<FPCGPinProperties> UPCGGetTexture2DArrayDataSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567096)

<a id="sym-576843"></a>

## UPCGGetTexture2DArrayDataSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGGetTexture2DArrayData.h, строка 35 · prototype

```
FPCGElementPtr UPCGGetTexture2DArrayDataSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567097)

<a id="sym-576844"></a>

## FPCGGetTexture2DArrayDataElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGGetTexture2DArrayData.h, строка 56 · prototype

```
bool FPCGGetTexture2DArrayDataElement::CanExecuteOnlyOnMainThread(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567098)

<a id="sym-576845"></a>

## FPCGGetTexture2DArrayDataElement::GetDependenciesCrc

Plugins/PCG/Source/PCG/Public/Elements/PCGGetTexture2DArrayData.h, строка 57 · prototype

```
void FPCGGetTexture2DArrayDataElement::GetDependenciesCrc(const FPCGGetDependenciesCrcParams & InParams,FPCGCrc & OutCrc) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567099)

<a id="sym-576846"></a>

## FPCGGetTexture2DArrayDataElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGGetTexture2DArrayData.h, строка 60 · prototype

```
bool FPCGGetTexture2DArrayDataElement::PrepareDataInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567100)

<a id="sym-576847"></a>

## FPCGGetTexture2DArrayDataElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGGetTexture2DArrayData.h, строка 61 · prototype

```
bool FPCGGetTexture2DArrayDataElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567101)

<a id="sym-576848"></a>

## UPCGGetTextureInfoSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGGetTextureInfo.h, строка 18 · prototype

```
FName UPCGGetTextureInfoSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567102)

<a id="sym-576849"></a>

## UPCGGetTextureInfoSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGGetTextureInfo.h, строка 19 · prototype

```
FText UPCGGetTextureInfoSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567103)

<a id="sym-576850"></a>

## UPCGGetTextureInfoSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGGetTextureInfo.h, строка 20 · prototype

```
FText UPCGGetTextureInfoSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567104)

<a id="sym-576851"></a>

## UPCGGetTextureInfoSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGGetTextureInfo.h, строка 21 · function

```
EPCGSettingsType UPCGGetTextureInfoSettings::GetType() const
```

AST · строки 21–21

```
21 Возвращает EPCGSettingsType::Generic
```

<a id="sym-576852"></a>

## UPCGGetTextureInfoSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetTextureInfo.h, строка 25 · prototype

```
TArray<FPCGPinProperties> UPCGGetTextureInfoSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567105)

<a id="sym-576853"></a>

## UPCGGetTextureInfoSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGGetTextureInfo.h, строка 26 · prototype

```
TArray<FPCGPinProperties> UPCGGetTextureInfoSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567106)

<a id="sym-576854"></a>

## UPCGGetTextureInfoSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGGetTextureInfo.h, строка 27 · prototype

```
FPCGElementPtr UPCGGetTextureInfoSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567107)

<a id="sym-576855"></a>

## UPCGGetTextureInfoSettings::IsGPUFriendly

Plugins/PCG/Source/PCG/Public/Elements/PCGGetTextureInfo.h, строка 29 · function

```
bool UPCGGetTextureInfoSettings::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-576856"></a>

## FPCGGetTextureInfoElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGGetTextureInfo.h, строка 94 · prototype

```
bool FPCGGetTextureInfoElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567108)

<a id="sym-576857"></a>

## FPCGGetTextureInfoElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/PCGGetTextureInfo.h, строка 95 · function

```
bool FPCGGetTextureInfoElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–95

```
95 Возвращает true
```

<a id="sym-576858"></a>

## UPCGHiGenGridSizeSettings::GetScaledGridSize

Plugins/PCG/Source/PCG/Public/Elements/PCGHiGenGridSize.h, строка 18 · prototype

```
uint32 UPCGHiGenGridSizeSettings::GetScaledGridSize() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567110)

<a id="sym-576859"></a>

## UPCGHiGenGridSizeSettings::ShouldOutputCellVolumeData

Plugins/PCG/Source/PCG/Public/Elements/PCGHiGenGridSize.h, строка 20 · prototype

```
bool UPCGHiGenGridSizeSettings::ShouldOutputCellVolumeData() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567111)

<a id="sym-576860"></a>

## UPCGHiGenGridSizeSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGHiGenGridSize.h, строка 24 · prototype

```
FName UPCGHiGenGridSizeSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567112)

<a id="sym-576861"></a>

## UPCGHiGenGridSizeSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGHiGenGridSize.h, строка 25 · prototype

```
FText UPCGHiGenGridSizeSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567113)

<a id="sym-576862"></a>

## UPCGHiGenGridSizeSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGHiGenGridSize.h, строка 26 · prototype

```
FText UPCGHiGenGridSizeSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567114)

<a id="sym-576863"></a>

## UPCGHiGenGridSizeSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGHiGenGridSize.h, строка 27 · function

```
EPCGSettingsType UPCGHiGenGridSizeSettings::GetType() const
```

AST · строки 27–27

```
27 Возвращает EPCGSettingsType::HierarchicalGeneration
```

<a id="sym-576864"></a>

## UPCGHiGenGridSizeSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Public/Elements/PCGHiGenGridSize.h, строка 28 · prototype

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGHiGenGridSizeSettings::GetPreconfiguredInfo() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567115)

<a id="sym-576865"></a>

## UPCGHiGenGridSizeSettings::OnlyExposePreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGHiGenGridSize.h, строка 29 · function

```
bool UPCGHiGenGridSizeSettings::OnlyExposePreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-576866"></a>

## UPCGHiGenGridSizeSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGHiGenGridSize.h, строка 31 · prototype

```
FString UPCGHiGenGridSizeSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567120)

<a id="sym-576867"></a>

## UPCGHiGenGridSizeSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGHiGenGridSize.h, строка 32 · prototype

```
void UPCGHiGenGridSizeSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfigureInfo)
```

[Разбор связанной реализации](symbols-0568.md#sym-567121)

<a id="sym-576868"></a>

## UPCGHiGenGridSizeSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGHiGenGridSize.h, строка 33 · function

```
bool UPCGHiGenGridSizeSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-576869"></a>

## UPCGHiGenGridSizeSettings::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Public/Elements/PCGHiGenGridSize.h, строка 34 · prototype

```
FPCGDataTypeIdentifier UPCGHiGenGridSizeSettings::GetCurrentPinTypesID(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567116)

<a id="sym-576870"></a>

## UPCGHiGenGridSizeSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGHiGenGridSize.h, строка 38 · prototype

```
EPCGChangeType UPCGHiGenGridSizeSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567124)

<a id="sym-576871"></a>

## UPCGHiGenGridSizeSettings::GetConversionInfo

Plugins/PCG/Source/PCG/Public/Elements/PCGHiGenGridSize.h, строка 39 · prototype

```
TArray<FPCGPreconfiguredInfo> UPCGHiGenGridSizeSettings::GetConversionInfo() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567122)

<a id="sym-576872"></a>

## UPCGHiGenGridSizeSettings::HasExecutionDependencyPin

Plugins/PCG/Source/PCG/Public/Elements/PCGHiGenGridSize.h, строка 41 · function

```
bool UPCGHiGenGridSizeSettings::HasExecutionDependencyPin() const
```

AST · строки 41–41

```
41 Возвращает bShowInputPin
```

<a id="sym-576873"></a>

## UPCGHiGenGridSizeSettings::ConvertNode

Plugins/PCG/Source/PCG/Public/Elements/PCGHiGenGridSize.h, строка 42 · prototype

```
bool UPCGHiGenGridSizeSettings::ConvertNode(const FPCGPreconfiguredInfo & ConversionInfo)
```

[Разбор связанной реализации](symbols-0568.md#sym-567123)

<a id="sym-576874"></a>

## UPCGHiGenGridSizeSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGHiGenGridSize.h, строка 43 · prototype

```
TArray<FPCGPinProperties> UPCGHiGenGridSizeSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567117)

<a id="sym-576875"></a>

## UPCGHiGenGridSizeSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGHiGenGridSize.h, строка 44 · prototype

```
TArray<FPCGPinProperties> UPCGHiGenGridSizeSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567118)

<a id="sym-576876"></a>

## UPCGHiGenGridSizeSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGHiGenGridSize.h, строка 45 · prototype

```
FPCGElementPtr UPCGHiGenGridSizeSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567119)

<a id="sym-576877"></a>

## FPCGHiGenGridSizeElement::GetDependenciesCrc

Plugins/PCG/Source/PCG/Public/Elements/PCGHiGenGridSize.h, строка 59 · prototype

```
void FPCGHiGenGridSizeElement::GetDependenciesCrc(const FPCGGetDependenciesCrcParams & InParams,FPCGCrc & OutCrc) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567126)

<a id="sym-576878"></a>

## FPCGHiGenGridSizeElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGHiGenGridSize.h, строка 62 · prototype

```
bool FPCGHiGenGridSizeElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567125)

<a id="sym-576879"></a>

## FPCGHiGenGridSizeElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGHiGenGridSize.h, строка 63 · function

```
bool FPCGHiGenGridSizeElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–63

```
63 Возвращает true
```

<a id="sym-576880"></a>

## FPCGHiGenGridSizeElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/PCGHiGenGridSize.h, строка 64 · prototype

```
bool FPCGHiGenGridSizeElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567127)

<a id="sym-576881"></a>

## UPCGIndirectionSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGIndirectionElement.h, строка 28 · prototype

```
FName UPCGIndirectionSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567129)

<a id="sym-576882"></a>

## UPCGIndirectionSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGIndirectionElement.h, строка 29 · prototype

```
FText UPCGIndirectionSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567130)

<a id="sym-576883"></a>

## UPCGIndirectionSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGIndirectionElement.h, строка 30 · prototype

```
FText UPCGIndirectionSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567131)

<a id="sym-576884"></a>

## UPCGIndirectionSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGIndirectionElement.h, строка 31 · function

```
EPCGSettingsType UPCGIndirectionSettings::GetType() const
```

AST · строки 31–31

```
31 Возвращает EPCGSettingsType::Generic
```

<a id="sym-576885"></a>

## UPCGIndirectionSettings::GetStaticTrackedKeys

Plugins/PCG/Source/PCG/Public/Elements/PCGIndirectionElement.h, строка 32 · prototype

```
void UPCGIndirectionSettings::GetStaticTrackedKeys(FPCGSelectionKeyToSettingsMap & OutKeysToSettings,TArray<TObjectPtr<const UPCGGraph>> & OutVisitedGraphs) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567128)

<a id="sym-576886"></a>

## UPCGIndirectionSettings::CanDynamicallyTrackKeys

Plugins/PCG/Source/PCG/Public/Elements/PCGIndirectionElement.h, строка 33 · function

```
bool UPCGIndirectionSettings::CanDynamicallyTrackKeys() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-576887"></a>

## UPCGIndirectionSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGIndirectionElement.h, строка 35 · prototype

```
FString UPCGIndirectionSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567132)

<a id="sym-576888"></a>

## UPCGIndirectionSettings::HasFlippedTitleLines

Plugins/PCG/Source/PCG/Public/Elements/PCGIndirectionElement.h, строка 36 · function

```
bool UPCGIndirectionSettings::HasFlippedTitleLines() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-576889"></a>

## UPCGIndirectionSettings::CanCullTaskIfUnwired

Plugins/PCG/Source/PCG/Public/Elements/PCGIndirectionElement.h, строка 38 · function

```
bool UPCGIndirectionSettings::CanCullTaskIfUnwired() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-576890"></a>

## UPCGIndirectionSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGIndirectionElement.h, строка 42 · function

```
EPCGChangeType UPCGIndirectionSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 42–42

```
42 Возвращает Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic
```

<a id="sym-576891"></a>

## UPCGIndirectionSettings::IsGPUFriendly

Plugins/PCG/Source/PCG/Public/Elements/PCGIndirectionElement.h, строка 43 · function

```
bool UPCGIndirectionSettings::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-576892"></a>

## UPCGIndirectionSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGIndirectionElement.h, строка 45 · prototype

```
TArray<FPCGPinProperties> UPCGIndirectionSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567133)

<a id="sym-576893"></a>

## UPCGIndirectionSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGIndirectionElement.h, строка 46 · prototype

```
TArray<FPCGPinProperties> UPCGIndirectionSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567134)

<a id="sym-576894"></a>

## UPCGIndirectionSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGIndirectionElement.h, строка 48 · prototype

```
FPCGElementPtr UPCGIndirectionSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567135)

<a id="sym-576895"></a>

## FPCGIndirectionContext::~FPCGIndirectionContext

Plugins/PCG/Source/PCG/Public/Elements/PCGIndirectionElement.h, строка 75 · prototype

```
FPCGIndirectionContext::~FPCGIndirectionContext()
```

[Разбор связанной реализации](symbols-0568.md#sym-567137)

<a id="sym-576896"></a>

## FPCGIndirectionContext::SetupInnerContext

Plugins/PCG/Source/PCG/Public/Elements/PCGIndirectionElement.h, строка 77 · prototype

```
void FPCGIndirectionContext::SetupInnerContext()
```

[Разбор связанной реализации](symbols-0568.md#sym-567138)

<a id="sym-576897"></a>

## FPCGIndirectionContext::AddExtraStructReferencedObjects

Plugins/PCG/Source/PCG/Public/Elements/PCGIndirectionElement.h, строка 79 · prototype

```
void FPCGIndirectionContext::AddExtraStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0568.md#sym-567139)

<a id="sym-576898"></a>

## FPCGIndirectionElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGIndirectionElement.h, строка 93 · function

```
bool FPCGIndirectionElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 93–93

```
93 Возвращает false
```

<a id="sym-576899"></a>

## FPCGIndirectionElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGIndirectionElement.h, строка 94 · prototype

```
bool FPCGIndirectionElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567136)

<a id="sym-576900"></a>

## FPCGIndirectionElement::CreateContext

Plugins/PCG/Source/PCG/Public/Elements/PCGIndirectionElement.h, строка 97 · prototype

```
FPCGContext * FPCGIndirectionElement::CreateContext()
```

[Разбор связанной реализации](symbols-0568.md#sym-567140)

<a id="sym-576901"></a>

## FPCGIndirectionElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGIndirectionElement.h, строка 98 · prototype

```
bool FPCGIndirectionElement::PrepareDataInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567141)

<a id="sym-576902"></a>

## FPCGIndirectionElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGIndirectionElement.h, строка 99 · prototype

```
bool FPCGIndirectionElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567142)

<a id="sym-576903"></a>

## FPCGIndirectionElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/PCGIndirectionElement.h, строка 100 · function

```
bool FPCGIndirectionElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–100

```
100 Возвращает true
```

<a id="sym-576904"></a>

## FPCGIndirectionElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGIndirectionElement.h, строка 101 · function

```
bool FPCGIndirectionElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 101–101

```
101 Возвращает true
```

<a id="sym-576905"></a>

## UPCGInnerIntersectionSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGInnerIntersectionElement.h, строка 18 · function

```
FName UPCGInnerIntersectionSettings::GetDefaultNodeName() const
```

AST · строки 18–18

```
18 Возвращает FName(TEXT("Inner Intersection"))
```

<a id="sym-576906"></a>

## UPCGInnerIntersectionSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGInnerIntersectionElement.h, строка 19 · function

```
FText UPCGInnerIntersectionSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGInnerIntersectionSettings", "NodeTitle", "Inner Intersection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("PCGInnerIntersectionSettings", "NodeTitle", "Inner Intersection")
```

<a id="sym-576907"></a>

## UPCGInnerIntersectionSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGInnerIntersectionElement.h, строка 20 · prototype

```
FText UPCGInnerIntersectionSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567143)

<a id="sym-576908"></a>

## UPCGInnerIntersectionSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGInnerIntersectionElement.h, строка 21 · function

```
EPCGSettingsType UPCGInnerIntersectionSettings::GetType() const
```

AST · строки 21–21

```
21 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-576909"></a>

## UPCGInnerIntersectionSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGInnerIntersectionElement.h, строка 25 · prototype

```
TArray<FPCGPinProperties> UPCGInnerIntersectionSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567144)

<a id="sym-576910"></a>

## UPCGInnerIntersectionSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGInnerIntersectionElement.h, строка 26 · prototype

```
TArray<FPCGPinProperties> UPCGInnerIntersectionSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567145)

<a id="sym-576911"></a>

## UPCGInnerIntersectionSettings::OnlyPassThroughOneEdgeWhenDisabled

Plugins/PCG/Source/PCG/Public/Elements/PCGInnerIntersectionElement.h, строка 29 · function

```
bool UPCGInnerIntersectionSettings::OnlyPassThroughOneEdgeWhenDisabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-576912"></a>

## UPCGInnerIntersectionSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGInnerIntersectionElement.h, строка 32 · prototype

```
FPCGElementPtr UPCGInnerIntersectionSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567146)

<a id="sym-576913"></a>

## FPCGInnerIntersectionElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGInnerIntersectionElement.h, строка 47 · prototype

```
bool FPCGInnerIntersectionElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567147)

<a id="sym-576914"></a>

## FPCGInnerIntersectionElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGInnerIntersectionElement.h, строка 48 · function

```
bool FPCGInnerIntersectionElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-576915"></a>

## FPCGLoadObjectsFromPathContext::InitializeAndRequestLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGLoadObjectsContext.h, строка 11 · prototype

```
bool FPCGLoadObjectsFromPathContext::InitializeAndRequestLoad(FName InputPinName,const FPCGAttributePropertyInputSelector & InputAttributeSelector,const TArray<FSoftObjectPath> & StaticObjectPaths,bool bPersistAllData,bool bSilenceErrorOnEmptyObjectPath,bool bSynchronousLoad)
```

[Разбор связанной реализации](symbols-0568.md#sym-567148)

<a id="sym-576916"></a>

## UPCGLoopSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGLoopElement.h, строка 17 · prototype

```
void UPCGLoopSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0568.md#sym-567153)

<a id="sym-576917"></a>

## UPCGLoopSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGLoopElement.h, строка 23 · function

```
FName UPCGLoopSettings::GetDefaultNodeName() const
```

AST · строки 23–23

```
23 Возвращает FName(TEXT("Loop"))
```

<a id="sym-576918"></a>

## UPCGLoopSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGLoopElement.h, строка 24 · prototype

```
FText UPCGLoopSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567149)

<a id="sym-576919"></a>

## UPCGLoopSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGLoopElement.h, строка 25 · prototype

```
FText UPCGLoopSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567150)

<a id="sym-576920"></a>

## UPCGLoopSettings::ApplyDeprecation

Plugins/PCG/Source/PCG/Public/Elements/PCGLoopElement.h, строка 26 · prototype

```
void UPCGLoopSettings::ApplyDeprecation(UPCGNode * InOutNode)
```

[Разбор связанной реализации](symbols-0568.md#sym-567151)

<a id="sym-576921"></a>

## UPCGLoopSettings::GetPinExtraIcon

Plugins/PCG/Source/PCG/Public/Elements/PCGLoopElement.h, строка 27 · prototype

```
bool UPCGLoopSettings::GetPinExtraIcon(const UPCGPin * InPin,FName & OutExtraIcon,FText & OutTooltip) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567152)

<a id="sym-576922"></a>

## UPCGLoopSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGLoopElement.h, строка 32 · function

```
EPCGChangeType UPCGLoopSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 32–32

```
32 Возвращает Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic
```

<a id="sym-576923"></a>

## UPCGLoopSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGLoopElement.h, строка 34 · prototype

```
FPCGElementPtr UPCGLoopSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567155)

<a id="sym-576924"></a>

## UPCGLoopSettings::IsDynamicGraph

Plugins/PCG/Source/PCG/Public/Elements/PCGLoopElement.h, строка 39 · function

```
bool UPCGLoopSettings::IsDynamicGraph() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-576925"></a>

## UPCGLoopSettings::GetLoopPinNames

Plugins/PCG/Source/PCG/Public/Elements/PCGLoopElement.h, строка 43 · prototype

```
void UPCGLoopSettings::GetLoopPinNames(FPCGContext * Context,TArray<FName> & LoopPinNames,TArray<FName> & FeedbackPinNames,bool bQuiet) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567154)

Комментарий исходника

```
This method is used to retrieve the loop & feedback pin names either from the graph (if using the default pin usage) or from the comma-separated list otherwise.
```

<a id="sym-576926"></a>

## FPCGLoopElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGLoopElement.h, строка 72 · prototype

```
bool FPCGLoopElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567156)

<a id="sym-576927"></a>

## FPCGLoopElement::PrepareLoopDataCollections

Plugins/PCG/Source/PCG/Public/Elements/PCGLoopElement.h, строка 73 · prototype

```
void FPCGLoopElement::PrepareLoopDataCollections(FPCGContext * Context,const UPCGLoopSettings * Settings,TArray<FPCGDataCollection> & LoopDataCollection,FPCGDataCollection & FeedbackDataCollection,TArray<FName> & FeedbackPinNames,FPCGDataCollection & FixedInputDataCollection) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567158)

<a id="sym-576928"></a>

## FPCGLoopInputForwardingElement::FPCGLoopInputForwardingElement

Plugins/PCG/Source/PCG/Public/Elements/PCGLoopElement.h, строка 80 · prototype

```
FPCGLoopInputForwardingElement::FPCGLoopInputForwardingElement(const FPCGDataCollection & StaticInputToForward,FPCGTaskId InPreviousIterationTaskId,const TArray<FName> & InFeedbackPinNames)
```

[Разбор связанной реализации](symbols-0568.md#sym-567159)

<a id="sym-576929"></a>

## FPCGLoopInputForwardingElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGLoopElement.h, строка 83 · prototype

```
bool FPCGLoopInputForwardingElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567160)

<a id="sym-576930"></a>

## UPCGMakeConcreteSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGMakeConcreteElement.h, строка 18 · function

```
FName UPCGMakeConcreteSettings::GetDefaultNodeName() const
```

AST · строки 18–18

```
18 Возвращает FName(TEXT("MakeConcrete"))
```

<a id="sym-576931"></a>

## UPCGMakeConcreteSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGMakeConcreteElement.h, строка 19 · prototype

```
FText UPCGMakeConcreteSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567162)

<a id="sym-576932"></a>

## UPCGMakeConcreteSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGMakeConcreteElement.h, строка 20 · prototype

```
FText UPCGMakeConcreteSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567163)

<a id="sym-576933"></a>

## UPCGMakeConcreteSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGMakeConcreteElement.h, строка 21 · function

```
EPCGSettingsType UPCGMakeConcreteSettings::GetType() const
```

AST · строки 21–21

```
21 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-576934"></a>

## UPCGMakeConcreteSettings::ShouldDrawNodeCompact

Plugins/PCG/Source/PCG/Public/Elements/PCGMakeConcreteElement.h, строка 22 · function

```
bool UPCGMakeConcreteSettings::ShouldDrawNodeCompact() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-576935"></a>

## UPCGMakeConcreteSettings::HasExecutionDependencyPin

Plugins/PCG/Source/PCG/Public/Elements/PCGMakeConcreteElement.h, строка 24 · function

```
bool UPCGMakeConcreteSettings::HasExecutionDependencyPin() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-576936"></a>

## UPCGMakeConcreteSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGMakeConcreteElement.h, строка 27 · prototype

```
TArray<FPCGPinProperties> UPCGMakeConcreteSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567164)

<a id="sym-576937"></a>

## UPCGMakeConcreteSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGMakeConcreteElement.h, строка 28 · prototype

```
FPCGElementPtr UPCGMakeConcreteSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567165)

<a id="sym-576938"></a>

## FPCGMakeConcreteElement::ShouldComputeFullOutputDataCrc

Plugins/PCG/Source/PCG/Public/Elements/PCGMakeConcreteElement.h, строка 36 · function

```
bool FPCGMakeConcreteElement::ShouldComputeFullOutputDataCrc(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-576939"></a>

## FPCGMakeConcreteElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGMakeConcreteElement.h, строка 39 · prototype

```
bool FPCGMakeConcreteElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567166)

<a id="sym-576940"></a>

## FPCGMakeConcreteElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGMakeConcreteElement.h, строка 40 · function

```
bool FPCGMakeConcreteElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-576941"></a>

## FPCGMakeConcreteElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGMakeConcreteElement.h, строка 41 · function

```
EPCGElementExecutionLoopMode FPCGMakeConcreteElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 41–41

```
41 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-576942"></a>

## FPCGMatchAndSetAttributesExecutionState::~FPCGMatchAndSetAttributesExecutionState

Plugins/PCG/Source/PCG/Public/Elements/PCGMatchAndSetAttributes.h, строка 17 · prototype

```
FPCGMatchAndSetAttributesExecutionState::~FPCGMatchAndSetAttributesExecutionState()
```

[Разбор связанной реализации](symbols-0568.md#sym-567203)

<a id="sym-576943"></a>

## FPCGMatchAndSetAttributesIterationState::~FPCGMatchAndSetAttributesIterationState

Plugins/PCG/Source/PCG/Public/Elements/PCGMatchAndSetAttributes.h, строка 24 · prototype

```
FPCGMatchAndSetAttributesIterationState::~FPCGMatchAndSetAttributesIterationState()
```

[Разбор связанной реализации](symbols-0568.md#sym-567204)

<a id="sym-576944"></a>

## UPCGMatchAndSetAttributesSettings::UPCGMatchAndSetAttributesSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGMatchAndSetAttributes.h, строка 53 · prototype

```
UPCGMatchAndSetAttributesSettings::UPCGMatchAndSetAttributesSettings()
```

[Разбор связанной реализации](symbols-0568.md#sym-567167)

<a id="sym-576945"></a>

## UPCGMatchAndSetAttributesSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGMatchAndSetAttributes.h, строка 57 · prototype

```
FName UPCGMatchAndSetAttributesSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567168)

<a id="sym-576946"></a>

## UPCGMatchAndSetAttributesSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGMatchAndSetAttributes.h, строка 58 · prototype

```
FText UPCGMatchAndSetAttributesSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567169)

<a id="sym-576947"></a>

## UPCGMatchAndSetAttributesSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGMatchAndSetAttributes.h, строка 59 · prototype

```
FText UPCGMatchAndSetAttributesSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567170)

<a id="sym-576948"></a>

## UPCGMatchAndSetAttributesSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGMatchAndSetAttributes.h, строка 60 · function

```
EPCGSettingsType UPCGMatchAndSetAttributesSettings::GetType() const
```

AST · строки 60–60

```
60 Возвращает EPCGSettingsType::Metadata
```

<a id="sym-576949"></a>

## UPCGMatchAndSetAttributesSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGMatchAndSetAttributes.h, строка 61 · function

```
bool UPCGMatchAndSetAttributesSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–61

```
61 Возвращает true
```

<a id="sym-576950"></a>

## UPCGMatchAndSetAttributesSettings::ApplyDeprecationBeforeUpdatePins

Plugins/PCG/Source/PCG/Public/Elements/PCGMatchAndSetAttributes.h, строка 62 · prototype

```
void UPCGMatchAndSetAttributesSettings::ApplyDeprecationBeforeUpdatePins(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InputPins,TArray<TObjectPtr<UPCGPin>> & OutputPins)
```

[Разбор связанной реализации](symbols-0568.md#sym-567171)

<a id="sym-576951"></a>

## UPCGMatchAndSetAttributesSettings::UseSeed

Plugins/PCG/Source/PCG/Public/Elements/PCGMatchAndSetAttributes.h, строка 64 · prototype

```
bool UPCGMatchAndSetAttributesSettings::UseSeed() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567173)

<a id="sym-576952"></a>

## UPCGMatchAndSetAttributesSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGMatchAndSetAttributes.h, строка 67 · prototype

```
TArray<FPCGPinProperties> UPCGMatchAndSetAttributesSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567174)

<a id="sym-576953"></a>

## UPCGMatchAndSetAttributesSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGMatchAndSetAttributes.h, строка 68 · prototype

```
TArray<FPCGPinProperties> UPCGMatchAndSetAttributesSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567175)

<a id="sym-576954"></a>

## UPCGMatchAndSetAttributesSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGMatchAndSetAttributes.h, строка 69 · prototype

```
FPCGElementPtr UPCGMatchAndSetAttributesSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567177)

<a id="sym-576955"></a>

## UPCGMatchAndSetAttributesSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGMatchAndSetAttributes.h, строка 71 · prototype

```
EPCGChangeType UPCGMatchAndSetAttributesSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567176)

<a id="sym-576956"></a>

## FPCGMatchAndSetAttributesElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGMatchAndSetAttributes.h, строка 134 · prototype

```
bool FPCGMatchAndSetAttributesElement::PrepareDataInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567205)

<a id="sym-576957"></a>

## FPCGMatchAndSetAttributesElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGMatchAndSetAttributes.h, строка 135 · prototype

```
bool FPCGMatchAndSetAttributesElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567209)

<a id="sym-576958"></a>

## FPCGMatchAndSetAttributesElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGMatchAndSetAttributes.h, строка 136 · function

```
EPCGElementExecutionLoopMode FPCGMatchAndSetAttributesElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 136–136

```
136 Возвращает EPCGElementExecutionLoopMode::PrimaryPinAndBroadcastablePins
```

<a id="sym-576959"></a>

## FPCGMatchAndSetAttributesElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGMatchAndSetAttributes.h, строка 137 · function

```
bool FPCGMatchAndSetAttributesElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 137–137

```
137 Возвращает true
```

<a id="sym-576960"></a>

## UPCGMergeAttributesSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGMergeAttributes.h, строка 19 · function

```
FName UPCGMergeAttributesSettings::GetDefaultNodeName() const
```

Возвращает результат TEXT с аргументами "MergeAttributes". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает TEXT("MergeAttributes")
```

<a id="sym-576961"></a>

## UPCGMergeAttributesSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGMergeAttributes.h, строка 20 · prototype

```
FText UPCGMergeAttributesSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567211)

<a id="sym-576962"></a>

## UPCGMergeAttributesSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGMergeAttributes.h, строка 21 · prototype

```
FText UPCGMergeAttributesSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567212)

<a id="sym-576963"></a>

## UPCGMergeAttributesSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGMergeAttributes.h, строка 22 · function

```
EPCGSettingsType UPCGMergeAttributesSettings::GetType() const
```

AST · строки 22–22

```
22 Возвращает EPCGSettingsType::Metadata
```

<a id="sym-576964"></a>

## UPCGMergeAttributesSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGMergeAttributes.h, строка 27 · prototype

```
TArray<FPCGPinProperties> UPCGMergeAttributesSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567213)

<a id="sym-576965"></a>

## UPCGMergeAttributesSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGMergeAttributes.h, строка 28 · prototype

```
FPCGElementPtr UPCGMergeAttributesSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567214)

<a id="sym-576966"></a>

## UPCGMergeAttributesSettings::GetDynamicInputPinsBaseLabel

Plugins/PCG/Source/PCG/Public/Elements/PCGMergeAttributes.h, строка 32 · prototype

```
FName UPCGMergeAttributesSettings::GetDynamicInputPinsBaseLabel() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567215)

Комментарий исходника

```
~Begin UPCGDynamicSettings interface
```

<a id="sym-576967"></a>

## UPCGMergeAttributesSettings::StaticInputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGMergeAttributes.h, строка 34 · prototype

```
TArray<FPCGPinProperties> UPCGMergeAttributesSettings::StaticInputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567216)

Комментарий исходника

```
The input pin properties that are statically defined
```

<a id="sym-576968"></a>

## UPCGMergeAttributesSettings::AddDefaultDynamicInputPin

Plugins/PCG/Source/PCG/Public/Elements/PCGMergeAttributes.h, строка 38 · prototype

```
void UPCGMergeAttributesSettings::AddDefaultDynamicInputPin()
```

[Разбор связанной реализации](symbols-0568.md#sym-567217)

<a id="sym-576969"></a>

## FPCGMergeAttributesElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGMergeAttributes.h, строка 49 · prototype

```
bool FPCGMergeAttributesElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567218)

<a id="sym-576970"></a>

## UPCGMergeSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGMergeElement.h, строка 27 · function

```
FName UPCGMergeSettings::GetDefaultNodeName() const
```

AST · строки 27–27

```
27 Возвращает FName(TEXT("MergePoints"))
```

<a id="sym-576971"></a>

## UPCGMergeSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGMergeElement.h, строка 28 · function

```
FText UPCGMergeSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGMergeSettings", "NodeTitle", "Merge Points". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает NSLOCTEXT("PCGMergeSettings", "NodeTitle", "Merge Points")
```

<a id="sym-576972"></a>

## UPCGMergeSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGMergeElement.h, строка 29 · prototype

```
FText UPCGMergeSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567219)

<a id="sym-576973"></a>

## UPCGMergeSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGMergeElement.h, строка 30 · function

```
EPCGSettingsType UPCGMergeSettings::GetType() const
```

AST · строки 30–30

```
30 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-576974"></a>

## UPCGMergeSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGMergeElement.h, строка 33 · prototype

```
TArray<FPCGPinProperties> UPCGMergeSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567220)

<a id="sym-576975"></a>

## UPCGMergeSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGMergeElement.h, строка 36 · prototype

```
FPCGElementPtr UPCGMergeSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567221)

<a id="sym-576976"></a>

## UPCGMergeSettings::GetDynamicInputPinsBaseLabel

Plugins/PCG/Source/PCG/Public/Elements/PCGMergeElement.h, строка 40 · prototype

```
FName UPCGMergeSettings::GetDynamicInputPinsBaseLabel() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567222)

Комментарий исходника

```
~Begin UPCGDynamicSettings interface
```

<a id="sym-576977"></a>

## UPCGMergeSettings::StaticInputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGMergeElement.h, строка 42 · prototype

```
TArray<FPCGPinProperties> UPCGMergeSettings::StaticInputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567223)

Комментарий исходника

```
The input pin properties that are statically defined
```

<a id="sym-576978"></a>

## UPCGMergeSettings::AddDefaultDynamicInputPin

Plugins/PCG/Source/PCG/Public/Elements/PCGMergeElement.h, строка 46 · prototype

```
void UPCGMergeSettings::AddDefaultDynamicInputPin()
```

[Разбор связанной реализации](symbols-0568.md#sym-567224)

<a id="sym-576979"></a>

## FPCGMergeElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGMergeElement.h, строка 61 · prototype

```
bool FPCGMergeElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567225)

<a id="sym-576980"></a>

## FPCGMergeElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGMergeElement.h, строка 62 · function

```
bool FPCGMergeElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–62

```
62 Возвращает true
```

<a id="sym-576981"></a>

## UPCGMutateSeedSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGMutateSeed.h, строка 21 · function

```
FName UPCGMutateSeedSettings::GetDefaultNodeName() const
```

AST · строки 21–21

```
21 Возвращает FName(TEXT("MutateSeed"))
```

<a id="sym-576982"></a>

## UPCGMutateSeedSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGMutateSeed.h, строка 22 · function

```
FText UPCGMutateSeedSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGMutateSeedElement", "NodeTitle", "Mutate Seed". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает NSLOCTEXT("PCGMutateSeedElement", "NodeTitle", "Mutate Seed")
```

<a id="sym-576983"></a>

## UPCGMutateSeedSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGMutateSeed.h, строка 23 · function

```
FText UPCGMutateSeedSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGMutateSeedElement", "NodeTooltip", "Applies a new random seed from point input.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает NSLOCTEXT("PCGMutateSeedElement", "NodeTooltip", "Applies a new random seed from point input.")
```

<a id="sym-576984"></a>

## UPCGMutateSeedSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGMutateSeed.h, строка 24 · function

```
EPCGSettingsType UPCGMutateSeedSettings::GetType() const
```

AST · строки 24–24

```
24 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-576985"></a>

## UPCGMutateSeedSettings::UseSeed

Plugins/PCG/Source/PCG/Public/Elements/PCGMutateSeed.h, строка 26 · function

```
bool UPCGMutateSeedSettings::UseSeed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-576986"></a>

## UPCGMutateSeedSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGMutateSeed.h, строка 29 · function

```
TArray<FPCGPinProperties> UPCGMutateSeedSettings::InputPinProperties() const
```

Возвращает результат Super::DefaultPointInputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает Super::DefaultPointInputPinProperties()
```

<a id="sym-576987"></a>

## UPCGMutateSeedSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGMutateSeed.h, строка 30 · function

```
TArray<FPCGPinProperties> UPCGMutateSeedSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-576988"></a>

## UPCGMutateSeedSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGMutateSeed.h, строка 31 · prototype

```
FPCGElementPtr UPCGMutateSeedSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567226)

<a id="sym-576989"></a>

## FPCGMutateSeedElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGMutateSeed.h, строка 38 · prototype

```
bool FPCGMutateSeedElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567228)

<a id="sym-576990"></a>

## FPCGMutateSeedElement::GetPropertiesToAllocate

Plugins/PCG/Source/PCG/Public/Elements/PCGMutateSeed.h, строка 39 · prototype

```
EPCGPointNativeProperties FPCGMutateSeedElement::GetPropertiesToAllocate(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567227)

<a id="sym-576991"></a>

## FPCGMutateSeedElement::ShouldCopyPoints

Plugins/PCG/Source/PCG/Public/Elements/PCGMutateSeed.h, строка 40 · function

```
bool FPCGMutateSeedElement::ShouldCopyPoints() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-576992"></a>

## FPCGMutateSeedElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGMutateSeed.h, строка 41 · function

```
bool FPCGMutateSeedElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-576993"></a>

## UPCGNormalToDensitySettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGNormalToDensity.h, строка 32 · function

```
FName UPCGNormalToDensitySettings::GetDefaultNodeName() const
```

AST · строки 32–32

```
32 Возвращает FName(TEXT("NormalToDensity"))
```

<a id="sym-576994"></a>

## UPCGNormalToDensitySettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGNormalToDensity.h, строка 33 · function

```
FText UPCGNormalToDensitySettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGNormalToDensitySettings", "NodeTitle", "Normal To Density". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает NSLOCTEXT("PCGNormalToDensitySettings", "NodeTitle", "Normal To Density")
```

<a id="sym-576995"></a>

## UPCGNormalToDensitySettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGNormalToDensity.h, строка 34 · function

```
EPCGSettingsType UPCGNormalToDensitySettings::GetType() const
```

AST · строки 34–34

```
34 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-576996"></a>

## UPCGNormalToDensitySettings::DisplayExecuteOnGPUSetting

Plugins/PCG/Source/PCG/Public/Elements/PCGNormalToDensity.h, строка 36 · function

```
bool UPCGNormalToDensitySettings::DisplayExecuteOnGPUSetting() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-576997"></a>

## UPCGNormalToDensitySettings::CreateKernels

Plugins/PCG/Source/PCG/Public/Elements/PCGNormalToDensity.h, строка 37 · prototype

```
void UPCGNormalToDensitySettings::CreateKernels(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,const UPCGNode * InNode,TArray<UPCGComputeKernel * > & OutKernels,TArray<FPCGKernelEdge> & OutEdges) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567230)

<a id="sym-576998"></a>

## UPCGNormalToDensitySettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGNormalToDensity.h, строка 42 · function

```
TArray<FPCGPinProperties> UPCGNormalToDensitySettings::InputPinProperties() const
```

Возвращает результат Super::DefaultPointInputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает Super::DefaultPointInputPinProperties()
```

<a id="sym-576999"></a>

## UPCGNormalToDensitySettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGNormalToDensity.h, строка 43 · function

```
TArray<FPCGPinProperties> UPCGNormalToDensitySettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-577000"></a>

## UPCGNormalToDensitySettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGNormalToDensity.h, строка 44 · prototype

```
FPCGElementPtr UPCGNormalToDensitySettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567231)

