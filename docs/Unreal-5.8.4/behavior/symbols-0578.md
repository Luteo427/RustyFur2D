# Записи 577001–578000

[По модулям](README.md) · [Предыдущий том](symbols-0577.md) · [Следующий том](symbols-0579.md)

<a id="sym-577001"></a>

## FPCGNormalToDensityElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGNormalToDensity.h, строка 69 · prototype

```
bool FPCGNormalToDensityElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567233)

<a id="sym-577002"></a>

## FPCGNormalToDensityElement::GetPropertiesToAllocate

Plugins/PCG/Source/PCG/Public/Elements/PCGNormalToDensity.h, строка 70 · prototype

```
EPCGPointNativeProperties FPCGNormalToDensityElement::GetPropertiesToAllocate(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567232)

<a id="sym-577003"></a>

## FPCGNormalToDensityElement::ShouldCopyPoints

Plugins/PCG/Source/PCG/Public/Elements/PCGNormalToDensity.h, строка 71 · function

```
bool FPCGNormalToDensityElement::ShouldCopyPoints() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–71

```
71 Возвращает true
```

<a id="sym-577004"></a>

## FPCGNormalToDensityElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGNormalToDensity.h, строка 72 · function

```
bool FPCGNormalToDensityElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 72–72

```
72 Возвращает true
```

<a id="sym-577005"></a>

## UPCGNumberOfElementsSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGNumberOfElements.h, строка 25 · function

```
FName UPCGNumberOfElementsSettings::GetDefaultNodeName() const
```

AST · строки 25–25

```
25 Возвращает FName(TEXT("GetElementsCount"))
```

<a id="sym-577006"></a>

## UPCGNumberOfElementsSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGNumberOfElements.h, строка 26 · function

```
FText UPCGNumberOfElementsSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGNumberOfElementsSettings", "NodeTitleElement", "Get Element Count". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает NSLOCTEXT("PCGNumberOfElementsSettings", "NodeTitleElement", "Get Element Count")
```

<a id="sym-577007"></a>

## UPCGNumberOfElementsSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGNumberOfElements.h, строка 27 · function

```
FText UPCGNumberOfElementsSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGNumberOfElementsSettings", "NodeTooltipElement", "Return the number of elements in the input data.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает NSLOCTEXT("PCGNumberOfElementsSettings", "NodeTooltipElement", "Return the number of elements in the input data.")
```

<a id="sym-577008"></a>

## UPCGNumberOfElementsSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGNumberOfElements.h, строка 28 · function

```
EPCGSettingsType UPCGNumberOfElementsSettings::GetType() const
```

AST · строки 28–28

```
28 Возвращает EPCGSettingsType::Metadata
```

<a id="sym-577009"></a>

## UPCGNumberOfElementsSettings::GetNodeTitleAliases

Plugins/PCG/Source/PCG/Public/Elements/PCGNumberOfElements.h, строка 29 · function

```
TArray<FText> UPCGNumberOfElementsSettings::GetNodeTitleAliases() const
```

AST · строки 29–29

```
29 Возвращает {NSLOCTEXT("PCGNumberOfElementsElement", "NodeTitleAlias", "Get Points Count")}
```

<a id="sym-577010"></a>

## UPCGNumberOfElementsSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGNumberOfElements.h, строка 33 · prototype

```
TArray<FPCGPinProperties> UPCGNumberOfElementsSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567250)

<a id="sym-577011"></a>

## UPCGNumberOfElementsSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGNumberOfElements.h, строка 34 · prototype

```
FPCGElementPtr UPCGNumberOfElementsSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567251)

<a id="sym-577012"></a>

## FPCGNumberOfElementsElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGNumberOfElements.h, строка 45 · prototype

```
bool FPCGNumberOfElementsElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567252)

<a id="sym-577013"></a>

## FPCGNumberOfElementsElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGNumberOfElements.h, строка 46 · function

```
bool FPCGNumberOfElementsElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-577014"></a>

## UPCGOuterIntersectionSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGOuterIntersectionElement.h, строка 27 · function

```
FName UPCGOuterIntersectionSettings::GetDefaultNodeName() const
```

AST · строки 27–27

```
27 Возвращает FName(TEXT("Intersection"))
```

<a id="sym-577015"></a>

## UPCGOuterIntersectionSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGOuterIntersectionElement.h, строка 28 · function

```
FText UPCGOuterIntersectionSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGOuterIntersectionElement", "NodeTitle", "Intersection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает NSLOCTEXT("PCGOuterIntersectionElement", "NodeTitle", "Intersection")
```

<a id="sym-577016"></a>

## UPCGOuterIntersectionSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGOuterIntersectionElement.h, строка 29 · prototype

```
FText UPCGOuterIntersectionSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567256)

<a id="sym-577017"></a>

## UPCGOuterIntersectionSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGOuterIntersectionElement.h, строка 30 · function

```
EPCGSettingsType UPCGOuterIntersectionSettings::GetType() const
```

AST · строки 30–30

```
30 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-577018"></a>

## UPCGOuterIntersectionSettings::OnlyPassThroughOneEdgeWhenDisabled

Plugins/PCG/Source/PCG/Public/Elements/PCGOuterIntersectionElement.h, строка 33 · function

```
bool UPCGOuterIntersectionSettings::OnlyPassThroughOneEdgeWhenDisabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-577019"></a>

## UPCGOuterIntersectionSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGOuterIntersectionElement.h, строка 36 · prototype

```
TArray<FPCGPinProperties> UPCGOuterIntersectionSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567255)

<a id="sym-577020"></a>

## UPCGOuterIntersectionSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGOuterIntersectionElement.h, строка 37 · prototype

```
FPCGElementPtr UPCGOuterIntersectionSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567257)

<a id="sym-577021"></a>

## UPCGOuterIntersectionSettings::GetDynamicInputPinsBaseLabel

Plugins/PCG/Source/PCG/Public/Elements/PCGOuterIntersectionElement.h, строка 41 · prototype

```
FName UPCGOuterIntersectionSettings::GetDynamicInputPinsBaseLabel() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567258)

Комментарий исходника

```
~Begin UPCGDynamicSettings interface
```

<a id="sym-577022"></a>

## UPCGOuterIntersectionSettings::StaticInputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGOuterIntersectionElement.h, строка 43 · prototype

```
TArray<FPCGPinProperties> UPCGOuterIntersectionSettings::StaticInputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567253)

Комментарий исходника

```
The input pin properties that are statically defined
```

<a id="sym-577023"></a>

## UPCGOuterIntersectionSettings::AddDefaultDynamicInputPin

Plugins/PCG/Source/PCG/Public/Elements/PCGOuterIntersectionElement.h, строка 47 · prototype

```
void UPCGOuterIntersectionSettings::AddDefaultDynamicInputPin()
```

[Разбор связанной реализации](symbols-0568.md#sym-567254)

<a id="sym-577024"></a>

## FPCGOuterIntersectionElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGOuterIntersectionElement.h, строка 68 · prototype

```
bool FPCGOuterIntersectionElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567259)

<a id="sym-577025"></a>

## FPCGOuterIntersectionElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGOuterIntersectionElement.h, строка 69 · function

```
EPCGElementExecutionLoopMode FPCGOuterIntersectionElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 69–69

```
69 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-577026"></a>

## FPCGOuterIntersectionElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGOuterIntersectionElement.h, строка 70 · function

```
bool FPCGOuterIntersectionElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–70

```
70 Возвращает true
```

<a id="sym-577027"></a>

## UPCGPartitionByActorDataLayersSettings::UPCGPartitionByActorDataLayersSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGPartitionByActorDataLayers.h, строка 17 · prototype

```
UPCGPartitionByActorDataLayersSettings::UPCGPartitionByActorDataLayersSettings()
```

[Разбор связанной реализации](symbols-0568.md#sym-567274)

<a id="sym-577028"></a>

## UPCGPartitionByActorDataLayersSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGPartitionByActorDataLayers.h, строка 21 · function

```
EPCGSettingsType UPCGPartitionByActorDataLayersSettings::GetType() const
```

AST · строки 21–21

```
21 Возвращает EPCGSettingsType::DataLayers
```

<a id="sym-577029"></a>

## UPCGPartitionByActorDataLayersSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGPartitionByActorDataLayers.h, строка 22 · function

```
FName UPCGPartitionByActorDataLayersSettings::GetDefaultNodeName() const
```

AST · строки 22–22

```
22 Возвращает FName(TEXT("PartitionByActorDataLayers"))
```

<a id="sym-577030"></a>

## UPCGPartitionByActorDataLayersSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGPartitionByActorDataLayers.h, строка 23 · function

```
FText UPCGPartitionByActorDataLayersSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGPartitionByActorDataLayersSettings", "NodeTitle", "Partition by Actor Data Layers". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает NSLOCTEXT("PCGPartitionByActorDataLayersSettings", "NodeTitle", "Partition by Actor Data Layers")
```

<a id="sym-577031"></a>

## UPCGPartitionByActorDataLayersSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGPartitionByActorDataLayers.h, строка 27 · prototype

```
TArray<FPCGPinProperties> UPCGPartitionByActorDataLayersSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567275)

<a id="sym-577032"></a>

## UPCGPartitionByActorDataLayersSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGPartitionByActorDataLayers.h, строка 28 · prototype

```
TArray<FPCGPinProperties> UPCGPartitionByActorDataLayersSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567276)

<a id="sym-577033"></a>

## UPCGPartitionByActorDataLayersSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGPartitionByActorDataLayers.h, строка 29 · prototype

```
FPCGElementPtr UPCGPartitionByActorDataLayersSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567277)

<a id="sym-577034"></a>

## UPCGPartitionByActorDataLayersSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGPartitionByActorDataLayers.h, строка 31 · prototype

```
EPCGChangeType UPCGPartitionByActorDataLayersSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567278)

<a id="sym-577035"></a>

## FPCGPartitionByActorDataLayersElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGPartitionByActorDataLayers.h, строка 55 · function

```
bool FPCGPartitionByActorDataLayersElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–55

```
55 Возвращает false
```

<a id="sym-577036"></a>

## FPCGPartitionByActorDataLayersElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGPartitionByActorDataLayers.h, строка 56 · function

```
bool FPCGPartitionByActorDataLayersElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-577037"></a>

## FPCGPartitionByActorDataLayersElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGPartitionByActorDataLayers.h, строка 58 · prototype

```
bool FPCGPartitionByActorDataLayersElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567279)

<a id="sym-577038"></a>

## FPCGPartitionByActorDataLayersElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGPartitionByActorDataLayers.h, строка 59 · function

```
bool FPCGPartitionByActorDataLayersElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-577039"></a>

## UPCGPathfindingSettings::UPCGPathfindingSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGPathfindingElement.h, строка 47 · prototype

```
UPCGPathfindingSettings::UPCGPathfindingSettings()
```

[Разбор связанной реализации](symbols-0568.md#sym-567282)

<a id="sym-577040"></a>

## UPCGPathfindingSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGPathfindingElement.h, строка 51 · function

```
FName UPCGPathfindingSettings::GetDefaultNodeName() const
```

AST · строки 51–51

```
51 Возвращает FName(TEXT("PathfindingElement"))
```

<a id="sym-577041"></a>

## UPCGPathfindingSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGPathfindingElement.h, строка 52 · function

```
FText UPCGPathfindingSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGPathfindingElement", "NodeTitle", "Pathfinding". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает NSLOCTEXT("PCGPathfindingElement", "NodeTitle", "Pathfinding")
```

<a id="sym-577042"></a>

## UPCGPathfindingSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGPathfindingElement.h, строка 53 · function

```
EPCGSettingsType UPCGPathfindingSettings::GetType() const
```

AST · строки 53–53

```
53 Возвращает EPCGSettingsType::Generic
```

<a id="sym-577043"></a>

## UPCGPathfindingSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGPathfindingElement.h, строка 54 · function

```
FText UPCGPathfindingSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGPathfindingElement", "NodeTooltip", "Finds the optimal path across the points of a given point cloud--should one exist--when provided a start and goal location, and a maximum jump distance between points. Can return a partial path.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает NSLOCTEXT("PCGPathfindingElement", "NodeTooltip", "Finds the optimal path across the points of a given point cloud--should one exist--when provided a start and goal location, and a maximum jump distance between points. Can return a partial path.")
```

<a id="sym-577044"></a>

## UPCGPathfindingSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGPathfindingElement.h, строка 58 · prototype

```
TArray<FPCGPinProperties> UPCGPathfindingSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567283)

<a id="sym-577045"></a>

## UPCGPathfindingSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGPathfindingElement.h, строка 59 · prototype

```
TArray<FPCGPinProperties> UPCGPathfindingSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567284)

<a id="sym-577046"></a>

## UPCGPathfindingSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGPathfindingElement.h, строка 60 · prototype

```
FPCGElementPtr UPCGPathfindingSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567285)

<a id="sym-577047"></a>

## UPCGPathfindingSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGPathfindingElement.h, строка 62 · prototype

```
EPCGChangeType UPCGPathfindingSettings::GetChangeTypeForProperty(FPropertyChangedEvent & PropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567286)

<a id="sym-577048"></a>

## FPCGPathfindingElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGPathfindingElement.h, строка 168 · prototype

```
bool FPCGPathfindingElement::IsCacheable(const UPCGSettings * InSettings) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567287)

<a id="sym-577049"></a>

## FPCGPathfindingElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGPathfindingElement.h, строка 171 · prototype

```
bool FPCGPathfindingElement::PrepareDataInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567288)

<a id="sym-577050"></a>

## FPCGPathfindingElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGPathfindingElement.h, строка 172 · prototype

```
bool FPCGPathfindingElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567298)

<a id="sym-577051"></a>

## FPCGPathfindingElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGPathfindingElement.h, строка 174 · function

```
bool FPCGPathfindingElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 174–174

```
174 Возвращает true
```

<a id="sym-577052"></a>

## UPCGPointExtentsModifierSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGPointExtentsModifier.h, строка 29 · function

```
FName UPCGPointExtentsModifierSettings::GetDefaultNodeName() const
```

AST · строки 29–29

```
29 Возвращает FName(TEXT("ExtentsModifier"))
```

<a id="sym-577053"></a>

## UPCGPointExtentsModifierSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGPointExtentsModifier.h, строка 30 · function

```
FText UPCGPointExtentsModifierSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGPointExtentsModifierSettings", "NodeTitle", "Extents Modifier". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает NSLOCTEXT("PCGPointExtentsModifierSettings", "NodeTitle", "Extents Modifier")
```

<a id="sym-577054"></a>

## UPCGPointExtentsModifierSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGPointExtentsModifier.h, строка 31 · function

```
EPCGSettingsType UPCGPointExtentsModifierSettings::GetType() const
```

AST · строки 31–31

```
31 Возвращает EPCGSettingsType::PointOps
```

<a id="sym-577055"></a>

## UPCGPointExtentsModifierSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGPointExtentsModifier.h, строка 36 · function

```
TArray<FPCGPinProperties> UPCGPointExtentsModifierSettings::InputPinProperties() const
```

Возвращает результат Super::DefaultPointInputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает Super::DefaultPointInputPinProperties()
```

<a id="sym-577056"></a>

## UPCGPointExtentsModifierSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGPointExtentsModifier.h, строка 37 · function

```
TArray<FPCGPinProperties> UPCGPointExtentsModifierSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-577057"></a>

## UPCGPointExtentsModifierSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGPointExtentsModifier.h, строка 38 · prototype

```
FPCGElementPtr UPCGPointExtentsModifierSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567300)

<a id="sym-577058"></a>

## FPCGPointExtentsModifier::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGPointExtentsModifier.h, строка 52 · prototype

```
bool FPCGPointExtentsModifier::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567302)

<a id="sym-577059"></a>

## FPCGPointExtentsModifier::GetPropertiesToAllocate

Plugins/PCG/Source/PCG/Public/Elements/PCGPointExtentsModifier.h, строка 53 · prototype

```
EPCGPointNativeProperties FPCGPointExtentsModifier::GetPropertiesToAllocate(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567301)

<a id="sym-577060"></a>

## FPCGPointExtentsModifier::ShouldCopyPoints

Plugins/PCG/Source/PCG/Public/Elements/PCGPointExtentsModifier.h, строка 54 · function

```
bool FPCGPointExtentsModifier::ShouldCopyPoints() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-577061"></a>

## FPCGPointExtentsModifier::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGPointExtentsModifier.h, строка 55 · function

```
bool FPCGPointExtentsModifier::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-577062"></a>

## UPCGPointFromMeshSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGPointFromMeshElement.h, строка 23 · prototype

```
void UPCGPointFromMeshSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0568.md#sym-567314)

Комментарий исходника

```
~Begin UPCGSettings interface
```

<a id="sym-577063"></a>

## UPCGPointFromMeshSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGPointFromMeshElement.h, строка 28 · function

```
FName UPCGPointFromMeshSettings::GetDefaultNodeName() const
```

AST · строки 28–28

```
28 Возвращает FName(TEXT("PointFromMesh"))
```

<a id="sym-577064"></a>

## UPCGPointFromMeshSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGPointFromMeshElement.h, строка 29 · prototype

```
FText UPCGPointFromMeshSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567315)

<a id="sym-577065"></a>

## UPCGPointFromMeshSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGPointFromMeshElement.h, строка 30 · prototype

```
FText UPCGPointFromMeshSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567316)

<a id="sym-577066"></a>

## UPCGPointFromMeshSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGPointFromMeshElement.h, строка 31 · function

```
EPCGSettingsType UPCGPointFromMeshSettings::GetType() const
```

AST · строки 31–31

```
31 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-577067"></a>

## UPCGPointFromMeshSettings::GetStaticTrackedKeys

Plugins/PCG/Source/PCG/Public/Elements/PCGPointFromMeshElement.h, строка 32 · prototype

```
void UPCGPointFromMeshSettings::GetStaticTrackedKeys(FPCGSelectionKeyToSettingsMap & OutKeysToSettings,TArray<TObjectPtr<const UPCGGraph>> & OutVisitedGraphs) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567317)

<a id="sym-577068"></a>

## UPCGPointFromMeshSettings::CanDynamicallyTrackKeys

Plugins/PCG/Source/PCG/Public/Elements/PCGPointFromMeshElement.h, строка 33 · function

```
bool UPCGPointFromMeshSettings::CanDynamicallyTrackKeys() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-577069"></a>

## UPCGPointFromMeshSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGPointFromMeshElement.h, строка 37 · function

```
TArray<FPCGPinProperties> UPCGPointFromMeshSettings::InputPinProperties() const
```

AST · строки 37–37

```
37 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-577070"></a>

## UPCGPointFromMeshSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGPointFromMeshElement.h, строка 38 · function

```
TArray<FPCGPinProperties> UPCGPointFromMeshSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-577071"></a>

## UPCGPointFromMeshSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGPointFromMeshElement.h, строка 39 · prototype

```
FPCGElementPtr UPCGPointFromMeshSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567318)

<a id="sym-577072"></a>

## FPCGPointFromMeshElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGPointFromMeshElement.h, строка 66 · function

```
bool FPCGPointFromMeshElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–66

```
66 Возвращает true
```

<a id="sym-577073"></a>

## FPCGPointFromMeshElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGPointFromMeshElement.h, строка 69 · prototype

```
bool FPCGPointFromMeshElement::PrepareDataInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567319)

<a id="sym-577074"></a>

## FPCGPointFromMeshElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGPointFromMeshElement.h, строка 70 · prototype

```
bool FPCGPointFromMeshElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567320)

<a id="sym-577075"></a>

## FPCGPointFromMeshElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGPointFromMeshElement.h, строка 71 · function

```
bool FPCGPointFromMeshElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–71

```
71 Возвращает true
```

<a id="sym-577076"></a>

## UPCGPointMatchAndSetSettings::UPCGPointMatchAndSetSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGPointMatchAndSet.h, строка 23 · prototype

```
UPCGPointMatchAndSetSettings::UPCGPointMatchAndSetSettings(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0568.md#sym-567321)

<a id="sym-577077"></a>

## UPCGPointMatchAndSetSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGPointMatchAndSet.h, строка 27 · function

```
FName UPCGPointMatchAndSetSettings::GetDefaultNodeName() const
```

AST · строки 27–27

```
27 Возвращает FName(TEXT("PointMatchAndSet"))
```

<a id="sym-577078"></a>

## UPCGPointMatchAndSetSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGPointMatchAndSet.h, строка 28 · function

```
FText UPCGPointMatchAndSetSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGPointMatchAndSetSettings", "NodeTitle", "Point Match And Set". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает NSLOCTEXT("PCGPointMatchAndSetSettings", "NodeTitle", "Point Match And Set")
```

<a id="sym-577079"></a>

## UPCGPointMatchAndSetSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGPointMatchAndSet.h, строка 29 · prototype

```
FText UPCGPointMatchAndSetSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567322)

<a id="sym-577080"></a>

## UPCGPointMatchAndSetSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGPointMatchAndSet.h, строка 30 · function

```
EPCGSettingsType UPCGPointMatchAndSetSettings::GetType() const
```

AST · строки 30–30

```
30 Возвращает EPCGSettingsType::Metadata
```

<a id="sym-577081"></a>

## UPCGPointMatchAndSetSettings::ApplyDeprecation

Plugins/PCG/Source/PCG/Public/Elements/PCGPointMatchAndSet.h, строка 31 · prototype

```
void UPCGPointMatchAndSetSettings::ApplyDeprecation(UPCGNode * InOutNode)
```

[Разбор связанной реализации](symbols-0568.md#sym-567323)

<a id="sym-577082"></a>

## UPCGPointMatchAndSetSettings::UseSeed

Plugins/PCG/Source/PCG/Public/Elements/PCGPointMatchAndSet.h, строка 33 · prototype

```
bool UPCGPointMatchAndSetSettings::UseSeed() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567324)

<a id="sym-577083"></a>

## UPCGPointMatchAndSetSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGPointMatchAndSet.h, строка 36 · prototype

```
TArray<FPCGPinProperties> UPCGPointMatchAndSetSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567325)

<a id="sym-577084"></a>

## UPCGPointMatchAndSetSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGPointMatchAndSet.h, строка 37 · prototype

```
TArray<FPCGPinProperties> UPCGPointMatchAndSetSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567326)

<a id="sym-577085"></a>

## UPCGPointMatchAndSetSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGPointMatchAndSet.h, строка 38 · prototype

```
FPCGElementPtr UPCGPointMatchAndSetSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567327)

<a id="sym-577086"></a>

## UPCGPointMatchAndSetSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGPointMatchAndSet.h, строка 42 · prototype

```
void UPCGPointMatchAndSetSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0568.md#sym-567328)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-577087"></a>

## UPCGPointMatchAndSetSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGPointMatchAndSet.h, строка 45 · prototype

```
void UPCGPointMatchAndSetSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0568.md#sym-567329)

<a id="sym-577088"></a>

## UPCGPointMatchAndSetSettings::SetMatchAndSetType

Plugins/PCG/Source/PCG/Public/Elements/PCGPointMatchAndSet.h, строка 51 · prototype

```
void UPCGPointMatchAndSetSettings::SetMatchAndSetType(TSubclassOf<UPCGMatchAndSetBase> InMatchAndSetType)
```

[Разбор связанной реализации](symbols-0568.md#sym-567330)

Комментарий исходника

```
Recreates the match & set instance stored in this settings object if needed.
```

<a id="sym-577089"></a>

## UPCGPointMatchAndSetSettings::RefreshMatchAndSet

Plugins/PCG/Source/PCG/Public/Elements/PCGPointMatchAndSet.h, строка 54 · prototype

```
void UPCGPointMatchAndSetSettings::RefreshMatchAndSet()
```

[Разбор связанной реализации](symbols-0568.md#sym-567331)

<a id="sym-577090"></a>

## FPCGPointMatchAndSetElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGPointMatchAndSet.h, строка 88 · prototype

```
bool FPCGPointMatchAndSetElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567332)

<a id="sym-577091"></a>

## FPCGPointMatchAndSetElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGPointMatchAndSet.h, строка 89 · function

```
EPCGElementExecutionLoopMode FPCGPointMatchAndSetElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 89–89

```
89 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-577092"></a>

## UPCGPointNeighborhoodSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGPointNeighborhood.h, строка 27 · function

```
FName UPCGPointNeighborhoodSettings::GetDefaultNodeName() const
```

AST · строки 27–27

```
27 Возвращает FName(TEXT("PointNeighborhood"))
```

<a id="sym-577093"></a>

## UPCGPointNeighborhoodSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGPointNeighborhood.h, строка 28 · function

```
FText UPCGPointNeighborhoodSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGPointNeighborhoodElement", "NodeTitle", "Point Neighborhood". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает NSLOCTEXT("PCGPointNeighborhoodElement", "NodeTitle", "Point Neighborhood")
```

<a id="sym-577094"></a>

## UPCGPointNeighborhoodSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGPointNeighborhood.h, строка 29 · function

```
FText UPCGPointNeighborhoodSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGPointNeighborhoodElement", "NodeTooltip", "Computes quantities from nearby neighbor points, such as average density, color, and position.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает NSLOCTEXT("PCGPointNeighborhoodElement", "NodeTooltip", "Computes quantities from nearby neighbor points, such as average density, color, and position.")
```

<a id="sym-577095"></a>

## UPCGPointNeighborhoodSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGPointNeighborhood.h, строка 30 · function

```
EPCGSettingsType UPCGPointNeighborhoodSettings::GetType() const
```

AST · строки 30–30

```
30 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-577096"></a>

## UPCGPointNeighborhoodSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGPointNeighborhood.h, строка 35 · function

```
TArray<FPCGPinProperties> UPCGPointNeighborhoodSettings::InputPinProperties() const
```

Возвращает результат Super::DefaultPointInputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает Super::DefaultPointInputPinProperties()
```

<a id="sym-577097"></a>

## UPCGPointNeighborhoodSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGPointNeighborhood.h, строка 36 · function

```
TArray<FPCGPinProperties> UPCGPointNeighborhoodSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-577098"></a>

## UPCGPointNeighborhoodSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGPointNeighborhood.h, строка 37 · prototype

```
FPCGElementPtr UPCGPointNeighborhoodSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567334)

<a id="sym-577099"></a>

## FPCGPointNeighborhoodElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGPointNeighborhood.h, строка 80 · prototype

```
bool FPCGPointNeighborhoodElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567335)

<a id="sym-577100"></a>

## FPCGPointNeighborhoodElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGPointNeighborhood.h, строка 81 · function

```
bool FPCGPointNeighborhoodElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 81–81

```
81 Возвращает true
```

<a id="sym-577101"></a>

## FPCGPointNeighborhoodElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGPointNeighborhood.h, строка 82 · function

```
EPCGElementExecutionLoopMode FPCGPointNeighborhoodElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 82–82

```
82 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-577102"></a>

## FPCGPointOperationElementBase::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGPointOperationElementBase.h, строка 47 · prototype

```
UE_API bool FPCGPointOperationElementBase::PrepareDataInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567338)

Комментарий исходника

```
Conveniently calls PreparePointOperationData to prepare the time sliced element for execution. May be overridden, but PreparePointOperationData must be called.
```

<a id="sym-577103"></a>

## FPCGPointOperationElementBase::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGPointOperationElementBase.h, строка 48 · function

```
EPCGElementExecutionLoopMode FPCGPointOperationElementBase::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 48–48

```
48 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-577104"></a>

## FPCGPointOperationElementBase::ExecutePointOperation

Plugins/PCG/Source/PCG/Public/Elements/PCGPointOperationElementBase.h, строка 53 · function

```
bool FPCGPointOperationElementBase::ExecutePointOperation(ContextType * Context,Func Callback,int32 PointsPerChunk=PCGPointOperation::Constants::PointsPerChunk) const
```

AST · строки 53–63

```
55 Если (std::is_invocable_v<Func, const FPCGPoint&, FPCGPoint&>)
57   Возвращает ExecutePointOperationWithPoints(Context, Callback, PointsPerChunk)
59 Иначе
61   Возвращает ExecutePointOperationWithIndices(Context, Callback, PointsPerChunk)
```

<a id="sym-577105"></a>

## FPCGPointOperationElementBase::PreparePointOperationData

Plugins/PCG/Source/PCG/Public/Elements/PCGPointOperationElementBase.h, строка 66 · prototype

```
UE_API bool FPCGPointOperationElementBase::PreparePointOperationData(ContextType * Context,FName InputPinLabel=PCGPinConstants::DefaultInputLabel) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567339)

Комментарий исходника

```
Mandatory call. Using the context, prepares the state data for time slice execution
```

<a id="sym-577106"></a>

## FPCGPointOperationElementBase::GetPropertiesToAllocate

Plugins/PCG/Source/PCG/Public/Elements/PCGPointOperationElementBase.h, строка 68 · function

```
EPCGPointNativeProperties FPCGPointOperationElementBase::GetPropertiesToAllocate(FPCGContext * InContext) const
```

AST · строки 68–68

```
68 Возвращает EPCGPointNativeProperties::All
```

<a id="sym-577107"></a>

## FPCGPointOperationElementBase::ShouldCopyPoints

Plugins/PCG/Source/PCG/Public/Elements/PCGPointOperationElementBase.h, строка 71 · function

```
bool FPCGPointOperationElementBase::ShouldCopyPoints() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–71

```
71 Возвращает false
```

<a id="sym-577108"></a>

## FPCGPointOperationElementBase::ExecutePointOperationWithPoints

Plugins/PCG/Source/PCG/Public/Elements/PCGPointOperationElementBase.h, строка 74 · prototype

```
UE_API bool FPCGPointOperationElementBase::ExecutePointOperationWithPoints(ContextType * Context,TFunctionRef<bool (const FPCGPoint & InPoint,FPCGPoint & OutPoint)> Callback,int32 PointsPerChunk) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567349)

<a id="sym-577109"></a>

## FPCGPointOperationElementBase::ExecutePointOperationWithIndices

Plugins/PCG/Source/PCG/Public/Elements/PCGPointOperationElementBase.h, строка 75 · prototype

```
UE_API bool FPCGPointOperationElementBase::ExecutePointOperationWithIndices(ContextType * Context,TFunctionRef<bool (const UPCGBasePointData * InPointData,UPCGBasePointData * OutPointData,int32 StartIndex,int32 Count)> Callback,int32 PointsPerChunk) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 61](symbols-0578.md#sym-577104)

<a id="sym-577110"></a>

## FPCGPointProcessingElementBase::ProcessPoints

Plugins/PCG/Source/PCG/Public/Elements/PCGPointProcessingElementBase.h, строка 13 · prototype

```
void FPCGPointProcessingElementBase::ProcessPoints(FPCGContext * Context,const TArray<FPCGTaggedData> & Inputs,TArray<FPCGTaggedData> & Outputs,const TFunction<bool (const FPCGPoint &,FPCGPoint &)> & PointFunc) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567351)

<a id="sym-577111"></a>

## UPCGManagedDebugStringMessageKey::ChangeTransientState

Plugins/PCG/Source/PCG/Public/Elements/PCGPrintElement.h, строка 33 · function

```
void UPCGManagedDebugStringMessageKey::ChangeTransientState(EPCGEditorDirtyMode NewEditingMode)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-577112"></a>

## UPCGManagedDebugStringMessageKey::Release

Plugins/PCG/Source/PCG/Public/Elements/PCGPrintElement.h, строка 36 · prototype

```
bool UPCGManagedDebugStringMessageKey::Release(bool bHardRelease,TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

[Разбор связанной реализации](symbols-0568.md#sym-567353)

<a id="sym-577113"></a>

## UPCGManagedDebugStringMessageKey::CanBeUsed

Plugins/PCG/Source/PCG/Public/Elements/PCGPrintElement.h, строка 37 · function

```
bool UPCGManagedDebugStringMessageKey::CanBeUsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-577114"></a>

## UPCGPrintElementSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGPrintElement.h, строка 55 · function

```
FName UPCGPrintElementSettings::GetDefaultNodeName() const
```

AST · строки 55–55

```
55 Возвращает FName(TEXT("Print String"))
```

<a id="sym-577115"></a>

## UPCGPrintElementSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGPrintElement.h, строка 56 · function

```
FText UPCGPrintElementSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGPrintElement", "NodeTitle", "Print String". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает NSLOCTEXT("PCGPrintElement", "NodeTitle", "Print String")
```

<a id="sym-577116"></a>

## UPCGPrintElementSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGPrintElement.h, строка 57 · function

```
FText UPCGPrintElementSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGPrintElement", "NodeTooltip", "Issues a specified message to the log, and optionally to the graph and/or screen.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает NSLOCTEXT("PCGPrintElement", "NodeTooltip", "Issues a specified message to the log, and optionally to the graph and/or screen.")
```

<a id="sym-577117"></a>

## UPCGPrintElementSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGPrintElement.h, строка 58 · function

```
EPCGSettingsType UPCGPrintElementSettings::GetType() const
```

AST · строки 58–58

```
58 Возвращает EPCGSettingsType::Debug
```

<a id="sym-577118"></a>

## UPCGPrintElementSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGPrintElement.h, строка 60 · function

```
bool UPCGPrintElementSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–60

```
60 Возвращает true
```

<a id="sym-577119"></a>

## UPCGPrintElementSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGPrintElement.h, строка 63 · prototype

```
TArray<FPCGPinProperties> UPCGPrintElementSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567354)

<a id="sym-577120"></a>

## UPCGPrintElementSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGPrintElement.h, строка 64 · prototype

```
TArray<FPCGPinProperties> UPCGPrintElementSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567355)

<a id="sym-577121"></a>

## UPCGPrintElementSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGPrintElement.h, строка 65 · prototype

```
FPCGElementPtr UPCGPrintElementSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567356)

<a id="sym-577122"></a>

## FPCGPrintElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGPrintElement.h, строка 128 · function

```
bool FPCGPrintElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 128–128

```
128 Возвращает true
```

<a id="sym-577123"></a>

## FPCGPrintElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGPrintElement.h, строка 129 · function

```
bool FPCGPrintElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 129–129

```
129 Возвращает false
```

<a id="sym-577124"></a>

## FPCGPrintElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGPrintElement.h, строка 132 · prototype

```
bool FPCGPrintElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567357)

<a id="sym-577125"></a>

## FPCGPrintElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGPrintElement.h, строка 133 · function

```
bool FPCGPrintElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 133–133

```
133 Возвращает true
```

<a id="sym-577126"></a>

## UPCGProjectionSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGProjectionElement.h, строка 22 · prototype

```
void UPCGProjectionSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0568.md#sym-567359)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-577127"></a>

## UPCGProjectionSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGProjectionElement.h, строка 27 · function

```
FName UPCGProjectionSettings::GetDefaultNodeName() const
```

AST · строки 27–27

```
27 Возвращает FName(TEXT("Projection"))
```

<a id="sym-577128"></a>

## UPCGProjectionSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGProjectionElement.h, строка 28 · function

```
FText UPCGProjectionSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGProjectionSettings", "NodeTitle", "Projection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает NSLOCTEXT("PCGProjectionSettings", "NodeTitle", "Projection")
```

<a id="sym-577129"></a>

## UPCGProjectionSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGProjectionElement.h, строка 29 · prototype

```
FText UPCGProjectionSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567360)

<a id="sym-577130"></a>

## UPCGProjectionSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGProjectionElement.h, строка 30 · function

```
EPCGSettingsType UPCGProjectionSettings::GetType() const
```

AST · строки 30–30

```
30 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-577131"></a>

## UPCGProjectionSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGProjectionElement.h, строка 32 · function

```
bool UPCGProjectionSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-577132"></a>

## UPCGProjectionSettings::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Public/Elements/PCGProjectionElement.h, строка 33 · prototype

```
FPCGDataTypeIdentifier UPCGProjectionSettings::GetCurrentPinTypesID(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567361)

<a id="sym-577133"></a>

## UPCGProjectionSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGProjectionElement.h, строка 36 · prototype

```
TArray<FPCGPinProperties> UPCGProjectionSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567358)

<a id="sym-577134"></a>

## UPCGProjectionSettings::ApplyDeprecation

Plugins/PCG/Source/PCG/Public/Elements/PCGProjectionElement.h, строка 50 · prototype

```
void UPCGProjectionSettings::ApplyDeprecation(UPCGNode * InOutNode)
```

[Разбор связанной реализации](symbols-0568.md#sym-567364)

<a id="sym-577135"></a>

## UPCGProjectionSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGProjectionElement.h, строка 54 · prototype

```
FPCGElementPtr UPCGProjectionSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567362)

<a id="sym-577136"></a>

## FPCGProjectionElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGProjectionElement.h, строка 61 · prototype

```
bool FPCGProjectionElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567363)

<a id="sym-577137"></a>

## FPCGProjectionElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGProjectionElement.h, строка 62 · function

```
bool FPCGProjectionElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–62

```
62 Возвращает true
```

<a id="sym-577138"></a>

## FPCGProjectionParams::FPCGProjectionParams

Plugins/PCG/Source/PCG/Public/Elements/PCGProjectionParams.h, строка 35 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPCGProjectionParams::FPCGProjectionParams()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-577139"></a>

## FPCGProjectionParams::~FPCGProjectionParams

Plugins/PCG/Source/PCG/Public/Elements/PCGProjectionParams.h, строка 36 · prototype

```
FPCGProjectionParams::~FPCGProjectionParams()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-577140"></a>

## FPCGProjectionParams::FPCGProjectionParams

Plugins/PCG/Source/PCG/Public/Elements/PCGProjectionParams.h, строка 37 · prototype

```
FPCGProjectionParams::FPCGProjectionParams(const FPCGProjectionParams &)
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-577141"></a>

## FPCGProjectionParams::FPCGProjectionParams

Plugins/PCG/Source/PCG/Public/Elements/PCGProjectionParams.h, строка 38 · prototype

```
FPCGProjectionParams::FPCGProjectionParams(FPCGProjectionParams &&)
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-577142"></a>

## FPCGProjectionParams::operator =

Plugins/PCG/Source/PCG/Public/Elements/PCGProjectionParams.h, строка 39 · prototype

```
FPCGProjectionParams & FPCGProjectionParams::operator =(const FPCGProjectionParams &)
```

Явное объявление · строки 39–39

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-577143"></a>

## FPCGProjectionParams::operator =

Plugins/PCG/Source/PCG/Public/Elements/PCGProjectionParams.h, строка 40 · prototype

```
FPCGProjectionParams & FPCGProjectionParams::operator =(FPCGProjectionParams &&)
```

Явное объявление · строки 40–40

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-577144"></a>

## FPCGProjectionParams::ApplyDeprecation

Plugins/PCG/Source/PCG/Public/Elements/PCGProjectionParams.h, строка 42 · function

```
void FPCGProjectionParams::ApplyDeprecation()
```

AST · строки 42–52

```
44 Ветка препроцессора — #if WITH_EDITOR
46   Если (bProjectColors_DEPRECATED)
48     Записывает в ColorBlendMode значение EPCGProjectionColorBlendMode::Multiply
49     Записывает в bProjectColors_DEPRECATED значение false
```

<a id="sym-577145"></a>

## UPCGRandomChoiceSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGRandomChoice.h, строка 27 · prototype

```
FName UPCGRandomChoiceSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567368)

<a id="sym-577146"></a>

## UPCGRandomChoiceSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGRandomChoice.h, строка 28 · prototype

```
FText UPCGRandomChoiceSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567369)

<a id="sym-577147"></a>

## UPCGRandomChoiceSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGRandomChoice.h, строка 29 · prototype

```
FText UPCGRandomChoiceSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567370)

<a id="sym-577148"></a>

## UPCGRandomChoiceSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGRandomChoice.h, строка 30 · function

```
EPCGSettingsType UPCGRandomChoiceSettings::GetType() const
```

AST · строки 30–30

```
30 Возвращает EPCGSettingsType::Filter
```

<a id="sym-577149"></a>

## UPCGRandomChoiceSettings::UseSeed

Plugins/PCG/Source/PCG/Public/Elements/PCGRandomChoice.h, строка 32 · function

```
bool UPCGRandomChoiceSettings::UseSeed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-577150"></a>

## UPCGRandomChoiceSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGRandomChoice.h, строка 33 · function

```
bool UPCGRandomChoiceSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-577151"></a>

## UPCGRandomChoiceSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGRandomChoice.h, строка 36 · prototype

```
TArray<FPCGPinProperties> UPCGRandomChoiceSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567371)

<a id="sym-577152"></a>

## UPCGRandomChoiceSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGRandomChoice.h, строка 37 · prototype

```
TArray<FPCGPinProperties> UPCGRandomChoiceSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567372)

<a id="sym-577153"></a>

## UPCGRandomChoiceSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGRandomChoice.h, строка 38 · prototype

```
FPCGElementPtr UPCGRandomChoiceSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567373)

<a id="sym-577154"></a>

## FPCGRandomChoiceElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGRandomChoice.h, строка 75 · prototype

```
bool FPCGRandomChoiceElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567374)

<a id="sym-577155"></a>

## FPCGRandomChoiceElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGRandomChoice.h, строка 76 · function

```
EPCGElementExecutionLoopMode FPCGRandomChoiceElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 76–76

```
76 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-577156"></a>

## FPCGRandomChoiceElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGRandomChoice.h, строка 77 · function

```
bool FPCGRandomChoiceElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 77–77

```
77 Возвращает true
```

<a id="sym-577157"></a>

## UPCGRemoveEmptyDataSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGRemoveEmptyData.h, строка 17 · prototype

```
FName UPCGRemoveEmptyDataSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567376)

<a id="sym-577158"></a>

## UPCGRemoveEmptyDataSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGRemoveEmptyData.h, строка 18 · prototype

```
FText UPCGRemoveEmptyDataSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567377)

<a id="sym-577159"></a>

## UPCGRemoveEmptyDataSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGRemoveEmptyData.h, строка 19 · prototype

```
FText UPCGRemoveEmptyDataSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567378)

<a id="sym-577160"></a>

## UPCGRemoveEmptyDataSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGRemoveEmptyData.h, строка 20 · function

```
EPCGSettingsType UPCGRemoveEmptyDataSettings::GetType() const
```

AST · строки 20–20

```
20 Возвращает EPCGSettingsType::Filter
```

<a id="sym-577161"></a>

## UPCGRemoveEmptyDataSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGRemoveEmptyData.h, строка 23 · function

```
bool UPCGRemoveEmptyDataSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-577162"></a>

## UPCGRemoveEmptyDataSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGRemoveEmptyData.h, строка 26 · prototype

```
TArray<FPCGPinProperties> UPCGRemoveEmptyDataSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567380)

<a id="sym-577163"></a>

## UPCGRemoveEmptyDataSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGRemoveEmptyData.h, строка 27 · prototype

```
TArray<FPCGPinProperties> UPCGRemoveEmptyDataSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567381)

<a id="sym-577164"></a>

## UPCGRemoveEmptyDataSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGRemoveEmptyData.h, строка 28 · prototype

```
FPCGElementPtr UPCGRemoveEmptyDataSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567379)

<a id="sym-577165"></a>

## UPCGRemoveEmptyDataSettings::IsGPUFriendly

Plugins/PCG/Source/PCG/Public/Elements/PCGRemoveEmptyData.h, строка 30 · function

```
bool UPCGRemoveEmptyDataSettings::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-577166"></a>

## FPCGRemoveEmptyDataElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGRemoveEmptyData.h, строка 38 · prototype

```
bool FPCGRemoveEmptyDataElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567382)

<a id="sym-577167"></a>

## FPCGRemoveEmptyDataElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGRemoveEmptyData.h, строка 39 · function

```
bool FPCGRemoveEmptyDataElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-577168"></a>

## FPCGRemoveEmptyDataElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/PCGRemoveEmptyData.h, строка 40 · function

```
bool FPCGRemoveEmptyDataElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-577169"></a>

## UPCGReplaceTagsSettings::ApplyDeprecation

Plugins/PCG/Source/PCG/Public/Elements/PCGReplaceTags.h, строка 18 · prototype

```
void UPCGReplaceTagsSettings::ApplyDeprecation(UPCGNode * InOutNode)
```

[Разбор связанной реализации](symbols-0568.md#sym-567383)

<a id="sym-577170"></a>

## UPCGReplaceTagsSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGReplaceTags.h, строка 20 · prototype

```
FName UPCGReplaceTagsSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567384)

<a id="sym-577171"></a>

## UPCGReplaceTagsSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGReplaceTags.h, строка 21 · prototype

```
FText UPCGReplaceTagsSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567385)

<a id="sym-577172"></a>

## UPCGReplaceTagsSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGReplaceTags.h, строка 22 · function

```
EPCGSettingsType UPCGReplaceTagsSettings::GetType() const
```

AST · строки 22–22

```
22 Возвращает EPCGSettingsType::Generic
```

<a id="sym-577173"></a>

## UPCGReplaceTagsSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGReplaceTags.h, строка 25 · function

```
bool UPCGReplaceTagsSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-577174"></a>

## UPCGReplaceTagsSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGReplaceTags.h, строка 26 · prototype

```
FString UPCGReplaceTagsSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567386)

<a id="sym-577175"></a>

## UPCGReplaceTagsSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGReplaceTags.h, строка 30 · function

```
EPCGChangeType UPCGReplaceTagsSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 30–30

```
30 Возвращает Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic
```

<a id="sym-577176"></a>

## UPCGReplaceTagsSettings::IsGPUFriendly

Plugins/PCG/Source/PCG/Public/Elements/PCGReplaceTags.h, строка 31 · function

```
bool UPCGReplaceTagsSettings::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-577177"></a>

## UPCGReplaceTagsSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGReplaceTags.h, строка 33 · prototype

```
TArray<FPCGPinProperties> UPCGReplaceTagsSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567387)

<a id="sym-577178"></a>

## UPCGReplaceTagsSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGReplaceTags.h, строка 34 · prototype

```
FPCGElementPtr UPCGReplaceTagsSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567388)

<a id="sym-577179"></a>

## FPCGReplaceTagsElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGReplaceTags.h, строка 57 · prototype

```
bool FPCGReplaceTagsElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567389)

<a id="sym-577180"></a>

## FPCGReplaceTagsElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGReplaceTags.h, строка 58 · function

```
EPCGElementExecutionLoopMode FPCGReplaceTagsElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 58–58

```
58 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-577181"></a>

## FPCGReplaceTagsElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGReplaceTags.h, строка 59 · function

```
bool FPCGReplaceTagsElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-577182"></a>

## FPCGReplaceTagsElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/PCGReplaceTags.h, строка 60 · function

```
bool FPCGReplaceTagsElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–60

```
60 Возвращает true
```

<a id="sym-577183"></a>

## UPCGRerouteSettings::UPCGRerouteSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 23 · prototype

```
UPCGRerouteSettings::UPCGRerouteSettings()
```

[Разбор связанной реализации](symbols-0568.md#sym-567390)

<a id="sym-577184"></a>

## UPCGRerouteSettings::CanBeDisabled

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 26 · function

```
bool UPCGRerouteSettings::CanBeDisabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-577185"></a>

## UPCGRerouteSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 30 · function

```
bool UPCGRerouteSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-577186"></a>

## UPCGRerouteSettings::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 31 · prototype

```
FPCGDataTypeIdentifier UPCGRerouteSettings::GetCurrentPinTypesID(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567391)

<a id="sym-577187"></a>

## UPCGRerouteSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 34 · function

```
FName UPCGRerouteSettings::GetDefaultNodeName() const
```

Возвращает результат FName с аргументами "Reroute". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает FName("Reroute")
```

<a id="sym-577188"></a>

## UPCGRerouteSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 35 · function

```
FText UPCGRerouteSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGRerouteElement", "NodeTitle", "Reroute". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает NSLOCTEXT("PCGRerouteElement", "NodeTitle", "Reroute")
```

<a id="sym-577189"></a>

## UPCGRerouteSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 36 · function

```
EPCGSettingsType UPCGRerouteSettings::GetType() const
```

AST · строки 36–36

```
36 Возвращает EPCGSettingsType::Reroute
```

<a id="sym-577190"></a>

## UPCGRerouteSettings::CanUserEditTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 37 · function

```
bool UPCGRerouteSettings::CanUserEditTitle() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-577191"></a>

## UPCGRerouteSettings::GetCollisionFreeNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 40 · prototype

```
TOptional<FName> UPCGRerouteSettings::GetCollisionFreeNodeName(const UPCGGraph * InGraph,FName BaseName)
```

[Разбор связанной реализации](symbols-0568.md#sym-567392)

<a id="sym-577192"></a>

## UPCGRerouteSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 43 · prototype

```
TArray<FPCGPinProperties> UPCGRerouteSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567393)

<a id="sym-577193"></a>

## UPCGRerouteSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 44 · prototype

```
TArray<FPCGPinProperties> UPCGRerouteSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567394)

<a id="sym-577194"></a>

## UPCGRerouteSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 45 · prototype

```
FPCGElementPtr UPCGRerouteSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567395)

<a id="sym-577195"></a>

## UPCGRerouteSettings::HasExecutionDependencyPin

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 46 · function

```
bool UPCGRerouteSettings::HasExecutionDependencyPin() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-577196"></a>

## UPCGRerouteSettings::GetConversionInfo

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 48 · prototype

```
TArray<FPCGPreconfiguredInfo> UPCGRerouteSettings::GetConversionInfo() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567396)

<a id="sym-577197"></a>

## UPCGRerouteSettings::ConvertNode

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 50 · prototype

```
bool UPCGRerouteSettings::ConvertNode(const FPCGPreconfiguredInfo & ConversionInfo)
```

[Разбор связанной реализации](symbols-0568.md#sym-567397)

<a id="sym-577198"></a>

## UPCGNamedRerouteBaseSettings::UPCGNamedRerouteBaseSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 61 · prototype

```
UPCGNamedRerouteBaseSettings::UPCGNamedRerouteBaseSettings()
```

[Разбор связанной реализации](symbols-0568.md#sym-567398)

<a id="sym-577199"></a>

## UPCGNamedRerouteBaseSettings::CanUserEditTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 64 · function

```
bool UPCGNamedRerouteBaseSettings::CanUserEditTitle() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–64

```
64 Возвращает true
```

<a id="sym-577200"></a>

## UPCGNamedRerouteBaseSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 65 · prototype

```
EPCGChangeType UPCGNamedRerouteBaseSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567399)

<a id="sym-577201"></a>

## UPCGNamedRerouteDeclarationSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 78 · function

```
FName UPCGNamedRerouteDeclarationSettings::GetDefaultNodeName() const
```

Возвращает результат FName с аргументами "NamedRerouteDeclaration". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает FName("NamedRerouteDeclaration")
```

<a id="sym-577202"></a>

## UPCGNamedRerouteDeclarationSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 83 · prototype

```
TArray<FPCGPinProperties> UPCGNamedRerouteDeclarationSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567400)

<a id="sym-577203"></a>

## UPCGNamedRerouteDeclarationSettings::GetConversionInfo

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 85 · prototype

```
TArray<FPCGPreconfiguredInfo> UPCGNamedRerouteDeclarationSettings::GetConversionInfo() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567401)

<a id="sym-577204"></a>

## UPCGNamedRerouteDeclarationSettings::ConvertNode

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 87 · prototype

```
bool UPCGNamedRerouteDeclarationSettings::ConvertNode(const FPCGPreconfiguredInfo & ConversionInfo)
```

[Разбор связанной реализации](symbols-0568.md#sym-567402)

<a id="sym-577205"></a>

## UPCGNamedRerouteUsageSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 98 · function

```
FName UPCGNamedRerouteUsageSettings::GetDefaultNodeName() const
```

Возвращает результат FName с аргументами "NamedRerouteUsage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает FName("NamedRerouteUsage")
```

<a id="sym-577206"></a>

## UPCGNamedRerouteUsageSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 103 · prototype

```
TArray<FPCGPinProperties> UPCGNamedRerouteUsageSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567403)

<a id="sym-577207"></a>

## UPCGNamedRerouteUsageSettings::GetConversionInfo

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 105 · function

```
TArray<FPCGPreconfiguredInfo> UPCGNamedRerouteUsageSettings::GetConversionInfo() const
```

AST · строки 105–105

```
105 Возвращает {}
```

<a id="sym-577208"></a>

## UPCGNamedRerouteUsageSettings::ConvertNode

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 107 · function

```
bool UPCGNamedRerouteUsageSettings::ConvertNode(const FPCGPreconfiguredInfo & ConversionInfo)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 107–107

```
107 Возвращает false
```

<a id="sym-577209"></a>

## UPCGNamedRerouteUsageSettings::CanCullTaskIfUnwired

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 111 · function

```
bool UPCGNamedRerouteUsageSettings::CanCullTaskIfUnwired() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 111–111

```
111 Возвращает false
```

<a id="sym-577210"></a>

## UPCGNamedRerouteUsageSettings::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 112 · prototype

```
FPCGDataTypeIdentifier UPCGNamedRerouteUsageSettings::GetCurrentPinTypesID(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567404)

<a id="sym-577211"></a>

## FPCGRerouteElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 122 · prototype

```
bool FPCGRerouteElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567405)

<a id="sym-577212"></a>

## FPCGRerouteElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 123 · function

```
bool FPCGRerouteElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 123–123

```
123 Возвращает true
```

<a id="sym-577213"></a>

## FPCGRerouteElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/PCGReroute.h, строка 124 · function

```
bool FPCGRerouteElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 124–124

```
124 Возвращает true
```

<a id="sym-577214"></a>

## UPCGResetPointCenterSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGResetPointCenter.h, строка 21 · function

```
FName UPCGResetPointCenterSettings::GetDefaultNodeName() const
```

AST · строки 21–21

```
21 Возвращает FName(TEXT("ResetPointCenter"))
```

<a id="sym-577215"></a>

## UPCGResetPointCenterSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGResetPointCenter.h, строка 22 · function

```
FText UPCGResetPointCenterSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGResetPointCenterElement", "NodeTitle", "Reset Point Center". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает NSLOCTEXT("PCGResetPointCenterElement", "NodeTitle", "Reset Point Center")
```

<a id="sym-577216"></a>

## UPCGResetPointCenterSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGResetPointCenter.h, строка 23 · function

```
FText UPCGResetPointCenterSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGResetPointCenterElement", "NodeTooltip", "Modify the position of a point within its bounds, while keeping its bounds the same.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает NSLOCTEXT("PCGResetPointCenterElement", "NodeTooltip", "Modify the position of a point within its bounds, while keeping its bounds the same.")
```

<a id="sym-577217"></a>

## UPCGResetPointCenterSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGResetPointCenter.h, строка 24 · function

```
EPCGSettingsType UPCGResetPointCenterSettings::GetType() const
```

AST · строки 24–24

```
24 Возвращает EPCGSettingsType::PointOps
```

<a id="sym-577218"></a>

## UPCGResetPointCenterSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGResetPointCenter.h, строка 29 · function

```
TArray<FPCGPinProperties> UPCGResetPointCenterSettings::InputPinProperties() const
```

Возвращает результат Super::DefaultPointInputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает Super::DefaultPointInputPinProperties()
```

<a id="sym-577219"></a>

## UPCGResetPointCenterSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGResetPointCenter.h, строка 30 · function

```
TArray<FPCGPinProperties> UPCGResetPointCenterSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-577220"></a>

## UPCGResetPointCenterSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGResetPointCenter.h, строка 31 · prototype

```
FPCGElementPtr UPCGResetPointCenterSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567406)

<a id="sym-577221"></a>

## FPCGResetPointCenterElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGResetPointCenter.h, строка 43 · prototype

```
bool FPCGResetPointCenterElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567408)

<a id="sym-577222"></a>

## FPCGResetPointCenterElement::GetPropertiesToAllocate

Plugins/PCG/Source/PCG/Public/Elements/PCGResetPointCenter.h, строка 44 · prototype

```
EPCGPointNativeProperties FPCGResetPointCenterElement::GetPropertiesToAllocate(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567407)

<a id="sym-577223"></a>

## FPCGResetPointCenterElement::ShouldCopyPoints

Plugins/PCG/Source/PCG/Public/Elements/PCGResetPointCenter.h, строка 45 · function

```
bool FPCGResetPointCenterElement::ShouldCopyPoints() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-577224"></a>

## FPCGResetPointCenterElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGResetPointCenter.h, строка 46 · function

```
bool FPCGResetPointCenterElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-577225"></a>

## UPCGSampleTextureSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGSampleTexture.h, строка 32 · function

```
FName UPCGSampleTextureSettings::GetDefaultNodeName() const
```

AST · строки 32–32

```
32 Возвращает FName(TEXT("SampleTexture"))
```

<a id="sym-577226"></a>

## UPCGSampleTextureSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGSampleTexture.h, строка 33 · function

```
FText UPCGSampleTextureSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGSampleTextureElement", "NodeTitle", "Sample Texture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает NSLOCTEXT("PCGSampleTextureElement", "NodeTitle", "Sample Texture")
```

<a id="sym-577227"></a>

## UPCGSampleTextureSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGSampleTexture.h, строка 34 · function

```
FText UPCGSampleTextureSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGSampleTextureElement", "NodeTooltip", "Samples color of texture at each point.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает NSLOCTEXT("PCGSampleTextureElement", "NodeTooltip", "Samples color of texture at each point.")
```

<a id="sym-577228"></a>

## UPCGSampleTextureSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGSampleTexture.h, строка 35 · function

```
EPCGSettingsType UPCGSampleTextureSettings::GetType() const
```

AST · строки 35–35

```
35 Возвращает EPCGSettingsType::Sampler
```

<a id="sym-577229"></a>

## UPCGSampleTextureSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSampleTexture.h, строка 39 · prototype

```
TArray<FPCGPinProperties> UPCGSampleTextureSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567410)

<a id="sym-577230"></a>

## UPCGSampleTextureSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSampleTexture.h, строка 40 · function

```
TArray<FPCGPinProperties> UPCGSampleTextureSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-577231"></a>

## UPCGSampleTextureSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGSampleTexture.h, строка 41 · prototype

```
FPCGElementPtr UPCGSampleTextureSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567411)

<a id="sym-577232"></a>

## FPCGSampleTextureElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGSampleTexture.h, строка 70 · function

```
bool FPCGSampleTextureElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–70

```
70 Возвращает true
```

<a id="sym-577233"></a>

## FPCGSampleTextureElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGSampleTexture.h, строка 73 · prototype

```
bool FPCGSampleTextureElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567412)

<a id="sym-577234"></a>

## FPCGSampleTextureElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGSampleTexture.h, строка 74 · function

```
bool FPCGSampleTextureElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 74–74

```
74 Возвращает true
```

<a id="sym-577235"></a>

## FPCGSampleTextureElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGSampleTexture.h, строка 75 · function

```
EPCGElementExecutionLoopMode FPCGSampleTextureElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 75–75

```
75 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-577236"></a>

## UPCGSanityCheckPointDataSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGSanityCheckPointData.h, строка 17 · function

```
FName UPCGSanityCheckPointDataSettings::GetDefaultNodeName() const
```

AST · строки 17–17

```
17 Возвращает FName(TEXT("SanityCheckPointData"))
```

<a id="sym-577237"></a>

## UPCGSanityCheckPointDataSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGSanityCheckPointData.h, строка 18 · function

```
FText UPCGSanityCheckPointDataSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGSanityCheckPointDataSettings", "NodeTitle", "Sanity Check Point Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("PCGSanityCheckPointDataSettings", "NodeTitle", "Sanity Check Point Data")
```

<a id="sym-577238"></a>

## UPCGSanityCheckPointDataSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGSanityCheckPointData.h, строка 19 · function

```
EPCGSettingsType UPCGSanityCheckPointDataSettings::GetType() const
```

AST · строки 19–19

```
19 Возвращает EPCGSettingsType::Debug
```

<a id="sym-577239"></a>

## UPCGSanityCheckPointDataSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSanityCheckPointData.h, строка 22 · prototype

```
TArray<FPCGPinProperties> UPCGSanityCheckPointDataSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567417)

<a id="sym-577240"></a>

## UPCGSanityCheckPointDataSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSanityCheckPointData.h, строка 23 · prototype

```
TArray<FPCGPinProperties> UPCGSanityCheckPointDataSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567418)

<a id="sym-577241"></a>

## UPCGSanityCheckPointDataSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGSanityCheckPointData.h, строка 26 · prototype

```
FPCGElementPtr UPCGSanityCheckPointDataSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567419)

<a id="sym-577242"></a>

## FPCGSanityCheckPointDataElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGSanityCheckPointData.h, строка 40 · prototype

```
bool FPCGSanityCheckPointDataElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567420)

<a id="sym-577243"></a>

## FPCGSanityCheckPointDataElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGSanityCheckPointData.h, строка 41 · function

```
bool FPCGSanityCheckPointDataElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-577244"></a>

## FPCGSanityCheckPointDataElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGSanityCheckPointData.h, строка 42 · function

```
bool FPCGSanityCheckPointDataElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-577245"></a>

## UPCGSaveTextureToAssetSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGSaveTextureToAsset.h, строка 24 · function

```
FName UPCGSaveTextureToAssetSettings::GetDefaultNodeName() const
```

AST · строки 24–24

```
24 Возвращает FName(TEXT("SaveTextureToAsset"))
```

<a id="sym-577246"></a>

## UPCGSaveTextureToAssetSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGSaveTextureToAsset.h, строка 25 · function

```
FText UPCGSaveTextureToAssetSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGSaveTextureToAssetElement", "NodeTitle", "Save Texture to Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает NSLOCTEXT("PCGSaveTextureToAssetElement", "NodeTitle", "Save Texture to Asset")
```

<a id="sym-577247"></a>

## UPCGSaveTextureToAssetSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGSaveTextureToAsset.h, строка 26 · function

```
FText UPCGSaveTextureToAssetSettings::GetNodeTooltipText() const
```

AST · строки 26–26

```
26 Возвращает NSLOCTEXT("PCGSaveTextureToAssetElement", "NodeTooltip", "Save the input texture to a UTexture2D asset. Output format is auto-detected from the input texture (BGRA8, RGBA16F, or RGBA32F). Note: This node is editor only.")
```

<a id="sym-577248"></a>

## UPCGSaveTextureToAssetSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGSaveTextureToAsset.h, строка 27 · function

```
EPCGSettingsType UPCGSaveTextureToAssetSettings::GetType() const
```

AST · строки 27–27

```
27 Возвращает EPCGSettingsType::InputOutput
```

<a id="sym-577249"></a>

## UPCGSaveTextureToAssetSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSaveTextureToAsset.h, строка 31 · prototype

```
TArray<FPCGPinProperties> UPCGSaveTextureToAssetSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567424)

<a id="sym-577250"></a>

## UPCGSaveTextureToAssetSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSaveTextureToAsset.h, строка 32 · prototype

```
TArray<FPCGPinProperties> UPCGSaveTextureToAssetSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567425)

<a id="sym-577251"></a>

## UPCGSaveTextureToAssetSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGSaveTextureToAsset.h, строка 33 · prototype

```
FPCGElementPtr UPCGSaveTextureToAssetSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567426)

<a id="sym-577252"></a>

## UPCGSaveTextureToAssetSettings::IsGPUFriendly

Plugins/PCG/Source/PCG/Public/Elements/PCGSaveTextureToAsset.h, строка 35 · function

```
bool UPCGSaveTextureToAssetSettings::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-577253"></a>

## FPCGSaveTextureToAssetContext::~FPCGSaveTextureToAssetContext

Plugins/PCG/Source/PCG/Public/Elements/PCGSaveTextureToAsset.h, строка 47 · prototype

```
FPCGSaveTextureToAssetContext::~FPCGSaveTextureToAssetContext()
```

[Разбор связанной реализации](symbols-0568.md#sym-567427)

<a id="sym-577254"></a>

## FPCGSaveTextureToAssetContext::AddExtraStructReferencedObjects

Plugins/PCG/Source/PCG/Public/Elements/PCGSaveTextureToAsset.h, строка 50 · prototype

```
void FPCGSaveTextureToAssetContext::AddExtraStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0568.md#sym-567428)

<a id="sym-577255"></a>

## FPCGSaveTextureToAssetElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGSaveTextureToAsset.h, строка 68 · function

```
bool FPCGSaveTextureToAssetElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 68–68

```
68 Возвращает true
```

<a id="sym-577256"></a>

## FPCGSaveTextureToAssetElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGSaveTextureToAsset.h, строка 69 · function

```
bool FPCGSaveTextureToAssetElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–69

```
69 Возвращает false
```

<a id="sym-577257"></a>

## FPCGSaveTextureToAssetElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGSaveTextureToAsset.h, строка 72 · prototype

```
bool FPCGSaveTextureToAssetElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567429)

<a id="sym-577258"></a>

## FPCGSaveTextureToAssetElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/PCGSaveTextureToAsset.h, строка 73 · function

```
bool FPCGSaveTextureToAssetElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 73–73

```
73 Возвращает true
```

<a id="sym-577259"></a>

## FPCGSaveTextureToAssetElement::ReadbackInputTexture

Plugins/PCG/Source/PCG/Public/Elements/PCGSaveTextureToAsset.h, строка 75 · prototype

```
bool FPCGSaveTextureToAssetElement::ReadbackInputTexture(FPCGSaveTextureToAssetContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567433)

<a id="sym-577260"></a>

## UPCGSceneCaptureSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGSceneCapture.h, строка 31 · prototype

```
void UPCGSceneCaptureSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0568.md#sym-567436)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-577261"></a>

## UPCGSceneCaptureSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGSceneCapture.h, строка 37 · function

```
FName UPCGSceneCaptureSettings::GetDefaultNodeName() const
```

AST · строки 37–37

```
37 Возвращает FName(TEXT("SceneCapture"))
```

<a id="sym-577262"></a>

## UPCGSceneCaptureSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGSceneCapture.h, строка 38 · function

```
FText UPCGSceneCaptureSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGSceneCaptureElement", "NodeTitle", "Scene Capture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает NSLOCTEXT("PCGSceneCaptureElement", "NodeTitle", "Scene Capture")
```

<a id="sym-577263"></a>

## UPCGSceneCaptureSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGSceneCapture.h, строка 39 · function

```
FText UPCGSceneCaptureSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGSceneCaptureElement", "NodeTooltip", "Perform a 2D orthographic scene capture and write the result to a render target data. Can be costly, use with caution with runtime generation.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает NSLOCTEXT("PCGSceneCaptureElement", "NodeTooltip", "Perform a 2D orthographic scene capture and write the result to a render target data. Can be costly, use with caution with runtime generation.")
```

<a id="sym-577264"></a>

## UPCGSceneCaptureSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGSceneCapture.h, строка 40 · function

```
EPCGSettingsType UPCGSceneCaptureSettings::GetType() const
```

AST · строки 40–40

```
40 Возвращает EPCGSettingsType::Sampler
```

<a id="sym-577265"></a>

## UPCGSceneCaptureSettings::IsPinUsedByNodeExecution

Plugins/PCG/Source/PCG/Public/Elements/PCGSceneCapture.h, строка 42 · prototype

```
bool UPCGSceneCaptureSettings::IsPinUsedByNodeExecution(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567437)

<a id="sym-577266"></a>

## UPCGSceneCaptureSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSceneCapture.h, строка 45 · prototype

```
TArray<FPCGPinProperties> UPCGSceneCaptureSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567438)

<a id="sym-577267"></a>

## UPCGSceneCaptureSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSceneCapture.h, строка 46 · prototype

```
TArray<FPCGPinProperties> UPCGSceneCaptureSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567439)

<a id="sym-577268"></a>

## UPCGSceneCaptureSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGSceneCapture.h, строка 47 · prototype

```
FPCGElementPtr UPCGSceneCaptureSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567440)

<a id="sym-577269"></a>

## UPCGSceneCaptureSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGSceneCapture.h, строка 49 · prototype

```
EPCGChangeType UPCGSceneCaptureSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567441)

<a id="sym-577270"></a>

## FPCGSceneCaptureContext::AddExtraStructReferencedObjects

Plugins/PCG/Source/PCG/Public/Elements/PCGSceneCapture.h, строка 115 · prototype

```
void FPCGSceneCaptureContext::AddExtraStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0568.md#sym-567442)

<a id="sym-577271"></a>

## FPCGSceneCaptureElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGSceneCapture.h, строка 128 · function

```
bool FPCGSceneCaptureElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 128–128

```
128 Возвращает true
```

<a id="sym-577272"></a>

## FPCGSceneCaptureElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGSceneCapture.h, строка 131 · prototype

```
bool FPCGSceneCaptureElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567443)

<a id="sym-577273"></a>

## UPCGSelectPointsSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGSelectPoints.h, строка 17 · function

```
FName UPCGSelectPointsSettings::GetDefaultNodeName() const
```

AST · строки 17–17

