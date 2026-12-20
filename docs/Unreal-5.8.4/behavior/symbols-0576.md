# Записи 575001–576000

[По модулям](README.md) · [Предыдущий том](symbols-0575.md) · [Следующий том](symbols-0577.md)

<a id="sym-575001"></a>

## UPCGWaitSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGWait.h, строка 23 · function

```
FText UPCGWaitSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGWaitSettings", "NodeTitle", "Wait". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает NSLOCTEXT("PCGWaitSettings", "NodeTitle", "Wait")
```

<a id="sym-575002"></a>

## UPCGWaitSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGWait.h, строка 24 · function

```
FText UPCGWaitSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGWaitSettings", "NodeTooltip", "Waits some time and/or frames. Not a node that should be used in production except in very special cases.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает NSLOCTEXT("PCGWaitSettings", "NodeTooltip", "Waits some time and/or frames. Not a node that should be used in production except in very special cases.")
```

<a id="sym-575003"></a>

## UPCGWaitSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGWait.h, строка 25 · function

```
EPCGSettingsType UPCGWaitSettings::GetType() const
```

AST · строки 25–25

```
25 Возвращает EPCGSettingsType::Generic
```

<a id="sym-575004"></a>

## UPCGWaitSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGWait.h, строка 29 · prototype

```
TArray<FPCGPinProperties> UPCGWaitSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565297)

<a id="sym-575005"></a>

## UPCGWaitSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGWait.h, строка 30 · prototype

```
TArray<FPCGPinProperties> UPCGWaitSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565298)

<a id="sym-575006"></a>

## UPCGWaitSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGWait.h, строка 31 · prototype

```
FPCGElementPtr UPCGWaitSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565296)

<a id="sym-575007"></a>

## FPCGWaitElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGWait.h, строка 60 · function

```
bool FPCGWaitElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–60

```
60 Возвращает true
```

<a id="sym-575008"></a>

## FPCGWaitElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGWait.h, строка 61 · function

```
bool FPCGWaitElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–61

```
61 Возвращает false
```

<a id="sym-575009"></a>

## FPCGWaitElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGWait.h, строка 64 · prototype

```
bool FPCGWaitElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565299)

<a id="sym-575010"></a>

## FPCGReplaceDataByTagElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/Data/PCGReplaceDataByTags.h, строка 12 · prototype

```
bool FPCGReplaceDataByTagElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565304)

<a id="sym-575011"></a>

## FPCGReplaceDataByTagElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/Data/PCGReplaceDataByTags.h, строка 13 · function

```
bool FPCGReplaceDataByTagElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 13–13

```
13 Возвращает true
```

<a id="sym-575012"></a>

## FPCGReplaceDataByTagElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/Data/PCGReplaceDataByTags.h, строка 14 · function

```
bool FPCGReplaceDataByTagElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 14–14

```
14 Возвращает true
```

<a id="sym-575013"></a>

## UPCGReplaceDataByTagSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Data/PCGReplaceDataByTags.h, строка 28 · function

```
FName UPCGReplaceDataByTagSettings::GetDefaultNodeName() const
```

AST · строки 28–28

```
28 Возвращает FName(TEXT("ReplaceDataByTag"))
```

<a id="sym-575014"></a>

## UPCGReplaceDataByTagSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Data/PCGReplaceDataByTags.h, строка 29 · function

```
FText UPCGReplaceDataByTagSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGReplaceDataByTagElement", "NodeTitle", "Replace Data By Tag". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает NSLOCTEXT("PCGReplaceDataByTagElement", "NodeTitle", "Replace Data By Tag")
```

<a id="sym-575015"></a>

## UPCGReplaceDataByTagSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/Data/PCGReplaceDataByTags.h, строка 30 · function

```
FText UPCGReplaceDataByTagSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGReplaceDataByTagElement", "NodeTooltip", "Replaces data in the input data collection by data from the replacement collection based on common tags.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает NSLOCTEXT("PCGReplaceDataByTagElement", "NodeTooltip", "Replaces data in the input data collection by data from the replacement collection based on common tags.")
```

<a id="sym-575016"></a>

## UPCGReplaceDataByTagSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/Data/PCGReplaceDataByTags.h, строка 31 · function

```
EPCGSettingsType UPCGReplaceDataByTagSettings::GetType() const
```

AST · строки 31–31

```
31 Возвращает EPCGSettingsType::Generic
```

<a id="sym-575017"></a>

## UPCGReplaceDataByTagSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/Data/PCGReplaceDataByTags.h, строка 33 · function

```
bool UPCGReplaceDataByTagSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-575018"></a>

## UPCGReplaceDataByTagSettings::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Public/Elements/Data/PCGReplaceDataByTags.h, строка 34 · prototype

```
FPCGDataTypeIdentifier UPCGReplaceDataByTagSettings::GetCurrentPinTypesID(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565303)

<a id="sym-575019"></a>

## UPCGReplaceDataByTagSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Data/PCGReplaceDataByTags.h, строка 37 · prototype

```
TArray<FPCGPinProperties> UPCGReplaceDataByTagSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565301)

<a id="sym-575020"></a>

## UPCGReplaceDataByTagSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Data/PCGReplaceDataByTags.h, строка 38 · prototype

```
TArray<FPCGPinProperties> UPCGReplaceDataByTagSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565302)

<a id="sym-575021"></a>

## UPCGReplaceDataByTagSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Data/PCGReplaceDataByTags.h, строка 39 · function

```
FPCGElementPtr UPCGReplaceDataByTagSettings::CreateElement() const
```

AST · строки 39–39

```
39 Возвращает MakeShared<FPCGReplaceDataByTagElement>()
```

<a id="sym-575022"></a>

## UPCGReplaceDataByTagSettings::IsGPUFriendly

Plugins/PCG/Source/PCG/Public/Elements/Data/PCGReplaceDataByTags.h, строка 41 · function

```
bool UPCGReplaceDataByTagSettings::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-575023"></a>

## UPCGDuplicateCrossSectionsSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGDuplicateCrossSections.h, строка 18 · prototype

```
void UPCGDuplicateCrossSectionsSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0566.md#sym-565333)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-575024"></a>

## UPCGDuplicateCrossSectionsSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGDuplicateCrossSections.h, строка 23 · prototype

```
FName UPCGDuplicateCrossSectionsSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565334)

<a id="sym-575025"></a>

## UPCGDuplicateCrossSectionsSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGDuplicateCrossSections.h, строка 24 · prototype

```
FText UPCGDuplicateCrossSectionsSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565335)

<a id="sym-575026"></a>

## UPCGDuplicateCrossSectionsSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGDuplicateCrossSections.h, строка 28 · prototype

```
TArray<FPCGPinProperties> UPCGDuplicateCrossSectionsSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565337)

<a id="sym-575027"></a>

## UPCGDuplicateCrossSectionsSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGDuplicateCrossSections.h, строка 29 · prototype

```
TArray<FPCGPinProperties> UPCGDuplicateCrossSectionsSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565338)

<a id="sym-575028"></a>

## UPCGDuplicateCrossSectionsSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGDuplicateCrossSections.h, строка 30 · prototype

```
FPCGElementPtr UPCGDuplicateCrossSectionsSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565336)

<a id="sym-575029"></a>

## FPCGDuplicateCrossSectionsElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGDuplicateCrossSections.h, строка 64 · prototype

```
bool FPCGDuplicateCrossSectionsElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565339)

<a id="sym-575030"></a>

## UPCGPrintGrammarSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGPrintGrammar.h, строка 20 · function

```
FName UPCGPrintGrammarSettings::GetDefaultNodeName() const
```

AST · строки 20–20

```
20 Возвращает FName(TEXT("PrintGrammar"))
```

<a id="sym-575031"></a>

## UPCGPrintGrammarSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGPrintGrammar.h, строка 21 · function

```
FText UPCGPrintGrammarSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGPrintGrammarElement", "NodeTitle", "Print Grammar". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает NSLOCTEXT("PCGPrintGrammarElement", "NodeTitle", "Print Grammar")
```

<a id="sym-575032"></a>

## UPCGPrintGrammarSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGPrintGrammar.h, строка 22 · function

```
FText UPCGPrintGrammarSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGPrintGrammarElement", "NodeTooltip", "Prints the result of an interpreted grammar.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает NSLOCTEXT("PCGPrintGrammarElement", "NodeTooltip", "Prints the result of an interpreted grammar.")
```

<a id="sym-575033"></a>

## UPCGPrintGrammarSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGPrintGrammar.h, строка 23 · function

```
EPCGSettingsType UPCGPrintGrammarSettings::GetType() const
```

AST · строки 23–23

```
23 Возвращает EPCGSettingsType::Debug
```

<a id="sym-575034"></a>

## UPCGPrintGrammarSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGPrintGrammar.h, строка 27 · function

```
TArray<FPCGPinProperties> UPCGPrintGrammarSettings::InputPinProperties() const
```

AST · строки 27–27

```
27 Возвращает {}
```

<a id="sym-575035"></a>

## UPCGPrintGrammarSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGPrintGrammar.h, строка 28 · prototype

```
TArray<FPCGPinProperties> UPCGPrintGrammarSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565340)

<a id="sym-575036"></a>

## UPCGPrintGrammarSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGPrintGrammar.h, строка 29 · prototype

```
FPCGElementPtr UPCGPrintGrammarSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565341)

<a id="sym-575037"></a>

## FPCGPrintGrammarElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGPrintGrammar.h, строка 41 · prototype

```
bool FPCGPrintGrammarElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565342)

<a id="sym-575038"></a>

## UPCGSelectGrammarSettings::UPCGSelectGrammarSettings

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSelectGrammar.h, строка 85 · prototype

```
UPCGSelectGrammarSettings::UPCGSelectGrammarSettings()
```

[Разбор связанной реализации](symbols-0566.md#sym-565349)

<a id="sym-575039"></a>

## UPCGSelectGrammarSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSelectGrammar.h, строка 89 · prototype

```
FName UPCGSelectGrammarSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565350)

<a id="sym-575040"></a>

## UPCGSelectGrammarSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSelectGrammar.h, строка 90 · prototype

```
FText UPCGSelectGrammarSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565351)

<a id="sym-575041"></a>

## UPCGSelectGrammarSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSelectGrammar.h, строка 91 · prototype

```
FText UPCGSelectGrammarSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565352)

<a id="sym-575042"></a>

## UPCGSelectGrammarSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSelectGrammar.h, строка 92 · function

```
EPCGSettingsType UPCGSelectGrammarSettings::GetType() const
```

AST · строки 92–92

```
92 Возвращает EPCGSettingsType::Generic
```

<a id="sym-575043"></a>

## UPCGSelectGrammarSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSelectGrammar.h, строка 94 · function

```
bool UPCGSelectGrammarSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 94–94

```
94 Возвращает true
```

<a id="sym-575044"></a>

## UPCGSelectGrammarSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSelectGrammar.h, строка 95 · prototype

```
void UPCGSelectGrammarSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0566.md#sym-565354)

<a id="sym-575045"></a>

## UPCGSelectGrammarSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSelectGrammar.h, строка 98 · prototype

```
TArray<FPCGPinProperties> UPCGSelectGrammarSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565355)

<a id="sym-575046"></a>

## UPCGSelectGrammarSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSelectGrammar.h, строка 99 · prototype

```
TArray<FPCGPinProperties> UPCGSelectGrammarSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565356)

<a id="sym-575047"></a>

## UPCGSelectGrammarSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSelectGrammar.h, строка 100 · prototype

```
FPCGElementPtr UPCGSelectGrammarSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565353)

<a id="sym-575048"></a>

## FPCGSelectGrammarElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSelectGrammar.h, строка 149 · prototype

```
bool FPCGSelectGrammarElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565357)

<a id="sym-575049"></a>

## FPCGSelectGrammarElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSelectGrammar.h, строка 150 · function

```
bool FPCGSelectGrammarElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 150–150

```
150 Возвращает true
```

<a id="sym-575050"></a>

## UPCGSplineToSegmentSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSplineToSegment.h, строка 21 · prototype

```
FName UPCGSplineToSegmentSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565362)

<a id="sym-575051"></a>

## UPCGSplineToSegmentSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSplineToSegment.h, строка 22 · prototype

```
FText UPCGSplineToSegmentSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565363)

<a id="sym-575052"></a>

## UPCGSplineToSegmentSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSplineToSegment.h, строка 23 · prototype

```
FText UPCGSplineToSegmentSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565364)

<a id="sym-575053"></a>

## UPCGSplineToSegmentSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSplineToSegment.h, строка 24 · function

```
EPCGSettingsType UPCGSplineToSegmentSettings::GetType() const
```

AST · строки 24–24

```
24 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-575054"></a>

## UPCGSplineToSegmentSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSplineToSegment.h, строка 28 · prototype

```
TArray<FPCGPinProperties> UPCGSplineToSegmentSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565366)

<a id="sym-575055"></a>

## UPCGSplineToSegmentSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSplineToSegment.h, строка 29 · prototype

```
TArray<FPCGPinProperties> UPCGSplineToSegmentSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565367)

<a id="sym-575056"></a>

## UPCGSplineToSegmentSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSplineToSegment.h, строка 30 · prototype

```
FPCGElementPtr UPCGSplineToSegmentSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565365)

<a id="sym-575057"></a>

## FPCGSplineToSegmentElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSplineToSegment.h, строка 54 · prototype

```
bool FPCGSplineToSegmentElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565368)

<a id="sym-575058"></a>

## FPCGSplineToSegmentElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSplineToSegment.h, строка 55 · function

```
EPCGElementExecutionLoopMode FPCGSplineToSegmentElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 55–55

```
55 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-575059"></a>

## UPCGSubdivideSegmentSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivideSegment.h, строка 22 · prototype

```
FName UPCGSubdivideSegmentSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565371)

<a id="sym-575060"></a>

## UPCGSubdivideSegmentSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivideSegment.h, строка 23 · prototype

```
FText UPCGSubdivideSegmentSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565372)

<a id="sym-575061"></a>

## UPCGSubdivideSegmentSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivideSegment.h, строка 27 · prototype

```
TArray<FPCGPinProperties> UPCGSubdivideSegmentSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565374)

<a id="sym-575062"></a>

## UPCGSubdivideSegmentSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivideSegment.h, строка 28 · prototype

```
TArray<FPCGPinProperties> UPCGSubdivideSegmentSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565375)

<a id="sym-575063"></a>

## UPCGSubdivideSegmentSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivideSegment.h, строка 29 · prototype

```
FPCGElementPtr UPCGSubdivideSegmentSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565373)

<a id="sym-575064"></a>

## FPCGSegmentSubdivisionElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivideSegment.h, строка 91 · prototype

```
bool FPCGSegmentSubdivisionElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565376)

<a id="sym-575065"></a>

## FPCGSegmentSubdivisionElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivideSegment.h, строка 92 · function

```
bool FPCGSegmentSubdivisionElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 92–92

```
92 Возвращает true
```

<a id="sym-575066"></a>

## UPCGSubdivideSplineSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivideSpline.h, строка 23 · prototype

```
void UPCGSubdivideSplineSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0566.md#sym-565382)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-575067"></a>

## UPCGSubdivideSplineSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivideSpline.h, строка 28 · function

```
FName UPCGSubdivideSplineSettings::GetDefaultNodeName() const
```

AST · строки 28–28

```
28 Возвращает FName(TEXT("SubdivideSpline"))
```

<a id="sym-575068"></a>

## UPCGSubdivideSplineSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivideSpline.h, строка 29 · function

```
FText UPCGSubdivideSplineSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGSubdivideSplineElement", "NodeTitle", "Subdivide Spline". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает NSLOCTEXT("PCGSubdivideSplineElement", "NodeTitle", "Subdivide Spline")
```

<a id="sym-575069"></a>

## UPCGSubdivideSplineSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivideSpline.h, строка 33 · prototype

```
TArray<FPCGPinProperties> UPCGSubdivideSplineSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565383)

<a id="sym-575070"></a>

## UPCGSubdivideSplineSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivideSpline.h, строка 34 · prototype

```
TArray<FPCGPinProperties> UPCGSubdivideSplineSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565384)

<a id="sym-575071"></a>

## UPCGSubdivideSplineSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivideSpline.h, строка 35 · prototype

```
FPCGElementPtr UPCGSubdivideSplineSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565381)

<a id="sym-575072"></a>

## FPCGSubdivideSplineElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivideSpline.h, строка 90 · prototype

```
bool FPCGSubdivideSplineElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565385)

<a id="sym-575073"></a>

## UPCGSubdivisionBaseSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivisionBase.h, строка 85 · function

```
EPCGSettingsType UPCGSubdivisionBaseSettings::GetType() const
```

AST · строки 85–85

```
85 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-575074"></a>

## UPCGSubdivisionBaseSettings::UseSeed

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivisionBase.h, строка 88 · function

```
bool UPCGSubdivisionBaseSettings::UseSeed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 88–88

```
88 Возвращает true
```

<a id="sym-575075"></a>

## UPCGSubdivisionBaseSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivisionBase.h, строка 91 · prototype

```
void UPCGSubdivisionBaseSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0566.md#sym-565386)

<a id="sym-575076"></a>

## PCGSubdivisionBase::TModuleInstance::TModuleInstance

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivisionBase.h, строка 167 · prototype

```
PCGSubdivisionBase::TModuleInstance::TModuleInstance()
```

Явное объявление · строки 167–167

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-575077"></a>

## PCGSubdivisionBase::TModuleInstance::TModuleInstance

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivisionBase.h, строка 168 · function

```
PCGSubdivisionBase::TModuleInstance::TModuleInstance(const T * InModule)
```

AST · строки 168–168

```
168 Инициализирует — : Module(InModule)
168 Пустое тело функции.
```

<a id="sym-575078"></a>

## PCGSubdivisionBase::GetTokenizedGrammar

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivisionBase.h, строка 176 · prototype

```
PCGGrammar::FTokenizedGrammar PCGSubdivisionBase::GetTokenizedGrammar(FPCGContext * InContext,const FString & InGrammar,const FModuleInfoMap & InModulesInfo,double & OutMinSize)
```

[Разбор связанной реализации](symbols-0566.md#sym-565391)

<a id="sym-575079"></a>

## PCGSubdivisionBase::Subdivide

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivisionBase.h, строка 179 · function

```
bool PCGSubdivisionBase::Subdivide(const T & Root,double Length,TArray<TModuleInstance<T>> & OutModuleInstances,double & RemainingLength,FPCGContext * InOptionalContext=nullptr,int32 InOptionalAdditionalSeed=0,const bool bQuiet=false)
```

AST · строки 179–444

```
181 Вызывает OutModuleInstances.Reset()
182 Записывает в RemainingLength значение Length
184 Если (!Root.IsValid() || FMath::IsNearlyZero(Length))
186   Возвращает true
189 Объявляет — FRandomStream RandomStream((InOptionalContext ? InOptionalContext->GetSeed() : 42) + InOptionalAdditionalSeed);
190 Объявляет — TArray<TModuleInstance<T>> CurrentModules;
193 Вызывает CurrentModules.Emplace(&Root)
194 Обновляет RemainingLength операцией -= с Root.GetMinSize()
196 Если (RemainingLength < 0)
198   Возвращает false
202 Объявляет — TArray<TModuleInstance<T>> ExpandedModules;
204 Объявляет — auto ExpandSubmodule = [&ExpandedModules](const T& Submodule) { if (!Submodule.IsValid()) { return; } int NumConcreteModules = Submodule.GetNumRepeat(); bool bHasRepeatModule = false; if (NumConcreteModules == PCGGrammar::InfiniteRepetition) { NumConcreteModules = 0; bHasRepeatModule = true; } else if (NumConcreteModules == PCGGrammar::AtLeastOneRepetition) { NumConcreteModules = 1; bHasRepeatModule = true; } for (int C = 0; C < NumConcreteModules; ++C) { TModuleInstance<T>& ExpandedSubmodule = ExpandedModules.Emplace_GetRef(&Submodule); ExpandedSubmodule.bSkipExpansion = false; } if (bHasRepeatModule) { TModuleInstance<T>& ExpandedSubmodule = ExpandedModules.Emplace_GetRef(&Submodule); ExpandedSubmodule.bSkipExpansion = true; } };
238 Объявляет — bool bNotDone = true;
239 Цикл с условием — while (bNotDone)
241   Записывает в bNotDone значение false
245   Вызывает ExpandedModules.Reset()
246   Вызывает ExpandedModules.Reserve(CurrentModules.Num())
248   Объявляет — int NumExpandedModules = 0;
250   Перебор — for (TModuleInstance<T>& CurrentModule : CurrentModules)
252     Если (!CurrentModule.bIsValid)
255       Переходит к следующей итерации — continue;
257     Иначе
257       Если (CurrentModule.bSkipExpansion)
260         Вызывает ExpandedModules.Add(CurrentModule)
262       Иначе
262         Если (CurrentModule.Module->GetType() == PCGGrammar::EModuleType::Root || CurrentModule.Module->GetType() == PCGGrammar::EModuleType::Sequence)
264           Перебор — for (const T& Submodule : CurrentModule.Module->Submodules)
266             Вызывает ExpandSubmodule(Submodule)
269           Операция — ++NumExpandedModules
271         Иначе
271           Если (CurrentModule.Module->GetType() == PCGGrammar::EModuleType::Priority)
274             Объявляет — bool bModuleExpanded = false;
275             Перебор — for (const T& Submodule : CurrentModule.Module->Submodules)
277               Если (!Submodule.IsValid())
279                 Переходит к следующей итерации — continue;
282               Объявляет — const double DeltaMinSize = (Submodule.GetMinSize() - CurrentModule.Module->GetUnitSize());
283               Вызывает check(DeltaMinSize >= 0)
284               Если (RemainingLength >= DeltaMinSize)
286                 Записывает в bModuleExpanded значение true
287                 Вызывает ExpandSubmodule(Submodule)
288                 Обновляет RemainingLength операцией -= с DeltaMinSize
289                 Выходит из ближайшего цикла или switch — break;
294             Вызывает check(bModuleExpanded || CurrentModule.Module->GetMinSize() == 0)
295             Операция — ++NumExpandedModules
297           Иначе
297             Если (CurrentModule.Module->GetType() == PCGGrammar::EModuleType::Stochastic)
301               Объявляет — int TotalValidWeight = 0;
304               Перебор — for (const T& Submodule : CurrentModule.Module->Submodules)
306                 Если (!Submodule.IsValid())
308                   Переходит к следующей итерации — continue;
311                 Объявляет — const double DeltaMinSize = Submodule.GetMinSize() - CurrentModule.Module->GetUnitSize();
312                 Вызывает check(DeltaMinSize >= 0)
313                 Если (DeltaMinSize <= RemainingLength)
315                   Обновляет TotalValidWeight операцией += с Submodule.GetWeight()
319               Объявляет — int WeightPick = RandomStream.RandRange(0, TotalValidWeight - 1);
320               Объявляет — bool bModuleExpanded = false;
322               Перебор — for (const T& Submodule : CurrentModule.Module->Submodules)
324                 Если (!Submodule.IsValid())
326                   Переходит к следующей итерации — continue;
329                 Объявляет — const double DeltaMinSize = Submodule.GetMinSize() - CurrentModule.Module->GetUnitSize();
330                 Вызывает check(DeltaMinSize >= 0)
331                 Если (DeltaMinSize <= RemainingLength)
333                   Если (Submodule.GetWeight() > WeightPick)
335                     Записывает в bModuleExpanded значение true
336                     Вызывает ExpandSubmodule(Submodule)
337                     Обновляет RemainingLength операцией -= с DeltaMinSize
338                     Выходит из ближайшего цикла или switch — break;
340                   Иначе
342                     Обновляет WeightPick операцией -= с Submodule.GetWeight()
347               Вызывает check(bModuleExpanded)
348               Операция — ++NumExpandedModules
350             Иначе
352               Вызывает ExpandedModules.Add(CurrentModule)
357   Записывает в CurrentModules значение MoveTemp(ExpandedModules)
359   Обновляет bNotDone операцией |= с (NumExpandedModules > 0)
362   Объявляет — int NumConcretizedModules = 0;
363   Цикл — for (int ModuleIndex = 0; ModuleIndex < CurrentModules.Num(); ++ModuleIndex)
365     Объявляет — TModuleInstance<T>& CurrentModule = CurrentModules[ModuleIndex];
366     Если (!CurrentModule.bSkipExpansion)
368       Переходит к следующей итерации — continue;
371     Вызывает check(CurrentModule.Module->GetMinConcreteSize() >= CurrentModule.Module->GetUnitSize())
372     Вызывает check(CurrentModule.Module->GetUnitSize() >= CurrentModule.Module->GetMinSize())
373     Если (CurrentModule.Module->GetMinConcreteSize() > RemainingLength)
375       Записывает в CurrentModule.bIsValid значение false
377     Иначе
380       Обновляет RemainingLength операцией -= с CurrentModule.Module->GetUnitSize()
383       Объявляет — TModuleInstance<T> ModuleToDuplicate = CurrentModule;
384       Записывает в ModuleToDuplicate.bSkipExpansion значение false
387       Вызывает CurrentModules.Insert(ModuleToDuplicate, ModuleIndex)
388       Операция — ++ModuleIndex
389       Операция — ++NumConcretizedModules
393   Обновляет bNotDone операцией |= с (NumConcretizedModules > 0)
397 Объявляет — TArray<TModuleInstance<T>> PreviousModules = MoveTemp(CurrentModules);
398 Вызывает Algo::CopyIf(PreviousModules, CurrentModules, [](const TModuleInstance<T>& InModule) { return InModule.bIsValid; })
400 Ветка препроцессора — #if WITH_EDITOR
402   Объявляет — double CountedLength = RemainingLength;
403   Перебор — for (TModuleInstance<T>& CurrentModule : CurrentModules)
405     Обновляет CountedLength операцией += с CurrentModule.Module->GetUnitSize()
408   Вызывает ensure(FMath::Abs(CountedLength-Length) < 1.0)
412 Вызывает check(RemainingLength >= 0)
413 Если (!FMath::IsNearlyZero(RemainingLength))
415   Объявляет — int32 NumScalableModules = 0;
416   Объявляет — double ScalableLength = 0;
417   Перебор — for (TModuleInstance<T>& CurrentModule : CurrentModules)
419     Если (CurrentModule.Module->IsScalable())
421       Операция — ++NumScalableModules
423       Обновляет ScalableLength операцией += с CurrentModule.Module->GetUnitSize()
427   Если (ScalableLength > 0)
429     Перебор — for (TModuleInstance<T>& CurrentModule : CurrentModules)
431       Если (CurrentModule.Module->IsScalable())
433         Записывает в CurrentModule.ExtraScale значение (RemainingLength / ScalableLength)
437     Записывает в RemainingLength значение 0
441 Записывает в OutModuleInstances значение MoveTemp(CurrentModules)
443 Возвращает true
```

<a id="sym-575080"></a>

## PCGSubdivisionBase::Subdivide::__anon72bbd1b20102

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivisionBase.h, строка 205 · function

```
PCGSubdivisionBase::Subdivide::__anon72bbd1b20102(const T& Submodule)
```

Лямбда AST · строки 205–236

```
204 Захват лямбды — [&ExpandedModules]
206 Если (!Submodule.IsValid())
208   Завершает вызов без значения
211 Объявляет — int NumConcreteModules = Submodule.GetNumRepeat();
212 Объявляет — bool bHasRepeatModule = false;
214 Если (NumConcreteModules == PCGGrammar::InfiniteRepetition)
216   Записывает в NumConcreteModules значение 0
217   Записывает в bHasRepeatModule значение true
219 Иначе
219   Если (NumConcreteModules == PCGGrammar::AtLeastOneRepetition)
221     Записывает в NumConcreteModules значение 1
222     Записывает в bHasRepeatModule значение true
225 Цикл — for (int C = 0; C < NumConcreteModules; ++C)
227   Объявляет — TModuleInstance<T>& ExpandedSubmodule = ExpandedModules.Emplace_GetRef(&Submodule);
228   Записывает в ExpandedSubmodule.bSkipExpansion значение false
231 Если (bHasRepeatModule)
233   Объявляет — TModuleInstance<T>& ExpandedSubmodule = ExpandedModules.Emplace_GetRef(&Submodule);
234   Записывает в ExpandedSubmodule.bSkipExpansion значение true
```

<a id="sym-575081"></a>

## PCGSubdivisionBase::Subdivide::__anon72bbd1b20202

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivisionBase.h, строка 398 · function

```
PCGSubdivisionBase::Subdivide::__anon72bbd1b20202(const TModuleInstance<T>& InModule)
```

Лямбда AST · строки 398–398

```
398 Захват лямбды — []
398 Возвращает InModule.bIsValid
```

<a id="sym-575082"></a>

## FPCGSubdivisionBaseElement::ShouldComputeFullOutputDataCrc

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivisionBase.h, строка 451 · function

```
bool FPCGSubdivisionBaseElement::ShouldComputeFullOutputDataCrc(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 451–451

```
451 Возвращает true
```

<a id="sym-575083"></a>

## FPCGSubdivisionBaseElement::GetModulesInfoMap

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivisionBase.h, строка 456 · prototype

```
FModuleInfoMap FPCGSubdivisionBaseElement::GetModulesInfoMap(FPCGContext * InContext,const TArray<FPCGSubdivisionSubmodule> & SubmodulesInfo,const UPCGParamData * & OutModuleInfoParamData) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565387)

<a id="sym-575084"></a>

## FPCGSubdivisionBaseElement::GetModulesInfoMap

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivisionBase.h, строка 457 · prototype

```
FModuleInfoMap FPCGSubdivisionBaseElement::GetModulesInfoMap(FPCGContext * InContext,const FPCGSubdivisionModuleAttributeNames & InSubdivisionModuleAttributeNames,const UPCGParamData * & OutModuleInfoParamData) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565388)

<a id="sym-575085"></a>

## FPCGSubdivisionBaseElement::GetModulesInfoMap

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivisionBase.h, строка 458 · prototype

```
FModuleInfoMap FPCGSubdivisionBaseElement::GetModulesInfoMap(FPCGContext * InContext,const UPCGSubdivisionBaseSettings * InSettings,const UPCGParamData * & OutModuleInfoParamData) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565389)

<a id="sym-575086"></a>

## FPCGSubdivisionBaseElement::GetTokenizedGrammar

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivisionBase.h, строка 459 · prototype

```
PCGGrammar::FTokenizedGrammar FPCGSubdivisionBaseElement::GetTokenizedGrammar(FPCGContext * InContext,const UPCGData * InputData,const UPCGSubdivisionBaseSettings * InSettings,const FModuleInfoMap & InModulesInfo,double & OutMinSize) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565390)

<a id="sym-575087"></a>

## FPCGSubdivisionBaseElement::GetTokenizedGrammarForPoints

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivisionBase.h, строка 460 · prototype

```
TMap<FString,PCGGrammar::FTokenizedGrammar> FPCGSubdivisionBaseElement::GetTokenizedGrammarForPoints(FPCGContext * InContext,const UPCGBasePointData * InputData,const UPCGSubdivisionBaseSettings * InSettings,const FModuleInfoMap & InModulesInfo,double & OutMinSize) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565393)

<a id="sym-575088"></a>

## FPCGSubdivisionBaseElement::MatchAndSetAttributes

Plugins/PCG/Source/PCG/Public/Elements/Grammar/PCGSubdivisionBase.h, строка 461 · prototype

```
bool FPCGSubdivisionBaseElement::MatchAndSetAttributes(const TArray<FPCGTaggedData> & InputData,TArray<FPCGTaggedData> & OutputData,const UPCGParamData * InModuleInfoParamData,const UPCGSubdivisionBaseSettings * InSettings,const FPCGMetadataDomainID & InTargetDomain=PCGMetadataDomainID::Default) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565395)

<a id="sym-575089"></a>

## UPCGLoadDataTableSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGDataTableElement.h, строка 21 · function

```
FName UPCGLoadDataTableSettings::GetDefaultNodeName() const
```

AST · строки 21–21

```
21 Возвращает FName(TEXT("LoadDataTable"))
```

<a id="sym-575090"></a>

## UPCGLoadDataTableSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGDataTableElement.h, строка 22 · prototype

```
FText UPCGLoadDataTableSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565398)

<a id="sym-575091"></a>

## UPCGLoadDataTableSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGDataTableElement.h, строка 23 · prototype

```
FText UPCGLoadDataTableSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565399)

<a id="sym-575092"></a>

## UPCGLoadDataTableSettings::GetStaticTrackedKeys

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGDataTableElement.h, строка 24 · prototype

```
void UPCGLoadDataTableSettings::GetStaticTrackedKeys(FPCGSelectionKeyToSettingsMap & OutKeysToSettings,TArray<TObjectPtr<const UPCGGraph>> & OutVisitedGraphs) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565397)

<a id="sym-575093"></a>

## UPCGLoadDataTableSettings::CanDynamicallyTrackKeys

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGDataTableElement.h, строка 25 · function

```
bool UPCGLoadDataTableSettings::CanDynamicallyTrackKeys() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-575094"></a>

## UPCGLoadDataTableSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGDataTableElement.h, строка 28 · function

```
bool UPCGLoadDataTableSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-575095"></a>

## UPCGLoadDataTableSettings::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGDataTableElement.h, строка 29 · prototype

```
FPCGDataTypeIdentifier UPCGLoadDataTableSettings::GetCurrentPinTypesID(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565401)

<a id="sym-575096"></a>

## UPCGLoadDataTableSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGDataTableElement.h, строка 32 · prototype

```
TArray<FPCGPinProperties> UPCGLoadDataTableSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565400)

<a id="sym-575097"></a>

## UPCGLoadDataTableSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGDataTableElement.h, строка 33 · prototype

```
FPCGElementPtr UPCGLoadDataTableSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565402)

<a id="sym-575098"></a>

## FPCGLoadDataTableElement::PrepareLoad

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGDataTableElement.h, строка 51 · prototype

```
bool FPCGLoadDataTableElement::PrepareLoad(FPCGExternalDataContext * Context) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565403)

<a id="sym-575099"></a>

## FPCGLoadDataTableElement::ExecuteLoad

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGDataTableElement.h, строка 52 · prototype

```
bool FPCGLoadDataTableElement::ExecuteLoad(FPCGExternalDataContext * Context) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565404)

<a id="sym-575100"></a>

## UPCGDataViewToStringSettings::UPCGDataViewToStringSettings

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGDataViewToStringElement.h, строка 19 · prototype

```
UPCGDataViewToStringSettings::UPCGDataViewToStringSettings()
```

[Разбор связанной реализации](symbols-0566.md#sym-565405)

<a id="sym-575101"></a>

## UPCGDataViewToStringSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGDataViewToStringElement.h, строка 23 · function

```
FName UPCGDataViewToStringSettings::GetDefaultNodeName() const
```

AST · строки 23–23

```
23 Возвращает FName(TEXT("PCGDataViewToString"))
```

<a id="sym-575102"></a>

## UPCGDataViewToStringSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGDataViewToStringElement.h, строка 24 · function

```
FText UPCGDataViewToStringSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGDataViewToStringElement", "NodeTitle", "Data View To String". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает NSLOCTEXT("PCGDataViewToStringElement", "NodeTitle", "Data View To String")
```

<a id="sym-575103"></a>

## UPCGDataViewToStringSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGDataViewToStringElement.h, строка 25 · function

```
FText UPCGDataViewToStringSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGDataViewToStringElement", "NodeTooltip", "Convert the Data View selection to a string attribute.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает NSLOCTEXT("PCGDataViewToStringElement", "NodeTooltip", "Convert the Data View selection to a string attribute.")
```

<a id="sym-575104"></a>

## UPCGDataViewToStringSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGDataViewToStringElement.h, строка 26 · function

```
EPCGSettingsType UPCGDataViewToStringSettings::GetType() const
```

AST · строки 26–26

```
26 Возвращает EPCGSettingsType::Generic
```

<a id="sym-575105"></a>

## UPCGDataViewToStringSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGDataViewToStringElement.h, строка 27 · prototype

```
EPCGChangeType UPCGDataViewToStringSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565406)

<a id="sym-575106"></a>

## UPCGDataViewToStringSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGDataViewToStringElement.h, строка 28 · prototype

```
void UPCGDataViewToStringSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0566.md#sym-565407)

<a id="sym-575107"></a>

## UPCGDataViewToStringSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGDataViewToStringElement.h, строка 32 · prototype

```
TArray<FPCGPinProperties> UPCGDataViewToStringSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565408)

<a id="sym-575108"></a>

## UPCGDataViewToStringSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGDataViewToStringElement.h, строка 33 · prototype

```
TArray<FPCGPinProperties> UPCGDataViewToStringSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565409)