```
17 Возвращает FName(TEXT("SelectPoints"))
```

<a id="sym-577274"></a>

## UPCGSelectPointsSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGSelectPoints.h, строка 18 · function

```
FText UPCGSelectPointsSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGSelectPointsElement", "NodeTitle", "Select Points". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("PCGSelectPointsElement", "NodeTitle", "Select Points")
```

<a id="sym-577275"></a>

## UPCGSelectPointsSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGSelectPoints.h, строка 19 · prototype

```
FText UPCGSelectPointsSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567449)

<a id="sym-577276"></a>

## UPCGSelectPointsSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGSelectPoints.h, строка 20 · function

```
EPCGSettingsType UPCGSelectPointsSettings::GetType() const
```

AST · строки 20–20

```
20 Возвращает EPCGSettingsType::Sampler
```

<a id="sym-577277"></a>

## UPCGSelectPointsSettings::UseSeed

Plugins/PCG/Source/PCG/Public/Elements/PCGSelectPoints.h, строка 22 · function

```
bool UPCGSelectPointsSettings::UseSeed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-577278"></a>

## UPCGSelectPointsSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSelectPoints.h, строка 25 · function

```
TArray<FPCGPinProperties> UPCGSelectPointsSettings::InputPinProperties() const
```

Возвращает результат Super::DefaultPointInputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает Super::DefaultPointInputPinProperties()
```

<a id="sym-577279"></a>

## UPCGSelectPointsSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSelectPoints.h, строка 26 · function

```
TArray<FPCGPinProperties> UPCGSelectPointsSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-577280"></a>

## UPCGSelectPointsSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGSelectPoints.h, строка 27 · prototype

```
FPCGElementPtr UPCGSelectPointsSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567450)

<a id="sym-577281"></a>

## FPCGSelectPointsElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGSelectPoints.h, строка 43 · prototype

```
bool FPCGSelectPointsElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567451)

<a id="sym-577282"></a>

## FPCGSelectPointsElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGSelectPoints.h, строка 44 · function

```
EPCGElementExecutionLoopMode FPCGSelectPointsElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 44–44

```
44 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-577283"></a>

## FPCGSelectPointsElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGSelectPoints.h, строка 45 · function

```
bool FPCGSelectPointsElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-577284"></a>

## FPCGSelfPruningParameters::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGSelfPruning.h, строка 34 · prototype

```
void FPCGSelfPruningParameters::PostLoad()
```

[Разбор связанной реализации](symbols-0568.md#sym-567486)

<a id="sym-577285"></a>

## PCGSelfPruningElement::FPointBitSet::Initialize

Plugins/PCG/Source/PCG/Public/Elements/PCGSelfPruning.h, строка 76 · prototype

```
void PCGSelfPruningElement::FPointBitSet::Initialize(int32 NumPoints)
```

[Разбор связанной реализации](symbols-0568.md#sym-567464)

<a id="sym-577286"></a>

## PCGSelfPruningElement::FPointBitSet::Add

Plugins/PCG/Source/PCG/Public/Elements/PCGSelfPruning.h, строка 77 · prototype

```
void PCGSelfPruningElement::FPointBitSet::Add(int32 Index)
```

[Разбор связанной реализации](symbols-0568.md#sym-567465)

<a id="sym-577287"></a>

## PCGSelfPruningElement::FPointBitSet::Contains

Plugins/PCG/Source/PCG/Public/Elements/PCGSelfPruning.h, строка 78 · prototype

```
bool PCGSelfPruningElement::FPointBitSet::Contains(int32 Index)
```

[Разбор связанной реализации](symbols-0568.md#sym-567466)

<a id="sym-577288"></a>

## PCGSelfPruningElement::FPointBitSet::Initialize

Plugins/PCG/Source/PCG/Public/Elements/PCGSelfPruning.h, строка 81 · function

```
void PCGSelfPruningElement::FPointBitSet::Initialize(const TArray<FPCGPoint> & Points)
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-577289"></a>

## PCGSelfPruningElement::FPointBitSet::Add

Plugins/PCG/Source/PCG/Public/Elements/PCGSelfPruning.h, строка 83 · function

```
void PCGSelfPruningElement::FPointBitSet::Add(const FPCGPoint * Point)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-577290"></a>

## PCGSelfPruningElement::FPointBitSet::Contains

Plugins/PCG/Source/PCG/Public/Elements/PCGSelfPruning.h, строка 85 · function

```
bool PCGSelfPruningElement::FPointBitSet::Contains(const FPCGPoint * Point)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–85

```
85 Возвращает false
```

<a id="sym-577291"></a>

## PCGSelfPruningElement::Execute

Plugins/PCG/Source/PCG/Public/Elements/PCGSelfPruning.h, строка 117 · prototype

```
void PCGSelfPruningElement::Execute(FPCGContext * Context,EPCGSelfPruningType PruningType,float RadiusSimilarityFactor,bool bRandomizedPruning)
```

[Разбор связанной реализации](symbols-0568.md#sym-567480)

Комментарий исходника

```
Will do the self pruning on all inputs in the context. Blocking call (no time slicing). Be careful, it can be very costly.
```

<a id="sym-577292"></a>

## PCGSelfPruningElement::Execute

Plugins/PCG/Source/PCG/Public/Elements/PCGSelfPruning.h, строка 120 · prototype

```
void PCGSelfPruningElement::Execute(FPCGContext * Context,const FPCGSelfPruningParameters & InParameters)
```

[Разбор связанной реализации](symbols-0568.md#sym-567481)

Комментарий исходника

```
Will do the self pruning on all inputs in the context. Blocking call (no time slicing). Be careful, it can be very costly.
```

<a id="sym-577293"></a>

## PCGSelfPruningElement::ExecuteSlice

Plugins/PCG/Source/PCG/Public/Elements/PCGSelfPruning.h, строка 123 · prototype

```
bool PCGSelfPruningElement::ExecuteSlice(FIterationState & InState,const FPCGSelfPruningParameters & InParameters,FPCGContext * InOptionalContext=nullptr)
```

[Разбор связанной реализации](symbols-0568.md#sym-567482)

Комментарий исходника

```
Will execute self pruning according to the info from FIterationState. Time sliced call, will return true if it is done.
```

<a id="sym-577294"></a>

## UPCGSelfPruningSettings::UPCGSelfPruningSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGSelfPruning.h, строка 131 · prototype

```
UPCGSelfPruningSettings::UPCGSelfPruningSettings()
```

[Разбор связанной реализации](symbols-0568.md#sym-567487)

<a id="sym-577295"></a>

## UPCGSelfPruningSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGSelfPruning.h, строка 134 · prototype

```
void UPCGSelfPruningSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0568.md#sym-567488)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-577296"></a>

## UPCGSelfPruningSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGSelfPruning.h, строка 143 · function

```
FName UPCGSelfPruningSettings::GetDefaultNodeName() const
```

AST · строки 143–143

```
143 Возвращает FName(TEXT("SelfPruning"))
```

<a id="sym-577297"></a>

## UPCGSelfPruningSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGSelfPruning.h, строка 144 · function

```
FText UPCGSelfPruningSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGSelfPruningSettings", "NodeTitle", "Self Pruning". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает NSLOCTEXT("PCGSelfPruningSettings", "NodeTitle", "Self Pruning")
```

<a id="sym-577298"></a>

## UPCGSelfPruningSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGSelfPruning.h, строка 145 · function

```
EPCGSettingsType UPCGSelfPruningSettings::GetType() const
```

AST · строки 145–145

```
145 Возвращает EPCGSettingsType::Filter
```

<a id="sym-577299"></a>

## UPCGSelfPruningSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSelfPruning.h, строка 150 · function

```
TArray<FPCGPinProperties> UPCGSelfPruningSettings::InputPinProperties() const
```

Возвращает результат Super::DefaultPointInputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает Super::DefaultPointInputPinProperties()
```

<a id="sym-577300"></a>

## UPCGSelfPruningSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSelfPruning.h, строка 151 · function

```
TArray<FPCGPinProperties> UPCGSelfPruningSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-577301"></a>

## UPCGSelfPruningSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGSelfPruning.h, строка 152 · prototype

```
FPCGElementPtr UPCGSelfPruningSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567489)

<a id="sym-577302"></a>

## FPCGSelfPruningElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGSelfPruning.h, строка 171 · prototype

```
bool FPCGSelfPruningElement::PrepareDataInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567490)

<a id="sym-577303"></a>

## FPCGSelfPruningElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGSelfPruning.h, строка 172 · prototype

```
bool FPCGSelfPruningElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567492)

<a id="sym-577304"></a>

## FPCGSelfPruningElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGSelfPruning.h, строка 173 · prototype

```
bool FPCGSelfPruningElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567494)

<a id="sym-577305"></a>

## FPCGSelfPruningElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGSelfPruning.h, строка 174 · function

```
EPCGElementExecutionLoopMode FPCGSelfPruningElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 174–174

```
174 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-577306"></a>

## FPCGSelfPruningElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGSelfPruning.h, строка 175 · function

```
bool FPCGSelfPruningElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 175–175

```
175 Возвращает true
```

<a id="sym-577307"></a>

## UPCGSkinnedMeshSpawnerSettings::UPCGSkinnedMeshSpawnerSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawner.h, строка 28 · prototype

```
UE_API UPCGSkinnedMeshSpawnerSettings::UPCGSkinnedMeshSpawnerSettings(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0568.md#sym-567495)

<a id="sym-577308"></a>

## UPCGSkinnedMeshSpawnerSettings::CreateKernels

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawner.h, строка 33 · prototype

```
void UPCGSkinnedMeshSpawnerSettings::CreateKernels(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,const UPCGNode * InNode,TArray<UPCGComputeKernel * > & OutKernels,TArray<FPCGKernelEdge> & OutEdges) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567496)

Комментарий исходника

```
virtual bool DisplayExecuteOnGPUSetting() const override { return true; } // Disabled pending testing.
```

<a id="sym-577309"></a>

## UPCGSkinnedMeshSpawnerSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawner.h, строка 34 · function

```
FName UPCGSkinnedMeshSpawnerSettings::GetDefaultNodeName() const
```

AST · строки 34–34

```
34 Возвращает FName(TEXT("SkinnedMeshSpawner"))
```

<a id="sym-577310"></a>

## UPCGSkinnedMeshSpawnerSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawner.h, строка 35 · prototype

```
UE_API FText UPCGSkinnedMeshSpawnerSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567497)

<a id="sym-577311"></a>

## UPCGSkinnedMeshSpawnerSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawner.h, строка 36 · function

```
EPCGSettingsType UPCGSkinnedMeshSpawnerSettings::GetType() const
```

AST · строки 36–36

```
36 Возвращает EPCGSettingsType::Spawner
```

<a id="sym-577312"></a>

## UPCGSkinnedMeshSpawnerSettings::ApplyDeprecation

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawner.h, строка 37 · prototype

```
UE_API void UPCGSkinnedMeshSpawnerSettings::ApplyDeprecation(UPCGNode * InOutNode)
```

[Разбор связанной реализации](symbols-0568.md#sym-567498)

<a id="sym-577313"></a>

## UPCGSkinnedMeshSpawnerSettings::UseSeed

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawner.h, строка 39 · function

```
bool UPCGSkinnedMeshSpawnerSettings::UseSeed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-577314"></a>

## UPCGSkinnedMeshSpawnerSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawner.h, строка 42 · prototype

```
UE_API TArray<FPCGPinProperties> UPCGSkinnedMeshSpawnerSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567499)

<a id="sym-577315"></a>

## UPCGSkinnedMeshSpawnerSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawner.h, строка 43 · function

```
TArray<FPCGPinProperties> UPCGSkinnedMeshSpawnerSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-577316"></a>

## UPCGSkinnedMeshSpawnerSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawner.h, строка 44 · prototype

```
UE_API FPCGElementPtr UPCGSkinnedMeshSpawnerSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567500)

<a id="sym-577317"></a>

## UPCGSkinnedMeshSpawnerSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawner.h, строка 49 · prototype

```
UE_API void UPCGSkinnedMeshSpawnerSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0568.md#sym-567508)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-577318"></a>

## UPCGSkinnedMeshSpawnerSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawner.h, строка 51 · prototype

```
UE_API void UPCGSkinnedMeshSpawnerSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0568.md#sym-567509)

<a id="sym-577319"></a>

## UPCGSkinnedMeshSpawnerSettings::CanEditChange

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawner.h, строка 52 · prototype

```
UE_API bool UPCGSkinnedMeshSpawnerSettings::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567510)

<a id="sym-577320"></a>

## UPCGSkinnedMeshSpawnerSettings::SetInstancePackerType

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawner.h, строка 57 · prototype

```
UE_API void UPCGSkinnedMeshSpawnerSettings::SetInstancePackerType(TSubclassOf<UPCGSkinnedMeshInstanceDataPackerBase> InInstancePackerType)
```

[Разбор связанной реализации](symbols-0568.md#sym-567511)

<a id="sym-577321"></a>

## UPCGSkinnedMeshSpawnerSettings::RefreshInstancePacker

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawner.h, строка 103 · prototype

```
void UPCGSkinnedMeshSpawnerSettings::RefreshInstancePacker()
```

[Разбор связанной реализации](symbols-0568.md#sym-567512)

<a id="sym-577322"></a>

## FPCGSkinnedMeshSpawnerElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawner.h, строка 109 · prototype

```
UE_API bool FPCGSkinnedMeshSpawnerElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567505)

<a id="sym-577323"></a>

## FPCGSkinnedMeshSpawnerElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawner.h, строка 110 · function

```
bool FPCGSkinnedMeshSpawnerElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 110–110

```
110 Возвращает false
```

<a id="sym-577324"></a>

## FPCGSkinnedMeshSpawnerElement::CreateContext

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawner.h, строка 113 · prototype

```
UE_API FPCGContext * FPCGSkinnedMeshSpawnerElement::CreateContext()
```

[Разбор связанной реализации](symbols-0568.md#sym-567501)

<a id="sym-577325"></a>

## FPCGSkinnedMeshSpawnerElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawner.h, строка 114 · prototype

```
UE_API bool FPCGSkinnedMeshSpawnerElement::PrepareDataInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567502)

<a id="sym-577326"></a>

## FPCGSkinnedMeshSpawnerElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawner.h, строка 115 · prototype

```
UE_API bool FPCGSkinnedMeshSpawnerElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567504)

<a id="sym-577327"></a>

## FPCGSkinnedMeshSpawnerElement::AbortInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawner.h, строка 116 · prototype

```
UE_API void FPCGSkinnedMeshSpawnerElement::AbortInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567507)

<a id="sym-577328"></a>

## FPCGSkinnedMeshSpawnerElement::SpawnSkinnedMeshInstances

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawner.h, строка 118 · prototype

```
UE_API void FPCGSkinnedMeshSpawnerElement::SpawnSkinnedMeshInstances(FPCGSkinnedMeshSpawnerContext * Context,const FPCGSkinnedMeshInstanceList & InstanceList,AActor * TargetActor,const FPCGSkinnedMeshPackedCustomData * InPackedCustomData) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567506)

<a id="sym-577329"></a>

## FPCGSkinnedMeshSpawnerContext::FPackedInstanceListData::FPackedInstanceListData

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawnerContext.h, строка 18 · prototype

```
FPCGSkinnedMeshSpawnerContext::FPackedInstanceListData::FPackedInstanceListData()
```

[Разбор связанной реализации](symbols-0568.md#sym-567513)

<a id="sym-577330"></a>

## FPCGSkinnedMeshSpawnerContext::FPackedInstanceListData::~FPackedInstanceListData

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawnerContext.h, строка 19 · prototype

```
FPCGSkinnedMeshSpawnerContext::FPackedInstanceListData::~FPackedInstanceListData()
```

[Разбор связанной реализации](symbols-0568.md#sym-567514)

<a id="sym-577331"></a>

## FPCGSkinnedMeshSpawnerContext::ResetInputIterationData

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawnerContext.h, строка 62 · prototype

```
void FPCGSkinnedMeshSpawnerContext::ResetInputIterationData()
```

[Разбор связанной реализации](symbols-0568.md#sym-567515)

<a id="sym-577332"></a>

## UPCGSkinnedMeshSpawnerKernel::ComputeOutputBindingDataDesc

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawnerKernel.h, строка 22 · prototype

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGSkinnedMeshSpawnerKernel::ComputeOutputBindingDataDesc(FName InOutputPinLabel,UPCGDataBinding * InBinding) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567516)

<a id="sym-577333"></a>

## UPCGSkinnedMeshSpawnerKernel::ComputeThreadCount

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawnerKernel.h, строка 23 · prototype

```
int UPCGSkinnedMeshSpawnerKernel::ComputeThreadCount(const UPCGDataBinding * Binding) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567517)

<a id="sym-577334"></a>

## UPCGSkinnedMeshSpawnerKernel::GetSourceFilePath

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawnerKernel.h, строка 25 · function

```
const TCHAR * UPCGSkinnedMeshSpawnerKernel::GetSourceFilePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/PCG/Private/Elements/PCGStaticMeshSpawner.usf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает TEXT("/Plugin/PCG/Private/Elements/PCGStaticMeshSpawner.usf")
```

<a id="sym-577335"></a>

## UPCGSkinnedMeshSpawnerKernel::GetCookedSource

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawnerKernel.h, строка 26 · prototype

```
FString UPCGSkinnedMeshSpawnerKernel::GetCookedSource(FPCGGPUCompilationContext & InOutContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567518)

<a id="sym-577336"></a>

## UPCGSkinnedMeshSpawnerKernel::GetEntryPoint

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawnerKernel.h, строка 27 · function

```
FString UPCGSkinnedMeshSpawnerKernel::GetEntryPoint() const
```

Возвращает результат TEXT с аргументами "PCGStaticMeshSpawnerCS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает TEXT("PCGStaticMeshSpawnerCS")
```

<a id="sym-577337"></a>

## UPCGSkinnedMeshSpawnerKernel::CreateAdditionalInputDataInterfaces

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawnerKernel.h, строка 28 · prototype

```
void UPCGSkinnedMeshSpawnerKernel::CreateAdditionalInputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & OutDataInterfaces) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567519)

<a id="sym-577338"></a>

## UPCGSkinnedMeshSpawnerKernel::CreateAdditionalOutputDataInterfaces

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawnerKernel.h, строка 29 · prototype

```
void UPCGSkinnedMeshSpawnerKernel::CreateAdditionalOutputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & OutDataInterfaces) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567520)

<a id="sym-577339"></a>

## UPCGSkinnedMeshSpawnerKernel::GetInputPins

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawnerKernel.h, строка 32 · prototype

```
void UPCGSkinnedMeshSpawnerKernel::GetInputPins(TArray<FPCGPinProperties> & OutPins) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567521)

<a id="sym-577340"></a>

## UPCGSkinnedMeshSpawnerKernel::GetOutputPins

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawnerKernel.h, строка 33 · prototype

```
void UPCGSkinnedMeshSpawnerKernel::GetOutputPins(TArray<FPCGPinPropertiesGPU> & OutPins) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567522)

<a id="sym-577341"></a>

## UPCGSkinnedMeshSpawnerKernel::GetProduceOutputPoints

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawnerKernel.h, строка 35 · function

```
bool UPCGSkinnedMeshSpawnerKernel::GetProduceOutputPoints() const
```

AST · строки 35–35

```
35 Возвращает bProduceOutputPoints
```

<a id="sym-577342"></a>

## UPCGSkinnedMeshSpawnerKernel::SetProduceOutputPoints

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawnerKernel.h, строка 36 · function

```
void UPCGSkinnedMeshSpawnerKernel::SetProduceOutputPoints(bool bInProduceOutputPoints)
```

Выполняет присваивание bProduceOutputPoints из bInProduceOutputPoints. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в bProduceOutputPoints значение bInProduceOutputPoints
```

<a id="sym-577343"></a>

## UPCGSkinnedMeshSpawnerKernel::PerformStaticValidation

Plugins/PCG/Source/PCG/Public/Elements/PCGSkinnedMeshSpawnerKernel.h, строка 40 · prototype

```
bool UPCGSkinnedMeshSpawnerKernel::PerformStaticValidation()
```

[Разбор связанной реализации](symbols-0568.md#sym-567523)

<a id="sym-577344"></a>

## UPCGSortAttributesSettings::UPCGSortAttributesSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGSortAttributes.h, строка 40 · prototype

```
UPCGSortAttributesSettings::UPCGSortAttributesSettings()
```

[Разбор связанной реализации](symbols-0568.md#sym-567526)

<a id="sym-577345"></a>

## UPCGSortAttributesSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGSortAttributes.h, строка 43 · prototype

```
void UPCGSortAttributesSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0568.md#sym-567527)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-577346"></a>

## UPCGSortAttributesSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGSortAttributes.h, строка 48 · prototype

```
FName UPCGSortAttributesSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567528)

<a id="sym-577347"></a>

## UPCGSortAttributesSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGSortAttributes.h, строка 49 · prototype

```
FText UPCGSortAttributesSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567529)

<a id="sym-577348"></a>

## UPCGSortAttributesSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGSortAttributes.h, строка 50 · prototype

```
FText UPCGSortAttributesSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567530)

<a id="sym-577349"></a>

## UPCGSortAttributesSettings::GetNodeTitleAliases

Plugins/PCG/Source/PCG/Public/Elements/PCGSortAttributes.h, строка 51 · prototype

```
TArray<FText> UPCGSortAttributesSettings::GetNodeTitleAliases() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567531)

<a id="sym-577350"></a>

## UPCGSortAttributesSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGSortAttributes.h, строка 52 · function

```
EPCGSettingsType UPCGSortAttributesSettings::GetType() const
```

AST · строки 52–52

```
52 Возвращает EPCGSettingsType::Generic
```

<a id="sym-577351"></a>

## UPCGSortAttributesSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGSortAttributes.h, строка 55 · function

```
bool UPCGSortAttributesSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-577352"></a>

## UPCGSortAttributesSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGSortAttributes.h, строка 56 · prototype

```
FString UPCGSortAttributesSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567532)

<a id="sym-577353"></a>

## UPCGSortAttributesSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSortAttributes.h, строка 59 · prototype

```
TArray<FPCGPinProperties> UPCGSortAttributesSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567534)

<a id="sym-577354"></a>

## UPCGSortAttributesSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGSortAttributes.h, строка 60 · prototype

```
FPCGElementPtr UPCGSortAttributesSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567535)

<a id="sym-577355"></a>

## FPCGSortAttributesElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGSortAttributes.h, строка 85 · prototype

```
bool FPCGSortAttributesElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567536)

<a id="sym-577356"></a>

## FPCGSortAttributesElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGSortAttributes.h, строка 86 · function

```
EPCGElementExecutionLoopMode FPCGSortAttributesElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 86–86

```
86 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-577357"></a>

## FPCGSortAttributesElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGSortAttributes.h, строка 87 · function

```
bool FPCGSortAttributesElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–87

```
87 Возвращает true
```

<a id="sym-577358"></a>

## UPCGSortTagsSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGSortTags.h, строка 23 · prototype

```
FName UPCGSortTagsSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567538)

<a id="sym-577359"></a>

## UPCGSortTagsSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGSortTags.h, строка 24 · prototype

```
FText UPCGSortTagsSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567539)

<a id="sym-577360"></a>

## UPCGSortTagsSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGSortTags.h, строка 25 · prototype

```
FText UPCGSortTagsSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567540)

<a id="sym-577361"></a>

## UPCGSortTagsSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGSortTags.h, строка 26 · function

```
EPCGSettingsType UPCGSortTagsSettings::GetType() const
```

AST · строки 26–26

```
26 Возвращает EPCGSettingsType::Generic
```

<a id="sym-577362"></a>

## UPCGSortTagsSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGSortTags.h, строка 29 · function

```
bool UPCGSortTagsSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-577363"></a>

## UPCGSortTagsSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSortTags.h, строка 32 · prototype

```
TArray<FPCGPinProperties> UPCGSortTagsSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567541)

<a id="sym-577364"></a>

## UPCGSortTagsSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGSortTags.h, строка 33 · prototype

```
FPCGElementPtr UPCGSortTagsSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567542)

<a id="sym-577365"></a>

## UPCGSortTagsSettings::IsGPUFriendly

Plugins/PCG/Source/PCG/Public/Elements/PCGSortTags.h, строка 35 · function

```
bool UPCGSortTagsSettings::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-577366"></a>

## FPCGSortTagsElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGSortTags.h, строка 50 · prototype

```
bool FPCGSortTagsElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567543)

<a id="sym-577367"></a>

## FPCGSortTagsElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGSortTags.h, строка 51 · function

```
bool FPCGSortTagsElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-577368"></a>

## FPCGSortTagsElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/PCGSortTags.h, строка 52 · function

```
bool FPCGSortTagsElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-577369"></a>

## PCGSpatialNoise::CalcLocalCoordinates2D

Plugins/PCG/Source/PCG/Public/Elements/PCGSpatialNoise.h, строка 51 · prototype

```
FLocalCoordinates2D PCGSpatialNoise::CalcLocalCoordinates2D(const FBox & ActorLocalBox,const FTransform & ActorTransformInverse,FVector2D Scale,const FVector & Position)
```

[Разбор связанной реализации](symbols-0568.md#sym-567566)

<a id="sym-577370"></a>

## PCGSpatialNoise::CalcEdgeBlendAmount2D

Plugins/PCG/Source/PCG/Public/Elements/PCGSpatialNoise.h, строка 52 · prototype

```
double PCGSpatialNoise::CalcEdgeBlendAmount2D(const FLocalCoordinates2D & LocalCoords,double EdgeBlendDistance)
```

[Разбор связанной реализации](symbols-0568.md#sym-567567)

<a id="sym-577371"></a>

## UPCGSpatialNoiseSettings::UPCGSpatialNoiseSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGSpatialNoise.h, строка 64 · prototype

```
UPCGSpatialNoiseSettings::UPCGSpatialNoiseSettings()
```

[Разбор связанной реализации](symbols-0568.md#sym-567545)

<a id="sym-577372"></a>

## UPCGSpatialNoiseSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGSpatialNoise.h, строка 68 · function

```
FName UPCGSpatialNoiseSettings::GetDefaultNodeName() const
```

AST · строки 68–68

```
68 Возвращает FName(TEXT("Spatial Noise"))
```

<a id="sym-577373"></a>

## UPCGSpatialNoiseSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGSpatialNoise.h, строка 69 · function

```
FText UPCGSpatialNoiseSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGSpatialNoise", "NodeTitle", "Spatial Noise". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает NSLOCTEXT("PCGSpatialNoise", "NodeTitle", "Spatial Noise")
```

<a id="sym-577374"></a>

## UPCGSpatialNoiseSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGSpatialNoise.h, строка 70 · function

```
EPCGSettingsType UPCGSpatialNoiseSettings::GetType() const
```

AST · строки 70–70

```
70 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-577375"></a>

## UPCGSpatialNoiseSettings::ApplyDeprecation

Plugins/PCG/Source/PCG/Public/Elements/PCGSpatialNoise.h, строка 71 · prototype

```
void UPCGSpatialNoiseSettings::ApplyDeprecation(UPCGNode * InOutNode)
```

[Разбор связанной реализации](symbols-0568.md#sym-567546)

<a id="sym-577376"></a>

## UPCGSpatialNoiseSettings::UseSeed

Plugins/PCG/Source/PCG/Public/Elements/PCGSpatialNoise.h, строка 73 · prototype

```
bool UPCGSpatialNoiseSettings::UseSeed() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567547)

<a id="sym-577377"></a>

## UPCGSpatialNoiseSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSpatialNoise.h, строка 76 · prototype

```
TArray<FPCGPinProperties> UPCGSpatialNoiseSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567548)

<a id="sym-577378"></a>

## UPCGSpatialNoiseSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSpatialNoise.h, строка 77 · prototype

```
TArray<FPCGPinProperties> UPCGSpatialNoiseSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567549)

<a id="sym-577379"></a>

## UPCGSpatialNoiseSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGSpatialNoise.h, строка 79 · prototype

```
FPCGElementPtr UPCGSpatialNoiseSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567550)

<a id="sym-577380"></a>

## FPCGSpatialNoise::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGSpatialNoise.h, строка 157 · prototype

```
bool FPCGSpatialNoise::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567581)

<a id="sym-577381"></a>

## FPCGSpatialNoise::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGSpatialNoise.h, строка 158 · function

```
EPCGElementExecutionLoopMode FPCGSpatialNoise::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 158–158

```
158 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-577382"></a>

## FPCGSpatialNoise::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGSpatialNoise.h, строка 159 · function

```
bool FPCGSpatialNoise::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 159–159

```
159 Возвращает true
```

<a id="sym-577383"></a>

## UPCGSpawnActorSettings::UPCGSpawnActorSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 46 · prototype

```
UPCGSpawnActorSettings::UPCGSpawnActorSettings(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0568.md#sym-567587)

<a id="sym-577384"></a>

## UPCGSpawnActorSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 123 · prototype

```
void UPCGSpawnActorSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0568.md#sym-567599)

<a id="sym-577385"></a>

## UPCGSpawnActorSettings::BeginDestroy

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 124 · prototype

```
void UPCGSpawnActorSettings::BeginDestroy()
```

[Разбор связанной реализации](symbols-0568.md#sym-567596)

<a id="sym-577386"></a>

## UPCGSpawnActorSettings::PreEditChange

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 127 · prototype

```
void UPCGSpawnActorSettings::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0568.md#sym-567603)

<a id="sym-577387"></a>

## UPCGSpawnActorSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 128 · prototype

```
void UPCGSpawnActorSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0568.md#sym-567604)

<a id="sym-577388"></a>

## UPCGSpawnActorSettings::PreEditUndo

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 129 · prototype

```
void UPCGSpawnActorSettings::PreEditUndo()
```

[Разбор связанной реализации](symbols-0568.md#sym-567605)

<a id="sym-577389"></a>

## UPCGSpawnActorSettings::PostEditUndo

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 130 · prototype

```
void UPCGSpawnActorSettings::PostEditUndo()
```

[Разбор связанной реализации](symbols-0568.md#sym-567606)

<a id="sym-577390"></a>

## UPCGSpawnActorSettings::CreateNode

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 134 · prototype

```
UPCGNode * UPCGSpawnActorSettings::CreateNode() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567588)

Комментарий исходника

```
~Begin UPCGSettings interface
```

<a id="sym-577391"></a>

## UPCGSpawnActorSettings::SetTemplateActorClass

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 136 · prototype

```
void UPCGSpawnActorSettings::SetTemplateActorClass(const TSubclassOf<AActor> & InTemplateActorClass)
```

[Разбор связанной реализации](symbols-0568.md#sym-567589)

<a id="sym-577392"></a>

## UPCGSpawnActorSettings::SetAllowTemplateActorEditing

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 137 · prototype

```
void UPCGSpawnActorSettings::SetAllowTemplateActorEditing(bool bInAllowTemplateActorEditing)
```

[Разбор связанной реализации](symbols-0568.md#sym-567590)

<a id="sym-577393"></a>

## UPCGSpawnActorSettings::GetTemplateActorClass

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 138 · function

```
const TSubclassOf<AActor> & UPCGSpawnActorSettings::GetTemplateActorClass() const
```

Границы Ctags · строки 138–138

```
138 Возвращает TemplateActorClass
```

<a id="sym-577394"></a>

## UPCGSpawnActorSettings::GetAllowTemplateActorEditing

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 141 · prototype

```
bool UPCGSpawnActorSettings::GetAllowTemplateActorEditing() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567591)

<a id="sym-577395"></a>

## UPCGSpawnActorSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 144 · function

```
FName UPCGSpawnActorSettings::GetDefaultNodeName() const
```

AST · строки 144–144

```
144 Возвращает FName(TEXT("SpawnActor"))
```

<a id="sym-577396"></a>

## UPCGSpawnActorSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 145 · function

```
FText UPCGSpawnActorSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGSpawnActorSettings", "NodeTitle", "Spawn Actor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает NSLOCTEXT("PCGSpawnActorSettings", "NodeTitle", "Spawn Actor")
```

<a id="sym-577397"></a>

## UPCGSpawnActorSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 146 · prototype

```
EPCGSettingsType UPCGSpawnActorSettings::GetType() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567618)

<a id="sym-577398"></a>

## UPCGSpawnActorSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 151 · prototype

```
EPCGChangeType UPCGSpawnActorSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567600)

<a id="sym-577399"></a>

## UPCGSpawnActorSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 153 · prototype

```
TArray<FPCGPinProperties> UPCGSpawnActorSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567601)

<a id="sym-577400"></a>

## UPCGSpawnActorSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 154 · function

```
TArray<FPCGPinProperties> UPCGSpawnActorSettings::OutputPinProperties() const
```

Возвращает результат DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает DefaultPointOutputPinProperties()
```

<a id="sym-577401"></a>

## UPCGSpawnActorSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 155 · prototype

```
FPCGElementPtr UPCGSpawnActorSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567592)

<a id="sym-577402"></a>

## UPCGSpawnActorSettings::IsDynamicGraph

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 161 · function

```
bool UPCGSpawnActorSettings::IsDynamicGraph() const
```

AST · строки 161–161

```
161 Возвращает bSpawnByAttribute
```

<a id="sym-577403"></a>

## UPCGSpawnActorSettings::GetSubgraphInterface

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 162 · prototype

```
UPCGGraphInterface * UPCGSpawnActorSettings::GetSubgraphInterface() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567595)

<a id="sym-577404"></a>

## UPCGSpawnActorSettings::GetGraphInterfaceFromActorSubclass

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 164 · prototype

```
UPCGGraphInterface * UPCGSpawnActorSettings::GetGraphInterfaceFromActorSubclass(TSubclassOf<AActor> InTemplateActorClass)
```