<a id="sym-575109"></a>

## UPCGDataViewToStringSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGDataViewToStringElement.h, строка 35 · prototype

```
FPCGElementPtr UPCGDataViewToStringSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565410)

<a id="sym-575110"></a>

## UPCGDataViewToStringSettings::GatherOverridableParams

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGDataViewToStringElement.h, строка 37 · prototype

```
TArray<FPCGSettingsOverridableParam> UPCGDataViewToStringSettings::GatherOverridableParams() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565411)

<a id="sym-575111"></a>

## UPCGDataViewToStringSettings::FixingOverridableParamPropertyClass

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGDataViewToStringElement.h, строка 39 · prototype

```
void UPCGDataViewToStringSettings::FixingOverridableParamPropertyClass(FPCGSettingsOverridableParam & Param) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565412)

<a id="sym-575112"></a>

## FPCGDataViewToStringExecutionContext::GetExternalStructContainerForOverridableParam

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGDataViewToStringElement.h, строка 55 · prototype

```
FStructView FPCGDataViewToStringExecutionContext::GetExternalStructContainerForOverridableParam(const FPCGSettingsOverridableParam & InParam)
```

[Разбор связанной реализации](symbols-0566.md#sym-565413)

<a id="sym-575113"></a>

## FPCGDataViewToStringElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGDataViewToStringElement.h, строка 61 · prototype

```
bool FPCGDataViewToStringElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565414)

<a id="sym-575114"></a>

## FPCGDataViewToStringElement::GetDependenciesCrc

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGDataViewToStringElement.h, строка 62 · prototype

```
void FPCGDataViewToStringElement::GetDependenciesCrc(const FPCGGetDependenciesCrcParams & InParams,FPCGCrc & OutCrc) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565415)

<a id="sym-575115"></a>

## UPCGExportSelectedAttributesSettings::UPCGExportSelectedAttributesSettings

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGExportSelectedAttributes.h, строка 42 · prototype

```
UPCGExportSelectedAttributesSettings::UPCGExportSelectedAttributesSettings()
```

[Разбор связанной реализации](symbols-0566.md#sym-565421)

<a id="sym-575116"></a>

## UPCGExportSelectedAttributesSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGExportSelectedAttributes.h, строка 46 · function

```
FName UPCGExportSelectedAttributesSettings::GetDefaultNodeName() const
```

AST · строки 46–46

```
46 Возвращает FName(TEXT("PCGExportSelectedAttributes"))
```

<a id="sym-575117"></a>

## UPCGExportSelectedAttributesSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGExportSelectedAttributes.h, строка 47 · function

```
FText UPCGExportSelectedAttributesSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGExportSelectedAttributesElement", "NodeTitle", "Export Selected Attributes". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает NSLOCTEXT("PCGExportSelectedAttributesElement", "NodeTitle", "Export Selected Attributes")
```

<a id="sym-575118"></a>

## UPCGExportSelectedAttributesSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGExportSelectedAttributes.h, строка 48 · function

```
FText UPCGExportSelectedAttributesSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGExportSelectedAttributesElement", "NodeTooltip", "Exports selected attributes directly to a file in a specified format.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает NSLOCTEXT("PCGExportSelectedAttributesElement", "NodeTooltip", "Exports selected attributes directly to a file in a specified format.")
```

<a id="sym-575119"></a>

## UPCGExportSelectedAttributesSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGExportSelectedAttributes.h, строка 49 · function

```
EPCGSettingsType UPCGExportSelectedAttributesSettings::GetType() const
```

AST · строки 49–49

```
49 Возвращает EPCGSettingsType::InputOutput
```

<a id="sym-575120"></a>

## UPCGExportSelectedAttributesSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGExportSelectedAttributes.h, строка 52 · prototype

```
TArray<FPCGPinProperties> UPCGExportSelectedAttributesSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565422)

<a id="sym-575121"></a>

## UPCGExportSelectedAttributesSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGExportSelectedAttributes.h, строка 53 · prototype

```
TArray<FPCGPinProperties> UPCGExportSelectedAttributesSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565423)

<a id="sym-575122"></a>

## UPCGExportSelectedAttributesSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGExportSelectedAttributes.h, строка 56 · prototype

```
FPCGElementPtr UPCGExportSelectedAttributesSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565424)

<a id="sym-575123"></a>

## FPCGExportSelectedAttributesElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGExportSelectedAttributes.h, строка 94 · function

```
bool FPCGExportSelectedAttributesElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 94–94

```
94 Возвращает true
```

<a id="sym-575124"></a>

## FPCGExportSelectedAttributesElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGExportSelectedAttributes.h, строка 96 · function

```
bool FPCGExportSelectedAttributesElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–96

```
96 Возвращает false
```

<a id="sym-575125"></a>

## FPCGExportSelectedAttributesElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGExportSelectedAttributes.h, строка 99 · prototype

```
bool FPCGExportSelectedAttributesElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565425)

<a id="sym-575126"></a>

## FPCGExportSelectedAttributesElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGExportSelectedAttributes.h, строка 100 · function

```
bool FPCGExportSelectedAttributesElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–100

```
100 Возвращает true
```

<a id="sym-575127"></a>

## UPCGExternalDataSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGExternalData.h, строка 25 · function

```
EPCGSettingsType UPCGExternalDataSettings::GetType() const
```

AST · строки 25–25

```
25 Возвращает EPCGSettingsType::InputOutput
```

<a id="sym-575128"></a>

## UPCGExternalDataSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGExternalData.h, строка 29 · function

```
TArray<FPCGPinProperties> UPCGExternalDataSettings::InputPinProperties() const
```

AST · строки 29–29

```
29 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-575129"></a>

## UPCGExternalDataSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGExternalData.h, строка 30 · function

```
TArray<FPCGPinProperties> UPCGExternalDataSettings::OutputPinProperties() const
```

Возвращает результат DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает DefaultPointOutputPinProperties()
```

<a id="sym-575130"></a>

## FPCGExternalDataElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGExternalData.h, строка 42 · function

```
bool FPCGExternalDataElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-575131"></a>

## FPCGExternalDataElement::CreateContext

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGExternalData.h, строка 45 · prototype

```
UE_API FPCGContext * FPCGExternalDataElement::CreateContext()
```

[Разбор связанной реализации](symbols-0566.md#sym-565428)

<a id="sym-575132"></a>

## FPCGExternalDataElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGExternalData.h, строка 46 · prototype

```
UE_API bool FPCGExternalDataElement::PrepareDataInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565429)

<a id="sym-575133"></a>

## FPCGExternalDataElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGExternalData.h, строка 47 · prototype

```
UE_API bool FPCGExternalDataElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565430)

<a id="sym-575134"></a>

## FPCGExternalDataElement::PrepareLoad

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGExternalData.h, строка 49 · prototype

```
bool FPCGExternalDataElement::PrepareLoad(FPCGExternalDataContext * Context) const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-575135"></a>

## FPCGExternalDataElement::ExecuteLoad

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGExternalData.h, строка 50 · prototype

```
UE_API bool FPCGExternalDataElement::ExecuteLoad(FPCGExternalDataContext * Context) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565431)

<a id="sym-575136"></a>

## FPCGExternalDataElement::PostExecuteLoad

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGExternalData.h, строка 51 · function

```
bool FPCGExternalDataElement::PostExecuteLoad(FPCGExternalDataContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-575137"></a>

## FPCGExternalDataContext::FRowToPointAccessors::FRowToPointAccessors

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGExternalDataContext.h, строка 22 · prototype

```
FPCGExternalDataContext::FRowToPointAccessors::FRowToPointAccessors()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-575138"></a>

## FPCGExternalDataContext::FRowToPointAccessors::FRowToPointAccessors

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGExternalDataContext.h, строка 23 · prototype

```
FPCGExternalDataContext::FRowToPointAccessors::FRowToPointAccessors(const FRowToPointAccessors &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-575139"></a>

## FPCGExternalDataContext::FRowToPointAccessors::FRowToPointAccessors

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGExternalDataContext.h, строка 24 · prototype

```
FPCGExternalDataContext::FRowToPointAccessors::FRowToPointAccessors(FRowToPointAccessors &&)
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-575140"></a>

## FPCGExternalDataContext::FRowToPointAccessors::operator =

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGExternalDataContext.h, строка 25 · prototype

```
FRowToPointAccessors & FPCGExternalDataContext::FRowToPointAccessors::operator =(FRowToPointAccessors &&)
```

Явное объявление · строки 25–25

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-575141"></a>

## FPCGExternalDataContext::FRowToPointAccessors::operator =

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGExternalDataContext.h, строка 26 · prototype

```
FRowToPointAccessors & FPCGExternalDataContext::FRowToPointAccessors::operator =(const FRowToPointAccessors &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-575142"></a>

## FPCGExternalDataContext::FRowToPointAccessors::FRowToPointAccessors

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGExternalDataContext.h, строка 27 · function

```
FPCGExternalDataContext::FRowToPointAccessors::FRowToPointAccessors(TUniquePtr<const IPCGAttributeAccessor> InRow,TUniquePtr<IPCGAttributeAccessor> InPoint,const FPCGAttributePropertySelector & InSelector)
```

AST · строки 27–31

```
28 Инициализирует — : RowAccessor(MoveTemp(InRow)), PointAccessor(MoveTemp(InPoint))
30 Вызывает Selector.ImportFromOtherSelector(InSelector)
```

<a id="sym-575143"></a>

## FPCGGetAssetListElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGGetAssetList.h, строка 20 · function

```
bool FPCGGetAssetListElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-575144"></a>

## FPCGGetAssetListElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGGetAssetList.h, строка 21 · function

```
bool FPCGGetAssetListElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-575145"></a>

## FPCGGetAssetListElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGGetAssetList.h, строка 23 · prototype

```
bool FPCGGetAssetListElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565434)

<a id="sym-575146"></a>

## UPCGGetAssetListSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGGetAssetList.h, строка 34 · function

```
FName UPCGGetAssetListSettings::GetDefaultNodeName() const
```

AST · строки 34–34

```
34 Возвращает FName(TEXT("GetAssetList"))
```

<a id="sym-575147"></a>

## UPCGGetAssetListSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGGetAssetList.h, строка 35 · function

```
FText UPCGGetAssetListSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGetAssetListElement", "NodeTitle", "Get Asset List". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает NSLOCTEXT("PCGGetAssetListElement", "NodeTitle", "Get Asset List")
```

<a id="sym-575148"></a>

## UPCGGetAssetListSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGGetAssetList.h, строка 36 · function

```
FText UPCGGetAssetListSettings::GetNodeTooltipText() const
```

AST · строки 36–36

```
36 Возвращает NSLOCTEXT("PCGGetAssetListElement", "NodeTooltip", "Returns the list of asset, with options (class, bp generated class, etc.) from a source - collection or folder.")
```

<a id="sym-575149"></a>

## UPCGGetAssetListSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGGetAssetList.h, строка 37 · function

```
EPCGSettingsType UPCGGetAssetListSettings::GetType() const
```

AST · строки 37–37

```
37 Возвращает EPCGSettingsType::InputOutput
```

<a id="sym-575150"></a>

## UPCGGetAssetListSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGGetAssetList.h, строка 41 · function

```
TArray<FPCGPinProperties> UPCGGetAssetListSettings::InputPinProperties() const
```

AST · строки 41–41

```
41 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-575151"></a>

## UPCGGetAssetListSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGGetAssetList.h, строка 42 · prototype

```
TArray<FPCGPinProperties> UPCGGetAssetListSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565433)

<a id="sym-575152"></a>

## UPCGGetAssetListSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGGetAssetList.h, строка 44 · function

```
FPCGElementPtr UPCGGetAssetListSettings::CreateElement() const
```

AST · строки 44–44

```
44 Возвращает MakeShared<FPCGGetAssetListElement>()
```

<a id="sym-575153"></a>

## UPCGLoadDataAssetSettings::UPCGLoadDataAssetSettings

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGLoadAssetElement.h, строка 22 · prototype

```
UPCGLoadDataAssetSettings::UPCGLoadDataAssetSettings()
```

[Разбор связанной реализации](symbols-0566.md#sym-565436)

<a id="sym-575154"></a>

## UPCGLoadDataAssetSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGLoadAssetElement.h, строка 25 · prototype

```
void UPCGLoadDataAssetSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0566.md#sym-565437)

Комментарий исходника

```
~UObject interface implementation
```

<a id="sym-575155"></a>

## UPCGLoadDataAssetSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGLoadAssetElement.h, строка 27 · prototype

```
void UPCGLoadDataAssetSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0566.md#sym-565439)

<a id="sym-575156"></a>

## UPCGLoadDataAssetSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGLoadAssetElement.h, строка 33 · function

```
FName UPCGLoadDataAssetSettings::GetDefaultNodeName() const
```

AST · строки 33–33

```
33 Возвращает FName(TEXT("PCGLoadDataAsset"))
```

<a id="sym-575157"></a>

## UPCGLoadDataAssetSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGLoadAssetElement.h, строка 34 · function

```
FText UPCGLoadDataAssetSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGLoadDataAssetSettings", "NodeTitle", "Load PCG Data Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает NSLOCTEXT("PCGLoadDataAssetSettings", "NodeTitle", "Load PCG Data Asset")
```

<a id="sym-575158"></a>

## UPCGLoadDataAssetSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGLoadAssetElement.h, строка 35 · function

```
FText UPCGLoadDataAssetSettings::GetNodeTooltipText() const
```

AST · строки 35–35

```
35 Возвращает AssetDescription
```

<a id="sym-575159"></a>

## UPCGLoadDataAssetSettings::GetNodeTitleColor

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGLoadAssetElement.h, строка 36 · function

```
FLinearColor UPCGLoadDataAssetSettings::GetNodeTitleColor() const
```

AST · строки 36–36

```
36 Возвращает AssetColor
```

<a id="sym-575160"></a>

## UPCGLoadDataAssetSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGLoadAssetElement.h, строка 37 · function

```
EPCGSettingsType UPCGLoadDataAssetSettings::GetType() const
```

AST · строки 37–37

```
37 Возвращает EPCGSettingsType::InputOutput
```

<a id="sym-575161"></a>

## UPCGLoadDataAssetSettings::GetStaticTrackedKeys

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGLoadAssetElement.h, строка 38 · prototype

```
void UPCGLoadDataAssetSettings::GetStaticTrackedKeys(FPCGSelectionKeyToSettingsMap & OutKeysToSettings,TArray<TObjectPtr<const UPCGGraph>> & OutVisitedGraphs) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565438)

<a id="sym-575162"></a>

## UPCGLoadDataAssetSettings::CanDynamicallyTrackKeys

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGLoadAssetElement.h, строка 39 · function

```
bool UPCGLoadDataAssetSettings::CanDynamicallyTrackKeys() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-575163"></a>

## UPCGLoadDataAssetSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGLoadAssetElement.h, строка 42 · function

```
bool UPCGLoadDataAssetSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-575164"></a>

## UPCGLoadDataAssetSettings::HasFlippedTitleLines

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGLoadAssetElement.h, строка 43 · function

```
bool UPCGLoadDataAssetSettings::HasFlippedTitleLines() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-575165"></a>

## UPCGLoadDataAssetSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGLoadAssetElement.h, строка 44 · prototype

```
FString UPCGLoadDataAssetSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565443)

<a id="sym-575166"></a>

## UPCGLoadDataAssetSettings::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGLoadAssetElement.h, строка 45 · prototype

```
FPCGDataTypeIdentifier UPCGLoadDataAssetSettings::GetCurrentPinTypesID(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565444)

<a id="sym-575167"></a>

## UPCGLoadDataAssetSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGLoadAssetElement.h, строка 48 · prototype

```
FPCGElementPtr UPCGLoadDataAssetSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565441)

<a id="sym-575168"></a>

## UPCGLoadDataAssetSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGLoadAssetElement.h, строка 50 · prototype

```
EPCGChangeType UPCGLoadDataAssetSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565440)

<a id="sym-575169"></a>

## UPCGLoadDataAssetSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGLoadAssetElement.h, строка 54 · prototype

```
TArray<FPCGPinProperties> UPCGLoadDataAssetSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565442)

<a id="sym-575170"></a>

## UPCGLoadDataAssetSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGLoadAssetElement.h, строка 55 · function

```
TArray<FPCGPinProperties> UPCGLoadDataAssetSettings::OutputPinProperties() const
```

AST · строки 55–55

```
55 Возвращает Pins
```

<a id="sym-575171"></a>

## UPCGLoadDataAssetSettings::SetFromAsset

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGLoadAssetElement.h, строка 59 · prototype

```
void UPCGLoadDataAssetSettings::SetFromAsset(const FAssetData & InAsset)
```

[Разбор связанной реализации](symbols-0566.md#sym-565445)

<a id="sym-575172"></a>

## UPCGLoadDataAssetSettings::UpdateFromData

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGLoadAssetElement.h, строка 60 · prototype

```
void UPCGLoadDataAssetSettings::UpdateFromData(bool bShouldLoadAsset=true)
```

[Разбор связанной реализации](symbols-0566.md#sym-565446)

<a id="sym-575173"></a>

## UPCGLoadDataAssetSettings::OnPreObjectSaved

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGLoadAssetElement.h, строка 63 · prototype

```
void UPCGLoadDataAssetSettings::OnPreObjectSaved(UObject * Object,FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-0566.md#sym-565447)

<a id="sym-575174"></a>

## FPCGLoadDataAssetElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGLoadAssetElement.h, строка 134 · function

```
bool FPCGLoadDataAssetElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 134–134

```
134 Возвращает true
```

<a id="sym-575175"></a>

## FPCGLoadDataAssetElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGLoadAssetElement.h, строка 137 · prototype

```
bool FPCGLoadDataAssetElement::PrepareDataInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565448)

<a id="sym-575176"></a>

## FPCGLoadDataAssetElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGLoadAssetElement.h, строка 138 · prototype

```
bool FPCGLoadDataAssetElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565451)

<a id="sym-575177"></a>

## FPCGLoadDataAssetChangeTracker::FPCGLoadDataAssetChangeTracker

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGLoadAssetElement.h, строка 147 · prototype

```
FPCGLoadDataAssetChangeTracker::FPCGLoadDataAssetChangeTracker()
```

[Разбор связанной реализации](symbols-0566.md#sym-565453)

<a id="sym-575178"></a>

## FPCGLoadDataAssetChangeTracker::~FPCGLoadDataAssetChangeTracker

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGLoadAssetElement.h, строка 148 · prototype

```
FPCGLoadDataAssetChangeTracker::~FPCGLoadDataAssetChangeTracker()
```

[Разбор связанной реализации](symbols-0566.md#sym-565454)

<a id="sym-575179"></a>

## FPCGLoadDataAssetChangeTracker::OnPreObjectSaved

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGLoadAssetElement.h, строка 150 · prototype

```
void FPCGLoadDataAssetChangeTracker::OnPreObjectSaved(UObject * InObject,FObjectPreSaveContext InSaveContext)
```

[Разбор связанной реализации](symbols-0566.md#sym-565455)

<a id="sym-575180"></a>

## UPCGDataCollectionExporter::ExportAsset

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveAssetElement.h, строка 22 · prototype

```
bool UPCGDataCollectionExporter::ExportAsset(const FString & PackageName,UPCGDataAsset * Asset)
```

[Разбор связанной реализации](symbols-0566.md#sym-565456)

Комментарий исходника

```
~Begin UPCGAssetExporter interface
```

<a id="sym-575181"></a>

## UPCGDataCollectionExporter::UpdateAsset

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveAssetElement.h, строка 23 · prototype

```
UPackage * UPCGDataCollectionExporter::UpdateAsset(const FAssetData & PCGAsset)
```

[Разбор связанной реализации](symbols-0566.md#sym-565457)

<a id="sym-575182"></a>

## UPCGDataCollectionExporter::ShouldSave

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveAssetElement.h, строка 28 · prototype

```
bool UPCGDataCollectionExporter::ShouldSave(const UPCGDataAsset * Asset)
```

[Разбор связанной реализации](symbols-0566.md#sym-565458)

Комментарий исходника

```
@todo_pcg: Should it be a base class function?
```

<a id="sym-575183"></a>

## UPCGSaveDataAssetSettings::UPCGSaveDataAssetSettings

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveAssetElement.h, строка 49 · prototype

```
UPCGSaveDataAssetSettings::UPCGSaveDataAssetSettings()
```

[Разбор связанной реализации](symbols-0566.md#sym-565459)

<a id="sym-575184"></a>

## UPCGSaveDataAssetSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveAssetElement.h, строка 53 · function

```
FName UPCGSaveDataAssetSettings::GetDefaultNodeName() const
```

AST · строки 53–53

```
53 Возвращает FName(TEXT("PCGSaveDataAsset"))
```

<a id="sym-575185"></a>

## UPCGSaveDataAssetSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveAssetElement.h, строка 54 · function

```
FText UPCGSaveDataAssetSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGSaveDataAssetElement", "NodeTitle", "Save PCG Data Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает NSLOCTEXT("PCGSaveDataAssetElement", "NodeTitle", "Save PCG Data Asset")
```

<a id="sym-575186"></a>

## UPCGSaveDataAssetSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveAssetElement.h, строка 55 · function

```
FText UPCGSaveDataAssetSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGSaveDataAssetElement", "NodeTooltip", "Exports the input data to a PCG Data Asset.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает NSLOCTEXT("PCGSaveDataAssetElement", "NodeTooltip", "Exports the input data to a PCG Data Asset.")
```

<a id="sym-575187"></a>

## UPCGSaveDataAssetSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveAssetElement.h, строка 56 · function

```
EPCGSettingsType UPCGSaveDataAssetSettings::GetType() const
```

AST · строки 56–56

```
56 Возвращает EPCGSettingsType::InputOutput
```

<a id="sym-575188"></a>

## UPCGSaveDataAssetSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveAssetElement.h, строка 59 · function

```
TArray<FPCGPinProperties> UPCGSaveDataAssetSettings::InputPinProperties() const
```

AST · строки 59–59

```
59 Возвращает Pins
```

<a id="sym-575189"></a>

## UPCGSaveDataAssetSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveAssetElement.h, строка 60 · prototype

```
TArray<FPCGPinProperties> UPCGSaveDataAssetSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565460)

<a id="sym-575190"></a>

## UPCGSaveDataAssetSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveAssetElement.h, строка 63 · prototype

```
FPCGElementPtr UPCGSaveDataAssetSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565461)

<a id="sym-575191"></a>

## FPCGSaveDataAssetElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveAssetElement.h, строка 86 · function

```
bool FPCGSaveDataAssetElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 86–86

```
86 Возвращает true
```

<a id="sym-575192"></a>

## FPCGSaveDataAssetElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveAssetElement.h, строка 87 · function

```
bool FPCGSaveDataAssetElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 87–87

```
87 Возвращает false
```

<a id="sym-575193"></a>

## FPCGSaveDataAssetElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveAssetElement.h, строка 90 · prototype

```
bool FPCGSaveDataAssetElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565462)

<a id="sym-575194"></a>

## FPCGSaveDataAssetElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveAssetElement.h, строка 91 · function

```
bool FPCGSaveDataAssetElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–91

```
91 Возвращает true
```

<a id="sym-575195"></a>

## UPCGSaveDataViewSettings::UPCGSaveDataViewSettings

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveDataViewElement.h, строка 21 · prototype

```
UPCGSaveDataViewSettings::UPCGSaveDataViewSettings()
```

[Разбор связанной реализации](symbols-0566.md#sym-565464)

<a id="sym-575196"></a>

## UPCGSaveDataViewSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveDataViewElement.h, строка 25 · function

```
FName UPCGSaveDataViewSettings::GetDefaultNodeName() const
```

AST · строки 25–25

```
25 Возвращает FName(TEXT("PCGSaveDataView"))
```

<a id="sym-575197"></a>

## UPCGSaveDataViewSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveDataViewElement.h, строка 26 · function

```
FText UPCGSaveDataViewSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGSaveDataViewElement", "NodeTitle", "Save Data View". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает NSLOCTEXT("PCGSaveDataViewElement", "NodeTitle", "Save Data View")
```

<a id="sym-575198"></a>

## UPCGSaveDataViewSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveDataViewElement.h, строка 27 · function

```
FText UPCGSaveDataViewSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGSaveDataViewElement", "NodeTooltip", "Export the Data View selection to a selected file.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает NSLOCTEXT("PCGSaveDataViewElement", "NodeTooltip", "Export the Data View selection to a selected file.")
```

<a id="sym-575199"></a>

## UPCGSaveDataViewSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveDataViewElement.h, строка 28 · function

```
EPCGSettingsType UPCGSaveDataViewSettings::GetType() const
```

AST · строки 28–28

```
28 Возвращает EPCGSettingsType::InputOutput
```

<a id="sym-575200"></a>

## UPCGSaveDataViewSettings::IsEditorOnly

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveDataViewElement.h, строка 29 · function

```
bool UPCGSaveDataViewSettings::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-575201"></a>

## UPCGSaveDataViewSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveDataViewElement.h, строка 30 · prototype

```
EPCGChangeType UPCGSaveDataViewSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565465)

<a id="sym-575202"></a>

## UPCGSaveDataViewSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveDataViewElement.h, строка 31 · prototype

```
void UPCGSaveDataViewSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0566.md#sym-565466)

<a id="sym-575203"></a>

## UPCGSaveDataViewSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveDataViewElement.h, строка 35 · prototype

```
TArray<FPCGPinProperties> UPCGSaveDataViewSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565467)

<a id="sym-575204"></a>

## UPCGSaveDataViewSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveDataViewElement.h, строка 36 · prototype

```
TArray<FPCGPinProperties> UPCGSaveDataViewSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565468)

<a id="sym-575205"></a>

## UPCGSaveDataViewSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveDataViewElement.h, строка 38 · prototype

```
FPCGElementPtr UPCGSaveDataViewSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565469)

<a id="sym-575206"></a>

## UPCGSaveDataViewSettings::GatherOverridableParams

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveDataViewElement.h, строка 40 · prototype

```
TArray<FPCGSettingsOverridableParam> UPCGSaveDataViewSettings::GatherOverridableParams() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565470)

<a id="sym-575207"></a>

## UPCGSaveDataViewSettings::FixingOverridableParamPropertyClass

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveDataViewElement.h, строка 42 · prototype

```
void UPCGSaveDataViewSettings::FixingOverridableParamPropertyClass(FPCGSettingsOverridableParam & Param) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565471)

<a id="sym-575208"></a>

## FPCGSaveDataViewExecutionContext::GetExternalStructContainerForOverridableParam

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveDataViewElement.h, строка 70 · prototype

```
FStructView FPCGSaveDataViewExecutionContext::GetExternalStructContainerForOverridableParam(const FPCGSettingsOverridableParam & InParam)
```

[Разбор связанной реализации](symbols-0566.md#sym-565472)

<a id="sym-575209"></a>

## FPCGSaveDataViewElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveDataViewElement.h, строка 76 · function

```
bool FPCGSaveDataViewElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 76–76

```
76 Возвращает true
```

<a id="sym-575210"></a>

## FPCGSaveDataViewElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveDataViewElement.h, строка 78 · function

```
bool FPCGSaveDataViewElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 78–78

```
78 Возвращает false
```

<a id="sym-575211"></a>

## FPCGSaveDataViewElement::CreateContext

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveDataViewElement.h, строка 81 · prototype

```
FPCGContext * FPCGSaveDataViewElement::CreateContext()
```

[Разбор связанной реализации](symbols-0566.md#sym-565473)

<a id="sym-575212"></a>

## FPCGSaveDataViewElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/IO/PCGSaveDataViewElement.h, строка 82 · prototype

```
bool FPCGSaveDataViewElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565474)

<a id="sym-575213"></a>

## UPCGWaitLandscapeReadySettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Landscape/PCGWaitLandscapeReady.h, строка 22 · function

```
FName UPCGWaitLandscapeReadySettings::GetDefaultNodeName() const
```

AST · строки 22–22

```
22 Возвращает FName(TEXT("WaitUntilLandscapeReady"))
```

<a id="sym-575214"></a>

## UPCGWaitLandscapeReadySettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Landscape/PCGWaitLandscapeReady.h, строка 23 · function

```
FText UPCGWaitLandscapeReadySettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGWaitLandscapeReadySettings", "NodeTitle", "Wait Until Landscape Is Ready". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает NSLOCTEXT("PCGWaitLandscapeReadySettings", "NodeTitle", "Wait Until Landscape Is Ready")
```

<a id="sym-575215"></a>

## UPCGWaitLandscapeReadySettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/Landscape/PCGWaitLandscapeReady.h, строка 24 · function

```
FText UPCGWaitLandscapeReadySettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGWaitLandscapeReadySettings", "NodeTooltip", "Waits until landscape is ready, then passes data downstream.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает NSLOCTEXT("PCGWaitLandscapeReadySettings", "NodeTooltip", "Waits until landscape is ready, then passes data downstream.")
```

<a id="sym-575216"></a>

## UPCGWaitLandscapeReadySettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/Landscape/PCGWaitLandscapeReady.h, строка 25 · function

```
EPCGSettingsType UPCGWaitLandscapeReadySettings::GetType() const
```

AST · строки 25–25

```
25 Возвращает EPCGSettingsType::Generic
```

<a id="sym-575217"></a>

## UPCGWaitLandscapeReadySettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/Landscape/PCGWaitLandscapeReady.h, строка 28 · function

```
bool UPCGWaitLandscapeReadySettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-575218"></a>

## UPCGWaitLandscapeReadySettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Landscape/PCGWaitLandscapeReady.h, строка 31 · prototype

```
TArray<FPCGPinProperties> UPCGWaitLandscapeReadySettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565475)

<a id="sym-575219"></a>

## UPCGWaitLandscapeReadySettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Landscape/PCGWaitLandscapeReady.h, строка 32 · prototype

```
TArray<FPCGPinProperties> UPCGWaitLandscapeReadySettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565476)

<a id="sym-575220"></a>

## UPCGWaitLandscapeReadySettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Landscape/PCGWaitLandscapeReady.h, строка 33 · prototype

```
FPCGElementPtr UPCGWaitLandscapeReadySettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565477)

<a id="sym-575221"></a>

## FPCGWaitLandscapeReadyElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/Landscape/PCGWaitLandscapeReady.h, строка 47 · function

```
bool FPCGWaitLandscapeReadyElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-575222"></a>

## FPCGWaitLandscapeReadyElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/Landscape/PCGWaitLandscapeReady.h, строка 48 · function

```
bool FPCGWaitLandscapeReadyElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–48

```
48 Возвращает false
```

<a id="sym-575223"></a>

## FPCGWaitLandscapeReadyElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/Landscape/PCGWaitLandscapeReady.h, строка 51 · prototype

```
bool FPCGWaitLandscapeReadyElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565478)

<a id="sym-575224"></a>

## FPCGWaitLandscapeReadyElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/Landscape/PCGWaitLandscapeReady.h, строка 52 · function

```
bool FPCGWaitLandscapeReadyElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-575225"></a>

## UPCGAttributeCastSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGAttributeCast.h, строка 33 · function

```
FName UPCGAttributeCastSettings::GetDefaultNodeName() const
```

Возвращает результат FName с аргументами "AttributeCast". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает FName("AttributeCast")
```

<a id="sym-575226"></a>

## UPCGAttributeCastSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGAttributeCast.h, строка 34 · function

```
FText UPCGAttributeCastSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGAttributeCastElement", "NodeTitle", "Attribute Cast". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает NSLOCTEXT("PCGAttributeCastElement", "NodeTitle", "Attribute Cast")
```

<a id="sym-575227"></a>

## UPCGAttributeCastSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGAttributeCast.h, строка 35 · function

```
EPCGSettingsType UPCGAttributeCastSettings::GetType() const
```

AST · строки 35–35

```
35 Возвращает EPCGSettingsType::Metadata
```

<a id="sym-575228"></a>

## UPCGAttributeCastSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGAttributeCast.h, строка 36 · prototype

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGAttributeCastSettings::GetPreconfiguredInfo() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565486)

<a id="sym-575229"></a>

## UPCGAttributeCastSettings::OnlyExposePreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGAttributeCast.h, строка 37 · function

```
bool UPCGAttributeCastSettings::OnlyExposePreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-575230"></a>

## UPCGAttributeCastSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGAttributeCast.h, строка 39 · function

```
bool UPCGAttributeCastSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-575231"></a>

## UPCGAttributeCastSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGAttributeCast.h, строка 40 · prototype

```
FString UPCGAttributeCastSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565487)

<a id="sym-575232"></a>

## UPCGAttributeCastSettings::AdditionalTaskName

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGAttributeCast.h, строка 41 · prototype

```
FName UPCGAttributeCastSettings::AdditionalTaskName() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565488)

<a id="sym-575233"></a>

## UPCGAttributeCastSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGAttributeCast.h, строка 42 · prototype

```
void UPCGAttributeCastSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfiguredInfo)
```

[Разбор связанной реализации](symbols-0566.md#sym-565489)

<a id="sym-575234"></a>

## UPCGAttributeCastSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGAttributeCast.h, строка 43 · prototype

```
FPCGElementPtr UPCGAttributeCastSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565485)

<a id="sym-575235"></a>

## UPCGAttributeCastSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGAttributeCast.h, строка 46 · prototype

```
TArray<FPCGPinProperties> UPCGAttributeCastSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565484)

<a id="sym-575236"></a>

## FPCGAttributeCastElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGAttributeCast.h, строка 53 · prototype

```
bool FPCGAttributeCastElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565490)

<a id="sym-575237"></a>

## FPCGAttributeCastElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGAttributeCast.h, строка 54 · function

```
EPCGElementExecutionLoopMode FPCGAttributeCastElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 54–54

```
54 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-575238"></a>

## FPCGAttributeCastElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGAttributeCast.h, строка 55 · function

```
bool FPCGAttributeCastElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-575239"></a>

## UPCGAttributeRemapSettings::UPCGAttributeRemapSettings

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGAttributeRemap.h, строка 32 · prototype

```
UPCGAttributeRemapSettings::UPCGAttributeRemapSettings()
```

[Разбор связанной реализации](symbols-0567.md#sym-566359)

<a id="sym-575240"></a>

## UPCGAttributeRemapSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGAttributeRemap.h, строка 36 · prototype

```
FName UPCGAttributeRemapSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566360)

<a id="sym-575241"></a>

## UPCGAttributeRemapSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGAttributeRemap.h, строка 37 · prototype

```
FText UPCGAttributeRemapSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566361)

<a id="sym-575242"></a>

## UPCGAttributeRemapSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGAttributeRemap.h, строка 38 · prototype

```
FText UPCGAttributeRemapSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566362)

<a id="sym-575243"></a>

## UPCGAttributeRemapSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGAttributeRemap.h, строка 39 · prototype

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGAttributeRemapSettings::GetPreconfiguredInfo() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566363)

<a id="sym-575244"></a>

## UPCGAttributeRemapSettings::GroupPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGAttributeRemap.h, строка 40 · function

```
bool UPCGAttributeRemapSettings::GroupPreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–40

```
40 Возвращает false
```

<a id="sym-575245"></a>

## UPCGAttributeRemapSettings::HasFlippedTitleLines

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGAttributeRemap.h, строка 41 · function

```
bool UPCGAttributeRemapSettings::HasFlippedTitleLines() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-575246"></a>

## UPCGAttributeRemapSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGAttributeRemap.h, строка 44 · prototype

```
FString UPCGAttributeRemapSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566364)

<a id="sym-575247"></a>

## UPCGAttributeRemapSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGAttributeRemap.h, строка 45 · prototype

```
void UPCGAttributeRemapSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfigureInfo)
```

[Разбор связанной реализации](symbols-0567.md#sym-566365)

<a id="sym-575248"></a>

## UPCGAttributeRemapSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGAttributeRemap.h, строка 48 · prototype

```
FPCGElementPtr UPCGAttributeRemapSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566368)

<a id="sym-575249"></a>

## UPCGAttributeRemapSettings::GetInputSource

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGAttributeRemap.h, строка 53 · prototype

```
FPCGAttributePropertyInputSelector UPCGAttributeRemapSettings::GetInputSource(uint32 Index) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566366)

Комментарий исходника

```
~Begin UPCGMetadataSettingsBase interface
```

<a id="sym-575250"></a>

## UPCGAttributeRemapSettings::IsSupportedInputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGAttributeRemap.h, строка 54 · prototype

```
bool UPCGAttributeRemapSettings::IsSupportedInputType(uint16 TypeId,uint32 InputIndex,bool & bHasSpecialRequirement) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566367)

<a id="sym-575251"></a>

## UPCGAttributeRemapSettings::GetPinInitialDefaultValueType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGAttributeRemap.h, строка 58 · function

```
EPCGMetadataTypes UPCGAttributeRemapSettings::GetPinInitialDefaultValueType(FName PinLabel) const
```

AST · строки 58–58

```
58 Возвращает EPCGMetadataTypes::Double
```

<a id="sym-575252"></a>

## FPCGAttributeRemapElement::DoOperation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGAttributeRemap.h, строка 101 · prototype

```
bool FPCGAttributeRemapElement::DoOperation(PCGMetadataOps::FOperationData & OperationData) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566369)

<a id="sym-575253"></a>

## UPCGDataAttributesAndTagsSettingsBase::GetType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGDataAttributesAndTags.h, строка 17 · function

```
EPCGSettingsType UPCGDataAttributesAndTagsSettingsBase::GetType() const
```

AST · строки 17–17

```
17 Возвращает EPCGSettingsType::Generic
```

<a id="sym-575254"></a>

## UPCGDataAttributesAndTagsSettingsBase::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGDataAttributesAndTags.h, строка 20 · function

```
bool UPCGDataAttributesAndTagsSettingsBase::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-575255"></a>

## UPCGDataAttributesAndTagsSettingsBase::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGDataAttributesAndTags.h, строка 23 · prototype

```
TArray<FPCGPinProperties> UPCGDataAttributesAndTagsSettingsBase::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565527)

<a id="sym-575256"></a>

## UPCGDataAttributesAndTagsSettingsBase::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGDataAttributesAndTags.h, строка 24 · prototype

```
TArray<FPCGPinProperties> UPCGDataAttributesAndTagsSettingsBase::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565528)

<a id="sym-575257"></a>

## UPCGDataAttributesToTagsSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGDataAttributesAndTags.h, строка 45 · prototype

```
FName UPCGDataAttributesToTagsSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565529)

<a id="sym-575258"></a>

## UPCGDataAttributesToTagsSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGDataAttributesAndTags.h, строка 46 · prototype

```
FText UPCGDataAttributesToTagsSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565530)

<a id="sym-575259"></a>

## UPCGDataAttributesToTagsSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGDataAttributesAndTags.h, строка 47 · prototype

```
FText UPCGDataAttributesToTagsSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565531)

<a id="sym-575260"></a>

## UPCGDataAttributesToTagsSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGDataAttributesAndTags.h, строка 50 · prototype

```
FPCGElementPtr UPCGDataAttributesToTagsSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565532)

<a id="sym-575261"></a>

## UPCGTagsToDataAttributesSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGDataAttributesAndTags.h, строка 73 · prototype

```
FName UPCGTagsToDataAttributesSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565533)

<a id="sym-575262"></a>

## UPCGTagsToDataAttributesSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGDataAttributesAndTags.h, строка 74 · prototype

```
FText UPCGTagsToDataAttributesSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565534)

<a id="sym-575263"></a>

## UPCGTagsToDataAttributesSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGDataAttributesAndTags.h, строка 75 · prototype

```
FText UPCGTagsToDataAttributesSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565535)

<a id="sym-575264"></a>

## UPCGTagsToDataAttributesSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGDataAttributesAndTags.h, строка 78 · prototype

```
FPCGElementPtr UPCGTagsToDataAttributesSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565536)

<a id="sym-575265"></a>

## FPCGDataAttributesToTagsElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGDataAttributesAndTags.h, строка 84 · prototype

```
bool FPCGDataAttributesToTagsElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565537)

<a id="sym-575266"></a>

## FPCGDataAttributesToTagsElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGDataAttributesAndTags.h, строка 85 · function

```
bool FPCGDataAttributesToTagsElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 85–85

```
85 Возвращает true
```

<a id="sym-575267"></a>

## FPCGDataAttributesToTagsElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGDataAttributesAndTags.h, строка 86 · function

```
EPCGElementExecutionLoopMode FPCGDataAttributesToTagsElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 86–86

```
86 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-575268"></a>

## FPCGTagsToDataAttributesElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGDataAttributesAndTags.h, строка 92 · prototype

```
bool FPCGTagsToDataAttributesElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565539)

<a id="sym-575269"></a>

## FPCGTagsToDataAttributesElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGDataAttributesAndTags.h, строка 93 · function

```
bool FPCGTagsToDataAttributesElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 93–93

```
93 Возвращает true
```

<a id="sym-575270"></a>

## FPCGTagsToDataAttributesElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGDataAttributesAndTags.h, строка 94 · function

```
EPCGElementExecutionLoopMode FPCGTagsToDataAttributesElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 94–94

```
94 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-575271"></a>

## PCGExtractAttribute::ExtractAttribute

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGExtractAttribute.h, строка 58 · prototype

```
void PCGExtractAttribute::ExtractAttribute(const FExtractAttributeParams & Params)
```

Комментарий исходника

```
Go through all inputs from the context input data, and try to extract an attribute at the provided index into a new Attribute Set.
Input are read from the context and output is written in the context too.
```

<a id="sym-575272"></a>

## UPCGExtractAttributeSettings::UPCGExtractAttributeSettings

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGExtractAttribute.h, строка 71 · prototype

```
UPCGExtractAttributeSettings::UPCGExtractAttributeSettings()
```

[Разбор связанной реализации](symbols-0566.md#sym-565542)

<a id="sym-575273"></a>

## UPCGExtractAttributeSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGExtractAttribute.h, строка 75 · prototype

```
FName UPCGExtractAttributeSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565543)

<a id="sym-575274"></a>

## UPCGExtractAttributeSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGExtractAttribute.h, строка 76 · prototype

```
FText UPCGExtractAttributeSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565544)

<a id="sym-575275"></a>

## UPCGExtractAttributeSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGExtractAttribute.h, строка 77 · prototype

```
FText UPCGExtractAttributeSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565545)

<a id="sym-575276"></a>

## UPCGExtractAttributeSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGExtractAttribute.h, строка 78 · function

```
EPCGSettingsType UPCGExtractAttributeSettings::GetType() const
```

AST · строки 78–78

```
78 Возвращает EPCGSettingsType::Metadata
```

<a id="sym-575277"></a>

## UPCGExtractAttributeSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGExtractAttribute.h, строка 80 · prototype

```
FString UPCGExtractAttributeSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565546)

<a id="sym-575278"></a>

## UPCGExtractAttributeSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGExtractAttribute.h, строка 83 · prototype

```
TArray<FPCGPinProperties> UPCGExtractAttributeSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565548)

<a id="sym-575279"></a>

## UPCGExtractAttributeSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGExtractAttribute.h, строка 84 · prototype

```
TArray<FPCGPinProperties> UPCGExtractAttributeSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565549)

<a id="sym-575280"></a>

## UPCGExtractAttributeSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGExtractAttribute.h, строка 85 · prototype

```
FPCGElementPtr UPCGExtractAttributeSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565547)

<a id="sym-575281"></a>

## FPCGExtractAttributeElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGExtractAttribute.h, строка 106 · prototype

```
bool FPCGExtractAttributeElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565550)

<a id="sym-575282"></a>

## FPCGExtractAttributeElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGExtractAttribute.h, строка 107 · function

```
bool FPCGExtractAttributeElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 107–107

```
107 Возвращает true
```

<a id="sym-575283"></a>

## FPCGExtractAttributeElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGExtractAttribute.h, строка 108 · function

```
EPCGElementExecutionLoopMode FPCGExtractAttributeElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 108–108

```
108 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-575284"></a>

## PCGExtractMemberFromStruct::ExtractMemberFromStruct

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGExtractMemberFromStruct.h, строка 55 · prototype

```
void PCGExtractMemberFromStruct::ExtractMemberFromStruct(const FExtractMemberFromStructParams & Params)
```

Комментарий исходника

```
Go through all inputs from the context input data, and try to extract a struct member into a new attribute on a duplicated input data.
Input are read from the context and output is written in the context too.
```

<a id="sym-575285"></a>

## UPCGExtractMemberFromStructSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGExtractMemberFromStruct.h, строка 70 · prototype

```
FName UPCGExtractMemberFromStructSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565555)

<a id="sym-575286"></a>

## UPCGExtractMemberFromStructSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGExtractMemberFromStruct.h, строка 71 · prototype

```
FText UPCGExtractMemberFromStructSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565556)

<a id="sym-575287"></a>

## UPCGExtractMemberFromStructSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGExtractMemberFromStruct.h, строка 72 · prototype

```
FText UPCGExtractMemberFromStructSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565557)

<a id="sym-575288"></a>

## UPCGExtractMemberFromStructSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGExtractMemberFromStruct.h, строка 73 · function

```
EPCGSettingsType UPCGExtractMemberFromStructSettings::GetType() const
```

AST · строки 73–73

```
73 Возвращает EPCGSettingsType::Metadata
```

<a id="sym-575289"></a>

## UPCGExtractMemberFromStructSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGExtractMemberFromStruct.h, строка 75 · function

```
bool UPCGExtractMemberFromStructSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–75

```
75 Возвращает true
```

<a id="sym-575290"></a>

## UPCGExtractMemberFromStructSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGExtractMemberFromStruct.h, строка 76 · prototype

```
FString UPCGExtractMemberFromStructSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565558)

<a id="sym-575291"></a>

## UPCGExtractMemberFromStructSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGExtractMemberFromStruct.h, строка 79 · prototype

```
TArray<FPCGPinProperties> UPCGExtractMemberFromStructSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565560)

<a id="sym-575292"></a>

## UPCGExtractMemberFromStructSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGExtractMemberFromStruct.h, строка 80 · prototype

```
TArray<FPCGPinProperties> UPCGExtractMemberFromStructSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565561)

<a id="sym-575293"></a>

## UPCGExtractMemberFromStructSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGExtractMemberFromStruct.h, строка 81 · prototype

```
FPCGElementPtr UPCGExtractMemberFromStructSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565559)

<a id="sym-575294"></a>

## FPCGExtractMemberFromStructElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGExtractMemberFromStruct.h, строка 104 · prototype

```
bool FPCGExtractMemberFromStructElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565562)

<a id="sym-575295"></a>

## FPCGExtractMemberFromStructElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGExtractMemberFromStruct.h, строка 105 · function

```
bool FPCGExtractMemberFromStructElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 105–105

```
105 Возвращает true
```

<a id="sym-575296"></a>

## FPCGExtractMemberFromStructElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGExtractMemberFromStruct.h, строка 106 · function

```
EPCGElementExecutionLoopMode FPCGExtractMemberFromStructElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 106–106

```
106 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-575297"></a>

## UPCGHashAttributeSettings::GetInputSource

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGHashAttribute.h, строка 18 · prototype

```
FPCGAttributePropertyInputSelector UPCGHashAttributeSettings::GetInputSource(uint32 Index) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565563)

Комментарий исходника

```
~Begin UPCGMetadataSettingsBase
```

<a id="sym-575298"></a>

## UPCGHashAttributeSettings::GetInputPinLabel

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGHashAttribute.h, строка 20 · function

```
FName UPCGHashAttributeSettings::GetInputPinLabel(uint32 Index) const
```

AST · строки 20–20

```
20 Возвращает PCGPinConstants::DefaultInputLabel
```

<a id="sym-575299"></a>

## UPCGHashAttributeSettings::IsSupportedInputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGHashAttribute.h, строка 21 · function

```
bool UPCGHashAttributeSettings::IsSupportedInputType(uint16 TypeId,uint32 InputIndex,bool & bHasSpecialRequirement) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-575300"></a>

## UPCGHashAttributeSettings::GetOperandNum

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGHashAttribute.h, строка 22 · function

```
uint32 UPCGHashAttributeSettings::GetOperandNum() const
```

AST · строки 22–22

```
22 Возвращает 1
```

<a id="sym-575301"></a>

## UPCGHashAttributeSettings::GetOutputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGHashAttribute.h, строка 23 · function

```
uint16 UPCGHashAttributeSettings::GetOutputType(uint16 InputTypeId) const
```

AST · строки 23–23

```
23 Возвращает static_cast<uint16>(EPCGMetadataTypes::Integer32)
```

<a id="sym-575302"></a>

## UPCGHashAttributeSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGHashAttribute.h, строка 28 · function

```
FName UPCGHashAttributeSettings::GetDefaultNodeName() const
```

Возвращает результат FName с аргументами "HashAttribute". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает FName("HashAttribute")
```

<a id="sym-575303"></a>

## UPCGHashAttributeSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGHashAttribute.h, строка 29 · function

```
FText UPCGHashAttributeSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGHashAttributeElement", "NodeTitle", "Hash Attribute". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает NSLOCTEXT("PCGHashAttributeElement", "NodeTitle", "Hash Attribute")
```

<a id="sym-575304"></a>

## UPCGHashAttributeSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGHashAttribute.h, строка 30 · function

```
EPCGSettingsType UPCGHashAttributeSettings::GetType() const
```

AST · строки 30–30

```
30 Возвращает EPCGSettingsType::Metadata
```

<a id="sym-575305"></a>

## UPCGHashAttributeSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGHashAttribute.h, строка 32 · prototype

```
FPCGElementPtr UPCGHashAttributeSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565564)

<a id="sym-575306"></a>

## UPCGHashAttributeSettings::GetPinInitialDefaultValueType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGHashAttribute.h, строка 36 · function

```
EPCGMetadataTypes UPCGHashAttributeSettings::GetPinInitialDefaultValueType(FName PinLabel) const
```

AST · строки 36–36

```
36 Возвращает EPCGMetadataTypes::String
```

<a id="sym-575307"></a>

## FPCGHashAttributeElement::DoOperation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGHashAttribute.h, строка 46 · prototype

```
bool FPCGHashAttributeElement::DoOperation(PCGMetadataOps::FOperationData & InOperationData) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565565)

<a id="sym-575308"></a>

## UPCGMetadataBitwiseSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBitwiseOpElement.h, строка 32 · prototype

```
void UPCGMetadataBitwiseSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0566.md#sym-565678)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-575309"></a>

## UPCGMetadataBitwiseSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBitwiseOpElement.h, строка 37 · prototype

```
FName UPCGMetadataBitwiseSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565684)

<a id="sym-575310"></a>

## UPCGMetadataBitwiseSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBitwiseOpElement.h, строка 38 · prototype

```
FText UPCGMetadataBitwiseSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565685)

<a id="sym-575311"></a>

## UPCGMetadataBitwiseSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBitwiseOpElement.h, строка 39 · prototype

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGMetadataBitwiseSettings::GetPreconfiguredInfo() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565686)

<a id="sym-575312"></a>

## UPCGMetadataBitwiseSettings::OnlyExposePreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBitwiseOpElement.h, строка 40 · function

```
bool UPCGMetadataBitwiseSettings::OnlyExposePreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-575313"></a>

## UPCGMetadataBitwiseSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBitwiseOpElement.h, строка 42 · prototype

```
FString UPCGMetadataBitwiseSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565683)

<a id="sym-575314"></a>

## UPCGMetadataBitwiseSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBitwiseOpElement.h, строка 43 · prototype

```
void UPCGMetadataBitwiseSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfigureInfo)
```

[Разбор связанной реализации](symbols-0566.md#sym-565687)

<a id="sym-575315"></a>

## UPCGMetadataBitwiseSettings::GetInputSource

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBitwiseOpElement.h, строка 47 · prototype

```
FPCGAttributePropertyInputSelector UPCGMetadataBitwiseSettings::GetInputSource(uint32 Index) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565682)

Комментарий исходника

```
~Begin UPCGMetadataSettingsBase interface
```

<a id="sym-575316"></a>

## UPCGMetadataBitwiseSettings::GetInputPinLabel

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBitwiseOpElement.h, строка 49 · prototype

```
FName UPCGMetadataBitwiseSettings::GetInputPinLabel(uint32 Index) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565679)

<a id="sym-575317"></a>

## UPCGMetadataBitwiseSettings::GetOperandNum

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBitwiseOpElement.h, строка 50 · prototype

```
uint32 UPCGMetadataBitwiseSettings::GetOperandNum() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565680)

<a id="sym-575318"></a>

## UPCGMetadataBitwiseSettings::IsSupportedInputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBitwiseOpElement.h, строка 52 · prototype

```
bool UPCGMetadataBitwiseSettings::IsSupportedInputType(uint16 TypeId,uint32 InputIndex,bool & bHasSpecialRequirement) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565681)

<a id="sym-575319"></a>

## UPCGMetadataBitwiseSettings::GetOutputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBitwiseOpElement.h, строка 53 · prototype

```
uint16 UPCGMetadataBitwiseSettings::GetOutputType(uint16 InputTypeId) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565689)

<a id="sym-575320"></a>

## UPCGMetadataBitwiseSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBitwiseOpElement.h, строка 59 · function

```
EPCGChangeType UPCGMetadataBitwiseSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 59–59

```
59 Возвращает Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic
```

<a id="sym-575321"></a>

## UPCGMetadataBitwiseSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBitwiseOpElement.h, строка 61 · prototype

```
FPCGElementPtr UPCGMetadataBitwiseSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565688)

<a id="sym-575322"></a>

## UPCGMetadataBitwiseSettings::GetPinInitialDefaultValueString

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBitwiseOpElement.h, строка 66 · function

```
FString UPCGMetadataBitwiseSettings::GetPinInitialDefaultValueString(FName PinLabel) const
```

AST · строки 66–66

```
66 Возвращает PCG::Private::MetadataTraits<int32>::ZeroValueString()
```

<a id="sym-575323"></a>

## UPCGMetadataBitwiseSettings::GetPinInitialDefaultValueType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBitwiseOpElement.h, строка 68 · function

```
EPCGMetadataTypes UPCGMetadataBitwiseSettings::GetPinInitialDefaultValueType(FName PinLabel) const
```

AST · строки 68–68

```
68 Возвращает EPCGMetadataTypes::Integer32
```

<a id="sym-575324"></a>

## FPCGMetadataBitwiseElement::DoOperation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBitwiseOpElement.h, строка 93 · prototype

```
bool FPCGMetadataBitwiseElement::DoOperation(PCGMetadataOps::FOperationData & OperationData) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565690)

<a id="sym-575325"></a>

## UPCGMetadataBooleanSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBooleanOpElement.h, строка 30 · prototype

```
void UPCGMetadataBooleanSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0566.md#sym-565695)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-575326"></a>

## UPCGMetadataBooleanSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBooleanOpElement.h, строка 35 · prototype

```
FName UPCGMetadataBooleanSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565702)

<a id="sym-575327"></a>

## UPCGMetadataBooleanSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBooleanOpElement.h, строка 36 · prototype

```
FText UPCGMetadataBooleanSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565703)

<a id="sym-575328"></a>

## UPCGMetadataBooleanSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBooleanOpElement.h, строка 37 · prototype

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGMetadataBooleanSettings::GetPreconfiguredInfo() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565704)

<a id="sym-575329"></a>

## UPCGMetadataBooleanSettings::OnlyExposePreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBooleanOpElement.h, строка 38 · function

```
bool UPCGMetadataBooleanSettings::OnlyExposePreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-575330"></a>

## UPCGMetadataBooleanSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBooleanOpElement.h, строка 40 · prototype

```
FString UPCGMetadataBooleanSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565701)

<a id="sym-575331"></a>

## UPCGMetadataBooleanSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBooleanOpElement.h, строка 41 · prototype

```
void UPCGMetadataBooleanSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfigureInfo)
```

[Разбор связанной реализации](symbols-0566.md#sym-565705)

<a id="sym-575332"></a>

## UPCGMetadataBooleanSettings::GetInputSource

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBooleanOpElement.h, строка 45 · prototype

```
FPCGAttributePropertyInputSelector UPCGMetadataBooleanSettings::GetInputSource(uint32 Index) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565699)

Комментарий исходника

```
~Begin UPCGMetadataSettingsBase interface
```

<a id="sym-575333"></a>

## UPCGMetadataBooleanSettings::GetInputPinLabel

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBooleanOpElement.h, строка 47 · prototype

```
FName UPCGMetadataBooleanSettings::GetInputPinLabel(uint32 Index) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565696)

<a id="sym-575334"></a>

## UPCGMetadataBooleanSettings::GetOperandNum

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBooleanOpElement.h, строка 48 · prototype

```
uint32 UPCGMetadataBooleanSettings::GetOperandNum() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565697)

<a id="sym-575335"></a>

## UPCGMetadataBooleanSettings::IsSupportedInputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBooleanOpElement.h, строка 50 · prototype

```
bool UPCGMetadataBooleanSettings::IsSupportedInputType(uint16 TypeId,uint32 InputIndex,bool & bHasSpecialRequirement) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565698)

<a id="sym-575336"></a>

## UPCGMetadataBooleanSettings::GetOutputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBooleanOpElement.h, строка 51 · prototype

```
uint16 UPCGMetadataBooleanSettings::GetOutputType(uint16 InputTypeId) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565700)

<a id="sym-575337"></a>

## UPCGMetadataBooleanSettings::GetPinInitialDefaultValueString

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBooleanOpElement.h, строка 56 · function

```
FString UPCGMetadataBooleanSettings::GetPinInitialDefaultValueString(FName PinLabel) const
```

AST · строки 56–56

```
56 Возвращает PCG::Private::MetadataTraits<bool>::ZeroValueString()
```

<a id="sym-575338"></a>

## UPCGMetadataBooleanSettings::GetPinInitialDefaultValueType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBooleanOpElement.h, строка 58 · function

```
EPCGMetadataTypes UPCGMetadataBooleanSettings::GetPinInitialDefaultValueType(FName PinLabel) const
```

AST · строки 58–58

```
58 Возвращает EPCGMetadataTypes::Boolean
```

<a id="sym-575339"></a>

## UPCGMetadataBooleanSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBooleanOpElement.h, строка 64 · function

```
EPCGChangeType UPCGMetadataBooleanSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 64–64

```
64 Возвращает Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic
```

<a id="sym-575340"></a>

## UPCGMetadataBooleanSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBooleanOpElement.h, строка 66 · prototype

```
FPCGElementPtr UPCGMetadataBooleanSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565706)

<a id="sym-575341"></a>

## FPCGMetadataBooleanElement::DoOperation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBooleanOpElement.h, строка 91 · prototype

```
bool FPCGMetadataBooleanElement::DoOperation(PCGMetadataOps::FOperationData & OperationData) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565707)

<a id="sym-575342"></a>

## UPCGMetadataBreakTransformSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakTransform.h, строка 17 · prototype

```
void UPCGMetadataBreakTransformSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0566.md#sym-565713)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-575343"></a>

## UPCGMetadataBreakTransformSettings::CanEditChange

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakTransform.h, строка 19 · prototype

```
bool UPCGMetadataBreakTransformSettings::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565714)

<a id="sym-575344"></a>

## UPCGMetadataBreakTransformSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakTransform.h, строка 25 · prototype

```
FName UPCGMetadataBreakTransformSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565722)

<a id="sym-575345"></a>

## UPCGMetadataBreakTransformSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakTransform.h, строка 26 · prototype

```
FText UPCGMetadataBreakTransformSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565723)

<a id="sym-575346"></a>

## UPCGMetadataBreakTransformSettings::GetInputSource

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakTransform.h, строка 29 · prototype

```
FPCGAttributePropertyInputSelector UPCGMetadataBreakTransformSettings::GetInputSource(uint32 Index) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565715)

<a id="sym-575347"></a>

## UPCGMetadataBreakTransformSettings::GetOutputPinLabel

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakTransform.h, строка 31 · prototype

```
FName UPCGMetadataBreakTransformSettings::GetOutputPinLabel(uint32 Index) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565716)

<a id="sym-575348"></a>

## UPCGMetadataBreakTransformSettings::GetResultNum

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakTransform.h, строка 32 · prototype

```
uint32 UPCGMetadataBreakTransformSettings::GetResultNum() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565717)

<a id="sym-575349"></a>

## UPCGMetadataBreakTransformSettings::IsSupportedInputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakTransform.h, строка 34 · prototype

```
bool UPCGMetadataBreakTransformSettings::IsSupportedInputType(uint16 TypeId,uint32 InputIndex,bool & bHasSpecialRequirement) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565718)

<a id="sym-575350"></a>

## UPCGMetadataBreakTransformSettings::GetOutputAttributeName

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakTransform.h, строка 35 · prototype

```
FName UPCGMetadataBreakTransformSettings::GetOutputAttributeName(FName BaseName,uint32 Index) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565721)

<a id="sym-575351"></a>

## UPCGMetadataBreakTransformSettings::HasDifferentOutputTypes

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakTransform.h, строка 37 · prototype

```
bool UPCGMetadataBreakTransformSettings::HasDifferentOutputTypes() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565719)

<a id="sym-575352"></a>

## UPCGMetadataBreakTransformSettings::GetAllOutputTypes

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakTransform.h, строка 38 · prototype

```
TArray<uint16> UPCGMetadataBreakTransformSettings::GetAllOutputTypes() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565720)

<a id="sym-575353"></a>

## UPCGMetadataBreakTransformSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakTransform.h, строка 41 · prototype

```
FPCGElementPtr UPCGMetadataBreakTransformSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565724)

<a id="sym-575354"></a>

## UPCGMetadataBreakTransformSettings::GetPinInitialDefaultValueString

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakTransform.h, строка 46 · function

```
FString UPCGMetadataBreakTransformSettings::GetPinInitialDefaultValueString(FName PinLabel) const
```

AST · строки 46–46

```
46 Возвращает PCG::Private::MetadataTraits<FTransform>::ZeroValueString()
```

<a id="sym-575355"></a>

## UPCGMetadataBreakTransformSettings::GetPinInitialDefaultValueType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakTransform.h, строка 48 · function

```
EPCGMetadataTypes UPCGMetadataBreakTransformSettings::GetPinInitialDefaultValueType(FName PinLabel) const
```

AST · строки 48–48

```
48 Возвращает EPCGMetadataTypes::Transform
```

<a id="sym-575356"></a>

## FPCGMetadataBreakTransformElement::DoOperation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakTransform.h, строка 64 · prototype

```
bool FPCGMetadataBreakTransformElement::DoOperation(PCGMetadataOps::FOperationData & OperationData) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565725)

<a id="sym-575357"></a>

## UPCGMetadataBreakVectorSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakVector.h, строка 25 · prototype

```
void UPCGMetadataBreakVectorSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0566.md#sym-565737)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-575358"></a>

## UPCGMetadataBreakVectorSettings::CanEditChange

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakVector.h, строка 27 · prototype

```
bool UPCGMetadataBreakVectorSettings::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565738)

<a id="sym-575359"></a>

## UPCGMetadataBreakVectorSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakVector.h, строка 33 · prototype

```
FName UPCGMetadataBreakVectorSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565745)

<a id="sym-575360"></a>

## UPCGMetadataBreakVectorSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakVector.h, строка 34 · prototype

```
FText UPCGMetadataBreakVectorSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565746)

<a id="sym-575361"></a>

## UPCGMetadataBreakVectorSettings::GetInputSource

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakVector.h, строка 38 · prototype

```
FPCGAttributePropertyInputSelector UPCGMetadataBreakVectorSettings::GetInputSource(uint32 Index) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565739)

<a id="sym-575362"></a>

## UPCGMetadataBreakVectorSettings::GetOutputPinLabel

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakVector.h, строка 40 · prototype

```
FName UPCGMetadataBreakVectorSettings::GetOutputPinLabel(uint32 Index) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565740)

<a id="sym-575363"></a>

## UPCGMetadataBreakVectorSettings::GetResultNum

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakVector.h, строка 41 · prototype

```
uint32 UPCGMetadataBreakVectorSettings::GetResultNum() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565741)

<a id="sym-575364"></a>

## UPCGMetadataBreakVectorSettings::IsSupportedInputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakVector.h, строка 43 · prototype

```
bool UPCGMetadataBreakVectorSettings::IsSupportedInputType(uint16 TypeId,uint32 InputIndex,bool & bHasSpecialRequirement) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565742)

<a id="sym-575365"></a>

## UPCGMetadataBreakVectorSettings::GetOutputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakVector.h, строка 44 · prototype

```
uint16 UPCGMetadataBreakVectorSettings::GetOutputType(uint16 InputTypeId) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565743)

<a id="sym-575366"></a>

## UPCGMetadataBreakVectorSettings::GetOutputAttributeName

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakVector.h, строка 45 · prototype

```
FName UPCGMetadataBreakVectorSettings::GetOutputAttributeName(FName BaseName,uint32 Index) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565744)

<a id="sym-575367"></a>

## UPCGMetadataBreakVectorSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakVector.h, строка 48 · prototype

```
FPCGElementPtr UPCGMetadataBreakVectorSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565747)

<a id="sym-575368"></a>

## UPCGMetadataBreakVectorSettings::GetPinInitialDefaultValueString

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakVector.h, строка 53 · function

```
FString UPCGMetadataBreakVectorSettings::GetPinInitialDefaultValueString(FName PinLabel) const
```

AST · строки 53–53

```
53 Возвращает PCG::Private::MetadataTraits<FVector>::ZeroValueString()
```

<a id="sym-575369"></a>

## UPCGMetadataBreakVectorSettings::GetPinInitialDefaultValueType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakVector.h, строка 55 · function

```
EPCGMetadataTypes UPCGMetadataBreakVectorSettings::GetPinInitialDefaultValueType(FName PinLabel) const
```

AST · строки 55–55

```
55 Возвращает EPCGMetadataTypes::Vector
```

<a id="sym-575370"></a>

## FPCGMetadataBreakVectorElement::DoOperation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataBreakVector.h, строка 71 · prototype

```
bool FPCGMetadataBreakVectorElement::DoOperation(PCGMetadataOps::FOperationData & OperationData) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565748)

<a id="sym-575371"></a>

## UPCGMetadataCompareSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataCompareOpElement.h, строка 27 · prototype

```
void UPCGMetadataCompareSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0566.md#sym-565750)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-575372"></a>

## UPCGMetadataCompareSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataCompareOpElement.h, строка 32 · prototype

```
FName UPCGMetadataCompareSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565758)

<a id="sym-575373"></a>

## UPCGMetadataCompareSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataCompareOpElement.h, строка 33 · prototype

```
FText UPCGMetadataCompareSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565759)

<a id="sym-575374"></a>

## UPCGMetadataCompareSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataCompareOpElement.h, строка 34 · prototype

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGMetadataCompareSettings::GetPreconfiguredInfo() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565760)

<a id="sym-575375"></a>

## UPCGMetadataCompareSettings::OnlyExposePreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataCompareOpElement.h, строка 35 · function

```
bool UPCGMetadataCompareSettings::OnlyExposePreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-575376"></a>

## UPCGMetadataCompareSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataCompareOpElement.h, строка 37 · prototype

```
FString UPCGMetadataCompareSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565757)

<a id="sym-575377"></a>

## UPCGMetadataCompareSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataCompareOpElement.h, строка 38 · prototype

```
void UPCGMetadataCompareSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfigureInfo)
```

[Разбор связанной реализации](symbols-0566.md#sym-565761)

<a id="sym-575378"></a>

## UPCGMetadataCompareSettings::GetInputSource

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataCompareOpElement.h, строка 42 · prototype

```
FPCGAttributePropertyInputSelector UPCGMetadataCompareSettings::GetInputSource(uint32 Index) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565755)

Комментарий исходника

```
~Begin UPCGMetadataSettingsBase interface
```

<a id="sym-575379"></a>

## UPCGMetadataCompareSettings::GetInputPinLabel

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataCompareOpElement.h, строка 44 · prototype

```
FName UPCGMetadataCompareSettings::GetInputPinLabel(uint32 Index) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565751)

<a id="sym-575380"></a>

## UPCGMetadataCompareSettings::GetOperandNum

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataCompareOpElement.h, строка 45 · prototype

```
uint32 UPCGMetadataCompareSettings::GetOperandNum() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565752)

<a id="sym-575381"></a>

## UPCGMetadataCompareSettings::IsSupportedInputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataCompareOpElement.h, строка 47 · prototype

```
bool UPCGMetadataCompareSettings::IsSupportedInputType(uint16 TypeId,uint32 InputIndex,bool & bHasSpecialRequirement) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565753)

<a id="sym-575382"></a>

## UPCGMetadataCompareSettings::GetOutputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataCompareOpElement.h, строка 48 · prototype

```
uint16 UPCGMetadataCompareSettings::GetOutputType(uint16 InputTypeId) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565756)

<a id="sym-575383"></a>

## UPCGMetadataCompareSettings::GetPinInitialDefaultValueType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataCompareOpElement.h, строка 52 · function

```
EPCGMetadataTypes UPCGMetadataCompareSettings::GetPinInitialDefaultValueType(FName PinLabel) const
```

AST · строки 52–52

```
52 Возвращает EPCGMetadataTypes::Double
```

<a id="sym-575384"></a>

## UPCGMetadataCompareSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataCompareOpElement.h, строка 58 · function

```
EPCGChangeType UPCGMetadataCompareSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 58–58

```
58 Возвращает Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic
```

<a id="sym-575385"></a>

## UPCGMetadataCompareSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataCompareOpElement.h, строка 60 · prototype

```
FPCGElementPtr UPCGMetadataCompareSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565762)

<a id="sym-575386"></a>

## FPCGMetadataCompareElement::DoOperation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataCompareOpElement.h, строка 88 · prototype