[Разбор связанной реализации](symbols-0568.md#sym-567593)

<a id="sym-577405"></a>

## UPCGSpawnActorSettings::SetupBlueprintEvent

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 170 · prototype

```
void UPCGSpawnActorSettings::SetupBlueprintEvent()
```

[Разбор связанной реализации](symbols-0568.md#sym-567597)

<a id="sym-577406"></a>

## UPCGSpawnActorSettings::TeardownBlueprintEvent

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 171 · prototype

```
void UPCGSpawnActorSettings::TeardownBlueprintEvent()
```

[Разбор связанной реализации](symbols-0568.md#sym-567598)

<a id="sym-577407"></a>

## UPCGSpawnActorSettings::OnObjectsReplaced

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 172 · prototype

```
void UPCGSpawnActorSettings::OnObjectsReplaced(const TMap<UObject *,UObject * > & InOldToNewInstances)
```

[Разбор связанной реализации](symbols-0568.md#sym-567607)

<a id="sym-577408"></a>

## UPCGSpawnActorSettings::RefreshTemplateActor

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 174 · prototype

```
void UPCGSpawnActorSettings::RefreshTemplateActor()
```

[Разбор связанной реализации](symbols-0568.md#sym-567608)

<a id="sym-577409"></a>

## UPCGSpawnActorNode::GetSubgraphInterface

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 186 · prototype

```
TObjectPtr<UPCGGraphInterface> UPCGSpawnActorNode::GetSubgraphInterface() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567602)

Комментарий исходника

```
~Begin UPCGBaseSubgraphNode interface
```

<a id="sym-577410"></a>

## FPCGSpawnActorElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 193 · function

```
bool FPCGSpawnActorElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 193–193

```
193 Возвращает true
```

<a id="sym-577411"></a>

## FPCGSpawnActorElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 194 · function

```
bool FPCGSpawnActorElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 194–194

```
194 Возвращает false
```

<a id="sym-577412"></a>

## FPCGSpawnActorElement::IsPassthrough

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 195 · function

```
bool FPCGSpawnActorElement::IsPassthrough(const UPCGSettings * InSettings) const
```

Возвращает результат применения оператора ! к InSettings.

AST · строки 195–195

```
195 Возвращает !InSettings
```

<a id="sym-577413"></a>

## FPCGSpawnActorElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 196 · function

```
bool FPCGSpawnActorElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 196–196

```
196 Возвращает true
```

<a id="sym-577414"></a>

## FPCGSpawnActorElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 199 · prototype

```
bool FPCGSpawnActorElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567609)

<a id="sym-577415"></a>

## FPCGSpawnActorElement::SpawnAndPrepareSubgraphs

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 202 · prototype

```
bool FPCGSpawnActorElement::SpawnAndPrepareSubgraphs(FPCGSubgraphContext * Context,const UPCGSpawnActorSettings * Settings) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567610)

<a id="sym-577416"></a>

## FPCGSpawnActorElement::GetNewActorTags

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 204 · prototype

```
TArray<FName> FPCGSpawnActorElement::GetNewActorTags(FPCGContext * Context,AActor * TargetActor,bool bInheritActorTags,const TArray<FName> & AdditionalTags) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567617)

<a id="sym-577417"></a>

## FPCGSpawnActorElement::CollapseIntoTargetActor

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 206 · prototype

```
void FPCGSpawnActorElement::CollapseIntoTargetActor(FPCGSubgraphContext * Context,AActor * TargetActor,TSubclassOf<AActor> TemplateActorClass,const UPCGBasePointData * PointData) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567613)

<a id="sym-577418"></a>

## FPCGSpawnActorElement::SpawnActors

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnActor.h, строка 207 · prototype

```
void FPCGSpawnActorElement::SpawnActors(FPCGSubgraphContext * Context,UObject * TargetWorldObject,TSubclassOf<AActor> TemplateActorClass,AActor * TemplateActor,FPCGTaggedData & Output,const UPCGBasePointData * PointData,UPCGBasePointData * OutPointData) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567615)

<a id="sym-577419"></a>

## UPCGSpawnSplineSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnSpline.h, строка 24 · prototype

```
FName UPCGSpawnSplineSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567619)

<a id="sym-577420"></a>

## UPCGSpawnSplineSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnSpline.h, строка 25 · prototype

```
FText UPCGSpawnSplineSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567620)

<a id="sym-577421"></a>

## UPCGSpawnSplineSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnSpline.h, строка 26 · function

```
EPCGSettingsType UPCGSpawnSplineSettings::GetType() const
```

AST · строки 26–26

```
26 Возвращает EPCGSettingsType::Spawner
```

<a id="sym-577422"></a>

## UPCGSpawnSplineSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnSpline.h, строка 30 · prototype

```
TArray<FPCGPinProperties> UPCGSpawnSplineSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567622)

<a id="sym-577423"></a>

## UPCGSpawnSplineSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnSpline.h, строка 31 · prototype

```
TArray<FPCGPinProperties> UPCGSpawnSplineSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567623)

<a id="sym-577424"></a>

## UPCGSpawnSplineSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnSpline.h, строка 32 · prototype

```
FPCGElementPtr UPCGSpawnSplineSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567621)

<a id="sym-577425"></a>

## FPCGSpawnSplineElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnSpline.h, строка 72 · function

```
bool FPCGSpawnSplineElement::CanExecuteOnlyOnMainThread(FPCGContext *) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 72–72

```
72 Возвращает true
```

<a id="sym-577426"></a>

## FPCGSpawnSplineElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnSpline.h, строка 73 · function

```
bool FPCGSpawnSplineElement::IsCacheable(const UPCGSettings *) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–73

```
73 Возвращает false
```

<a id="sym-577427"></a>

## FPCGSpawnSplineElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnSpline.h, строка 75 · prototype

```
bool FPCGSpawnSplineElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567624)

<a id="sym-577428"></a>

## UPCGSpawnSplineMeshSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnSplineMesh.h, строка 32 · prototype

```
void UPCGSpawnSplineMeshSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0568.md#sym-567626)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-577429"></a>

## UPCGSpawnSplineMeshSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnSplineMesh.h, строка 37 · function

```
FName UPCGSpawnSplineMeshSettings::GetDefaultNodeName() const
```

AST · строки 37–37

```
37 Возвращает FName(TEXT("SpawnSplineMesh"))
```

<a id="sym-577430"></a>

## UPCGSpawnSplineMeshSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnSplineMesh.h, строка 38 · function

```
FText UPCGSpawnSplineMeshSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGSpawnSplineMeshElement", "NodeTitle", "Spawn Spline Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает NSLOCTEXT("PCGSpawnSplineMeshElement", "NodeTitle", "Spawn Spline Mesh")
```

<a id="sym-577431"></a>

## UPCGSpawnSplineMeshSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnSplineMesh.h, строка 39 · prototype

```
FText UPCGSpawnSplineMeshSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567627)

<a id="sym-577432"></a>

## UPCGSpawnSplineMeshSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnSplineMesh.h, строка 40 · function

```
EPCGSettingsType UPCGSpawnSplineMeshSettings::GetType() const
```

AST · строки 40–40

```
40 Возвращает EPCGSettingsType::Spawner
```

<a id="sym-577433"></a>

## UPCGSpawnSplineMeshSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnSplineMesh.h, строка 44 · prototype

```
TArray<FPCGPinProperties> UPCGSpawnSplineMeshSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567628)

<a id="sym-577434"></a>

## UPCGSpawnSplineMeshSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnSplineMesh.h, строка 45 · prototype

```
TArray<FPCGPinProperties> UPCGSpawnSplineMeshSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567629)

<a id="sym-577435"></a>

## UPCGSpawnSplineMeshSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnSplineMesh.h, строка 46 · prototype

```
FPCGElementPtr UPCGSpawnSplineMeshSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567630)

<a id="sym-577436"></a>

## FPCGSpawnSplineMeshElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnSplineMesh.h, строка 104 · function

```
bool FPCGSpawnSplineMeshElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 104–104

```
104 Возвращает true
```

<a id="sym-577437"></a>

## FPCGSpawnSplineMeshElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnSplineMesh.h, строка 105 · function

```
bool FPCGSpawnSplineMeshElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 105–105

```
105 Возвращает false
```

<a id="sym-577438"></a>

## FPCGSpawnSplineMeshElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnSplineMesh.h, строка 108 · prototype

```
bool FPCGSpawnSplineMeshElement::PrepareDataInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567631)

<a id="sym-577439"></a>

## FPCGSpawnSplineMeshElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGSpawnSplineMesh.h, строка 109 · prototype

```
bool FPCGSpawnSplineMeshElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567634)

<a id="sym-577440"></a>

## PCGSplineDirection::IsClockwiseXY

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineDirection.h, строка 14 · prototype

```
bool PCGSplineDirection::IsClockwiseXY(const UPCGSplineData * InputSplineData)
```

[Разбор связанной реализации](symbols-0568.md#sym-567638)

Комментарий исходника

```
Test spline controls points to know if they are clockwise on the XY plane (clockwise around the Z axis).
```

<a id="sym-577441"></a>

## PCGSplineDirection::Reverse

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineDirection.h, строка 17 · prototype

```
UPCGSplineData * PCGSplineDirection::Reverse(const UPCGSplineData * InputSplineData,FPCGContext * Context)
```

[Разбор связанной реализации](symbols-0568.md#sym-567639)

Комментарий исходника

```
Return the same spline data, but with its control points in reverse order.
```

<a id="sym-577442"></a>

## UPCGReverseSplineSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineDirection.h, строка 48 · prototype

```
void UPCGReverseSplineSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0568.md#sym-567640)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-577443"></a>

## UPCGReverseSplineSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineDirection.h, строка 53 · prototype

```
FName UPCGReverseSplineSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567641)

<a id="sym-577444"></a>

## UPCGReverseSplineSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineDirection.h, строка 54 · prototype

```
FText UPCGReverseSplineSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567642)

<a id="sym-577445"></a>

## UPCGReverseSplineSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineDirection.h, строка 55 · function

```
EPCGSettingsType UPCGReverseSplineSettings::GetType() const
```

AST · строки 55–55

```
55 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-577446"></a>

## UPCGReverseSplineSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineDirection.h, строка 56 · prototype

```
EPCGChangeType UPCGReverseSplineSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567643)

<a id="sym-577447"></a>

## UPCGReverseSplineSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineDirection.h, строка 59 · prototype

```
FString UPCGReverseSplineSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567645)

<a id="sym-577448"></a>

## UPCGReverseSplineSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineDirection.h, строка 62 · prototype

```
TArray<FPCGPinProperties> UPCGReverseSplineSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567646)

<a id="sym-577449"></a>

## UPCGReverseSplineSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineDirection.h, строка 63 · prototype

```
TArray<FPCGPinProperties> UPCGReverseSplineSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567647)

<a id="sym-577450"></a>

## UPCGReverseSplineSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineDirection.h, строка 64 · prototype

```
FPCGElementPtr UPCGReverseSplineSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567644)

<a id="sym-577451"></a>

## FPCGSplineDirectionElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineDirection.h, строка 81 · prototype

```
bool FPCGSplineDirectionElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567648)

<a id="sym-577452"></a>

## FPCGSplineDirectionElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineDirection.h, строка 82 · function

```
EPCGElementExecutionLoopMode FPCGSplineDirectionElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 82–82

```
82 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-577453"></a>

## UPCGSplineIntersectionSettings::UPCGSplineIntersectionSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineIntersection.h, строка 48 · prototype

```
UPCGSplineIntersectionSettings::UPCGSplineIntersectionSettings()
```

[Разбор связанной реализации](symbols-0568.md#sym-567661)

<a id="sym-577454"></a>

## UPCGSplineIntersectionSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineIntersection.h, строка 52 · prototype

```
FName UPCGSplineIntersectionSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567662)

<a id="sym-577455"></a>

## UPCGSplineIntersectionSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineIntersection.h, строка 53 · prototype

```
FText UPCGSplineIntersectionSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567663)

<a id="sym-577456"></a>

## UPCGSplineIntersectionSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineIntersection.h, строка 54 · function

```
EPCGSettingsType UPCGSplineIntersectionSettings::GetType() const
```

AST · строки 54–54

```
54 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-577457"></a>

## UPCGSplineIntersectionSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineIntersection.h, строка 55 · prototype

```
EPCGChangeType UPCGSplineIntersectionSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567664)

<a id="sym-577458"></a>

## UPCGSplineIntersectionSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineIntersection.h, строка 59 · prototype

```
TArray<FPCGPinProperties> UPCGSplineIntersectionSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567665)

<a id="sym-577459"></a>

## UPCGSplineIntersectionSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineIntersection.h, строка 60 · prototype

```
TArray<FPCGPinProperties> UPCGSplineIntersectionSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567666)

<a id="sym-577460"></a>

## UPCGSplineIntersectionSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineIntersection.h, строка 61 · prototype

```
FPCGElementPtr UPCGSplineIntersectionSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567667)

<a id="sym-577461"></a>

## FPCGSplineIntersectionElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineIntersection.h, строка 109 · prototype

```
bool FPCGSplineIntersectionElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567668)

<a id="sym-577462"></a>

## FPCGSplineMeshParams::operator ==

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineMeshParams.h, строка 92 · prototype

```
bool FPCGSplineMeshParams::operator ==(const FPCGSplineMeshParams & Other) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567675)

<a id="sym-577463"></a>

## FPCGSplineMeshParams::ComputeHash

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineMeshParams.h, строка 95 · prototype

```
uint32 FPCGSplineMeshParams::ComputeHash() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567676)

<a id="sym-577464"></a>

## PCGSplineSamplerHelpers::SampleLineData

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineSampler.h, строка 248 · prototype

```
void PCGSplineSamplerHelpers::SampleLineData(FPCGContext * Context,const UPCGPolyLineData * LineData,const UPCGSpatialData * InBoundingShape,const UPCGSpatialData * InProjectionTarget,const FPCGProjectionParams & InProjectionParams,const FPCGSplineSamplerParams & Params,UPCGBasePointData * OutPointData)
```

[Разбор связанной реализации](symbols-0568.md#sym-567698)

Комментарий исходника

```
Samples on spline or within volume around it.
```

<a id="sym-577465"></a>

## PCGSplineSamplerHelpers::SampleInteriorData

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineSampler.h, строка 251 · prototype

```
void PCGSplineSamplerHelpers::SampleInteriorData(FPCGContext * Context,const UPCGPolyLineData * LineData,const UPCGSpatialData * InBoundingShape,const UPCGSpatialData * InProjectionTarget,const FPCGProjectionParams & InProjectionParams,const FPCGSplineSamplerParams & Params,UPCGBasePointData * OutPointData)
```

[Разбор связанной реализации](symbols-0568.md#sym-567699)

Комментарий исходника

```
Samples 2D region bounded by spline.
```

<a id="sym-577466"></a>

## PCGSplineSamplerHelpers::GetPolyLineData

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineSampler.h, строка 253 · prototype

```
const UPCGPolyLineData * PCGSplineSamplerHelpers::GetPolyLineData(const UPCGSpatialData * InSpatialData)
```

[Разбор связанной реализации](symbols-0568.md#sym-567703)

<a id="sym-577467"></a>

## PCGSplineSamplerHelpers::PointInsidePolygon2D

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineSampler.h, строка 258 · prototype

```
bool PCGSplineSamplerHelpers::PointInsidePolygon2D(const UE::Geometry::FPolygon2d & PolygonPoints,const FVector2D & Point)
```

[Разбор связанной реализации](symbols-0568.md#sym-567680)

Комментарий исходника

```
Tests if a point lies inside the given polygon. Polygon MUST be CounterClockwise otherwise the result will be incorrect.
```

<a id="sym-577468"></a>

## PCGSplineSamplerHelpers::ProjectOntoSplineInteriorSurface

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineSampler.h, строка 261 · prototype

```
FVector::FReal PCGSplineSamplerHelpers::ProjectOntoSplineInteriorSurface(const TArray<FVector> & SplinePoints,const FVector & PointToProject)
```

[Разбор связанной реализации](symbols-0568.md#sym-567681)

Комментарий исходника

```
Projects a point in space onto the approximated surface defined by a closed spline. Returns the height of the point after projection.
```

<a id="sym-577469"></a>

## UPCGSplineSamplerSettings::UPCGSplineSamplerSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineSampler.h, строка 270 · prototype

```
UPCGSplineSamplerSettings::UPCGSplineSamplerSettings()
```

[Разбор связанной реализации](symbols-0568.md#sym-567704)

<a id="sym-577470"></a>

## UPCGSplineSamplerSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineSampler.h, строка 274 · function

```
FName UPCGSplineSamplerSettings::GetDefaultNodeName() const
```

AST · строки 274–274

```
274 Возвращает FName(TEXT("SplineSampler"))
```

<a id="sym-577471"></a>

## UPCGSplineSamplerSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineSampler.h, строка 275 · function

```
FText UPCGSplineSamplerSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGSplineSamplerSettings", "NodeTitle", "Spline Sampler". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–275

```
275 Возвращает NSLOCTEXT("PCGSplineSamplerSettings", "NodeTitle", "Spline Sampler")
```

<a id="sym-577472"></a>

## UPCGSplineSamplerSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineSampler.h, строка 276 · prototype

```
FText UPCGSplineSamplerSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567705)

<a id="sym-577473"></a>

## UPCGSplineSamplerSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineSampler.h, строка 277 · function

```
EPCGSettingsType UPCGSplineSamplerSettings::GetType() const
```

AST · строки 277–277

```
277 Возвращает EPCGSettingsType::Sampler
```

<a id="sym-577474"></a>

## UPCGSplineSamplerSettings::ApplyDeprecation

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineSampler.h, строка 278 · prototype

```
void UPCGSplineSamplerSettings::ApplyDeprecation(UPCGNode * InOutNode)
```

[Разбор связанной реализации](symbols-0568.md#sym-567710)

<a id="sym-577475"></a>

## UPCGSplineSamplerSettings::ApplyDeprecationBeforeUpdatePins

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineSampler.h, строка 279 · prototype

```
void UPCGSplineSamplerSettings::ApplyDeprecationBeforeUpdatePins(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InputPins,TArray<TObjectPtr<UPCGPin>> & OutputPins)
```

[Разбор связанной реализации](symbols-0568.md#sym-567711)

<a id="sym-577476"></a>

## UPCGSplineSamplerSettings::UseSeed

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineSampler.h, строка 281 · function

```
bool UPCGSplineSamplerSettings::UseSeed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 281–281

```
281 Возвращает true
```

<a id="sym-577477"></a>

## UPCGSplineSamplerSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineSampler.h, строка 285 · prototype

```
TArray<FPCGPinProperties> UPCGSplineSamplerSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567706)

<a id="sym-577478"></a>

## UPCGSplineSamplerSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineSampler.h, строка 286 · function

```
TArray<FPCGPinProperties> UPCGSplineSamplerSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–286

```
286 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-577479"></a>

## UPCGSplineSamplerSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineSampler.h, строка 287 · prototype

```
FPCGElementPtr UPCGSplineSamplerSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567707)

<a id="sym-577480"></a>

## FPCGSplineSamplerElement::GetDependenciesCrc

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineSampler.h, строка 298 · prototype

```
void FPCGSplineSamplerElement::GetDependenciesCrc(const FPCGGetDependenciesCrcParams & InParams,FPCGCrc & OutCrc) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567708)

<a id="sym-577481"></a>

## FPCGSplineSamplerElement::ShouldComputeFullOutputDataCrc

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineSampler.h, строка 300 · function

```
bool FPCGSplineSamplerElement::ShouldComputeFullOutputDataCrc(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 300–300

```
300 Возвращает true
```

<a id="sym-577482"></a>

## FPCGSplineSamplerElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineSampler.h, строка 303 · prototype

```
bool FPCGSplineSamplerElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567709)

<a id="sym-577483"></a>

## FPCGSplineSamplerElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineSampler.h, строка 304 · function

```
EPCGElementExecutionLoopMode FPCGSplineSamplerElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 304–304

```
304 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-577484"></a>

## FPCGSplineSamplerElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGSplineSampler.h, строка 305 · function

```
bool FPCGSplineSamplerElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 305–305

```
305 Возвращает true
```

<a id="sym-577485"></a>

## UPCGSplitPointsSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGSplitPoints.h, строка 28 · function

```
FName UPCGSplitPointsSettings::GetDefaultNodeName() const
```

AST · строки 28–28

```
28 Возвращает FName(TEXT("SplitPoints"))
```

<a id="sym-577486"></a>

## UPCGSplitPointsSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGSplitPoints.h, строка 29 · function

```
FText UPCGSplitPointsSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGSplitPointsElement", "NodeTitle", "Split Points". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает NSLOCTEXT("PCGSplitPointsElement", "NodeTitle", "Split Points")
```

<a id="sym-577487"></a>

## UPCGSplitPointsSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGSplitPoints.h, строка 30 · function

```
FText UPCGSplitPointsSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGSplitPointsElement", "NodeTooltip", "Splits each input point into two separate points and sets bounds based on the position and axis of the cut.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает NSLOCTEXT("PCGSplitPointsElement", "NodeTooltip", "Splits each input point into two separate points and sets bounds based on the position and axis of the cut.")
```

<a id="sym-577488"></a>

## UPCGSplitPointsSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGSplitPoints.h, строка 31 · function

```
EPCGSettingsType UPCGSplitPointsSettings::GetType() const
```

AST · строки 31–31

```
31 Возвращает EPCGSettingsType::PointOps
```

<a id="sym-577489"></a>

## UPCGSplitPointsSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSplitPoints.h, строка 36 · function

```
TArray<FPCGPinProperties> UPCGSplitPointsSettings::InputPinProperties() const
```

Возвращает результат Super::DefaultPointInputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает Super::DefaultPointInputPinProperties()
```

<a id="sym-577490"></a>

## UPCGSplitPointsSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSplitPoints.h, строка 37 · prototype

```
TArray<FPCGPinProperties> UPCGSplitPointsSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567712)

<a id="sym-577491"></a>

## UPCGSplitPointsSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGSplitPoints.h, строка 38 · prototype

```
FPCGElementPtr UPCGSplitPointsSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567713)

<a id="sym-577492"></a>

## FPCGSplitPointsElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGSplitPoints.h, строка 52 · prototype

```
bool FPCGSplitPointsElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567714)

<a id="sym-577493"></a>

## FPCGSplitPointsElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGSplitPoints.h, строка 53 · function

```
EPCGElementExecutionLoopMode FPCGSplitPointsElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 53–53

```
53 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-577494"></a>

## FPCGSplitPointsElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGSplitPoints.h, строка 54 · function

```
bool FPCGSplitPointsElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-577495"></a>

## PCGSplitSpline::SplitSpline

Plugins/PCG/Source/PCG/Public/Elements/PCGSplitSplines.h, строка 36 · prototype

```
EStatus PCGSplitSpline::SplitSpline(const UPCGSplineData * Spline,UPCGSplineData * SplitSpline,double StartKey,double EndKey)
```

[Разбор связанной реализации](symbols-0568.md#sym-567722)

<a id="sym-577496"></a>

## PCGSplitSpline::SplitSpline

Plugins/PCG/Source/PCG/Public/Elements/PCGSplitSplines.h, строка 37 · prototype

```
EStatus PCGSplitSpline::SplitSpline(const UPCGSplineData * Spline,UPCGSplineData * SplitSpline,TConstArrayView<FSplinePoint> SplinePoints,TConstArrayView<PCGMetadataEntryKey> SplinePointsEntryKeys,double StartKey,double EndKey)
```

[Разбор связанной реализации](symbols-0568.md#sym-567717)

<a id="sym-577497"></a>

## UPCGSplitSplinesSettings::UPCGSplitSplinesSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGSplitSplines.h, строка 47 · prototype

```
UPCGSplitSplinesSettings::UPCGSplitSplinesSettings()
```

[Разбор связанной реализации](symbols-0568.md#sym-567723)

<a id="sym-577498"></a>

## UPCGSplitSplinesSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGSplitSplines.h, строка 51 · prototype

```
FName UPCGSplitSplinesSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567724)

<a id="sym-577499"></a>

## UPCGSplitSplinesSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGSplitSplines.h, строка 52 · prototype

```
FText UPCGSplitSplinesSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567725)

<a id="sym-577500"></a>

## UPCGSplitSplinesSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGSplitSplines.h, строка 53 · prototype

```
EPCGChangeType UPCGSplitSplinesSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567726)

<a id="sym-577501"></a>

## UPCGSplitSplinesSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGSplitSplines.h, строка 54 · function

```
EPCGSettingsType UPCGSplitSplinesSettings::GetType() const
```

AST · строки 54–54

```
54 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-577502"></a>

## UPCGSplitSplinesSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSplitSplines.h, строка 58 · prototype

```
TArray<FPCGPinProperties> UPCGSplitSplinesSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567727)

<a id="sym-577503"></a>

## UPCGSplitSplinesSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSplitSplines.h, строка 59 · prototype

```
TArray<FPCGPinProperties> UPCGSplitSplinesSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567728)

<a id="sym-577504"></a>

## UPCGSplitSplinesSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGSplitSplines.h, строка 60 · prototype

```
FPCGElementPtr UPCGSplitSplinesSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567729)

<a id="sym-577505"></a>

## FPCGSplitSplineElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGSplitSplines.h, строка 96 · prototype

```
bool FPCGSplitSplineElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567730)

<a id="sym-577506"></a>

## FPCGSplitSplineElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGSplitSplines.h, строка 97 · prototype

```
EPCGElementExecutionLoopMode FPCGSplitSplineElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567734)

<a id="sym-577507"></a>

## UPCGStaticMeshSpawnerSettings::UPCGStaticMeshSpawnerSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 32 · prototype

```
UE_API UPCGStaticMeshSpawnerSettings::UPCGStaticMeshSpawnerSettings(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0568.md#sym-567736)

<a id="sym-577508"></a>

## UPCGStaticMeshSpawnerSettings::DisplayExecuteOnGPUSetting

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 36 · function

```
bool UPCGStaticMeshSpawnerSettings::DisplayExecuteOnGPUSetting() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-577509"></a>

## UPCGStaticMeshSpawnerSettings::CreateKernels

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 37 · prototype

```
UE_API void UPCGStaticMeshSpawnerSettings::CreateKernels(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,const UPCGNode * InNode,TArray<UPCGComputeKernel * > & OutKernels,TArray<FPCGKernelEdge> & OutEdges) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567737)

<a id="sym-577510"></a>

## UPCGStaticMeshSpawnerSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 38 · function

```
FName UPCGStaticMeshSpawnerSettings::GetDefaultNodeName() const
```

AST · строки 38–38

```
38 Возвращает FName(TEXT("StaticMeshSpawner"))
```

<a id="sym-577511"></a>

## UPCGStaticMeshSpawnerSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 39 · prototype

```
UE_API FText UPCGStaticMeshSpawnerSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567738)

<a id="sym-577512"></a>

## UPCGStaticMeshSpawnerSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 40 · function

```
EPCGSettingsType UPCGStaticMeshSpawnerSettings::GetType() const
```

AST · строки 40–40

```
40 Возвращает EPCGSettingsType::Spawner
```

<a id="sym-577513"></a>

## UPCGStaticMeshSpawnerSettings::ApplyDeprecation

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 41 · prototype

```
UE_API void UPCGStaticMeshSpawnerSettings::ApplyDeprecation(UPCGNode * InOutNode)
```

[Разбор связанной реализации](symbols-0568.md#sym-567739)

<a id="sym-577514"></a>

## UPCGStaticMeshSpawnerSettings::UseSeed

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 43 · function

```
bool UPCGStaticMeshSpawnerSettings::UseSeed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-577515"></a>

## UPCGStaticMeshSpawnerSettings::GetCullingCellSize

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 45 · prototype

```
int32 UPCGStaticMeshSpawnerSettings::GetCullingCellSize() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567741)

<a id="sym-577516"></a>

## UPCGStaticMeshSpawnerSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 48 · prototype

```
UE_API TArray<FPCGPinProperties> UPCGStaticMeshSpawnerSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567742)

<a id="sym-577517"></a>

## UPCGStaticMeshSpawnerSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 49 · function

```
TArray<FPCGPinProperties> UPCGStaticMeshSpawnerSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-577518"></a>

## UPCGStaticMeshSpawnerSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 50 · prototype

```
UE_API FPCGElementPtr UPCGStaticMeshSpawnerSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567743)

<a id="sym-577519"></a>

## UPCGStaticMeshSpawnerSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 52 · prototype

```
UE_API EPCGChangeType UPCGStaticMeshSpawnerSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567740)

<a id="sym-577520"></a>

## UPCGStaticMeshSpawnerSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 58 · prototype

```
UE_API void UPCGStaticMeshSpawnerSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0568.md#sym-567753)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-577521"></a>

## UPCGStaticMeshSpawnerSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 60 · prototype

```
UE_API void UPCGStaticMeshSpawnerSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0568.md#sym-567754)

<a id="sym-577522"></a>

## UPCGStaticMeshSpawnerSettings::CanEditChange

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 61 · prototype

```
UE_API bool UPCGStaticMeshSpawnerSettings::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567755)

<a id="sym-577523"></a>

## UPCGStaticMeshSpawnerSettings::SetMeshSelectorType

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 66 · prototype

```
UE_API void UPCGStaticMeshSpawnerSettings::SetMeshSelectorType(TSubclassOf<UPCGMeshSelectorBase> InMeshSelectorType)
```

[Разбор связанной реализации](symbols-0568.md#sym-567756)

<a id="sym-577524"></a>

## UPCGStaticMeshSpawnerSettings::SetInstancePackerType

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 69 · prototype

```
UE_API void UPCGStaticMeshSpawnerSettings::SetInstancePackerType(TSubclassOf<UPCGInstanceDataPackerBase> InInstancePackerType)
```

[Разбор связанной реализации](symbols-0568.md#sym-567757)

<a id="sym-577525"></a>

## UPCGStaticMeshSpawnerSettings::RefreshMeshSelector

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 138 · prototype

```
UE_API void UPCGStaticMeshSpawnerSettings::RefreshMeshSelector()
```

[Разбор связанной реализации](symbols-0568.md#sym-567758)

<a id="sym-577526"></a>

## UPCGStaticMeshSpawnerSettings::RefreshInstancePacker

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 139 · prototype

```
UE_API void UPCGStaticMeshSpawnerSettings::RefreshInstancePacker()
```

[Разбор связанной реализации](symbols-0568.md#sym-567759)

<a id="sym-577527"></a>

## FPCGStaticMeshSpawnerElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 145 · prototype

```
UE_API bool FPCGStaticMeshSpawnerElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567749)

<a id="sym-577528"></a>

## FPCGStaticMeshSpawnerElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 146 · function

```
bool FPCGStaticMeshSpawnerElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 146–146

```
146 Возвращает false
```

<a id="sym-577529"></a>

## FPCGStaticMeshSpawnerElement::CreateContext

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 149 · prototype

```
UE_API FPCGContext * FPCGStaticMeshSpawnerElement::CreateContext()
```

[Разбор связанной реализации](symbols-0568.md#sym-567744)

<a id="sym-577530"></a>

## FPCGStaticMeshSpawnerElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 150 · prototype

```
UE_API bool FPCGStaticMeshSpawnerElement::PrepareDataInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567745)

<a id="sym-577531"></a>

## FPCGStaticMeshSpawnerElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 151 · prototype

```
UE_API bool FPCGStaticMeshSpawnerElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567748)

<a id="sym-577532"></a>

## FPCGStaticMeshSpawnerElement::AbortInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 152 · prototype

```
UE_API void FPCGStaticMeshSpawnerElement::AbortInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567752)

<a id="sym-577533"></a>

## FPCGStaticMeshSpawnerElement::SpawnStaticMeshInstances

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 153 · prototype

```
UE_API void FPCGStaticMeshSpawnerElement::SpawnStaticMeshInstances(FPCGStaticMeshSpawnerContext * Context,const FPCGStaticMeshSpawnerContext::FPackedInstanceListData & InstanceListData,const FPCGMeshInstanceList & InstanceList,const FPCGPackedCustomData * InPackedCustomData) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567750)

<a id="sym-577534"></a>

## FPCGStaticMeshSpawnerElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 154 · function

```
bool FPCGStaticMeshSpawnerElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 154–154

```
154 Возвращает true
```

<a id="sym-577535"></a>

## FPCGStaticMeshSpawnerElement::GetDataOverridePhase

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawner.h, строка 155 · prototype

```
UE_API EPCGDataOverridePhase FPCGStaticMeshSpawnerElement::GetDataOverridePhase() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567751)

<a id="sym-577536"></a>

## FPCGStaticMeshSpawnerContext::FPackedInstanceListData::FPackedInstanceListData

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawnerContext.h, строка 34 · prototype

```
UE_API FPCGStaticMeshSpawnerContext::FPackedInstanceListData::FPackedInstanceListData()
```

[Разбор связанной реализации](symbols-0568.md#sym-567760)

<a id="sym-577537"></a>

## FPCGStaticMeshSpawnerContext::FPackedInstanceListData::~FPackedInstanceListData

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawnerContext.h, строка 35 · prototype

```
UE_API FPCGStaticMeshSpawnerContext::FPackedInstanceListData::~FPackedInstanceListData()
```

[Разбор связанной реализации](symbols-0568.md#sym-567761)

<a id="sym-577538"></a>

## FPCGStaticMeshSpawnerContext::ResetInputIterationData

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawnerContext.h, строка 99 · prototype

```
UE_API void FPCGStaticMeshSpawnerContext::ResetInputIterationData()
```

[Разбор связанной реализации](symbols-0568.md#sym-567762)

<a id="sym-577539"></a>

## UPCGStaticMeshSpawnerKernel::ComputeOutputBindingDataDesc

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawnerKernel.h, строка 24 · prototype

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGStaticMeshSpawnerKernel::ComputeOutputBindingDataDesc(FName InOutputPinLabel,UPCGDataBinding * InBinding) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567763)

<a id="sym-577540"></a>

## UPCGStaticMeshSpawnerKernel::ComputeThreadCount

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawnerKernel.h, строка 25 · prototype

```
int UPCGStaticMeshSpawnerKernel::ComputeThreadCount(const UPCGDataBinding * Binding) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567764)

<a id="sym-577541"></a>

## UPCGStaticMeshSpawnerKernel::GetSourceFilePath

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawnerKernel.h, строка 27 · function

```
const TCHAR * UPCGStaticMeshSpawnerKernel::GetSourceFilePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/PCG/Private/Elements/PCGStaticMeshSpawner.usf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает TEXT("/Plugin/PCG/Private/Elements/PCGStaticMeshSpawner.usf")
```

<a id="sym-577542"></a>

## UPCGStaticMeshSpawnerKernel::GetCookedSource

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawnerKernel.h, строка 28 · prototype

```
FString UPCGStaticMeshSpawnerKernel::GetCookedSource(FPCGGPUCompilationContext & InOutContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567765)

<a id="sym-577543"></a>

## UPCGStaticMeshSpawnerKernel::GetEntryPoint

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawnerKernel.h, строка 29 · function

```
FString UPCGStaticMeshSpawnerKernel::GetEntryPoint() const
```

Возвращает результат TEXT с аргументами "PCGStaticMeshSpawnerCS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает TEXT("PCGStaticMeshSpawnerCS")
```

<a id="sym-577544"></a>

## UPCGStaticMeshSpawnerKernel::CreateAdditionalInputDataInterfaces

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawnerKernel.h, строка 30 · prototype

```
void UPCGStaticMeshSpawnerKernel::CreateAdditionalInputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & OutDataInterfaces) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567766)

<a id="sym-577545"></a>

## UPCGStaticMeshSpawnerKernel::CreateAdditionalOutputDataInterfaces

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawnerKernel.h, строка 31 · prototype

```
void UPCGStaticMeshSpawnerKernel::CreateAdditionalOutputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & OutDataInterfaces) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567767)

<a id="sym-577546"></a>

## UPCGStaticMeshSpawnerKernel::UploadInputPinDataToGPU

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawnerKernel.h, строка 32 · prototype

```
bool UPCGStaticMeshSpawnerKernel::UploadInputPinDataToGPU(FName InPinLabel) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567768)

<a id="sym-577547"></a>

## UPCGStaticMeshSpawnerKernel::AddStaticCreatedStrings

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawnerKernel.h, строка 34 · prototype

```
void UPCGStaticMeshSpawnerKernel::AddStaticCreatedStrings(TArray<FString> & InOutStringTable) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567769)

<a id="sym-577548"></a>

## UPCGStaticMeshSpawnerKernel::GetKernelAttributeKeys

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawnerKernel.h, строка 35 · prototype

```
void UPCGStaticMeshSpawnerKernel::GetKernelAttributeKeys(TArray<FPCGKernelAttributeKey> & OutKeys) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567770)