```
bool FPCGMetadataCompareElement::DoOperation(PCGMetadataOps::FOperationData & OperationData) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565763)

<a id="sym-575387"></a>

## UPCGMetadataOperationSettings::UPCGMetadataOperationSettings

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataElement.h, строка 16 · function

```
UPCGMetadataOperationSettings::UPCGMetadataOperationSettings()
```

AST · строки 16–22

```
17 Инициализирует — : UPCGCopyAttributesSettings()
19 Ветка препроцессора — #if WITH_EDITOR
20   Записывает в bExposeToLibrary значение false
```

<a id="sym-575388"></a>

## PCGMetadataElementCommon::DuplicateTaggedData

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataElementCommon.h, строка 24 · prototype

```
void PCGMetadataElementCommon::DuplicateTaggedData(const FPCGTaggedData & InTaggedData,FPCGTaggedData & OutTaggedData,UPCGMetadata * & OutMetadata)
```

[Разбор связанной реализации](symbols-0566.md#sym-565765)

<a id="sym-575389"></a>

## PCGMetadataElementCommon::DuplicateTaggedData

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataElementCommon.h, строка 26 · prototype

```
void PCGMetadataElementCommon::DuplicateTaggedData(FPCGContext * InContext,const FPCGTaggedData & InTaggedData,FPCGTaggedData & OutTaggedData,UPCGMetadata * & OutMetadata)
```

[Разбор связанной реализации](symbols-0566.md#sym-565766)

<a id="sym-575390"></a>

## PCGMetadataElementCommon::CopyEntryToValueKeyMap

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataElementCommon.h, строка 29 · prototype

```
void PCGMetadataElementCommon::CopyEntryToValueKeyMap(const UPCGMetadata * MetadataToCopy,const FPCGMetadataAttributeBase * AttributeToCopy,FPCGMetadataAttributeBase * OutAttribute)
```

[Разбор связанной реализации](symbols-0566.md#sym-565767)

Комментарий исходника

```
Copies the entry to value key relationship stored in the given Metadata, including its parents
```

<a id="sym-575391"></a>

## PCGMetadataElementCommon::ClearOrCreateAttribute

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataElementCommon.h, строка 33 · function

```
FPCGMetadataAttribute<T> * PCGMetadataElementCommon::ClearOrCreateAttribute(FPCGMetadataDomain * Metadata,const FName & DestinationAttribute,T DefaultValue=PCG::Private::MetadataTraits<T>::ZeroValue ())
```

AST · строки 33–51

```
35 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGMetadataElementCommon::ClearOrCreateAttribute)
37 Если (!Metadata)
39   Возвращает nullptr
42 Если (Metadata->HasAttribute(DestinationAttribute))
44   Вызывает UE_LOGF(LogPCG, Verbose, "Attribute %ls already exists and will be overwritten", *DestinationAttribute.ToString())
45   Вызывает Metadata->DeleteAttribute(DestinationAttribute)
48 Вызывает Metadata->CreateAttribute<T>(DestinationAttribute, DefaultValue, /*bAllowsInterpolation=*/true, /*bOverrideParent=*/false)
50 Возвращает static_cast<FPCGMetadataAttribute<T>*>(Metadata->GetMutableAttribute(DestinationAttribute))
```

<a id="sym-575392"></a>

## PCGMetadataElementCommon::ClearOrCreateAttribute

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataElementCommon.h, строка 55 · function

```
FPCGMetadataAttribute<T> * PCGMetadataElementCommon::ClearOrCreateAttribute(UPCGMetadata * Metadata,const FName & DestinationAttribute,T DefaultValue=PCG::Private::MetadataTraits<T>::ZeroValue ())
```

AST · строки 55–63

```
57 Если (!Metadata)
59   Возвращает nullptr
62 Возвращает ClearOrCreateAttribute<T>(Metadata->GetDefaultMetadataDomain(), DestinationAttribute, std::move(DefaultValue))
```

<a id="sym-575393"></a>

## PCGMetadataElementCommon::ClearOrCreateAttribute

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataElementCommon.h, строка 67 · function

```
FPCGMetadataAttribute<T> * PCGMetadataElementCommon::ClearOrCreateAttribute(UPCGMetadata * Metadata,const FPCGAttributePropertySelector & DestinationAttribute,T DefaultValue=PCG::Private::MetadataTraits<T>::ZeroValue (),FPCGContext * InOptionalContext=nullptr)
```

AST · строки 67–82

```
69 Если (!Metadata)
71   Возвращает nullptr
74 Объявляет — FPCGMetadataDomain* MetadataDomain = Metadata->GetMetadataDomainFromSelector(DestinationAttribute);
75 Если (!MetadataDomain)
77   Вызывает PCGLog::Metadata::LogInvalidMetadataDomain(DestinationAttribute, InOptionalContext)
78   Возвращает nullptr
81 Возвращает ClearOrCreateAttribute<T>(MetadataDomain, DestinationAttribute.GetAttributeName(), std::move(DefaultValue))
```

<a id="sym-575394"></a>

## PCGMetadataElementCommon::ApplyOnAccessorRange

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataElementCommon.h, строка 93 · function

```
bool PCGMetadataElementCommon::ApplyOnAccessorRange(const IPCGAttributeAccessorKeys & Keys,const IPCGAttributeAccessor & Accessor,Func && Callback,EPCGAttributeAccessorFlags Flags=EPCGAttributeAccessorFlags::StrictType,const int32 ChunkSize=DefaultChunkSize,const int32 Count=-1)
```

AST · строки 93–141

```
95 Объявляет — const int32 NumberOfEntries = Count < 0 ? Keys.GetNum() : Count;
97 Если (NumberOfEntries == 0)
99   Возвращает false
102 Объявляет — TArray<T, TInlineAllocator<DefaultChunkSize>> TempValues;
103 Если (std::is_trivially_copyable_v<T>)
105   Вызывает TempValues.SetNumUninitialized(ChunkSize)
107 Иначе
109   Вызывает TempValues.SetNum(ChunkSize)
112 Операция — using ReturnType = decltype(Callback(TArrayView<T>{}, 0, 0));
114 Объявляет — const int32 NumberOfIterations = (NumberOfEntries + ChunkSize - 1) / ChunkSize;
116 Цикл — for (int32 i = 0; i < NumberOfIterations; ++i)
118   Объявляет — const int32 StartIndex = i * ChunkSize;
119   Объявляет — const int32 Range = FMath::Min(NumberOfEntries - StartIndex, ChunkSize);
120   Объявляет — TArrayView<T> View(TempValues.GetData(), Range);
122   Если (!Accessor.GetRange(View, StartIndex, Keys, Flags))
124     Возвращает false
127   Если (std::is_same_v<ReturnType, bool>)
129     Если (!Callback(View, StartIndex, Range))
131       Выходит из ближайшего цикла или switch — break;
134   Иначе
136     Вызывает Callback(View, StartIndex, Range)
140 Возвращает true
```

<a id="sym-575395"></a>

## PCGMetadataElementCommon::ApplyOnAccessor

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataElementCommon.h, строка 150 · function

```
bool PCGMetadataElementCommon::ApplyOnAccessor(const IPCGAttributeAccessorKeys & Keys,const IPCGAttributeAccessor & Accessor,Func && InCallback,EPCGAttributeAccessorFlags Flags=EPCGAttributeAccessorFlags::StrictType,const int32 ChunkSize=DefaultChunkSize,const int32 Count=-1)
```

AST · строки 150–179

```
152 Объявляет — auto RangeCallback = [Callback = std::forward<Func>(InCallback)](const TArrayView<T>& View, int32 Start, int32 Range) { using ReturnType = decltype(Callback(T{}, 0)); for (int32 j = 0; j < Range; ++j) { // We can move the value since we don't use it afterward. If the callback is taking a const ref, it's fine. if constexpr (std::is_same_v<ReturnType, bool>) { if (!Callback(std::move(View[j]), Start + j)) { return false; } } else { Callback(std::move(View[j]), Start + j); } } if constexpr (std::is_same_v<ReturnType, bool>) { return true; } };
178 Возвращает ApplyOnAccessorRange<T>(Keys, Accessor, std::move(RangeCallback), Flags, ChunkSize, Count)
```

<a id="sym-575396"></a>

## PCGMetadataElementCommon::ApplyOnAccessor::__anon3d2bd1f60102

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataElementCommon.h, строка 153 · function

```
PCGMetadataElementCommon::ApplyOnAccessor::__anon3d2bd1f60102(const TArrayView<T>& View, int32 Start, int32 Range)
```

Лямбда AST · строки 153–176

```
152 Захват лямбды — [Callback = std::forward<Func>(InCallback)]
154 Операция — using ReturnType = decltype(Callback(T{}, 0));
156 Цикл — for (int32 j = 0; j < Range; ++j)
159   Если (std::is_same_v<ReturnType, bool>)
161     Если (!Callback(std::move(View[j]), Start + j))
163       Возвращает false
166   Иначе
168     Вызывает Callback(std::move(View[j]), Start + j)
172 Если (std::is_same_v<ReturnType, bool>)
174   Возвращает true
```

<a id="sym-575397"></a>

## PCGMetadataElementCommon::ApplyOnMultiAccessorsRange

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataElementCommon.h, строка 189 · function

```
bool PCGMetadataElementCommon::ApplyOnMultiAccessorsRange(const TConstArrayView<IPCGAttributeAccessorKeys const * > MultiKeys,const TConstArrayView<IPCGAttributeAccessor const * > Accessors,Func && InCallback,EPCGAttributeAccessorFlags Flags=EPCGAttributeAccessorFlags::StrictType,const int32 ChunkSize=DefaultChunkSize,const int32 Count=-1)
```

AST с фрагментами · строки 189–324

```
192 Операция — static_assert(__cplusplus >= 202002L);
195 Если (MultiKeys.IsEmpty() || Accessors.IsEmpty() || (MultiKeys.Num() != Accessors.Num() && MultiKeys.Num() != 1) || !ensure(Algo::AllOf(MultiKeys))|| !ensure(Algo::AllOf(Accessors)))
197   Возвращает false
201 Объявляет — int32 NumElements = 1;
202 Перебор — for (const IPCGAttributeAccessorKeys* Keys : MultiKeys)
204   Объявляет — const int32 KeysNum = Keys->GetNum();
205   Если (NumElements == 1)
207     Записывает в NumElements значение KeysNum
210   Если (NumElements != KeysNum && KeysNum != 1)
212     Вызывает PCGLog::LogErrorOnGraph(NSLOCTEXT("PCGApplyOnMultiAccessorsRange", "InvalidKeyCardinality", "Try to use ApplyOnMultiAccessorsRange with keys nums that doesn't match."))
213     Возвращает false
217 Объявляет — const int32 NumberOfEntries = Count < 0 ? NumElements : Count;
219 Если (NumElements == 0 || NumberOfEntries == 0)
221   Возвращает false
224 Объявляет — constexpr int32 NumArgs = static_cast<int32>(sizeof...(T));
229 Объявляет — constexpr int32 MaxAlignment = FMath::Max(alignof(T)...);
230 Объявляет — constexpr int32 AlignedBlockSize = MaxAlignment;
231 Объявляет — constexpr int32 MaxInlineMem = DefaultChunkSize * sizeof(FVector) / AlignedBlockSize;
232 Операция — static_assert(MaxInlineMem > 0, "MaxInlineMem must be greater than 0");
234 Операция — using RawBuffer = TArray<TAlignedBytes<AlignedBlockSize, MaxAlignment>, TInlineAllocator<MaxInlineMem>>;
236 Объявляет — RawBuffer RawBuffers[NumArgs]{};
240 Объявляет — int i = 0;
241 Операция — ([&] { const int32 AllocationSize = FMath::DivideAndRoundUp<int32>(sizeof(T) * ChunkSize, AlignedBlockSize); RawBuffers[i].SetNumUninitialized(AllocationSize); if constexpr (!std::is_trivially_copyable_v<T>) { for (int32 j = 0; j < ChunkSize; ++j) { new(reinterpret_cast<T*>(RawBuffers[i].GetData()) + j) T; } } ++i; }(), ...)
255 Операция — ON_SCOPE_EXIT { // Second fold expression, to be executed when we exit the function, so that if we constructed our objects while allocating the buffer // we need to explicitly call their destructor. Since we are in a fold expression, we can't use `.~T` as ~T is not recognized as a function name, // so we use DestructItem. i = 0
261 Операция — ([&] { if constexpr (!std::is_trivially_copyable_v<T>) { for (int32 j = 0; j < ChunkSize; ++j) { DestructItem(reinterpret_cast<T*>(RawBuffers[i].GetData()) + j); } } ++i; }(), ...)
```

<a id="sym-575398"></a>

## PCGMetadataElementCommon::ApplyOnMultiAccessorsRange::__anon3d2bd1f60202

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataElementCommon.h, строка 242 · function

```
PCGMetadataElementCommon::ApplyOnMultiAccessorsRange::__anon3d2bd1f60202
```

Лямбда AST · строки 242–253

```
241 Захват лямбды — [&]
243 Объявляет — const int32 AllocationSize = FMath::DivideAndRoundUp<int32>(sizeof(T) * ChunkSize, AlignedBlockSize);
244 Вызывает RawBuffers[i].SetNumUninitialized(AllocationSize)
245 Если (!std::is_trivially_copyable_v<T>)
247   Цикл — for (int32 j = 0; j < ChunkSize; ++j)
249     Операция — new(reinterpret_cast<T*>(RawBuffers[i].GetData()) + j) T
252 Операция — ++i
```

<a id="sym-575399"></a>

## PCGMetadataElementCommon::ApplyOnMultiAccessorsRange::__anon3d2bd1f60302

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataElementCommon.h, строка 262 · function

```
PCGMetadataElementCommon::ApplyOnMultiAccessorsRange::__anon3d2bd1f60302
```

Лямбда AST · строки 262–271

```
261 Захват лямбды — [&]
263 Если (!std::is_trivially_copyable_v<T>)
265   Цикл — for (int32 j = 0; j < ChunkSize; ++j)
267     Вызывает DestructItem(reinterpret_cast<T*>(RawBuffers[i].GetData()) + j)
270 Операция — ++i
```

<a id="sym-575400"></a>

## PCGMetadataElementCommon::ApplyOnMultiAccessorsRange::__anon3d2bd1f60402

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataElementCommon.h, строка 287 · function

```
PCGMetadataElementCommon::ApplyOnMultiAccessorsRange::__anon3d2bd1f60402
```

Лямбда AST · строки 287–291

```
286 Захват лямбды — [&]
288 Объявляет — TArrayView<T> View(reinterpret_cast<T*>(RawBuffers[i].GetData()), Range);
289 Обновляет bSuccess операцией &= с Accessors[i]->GetRange<T>(View, StartIndex, *MultiKeys[i % MultiKeys.Num()], Flags)
290 Операция — ++i
```

<a id="sym-575401"></a>

## PCGMetadataElementCommon::ApplyOnMultiAccessorsRange

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataElementCommon.h, строка 333 · function

```
bool PCGMetadataElementCommon::ApplyOnMultiAccessorsRange(const IPCGAttributeAccessorKeys & Keys,const TConstArrayView<IPCGAttributeAccessor const * > Accessors,Func && InCallback,EPCGAttributeAccessorFlags Flags=EPCGAttributeAccessorFlags::StrictType,const int32 ChunkSize=DefaultChunkSize,const int32 Count=-1)
```

AST · строки 333–337

```
335 Объявляет — const IPCGAttributeAccessorKeys* KeysPtr = &Keys;
336 Возвращает ApplyOnMultiAccessorsRange<T...>(TConstArrayView<IPCGAttributeAccessorKeys const*>(&KeysPtr, 1), Accessors, std::forward<Func>(InCallback), Flags, ChunkSize, Count)
```

<a id="sym-575402"></a>

## PCGMetadataElementCommon::ApplyOnMultiAccessors

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataElementCommon.h, строка 347 · function

```
bool PCGMetadataElementCommon::ApplyOnMultiAccessors(const TConstArrayView<IPCGAttributeAccessorKeys const * > MultiKeys,const TConstArrayView<IPCGAttributeAccessor const * > Accessors,Func && InCallback,EPCGAttributeAccessorFlags Flags=EPCGAttributeAccessorFlags::StrictType,const int32 ChunkSize=DefaultChunkSize,const int32 Count=-1)
```

AST · строки 347–376

```
349 Объявляет — auto RangeCallback = [Callback = std::forward<Func>(InCallback)](const TArrayView<T>& ...Views, int32 Start, int32 Range) { using ReturnType = decltype(Callback(Views[0]..., 0)); for (int32 j = 0; j < Range; ++j) { // We can move the value since we don't use it afterward. If the callback is taking a const ref, it's fine. if constexpr (std::is_same_v<ReturnType, bool>) { if (!Callback(std::move(Views[j])..., Start + j)) { return false; } } else { Callback(std::move(Views[j])..., Start + j); } } if constexpr (std::is_same_v<ReturnType, bool>) { return true; } };
375 Возвращает ApplyOnMultiAccessorsRange<T...>(MultiKeys, Accessors, std::move(RangeCallback), Flags, ChunkSize, Count)
```

<a id="sym-575403"></a>

## PCGMetadataElementCommon::ApplyOnMultiAccessors::__anon3d2bd1f60502

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataElementCommon.h, строка 350 · function

```
PCGMetadataElementCommon::ApplyOnMultiAccessors::__anon3d2bd1f60502(const TArrayView<T>& ...Views, int32 Start, int32 Range)
```

Лямбда AST · строки 350–373

```
349 Захват лямбды — [Callback = std::forward<Func>(InCallback)]
351 Операция — using ReturnType = decltype(Callback(Views[0]..., 0));
353 Цикл — for (int32 j = 0; j < Range; ++j)
356   Если (std::is_same_v<ReturnType, bool>)
358     Если (!Callback(std::move(Views[j])..., Start + j))
360       Возвращает false
363   Иначе
365     Вызывает Callback(std::move(Views[j])..., Start + j)
369 Если (std::is_same_v<ReturnType, bool>)
371   Возвращает true
```

<a id="sym-575404"></a>

## PCGMetadataElementCommon::ApplyOnMultiAccessors

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataElementCommon.h, строка 385 · function

```
bool PCGMetadataElementCommon::ApplyOnMultiAccessors(const IPCGAttributeAccessorKeys & Keys,const TConstArrayView<IPCGAttributeAccessor const * > Accessors,Func && InCallback,EPCGAttributeAccessorFlags Flags=EPCGAttributeAccessorFlags::StrictType,const int32 ChunkSize=DefaultChunkSize,const int32 Count=-1)
```

AST · строки 385–389

```
387 Объявляет — const IPCGAttributeAccessorKeys* KeysPtr = &Keys;
388 Возвращает ApplyOnMultiAccessors<T...>(TConstArrayView<IPCGAttributeAccessorKeys const*>(&KeysPtr, 1), Accessors, std::forward<Func>(InCallback), Flags, ChunkSize, Count)
```

<a id="sym-575405"></a>

## PCGMetadataElementCommon::CopyFromAccessorToAccessor

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataElementCommon.h, строка 413 · prototype

```
bool PCGMetadataElementCommon::CopyFromAccessorToAccessor(FCopyFromAccessorToAccessorParams & Params)
```

[Разбор связанной реализации](symbols-0566.md#sym-565768)

<a id="sym-575406"></a>

## PCGMetadataElementCommon::FillPreconfiguredSettingsInfoFromEnum

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataElementCommon.h, строка 418 · function

```
TArray<FPCGPreConfiguredSettingsInfo> PCGMetadataElementCommon::FillPreconfiguredSettingsInfoFromEnum(const TSet<EnumOperation> & InValuesToSkip={},const FText & InOptionalPrefix=FText ())
```

AST · строки 418–422

```
420 Объявляет — FTextFormat Format = FTextFormat(FText::Format(INVTEXT("{0}{1}"), InOptionalPrefix, INVTEXT("{0}")));
421 Возвращает FPCGPreConfiguredSettingsInfo::PopulateFromEnum<EnumOperation>(InValuesToSkip, std::move(Format))
```

<a id="sym-575407"></a>

## UPCGMetadataMakeRotatorSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeRotator.h, строка 46 · prototype

```
void UPCGMetadataMakeRotatorSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0566.md#sym-565776)

<a id="sym-575408"></a>

## UPCGMetadataMakeRotatorSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeRotator.h, строка 48 · prototype

```
FName UPCGMetadataMakeRotatorSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565777)

Комментарий исходника

```
~Begin UPCGSettings interface
```

<a id="sym-575409"></a>

## UPCGMetadataMakeRotatorSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeRotator.h, строка 49 · prototype

```
FText UPCGMetadataMakeRotatorSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565778)

<a id="sym-575410"></a>

## UPCGMetadataMakeRotatorSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeRotator.h, строка 50 · prototype

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGMetadataMakeRotatorSettings::GetPreconfiguredInfo() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565779)

<a id="sym-575411"></a>

## UPCGMetadataMakeRotatorSettings::OnlyExposePreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeRotator.h, строка 51 · function

```
bool UPCGMetadataMakeRotatorSettings::OnlyExposePreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-575412"></a>

## UPCGMetadataMakeRotatorSettings::ApplyDeprecationBeforeUpdatePins

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeRotator.h, строка 52 · prototype

```
void UPCGMetadataMakeRotatorSettings::ApplyDeprecationBeforeUpdatePins(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InputPins,TArray<TObjectPtr<UPCGPin>> & OutputPins)
```

[Разбор связанной реализации](symbols-0566.md#sym-565780)

<a id="sym-575413"></a>

## UPCGMetadataMakeRotatorSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeRotator.h, строка 54 · prototype

```
void UPCGMetadataMakeRotatorSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfiguredInfo)
```

[Разбор связанной реализации](symbols-0566.md#sym-565786)

<a id="sym-575414"></a>

## UPCGMetadataMakeRotatorSettings::GetInputSource

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeRotator.h, строка 57 · prototype

```
FPCGAttributePropertyInputSelector UPCGMetadataMakeRotatorSettings::GetInputSource(uint32 Index) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565774)

<a id="sym-575415"></a>

## UPCGMetadataMakeRotatorSettings::GetInputPinLabel

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeRotator.h, строка 59 · prototype

```
FName UPCGMetadataMakeRotatorSettings::GetInputPinLabel(uint32 Index) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565771)

<a id="sym-575416"></a>

## UPCGMetadataMakeRotatorSettings::GetOperandNum

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeRotator.h, строка 60 · prototype

```
uint32 UPCGMetadataMakeRotatorSettings::GetOperandNum() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565772)

<a id="sym-575417"></a>

## UPCGMetadataMakeRotatorSettings::IsSupportedInputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeRotator.h, строка 62 · prototype

```
bool UPCGMetadataMakeRotatorSettings::IsSupportedInputType(uint16 TypeId,uint32 InputIndex,bool & bHasSpecialRequirement) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565773)

<a id="sym-575418"></a>

## UPCGMetadataMakeRotatorSettings::GetOutputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeRotator.h, строка 63 · prototype

```
uint16 UPCGMetadataMakeRotatorSettings::GetOutputType(uint16 InputTypeId) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565775)

<a id="sym-575419"></a>

## UPCGMetadataMakeRotatorSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeRotator.h, строка 67 · prototype

```
FPCGElementPtr UPCGMetadataMakeRotatorSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565787)

Комментарий исходника

```
~Begin UPCGSettings interface
```

<a id="sym-575420"></a>

## UPCGMetadataMakeRotatorSettings::GetPinInitialDefaultValueString

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeRotator.h, строка 72 · prototype

```
FString UPCGMetadataMakeRotatorSettings::GetPinInitialDefaultValueString(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565783)

<a id="sym-575421"></a>

## UPCGMetadataMakeRotatorSettings::CreateInitialDefaultValueAttribute

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeRotator.h, строка 74 · prototype

```
bool UPCGMetadataMakeRotatorSettings::CreateInitialDefaultValueAttribute(FName PinLabel,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565784)

<a id="sym-575422"></a>

## UPCGMetadataMakeRotatorSettings::GetPinInitialDefaultValueType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeRotator.h, строка 75 · prototype

```
EPCGMetadataTypes UPCGMetadataMakeRotatorSettings::GetPinInitialDefaultValueType(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565785)

<a id="sym-575423"></a>

## FPCGMetadataMakeRotatorElement::DoOperation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeRotator.h, строка 95 · prototype

```
bool FPCGMetadataMakeRotatorElement::DoOperation(PCGMetadataOps::FOperationData & OperationData) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565788)

<a id="sym-575424"></a>

## UPCGMetadataMakeTransformSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeTransform.h, строка 24 · prototype

```
void UPCGMetadataMakeTransformSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0566.md#sym-565803)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-575425"></a>

## UPCGMetadataMakeTransformSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeTransform.h, строка 29 · prototype

```
FName UPCGMetadataMakeTransformSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565809)

Комментарий исходника

```
~Begin UPCGSettings interface
```

<a id="sym-575426"></a>

## UPCGMetadataMakeTransformSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeTransform.h, строка 30 · prototype

```
FText UPCGMetadataMakeTransformSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565810)

<a id="sym-575427"></a>

## UPCGMetadataMakeTransformSettings::ApplyDeprecationBeforeUpdatePins

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeTransform.h, строка 31 · prototype

```
void UPCGMetadataMakeTransformSettings::ApplyDeprecationBeforeUpdatePins(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InputPins,TArray<TObjectPtr<UPCGPin>> & OutputPins)
```

[Разбор связанной реализации](symbols-0566.md#sym-565811)

<a id="sym-575428"></a>

## UPCGMetadataMakeTransformSettings::GetInputSource

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeTransform.h, строка 35 · prototype

```
FPCGAttributePropertyInputSelector UPCGMetadataMakeTransformSettings::GetInputSource(uint32 Index) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565807)

<a id="sym-575429"></a>

## UPCGMetadataMakeTransformSettings::GetInputPinLabel

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeTransform.h, строка 37 · prototype

```
FName UPCGMetadataMakeTransformSettings::GetInputPinLabel(uint32 Index) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565804)

<a id="sym-575430"></a>

## UPCGMetadataMakeTransformSettings::GetOperandNum

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeTransform.h, строка 38 · prototype

```
uint32 UPCGMetadataMakeTransformSettings::GetOperandNum() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565805)

<a id="sym-575431"></a>

## UPCGMetadataMakeTransformSettings::IsSupportedInputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeTransform.h, строка 40 · prototype

```
bool UPCGMetadataMakeTransformSettings::IsSupportedInputType(uint16 TypeId,uint32 InputIndex,bool & bHasSpecialRequirement) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565806)

<a id="sym-575432"></a>

## UPCGMetadataMakeTransformSettings::GetOutputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeTransform.h, строка 41 · prototype

```
uint16 UPCGMetadataMakeTransformSettings::GetOutputType(uint16 InputTypeId) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565808)

<a id="sym-575433"></a>

## UPCGMetadataMakeTransformSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeTransform.h, строка 45 · prototype

```
FPCGElementPtr UPCGMetadataMakeTransformSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565815)

Комментарий исходника

```
~Begin UPCGSettings interface
```

<a id="sym-575434"></a>

## UPCGMetadataMakeTransformSettings::GetPinInitialDefaultValueString

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeTransform.h, строка 50 · prototype

```
FString UPCGMetadataMakeTransformSettings::GetPinInitialDefaultValueString(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565812)

<a id="sym-575435"></a>

## UPCGMetadataMakeTransformSettings::GetPinInitialDefaultValueType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeTransform.h, строка 52 · prototype

```
EPCGMetadataTypes UPCGMetadataMakeTransformSettings::GetPinInitialDefaultValueType(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565813)

<a id="sym-575436"></a>

## UPCGMetadataMakeTransformSettings::CreateInitialDefaultValueAttribute

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeTransform.h, строка 53 · prototype

```
bool UPCGMetadataMakeTransformSettings::CreateInitialDefaultValueAttribute(FName PinLabel,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565814)

<a id="sym-575437"></a>

## FPCGMetadataMakeTransformElement::DoOperation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeTransform.h, строка 81 · prototype

```
bool FPCGMetadataMakeTransformElement::DoOperation(PCGMetadataOps::FOperationData & OperationData) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565816)

<a id="sym-575438"></a>

## UPCGMetadataMakeVectorSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeVector.h, строка 46 · prototype

```
void UPCGMetadataMakeVectorSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0566.md#sym-565824)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-575439"></a>

## UPCGMetadataMakeVectorSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeVector.h, строка 48 · prototype

```
void UPCGMetadataMakeVectorSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0566.md#sym-565825)

<a id="sym-575440"></a>

## UPCGMetadataMakeVectorSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeVector.h, строка 54 · prototype

```
FName UPCGMetadataMakeVectorSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565831)

Комментарий исходника

```
~Begin UPCGSettings interface
```

<a id="sym-575441"></a>

## UPCGMetadataMakeVectorSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeVector.h, строка 55 · prototype

```
FText UPCGMetadataMakeVectorSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565832)

<a id="sym-575442"></a>

## UPCGMetadataMakeVectorSettings::ApplyDeprecationBeforeUpdatePins

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeVector.h, строка 56 · prototype

```
void UPCGMetadataMakeVectorSettings::ApplyDeprecationBeforeUpdatePins(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InputPins,TArray<TObjectPtr<UPCGPin>> & OutputPins)
```

[Разбор связанной реализации](symbols-0566.md#sym-565833)

<a id="sym-575443"></a>

## UPCGMetadataMakeVectorSettings::GetInputSource

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeVector.h, строка 61 · prototype

```
FPCGAttributePropertyInputSelector UPCGMetadataMakeVectorSettings::GetInputSource(uint32 Index) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565829)

Комментарий исходника

```
~Begin UPCGMetadataSettingsBase interface
```

<a id="sym-575444"></a>

## UPCGMetadataMakeVectorSettings::GetInputPinLabel

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeVector.h, строка 63 · prototype

```
FName UPCGMetadataMakeVectorSettings::GetInputPinLabel(uint32 Index) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565826)

<a id="sym-575445"></a>

## UPCGMetadataMakeVectorSettings::GetOperandNum

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeVector.h, строка 64 · prototype

```
uint32 UPCGMetadataMakeVectorSettings::GetOperandNum() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565827)

<a id="sym-575446"></a>

## UPCGMetadataMakeVectorSettings::IsSupportedInputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeVector.h, строка 66 · prototype

```
bool UPCGMetadataMakeVectorSettings::IsSupportedInputType(uint16 TypeId,uint32 InputIndex,bool & bHasSpecialRequirement) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565828)

<a id="sym-575447"></a>

## UPCGMetadataMakeVectorSettings::GetOutputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeVector.h, строка 67 · prototype

```
uint16 UPCGMetadataMakeVectorSettings::GetOutputType(uint16 InputTypeId) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565830)

<a id="sym-575448"></a>

## UPCGMetadataMakeVectorSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeVector.h, строка 72 · prototype

```
FPCGElementPtr UPCGMetadataMakeVectorSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565836)

Комментарий исходника

```
~Begin UPCGSettings interface
```

<a id="sym-575449"></a>

## UPCGMetadataMakeVectorSettings::GetPinInitialDefaultValueString

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeVector.h, строка 77 · prototype

```
FString UPCGMetadataMakeVectorSettings::GetPinInitialDefaultValueString(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565834)

<a id="sym-575450"></a>

## UPCGMetadataMakeVectorSettings::GetPinInitialDefaultValueType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeVector.h, строка 79 · prototype

```
EPCGMetadataTypes UPCGMetadataMakeVectorSettings::GetPinInitialDefaultValueType(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565835)

<a id="sym-575451"></a>

## FPCGMetadataMakeVectorElement::DoOperation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMakeVector.h, строка 122 · prototype

```
bool FPCGMetadataMakeVectorElement::DoOperation(PCGMetadataOps::FOperationData & OperationData) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565837)

<a id="sym-575452"></a>

## ENUM_CLASS_FLAGS

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMathsOpElement.h, строка 49 · prototype

```
ENUM_CLASS_FLAGS(EPCGMetadataMathsOperation)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-575453"></a>

## UPCGMetadataMathsSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMathsOpElement.h, строка 58 · prototype

```
void UPCGMetadataMathsSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0566.md#sym-565924)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-575454"></a>

## UPCGMetadataMathsSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMathsOpElement.h, строка 63 · prototype

```
FName UPCGMetadataMathsSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565934)

<a id="sym-575455"></a>

## UPCGMetadataMathsSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMathsOpElement.h, строка 64 · prototype

```
FText UPCGMetadataMathsSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565935)

<a id="sym-575456"></a>

## UPCGMetadataMathsSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMathsOpElement.h, строка 65 · prototype

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGMetadataMathsSettings::GetPreconfiguredInfo() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565936)

<a id="sym-575457"></a>

## UPCGMetadataMathsSettings::OnlyExposePreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMathsOpElement.h, строка 66 · function

```
bool UPCGMetadataMathsSettings::OnlyExposePreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–66

```
66 Возвращает true
```

<a id="sym-575458"></a>

## UPCGMetadataMathsSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMathsOpElement.h, строка 68 · prototype

```
FString UPCGMetadataMathsSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565932)

<a id="sym-575459"></a>

## UPCGMetadataMathsSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMathsOpElement.h, строка 69 · prototype

```
void UPCGMetadataMathsSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfigureInfo)
```

[Разбор связанной реализации](symbols-0566.md#sym-565937)

<a id="sym-575460"></a>

## UPCGMetadataMathsSettings::GetInputSource

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMathsOpElement.h, строка 73 · prototype

```
FPCGAttributePropertyInputSelector UPCGMetadataMathsSettings::GetInputSource(uint32 Index) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565931)

Комментарий исходника

```
~Begin UPCGMetadataSettingsBase interface
```

<a id="sym-575461"></a>

## UPCGMetadataMathsSettings::GetInputPinLabel

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMathsOpElement.h, строка 75 · prototype

```
FName UPCGMetadataMathsSettings::GetInputPinLabel(uint32 Index) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565925)

<a id="sym-575462"></a>

## UPCGMetadataMathsSettings::GetOperandNum

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMathsOpElement.h, строка 76 · prototype

```
uint32 UPCGMetadataMathsSettings::GetOperandNum() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565926)

<a id="sym-575463"></a>

## UPCGMetadataMathsSettings::GetOutputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMathsOpElement.h, строка 77 · prototype

```
uint16 UPCGMetadataMathsSettings::GetOutputType(uint16 InputTypeId) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565930)

<a id="sym-575464"></a>

## UPCGMetadataMathsSettings::IsSupportedInputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMathsOpElement.h, строка 79 · prototype

```
bool UPCGMetadataMathsSettings::IsSupportedInputType(uint16 TypeId,uint32 InputIndex,bool & bHasSpecialRequirement) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565927)

<a id="sym-575465"></a>

## UPCGMetadataMathsSettings::GetPinInitialDefaultValueType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMathsOpElement.h, строка 83 · function

```
EPCGMetadataTypes UPCGMetadataMathsSettings::GetPinInitialDefaultValueType(FName PinLabel) const
```

AST · строки 83–83

```
83 Возвращает EPCGMetadataTypes::Double
```

<a id="sym-575466"></a>

## UPCGMetadataMathsSettings::IsPinDefaultValueMetadataTypeValid

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMathsOpElement.h, строка 85 · prototype

```
bool UPCGMetadataMathsSettings::IsPinDefaultValueMetadataTypeValid(FName PinLabel,EPCGMetadataTypes DataType) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565933)

<a id="sym-575467"></a>

## UPCGMetadataMathsSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMathsOpElement.h, строка 92 · function

```
EPCGChangeType UPCGMetadataMathsSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 92–92

```
92 Возвращает Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic
```

<a id="sym-575468"></a>

## UPCGMetadataMathsSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMathsOpElement.h, строка 94 · prototype

```
FPCGElementPtr UPCGMetadataMathsSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565938)

<a id="sym-575469"></a>

## UPCGMetadataMathsSettings::ShouldForceOutputToInt

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMathsOpElement.h, строка 130 · prototype

```
bool UPCGMetadataMathsSettings::ShouldForceOutputToInt(uint16 InputTypeId) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565928)

<a id="sym-575470"></a>

## UPCGMetadataMathsSettings::ShouldForceOutputToDouble

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMathsOpElement.h, строка 131 · prototype

```
bool UPCGMetadataMathsSettings::ShouldForceOutputToDouble(uint16 InputTypeId) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565929)

<a id="sym-575471"></a>

## FPCGMetadataMathsElement::DoOperation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataMathsOpElement.h, строка 137 · prototype

```
bool FPCGMetadataMathsElement::DoOperation(PCGMetadataOps::FOperationData & OperationData) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565939)

<a id="sym-575472"></a>

## UPCGMetadataSettingsBase::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 95 · prototype

```
UE_API void UPCGMetadataSettingsBase::PostLoad()
```