<a id="sym-577549"></a>

## UPCGStaticMeshSpawnerKernel::GetInputPins

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawnerKernel.h, строка 37 · prototype

```
void UPCGStaticMeshSpawnerKernel::GetInputPins(TArray<FPCGPinProperties> & OutPins) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567771)

<a id="sym-577550"></a>

## UPCGStaticMeshSpawnerKernel::GetOutputPins

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawnerKernel.h, строка 38 · prototype

```
void UPCGStaticMeshSpawnerKernel::GetOutputPins(TArray<FPCGPinPropertiesGPU> & OutPins) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567772)

<a id="sym-577551"></a>

## UPCGStaticMeshSpawnerKernel::SetUseRawInstanceCountsBuffer

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawnerKernel.h, строка 40 · function

```
void UPCGStaticMeshSpawnerKernel::SetUseRawInstanceCountsBuffer(bool bInUseRawInstanceCountsBuffer)
```

Выполняет присваивание bUseRawInstanceCountsBuffer из bInUseRawInstanceCountsBuffer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–40

```
40 Записывает в bUseRawInstanceCountsBuffer значение bInUseRawInstanceCountsBuffer
```

<a id="sym-577552"></a>

## UPCGStaticMeshSpawnerKernel::GetProduceOutputPoints

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawnerKernel.h, строка 42 · function

```
bool UPCGStaticMeshSpawnerKernel::GetProduceOutputPoints() const
```

AST · строки 42–42

```
42 Возвращает bProduceOutputPoints
```

<a id="sym-577553"></a>

## UPCGStaticMeshSpawnerKernel::SetProduceOutputPoints

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawnerKernel.h, строка 43 · function

```
void UPCGStaticMeshSpawnerKernel::SetProduceOutputPoints(bool bInProduceOutputPoints)
```

Выполняет присваивание bProduceOutputPoints из bInProduceOutputPoints. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–43

```
43 Записывает в bProduceOutputPoints значение bInProduceOutputPoints
```

<a id="sym-577554"></a>

## UPCGStaticMeshSpawnerKernel::GetTargetCullingGridSize

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawnerKernel.h, строка 45 · function

```
int32 UPCGStaticMeshSpawnerKernel::GetTargetCullingGridSize() const
```

AST · строки 45–45

```
45 Возвращает TargetCullingGridSize
```

<a id="sym-577555"></a>

## UPCGStaticMeshSpawnerKernel::SetTargetCullingGridSize

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawnerKernel.h, строка 46 · function

```
void UPCGStaticMeshSpawnerKernel::SetTargetCullingGridSize(int32 InTargetCullingGridSize)
```

Выполняет присваивание TargetCullingGridSize из InTargetCullingGridSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–46

```
46 Записывает в TargetCullingGridSize значение InTargetCullingGridSize
```

<a id="sym-577556"></a>

## UPCGStaticMeshSpawnerKernel::PerformStaticValidation

Plugins/PCG/Source/PCG/Public/Elements/PCGStaticMeshSpawnerKernel.h, строка 50 · prototype

```
bool UPCGStaticMeshSpawnerKernel::PerformStaticValidation()
```

[Разбор связанной реализации](symbols-0568.md#sym-567773)

<a id="sym-577557"></a>

## PCGSurfaceSampler::FSurfaceSamplerParams::InitializeFromSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGSurfaceSampler.h, строка 28 · prototype

```
void PCGSurfaceSampler::FSurfaceSamplerParams::InitializeFromSettings(const UPCGSurfaceSamplerSettings * Settings)
```

[Разбор связанной реализации](symbols-0568.md#sym-567774)

<a id="sym-577558"></a>

## PCGSurfaceSampler::FSurfaceSamplerData::Initialize

Plugins/PCG/Source/PCG/Public/Elements/PCGSurfaceSampler.h, строка 43 · prototype

```
bool PCGSurfaceSampler::FSurfaceSamplerData::Initialize(const UPCGSurfaceSamplerSettings * Settings,const FPCGContext * Context,const FBox & InEffectiveGridBounds,const FTransform & InSurfaceTransform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-0568.md#sym-567775)

<a id="sym-577559"></a>

## PCGSurfaceSampler::FSurfaceSamplerData::Initialize

Plugins/PCG/Source/PCG/Public/Elements/PCGSurfaceSampler.h, строка 44 · prototype

```
bool PCGSurfaceSampler::FSurfaceSamplerData::Initialize(const FPCGContext * Context,const FBox & InEffectiveGridBounds,const FTransform & InSurfaceTransform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-0568.md#sym-567776)

<a id="sym-577560"></a>

## PCGSurfaceSampler::FSurfaceSamplerData::ComputeCellIndices

Plugins/PCG/Source/PCG/Public/Elements/PCGSurfaceSampler.h, строка 46 · prototype

```
FIntVector2 PCGSurfaceSampler::FSurfaceSamplerData::ComputeCellIndices(int32 Index) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567777)

<a id="sym-577561"></a>

## PCGSurfaceSampler::SampleSurface

Plugins/PCG/Source/PCG/Public/Elements/PCGSurfaceSampler.h, строка 93 · prototype

```
UPCGBasePointData * PCGSurfaceSampler::SampleSurface(FPCGContext * Context,const FSurfaceSamplerParams & ExecutionParams,const UPCGSurfaceData * InSurface,const UPCGSpatialData * InBoundingShape,const FBox & EffectiveBounds,TSubclassOf<UPCGBasePointData> PointDataClass={})
```

[Разбор связанной реализации](symbols-0568.md#sym-567778)

Комментарий исходника

```
Sample a surface and returns the resulting point data. Can't be timesliced.
```

<a id="sym-577562"></a>

## PCGSurfaceSampler::SampleSurface

Plugins/PCG/Source/PCG/Public/Elements/PCGSurfaceSampler.h, строка 95 · prototype

```
UPCGPointData * PCGSurfaceSampler::SampleSurface(FPCGContext * Context,const UPCGSurfaceData * InSurface,const UPCGSpatialData * InBoundingShape,const FBox & EffectiveBounds,const FSurfaceSamplerParams & ExecutionParams)
```

[Разбор связанной реализации](symbols-0568.md#sym-567779)

<a id="sym-577563"></a>

## PCGSurfaceSampler::SampleSurface

Plugins/PCG/Source/PCG/Public/Elements/PCGSurfaceSampler.h, строка 98 · prototype

```
bool PCGSurfaceSampler::SampleSurface(FPCGContext * Context,const FSurfaceSamplerData & SamplerData,const UPCGSurfaceData * InSurface,const UPCGSpatialData * InBoundingShape,UPCGBasePointData * SampledData,const bool bTimeSlicingIsEnabled=false)
```

[Разбор связанной реализации](symbols-0568.md#sym-567780)

Комментарий исходника

```
Sample a surface and write the results in the given point data. Can be timesliced, and will return false if the processing is not done, true otherwise.
```

<a id="sym-577564"></a>

## UPCGSurfaceSamplerSettings::UPCGSurfaceSamplerSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGSurfaceSampler.h, строка 107 · prototype

```
UPCGSurfaceSamplerSettings::UPCGSurfaceSamplerSettings()
```

[Разбор связанной реализации](symbols-0568.md#sym-567786)

<a id="sym-577565"></a>

## UPCGSurfaceSamplerSettings::Serialize

Plugins/PCG/Source/PCG/Public/Elements/PCGSurfaceSampler.h, строка 110 · prototype

```
void UPCGSurfaceSamplerSettings::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0568.md#sym-567790)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-577566"></a>

## UPCGSurfaceSamplerSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGSurfaceSampler.h, строка 111 · prototype

```
void UPCGSurfaceSamplerSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0568.md#sym-567791)

<a id="sym-577567"></a>

## UPCGSurfaceSamplerSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGSurfaceSampler.h, строка 116 · function

```
FName UPCGSurfaceSamplerSettings::GetDefaultNodeName() const
```

AST · строки 116–116

```
116 Возвращает FName(TEXT("SurfaceSampler"))
```

<a id="sym-577568"></a>

## UPCGSurfaceSamplerSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGSurfaceSampler.h, строка 117 · function

```
FText UPCGSurfaceSamplerSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGSurfaceSamplerSettings", "NodeTitle", "Surface Sampler". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает NSLOCTEXT("PCGSurfaceSamplerSettings", "NodeTitle", "Surface Sampler")
```

<a id="sym-577569"></a>

## UPCGSurfaceSamplerSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGSurfaceSampler.h, строка 118 · prototype

```
FText UPCGSurfaceSamplerSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567787)

<a id="sym-577570"></a>

## UPCGSurfaceSamplerSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGSurfaceSampler.h, строка 119 · function

```
EPCGSettingsType UPCGSurfaceSamplerSettings::GetType() const
```

AST · строки 119–119

```
119 Возвращает EPCGSettingsType::Sampler
```

<a id="sym-577571"></a>

## UPCGSurfaceSamplerSettings::IsPinUsedByNodeExecution

Plugins/PCG/Source/PCG/Public/Elements/PCGSurfaceSampler.h, строка 120 · prototype

```
bool UPCGSurfaceSamplerSettings::IsPinUsedByNodeExecution(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567792)

<a id="sym-577572"></a>

## UPCGSurfaceSamplerSettings::ApplyDeprecationBeforeUpdatePins

Plugins/PCG/Source/PCG/Public/Elements/PCGSurfaceSampler.h, строка 121 · prototype

```
void UPCGSurfaceSamplerSettings::ApplyDeprecationBeforeUpdatePins(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InputPins,TArray<TObjectPtr<UPCGPin>> & OutputPins)
```

[Разбор связанной реализации](symbols-0568.md#sym-567800)

<a id="sym-577573"></a>

## UPCGSurfaceSamplerSettings::ApplyDeprecation

Plugins/PCG/Source/PCG/Public/Elements/PCGSurfaceSampler.h, строка 122 · prototype

```
void UPCGSurfaceSamplerSettings::ApplyDeprecation(UPCGNode * InOutNode)
```

[Разбор связанной реализации](symbols-0568.md#sym-567801)

<a id="sym-577574"></a>

## UPCGSurfaceSamplerSettings::UseSeed

Plugins/PCG/Source/PCG/Public/Elements/PCGSurfaceSampler.h, строка 124 · function

```
bool UPCGSurfaceSamplerSettings::UseSeed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 124–124

```
124 Возвращает true
```

<a id="sym-577575"></a>

## UPCGSurfaceSamplerSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSurfaceSampler.h, строка 127 · prototype

```
TArray<FPCGPinProperties> UPCGSurfaceSamplerSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567788)

<a id="sym-577576"></a>

## UPCGSurfaceSamplerSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGSurfaceSampler.h, строка 128 · prototype

```
TArray<FPCGPinProperties> UPCGSurfaceSamplerSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567789)

<a id="sym-577577"></a>

## UPCGSurfaceSamplerSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGSurfaceSampler.h, строка 129 · prototype

```
FPCGElementPtr UPCGSurfaceSamplerSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567793)

<a id="sym-577578"></a>

## FPCGSurfaceSamplerElement::GetDependenciesCrc

Plugins/PCG/Source/PCG/Public/Elements/PCGSurfaceSampler.h, строка 179 · prototype

```
void FPCGSurfaceSamplerElement::GetDependenciesCrc(const FPCGGetDependenciesCrcParams &,FPCGCrc & OutCrc) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567799)

<a id="sym-577579"></a>

## FPCGSurfaceSamplerElement::ShouldComputeFullOutputDataCrc

Plugins/PCG/Source/PCG/Public/Elements/PCGSurfaceSampler.h, строка 181 · function

```
bool FPCGSurfaceSamplerElement::ShouldComputeFullOutputDataCrc(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 181–181

```
181 Возвращает true
```

<a id="sym-577580"></a>

## FPCGSurfaceSamplerElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGSurfaceSampler.h, строка 182 · function

```
bool FPCGSurfaceSamplerElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 182–182

```
182 Возвращает true
```

<a id="sym-577581"></a>

## FPCGSurfaceSamplerElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGSurfaceSampler.h, строка 185 · prototype

```
bool FPCGSurfaceSamplerElement::PrepareDataInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567795)

<a id="sym-577582"></a>

## FPCGSurfaceSamplerElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGSurfaceSampler.h, строка 186 · prototype

```
bool FPCGSurfaceSamplerElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567797)

<a id="sym-577583"></a>

## FPCGSurfaceSamplerElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGSurfaceSampler.h, строка 187 · function

```
EPCGElementExecutionLoopMode FPCGSurfaceSamplerElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 187–187

```
187 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-577584"></a>

## UPCGTextureSamplerSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGTextureSampler.h, строка 22 · prototype

```
void UPCGTextureSamplerSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0568.md#sym-567805)

<a id="sym-577585"></a>

## UPCGTextureSamplerSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGTextureSampler.h, строка 23 · prototype

```
void UPCGTextureSamplerSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0568.md#sym-567806)

<a id="sym-577586"></a>

## UPCGTextureSamplerSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGTextureSampler.h, строка 29 · function

```
FName UPCGTextureSamplerSettings::GetDefaultNodeName() const
```

AST · строки 29–29

```
29 Возвращает FName(TEXT("GetTextureData"))
```

<a id="sym-577587"></a>

## UPCGTextureSamplerSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGTextureSampler.h, строка 30 · function

```
FText UPCGTextureSamplerSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGTextureSamplerSettings", "NodeTitle", "Get Texture Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает NSLOCTEXT("PCGTextureSamplerSettings", "NodeTitle", "Get Texture Data")
```

<a id="sym-577588"></a>

## UPCGTextureSamplerSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGTextureSampler.h, строка 31 · prototype

```
FText UPCGTextureSamplerSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567807)

<a id="sym-577589"></a>

## UPCGTextureSamplerSettings::GetNodeThumbnail

Plugins/PCG/Source/PCG/Public/Elements/PCGTextureSampler.h, строка 32 · prototype

```
TOptional<FPCGNodeThumbnailProxy> UPCGTextureSamplerSettings::GetNodeThumbnail() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567808)

<a id="sym-577590"></a>

## UPCGTextureSamplerSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGTextureSampler.h, строка 33 · function

```
EPCGSettingsType UPCGTextureSamplerSettings::GetType() const
```

AST · строки 33–33

```
33 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-577591"></a>

## UPCGTextureSamplerSettings::GetStaticTrackedKeys

Plugins/PCG/Source/PCG/Public/Elements/PCGTextureSampler.h, строка 34 · prototype

```
void UPCGTextureSamplerSettings::GetStaticTrackedKeys(FPCGSelectionKeyToSettingsMap & OutKeysToSettings,TArray<TObjectPtr<const UPCGGraph>> & OutVisitedGraphs) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567803)

<a id="sym-577592"></a>

## UPCGTextureSamplerSettings::CanDynamicallyTrackKeys

Plugins/PCG/Source/PCG/Public/Elements/PCGTextureSampler.h, строка 35 · function

```
bool UPCGTextureSamplerSettings::CanDynamicallyTrackKeys() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-577593"></a>

## UPCGTextureSamplerSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGTextureSampler.h, строка 36 · prototype

```
EPCGChangeType UPCGTextureSamplerSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567804)

<a id="sym-577594"></a>

## UPCGTextureSamplerSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGTextureSampler.h, строка 40 · function

```
TArray<FPCGPinProperties> UPCGTextureSamplerSettings::InputPinProperties() const
```

AST · строки 40–40

```
40 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-577595"></a>

## UPCGTextureSamplerSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGTextureSampler.h, строка 41 · prototype

```
TArray<FPCGPinProperties> UPCGTextureSamplerSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567809)

<a id="sym-577596"></a>

## UPCGTextureSamplerSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGTextureSampler.h, строка 42 · prototype

```
FPCGElementPtr UPCGTextureSamplerSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567810)

<a id="sym-577597"></a>

## UPCGTextureSamplerSettings::UpdateDisplayTextureArrayIndex

Plugins/PCG/Source/PCG/Public/Elements/PCGTextureSampler.h, строка 46 · prototype

```
void UPCGTextureSamplerSettings::UpdateDisplayTextureArrayIndex()
```

[Разбор связанной реализации](symbols-0568.md#sym-567813)

<a id="sym-577598"></a>

## UPCGTextureSamplerSettings::GetDensityFunctionEquivalent

Plugins/PCG/Source/PCG/Public/Elements/PCGTextureSampler.h, строка 51 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS EPCGTextureDensityFunction UPCGTextureSamplerSettings::GetDensityFunctionEquivalent() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567811)

<a id="sym-577599"></a>

## UPCGTextureSamplerSettings::SetDensityFunctionEquivalent

Plugins/PCG/Source/PCG/Public/Elements/PCGTextureSampler.h, строка 54 · prototype

```
void UPCGTextureSamplerSettings::SetDensityFunctionEquivalent(EPCGTextureDensityFunction DensityFunction)
```

[Разбор связанной реализации](symbols-0568.md#sym-567812)

<a id="sym-577600"></a>

## UPCGTextureSamplerSettings::SetTexture

Plugins/PCG/Source/PCG/Public/Elements/PCGTextureSampler.h, строка 58 · prototype

```
void UPCGTextureSamplerSettings::SetTexture(TSoftObjectPtr<UTexture> InTexture)
```

[Разбор связанной реализации](symbols-0568.md#sym-567819)

<a id="sym-577601"></a>

## UPCGTextureSamplerSettings::GetTexture

Plugins/PCG/Source/PCG/Public/Elements/PCGTextureSampler.h, строка 59 · function

```
TSoftObjectPtr<UTexture> UPCGTextureSamplerSettings::GetTexture() const
```

AST · строки 59–59

```
59 Возвращает Texture
```

<a id="sym-577602"></a>

## FPCGTextureSamplerContext::AddExtraStructReferencedObjects

Plugins/PCG/Source/PCG/Public/Elements/PCGTextureSampler.h, строка 164 · prototype

```
void FPCGTextureSamplerContext::AddExtraStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0568.md#sym-567814)

<a id="sym-577603"></a>

## FPCGTextureSamplerElement::GetDependenciesCrc

Plugins/PCG/Source/PCG/Public/Elements/PCGTextureSampler.h, строка 170 · prototype

```
void FPCGTextureSamplerElement::GetDependenciesCrc(const FPCGGetDependenciesCrcParams & InParams,FPCGCrc & OutCrc) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567820)

<a id="sym-577604"></a>

## FPCGTextureSamplerElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGTextureSampler.h, строка 172 · function

```
bool FPCGTextureSamplerElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 172–172

```
172 Возвращает true
```

<a id="sym-577605"></a>

## FPCGTextureSamplerElement::CreateContext

Plugins/PCG/Source/PCG/Public/Elements/PCGTextureSampler.h, строка 175 · prototype

```
FPCGContext * FPCGTextureSamplerElement::CreateContext()
```

[Разбор связанной реализации](symbols-0568.md#sym-567818)

<a id="sym-577606"></a>

## FPCGTextureSamplerElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGTextureSampler.h, строка 176 · prototype

```
bool FPCGTextureSamplerElement::PrepareDataInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567815)

<a id="sym-577607"></a>

## FPCGTextureSamplerElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGTextureSampler.h, строка 177 · prototype

```
bool FPCGTextureSamplerElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567816)

<a id="sym-577608"></a>

## TPCGTimeSlicedContext::TimeSliceIsEnabled

Plugins/PCG/Source/PCG/Public/Elements/PCGTimeSlicedElementBase.h, строка 50 · function

```
bool TPCGTimeSlicedContext::TimeSliceIsEnabled() const
```

AST · строки 50–50

```
50 Возвращает bTimeSliceIsEnabled
```

<a id="sym-577609"></a>

## TPCGTimeSlicedContext::SetTimeSliceIsEnabled

Plugins/PCG/Source/PCG/Public/Elements/PCGTimeSlicedElementBase.h, строка 51 · function

```
void TPCGTimeSlicedContext::SetTimeSliceIsEnabled(const bool bEnableTimeSlice=true)
```

Выполняет присваивание bTimeSliceIsEnabled из bEnableTimeSlice. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в bTimeSliceIsEnabled значение bEnableTimeSlice
```

<a id="sym-577610"></a>

## TPCGTimeSlicedContext::GetExecutionCount

Plugins/PCG/Source/PCG/Public/Elements/PCGTimeSlicedElementBase.h, строка 54 · function

```
uint32 TPCGTimeSlicedContext::GetExecutionCount() const
```

AST · строки 54–54

```
54 Возвращает ExecutionCount
```

<a id="sym-577611"></a>

## TPCGTimeSlicedContext::__anonb6e2c59a0102

Plugins/PCG/Source/PCG/Public/Elements/PCGTimeSlicedElementBase.h, строка 59 · function

```
EPCGTimeSliceInitResult TPCGTimeSlicedContext::__anonb6e2c59a0102(TPCGTimeSlicedContext*, PerExecutionStateT&)
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — []
59 Возвращает EPCGTimeSliceInitResult::Success
```

<a id="sym-577612"></a>

## TPCGTimeSlicedContext::InitializePerExecutionState

Plugins/PCG/Source/PCG/Public/Elements/PCGTimeSlicedElementBase.h, строка 59 · prototype

```
EPCGTimeSliceInitResult TPCGTimeSlicedContext::InitializePerExecutionState(TFunctionRef<InitExecSignature> InitFunc=[](TPCGTimeSlicedContext *,PerExecutionStateT &)->EPCGTimeSliceInitResult{})
```

[Разбор связанной реализации](symbols-0578.md#sym-577628)

Комментарий исходника

```
Initializes per execution state data if required.
```

<a id="sym-577613"></a>

## TPCGTimeSlicedContext::__anonb6e2c59a0202

Plugins/PCG/Source/PCG/Public/Elements/PCGTimeSlicedElementBase.h, строка 64 · function

```
TPCGTimeSlicedContext::__anonb6e2c59a0202(PerIterationStateT&, const uint32)
```

Лямбда AST · строки 64–64

```
64 Захват лямбды — []
64 Возвращает TArray({EPCGTimeSliceInitResult::Success})
```

<a id="sym-577614"></a>

## TPCGTimeSlicedContext::InitializePerIterationStates

Plugins/PCG/Source/PCG/Public/Elements/PCGTimeSlicedElementBase.h, строка 64 · prototype

```
const TArray<EPCGTimeSliceInitResult> & TPCGTimeSlicedContext::InitializePerIterationStates(int32 NumIterations=1,TFunctionRef<InitIterSignature> IterFunc=[](PerIterationStateT &,const uint32){})
```

[Разбор связанной реализации](symbols-0578.md#sym-577629)

Комментарий исходника

```
Initializes per execution state data if required. An array will be created with a state element for every execution iteration in the context. Returns the Init Result for each iteration's initialization.
```

<a id="sym-577615"></a>

## TPCGTimeSlicedContext::GetExecutionStateResult

Plugins/PCG/Source/PCG/Public/Elements/PCGTimeSlicedElementBase.h, строка 67 · function

```
EPCGTimeSliceInitResult TPCGTimeSlicedContext::GetExecutionStateResult() const
```

AST · строки 67–67

```
67 Возвращает ExecutionStateResult
```

<a id="sym-577616"></a>

## TPCGTimeSlicedContext::GetIterationStateResult

Plugins/PCG/Source/PCG/Public/Elements/PCGTimeSlicedElementBase.h, строка 70 · function

```
EPCGTimeSliceInitResult TPCGTimeSlicedContext::GetIterationStateResult(const int32 Index) const
```

AST · строки 70–75

```
72 Вызывает check(Index >= 0 && Index < PerIterationStateResultArray.Num())
74 Возвращает PerIterationStateResultArray[Index]
```

<a id="sym-577617"></a>

## TPCGTimeSlicedContext::GetPerIterationStateInitResultArray

Plugins/PCG/Source/PCG/Public/Elements/PCGTimeSlicedElementBase.h, строка 77 · function

```
const TArray<EPCGTimeSliceInitResult> & TPCGTimeSlicedContext::GetPerIterationStateInitResultArray()
```

Границы Ctags · строки 77–77

```
77 Возвращает PerIterationStateResultArray
```

<a id="sym-577618"></a>

## TPCGTimeSlicedContext::GetPerExecutionState

Plugins/PCG/Source/PCG/Public/Elements/PCGTimeSlicedElementBase.h, строка 79 · function

```
PerExecutionStateT & TPCGTimeSlicedContext::GetPerExecutionState()
```

Границы Ctags · строки 79–79

```
79 Возвращает PerExecutionStateData
```

<a id="sym-577619"></a>

## TPCGTimeSlicedContext::GetPerExecutionState

Plugins/PCG/Source/PCG/Public/Elements/PCGTimeSlicedElementBase.h, строка 80 · function

```
const PerExecutionStateT & TPCGTimeSlicedContext::GetPerExecutionState() const
```

Границы Ctags · строки 80–80

```
80 Возвращает PerExecutionStateData
```

<a id="sym-577620"></a>

## TPCGTimeSlicedContext::GetPerIterationStateArray

Plugins/PCG/Source/PCG/Public/Elements/PCGTimeSlicedElementBase.h, строка 82 · function

```
TArray<PerIterationStateT> & TPCGTimeSlicedContext::GetPerIterationStateArray()
```

Границы Ctags · строки 82–82

```
82 Возвращает PerIterationStateArray
```

<a id="sym-577621"></a>

## TPCGTimeSlicedContext::GetPerIterationStateArray

Plugins/PCG/Source/PCG/Public/Elements/PCGTimeSlicedElementBase.h, строка 83 · function

```
const TArray<PerIterationStateT> & TPCGTimeSlicedContext::GetPerIterationStateArray() const
```

Границы Ctags · строки 83–83

```
83 Возвращает PerIterationStateArray
```

<a id="sym-577622"></a>

## TPCGTimeSlicedContext::DataIsPreparedForExecution

Plugins/PCG/Source/PCG/Public/Elements/PCGTimeSlicedElementBase.h, строка 86 · function

```
bool TPCGTimeSlicedContext::DataIsPreparedForExecution() const
```

AST · строки 86–104

```
88 Если (ExecutionStateResult == EPCGTimeSliceInitResult::Uninitialized || ExecutionStateResult == EPCGTimeSliceInitResult::AbortExecution || !bPerIterationStateIsInitialized)
92   Возвращает false
95 Перебор — for (const EPCGTimeSliceInitResult Result : PerIterationStateResultArray)
97   Если (Result == EPCGTimeSliceInitResult::Uninitialized || Result == EPCGTimeSliceInitResult::AbortExecution)
99     Возвращает false
103 Возвращает true
```

<a id="sym-577623"></a>

## TPCGTimeSlicedContext::TrackObject

Plugins/PCG/Source/PCG/Public/Elements/PCGTimeSlicedElementBase.h, строка 107 · prototype

```
void TPCGTimeSlicedContext::TrackObject(const UObject * Object)
```

[Разбор связанной реализации](symbols-0578.md#sym-577630)

Комментарий исходника

```
Fire and forget function to make sure a UObject will not be GC'ed for the duration of the Context.
```

<a id="sym-577624"></a>

## TPCGTimeSlicedContext::AddExtraStructReferencedObjects

Plugins/PCG/Source/PCG/Public/Elements/PCGTimeSlicedElementBase.h, строка 110 · prototype

```
void TPCGTimeSlicedContext::AddExtraStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0578.md#sym-577627)

<a id="sym-577625"></a>

## TPCGTimeSlicedElementBase::CreateContext

Plugins/PCG/Source/PCG/Public/Elements/PCGTimeSlicedElementBase.h, строка 158 · function

```
FPCGContext * TPCGTimeSlicedElementBase::CreateContext()
```

AST · строки 158–158

```
158 Возвращает new ContextType()
```

<a id="sym-577626"></a>

## TPCGTimeSlicedElementBase::ExecuteSlice

Plugins/PCG/Source/PCG/Public/Elements/PCGTimeSlicedElementBase.h, строка 163 · prototype

```
bool TPCGTimeSlicedElementBase::ExecuteSlice(ContextType * Context,TFunctionRef<ExecSignature> ExecFunc) const
```

[Разбор связанной реализации](symbols-0578.md#sym-577631)

Комментарий исходника

```
Executes the delegate for every iteration. Will return false while still processing and true only when all tasks for all iterations are complete.
```

<a id="sym-577627"></a>

## TPCGTimeSlicedContext::AddExtraStructReferencedObjects

Plugins/PCG/Source/PCG/Public/Elements/PCGTimeSlicedElementBase.h, строка 169 · function

```
void TPCGTimeSlicedContext::AddExtraStructReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами TrackedObjectArray. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает Collector.AddReferencedObjects(TrackedObjectArray)
```

<a id="sym-577628"></a>

## TPCGTimeSlicedContext::InitializePerExecutionState

Plugins/PCG/Source/PCG/Public/Elements/PCGTimeSlicedElementBase.h, строка 175 · function

```
EPCGTimeSliceInitResult TPCGTimeSlicedContext::InitializePerExecutionState(TFunctionRef<InitExecSignature> InitFunc)
```

AST · строки 175–184

```
178 Если (ExecutionStateResult == EPCGTimeSliceInitResult::Uninitialized)
180   Записывает в ExecutionStateResult значение InitFunc(this, PerExecutionStateData)
183 Возвращает ExecutionStateResult
```

<a id="sym-577629"></a>

## TPCGTimeSlicedContext::InitializePerIterationStates

Plugins/PCG/Source/PCG/Public/Elements/PCGTimeSlicedElementBase.h, строка 187 · function

```
const TArray<EPCGTimeSliceInitResult> & TPCGTimeSlicedContext::InitializePerIterationStates(int32 NumIterations,TFunctionRef<InitIterSignature> IterFunc)
```

Границы Ctags · строки 187–222

```
190 Если (bPerIterationStateIsInitialized)
192   Возвращает PerIterationStateResultArray
195 Записывает в bPerIterationStateIsInitialized значение true
198 Вызывает check(PerIterationStateResultArray.IsEmpty() && PerIterationStateArray.IsEmpty())
201 Если (NumIterations < 1)
203   Возвращает PerIterationStateResultArray
206 Вызывает PerIterationStateResultArray.AddUninitialized(NumIterations)
207 Вызывает PerIterationStateArray.Reserve(NumIterations)
209 Цикл — for (int32 I = 0; I < NumIterations; ++I)
211   Записывает в PerIterationStateResultArray[I] значение IterFunc(PerIterationStateArray.Emplace_GetRef(), PerExecutionStateData, I)
213   Если (PerIterationStateResultArray[I] == EPCGTimeSliceInitResult::AbortExecution)
216     Вызывает PerIterationStateArray.RemoveAt(PerIterationStateArray.Num() - 1)
221 Возвращает PerIterationStateResultArray
```

<a id="sym-577630"></a>

## TPCGTimeSlicedContext::TrackObject

Plugins/PCG/Source/PCG/Public/Elements/PCGTimeSlicedElementBase.h, строка 225 · function

```
void TPCGTimeSlicedContext::TrackObject(const UObject * Object)
```

AST · строки 225–229

```
227 Вызывает check(Object && IsValid(Object))
228 Вызывает TrackedObjectArray.AddUnique(Object)
```

<a id="sym-577631"></a>

## TPCGTimeSlicedElementBase::ExecuteSlice

Plugins/PCG/Source/PCG/Public/Elements/PCGTimeSlicedElementBase.h, строка 232 · function

```
bool TPCGTimeSlicedElementBase::ExecuteSlice(ContextType * Context,TFunctionRef<ExecSignature> ExecFunc) const
```

AST · строки 232–255

```
234 Операция — ++Context->ExecutionCount
237 Если (!ensureMsgf(Context->DataIsPreparedForExecution(), TEXT("State data was not properly initialized.")) || Context->PerIterationStateArray.IsEmpty())
239   Возвращает true
242 Тело цикла — do // The elements must execute at least once
244   Если (ExecFunc(Context, Context->PerExecutionStateData, Context->PerIterationStateArray[Context->IterationIndex], Context->IterationIndex))
246     Операция — ++Context->IterationIndex
248   Иначе
250     Возвращает false
242 Условие продолжения — (Context->IterationIndex < Context->PerIterationStateArray.Num() && !Context->ShouldStop())
254 Возвращает Context->IterationIndex == Context->PerIterationStateArray.Num()
```

<a id="sym-577632"></a>

## UPCGTransformPointsSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGTransformPoints.h, строка 23 · function

```
FName UPCGTransformPointsSettings::GetDefaultNodeName() const
```

AST · строки 23–23

```
23 Возвращает FName(TEXT("TransformPoints"))
```

<a id="sym-577633"></a>

## UPCGTransformPointsSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGTransformPoints.h, строка 24 · function

```
FText UPCGTransformPointsSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGTransformPointsSettings", "NodeTitle", "Transform Points". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает NSLOCTEXT("PCGTransformPointsSettings", "NodeTitle", "Transform Points")
```

<a id="sym-577634"></a>

## UPCGTransformPointsSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGTransformPoints.h, строка 25 · function

```
EPCGSettingsType UPCGTransformPointsSettings::GetType() const
```

AST · строки 25–25

```
25 Возвращает EPCGSettingsType::PointOps
```

<a id="sym-577635"></a>

## UPCGTransformPointsSettings::DisplayExecuteOnGPUSetting

Plugins/PCG/Source/PCG/Public/Elements/PCGTransformPoints.h, строка 26 · function

```
bool UPCGTransformPointsSettings::DisplayExecuteOnGPUSetting() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-577636"></a>

## UPCGTransformPointsSettings::CreateKernels

Plugins/PCG/Source/PCG/Public/Elements/PCGTransformPoints.h, строка 27 · prototype

```
void UPCGTransformPointsSettings::CreateKernels(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,const UPCGNode * InNode,TArray<UPCGComputeKernel * > & OutKernels,TArray<FPCGKernelEdge> & OutEdges) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567821)