[Разбор связанной реализации](symbols-0566.md#sym-565947)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-575473"></a>

## UPCGMetadataSettingsBase::CanEditChange

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 97 · prototype

```
UE_API bool UPCGMetadataSettingsBase::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565958)

<a id="sym-575474"></a>

## UPCGMetadataSettingsBase::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 98 · prototype

```
UE_API void UPCGMetadataSettingsBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0566.md#sym-565957)

<a id="sym-575475"></a>

## UPCGMetadataSettingsBase::DefaultValuesAreEnabled

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 103 · function

```
bool UPCGMetadataSettingsBase::DefaultValuesAreEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–103

```
103 Возвращает true
```

<a id="sym-575476"></a>

## UPCGMetadataSettingsBase::IsPinDefaultValueEnabled

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 104 · prototype

```
UE_API bool UPCGMetadataSettingsBase::IsPinDefaultValueEnabled(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565952)

<a id="sym-575477"></a>

## UPCGMetadataSettingsBase::IsPinDefaultValueActivated

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 105 · prototype

```
UE_API bool UPCGMetadataSettingsBase::IsPinDefaultValueActivated(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565953)

<a id="sym-575478"></a>

## UPCGMetadataSettingsBase::GetPinDefaultValueType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 106 · prototype

```
UE_API EPCGMetadataTypes UPCGMetadataSettingsBase::GetPinDefaultValueType(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565966)

<a id="sym-575479"></a>

## UPCGMetadataSettingsBase::IsPinDefaultValueMetadataTypeValid

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 108 · prototype

```
UE_API bool UPCGMetadataSettingsBase::IsPinDefaultValueMetadataTypeValid(FName PinLabel,EPCGMetadataTypes DataType) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565967)

<a id="sym-575480"></a>

## UPCGMetadataSettingsBase::SetPinDefaultValue

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 109 · prototype

```
UE_API void UPCGMetadataSettingsBase::SetPinDefaultValue(FName PinLabel,const FString & DefaultValue,bool bCreateIfNeeded=false)
```

[Разбор связанной реализации](symbols-0566.md#sym-565962)

<a id="sym-575481"></a>

## UPCGMetadataSettingsBase::ConvertPinDefaultValueMetadataType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 110 · prototype

```
UE_API void UPCGMetadataSettingsBase::ConvertPinDefaultValueMetadataType(FName PinLabel,EPCGMetadataTypes DataType)
```

[Разбор связанной реализации](symbols-0566.md#sym-565963)

<a id="sym-575482"></a>

## UPCGMetadataSettingsBase::SetPinDefaultValueIsActivated

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 111 · prototype

```
UE_API void UPCGMetadataSettingsBase::SetPinDefaultValueIsActivated(FName PinLabel,bool bIsActivated,bool bDirtySettings=true)
```

[Разбор связанной реализации](symbols-0566.md#sym-565964)

<a id="sym-575483"></a>

## UPCGMetadataSettingsBase::ResetDefaultValues

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 112 · prototype

```
UE_API void UPCGMetadataSettingsBase::ResetDefaultValues()
```

[Разбор связанной реализации](symbols-0566.md#sym-565968)

<a id="sym-575484"></a>

## UPCGMetadataSettingsBase::GetPinInitialDefaultValueString

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 113 · function

```
FString UPCGMetadataSettingsBase::GetPinInitialDefaultValueString(FName PinLabel) const
```

AST · строки 113–113

```
113 Возвращает PCG::Private::MetadataTraits<double>::ZeroValueString()
```

<a id="sym-575485"></a>

## UPCGMetadataSettingsBase::GetPinDefaultValueAsString

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 114 · prototype

```
UE_API FString UPCGMetadataSettingsBase::GetPinDefaultValueAsString(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565969)

<a id="sym-575486"></a>

## UPCGMetadataSettingsBase::ResetDefaultValue

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 115 · prototype

```
UE_API void UPCGMetadataSettingsBase::ResetDefaultValue(FName PinLabel)
```

[Разбор связанной реализации](symbols-0566.md#sym-565970)

<a id="sym-575487"></a>

## UPCGMetadataSettingsBase::GetPinInitialDefaultValueType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 119 · prototype

```
UE_API EPCGMetadataTypes UPCGMetadataSettingsBase::GetPinInitialDefaultValueType(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565971)

<a id="sym-575488"></a>

## UPCGMetadataSettingsBase::CreateDefaultValueParamData

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 124 · prototype

```
UE_API const UPCGParamData * UPCGMetadataSettingsBase::CreateDefaultValueParamData(FPCGContext * Context,FName PinLabel) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565955)

Комментарий исходника

```
Creates a Param Data with the inline constant default value properties inserted as metadata.
```

<a id="sym-575489"></a>

## UPCGMetadataSettingsBase::GetType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 128 · function

```
EPCGSettingsType UPCGMetadataSettingsBase::GetType() const
```

AST · строки 128–128

```
128 Возвращает EPCGSettingsType::Metadata
```

<a id="sym-575490"></a>

## UPCGMetadataSettingsBase::GetPinExtraIcon

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 129 · prototype

```
UE_API bool UPCGMetadataSettingsBase::GetPinExtraIcon(const UPCGPin * InPin,FName & OutExtraIcon,FText & OutTooltip) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565959)

<a id="sym-575491"></a>

## UPCGMetadataSettingsBase::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 130 · prototype

```
UE_API FText UPCGMetadataSettingsBase::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565960)

<a id="sym-575492"></a>

## UPCGMetadataSettingsBase::ApplyDeprecation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 131 · prototype

```
UE_API void UPCGMetadataSettingsBase::ApplyDeprecation(UPCGNode * InOutNode)
```

[Разбор связанной реализации](symbols-0566.md#sym-565961)

<a id="sym-575493"></a>

## UPCGMetadataSettingsBase::HasFlippedTitleLines

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 133 · function

```
bool UPCGMetadataSettingsBase::HasFlippedTitleLines() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 133–133

```
133 Возвращает true
```

<a id="sym-575494"></a>

## UPCGMetadataSettingsBase::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 134 · function

```
bool UPCGMetadataSettingsBase::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 134–134

```
134 Возвращает true
```

<a id="sym-575495"></a>

## UPCGMetadataSettingsBase::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 135 · prototype

```
UE_API FPCGDataTypeIdentifier UPCGMetadataSettingsBase::GetCurrentPinTypesID(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565956)

<a id="sym-575496"></a>

## UPCGMetadataSettingsBase::DoesPinSupportPassThrough

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 136 · prototype

```
UE_API bool UPCGMetadataSettingsBase::DoesPinSupportPassThrough(UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565965)

<a id="sym-575497"></a>

## UPCGMetadataSettingsBase::CanCullTaskIfUnwired

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 138 · function

```
bool UPCGMetadataSettingsBase::CanCullTaskIfUnwired() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 138–138

```
138 Возвращает false
```

<a id="sym-575498"></a>

## UPCGMetadataSettingsBase::IsInputPinRequiredByExecution

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 139 · prototype

```
UE_API bool UPCGMetadataSettingsBase::IsInputPinRequiredByExecution(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565972)

<a id="sym-575499"></a>

## UPCGMetadataSettingsBase::AddDefaultValuesToCrc

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 142 · function

```
void UPCGMetadataSettingsBase::AddDefaultValuesToCrc(FArchiveCrc32 & Crc32) const
```

AST · строки 142–142

```
142 Пустое тело функции.
```

<a id="sym-575500"></a>

## UPCGMetadataSettingsBase::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 145 · prototype

```
UE_API TArray<FPCGPinProperties> UPCGMetadataSettingsBase::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565973)

<a id="sym-575501"></a>

## UPCGMetadataSettingsBase::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 146 · prototype

```
UE_API TArray<FPCGPinProperties> UPCGMetadataSettingsBase::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565974)

<a id="sym-575502"></a>

## UPCGMetadataSettingsBase::CanEditInputSource

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 153 · prototype

```
UE_API bool UPCGMetadataSettingsBase::CanEditInputSource(const FProperty * InProperty,int32 NumSources=1) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565975)

Комментарий исходника

```
Helper to check if the InputSource property should be hidden to the user.
NumSources should match the number of InputSource's the node has in its current configuration.
```

<a id="sym-575503"></a>

## UPCGMetadataSettingsBase::GetInputSource

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 158 · function

```
FPCGAttributePropertyInputSelector UPCGMetadataSettingsBase::GetInputSource(uint32 Index) const
```

Границы Ctags · строки 158–160

```
160 Возвращает PCGPinConstants::DefaultInputLabel
```

<a id="sym-575504"></a>

## UPCGMetadataSettingsBase::GetOperandNum

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 161 · function

```
uint32 UPCGMetadataSettingsBase::GetOperandNum() const
```

AST · строки 161–161

```
161 Возвращает 1
```

<a id="sym-575505"></a>

## UPCGMetadataSettingsBase::GetOutputPinLabel

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 163 · function

```
FName UPCGMetadataSettingsBase::GetOutputPinLabel(uint32 Index) const
```

AST · строки 163–163

```
163 Возвращает PCGPinConstants::DefaultOutputLabel
```

<a id="sym-575506"></a>

## UPCGMetadataSettingsBase::GetResultNum

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 164 · function

```
uint32 UPCGMetadataSettingsBase::GetResultNum() const
```

AST · строки 164–164

```
164 Возвращает 1
```

<a id="sym-575507"></a>

## UPCGMetadataSettingsBase::IsSupportedInputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 166 · function

```
bool UPCGMetadataSettingsBase::IsSupportedInputType(uint16 TypeId,uint32 InputIndex,bool & bHasSpecialRequirement) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 166–166

```
166 Возвращает false
```

<a id="sym-575508"></a>

## UPCGMetadataSettingsBase::GetOutputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 167 · function

```
uint16 UPCGMetadataSettingsBase::GetOutputType(uint16 InputTypeId) const
```

AST · строки 167–167

```
167 Возвращает InputTypeId
```

<a id="sym-575509"></a>

## UPCGMetadataSettingsBase::GetOutputAttributeName

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 168 · function

```
FName UPCGMetadataSettingsBase::GetOutputAttributeName(FName BaseName,uint32 Index) const
```

AST · строки 168–168

```
168 Возвращает BaseName
```

<a id="sym-575510"></a>

## UPCGMetadataSettingsBase::HasDifferentOutputTypes

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 170 · function

```
bool UPCGMetadataSettingsBase::HasDifferentOutputTypes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 170–170

```
170 Возвращает false
```

<a id="sym-575511"></a>

## UPCGMetadataSettingsBase::GetAllOutputTypes

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 171 · function

```
TArray<uint16> UPCGMetadataSettingsBase::GetAllOutputTypes() const
```

AST · строки 171–171

```
171 Возвращает TArray<uint16>()
```

<a id="sym-575512"></a>

## UPCGMetadataSettingsBase::DoesInputSupportDefaultValue

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 175 · function

```
bool UPCGMetadataSettingsBase::DoesInputSupportDefaultValue(uint32 Index) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 175–175

```
175 Возвращает false
```

<a id="sym-575513"></a>

## UPCGMetadataSettingsBase::CreateDefaultValueParam

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 178 · function

```
UPCGParamData * UPCGMetadataSettingsBase::CreateDefaultValueParam(uint32 Index) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 178–178

```
178 Возвращает nullptr
```

<a id="sym-575514"></a>

## UPCGMetadataSettingsBase::CreateDefaultValueParam

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 181 · function

```
UPCGParamData * UPCGMetadataSettingsBase::CreateDefaultValueParam(FPCGContext * Context,uint32 Index) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 181–181

```
181 Возвращает nullptr
```

<a id="sym-575515"></a>

## UPCGMetadataSettingsBase::GetInputPinToForward

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 184 · prototype

```
UE_API uint32 UPCGMetadataSettingsBase::GetInputPinToForward() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565954)

Комментарий исходника

```
Return the current input pin to forward to the output.
```

<a id="sym-575516"></a>

## UPCGMetadataSettingsBase::GetInputPinType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 211 · prototype

```
UE_API EPCGDataType UPCGMetadataSettingsBase::GetInputPinType(uint32 Index) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565948)

<a id="sym-575517"></a>

## UPCGMetadataSettingsBase::GetInputPinTypeID

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 214 · prototype

```
UE_API FPCGDataTypeIdentifier UPCGMetadataSettingsBase::GetInputPinTypeID(uint32 Index) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565949)

Комментарий исходника

```
Return the type union from incident edges with the support for default values.
```

<a id="sym-575518"></a>

## UPCGMetadataSettingsBase::GetInputPinIndex

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 217 · prototype

```
UE_API uint32 UPCGMetadataSettingsBase::GetInputPinIndex(FName InPinLabel) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565951)

Комментарий исходника

```
Return the index of the given input pin label. INDEX_NONE if not found
```

<a id="sym-575519"></a>

## UPCGMetadataSettingsBase::GetOutputDataFromPinOptions

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 221 · prototype

```
UE_API TArray<FName> UPCGMetadataSettingsBase::GetOutputDataFromPinOptions() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565950)

Комментарий исходника

```
Return the list of all the Input pins
```

<a id="sym-575520"></a>

## PCGMetadataOps::FOperationData::Validate

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 255 · prototype

```
void PCGMetadataOps::FOperationData::Validate()
```

[Разбор связанной реализации](symbols-0576.md#sym-575537)

<a id="sym-575521"></a>

## FPCGMetadataElementBase::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 262 · prototype

```
bool FPCGMetadataElementBase::PrepareDataInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565980)

<a id="sym-575522"></a>

## FPCGMetadataElementBase::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 263 · prototype

```
bool FPCGMetadataElementBase::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565986)

<a id="sym-575523"></a>

## FPCGMetadataElementBase::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 264 · function

```
EPCGElementExecutionLoopMode FPCGMetadataElementBase::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 264–264

```
264 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-575524"></a>

## FPCGMetadataElementBase::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 265 · function

```
bool FPCGMetadataElementBase::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 265–265

```
265 Возвращает true
```

<a id="sym-575525"></a>

## FPCGMetadataElementBase::DoOperation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 267 · prototype

```
bool FPCGMetadataElementBase::DoOperation(PCGMetadataOps::FOperationData & InOperationData) const
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-575526"></a>

## FPCGMetadataElementBase::DoNAryOp

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 273 · prototype

```
bool FPCGMetadataElementBase::DoNAryOp(PCGMetadataOps::FOperationData & InOperationData,TTuple<Callbacks...> && InCallbacks) const
```

[Разбор связанной реализации](symbols-0576.md#sym-575538)

Комментарий исходника

```
Generic method to factorise all the boilerplate code for a variable number of inputs/outputs
```

<a id="sym-575527"></a>

## FPCGMetadataElementBase::DoUnaryOp

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 280 · prototype

```
bool FPCGMetadataElementBase::DoUnaryOp(PCGMetadataOps::FOperationData & InOperationData,Callbacks &&...InCallbacks) const
```

[Разбор связанной реализации](symbols-0576.md#sym-575541)

Комментарий исходника

```
All operations can have a fixed number of inputs and a variable number of outputs.
Each output need to have its own callback, all taking the exact number of "const InType&" as input
and each can return a different output type.
```

<a id="sym-575528"></a>

## FPCGMetadataElementBase::DoBinaryOp

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 283 · prototype

```
bool FPCGMetadataElementBase::DoBinaryOp(PCGMetadataOps::FOperationData & InOperationData,Callbacks &&...InCallbacks) const
```

[Разбор связанной реализации](symbols-0576.md#sym-575542)

<a id="sym-575529"></a>

## FPCGMetadataElementBase::DoTernaryOp

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 286 · prototype

```
bool FPCGMetadataElementBase::DoTernaryOp(PCGMetadataOps::FOperationData & InOperationData,Callbacks &&...InCallbacks) const
```

[Разбор связанной реализации](symbols-0576.md#sym-575543)

<a id="sym-575530"></a>

## FPCGMetadataElementBase::DoQuaternaryOp

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 289 · prototype

```
bool FPCGMetadataElementBase::DoQuaternaryOp(PCGMetadataOps::FOperationData & InOperationData,Callbacks &&...InCallbacks) const
```

[Разбор связанной реализации](symbols-0576.md#sym-575544)

<a id="sym-575531"></a>

## FPCGMetadataElementBase::PassthroughInput

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 292 · prototype

```
void FPCGMetadataElementBase::PassthroughInput(FPCGContext * Context,TArray<FPCGTaggedData> & Outputs,const int32 Index) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565976)

Комментарий исходника

```
To be called if we have no data to perform any operation, it will passthrough the input. The per execution state should be initialized before calling this, or performance issues might ensue if there is a large amount of inputs.
```

<a id="sym-575532"></a>

## PCG::Private::NAryOperation::Apply

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 330 · function

```
bool PCG::Private::NAryOperation::Apply(PCGMetadataOps::FOperationData & InOperationData,int32 StartIndex,int32 Range,const Options & InOptions,const TTuple<Callbacks...> & InCallbacks,Args &&...InArgs)
```

AST · строки 330–404

```
332 Если (OutputIndex < 0)
334   Возвращает true
336 Иначе
338   Если (Range <= 0)
340     Возвращает true
351   Объявляет — auto InvokeCallback = [&InCallbacks, &InArgs...](const int32 i) { constexpr bool bCanMove = OutputIndex == 0; if constexpr (bCanMove) { return InCallbacks.template Get<OutputIndex>()(MoveTemp(InArgs[i])...); } else { return InCallbacks.template Get<OutputIndex>()(InArgs[i]...); } };
364   Объявляет — auto OutValue = InvokeCallback(0);
365   Операция — using OutType = decltype(OutValue);
367   Объявляет — TArray<OutType, TInlineAllocator<DefaultChunkSize>> OutValues;
368   Если (std::is_trivially_copyable_v<OutType>)
370     Вызывает OutValues.SetNumUninitialized(Range)
372   Иначе
374     Вызывает OutValues.SetNum(Range)
377   Записывает в OutValues[0] значение OutValue
379   Цикл — for (int32 i = 1; i < Range; ++i)
381     Записывает в OutValues[i] значение InvokeCallback(i)
384   Объявляет — bool bSuccess = true;
385   Объявляет — TArrayView<const OutType> OutValuesView(OutValues);
387   Если (InOptions.bUseDefaultKey)
389     Объявляет — FPCGAttributeAccessorKeysEntries DefaultAccessorKey(PCGInvalidEntryKey);
390     Записывает в bSuccess значение InOperationData.OutputAccessors[OutputIndex]->SetRange(OutValuesView, /*Index=*/0, DefaultAccessorKey, InOptions.SetFlags)
392   Иначе
394     Записывает в bSuccess значение InOperationData.OutputAccessors[OutputIndex]->SetRange(OutValuesView, StartIndex, *InOperationData.OutputKeys[OutputIndex], InOptions.SetFlags)
397   Если (!bSuccess)
399     Возвращает false
402   Возвращает Apply<OutputIndex - 1>(InOperationData, StartIndex, Range, InOptions, InCallbacks, std::forward<Args>(InArgs)...)
```

<a id="sym-575533"></a>

## PCG::Private::NAryOperation::Apply::__anon619a48070102

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 352 · function

```
PCG::Private::NAryOperation::Apply::__anon619a48070102(const int32 i)
```

Лямбда AST · строки 352–362

```
351 Захват лямбды — [&InCallbacks, &InArgs...]
353 Объявляет — constexpr bool bCanMove = OutputIndex == 0;
354 Если (bCanMove)
356   Возвращает InCallbacks.template Get<OutputIndex>()(MoveTemp(InArgs[i])...)
358 Иначе
360   Возвращает InCallbacks.template Get<OutputIndex>()(InArgs[i]...)
```

<a id="sym-575534"></a>

## PCG::Private::NAryOperation::Gather

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 411 · function

```
bool PCG::Private::NAryOperation::Gather(PCGMetadataOps::FOperationData & InOperationData,int32 StartIndex,int32 Range,const Options & InOptions,const TTuple<Callbacks...> & InCallbacks,int InputIndex,Signature<> S,Args &&...InArgs)
```

AST · строки 411–417

```
415 Объявляет — constexpr int LastOutputIndex = (int)sizeof...(Callbacks) - 1;
416 Возвращает Apply<LastOutputIndex>(InOperationData, StartIndex, Range, InOptions, InCallbacks, std::forward<Args>(InArgs)...)
```

<a id="sym-575535"></a>

## PCG::Private::NAryOperation::Gather

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 431 · function

```
bool PCG::Private::NAryOperation::Gather(PCGMetadataOps::FOperationData & InOperationData,int32 StartIndex,int32 Range,const Options & InOptions,const TTuple<Callbacks...> & InCallbacks,int InputIndex,Signature<InputType,InputTypes...> S,Args &&...InArgs)
```

AST · строки 431–461

```
433 Объявляет — bool bSuccess = true;
435 Объявляет — TArray<InputType, TInlineAllocator<DefaultChunkSize>> InputValues;
436 Если (std::is_trivially_copyable_v<InputType>)
438   Вызывает InputValues.SetNumUninitialized(Range)
440 Иначе
442   Вызывает InputValues.SetNum(Range)
445 Если (InOptions.bUseDefaultKey)
447   Объявляет — FPCGAttributeAccessorKeysEntries DefaultAccessorKey(PCGInvalidEntryKey);
448   Записывает в bSuccess значение InOperationData.InputAccessors[InputIndex]->GetRange<InputType>(InputValues, /*Index=*/0, DefaultAccessorKey, InOptions.GetFlags)
450 Иначе
452   Записывает в bSuccess значение InOperationData.InputAccessors[InputIndex]->GetRange<InputType>(InputValues, StartIndex, *InOperationData.InputKeys[InputIndex], InOptions.GetFlags)
455 Если (!bSuccess)
457   Возвращает false
460 Возвращает Gather(InOperationData, StartIndex, Range, InOptions, InCallbacks, InputIndex + 1, Signature<InputTypes...>(), std::forward<Args>(InArgs)..., std::move(InputValues))
```

<a id="sym-575536"></a>

## PCG::Private::NAryOperation::Operation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 468 · function

```
bool PCG::Private::NAryOperation::Operation(PCGMetadataOps::FOperationData & InOperationData,int32 StartIndex,int32 Range,const Options & InOptions,const TTuple<Callbacks...> & InCallbacks)
```

AST · строки 468–472

```
471 Возвращает Gather(InOperationData, StartIndex, Range, InOptions, InCallbacks, 0, Signature<InputTypes...>())
```

<a id="sym-575537"></a>

## PCGMetadataOps::FOperationData::Validate

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 478 · function

```
void PCGMetadataOps::FOperationData::Validate()
```

Границы Ctags · строки 478–493

```
480 Вызывает check(OutputKeys.Num() == NbOutputs)
482 Цикл — for (int32 i = 0; i < NbInputs; ++i)
484   Вызывает check(InputAccessors[i].IsValid())
485   Вызывает check(InputKeys[i].IsValid())
488 Цикл — for (int32 j = 0; j < NbOutputs; ++j)
490   Вызывает check(OutputAccessors[j].IsValid())
491   Вызывает check(OutputKeys[j].IsValid())
```

<a id="sym-575538"></a>

## FPCGMetadataElementBase::DoNAryOp

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 496 · function

```
bool FPCGMetadataElementBase::DoNAryOp(PCGMetadataOps::FOperationData & InOperationData,TTuple<Callbacks...> && InCallbacks) const
```

AST · строки 496–558

```
499 Объявляет — constexpr uint32 NbInputs = (uint32)sizeof...(InputTypes);
500 Объявляет — constexpr uint32 NbOutputs = (uint32)sizeof...(Callbacks);
502 Операция — static_assert(NbInputs <= UPCGMetadataSettingsBase::MaxNumberOfInputs);
503 Операция — static_assert(NbOutputs <= UPCGMetadataSettingsBase::MaxNumberOfOutputs);
505 Вызывает InOperationData.Validate<NbInputs, NbOutputs>()
507 Объявляет — EPCGAttributeAccessorFlags Flags = EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible;
510 Объявляет — PCG::Private::NAryOperation::Options Options{ Flags, Flags | EPCGAttributeAccessorFlags::AllowSetDefaultValue, true };
511 Если (!InOperationData.Context->AsyncState.bStarted)
513   Если (PCGMetadataBase::CVarMetadataOperationReserveValues.GetValueOnAnyThread())
515     Цикл — for (int32 j = 0; j < NbOutputs; ++j)
518       Вызывает InOperationData.OutputAccessors[j]->Prepare(*InOperationData.OutputKeys[j], InOperationData.NumberOfElementsToProcess, /*bCanReuseEntryKeys=*/false)
522   Вызывает PCG::Private::NAryOperation::Operation<InputTypes...>(InOperationData, /*StartIndex=*/0, /*Range=*/1, Options, InCallbacks)
526 Если (InOperationData.NumberOfElementsToProcess == 0)
528   Возвращает true
532 Записывает в Options.SetFlags значение Flags
533 Записывает в Options.bUseDefaultKey значение false
535 Объявляет — const int32 ChunkSize = PCGMetadataBase::CVarMetadataOperationChunkSize.GetValueOnAnyThread();
537 Если (PCGMetadataBase::CVarMetadataOperationInMT.GetValueOnAnyThread())
539   Возвращает FPCGAsync::AsyncProcessingOneToOneRangeEx(&InOperationData.Context->AsyncState, InOperationData.NumberOfElementsToProcess, []() {}, [&InOperationData, &InCallbacks, &Options](int32 StartReadIndex, int32 StartWriteIndex, int32 Count) { PCG::Private::NAryOperation::Operation<InputTypes...>(InOperationData, StartReadIndex, Count, Options, InCallbacks); return Count; }, /*bEnableTimeSlicing=*/true, ChunkSize)
546 Иначе
548   Объявляет — const int32 NumberOfIterations = (InOperationData.NumberOfElementsToProcess + PCG::Private::NAryOperation::DefaultChunkSize - 1) / PCG::Private::NAryOperation::DefaultChunkSize;
549   Цикл — for (int32 i = 0; i < NumberOfIterations; ++i)
551     Объявляет — int32 StartIndex = i * PCG::Private::NAryOperation::DefaultChunkSize;
552     Объявляет — int32 Range = FMath::Min(InOperationData.NumberOfElementsToProcess - StartIndex, PCG::Private::NAryOperation::DefaultChunkSize);
553     Вызывает PCG::Private::NAryOperation::Operation<InputTypes...>(InOperationData, StartIndex, Range, Options, InCallbacks)
556   Возвращает true
```

<a id="sym-575539"></a>

## FPCGMetadataElementBase::DoNAryOp::__anon619a48070202

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 539 · function

```
FPCGMetadataElementBase::DoNAryOp::__anon619a48070202()
```

Лямбда AST · строки 539–539

```
539 Захват лямбды — []
539 Пустое тело функции.
```

<a id="sym-575540"></a>

## FPCGMetadataElementBase::DoNAryOp::__anon619a48070302

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 541 · function

```
FPCGMetadataElementBase::DoNAryOp::__anon619a48070302(int32 StartReadIndex, int32 StartWriteIndex, int32 Count)
```

Лямбда AST · строки 541–544

```
540 Захват лямбды — [&InOperationData, &InCallbacks, &Options]
542 Вызывает PCG::Private::NAryOperation::Operation<InputTypes...>(InOperationData, StartReadIndex, Count, Options, InCallbacks)
543 Возвращает Count
```

<a id="sym-575541"></a>

## FPCGMetadataElementBase::DoUnaryOp

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 561 · function

```
bool FPCGMetadataElementBase::DoUnaryOp(PCGMetadataOps::FOperationData & InOperationData,Callbacks &&...InCallbacks) const
```

AST · строки 561–564

```
563 Возвращает DoNAryOp<InType>(InOperationData, ForwardAsTuple(std::forward<Callbacks>(InCallbacks)...))
```

<a id="sym-575542"></a>

## FPCGMetadataElementBase::DoBinaryOp

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 567 · function

```
bool FPCGMetadataElementBase::DoBinaryOp(PCGMetadataOps::FOperationData & InOperationData,Callbacks &&...InCallbacks) const
```

AST · строки 567–570

```
569 Возвращает DoNAryOp<InType1, InType2>(InOperationData, ForwardAsTuple(std::forward<Callbacks>(InCallbacks)...))
```

<a id="sym-575543"></a>

## FPCGMetadataElementBase::DoTernaryOp

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 573 · function

```
bool FPCGMetadataElementBase::DoTernaryOp(PCGMetadataOps::FOperationData & InOperationData,Callbacks &&...InCallbacks) const
```

AST · строки 573–576

```
575 Возвращает DoNAryOp<InType1, InType2, InType3>(InOperationData, ForwardAsTuple(std::forward<Callbacks>(InCallbacks)...))
```

<a id="sym-575544"></a>

## FPCGMetadataElementBase::DoQuaternaryOp

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataOpElementBase.h, строка 579 · function

```
bool FPCGMetadataElementBase::DoQuaternaryOp(PCGMetadataOps::FOperationData & InOperationData,Callbacks &&...InCallbacks) const
```

AST · строки 579–582

```
581 Возвращает DoNAryOp<InType1, InType2, InType3, InType4>(InOperationData, ForwardAsTuple(std::forward<Callbacks>(InCallbacks)...))
```

<a id="sym-575545"></a>

## UPCGMetadataPartitionSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataPartition.h, строка 17 · prototype

```
void UPCGMetadataPartitionSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0566.md#sym-565990)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-575546"></a>

## UPCGMetadataPartitionSettings::DisplayExecuteOnGPUSetting

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataPartition.h, строка 22 · function

```
bool UPCGMetadataPartitionSettings::DisplayExecuteOnGPUSetting() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-575547"></a>

## UPCGMetadataPartitionSettings::CreateKernels

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataPartition.h, строка 23 · prototype

```
void UPCGMetadataPartitionSettings::CreateKernels(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,const UPCGNode * InNode,TArray<UPCGComputeKernel * > & OutKernels,TArray<FPCGKernelEdge> & OutEdges) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565991)

<a id="sym-575548"></a>

## UPCGMetadataPartitionSettings::ApplyDeprecation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataPartition.h, строка 24 · prototype

```
void UPCGMetadataPartitionSettings::ApplyDeprecation(UPCGNode * InOutNode)
```

[Разбор связанной реализации](symbols-0566.md#sym-565992)

<a id="sym-575549"></a>

## UPCGMetadataPartitionSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataPartition.h, строка 25 · function

```
FName UPCGMetadataPartitionSettings::GetDefaultNodeName() const
```

AST · строки 25–25

```
25 Возвращает FName(TEXT("AttributePartition"))
```

<a id="sym-575550"></a>

## UPCGMetadataPartitionSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataPartition.h, строка 26 · function

```
FText UPCGMetadataPartitionSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGMetadataPartitionSettings", "NodeTitle", "Attribute Partition". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает NSLOCTEXT("PCGMetadataPartitionSettings", "NodeTitle", "Attribute Partition")
```

<a id="sym-575551"></a>

## UPCGMetadataPartitionSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataPartition.h, строка 27 · function

```
EPCGSettingsType UPCGMetadataPartitionSettings::GetType() const
```

AST · строки 27–27

```
27 Возвращает EPCGSettingsType::Metadata
```

<a id="sym-575552"></a>

## UPCGMetadataPartitionSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataPartition.h, строка 29 · function

```
bool UPCGMetadataPartitionSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-575553"></a>

## UPCGMetadataPartitionSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataPartition.h, строка 30 · prototype

```
FString UPCGMetadataPartitionSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565993)

<a id="sym-575554"></a>

## UPCGMetadataPartitionSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataPartition.h, строка 33 · prototype

```
TArray<FPCGPinProperties> UPCGMetadataPartitionSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565988)

<a id="sym-575555"></a>

## UPCGMetadataPartitionSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataPartition.h, строка 34 · prototype

```
FPCGElementPtr UPCGMetadataPartitionSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565989)

<a id="sym-575556"></a>

## FPCGMetadataPartitionElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataPartition.h, строка 78 · prototype

```
bool FPCGMetadataPartitionElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565994)

<a id="sym-575557"></a>

## FPCGMetadataPartitionElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataPartition.h, строка 79 · function

```
EPCGElementExecutionLoopMode FPCGMetadataPartitionElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 79–79

```
79 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-575558"></a>

## FPCGMetadataPartitionElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataPartition.h, строка 80 · function

```
bool FPCGMetadataPartitionElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 80–80

```
80 Возвращает true
```

<a id="sym-575559"></a>

## UPCGMetadataPartitionKernel::IsKernelDataValid

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataPartitionKernel.h, строка 22 · prototype

```
bool UPCGMetadataPartitionKernel::IsKernelDataValid(const UPCGDataBinding * InDataBinding,FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565995)

<a id="sym-575560"></a>

## UPCGMetadataPartitionKernel::ComputeOutputBindingDataDesc

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataPartitionKernel.h, строка 23 · prototype

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGMetadataPartitionKernel::ComputeOutputBindingDataDesc(FName InOutputPinLabel,UPCGDataBinding * InBinding) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565996)

<a id="sym-575561"></a>

## UPCGMetadataPartitionKernel::ComputeThreadCount

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataPartitionKernel.h, строка 24 · prototype

```
int UPCGMetadataPartitionKernel::ComputeThreadCount(const UPCGDataBinding * Binding) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565997)

<a id="sym-575562"></a>

## UPCGMetadataPartitionKernel::GetSourceFilePath

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataPartitionKernel.h, строка 26 · function

```
const TCHAR * UPCGMetadataPartitionKernel::GetSourceFilePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/PCG/Private/Elements/PCGMetadataPartition.usf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает TEXT("/Plugin/PCG/Private/Elements/PCGMetadataPartition.usf")
```

<a id="sym-575563"></a>

## UPCGMetadataPartitionKernel::GetEntryPoint

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataPartitionKernel.h, строка 27 · function

```
FString UPCGMetadataPartitionKernel::GetEntryPoint() const
```

Возвращает результат TEXT с аргументами "PCGMetadataPartitionCS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает TEXT("PCGMetadataPartitionCS")
```

<a id="sym-575564"></a>

## UPCGMetadataPartitionKernel::CreateAdditionalInputDataInterfaces

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataPartitionKernel.h, строка 28 · prototype

```
void UPCGMetadataPartitionKernel::CreateAdditionalInputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & OutDataInterfaces) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565998)

<a id="sym-575565"></a>

## UPCGMetadataPartitionKernel::SplitGraphAtOutput

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataPartitionKernel.h, строка 30 · function

```
bool UPCGMetadataPartitionKernel::SplitGraphAtOutput() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-575566"></a>

## UPCGMetadataPartitionKernel::GetKernelAttributeKeys

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataPartitionKernel.h, строка 32 · prototype

```
void UPCGMetadataPartitionKernel::GetKernelAttributeKeys(TArray<FPCGKernelAttributeKey> & OutKeys) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565999)

<a id="sym-575567"></a>

## UPCGMetadataPartitionKernel::GetInputPins

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataPartitionKernel.h, строка 33 · prototype

```
void UPCGMetadataPartitionKernel::GetInputPins(TArray<FPCGPinProperties> & OutPins) const
```

[Разбор связанной реализации](symbols-0566.md#sym-566000)

<a id="sym-575568"></a>

## UPCGMetadataPartitionKernel::GetOutputPins

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataPartitionKernel.h, строка 34 · prototype

```
void UPCGMetadataPartitionKernel::GetOutputPins(TArray<FPCGPinPropertiesGPU> & OutPins) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566001)

<a id="sym-575569"></a>

## UPCGMetadataPartitionKernel::PerformStaticValidation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataPartitionKernel.h, строка 38 · prototype

```
bool UPCGMetadataPartitionKernel::PerformStaticValidation()
```

[Разбор связанной реализации](symbols-0567.md#sym-566002)

<a id="sym-575570"></a>

## UPCGMetadataRenameSettings::UPCGMetadataRenameSettings

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRenameElement.h, строка 16 · prototype

```
UPCGMetadataRenameSettings::UPCGMetadataRenameSettings(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0567.md#sym-566003)

<a id="sym-575571"></a>

## UPCGMetadataRenameSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRenameElement.h, строка 19 · prototype

```
void UPCGMetadataRenameSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0567.md#sym-566004)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-575572"></a>

## UPCGMetadataRenameSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRenameElement.h, строка 24 · function

```
FName UPCGMetadataRenameSettings::GetDefaultNodeName() const
```

AST · строки 24–24

```
24 Возвращает FName(TEXT("AttributeRename"))
```

<a id="sym-575573"></a>

## UPCGMetadataRenameSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRenameElement.h, строка 25 · function

```
FText UPCGMetadataRenameSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGMetadataRenameSettings", "NodeTitle", "Attribute Rename". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает NSLOCTEXT("PCGMetadataRenameSettings", "NodeTitle", "Attribute Rename")
```

<a id="sym-575574"></a>

## UPCGMetadataRenameSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRenameElement.h, строка 26 · function

```
EPCGSettingsType UPCGMetadataRenameSettings::GetType() const
```

AST · строки 26–26

```
26 Возвращает EPCGSettingsType::Metadata
```

<a id="sym-575575"></a>

## UPCGMetadataRenameSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRenameElement.h, строка 29 · function

```
bool UPCGMetadataRenameSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-575576"></a>

## UPCGMetadataRenameSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRenameElement.h, строка 30 · prototype

```
FString UPCGMetadataRenameSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566005)

<a id="sym-575577"></a>

## UPCGMetadataRenameSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRenameElement.h, строка 33 · prototype

```
TArray<FPCGPinProperties> UPCGMetadataRenameSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566006)

<a id="sym-575578"></a>

## UPCGMetadataRenameSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRenameElement.h, строка 34 · prototype

```
FPCGElementPtr UPCGMetadataRenameSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566007)

<a id="sym-575579"></a>

## FPCGMetadataRenameElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRenameElement.h, строка 50 · prototype

```
bool FPCGMetadataRenameElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566008)

<a id="sym-575580"></a>

## FPCGMetadataRenameElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRenameElement.h, строка 51 · function

```
EPCGElementExecutionLoopMode FPCGMetadataRenameElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 51–51

```
51 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-575581"></a>

## FPCGMetadataRenameElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRenameElement.h, строка 52 · function

```
bool FPCGMetadataRenameElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-575582"></a>

## PCGMetadataRotatorHelpers::RLerp

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRotatorOpElement.h, строка 26 · prototype

```
FRotator PCGMetadataRotatorHelpers::RLerp(const FRotator & A,const FRotator & B,double Alpha,bool bShortestPath)
```

[Разбор связанной реализации](symbols-0567.md#sym-566009)

Комментарий исходника

```
Taken from Kismet Math Library
```

<a id="sym-575583"></a>

## UPCGMetadataRotatorSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRotatorOpElement.h, строка 36 · prototype

```
void UPCGMetadataRotatorSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0567.md#sym-566017)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-575584"></a>

## UPCGMetadataRotatorSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRotatorOpElement.h, строка 41 · prototype

```
FName UPCGMetadataRotatorSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566024)

<a id="sym-575585"></a>

## UPCGMetadataRotatorSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRotatorOpElement.h, строка 42 · prototype

```
FText UPCGMetadataRotatorSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566025)

<a id="sym-575586"></a>

## UPCGMetadataRotatorSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRotatorOpElement.h, строка 43 · prototype

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGMetadataRotatorSettings::GetPreconfiguredInfo() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566026)

<a id="sym-575587"></a>

## UPCGMetadataRotatorSettings::OnlyExposePreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRotatorOpElement.h, строка 44 · function

```
bool UPCGMetadataRotatorSettings::OnlyExposePreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-575588"></a>

## UPCGMetadataRotatorSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRotatorOpElement.h, строка 46 · prototype

```
FString UPCGMetadataRotatorSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566022)

<a id="sym-575589"></a>

## UPCGMetadataRotatorSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRotatorOpElement.h, строка 47 · prototype

```
void UPCGMetadataRotatorSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfigureInfo)
```

[Разбор связанной реализации](symbols-0567.md#sym-566027)

<a id="sym-575590"></a>

## UPCGMetadataRotatorSettings::GetInputSource

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRotatorOpElement.h, строка 51 · prototype

```
FPCGAttributePropertyInputSelector UPCGMetadataRotatorSettings::GetInputSource(uint32 Index) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566021)

Комментарий исходника

```
~Begin UPCGMetadataSettingsBase interface
```

<a id="sym-575591"></a>

## UPCGMetadataRotatorSettings::GetInputPinLabel

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRotatorOpElement.h, строка 53 · prototype

```
FName UPCGMetadataRotatorSettings::GetInputPinLabel(uint32 Index) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566018)

<a id="sym-575592"></a>

## UPCGMetadataRotatorSettings::GetOperandNum

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRotatorOpElement.h, строка 54 · prototype

```
uint32 UPCGMetadataRotatorSettings::GetOperandNum() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566019)

<a id="sym-575593"></a>

## UPCGMetadataRotatorSettings::IsSupportedInputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRotatorOpElement.h, строка 56 · prototype

```
bool UPCGMetadataRotatorSettings::IsSupportedInputType(uint16 TypeId,uint32 InputIndex,bool & bHasSpecialRequirement) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566020)

<a id="sym-575594"></a>

## UPCGMetadataRotatorSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRotatorOpElement.h, строка 62 · function

```
EPCGChangeType UPCGMetadataRotatorSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 62–62

```
62 Возвращает Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic
```

<a id="sym-575595"></a>

## UPCGMetadataRotatorSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRotatorOpElement.h, строка 64 · prototype

```
FPCGElementPtr UPCGMetadataRotatorSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566029)

<a id="sym-575596"></a>

## UPCGMetadataRotatorSettings::IsPinDefaultValueMetadataTypeValid

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRotatorOpElement.h, строка 69 · prototype

```
bool UPCGMetadataRotatorSettings::IsPinDefaultValueMetadataTypeValid(FName PinLabel,EPCGMetadataTypes DataType) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566023)

<a id="sym-575597"></a>

## UPCGMetadataRotatorSettings::GetPinInitialDefaultValueType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRotatorOpElement.h, строка 71 · prototype

```
EPCGMetadataTypes UPCGMetadataRotatorSettings::GetPinInitialDefaultValueType(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566028)

<a id="sym-575598"></a>

## FPCGMetadataRotatorElement::DoOperation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataRotatorOpElement.h, строка 102 · prototype

```
bool FPCGMetadataRotatorElement::DoOperation(PCGMetadataOps::FOperationData & OperationData) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566030)

<a id="sym-575599"></a>

## UPCGMetadataStringOpSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataStringOpElement.h, строка 39 · prototype

```
void UPCGMetadataStringOpSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0567.md#sym-566040)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-575600"></a>

## UPCGMetadataStringOpSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataStringOpElement.h, строка 44 · prototype

```
FName UPCGMetadataStringOpSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566041)

<a id="sym-575601"></a>

## UPCGMetadataStringOpSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataStringOpElement.h, строка 45 · prototype

```
FText UPCGMetadataStringOpSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566042)

<a id="sym-575602"></a>

## UPCGMetadataStringOpSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataStringOpElement.h, строка 46 · prototype

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGMetadataStringOpSettings::GetPreconfiguredInfo() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566043)

<a id="sym-575603"></a>

## UPCGMetadataStringOpSettings::OnlyExposePreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataStringOpElement.h, строка 47 · function

```
bool UPCGMetadataStringOpSettings::OnlyExposePreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-575604"></a>

## UPCGMetadataStringOpSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataStringOpElement.h, строка 49 · prototype

```
FString UPCGMetadataStringOpSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566039)

<a id="sym-575605"></a>

## UPCGMetadataStringOpSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataStringOpElement.h, строка 50 · prototype

```
void UPCGMetadataStringOpSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfigureInfo)
```

[Разбор связанной реализации](symbols-0567.md#sym-566044)

<a id="sym-575606"></a>

## UPCGMetadataStringOpSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataStringOpElement.h, строка 54 · function

```
EPCGChangeType UPCGMetadataStringOpSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 54–54

```
54 Возвращает Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic
```

<a id="sym-575607"></a>

## UPCGMetadataStringOpSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataStringOpElement.h, строка 56 · prototype

```
FPCGElementPtr UPCGMetadataStringOpSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566045)

<a id="sym-575608"></a>

## UPCGMetadataStringOpSettings::GetInputSource

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataStringOpElement.h, строка 61 · prototype

```
FPCGAttributePropertyInputSelector UPCGMetadataStringOpSettings::GetInputSource(uint32 Index) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566038)

Комментарий исходника

```
~Begin UPCGMetadataSettingsBase interface
```

<a id="sym-575609"></a>

## UPCGMetadataStringOpSettings::GetInputPinLabel

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataStringOpElement.h, строка 63 · prototype

```
FName UPCGMetadataStringOpSettings::GetInputPinLabel(uint32 Index) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566035)

<a id="sym-575610"></a>

## UPCGMetadataStringOpSettings::GetOperandNum

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataStringOpElement.h, строка 64 · prototype

```
uint32 UPCGMetadataStringOpSettings::GetOperandNum() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566036)

<a id="sym-575611"></a>

## UPCGMetadataStringOpSettings::IsSupportedInputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataStringOpElement.h, строка 66 · prototype

```
bool UPCGMetadataStringOpSettings::IsSupportedInputType(uint16 TypeId,uint32 InputIndex,bool & bHasSpecialRequirement) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566037)

<a id="sym-575612"></a>

## UPCGMetadataStringOpSettings::GetOutputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataStringOpElement.h, строка 67 · prototype

```
uint16 UPCGMetadataStringOpSettings::GetOutputType(uint16 InputTypeId) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566046)

<a id="sym-575613"></a>

## UPCGMetadataStringOpSettings::GetPinInitialDefaultValueString

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataStringOpElement.h, строка 72 · prototype

```
FString UPCGMetadataStringOpSettings::GetPinInitialDefaultValueString(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566048)

<a id="sym-575614"></a>

## UPCGMetadataStringOpSettings::GetPinInitialDefaultValueType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataStringOpElement.h, строка 74 · prototype

```
EPCGMetadataTypes UPCGMetadataStringOpSettings::GetPinInitialDefaultValueType(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566047)

<a id="sym-575615"></a>

## UPCGMetadataStringOpSettings::HasSearchCase

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataStringOpElement.h, строка 100 · prototype

```
bool UPCGMetadataStringOpSettings::HasSearchCase() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566049)

<a id="sym-575616"></a>

## UPCGMetadataStringOpSettings::HasTwoOperands

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataStringOpElement.h, строка 104 · prototype

```
bool UPCGMetadataStringOpSettings::HasTwoOperands() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566050)

<a id="sym-575617"></a>

## UPCGMetadataStringOpSettings::HasThreeOperands

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataStringOpElement.h, строка 107 · prototype

```
bool UPCGMetadataStringOpSettings::HasThreeOperands() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566051)

<a id="sym-575618"></a>

## UPCGMetadataStringOpSettings::OutputsBool

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataStringOpElement.h, строка 110 · prototype

```
bool UPCGMetadataStringOpSettings::OutputsBool() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566052)

<a id="sym-575619"></a>

## FPCGMetadataStringOpElement::DoOperation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataStringOpElement.h, строка 116 · prototype

```
bool FPCGMetadataStringOpElement::DoOperation(PCGMetadataOps::FOperationData & OperationData) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566053)

<a id="sym-575620"></a>

## UPCGMetadataTransformSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTransformOpElement.h, строка 38 · prototype

```
void UPCGMetadataTransformSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0567.md#sym-566076)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-575621"></a>

## UPCGMetadataTransformSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTransformOpElement.h, строка 43 · prototype

```
FName UPCGMetadataTransformSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566082)

<a id="sym-575622"></a>

## UPCGMetadataTransformSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTransformOpElement.h, строка 44 · prototype

```
FText UPCGMetadataTransformSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566083)

<a id="sym-575623"></a>

## UPCGMetadataTransformSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTransformOpElement.h, строка 45 · prototype

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGMetadataTransformSettings::GetPreconfiguredInfo() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566084)

<a id="sym-575624"></a>

## UPCGMetadataTransformSettings::OnlyExposePreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTransformOpElement.h, строка 46 · function

```
bool UPCGMetadataTransformSettings::OnlyExposePreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-575625"></a>

## UPCGMetadataTransformSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTransformOpElement.h, строка 48 · prototype

```
FString UPCGMetadataTransformSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566081)

<a id="sym-575626"></a>

## UPCGMetadataTransformSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTransformOpElement.h, строка 49 · prototype

```
void UPCGMetadataTransformSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfigureInfo)
```

[Разбор связанной реализации](symbols-0567.md#sym-566085)

<a id="sym-575627"></a>

## UPCGMetadataTransformSettings::GetInputSource

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTransformOpElement.h, строка 53 · prototype

```
FPCGAttributePropertyInputSelector UPCGMetadataTransformSettings::GetInputSource(uint32 Index) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566080)

Комментарий исходника

```
~Begin UPCGMetadataSettingsBase interface
```

<a id="sym-575628"></a>

## UPCGMetadataTransformSettings::GetInputPinLabel

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTransformOpElement.h, строка 55 · prototype

```
FName UPCGMetadataTransformSettings::GetInputPinLabel(uint32 Index) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566077)

<a id="sym-575629"></a>

## UPCGMetadataTransformSettings::GetOperandNum

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTransformOpElement.h, строка 56 · prototype

```
uint32 UPCGMetadataTransformSettings::GetOperandNum() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566078)

<a id="sym-575630"></a>

## UPCGMetadataTransformSettings::IsSupportedInputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTransformOpElement.h, строка 58 · prototype

```
bool UPCGMetadataTransformSettings::IsSupportedInputType(uint16 TypeId,uint32 InputIndex,bool & bHasSpecialRequirement) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566079)

<a id="sym-575631"></a>

## UPCGMetadataTransformSettings::IsPinDefaultValueEnabled

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTransformOpElement.h, строка 62 · prototype

```
bool UPCGMetadataTransformSettings::IsPinDefaultValueEnabled(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566086)

Комментарий исходника

```
~Begin IPCGSettingsDefaultValueProvider interface
```

<a id="sym-575632"></a>

## UPCGMetadataTransformSettings::GetPinDefaultValueType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTransformOpElement.h, строка 63 · prototype

```
EPCGMetadataTypes UPCGMetadataTransformSettings::GetPinDefaultValueType(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566087)

<a id="sym-575633"></a>

## UPCGMetadataTransformSettings::GetPinInitialDefaultValueType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTransformOpElement.h, строка 64 · prototype

```
EPCGMetadataTypes UPCGMetadataTransformSettings::GetPinInitialDefaultValueType(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566088)

<a id="sym-575634"></a>

## UPCGMetadataTransformSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTransformOpElement.h, строка 69 · function

```
EPCGChangeType UPCGMetadataTransformSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 69–69

```
69 Возвращает Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic
```

<a id="sym-575635"></a>

## UPCGMetadataTransformSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTransformOpElement.h, строка 71 · prototype

```
FPCGElementPtr UPCGMetadataTransformSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566089)

<a id="sym-575636"></a>

## FPCGMetadataTransformElement::DoOperation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTransformOpElement.h, строка 105 · prototype

```
bool FPCGMetadataTransformElement::DoOperation(PCGMetadataOps::FOperationData & OperationData) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566090)

<a id="sym-575637"></a>

## UPCGMetadataTrigSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTrigOpElement.h, строка 30 · prototype

```
void UPCGMetadataTrigSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0567.md#sym-566096)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-575638"></a>

## UPCGMetadataTrigSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTrigOpElement.h, строка 35 · prototype

```
FName UPCGMetadataTrigSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566103)

<a id="sym-575639"></a>

## UPCGMetadataTrigSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTrigOpElement.h, строка 36 · prototype

```
FText UPCGMetadataTrigSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566104)

<a id="sym-575640"></a>

## UPCGMetadataTrigSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTrigOpElement.h, строка 37 · prototype

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGMetadataTrigSettings::GetPreconfiguredInfo() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566105)

<a id="sym-575641"></a>

## UPCGMetadataTrigSettings::OnlyExposePreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTrigOpElement.h, строка 38 · function

```
bool UPCGMetadataTrigSettings::OnlyExposePreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-575642"></a>

## UPCGMetadataTrigSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTrigOpElement.h, строка 40 · prototype

```
FString UPCGMetadataTrigSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566102)

<a id="sym-575643"></a>

## UPCGMetadataTrigSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTrigOpElement.h, строка 41 · prototype

```
void UPCGMetadataTrigSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfigureInfo)
```

[Разбор связанной реализации](symbols-0567.md#sym-566106)

<a id="sym-575644"></a>

## UPCGMetadataTrigSettings::GetInputSource

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTrigOpElement.h, строка 45 · prototype

```
FPCGAttributePropertyInputSelector UPCGMetadataTrigSettings::GetInputSource(uint32 Index) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566100)

Комментарий исходника

```
~Begin UPCGMetadataSettingsBase interface
```

<a id="sym-575645"></a>

## UPCGMetadataTrigSettings::GetInputPinLabel

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTrigOpElement.h, строка 47 · prototype

```
FName UPCGMetadataTrigSettings::GetInputPinLabel(uint32 Index) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566097)

<a id="sym-575646"></a>

## UPCGMetadataTrigSettings::GetOperandNum

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTrigOpElement.h, строка 48 · prototype

```
uint32 UPCGMetadataTrigSettings::GetOperandNum() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566098)

<a id="sym-575647"></a>

## UPCGMetadataTrigSettings::IsSupportedInputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTrigOpElement.h, строка 50 · prototype

```
bool UPCGMetadataTrigSettings::IsSupportedInputType(uint16 TypeId,uint32 InputIndex,bool & bHasSpecialRequirement) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566099)

<a id="sym-575648"></a>

## UPCGMetadataTrigSettings::GetOutputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTrigOpElement.h, строка 51 · prototype

```
uint16 UPCGMetadataTrigSettings::GetOutputType(uint16 InputTypeId) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566101)

<a id="sym-575649"></a>

## UPCGMetadataTrigSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTrigOpElement.h, строка 57 · function

```
EPCGChangeType UPCGMetadataTrigSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 57–57

```
57 Возвращает Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic
```

<a id="sym-575650"></a>

## UPCGMetadataTrigSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTrigOpElement.h, строка 59 · prototype

```
FPCGElementPtr UPCGMetadataTrigSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566107)

<a id="sym-575651"></a>

## UPCGMetadataTrigSettings::GetPinInitialDefaultValueType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTrigOpElement.h, строка 63 · function

```
EPCGMetadataTypes UPCGMetadataTrigSettings::GetPinInitialDefaultValueType(FName PinLabel) const
```

AST · строки 63–63

```
63 Возвращает EPCGMetadataTypes::Double
```

<a id="sym-575652"></a>

## FPCGMetadataTrigElement::DoOperation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataTrigOpElement.h, строка 88 · prototype

```
bool FPCGMetadataTrigElement::DoOperation(PCGMetadataOps::FOperationData & OperationData) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566108)

<a id="sym-575653"></a>

## UPCGMetadataVectorSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataVectorOpElement.h, строка 39 · prototype

```
void UPCGMetadataVectorSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0567.md#sym-566116)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-575654"></a>

## UPCGMetadataVectorSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataVectorOpElement.h, строка 44 · prototype

```
FName UPCGMetadataVectorSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566122)

<a id="sym-575655"></a>

## UPCGMetadataVectorSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataVectorOpElement.h, строка 45 · prototype

```
FText UPCGMetadataVectorSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566123)

<a id="sym-575656"></a>

## UPCGMetadataVectorSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataVectorOpElement.h, строка 46 · prototype

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGMetadataVectorSettings::GetPreconfiguredInfo() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566124)

<a id="sym-575657"></a>

## UPCGMetadataVectorSettings::OnlyExposePreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataVectorOpElement.h, строка 47 · function

```
bool UPCGMetadataVectorSettings::OnlyExposePreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-575658"></a>

## UPCGMetadataVectorSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataVectorOpElement.h, строка 49 · prototype

```
FString UPCGMetadataVectorSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566121)

<a id="sym-575659"></a>

## UPCGMetadataVectorSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataVectorOpElement.h, строка 50 · prototype

```
void UPCGMetadataVectorSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfigureInfo)
```

[Разбор связанной реализации](symbols-0567.md#sym-566125)

<a id="sym-575660"></a>

## UPCGMetadataVectorSettings::GetInputSource

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataVectorOpElement.h, строка 54 · prototype

```
FPCGAttributePropertyInputSelector UPCGMetadataVectorSettings::GetInputSource(uint32 Index) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566120)

Комментарий исходника

```
~Begin UPCGMetadataSettingsBase interface
```

<a id="sym-575661"></a>

## UPCGMetadataVectorSettings::GetInputPinLabel

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataVectorOpElement.h, строка 56 · prototype

```
FName UPCGMetadataVectorSettings::GetInputPinLabel(uint32 Index) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566117)

<a id="sym-575662"></a>

## UPCGMetadataVectorSettings::GetOperandNum

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataVectorOpElement.h, строка 57 · prototype

```
uint32 UPCGMetadataVectorSettings::GetOperandNum() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566118)

<a id="sym-575663"></a>

## UPCGMetadataVectorSettings::IsSupportedInputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataVectorOpElement.h, строка 59 · prototype

```
bool UPCGMetadataVectorSettings::IsSupportedInputType(uint16 TypeId,uint32 InputIndex,bool & bHasSpecialRequirement) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566119)

<a id="sym-575664"></a>

## UPCGMetadataVectorSettings::GetOutputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataVectorOpElement.h, строка 60 · prototype

```
uint16 UPCGMetadataVectorSettings::GetOutputType(uint16 InputTypeId) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566129)

<a id="sym-575665"></a>

## UPCGMetadataVectorSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataVectorOpElement.h, строка 66 · function

```
EPCGChangeType UPCGMetadataVectorSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 66–66

```
66 Возвращает Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic
```

<a id="sym-575666"></a>

## UPCGMetadataVectorSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataVectorOpElement.h, строка 68 · prototype

```
FPCGElementPtr UPCGMetadataVectorSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566128)

<a id="sym-575667"></a>

## UPCGMetadataVectorSettings::IsPinDefaultValueEnabled

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataVectorOpElement.h, строка 72 · prototype

```
bool UPCGMetadataVectorSettings::IsPinDefaultValueEnabled(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566126)

Комментарий исходника

```
~Begin IPCGSettingsDefaultValueProvider interface
```

<a id="sym-575668"></a>

## UPCGMetadataVectorSettings::GetPinInitialDefaultValueType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataVectorOpElement.h, строка 73 · prototype

```
EPCGMetadataTypes UPCGMetadataVectorSettings::GetPinInitialDefaultValueType(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566127)

<a id="sym-575669"></a>

## FPCGMetadataVectorElement::DoOperation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGMetadataVectorOpElement.h, строка 104 · prototype

```
bool FPCGMetadataVectorElement::DoOperation(PCGMetadataOps::FOperationData & OperationData) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566130)

<a id="sym-575670"></a>

## UPCGParseStringSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGParseString.h, строка 21 · prototype

```
FName UPCGParseStringSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567260)

<a id="sym-575671"></a>

## UPCGParseStringSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGParseString.h, строка 22 · prototype

```
FText UPCGParseStringSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567261)

<a id="sym-575672"></a>

## UPCGParseStringSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGParseString.h, строка 23 · prototype

```
FText UPCGParseStringSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567262)

<a id="sym-575673"></a>

## UPCGParseStringSettings::HasFlippedTitleLines

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGParseString.h, строка 26 · function

```
bool UPCGParseStringSettings::HasFlippedTitleLines() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-575674"></a>

## UPCGParseStringSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGParseString.h, строка 27 · prototype

```
FString UPCGParseStringSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567263)

<a id="sym-575675"></a>

## UPCGParseStringSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGParseString.h, строка 30 · prototype

```
FPCGElementPtr UPCGParseStringSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567264)

<a id="sym-575676"></a>

## UPCGParseStringSettings::GetInputSource

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGParseString.h, строка 35 · prototype

```
FPCGAttributePropertyInputSelector UPCGParseStringSettings::GetInputSource(uint32 Index) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567265)

Комментарий исходника

```
~Begin UPCGMetadataSettingsBase interface
```

<a id="sym-575677"></a>

## UPCGParseStringSettings::IsSupportedInputType

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGParseString.h, строка 36 · prototype

```
bool UPCGParseStringSettings::IsSupportedInputType(uint16 TypeId,uint32 InputIndex,bool & bHasSpecialRequirement) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567266)

<a id="sym-575678"></a>

## UPCGParseStringSettings::HasDifferentOutputTypes

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGParseString.h, строка 37 · function

```
bool UPCGParseStringSettings::HasDifferentOutputTypes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-575679"></a>

## UPCGParseStringSettings::GetAllOutputTypes

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGParseString.h, строка 38 · prototype

```
TArray<uint16> UPCGParseStringSettings::GetAllOutputTypes() const
```

[Разбор связанной реализации](symbols-0568.md#sym-567267)

<a id="sym-575680"></a>

## UPCGParseStringSettings::DefaultValuesAreEnabled

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGParseString.h, строка 42 · function

```
bool UPCGParseStringSettings::DefaultValuesAreEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-575681"></a>

## FPCGParseStringElement::DoOperation

Plugins/PCG/Source/PCG/Public/Elements/Metadata/PCGParseString.h, строка 56 · prototype

```
bool FPCGParseStringElement::DoOperation(PCGMetadataOps::FOperationData & OperationData) const
```