<a id="sym-577637"></a>

## UPCGTransformPointsSettings::UseSeed

Plugins/PCG/Source/PCG/Public/Elements/PCGTransformPoints.h, строка 29 · function

```
bool UPCGTransformPointsSettings::UseSeed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-577638"></a>

## UPCGTransformPointsSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGTransformPoints.h, строка 32 · function

```
TArray<FPCGPinProperties> UPCGTransformPointsSettings::InputPinProperties() const
```

Возвращает результат Super::DefaultPointInputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает Super::DefaultPointInputPinProperties()
```

<a id="sym-577639"></a>

## UPCGTransformPointsSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGTransformPoints.h, строка 33 · function

```
TArray<FPCGPinProperties> UPCGTransformPointsSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-577640"></a>

## UPCGTransformPointsSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGTransformPoints.h, строка 34 · prototype

```
FPCGElementPtr UPCGTransformPointsSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567822)

<a id="sym-577641"></a>

## UPCGTransformPointsSettings::GetPropertiesToAllocate

Plugins/PCG/Source/PCG/Public/Elements/PCGTransformPoints.h, строка 37 · prototype

```
EPCGPointNativeProperties UPCGTransformPointsSettings::GetPropertiesToAllocate() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567823)

<a id="sym-577642"></a>

## FPCGTransformPointsElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGTransformPoints.h, строка 89 · prototype

```
bool FPCGTransformPointsElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567824)

<a id="sym-577643"></a>

## FPCGTransformPointsElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGTransformPoints.h, строка 90 · function

```
EPCGElementExecutionLoopMode FPCGTransformPointsElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 90–90

```
90 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-577644"></a>

## FPCGTransformPointsElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGTransformPoints.h, строка 91 · function

```
bool FPCGTransformPointsElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–91

```
91 Возвращает true
```

<a id="sym-577645"></a>

## UPCGGetLandscapeSettings::UPCGGetLandscapeSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 19 · prototype

```
UPCGGetLandscapeSettings::UPCGGetLandscapeSettings()
```

[Разбор связанной реализации](symbols-0568.md#sym-567827)

<a id="sym-577646"></a>

## UPCGGetLandscapeSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 22 · prototype

```
void UPCGGetLandscapeSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0568.md#sym-567828)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-577647"></a>

## UPCGGetLandscapeSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 27 · function

```
FName UPCGGetLandscapeSettings::GetDefaultNodeName() const
```

AST · строки 27–27

```
27 Возвращает FName(TEXT("GetLandscapeData"))
```

<a id="sym-577648"></a>

## UPCGGetLandscapeSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 28 · function

```
FText UPCGGetLandscapeSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGetLandscapeElement", "NodeTitle", "Get Landscape Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает NSLOCTEXT("PCGGetLandscapeElement", "NodeTitle", "Get Landscape Data")
```

<a id="sym-577649"></a>

## UPCGGetLandscapeSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 29 · prototype

```
FText UPCGGetLandscapeSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567832)

<a id="sym-577650"></a>

## UPCGGetLandscapeSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 32 · prototype

```
FString UPCGGetLandscapeSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567831)

<a id="sym-577651"></a>

## UPCGGetLandscapeSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 35 · prototype

```
TArray<FPCGPinProperties> UPCGGetLandscapeSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567830)

<a id="sym-577652"></a>

## UPCGGetLandscapeSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 36 · prototype

```
FPCGElementPtr UPCGGetLandscapeSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567833)

<a id="sym-577653"></a>

## UPCGGetLandscapeSettings::GetDataFilter

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 41 · function

```
EPCGDataType UPCGGetLandscapeSettings::GetDataFilter() const
```

AST · строки 41–41

```
41 Возвращает EPCGDataType::Landscape
```

<a id="sym-577654"></a>

## UPCGGetLandscapeSettings::GetDefaultActorSelectorClass

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 42 · prototype

```
TSubclassOf<AActor> UPCGGetLandscapeSettings::GetDefaultActorSelectorClass() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567829)

<a id="sym-577655"></a>

## UPCGGetLandscapeSettings::DisplayModeSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 46 · function

```
bool UPCGGetLandscapeSettings::DisplayModeSettings() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-577656"></a>

## FPCGGetLandscapeDataElement::ProcessActors

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 70 · prototype

```
void FPCGGetLandscapeDataElement::ProcessActors(FPCGContext * Context,const UPCGDataFromActorSettings * Settings,const TArray<AActor * > & FoundActors,TArray<FPCGTaskId> & OutDynamicDependencies) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567834)

<a id="sym-577657"></a>

## FPCGGetLandscapeDataElement::ProcessActors

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 71 · prototype

```
void FPCGGetLandscapeDataElement::ProcessActors(FPCGContext * Context,const UPCGDataFromActorSettings * Settings,const TArray<AActor * > & FoundActors) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567835)

<a id="sym-577658"></a>

## FPCGGetLandscapeDataElement::ProcessActor

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 72 · prototype

```
void FPCGGetLandscapeDataElement::ProcessActor(FPCGContext * Context,const UPCGDataFromActorSettings * Settings,AActor * FoundActor) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567836)

<a id="sym-577659"></a>

## UPCGGetSplineSettings::UPCGGetSplineSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 82 · prototype

```
UE_API UPCGGetSplineSettings::UPCGGetSplineSettings()
```

[Разбор связанной реализации](symbols-0568.md#sym-567837)

<a id="sym-577660"></a>

## UPCGGetSplineSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 86 · function

```
FName UPCGGetSplineSettings::GetDefaultNodeName() const
```

AST · строки 86–86

```
86 Возвращает FName(TEXT("GetSplineData"))
```

<a id="sym-577661"></a>

## UPCGGetSplineSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 87 · function

```
FText UPCGGetSplineSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGetSplineElement", "NodeTitle", "Get Spline Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает NSLOCTEXT("PCGGetSplineElement", "NodeTitle", "Get Spline Data")
```

<a id="sym-577662"></a>

## UPCGGetSplineSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 88 · prototype

```
UE_API FText UPCGGetSplineSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567839)

<a id="sym-577663"></a>

## UPCGGetSplineSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 92 · prototype

```
UE_API TArray<FPCGPinProperties> UPCGGetSplineSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567838)

<a id="sym-577664"></a>

## UPCGGetSplineSettings::GetDataFilter

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 97 · function

```
EPCGDataType UPCGGetSplineSettings::GetDataFilter() const
```

AST · строки 97–97

```
97 Возвращает EPCGDataType::PolyLine
```

<a id="sym-577665"></a>

## UPCGGetSplineSettings::DisplayModeSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 101 · function

```
bool UPCGGetSplineSettings::DisplayModeSettings() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–101

```
101 Возвращает false
```

<a id="sym-577666"></a>

## UPCGGetVolumeSettings::UPCGGetVolumeSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 113 · prototype

```
UPCGGetVolumeSettings::UPCGGetVolumeSettings()
```

[Разбор связанной реализации](symbols-0568.md#sym-567840)

<a id="sym-577667"></a>

## UPCGGetVolumeSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 117 · function

```
FName UPCGGetVolumeSettings::GetDefaultNodeName() const
```

AST · строки 117–117

```
117 Возвращает FName(TEXT("GetVolumeData"))
```

<a id="sym-577668"></a>

## UPCGGetVolumeSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 118 · function

```
FText UPCGGetVolumeSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGetVolumeElement", "NodeTitle", "Get Volume Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает NSLOCTEXT("PCGGetVolumeElement", "NodeTitle", "Get Volume Data")
```

<a id="sym-577669"></a>

## UPCGGetVolumeSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 119 · prototype

```
FText UPCGGetVolumeSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567842)

<a id="sym-577670"></a>

## UPCGGetVolumeSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 123 · prototype

```
TArray<FPCGPinProperties> UPCGGetVolumeSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567841)

<a id="sym-577671"></a>

## UPCGGetVolumeSettings::GetDataFilter

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 128 · function

```
EPCGDataType UPCGGetVolumeSettings::GetDataFilter() const
```

AST · строки 128–128

```
128 Возвращает EPCGDataType::Volume
```

<a id="sym-577672"></a>

## UPCGGetVolumeSettings::DisplayModeSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 132 · function

```
bool UPCGGetVolumeSettings::DisplayModeSettings() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 132–132

```
132 Возвращает false
```

<a id="sym-577673"></a>

## UPCGGetPrimitiveSettings::UPCGGetPrimitiveSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 144 · prototype

```
UPCGGetPrimitiveSettings::UPCGGetPrimitiveSettings()
```

[Разбор связанной реализации](symbols-0568.md#sym-567843)

<a id="sym-577674"></a>

## UPCGGetPrimitiveSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 148 · function

```
FName UPCGGetPrimitiveSettings::GetDefaultNodeName() const
```

AST · строки 148–148

```
148 Возвращает FName(TEXT("GetPrimitiveData"))
```

<a id="sym-577675"></a>

## UPCGGetPrimitiveSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 149 · function

```
FText UPCGGetPrimitiveSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGetPrimitiveElement", "NodeTitle", "Get Primitive Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает NSLOCTEXT("PCGGetPrimitiveElement", "NodeTitle", "Get Primitive Data")
```

<a id="sym-577676"></a>

## UPCGGetPrimitiveSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 150 · prototype

```
FText UPCGGetPrimitiveSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567845)

<a id="sym-577677"></a>

## UPCGGetPrimitiveSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 154 · prototype

```
TArray<FPCGPinProperties> UPCGGetPrimitiveSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567844)

<a id="sym-577678"></a>

## UPCGGetPrimitiveSettings::GetDataFilter

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 159 · function

```
EPCGDataType UPCGGetPrimitiveSettings::GetDataFilter() const
```

AST · строки 159–159

```
159 Возвращает EPCGDataType::Primitive
```

<a id="sym-577679"></a>

## UPCGGetPrimitiveSettings::DisplayModeSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 163 · function

```
bool UPCGGetPrimitiveSettings::DisplayModeSettings() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 163–163

```
163 Возвращает false
```

<a id="sym-577680"></a>

## UPCGGetPCGComponentSettings::UPCGGetPCGComponentSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 180 · prototype

```
UPCGGetPCGComponentSettings::UPCGGetPCGComponentSettings()
```

[Разбор связанной реализации](symbols-0568.md#sym-567846)

<a id="sym-577681"></a>

## UPCGGetPCGComponentSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 184 · function

```
FName UPCGGetPCGComponentSettings::GetDefaultNodeName() const
```

AST · строки 184–184

```
184 Возвращает FName(TEXT("GetPCGComponentData"))
```

<a id="sym-577682"></a>

## UPCGGetPCGComponentSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 185 · function

```
FText UPCGGetPCGComponentSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGetPCGComponentElement", "NodeTitle", "Get PCG Component Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает NSLOCTEXT("PCGGetPCGComponentElement", "NodeTitle", "Get PCG Component Data")
```

<a id="sym-577683"></a>

## UPCGGetPCGComponentSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 186 · prototype

```
FText UPCGGetPCGComponentSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567848)

<a id="sym-577684"></a>

## UPCGGetPCGComponentSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 190 · prototype

```
TArray<FPCGPinProperties> UPCGGetPCGComponentSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567847)

<a id="sym-577685"></a>

## UPCGGetPCGComponentSettings::GetDataFilter

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 195 · function

```
EPCGDataType UPCGGetPCGComponentSettings::GetDataFilter() const
```

AST · строки 195–195

```
195 Возвращает EPCGDataType::Any
```

<a id="sym-577686"></a>

## UPCGGetPCGComponentSettings::DisplayModeSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 199 · function

```
bool UPCGGetPCGComponentSettings::DisplayModeSettings() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 199–199

```
199 Возвращает false
```

<a id="sym-577687"></a>

## UPCGGetVirtualTextureSettings::UPCGGetVirtualTextureSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 211 · prototype

```
UPCGGetVirtualTextureSettings::UPCGGetVirtualTextureSettings()
```

[Разбор связанной реализации](symbols-0568.md#sym-567849)

<a id="sym-577688"></a>

## UPCGGetVirtualTextureSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 215 · function

```
FName UPCGGetVirtualTextureSettings::GetDefaultNodeName() const
```

AST · строки 215–215

```
215 Возвращает FName(TEXT("GetVirtualTextureData"))
```

<a id="sym-577689"></a>

## UPCGGetVirtualTextureSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 216 · function

```
FText UPCGGetVirtualTextureSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGetVirtualTextureElement", "NodeTitle", "Get Virtual Texture Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–216

```
216 Возвращает NSLOCTEXT("PCGGetVirtualTextureElement", "NodeTitle", "Get Virtual Texture Data")
```

<a id="sym-577690"></a>

## UPCGGetVirtualTextureSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 217 · prototype

```
FText UPCGGetVirtualTextureSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567850)

<a id="sym-577691"></a>

## UPCGGetVirtualTextureSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 220 · prototype

```
FString UPCGGetVirtualTextureSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567851)

<a id="sym-577692"></a>

## UPCGGetVirtualTextureSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 223 · prototype

```
TArray<FPCGPinProperties> UPCGGetVirtualTextureSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567852)

<a id="sym-577693"></a>

## UPCGGetVirtualTextureSettings::GetDataFilter

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 228 · function

```
EPCGDataType UPCGGetVirtualTextureSettings::GetDataFilter() const
```

AST · строки 228–228

```
228 Возвращает EPCGDataType::VirtualTexture
```

<a id="sym-577694"></a>

## UPCGGetVirtualTextureSettings::GetDefaultActorSelectorClass

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 229 · prototype

```
TSubclassOf<AActor> UPCGGetVirtualTextureSettings::GetDefaultActorSelectorClass() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567853)

<a id="sym-577695"></a>

## UPCGGetVirtualTextureSettings::DisplayModeSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGTypedGetter.h, строка 233 · function

```
bool UPCGGetVirtualTextureSettings::DisplayModeSettings() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 233–233

```
233 Возвращает false
```

<a id="sym-577696"></a>

## UPCGUnionSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGUnionElement.h, строка 18 · function

```
FName UPCGUnionSettings::GetDefaultNodeName() const
```

AST · строки 18–18

```
18 Возвращает FName(TEXT("Union"))
```

<a id="sym-577697"></a>

## UPCGUnionSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGUnionElement.h, строка 19 · function

```
FText UPCGUnionSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGUnionSettings", "NodeTitle", "Union". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("PCGUnionSettings", "NodeTitle", "Union")
```

<a id="sym-577698"></a>

## UPCGUnionSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGUnionElement.h, строка 20 · function

```
FText UPCGUnionSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGUnionSettings", "NodeTooltip", "Combine spatial data into a union of all inputs. Order of inputs is respected, beginning with the dynamic pin inputs.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает NSLOCTEXT("PCGUnionSettings", "NodeTooltip", "Combine spatial data into a union of all inputs. Order of inputs is respected, beginning with the dynamic pin inputs.")
```

<a id="sym-577699"></a>

## UPCGUnionSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGUnionElement.h, строка 21 · function

```
EPCGSettingsType UPCGUnionSettings::GetType() const
```

AST · строки 21–21

```
21 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-577700"></a>

## UPCGUnionSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGUnionElement.h, строка 25 · prototype

```
TArray<FPCGPinProperties> UPCGUnionSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567854)

<a id="sym-577701"></a>

## UPCGUnionSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGUnionElement.h, строка 26 · prototype

```
FPCGElementPtr UPCGUnionSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567855)

<a id="sym-577702"></a>

## UPCGUnionSettings::GetDynamicInputPinsBaseLabel

Plugins/PCG/Source/PCG/Public/Elements/PCGUnionElement.h, строка 30 · prototype

```
FName UPCGUnionSettings::GetDynamicInputPinsBaseLabel() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567856)

Комментарий исходника

```
~Begin UPCGSettingsWithDynamicInputs interface
```

<a id="sym-577703"></a>

## UPCGUnionSettings::StaticInputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGUnionElement.h, строка 31 · prototype

```
TArray<FPCGPinProperties> UPCGUnionSettings::StaticInputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567857)

<a id="sym-577704"></a>

## UPCGUnionSettings::AddDefaultDynamicInputPin

Plugins/PCG/Source/PCG/Public/Elements/PCGUnionElement.h, строка 35 · prototype

```
void UPCGUnionSettings::AddDefaultDynamicInputPin()
```

[Разбор связанной реализации](symbols-0568.md#sym-567858)

<a id="sym-577705"></a>

## FPCGUnionElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGUnionElement.h, строка 49 · prototype

```
bool FPCGUnionElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567859)

<a id="sym-577706"></a>

## FPCGUnionElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGUnionElement.h, строка 50 · function

```
bool FPCGUnionElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-577707"></a>

## UPCGUserParameterGetSettings::UpdatePropertyName

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 58 · prototype

```
void UPCGUserParameterGetSettings::UpdatePropertyName(FName InNewName)
```

[Разбор связанной реализации](symbols-0568.md#sym-567863)

<a id="sym-577708"></a>

## UPCGUserParameterGetSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 61 · prototype

```
void UPCGUserParameterGetSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0568.md#sym-567864)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-577709"></a>

## UPCGUserParameterGetSettings::RequiresDataFromPreTask

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 65 · function

```
bool UPCGUserParameterGetSettings::RequiresDataFromPreTask() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–65

```
65 Возвращает true
```

<a id="sym-577710"></a>

## UPCGUserParameterGetSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 68 · function

```
TArray<FPCGPinProperties> UPCGUserParameterGetSettings::InputPinProperties() const
```

AST · строки 68–68

```
68 Возвращает {}
```

<a id="sym-577711"></a>

## UPCGUserParameterGetSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 69 · prototype

```
TArray<FPCGPinProperties> UPCGUserParameterGetSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567862)

<a id="sym-577712"></a>

## UPCGUserParameterGetSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 70 · prototype

```
FPCGElementPtr UPCGUserParameterGetSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567865)

<a id="sym-577713"></a>

## UPCGUserParameterGetSettings::HasExecutionDependencyPin

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 71 · function

```
bool UPCGUserParameterGetSettings::HasExecutionDependencyPin() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–71

```
71 Возвращает false
```

<a id="sym-577714"></a>

## UPCGUserParameterGetSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 74 · function

```
FName UPCGUserParameterGetSettings::GetDefaultNodeName() const
```

Возвращает результат FName с аргументами "GetGraphParameter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает FName("GetGraphParameter")
```

<a id="sym-577715"></a>

## UPCGUserParameterGetSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 75 · function

```
FText UPCGUserParameterGetSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGUserParameterGetSettings", "NodeTitle", "Get Graph Parameter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает NSLOCTEXT("PCGUserParameterGetSettings", "NodeTitle", "Get Graph Parameter")
```

<a id="sym-577716"></a>

## UPCGUserParameterGetSettings::ShouldDrawNodeCompact

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 76 · function

```
bool UPCGUserParameterGetSettings::ShouldDrawNodeCompact() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 76–76

```
76 Возвращает true
```

<a id="sym-577717"></a>

## UPCGUserParameterGetSettings::CanUserEditTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 77 · function

```
bool UPCGUserParameterGetSettings::CanUserEditTitle() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 77–77

```
77 Возвращает true
```

<a id="sym-577718"></a>

## UPCGUserParameterGetSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 78 · function

```
EPCGSettingsType UPCGUserParameterGetSettings::GetType() const
```

AST · строки 78–78

```
78 Возвращает EPCGSettingsType::GraphParameters
```

<a id="sym-577719"></a>

## UPCGUserParameterGetSettings::GetConversionInfo

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 79 · prototype

```
TArray<FPCGPreconfiguredInfo> UPCGUserParameterGetSettings::GetConversionInfo() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567866)

<a id="sym-577720"></a>

## UPCGUserParameterGetSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 80 · prototype

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGUserParameterGetSettings::GetPreconfiguredInfo() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567867)

<a id="sym-577721"></a>

## UPCGUserParameterGetSettings::OnlyExposePreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 81 · function

```
bool UPCGUserParameterGetSettings::OnlyExposePreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 81–81

```
81 Возвращает true
```

<a id="sym-577722"></a>

## UPCGUserParameterGetSettings::GroupPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 82 · function

```
bool UPCGUserParameterGetSettings::GroupPreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–82

```
82 Возвращает false
```

<a id="sym-577723"></a>

## UPCGUserParameterGetSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 84 · prototype

```
void UPCGUserParameterGetSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfigureInfo)
```

[Разбор связанной реализации](symbols-0568.md#sym-567868)

<a id="sym-577724"></a>

## UPCGUserParameterGetSettings::ConvertNode

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 86 · prototype

```
bool UPCGUserParameterGetSettings::ConvertNode(const FPCGPreconfiguredInfo & ConversionInfo)
```

[Разбор связанной реализации](symbols-0568.md#sym-567869)

<a id="sym-577725"></a>

## UPCGGenericUserParameterGetSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 135 · prototype

```
void UPCGGenericUserParameterGetSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0568.md#sym-567871)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-577726"></a>

## UPCGGenericUserParameterGetSettings::RequiresDataFromPreTask

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 139 · function

```
bool UPCGGenericUserParameterGetSettings::RequiresDataFromPreTask() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 139–139

```
139 Возвращает true
```

<a id="sym-577727"></a>

## UPCGGenericUserParameterGetSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 140 · prototype

```
FString UPCGGenericUserParameterGetSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567872)

<a id="sym-577728"></a>

## UPCGGenericUserParameterGetSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 143 · prototype

```
EPCGChangeType UPCGGenericUserParameterGetSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567873)

<a id="sym-577729"></a>

## UPCGGenericUserParameterGetSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 147 · function

```
TArray<FPCGPinProperties> UPCGGenericUserParameterGetSettings::InputPinProperties() const
```

AST · строки 147–147

```
147 Возвращает {}
```

<a id="sym-577730"></a>

## UPCGGenericUserParameterGetSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 148 · prototype

```
TArray<FPCGPinProperties> UPCGGenericUserParameterGetSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567870)

<a id="sym-577731"></a>

## UPCGGenericUserParameterGetSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 149 · prototype

```
FPCGElementPtr UPCGGenericUserParameterGetSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567874)

<a id="sym-577732"></a>

## UPCGGenericUserParameterGetSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 152 · function

```
FName UPCGGenericUserParameterGetSettings::GetDefaultNodeName() const
```

Возвращает результат FName с аргументами "GetGenericGraphParameter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает FName("GetGenericGraphParameter")
```

<a id="sym-577733"></a>

## UPCGGenericUserParameterGetSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 153 · function

```
FText UPCGGenericUserParameterGetSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "UPCGGenericUserParameterGetSettings", "NodeTitle", "Get Graph Parameter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает NSLOCTEXT("UPCGGenericUserParameterGetSettings", "NodeTitle", "Get Graph Parameter")
```

<a id="sym-577734"></a>

## UPCGGenericUserParameterGetSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 154 · function

```
EPCGSettingsType UPCGGenericUserParameterGetSettings::GetType() const
```

AST · строки 154–154

```
154 Возвращает EPCGSettingsType::GraphParameters
```

<a id="sym-577735"></a>

## UPCGGenericUserParameterGetSettings::GetConversionInfo

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 155 · prototype

```
TArray<FPCGPreconfiguredInfo> UPCGGenericUserParameterGetSettings::GetConversionInfo() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567875)

<a id="sym-577736"></a>

## UPCGGenericUserParameterGetSettings::ConvertNode

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 158 · prototype

```
bool UPCGGenericUserParameterGetSettings::ConvertNode(const FPCGPreconfiguredInfo & ConversionInfo)
```

[Разбор связанной реализации](symbols-0568.md#sym-567876)

<a id="sym-577737"></a>

## FPCGUserParameterGetElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 165 · prototype

```
bool FPCGUserParameterGetElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567877)

<a id="sym-577738"></a>

## FPCGUserParameterGetElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 166 · function

```
bool FPCGUserParameterGetElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 166–166

```
166 Возвращает false
```

<a id="sym-577739"></a>

## FPCGUserParameterGetElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGUserParameterGet.h, строка 169 · prototype

```
bool FPCGUserParameterGetElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567879)

<a id="sym-577740"></a>

## UPCGVisualizeAttributeSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGVisualizeAttribute.h, строка 23 · function

```
FName UPCGVisualizeAttributeSettings::GetDefaultNodeName() const
```

AST · строки 23–23

```
23 Возвращает FName(TEXT("VisualizeAttribute"))
```

<a id="sym-577741"></a>

## UPCGVisualizeAttributeSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGVisualizeAttribute.h, строка 24 · function

```
FText UPCGVisualizeAttributeSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGVisualizeAttributeElement", "NodeTitle", "Visualize Attribute". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает NSLOCTEXT("PCGVisualizeAttributeElement", "NodeTitle", "Visualize Attribute")
```

<a id="sym-577742"></a>

## UPCGVisualizeAttributeSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGVisualizeAttribute.h, строка 25 · function

```
FText UPCGVisualizeAttributeSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGVisualizeAttributeElement", "NodeTooltip", "Visualizes a selected attribute on screen at each point's transform.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает NSLOCTEXT("PCGVisualizeAttributeElement", "NodeTooltip", "Visualizes a selected attribute on screen at each point's transform.")
```

<a id="sym-577743"></a>

## UPCGVisualizeAttributeSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGVisualizeAttribute.h, строка 26 · function

```
EPCGSettingsType UPCGVisualizeAttributeSettings::GetType() const
```

AST · строки 26–26

```
26 Возвращает EPCGSettingsType::Debug
```

<a id="sym-577744"></a>

## UPCGVisualizeAttributeSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGVisualizeAttribute.h, строка 30 · prototype

```
FPCGElementPtr UPCGVisualizeAttributeSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567880)

<a id="sym-577745"></a>

## UPCGVisualizeAttributeSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGVisualizeAttribute.h, строка 31 · function

```
TArray<FPCGPinProperties> UPCGVisualizeAttributeSettings::InputPinProperties() const
```

Возвращает результат Super::DefaultPointInputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает Super::DefaultPointInputPinProperties()
```

<a id="sym-577746"></a>

## UPCGVisualizeAttributeSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGVisualizeAttribute.h, строка 32 · function

```
TArray<FPCGPinProperties> UPCGVisualizeAttributeSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-577747"></a>

## FPCGVisualizeAttribute::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGVisualizeAttribute.h, строка 77 · function

```
bool FPCGVisualizeAttribute::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 77–77

```
77 Возвращает true
```

<a id="sym-577748"></a>

## FPCGVisualizeAttribute::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGVisualizeAttribute.h, строка 78 · function

```
bool FPCGVisualizeAttribute::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 78–78

```
78 Возвращает false
```

<a id="sym-577749"></a>

## FPCGVisualizeAttribute::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGVisualizeAttribute.h, строка 81 · prototype

```
bool FPCGVisualizeAttribute::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567881)

<a id="sym-577750"></a>

## FPCGVisualizeAttribute::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGVisualizeAttribute.h, строка 82 · function

```
bool FPCGVisualizeAttribute::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–82

```
82 Возвращает true
```

<a id="sym-577751"></a>

## PCGVolumeSampler::SampleVolume

Plugins/PCG/Source/PCG/Public/Elements/PCGVolumeSampler.h, строка 54 · prototype

```
UPCGBasePointData * PCGVolumeSampler::SampleVolume(FPCGContext * Context,TSubclassOf<UPCGBasePointData> PointDataClass,const FVolumeSamplerParams & SamplerSettings,const UPCGSpatialData * Volume,const UPCGSpatialData * BoundingShape=nullptr)
```

[Разбор связанной реализации](symbols-0568.md#sym-567884)

Комментарий исходника

```
Sample a volume and returns the resulting point data.
```

<a id="sym-577752"></a>

## PCGVolumeSampler::SampleVolume

Plugins/PCG/Source/PCG/Public/Elements/PCGVolumeSampler.h, строка 57 · prototype

```
UPCGPointData * PCGVolumeSampler::SampleVolume(FPCGContext * Context,const FVolumeSamplerParams & SamplerSettings,const UPCGSpatialData * Volume,const UPCGSpatialData * BoundingShape=nullptr)
```

[Разбор связанной реализации](symbols-0568.md#sym-567882)

<a id="sym-577753"></a>

## PCGVolumeSampler::SampleVolume

Plugins/PCG/Source/PCG/Public/Elements/PCGVolumeSampler.h, строка 59 · prototype

```
UPCGBasePointData * PCGVolumeSampler::SampleVolume(FPCGContext * Context,const UPCGSpatialData * Volume,const FVolumeSamplerParams & SamplerSettings,const UPCGSpatialData * BoundingShape=nullptr)
```

[Разбор связанной реализации](symbols-0568.md#sym-567883)

<a id="sym-577754"></a>

## PCGVolumeSampler::SampleVolume

Plugins/PCG/Source/PCG/Public/Elements/PCGVolumeSampler.h, строка 62 · prototype

```
bool PCGVolumeSampler::SampleVolume(FPCGContext * Context,const FVolumeSamplerParams & SamplerSettings,const UPCGSpatialData * Volume,const UPCGSpatialData * BoundingShape,UPCGBasePointData * OutputData,const bool bTimeSlicingIsEnabled=false)
```

[Разбор связанной реализации](symbols-0568.md#sym-567885)

Комментарий исходника

```
Sample a volume and write the results in the given point data. Can be timesliced and will return false if the processing is not done, true otherwise.
```

<a id="sym-577755"></a>

## UPCGVolumeSamplerSettings::UPCGVolumeSamplerSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGVolumeSampler.h, строка 71 · prototype

```
UPCGVolumeSamplerSettings::UPCGVolumeSamplerSettings()
```

[Разбор связанной реализации](symbols-0568.md#sym-567890)

<a id="sym-577756"></a>

## UPCGVolumeSamplerSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGVolumeSampler.h, строка 93 · function

```
FName UPCGVolumeSamplerSettings::GetDefaultNodeName() const
```

AST · строки 93–93

```
93 Возвращает FName(TEXT("VolumeSampler"))
```

<a id="sym-577757"></a>

## UPCGVolumeSamplerSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGVolumeSampler.h, строка 94 · function

```
FText UPCGVolumeSamplerSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGVolumeSamplerSettings", "NodeTitle", "Volume Sampler". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает NSLOCTEXT("PCGVolumeSamplerSettings", "NodeTitle", "Volume Sampler")
```

<a id="sym-577758"></a>

## UPCGVolumeSamplerSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGVolumeSampler.h, строка 95 · prototype

```
FText UPCGVolumeSamplerSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567891)

<a id="sym-577759"></a>

## UPCGVolumeSamplerSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGVolumeSampler.h, строка 96 · function

```
EPCGSettingsType UPCGVolumeSamplerSettings::GetType() const
```

AST · строки 96–96

```
96 Возвращает EPCGSettingsType::Sampler
```

<a id="sym-577760"></a>

## UPCGVolumeSamplerSettings::ApplyDeprecationBeforeUpdatePins

Plugins/PCG/Source/PCG/Public/Elements/PCGVolumeSampler.h, строка 97 · prototype

```
void UPCGVolumeSamplerSettings::ApplyDeprecationBeforeUpdatePins(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InputPins,TArray<TObjectPtr<UPCGPin>> & OutputPins)
```

[Разбор связанной реализации](symbols-0568.md#sym-567900)

<a id="sym-577761"></a>

## UPCGVolumeSamplerSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGVolumeSampler.h, строка 101 · prototype

```
TArray<FPCGPinProperties> UPCGVolumeSamplerSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567892)

<a id="sym-577762"></a>

## UPCGVolumeSamplerSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGVolumeSampler.h, строка 102 · function

```
TArray<FPCGPinProperties> UPCGVolumeSamplerSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-577763"></a>

## UPCGVolumeSamplerSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGVolumeSampler.h, строка 103 · prototype

```
FPCGElementPtr UPCGVolumeSamplerSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567893)

<a id="sym-577764"></a>

## FPCGVolumeSamplerElement::GetDependenciesCrc

Plugins/PCG/Source/PCG/Public/Elements/PCGVolumeSampler.h, строка 110 · prototype

```
void FPCGVolumeSamplerElement::GetDependenciesCrc(const FPCGGetDependenciesCrcParams & InParams,FPCGCrc & OutCrc) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567899)

<a id="sym-577765"></a>

## FPCGVolumeSamplerElement::ShouldComputeFullOutputDataCrc

Plugins/PCG/Source/PCG/Public/Elements/PCGVolumeSampler.h, строка 112 · function

```
bool FPCGVolumeSamplerElement::ShouldComputeFullOutputDataCrc(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 112–112

```
112 Возвращает true
```

<a id="sym-577766"></a>

## FPCGVolumeSamplerElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGVolumeSampler.h, строка 115 · prototype

```
bool FPCGVolumeSamplerElement::PrepareDataInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567895)

<a id="sym-577767"></a>

## FPCGVolumeSamplerElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGVolumeSampler.h, строка 116 · prototype

```
bool FPCGVolumeSamplerElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567897)

<a id="sym-577768"></a>

## FPCGVolumeSamplerElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGVolumeSampler.h, строка 117 · function

```
bool FPCGVolumeSamplerElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 117–117

```
117 Возвращает true
```

<a id="sym-577769"></a>

## FPCGVolumeSamplerElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGVolumeSampler.h, строка 118 · function

```
EPCGElementExecutionLoopMode FPCGVolumeSamplerElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 118–118

```
118 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-577770"></a>

## UPCGWorldQuerySettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldQuery.h, строка 19 · function

```
FName UPCGWorldQuerySettings::GetDefaultNodeName() const
```

AST · строки 19–19

```
19 Возвращает FName(TEXT("WorldVolumetricQuery"))
```

<a id="sym-577771"></a>

## UPCGWorldQuerySettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldQuery.h, строка 20 · function