[Разбор связанной реализации](symbols-0568.md#sym-567268)

<a id="sym-575682"></a>

## FPCGCustomSelectionKey::FPCGCustomSelectionKey

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 79 · prototype

```
FPCGCustomSelectionKey::FPCGCustomSelectionKey()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-575683"></a>

## FPCGCustomSelectionKey::~FPCGCustomSelectionKey

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 80 · prototype

```
FPCGCustomSelectionKey::~FPCGCustomSelectionKey()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-575684"></a>

## FPCGCustomSelectionKey::IsMatching

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 82 · function

```
bool FPCGCustomSelectionKey::IsMatching(const FPCGCustomSelectionKey & InSelectionKey) const
```

AST · строки 82–90

```
84 Если (GetScriptStruct() != InSelectionKey.GetScriptStruct())
86   Возвращает false
89 Возвращает IsMatchingInternal(InSelectionKey)
```

<a id="sym-575685"></a>

## FPCGCustomSelectionKey::Equals

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 92 · function

```
bool FPCGCustomSelectionKey::Equals(const FPCGCustomSelectionKey & InSelectionKey) const
```

AST · строки 92–100

```
94 Если (GetScriptStruct() != InSelectionKey.GetScriptStruct())
96   Возвращает false
99 Возвращает EqualsInternal(InSelectionKey)
```

<a id="sym-575686"></a>

## FPCGCustomSelectionKey::CastTo

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 103 · function

```
T * FPCGCustomSelectionKey::CastTo()
```

AST · строки 103–106

```
105 Возвращает GetScriptStruct() == T::StaticStruct() ? StaticCast<T*>(this) : nullptr
```

<a id="sym-575687"></a>

## FPCGCustomSelectionKey::CastTo

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 109 · function

```
const T * FPCGCustomSelectionKey::CastTo() const
```

AST · строки 109–112

```
111 Возвращает GetScriptStruct() == T::StaticStruct() ? StaticCast<const T*>(this) : nullptr
```

<a id="sym-575688"></a>

## FPCGCustomSelectionKey::GetScriptStruct

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 116 · function

```
UScriptStruct * FPCGCustomSelectionKey::GetScriptStruct() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 116–116

```
116 Возвращает nullptr
```

<a id="sym-575689"></a>

## FPCGSelectionKey::FPCGSelectionKey

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 145 · prototype

```
FPCGSelectionKey::FPCGSelectionKey()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-575690"></a>

## FPCGSelectionKey::FPCGSelectionKey

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 148 · prototype

```
UE_API FPCGSelectionKey::FPCGSelectionKey(const FPCGActorSelectorSettings & InActorSelector)
```

[Разбор связанной реализации](symbols-0567.md#sym-566153)

Комментарий исходника

```
For all filters except FromInput
```

<a id="sym-575691"></a>

## FPCGSelectionKey::FPCGSelectionKey

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 151 · prototype

```
UE_API FPCGSelectionKey::FPCGSelectionKey(EPCGActorFilter InFilter)
```

[Разбор связанной реализации](symbols-0567.md#sym-566154)

Комментарий исходника

```
For all filters others than AllWorldActor. For AllWorldActors Filter, use the other constructors.
```

<a id="sym-575692"></a>

## FPCGSelectionKey::FPCGSelectionKey

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 152 · prototype

```
UE_API FPCGSelectionKey::FPCGSelectionKey(FName InTag)
```

[Разбор связанной реализации](symbols-0567.md#sym-566155)

<a id="sym-575693"></a>

## FPCGSelectionKey::FPCGSelectionKey

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 153 · prototype

```
UE_API FPCGSelectionKey::FPCGSelectionKey(TSubclassOf<UObject> InSelectionClass)
```

[Разбор связанной реализации](symbols-0567.md#sym-566156)

<a id="sym-575694"></a>

## FPCGSelectionKey::CreateFromPath

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 155 · prototype

```
UE_API FPCGSelectionKey FPCGSelectionKey::CreateFromPath(const FSoftObjectPath & InObjectPath)
```

[Разбор связанной реализации](symbols-0567.md#sym-566157)

<a id="sym-575695"></a>

## FPCGSelectionKey::CreateFromPath

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 156 · prototype

```
UE_API FPCGSelectionKey FPCGSelectionKey::CreateFromPath(FSoftObjectPath && InObjectPath)
```

[Разбор связанной реализации](symbols-0567.md#sym-566158)

<a id="sym-575696"></a>

## FPCGSelectionKey::CreateFromObjectPtr

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 157 · prototype

```
UE_API FPCGSelectionKey FPCGSelectionKey::CreateFromObjectPtr(const UObject * InObject)
```

[Разбор связанной реализации](symbols-0567.md#sym-566159)

<a id="sym-575697"></a>

## FPCGSelectionKey::operator ==

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 159 · prototype

```
UE_API bool FPCGSelectionKey::operator ==(const FPCGSelectionKey & InOther) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566171)

<a id="sym-575698"></a>

## FPCGSelectionKey::IsMatching

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 164 · prototype

```
UE_API bool FPCGSelectionKey::IsMatching(const FPCGSelectionKey & InSelectionKey,const IPCGGraphExecutionSource * InExecutionSource) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566162)

<a id="sym-575699"></a>

## FPCGSelectionKey::IsMatching

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 165 · prototype

```
UE_API bool FPCGSelectionKey::IsMatching(const FPCGSelectionKey & InSelectionKey,const TSet<FName> & InRemovedTags,const TSet<IPCGGraphExecutionSource * > & InExecutionSources,TSet<IPCGGraphExecutionSource * > * OptionalExecutionSources=nullptr) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566170)

<a id="sym-575700"></a>

## FPCGSelectionKey::SetExtraDependency

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 167 · prototype

```
UE_API void FPCGSelectionKey::SetExtraDependency(const UClass * InExtraDependency)
```

[Разбор связанной реализации](symbols-0567.md#sym-566160)

<a id="sym-575701"></a>

## FPCGSelectionKey::UpdateAfterTagChange

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 168 · prototype

```
UE_API void FPCGSelectionKey::UpdateAfterTagChange()
```

[Разбор связанной реализации](symbols-0567.md#sym-566172)

<a id="sym-575702"></a>

## FPCGSelectionKey::GetObjectFromPath

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 170 · prototype

```
UE_API const UObject * FPCGSelectionKey::GetObjectFromPath() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566173)

<a id="sym-575703"></a>

## FPCGSelectionKey::IsMatching

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 201 · prototype

```
UE_API bool FPCGSelectionKey::IsMatching(const FPCGSelectionKey & InSelectionKey,const TSet<FName> & InRemovedTags,const TSet<UPCGComponent * > & InComponents,TSet<UPCGComponent * > * OptionalMatchedComponents=nullptr) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566166)

Комментарий исходника

```
Deprecated methods
```

<a id="sym-575704"></a>

## FPCGSelectionKey::IsMatching

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 204 · prototype

```
UE_API bool FPCGSelectionKey::IsMatching(const UObject * InObject,const FSoftObjectPath & InObjectPath,const UPCGComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566161)

<a id="sym-575705"></a>

## FPCGSelectionKey::IsMatching

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 206 · prototype

```
UE_API bool FPCGSelectionKey::IsMatching(const UObject * InObject,const FSoftObjectPath & InObjectPath,const TSet<FName> & InRemovedTags,const TSet<UPCGComponent * > & InComponents,TSet<UPCGComponent * > * OptionalMatchedComponents=nullptr) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566165)

<a id="sym-575706"></a>

## operator <<

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 214 · prototype

```
FArchive & operator <<(FArchive & Ar,FPCGSelectionKey & Key)
```

[Разбор связанной реализации](symbols-0567.md#sym-566174)

<a id="sym-575707"></a>

## FPCGActorSelectorSettings::GetTaskName

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 285 · prototype

```
UE_API FText FPCGActorSelectorSettings::GetTaskName() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566177)

<a id="sym-575708"></a>

## FPCGActorSelectorSettings::GetTaskNameSuffix

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 286 · prototype

```
UE_API FText FPCGActorSelectorSettings::GetTaskNameSuffix() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566178)

<a id="sym-575709"></a>

## FPCGActorSelectorSettings::GetAssociatedKey

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 289 · prototype

```
UE_API FPCGSelectionKey FPCGActorSelectorSettings::GetAssociatedKey() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566179)

<a id="sym-575710"></a>

## FPCGActorSelectorSettings::ReconstructFromKey

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 290 · prototype

```
UE_API FPCGActorSelectorSettings FPCGActorSelectorSettings::ReconstructFromKey(const FPCGSelectionKey & InKey)
```

[Разбор связанной реализации](symbols-0567.md#sym-566180)

<a id="sym-575711"></a>

## FPCGActorSelectorSettings::PrepareForFiltering

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 292 · prototype

```
UE_API void FPCGActorSelectorSettings::PrepareForFiltering(bool bForce=false) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566181)

<a id="sym-575712"></a>

## FPCGActorSelectorSettings::MatchesTag

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 293 · prototype

```
UE_API bool FPCGActorSelectorSettings::MatchesTag(AActor * Actor) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566182)

<a id="sym-575713"></a>

## FPCGComponentSelectorSettings::FilterComponent

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 326 · prototype

```
UE_API bool FPCGComponentSelectorSettings::FilterComponent(UActorComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566184)

<a id="sym-575714"></a>

## FPCGComponentSelectorSettings::FilterActor

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 327 · prototype

```
UE_API bool FPCGComponentSelectorSettings::FilterActor(AActor * InActor) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566185)

<a id="sym-575715"></a>

## FPCGComponentSelectorSettings::FilterComponents

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 328 · prototype

```
UE_API TArray<UActorComponent * > FPCGComponentSelectorSettings::FilterComponents(TArrayView<UActorComponent * > InComponents) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566186)

<a id="sym-575716"></a>

## FPCGComponentSelectorSettings::PrepareForFiltering

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 330 · prototype

```
UE_API void FPCGComponentSelectorSettings::PrepareForFiltering(bool bForce=false) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566183)

<a id="sym-575717"></a>

## PCGActorSelector::FindActors

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 341 · prototype

```
TArray<AActor * > PCGActorSelector::FindActors(const FPCGActorSelectorSettings & Settings,const IPCGGraphExecutionSource * InExecutionSource,const TFunction<bool (const AActor *)> & BoundsCheck,const TFunction<bool (const AActor *)> & SelfIgnoreCheck,TArrayView<AActor * > InputActors=TArrayView<AActor * > ())
```

[Разбор связанной реализации](symbols-0567.md#sym-566148)

Комментарий исходника

```
Simple actor filtering
```

<a id="sym-575718"></a>

## PCGActorSelector::FindActor

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 342 · prototype

```
AActor * PCGActorSelector::FindActor(const FPCGActorSelectorSettings & InSettings,const IPCGGraphExecutionSource * InExecutionSource,const TFunction<bool (const AActor *)> & BoundsCheck,const TFunction<bool (const AActor *)> & SelfIgnoreCheck,TArrayView<AActor * > InputActors=TArrayView<AActor * > ())
```

[Разбор связанной реализации](symbols-0567.md#sym-566152)

<a id="sym-575719"></a>

## PCGActorSelector::FindActors

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 345 · prototype

```
TArray<AActor * > PCGActorSelector::FindActors(const FPCGActorSelectorSettings * ActorSettings,const FPCGComponentSelectorSettings * ComponentSettings,const IPCGGraphExecutionSource * InExecutionSource,const TFunction<bool (const AActor *)> & BoundsCheck,const TFunction<bool (const AActor *)> & SelfIgnoreCheck,TArrayView<AActor * > InputActors=TArrayView<AActor * > ())
```

[Разбор связанной реализации](symbols-0567.md#sym-566151)

Комментарий исходника

```
Actor + Component filtering
```

<a id="sym-575720"></a>

## PCGActorSelector::FilterActors

Plugins/PCG/Source/PCG/Public/Elements/PCGActorSelector.h, строка 348 · prototype

```
TArray<AActor * > PCGActorSelector::FilterActors(const FPCGComponentSelectorSettings & ComponentSettings,TArrayView<AActor * > InActors)
```

[Разбор связанной реализации](symbols-0567.md#sym-566150)

Комментарий исходника

```
Additional filter methods
```

<a id="sym-575721"></a>

## UPCGAddComponentSettings::UPCGAddComponentSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGAddComponent.h, строка 33 · prototype

```
UPCGAddComponentSettings::UPCGAddComponentSettings(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0567.md#sym-566188)

<a id="sym-575722"></a>

## UPCGAddComponentSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGAddComponent.h, строка 36 · prototype

```
void UPCGAddComponentSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0567.md#sym-566189)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-575723"></a>

## UPCGAddComponentSettings::BeginDestroy

Plugins/PCG/Source/PCG/Public/Elements/PCGAddComponent.h, строка 37 · prototype

```
void UPCGAddComponentSettings::BeginDestroy()
```

[Разбор связанной реализации](symbols-0567.md#sym-566190)

<a id="sym-575724"></a>

## UPCGAddComponentSettings::PreEditChange

Plugins/PCG/Source/PCG/Public/Elements/PCGAddComponent.h, строка 39 · prototype

```
void UPCGAddComponentSettings::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0567.md#sym-566191)

<a id="sym-575725"></a>

## UPCGAddComponentSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGAddComponent.h, строка 40 · prototype

```
void UPCGAddComponentSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0567.md#sym-566192)

<a id="sym-575726"></a>

## UPCGAddComponentSettings::PreEditUndo

Plugins/PCG/Source/PCG/Public/Elements/PCGAddComponent.h, строка 41 · prototype

```
void UPCGAddComponentSettings::PreEditUndo()
```

[Разбор связанной реализации](symbols-0567.md#sym-566193)

<a id="sym-575727"></a>

## UPCGAddComponentSettings::PostEditUndo

Plugins/PCG/Source/PCG/Public/Elements/PCGAddComponent.h, строка 42 · prototype

```
void UPCGAddComponentSettings::PostEditUndo()
```

[Разбор связанной реализации](symbols-0567.md#sym-566194)

<a id="sym-575728"></a>

## UPCGAddComponentSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGAddComponent.h, строка 48 · function

```
FName UPCGAddComponentSettings::GetDefaultNodeName() const
```

AST · строки 48–48

```
48 Возвращает FName(TEXT("AddComponent"))
```

<a id="sym-575729"></a>

## UPCGAddComponentSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGAddComponent.h, строка 49 · function

```
FText UPCGAddComponentSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGAddComponentElement", "NodeTitle", "Add Component". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает NSLOCTEXT("PCGAddComponentElement", "NodeTitle", "Add Component")
```

<a id="sym-575730"></a>

## UPCGAddComponentSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGAddComponent.h, строка 50 · function

```
FText UPCGAddComponentSettings::GetNodeTooltipText() const
```

AST · строки 50–50

```
50 Возвращает NSLOCTEXT("PCGAddComponentElement", "NodeTooltip", "Adds component(s) to specified target actor(s).")
```

<a id="sym-575731"></a>

## UPCGAddComponentSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGAddComponent.h, строка 51 · function

```
EPCGSettingsType UPCGAddComponentSettings::GetType() const
```

AST · строки 51–51

```
51 Возвращает EPCGSettingsType::Generic
```

<a id="sym-575732"></a>

## UPCGAddComponentSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGAddComponent.h, строка 55 · prototype

```
TArray<FPCGPinProperties> UPCGAddComponentSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566195)

<a id="sym-575733"></a>

## UPCGAddComponentSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGAddComponent.h, строка 56 · prototype

```
TArray<FPCGPinProperties> UPCGAddComponentSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566196)

<a id="sym-575734"></a>

## UPCGAddComponentSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGAddComponent.h, строка 57 · prototype

```
FPCGElementPtr UPCGAddComponentSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566197)

<a id="sym-575735"></a>

## UPCGAddComponentSettings::SetTemplateComponentClass

Plugins/PCG/Source/PCG/Public/Elements/PCGAddComponent.h, строка 61 · prototype

```
void UPCGAddComponentSettings::SetTemplateComponentClass(const TSubclassOf<UActorComponent> & InTemplateComponentClass)
```

[Разбор связанной реализации](symbols-0567.md#sym-566202)

<a id="sym-575736"></a>

## UPCGAddComponentSettings::SetAllowTemplateComponentEditing

Plugins/PCG/Source/PCG/Public/Elements/PCGAddComponent.h, строка 62 · prototype

```
void UPCGAddComponentSettings::SetAllowTemplateComponentEditing(bool bInAllowTemplateComponentEditing)
```

[Разбор связанной реализации](symbols-0567.md#sym-566203)

<a id="sym-575737"></a>

## UPCGAddComponentSettings::GetTemplateComponentClass

Plugins/PCG/Source/PCG/Public/Elements/PCGAddComponent.h, строка 63 · function

```
const TSubclassOf<UActorComponent> & UPCGAddComponentSettings::GetTemplateComponentClass() const
```

Границы Ctags · строки 63–63

```
63 Возвращает TemplateComponentClass
```

<a id="sym-575738"></a>

## UPCGAddComponentSettings::GetAllowTemplateComponentEditing

Plugins/PCG/Source/PCG/Public/Elements/PCGAddComponent.h, строка 64 · function

```
bool UPCGAddComponentSettings::GetAllowTemplateComponentEditing() const
```

AST · строки 64–64

```
64 Возвращает bAllowTemplateComponentEditing
```

<a id="sym-575739"></a>

## UPCGAddComponentSettings::OnObjectsReplaced

Plugins/PCG/Source/PCG/Public/Elements/PCGAddComponent.h, строка 68 · prototype

```
void UPCGAddComponentSettings::OnObjectsReplaced(const TMap<UObject *,UObject * > & InOldToNewInstances)
```

[Разбор связанной реализации](symbols-0567.md#sym-566198)

<a id="sym-575740"></a>

## UPCGAddComponentSettings::SetupOnBlueprintChangedEvent

Plugins/PCG/Source/PCG/Public/Elements/PCGAddComponent.h, строка 69 · prototype

```
void UPCGAddComponentSettings::SetupOnBlueprintChangedEvent()
```

[Разбор связанной реализации](symbols-0567.md#sym-566199)

<a id="sym-575741"></a>

## UPCGAddComponentSettings::TeardownOnBlueprintChangedEvent

Plugins/PCG/Source/PCG/Public/Elements/PCGAddComponent.h, строка 70 · prototype

```
void UPCGAddComponentSettings::TeardownOnBlueprintChangedEvent()
```

[Разбор связанной реализации](symbols-0567.md#sym-566200)

<a id="sym-575742"></a>

## UPCGAddComponentSettings::RefreshTemplateComponent

Plugins/PCG/Source/PCG/Public/Elements/PCGAddComponent.h, строка 71 · prototype

```
void UPCGAddComponentSettings::RefreshTemplateComponent()
```

[Разбор связанной реализации](symbols-0567.md#sym-566201)

<a id="sym-575743"></a>

## UPCGAddComponentSettings::CanEditActorReference

Plugins/PCG/Source/PCG/Public/Elements/PCGAddComponent.h, строка 109 · prototype

```
bool UPCGAddComponentSettings::CanEditActorReference() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566206)

<a id="sym-575744"></a>

## FPCGAddComponentElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGAddComponent.h, строка 121 · function

```
bool FPCGAddComponentElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 121–121

```
121 Возвращает true
```

<a id="sym-575745"></a>

## FPCGAddComponentElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGAddComponent.h, строка 122 · function

```
bool FPCGAddComponentElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 122–122

```
122 Возвращает false
```

<a id="sym-575746"></a>

## FPCGAddComponentElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGAddComponent.h, строка 125 · prototype

```
bool FPCGAddComponentElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566204)

<a id="sym-575747"></a>

## FPCGAddComponentElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGAddComponent.h, строка 126 · function

```
bool FPCGAddComponentElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 126–126

```
126 Возвращает true
```

<a id="sym-575748"></a>

## FPCGAddComponentElement::AddComponents

Plugins/PCG/Source/PCG/Public/Elements/PCGAddComponent.h, строка 129 · prototype

```
void FPCGAddComponentElement::AddComponents(FPCGAddComponentContext * Context,const UPCGData * OriginalData,const UPCGAddComponentSettings * Settings,const IPCGAttributeAccessor * TransformAccessor,const IPCGAttributeAccessorKeys * TransformKeys,const IPCGAttributeAccessor * ClassAccessor,const IPCGAttributeAccessorKeys * ClassKeys,const IPCGAttributeAccessor * TargetActorAccessor,const IPCGAttributeAccessorKeys * TargetActorKeys,IPCGAttributeAccessor * OutputComponentAccessor,IPCGAttributeAccessorKeys * OutputComponentKeys) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566205)

<a id="sym-575749"></a>

## UPCGAddTagSettings::ApplyDeprecation

Plugins/PCG/Source/PCG/Public/Elements/PCGAddTag.h, строка 20 · prototype

```
void UPCGAddTagSettings::ApplyDeprecation(UPCGNode * InOutNode)
```

[Разбор связанной реализации](symbols-0567.md#sym-566207)

<a id="sym-575750"></a>

## UPCGAddTagSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGAddTag.h, строка 22 · function

```
FName UPCGAddTagSettings::GetDefaultNodeName() const
```

AST · строки 22–22

```
22 Возвращает FName(TEXT("AddTags"))
```

<a id="sym-575751"></a>

## UPCGAddTagSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGAddTag.h, строка 23 · function

```
FText UPCGAddTagSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGAddTagElement", "NodeTitle", "Add Tags". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает NSLOCTEXT("PCGAddTagElement", "NodeTitle", "Add Tags")
```

<a id="sym-575752"></a>

## UPCGAddTagSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGAddTag.h, строка 24 · function

```
FText UPCGAddTagSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGAddTagElement", "NodeTooltip", "Applies the specified tags on the output data.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает NSLOCTEXT("PCGAddTagElement", "NodeTooltip", "Applies the specified tags on the output data.")
```

<a id="sym-575753"></a>

## UPCGAddTagSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGAddTag.h, строка 25 · function

```
EPCGSettingsType UPCGAddTagSettings::GetType() const
```

AST · строки 25–25

```
25 Возвращает EPCGSettingsType::Generic
```

<a id="sym-575754"></a>

## UPCGAddTagSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGAddTag.h, строка 27 · function

```
bool UPCGAddTagSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-575755"></a>

## UPCGAddTagSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGAddTag.h, строка 30 · prototype

```
TArray<FPCGPinProperties> UPCGAddTagSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566208)

<a id="sym-575756"></a>

## UPCGAddTagSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGAddTag.h, строка 31 · prototype

```
FPCGElementPtr UPCGAddTagSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566209)

<a id="sym-575757"></a>

## UPCGAddTagSettings::IsGPUFriendly

Plugins/PCG/Source/PCG/Public/Elements/PCGAddTag.h, строка 33 · function

```
bool UPCGAddTagSettings::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-575758"></a>

## FPCGAddTagElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGAddTag.h, строка 63 · prototype

```
bool FPCGAddTagElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566210)

<a id="sym-575759"></a>

## FPCGAddTagElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGAddTag.h, строка 64 · function

```
EPCGElementExecutionLoopMode FPCGAddTagElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 64–64

```
64 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-575760"></a>

## FPCGAddTagElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGAddTag.h, строка 65 · function

```
bool FPCGAddTagElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–65

```
65 Возвращает true
```

<a id="sym-575761"></a>

## FPCGAddTagElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/PCGAddTag.h, строка 66 · function

```
bool FPCGAddTagElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–66

```
66 Возвращает true
```

<a id="sym-575762"></a>

## UPCGAlignPointsSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGAlignPoints.h, строка 65 · function

```
FName UPCGAlignPointsSettings::GetDefaultNodeName() const
```

AST · строки 65–65

```
65 Возвращает FName(TEXT("AlignPoints"))
```

<a id="sym-575763"></a>

## UPCGAlignPointsSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGAlignPoints.h, строка 66 · prototype

```
FText UPCGAlignPointsSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566212)

<a id="sym-575764"></a>

## UPCGAlignPointsSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGAlignPoints.h, строка 67 · prototype

```
FText UPCGAlignPointsSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566213)

<a id="sym-575765"></a>

## UPCGAlignPointsSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGAlignPoints.h, строка 68 · function

```
EPCGSettingsType UPCGAlignPointsSettings::GetType() const
```

AST · строки 68–68

```
68 Возвращает EPCGSettingsType::PointOps
```

<a id="sym-575766"></a>

## UPCGAlignPointsSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGAlignPoints.h, строка 72 · prototype

```
TArray<FPCGPinProperties> UPCGAlignPointsSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566214)

<a id="sym-575767"></a>

## UPCGAlignPointsSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGAlignPoints.h, строка 73 · function

```
TArray<FPCGPinProperties> UPCGAlignPointsSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-575768"></a>

## UPCGAlignPointsSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGAlignPoints.h, строка 74 · prototype

```
FPCGElementPtr UPCGAlignPointsSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566215)

<a id="sym-575769"></a>

## FPCGAlignPointsElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGAlignPoints.h, строка 104 · prototype

```
bool FPCGAlignPointsElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566216)

<a id="sym-575770"></a>

## FPCGAlignPointsElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGAlignPoints.h, строка 105 · function

```
bool FPCGAlignPointsElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 105–105

```
105 Возвращает true
```

<a id="sym-575771"></a>

## UPCGApplyHierarchySettings::UPCGApplyHierarchySettings

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyHierarchy.h, строка 30 · prototype

```
UPCGApplyHierarchySettings::UPCGApplyHierarchySettings()
```

[Разбор связанной реализации](symbols-0567.md#sym-566217)

<a id="sym-575772"></a>

## UPCGApplyHierarchySettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyHierarchy.h, строка 35 · function

```
FName UPCGApplyHierarchySettings::GetDefaultNodeName() const
```

AST · строки 35–35

```
35 Возвращает FName(TEXT("ApplyHierarchy"))
```

<a id="sym-575773"></a>

## UPCGApplyHierarchySettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyHierarchy.h, строка 36 · function

```
FText UPCGApplyHierarchySettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGApplyHierarchyElement", "NodeTitle", "Apply Hierarchy". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает NSLOCTEXT("PCGApplyHierarchyElement", "NodeTitle", "Apply Hierarchy")
```

<a id="sym-575774"></a>

## UPCGApplyHierarchySettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyHierarchy.h, строка 37 · function

```
EPCGSettingsType UPCGApplyHierarchySettings::GetType() const
```

AST · строки 37–37

```
37 Возвращает EPCGSettingsType::PointOps
```

<a id="sym-575775"></a>

## UPCGApplyHierarchySettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyHierarchy.h, строка 41 · function

```
TArray<FPCGPinProperties> UPCGApplyHierarchySettings::InputPinProperties() const
```

Возвращает результат DefaultPointInputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает DefaultPointInputPinProperties()
```

<a id="sym-575776"></a>

## UPCGApplyHierarchySettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyHierarchy.h, строка 42 · function

```
TArray<FPCGPinProperties> UPCGApplyHierarchySettings::OutputPinProperties() const
```

Возвращает результат DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает DefaultPointOutputPinProperties()
```

<a id="sym-575777"></a>

## UPCGApplyHierarchySettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyHierarchy.h, строка 43 · prototype

```
FPCGElementPtr UPCGApplyHierarchySettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566218)

<a id="sym-575778"></a>

## FPCGApplyHierarchyElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyHierarchy.h, строка 130 · prototype

```
bool FPCGApplyHierarchyElement::PrepareDataInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566219)

<a id="sym-575779"></a>

## FPCGApplyHierarchyElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyHierarchy.h, строка 131 · prototype

```
bool FPCGApplyHierarchyElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566224)

<a id="sym-575780"></a>

## FPCGApplyHierarchyElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyHierarchy.h, строка 132 · function

```
EPCGElementExecutionLoopMode FPCGApplyHierarchyElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 132–132

```
132 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-575781"></a>

## FPCGApplyHierarchyElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyHierarchy.h, строка 133 · function

```
bool FPCGApplyHierarchyElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 133–133

```
133 Возвращает true
```

<a id="sym-575782"></a>

## UPCGApplyOnActorSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyOnActor.h, строка 24 · function

```
FName UPCGApplyOnActorSettings::GetDefaultNodeName() const
```

AST · строки 24–24

```
24 Возвращает FName(TEXT("ApplyOnActor"))
```

<a id="sym-575783"></a>

## UPCGApplyOnActorSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyOnActor.h, строка 25 · function

```
FText UPCGApplyOnActorSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGApplyOnActorElement", "NodeTitle", "Apply On Object". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает NSLOCTEXT("PCGApplyOnActorElement", "NodeTitle", "Apply On Object")
```

<a id="sym-575784"></a>

## UPCGApplyOnActorSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyOnActor.h, строка 26 · function

```
FText UPCGApplyOnActorSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGApplyOnActorElement", "NodeTooltip", "Applies property overrides and executes functions on a target object.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает NSLOCTEXT("PCGApplyOnActorElement", "NodeTooltip", "Applies property overrides and executes functions on a target object.")
```

<a id="sym-575785"></a>

## UPCGApplyOnActorSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyOnActor.h, строка 27 · function

```
EPCGSettingsType UPCGApplyOnActorSettings::GetType() const
```

AST · строки 27–27

```
27 Возвращает EPCGSettingsType::Generic
```

<a id="sym-575786"></a>

## UPCGApplyOnActorSettings::ApplyDeprecationBeforeUpdatePins

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyOnActor.h, строка 28 · prototype

```
void UPCGApplyOnActorSettings::ApplyDeprecationBeforeUpdatePins(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InputPins,TArray<TObjectPtr<UPCGPin>> & OutputPins)
```

[Разбор связанной реализации](symbols-0567.md#sym-566238)

<a id="sym-575787"></a>

## UPCGApplyOnActorSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyOnActor.h, строка 30 · function

```
bool UPCGApplyOnActorSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-575788"></a>

## UPCGApplyOnActorSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyOnActor.h, строка 33 · prototype

```
TArray<FPCGPinProperties> UPCGApplyOnActorSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566241)

<a id="sym-575789"></a>

## UPCGApplyOnActorSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyOnActor.h, строка 34 · prototype

```
TArray<FPCGPinProperties> UPCGApplyOnActorSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566242)

<a id="sym-575790"></a>

## UPCGApplyOnActorSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyOnActor.h, строка 35 · prototype

```
FPCGElementPtr UPCGApplyOnActorSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566243)

<a id="sym-575791"></a>

## FPCGApplyOnObjectElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyOnActor.h, строка 88 · function

```
bool FPCGApplyOnObjectElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 88–88

```
88 Возвращает true
```

<a id="sym-575792"></a>

## FPCGApplyOnObjectElement::IsCacheable

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyOnActor.h, строка 89 · function

```
bool FPCGApplyOnObjectElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 89–89

```
89 Возвращает false
```

<a id="sym-575793"></a>

## FPCGApplyOnObjectElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyOnActor.h, строка 92 · prototype

```
bool FPCGApplyOnObjectElement::PrepareDataInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566244)

<a id="sym-575794"></a>

## FPCGApplyOnObjectElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyOnActor.h, строка 93 · prototype

```
bool FPCGApplyOnObjectElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566245)

<a id="sym-575795"></a>

## FPCGApplyOnObjectElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyOnActor.h, строка 94 · function

```
bool FPCGApplyOnObjectElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 94–94

```
94 Возвращает true
```

<a id="sym-575796"></a>

## UPCGApplyScaleToBoundsSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyScaleToBounds.h, строка 20 · function

```
FName UPCGApplyScaleToBoundsSettings::GetDefaultNodeName() const
```

AST · строки 20–20

```
20 Возвращает FName(TEXT("ApplyScaleToBounds"))
```

<a id="sym-575797"></a>

## UPCGApplyScaleToBoundsSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyScaleToBounds.h, строка 21 · function

```
FText UPCGApplyScaleToBoundsSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGApplyScaleToBoundsElement", "NodeTitle", "Apply Scale To Bounds". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает NSLOCTEXT("PCGApplyScaleToBoundsElement", "NodeTitle", "Apply Scale To Bounds")
```

<a id="sym-575798"></a>

## UPCGApplyScaleToBoundsSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyScaleToBounds.h, строка 22 · function

```
FText UPCGApplyScaleToBoundsSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGApplyScaleToBoundsElement", "NodeTooltip", "Applies the scale of each point to its bounds and resets the scale.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает NSLOCTEXT("PCGApplyScaleToBoundsElement", "NodeTooltip", "Applies the scale of each point to its bounds and resets the scale.")
```

<a id="sym-575799"></a>

## UPCGApplyScaleToBoundsSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyScaleToBounds.h, строка 23 · function

```
EPCGSettingsType UPCGApplyScaleToBoundsSettings::GetType() const
```

AST · строки 23–23

```
23 Возвращает EPCGSettingsType::PointOps
```

<a id="sym-575800"></a>

## UPCGApplyScaleToBoundsSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyScaleToBounds.h, строка 28 · function

```
TArray<FPCGPinProperties> UPCGApplyScaleToBoundsSettings::InputPinProperties() const
```

Возвращает результат Super::DefaultPointInputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает Super::DefaultPointInputPinProperties()
```

<a id="sym-575801"></a>

## UPCGApplyScaleToBoundsSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyScaleToBounds.h, строка 29 · function

```
TArray<FPCGPinProperties> UPCGApplyScaleToBoundsSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-575802"></a>

## UPCGApplyScaleToBoundsSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyScaleToBounds.h, строка 30 · prototype

```
FPCGElementPtr UPCGApplyScaleToBoundsSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566246)

<a id="sym-575803"></a>

## FPCGApplyScaleToBoundsElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyScaleToBounds.h, строка 37 · prototype

```
bool FPCGApplyScaleToBoundsElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566248)

<a id="sym-575804"></a>

## FPCGApplyScaleToBoundsElement::GetPropertiesToAllocate

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyScaleToBounds.h, строка 38 · prototype

```
EPCGPointNativeProperties FPCGApplyScaleToBoundsElement::GetPropertiesToAllocate(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566247)

<a id="sym-575805"></a>

## FPCGApplyScaleToBoundsElement::ShouldCopyPoints

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyScaleToBounds.h, строка 39 · function

```
bool FPCGApplyScaleToBoundsElement::ShouldCopyPoints() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-575806"></a>

## FPCGApplyScaleToBoundsElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGApplyScaleToBounds.h, строка 40 · function

```
bool FPCGApplyScaleToBoundsElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-575807"></a>

## UPCGAttractSettings::UPCGAttractSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGAttractElement.h, строка 32 · prototype

```
UPCGAttractSettings::UPCGAttractSettings()
```

[Разбор связанной реализации](symbols-0567.md#sym-566255)

<a id="sym-575808"></a>

## UPCGAttractSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGAttractElement.h, строка 36 · function

```
FName UPCGAttractSettings::GetDefaultNodeName() const
```

AST · строки 36–36

```
36 Возвращает FName(TEXT("AttractElement"))
```

<a id="sym-575809"></a>

## UPCGAttractSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGAttractElement.h, строка 37 · function

```
FText UPCGAttractSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGAttractElement", "NodeTitle", "Attract". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает NSLOCTEXT("PCGAttractElement", "NodeTitle", "Attract")
```

<a id="sym-575810"></a>

## UPCGAttractSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGAttractElement.h, строка 38 · function

```
EPCGSettingsType UPCGAttractSettings::GetType() const
```

AST · строки 38–38

```
38 Возвращает EPCGSettingsType::PointOps
```

<a id="sym-575811"></a>

## UPCGAttractSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGAttractElement.h, строка 39 · prototype

```
FText UPCGAttractSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566256)

<a id="sym-575812"></a>

## UPCGAttractSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGAttractElement.h, строка 43 · prototype

```
TArray<FPCGPinProperties> UPCGAttractSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566257)

<a id="sym-575813"></a>

## UPCGAttractSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGAttractElement.h, строка 44 · function

```
TArray<FPCGPinProperties> UPCGAttractSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-575814"></a>

## UPCGAttractSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGAttractElement.h, строка 45 · prototype

```
FPCGElementPtr UPCGAttractSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566258)

<a id="sym-575815"></a>

## PCGAttractElement::FAttractState::FAttractState

Plugins/PCG/Source/PCG/Public/Elements/PCGAttractElement.h, строка 102 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS PCGAttractElement::FAttractState::FAttractState()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-575816"></a>

## PCGAttractElement::FAttractState::~FAttractState

Plugins/PCG/Source/PCG/Public/Elements/PCGAttractElement.h, строка 103 · prototype

```
PCGAttractElement::FAttractState::~FAttractState()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-575817"></a>

## FPCGAttractElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGAttractElement.h, строка 155 · prototype

```
bool FPCGAttractElement::PrepareDataInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566259)

<a id="sym-575818"></a>

## FPCGAttractElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGAttractElement.h, строка 156 · prototype

```
bool FPCGAttractElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566262)

<a id="sym-575819"></a>

## FPCGAttractElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGAttractElement.h, строка 157 · function

```
bool FPCGAttractElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 157–157

```
157 Возвращает true
```

<a id="sym-575820"></a>

## FPCGAttributeFilterThresholdSettings::OnPostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 31 · prototype

```
void FPCGAttributeFilterThresholdSettings::OnPostLoad()
```

[Разбор связанной реализации](symbols-0567.md#sym-566269)

<a id="sym-575821"></a>

## UPCGAttributeFilteringSettings::UPCGAttributeFilteringSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 75 · prototype

```
UPCGAttributeFilteringSettings::UPCGAttributeFilteringSettings()
```

[Разбор связанной реализации](symbols-0567.md#sym-566275)

<a id="sym-575822"></a>

## UPCGAttributeFilteringSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 78 · prototype

```
void UPCGAttributeFilteringSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0567.md#sym-566278)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-575823"></a>

## UPCGAttributeFilteringSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 83 · function

```
FName UPCGAttributeFilteringSettings::GetDefaultNodeName() const
```

AST · строки 83–83

```
83 Возвращает FName(TEXT("AttributeFilter"))
```

<a id="sym-575824"></a>

## UPCGAttributeFilteringSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 84 · function

```
FText UPCGAttributeFilteringSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGAttributeFilteringElement", "NodeTitle", "Filter Attribute Elements". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает NSLOCTEXT("PCGAttributeFilteringElement", "NodeTitle", "Filter Attribute Elements")
```

<a id="sym-575825"></a>

## UPCGAttributeFilteringSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 85 · function

```
EPCGSettingsType UPCGAttributeFilteringSettings::GetType() const
```

AST · строки 85–85

```
85 Возвращает EPCGSettingsType::Filter
```

<a id="sym-575826"></a>

## UPCGAttributeFilteringSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 88 · prototype

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGAttributeFilteringSettings::GetPreconfiguredInfo() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566276)

Комментарий исходника

```
Expose 2 nodes: Attribute filter and Point Filter that will not have the same defaults.
```

<a id="sym-575827"></a>

## UPCGAttributeFilteringSettings::OnlyExposePreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 89 · function

```
bool UPCGAttributeFilteringSettings::OnlyExposePreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 89–89

```
89 Возвращает true
```

<a id="sym-575828"></a>

## UPCGAttributeFilteringSettings::GroupPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 90 · function

```
bool UPCGAttributeFilteringSettings::GroupPreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 90–90

```
90 Возвращает false
```

<a id="sym-575829"></a>

## UPCGAttributeFilteringSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 92 · prototype

```
void UPCGAttributeFilteringSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfigureInfo)
```

[Разбор связанной реализации](symbols-0567.md#sym-566277)

<a id="sym-575830"></a>

## UPCGAttributeFilteringSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 93 · prototype

```
FString UPCGAttributeFilteringSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566273)

<a id="sym-575831"></a>

## UPCGAttributeFilteringSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 94 · function

```
bool UPCGAttributeFilteringSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 94–94

```
94 Возвращает true
```

<a id="sym-575832"></a>

## UPCGAttributeFilteringSettings::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 95 · prototype

```
FPCGDataTypeIdentifier UPCGAttributeFilteringSettings::GetCurrentPinTypesID(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566270)

<a id="sym-575833"></a>

## UPCGAttributeFilteringSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 98 · prototype

```
TArray<FPCGPinProperties> UPCGAttributeFilteringSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566271)

<a id="sym-575834"></a>

## UPCGAttributeFilteringSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 99 · prototype

```
TArray<FPCGPinProperties> UPCGAttributeFilteringSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566272)

<a id="sym-575835"></a>

## UPCGAttributeFilteringSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 100 · prototype

```
FPCGElementPtr UPCGAttributeFilteringSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566274)

<a id="sym-575836"></a>

## UPCGAttributeFilteringRangeSettings::UPCGAttributeFilteringRangeSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 162 · prototype

```
UPCGAttributeFilteringRangeSettings::UPCGAttributeFilteringRangeSettings()
```

[Разбор связанной реализации](symbols-0567.md#sym-566284)

<a id="sym-575837"></a>

## UPCGAttributeFilteringRangeSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 165 · prototype

```
void UPCGAttributeFilteringRangeSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0567.md#sym-566279)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-575838"></a>

## UPCGAttributeFilteringRangeSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 170 · function

```
FName UPCGAttributeFilteringRangeSettings::GetDefaultNodeName() const
```

AST · строки 170–170

```
170 Возвращает FName(TEXT("AttributeFilterRange"))
```

<a id="sym-575839"></a>

## UPCGAttributeFilteringRangeSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 171 · function

```
FText UPCGAttributeFilteringRangeSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGAttributeFilteringElement", "NodeTitleRange", "Filter Attribute Elements by Range". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает NSLOCTEXT("PCGAttributeFilteringElement", "NodeTitleRange", "Filter Attribute Elements by Range")
```

<a id="sym-575840"></a>

## UPCGAttributeFilteringRangeSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 172 · function

```
EPCGSettingsType UPCGAttributeFilteringRangeSettings::GetType() const
```

AST · строки 172–172

```
172 Возвращает EPCGSettingsType::Filter
```

<a id="sym-575841"></a>

## UPCGAttributeFilteringRangeSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 175 · prototype

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGAttributeFilteringRangeSettings::GetPreconfiguredInfo() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566280)

Комментарий исходника

```
Expose 2 nodes: "Attribute Filter Range" and "Point Filter Range" that will not have the same defaults.
```

<a id="sym-575842"></a>

## UPCGAttributeFilteringRangeSettings::OnlyExposePreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 176 · function

```
bool UPCGAttributeFilteringRangeSettings::OnlyExposePreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 176–176

```
176 Возвращает true
```

<a id="sym-575843"></a>

## UPCGAttributeFilteringRangeSettings::GroupPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 177 · function

```
bool UPCGAttributeFilteringRangeSettings::GroupPreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 177–177

```
177 Возвращает false
```

<a id="sym-575844"></a>

## UPCGAttributeFilteringRangeSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 179 · prototype

```
void UPCGAttributeFilteringRangeSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfigureInfo)
```

[Разбор связанной реализации](symbols-0567.md#sym-566281)

<a id="sym-575845"></a>

## UPCGAttributeFilteringRangeSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 180 · prototype

```
FString UPCGAttributeFilteringRangeSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566282)

<a id="sym-575846"></a>

## UPCGAttributeFilteringRangeSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 181 · function

```
bool UPCGAttributeFilteringRangeSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 181–181

```
181 Возвращает true
```

<a id="sym-575847"></a>

## UPCGAttributeFilteringRangeSettings::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 182 · prototype

```
FPCGDataTypeIdentifier UPCGAttributeFilteringRangeSettings::GetCurrentPinTypesID(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566285)

<a id="sym-575848"></a>

## UPCGAttributeFilteringRangeSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 185 · prototype

```
TArray<FPCGPinProperties> UPCGAttributeFilteringRangeSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566286)

<a id="sym-575849"></a>

## UPCGAttributeFilteringRangeSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 186 · prototype

```
TArray<FPCGPinProperties> UPCGAttributeFilteringRangeSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566287)

<a id="sym-575850"></a>

## UPCGAttributeFilteringRangeSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 187 · prototype

```
FPCGElementPtr UPCGAttributeFilteringRangeSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566283)

<a id="sym-575851"></a>

## FPCGAttributeFilterElementBase::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 218 · function

```
EPCGElementExecutionLoopMode FPCGAttributeFilterElementBase::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 218–218

```
218 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-575852"></a>

## FPCGAttributeFilterElementBase::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 219 · function

```
bool FPCGAttributeFilterElementBase::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 219–219

```
219 Возвращает true
```

<a id="sym-575853"></a>

## FPCGAttributeFilterElementBase::DoFiltering

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 222 · prototype

```
bool FPCGAttributeFilterElementBase::DoFiltering(FPCGContext * Context,EPCGAttributeFilterOperator InOperation,const FPCGAttributePropertyInputSelector & InTargetAttribute,bool bHasSpatialToPointDeprecation,bool bWarnOnDataMissingAttribute,bool bAlwaysGenerateOutputData,const FPCGAttributeFilterThresholdSettings & FirstThreshold,const FPCGAttributeFilterThresholdSettings * SecondThreshold=nullptr) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566288)

Комментарий исходника

```
Performs the filter operation. Returns true when the operation is complete.
```

<a id="sym-575854"></a>

## FPCGAttributeFilterElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 228 · prototype

```
bool FPCGAttributeFilterElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566293)

<a id="sym-575855"></a>

## FPCGAttributeFilterRangeElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 234 · prototype

```
bool FPCGAttributeFilterRangeElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566294)

<a id="sym-575856"></a>

## PCGAttributeFilterHelpers::ApplyCompare

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 247 · function

```
bool PCGAttributeFilterHelpers::ApplyCompare(const T & Input1,const T & Input2,EPCGAttributeFilterOperator Operation)
```

AST · строки 247–289

```
249 Если (Operation == EPCGAttributeFilterOperator::Equal)
251   Возвращает PCG::Private::MetadataTraits<T>::Equal(Input1, Input2)
253 Иначе
253   Если (Operation == EPCGAttributeFilterOperator::NotEqual)
255     Возвращает !PCG::Private::MetadataTraits<T>::Equal(Input1, Input2)
258 Если (PCG::Private::MetadataTraits<T>::CanCompare)
260   Выбор ветви — switch (Operation)
262     Ветка EPCGAttributeFilterOperator::Greater
263       Возвращает PCG::Private::MetadataTraits<T>::Greater(Input1, Input2)
264     Ветка EPCGAttributeFilterOperator::GreaterOrEqual
265       Возвращает PCG::Private::MetadataTraits<T>::GreaterOrEqual(Input1, Input2)
266     Ветка EPCGAttributeFilterOperator::Lesser
267       Возвращает PCG::Private::MetadataTraits<T>::Less(Input1, Input2)
268     Ветка EPCGAttributeFilterOperator::LesserOrEqual
269       Возвращает PCG::Private::MetadataTraits<T>::LessOrEqual(Input1, Input2)
270     Ветка default
271       Выходит из ближайшего цикла или switch — break;
275 Если (PCG::Private::MetadataTraits<T>::CanSearchString)
277   Выбор ветви — switch (Operation)
279     Ветка EPCGAttributeFilterOperator::Substring
280       Возвращает PCG::Private::MetadataTraits<T>::Substring(Input1, Input2)
281     Ветка EPCGAttributeFilterOperator::Matches
282       Возвращает PCG::Private::MetadataTraits<T>::Matches(Input1, Input2)
283     Ветка default
284       Выходит из ближайшего цикла или switch — break;
288 Возвращает false
```

<a id="sym-575857"></a>

## PCGAttributeFilterHelpers::ApplyRange

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeFilter.h, строка 292 · function

```
bool PCGAttributeFilterHelpers::ApplyRange(const T & Input,const T & InMin,const T & InMax,bool bMinIncluded,bool bMaxIncluded)
```

AST · строки 292–303

```
294 Если (PCG::Private::MetadataTraits<T>::CanCompare)
296   Возвращает (bMinIncluded ? PCG::Private::MetadataTraits<T>::GreaterOrEqual(Input, InMin) : PCG::Private::MetadataTraits<T>::Greater(Input, InMin)) && (bMaxIncluded ? PCG::Private::MetadataTraits<T>::LessOrEqual(Input, InMax) : PCG::Private::MetadataTraits<T>::Less(Input, InMax))
299 Иначе
301   Возвращает false
```

<a id="sym-575858"></a>

## UPCGAttributeGetFromIndexSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeGetFromIndexElement.h, строка 17 · prototype

```
FName UPCGAttributeGetFromIndexSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566295)

<a id="sym-575859"></a>

## UPCGAttributeGetFromIndexSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeGetFromIndexElement.h, строка 18 · prototype

```
FText UPCGAttributeGetFromIndexSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566296)

<a id="sym-575860"></a>

## UPCGAttributeGetFromIndexSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeGetFromIndexElement.h, строка 19 · prototype

```
FText UPCGAttributeGetFromIndexSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566297)

<a id="sym-575861"></a>

## UPCGAttributeGetFromIndexSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeGetFromIndexElement.h, строка 20 · function

```
EPCGSettingsType UPCGAttributeGetFromIndexSettings::GetType() const
```

AST · строки 20–20

```
20 Возвращает EPCGSettingsType::Param
```

<a id="sym-575862"></a>

## UPCGAttributeGetFromIndexSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeGetFromIndexElement.h, строка 25 · prototype

```
TArray<FPCGPinProperties> UPCGAttributeGetFromIndexSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566298)

<a id="sym-575863"></a>

## UPCGAttributeGetFromIndexSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeGetFromIndexElement.h, строка 26 · prototype

```
TArray<FPCGPinProperties> UPCGAttributeGetFromIndexSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566299)

<a id="sym-575864"></a>

## UPCGAttributeGetFromIndexSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeGetFromIndexElement.h, строка 27 · prototype

```
FPCGElementPtr UPCGAttributeGetFromIndexSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566300)

<a id="sym-575865"></a>

## FPCGAttributeGetFromIndexElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeGetFromIndexElement.h, строка 38 · prototype

```
bool FPCGAttributeGetFromIndexElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566301)

<a id="sym-575866"></a>

## FPCGAttributeGetFromIndexElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeGetFromIndexElement.h, строка 39 · function

```
EPCGElementExecutionLoopMode FPCGAttributeGetFromIndexElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 39–39

```
39 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-575867"></a>

## UPCGAttributeGetFromPointIndexSettings::UPCGAttributeGetFromPointIndexSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeGetFromPointIndexElement.h, строка 30 · prototype

```
UPCGAttributeGetFromPointIndexSettings::UPCGAttributeGetFromPointIndexSettings()
```

[Разбор связанной реализации](symbols-0567.md#sym-566305)

<a id="sym-575868"></a>

## UPCGAttributeGetFromPointIndexSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeGetFromPointIndexElement.h, строка 33 · prototype

```
void UPCGAttributeGetFromPointIndexSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0567.md#sym-566306)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-575869"></a>

## UPCGAttributeGetFromPointIndexSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeGetFromPointIndexElement.h, строка 38 · prototype

```
FName UPCGAttributeGetFromPointIndexSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566302)

<a id="sym-575870"></a>

## UPCGAttributeGetFromPointIndexSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeGetFromPointIndexElement.h, строка 39 · prototype

```
FText UPCGAttributeGetFromPointIndexSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566303)

<a id="sym-575871"></a>

## UPCGAttributeGetFromPointIndexSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeGetFromPointIndexElement.h, строка 40 · function

```
EPCGSettingsType UPCGAttributeGetFromPointIndexSettings::GetType() const
```

AST · строки 40–40

```
40 Возвращает EPCGSettingsType::Metadata
```

<a id="sym-575872"></a>

## UPCGAttributeGetFromPointIndexSettings::ApplyDeprecation

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeGetFromPointIndexElement.h, строка 41 · prototype

```
void UPCGAttributeGetFromPointIndexSettings::ApplyDeprecation(UPCGNode * InOutNode)
```

[Разбор связанной реализации](symbols-0567.md#sym-566304)

<a id="sym-575873"></a>

## UPCGAttributeGetFromPointIndexSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeGetFromPointIndexElement.h, строка 46 · prototype

```
TArray<FPCGPinProperties> UPCGAttributeGetFromPointIndexSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566307)

<a id="sym-575874"></a>

## UPCGAttributeGetFromPointIndexSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeGetFromPointIndexElement.h, строка 47 · prototype

```
TArray<FPCGPinProperties> UPCGAttributeGetFromPointIndexSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566308)

<a id="sym-575875"></a>

## UPCGAttributeGetFromPointIndexSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeGetFromPointIndexElement.h, строка 48 · prototype

```
FPCGElementPtr UPCGAttributeGetFromPointIndexSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566309)

<a id="sym-575876"></a>

## FPCGAttributeGetFromPointIndexElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeGetFromPointIndexElement.h, строка 75 · prototype

```
bool FPCGAttributeGetFromPointIndexElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566310)

<a id="sym-575877"></a>

## FPCGAttributeGetFromPointIndexElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeGetFromPointIndexElement.h, строка 76 · function

```
EPCGElementExecutionLoopMode FPCGAttributeGetFromPointIndexElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 76–76

```
76 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-575878"></a>

## FPCGAttributeGetFromPointIndexElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeGetFromPointIndexElement.h, строка 77 · function

```
bool FPCGAttributeGetFromPointIndexElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 77–77

```
77 Возвращает true
```

<a id="sym-575879"></a>

## UPCGAttributeNoiseSettings::UPCGAttributeNoiseSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeNoise.h, строка 36 · prototype

```
UPCGAttributeNoiseSettings::UPCGAttributeNoiseSettings()
```

[Разбор связанной реализации](symbols-0567.md#sym-566313)

<a id="sym-575880"></a>

## UPCGAttributeNoiseSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeNoise.h, строка 39 · prototype

```
void UPCGAttributeNoiseSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0567.md#sym-566316)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-575881"></a>

## UPCGAttributeNoiseSettings::ApplyDeprecationBeforeUpdatePins

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeNoise.h, строка 44 · prototype

```
void UPCGAttributeNoiseSettings::ApplyDeprecationBeforeUpdatePins(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InputPins,TArray<TObjectPtr<UPCGPin>> & OutputPins)
```

[Разбор связанной реализации](symbols-0567.md#sym-566317)

<a id="sym-575882"></a>

## UPCGAttributeNoiseSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeNoise.h, строка 45 · function

```
FName UPCGAttributeNoiseSettings::GetDefaultNodeName() const
```

AST · строки 45–45

```
45 Возвращает FName(TEXT("AttributeNoise"))
```

<a id="sym-575883"></a>

## UPCGAttributeNoiseSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeNoise.h, строка 46 · function

```
FText UPCGAttributeNoiseSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGAttributeNoiseSettings", "NodeTitle", "Attribute Noise". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает NSLOCTEXT("PCGAttributeNoiseSettings", "NodeTitle", "Attribute Noise")
```

<a id="sym-575884"></a>

## UPCGAttributeNoiseSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeNoise.h, строка 47 · function

```
EPCGSettingsType UPCGAttributeNoiseSettings::GetType() const
```

AST · строки 47–47

```
47 Возвращает EPCGSettingsType::Metadata
```

<a id="sym-575885"></a>

## UPCGAttributeNoiseSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeNoise.h, строка 50 · prototype

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGAttributeNoiseSettings::GetPreconfiguredInfo() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566314)

Комментарий исходника

```
Expose 2 nodes: Density noise and Attribute Noise that will not have the same defaults.
```

<a id="sym-575886"></a>

## UPCGAttributeNoiseSettings::OnlyExposePreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeNoise.h, строка 51 · function

```
bool UPCGAttributeNoiseSettings::OnlyExposePreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-575887"></a>

## UPCGAttributeNoiseSettings::GroupPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeNoise.h, строка 52 · function

```
bool UPCGAttributeNoiseSettings::GroupPreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–52

```
52 Возвращает false
```

<a id="sym-575888"></a>

## UPCGAttributeNoiseSettings::UseSeed

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeNoise.h, строка 54 · function

```
bool UPCGAttributeNoiseSettings::UseSeed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-575889"></a>

## UPCGAttributeNoiseSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeNoise.h, строка 55 · prototype

```
void UPCGAttributeNoiseSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfigureInfo)
```

[Разбор связанной реализации](symbols-0567.md#sym-566315)

<a id="sym-575890"></a>

## UPCGAttributeNoiseSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeNoise.h, строка 56 · function

```
bool UPCGAttributeNoiseSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-575891"></a>

## UPCGAttributeNoiseSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeNoise.h, строка 60 · prototype

```
TArray<FPCGPinProperties> UPCGAttributeNoiseSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566320)

<a id="sym-575892"></a>

## UPCGAttributeNoiseSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeNoise.h, строка 61 · prototype

```
TArray<FPCGPinProperties> UPCGAttributeNoiseSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566321)

<a id="sym-575893"></a>

## UPCGAttributeNoiseSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeNoise.h, строка 62 · prototype

```
FPCGElementPtr UPCGAttributeNoiseSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566319)

<a id="sym-575894"></a>

## FPCGAttributeNoiseElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeNoise.h, строка 139 · prototype

```
bool FPCGAttributeNoiseElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566322)

<a id="sym-575895"></a>

## FPCGAttributeNoiseElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeNoise.h, строка 140 · function

```
EPCGElementExecutionLoopMode FPCGAttributeNoiseElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 140–140

```
140 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-575896"></a>

## FPCGAttributeNoiseElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeNoise.h, строка 141 · function

```
bool FPCGAttributeNoiseElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 141–141

```
141 Возвращает true
```

<a id="sym-575897"></a>

## UPCGAttributeReduceSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeReduceElement.h, строка 35 · prototype

```
void UPCGAttributeReduceSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0567.md#sym-566344)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-575898"></a>

## UPCGAttributeReduceSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeReduceElement.h, строка 40 · prototype

```
FName UPCGAttributeReduceSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566338)

<a id="sym-575899"></a>

## UPCGAttributeReduceSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeReduceElement.h, строка 41 · prototype

```
FText UPCGAttributeReduceSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566339)

<a id="sym-575900"></a>

## UPCGAttributeReduceSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeReduceElement.h, строка 42 · function

```
EPCGSettingsType UPCGAttributeReduceSettings::GetType() const
```

AST · строки 42–42

```
42 Возвращает EPCGSettingsType::Metadata
```

<a id="sym-575901"></a>

## UPCGAttributeReduceSettings::ApplyDeprecation

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeReduceElement.h, строка 43 · prototype

```
void UPCGAttributeReduceSettings::ApplyDeprecation(UPCGNode * InOutNode)
```

[Разбор связанной реализации](symbols-0567.md#sym-566340)

<a id="sym-575902"></a>

## UPCGAttributeReduceSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeReduceElement.h, строка 44 · prototype

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGAttributeReduceSettings::GetPreconfiguredInfo() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566341)

<a id="sym-575903"></a>

## UPCGAttributeReduceSettings::OnlyExposePreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeReduceElement.h, строка 45 · function

```
bool UPCGAttributeReduceSettings::OnlyExposePreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-575904"></a>

## UPCGAttributeReduceSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeReduceElement.h, строка 47 · prototype

```
bool UPCGAttributeReduceSettings::HasDynamicPins() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566342)

<a id="sym-575905"></a>

## UPCGAttributeReduceSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeReduceElement.h, строка 49 · prototype

```
void UPCGAttributeReduceSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfiguredInfo)
```

[Разбор связанной реализации](symbols-0567.md#sym-566343)

<a id="sym-575906"></a>

## UPCGAttributeReduceSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeReduceElement.h, строка 51 · prototype

```
FString UPCGAttributeReduceSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566345)

<a id="sym-575907"></a>

## UPCGAttributeReduceSettings::ShouldMergeOutputAttributes

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeReduceElement.h, строка 53 · function

```
bool UPCGAttributeReduceSettings::ShouldMergeOutputAttributes() const
```

AST · строки 53–53

```
53 Возвращает !bWriteToDataDomain && bMergeOutputAttributes
```

<a id="sym-575908"></a>

## UPCGAttributeReduceSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeReduceElement.h, строка 57 · function

```
EPCGChangeType UPCGAttributeReduceSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 57–57

```
57 Возвращает Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic
```

<a id="sym-575909"></a>

## UPCGAttributeReduceSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeReduceElement.h, строка 59 · prototype

```
TArray<FPCGPinProperties> UPCGAttributeReduceSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566346)

<a id="sym-575910"></a>

## UPCGAttributeReduceSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeReduceElement.h, строка 60 · prototype

```
TArray<FPCGPinProperties> UPCGAttributeReduceSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566347)

<a id="sym-575911"></a>

## UPCGAttributeReduceSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeReduceElement.h, строка 90 · prototype

```
FPCGElementPtr UPCGAttributeReduceSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566348)

<a id="sym-575912"></a>

## FPCGAttributeReduceElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeReduceElement.h, строка 97 · prototype

```
bool FPCGAttributeReduceElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566349)

<a id="sym-575913"></a>

## FPCGAttributeReduceElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeReduceElement.h, строка 98 · prototype

```
EPCGElementExecutionLoopMode FPCGAttributeReduceElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566352)

<a id="sym-575914"></a>

## FPCGAttributeReduceElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeReduceElement.h, строка 99 · function

```
bool FPCGAttributeReduceElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 99–99

```
99 Возвращает true
```

<a id="sym-575915"></a>

## UPCGAttributeRemoveDuplicatesSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeRemoveDuplicates.h, строка 20 · function

```
FName UPCGAttributeRemoveDuplicatesSettings::GetDefaultNodeName() const
```

Возвращает результат TEXT с аргументами "AttributeRemoveDuplicates". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает TEXT("AttributeRemoveDuplicates")
```

<a id="sym-575916"></a>

## UPCGAttributeRemoveDuplicatesSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeRemoveDuplicates.h, строка 21 · function

```
FText UPCGAttributeRemoveDuplicatesSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGAttributeRemoveDuplicatesElement", "NodeTitle", "Attribute Remove Duplicates". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает NSLOCTEXT("PCGAttributeRemoveDuplicatesElement", "NodeTitle", "Attribute Remove Duplicates")
```

<a id="sym-575917"></a>

## UPCGAttributeRemoveDuplicatesSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeRemoveDuplicates.h, строка 22 · function

```
EPCGSettingsType UPCGAttributeRemoveDuplicatesSettings::GetType() const
```

AST · строки 22–22

```
22 Возвращает EPCGSettingsType::Metadata
```

<a id="sym-575918"></a>

## UPCGAttributeRemoveDuplicatesSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeRemoveDuplicates.h, строка 25 · function

```
bool UPCGAttributeRemoveDuplicatesSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-575919"></a>

## UPCGAttributeRemoveDuplicatesSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeRemoveDuplicates.h, строка 26 · prototype

```
FString UPCGAttributeRemoveDuplicatesSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566373)

<a id="sym-575920"></a>

## UPCGAttributeRemoveDuplicatesSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeRemoveDuplicates.h, строка 29 · prototype

```
TArray<FPCGPinProperties> UPCGAttributeRemoveDuplicatesSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566371)

<a id="sym-575921"></a>

## UPCGAttributeRemoveDuplicatesSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeRemoveDuplicates.h, строка 30 · prototype

```
FPCGElementPtr UPCGAttributeRemoveDuplicatesSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566372)

<a id="sym-575922"></a>

## FPCGAttributeRemoveDuplicatesElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeRemoveDuplicates.h, строка 48 · prototype

```
bool FPCGAttributeRemoveDuplicatesElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566374)

<a id="sym-575923"></a>

## FPCGAttributeRemoveDuplicatesElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeRemoveDuplicates.h, строка 49 · function

```
bool FPCGAttributeRemoveDuplicatesElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-575924"></a>

## FPCGAttributeRemoveDuplicatesElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeRemoveDuplicates.h, строка 50 · function

```
EPCGElementExecutionLoopMode FPCGAttributeRemoveDuplicatesElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 50–50

```
50 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-575925"></a>

## UPCGAttributeSelectSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeSelectElement.h, строка 55 · prototype

```
void UPCGAttributeSelectSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0567.md#sym-566384)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-575926"></a>

## UPCGAttributeSelectSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeSelectElement.h, строка 60 · prototype

```
FName UPCGAttributeSelectSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566385)

<a id="sym-575927"></a>

## UPCGAttributeSelectSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeSelectElement.h, строка 61 · prototype

```
FText UPCGAttributeSelectSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566386)

<a id="sym-575928"></a>

## UPCGAttributeSelectSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeSelectElement.h, строка 62 · function

```
EPCGSettingsType UPCGAttributeSelectSettings::GetType() const
```

AST · строки 62–62

```
62 Возвращает EPCGSettingsType::Metadata
```

<a id="sym-575929"></a>

## UPCGAttributeSelectSettings::ApplyDeprecation

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeSelectElement.h, строка 63 · prototype

```
void UPCGAttributeSelectSettings::ApplyDeprecation(UPCGNode * InOutNode)
```

[Разбор связанной реализации](symbols-0567.md#sym-566387)

<a id="sym-575930"></a>

## UPCGAttributeSelectSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeSelectElement.h, строка 66 · prototype

```
FString UPCGAttributeSelectSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566388)

<a id="sym-575931"></a>

## UPCGAttributeSelectSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeSelectElement.h, строка 70 · function

```
EPCGChangeType UPCGAttributeSelectSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 70–70

```
70 Возвращает Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic
```

<a id="sym-575932"></a>

## UPCGAttributeSelectSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeSelectElement.h, строка 72 · prototype

```
TArray<FPCGPinProperties> UPCGAttributeSelectSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566389)

<a id="sym-575933"></a>

## UPCGAttributeSelectSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeSelectElement.h, строка 73 · prototype

```
TArray<FPCGPinProperties> UPCGAttributeSelectSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566390)

<a id="sym-575934"></a>

## UPCGAttributeSelectSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeSelectElement.h, строка 98 · prototype

```
FPCGElementPtr UPCGAttributeSelectSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566391)

<a id="sym-575935"></a>

## FPCGAttributeSelectElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeSelectElement.h, строка 105 · prototype

```
bool FPCGAttributeSelectElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566392)

<a id="sym-575936"></a>

## FPCGAttributeSelectElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeSelectElement.h, строка 106 · function

```
bool FPCGAttributeSelectElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–106

```
106 Возвращает true
```

<a id="sym-575937"></a>

## UPCGAttributeTransferSettings::UPCGAttributeTransferSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGAttributeTransferElement.h, строка 15 · function

```
UPCGAttributeTransferSettings::UPCGAttributeTransferSettings()
```

AST · строки 15–25

```
16 Инициализирует — : UPCGCopyAttributesSettings()
18 Ветка препроцессора — #if WITH_EDITOR
19   Записывает в bExposeToLibrary значение false
23 Записывает в InputSource значение FPCGAttributePropertyInputSelector()
24 Записывает в OutputTarget значение FPCGAttributePropertyOutputSelector()
```

<a id="sym-575938"></a>

## UPCGBlurSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGBlurElement.h, строка 37 · prototype

```
FName UPCGBlurSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566420)

<a id="sym-575939"></a>

## UPCGBlurSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGBlurElement.h, строка 38 · prototype

```
FText UPCGBlurSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566421)

<a id="sym-575940"></a>

## UPCGBlurSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGBlurElement.h, строка 39 · function

```
EPCGSettingsType UPCGBlurSettings::GetType() const
```

AST · строки 39–39

```
39 Возвращает EPCGSettingsType::PointOps
```

<a id="sym-575941"></a>

## UPCGBlurSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGBlurElement.h, строка 43 · function

```
TArray<FPCGPinProperties> UPCGBlurSettings::InputPinProperties() const
```

Возвращает результат Super::DefaultPointInputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает Super::DefaultPointInputPinProperties()
```

<a id="sym-575942"></a>

## UPCGBlurSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGBlurElement.h, строка 44 · function

```
TArray<FPCGPinProperties> UPCGBlurSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-575943"></a>

## UPCGBlurSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGBlurElement.h, строка 45 · prototype

```
FPCGElementPtr UPCGBlurSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566422)

<a id="sym-575944"></a>

## FPCGBlurIterState::FPCGBlurIterState

Plugins/PCG/Source/PCG/Public/Elements/PCGBlurElement.h, строка 80 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPCGBlurIterState::FPCGBlurIterState()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-575945"></a>

## FPCGBlurIterState::~FPCGBlurIterState

Plugins/PCG/Source/PCG/Public/Elements/PCGBlurElement.h, строка 81 · prototype

```
FPCGBlurIterState::~FPCGBlurIterState()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-575946"></a>

## FPCGBlurElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGBlurElement.h, строка 103 · prototype

```
bool FPCGBlurElement::PrepareDataInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566423)

<a id="sym-575947"></a>

## FPCGBlurElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGBlurElement.h, строка 104 · prototype

```
bool FPCGBlurElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566426)

<a id="sym-575948"></a>

## FPCGBlurElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGBlurElement.h, строка 105 · function

```
EPCGElementExecutionLoopMode FPCGBlurElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 105–105

```
105 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-575949"></a>

## FPCGBlurElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGBlurElement.h, строка 106 · function

```
bool FPCGBlurElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–106

```
106 Возвращает true
```

<a id="sym-575950"></a>

## UPCGBoundsFromMeshSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGBoundsFromMesh.h, строка 24 · prototype

```
FName UPCGBoundsFromMeshSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566432)

<a id="sym-575951"></a>

## UPCGBoundsFromMeshSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGBoundsFromMesh.h, строка 25 · prototype

```
FText UPCGBoundsFromMeshSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566433)

<a id="sym-575952"></a>

## UPCGBoundsFromMeshSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGBoundsFromMesh.h, строка 26 · prototype

```
FText UPCGBoundsFromMeshSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566434)

<a id="sym-575953"></a>

## UPCGBoundsFromMeshSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGBoundsFromMesh.h, строка 27 · function

```
EPCGSettingsType UPCGBoundsFromMeshSettings::GetType() const
```

AST · строки 27–27

```
27 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-575954"></a>

## UPCGBoundsFromMeshSettings::IsPinUsedByNodeExecution

Plugins/PCG/Source/PCG/Public/Elements/PCGBoundsFromMesh.h, строка 28 · prototype

```
bool UPCGBoundsFromMeshSettings::IsPinUsedByNodeExecution(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566435)

<a id="sym-575955"></a>

## UPCGBoundsFromMeshSettings::CanDynamicallyTrackKeys

Plugins/PCG/Source/PCG/Public/Elements/PCGBoundsFromMesh.h, строка 29 · function

```
bool UPCGBoundsFromMeshSettings::CanDynamicallyTrackKeys() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-575956"></a>

## UPCGBoundsFromMeshSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGBoundsFromMesh.h, строка 33 · prototype

```
TArray<FPCGPinProperties> UPCGBoundsFromMeshSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566436)

<a id="sym-575957"></a>

## UPCGBoundsFromMeshSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGBoundsFromMesh.h, строка 34 · prototype

```
TArray<FPCGPinProperties> UPCGBoundsFromMeshSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566437)

<a id="sym-575958"></a>

## UPCGBoundsFromMeshSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGBoundsFromMesh.h, строка 35 · prototype

```
FPCGElementPtr UPCGBoundsFromMeshSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566438)

<a id="sym-575959"></a>

## FPCGBoundsFromMeshElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Public/Elements/PCGBoundsFromMesh.h, строка 78 · function

```
bool FPCGBoundsFromMeshElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–78

```
78 Возвращает true
```

<a id="sym-575960"></a>

## FPCGBoundsFromMeshElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGBoundsFromMesh.h, строка 81 · prototype

```
bool FPCGBoundsFromMeshElement::PrepareDataInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566439)

<a id="sym-575961"></a>

## FPCGBoundsFromMeshElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGBoundsFromMesh.h, строка 82 · prototype

```
bool FPCGBoundsFromMeshElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566441)

<a id="sym-575962"></a>

## FPCGBoundsFromMeshElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGBoundsFromMesh.h, строка 83 · function

```
bool FPCGBoundsFromMeshElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 83–83

```
83 Возвращает true
```

<a id="sym-575963"></a>

## FPCGBoundsFromMeshElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Public/Elements/PCGBoundsFromMesh.h, строка 84 · function

```
EPCGElementExecutionLoopMode FPCGBoundsFromMeshElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 84–84

```
84 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-575964"></a>

## UPCGBoundsModifierSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGBoundsModifier.h, строка 32 · function

```
FName UPCGBoundsModifierSettings::GetDefaultNodeName() const
```

AST · строки 32–32

```
32 Возвращает FName(TEXT("BoundsModifier"))
```

<a id="sym-575965"></a>

## UPCGBoundsModifierSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGBoundsModifier.h, строка 33 · function

```
FText UPCGBoundsModifierSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGBoundsModifierSettings", "NodeTitle", "Bounds Modifier". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает NSLOCTEXT("PCGBoundsModifierSettings", "NodeTitle", "Bounds Modifier")
```

<a id="sym-575966"></a>

## UPCGBoundsModifierSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGBoundsModifier.h, строка 34 · prototype

```
FText UPCGBoundsModifierSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566449)

<a id="sym-575967"></a>

## UPCGBoundsModifierSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGBoundsModifier.h, строка 35 · function

```
EPCGSettingsType UPCGBoundsModifierSettings::GetType() const
```

AST · строки 35–35

```
35 Возвращает EPCGSettingsType::PointOps
```

<a id="sym-575968"></a>

## UPCGBoundsModifierSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGBoundsModifier.h, строка 40 · function

```
TArray<FPCGPinProperties> UPCGBoundsModifierSettings::InputPinProperties() const
```

Возвращает результат Super::DefaultPointInputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает Super::DefaultPointInputPinProperties()
```

<a id="sym-575969"></a>

## UPCGBoundsModifierSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGBoundsModifier.h, строка 41 · function

```
TArray<FPCGPinProperties> UPCGBoundsModifierSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-575970"></a>

## UPCGBoundsModifierSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGBoundsModifier.h, строка 42 · prototype

```
FPCGElementPtr UPCGBoundsModifierSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566448)

<a id="sym-575971"></a>

## FPCGBoundsModifier::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGBoundsModifier.h, строка 65 · prototype

```
bool FPCGBoundsModifier::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566451)

<a id="sym-575972"></a>

## FPCGBoundsModifier::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/PCGBoundsModifier.h, строка 66 · function

```
bool FPCGBoundsModifier::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–66

```
66 Возвращает true
```

<a id="sym-575973"></a>

## FPCGBoundsModifier::GetPropertiesToAllocate

Plugins/PCG/Source/PCG/Public/Elements/PCGBoundsModifier.h, строка 67 · prototype

```
EPCGPointNativeProperties FPCGBoundsModifier::GetPropertiesToAllocate(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566450)

<a id="sym-575974"></a>

## FPCGBoundsModifier::ShouldCopyPoints

Plugins/PCG/Source/PCG/Public/Elements/PCGBoundsModifier.h, строка 68 · function

```
bool FPCGBoundsModifier::ShouldCopyPoints() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 68–68

```
68 Возвращает true
```

<a id="sym-575975"></a>

## UPCGCleanSplineSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGCleanSpline.h, строка 30 · function

```
FName UPCGCleanSplineSettings::GetDefaultNodeName() const
```

AST · строки 30–30

```
30 Возвращает FName(TEXT("CleanSpline"))
```

<a id="sym-575976"></a>

## UPCGCleanSplineSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGCleanSpline.h, строка 31 · function

```
FText UPCGCleanSplineSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGCleanSplineElement", "NodeTitle", "Clean Spline". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает NSLOCTEXT("PCGCleanSplineElement", "NodeTitle", "Clean Spline")
```

<a id="sym-575977"></a>

## UPCGCleanSplineSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGCleanSpline.h, строка 32 · function

```
FText UPCGCleanSplineSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGCleanSplineElement", "NodeTooltip", "Remove superfluous control points along the spline, such as those that are co-located or collinear.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает NSLOCTEXT("PCGCleanSplineElement", "NodeTooltip", "Remove superfluous control points along the spline, such as those that are co-located or collinear.")
```

<a id="sym-575978"></a>

## UPCGCleanSplineSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGCleanSpline.h, строка 33 · function

```
EPCGSettingsType UPCGCleanSplineSettings::GetType() const
```

AST · строки 33–33

```
33 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-575979"></a>

## UPCGCleanSplineSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/Elements/PCGCleanSpline.h, строка 34 · prototype

```
void UPCGCleanSplineSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0567.md#sym-566468)

<a id="sym-575980"></a>

## UPCGCleanSplineSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/PCGCleanSpline.h, строка 36 · function

```
bool UPCGCleanSplineSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-575981"></a>

## UPCGCleanSplineSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCleanSpline.h, строка 39 · prototype

```
TArray<FPCGPinProperties> UPCGCleanSplineSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566469)

<a id="sym-575982"></a>

## UPCGCleanSplineSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGCleanSpline.h, строка 40 · prototype

```
TArray<FPCGPinProperties> UPCGCleanSplineSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566470)

<a id="sym-575983"></a>

## UPCGCleanSplineSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGCleanSpline.h, строка 41 · prototype

```
FPCGElementPtr UPCGCleanSplineSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566467)

<a id="sym-575984"></a>

## FPCGCleanSplineElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/PCGCleanSpline.h, строка 77 · prototype

```
bool FPCGCleanSplineElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566471)

<a id="sym-575985"></a>

## FPCGCleanSplineElement::ProcessSpline

Plugins/PCG/Source/PCG/Public/Elements/PCGCleanSpline.h, строка 80 · prototype

```
void FPCGCleanSplineElement::ProcessSpline(FPCGContext * InContext,const UPCGCleanSplineSettings * Settings,const FPCGTaggedData & InputData,const UPCGSplineData * InputSplineData) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566472)

<a id="sym-575986"></a>

## FPCGCleanSplineElement::ProcessPolygon

Plugins/PCG/Source/PCG/Public/Elements/PCGCleanSpline.h, строка 81 · prototype

```
void FPCGCleanSplineElement::ProcessPolygon(FPCGContext * InContext,const UPCGCleanSplineSettings * Settings,const FPCGTaggedData & InputData,const UPCGPolygon2DData * InputPolygonData) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566475)

<a id="sym-575987"></a>

## UPCGClusterSettings::UPCGClusterSettings

Plugins/PCG/Source/PCG/Public/Elements/PCGClusterElement.h, строка 29 · prototype

```
UPCGClusterSettings::UPCGClusterSettings(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0567.md#sym-566490)

<a id="sym-575988"></a>

## UPCGClusterSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/PCGClusterElement.h, строка 33 · function

```
FName UPCGClusterSettings::GetDefaultNodeName() const
```

AST · строки 33–33

```
33 Возвращает FName(TEXT("ClusterElement"))
```

<a id="sym-575989"></a>

## UPCGClusterSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/PCGClusterElement.h, строка 34 · function

```
FText UPCGClusterSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGClusterElement", "NodeTitle", "Cluster". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает NSLOCTEXT("PCGClusterElement", "NodeTitle", "Cluster")
```

<a id="sym-575990"></a>

## UPCGClusterSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/PCGClusterElement.h, строка 35 · function

```
EPCGSettingsType UPCGClusterSettings::GetType() const
```

AST · строки 35–35

```
35 Возвращает EPCGSettingsType::PointOps
```

<a id="sym-575991"></a>

## UPCGClusterSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/PCGClusterElement.h, строка 36 · prototype

```
FText UPCGClusterSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566491)

<a id="sym-575992"></a>

## UPCGClusterSettings::UseSeed

Plugins/PCG/Source/PCG/Public/Elements/PCGClusterElement.h, строка 38 · prototype

```
bool UPCGClusterSettings::UseSeed() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566492)

<a id="sym-575993"></a>

## UPCGClusterSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGClusterElement.h, строка 41 · prototype

```
TArray<FPCGPinProperties> UPCGClusterSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566493)

<a id="sym-575994"></a>

## UPCGClusterSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/PCGClusterElement.h, строка 42 · prototype

```
TArray<FPCGPinProperties> UPCGClusterSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566494)

<a id="sym-575995"></a>

## UPCGClusterSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/PCGClusterElement.h, строка 43 · prototype

```
FPCGElementPtr UPCGClusterSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566495)

<a id="sym-575996"></a>

## PCGClusterElement::FClusteringData::FClusteringData

Plugins/PCG/Source/PCG/Public/Elements/PCGClusterElement.h, строка 88 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS PCGClusterElement::FClusteringData::FClusteringData()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-575997"></a>

## PCGClusterElement::FClusteringData::~FClusteringData

Plugins/PCG/Source/PCG/Public/Elements/PCGClusterElement.h, строка 89 · prototype

```
PCGClusterElement::FClusteringData::~FClusteringData()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-575998"></a>

## PCGClusterElement::FClusteringData::FExpectationMaximizationData::FGaussian::FGaussian

Plugins/PCG/Source/PCG/Public/Elements/PCGClusterElement.h, строка 113 · prototype

```
PCGClusterElement::FClusteringData::FExpectationMaximizationData::FGaussian::FGaussian()
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-575999"></a>

## PCGClusterElement::FClusteringData::FExpectationMaximizationData::FGaussian::FGaussian

Plugins/PCG/Source/PCG/Public/Elements/PCGClusterElement.h, строка 115 · function

```
PCGClusterElement::FClusteringData::FExpectationMaximizationData::FGaussian::FGaussian(const FVector & InMean,const FMatrix & InCovariance,const double InWeight)
```

AST · строки 115–116

```
115 Инициализирует — : Mean(InMean), Covariance(InCovariance), Weight(InWeight)
116 Пустое тело функции.
```

<a id="sym-576000"></a>

## PCGClusterElement::FClusteringData::FExpectationMaximizationData::FProbabilityArray::Initialize

Plugins/PCG/Source/PCG/Public/Elements/PCGClusterElement.h, строка 128 · function

```
void PCGClusterElement::FClusteringData::FExpectationMaximizationData::FProbabilityArray::Initialize(const int32 InNumPoints,const int32 InNumCentroids)
```

AST · строки 128–134

```
130 Вызывает check(InNumPoints > 0 && InNumCentroids > 0)
131 Записывает в NumPoints значение InNumPoints
132 Записывает в NumCentroids значение InNumCentroids
133 Вызывает Array.SetNumZeroed(NumPoints * NumCentroids)
```