```
FText UPCGWorldQuerySettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGWorldQuerySettings", "NodeTitle", "World Volumetric Query". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает NSLOCTEXT("PCGWorldQuerySettings", "NodeTitle", "World Volumetric Query")
```

<a id="sym-577772"></a>

## UPCGWorldQuerySettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldQuery.h, строка 21 · prototype

```
FText UPCGWorldQuerySettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567902)

<a id="sym-577773"></a>

## UPCGWorldQuerySettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldQuery.h, строка 22 · function

```
EPCGSettingsType UPCGWorldQuerySettings::GetType() const
```

AST · строки 22–22

```
22 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-577774"></a>

## UPCGWorldQuerySettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldQuery.h, строка 26 · prototype

```
TArray<FPCGPinProperties> UPCGWorldQuerySettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567903)

<a id="sym-577775"></a>

## UPCGWorldQuerySettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldQuery.h, строка 27 · prototype

```
TArray<FPCGPinProperties> UPCGWorldQuerySettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567904)

<a id="sym-577776"></a>

## UPCGWorldQuerySettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldQuery.h, строка 29 · prototype

```
FPCGElementPtr UPCGWorldQuerySettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567905)

<a id="sym-577777"></a>

## UPCGWorldQuerySettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldQuery.h, строка 32 · prototype

```
EPCGChangeType UPCGWorldQuerySettings::GetChangeTypeForProperty(FPropertyChangedEvent & PropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567906)

<a id="sym-577778"></a>

## FPCGWorldVolumetricQueryElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldQuery.h, строка 44 · function

```
bool FPCGWorldVolumetricQueryElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-577779"></a>

## FPCGWorldVolumetricQueryElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldQuery.h, строка 46 · prototype

```
bool FPCGWorldVolumetricQueryElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567907)

<a id="sym-577780"></a>

## UPCGWorldRayHitSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldQuery.h, строка 57 · function

```
FName UPCGWorldRayHitSettings::GetDefaultNodeName() const
```

AST · строки 57–57

```
57 Возвращает FName(TEXT("WorldRayHitQuery"))
```

<a id="sym-577781"></a>

## UPCGWorldRayHitSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldQuery.h, строка 58 · function

```
FText UPCGWorldRayHitSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGWorldRayHitSettings", "NodeTitle", "World Ray Hit Query". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает NSLOCTEXT("PCGWorldRayHitSettings", "NodeTitle", "World Ray Hit Query")
```

<a id="sym-577782"></a>

## UPCGWorldRayHitSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldQuery.h, строка 59 · prototype

```
FText UPCGWorldRayHitSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567908)

<a id="sym-577783"></a>

## UPCGWorldRayHitSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldQuery.h, строка 60 · function

```
EPCGSettingsType UPCGWorldRayHitSettings::GetType() const
```

AST · строки 60–60

```
60 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-577784"></a>

## UPCGWorldRayHitSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldQuery.h, строка 64 · prototype

```
TArray<FPCGPinProperties> UPCGWorldRayHitSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567909)

<a id="sym-577785"></a>

## UPCGWorldRayHitSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldQuery.h, строка 65 · prototype

```
TArray<FPCGPinProperties> UPCGWorldRayHitSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567910)

<a id="sym-577786"></a>

## UPCGWorldRayHitSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldQuery.h, строка 67 · prototype

```
FPCGElementPtr UPCGWorldRayHitSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567911)

<a id="sym-577787"></a>

## UPCGWorldRayHitSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldQuery.h, строка 70 · prototype

```
EPCGChangeType UPCGWorldRayHitSettings::GetChangeTypeForProperty(FPropertyChangedEvent & PropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567912)

<a id="sym-577788"></a>

## FPCGWorldRayHitQueryElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldQuery.h, строка 86 · function

```
bool FPCGWorldRayHitQueryElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 86–86

```
86 Возвращает false
```

<a id="sym-577789"></a>

## FPCGWorldRayHitQueryElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldQuery.h, строка 87 · prototype

```
bool FPCGWorldRayHitQueryElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567913)

<a id="sym-577790"></a>

## FPCGWorldRayHitQueryElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldQuery.h, строка 89 · prototype

```
bool FPCGWorldRayHitQueryElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567914)

<a id="sym-577791"></a>

## UPCGWorldRaycastElementSettings::UPCGWorldRaycastElementSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 27 · prototype

```
UPCGWorldRaycastElementSettings::UPCGWorldRaycastElementSettings()
```

[Разбор связанной реализации](symbols-0568.md#sym-567918)

<a id="sym-577792"></a>

## UPCGWorldRaycastElementSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 32 · function

```
FName UPCGWorldRaycastElementSettings::GetDefaultNodeName() const
```

AST · строки 32–32

```
32 Возвращает FName(TEXT("WorldRaycast"))
```

<a id="sym-577793"></a>

## UPCGWorldRaycastElementSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 33 · prototype

```
FText UPCGWorldRaycastElementSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567920)

<a id="sym-577794"></a>

## UPCGWorldRaycastElementSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 34 · function

```
FText UPCGWorldRaycastElementSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGWorldRaycastElement", "NodeTooltip", "Casts a line trace or collision shape sweep from provided points along a given direction returning the location of the impact.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает NSLOCTEXT("PCGWorldRaycastElement", "NodeTooltip", "Casts a line trace or collision shape sweep from provided points along a given direction returning the location of the impact.")
```

<a id="sym-577795"></a>

## UPCGWorldRaycastElementSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 35 · function

```
EPCGSettingsType UPCGWorldRaycastElementSettings::GetType() const
```

AST · строки 35–35

```
35 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-577796"></a>

## UPCGWorldRaycastElementSettings::GetNodeTitleAliases

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 36 · prototype

```
TArray<FText> UPCGWorldRaycastElementSettings::GetNodeTitleAliases() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567921)

<a id="sym-577797"></a>

## UPCGWorldRaycastElementSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 37 · prototype

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGWorldRaycastElementSettings::GetPreconfiguredInfo() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567922)

<a id="sym-577798"></a>

## UPCGWorldRaycastElementSettings::OnlyExposePreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 38 · function

```
bool UPCGWorldRaycastElementSettings::OnlyExposePreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-577799"></a>

## UPCGWorldRaycastElementSettings::GroupPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 39 · function

```
bool UPCGWorldRaycastElementSettings::GroupPreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-577800"></a>

## UPCGWorldRaycastElementSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 40 · prototype

```
EPCGChangeType UPCGWorldRaycastElementSettings::GetChangeTypeForProperty(FPropertyChangedEvent & PropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567923)

<a id="sym-577801"></a>

## UPCGWorldRaycastElementSettings::DisplayExecuteOnGPUSetting

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 41 · function

```
bool UPCGWorldRaycastElementSettings::DisplayExecuteOnGPUSetting() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-577802"></a>

## UPCGWorldRaycastElementSettings::CreateKernels

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 42 · prototype

```
void UPCGWorldRaycastElementSettings::CreateKernels(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,const UPCGNode * InNode,TArray<UPCGComputeKernel * > & OutKernels,TArray<FPCGKernelEdge> & OutEdges) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567924)

<a id="sym-577803"></a>

## UPCGWorldRaycastElementSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 45 · prototype

```
FString UPCGWorldRaycastElementSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567926)

<a id="sym-577804"></a>

## UPCGWorldRaycastElementSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 46 · prototype

```
void UPCGWorldRaycastElementSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfigureInfo)
```

[Разбор связанной реализации](symbols-0568.md#sym-567927)

<a id="sym-577805"></a>

## UPCGWorldRaycastElementSettings::IsPinUsedByNodeExecution

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 47 · prototype

```
bool UPCGWorldRaycastElementSettings::IsPinUsedByNodeExecution(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567925)

<a id="sym-577806"></a>

## UPCGWorldRaycastElementSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 50 · prototype

```
TArray<FPCGPinProperties> UPCGWorldRaycastElementSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567928)

<a id="sym-577807"></a>

## UPCGWorldRaycastElementSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 51 · prototype

```
TArray<FPCGPinProperties> UPCGWorldRaycastElementSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567929)

<a id="sym-577808"></a>

## UPCGWorldRaycastElementSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 52 · prototype

```
FPCGElementPtr UPCGWorldRaycastElementSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567930)

<a id="sym-577809"></a>

## UPCGWorldRaycastElementSettings::IsGPUFriendly

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 54 · prototype

```
bool UPCGWorldRaycastElementSettings::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo=nullptr) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567919)

<a id="sym-577810"></a>

## FPCGWorldRaycast::FIterationState::FIterationState

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 137 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPCGWorldRaycast::FIterationState::FIterationState()
```

Явное объявление · строки 137–137

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-577811"></a>

## FPCGWorldRaycast::FIterationState::FIterationState

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 138 · prototype

```
FPCGWorldRaycast::FIterationState::FIterationState(const FIterationState &)
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-577812"></a>

## FPCGWorldRaycast::FIterationState::FIterationState

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 139 · prototype

```
FPCGWorldRaycast::FIterationState::FIterationState(FIterationState &&)
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-577813"></a>

## FPCGWorldRaycast::FIterationState::operator =

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 140 · prototype

```
FIterationState & FPCGWorldRaycast::FIterationState::operator =(const FIterationState &)
```

Явное объявление · строки 140–140

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-577814"></a>

## FPCGWorldRaycast::FIterationState::operator =

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 141 · prototype

```
FIterationState & FPCGWorldRaycast::FIterationState::operator =(FIterationState &&)
```

Явное объявление · строки 141–141

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-577815"></a>

## FPCGWorldRaycastElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 157 · function

```
bool FPCGWorldRaycastElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 157–157

```
157 Возвращает false
```

<a id="sym-577816"></a>

## FPCGWorldRaycastElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 159 · prototype

```
bool FPCGWorldRaycastElement::PrepareDataInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567931)

<a id="sym-577817"></a>

## FPCGWorldRaycastElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 160 · prototype

```
bool FPCGWorldRaycastElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567934)

<a id="sym-577818"></a>

## FPCGWorldRaycastElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 161 · function

```
bool FPCGWorldRaycastElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 161–161

```
161 Возвращает true
```

<a id="sym-577819"></a>

## FPCGWorldRaycastElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGWorldRaycast.h, строка 163 · function

```
bool FPCGWorldRaycastElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 163–163

```
163 Возвращает true
```

<a id="sym-577820"></a>

## FPCGWriteDataIndexElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGWriteDataIndex.h, строка 12 · prototype

```
bool FPCGWriteDataIndexElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567938)

<a id="sym-577821"></a>

## FPCGWriteDataIndexElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGWriteDataIndex.h, строка 13 · function

```
bool FPCGWriteDataIndexElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 13–13

```
13 Возвращает true
```

<a id="sym-577822"></a>

## UPCGWriteDataIndexSettings::UPCGWriteDataIndexSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGWriteDataIndex.h, строка 26 · prototype

```
UPCGWriteDataIndexSettings::UPCGWriteDataIndexSettings()
```

[Разбор связанной реализации](symbols-0568.md#sym-567936)

<a id="sym-577823"></a>

## UPCGWriteDataIndexSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGWriteDataIndex.h, строка 30 · function

```
FName UPCGWriteDataIndexSettings::GetDefaultNodeName() const
```

AST · строки 30–30

```
30 Возвращает FName(TEXT("WriteDataIndex"))
```

<a id="sym-577824"></a>

## UPCGWriteDataIndexSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGWriteDataIndex.h, строка 31 · function

```
FText UPCGWriteDataIndexSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGWriteDataIndexElement", "NodeTitle", "Write Data Index". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает NSLOCTEXT("PCGWriteDataIndexElement", "NodeTitle", "Write Data Index")
```

<a id="sym-577825"></a>

## UPCGWriteDataIndexSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGWriteDataIndex.h, строка 32 · function

```
FText UPCGWriteDataIndexSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGWriteDataIndexElement", "NodeTooltip", "Writes the data's index in the input collection to a tag or an attribute.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает NSLOCTEXT("PCGWriteDataIndexElement", "NodeTooltip", "Writes the data's index in the input collection to a tag or an attribute.")
```

<a id="sym-577826"></a>

## UPCGWriteDataIndexSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGWriteDataIndex.h, строка 33 · function

```
EPCGSettingsType UPCGWriteDataIndexSettings::GetType() const
```

AST · строки 33–33

```
33 Возвращает EPCGSettingsType::Generic
```

<a id="sym-577827"></a>

## UPCGWriteDataIndexSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGWriteDataIndex.h, строка 35 · function

```
bool UPCGWriteDataIndexSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-577828"></a>

## UPCGWriteDataIndexSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGWriteDataIndex.h, строка 38 · prototype

```
TArray<FPCGPinProperties> UPCGWriteDataIndexSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567937)

<a id="sym-577829"></a>

## UPCGWriteDataIndexSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGWriteDataIndex.h, строка 39 · function

```
FPCGElementPtr UPCGWriteDataIndexSettings::CreateElement() const
```

AST · строки 39–39

```
39 Возвращает MakeShared<FPCGWriteDataIndexElement>()
```

<a id="sym-577830"></a>

## FPCGClipPathsElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGClipPaths.h, строка 19 · prototype

```
bool FPCGClipPathsElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567945)

<a id="sym-577831"></a>

## FPCGClipPathsElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGClipPaths.h, строка 20 · function

```
bool FPCGClipPathsElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-577832"></a>

## FPCGClipPathsElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGClipPaths.h, строка 21 · function

```
EPCGElementExecutionLoopMode FPCGClipPathsElement::ExecutionLoopMode(const UPCGSettings * Setings) const
```

AST · строки 21–21

```
21 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-577833"></a>

## UPCGClipPathsSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGClipPaths.h, строка 35 · function

```
FName UPCGClipPathsSettings::GetDefaultNodeName() const
```

AST · строки 35–35

```
35 Возвращает FName(TEXT("ClipPaths"))
```

<a id="sym-577834"></a>

## UPCGClipPathsSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGClipPaths.h, строка 36 · prototype

```
FText UPCGClipPathsSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567939)

<a id="sym-577835"></a>

## UPCGClipPathsSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGClipPaths.h, строка 37 · prototype

```
FText UPCGClipPathsSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567940)

<a id="sym-577836"></a>

## UPCGClipPathsSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGClipPaths.h, строка 38 · function

```
EPCGSettingsType UPCGClipPathsSettings::GetType() const
```

AST · строки 38–38

```
38 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-577837"></a>

## UPCGClipPathsSettings::ApplyDeprecationBeforeUpdatePins

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGClipPaths.h, строка 39 · prototype

```
void UPCGClipPathsSettings::ApplyDeprecationBeforeUpdatePins(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InputPins,TArray<TObjectPtr<UPCGPin>> & OutputPins)
```

[Разбор связанной реализации](symbols-0568.md#sym-567941)

<a id="sym-577838"></a>

## UPCGClipPathsSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGClipPaths.h, строка 41 · prototype

```
FString UPCGClipPathsSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567942)

<a id="sym-577839"></a>

## UPCGClipPathsSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGClipPaths.h, строка 44 · prototype

```
TArray<FPCGPinProperties> UPCGClipPathsSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567943)

<a id="sym-577840"></a>

## UPCGClipPathsSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGClipPaths.h, строка 45 · prototype

```
TArray<FPCGPinProperties> UPCGClipPathsSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567944)

<a id="sym-577841"></a>

## UPCGClipPathsSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGClipPaths.h, строка 46 · function

```
FPCGElementPtr UPCGClipPathsSettings::CreateElement() const
```

AST · строки 46–46

```
46 Возвращает MakeShared<FPCGClipPathsElement>()
```

<a id="sym-577842"></a>

## FPCGCreatePolygonElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGCreatePolygon2D.h, строка 29 · prototype

```
bool FPCGCreatePolygonElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567949)

<a id="sym-577843"></a>

## FPCGCreatePolygonElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGCreatePolygon2D.h, строка 30 · function

```
bool FPCGCreatePolygonElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-577844"></a>

## FPCGCreatePolygonElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGCreatePolygon2D.h, строка 31 · function

```
EPCGElementExecutionLoopMode FPCGCreatePolygonElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 31–31

```
31 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-577845"></a>

## UPCGCreatePolygon2DSettings::UPCGCreatePolygon2DSettings

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGCreatePolygon2D.h, строка 43 · prototype

```
UPCGCreatePolygon2DSettings::UPCGCreatePolygon2DSettings()
```

[Разбор связанной реализации](symbols-0568.md#sym-567947)

<a id="sym-577846"></a>

## UPCGCreatePolygon2DSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGCreatePolygon2D.h, строка 47 · function

```
FName UPCGCreatePolygon2DSettings::GetDefaultNodeName() const
```

AST · строки 47–47

```
47 Возвращает FName(TEXT("CreatePolygon2D"))
```

<a id="sym-577847"></a>

## UPCGCreatePolygon2DSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGCreatePolygon2D.h, строка 48 · function

```
FText UPCGCreatePolygon2DSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGCreatePolygon2DElement", "NodeTitle", "Create Polygon 2D". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает NSLOCTEXT("PCGCreatePolygon2DElement", "NodeTitle", "Create Polygon 2D")
```

<a id="sym-577848"></a>

## UPCGCreatePolygon2DSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGCreatePolygon2D.h, строка 49 · function

```
FText UPCGCreatePolygon2DSettings::GetNodeTooltipText() const
```

AST · строки 49–49

```
49 Возвращает NSLOCTEXT("PCGCreatePolygon2DElement", "NodeTooltip", "Creates a (closed) 2d polygon per input.")
```

<a id="sym-577849"></a>

## UPCGCreatePolygon2DSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGCreatePolygon2D.h, строка 50 · function

```
EPCGSettingsType UPCGCreatePolygon2DSettings::GetType() const
```

AST · строки 50–50

```
50 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-577850"></a>

## UPCGCreatePolygon2DSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGCreatePolygon2D.h, строка 54 · prototype

```
TArray<FPCGPinProperties> UPCGCreatePolygon2DSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567948)

<a id="sym-577851"></a>

## UPCGCreatePolygon2DSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGCreatePolygon2D.h, строка 55 · function

```
TArray<FPCGPinProperties> UPCGCreatePolygon2DSettings::OutputPinProperties() const
```

Возвращает результат PCGPolygon2DUtils::DefaultPolygonOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает PCGPolygon2DUtils::DefaultPolygonOutputPinProperties()
```

<a id="sym-577852"></a>

## UPCGCreatePolygon2DSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGCreatePolygon2D.h, строка 56 · function

```
FPCGElementPtr UPCGCreatePolygon2DSettings::CreateElement() const
```

AST · строки 56–56

```
56 Возвращает MakeShared<FPCGCreatePolygonElement>()
```

<a id="sym-577853"></a>

## FPCGGetSegmentElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGGetSegment.h, строка 12 · prototype

```
bool FPCGGetSegmentElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567953)

<a id="sym-577854"></a>

## FPCGGetSegmentElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGGetSegment.h, строка 13 · function

```
bool FPCGGetSegmentElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 13–13

```
13 Возвращает true
```

<a id="sym-577855"></a>

## FPCGGetSegmentElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGGetSegment.h, строка 14 · function

```
EPCGElementExecutionLoopMode FPCGGetSegmentElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 14–14

```
14 Возвращает EPCGElementExecutionLoopMode::PrimaryPinAndBroadcastablePins
```

<a id="sym-577856"></a>

## UPCGGetSegmentSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGGetSegment.h, строка 26 · function

```
FName UPCGGetSegmentSettings::GetDefaultNodeName() const
```

AST · строки 26–26

```
26 Возвращает FName(TEXT("GetSegment"))
```

<a id="sym-577857"></a>

## UPCGGetSegmentSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGGetSegment.h, строка 27 · function

```
FText UPCGGetSegmentSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGetSegmentElement", "NodeTitle", "Get Segment". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает NSLOCTEXT("PCGGetSegmentElement", "NodeTitle", "Get Segment")
```

<a id="sym-577858"></a>

## UPCGGetSegmentSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGGetSegment.h, строка 28 · function

```
FText UPCGGetSegmentSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGetSegmentElement", "NodeTooltip", "Gets a specific segment from the input.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает NSLOCTEXT("PCGGetSegmentElement", "NodeTooltip", "Gets a specific segment from the input.")
```

<a id="sym-577859"></a>

## UPCGGetSegmentSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGGetSegment.h, строка 29 · function

```
EPCGSettingsType UPCGGetSegmentSettings::GetType() const
```

AST · строки 29–29

```
29 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-577860"></a>

## UPCGGetSegmentSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGGetSegment.h, строка 30 · prototype

```
EPCGChangeType UPCGGetSegmentSettings::GetChangeTypeForProperty(FPropertyChangedEvent & PropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567950)

<a id="sym-577861"></a>

## UPCGGetSegmentSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGGetSegment.h, строка 34 · prototype

```
TArray<FPCGPinProperties> UPCGGetSegmentSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567951)

<a id="sym-577862"></a>

## UPCGGetSegmentSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGGetSegment.h, строка 35 · prototype

```
TArray<FPCGPinProperties> UPCGGetSegmentSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567952)

<a id="sym-577863"></a>

## UPCGGetSegmentSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGGetSegment.h, строка 36 · function

```
FPCGElementPtr UPCGGetSegmentSettings::CreateElement() const
```

AST · строки 36–36

```
36 Возвращает MakeShared<FPCGGetSegmentElement>()
```

<a id="sym-577864"></a>

## FPCGOffsetPolygonElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGOffsetPolygon2D.h, строка 21 · prototype

```
bool FPCGOffsetPolygonElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567959)

<a id="sym-577865"></a>

## FPCGOffsetPolygonElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGOffsetPolygon2D.h, строка 22 · function

```
EPCGElementExecutionLoopMode FPCGOffsetPolygonElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 22–22

```
22 Возвращает EPCGElementExecutionLoopMode::PrimaryPinAndBroadcastablePins
```

<a id="sym-577866"></a>

## UPCGOffsetPolygon2DSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGOffsetPolygon2D.h, строка 36 · function

```
FName UPCGOffsetPolygon2DSettings::GetDefaultNodeName() const
```

AST · строки 36–36

```
36 Возвращает FName(TEXT("OffsetPolygon2D"))
```

<a id="sym-577867"></a>

## UPCGOffsetPolygon2DSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGOffsetPolygon2D.h, строка 37 · function

```
FText UPCGOffsetPolygon2DSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGOffsetPolygon2D", "NodeTitle", "Offset Polygon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает NSLOCTEXT("PCGOffsetPolygon2D", "NodeTitle", "Offset Polygon")
```

<a id="sym-577868"></a>

## UPCGOffsetPolygon2DSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGOffsetPolygon2D.h, строка 38 · function

```
FText UPCGOffsetPolygon2DSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGOffsetPolygon2D", "NodeTooltip", "Offsets polygon to either make it larger or smaller, or open/close holes based on the offset quantity.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает NSLOCTEXT("PCGOffsetPolygon2D", "NodeTooltip", "Offsets polygon to either make it larger or smaller, or open/close holes based on the offset quantity.")
```

<a id="sym-577869"></a>

## UPCGOffsetPolygon2DSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGOffsetPolygon2D.h, строка 39 · function

```
EPCGSettingsType UPCGOffsetPolygon2DSettings::GetType() const
```

AST · строки 39–39

```
39 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-577870"></a>

## UPCGOffsetPolygon2DSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGOffsetPolygon2D.h, строка 41 · prototype

```
EPCGChangeType UPCGOffsetPolygon2DSettings::GetChangeTypeForProperty(FPropertyChangedEvent & PropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567957)

Комментарий исходника

```
@todo_pcg : presets for offset/open/close
```

<a id="sym-577871"></a>

## UPCGOffsetPolygon2DSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGOffsetPolygon2D.h, строка 45 · prototype

```
TArray<FPCGPinProperties> UPCGOffsetPolygon2DSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567958)

<a id="sym-577872"></a>

## UPCGOffsetPolygon2DSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGOffsetPolygon2D.h, строка 46 · function

```
TArray<FPCGPinProperties> UPCGOffsetPolygon2DSettings::OutputPinProperties() const
```

Возвращает результат PCGPolygon2DUtils::DefaultPolygonOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает PCGPolygon2DUtils::DefaultPolygonOutputPinProperties()
```

<a id="sym-577873"></a>

## UPCGOffsetPolygon2DSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGOffsetPolygon2D.h, строка 47 · function

```
FPCGElementPtr UPCGOffsetPolygon2DSettings::CreateElement() const
```

AST · строки 47–47

```
47 Возвращает MakeShared<FPCGOffsetPolygonElement>()
```

<a id="sym-577874"></a>

## FPCGPolygon2DOperationElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGPolygon2DOperation.h, строка 33 · prototype

```
bool FPCGPolygon2DOperationElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567969)

<a id="sym-577875"></a>

## FPCGPolygon2DOperationElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGPolygon2DOperation.h, строка 34 · prototype

```
EPCGElementExecutionLoopMode FPCGPolygon2DOperationElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567968)

<a id="sym-577876"></a>

## FPCGPolygon2DOperationElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGPolygon2DOperation.h, строка 35 · function

```
bool FPCGPolygon2DOperationElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-577877"></a>

## UPCGPolygon2DOperationSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGPolygon2DOperation.h, строка 49 · function

```
FName UPCGPolygon2DOperationSettings::GetDefaultNodeName() const
```

AST · строки 49–49

```
49 Возвращает FName(TEXT("Polygon2DOperation"))
```

<a id="sym-577878"></a>

## UPCGPolygon2DOperationSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGPolygon2DOperation.h, строка 50 · prototype

```
FText UPCGPolygon2DOperationSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567960)

<a id="sym-577879"></a>

## UPCGPolygon2DOperationSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGPolygon2DOperation.h, строка 51 · prototype

```
FText UPCGPolygon2DOperationSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567961)

<a id="sym-577880"></a>

## UPCGPolygon2DOperationSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGPolygon2DOperation.h, строка 52 · function

```
EPCGSettingsType UPCGPolygon2DOperationSettings::GetType() const
```

AST · строки 52–52

```
52 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-577881"></a>

## UPCGPolygon2DOperationSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGPolygon2DOperation.h, строка 53 · prototype

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGPolygon2DOperationSettings::GetPreconfiguredInfo() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567962)

<a id="sym-577882"></a>

## UPCGPolygon2DOperationSettings::OnlyExposePreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGPolygon2DOperation.h, строка 54 · function

```
bool UPCGPolygon2DOperationSettings::OnlyExposePreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-577883"></a>

## UPCGPolygon2DOperationSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGPolygon2DOperation.h, строка 55 · prototype

```
EPCGChangeType UPCGPolygon2DOperationSettings::GetChangeTypeForProperty(FPropertyChangedEvent & PropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567963)

<a id="sym-577884"></a>

## UPCGPolygon2DOperationSettings::ApplyDeprecationBeforeUpdatePins

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGPolygon2DOperation.h, строка 56 · prototype

```
void UPCGPolygon2DOperationSettings::ApplyDeprecationBeforeUpdatePins(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InputPins,TArray<TObjectPtr<UPCGPin>> & OutputPins)
```

[Разбор связанной реализации](symbols-0568.md#sym-567964)

<a id="sym-577885"></a>

## UPCGPolygon2DOperationSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGPolygon2DOperation.h, строка 58 · prototype

```
FString UPCGPolygon2DOperationSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567966)

<a id="sym-577886"></a>

## UPCGPolygon2DOperationSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGPolygon2DOperation.h, строка 59 · prototype

```
void UPCGPolygon2DOperationSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfigureInfo)
```

[Разбор связанной реализации](symbols-0568.md#sym-567965)

<a id="sym-577887"></a>

## UPCGPolygon2DOperationSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGPolygon2DOperation.h, строка 62 · prototype

```
TArray<FPCGPinProperties> UPCGPolygon2DOperationSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567967)

<a id="sym-577888"></a>

## UPCGPolygon2DOperationSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGPolygon2DOperation.h, строка 63 · function

```
TArray<FPCGPinProperties> UPCGPolygon2DOperationSettings::OutputPinProperties() const
```

Возвращает результат PCGPolygon2DUtils::DefaultPolygonOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает PCGPolygon2DUtils::DefaultPolygonOutputPinProperties()
```

<a id="sym-577889"></a>

## UPCGPolygon2DOperationSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGPolygon2DOperation.h, строка 64 · function

```
FPCGElementPtr UPCGPolygon2DOperationSettings::CreateElement() const
```

AST · строки 64–64

```
64 Возвращает MakeShared<FPCGPolygon2DOperationElement>()
```

<a id="sym-577890"></a>

## PCGPolygon2DUtils::GetJoinType

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGPolygon2DUtils.h, строка 37 · prototype

```
UE::Geometry::EPolygonOffsetJoinType PCGPolygon2DUtils::GetJoinType(EPCGPolygonJoinType JoinType)
```

[Разбор связанной реализации](symbols-0568.md#sym-567971)

<a id="sym-577891"></a>

## PCGPolygon2DUtils::GetEndType

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGPolygon2DUtils.h, строка 38 · prototype

```
UE::Geometry::EPolygonOffsetEndType PCGPolygon2DUtils::GetEndType(EPCGPolygonEndType EndType)
```

[Разбор связанной реализации](symbols-0568.md#sym-567972)

<a id="sym-577892"></a>

## PCGPolygon2DUtils::DefaultPolygonInputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGPolygon2DUtils.h, строка 53 · prototype

```
TArray<FPCGPinProperties> PCGPolygon2DUtils::DefaultPolygonInputPinProperties()
```

[Разбор связанной реализации](symbols-0568.md#sym-567973)

<a id="sym-577893"></a>

## PCGPolygon2DUtils::DefaultPolygonOutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGPolygon2DUtils.h, строка 54 · prototype

```
TArray<FPCGPinProperties> PCGPolygon2DUtils::DefaultPolygonOutputPinProperties()
```

[Разбор связанной реализации](symbols-0568.md#sym-567974)

<a id="sym-577894"></a>

## FPCGCreateSurfaceFromPolygon2DElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGSurfaceFromPolygon2D.h, строка 13 · prototype

```
bool FPCGCreateSurfaceFromPolygon2DElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567976)

<a id="sym-577895"></a>

## FPCGCreateSurfaceFromPolygon2DElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGSurfaceFromPolygon2D.h, строка 14 · function

```
EPCGElementExecutionLoopMode FPCGCreateSurfaceFromPolygon2DElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 14–14

```
14 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-577896"></a>

## UPCGCreateSurfaceFromPolygon2DSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGSurfaceFromPolygon2D.h, строка 27 · function

```
FName UPCGCreateSurfaceFromPolygon2DSettings::GetDefaultNodeName() const
```

AST · строки 27–27

```
27 Возвращает FName(TEXT("CreateSurfaceFromPolygon2D"))
```

<a id="sym-577897"></a>

## UPCGCreateSurfaceFromPolygon2DSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGSurfaceFromPolygon2D.h, строка 28 · function

```
FText UPCGCreateSurfaceFromPolygon2DSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGCreateSurfaceFromPolygon2DElement", "NodeTitle", "Create Surface From Polygon2D". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает NSLOCTEXT("PCGCreateSurfaceFromPolygon2DElement", "NodeTitle", "Create Surface From Polygon2D")
```

<a id="sym-577898"></a>

## UPCGCreateSurfaceFromPolygon2DSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGSurfaceFromPolygon2D.h, строка 29 · function

```
FText UPCGCreateSurfaceFromPolygon2DSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGCreateSurfaceFromPolygon2DElement", "NodeTooltip", "Creates a surface data from a Polygon 2D data.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает NSLOCTEXT("PCGCreateSurfaceFromPolygon2DElement", "NodeTooltip", "Creates a surface data from a Polygon 2D data.")
```

<a id="sym-577899"></a>

## UPCGCreateSurfaceFromPolygon2DSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGSurfaceFromPolygon2D.h, строка 30 · function

```
EPCGSettingsType UPCGCreateSurfaceFromPolygon2DSettings::GetType() const
```

AST · строки 30–30

```
30 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-577900"></a>

## UPCGCreateSurfaceFromPolygon2DSettings::ShouldDrawNodeCompact

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGSurfaceFromPolygon2D.h, строка 31 · function

```
bool UPCGCreateSurfaceFromPolygon2DSettings::ShouldDrawNodeCompact() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-577901"></a>

## UPCGCreateSurfaceFromPolygon2DSettings::HasExecutionDependencyPin

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGSurfaceFromPolygon2D.h, строка 33 · function

```
bool UPCGCreateSurfaceFromPolygon2DSettings::HasExecutionDependencyPin() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-577902"></a>

## UPCGCreateSurfaceFromPolygon2DSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGSurfaceFromPolygon2D.h, строка 36 · function

```
TArray<FPCGPinProperties> UPCGCreateSurfaceFromPolygon2DSettings::InputPinProperties() const
```

Возвращает результат PCGPolygon2DUtils::DefaultPolygonInputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает PCGPolygon2DUtils::DefaultPolygonInputPinProperties()
```

<a id="sym-577903"></a>

## UPCGCreateSurfaceFromPolygon2DSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGSurfaceFromPolygon2D.h, строка 37 · prototype

```
TArray<FPCGPinProperties> UPCGCreateSurfaceFromPolygon2DSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567975)

<a id="sym-577904"></a>

## UPCGCreateSurfaceFromPolygon2DSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Polygon/PCGSurfaceFromPolygon2D.h, строка 38 · function

```
FPCGElementPtr UPCGCreateSurfaceFromPolygon2DSettings::CreateElement() const
```

AST · строки 38–38

```
38 Возвращает MakeShared<FPCGCreateSurfaceFromPolygon2DElement>()
```

<a id="sym-577905"></a>

## FPCGOffsetSplineElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/Spline/PCGOffsetSpline.h, строка 13 · function

```
EPCGElementExecutionLoopMode FPCGOffsetSplineElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 13–13

```
13 Возвращает EPCGElementExecutionLoopMode::PrimaryPinAndBroadcastablePins
```

<a id="sym-577906"></a>

## FPCGOffsetSplineElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/Spline/PCGOffsetSpline.h, строка 14 · prototype

```
bool FPCGOffsetSplineElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567979)

<a id="sym-577907"></a>

## UPCGOffsetSplineSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Spline/PCGOffsetSpline.h, строка 27 · function

```
FName UPCGOffsetSplineSettings::GetDefaultNodeName() const
```

AST · строки 27–27

```
27 Возвращает FName(TEXT("OffsetSpline"))
```

<a id="sym-577908"></a>

## UPCGOffsetSplineSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Spline/PCGOffsetSpline.h, строка 28 · function

```
FText UPCGOffsetSplineSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGOffsetSplineElement", "NodeTitle", "Offset Spline". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает NSLOCTEXT("PCGOffsetSplineElement", "NodeTitle", "Offset Spline")
```

<a id="sym-577909"></a>

## UPCGOffsetSplineSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/Spline/PCGOffsetSpline.h, строка 29 · function

```
FText UPCGOffsetSplineSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGOffsetSplineElement", "NodeTooltip", "Offsets spline control points according to a direction and a magnitude.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает NSLOCTEXT("PCGOffsetSplineElement", "NodeTooltip", "Offsets spline control points according to a direction and a magnitude.")
```

<a id="sym-577910"></a>

## UPCGOffsetSplineSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/Spline/PCGOffsetSpline.h, строка 30 · function

```
EPCGSettingsType UPCGOffsetSplineSettings::GetType() const
```

AST · строки 30–30

```
30 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-577911"></a>

## UPCGOffsetSplineSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Spline/PCGOffsetSpline.h, строка 34 · prototype

```
TArray<FPCGPinProperties> UPCGOffsetSplineSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567977)

<a id="sym-577912"></a>

## UPCGOffsetSplineSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Spline/PCGOffsetSpline.h, строка 35 · prototype

```
TArray<FPCGPinProperties> UPCGOffsetSplineSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567978)

<a id="sym-577913"></a>

## UPCGOffsetSplineSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Spline/PCGOffsetSpline.h, строка 37 · function

```
FPCGElementPtr UPCGOffsetSplineSettings::CreateElement() const
```

AST · строки 37–37

```
37 Возвращает MakeShared<FPCGOffsetSplineElement>()
```

<a id="sym-577914"></a>

## PCGGrammar::FTokenizedModule::FTokenizedModule

Plugins/PCG/Source/PCG/Public/Grammar/PCGGrammar.h, строка 15 · prototype

```
PCGGrammar::FTokenizedModule::FTokenizedModule()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-577915"></a>

## PCGGrammar::FTokenizedModule::FTokenizedModule

Plugins/PCG/Source/PCG/Public/Grammar/PCGGrammar.h, строка 16 · function

```
PCGGrammar::FTokenizedModule::FTokenizedModule(const PCGGrammar::FModuleDescriptor * InDescriptor)
```

AST · строки 16–19

```
17 Инициализирует — : Descriptor(InDescriptor)
18 Пустое тело функции.
```

<a id="sym-577916"></a>

## PCGGrammar::FTokenizedModule::IsValid

Plugins/PCG/Source/PCG/Public/Grammar/PCGGrammar.h, строка 21 · function

```
bool PCGGrammar::FTokenizedModule::IsValid() const
```

AST · строки 21–21

```
21 Возвращает bIsValid
```

<a id="sym-577917"></a>

## PCGGrammar::FTokenizedModule::GetMinSize

Plugins/PCG/Source/PCG/Public/Grammar/PCGGrammar.h, строка 22 · function

```
double PCGGrammar::FTokenizedModule::GetMinSize() const
```

AST · строки 22–22

```
22 Возвращает UnitSize * (Descriptor ? Descriptor->GetMinNumberOfRepetitions() : 0)
```

<a id="sym-577918"></a>

## PCGGrammar::FTokenizedModule::GetUnitSize

Plugins/PCG/Source/PCG/Public/Grammar/PCGGrammar.h, строка 23 · function

```
double PCGGrammar::FTokenizedModule::GetUnitSize() const
```

AST · строки 23–23

```
23 Возвращает UnitSize
```

<a id="sym-577919"></a>

## PCGGrammar::FTokenizedModule::GetMinConcreteSize

Plugins/PCG/Source/PCG/Public/Grammar/PCGGrammar.h, строка 24 · function

```
double PCGGrammar::FTokenizedModule::GetMinConcreteSize() const
```

AST · строки 24–24

```
24 Возвращает ConcreteUnitSize * (Descriptor ? Descriptor->GetMinConcreteNumberOfRepetitions() : 0)
```

<a id="sym-577920"></a>

## PCGGrammar::FTokenizedModule::GetConcreteUnitSize

Plugins/PCG/Source/PCG/Public/Grammar/PCGGrammar.h, строка 25 · function

```
double PCGGrammar::FTokenizedModule::GetConcreteUnitSize() const
```

AST · строки 25–25

```
25 Возвращает ConcreteUnitSize
```

<a id="sym-577921"></a>

## PCGGrammar::FTokenizedModule::GetNumRepeat

Plugins/PCG/Source/PCG/Public/Grammar/PCGGrammar.h, строка 26 · function

```
int PCGGrammar::FTokenizedModule::GetNumRepeat() const
```

Выбирает возвращаемое выражение по условию Descriptor. При истинном условии вычисляется Descriptor->Repetitions, при ложном — 0.

AST · строки 26–26

```
26 Возвращает Descriptor ? Descriptor->Repetitions : 0
```

<a id="sym-577922"></a>

## PCGGrammar::FTokenizedModule::GetWeight

Plugins/PCG/Source/PCG/Public/Grammar/PCGGrammar.h, строка 27 · function

```
int8 PCGGrammar::FTokenizedModule::GetWeight() const
```

Выбирает возвращаемое выражение по условию Descriptor. При истинном условии вычисляется Descriptor->Weight, при ложном — 0.

AST · строки 27–27

```
27 Возвращает Descriptor ? Descriptor->Weight : 0
```

<a id="sym-577923"></a>

## PCGGrammar::FTokenizedModule::IsScalable

Plugins/PCG/Source/PCG/Public/Grammar/PCGGrammar.h, строка 28 · function

```
bool PCGGrammar::FTokenizedModule::IsScalable() const
```

AST · строки 28–28

```
28 Возвращает bScalable
```

<a id="sym-577924"></a>

## PCGGrammar::FTokenizedModule::GetType

Plugins/PCG/Source/PCG/Public/Grammar/PCGGrammar.h, строка 29 · function

```
EModuleType PCGGrammar::FTokenizedModule::GetType() const
```

Выбирает возвращаемое выражение по условию Descriptor. При истинном условии вычисляется Descriptor->Type, при ложном — EModuleType::Unknown.

AST · строки 29–29

```
29 Возвращает Descriptor ? Descriptor->Type : EModuleType::Unknown
```

<a id="sym-577925"></a>

## PCGGrammar::FTokenizedGrammar::IsValid

Plugins/PCG/Source/PCG/Public/Grammar/PCGGrammar.h, строка 44 · function

```
bool PCGGrammar::FTokenizedGrammar::IsValid() const
```

AST · строки 44–44

```
44 Возвращает ModuleGrammar.IsValid() && ModuleGrammar.Get()->IsValid()
```

<a id="sym-577926"></a>

## PCGGrammar::FModuleDescriptor::FModuleDescriptor

Plugins/PCG/Source/PCG/Public/Grammar/PCGGrammarParser.h, строка 28 · prototype

```
PCGGrammar::FModuleDescriptor::FModuleDescriptor()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-577927"></a>

## PCGGrammar::FModuleDescriptor::FModuleDescriptor

Plugins/PCG/Source/PCG/Public/Grammar/PCGGrammarParser.h, строка 29 · function

```
PCGGrammar::FModuleDescriptor::FModuleDescriptor(FName InLiteral)
```

AST · строки 29–33

```
31 Записывает в Type значение EModuleType::Literal
32 Записывает в Symbol значение InLiteral
```

<a id="sym-577928"></a>

## PCGGrammar::FModuleDescriptor::FModuleDescriptor

Plugins/PCG/Source/PCG/Public/Grammar/PCGGrammarParser.h, строка 35 · function

```
PCGGrammar::FModuleDescriptor::FModuleDescriptor(EModuleType InType)
```

Выполняет присваивание Type из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в Type значение InType
```

<a id="sym-577929"></a>

## PCGGrammar::FModuleDescriptor::GetMinNumberOfRepetitions

Plugins/PCG/Source/PCG/Public/Grammar/PCGGrammarParser.h, строка 40 · function

```
int32 PCGGrammar::FModuleDescriptor::GetMinNumberOfRepetitions() const
```

AST · строки 40–40

```
40 Возвращает (Repetitions >= 0 ? Repetitions : (Repetitions == AtLeastOneRepetition ? 1 : 0))
```

<a id="sym-577930"></a>

## PCGGrammar::FModuleDescriptor::GetMinConcreteNumberOfRepetitions

Plugins/PCG/Source/PCG/Public/Grammar/PCGGrammarParser.h, строка 41 · function

```
int32 PCGGrammar::FModuleDescriptor::GetMinConcreteNumberOfRepetitions() const
```

AST · строки 41–41

```
41 Возвращает ((Repetitions >= 0) ? Repetitions : 1)
```

<a id="sym-577931"></a>

## FPCGGrammarResult::FLog::FLog

Plugins/PCG/Source/PCG/Public/Grammar/PCGGrammarParser.h, строка 63 · function

```
FPCGGrammarResult::FLog::FLog(FText InMessage,ELogType InVerbosity=ELogType::Log)
```

AST · строки 63–66

```
64 Инициализирует — : Message(std::move(InMessage)) , Verbosity(InVerbosity)
66 Пустое тело функции.
```

<a id="sym-577932"></a>

## FPCGGrammarResult::FLog::operator ==

Plugins/PCG/Source/PCG/Public/Grammar/PCGGrammarParser.h, строка 71 · function

```
bool FPCGGrammarResult::FLog::operator ==(const FLog & Other) const
```

AST · строки 71–71

```
71 Возвращает Message.EqualTo(Other.Message) && Verbosity == Other.Verbosity
```

<a id="sym-577933"></a>

## FPCGGrammarResult::AddLog

Plugins/PCG/Source/PCG/Public/Grammar/PCGGrammarParser.h, строка 74 · prototype

```
UE_API void FPCGGrammarResult::AddLog(FText Message,ELogType Verbosity=ELogType::Log)
```

[Разбор связанной реализации](symbols-0568.md#sym-567980)

<a id="sym-577934"></a>

## FPCGGrammarResult::GetLogs

Plugins/PCG/Source/PCG/Public/Grammar/PCGGrammarParser.h, строка 76 · function

```
const TArray<FLog> & FPCGGrammarResult::GetLogs() const
```

Границы Ctags · строки 76–76

```
76 Возвращает Logs
```

<a id="sym-577935"></a>

## PCGGrammar::Parse

Plugins/PCG/Source/PCG/Public/Grammar/PCGGrammarParser.h, строка 87 · prototype

```
FPCGGrammarResult PCGGrammar::Parse(const FString & Grammar)
```

[Разбор связанной реализации](symbols-0568.md#sym-567984)

<a id="sym-577936"></a>

## ENUM_CLASS_FLAGS

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverride.h, строка 51 · prototype

```
ENUM_CLASS_FLAGS(EPCGDataOverridePhase)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-577937"></a>

## FPCGDeltaKey::FPCGDeltaKey

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverride.h, строка 100 · prototype

```
FPCGDeltaKey::FPCGDeltaKey()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-577938"></a>

## FPCGDeltaKey::FPCGDeltaKey

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverride.h, строка 101 · prototype

```
FPCGDeltaKey::FPCGDeltaKey(const FXxHash64 InHash,FName InDeltaLabel=NAME_None)
```

[Разбор связанной реализации](symbols-0568.md#sym-567985)

<a id="sym-577939"></a>

## FPCGDeltaKey::operator ==

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverride.h, строка 103 · function

```
bool FPCGDeltaKey::operator ==(const FPCGDeltaKey & Other) const
```

Результат определяет оператор == для левого операнда Hash и правого операнда Other.Hash.

AST · строки 103–103

```
103 Возвращает Hash == Other.Hash
```

<a id="sym-577940"></a>

## FPCGDeltaKey::operator !=

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverride.h, строка 104 · function

```
bool FPCGDeltaKey::operator !=(const FPCGDeltaKey & Other) const
```

Результат определяет оператор != для левого операнда Hash и правого операнда Other.Hash.

AST · строки 104–104

```
104 Возвращает Hash != Other.Hash
```

<a id="sym-577941"></a>

## GetTypeHash

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverride.h, строка 105 · function

```
uint32 GetTypeHash(const FPCGDeltaKey & Key)
```

Возвращает результат GetTypeHash с аргументами Key.Hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает GetTypeHash(Key.Hash)
```

<a id="sym-577942"></a>

## FPCGDeltaBase::~FPCGDeltaBase

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverride.h, строка 122 · prototype

```
FPCGDeltaBase::~FPCGDeltaBase()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-577943"></a>

## FPCGDeltaBase::GetDeltaName

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverride.h, строка 123 · prototype

```
FName FPCGDeltaBase::GetDeltaName() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567997)

<a id="sym-577944"></a>

## FPCGDeltaBase::FilterCandidates

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverride.h, строка 124 · prototype

```
PCGIndexing::FPCGIndexCollection FPCGDeltaBase::FilterCandidates(const UPCGData * InData) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567998)

<a id="sym-577945"></a>

## FPCGDeltaBase::Resolve

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverride.h, строка 125 · prototype

```
int32 FPCGDeltaBase::Resolve(const UPCGData * InData,const PCGIndexing::FPCGIndexCollection & FilteredCandidates,const FPCGDeltaSettings & DeltaSettings) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567999)

<a id="sym-577946"></a>

## FPCGDeltaBase::Apply

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverride.h, строка 126 · prototype

```
bool FPCGDeltaBase::Apply(UPCGData * InData,int32 ResolvedIndex) const
```

[Разбор связанной реализации](symbols-0568.md#sym-568000)

<a id="sym-577947"></a>

## FPCGDeltaBase::UsesReplacementData

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverride.h, строка 129 · function

```
bool FPCGDeltaBase::UsesReplacementData() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 129–129

```
129 Возвращает false
```

<a id="sym-577948"></a>

## FPCGDeltaBase::GetReplacementData

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverride.h, строка 132 · function

```
UPCGData * FPCGDeltaBase::GetReplacementData() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 132–132

```
132 Возвращает nullptr
```

<a id="sym-577949"></a>

## FPCGDeltaBase::ComputeKey

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverride.h, строка 140 · prototype

```
FPCGDeltaKey FPCGDeltaBase::ComputeKey(const FPCGDeltaSettings & DeltaSettings,const FTransform & InTransform,const FBox & InWorldBounds)
```

[Разбор связанной реализации](symbols-0569.md#sym-568001)

<a id="sym-577950"></a>

## FPCGDeltaCollection::Find

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverride.h, строка 150 · prototype

```
TInstancedStruct<FPCGDeltaBase> * FPCGDeltaCollection::Find(const FPCGDeltaKey & InKey)
```

[Разбор связанной реализации](symbols-0568.md#sym-567986)

Комментарий исходника

```
Find the mutable Delta with the provided Key.
```

<a id="sym-577951"></a>

## FPCGDeltaCollection::Find

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverride.h, строка 152 · prototype

```
const TInstancedStruct<FPCGDeltaBase> * FPCGDeltaCollection::Find(const FPCGDeltaKey & InKey) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567987)

Комментарий исходника

```
Find the Delta with the provided Key.
```

<a id="sym-577952"></a>

## FPCGDeltaCollection::Contains

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverride.h, строка 154 · prototype

```
bool FPCGDeltaCollection::Contains(const FPCGDeltaKey & InKey) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567988)

Комментарий исходника

```
Returns true if the collection contains the provided Key.
```

<a id="sym-577953"></a>

## FPCGDeltaCollection::Add

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverride.h, строка 159 · prototype

```
void FPCGDeltaCollection::Add(const FPCGDeltaKey & InKey,TInstancedStruct<FPCGDeltaBase> && InDelta)
```

[Разбор связанной реализации](symbols-0568.md#sym-567989)

Комментарий исходника

```
Add a new delta entry to the collection, as a TInstancedStruct<FPCGDeltaBase>.
```

<a id="sym-577954"></a>

## FPCGDeltaCollection::Add_GetRef

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverride.h, строка 161 · prototype

```
TInstancedStruct<FPCGDeltaBase> & FPCGDeltaCollection::Add_GetRef(const FPCGDeltaKey & InKey,TInstancedStruct<FPCGDeltaBase> && InDelta)
```

[Разбор связанной реализации](symbols-0568.md#sym-567990)

Комментарий исходника

```
Add a new delta entry to the collection, as a TInstancedStruct<FPCGDeltaBase>. Returns a mutable reference to the delta.
```

<a id="sym-577955"></a>

## FPCGDeltaCollection::Remove

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverride.h, строка 164 · prototype

```
bool FPCGDeltaCollection::Remove(const FPCGDeltaKey & InKey)
```

[Разбор связанной реализации](symbols-0568.md#sym-567991)

Комментарий исходника

```
Remove a delta entry by key.
```

<a id="sym-577956"></a>

## FPCGDeltaCollection::Empty

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverride.h, строка 167 · prototype

```
void FPCGDeltaCollection::Empty()
```

[Разбор связанной реализации](symbols-0568.md#sym-567992)

Комментарий исходника

```
Empty the collection.
```

<a id="sym-577957"></a>

## FPCGDeltaCollection::Num

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverride.h, строка 171 · prototype

```
int32 FPCGDeltaCollection::Num() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567993)

Комментарий исходника

```
The number of Deltas in the collection.
```

<a id="sym-577958"></a>

## FPCGDeltaCollection::IsEmpty

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverride.h, строка 172 · prototype

```
bool FPCGDeltaCollection::IsEmpty() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567994)

<a id="sym-577959"></a>

## FPCGDeltaCollection::ForEachDelta

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverride.h, строка 178 · prototype

```
bool FPCGDeltaCollection::ForEachDelta(TFunctionRef<bool (const FPCGDeltaKey &,TInstancedStruct<FPCGDeltaBase> &)> Func)
```

[Разбор связанной реализации](symbols-0568.md#sym-567995)

Комментарий исходника

```
Iterates over all deltas, calling the provided function for each.
@param Func Lambda returning true to continue iteration, false to stop early
@return true if all deltas were processed, false if iteration stopped early
```

<a id="sym-577960"></a>

## FPCGDeltaCollection::ForEachDelta

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverride.h, строка 179 · prototype

```
bool FPCGDeltaCollection::ForEachDelta(TFunctionRef<bool (const FPCGDeltaKey &,const TInstancedStruct<FPCGDeltaBase> &)> Func) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567996)

<a id="sym-577961"></a>

## PCG::DataOverride::Helpers::ComputeNodeOverrideKey

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideHelpers.h, строка 26 · prototype

```
FXxHash64 PCG::DataOverride::Helpers::ComputeNodeOverrideKey(const FPCGStack & InExecutionStack,const UPCGNode * InNode)
```

[Разбор связанной реализации](symbols-0569.md#sym-568003)

Комментарий исходника

```
Compute a node-level override key from an execution stack and node. Pushes the node frame and hashes.
```

<a id="sym-577962"></a>

## PCG::DataOverride::Helpers::ComputePinOverrideKey

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideHelpers.h, строка 28 · prototype

```
FXxHash64 PCG::DataOverride::Helpers::ComputePinOverrideKey(const FPCGStack & InExecutionStack,const UPCGNode * InNode,FName PinLabel)
```

[Разбор связанной реализации](symbols-0569.md#sym-568004)

Комментарий исходника

```
Compute a pin-level override key from an execution stack, node, and pin label.
```

<a id="sym-577963"></a>

## PCG::DataOverride::Helpers::ComputePinOverrideKey

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideHelpers.h, строка 30 · prototype

```
FXxHash64 PCG::DataOverride::Helpers::ComputePinOverrideKey(FXxHash64 NodeKey,FName PinLabel)
```

[Разбор связанной реализации](symbols-0569.md#sym-568005)

Комментарий исходника

```
Compute a pin-level override key by appending a pin label to a precomputed node key.
```

<a id="sym-577964"></a>

## PCG::DataOverride::Helpers::GetOverridePins

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideHelpers.h, строка 33 · prototype

```
const TArray<TObjectPtr<UPCGPin>> * PCG::DataOverride::Helpers::GetOverridePins(const UPCGNode * InNode)
```

[Разбор связанной реализации](symbols-0569.md#sym-568006)

Комментарий исходника

```
Returns the pins that carry override data for the given node (input or output, depending on the element's override phase).
```

<a id="sym-577965"></a>

## PCG::DataOverride::Helpers::CollectNodeStorageKeys

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideHelpers.h, строка 37 · prototype

```
TArray<FPCGSourceDataStorageKey> PCG::DataOverride::Helpers::CollectNodeStorageKeys(const UPCGNode * InNode,const IPCGGraphExecutionSource * InExecutionSource)
```

[Разбор связанной реализации](symbols-0569.md#sym-568007)

Комментарий исходника

```
Returns every storage key (pin-level and node-level) that could host overrides for the node across executed stacks.
```

<a id="sym-577966"></a>

## PCG::DataOverride::Helpers::GetSourceDataContainer

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideHelpers.h, строка 41 · prototype

```
const FPCGSourceDataContainer * PCG::DataOverride::Helpers::GetSourceDataContainer(const IPCGGraphExecutionSource * InExecutionSource)
```

[Разбор связанной реализации](symbols-0569.md#sym-568008)

Комментарий исходника

```
Returns the const data container for the execution source, or nullptr if either is missing.
```

<a id="sym-577967"></a>

## PCG::DataOverride::Helpers::GetMutableSourceDataContainer

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideHelpers.h, строка 44 · prototype

```
FPCGSourceDataContainer * PCG::DataOverride::Helpers::GetMutableSourceDataContainer(IPCGGraphExecutionSource * InExecutionSource)
```

[Разбор связанной реализации](symbols-0569.md#sym-568009)

Комментарий исходника

```
Returns the mutable data container for the execution source, or nullptr if either is missing.
```

<a id="sym-577968"></a>

## PCG::DataOverride::Helpers::RefreshExecutionSource

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideHelpers.h, строка 47 · prototype

```
void PCG::DataOverride::Helpers::RefreshExecutionSource(IPCGGraphExecutionSource * InExecutionSource)
```

[Разбор связанной реализации](symbols-0569.md#sym-568010)

Комментарий исходника

```
Refresh a single execution source. Routes runtime-gen sources through the runtime gen scheduler; otherwise re-runs Generate so only that source regenerates.
```

<a id="sym-577969"></a>

## PCG::DataOverride::Keys::ComputePositionHash

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideHelpers.h, строка 52 · prototype

```
FXxHash64 PCG::DataOverride::Keys::ComputePositionHash(const FVector & InLocation,double Tolerance=Constants::SpatialToleranceDefault)
```

[Разбор связанной реализации](symbols-0569.md#sym-568011)

<a id="sym-577970"></a>

## PCG::DataOverride::Keys::ComputeTransformHash

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideHelpers.h, строка 53 · prototype

```
FXxHash64 PCG::DataOverride::Keys::ComputeTransformHash(const FTransform & InTransform,double Tolerance=Constants::SpatialToleranceDefault)
```

[Разбор связанной реализации](symbols-0569.md#sym-568012)

<a id="sym-577971"></a>

## PCG::DataOverride::Keys::ComputeAABBHash

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideHelpers.h, строка 54 · prototype

```
FXxHash64 PCG::DataOverride::Keys::ComputeAABBHash(const FBox & InBounds,double Tolerance=Constants::SpatialToleranceDefault)
```

[Разбор связанной реализации](symbols-0569.md#sym-568013)

<a id="sym-577972"></a>

## PCG::DataOverride::Keys::FPCGLabelDeltaKey::FPCGLabelDeltaKey

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideHelpers.h, строка 60 · function

```
PCG::DataOverride::Keys::FPCGLabelDeltaKey::FPCGLabelDeltaKey(const FName InLabel)
```

AST · строки 60–60

```
60 Инициализирует — : Label(InLabel)
60 Пустое тело функции.
```

<a id="sym-577973"></a>

## PCG::DataOverride::Keys::FPCGLabelDeltaKey::operator FPCGDeltaKey

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideHelpers.h, строка 62 · function

```
PCG::DataOverride::Keys::FPCGLabelDeltaKey::operator FPCGDeltaKey() const
```

Возвращает результат FPCGDeltaKey с аргументами FXxHash64{}, Label. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 62–62

```
62 Возвращает FPCGDeltaKey(FXxHash64{}, Label)
```

<a id="sym-577974"></a>

## PCG::DataOverride::Keys::FPCGLocationDeltaKey::FPCGLocationDeltaKey

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideHelpers.h, строка 70 · function

```
PCG::DataOverride::Keys::FPCGLocationDeltaKey::FPCGLocationDeltaKey(const FVector & InLocation,const double InTolerance=Constants::SpatialToleranceDefault,const FName DeltaLabel=NAME_None)
```

AST · строки 70–71

```
71 Инициализирует — : Key(ComputePositionHash(InLocation, InTolerance), DeltaLabel)
71 Пустое тело функции.
```

<a id="sym-577975"></a>

## PCG::DataOverride::Keys::FPCGLocationDeltaKey::operator FPCGDeltaKey

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideHelpers.h, строка 73 · function

```
PCG::DataOverride::Keys::FPCGLocationDeltaKey::operator FPCGDeltaKey() const
```

Границы Ctags · строки 73–73

```
73 Возвращает Key
```

<a id="sym-577976"></a>

## PCG::DataOverride::Keys::FPCGAABBDeltaKey::FPCGAABBDeltaKey

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideHelpers.h, строка 81 · function

```
PCG::DataOverride::Keys::FPCGAABBDeltaKey::FPCGAABBDeltaKey(const FBox & InBounds,const double InTolerance=Constants::SpatialToleranceDefault,const FName DeltaLabel=NAME_None)
```

AST · строки 81–82

```
82 Инициализирует — : Key(ComputeAABBHash(InBounds, InTolerance), DeltaLabel)
82 Пустое тело функции.
```

<a id="sym-577977"></a>

## PCG::DataOverride::Keys::FPCGAABBDeltaKey::operator FPCGDeltaKey

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideHelpers.h, строка 84 · function

```
PCG::DataOverride::Keys::FPCGAABBDeltaKey::operator FPCGDeltaKey() const
```

Границы Ctags · строки 84–84

```
84 Возвращает Key
```

<a id="sym-577978"></a>

## PCG::DataOverride::Keys::FPCGTransformDeltaKey::FPCGTransformDeltaKey

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideHelpers.h, строка 92 · function

```
PCG::DataOverride::Keys::FPCGTransformDeltaKey::FPCGTransformDeltaKey(const FTransform & InTransform,const double InTolerance=Constants::SpatialToleranceDefault,const FName DeltaLabel=NAME_None)
```

AST · строки 92–93

```
93 Инициализирует — : Key(ComputeTransformHash(InTransform, InTolerance), DeltaLabel)
93 Пустое тело функции.
```

<a id="sym-577979"></a>

## PCG::DataOverride::Keys::FPCGTransformDeltaKey::operator FPCGDeltaKey

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideHelpers.h, строка 95 · function

```
PCG::DataOverride::Keys::FPCGTransformDeltaKey::operator FPCGDeltaKey() const
```

Границы Ctags · строки 95–95

```
95 Возвращает Key
```

<a id="sym-577980"></a>

## PCG::DataOverride::Keys::ComputeCompositeHash

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideHelpers.h, строка 102 · prototype

```
FXxHash64 PCG::DataOverride::Keys::ComputeCompositeHash(const FTransform & InTransform,double Tolerance,bool bIncludePosition,bool bIncludeRotation,bool bIncludeScale)
```

[Разбор связанной реализации](symbols-0569.md#sym-568014)

Комментарий исходника

```
Compute a hash from selected transform components. Short-circuits to existing functions when possible.
```

<a id="sym-577981"></a>

## PCG::DataOverride::Keys::FPCGCompositeTransformDeltaKey::FPCGCompositeTransformDeltaKey

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideHelpers.h, строка 106 · function

```
PCG::DataOverride::Keys::FPCGCompositeTransformDeltaKey::FPCGCompositeTransformDeltaKey(const FTransform & InTransform,const double InTolerance,const bool bPosition,const bool bRotation,const bool bScale,const FName DeltaLabel=NAME_None)
```

AST · строки 106–113

```
113 Инициализирует — : Key(ComputeCompositeHash(InTransform, InTolerance, bPosition, bRotation, bScale), DeltaLabel)
113 Пустое тело функции.
```

<a id="sym-577982"></a>

## PCG::DataOverride::Keys::FPCGCompositeTransformDeltaKey::operator FPCGDeltaKey

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideHelpers.h, строка 115 · function

```
PCG::DataOverride::Keys::FPCGCompositeTransformDeltaKey::operator FPCGDeltaKey() const
```

Границы Ctags · строки 115–115

```
115 Возвращает Key
```

<a id="sym-577983"></a>

## PCG::DataOverride::Keys::ComputeAttributeKey

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideHelpers.h, строка 122 · prototype

```
FPCGDeltaKey PCG::DataOverride::Keys::ComputeAttributeKey(const FPCGAttributePropertyInputSelector & InSelector)
```

Комментарий исходника

```
@todo_pcg: still to implement in future pass
```

<a id="sym-577984"></a>

## PCG::DataOverride::HasNodeLevelDataOverrides

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideHelpers.h, строка 126 · prototype

```
bool PCG::DataOverride::HasNodeLevelDataOverrides(FPCGContext * Context)
```

[Разбор связанной реализации](symbols-0569.md#sym-568015)

Комментарий исходника

```
Returns true if the node has node-level data overrides that apply to all outputs.
```

<a id="sym-577985"></a>

## PCG::DataOverride::HasPinLevelDataOverrides

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideHelpers.h, строка 129 · prototype

```
bool PCG::DataOverride::HasPinLevelDataOverrides(FPCGContext * Context,const FPCGTaggedData & InTaggedData)
```

[Разбор связанной реализации](symbols-0569.md#sym-568016)

Комментарий исходника

```
Returns true if the specific tagged data entry has pin-level data overrides.
```

<a id="sym-577986"></a>

## PCG::DataOverride::HasAnyDataOverrides

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideHelpers.h, строка 132 · prototype

```
bool PCG::DataOverride::HasAnyDataOverrides(FPCGContext * Context,const TArrayView<const FPCGTaggedData> InTaggedData)
```

[Разбор связанной реализации](symbols-0569.md#sym-568017)

Комментарий исходника

```
Returns true if node-level or pin-level data overrides exist.
```

<a id="sym-577987"></a>

## PCG::DataOverride::ApplyDataOverrides

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideHelpers.h, строка 135 · prototype

```
void PCG::DataOverride::ApplyDataOverrides(FPCGContext * Context,const TArrayView<FPCGTaggedData> OutTaggedData)
```

[Разбор связанной реализации](symbols-0569.md#sym-568018)

Комментарий исходника

```
Applies override deltas from the container to the tagged data. Data must be owned/duplicated before calling.
```

<a id="sym-577988"></a>

## FPCGPointDeltaBase::FilterCandidates

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverridePoints.h, строка 25 · prototype

```
PCGIndexing::FPCGIndexCollection FPCGPointDeltaBase::FilterCandidates(const UPCGData * InData) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568021)

Комментарий исходника

```
Queries the point octree with Bounds to find candidate points.
```

<a id="sym-577989"></a>

## FPCGPointDeltaBase::Resolve

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverridePoints.h, строка 28 · prototype

```
int32 FPCGPointDeltaBase::Resolve(const UPCGData * InData,const PCGIndexing::FPCGIndexCollection & FilteredCandidates,const FPCGDeltaSettings & DeltaSettings) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568023)

Комментарий исходника

```
Computes the spatial key for each candidate and compares against this delta's key to find the matching point.
```

<a id="sym-577990"></a>

## FPCGPointTransformDelta::GetDeltaNameStatic

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverridePoints.h, строка 45 · function

```
FName FPCGPointTransformDelta::GetDeltaNameStatic()
```

AST · строки 45–45

```
45 Возвращает PCG::DataOverride::Points::Constants::PointTransformDeltaName
```

<a id="sym-577991"></a>

## FPCGPointTransformDelta::GetDeltaName

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverridePoints.h, строка 46 · prototype

```
FName FPCGPointTransformDelta::GetDeltaName() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568025)

<a id="sym-577992"></a>

## FPCGPointTransformDelta::Apply

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverridePoints.h, строка 47 · prototype

```
bool FPCGPointTransformDelta::Apply(UPCGData * InData,int32 ResolvedIndex) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568026)

<a id="sym-577993"></a>

## FPCGPointTransformOffsetDelta::GetDeltaNameStatic

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverridePoints.h, строка 78 · function

```
FName FPCGPointTransformOffsetDelta::GetDeltaNameStatic()
```

AST · строки 78–78

```
78 Возвращает PCG::DataOverride::Points::Constants::PointTransformOffsetDeltaName
```

<a id="sym-577994"></a>

## FPCGPointTransformOffsetDelta::GetDeltaName

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverridePoints.h, строка 79 · prototype

```
FName FPCGPointTransformOffsetDelta::GetDeltaName() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568027)

<a id="sym-577995"></a>

## FPCGPointTransformOffsetDelta::Apply

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverridePoints.h, строка 80 · prototype

```
bool FPCGPointTransformOffsetDelta::Apply(UPCGData * InData,int32 ResolvedIndex) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568028)

<a id="sym-577996"></a>

## FPCGPointDeletionDelta::GetDeltaNameStatic

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverridePoints.h, строка 115 · function

```
FName FPCGPointDeletionDelta::GetDeltaNameStatic()
```

AST · строки 115–115

```
115 Возвращает PCG::DataOverride::Points::Constants::PointDeleteDeltaName
```

<a id="sym-577997"></a>

## FPCGPointDeletionDelta::GetDeltaName

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverridePoints.h, строка 116 · prototype

```
FName FPCGPointDeletionDelta::GetDeltaName() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568029)

<a id="sym-577998"></a>

## FPCGPointDeletionDelta::Apply

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverridePoints.h, строка 117 · prototype

```
bool FPCGPointDeletionDelta::Apply(UPCGData * InData,int32 ResolvedIndex) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568030)

<a id="sym-577999"></a>

## FPCGPointInsertionDelta::GetDeltaNameStatic

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverridePoints.h, строка 132 · function

```
FName FPCGPointInsertionDelta::GetDeltaNameStatic()
```

AST · строки 132–132

```
132 Возвращает PCG::DataOverride::Points::Constants::PointInsertDeltaName
```

<a id="sym-578000"></a>

## FPCGPointInsertionDelta::GetDeltaName

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverridePoints.h, строка 133 · prototype

```
FName FPCGPointInsertionDelta::GetDeltaName() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568031)

