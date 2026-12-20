# Записи 1375001–1376000

[По модулям](README.md) · [Предыдущий том](symbols-1375.md) · [Следующий том](symbols-1377.md)

<a id="sym-1375001"></a>

## MaterialExpressionConvertType::ToText

Source/Runtime/Engine/Public/Materials/MaterialExpressionConvert.h, строка 52 · function

```
FText MaterialExpressionConvertType::ToText(const EMaterialExpressionConvertType InConvertType)
```

AST · строки 52–62

```
54 Выбор ветви — switch (InConvertType)
56   Ветка EMaterialExpressionConvertType::Scalar
56     Возвращает LOCTEXT("Scalar", "Scalar")
57   Ветка EMaterialExpressionConvertType::Vector2
57     Возвращает LOCTEXT("Vector2", "Vector2")
58   Ветка EMaterialExpressionConvertType::Vector3
58     Возвращает LOCTEXT("Vector3", "Vector3")
59   Ветка EMaterialExpressionConvertType::Vector4
59     Возвращает LOCTEXT("Vector4", "Vector4")
60   Ветка default
60     Вызывает checkNoEntry()
60     Возвращает INVTEXT("")
```

<a id="sym-1375002"></a>

## FMaterialExpressionConvertMapping::FMaterialExpressionConvertMapping

Source/Runtime/Engine/Public/Materials/MaterialExpressionConvert.h, строка 99 · prototype

```
FMaterialExpressionConvertMapping::FMaterialExpressionConvertMapping()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1375003"></a>

## FMaterialExpressionConvertMapping::FMaterialExpressionConvertMapping

Source/Runtime/Engine/Public/Materials/MaterialExpressionConvert.h, строка 100 · function

```
FMaterialExpressionConvertMapping::FMaterialExpressionConvertMapping(int32 InputIndex,int32 InputComponentIndex,int32 OutputIndex,int32 OutputComponentIndex)
```

AST · строки 100–105

```
101 Инициализирует — : InputIndex(InputIndex) , InputComponentIndex(InputComponentIndex) , OutputIndex(OutputIndex) , OutputComponentIndex(OutputComponentIndex)
105 Пустое тело функции.
```

<a id="sym-1375004"></a>

## UMaterialExpressionConvert::UMaterialExpressionConvert

Source/Runtime/Engine/Public/Materials/MaterialExpressionConvert.h, строка 142 · prototype

```
UMaterialExpressionConvert::UMaterialExpressionConvert(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335971)

<a id="sym-1375005"></a>

## UMaterialExpressionConvert::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionConvert.h, строка 146 · prototype

```
void UMaterialExpressionConvert::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335972)

<a id="sym-1375006"></a>

## UMaterialExpressionConvert::PostEditChangeChainProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionConvert.h, строка 147 · prototype

```
void UMaterialExpressionConvert::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335973)

<a id="sym-1375007"></a>

## UMaterialExpressionConvert::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionConvert.h, строка 153 · prototype

```
void UMaterialExpressionConvert::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336218)

<a id="sym-1375008"></a>

## UMaterialExpressionConvert::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionConvert.h, строка 154 · prototype

```
int32 UMaterialExpressionConvert::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335974)

<a id="sym-1375009"></a>

## UMaterialExpressionConvert::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionConvert.h, строка 155 · prototype

```
void UMaterialExpressionConvert::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335975)

<a id="sym-1375010"></a>

## UMaterialExpressionConvert::GetConnectorToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionConvert.h, строка 156 · prototype

```
void UMaterialExpressionConvert::GetConnectorToolTip(int32 InputIndex,int32 OutputIndex,TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335976)

<a id="sym-1375011"></a>

## UMaterialExpressionConvert::CountInputs

Source/Runtime/Engine/Public/Materials/MaterialExpressionConvert.h, строка 158 · prototype

```
int32 UMaterialExpressionConvert::CountInputs() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335977)

<a id="sym-1375012"></a>

## UMaterialExpressionConvert::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionConvert.h, строка 159 · prototype

```
EMaterialValueType UMaterialExpressionConvert::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335978)

<a id="sym-1375013"></a>

## UMaterialExpressionConvert::GetInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionConvert.h, строка 160 · prototype

```
FExpressionInput * UMaterialExpressionConvert::GetInput(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335979)

<a id="sym-1375014"></a>

## UMaterialExpressionConvert::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionConvert.h, строка 162 · prototype

```
EMaterialValueType UMaterialExpressionConvert::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335980)

<a id="sym-1375015"></a>

## UMaterialExpressionConvert::GetOutputs

Source/Runtime/Engine/Public/Materials/MaterialExpressionConvert.h, строка 163 · prototype

```
TArray<FExpressionOutput> & UMaterialExpressionConvert::GetOutputs()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335981)

<a id="sym-1375016"></a>

## UMaterialExpressionConvert::CanDeletePin

Source/Runtime/Engine/Public/Materials/MaterialExpressionConvert.h, строка 165 · prototype

```
bool UMaterialExpressionConvert::CanDeletePin(EEdGraphPinDirection PinDirection,int32 PinIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335982)

<a id="sym-1375017"></a>

## UMaterialExpressionConvert::DeletePin

Source/Runtime/Engine/Public/Materials/MaterialExpressionConvert.h, строка 166 · prototype

```
void UMaterialExpressionConvert::DeletePin(EEdGraphPinDirection PinDirection,int32 PinIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335983)

<a id="sym-1375018"></a>

## UMaterialExpressionConvert::CreateCustomGraphNodeWidget

Source/Runtime/Engine/Public/Materials/MaterialExpressionConvert.h, строка 167 · prototype

```
TSharedPtr<class SGraphNodeMaterialBase> UMaterialExpressionConvert::CreateCustomGraphNodeWidget()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335984)

<a id="sym-1375019"></a>

## UMaterialExpressionConvert::RegisterAdditionalMenuActions

Source/Runtime/Engine/Public/Materials/MaterialExpressionConvert.h, строка 168 · prototype

```
void UMaterialExpressionConvert::RegisterAdditionalMenuActions(FGraphActionMenuBuilder & ActionMenuBuilder,const FText & CategoryName)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335985)

<a id="sym-1375020"></a>

## UMaterialExpressionConvert::RecreateOutputs

Source/Runtime/Engine/Public/Materials/MaterialExpressionConvert.h, строка 173 · prototype

```
void UMaterialExpressionConvert::RecreateOutputs()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335990)

<a id="sym-1375021"></a>

## UMaterialExpressionConvert::IsValidComponentIndex

Source/Runtime/Engine/Public/Materials/MaterialExpressionConvert.h, строка 174 · prototype

```
bool UMaterialExpressionConvert::IsValidComponentIndex(int32 InComponentIndex,EMaterialExpressionConvertType InType) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335991)

<a id="sym-1375022"></a>

## UMaterialExpressionCosine::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionCosine.h, строка 27 · prototype

```
void UMaterialExpressionCosine::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336108)

<a id="sym-1375023"></a>

## UMaterialExpressionCosine::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionCosine.h, строка 28 · prototype

```
int32 UMaterialExpressionCosine::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334832)

<a id="sym-1375024"></a>

## UMaterialExpressionCosine::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionCosine.h, строка 29 · prototype

```
void UMaterialExpressionCosine::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334833)

<a id="sym-1375025"></a>

## UMaterialExpressionCosine::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionCosine.h, строка 30 · function

```
FText UMaterialExpressionCosine::GetKeywords() const
```

AST · строки 30–30

```
30 Возвращает FText::FromString(TEXT("cos"))
```

<a id="sym-1375026"></a>

## UMaterialExpressionCrossProduct::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionCrossProduct.h, строка 28 · prototype

```
void UMaterialExpressionCrossProduct::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336128)

<a id="sym-1375027"></a>

## UMaterialExpressionCrossProduct::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionCrossProduct.h, строка 29 · prototype

```
int32 UMaterialExpressionCrossProduct::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334807)

<a id="sym-1375028"></a>

## UMaterialExpressionCrossProduct::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionCrossProduct.h, строка 30 · prototype

```
void UMaterialExpressionCrossProduct::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334808)

<a id="sym-1375029"></a>

## UMaterialExpressionCurveAtlasRowParameter::IsUsedAsAtlasPosition

Source/Runtime/Engine/Public/Materials/MaterialExpressionCurveAtlasRowParameter.h, строка 25 · function

```
bool UMaterialExpressionCurveAtlasRowParameter::IsUsedAsAtlasPosition() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-1375030"></a>

## UMaterialExpressionCurveAtlasRowParameter::GetReferencedTexture

Source/Runtime/Engine/Public/Materials/MaterialExpressionCurveAtlasRowParameter.h, строка 26 · prototype

```
UObject * UMaterialExpressionCurveAtlasRowParameter::GetReferencedTexture() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335842)

<a id="sym-1375031"></a>

## UMaterialExpressionCurveAtlasRowParameter::CanReferenceTexture

Source/Runtime/Engine/Public/Materials/MaterialExpressionCurveAtlasRowParameter.h, строка 27 · function

```
bool UMaterialExpressionCurveAtlasRowParameter::CanReferenceTexture() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-1375032"></a>

## UMaterialExpressionCurveAtlasRowParameter::GetParameterValue

Source/Runtime/Engine/Public/Materials/MaterialExpressionCurveAtlasRowParameter.h, строка 30 · prototype

```
bool UMaterialExpressionCurveAtlasRowParameter::GetParameterValue(FMaterialParameterMetadata & OutMeta) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335845)

<a id="sym-1375033"></a>

## UMaterialExpressionCurveAtlasRowParameter::SetParameterValue

Source/Runtime/Engine/Public/Materials/MaterialExpressionCurveAtlasRowParameter.h, строка 31 · prototype

```
bool UMaterialExpressionCurveAtlasRowParameter::SetParameterValue(const FName & Name,const FMaterialParameterMetadata & Meta,EMaterialExpressionSetParameterValueFlags Flags)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335846)

<a id="sym-1375034"></a>

## UMaterialExpressionCurveAtlasRowParameter::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionCurveAtlasRowParameter.h, строка 33 · function

```
EMaterialValueType UMaterialExpressionCurveAtlasRowParameter::GetInputValueType(int32 InputIndex)
```

AST · строки 33–36

```
35 Возвращает MCT_Float
```

<a id="sym-1375035"></a>

## UMaterialExpressionCurveAtlasRowParameter::IsInputConnectionRequired

Source/Runtime/Engine/Public/Materials/MaterialExpressionCurveAtlasRowParameter.h, строка 38 · function

```
bool UMaterialExpressionCurveAtlasRowParameter::IsInputConnectionRequired(int32 InputIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-1375036"></a>

## UMaterialExpressionCurveAtlasRowParameter::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionCurveAtlasRowParameter.h, строка 39 · prototype

```
void UMaterialExpressionCurveAtlasRowParameter::Build(MIR::FEmitter & Em)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336180)

<a id="sym-1375037"></a>

## UMaterialExpressionCurveAtlasRowParameter::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionCurveAtlasRowParameter.h, строка 40 · prototype

```
int32 UMaterialExpressionCurveAtlasRowParameter::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335844)

<a id="sym-1375038"></a>

## UMaterialExpressionCurveAtlasRowParameter::GetTexturesForceMaterialRecompile

Source/Runtime/Engine/Public/Materials/MaterialExpressionCurveAtlasRowParameter.h, строка 41 · prototype

```
void UMaterialExpressionCurveAtlasRowParameter::GetTexturesForceMaterialRecompile(TArray<UTexture * > & Textures) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335843)

<a id="sym-1375039"></a>

## UMaterialExpressionCurveAtlasRowParameter::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionCurveAtlasRowParameter.h, строка 42 · prototype

```
void UMaterialExpressionCurveAtlasRowParameter::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335847)

<a id="sym-1375040"></a>

## UMaterialExpressionCurveAtlasRowParameter::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionCurveAtlasRowParameter.h, строка 43 · function

```
void UMaterialExpressionCurveAtlasRowParameter::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 43–47

```
45 Вызывает OutCaptions.Empty()
46 Вызывает OutCaptions.Add(TEXT(""))
```

<a id="sym-1375041"></a>

## UMaterialExpressionCurveAtlasRowParameter::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionCurveAtlasRowParameter.h, строка 49 · function

```
FName UMaterialExpressionCurveAtlasRowParameter::GetInputName(int32 InputIndex) const
```

Возвращает результат TEXT с аргументами "CurveTime". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает TEXT("CurveTime")
```

<a id="sym-1375042"></a>

## FCustomInput::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustom.h, строка 29 · prototype

```
FCustomInput::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1375043"></a>

## FCustomOutput::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustom.h, строка 41 · prototype

```
FCustomOutput::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1375044"></a>

## FCustomDefine::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustom.h, строка 53 · prototype

```
FCustomDefine::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1375045"></a>

## UMaterialExpressionCustom::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustom.h, строка 108 · prototype

```
void UMaterialExpressionCustom::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335326)

<a id="sym-1375046"></a>

## UMaterialExpressionCustom::RebuildOutputs

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustom.h, строка 109 · prototype

```
void UMaterialExpressionCustom::RebuildOutputs()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335327)

<a id="sym-1375047"></a>

## UMaterialExpressionCustom::Serialize

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustom.h, строка 111 · prototype

```
void UMaterialExpressionCustom::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335332)

<a id="sym-1375048"></a>

## UMaterialExpressionCustom::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustom.h, строка 116 · prototype

```
void UMaterialExpressionCustom::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336298)

Комментарий исходника

```
~ Begin UMaterialExpression Interface
```

<a id="sym-1375049"></a>

## UMaterialExpressionCustom::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustom.h, строка 117 · prototype

```
int32 UMaterialExpressionCustom::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335321)

<a id="sym-1375050"></a>

## UMaterialExpressionCustom::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustom.h, строка 118 · prototype

```
void UMaterialExpressionCustom::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335322)

<a id="sym-1375051"></a>

## UMaterialExpressionCustom::GetCreationName

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustom.h, строка 119 · function

```
FText UMaterialExpressionCustom::GetCreationName() const
```

AST · строки 119–119

```
119 Возвращает FText::FromString(TEXT("Custom"))
```

<a id="sym-1375052"></a>

## UMaterialExpressionCustom::GetInputsView

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustom.h, строка 120 · prototype

```
TArrayView<FExpressionInput * > UMaterialExpressionCustom::GetInputsView()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335323)

<a id="sym-1375053"></a>

## UMaterialExpressionCustom::GetInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustom.h, строка 121 · prototype

```
FExpressionInput * UMaterialExpressionCustom::GetInput(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335324)

<a id="sym-1375054"></a>

## UMaterialExpressionCustom::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustom.h, строка 122 · prototype

```
FName UMaterialExpressionCustom::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335325)

<a id="sym-1375055"></a>

## UMaterialExpressionCustom::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustom.h, строка 123 · function

```
EMaterialValueType UMaterialExpressionCustom::GetInputValueType(int32 InputIndex)
```

AST · строки 123–123

```
123 Возвращает MCT_Unknown
```

<a id="sym-1375056"></a>

## UMaterialExpressionCustom::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustom.h, строка 124 · prototype

```
EMaterialValueType UMaterialExpressionCustom::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335328)

<a id="sym-1375057"></a>

## UMaterialExpressionCustom::IsResultMaterialAttributes

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustom.h, строка 125 · prototype

```
bool UMaterialExpressionCustom::IsResultMaterialAttributes(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335329)

<a id="sym-1375058"></a>

## UMaterialExpressionCustom::GetIncludeFilePaths

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustom.h, строка 126 · prototype

```
void UMaterialExpressionCustom::GetIncludeFilePaths(TSet<FString> & OutIncludeFilePaths) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335330)

<a id="sym-1375059"></a>

## UMaterialExpressionCustom::HasPixelDiscard

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustom.h, строка 133 · prototype

```
bool UMaterialExpressionCustom::HasPixelDiscard() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335331)

Комментарий исходника

```
Returns true if this expression may conditionally discard pixels using clip() or discard.
The string search is conservative so ContainsClipInstruction lets the material author override if necessary.
```

<a id="sym-1375060"></a>

## UMaterialExpressionCustomOutput::GetNumOutputs

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustomOutput.h, строка 21 · function

```
int32 UMaterialExpressionCustomOutput::GetNumOutputs() const
```

AST · строки 21–21

```
21 Возвращает 1
```

<a id="sym-1375061"></a>

## UMaterialExpressionCustomOutput::GetMaxOutputs

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustomOutput.h, строка 23 · function

```
int32 UMaterialExpressionCustomOutput::GetMaxOutputs() const
```

AST · строки 23–23

```
23 Возвращает -1
```

<a id="sym-1375062"></a>

## UMaterialExpressionCustomOutput::GetFunctionName

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustomOutput.h, строка 24 · prototype

```
FString UMaterialExpressionCustomOutput::GetFunctionName() const
```

Явное объявление · строки 24–24

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1375063"></a>

## UMaterialExpressionCustomOutput::GetDisplayName

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustomOutput.h, строка 25 · function

```
FString UMaterialExpressionCustomOutput::GetDisplayName() const
```

Возвращает результат GetFunctionName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает GetFunctionName()
```

<a id="sym-1375064"></a>

## UMaterialExpressionCustomOutput::HasCustomSourceOutput

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustomOutput.h, строка 29 · function

```
bool UMaterialExpressionCustomOutput::HasCustomSourceOutput()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-1375065"></a>

## UMaterialExpressionCustomOutput::AllowMultipleCustomOutputs

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustomOutput.h, строка 30 · function

```
bool UMaterialExpressionCustomOutput::AllowMultipleCustomOutputs()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-1375066"></a>

## UMaterialExpressionCustomOutput::NeedsCustomOutputDefines

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustomOutput.h, строка 31 · function

```
bool UMaterialExpressionCustomOutput::NeedsCustomOutputDefines()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-1375067"></a>

## UMaterialExpressionCustomOutput::ShouldCompileBeforeAttributes

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustomOutput.h, строка 32 · function

```
bool UMaterialExpressionCustomOutput::ShouldCompileBeforeAttributes()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-1375068"></a>

## UMaterialExpressionCustomOutput::NeedsPreviousFrameEvaluation

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustomOutput.h, строка 33 · function

```
bool UMaterialExpressionCustomOutput::NeedsPreviousFrameEvaluation()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-1375069"></a>

## UMaterialExpressionCustomOutput::GetShaderFrequency

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustomOutput.h, строка 36 · function

```
EShaderFrequency UMaterialExpressionCustomOutput::GetShaderFrequency()
```

AST · строки 36–36

```
36 Возвращает SF_Pixel
```

<a id="sym-1375070"></a>

## UMaterialExpressionCustomOutput::GetShaderFrequency

Source/Runtime/Engine/Public/Materials/MaterialExpressionCustomOutput.h, строка 38 · function

```
EShaderFrequency UMaterialExpressionCustomOutput::GetShaderFrequency(uint32 OutputIndex)
```

AST с фрагментами · строки 38–43

```
40 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetShaderFrequency();
42 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1375071"></a>

## UMaterialExpressionDBufferTexture::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionDBufferTexture.h, строка 36 · prototype

```
void UMaterialExpressionDBufferTexture::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336153)

<a id="sym-1375072"></a>

## UMaterialExpressionDBufferTexture::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionDBufferTexture.h, строка 37 · prototype

```
int32 UMaterialExpressionDBufferTexture::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335182)

<a id="sym-1375073"></a>

## UMaterialExpressionDBufferTexture::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionDBufferTexture.h, строка 38 · prototype

```
void UMaterialExpressionDBufferTexture::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335183)

<a id="sym-1375074"></a>

## UMaterialExpressionDDX::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionDDX.h, строка 24 · prototype

```
void UMaterialExpressionDDX::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336228)

<a id="sym-1375075"></a>

## UMaterialExpressionDDX::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionDDX.h, строка 25 · prototype

```
int32 UMaterialExpressionDDX::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335752)

<a id="sym-1375076"></a>

## UMaterialExpressionDDX::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionDDX.h, строка 26 · prototype

```
void UMaterialExpressionDDX::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335753)

<a id="sym-1375077"></a>

## UMaterialExpressionDDY::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionDDY.h, строка 24 · prototype

```
void UMaterialExpressionDDY::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336229)

<a id="sym-1375078"></a>

## UMaterialExpressionDDY::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionDDY.h, строка 25 · prototype

```
int32 UMaterialExpressionDDY::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335755)

<a id="sym-1375079"></a>

## UMaterialExpressionDDY::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionDDY.h, строка 26 · prototype

```
void UMaterialExpressionDDY::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335756)

<a id="sym-1375080"></a>

## FDataDrivenShaderPlatformInfoInput::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Materials/MaterialExpressionDataDrivenShaderPlatformInfoSwitch.h, строка 26 · prototype

```
FDataDrivenShaderPlatformInfoInput::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1375081"></a>

## UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::GetNameOptions

Source/Runtime/Engine/Public/Materials/MaterialExpressionDataDrivenShaderPlatformInfoSwitch.h, строка 49 · prototype

```
TArray<FString> UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::GetNameOptions() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335057)

<a id="sym-1375082"></a>

## UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::PostLoad

Source/Runtime/Engine/Public/Materials/MaterialExpressionDataDrivenShaderPlatformInfoSwitch.h, строка 55 · prototype

```
void UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::PostLoad()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335059)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1375083"></a>

## UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionDataDrivenShaderPlatformInfoSwitch.h, строка 57 · prototype

```
void UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335066)

<a id="sym-1375084"></a>

## UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::GetEffectiveInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionDataDrivenShaderPlatformInfoSwitch.h, строка 62 · prototype

```
FExpressionInput * UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::GetEffectiveInput(EShaderPlatform ShaderPlatform,FString & OutError)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335060)

<a id="sym-1375085"></a>

## UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionDataDrivenShaderPlatformInfoSwitch.h, строка 65 · prototype

```
void UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336070)

Комментарий исходника

```
~ Begin UMaterialExpression Interface
```

<a id="sym-1375086"></a>

## UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionDataDrivenShaderPlatformInfoSwitch.h, строка 66 · prototype

```
int32 UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335061)

<a id="sym-1375087"></a>

## UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionDataDrivenShaderPlatformInfoSwitch.h, строка 67 · prototype

```
void UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335062)

<a id="sym-1375088"></a>

## UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::IsInputConnectionRequired

Source/Runtime/Engine/Public/Materials/MaterialExpressionDataDrivenShaderPlatformInfoSwitch.h, строка 68 · prototype

```
bool UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::IsInputConnectionRequired(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335063)

<a id="sym-1375089"></a>

## UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionDataDrivenShaderPlatformInfoSwitch.h, строка 69 · prototype

```
FName UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335064)

<a id="sym-1375090"></a>

## UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::IsResultMaterialAttributes

Source/Runtime/Engine/Public/Materials/MaterialExpressionDataDrivenShaderPlatformInfoSwitch.h, строка 70 · prototype

```
bool UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::IsResultMaterialAttributes(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335065)

<a id="sym-1375091"></a>

## UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Public/Materials/MaterialExpressionDataDrivenShaderPlatformInfoSwitch.h, строка 71 · prototype

```
FSubstrateOperator * UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335067)

<a id="sym-1375092"></a>

## UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionDataDrivenShaderPlatformInfoSwitch.h, строка 72 · function

```
EMaterialValueType UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::GetInputValueType(int32 InputIndex)
```

AST · строки 72–72

```
72 Возвращает MCT_Unknown
```

<a id="sym-1375093"></a>

## UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionDataDrivenShaderPlatformInfoSwitch.h, строка 73 · function

```
EMaterialValueType UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::GetOutputValueType(int32 OutputIndex)
```

AST · строки 73–73

```
73 Возвращает MCT_Unknown
```

<a id="sym-1375094"></a>

## UMaterialExpressionDecalColor::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionDecalColor.h, строка 18 · prototype

```
void UMaterialExpressionDecalColor::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335736)

<a id="sym-1375095"></a>

## UMaterialExpressionDecalDerivative::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionDecalDerivative.h, строка 18 · prototype

```
void UMaterialExpressionDecalDerivative::Build(MIR::FEmitter & Em)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336332)

<a id="sym-1375096"></a>

## UMaterialExpressionDecalDerivative::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionDecalDerivative.h, строка 19 · prototype

```
int32 UMaterialExpressionDecalDerivative::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335733)

<a id="sym-1375097"></a>

## UMaterialExpressionDecalDerivative::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionDecalDerivative.h, строка 20 · prototype

```
void UMaterialExpressionDecalDerivative::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335734)

<a id="sym-1375098"></a>

## UMaterialExpressionDecalLifetimeOpacity::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionDecalLifetimeOpacity.h, строка 18 · prototype

```
void UMaterialExpressionDecalLifetimeOpacity::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335738)

<a id="sym-1375099"></a>

## UMaterialExpressionDecalMipmapLevel::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionDecalMipmapLevel.h, строка 31 · prototype

```
void UMaterialExpressionDecalMipmapLevel::Build(MIR::FEmitter & Em)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336333)

<a id="sym-1375100"></a>

## UMaterialExpressionDecalMipmapLevel::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionDecalMipmapLevel.h, строка 32 · prototype

```
int32 UMaterialExpressionDecalMipmapLevel::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335740)

<a id="sym-1375101"></a>

## UMaterialExpressionDecalMipmapLevel::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionDecalMipmapLevel.h, строка 33 · prototype

```
void UMaterialExpressionDecalMipmapLevel::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335741)

<a id="sym-1375102"></a>

## UMaterialExpressionDeltaTime::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionDeltaTime.h, строка 20 · prototype

```
void UMaterialExpressionDeltaTime::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335156)

<a id="sym-1375103"></a>

## UMaterialExpressionDepthFade::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionDepthFade.h, строка 39 · function

```
FName UMaterialExpressionDepthFade::GetInputName(int32 InputIndex) const
```

AST · строки 39–49

```
41 Если (InputIndex == 0)
43   Возвращает TEXT("Opacity")
45 Иначе
47   Возвращает Super::GetInputName(InputIndex)
```

<a id="sym-1375104"></a>

## UMaterialExpressionDepthFade::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionDepthFade.h, строка 50 · prototype

```
void UMaterialExpressionDepthFade::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336271)

<a id="sym-1375105"></a>

## UMaterialExpressionDepthFade::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionDepthFade.h, строка 51 · prototype

```
int32 UMaterialExpressionDepthFade::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335743)

<a id="sym-1375106"></a>

## UMaterialExpressionDepthFade::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionDepthFade.h, строка 52 · function

```
void UMaterialExpressionDepthFade::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 52–55

```
54 Вызывает OutCaptions.Add(TEXT("Depth Fade"))
```

<a id="sym-1375107"></a>

## UMaterialExpressionDepthOfFieldFunction::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionDepthOfFieldFunction.h, строка 44 · prototype

```
void UMaterialExpressionDepthOfFieldFunction::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336334)

<a id="sym-1375108"></a>

## UMaterialExpressionDepthOfFieldFunction::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionDepthOfFieldFunction.h, строка 45 · prototype

```
int32 UMaterialExpressionDepthOfFieldFunction::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335747)

<a id="sym-1375109"></a>

## UMaterialExpressionDepthOfFieldFunction::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionDepthOfFieldFunction.h, строка 46 · prototype

```
void UMaterialExpressionDepthOfFieldFunction::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335748)

<a id="sym-1375110"></a>

## UMaterialExpressionDeriveNormalZ::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionDeriveNormalZ.h, строка 24 · prototype

```
void UMaterialExpressionDeriveNormalZ::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336272)

<a id="sym-1375111"></a>

## UMaterialExpressionDeriveNormalZ::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionDeriveNormalZ.h, строка 25 · prototype

```
int32 UMaterialExpressionDeriveNormalZ::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335316)

<a id="sym-1375112"></a>

## UMaterialExpressionDeriveNormalZ::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionDeriveNormalZ.h, строка 26 · prototype

```
void UMaterialExpressionDeriveNormalZ::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335317)

<a id="sym-1375113"></a>

## UMaterialExpressionDesaturation::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionDesaturation.h, строка 38 · prototype

```
void UMaterialExpressionDesaturation::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336115)

<a id="sym-1375114"></a>

## UMaterialExpressionDesaturation::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionDesaturation.h, строка 39 · prototype

```
int32 UMaterialExpressionDesaturation::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334968)

<a id="sym-1375115"></a>

## UMaterialExpressionDesaturation::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionDesaturation.h, строка 40 · function

```
void UMaterialExpressionDesaturation::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 40–43

```
42 Вызывает OutCaptions.Add(TEXT("Desaturation"))
```

<a id="sym-1375116"></a>

## UMaterialExpressionDistance::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionDistance.h, строка 28 · prototype

```
void UMaterialExpressionDistance::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336116)

<a id="sym-1375117"></a>

## UMaterialExpressionDistance::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionDistance.h, строка 29 · prototype

```
int32 UMaterialExpressionDistance::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335709)

<a id="sym-1375118"></a>

## UMaterialExpressionDistance::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionDistance.h, строка 30 · prototype

```
void UMaterialExpressionDistance::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335710)

<a id="sym-1375119"></a>

## UMaterialExpressionDistanceCullFade::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionDistanceCullFade.h, строка 21 · prototype

```
void UMaterialExpressionDistanceCullFade::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336335)

<a id="sym-1375120"></a>

## UMaterialExpressionDistanceCullFade::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionDistanceCullFade.h, строка 22 · prototype

```
int32 UMaterialExpressionDistanceCullFade::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335309)

<a id="sym-1375121"></a>

## UMaterialExpressionDistanceCullFade::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionDistanceCullFade.h, строка 23 · prototype

```
void UMaterialExpressionDistanceCullFade::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335310)

<a id="sym-1375122"></a>

## UMaterialExpressionDistanceFieldApproxAO::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionDistanceFieldApproxAO.h, строка 51 · prototype

```
void UMaterialExpressionDistanceFieldApproxAO::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336273)

<a id="sym-1375123"></a>

## UMaterialExpressionDistanceFieldApproxAO::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionDistanceFieldApproxAO.h, строка 52 · prototype

```
FName UMaterialExpressionDistanceFieldApproxAO::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335687)

<a id="sym-1375124"></a>

## UMaterialExpressionDistanceFieldApproxAO::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionDistanceFieldApproxAO.h, строка 53 · prototype

```
void UMaterialExpressionDistanceFieldApproxAO::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335688)

<a id="sym-1375125"></a>

## UMaterialExpressionDistanceFieldApproxAO::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionDistanceFieldApproxAO.h, строка 54 · prototype

```
int32 UMaterialExpressionDistanceFieldApproxAO::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335689)

<a id="sym-1375126"></a>

## UMaterialExpressionDistanceFieldApproxAO::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionDistanceFieldApproxAO.h, строка 55 · prototype

```
void UMaterialExpressionDistanceFieldApproxAO::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335690)

<a id="sym-1375127"></a>

## UMaterialExpressionDistanceFieldGradient::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionDistanceFieldGradient.h, строка 28 · prototype

```
void UMaterialExpressionDistanceFieldGradient::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336281)

<a id="sym-1375128"></a>

## UMaterialExpressionDistanceFieldGradient::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionDistanceFieldGradient.h, строка 29 · prototype

```
FName UMaterialExpressionDistanceFieldGradient::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335683)

<a id="sym-1375129"></a>

## UMaterialExpressionDistanceFieldGradient::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionDistanceFieldGradient.h, строка 30 · prototype

```
void UMaterialExpressionDistanceFieldGradient::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335684)

<a id="sym-1375130"></a>

## UMaterialExpressionDistanceFieldGradient::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionDistanceFieldGradient.h, строка 31 · prototype

```
int32 UMaterialExpressionDistanceFieldGradient::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335685)

<a id="sym-1375131"></a>

## UMaterialExpressionDistanceFieldGradient::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionDistanceFieldGradient.h, строка 32 · prototype

```
void UMaterialExpressionDistanceFieldGradient::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335686)

<a id="sym-1375132"></a>

## UMaterialExpressionDistanceFieldsRenderingSwitch::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionDistanceFieldsRenderingSwitch.h, строка 29 · prototype

```
void UMaterialExpressionDistanceFieldsRenderingSwitch::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336071)

<a id="sym-1375133"></a>

## UMaterialExpressionDistanceFieldsRenderingSwitch::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionDistanceFieldsRenderingSwitch.h, строка 30 · prototype

```
int32 UMaterialExpressionDistanceFieldsRenderingSwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335311)

<a id="sym-1375134"></a>

## UMaterialExpressionDistanceFieldsRenderingSwitch::IsResultMaterialAttributes

Source/Runtime/Engine/Public/Materials/MaterialExpressionDistanceFieldsRenderingSwitch.h, строка 31 · prototype

```
bool UMaterialExpressionDistanceFieldsRenderingSwitch::IsResultMaterialAttributes(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335312)

<a id="sym-1375135"></a>

## UMaterialExpressionDistanceFieldsRenderingSwitch::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionDistanceFieldsRenderingSwitch.h, строка 32 · function

```
EMaterialValueType UMaterialExpressionDistanceFieldsRenderingSwitch::GetInputValueType(int32 InputIndex)
```

AST · строки 32–32

```
32 Возвращает MCT_Unknown
```

<a id="sym-1375136"></a>

## UMaterialExpressionDistanceFieldsRenderingSwitch::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionDistanceFieldsRenderingSwitch.h, строка 33 · function

```
EMaterialValueType UMaterialExpressionDistanceFieldsRenderingSwitch::GetOutputValueType(int32 OutputIndex)
```

AST · строки 33–33

```
33 Возвращает MCT_Unknown
```

<a id="sym-1375137"></a>

## UMaterialExpressionDistanceFieldsRenderingSwitch::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionDistanceFieldsRenderingSwitch.h, строка 34 · prototype

```
void UMaterialExpressionDistanceFieldsRenderingSwitch::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335313)

<a id="sym-1375138"></a>

## UMaterialExpressionDistanceToNearestSurface::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionDistanceToNearestSurface.h, строка 28 · prototype

```
void UMaterialExpressionDistanceToNearestSurface::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336282)

<a id="sym-1375139"></a>

## UMaterialExpressionDistanceToNearestSurface::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionDistanceToNearestSurface.h, строка 29 · prototype

```
FName UMaterialExpressionDistanceToNearestSurface::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335679)

<a id="sym-1375140"></a>

## UMaterialExpressionDistanceToNearestSurface::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionDistanceToNearestSurface.h, строка 30 · prototype

```
void UMaterialExpressionDistanceToNearestSurface::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335680)

<a id="sym-1375141"></a>

## UMaterialExpressionDistanceToNearestSurface::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionDistanceToNearestSurface.h, строка 31 · prototype

```
int32 UMaterialExpressionDistanceToNearestSurface::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335681)

<a id="sym-1375142"></a>

## UMaterialExpressionDistanceToNearestSurface::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionDistanceToNearestSurface.h, строка 32 · prototype

```
void UMaterialExpressionDistanceToNearestSurface::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335682)

<a id="sym-1375143"></a>

## UMaterialExpressionDivide::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionDivide.h, строка 36 · prototype

```
void UMaterialExpressionDivide::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336122)

<a id="sym-1375144"></a>

## UMaterialExpressionDivide::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionDivide.h, строка 37 · prototype

```
int32 UMaterialExpressionDivide::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334752)

<a id="sym-1375145"></a>

## UMaterialExpressionDivide::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionDivide.h, строка 38 · prototype

```
void UMaterialExpressionDivide::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334753)

<a id="sym-1375146"></a>

## UMaterialExpressionDivide::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionDivide.h, строка 39 · function

```
FText UMaterialExpressionDivide::GetKeywords() const
```

AST · строки 39–39

```
39 Возвращает FText::FromString(TEXT("/"))
```

<a id="sym-1375147"></a>

## UMaterialExpressionDotProduct::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionDotProduct.h, строка 28 · prototype

```
void UMaterialExpressionDotProduct::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336127)

<a id="sym-1375148"></a>

## UMaterialExpressionDotProduct::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionDotProduct.h, строка 29 · prototype

```
int32 UMaterialExpressionDotProduct::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334805)

<a id="sym-1375149"></a>

## UMaterialExpressionDotProduct::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionDotProduct.h, строка 30 · prototype

```
void UMaterialExpressionDotProduct::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334806)

<a id="sym-1375150"></a>

## UMaterialExpressionDoubleVectorParameter::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionDoubleVectorParameter.h, строка 22 · prototype

```
void UMaterialExpressionDoubleVectorParameter::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336064)

<a id="sym-1375151"></a>

## UMaterialExpressionDoubleVectorParameter::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionDoubleVectorParameter.h, строка 23 · prototype

```
int32 UMaterialExpressionDoubleVectorParameter::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334984)

<a id="sym-1375152"></a>

## UMaterialExpressionDoubleVectorParameter::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionDoubleVectorParameter.h, строка 24 · prototype

```
void UMaterialExpressionDoubleVectorParameter::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334985)

<a id="sym-1375153"></a>

## UMaterialExpressionDoubleVectorParameter::GetParameterValue

Source/Runtime/Engine/Public/Materials/MaterialExpressionDoubleVectorParameter.h, строка 25 · function

```
bool UMaterialExpressionDoubleVectorParameter::GetParameterValue(FMaterialParameterMetadata & OutMeta) const
```

AST · строки 25–29

```
27 Записывает в OutMeta.Value значение DefaultValue
28 Возвращает Super::GetParameterValue(OutMeta)
```

<a id="sym-1375154"></a>

## UMaterialExpressionDoubleVectorParameter::SetParameterValue

Source/Runtime/Engine/Public/Materials/MaterialExpressionDoubleVectorParameter.h, строка 30 · function

```
bool UMaterialExpressionDoubleVectorParameter::SetParameterValue(const FName & Name,const FMaterialParameterMetadata & Meta,EMaterialExpressionSetParameterValueFlags Flags)
```

AST · строки 30–45

```
32 Если (Meta.Value.Type == EMaterialParameterType::DoubleVector)
34   Если (SetParameterValue(Name, Meta.Value.AsVector4d(), Flags))
36     Если (EnumHasAnyFlags(Flags, EMaterialExpressionSetParameterValueFlags::AssignGroupAndSortPriority))
38       Записывает в Group значение Meta.Group
39       Записывает в SortPriority значение Meta.SortPriority
41     Возвращает true
44 Возвращает false
```

<a id="sym-1375155"></a>

## UMaterialExpressionDoubleVectorParameter::SetParameterValue

Source/Runtime/Engine/Public/Materials/MaterialExpressionDoubleVectorParameter.h, строка 50 · prototype

```
bool UMaterialExpressionDoubleVectorParameter::SetParameterValue(FName InParameterName,FVector4d InValue,EMaterialExpressionSetParameterValueFlags Flags)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334986)

<a id="sym-1375156"></a>

## UMaterialExpressionDoubleVectorParameter::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionDoubleVectorParameter.h, строка 52 · prototype

```
void UMaterialExpressionDoubleVectorParameter::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334987)

<a id="sym-1375157"></a>

## UMaterialExpressionDynamicParameter::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionDynamicParameter.h, строка 41 · prototype

```
void UMaterialExpressionDynamicParameter::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335133)

<a id="sym-1375158"></a>

## UMaterialExpressionDynamicParameter::PostLoad

Source/Runtime/Engine/Public/Materials/MaterialExpressionDynamicParameter.h, строка 44 · prototype

```
void UMaterialExpressionDynamicParameter::PostLoad()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335134)

<a id="sym-1375159"></a>

## UMaterialExpressionDynamicParameter::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionDynamicParameter.h, строка 49 · prototype

```
void UMaterialExpressionDynamicParameter::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336301)

<a id="sym-1375160"></a>

## UMaterialExpressionDynamicParameter::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionDynamicParameter.h, строка 50 · prototype

```
int32 UMaterialExpressionDynamicParameter::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335128)

<a id="sym-1375161"></a>

## UMaterialExpressionDynamicParameter::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionDynamicParameter.h, строка 51 · prototype

```
void UMaterialExpressionDynamicParameter::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335131)

<a id="sym-1375162"></a>

## UMaterialExpressionDynamicParameter::GetOutputs

Source/Runtime/Engine/Public/Materials/MaterialExpressionDynamicParameter.h, строка 52 · prototype

```
TArray<FExpressionOutput> & UMaterialExpressionDynamicParameter::GetOutputs()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335129)

<a id="sym-1375163"></a>

## UMaterialExpressionDynamicParameter::MatchesSearchQuery

Source/Runtime/Engine/Public/Materials/MaterialExpressionDynamicParameter.h, строка 53 · prototype

```
bool UMaterialExpressionDynamicParameter::MatchesSearchQuery(const TCHAR * SearchQuery)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335132)

<a id="sym-1375164"></a>

## UMaterialExpressionDynamicParameter::GetWidth

Source/Runtime/Engine/Public/Materials/MaterialExpressionDynamicParameter.h, строка 54 · prototype

```
int32 UMaterialExpressionDynamicParameter::GetWidth() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335130)

<a id="sym-1375165"></a>

## UMaterialExpressionDynamicParameter::GetLabelPadding

Source/Runtime/Engine/Public/Materials/MaterialExpressionDynamicParameter.h, строка 55 · function

```
int32 UMaterialExpressionDynamicParameter::GetLabelPadding()
```

AST · строки 55–55

```
55 Возвращает 8
```

<a id="sym-1375166"></a>

## UMaterialExpressionDynamicParameter::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionDynamicParameter.h, строка 56 · function

```
FText UMaterialExpressionDynamicParameter::GetKeywords() const
```

AST · строки 56–56

```
56 Возвращает FText::FromString(TEXT("dynamic"))
```

<a id="sym-1375167"></a>

## UMaterialExpressionDynamicParameter::UpdateDynamicParameterProperties

Source/Runtime/Engine/Public/Materials/MaterialExpressionDynamicParameter.h, строка 66 · prototype

```
void UMaterialExpressionDynamicParameter::UpdateDynamicParameterProperties()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335135)

Комментарий исходника

```
Iterate through all of the expression nodes until we find another 
dynamic parameter we can copy the properties from
```

<a id="sym-1375168"></a>

## UMaterialExpressionDynamicParameter::CopyDynamicParameterProperties

Source/Runtime/Engine/Public/Materials/MaterialExpressionDynamicParameter.h, строка 75 · prototype

```
bool UMaterialExpressionDynamicParameter::CopyDynamicParameterProperties(const UMaterialExpressionDynamicParameter * FromParam)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335136)

Комментарий исходника

```
Copy the properties from the specified dynamic parameter

@param	FromParam	The param to copy from
@return	true if sucessful
```

<a id="sym-1375169"></a>

## UMaterialExpressionExponential::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionExponential.h, строка 21 · prototype

```
void UMaterialExpressionExponential::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336092)

<a id="sym-1375170"></a>

## UMaterialExpressionExponential::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionExponential.h, строка 22 · prototype

```
int32 UMaterialExpressionExponential::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335196)

<a id="sym-1375171"></a>

## UMaterialExpressionExponential::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionExponential.h, строка 23 · prototype

```
void UMaterialExpressionExponential::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335197)

<a id="sym-1375172"></a>

## UMaterialExpressionExponential::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionExponential.h, строка 24 · prototype

```
void UMaterialExpressionExponential::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335198)

<a id="sym-1375173"></a>

## UMaterialExpressionExponential::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionExponential.h, строка 25 · function

```
FText UMaterialExpressionExponential::GetKeywords() const
```

AST · строки 25–25

```
25 Возвращает FText::FromString(TEXT("exp"))
```

<a id="sym-1375174"></a>

## UMaterialExpressionExponential2::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionExponential2.h, строка 21 · prototype

```
void UMaterialExpressionExponential2::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336093)

<a id="sym-1375175"></a>

## UMaterialExpressionExponential2::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionExponential2.h, строка 22 · prototype

```
int32 UMaterialExpressionExponential2::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335199)

<a id="sym-1375176"></a>

## UMaterialExpressionExponential2::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionExponential2.h, строка 23 · prototype

```
void UMaterialExpressionExponential2::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335200)

<a id="sym-1375177"></a>

## UMaterialExpressionExponential2::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionExponential2.h, строка 24 · prototype

```
void UMaterialExpressionExponential2::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335201)

<a id="sym-1375178"></a>

## UMaterialExpressionExponential2::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionExponential2.h, строка 25 · function

```
FText UMaterialExpressionExponential2::GetKeywords() const
```

AST · строки 25–25

```
25 Возвращает FText::FromString(TEXT("exp2"))
```

<a id="sym-1375179"></a>

## UMaterialExpressionExternalCodeBase::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionExternalCodeBase.h, строка 24 · prototype

```
void UMaterialExpressionExternalCodeBase::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336114)

<a id="sym-1375180"></a>

## UMaterialExpressionExternalCodeBase::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionExternalCodeBase.h, строка 25 · prototype

```
int32 UMaterialExpressionExternalCodeBase::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334681)

<a id="sym-1375181"></a>

## UMaterialExpressionEyeAdaptation::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionEyeAdaptation.h, строка 22 · prototype

```
int32 UMaterialExpressionEyeAdaptation::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335782)

<a id="sym-1375182"></a>

## UMaterialExpressionEyeAdaptation::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionEyeAdaptation.h, строка 23 · prototype

```
void UMaterialExpressionEyeAdaptation::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335783)

<a id="sym-1375183"></a>

## UMaterialExpressionEyeAdaptationInverse::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionEyeAdaptationInverse.h, строка 22 · prototype

```
void UMaterialExpressionEyeAdaptationInverse::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336131)

<a id="sym-1375184"></a>

## UMaterialExpressionEyeAdaptationInverse::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionEyeAdaptationInverse.h, строка 23 · prototype

```
int32 UMaterialExpressionEyeAdaptationInverse::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335785)

<a id="sym-1375185"></a>

## UMaterialExpressionEyeAdaptationInverse::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionEyeAdaptationInverse.h, строка 24 · prototype

```
void UMaterialExpressionEyeAdaptationInverse::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335786)

<a id="sym-1375186"></a>

## UMaterialExpressionFeatureLevelSwitch::Serialize

Source/Runtime/Engine/Public/Materials/MaterialExpressionFeatureLevelSwitch.h, строка 31 · prototype

```
void UMaterialExpressionFeatureLevelSwitch::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335055)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1375187"></a>

## UMaterialExpressionFeatureLevelSwitch::GetFeatureLevelToCompile

Source/Runtime/Engine/Public/Materials/MaterialExpressionFeatureLevelSwitch.h, строка 35 · prototype

```
ERHIFeatureLevel::Type UMaterialExpressionFeatureLevelSwitch::GetFeatureLevelToCompile(EShaderPlatform ShaderPlatform,ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335049)

<a id="sym-1375188"></a>

## UMaterialExpressionFeatureLevelSwitch::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionFeatureLevelSwitch.h, строка 38 · prototype

```
void UMaterialExpressionFeatureLevelSwitch::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336072)

Комментарий исходника

```
~ Begin UMaterialExpression Interface
```

<a id="sym-1375189"></a>

## UMaterialExpressionFeatureLevelSwitch::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionFeatureLevelSwitch.h, строка 39 · prototype

```
int32 UMaterialExpressionFeatureLevelSwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335050)

<a id="sym-1375190"></a>

## UMaterialExpressionFeatureLevelSwitch::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionFeatureLevelSwitch.h, строка 40 · prototype

```
void UMaterialExpressionFeatureLevelSwitch::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335051)

<a id="sym-1375191"></a>

## UMaterialExpressionFeatureLevelSwitch::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionFeatureLevelSwitch.h, строка 42 · prototype

```
FName UMaterialExpressionFeatureLevelSwitch::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335052)

<a id="sym-1375192"></a>

## UMaterialExpressionFeatureLevelSwitch::IsInputConnectionRequired

Source/Runtime/Engine/Public/Materials/MaterialExpressionFeatureLevelSwitch.h, строка 43 · prototype

```
bool UMaterialExpressionFeatureLevelSwitch::IsInputConnectionRequired(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335053)

<a id="sym-1375193"></a>

## UMaterialExpressionFeatureLevelSwitch::IsResultMaterialAttributes

Source/Runtime/Engine/Public/Materials/MaterialExpressionFeatureLevelSwitch.h, строка 44 · prototype

```
bool UMaterialExpressionFeatureLevelSwitch::IsResultMaterialAttributes(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335054)

<a id="sym-1375194"></a>

## UMaterialExpressionFeatureLevelSwitch::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionFeatureLevelSwitch.h, строка 45 · function

```
EMaterialValueType UMaterialExpressionFeatureLevelSwitch::GetInputValueType(int32 InputIndex)
```

AST · строки 45–45

```
45 Возвращает MCT_Unknown
```

<a id="sym-1375195"></a>

## UMaterialExpressionFeatureLevelSwitch::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionFeatureLevelSwitch.h, строка 46 · function

```
EMaterialValueType UMaterialExpressionFeatureLevelSwitch::GetOutputValueType(int32 OutputIndex)
```

AST · строки 46–46

```
46 Возвращает MCT_Unknown
```

<a id="sym-1375196"></a>

## UMaterialExpressionFirstPersonOutput::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionFirstPersonOutput.h, строка 27 · prototype

```
void UMaterialExpressionFirstPersonOutput::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336323)

Комментарий исходника

```
~ Begin UMaterialExpression Interface
```

<a id="sym-1375197"></a>

## UMaterialExpressionFirstPersonOutput::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionFirstPersonOutput.h, строка 28 · prototype

```
int32 UMaterialExpressionFirstPersonOutput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335965)

<a id="sym-1375198"></a>

## UMaterialExpressionFirstPersonOutput::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionFirstPersonOutput.h, строка 29 · prototype

```
void UMaterialExpressionFirstPersonOutput::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335966)

<a id="sym-1375199"></a>

## UMaterialExpressionFirstPersonOutput::GetNumOutputs

Source/Runtime/Engine/Public/Materials/MaterialExpressionFirstPersonOutput.h, строка 35 · prototype

```
int32 UMaterialExpressionFirstPersonOutput::GetNumOutputs() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335967)

Комментарий исходника

```
~ Begin UMaterialExpressionCustomOutput Interface
```

<a id="sym-1375200"></a>

## UMaterialExpressionFirstPersonOutput::GetFunctionName

Source/Runtime/Engine/Public/Materials/MaterialExpressionFirstPersonOutput.h, строка 36 · prototype

```
FString UMaterialExpressionFirstPersonOutput::GetFunctionName() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335968)

<a id="sym-1375201"></a>

## UMaterialExpressionFirstPersonOutput::GetDisplayName

Source/Runtime/Engine/Public/Materials/MaterialExpressionFirstPersonOutput.h, строка 37 · prototype

```
FString UMaterialExpressionFirstPersonOutput::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335969)

<a id="sym-1375202"></a>

## UMaterialExpressionFirstPersonOutput::NeedsPreviousFrameEvaluation

Source/Runtime/Engine/Public/Materials/MaterialExpressionFirstPersonOutput.h, строка 39 · function

```
bool UMaterialExpressionFirstPersonOutput::NeedsPreviousFrameEvaluation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-1375203"></a>

## UMaterialExpressionFirstPersonOutput::GetShaderFrequency

Source/Runtime/Engine/Public/Materials/MaterialExpressionFirstPersonOutput.h, строка 40 · function

```
EShaderFrequency UMaterialExpressionFirstPersonOutput::GetShaderFrequency(uint32 OutputIndex)
```

AST · строки 40–40

```
40 Возвращает SF_Vertex
```

<a id="sym-1375204"></a>

## UMaterialExpressionFloatToUInt::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionFloatToUInt.h, строка 35 · prototype

```
int32 UMaterialExpressionFloatToUInt::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334933)

<a id="sym-1375205"></a>

## UMaterialExpressionFloatToUInt::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionFloatToUInt.h, строка 36 · prototype

```
void UMaterialExpressionFloatToUInt::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336237)

<a id="sym-1375206"></a>

## UMaterialExpressionFloatToUInt::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionFloatToUInt.h, строка 37 · prototype

```
void UMaterialExpressionFloatToUInt::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334934)

<a id="sym-1375207"></a>

## UMaterialExpressionFloatToUInt::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionFloatToUInt.h, строка 38 · prototype

```
EMaterialValueType UMaterialExpressionFloatToUInt::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334935)

<a id="sym-1375208"></a>

## UMaterialExpressionFloatToUInt::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionFloatToUInt.h, строка 39 · prototype

```
EMaterialValueType UMaterialExpressionFloatToUInt::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334936)

<a id="sym-1375209"></a>

## UMaterialExpressionUIntToFloat::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionFloatToUInt.h, строка 56 · prototype

```
int32 UMaterialExpressionUIntToFloat::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334937)

<a id="sym-1375210"></a>

## UMaterialExpressionUIntToFloat::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionFloatToUInt.h, строка 57 · prototype

```
void UMaterialExpressionUIntToFloat::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336238)

<a id="sym-1375211"></a>

## UMaterialExpressionUIntToFloat::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionFloatToUInt.h, строка 58 · prototype

```
void UMaterialExpressionUIntToFloat::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334938)

<a id="sym-1375212"></a>

## UMaterialExpressionUIntToFloat::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionFloatToUInt.h, строка 59 · prototype

```
EMaterialValueType UMaterialExpressionUIntToFloat::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334939)

<a id="sym-1375213"></a>

## UMaterialExpressionUIntToFloat::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionFloatToUInt.h, строка 60 · prototype

```
EMaterialValueType UMaterialExpressionUIntToFloat::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334940)

<a id="sym-1375214"></a>

## UMaterialExpressionFloor::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionFloor.h, строка 25 · prototype

```
void UMaterialExpressionFloor::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336087)

<a id="sym-1375215"></a>

## UMaterialExpressionFloor::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionFloor.h, строка 26 · prototype

```
int32 UMaterialExpressionFloor::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334941)

<a id="sym-1375216"></a>

## UMaterialExpressionFloor::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionFloor.h, строка 27 · prototype

```
EMaterialValueType UMaterialExpressionFloor::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334942)

<a id="sym-1375217"></a>

## UMaterialExpressionFloor::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionFloor.h, строка 28 · prototype

```
void UMaterialExpressionFloor::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334943)

<a id="sym-1375218"></a>

## UMaterialExpressionFmod::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionFmod.h, строка 28 · prototype

```
void UMaterialExpressionFmod::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336117)

<a id="sym-1375219"></a>

## UMaterialExpressionFmod::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionFmod.h, строка 29 · prototype

```
int32 UMaterialExpressionFmod::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334958)

<a id="sym-1375220"></a>

## UMaterialExpressionFmod::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionFmod.h, строка 30 · prototype

```
void UMaterialExpressionFmod::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334959)

<a id="sym-1375221"></a>

## UMaterialExpressionFmod::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionFmod.h, строка 31 · function

```
FText UMaterialExpressionFmod::GetKeywords() const
```

AST · строки 31–31

```
31 Возвращает FText::FromString(TEXT("%"))
```

<a id="sym-1375222"></a>

## UMaterialExpressionFontSample::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionFontSample.h, строка 42 · prototype

```
void UMaterialExpressionFontSample::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336178)

<a id="sym-1375223"></a>

## UMaterialExpressionFontSample::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionFontSample.h, строка 43 · prototype

```
int32 UMaterialExpressionFontSample::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335267)

<a id="sym-1375224"></a>

## UMaterialExpressionFontSample::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionFontSample.h, строка 44 · prototype

```
void UMaterialExpressionFontSample::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335270)

<a id="sym-1375225"></a>

## UMaterialExpressionFontSample::MatchesSearchQuery

Source/Runtime/Engine/Public/Materials/MaterialExpressionFontSample.h, строка 45 · prototype

```
bool UMaterialExpressionFontSample::MatchesSearchQuery(const TCHAR * SearchQuery)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335271)

<a id="sym-1375226"></a>

## UMaterialExpressionFontSample::GetWidth

Source/Runtime/Engine/Public/Materials/MaterialExpressionFontSample.h, строка 46 · prototype

```
int32 UMaterialExpressionFontSample::GetWidth() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335269)

<a id="sym-1375227"></a>

## UMaterialExpressionFontSample::GetLabelPadding

Source/Runtime/Engine/Public/Materials/MaterialExpressionFontSample.h, строка 47 · function

```
int32 UMaterialExpressionFontSample::GetLabelPadding()
```

AST · строки 47–47

```
47 Возвращает 8
```

<a id="sym-1375228"></a>

## UMaterialExpressionFontSample::GetReferencedTexture

Source/Runtime/Engine/Public/Materials/MaterialExpressionFontSample.h, строка 55 · prototype

```
UObject * UMaterialExpressionFontSample::GetReferencedTexture() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335272)

Комментарий исходника

```
Callback to get any texture reference this expression emits.
This is used to link the compiled uniform expressions with their default texture values. 
Any UMaterialExpression whose compilation creates a texture uniform expression (eg Compiler->Texture, Compiler->TextureParameter) must implement this.
```

<a id="sym-1375229"></a>

## UMaterialExpressionFontSample::CanReferenceTexture

Source/Runtime/Engine/Public/Materials/MaterialExpressionFontSample.h, строка 57 · function

```
bool UMaterialExpressionFontSample::CanReferenceTexture() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–57

```
57 Возвращает true
```

<a id="sym-1375230"></a>

## UMaterialExpressionFontSample::ValidateAndGetTextureSampler

Source/Runtime/Engine/Public/Materials/MaterialExpressionFontSample.h, строка 61 · prototype

```
TTuple<bool,UTexture *,EMaterialSamplerType,FString> UMaterialExpressionFontSample::ValidateAndGetTextureSampler(EShaderPlatform ShaderPlatform,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335268)

<a id="sym-1375231"></a>

## UMaterialExpressionFontSampleParameter::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionFontSampleParameter.h, строка 39 · prototype

```
void UMaterialExpressionFontSampleParameter::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336179)

<a id="sym-1375232"></a>

## UMaterialExpressionFontSampleParameter::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionFontSampleParameter.h, строка 40 · prototype

```
int32 UMaterialExpressionFontSampleParameter::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335274)

<a id="sym-1375233"></a>

## UMaterialExpressionFontSampleParameter::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionFontSampleParameter.h, строка 41 · prototype

```
void UMaterialExpressionFontSampleParameter::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335275)

<a id="sym-1375234"></a>

## UMaterialExpressionFontSampleParameter::MatchesSearchQuery

Source/Runtime/Engine/Public/Materials/MaterialExpressionFontSampleParameter.h, строка 42 · prototype

```
bool UMaterialExpressionFontSampleParameter::MatchesSearchQuery(const TCHAR * SearchQuery)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335279)

<a id="sym-1375235"></a>

## UMaterialExpressionFontSampleParameter::CanRenameNode

Source/Runtime/Engine/Public/Materials/MaterialExpressionFontSampleParameter.h, строка 43 · function

```
bool UMaterialExpressionFontSampleParameter::CanRenameNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-1375236"></a>

## UMaterialExpressionFontSampleParameter::GetEditableName

Source/Runtime/Engine/Public/Materials/MaterialExpressionFontSampleParameter.h, строка 44 · prototype

```
FString UMaterialExpressionFontSampleParameter::GetEditableName() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335280)

<a id="sym-1375237"></a>

## UMaterialExpressionFontSampleParameter::SetEditableName

Source/Runtime/Engine/Public/Materials/MaterialExpressionFontSampleParameter.h, строка 45 · prototype

```
void UMaterialExpressionFontSampleParameter::SetEditableName(const FString & NewName)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335281)

<a id="sym-1375238"></a>

## UMaterialExpressionFontSampleParameter::HasAParameterName

Source/Runtime/Engine/Public/Materials/MaterialExpressionFontSampleParameter.h, строка 47 · function

```
bool UMaterialExpressionFontSampleParameter::HasAParameterName() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-1375239"></a>

## UMaterialExpressionFontSampleParameter::GetParameterName

Source/Runtime/Engine/Public/Materials/MaterialExpressionFontSampleParameter.h, строка 48 · function

```
FName UMaterialExpressionFontSampleParameter::GetParameterName() const
```

AST · строки 48–48

```
48 Возвращает ParameterName
```

<a id="sym-1375240"></a>

## UMaterialExpressionFontSampleParameter::SetParameterName

Source/Runtime/Engine/Public/Materials/MaterialExpressionFontSampleParameter.h, строка 49 · function

```
void UMaterialExpressionFontSampleParameter::SetParameterName(const FName & Name)
```

Выполняет присваивание ParameterName из Name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–49

```
49 Записывает в ParameterName значение Name
```

<a id="sym-1375241"></a>

## UMaterialExpressionFontSampleParameter::ValidateParameterName

Source/Runtime/Engine/Public/Materials/MaterialExpressionFontSampleParameter.h, строка 50 · prototype

```
void UMaterialExpressionFontSampleParameter::ValidateParameterName(const bool bAllowDuplicateName)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335276)

<a id="sym-1375242"></a>

## UMaterialExpressionFontSampleParameter::GetParameterValue

Source/Runtime/Engine/Public/Materials/MaterialExpressionFontSampleParameter.h, строка 51 · function

```
bool UMaterialExpressionFontSampleParameter::GetParameterValue(FMaterialParameterMetadata & OutMeta) const
```

AST · строки 51–59

```
53 Записывает в OutMeta.Value значение FMaterialParameterValue(Font, FontTexturePage)
54 Записывает в OutMeta.Description значение Desc
55 Записывает в OutMeta.ExpressionGuid значение ExpressionGUID
56 Записывает в OutMeta.Group значение Group
57 Записывает в OutMeta.SortPriority значение SortPriority
58 Возвращает true
```

<a id="sym-1375243"></a>

## UMaterialExpressionFontSampleParameter::SetParameterValue

Source/Runtime/Engine/Public/Materials/MaterialExpressionFontSampleParameter.h, строка 60 · function

```
bool UMaterialExpressionFontSampleParameter::SetParameterValue(const FName & Name,const FMaterialParameterMetadata & Meta,EMaterialExpressionSetParameterValueFlags Flags)
```

AST · строки 60–75

```
62 Если (Meta.Value.Type == EMaterialParameterType::Font)
64   Если (SetParameterValue(Name, Meta.Value.Font.Value, Meta.Value.Font.Page, Flags))
66     Если (EnumHasAnyFlags(Flags, EMaterialExpressionSetParameterValueFlags::AssignGroupAndSortPriority))
68       Записывает в Group значение Meta.Group
69       Записывает в SortPriority значение Meta.SortPriority
71     Возвращает true
74 Возвращает false
```

<a id="sym-1375244"></a>

## UMaterialExpressionFontSampleParameter::SetParameterValue

Source/Runtime/Engine/Public/Materials/MaterialExpressionFontSampleParameter.h, строка 80 · prototype

```
bool UMaterialExpressionFontSampleParameter::SetParameterValue(FName InParameterName,UFont * InFontValue,int32 InFontPage,EMaterialExpressionSetParameterValueFlags Flags=EMaterialExpressionSetParameterValueFlags::None)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335277)

<a id="sym-1375245"></a>

## UMaterialExpressionFontSampleParameter::SetDefaultFont

Source/Runtime/Engine/Public/Materials/MaterialExpressionFontSampleParameter.h, строка 86 · prototype

```
void UMaterialExpressionFontSampleParameter::SetDefaultFont()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335278)

Комментарий исходника

```
Sets the default Font if none is set
```

<a id="sym-1375246"></a>

## UMaterialExpressionFontSampleParameter::GetParameterExpressionId

Source/Runtime/Engine/Public/Materials/MaterialExpressionFontSampleParameter.h, строка 88 · function

```
FGuid & UMaterialExpressionFontSampleParameter::GetParameterExpressionId()
```

Границы Ctags · строки 88–91

```
90 Возвращает ExpressionGUID
```

<a id="sym-1375247"></a>

## UMaterialExpressionFontSignedDistance::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionFontSignedDistance.h, строка 16 · prototype

```
void UMaterialExpressionFontSignedDistance::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335119)

<a id="sym-1375248"></a>

## UMaterialExpressionFrac::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionFrac.h, строка 25 · prototype

```
void UMaterialExpressionFrac::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336088)

<a id="sym-1375249"></a>

## UMaterialExpressionFrac::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionFrac.h, строка 26 · prototype

```
int32 UMaterialExpressionFrac::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334965)

<a id="sym-1375250"></a>

## UMaterialExpressionFrac::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionFrac.h, строка 27 · prototype

```
void UMaterialExpressionFrac::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334966)

<a id="sym-1375251"></a>

## UMaterialExpressionFresnel::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionFresnel.h, строка 49 · prototype

```
void UMaterialExpressionFresnel::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336283)

<a id="sym-1375252"></a>

## UMaterialExpressionFresnel::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionFresnel.h, строка 50 · prototype

```
int32 UMaterialExpressionFresnel::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335265)

<a id="sym-1375253"></a>

## UMaterialExpressionFresnel::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionFresnel.h, строка 51 · function

```
void UMaterialExpressionFresnel::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 51–54

```
53 Вызывает OutCaptions.Add(FString("Fresnel"))
```

<a id="sym-1375254"></a>

## UMaterialExpressionFunctionInput::AddNewEffectivePreviewDuringCompile

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionInput.h, строка 95 · prototype

```
FExpressionInput * UMaterialExpressionFunctionInput::AddNewEffectivePreviewDuringCompile(FExpressionInput & InEffectivePreview)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335505)

Комментарий исходника

```
These create and delete new FExpression objects on the heap, but are public to allow creation and removal from external systems. 
Use the corresponding pop and push to manage internal behaviour of EffectivePreviews within this class.
```

<a id="sym-1375255"></a>

## UMaterialExpressionFunctionInput::RemoveLastEffectivePreviewDuringCompile

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionInput.h, строка 96 · prototype

```
void UMaterialExpressionFunctionInput::RemoveLastEffectivePreviewDuringCompile()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335508)

<a id="sym-1375256"></a>

## UMaterialExpressionFunctionInput::PostLoad

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionInput.h, строка 100 · prototype

```
void UMaterialExpressionFunctionInput::PostLoad()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335503)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1375257"></a>

## UMaterialExpressionFunctionInput::PostDuplicate

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionInput.h, строка 101 · prototype

```
void UMaterialExpressionFunctionInput::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335504)

<a id="sym-1375258"></a>

## UMaterialExpressionFunctionInput::PostEditImport

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionInput.h, строка 103 · prototype

```
void UMaterialExpressionFunctionInput::PostEditImport()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335509)

<a id="sym-1375259"></a>

## UMaterialExpressionFunctionInput::PreEditChange

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionInput.h, строка 104 · prototype

```
void UMaterialExpressionFunctionInput::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335510)

<a id="sym-1375260"></a>

## UMaterialExpressionFunctionInput::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionInput.h, строка 105 · prototype

```
void UMaterialExpressionFunctionInput::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335511)

<a id="sym-1375261"></a>

## UMaterialExpressionFunctionInput::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionInput.h, строка 111 · prototype

```
void UMaterialExpressionFunctionInput::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336050)

<a id="sym-1375262"></a>

## UMaterialExpressionFunctionInput::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionInput.h, строка 112 · prototype

```
void UMaterialExpressionFunctionInput::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335513)

<a id="sym-1375263"></a>

## UMaterialExpressionFunctionInput::CompilePreview

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionInput.h, строка 113 · prototype

```
int32 UMaterialExpressionFunctionInput::CompilePreview(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335516)

<a id="sym-1375264"></a>

## UMaterialExpressionFunctionInput::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionInput.h, строка 114 · prototype

```
int32 UMaterialExpressionFunctionInput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335515)

<a id="sym-1375265"></a>

## UMaterialExpressionFunctionInput::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionInput.h, строка 115 · prototype

```
void UMaterialExpressionFunctionInput::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335512)

<a id="sym-1375266"></a>

## UMaterialExpressionFunctionInput::IsResultSubstrateMaterial

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionInput.h, строка 118 · prototype

```
bool UMaterialExpressionFunctionInput::IsResultSubstrateMaterial(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335523)

<a id="sym-1375267"></a>

## UMaterialExpressionFunctionInput::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionInput.h, строка 119 · prototype

```
void UMaterialExpressionFunctionInput::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335524)

<a id="sym-1375268"></a>

## UMaterialExpressionFunctionInput::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionInput.h, строка 120 · prototype

```
FSubstrateOperator * UMaterialExpressionFunctionInput::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335525)

<a id="sym-1375269"></a>

## UMaterialExpressionFunctionInput::IsResultMaterialAttributes

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionInput.h, строка 121 · prototype

```
bool UMaterialExpressionFunctionInput::IsResultMaterialAttributes(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335522)

<a id="sym-1375270"></a>

## UMaterialExpressionFunctionInput::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionInput.h, строка 122 · prototype

```
EMaterialValueType UMaterialExpressionFunctionInput::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335526)

<a id="sym-1375271"></a>

## UMaterialExpressionFunctionInput::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionInput.h, строка 123 · prototype

```
EMaterialValueType UMaterialExpressionFunctionInput::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335527)

<a id="sym-1375272"></a>

## UMaterialExpressionFunctionInput::IsAllowedIn

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionInput.h, строка 125 · prototype

```
bool UMaterialExpressionFunctionInput::IsAllowedIn(const UObject * MaterialOrFunction) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335528)

<a id="sym-1375273"></a>

## UMaterialExpressionFunctionInput::ConditionallyGenerateId

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionInput.h, строка 129 · prototype

```
void UMaterialExpressionFunctionInput::ConditionallyGenerateId(bool bForce)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335517)

Комментарий исходника

```
Generate the Id for this input.
```

<a id="sym-1375274"></a>

## UMaterialExpressionFunctionInput::GetInputTypeDisplayName

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionInput.h, строка 131 · prototype

```
FString UMaterialExpressionFunctionInput::GetInputTypeDisplayName(EFunctionInputType InputType)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335518)

<a id="sym-1375275"></a>

## UMaterialExpressionFunctionInput::GetMaterialTypeFromInputType

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionInput.h, строка 132 · prototype

```
EMaterialValueType UMaterialExpressionFunctionInput::GetMaterialTypeFromInputType(EFunctionInputType InputType)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335519)

<a id="sym-1375276"></a>

## UMaterialExpressionFunctionInput::GetInputTypeFromMaterialType

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionInput.h, строка 133 · prototype

```
EFunctionInputType UMaterialExpressionFunctionInput::GetInputTypeFromMaterialType(EMaterialValueType MaterialType)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335520)

<a id="sym-1375277"></a>

## UMaterialExpressionFunctionInput::ValidateName

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionInput.h, строка 136 · prototype

```
void UMaterialExpressionFunctionInput::ValidateName()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335521)

Комментарий исходника

```
Validate InputName.  Must be called after InputName is changed to prevent duplicate inputs.
```

<a id="sym-1375278"></a>

## UMaterialExpressionFunctionInput::CompilePreviewValue

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionInput.h, строка 142 · prototype

```
int32 UMaterialExpressionFunctionInput::CompilePreviewValue(FMaterialCompiler * Compiler)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335514)

Комментарий исходника

```
Helper function which compiles this expression for previewing.
```

<a id="sym-1375279"></a>

## UMaterialExpressionFunctionInput::PushEffectivePreviewDuringCompile

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionInput.h, строка 151 · prototype

```
void UMaterialExpressionFunctionInput::PushEffectivePreviewDuringCompile(FExpressionInput * InEffectivePreview)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335506)

Комментарий исходника

```
Push and pop management of the effective previews should be restricted to internal functions only to avoid memory leaks.
```

<a id="sym-1375280"></a>

## UMaterialExpressionFunctionInput::PopEffectivePreviewDuringCompile

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionInput.h, строка 152 · prototype

```
FExpressionInput * UMaterialExpressionFunctionInput::PopEffectivePreviewDuringCompile()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335507)

<a id="sym-1375281"></a>

## UMaterialExpressionFunctionOutput::PostLoad

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionOutput.h, строка 46 · prototype

```
void UMaterialExpressionFunctionOutput::PostLoad()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335530)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1375282"></a>

## UMaterialExpressionFunctionOutput::PostDuplicate

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionOutput.h, строка 47 · prototype

```
void UMaterialExpressionFunctionOutput::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335531)

<a id="sym-1375283"></a>

## UMaterialExpressionFunctionOutput::PostEditImport

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionOutput.h, строка 49 · prototype

```
void UMaterialExpressionFunctionOutput::PostEditImport()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335532)

<a id="sym-1375284"></a>

## UMaterialExpressionFunctionOutput::PreEditChange

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionOutput.h, строка 50 · prototype

```
void UMaterialExpressionFunctionOutput::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335533)

<a id="sym-1375285"></a>

## UMaterialExpressionFunctionOutput::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionOutput.h, строка 51 · prototype

```
void UMaterialExpressionFunctionOutput::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335534)

<a id="sym-1375286"></a>

## UMaterialExpressionFunctionOutput::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionOutput.h, строка 57 · prototype

```
void UMaterialExpressionFunctionOutput::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336052)

<a id="sym-1375287"></a>

## UMaterialExpressionFunctionOutput::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionOutput.h, строка 58 · prototype

```
int32 UMaterialExpressionFunctionOutput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335539)

<a id="sym-1375288"></a>

## UMaterialExpressionFunctionOutput::CompilePreview

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionOutput.h, строка 59 · prototype

```
int32 UMaterialExpressionFunctionOutput::CompilePreview(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335540)

<a id="sym-1375289"></a>

## UMaterialExpressionFunctionOutput::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionOutput.h, строка 60 · prototype

```
void UMaterialExpressionFunctionOutput::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335535)

<a id="sym-1375290"></a>

## UMaterialExpressionFunctionOutput::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionOutput.h, строка 61 · function

```
FName UMaterialExpressionFunctionOutput::GetInputName(int32 InputIndex) const
```

AST · строки 61–64

```
63 Возвращает NAME_None
```

<a id="sym-1375291"></a>

## UMaterialExpressionFunctionOutput::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionOutput.h, строка 65 · prototype

```
void UMaterialExpressionFunctionOutput::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335536)

<a id="sym-1375292"></a>

## UMaterialExpressionFunctionOutput::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionOutput.h, строка 66 · prototype

```
EMaterialValueType UMaterialExpressionFunctionOutput::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335537)

<a id="sym-1375293"></a>

## UMaterialExpressionFunctionOutput::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionOutput.h, строка 67 · prototype

```
EMaterialValueType UMaterialExpressionFunctionOutput::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335538)

<a id="sym-1375294"></a>

## UMaterialExpressionFunctionOutput::IsResultMaterialAttributes

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionOutput.h, строка 68 · prototype

```
bool UMaterialExpressionFunctionOutput::IsResultMaterialAttributes(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335543)

<a id="sym-1375295"></a>

## UMaterialExpressionFunctionOutput::IsResultSubstrateMaterial

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionOutput.h, строка 69 · prototype

```
bool UMaterialExpressionFunctionOutput::IsResultSubstrateMaterial(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335544)

<a id="sym-1375296"></a>

## UMaterialExpressionFunctionOutput::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionOutput.h, строка 70 · prototype

```
void UMaterialExpressionFunctionOutput::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335545)

<a id="sym-1375297"></a>

## UMaterialExpressionFunctionOutput::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionOutput.h, строка 71 · prototype

```
FSubstrateOperator * UMaterialExpressionFunctionOutput::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335546)

<a id="sym-1375298"></a>

## UMaterialExpressionFunctionOutput::IsAllowedIn

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionOutput.h, строка 73 · prototype

```
bool UMaterialExpressionFunctionOutput::IsAllowedIn(const UObject * MaterialOrFunction) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335547)

<a id="sym-1375299"></a>

## UMaterialExpressionFunctionOutput::ConditionallyGenerateId

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionOutput.h, строка 78 · prototype

```
void UMaterialExpressionFunctionOutput::ConditionallyGenerateId(bool bForce)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335541)

Комментарий исходника

```
Generate the Id for this input.
```

<a id="sym-1375300"></a>

## UMaterialExpressionFunctionOutput::ValidateName

Source/Runtime/Engine/Public/Materials/MaterialExpressionFunctionOutput.h, строка 82 · prototype

```
void UMaterialExpressionFunctionOutput::ValidateName()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335542)

Комментарий исходника

```
Validate OutputName.  Must be called after OutputName is changed to prevent duplicate outputs.
```

<a id="sym-1375301"></a>

## UMaterialExpressionGIReplace::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionGIReplace.h, строка 33 · prototype

```
void UMaterialExpressionGIReplace::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336339)

<a id="sym-1375302"></a>

## UMaterialExpressionGIReplace::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionGIReplace.h, строка 34 · prototype

```
int32 UMaterialExpressionGIReplace::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335580)

<a id="sym-1375303"></a>

## UMaterialExpressionGIReplace::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionGIReplace.h, строка 35 · prototype

```
void UMaterialExpressionGIReplace::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335581)

<a id="sym-1375304"></a>

## UMaterialExpressionGenericConstant::GetConstantValue

Source/Runtime/Engine/Public/Materials/MaterialExpressionGenericConstant.h, строка 15 · prototype

```
UE::Shader::FValue UMaterialExpressionGenericConstant::GetConstantValue() const
```

Явное объявление · строки 15–15

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1375305"></a>

## UMaterialExpressionGenericConstant::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionGenericConstant.h, строка 19 · prototype

```
void UMaterialExpressionGenericConstant::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336057)

<a id="sym-1375306"></a>

## UMaterialExpressionGenericConstant::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionGenericConstant.h, строка 20 · prototype

```
int32 UMaterialExpressionGenericConstant::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334772)

<a id="sym-1375307"></a>

## UMaterialExpressionGenericConstant::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionGenericConstant.h, строка 21 · prototype

```
void UMaterialExpressionGenericConstant::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334773)

<a id="sym-1375308"></a>

## UMaterialExpressionGenericConstant::GetDescription

Source/Runtime/Engine/Public/Materials/MaterialExpressionGenericConstant.h, строка 22 · prototype

```
FString UMaterialExpressionGenericConstant::GetDescription() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334774)

<a id="sym-1375309"></a>

## UMaterialExpressionConstantDouble::GetConstantValue

Source/Runtime/Engine/Public/Materials/MaterialExpressionGenericConstant.h, строка 36 · function

```
UE::Shader::FValue UMaterialExpressionConstantDouble::GetConstantValue() const
```

AST · строки 36–36

```
36 Возвращает Value
```

<a id="sym-1375310"></a>

## UMaterialExpressionGetMaterialAttributes::PreEditChange

Source/Runtime/Engine/Public/Materials/MaterialExpressionGetMaterialAttributes.h, строка 31 · prototype

```
void UMaterialExpressionGetMaterialAttributes::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334889)

<a id="sym-1375311"></a>

## UMaterialExpressionGetMaterialAttributes::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionGetMaterialAttributes.h, строка 32 · prototype

```
void UMaterialExpressionGetMaterialAttributes::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334890)

<a id="sym-1375312"></a>

## UMaterialExpressionGetMaterialAttributes::PostLoad

Source/Runtime/Engine/Public/Materials/MaterialExpressionGetMaterialAttributes.h, строка 33 · prototype

```
void UMaterialExpressionGetMaterialAttributes::PostLoad()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334891)

<a id="sym-1375313"></a>

## UMaterialExpressionGetMaterialAttributes::CreateOrGetOutputAttribute

Source/Runtime/Engine/Public/Materials/MaterialExpressionGetMaterialAttributes.h, строка 39 · prototype

```
int32 UMaterialExpressionGetMaterialAttributes::CreateOrGetOutputAttribute(EMaterialProperty Attribute)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334881)

<a id="sym-1375314"></a>

## UMaterialExpressionGetMaterialAttributes::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionGetMaterialAttributes.h, строка 40 · prototype

```
void UMaterialExpressionGetMaterialAttributes::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336255)

<a id="sym-1375315"></a>

## UMaterialExpressionGetMaterialAttributes::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionGetMaterialAttributes.h, строка 41 · prototype

```
int32 UMaterialExpressionGetMaterialAttributes::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334882)

<a id="sym-1375316"></a>

## UMaterialExpressionGetMaterialAttributes::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionGetMaterialAttributes.h, строка 42 · prototype

```
void UMaterialExpressionGetMaterialAttributes::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334883)

<a id="sym-1375317"></a>

## UMaterialExpressionGetMaterialAttributes::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionGetMaterialAttributes.h, строка 43 · prototype

```
FName UMaterialExpressionGetMaterialAttributes::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334884)

<a id="sym-1375318"></a>

## UMaterialExpressionGetMaterialAttributes::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionGetMaterialAttributes.h, строка 44 · prototype

```
EMaterialValueType UMaterialExpressionGetMaterialAttributes::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334885)

<a id="sym-1375319"></a>

## UMaterialExpressionGetMaterialAttributes::IsInputConnectionRequired

Source/Runtime/Engine/Public/Materials/MaterialExpressionGetMaterialAttributes.h, строка 45 · function

```
bool UMaterialExpressionGetMaterialAttributes::IsInputConnectionRequired(int32 InputIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-1375320"></a>

## UMaterialExpressionGetMaterialAttributes::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionGetMaterialAttributes.h, строка 46 · function

```
EMaterialValueType UMaterialExpressionGetMaterialAttributes::GetInputValueType(int32 InputIndex)
```

AST · строки 46–46

```
46 Возвращает MCT_MaterialAttributes
```

<a id="sym-1375321"></a>

## UMaterialExpressionGetMaterialAttributes::IsResultMaterialAttributes

Source/Runtime/Engine/Public/Materials/MaterialExpressionGetMaterialAttributes.h, строка 47 · function

```
bool UMaterialExpressionGetMaterialAttributes::IsResultMaterialAttributes(int32 OutputIndex)
```

Результат определяет оператор == для левого операнда OutputIndex и правого операнда 0.

AST · строки 47–47

```
47 Возвращает OutputIndex == 0
```

<a id="sym-1375322"></a>

## UMaterialExpressionGetMaterialAttributes::IsResultSubstrateMaterial

Source/Runtime/Engine/Public/Materials/MaterialExpressionGetMaterialAttributes.h, строка 48 · prototype

```
bool UMaterialExpressionGetMaterialAttributes::IsResultSubstrateMaterial(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334886)

<a id="sym-1375323"></a>

## UMaterialExpressionGetMaterialAttributes::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Public/Materials/MaterialExpressionGetMaterialAttributes.h, строка 49 · prototype

```
void UMaterialExpressionGetMaterialAttributes::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334887)

<a id="sym-1375324"></a>

## UMaterialExpressionGetMaterialAttributes::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Public/Materials/MaterialExpressionGetMaterialAttributes.h, строка 50 · prototype

```
FSubstrateOperator * UMaterialExpressionGetMaterialAttributes::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334888)

<a id="sym-1375325"></a>

## UMaterialExpressionHairAttributes::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionHairAttributes.h, строка 23 · prototype

```
void UMaterialExpressionHairAttributes::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336316)

<a id="sym-1375326"></a>

## UMaterialExpressionHairAttributes::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionHairAttributes.h, строка 24 · prototype

```
int32 UMaterialExpressionHairAttributes::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335849)

<a id="sym-1375327"></a>

## UMaterialExpressionHairAttributes::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionHairAttributes.h, строка 25 · prototype

```
void UMaterialExpressionHairAttributes::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335850)

<a id="sym-1375328"></a>

## UMaterialExpressionHairAttributes::GetConnectorToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionHairAttributes.h, строка 26 · prototype

```
void UMaterialExpressionHairAttributes::GetConnectorToolTip(int32 InputIndex,int32 OutputIndex,TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335851)

<a id="sym-1375329"></a>

## UMaterialExpressionHairColor::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionHairColor.h, строка 31 · prototype

```
void UMaterialExpressionHairColor::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336317)

<a id="sym-1375330"></a>

## UMaterialExpressionHairColor::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionHairColor.h, строка 32 · prototype

```
int32 UMaterialExpressionHairColor::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335853)

<a id="sym-1375331"></a>

## UMaterialExpressionHairColor::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionHairColor.h, строка 33 · prototype

```
void UMaterialExpressionHairColor::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335854)

<a id="sym-1375332"></a>

## UMaterialExpressionHsvToRgb::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionHsvToRgb.h, строка 19 · prototype

```
void UMaterialExpressionHsvToRgb::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336340)

<a id="sym-1375333"></a>

## UMaterialExpressionHsvToRgb::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionHsvToRgb.h, строка 20 · prototype

```
int32 UMaterialExpressionHsvToRgb::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335190)

<a id="sym-1375334"></a>

## UMaterialExpressionHsvToRgb::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionHsvToRgb.h, строка 21 · prototype

```
void UMaterialExpressionHsvToRgb::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335191)

<a id="sym-1375335"></a>

## UMaterialExpressionHsvToRgb::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionHsvToRgb.h, строка 22 · prototype

```
void UMaterialExpressionHsvToRgb::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335192)

<a id="sym-1375336"></a>

## UMaterialExpressionHsvToRgb::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionHsvToRgb.h, строка 23 · function

```
FText UMaterialExpressionHsvToRgb::GetKeywords() const
```

AST · строки 23–23

```
23 Возвращает FText::FromString(TEXT("hsvtorgb"))
```

<a id="sym-1375337"></a>

## UMaterialExpressionIf::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionIf.h, строка 47 · prototype

```
void UMaterialExpressionIf::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336135)

<a id="sym-1375338"></a>

## UMaterialExpressionIf::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionIf.h, строка 48 · prototype

```
int32 UMaterialExpressionIf::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335212)

<a id="sym-1375339"></a>

## UMaterialExpressionIf::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionIf.h, строка 49 · prototype

```
void UMaterialExpressionIf::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335213)

<a id="sym-1375340"></a>

## UMaterialExpressionIf::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionIf.h, строка 50 · prototype

```
EMaterialValueType UMaterialExpressionIf::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335214)

<a id="sym-1375341"></a>

## UMaterialExpressionIf::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionIf.h, строка 51 · function

```
EMaterialValueType UMaterialExpressionIf::GetOutputValueType(int32 InputIndex)
```

AST · строки 51–51

```
51 Возвращает MCT_Unknown
```

<a id="sym-1375342"></a>

## UMaterialExpressionIf::IsResultMaterialAttributes

Source/Runtime/Engine/Public/Materials/MaterialExpressionIf.h, строка 52 · prototype

```
bool UMaterialExpressionIf::IsResultMaterialAttributes(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335215)

<a id="sym-1375343"></a>

## UMaterialExpressionIfThenElse::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionIfThenElse.h, строка 31 · prototype

```
void UMaterialExpressionIfThenElse::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336133)

<a id="sym-1375344"></a>

## UMaterialExpressionIfThenElse::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionIfThenElse.h, строка 32 · prototype

```
int32 UMaterialExpressionIfThenElse::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335913)

<a id="sym-1375345"></a>

## UMaterialExpressionIfThenElse::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionIfThenElse.h, строка 33 · prototype

```
void UMaterialExpressionIfThenElse::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335914)

<a id="sym-1375346"></a>

## UMaterialExpressionIfThenElse::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionIfThenElse.h, строка 34 · prototype

```
EMaterialValueType UMaterialExpressionIfThenElse::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335915)

<a id="sym-1375347"></a>

## UMaterialExpressionIfThenElse::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionIfThenElse.h, строка 35 · prototype

```
EMaterialValueType UMaterialExpressionIfThenElse::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335916)

<a id="sym-1375348"></a>

## UMaterialExpressionInverseLinearInterpolate::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionInverseLinearInterpolate.h, строка 46 · prototype

```
void UMaterialExpressionInverseLinearInterpolate::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336215)

<a id="sym-1375349"></a>

## UMaterialExpressionInverseLinearInterpolate::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionInverseLinearInterpolate.h, строка 47 · prototype

```
int32 UMaterialExpressionInverseLinearInterpolate::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334760)

<a id="sym-1375350"></a>

## UMaterialExpressionInverseLinearInterpolate::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionInverseLinearInterpolate.h, строка 48 · prototype

```
void UMaterialExpressionInverseLinearInterpolate::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334761)

<a id="sym-1375351"></a>

## UMaterialExpressionInverseLinearInterpolate::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionInverseLinearInterpolate.h, строка 49 · function

```
FText UMaterialExpressionInverseLinearInterpolate::GetKeywords() const
```

AST · строки 49–49

```
49 Возвращает FText::FromString(TEXT("InvLerp"))
```

<a id="sym-1375352"></a>

## UMaterialExpressionInverseLinearInterpolate::GetCreationName

Source/Runtime/Engine/Public/Materials/MaterialExpressionInverseLinearInterpolate.h, строка 50 · function

```
FText UMaterialExpressionInverseLinearInterpolate::GetCreationName() const
```

AST · строки 50–50

```
50 Возвращает FText::FromString(TEXT("InverseLinearInterpolate"))
```

<a id="sym-1375353"></a>

## UMaterialExpressionIsFirstPerson::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionIsFirstPerson.h, строка 20 · prototype

```
void UMaterialExpressionIsFirstPerson::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335970)

<a id="sym-1375354"></a>

## UMaterialExpressionIsOrthographic::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionIsOrthographic.h, строка 20 · prototype

```
void UMaterialExpressionIsOrthographic::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335155)

<a id="sym-1375355"></a>

## FMaterialLayerInput::FMaterialLayerInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionLayerStack.h, строка 26 · prototype

```
FMaterialLayerInput::FMaterialLayerInput(FName NewInputName=NAME_None,EFunctionInputType NewInputType=FunctionInput_MAX)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334197)

<a id="sym-1375356"></a>

## FMaterialLayerInput::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionLayerStack.h, строка 27 · prototype

```
FString FMaterialLayerInput::GetInputName() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334198)

<a id="sym-1375357"></a>

## UMaterialExpressionLayerStack::PostLoad

Source/Runtime/Engine/Public/Materials/MaterialExpressionLayerStack.h, строка 45 · prototype

```
void UMaterialExpressionLayerStack::PostLoad()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334200)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1375358"></a>

## UMaterialExpressionLayerStack::PreSave

Source/Runtime/Engine/Public/Materials/MaterialExpressionLayerStack.h, строка 46 · prototype

```
void UMaterialExpressionLayerStack::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334201)

<a id="sym-1375359"></a>

## UMaterialExpressionLayerStack::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionLayerStack.h, строка 51 · prototype

```
void UMaterialExpressionLayerStack::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334217)

Комментарий исходника

```
~ Begin UMaterialExpression Interface
```

<a id="sym-1375360"></a>

## UMaterialExpressionLayerStack::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionLayerStack.h, строка 52 · prototype

```
void UMaterialExpressionLayerStack::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334218)

<a id="sym-1375361"></a>

## UMaterialExpressionLayerStack::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionLayerStack.h, строка 53 · prototype

```
void UMaterialExpressionLayerStack::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334219)

<a id="sym-1375362"></a>

## UMaterialExpressionLayerStack::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionLayerStack.h, строка 54 · prototype

```
FName UMaterialExpressionLayerStack::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334220)

<a id="sym-1375363"></a>

## UMaterialExpressionLayerStack::GetInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionLayerStack.h, строка 55 · prototype

```
FExpressionInput * UMaterialExpressionLayerStack::GetInput(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334221)

<a id="sym-1375364"></a>

## UMaterialExpressionLayerStack::GetInputsView

Source/Runtime/Engine/Public/Materials/MaterialExpressionLayerStack.h, строка 56 · prototype

```
TArrayView<FExpressionInput * > UMaterialExpressionLayerStack::GetInputsView()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334222)

<a id="sym-1375365"></a>

## UMaterialExpressionLayerStack::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionLayerStack.h, строка 57 · prototype

```
EMaterialValueType UMaterialExpressionLayerStack::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334223)

<a id="sym-1375366"></a>

## UMaterialExpressionLayerStack::ValidateLayerConfiguration

Source/Runtime/Engine/Public/Materials/MaterialExpressionLayerStack.h, строка 61 · prototype

```
bool UMaterialExpressionLayerStack::ValidateLayerConfiguration(FMaterialCompiler * Compiler,bool bReportErrors)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334212)

Комментарий исходника

```
~ Begin UMaterialExpressionMaterialAttributeLayers Interface
```

<a id="sym-1375367"></a>

## UMaterialExpressionLayerStack::RebuildLayerGraph

Source/Runtime/Engine/Public/Materials/MaterialExpressionLayerStack.h, строка 62 · prototype

```
void UMaterialExpressionLayerStack::RebuildLayerGraph(bool bReportErrors)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334215)

<a id="sym-1375368"></a>

## UMaterialExpressionLayerStack::ExtractParentFunctionFromInstance

Source/Runtime/Engine/Public/Materials/MaterialExpressionLayerStack.h, строка 73 · prototype

```
UMaterialFunctionInterface * UMaterialExpressionLayerStack::ExtractParentFunctionFromInstance(class FMaterialCompiler * Compiler,UMaterialFunctionInterface * CurrentFunction)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334208)

<a id="sym-1375369"></a>

## UMaterialExpressionLayerStack::PollFunctionExpressionsForLayerUsage

Source/Runtime/Engine/Public/Materials/MaterialExpressionLayerStack.h, строка 74 · prototype

```
bool UMaterialExpressionLayerStack::PollFunctionExpressionsForLayerUsage(class FMaterialCompiler * Compiler,UMaterialFunctionInterface * CurrentFunction,FValidLayerUsageTracker & Tracker,bool bCheckStatics)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334209)

<a id="sym-1375370"></a>

## UMaterialExpressionLayerStack::ValidateFunctionForLayerUsage

Source/Runtime/Engine/Public/Materials/MaterialExpressionLayerStack.h, строка 75 · prototype

```
bool UMaterialExpressionLayerStack::ValidateFunctionForLayerUsage(class FMaterialCompiler * Compiler,UMaterialFunctionInterface * CurrentFunction,bool bCheckStatics=false)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334210)

<a id="sym-1375371"></a>

## UMaterialExpressionLayerStack::ValidateFunctionForBlendUsage

Source/Runtime/Engine/Public/Materials/MaterialExpressionLayerStack.h, строка 76 · prototype

```
bool UMaterialExpressionLayerStack::ValidateFunctionForBlendUsage(class FMaterialCompiler * Compiler,UMaterialFunctionInterface * CurrentFunction,bool bCheckStatics=false)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334211)

<a id="sym-1375372"></a>

## UMaterialExpressionLayerStack::GetSharedAvailableFunctionsCache

Source/Runtime/Engine/Public/Materials/MaterialExpressionLayerStack.h, строка 78 · prototype

```
TSharedPtr<FMaterialLayerStackFunctionsCache> UMaterialExpressionLayerStack::GetSharedAvailableFunctionsCache()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334203)

<a id="sym-1375373"></a>

## UMaterialExpressionLayerStack::ResolveLayerInputs

Source/Runtime/Engine/Public/Materials/MaterialExpressionLayerStack.h, строка 79 · prototype

```
void UMaterialExpressionLayerStack::ResolveLayerInputs()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334204)

<a id="sym-1375374"></a>

## UMaterialExpressionLayerStack::CacheLayerInputs

Source/Runtime/Engine/Public/Materials/MaterialExpressionLayerStack.h, строка 80 · prototype

```
void UMaterialExpressionLayerStack::CacheLayerInputs()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334214)

<a id="sym-1375375"></a>

## UMaterialExpressionLayerStack::GetAvailableLayerPaths

Source/Runtime/Engine/Public/Materials/MaterialExpressionLayerStack.h, строка 82 · function

```
TArray<FSoftObjectPath> UMaterialExpressionLayerStack::GetAvailableLayerPaths()
```

Возвращает результат GetPathsFromAvailableFunctions с аргументами AvailableLayers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает GetPathsFromAvailableFunctions(AvailableLayers)
```

<a id="sym-1375376"></a>

## UMaterialExpressionLayerStack::GetAvailableBlendPaths

Source/Runtime/Engine/Public/Materials/MaterialExpressionLayerStack.h, строка 83 · function

```
TArray<FSoftObjectPath> UMaterialExpressionLayerStack::GetAvailableBlendPaths()
```

Возвращает результат GetPathsFromAvailableFunctions с аргументами AvailableBlends. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает GetPathsFromAvailableFunctions(AvailableBlends)
```

<a id="sym-1375377"></a>

## UMaterialExpressionLayerStack::GetPathsFromAvailableFunctions

Source/Runtime/Engine/Public/Materials/MaterialExpressionLayerStack.h, строка 89 · prototype

```
TArray<FSoftObjectPath> UMaterialExpressionLayerStack::GetPathsFromAvailableFunctions(TSet<TObjectPtr<UMaterialFunctionInterface>> & InFunctions)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334202)

<a id="sym-1375378"></a>

## UMaterialExpressionLength::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionLength.h, строка 19 · prototype

```
void UMaterialExpressionLength::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336089)

<a id="sym-1375379"></a>

## UMaterialExpressionLength::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionLength.h, строка 20 · prototype

```
int32 UMaterialExpressionLength::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335187)

<a id="sym-1375380"></a>

## UMaterialExpressionLength::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionLength.h, строка 21 · prototype

```
void UMaterialExpressionLength::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335188)

<a id="sym-1375381"></a>

## UMaterialExpressionLength::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionLength.h, строка 22 · prototype

```
void UMaterialExpressionLength::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335189)

<a id="sym-1375382"></a>

## UMaterialExpressionLength::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionLength.h, строка 23 · function

```
FText UMaterialExpressionLength::GetKeywords() const
```

AST · строки 23–23

```
23 Возвращает FText::FromString(TEXT("length"))
```

<a id="sym-1375383"></a>

## UMaterialExpressionLightVector::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionLightVector.h, строка 20 · prototype

```
int32 UMaterialExpressionLightVector::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335145)

<a id="sym-1375384"></a>

## UMaterialExpressionLightVector::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionLightVector.h, строка 21 · prototype

```
void UMaterialExpressionLightVector::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335146)

<a id="sym-1375385"></a>

## UMaterialExpressionLightmapUVs::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionLightmapUVs.h, строка 24 · prototype

```
int32 UMaterialExpressionLightmapUVs::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335564)

<a id="sym-1375386"></a>

## UMaterialExpressionLightmapUVs::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionLightmapUVs.h, строка 25 · prototype

```
void UMaterialExpressionLightmapUVs::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335565)

<a id="sym-1375387"></a>

## UMaterialExpressionLightmassReplace::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionLightmassReplace.h, строка 28 · prototype

```
void UMaterialExpressionLightmassReplace::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336079)

<a id="sym-1375388"></a>

## UMaterialExpressionLightmassReplace::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionLightmassReplace.h, строка 29 · prototype

```
int32 UMaterialExpressionLightmassReplace::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335569)

<a id="sym-1375389"></a>

## UMaterialExpressionLightmassReplace::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionLightmassReplace.h, строка 30 · prototype

```
void UMaterialExpressionLightmassReplace::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335570)

<a id="sym-1375390"></a>

## UMaterialExpressionLinearInterpolate::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionLinearInterpolate.h, строка 42 · prototype

```
void UMaterialExpressionLinearInterpolate::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336216)

<a id="sym-1375391"></a>

## UMaterialExpressionLinearInterpolate::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionLinearInterpolate.h, строка 43 · prototype

```
int32 UMaterialExpressionLinearInterpolate::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334762)

<a id="sym-1375392"></a>

## UMaterialExpressionLinearInterpolate::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionLinearInterpolate.h, строка 44 · prototype

```
void UMaterialExpressionLinearInterpolate::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334763)

<a id="sym-1375393"></a>

## UMaterialExpressionLinearInterpolate::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionLinearInterpolate.h, строка 45 · function

```
FText UMaterialExpressionLinearInterpolate::GetKeywords() const
```

AST · строки 45–45

```
45 Возвращает FText::FromString(TEXT("lerp"))
```

<a id="sym-1375394"></a>

## UMaterialExpressionLocalPosition::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionLocalPosition.h, строка 49 · prototype

```
void UMaterialExpressionLocalPosition::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336250)

<a id="sym-1375395"></a>

## UMaterialExpressionLocalPosition::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionLocalPosition.h, строка 50 · prototype

```
int32 UMaterialExpressionLocalPosition::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335283)

<a id="sym-1375396"></a>

## UMaterialExpressionLocalPosition::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionLocalPosition.h, строка 51 · prototype

```
void UMaterialExpressionLocalPosition::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335284)

<a id="sym-1375397"></a>

## UMaterialExpressionLocalPosition::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionLocalPosition.h, строка 52 · prototype

```
void UMaterialExpressionLocalPosition::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335285)

<a id="sym-1375398"></a>

## UMaterialExpressionLocalPosition::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionLocalPosition.h, строка 53 · function

```
FText UMaterialExpressionLocalPosition::GetKeywords() const
```

AST · строки 53–53

```
53 Возвращает FText::FromString(TEXT("position preskinned local instance primitive"))
```

<a id="sym-1375399"></a>

## UMaterialExpressionLogarithm::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionLogarithm.h, строка 21 · prototype

```
void UMaterialExpressionLogarithm::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336094)

<a id="sym-1375400"></a>

## UMaterialExpressionLogarithm::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionLogarithm.h, строка 22 · prototype

```
int32 UMaterialExpressionLogarithm::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335202)

<a id="sym-1375401"></a>

## UMaterialExpressionLogarithm::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionLogarithm.h, строка 23 · prototype

```
void UMaterialExpressionLogarithm::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335203)

<a id="sym-1375402"></a>

## UMaterialExpressionLogarithm::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionLogarithm.h, строка 24 · prototype

```
void UMaterialExpressionLogarithm::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335204)

<a id="sym-1375403"></a>

## UMaterialExpressionLogarithm::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionLogarithm.h, строка 25 · function

```
FText UMaterialExpressionLogarithm::GetKeywords() const
```

AST · строки 25–25

```
25 Возвращает FText::FromString(TEXT("log2"))
```

<a id="sym-1375404"></a>

## UMaterialExpressionLogarithm10::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionLogarithm10.h, строка 24 · prototype

```
void UMaterialExpressionLogarithm10::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336096)

<a id="sym-1375405"></a>

## UMaterialExpressionLogarithm10::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionLogarithm10.h, строка 25 · prototype

```
int32 UMaterialExpressionLogarithm10::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335208)

<a id="sym-1375406"></a>

## UMaterialExpressionLogarithm10::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionLogarithm10.h, строка 26 · prototype

```
void UMaterialExpressionLogarithm10::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335209)

<a id="sym-1375407"></a>

## UMaterialExpressionLogarithm10::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionLogarithm10.h, строка 27 · prototype

```
void UMaterialExpressionLogarithm10::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335210)

<a id="sym-1375408"></a>

## UMaterialExpressionLogarithm10::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionLogarithm10.h, строка 28 · function

```
FText UMaterialExpressionLogarithm10::GetKeywords() const
```

AST · строки 28–28

```
28 Возвращает FText::FromString(TEXT("log10"))
```

<a id="sym-1375409"></a>

## UMaterialExpressionLogarithm2::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionLogarithm2.h, строка 24 · prototype

```
void UMaterialExpressionLogarithm2::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336095)

<a id="sym-1375410"></a>

## UMaterialExpressionLogarithm2::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionLogarithm2.h, строка 25 · prototype

```
int32 UMaterialExpressionLogarithm2::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335205)

<a id="sym-1375411"></a>

## UMaterialExpressionLogarithm2::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionLogarithm2.h, строка 26 · prototype

```
void UMaterialExpressionLogarithm2::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335206)

<a id="sym-1375412"></a>

## UMaterialExpressionLogarithm2::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionLogarithm2.h, строка 27 · prototype

```
void UMaterialExpressionLogarithm2::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335207)

<a id="sym-1375413"></a>

## UMaterialExpressionLogarithm2::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionLogarithm2.h, строка 28 · function

```
FText UMaterialExpressionLogarithm2::GetKeywords() const
```

AST · строки 28–28

```
28 Возвращает FText::FromString(TEXT("log2"))
```

<a id="sym-1375414"></a>

## UMaterialExpressionMainDirectionalLight::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionMainDirectionalLight.h, строка 21 · prototype

```
int32 UMaterialExpressionMainDirectionalLight::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335829)

<a id="sym-1375415"></a>

## UMaterialExpressionMainDirectionalLight::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionMainDirectionalLight.h, строка 22 · prototype

```
void UMaterialExpressionMainDirectionalLight::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335830)

<a id="sym-1375416"></a>

## UMaterialExpressionMainDirectionalLight::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionMainDirectionalLight.h, строка 23 · prototype

```
EMaterialValueType UMaterialExpressionMainDirectionalLight::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335831)

<a id="sym-1375417"></a>

## UMaterialExpressionMainDirectionalLight::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionMainDirectionalLight.h, строка 24 · prototype

```
void UMaterialExpressionMainDirectionalLight::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335832)

<a id="sym-1375418"></a>

## UMaterialExpressionMakeMaterialAttributes::GetExpressionInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionMakeMaterialAttributes.h, строка 80 · prototype

```
FExpressionInput * UMaterialExpressionMakeMaterialAttributes::GetExpressionInput(EMaterialProperty InProperty)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334865)

Комментарий исходника

```
Get the input for a material property. Returns nullptr if the property isn't supported.
```

<a id="sym-1375419"></a>

## UMaterialExpressionMakeMaterialAttributes::Serialize

Source/Runtime/Engine/Public/Materials/MaterialExpressionMakeMaterialAttributes.h, строка 83 · prototype

```
void UMaterialExpressionMakeMaterialAttributes::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334866)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1375420"></a>

## UMaterialExpressionMakeMaterialAttributes::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionMakeMaterialAttributes.h, строка 88 · prototype

```
void UMaterialExpressionMakeMaterialAttributes::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336251)

<a id="sym-1375421"></a>

## UMaterialExpressionMakeMaterialAttributes::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionMakeMaterialAttributes.h, строка 89 · prototype

```
int32 UMaterialExpressionMakeMaterialAttributes::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334868)

<a id="sym-1375422"></a>

## UMaterialExpressionMakeMaterialAttributes::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionMakeMaterialAttributes.h, строка 90 · prototype

```
void UMaterialExpressionMakeMaterialAttributes::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334869)

<a id="sym-1375423"></a>

## UMaterialExpressionMakeMaterialAttributes::IsResultMaterialAttributes

Source/Runtime/Engine/Public/Materials/MaterialExpressionMakeMaterialAttributes.h, строка 91 · function

```
bool UMaterialExpressionMakeMaterialAttributes::IsResultMaterialAttributes(int32 OutputIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–91

```
91 Возвращает true
```

<a id="sym-1375424"></a>

## UMaterialExpressionMakeMaterialAttributes::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionMakeMaterialAttributes.h, строка 92 · prototype

```
EMaterialValueType UMaterialExpressionMakeMaterialAttributes::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334870)

<a id="sym-1375425"></a>

## UMaterialExpressionMakeMaterialAttributes::CompilePreview

Source/Runtime/Engine/Public/Materials/MaterialExpressionMakeMaterialAttributes.h, строка 93 · prototype

```
int32 UMaterialExpressionMakeMaterialAttributes::CompilePreview(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334871)

<a id="sym-1375426"></a>

## UMaterialExpressionMakeMaterialAttributes::GetConnectedInputs

Source/Runtime/Engine/Public/Materials/MaterialExpressionMakeMaterialAttributes.h, строка 95 · prototype

```
uint64 UMaterialExpressionMakeMaterialAttributes::GetConnectedInputs() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334867)

<a id="sym-1375427"></a>

## UMaterialExpressionMapARPassthroughCameraUV::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionMapARPassthroughCameraUV.h, строка 27 · prototype

```
void UMaterialExpressionMapARPassthroughCameraUV::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336318)

<a id="sym-1375428"></a>

## UMaterialExpressionMapARPassthroughCameraUV::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionMapARPassthroughCameraUV.h, строка 28 · prototype

```
int32 UMaterialExpressionMapARPassthroughCameraUV::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335855)

<a id="sym-1375429"></a>

## UMaterialExpressionMapARPassthroughCameraUV::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionMapARPassthroughCameraUV.h, строка 29 · prototype

```
void UMaterialExpressionMapARPassthroughCameraUV::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335856)

<a id="sym-1375430"></a>

## UMaterialExpressionMaterialAttributeLayers::GetLayers

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialAttributeLayers.h, строка 36 · function

```
const TArray<UMaterialFunctionInterface * > & UMaterialExpressionMaterialAttributeLayers::GetLayers() const
```

Выбирает возвращаемое выражение по условию ParamLayers. При истинном условии вычисляется ParamLayers->Layers, при ложном — DefaultLayers.Layers.

Границы Ctags · строки 36–39

```
38 Возвращает ParamLayers ? ParamLayers->Layers : DefaultLayers.Layers
```

<a id="sym-1375431"></a>

## UMaterialExpressionMaterialAttributeLayers::GetBlends

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialAttributeLayers.h, строка 41 · function

```
const TArray<UMaterialFunctionInterface * > & UMaterialExpressionMaterialAttributeLayers::GetBlends() const
```

Выбирает возвращаемое выражение по условию ParamLayers. При истинном условии вычисляется ParamLayers->Blends, при ложном — DefaultLayers.Blends.

Границы Ctags · строки 41–44

```
43 Возвращает ParamLayers ? ParamLayers->Blends : DefaultLayers.Blends
```

<a id="sym-1375432"></a>

## UMaterialExpressionMaterialAttributeLayers::GetLayerNames

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialAttributeLayers.h, строка 47 · function

```
const TArray<FText> & UMaterialExpressionMaterialAttributeLayers::GetLayerNames() const
```

Выбирает возвращаемое выражение по условию ParamLayers. При истинном условии вычисляется ParamLayers->EditorOnly.LayerNames, при ложном — DefaultLayers.EditorOnly.LayerNames.

Границы Ctags · строки 47–50

```
49 Возвращает ParamLayers ? ParamLayers->EditorOnly.LayerNames : DefaultLayers.EditorOnly.LayerNames
```

<a id="sym-1375433"></a>

## UMaterialExpressionMaterialAttributeLayers::GetShouldFilterLayers

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialAttributeLayers.h, строка 52 · function

```
const TArray<bool> & UMaterialExpressionMaterialAttributeLayers::GetShouldFilterLayers() const
```

Выбирает возвращаемое выражение по условию ParamLayers. При истинном условии вычисляется ParamLayers->EditorOnly.RestrictToLayerRelatives, при ложном — DefaultLayers.EditorOnly.RestrictToLayerRelatives.

Границы Ctags · строки 52–55

```
54 Возвращает ParamLayers ? ParamLayers->EditorOnly.RestrictToLayerRelatives : DefaultLayers.EditorOnly.RestrictToLayerRelatives
```

<a id="sym-1375434"></a>

## UMaterialExpressionMaterialAttributeLayers::GetShouldFilterBlends

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialAttributeLayers.h, строка 57 · function

```
const TArray<bool> & UMaterialExpressionMaterialAttributeLayers::GetShouldFilterBlends() const
```

Выбирает возвращаемое выражение по условию ParamLayers. При истинном условии вычисляется ParamLayers->EditorOnly.RestrictToBlendRelatives, при ложном — DefaultLayers.EditorOnly.RestrictToBlendRelatives.

Границы Ctags · строки 57–60

```
59 Возвращает ParamLayers ? ParamLayers->EditorOnly.RestrictToBlendRelatives : DefaultLayers.EditorOnly.RestrictToBlendRelatives
```

<a id="sym-1375435"></a>

## UMaterialExpressionMaterialAttributeLayers::GetLayerGuids

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialAttributeLayers.h, строка 62 · function

```
const TArray<FGuid> & UMaterialExpressionMaterialAttributeLayers::GetLayerGuids() const
```

Выбирает возвращаемое выражение по условию ParamLayers. При истинном условии вычисляется ParamLayers->EditorOnly.LayerGuids, при ложном — DefaultLayers.EditorOnly.LayerGuids.

Границы Ctags · строки 62–65

```
64 Возвращает ParamLayers ? ParamLayers->EditorOnly.LayerGuids : DefaultLayers.EditorOnly.LayerGuids
```

<a id="sym-1375436"></a>

## UMaterialExpressionMaterialAttributeLayers::GetLayerStates

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialAttributeLayers.h, строка 67 · function

```
const TArray<bool> & UMaterialExpressionMaterialAttributeLayers::GetLayerStates() const
```

Выбирает возвращаемое выражение по условию ParamLayers. При истинном условии вычисляется ParamLayers->EditorOnly.LayerStates, при ложном — DefaultLayers.EditorOnly.LayerStates.

Границы Ctags · строки 67–70

```
69 Возвращает ParamLayers ? ParamLayers->EditorOnly.LayerStates : DefaultLayers.EditorOnly.LayerStates
```

<a id="sym-1375437"></a>

## UMaterialExpressionMaterialAttributeLayers::PostLoad

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialAttributeLayers.h, строка 92 · prototype

```
void UMaterialExpressionMaterialAttributeLayers::PostLoad()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334918)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1375438"></a>

## UMaterialExpressionMaterialAttributeLayers::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialAttributeLayers.h, строка 94 · prototype

```
void UMaterialExpressionMaterialAttributeLayers::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334919)

<a id="sym-1375439"></a>

## UMaterialExpressionMaterialAttributeLayers::RebuildLayerGraph

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialAttributeLayers.h, строка 99 · prototype

```
void UMaterialExpressionMaterialAttributeLayers::RebuildLayerGraph(bool bReportErrors)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334920)

<a id="sym-1375440"></a>

## UMaterialExpressionMaterialAttributeLayers::OverrideLayerGraph

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialAttributeLayers.h, строка 100 · prototype

```
void UMaterialExpressionMaterialAttributeLayers::OverrideLayerGraph(const FMaterialLayersFunctions * OverrideLayers)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334921)

<a id="sym-1375441"></a>

## UMaterialExpressionMaterialAttributeLayers::LogError

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialAttributeLayers.h, строка 104 · prototype

```
void UMaterialExpressionMaterialAttributeLayers::LogError(FMaterialCompiler * Compiler,const TCHAR * Format,...)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334922)

<a id="sym-1375442"></a>

## UMaterialExpressionMaterialAttributeLayers::ValidateLayerConfiguration

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialAttributeLayers.h, строка 105 · prototype

```
bool UMaterialExpressionMaterialAttributeLayers::ValidateLayerConfiguration(FMaterialCompiler * Compiler,bool bReportErrors)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334923)

<a id="sym-1375443"></a>

## UMaterialExpressionMaterialAttributeLayers::IterateDependentFunctions

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialAttributeLayers.h, строка 109 · prototype

```
bool UMaterialExpressionMaterialAttributeLayers::IterateDependentFunctions(TFunctionRef<bool (UMaterialFunctionInterface *)> Predicate) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334924)

<a id="sym-1375444"></a>

## UMaterialExpressionMaterialAttributeLayers::GetDependentFunctions

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialAttributeLayers.h, строка 110 · prototype

```
void UMaterialExpressionMaterialAttributeLayers::GetDependentFunctions(TArray<UMaterialFunctionInterface * > & DependentFunctions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334925)

<a id="sym-1375445"></a>

## UMaterialExpressionMaterialAttributeLayers::GetParameterAssociatedFunction

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialAttributeLayers.h, строка 113 · prototype

```
UMaterialFunctionInterface * UMaterialExpressionMaterialAttributeLayers::GetParameterAssociatedFunction(const FHashedMaterialParameterInfo & ParameterInfo) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334927)

<a id="sym-1375446"></a>

## UMaterialExpressionMaterialAttributeLayers::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialAttributeLayers.h, строка 117 · prototype

```
int32 UMaterialExpressionMaterialAttributeLayers::Compile(FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334928)

<a id="sym-1375447"></a>

## UMaterialExpressionMaterialAttributeLayers::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialAttributeLayers.h, строка 118 · prototype

```
void UMaterialExpressionMaterialAttributeLayers::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334929)

<a id="sym-1375448"></a>

## UMaterialExpressionMaterialAttributeLayers::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialAttributeLayers.h, строка 119 · prototype

```
void UMaterialExpressionMaterialAttributeLayers::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334930)

<a id="sym-1375449"></a>

## UMaterialExpressionMaterialAttributeLayers::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialAttributeLayers.h, строка 120 · prototype

```
FName UMaterialExpressionMaterialAttributeLayers::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334931)

<a id="sym-1375450"></a>

## UMaterialExpressionMaterialAttributeLayers::IsInputConnectionRequired

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialAttributeLayers.h, строка 121 · function

```
bool UMaterialExpressionMaterialAttributeLayers::IsInputConnectionRequired(int32 InputIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 121–121

```
121 Возвращает false
```

<a id="sym-1375451"></a>

## UMaterialExpressionMaterialAttributeLayers::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialAttributeLayers.h, строка 122 · prototype

```
EMaterialValueType UMaterialExpressionMaterialAttributeLayers::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334932)

<a id="sym-1375452"></a>

## UMaterialExpressionMaterialAttributeLayers::IsResultMaterialAttributes

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialAttributeLayers.h, строка 123 · function

```
bool UMaterialExpressionMaterialAttributeLayers::IsResultMaterialAttributes(int32 OutputIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 123–123

```
123 Возвращает true
```

<a id="sym-1375453"></a>

## UMaterialExpressionMaterialAttributeLayers::IsResultSubstrateMaterial

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialAttributeLayers.h, строка 124 · function

```
bool UMaterialExpressionMaterialAttributeLayers::IsResultSubstrateMaterial(int32 OutputIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 124–124

```
124 Возвращает false
```

<a id="sym-1375454"></a>

## UMaterialExpressionMaterialCache::GetFunctionName

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialCache.h, строка 61 · function

```
FString UMaterialExpressionMaterialCache::GetFunctionName() const
```

Возвращает результат TEXT с аргументами "GetMaterialCache". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает TEXT("GetMaterialCache")
```

<a id="sym-1375455"></a>

## UMaterialExpressionMaterialCache::GetDisplayName

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialCache.h, строка 62 · function

```
FString UMaterialExpressionMaterialCache::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "MaterialCache". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает TEXT("MaterialCache")
```

<a id="sym-1375456"></a>

## UMaterialExpressionMaterialCache::UMaterialExpressionMaterialCache

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialCache.h, строка 64 · prototype

```
UMaterialExpressionMaterialCache::UMaterialExpressionMaterialCache(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335656)

<a id="sym-1375457"></a>

## UMaterialExpressionMaterialCache::ConstructFromTag

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialCache.h, строка 67 · prototype

```
void UMaterialExpressionMaterialCache::ConstructFromTag()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335658)

<a id="sym-1375458"></a>

## UMaterialExpressionMaterialCache::ConstructLayout

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialCache.h, строка 68 · prototype

```
void UMaterialExpressionMaterialCache::ConstructLayout()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335659)

<a id="sym-1375459"></a>

## UMaterialExpressionMaterialCache::ConstructOutputs

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialCache.h, строка 69 · prototype

```
void UMaterialExpressionMaterialCache::ConstructOutputs()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335660)

<a id="sym-1375460"></a>

## UMaterialExpressionMaterialCache::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialCache.h, строка 71 · prototype

```
int32 UMaterialExpressionMaterialCache::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335657)

<a id="sym-1375461"></a>

## UMaterialExpressionMaterialCache::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialCache.h, строка 72 · prototype

```
void UMaterialExpressionMaterialCache::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335666)

<a id="sym-1375462"></a>

## UMaterialExpressionMaterialCache::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialCache.h, строка 73 · prototype

```
void UMaterialExpressionMaterialCache::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335667)

<a id="sym-1375463"></a>

## UMaterialExpressionMaterialCache::GetShaderFrequency

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialCache.h, строка 74 · prototype

```
EShaderFrequency UMaterialExpressionMaterialCache::GetShaderFrequency(uint32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335668)

<a id="sym-1375464"></a>

## UMaterialExpressionMaterialCache::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialCache.h, строка 75 · prototype

```
EMaterialValueType UMaterialExpressionMaterialCache::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335669)

<a id="sym-1375465"></a>

## UMaterialExpressionMaterialCache::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialCache.h, строка 76 · prototype

```
EMaterialValueType UMaterialExpressionMaterialCache::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335670)

<a id="sym-1375466"></a>

## UMaterialExpressionMaterialCache::GetInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialCache.h, строка 77 · prototype

```
FExpressionInput * UMaterialExpressionMaterialCache::GetInput(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335671)

<a id="sym-1375467"></a>

## UMaterialExpressionMaterialCache::IsInputConnectionRequired

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialCache.h, строка 78 · prototype

```
bool UMaterialExpressionMaterialCache::IsInputConnectionRequired(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335672)

<a id="sym-1375468"></a>

## UMaterialExpressionMaterialCache::IsResultMaterialAttributes

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialCache.h, строка 79 · prototype

```
bool UMaterialExpressionMaterialCache::IsResultMaterialAttributes(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335673)

<a id="sym-1375469"></a>

## UMaterialExpressionMaterialCache::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialCache.h, строка 80 · prototype

```
FName UMaterialExpressionMaterialCache::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335674)

<a id="sym-1375470"></a>

## UMaterialExpressionMaterialCache::GetNumOutputs

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialCache.h, строка 81 · prototype

```
int32 UMaterialExpressionMaterialCache::GetNumOutputs() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335676)

<a id="sym-1375471"></a>

## UMaterialExpressionMaterialCache::GetMaxOutputs

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialCache.h, строка 82 · prototype

```
int32 UMaterialExpressionMaterialCache::GetMaxOutputs() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335675)

<a id="sym-1375472"></a>

## UMaterialExpressionMaterialCache::GetOutputs

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialCache.h, строка 83 · prototype

```
TArray<FExpressionOutput> & UMaterialExpressionMaterialCache::GetOutputs()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335661)

<a id="sym-1375473"></a>

## UMaterialExpressionMaterialCache::AllowMultipleCustomOutputs

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialCache.h, строка 84 · prototype

```
bool UMaterialExpressionMaterialCache::AllowMultipleCustomOutputs()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335662)

<a id="sym-1375474"></a>

## UMaterialExpressionMaterialCache::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialCache.h, строка 85 · prototype

```
void UMaterialExpressionMaterialCache::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335663)

<a id="sym-1375475"></a>

## UMaterialExpressionMaterialCache::PostLoad

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialCache.h, строка 86 · prototype

```
void UMaterialExpressionMaterialCache::PostLoad()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335664)

<a id="sym-1375476"></a>

## UMaterialExpressionMaterialCache::GetPackedAttributeIndex

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialCache.h, строка 91 · prototype

```
uint32 UMaterialExpressionMaterialCache::GetPackedAttributeIndex(EMaterialCacheAttribute Attribute)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335665)

<a id="sym-1375477"></a>

## FFunctionExpressionInput::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 25 · prototype

```
FFunctionExpressionInput::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1375478"></a>

## FFunctionExpressionInput::FFunctionExpressionInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 43 · function

```
FFunctionExpressionInput::FFunctionExpressionInput()
```

AST · строки 43–46

```
44 Инициализирует — : ExpressionInput(NULL)
45 Пустое тело функции.
```

<a id="sym-1375479"></a>

## FFunctionExpressionOutput::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 54 · prototype

```
FFunctionExpressionOutput::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1375480"></a>

## FFunctionExpressionOutput::FFunctionExpressionOutput

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 72 · function

```
FFunctionExpressionOutput::FFunctionExpressionOutput()
```

AST · строки 72–75

```
73 Инициализирует — : ExpressionOutput(NULL)
74 Пустое тело функции.
```

<a id="sym-1375481"></a>

## UMaterialExpressionMaterialFunctionCall::PreEditChange

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 102 · prototype

```
void UMaterialExpressionMaterialFunctionCall::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335471)

<a id="sym-1375482"></a>

## UMaterialExpressionMaterialFunctionCall::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 103 · prototype

```
void UMaterialExpressionMaterialFunctionCall::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335472)

<a id="sym-1375483"></a>

## UMaterialExpressionMaterialFunctionCall::PostLoad

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 105 · prototype

```
void UMaterialExpressionMaterialFunctionCall::PostLoad()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335467)

<a id="sym-1375484"></a>

## UMaterialExpressionMaterialFunctionCall::IterateDependentFunctions

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 109 · prototype

```
bool UMaterialExpressionMaterialFunctionCall::IterateDependentFunctions(TFunctionRef<bool (UMaterialFunctionInterface *)> Predicate) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335468)

<a id="sym-1375485"></a>

## UMaterialExpressionMaterialFunctionCall::GetDependentFunctions

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 110 · prototype

```
void UMaterialExpressionMaterialFunctionCall::GetDependentFunctions(TArray<UMaterialFunctionInterface * > & DependentFunctions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335469)

<a id="sym-1375486"></a>

## UMaterialExpressionMaterialFunctionCall::UnlinkFunctionFromCaller

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 114 · prototype

```
void UMaterialExpressionMaterialFunctionCall::UnlinkFunctionFromCaller(FMaterialCompiler * Compiler)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335474)

<a id="sym-1375487"></a>

## UMaterialExpressionMaterialFunctionCall::LinkFunctionIntoCaller

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 115 · prototype

```
void UMaterialExpressionMaterialFunctionCall::LinkFunctionIntoCaller(FMaterialCompiler * Compiler)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335473)

<a id="sym-1375488"></a>

## UMaterialExpressionMaterialFunctionCall::PushParameterOwner

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 117 · prototype

```
void UMaterialExpressionMaterialFunctionCall::PushParameterOwner(FMaterialCompiler * Compiler)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335475)

<a id="sym-1375489"></a>

## UMaterialExpressionMaterialFunctionCall::PopParameterOwner

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 118 · prototype

```
void UMaterialExpressionMaterialFunctionCall::PopParameterOwner(FMaterialCompiler * Compiler)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335476)

<a id="sym-1375490"></a>

## UMaterialExpressionMaterialFunctionCall::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 123 · prototype

```
void UMaterialExpressionMaterialFunctionCall::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336049)

<a id="sym-1375491"></a>

## UMaterialExpressionMaterialFunctionCall::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 124 · prototype

```
int32 UMaterialExpressionMaterialFunctionCall::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335477)

<a id="sym-1375492"></a>

## UMaterialExpressionMaterialFunctionCall::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 125 · prototype

```
void UMaterialExpressionMaterialFunctionCall::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335478)

<a id="sym-1375493"></a>

## UMaterialExpressionMaterialFunctionCall::GetInputsView

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 126 · prototype

```
TArrayView<FExpressionInput * > UMaterialExpressionMaterialFunctionCall::GetInputsView()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335479)

<a id="sym-1375494"></a>

## UMaterialExpressionMaterialFunctionCall::GetInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 127 · prototype

```
FExpressionInput * UMaterialExpressionMaterialFunctionCall::GetInput(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335480)

<a id="sym-1375495"></a>

## UMaterialExpressionMaterialFunctionCall::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 128 · prototype

```
FName UMaterialExpressionMaterialFunctionCall::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335483)

<a id="sym-1375496"></a>

## UMaterialExpressionMaterialFunctionCall::IsInputConnectionRequired

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 129 · prototype

```
bool UMaterialExpressionMaterialFunctionCall::IsInputConnectionRequired(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335484)

<a id="sym-1375497"></a>

## UMaterialExpressionMaterialFunctionCall::GetDescription

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 130 · prototype

```
FString UMaterialExpressionMaterialFunctionCall::GetDescription() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335486)

<a id="sym-1375498"></a>

## UMaterialExpressionMaterialFunctionCall::GetConnectorToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 131 · prototype

```
void UMaterialExpressionMaterialFunctionCall::GetConnectorToolTip(int32 InputIndex,int32 OutputIndex,TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335487)

<a id="sym-1375499"></a>

## UMaterialExpressionMaterialFunctionCall::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 132 · prototype

```
void UMaterialExpressionMaterialFunctionCall::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335488)

<a id="sym-1375500"></a>

## UMaterialExpressionMaterialFunctionCall::MatchesSearchQuery

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 133 · prototype

```
bool UMaterialExpressionMaterialFunctionCall::MatchesSearchQuery(const TCHAR * SearchQuery)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335494)

<a id="sym-1375501"></a>

## UMaterialExpressionMaterialFunctionCall::DeepSearchQuery

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 134 · prototype

```
bool UMaterialExpressionMaterialFunctionCall::DeepSearchQuery(const TCHAR * SearchQuery,TSharedPtr<FFindInMaterialResult> SearchResult)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335495)

<a id="sym-1375502"></a>

## UMaterialExpressionMaterialFunctionCall::IsResultMaterialAttributes

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 135 · prototype

```
bool UMaterialExpressionMaterialFunctionCall::IsResultMaterialAttributes(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335496)

<a id="sym-1375503"></a>

## UMaterialExpressionMaterialFunctionCall::IsResultSubstrateMaterial

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 136 · prototype

```
bool UMaterialExpressionMaterialFunctionCall::IsResultSubstrateMaterial(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335497)

<a id="sym-1375504"></a>

## UMaterialExpressionMaterialFunctionCall::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 137 · prototype

```
void UMaterialExpressionMaterialFunctionCall::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335498)

<a id="sym-1375505"></a>

## UMaterialExpressionMaterialFunctionCall::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 138 · prototype

```
FSubstrateOperator * UMaterialExpressionMaterialFunctionCall::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335499)

<a id="sym-1375506"></a>

## UMaterialExpressionMaterialFunctionCall::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 139 · prototype

```
EMaterialValueType UMaterialExpressionMaterialFunctionCall::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335500)

<a id="sym-1375507"></a>

## UMaterialExpressionMaterialFunctionCall::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 140 · prototype

```
EMaterialValueType UMaterialExpressionMaterialFunctionCall::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335501)

<a id="sym-1375508"></a>

## UMaterialExpressionMaterialFunctionCall::GetInputNameWithType

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 144 · prototype

```
FName UMaterialExpressionMaterialFunctionCall::GetInputNameWithType(int32 InputIndex,bool bWithType) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335482)

Комментарий исходника

```
Util to get name of a particular type, optionally with type appended in parenthesis
```

<a id="sym-1375509"></a>

## UMaterialExpressionMaterialFunctionCall::SetMaterialFunctionEx

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 154 · prototype

```
bool UMaterialExpressionMaterialFunctionCall::SetMaterialFunctionEx(UMaterialFunctionInterface * OldFunctionResource,UMaterialFunctionInterface * NewResource)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335490)

Комментарий исходника

```
Set a new material function, given an old function so that links can be passed over if the name matches. 

@param OldFunctionResource				The function it was set to.
@param NewResource						The function to be set to.

@return									true if setting the function was a success, false if it failed.
```

<a id="sym-1375510"></a>

## UMaterialExpressionMaterialFunctionCall::SetMaterialFunction

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 158 · prototype

```
bool UMaterialExpressionMaterialFunctionCall::SetMaterialFunction(UMaterialFunctionInterface * NewMaterialFunction)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335489)

<a id="sym-1375511"></a>

## UMaterialExpressionMaterialFunctionCall::UpdateFromFunctionResource

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 164 · prototype

```
void UMaterialExpressionMaterialFunctionCall::UpdateFromFunctionResource(bool bRecreateAndLinkNode=true)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335491)

Комментарий исходника

```
Update FunctionInputs and FunctionOutputs from the MaterialFunction.  
This must be called to keep the inputs and outputs up to date with the function being used.
```

<a id="sym-1375512"></a>

## UMaterialExpressionMaterialFunctionCall::SetSharedCompileState

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 167 · function

```
void UMaterialExpressionMaterialFunctionCall::SetSharedCompileState(FMaterialFunctionCompileState * SharedState)
```

Выполняет присваивание SharedCompileState из SharedState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 167–170

```
169 Записывает в SharedCompileState значение SharedState
```

<a id="sym-1375513"></a>

## UMaterialExpressionMaterialFunctionCall::FixupReferencingExpressions

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialFunctionCall.h, строка 174 · prototype

```
void UMaterialExpressionMaterialFunctionCall::FixupReferencingExpressions(const TArray<FFunctionExpressionOutput> & NewOutputs,const TArray<FFunctionExpressionOutput> & OriginalOutputs,TConstArrayView<TObjectPtr<UMaterialExpression>> Expressions,TArray<FExpressionInput * > & MaterialInputs,bool bMatchByName)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335493)

Комментарий исходника

```
Helper that fixes up expression links where possible.
```

<a id="sym-1375514"></a>

## UMaterialExpressionMaterialLayerOutput::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialLayerOutput.h, строка 19 · function

```
EMaterialValueType UMaterialExpressionMaterialLayerOutput::GetInputValueType(int32 InputIndex)
```

AST · строки 19–22

```
21 Возвращает MCT_MaterialAttributes
```

<a id="sym-1375515"></a>

## UMaterialExpressionMaterialLayerOutput::CanUserDeleteExpression

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialLayerOutput.h, строка 24 · function

```
bool UMaterialExpressionMaterialLayerOutput::CanUserDeleteExpression() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–27

```
26 Возвращает false
```

<a id="sym-1375516"></a>

## UMaterialExpressionMaterialProxyReplace::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialProxyReplace.h, строка 29 · prototype

```
void UMaterialExpressionMaterialProxyReplace::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336341)

<a id="sym-1375517"></a>

## UMaterialExpressionMaterialProxyReplace::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialProxyReplace.h, строка 30 · prototype

```
int32 UMaterialExpressionMaterialProxyReplace::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335577)

<a id="sym-1375518"></a>

## UMaterialExpressionMaterialProxyReplace::IsResultMaterialAttributes

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialProxyReplace.h, строка 31 · prototype

```
bool UMaterialExpressionMaterialProxyReplace::IsResultMaterialAttributes(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335578)

<a id="sym-1375519"></a>

## UMaterialExpressionMaterialProxyReplace::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialProxyReplace.h, строка 32 · function

```
EMaterialValueType UMaterialExpressionMaterialProxyReplace::GetInputValueType(int32 InputIndex)
```

AST · строки 32–32

```
32 Возвращает MCT_Unknown
```

<a id="sym-1375520"></a>

## UMaterialExpressionMaterialProxyReplace::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialProxyReplace.h, строка 33 · function

```
EMaterialValueType UMaterialExpressionMaterialProxyReplace::GetOutputValueType(int32 OutputIndex)
```

AST · строки 33–33

```
33 Возвращает MCT_Unknown
```

<a id="sym-1375521"></a>

## UMaterialExpressionMaterialProxyReplace::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionMaterialProxyReplace.h, строка 34 · prototype

```
void UMaterialExpressionMaterialProxyReplace::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335579)

<a id="sym-1375522"></a>

## UMaterialExpressionMax::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionMax.h, строка 35 · prototype

```
void UMaterialExpressionMax::Build(MIR::FEmitter & Em)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336123)

<a id="sym-1375523"></a>

## UMaterialExpressionMax::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionMax.h, строка 36 · prototype

```
int32 UMaterialExpressionMax::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334799)

<a id="sym-1375524"></a>

## UMaterialExpressionMax::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionMax.h, строка 37 · prototype

```
void UMaterialExpressionMax::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334800)

<a id="sym-1375525"></a>

## UMaterialExpressionMeshPaintTextureCoordinateIndex::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionMeshPaintTextureCoordinateIndex.h, строка 16 · prototype

```
void UMaterialExpressionMeshPaintTextureCoordinateIndex::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334678)

<a id="sym-1375526"></a>

## UMaterialExpressionMeshPaintTextureCoordinateIndex::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionMeshPaintTextureCoordinateIndex.h, строка 17 · prototype

```
void UMaterialExpressionMeshPaintTextureCoordinateIndex::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334679)

<a id="sym-1375527"></a>

## UMaterialExpressionMeshPaintTextureObject::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionMeshPaintTextureObject.h, строка 16 · prototype

```
void UMaterialExpressionMeshPaintTextureObject::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334682)

<a id="sym-1375528"></a>

## UMaterialExpressionMeshPaintTextureObject::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionMeshPaintTextureObject.h, строка 17 · prototype

```
void UMaterialExpressionMeshPaintTextureObject::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334683)

<a id="sym-1375529"></a>

## UMaterialExpressionMeshPaintTextureObject::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionMeshPaintTextureObject.h, строка 18 · prototype

```
EMaterialValueType UMaterialExpressionMeshPaintTextureObject::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334684)

<a id="sym-1375530"></a>

## UMaterialExpressionMeshPaintTextureReplace::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionMeshPaintTextureReplace.h, строка 22 · prototype

```
void UMaterialExpressionMeshPaintTextureReplace::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336080)

<a id="sym-1375531"></a>

## UMaterialExpressionMeshPaintTextureReplace::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionMeshPaintTextureReplace.h, строка 23 · prototype

```
void UMaterialExpressionMeshPaintTextureReplace::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334686)

<a id="sym-1375532"></a>

## UMaterialExpressionMeshPaintTextureReplace::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionMeshPaintTextureReplace.h, строка 24 · prototype

```
void UMaterialExpressionMeshPaintTextureReplace::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334687)

<a id="sym-1375533"></a>

## UMaterialExpressionMeshPaintTextureReplace::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionMeshPaintTextureReplace.h, строка 25 · prototype

```
int32 UMaterialExpressionMeshPaintTextureReplace::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334688)

<a id="sym-1375534"></a>

## UMaterialExpressionMin::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionMin.h, строка 35 · prototype

```
void UMaterialExpressionMin::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336124)

<a id="sym-1375535"></a>

## UMaterialExpressionMin::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionMin.h, строка 36 · prototype

```
int32 UMaterialExpressionMin::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334797)

<a id="sym-1375536"></a>

## UMaterialExpressionMin::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionMin.h, строка 37 · prototype

```
void UMaterialExpressionMin::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334798)

<a id="sym-1375537"></a>

## UMaterialExpressionModulo::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionModulo.h, строка 23 · prototype

```
void UMaterialExpressionModulo::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336125)

<a id="sym-1375538"></a>

## UMaterialExpressionModulo::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionModulo.h, строка 24 · prototype

```
int32 UMaterialExpressionModulo::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334960)

<a id="sym-1375539"></a>

## UMaterialExpressionModulo::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionModulo.h, строка 25 · prototype

```
EMaterialValueType UMaterialExpressionModulo::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334961)

<a id="sym-1375540"></a>

## UMaterialExpressionModulo::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionModulo.h, строка 26 · prototype

```
EMaterialValueType UMaterialExpressionModulo::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334962)

<a id="sym-1375541"></a>

## UMaterialExpressionModulo::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionModulo.h, строка 27 · prototype

```
void UMaterialExpressionModulo::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334963)

<a id="sym-1375542"></a>

## UMaterialExpressionModulo::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionModulo.h, строка 28 · prototype

```
FText UMaterialExpressionModulo::GetKeywords() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334964)

<a id="sym-1375543"></a>

## UMaterialExpressionMotionVectorWorldOffsetOutput::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionMotionVectorWorldOffsetOutput.h, строка 28 · prototype

```
void UMaterialExpressionMotionVectorWorldOffsetOutput::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336325)

Комментарий исходника

```
~ Begin UMaterialExpression Interface
```

<a id="sym-1375544"></a>

## UMaterialExpressionMotionVectorWorldOffsetOutput::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionMotionVectorWorldOffsetOutput.h, строка 29 · prototype

```
int32 UMaterialExpressionMotionVectorWorldOffsetOutput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336039)

<a id="sym-1375545"></a>

## UMaterialExpressionMotionVectorWorldOffsetOutput::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionMotionVectorWorldOffsetOutput.h, строка 30 · prototype

```
void UMaterialExpressionMotionVectorWorldOffsetOutput::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336040)

<a id="sym-1375546"></a>

## UMaterialExpressionMotionVectorWorldOffsetOutput::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionMotionVectorWorldOffsetOutput.h, строка 31 · prototype

```
EMaterialValueType UMaterialExpressionMotionVectorWorldOffsetOutput::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336041)

<a id="sym-1375547"></a>

## UMaterialExpressionMotionVectorWorldOffsetOutput::GetNumOutputs

Source/Runtime/Engine/Public/Materials/MaterialExpressionMotionVectorWorldOffsetOutput.h, строка 36 · prototype

```
int32 UMaterialExpressionMotionVectorWorldOffsetOutput::GetNumOutputs() const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336042)

Комментарий исходника

```
~ Begin UMaterialExpressionCustomOutput Interface
```

<a id="sym-1375548"></a>

## UMaterialExpressionMotionVectorWorldOffsetOutput::GetFunctionName

Source/Runtime/Engine/Public/Materials/MaterialExpressionMotionVectorWorldOffsetOutput.h, строка 37 · prototype

```
FString UMaterialExpressionMotionVectorWorldOffsetOutput::GetFunctionName() const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336043)

<a id="sym-1375549"></a>

## UMaterialExpressionMotionVectorWorldOffsetOutput::GetDisplayName

Source/Runtime/Engine/Public/Materials/MaterialExpressionMotionVectorWorldOffsetOutput.h, строка 38 · prototype

```
FString UMaterialExpressionMotionVectorWorldOffsetOutput::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336044)

<a id="sym-1375550"></a>

## UMaterialExpressionMultiply::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionMultiply.h, строка 36 · prototype

```
void UMaterialExpressionMultiply::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336121)

<a id="sym-1375551"></a>

## UMaterialExpressionMultiply::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionMultiply.h, строка 37 · prototype

```
int32 UMaterialExpressionMultiply::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334750)

<a id="sym-1375552"></a>

## UMaterialExpressionMultiply::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionMultiply.h, строка 38 · prototype

```
void UMaterialExpressionMultiply::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334751)

<a id="sym-1375553"></a>

## UMaterialExpressionMultiply::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionMultiply.h, строка 39 · function

```
FText UMaterialExpressionMultiply::GetKeywords() const
```

AST · строки 39–39

```
39 Возвращает FText::FromString(TEXT("*"))
```

<a id="sym-1375554"></a>

## UMaterialExpressionNamedRerouteBase::FindDeclarationInArray

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 23 · prototype

```
UMaterialExpressionNamedRerouteDeclaration * UMaterialExpressionNamedRerouteBase::FindDeclarationInArray(const FGuid & VariableGuid,const ExpressionsArrayType & Expressions) const
```

[Разбор связанной реализации](symbols-1376.md#sym-1375583)

Комментарий исходника

```
Find a variable declaration in an array of expressions
@param	VariableGuid	The GUID of the variable to find
@param	Expressions		The expressions to search in
@return	null if not found
```

<a id="sym-1375555"></a>

## UMaterialExpressionNamedRerouteBase::FindDeclarationInMaterial

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 30 · prototype

```
UMaterialExpressionNamedRerouteDeclaration * UMaterialExpressionNamedRerouteBase::FindDeclarationInMaterial(const FGuid & VariableGuid) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335617)

Комментарий исходника

```
Find a variable declaration in the entire graph
@param	VariableGuid	The GUID of the variable to find
@return	null if not found
```

<a id="sym-1375556"></a>

## UMaterialExpressionNamedRerouteDeclaration::PostInitProperties

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 55 · prototype

```
void UMaterialExpressionNamedRerouteDeclaration::PostInitProperties()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335619)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1375557"></a>

## UMaterialExpressionNamedRerouteDeclaration::PostLoad

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 56 · prototype

```
void UMaterialExpressionNamedRerouteDeclaration::PostLoad()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335620)

<a id="sym-1375558"></a>

## UMaterialExpressionNamedRerouteDeclaration::PostDuplicate

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 57 · prototype

```
void UMaterialExpressionNamedRerouteDeclaration::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335621)

<a id="sym-1375559"></a>

## UMaterialExpressionNamedRerouteDeclaration::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 59 · prototype

```
void UMaterialExpressionNamedRerouteDeclaration::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335622)

<a id="sym-1375560"></a>

## UMaterialExpressionNamedRerouteDeclaration::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 65 · prototype

```
void UMaterialExpressionNamedRerouteDeclaration::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336209)

<a id="sym-1375561"></a>

## UMaterialExpressionNamedRerouteDeclaration::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 66 · prototype

```
int32 UMaterialExpressionNamedRerouteDeclaration::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335623)

<a id="sym-1375562"></a>

## UMaterialExpressionNamedRerouteDeclaration::CompilePreview

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 67 · prototype

```
int32 UMaterialExpressionNamedRerouteDeclaration::CompilePreview(FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335624)

<a id="sym-1375563"></a>

## UMaterialExpressionNamedRerouteDeclaration::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 68 · prototype

```
void UMaterialExpressionNamedRerouteDeclaration::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335625)

<a id="sym-1375564"></a>

## UMaterialExpressionNamedRerouteDeclaration::GetCreationDescription

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 70 · prototype

```
FText UMaterialExpressionNamedRerouteDeclaration::GetCreationDescription() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335626)

<a id="sym-1375565"></a>

## UMaterialExpressionNamedRerouteDeclaration::GetCreationName

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 71 · prototype

```
FText UMaterialExpressionNamedRerouteDeclaration::GetCreationName() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335627)

<a id="sym-1375566"></a>

## UMaterialExpressionNamedRerouteDeclaration::MatchesSearchQuery

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 73 · prototype

```
bool UMaterialExpressionNamedRerouteDeclaration::MatchesSearchQuery(const TCHAR * SearchQuery)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335628)

<a id="sym-1375567"></a>

## UMaterialExpressionNamedRerouteDeclaration::CanRenameNode

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 74 · prototype

```
bool UMaterialExpressionNamedRerouteDeclaration::CanRenameNode() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335629)

<a id="sym-1375568"></a>

## UMaterialExpressionNamedRerouteDeclaration::GetEditableName

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 75 · prototype

```
FString UMaterialExpressionNamedRerouteDeclaration::GetEditableName() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335630)

<a id="sym-1375569"></a>

## UMaterialExpressionNamedRerouteDeclaration::SetEditableName

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 76 · prototype

```
void UMaterialExpressionNamedRerouteDeclaration::SetEditableName(const FString & NewName)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335631)

<a id="sym-1375570"></a>

## UMaterialExpressionNamedRerouteDeclaration::PostCopyNode

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 78 · prototype

```
void UMaterialExpressionNamedRerouteDeclaration::PostCopyNode(const TArray<UMaterialExpression * > & CopiedExpressions)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335632)

<a id="sym-1375571"></a>

## UMaterialExpressionNamedRerouteDeclaration::GetRerouteInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 84 · prototype

```
bool UMaterialExpressionNamedRerouteDeclaration::GetRerouteInput(FExpressionInput & OutInput) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335633)

Комментарий исходника

```
~ Begin UMaterialExpressionRerouteBase Interface
```

<a id="sym-1375572"></a>

## UMaterialExpressionNamedRerouteDeclaration::UpdateVariableGuid

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 92 · prototype

```
void UMaterialExpressionNamedRerouteDeclaration::UpdateVariableGuid(bool bForceGeneration,bool bAllowMarkingPackageDirty)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335634)

Комментарий исходника

```
Generates a GUID for the variable if one doesn't already exist
@param bForceGeneration	Whether we should generate a GUID even if it is already valid.
```

<a id="sym-1375573"></a>

## UMaterialExpressionNamedRerouteDeclaration::MakeNameUnique

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 93 · prototype

```
void UMaterialExpressionNamedRerouteDeclaration::MakeNameUnique()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335635)

<a id="sym-1375574"></a>

## UMaterialExpressionNamedRerouteUsage::IsDeclarationValid

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 111 · prototype

```
bool UMaterialExpressionNamedRerouteUsage::IsDeclarationValid() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335636)

Комментарий исходника

```
Check that the declaration isn't deleted
```

<a id="sym-1375575"></a>

## UMaterialExpressionNamedRerouteUsage::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 115 · prototype

```
void UMaterialExpressionNamedRerouteUsage::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336210)

<a id="sym-1375576"></a>

## UMaterialExpressionNamedRerouteUsage::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 116 · prototype

```
int32 UMaterialExpressionNamedRerouteUsage::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335637)

<a id="sym-1375577"></a>

## UMaterialExpressionNamedRerouteUsage::CompilePreview

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 117 · prototype

```
int32 UMaterialExpressionNamedRerouteUsage::CompilePreview(FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335638)

<a id="sym-1375578"></a>

## UMaterialExpressionNamedRerouteUsage::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 119 · prototype

```
void UMaterialExpressionNamedRerouteUsage::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335639)

<a id="sym-1375579"></a>

## UMaterialExpressionNamedRerouteUsage::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 120 · prototype

```
EMaterialValueType UMaterialExpressionNamedRerouteUsage::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335640)

<a id="sym-1375580"></a>

## UMaterialExpressionNamedRerouteUsage::MatchesSearchQuery

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 122 · prototype

```
bool UMaterialExpressionNamedRerouteUsage::MatchesSearchQuery(const TCHAR * SearchQuery)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335641)

<a id="sym-1375581"></a>

## UMaterialExpressionNamedRerouteUsage::PostCopyNode

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 124 · prototype

```
void UMaterialExpressionNamedRerouteUsage::PostCopyNode(const TArray<UMaterialExpression * > & CopiedExpressions)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335642)

<a id="sym-1375582"></a>

## UMaterialExpressionNamedRerouteUsage::GetRerouteInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 130 · prototype

```
bool UMaterialExpressionNamedRerouteUsage::GetRerouteInput(FExpressionInput & OutInput) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335643)

Комментарий исходника

```
~ Begin UMaterialExpressionRerouteBase Interface
```

<a id="sym-1375583"></a>

## UMaterialExpressionNamedRerouteBase::FindDeclarationInArray

Source/Runtime/Engine/Public/Materials/MaterialExpressionNamedReroute.h, строка 135 · function

```
UMaterialExpressionNamedRerouteDeclaration * UMaterialExpressionNamedRerouteBase::FindDeclarationInArray(const FGuid & VariableGuid,const ExpressionsArrayType & Expressions) const
```

AST · строки 135–146

```
137 Перебор — for (UMaterialExpression* Expression : Expressions)
139   Объявляет — auto* Declaration = Cast<UMaterialExpressionNamedRerouteDeclaration>(Expression);
140   Если (Declaration && this != Declaration && Declaration->VariableGuid == VariableGuid)
142     Возвращает Declaration
145 Возвращает nullptr
```

<a id="sym-1375584"></a>

## UMaterialExpressionNaniteReplace::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionNaniteReplace.h, строка 27 · prototype

```
void UMaterialExpressionNaniteReplace::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336081)

<a id="sym-1375585"></a>

## UMaterialExpressionNaniteReplace::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionNaniteReplace.h, строка 28 · prototype

```
int32 UMaterialExpressionNaniteReplace::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335653)

<a id="sym-1375586"></a>

## UMaterialExpressionNaniteReplace::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionNaniteReplace.h, строка 29 · prototype

```
void UMaterialExpressionNaniteReplace::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335654)

<a id="sym-1375587"></a>

## UMaterialExpressionNaniteReplace::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionNaniteReplace.h, строка 30 · prototype

```
void UMaterialExpressionNaniteReplace::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335655)

<a id="sym-1375588"></a>

## UMaterialExpressionNeuralNetworkInput::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionNeuralPostProcessNode.h, строка 57 · prototype

```
void UMaterialExpressionNeuralNetworkInput::Build(MIR::FEmitter & Em)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336368)

<a id="sym-1375589"></a>

## UMaterialExpressionNeuralNetworkInput::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionNeuralPostProcessNode.h, строка 58 · prototype

```
int32 UMaterialExpressionNeuralNetworkInput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335955)

<a id="sym-1375590"></a>

## UMaterialExpressionNeuralNetworkInput::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionNeuralPostProcessNode.h, строка 59 · prototype

```
void UMaterialExpressionNeuralNetworkInput::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335956)

<a id="sym-1375591"></a>

## UMaterialExpressionNeuralNetworkInput::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionNeuralPostProcessNode.h, строка 60 · prototype

```
EMaterialValueType UMaterialExpressionNeuralNetworkInput::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335957)

<a id="sym-1375592"></a>

## UMaterialExpressionNeuralNetworkInput::GetNumOutputs

Source/Runtime/Engine/Public/Materials/MaterialExpressionNeuralPostProcessNode.h, строка 65 · prototype

```
int32 UMaterialExpressionNeuralNetworkInput::GetNumOutputs() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335958)

Комментарий исходника

```
~ Begin UMaterialExpressionCustomOutput Interface
```

<a id="sym-1375593"></a>

## UMaterialExpressionNeuralNetworkInput::GetFunctionName

Source/Runtime/Engine/Public/Materials/MaterialExpressionNeuralPostProcessNode.h, строка 66 · prototype

```
FString UMaterialExpressionNeuralNetworkInput::GetFunctionName() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335959)

<a id="sym-1375594"></a>

## UMaterialExpressionNeuralNetworkOutput::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionNeuralPostProcessNode.h, строка 92 · prototype

```
void UMaterialExpressionNeuralNetworkOutput::Build(MIR::FEmitter & Em)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336369)

<a id="sym-1375595"></a>

## UMaterialExpressionNeuralNetworkOutput::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionNeuralPostProcessNode.h, строка 93 · prototype

```
int32 UMaterialExpressionNeuralNetworkOutput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335961)

<a id="sym-1375596"></a>

## UMaterialExpressionNeuralNetworkOutput::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionNeuralPostProcessNode.h, строка 94 · prototype

```
void UMaterialExpressionNeuralNetworkOutput::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335962)

<a id="sym-1375597"></a>

## UMaterialExpressionNeuralNetworkOutput::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionNeuralPostProcessNode.h, строка 95 · prototype

```
EMaterialValueType UMaterialExpressionNeuralNetworkOutput::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335963)

<a id="sym-1375598"></a>

## UMaterialExpressionNoise::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionNoise.h, строка 116 · prototype

```
void UMaterialExpressionNoise::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336307)

<a id="sym-1375599"></a>

## UMaterialExpressionNoise::CanEditChange

Source/Runtime/Engine/Public/Materials/MaterialExpressionNoise.h, строка 117 · prototype

```
bool UMaterialExpressionNoise::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334226)

<a id="sym-1375600"></a>

## UMaterialExpressionNoise::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionNoise.h, строка 118 · prototype

```
FName UMaterialExpressionNoise::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334227)

<a id="sym-1375601"></a>

## UMaterialExpressionNoise::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionNoise.h, строка 119 · prototype

```
void UMaterialExpressionNoise::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334228)

<a id="sym-1375602"></a>

## UMaterialExpressionNoise::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionNoise.h, строка 120 · prototype

```
int32 UMaterialExpressionNoise::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334229)

<a id="sym-1375603"></a>

## UMaterialExpressionNoise::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionNoise.h, строка 121 · prototype

```
void UMaterialExpressionNoise::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334230)

<a id="sym-1375604"></a>

## UMaterialExpressionScalarBlueNoise::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionNoise.h, строка 135 · prototype

```
EMaterialValueType UMaterialExpressionScalarBlueNoise::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334240)

<a id="sym-1375605"></a>

## UMaterialExpressionScalarBlueNoise::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionNoise.h, строка 136 · prototype

```
int32 UMaterialExpressionScalarBlueNoise::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334241)

<a id="sym-1375606"></a>

## UMaterialExpressionScalarBlueNoise::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionNoise.h, строка 137 · prototype

```
void UMaterialExpressionScalarBlueNoise::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334242)

<a id="sym-1375607"></a>

## UMaterialExpressionScalarBlueNoise::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionNoise.h, строка 138 · prototype

```
void UMaterialExpressionScalarBlueNoise::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334243)

<a id="sym-1375608"></a>

## UMaterialExpressionScalarBlueNoise::GetConnectorToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionNoise.h, строка 139 · prototype

```
void UMaterialExpressionScalarBlueNoise::GetConnectorToolTip(int32 InputIndex,int32 OutputIndex,TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334244)

<a id="sym-1375609"></a>

## UMaterialExpressionNormalize::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionNormalize.h, строка 25 · prototype

```
void UMaterialExpressionNormalize::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336090)

<a id="sym-1375610"></a>

## UMaterialExpressionNormalize::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionNormalize.h, строка 26 · prototype

```
int32 UMaterialExpressionNormalize::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335113)

<a id="sym-1375611"></a>

## UMaterialExpressionNormalize::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionNormalize.h, строка 27 · function

```
void UMaterialExpressionNormalize::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 27–27

```
27 Вызывает OutCaptions.Add(TEXT("Normalize"))
```

<a id="sym-1375612"></a>

## UMaterialExpressionNormalize::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionNormalize.h, строка 28 · function

```
FText UMaterialExpressionNormalize::GetKeywords() const
```

AST · строки 28–28

```
28 Возвращает FText::FromString(TEXT("normal"))
```

<a id="sym-1375613"></a>

## UMaterialExpressionObjectBounds::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionObjectBounds.h, строка 20 · prototype

```
void UMaterialExpressionObjectBounds::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335293)

<a id="sym-1375614"></a>

## UMaterialExpressionObjectLocalBounds::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionObjectLocalBounds.h, строка 18 · prototype

```
int32 UMaterialExpressionObjectLocalBounds::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335295)

Комментарий исходника

```
~ Begin UMaterialExpression Interface
```

<a id="sym-1375615"></a>

## UMaterialExpressionObjectLocalBounds::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionObjectLocalBounds.h, строка 19 · prototype

```
void UMaterialExpressionObjectLocalBounds::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335296)

<a id="sym-1375616"></a>

## UMaterialExpressionObjectLocalBounds::GetConnectorToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionObjectLocalBounds.h, строка 20 · prototype

```
void UMaterialExpressionObjectLocalBounds::GetConnectorToolTip(int32 InputIndex,int32 OutputIndex,TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335297)

<a id="sym-1375617"></a>

## UMaterialExpressionObjectLocalBounds::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionObjectLocalBounds.h, строка 21 · prototype

```
void UMaterialExpressionObjectLocalBounds::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335298)

<a id="sym-1375618"></a>

## UMaterialExpressionObjectOrientation::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionObjectOrientation.h, строка 21 · prototype

```
int32 UMaterialExpressionObjectOrientation::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335599)

<a id="sym-1375619"></a>

## UMaterialExpressionObjectOrientation::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionObjectOrientation.h, строка 22 · prototype

```
void UMaterialExpressionObjectOrientation::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335600)

<a id="sym-1375620"></a>

## UMaterialExpressionObjectPositionWS::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionObjectPositionWS.h, строка 23 · prototype

```
void UMaterialExpressionObjectPositionWS::Build(MIR::FEmitter & Em)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336247)

<a id="sym-1375621"></a>

## UMaterialExpressionObjectPositionWS::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionObjectPositionWS.h, строка 24 · prototype

```
int32 UMaterialExpressionObjectPositionWS::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335289)

<a id="sym-1375622"></a>

## UMaterialExpressionObjectPositionWS::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionObjectPositionWS.h, строка 25 · prototype

```
void UMaterialExpressionObjectPositionWS::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335290)

<a id="sym-1375623"></a>

## UMaterialExpressionObjectPositionWS::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionObjectPositionWS.h, строка 26 · prototype

```
void UMaterialExpressionObjectPositionWS::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335291)

<a id="sym-1375624"></a>

## UMaterialExpressionObjectRadius::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionObjectRadius.h, строка 20 · prototype

```
void UMaterialExpressionObjectRadius::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335292)

<a id="sym-1375625"></a>

## UMaterialExpressionOneMinus::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionOneMinus.h, строка 25 · prototype

```
void UMaterialExpressionOneMinus::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336132)

<a id="sym-1375626"></a>

## UMaterialExpressionOneMinus::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionOneMinus.h, строка 26 · prototype

```
int32 UMaterialExpressionOneMinus::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335216)

<a id="sym-1375627"></a>

## UMaterialExpressionOneMinus::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionOneMinus.h, строка 27 · prototype

```
void UMaterialExpressionOneMinus::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335217)

<a id="sym-1375628"></a>

## UMaterialExpressionOneMinus::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionOneMinus.h, строка 28 · function

```
FText UMaterialExpressionOneMinus::GetKeywords() const
```

AST · строки 28–28

```
28 Возвращает FText::FromString(TEXT("1-x"))
```

<a id="sym-1375629"></a>

## FMaterialExpressionOperatorInput::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Materials/MaterialExpressionOperator.h, строка 98 · prototype

```
FMaterialExpressionOperatorInput::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1375630"></a>

## FMaterialExpressionOperatorInput::FMaterialExpressionOperatorInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionOperator.h, строка 106 · function

```
FMaterialExpressionOperatorInput::FMaterialExpressionOperatorInput()
```

AST · строки 106–109

```
107 Инициализирует — : ConstValue(1.0f)
108 Пустое тело функции.
```

<a id="sym-1375631"></a>

## UMaterialExpressionOperator::UMaterialExpressionOperator

Source/Runtime/Engine/Public/Materials/MaterialExpressionOperator.h, строка 132 · prototype

```
UMaterialExpressionOperator::UMaterialExpressionOperator(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1336.md#sym-1336000)

<a id="sym-1375632"></a>

## UMaterialExpressionOperator::AddInputPin

Source/Runtime/Engine/Public/Materials/MaterialExpressionOperator.h, строка 136 · prototype

```
void UMaterialExpressionOperator::AddInputPin()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336002)

<a id="sym-1375633"></a>

## UMaterialExpressionOperator::CanDeletePin

Source/Runtime/Engine/Public/Materials/MaterialExpressionOperator.h, строка 137 · prototype

```
bool UMaterialExpressionOperator::CanDeletePin(EEdGraphPinDirection PinDirection,int32 PinIndex) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336003)

<a id="sym-1375634"></a>

## UMaterialExpressionOperator::DeletePin

Source/Runtime/Engine/Public/Materials/MaterialExpressionOperator.h, строка 138 · prototype

```
void UMaterialExpressionOperator::DeletePin(EEdGraphPinDirection PinDirection,int32 PinIndex)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336004)

<a id="sym-1375635"></a>

## UMaterialExpressionOperator::GetInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionOperator.h, строка 140 · prototype

```
FExpressionInput * UMaterialExpressionOperator::GetInput(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336006)

<a id="sym-1375636"></a>

## UMaterialExpressionOperator::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionOperator.h, строка 141 · prototype

```
FName UMaterialExpressionOperator::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336007)

<a id="sym-1375637"></a>

## UMaterialExpressionOperator::CountInputs

Source/Runtime/Engine/Public/Materials/MaterialExpressionOperator.h, строка 142 · prototype

```
int32 UMaterialExpressionOperator::CountInputs() const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336005)

<a id="sym-1375638"></a>

## UMaterialExpressionOperator::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionOperator.h, строка 144 · prototype

```
void UMaterialExpressionOperator::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336008)

<a id="sym-1375639"></a>

## UMaterialExpressionOperator::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionOperator.h, строка 145 · prototype

```
FText UMaterialExpressionOperator::GetKeywords() const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336009)

<a id="sym-1375640"></a>

## UMaterialExpressionOperator::GetCreationName

Source/Runtime/Engine/Public/Materials/MaterialExpressionOperator.h, строка 146 · prototype

```
FText UMaterialExpressionOperator::GetCreationName() const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336010)

<a id="sym-1375641"></a>

## UMaterialExpressionOperator::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionOperator.h, строка 148 · prototype

```
void UMaterialExpressionOperator::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336011)

<a id="sym-1375642"></a>

## UMaterialExpressionOperator::PostLoad

Source/Runtime/Engine/Public/Materials/MaterialExpressionOperator.h, строка 149 · prototype

```
void UMaterialExpressionOperator::PostLoad()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336012)

<a id="sym-1375643"></a>

## UMaterialExpressionOperator::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionOperator.h, строка 151 · prototype

```
void UMaterialExpressionOperator::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336236)

<a id="sym-1375644"></a>

## UMaterialExpressionPanner::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionPanner.h, строка 43 · prototype

```
void UMaterialExpressionPanner::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336309)

<a id="sym-1375645"></a>

## UMaterialExpressionPanner::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionPanner.h, строка 44 · prototype

```
int32 UMaterialExpressionPanner::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334825)

<a id="sym-1375646"></a>

## UMaterialExpressionPanner::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionPanner.h, строка 45 · prototype

```
void UMaterialExpressionPanner::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334826)

<a id="sym-1375647"></a>

## UMaterialExpressionPanner::NeedsRealtimePreview

Source/Runtime/Engine/Public/Materials/MaterialExpressionPanner.h, строка 46 · function

```
bool UMaterialExpressionPanner::NeedsRealtimePreview()
```

AST · строки 46–46

```
46 Возвращает Time.Expression==NULL && (SpeedX != 0.f || SpeedY != 0.f)
```

<a id="sym-1375648"></a>

## UMaterialExpressionParameter::MatchesSearchQuery

Source/Runtime/Engine/Public/Materials/MaterialExpressionParameter.h, строка 42 · prototype

```
bool UMaterialExpressionParameter::MatchesSearchQuery(const TCHAR * SearchQuery)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334971)

Комментарий исходника

```
~ Begin UMaterialExpression Interface
```

<a id="sym-1375649"></a>

## UMaterialExpressionParameter::CanRenameNode

Source/Runtime/Engine/Public/Materials/MaterialExpressionParameter.h, строка 43 · function

```
bool UMaterialExpressionParameter::CanRenameNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-1375650"></a>

## UMaterialExpressionParameter::GetEditableName

Source/Runtime/Engine/Public/Materials/MaterialExpressionParameter.h, строка 44 · prototype

```
FString UMaterialExpressionParameter::GetEditableName() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334972)

<a id="sym-1375651"></a>

## UMaterialExpressionParameter::SetEditableName

Source/Runtime/Engine/Public/Materials/MaterialExpressionParameter.h, строка 45 · prototype

```
void UMaterialExpressionParameter::SetEditableName(const FString & NewName)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334973)

<a id="sym-1375652"></a>

## UMaterialExpressionParameter::HasAParameterName

Source/Runtime/Engine/Public/Materials/MaterialExpressionParameter.h, строка 47 · function

```
bool UMaterialExpressionParameter::HasAParameterName() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-1375653"></a>

## UMaterialExpressionParameter::GetParameterName

Source/Runtime/Engine/Public/Materials/MaterialExpressionParameter.h, строка 48 · function

```
FName UMaterialExpressionParameter::GetParameterName() const
```

AST · строки 48–48

```
48 Возвращает ParameterName
```

<a id="sym-1375654"></a>

## UMaterialExpressionParameter::SetParameterName

Source/Runtime/Engine/Public/Materials/MaterialExpressionParameter.h, строка 49 · function

```
void UMaterialExpressionParameter::SetParameterName(const FName & Name)
```

Выполняет присваивание ParameterName из Name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–49

```
49 Записывает в ParameterName значение Name
```

<a id="sym-1375655"></a>

## UMaterialExpressionParameter::ValidateParameterName

Source/Runtime/Engine/Public/Materials/MaterialExpressionParameter.h, строка 50 · prototype

```
void UMaterialExpressionParameter::ValidateParameterName(const bool bAllowDuplicateName)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334974)

<a id="sym-1375656"></a>

## UMaterialExpressionParameter::GetParameterValue

Source/Runtime/Engine/Public/Materials/MaterialExpressionParameter.h, строка 52 · function

```
bool UMaterialExpressionParameter::GetParameterValue(FMaterialParameterMetadata & OutMeta) const
```

AST · строки 52–59

```
54 Записывает в OutMeta.Description значение Desc
55 Записывает в OutMeta.ExpressionGuid значение ExpressionGUID
56 Записывает в OutMeta.Group значение Group
57 Записывает в OutMeta.SortPriority значение SortPriority
58 Возвращает true
```

<a id="sym-1375657"></a>

## UMaterialExpressionParameter::IsAllowedIn

Source/Runtime/Engine/Public/Materials/MaterialExpressionParameter.h, строка 62 · function

```
bool UMaterialExpressionParameter::IsAllowedIn(const UObject * MaterialOrFunction) const
```

AST · строки 62–66

```
65 Возвращает GetClass() != UMaterialExpressionParameter::StaticClass()
```

<a id="sym-1375658"></a>

## UMaterialExpressionParameter::GetParameterExpressionId

Source/Runtime/Engine/Public/Materials/MaterialExpressionParameter.h, строка 69 · function

```
FGuid & UMaterialExpressionParameter::GetParameterExpressionId()
```

Границы Ctags · строки 69–72

```
71 Возвращает ExpressionGUID
```

<a id="sym-1375659"></a>

## UMaterialExpressionParticleColor::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticleColor.h, строка 19 · prototype

```
int32 UMaterialExpressionParticleColor::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335121)

<a id="sym-1375660"></a>

## UMaterialExpressionParticleColor::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticleColor.h, строка 20 · prototype

```
void UMaterialExpressionParticleColor::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335122)

<a id="sym-1375661"></a>

## UMaterialExpressionParticleColor::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticleColor.h, строка 21 · function

```
FText UMaterialExpressionParticleColor::GetKeywords() const
```

AST · строки 21–21

```
21 Возвращает FText::FromString(TEXT("particle color"))
```

<a id="sym-1375662"></a>

## UMaterialExpressionParticleDirection::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticleDirection.h, строка 24 · prototype

```
int32 UMaterialExpressionParticleDirection::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335763)

<a id="sym-1375663"></a>

## UMaterialExpressionParticleDirection::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticleDirection.h, строка 25 · prototype

```
void UMaterialExpressionParticleDirection::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335764)

<a id="sym-1375664"></a>

## UMaterialExpressionParticleMacroUV::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticleMacroUV.h, строка 24 · prototype

```
void UMaterialExpressionParticleMacroUV::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335144)

<a id="sym-1375665"></a>

## UMaterialExpressionParticleMotionBlurFade::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticleMotionBlurFade.h, строка 24 · prototype

```
int32 UMaterialExpressionParticleMotionBlurFade::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335759)

<a id="sym-1375666"></a>

## UMaterialExpressionParticleMotionBlurFade::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticleMotionBlurFade.h, строка 25 · prototype

```
void UMaterialExpressionParticleMotionBlurFade::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335760)

<a id="sym-1375667"></a>

## UMaterialExpressionParticlePositionWS::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticlePositionWS.h, строка 24 · prototype

```
void UMaterialExpressionParticlePositionWS::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336310)

<a id="sym-1375668"></a>

## UMaterialExpressionParticlePositionWS::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticlePositionWS.h, строка 25 · prototype

```
int32 UMaterialExpressionParticlePositionWS::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335123)

<a id="sym-1375669"></a>

## UMaterialExpressionParticlePositionWS::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticlePositionWS.h, строка 26 · prototype

```
void UMaterialExpressionParticlePositionWS::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335124)

<a id="sym-1375670"></a>

## UMaterialExpressionParticleRadius::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticleRadius.h, строка 21 · prototype

```
int32 UMaterialExpressionParticleRadius::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335125)

<a id="sym-1375671"></a>

## UMaterialExpressionParticleRadius::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticleRadius.h, строка 22 · prototype

```
void UMaterialExpressionParticleRadius::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335126)

<a id="sym-1375672"></a>

## UMaterialExpressionParticleRandom::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticleRandom.h, строка 24 · prototype

```
int32 UMaterialExpressionParticleRandom::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335761)

<a id="sym-1375673"></a>

## UMaterialExpressionParticleRandom::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticleRandom.h, строка 25 · prototype

```
void UMaterialExpressionParticleRandom::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335762)

<a id="sym-1375674"></a>

## UMaterialExpressionParticleRelativeTime::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticleRelativeTime.h, строка 24 · prototype

```
int32 UMaterialExpressionParticleRelativeTime::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335757)

<a id="sym-1375675"></a>

## UMaterialExpressionParticleRelativeTime::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticleRelativeTime.h, строка 25 · prototype

```
void UMaterialExpressionParticleRelativeTime::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335758)

<a id="sym-1375676"></a>

## UMaterialExpressionParticleSize::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticleSize.h, строка 24 · prototype

```
int32 UMaterialExpressionParticleSize::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335767)

<a id="sym-1375677"></a>

## UMaterialExpressionParticleSize::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticleSize.h, строка 25 · prototype

```
void UMaterialExpressionParticleSize::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335768)

<a id="sym-1375678"></a>

## UMaterialExpressionParticleSpeed::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticleSpeed.h, строка 24 · prototype

```
int32 UMaterialExpressionParticleSpeed::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335765)

<a id="sym-1375679"></a>

## UMaterialExpressionParticleSpeed::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticleSpeed.h, строка 25 · prototype

```
void UMaterialExpressionParticleSpeed::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335766)

<a id="sym-1375680"></a>

## UMaterialExpressionParticleSpriteRotation::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticleSpriteRotation.h, строка 23 · prototype

```
int32 UMaterialExpressionParticleSpriteRotation::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335770)

<a id="sym-1375681"></a>

## UMaterialExpressionParticleSpriteRotation::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticleSpriteRotation.h, строка 24 · prototype

```
void UMaterialExpressionParticleSpriteRotation::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335771)

<a id="sym-1375682"></a>

## UMaterialExpressionParticleSubUV::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticleSubUV.h, строка 23 · prototype

```
void UMaterialExpressionParticleSubUV::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336166)

<a id="sym-1375683"></a>

## UMaterialExpressionParticleSubUV::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticleSubUV.h, строка 24 · prototype

```
int32 UMaterialExpressionParticleSubUV::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335137)

<a id="sym-1375684"></a>

## UMaterialExpressionParticleSubUV::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticleSubUV.h, строка 25 · prototype

```
void UMaterialExpressionParticleSubUV::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335139)

<a id="sym-1375685"></a>

## UMaterialExpressionParticleSubUV::GetWidth

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticleSubUV.h, строка 26 · prototype

```
int32 UMaterialExpressionParticleSubUV::GetWidth() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335138)

<a id="sym-1375686"></a>

## UMaterialExpressionParticleSubUV::GetLabelPadding

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticleSubUV.h, строка 27 · function

```
int32 UMaterialExpressionParticleSubUV::GetLabelPadding()
```

AST · строки 27–27

```
27 Возвращает 8
```

<a id="sym-1375687"></a>

## UMaterialExpressionParticleSubUVProperties::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticleSubUVProperties.h, строка 18 · prototype

```
int32 UMaterialExpressionParticleSubUVProperties::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335141)

<a id="sym-1375688"></a>

## UMaterialExpressionParticleSubUVProperties::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticleSubUVProperties.h, строка 19 · prototype

```
void UMaterialExpressionParticleSubUVProperties::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335143)

<a id="sym-1375689"></a>

## UMaterialExpressionParticleSubUVProperties::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionParticleSubUVProperties.h, строка 20 · prototype

```
void UMaterialExpressionParticleSubUVProperties::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335142)

<a id="sym-1375690"></a>

## UMaterialExpressionPathTracingBufferTexture::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionPathTracingBufferTexture.h, строка 44 · prototype

```
void UMaterialExpressionPathTracingBufferTexture::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336342)

<a id="sym-1375691"></a>

## UMaterialExpressionPathTracingBufferTexture::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionPathTracingBufferTexture.h, строка 45 · prototype

```
int32 UMaterialExpressionPathTracingBufferTexture::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335597)

<a id="sym-1375692"></a>

## UMaterialExpressionPathTracingBufferTexture::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionPathTracingBufferTexture.h, строка 46 · prototype

```
void UMaterialExpressionPathTracingBufferTexture::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335598)

<a id="sym-1375693"></a>

## UMaterialExpressionPathTracingQualitySwitch::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionPathTracingQualitySwitch.h, строка 29 · prototype

```
void UMaterialExpressionPathTracingQualitySwitch::Build(MIR::FEmitter & Em)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336350)

<a id="sym-1375694"></a>

## UMaterialExpressionPathTracingQualitySwitch::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionPathTracingQualitySwitch.h, строка 30 · prototype

```
int32 UMaterialExpressionPathTracingQualitySwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335587)

<a id="sym-1375695"></a>

## UMaterialExpressionPathTracingQualitySwitch::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionPathTracingQualitySwitch.h, строка 31 · prototype

```
void UMaterialExpressionPathTracingQualitySwitch::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335589)

<a id="sym-1375696"></a>

## UMaterialExpressionPathTracingQualitySwitch::IsResultMaterialAttributes

Source/Runtime/Engine/Public/Materials/MaterialExpressionPathTracingQualitySwitch.h, строка 32 · prototype

```
bool UMaterialExpressionPathTracingQualitySwitch::IsResultMaterialAttributes(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335588)

<a id="sym-1375697"></a>

## UMaterialExpressionPathTracingQualitySwitch::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionPathTracingQualitySwitch.h, строка 33 · prototype

```
EMaterialValueType UMaterialExpressionPathTracingQualitySwitch::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335590)

<a id="sym-1375698"></a>

## UMaterialExpressionPathTracingQualitySwitch::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionPathTracingQualitySwitch.h, строка 34 · function

```
EMaterialValueType UMaterialExpressionPathTracingQualitySwitch::GetOutputValueType(int32 OutputIndex)
```

AST · строки 34–34

```
34 Возвращает MCT_Unknown
```

<a id="sym-1375699"></a>

## UMaterialExpressionPathTracingQualitySwitch::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Public/Materials/MaterialExpressionPathTracingQualitySwitch.h, строка 35 · prototype

```
FSubstrateOperator * UMaterialExpressionPathTracingQualitySwitch::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335591)

<a id="sym-1375700"></a>

## UMaterialExpressionPathTracingRayTypeSwitch::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionPathTracingRayTypeSwitch.h, строка 41 · prototype

```
void UMaterialExpressionPathTracingRayTypeSwitch::Build(MIR::FEmitter & Em)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336351)

<a id="sym-1375701"></a>

## UMaterialExpressionPathTracingRayTypeSwitch::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionPathTracingRayTypeSwitch.h, строка 42 · prototype

```
int32 UMaterialExpressionPathTracingRayTypeSwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335592)

<a id="sym-1375702"></a>

## UMaterialExpressionPathTracingRayTypeSwitch::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionPathTracingRayTypeSwitch.h, строка 43 · prototype

```
void UMaterialExpressionPathTracingRayTypeSwitch::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335594)

<a id="sym-1375703"></a>

## UMaterialExpressionPathTracingRayTypeSwitch::IsResultMaterialAttributes

Source/Runtime/Engine/Public/Materials/MaterialExpressionPathTracingRayTypeSwitch.h, строка 44 · prototype

```
bool UMaterialExpressionPathTracingRayTypeSwitch::IsResultMaterialAttributes(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335593)

<a id="sym-1375704"></a>

## UMaterialExpressionPathTracingRayTypeSwitch::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionPathTracingRayTypeSwitch.h, строка 45 · function

```
EMaterialValueType UMaterialExpressionPathTracingRayTypeSwitch::GetInputValueType(int32 InputIndex)
```

AST · строки 45–45

```
45 Возвращает MCT_Unknown
```

<a id="sym-1375705"></a>

## UMaterialExpressionPathTracingRayTypeSwitch::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionPathTracingRayTypeSwitch.h, строка 46 · function

```
EMaterialValueType UMaterialExpressionPathTracingRayTypeSwitch::GetOutputValueType(int32 OutputIndex)
```

AST · строки 46–46

```
46 Возвращает MCT_Unknown
```

<a id="sym-1375706"></a>

## UMaterialExpressionPathTracingRayTypeSwitch::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Public/Materials/MaterialExpressionPathTracingRayTypeSwitch.h, строка 47 · prototype

```
FSubstrateOperator * UMaterialExpressionPathTracingRayTypeSwitch::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335595)

<a id="sym-1375707"></a>

## UMaterialExpressionPerInstanceCustomData::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionPerInstanceCustomData.h, строка 29 · prototype

```
void UMaterialExpressionPerInstanceCustomData::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336311)

<a id="sym-1375708"></a>

## UMaterialExpressionPerInstanceCustomData::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionPerInstanceCustomData.h, строка 30 · prototype

```
int32 UMaterialExpressionPerInstanceCustomData::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335722)

<a id="sym-1375709"></a>

## UMaterialExpressionPerInstanceCustomData::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionPerInstanceCustomData.h, строка 31 · prototype

```
void UMaterialExpressionPerInstanceCustomData::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335723)

<a id="sym-1375710"></a>

## UMaterialExpressionPerInstanceCustomData3Vector::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionPerInstanceCustomData.h, строка 55 · prototype

```
void UMaterialExpressionPerInstanceCustomData3Vector::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336312)

<a id="sym-1375711"></a>

## UMaterialExpressionPerInstanceCustomData3Vector::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionPerInstanceCustomData.h, строка 56 · prototype

```
int32 UMaterialExpressionPerInstanceCustomData3Vector::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335724)

<a id="sym-1375712"></a>

## UMaterialExpressionPerInstanceCustomData3Vector::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionPerInstanceCustomData.h, строка 57 · prototype

```
void UMaterialExpressionPerInstanceCustomData3Vector::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335725)

<a id="sym-1375713"></a>

## UMaterialExpressionPerInstanceFadeAmount::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionPerInstanceFadeAmount.h, строка 20 · prototype

```
int32 UMaterialExpressionPerInstanceFadeAmount::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335720)

<a id="sym-1375714"></a>

## UMaterialExpressionPerInstanceFadeAmount::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionPerInstanceFadeAmount.h, строка 21 · prototype

```
void UMaterialExpressionPerInstanceFadeAmount::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335721)

<a id="sym-1375715"></a>

## UMaterialExpressionPerInstanceRandom::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionPerInstanceRandom.h, строка 20 · prototype

```
int32 UMaterialExpressionPerInstanceRandom::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335718)

<a id="sym-1375716"></a>

## UMaterialExpressionPerInstanceRandom::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionPerInstanceRandom.h, строка 21 · prototype

```
void UMaterialExpressionPerInstanceRandom::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335719)

<a id="sym-1375717"></a>

## FCompositeReroute::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Materials/MaterialExpressionPinBase.h, строка 35 · prototype

```
FCompositeReroute::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1375718"></a>

## FCompositeReroute::FCompositeReroute

Source/Runtime/Engine/Public/Materials/MaterialExpressionPinBase.h, строка 43 · function

```
FCompositeReroute::FCompositeReroute()
```

AST · строки 43–47

```
44 Инициализирует — : Name(NAME_None) , Expression(nullptr)
46 Пустое тело функции.
```

<a id="sym-1375719"></a>

## FCompositeReroute::FCompositeReroute

Source/Runtime/Engine/Public/Materials/MaterialExpressionPinBase.h, строка 49 · function

```
FCompositeReroute::FCompositeReroute(FName InName,UMaterialExpressionReroute * InExpression)
```

AST · строки 49–53

```
50 Инициализирует — : Name(InName) , Expression(InExpression)
52 Пустое тело функции.
```

<a id="sym-1375720"></a>

## UMaterialExpressionPinBase::DeleteReroutePins

Source/Runtime/Engine/Public/Materials/MaterialExpressionPinBase.h, строка 71 · prototype

```
void UMaterialExpressionPinBase::DeleteReroutePins()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335251)

Комментарий исходника

```
Helper function to clear all reroutes.
```

<a id="sym-1375721"></a>

## UMaterialExpressionPinBase::PreEditChange

Source/Runtime/Engine/Public/Materials/MaterialExpressionPinBase.h, строка 74 · prototype

```
void UMaterialExpressionPinBase::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335252)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1375722"></a>

## UMaterialExpressionPinBase::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionPinBase.h, строка 75 · prototype

```
void UMaterialExpressionPinBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335253)

<a id="sym-1375723"></a>

## UMaterialExpressionPinBase::GetOutputs

Source/Runtime/Engine/Public/Materials/MaterialExpressionPinBase.h, строка 79 · prototype

```
TArray<FExpressionOutput> & UMaterialExpressionPinBase::GetOutputs()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335254)

Комментарий исходника

```
~ Begin UMaterialExpression Interface
```

<a id="sym-1375724"></a>

## UMaterialExpressionPinBase::GetInputsView

Source/Runtime/Engine/Public/Materials/MaterialExpressionPinBase.h, строка 80 · prototype

```
TArrayView<FExpressionInput * > UMaterialExpressionPinBase::GetInputsView()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335255)

<a id="sym-1375725"></a>

## UMaterialExpressionPinBase::GetInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionPinBase.h, строка 81 · prototype

```
FExpressionInput * UMaterialExpressionPinBase::GetInput(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335256)

<a id="sym-1375726"></a>

## UMaterialExpressionPinBase::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionPinBase.h, строка 82 · prototype

```
FName UMaterialExpressionPinBase::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335257)

<a id="sym-1375727"></a>

## UMaterialExpressionPinBase::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionPinBase.h, строка 83 · prototype

```
EMaterialValueType UMaterialExpressionPinBase::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335258)

<a id="sym-1375728"></a>

## UMaterialExpressionPinBase::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionPinBase.h, строка 84 · prototype

```
EMaterialValueType UMaterialExpressionPinBase::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335259)

<a id="sym-1375729"></a>

## UMaterialExpressionPinBase::IsExpressionConnected

Source/Runtime/Engine/Public/Materials/MaterialExpressionPinBase.h, строка 85 · prototype

```
bool UMaterialExpressionPinBase::IsExpressionConnected(FExpressionInput * Input,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335260)

<a id="sym-1375730"></a>

## UMaterialExpressionPinBase::ConnectExpression

Source/Runtime/Engine/Public/Materials/MaterialExpressionPinBase.h, строка 86 · prototype

```
void UMaterialExpressionPinBase::ConnectExpression(FExpressionInput * Input,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335261)

<a id="sym-1375731"></a>

## UMaterialExpressionPinBase::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionPinBase.h, строка 88 · prototype

```
void UMaterialExpressionPinBase::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335262)

<a id="sym-1375732"></a>

## UMaterialExpressionPinBase::IsAllowedIn

Source/Runtime/Engine/Public/Materials/MaterialExpressionPinBase.h, строка 91 · function

```
bool UMaterialExpressionPinBase::IsAllowedIn(const UObject * MaterialOrFunction) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 91–91

```
91 Возвращает false
```

<a id="sym-1375733"></a>

## UMaterialExpressionPinBase::Modify

Source/Runtime/Engine/Public/Materials/MaterialExpressionPinBase.h, строка 96 · prototype

```
bool UMaterialExpressionPinBase::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335263)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1375734"></a>

## UMaterialExpressionPinBase::ModifyAsSubObject

Source/Runtime/Engine/Public/Materials/MaterialExpressionPinBase.h, строка 99 · prototype

```
bool UMaterialExpressionPinBase::ModifyAsSubObject(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335264)

<a id="sym-1375735"></a>

## UMaterialExpressionPixelDepth::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionPixelDepth.h, строка 22 · prototype

```
int32 UMaterialExpressionPixelDepth::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335164)

<a id="sym-1375736"></a>

## UMaterialExpressionPixelDepth::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionPixelDepth.h, строка 23 · prototype

```
void UMaterialExpressionPixelDepth::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335165)

<a id="sym-1375737"></a>

## UMaterialExpressionPixelNormalWS::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionPixelNormalWS.h, строка 20 · prototype

```
void UMaterialExpressionPixelNormalWS::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336227)

<a id="sym-1375738"></a>

## UMaterialExpressionPixelNormalWS::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionPixelNormalWS.h, строка 21 · prototype

```
int32 UMaterialExpressionPixelNormalWS::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335716)

<a id="sym-1375739"></a>

## UMaterialExpressionPixelNormalWS::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionPixelNormalWS.h, строка 22 · prototype

```
void UMaterialExpressionPixelNormalWS::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335717)

<a id="sym-1375740"></a>

## UMaterialExpressionPostVolumeUserFlagTest::GetCreationName

Source/Runtime/Engine/Public/Materials/MaterialExpressionPostVolumeUserFlagTest.h, строка 27 · function

```
FText UMaterialExpressionPostVolumeUserFlagTest::GetCreationName() const
```

AST · строки 27–27

```
27 Возвращает FText::FromString(TEXT("TestPostVolumeUserFlag"))
```

<a id="sym-1375741"></a>

## UMaterialExpressionPostVolumeUserFlagTest::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionPostVolumeUserFlagTest.h, строка 28 · prototype

```
void UMaterialExpressionPostVolumeUserFlagTest::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336346)

<a id="sym-1375742"></a>

## UMaterialExpressionPostVolumeUserFlagTest::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionPostVolumeUserFlagTest.h, строка 29 · prototype

```
int32 UMaterialExpressionPostVolumeUserFlagTest::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335750)

<a id="sym-1375743"></a>

## UMaterialExpressionPostVolumeUserFlagTest::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionPostVolumeUserFlagTest.h, строка 30 · function

```
void UMaterialExpressionPostVolumeUserFlagTest::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 30–30

```
30 Вызывает OutCaptions.Add(FString("TestPostVolumeUserFlag"))
```

<a id="sym-1375744"></a>

## UMaterialExpressionPower::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionPower.h, строка 31 · prototype

```
void UMaterialExpressionPower::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336106)

<a id="sym-1375745"></a>

## UMaterialExpressionPower::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionPower.h, строка 32 · prototype

```
int32 UMaterialExpressionPower::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335184)

<a id="sym-1375746"></a>

## UMaterialExpressionPower::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionPower.h, строка 33 · prototype

```
void UMaterialExpressionPower::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335185)

<a id="sym-1375747"></a>

## UMaterialExpressionPower::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionPower.h, строка 34 · prototype

```
void UMaterialExpressionPower::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335186)

<a id="sym-1375748"></a>

## UMaterialExpressionPreSkinnedLocalBounds::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionPreSkinnedLocalBounds.h, строка 17 · prototype

```
void UMaterialExpressionPreSkinnedLocalBounds::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336347)

Комментарий исходника

```
~ Begin UMaterialExpression Interface
```

<a id="sym-1375749"></a>

## UMaterialExpressionPreSkinnedLocalBounds::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionPreSkinnedLocalBounds.h, строка 18 · prototype

```
int32 UMaterialExpressionPreSkinnedLocalBounds::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335305)

<a id="sym-1375750"></a>

## UMaterialExpressionPreSkinnedLocalBounds::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionPreSkinnedLocalBounds.h, строка 19 · prototype

```
void UMaterialExpressionPreSkinnedLocalBounds::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335306)

<a id="sym-1375751"></a>

## UMaterialExpressionPreSkinnedLocalBounds::GetConnectorToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionPreSkinnedLocalBounds.h, строка 20 · prototype

```
void UMaterialExpressionPreSkinnedLocalBounds::GetConnectorToolTip(int32 InputIndex,int32 OutputIndex,TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335307)

<a id="sym-1375752"></a>

## UMaterialExpressionPreSkinnedLocalBounds::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionPreSkinnedLocalBounds.h, строка 21 · prototype

```
void UMaterialExpressionPreSkinnedLocalBounds::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335308)

<a id="sym-1375753"></a>

## UMaterialExpressionPreSkinnedNormal::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionPreSkinnedNormal.h, строка 17 · prototype

```
void UMaterialExpressionPreSkinnedNormal::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335839)

<a id="sym-1375754"></a>

## UMaterialExpressionPreSkinnedNormal::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionPreSkinnedNormal.h, строка 18 · prototype

```
void UMaterialExpressionPreSkinnedNormal::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335840)

<a id="sym-1375755"></a>

## UMaterialExpressionPreSkinnedNormal::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionPreSkinnedNormal.h, строка 19 · function

```
FText UMaterialExpressionPreSkinnedNormal::GetKeywords() const
```

AST · строки 19–19

```
19 Возвращает FText::FromString(TEXT("normal"))
```

<a id="sym-1375756"></a>

## UMaterialExpressionPreSkinnedPosition::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionPreSkinnedPosition.h, строка 17 · prototype

```
void UMaterialExpressionPreSkinnedPosition::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335834)

<a id="sym-1375757"></a>

## UMaterialExpressionPreSkinnedPosition::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionPreSkinnedPosition.h, строка 18 · prototype

```
void UMaterialExpressionPreSkinnedPosition::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335835)

<a id="sym-1375758"></a>

## UMaterialExpressionPreSkinnedPosition::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionPreSkinnedPosition.h, строка 19 · function

```
FText UMaterialExpressionPreSkinnedPosition::GetKeywords() const
```

AST · строки 19–19

```
19 Возвращает FText::FromString(TEXT("position"))
```

<a id="sym-1375759"></a>

## UMaterialExpressionPreSkinnedPosition::GetCreationDescription

Source/Runtime/Engine/Public/Materials/MaterialExpressionPreSkinnedPosition.h, строка 20 · prototype

```
FText UMaterialExpressionPreSkinnedPosition::GetCreationDescription() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335836)

<a id="sym-1375760"></a>

## UMaterialExpressionPreSkinnedPosition::GetCreationName

Source/Runtime/Engine/Public/Materials/MaterialExpressionPreSkinnedPosition.h, строка 21 · prototype

```
FText UMaterialExpressionPreSkinnedPosition::GetCreationName() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335837)

<a id="sym-1375761"></a>

## UMaterialExpressionPrecomputedAOMask::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionPrecomputedAOMask.h, строка 24 · prototype

```
int32 UMaterialExpressionPrecomputedAOMask::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335567)

<a id="sym-1375762"></a>

## UMaterialExpressionPrecomputedAOMask::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionPrecomputedAOMask.h, строка 25 · prototype

```
void UMaterialExpressionPrecomputedAOMask::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335568)

<a id="sym-1375763"></a>

## UMaterialExpressionPreviousFrameSwitch::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionPreviousFrameSwitch.h, строка 25 · prototype

```
void UMaterialExpressionPreviousFrameSwitch::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336313)

<a id="sym-1375764"></a>

## UMaterialExpressionPreviousFrameSwitch::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionPreviousFrameSwitch.h, строка 26 · prototype

```
int32 UMaterialExpressionPreviousFrameSwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335035)

<a id="sym-1375765"></a>

## UMaterialExpressionPreviousFrameSwitch::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionPreviousFrameSwitch.h, строка 27 · prototype

```
void UMaterialExpressionPreviousFrameSwitch::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335036)

<a id="sym-1375766"></a>

## UMaterialExpressionPreviousFrameSwitch::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionPreviousFrameSwitch.h, строка 28 · prototype

```
void UMaterialExpressionPreviousFrameSwitch::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335037)

<a id="sym-1375767"></a>

## UMaterialExpressionPreviousFrameSwitch::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionPreviousFrameSwitch.h, строка 29 · prototype

```
FName UMaterialExpressionPreviousFrameSwitch::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335038)

<a id="sym-1375768"></a>

## UMaterialExpressionPreviousFrameSwitch::IsResultMaterialAttributes

Source/Runtime/Engine/Public/Materials/MaterialExpressionPreviousFrameSwitch.h, строка 30 · prototype

```
bool UMaterialExpressionPreviousFrameSwitch::IsResultMaterialAttributes(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335034)

<a id="sym-1375769"></a>

## UMaterialExpressionPreviousFrameSwitch::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionPreviousFrameSwitch.h, строка 31 · prototype

```
EMaterialValueType UMaterialExpressionPreviousFrameSwitch::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335039)

<a id="sym-1375770"></a>

## UMaterialExpressionPreviousFrameSwitch::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionPreviousFrameSwitch.h, строка 32 · function

```
EMaterialValueType UMaterialExpressionPreviousFrameSwitch::GetOutputValueType(int32 OutputIndex)
```

AST · строки 32–32

```
32 Возвращает MCT_Unknown
```

<a id="sym-1375771"></a>

## UMaterialExpressionQualitySwitch::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionQualitySwitch.h, строка 29 · prototype

```
void UMaterialExpressionQualitySwitch::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336073)

<a id="sym-1375772"></a>

## UMaterialExpressionQualitySwitch::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionQualitySwitch.h, строка 30 · prototype

```
int32 UMaterialExpressionQualitySwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335041)

<a id="sym-1375773"></a>

## UMaterialExpressionQualitySwitch::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionQualitySwitch.h, строка 31 · prototype

```
void UMaterialExpressionQualitySwitch::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335042)

<a id="sym-1375774"></a>

## UMaterialExpressionQualitySwitch::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionQualitySwitch.h, строка 33 · prototype

```
FName UMaterialExpressionQualitySwitch::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335043)

<a id="sym-1375775"></a>

## UMaterialExpressionQualitySwitch::IsInputConnectionRequired

Source/Runtime/Engine/Public/Materials/MaterialExpressionQualitySwitch.h, строка 34 · prototype

```
bool UMaterialExpressionQualitySwitch::IsInputConnectionRequired(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335044)

<a id="sym-1375776"></a>

## UMaterialExpressionQualitySwitch::IsResultMaterialAttributes

Source/Runtime/Engine/Public/Materials/MaterialExpressionQualitySwitch.h, строка 35 · prototype

```
bool UMaterialExpressionQualitySwitch::IsResultMaterialAttributes(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335045)

<a id="sym-1375777"></a>

## UMaterialExpressionQualitySwitch::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionQualitySwitch.h, строка 36 · function

```
EMaterialValueType UMaterialExpressionQualitySwitch::GetInputValueType(int32 InputIndex)
```

AST · строки 36–36

```
36 Возвращает MCT_Unknown
```

<a id="sym-1375778"></a>

## UMaterialExpressionQualitySwitch::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionQualitySwitch.h, строка 37 · function

```
EMaterialValueType UMaterialExpressionQualitySwitch::GetOutputValueType(int32 InputIndex)
```

AST · строки 37–37

```
37 Возвращает MCT_Unknown
```

<a id="sym-1375779"></a>

## UMaterialExpressionQualitySwitch::IsResultSubstrateMaterial

Source/Runtime/Engine/Public/Materials/MaterialExpressionQualitySwitch.h, строка 39 · prototype

```
bool UMaterialExpressionQualitySwitch::IsResultSubstrateMaterial(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335046)

<a id="sym-1375780"></a>

## UMaterialExpressionQualitySwitch::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Public/Materials/MaterialExpressionQualitySwitch.h, строка 40 · prototype

```
void UMaterialExpressionQualitySwitch::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335047)

<a id="sym-1375781"></a>

## UMaterialExpressionQualitySwitch::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Public/Materials/MaterialExpressionQualitySwitch.h, строка 41 · prototype

```
FSubstrateOperator * UMaterialExpressionQualitySwitch::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335048)

<a id="sym-1375782"></a>

## UMaterialExpressionQualitySwitch::GetEffectiveInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionQualitySwitch.h, строка 48 · prototype

```
FExpressionInput * UMaterialExpressionQualitySwitch::GetEffectiveInput(class FMaterialCompiler * Compiler)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335040)

<a id="sym-1375783"></a>

## UMaterialExpressionRayTracingQualitySwitch::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionRayTracingQualitySwitch.h, строка 29 · prototype

```
void UMaterialExpressionRayTracingQualitySwitch::Build(MIR::FEmitter & Em)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336349)

<a id="sym-1375784"></a>

## UMaterialExpressionRayTracingQualitySwitch::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionRayTracingQualitySwitch.h, строка 30 · prototype

```
int32 UMaterialExpressionRayTracingQualitySwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335582)

<a id="sym-1375785"></a>

## UMaterialExpressionRayTracingQualitySwitch::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionRayTracingQualitySwitch.h, строка 31 · prototype

```
void UMaterialExpressionRayTracingQualitySwitch::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335585)

<a id="sym-1375786"></a>

## UMaterialExpressionRayTracingQualitySwitch::IsResultMaterialAttributes

Source/Runtime/Engine/Public/Materials/MaterialExpressionRayTracingQualitySwitch.h, строка 32 · prototype

```
bool UMaterialExpressionRayTracingQualitySwitch::IsResultMaterialAttributes(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335583)

<a id="sym-1375787"></a>

## UMaterialExpressionRayTracingQualitySwitch::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Public/Materials/MaterialExpressionRayTracingQualitySwitch.h, строка 33 · prototype

```
FSubstrateOperator * UMaterialExpressionRayTracingQualitySwitch::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335584)

<a id="sym-1375788"></a>

## UMaterialExpressionRayTracingQualitySwitch::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionRayTracingQualitySwitch.h, строка 34 · prototype

```
EMaterialValueType UMaterialExpressionRayTracingQualitySwitch::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335586)

<a id="sym-1375789"></a>

## UMaterialExpressionRayTracingQualitySwitch::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionRayTracingQualitySwitch.h, строка 35 · function

```
EMaterialValueType UMaterialExpressionRayTracingQualitySwitch::GetOutputValueType(int32 OutputIndex)
```

AST · строки 35–35

```
35 Возвращает MCT_Unknown
```

<a id="sym-1375790"></a>

## UMaterialExpressionRecordTextureStreamingInfo::GetInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionRecordTextureStreamingInfo.h, строка 23 · prototype

```
FExpressionInput * UMaterialExpressionRecordTextureStreamingInfo::GetInput(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335993)

<a id="sym-1375791"></a>

## UMaterialExpressionRecordTextureStreamingInfo::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionRecordTextureStreamingInfo.h, строка 24 · prototype

```
EMaterialValueType UMaterialExpressionRecordTextureStreamingInfo::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335994)

<a id="sym-1375792"></a>

## UMaterialExpressionRecordTextureStreamingInfo::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionRecordTextureStreamingInfo.h, строка 25 · prototype

```
EMaterialValueType UMaterialExpressionRecordTextureStreamingInfo::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335995)

<a id="sym-1375793"></a>

## UMaterialExpressionRecordTextureStreamingInfo::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionRecordTextureStreamingInfo.h, строка 26 · prototype

```
void UMaterialExpressionRecordTextureStreamingInfo::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335996)

<a id="sym-1375794"></a>

## UMaterialExpressionRecordTextureStreamingInfo::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionRecordTextureStreamingInfo.h, строка 27 · prototype

```
void UMaterialExpressionRecordTextureStreamingInfo::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335997)

<a id="sym-1375795"></a>

## UMaterialExpressionRecordTextureStreamingInfo::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionRecordTextureStreamingInfo.h, строка 28 · prototype

```
int32 UMaterialExpressionRecordTextureStreamingInfo::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335998)

<a id="sym-1375796"></a>

## UMaterialExpressionReflectionCapturePassSwitch::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionReflectionCapturePassSwitch.h, строка 27 · prototype

```
void UMaterialExpressionReflectionCapturePassSwitch::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336082)

<a id="sym-1375797"></a>

## UMaterialExpressionReflectionCapturePassSwitch::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionReflectionCapturePassSwitch.h, строка 28 · prototype

```
int32 UMaterialExpressionReflectionCapturePassSwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335890)

<a id="sym-1375798"></a>

## UMaterialExpressionReflectionCapturePassSwitch::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionReflectionCapturePassSwitch.h, строка 29 · prototype

```
void UMaterialExpressionReflectionCapturePassSwitch::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335891)

<a id="sym-1375799"></a>

## UMaterialExpressionReflectionCapturePassSwitch::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionReflectionCapturePassSwitch.h, строка 30 · prototype

```
void UMaterialExpressionReflectionCapturePassSwitch::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335892)

<a id="sym-1375800"></a>

## UMaterialExpressionReflectionVectorWS::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionReflectionVectorWS.h, строка 29 · prototype

```
void UMaterialExpressionReflectionVectorWS::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336284)

<a id="sym-1375801"></a>

## UMaterialExpressionReflectionVectorWS::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionReflectionVectorWS.h, строка 30 · prototype

```
int32 UMaterialExpressionReflectionVectorWS::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334822)

<a id="sym-1375802"></a>

## UMaterialExpressionReflectionVectorWS::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionReflectionVectorWS.h, строка 31 · prototype

```
void UMaterialExpressionReflectionVectorWS::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334823)

<a id="sym-1375803"></a>

## UMaterialExpressionRequiredSamplersSwitch::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionRequiredSamplersSwitch.h, строка 32 · prototype

```
void UMaterialExpressionRequiredSamplersSwitch::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336074)

<a id="sym-1375804"></a>

## UMaterialExpressionRequiredSamplersSwitch::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionRequiredSamplersSwitch.h, строка 33 · prototype

```
int32 UMaterialExpressionRequiredSamplersSwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335098)

<a id="sym-1375805"></a>

## UMaterialExpressionRequiredSamplersSwitch::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionRequiredSamplersSwitch.h, строка 34 · prototype

```
void UMaterialExpressionRequiredSamplersSwitch::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335099)

<a id="sym-1375806"></a>

## UMaterialExpressionRequiredSamplersSwitch::IsInputConnectionRequired

Source/Runtime/Engine/Public/Materials/MaterialExpressionRequiredSamplersSwitch.h, строка 35 · prototype

```
bool UMaterialExpressionRequiredSamplersSwitch::IsInputConnectionRequired(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335100)

<a id="sym-1375807"></a>

## UMaterialExpressionRequiredSamplersSwitch::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionRequiredSamplersSwitch.h, строка 36 · prototype

```
FName UMaterialExpressionRequiredSamplersSwitch::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335101)

<a id="sym-1375808"></a>

## UMaterialExpressionRequiredSamplersSwitch::IsResultMaterialAttributes

Source/Runtime/Engine/Public/Materials/MaterialExpressionRequiredSamplersSwitch.h, строка 37 · prototype

```
bool UMaterialExpressionRequiredSamplersSwitch::IsResultMaterialAttributes(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335102)

<a id="sym-1375809"></a>

## UMaterialExpressionRequiredSamplersSwitch::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionRequiredSamplersSwitch.h, строка 38 · function

```
EMaterialValueType UMaterialExpressionRequiredSamplersSwitch::GetInputValueType(int32 InputIndex)
```

AST · строки 38–38

```
38 Возвращает MCT_Unknown
```

<a id="sym-1375810"></a>

## UMaterialExpressionRequiredSamplersSwitch::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionRequiredSamplersSwitch.h, строка 39 · function

```
EMaterialValueType UMaterialExpressionRequiredSamplersSwitch::GetOutputValueType(int32 OutputIndex)
```

AST · строки 39–39

```
39 Возвращает MCT_Unknown
```

<a id="sym-1375811"></a>

## UMaterialExpressionReroute::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionReroute.h, строка 25 · prototype

```
void UMaterialExpressionReroute::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336208)

<a id="sym-1375812"></a>

## UMaterialExpressionReroute::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionReroute.h, строка 26 · prototype

```
int32 UMaterialExpressionReroute::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335611)

<a id="sym-1375813"></a>

## UMaterialExpressionReroute::CompilePreview

Source/Runtime/Engine/Public/Materials/MaterialExpressionReroute.h, строка 27 · prototype

```
int32 UMaterialExpressionReroute::CompilePreview(FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335612)

<a id="sym-1375814"></a>

## UMaterialExpressionReroute::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionReroute.h, строка 28 · prototype

```
void UMaterialExpressionReroute::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335613)

<a id="sym-1375815"></a>

## UMaterialExpressionReroute::GetCreationDescription

Source/Runtime/Engine/Public/Materials/MaterialExpressionReroute.h, строка 30 · prototype

```
FText UMaterialExpressionReroute::GetCreationDescription() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335614)

<a id="sym-1375816"></a>

## UMaterialExpressionReroute::GetCreationName

Source/Runtime/Engine/Public/Materials/MaterialExpressionReroute.h, строка 31 · prototype

```
FText UMaterialExpressionReroute::GetCreationName() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335615)

<a id="sym-1375817"></a>

## UMaterialExpressionReroute::GetRerouteInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionReroute.h, строка 37 · prototype

```
bool UMaterialExpressionReroute::GetRerouteInput(FExpressionInput & OutInput) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335616)

Комментарий исходника

```
~ Begin UMaterialExpressionRerouteBase Interface
```

<a id="sym-1375818"></a>

## UMaterialExpressionRerouteBase::TraceInputsToRealExpression

Source/Runtime/Engine/Public/Materials/MaterialExpressionRerouteBase.h, строка 23 · prototype

```
UMaterialExpression * UMaterialExpressionRerouteBase::TraceInputsToRealExpression(int32 & OutputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335601)

Комментарий исходника

```
Trace through the graph to find the first non Reroute node connected to this input. If there is a loop for some reason, we will bail out and return nullptr.

@param OutputIndex The output index of the connection that was traced back.
@return The final traced material expression.
```

<a id="sym-1375819"></a>

## UMaterialExpressionRerouteBase::TraceInputsToRealInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionRerouteBase.h, строка 25 · prototype

```
FExpressionInput UMaterialExpressionRerouteBase::TraceInputsToRealInput() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335602)

<a id="sym-1375820"></a>

## UMaterialExpressionRerouteBase::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionRerouteBase.h, строка 29 · prototype

```
EMaterialValueType UMaterialExpressionRerouteBase::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335604)

<a id="sym-1375821"></a>

## UMaterialExpressionRerouteBase::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionRerouteBase.h, строка 30 · prototype

```
EMaterialValueType UMaterialExpressionRerouteBase::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335605)

<a id="sym-1375822"></a>

## UMaterialExpressionRerouteBase::IsResultMaterialAttributes

Source/Runtime/Engine/Public/Materials/MaterialExpressionRerouteBase.h, строка 31 · prototype

```
bool UMaterialExpressionRerouteBase::IsResultMaterialAttributes(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335607)

<a id="sym-1375823"></a>

## UMaterialExpressionRerouteBase::IsResultSubstrateMaterial

Source/Runtime/Engine/Public/Materials/MaterialExpressionRerouteBase.h, строка 32 · prototype

```
bool UMaterialExpressionRerouteBase::IsResultSubstrateMaterial(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335608)

<a id="sym-1375824"></a>

## UMaterialExpressionRerouteBase::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Public/Materials/MaterialExpressionRerouteBase.h, строка 33 · prototype

```
void UMaterialExpressionRerouteBase::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335609)

<a id="sym-1375825"></a>

## UMaterialExpressionRerouteBase::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Public/Materials/MaterialExpressionRerouteBase.h, строка 34 · prototype

```
FSubstrateOperator * UMaterialExpressionRerouteBase::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335610)

<a id="sym-1375826"></a>

## UMaterialExpressionRerouteBase::GetRerouteInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionRerouteBase.h, строка 44 · function

```
bool UMaterialExpressionRerouteBase::GetRerouteInput(FExpressionInput & OutInput) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-1375827"></a>

## UMaterialExpressionRerouteBase::ResolveRerouteTarget

Source/Runtime/Engine/Public/Materials/MaterialExpressionRerouteBase.h, строка 49 · prototype

```
UMaterialExpression * UMaterialExpressionRerouteBase::ResolveRerouteTarget(int32 OutputIndex,int32 & OutRealOutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335606)

Комментарий исходника

```
Resolve the reroute target expression with loop-detection guards. Returns nullptr if unconnected or a cycle is detected.
```

<a id="sym-1375828"></a>

## UMaterialExpressionRerouteBase::TraceInputsToRealExpressionInternal

Source/Runtime/Engine/Public/Materials/MaterialExpressionRerouteBase.h, строка 51 · prototype

```
FExpressionInput UMaterialExpressionRerouteBase::TraceInputsToRealExpressionInternal(TSet<FMaterialExpressionKey> & VisitedExpressions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335603)

<a id="sym-1375829"></a>

## UMaterialExpressionRgbToHsv::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionRgbToHsv.h, строка 19 · prototype

```
void UMaterialExpressionRgbToHsv::Build(MIR::FEmitter & Em)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336285)

<a id="sym-1375830"></a>

## UMaterialExpressionRgbToHsv::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionRgbToHsv.h, строка 20 · prototype

```
int32 UMaterialExpressionRgbToHsv::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335193)

<a id="sym-1375831"></a>

## UMaterialExpressionRgbToHsv::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionRgbToHsv.h, строка 21 · prototype

```
void UMaterialExpressionRgbToHsv::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335194)

<a id="sym-1375832"></a>

## UMaterialExpressionRgbToHsv::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionRgbToHsv.h, строка 22 · prototype

```
void UMaterialExpressionRgbToHsv::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335195)

<a id="sym-1375833"></a>

## UMaterialExpressionRgbToHsv::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionRgbToHsv.h, строка 23 · function

```
FText UMaterialExpressionRgbToHsv::GetKeywords() const
```

AST · строки 23–23

```
23 Возвращает FText::FromString(TEXT("rgbtohsv"))
```

<a id="sym-1375834"></a>

## UMaterialExpressionRotateAboutAxis::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionRotateAboutAxis.h, строка 37 · prototype

```
void UMaterialExpressionRotateAboutAxis::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336286)

<a id="sym-1375835"></a>

## UMaterialExpressionRotateAboutAxis::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionRotateAboutAxis.h, строка 38 · prototype

```
int32 UMaterialExpressionRotateAboutAxis::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335644)

<a id="sym-1375836"></a>

## UMaterialExpressionRotateAboutAxis::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionRotateAboutAxis.h, строка 39 · prototype

```
void UMaterialExpressionRotateAboutAxis::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335645)

<a id="sym-1375837"></a>

## UMaterialExpressionRotator::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionRotator.h, строка 38 · prototype

```
void UMaterialExpressionRotator::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336287)

<a id="sym-1375838"></a>

## UMaterialExpressionRotator::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionRotator.h, строка 39 · prototype

```
int32 UMaterialExpressionRotator::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334828)

<a id="sym-1375839"></a>

## UMaterialExpressionRotator::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionRotator.h, строка 40 · prototype

```
void UMaterialExpressionRotator::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334829)

<a id="sym-1375840"></a>

## UMaterialExpressionRotator::NeedsRealtimePreview

Source/Runtime/Engine/Public/Materials/MaterialExpressionRotator.h, строка 41 · function

```
bool UMaterialExpressionRotator::NeedsRealtimePreview()
```

AST · строки 41–41

```
41 Возвращает Time.Expression==NULL && Speed != 0.f
```

<a id="sym-1375841"></a>

## UMaterialExpressionRound::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionRound.h, строка 23 · prototype

```
void UMaterialExpressionRound::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336091)

<a id="sym-1375842"></a>

## UMaterialExpressionRound::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionRound.h, строка 24 · prototype

```
int32 UMaterialExpressionRound::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334947)

<a id="sym-1375843"></a>

## UMaterialExpressionRound::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionRound.h, строка 25 · prototype

```
EMaterialValueType UMaterialExpressionRound::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334948)

<a id="sym-1375844"></a>

## UMaterialExpressionRound::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionRound.h, строка 26 · prototype

```
void UMaterialExpressionRound::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334949)

<a id="sym-1375845"></a>

## UMaterialExpressionRound::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionRound.h, строка 27 · prototype

```
void UMaterialExpressionRound::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334950)

<a id="sym-1375846"></a>

## UMaterialExpressionRuntimeVirtualTextureCustomData::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureCustomData.h, строка 18 · prototype

```
int32 UMaterialExpressionRuntimeVirtualTextureCustomData::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334672)

<a id="sym-1375847"></a>

## UMaterialExpressionRuntimeVirtualTextureCustomData::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureCustomData.h, строка 19 · prototype

```
void UMaterialExpressionRuntimeVirtualTextureCustomData::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334673)

<a id="sym-1375848"></a>

## UMaterialExpressionRuntimeVirtualTextureOutput::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureOutput.h, строка 55 · prototype

```
int32 UMaterialExpressionRuntimeVirtualTextureOutput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334641)

Комментарий исходника

```
~ Begin UMaterialExpression Interface
```

<a id="sym-1375849"></a>

## UMaterialExpressionRuntimeVirtualTextureOutput::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureOutput.h, строка 56 · prototype

```
void UMaterialExpressionRuntimeVirtualTextureOutput::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334642)

<a id="sym-1375850"></a>

## UMaterialExpressionRuntimeVirtualTextureOutput::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureOutput.h, строка 57 · prototype

```
void UMaterialExpressionRuntimeVirtualTextureOutput::Build(MIR::FEmitter & Em)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336193)

<a id="sym-1375851"></a>

## UMaterialExpressionRuntimeVirtualTextureOutput::GetNumOutputs

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureOutput.h, строка 62 · prototype

```
int32 UMaterialExpressionRuntimeVirtualTextureOutput::GetNumOutputs() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334643)

Комментарий исходника

```
~ Begin UMaterialExpressionCustomOutput Interface
```

<a id="sym-1375852"></a>

## UMaterialExpressionRuntimeVirtualTextureOutput::GetFunctionName

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureOutput.h, строка 63 · prototype

```
FString UMaterialExpressionRuntimeVirtualTextureOutput::GetFunctionName() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334644)

<a id="sym-1375853"></a>

## UMaterialExpressionRuntimeVirtualTextureOutput::GetDisplayName

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureOutput.h, строка 64 · prototype

```
FString UMaterialExpressionRuntimeVirtualTextureOutput::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334645)

<a id="sym-1375854"></a>

## UMaterialExpressionRuntimeVirtualTextureReplace::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureReplace.h, строка 29 · prototype

```
int32 UMaterialExpressionRuntimeVirtualTextureReplace::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334669)

<a id="sym-1375855"></a>

## UMaterialExpressionRuntimeVirtualTextureReplace::IsResultMaterialAttributes

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureReplace.h, строка 30 · prototype

```
bool UMaterialExpressionRuntimeVirtualTextureReplace::IsResultMaterialAttributes(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334670)

<a id="sym-1375856"></a>

## UMaterialExpressionRuntimeVirtualTextureReplace::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureReplace.h, строка 31 · function

```
EMaterialValueType UMaterialExpressionRuntimeVirtualTextureReplace::GetInputValueType(int32 InputIndex)
```

AST · строки 31–31

```
31 Возвращает MCT_Unknown
```

<a id="sym-1375857"></a>

## UMaterialExpressionRuntimeVirtualTextureReplace::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureReplace.h, строка 32 · function

```
EMaterialValueType UMaterialExpressionRuntimeVirtualTextureReplace::GetOutputValueType(int32 OutputIndex)
```

AST · строки 32–32

```
32 Возвращает MCT_Unknown
```

<a id="sym-1375858"></a>

## UMaterialExpressionRuntimeVirtualTextureReplace::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureReplace.h, строка 33 · prototype

```
void UMaterialExpressionRuntimeVirtualTextureReplace::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334671)

<a id="sym-1375859"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::InitVirtualTextureDependentSettings

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSample.h, строка 165 · prototype

```
bool UMaterialExpressionRuntimeVirtualTextureSample::InitVirtualTextureDependentSettings()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334647)

Комментарий исходника

```
Init settings that affect shader compilation and need to match the current VirtualTexture
```

<a id="sym-1375860"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::GetSamplerSourceMode

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSample.h, строка 168 · prototype

```
ESamplerSourceMode UMaterialExpressionRuntimeVirtualTextureSample::GetSamplerSourceMode() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334648)

Комментарий исходника

```
Returns the sampler source mode for the respective TextureAddressMode value.
```

<a id="sym-1375861"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::InitOutputs

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSample.h, строка 172 · prototype

```
void UMaterialExpressionRuntimeVirtualTextureSample::InitOutputs()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334649)

Комментарий исходника

```
Initialize the output pins.
```

<a id="sym-1375862"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::GetReferencedTexture

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSample.h, строка 175 · prototype

```
UObject * UMaterialExpressionRuntimeVirtualTextureSample::GetReferencedTexture() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334650)

Комментарий исходника

```
~ Begin UMaterialExpression Interface
```

<a id="sym-1375863"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::CanReferenceTexture

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSample.h, строка 176 · function

```
bool UMaterialExpressionRuntimeVirtualTextureSample::CanReferenceTexture() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 176–176

```
176 Возвращает true
```

<a id="sym-1375864"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::PostLoad

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSample.h, строка 179 · prototype

```
void UMaterialExpressionRuntimeVirtualTextureSample::PostLoad()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334653)

<a id="sym-1375865"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::GetInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSample.h, строка 180 · prototype

```
FExpressionInput * UMaterialExpressionRuntimeVirtualTextureSample::GetInput(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334651)

<a id="sym-1375866"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSample.h, строка 181 · prototype

```
FName UMaterialExpressionRuntimeVirtualTextureSample::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334652)

<a id="sym-1375867"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSample.h, строка 182 · prototype

```
void UMaterialExpressionRuntimeVirtualTextureSample::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336192)

<a id="sym-1375868"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSample.h, строка 183 · prototype

```
int32 UMaterialExpressionRuntimeVirtualTextureSample::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334659)

<a id="sym-1375869"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSample.h, строка 184 · prototype

```
void UMaterialExpressionRuntimeVirtualTextureSample::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334660)

<a id="sym-1375870"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::CanEditChange

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSample.h, строка 185 · prototype

```
bool UMaterialExpressionRuntimeVirtualTextureSample::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334654)

<a id="sym-1375871"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::ValidateVirtualTextureParameters

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSample.h, строка 188 · prototype

```
bool UMaterialExpressionRuntimeVirtualTextureSample::ValidateVirtualTextureParameters(FString & OutError,bool & bOutIsVirtualTextureValid) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334657)

Комментарий исходника

```
Returns true if this material expression has a valid virtual texture object that matches the parameters of this expression.
```

<a id="sym-1375872"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::IsParameter

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSample.h, строка 191 · prototype

```
bool UMaterialExpressionRuntimeVirtualTextureSample::IsParameter() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334656)

Комментарий исходника

```
Returns true if this is a valid UMaterialExpressionRuntimeVirtualTextureSampleParameter.
```

<a id="sym-1375873"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::GetRVTUnpackProperties

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSample.h, строка 193 · prototype

```
bool UMaterialExpressionRuntimeVirtualTextureSample::GetRVTUnpackProperties(int32 OutputIndex,bool bIsVirtualTextureValid,FRuntimeVirtualTextureUnpackProperties & Output) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334658)

<a id="sym-1375874"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSample.h, строка 196 · prototype

```
void UMaterialExpressionRuntimeVirtualTextureSample::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334655)

<a id="sym-1375875"></a>

## UMaterialExpressionRuntimeVirtualTextureSampleParameter::SetParameterValue

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSampleParameter.h, строка 33 · prototype

```
bool UMaterialExpressionRuntimeVirtualTextureSampleParameter::SetParameterValue(FName InParameterName,URuntimeVirtualTexture * InValue,EMaterialExpressionSetParameterValueFlags Flags=EMaterialExpressionSetParameterValueFlags::None)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334663)

Комментарий исходника

```
If this is the named parameter from this material expression, then set its value.
```

<a id="sym-1375876"></a>

## UMaterialExpressionRuntimeVirtualTextureSampleParameter::CanRenameNode

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSampleParameter.h, строка 38 · function

```
bool UMaterialExpressionRuntimeVirtualTextureSampleParameter::CanRenameNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-1375877"></a>

## UMaterialExpressionRuntimeVirtualTextureSampleParameter::SetEditableName

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSampleParameter.h, строка 39 · prototype

```
void UMaterialExpressionRuntimeVirtualTextureSampleParameter::SetEditableName(const FString & NewName)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334664)

<a id="sym-1375878"></a>

## UMaterialExpressionRuntimeVirtualTextureSampleParameter::GetEditableName

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSampleParameter.h, строка 40 · prototype

```
FString UMaterialExpressionRuntimeVirtualTextureSampleParameter::GetEditableName() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334665)

<a id="sym-1375879"></a>

## UMaterialExpressionRuntimeVirtualTextureSampleParameter::HasAParameterName

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSampleParameter.h, строка 41 · function

```
bool UMaterialExpressionRuntimeVirtualTextureSampleParameter::HasAParameterName() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-1375880"></a>

## UMaterialExpressionRuntimeVirtualTextureSampleParameter::SetParameterName

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSampleParameter.h, строка 42 · function

```
void UMaterialExpressionRuntimeVirtualTextureSampleParameter::SetParameterName(const FName & Name)
```

Выполняет присваивание ParameterName из Name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в ParameterName значение Name
```

<a id="sym-1375881"></a>

## UMaterialExpressionRuntimeVirtualTextureSampleParameter::GetParameterName

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSampleParameter.h, строка 43 · function

```
FName UMaterialExpressionRuntimeVirtualTextureSampleParameter::GetParameterName() const
```

AST · строки 43–43

```
43 Возвращает ParameterName
```

<a id="sym-1375882"></a>

## UMaterialExpressionRuntimeVirtualTextureSampleParameter::ValidateParameterName

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSampleParameter.h, строка 44 · prototype

```
void UMaterialExpressionRuntimeVirtualTextureSampleParameter::ValidateParameterName(const bool bAllowDuplicateName)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334666)

<a id="sym-1375883"></a>

## UMaterialExpressionRuntimeVirtualTextureSampleParameter::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSampleParameter.h, строка 45 · prototype

```
void UMaterialExpressionRuntimeVirtualTextureSampleParameter::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334667)

<a id="sym-1375884"></a>

## UMaterialExpressionRuntimeVirtualTextureSampleParameter::MatchesSearchQuery

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSampleParameter.h, строка 46 · prototype

```
bool UMaterialExpressionRuntimeVirtualTextureSampleParameter::MatchesSearchQuery(const TCHAR * SearchQuery)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334668)

<a id="sym-1375885"></a>

## UMaterialExpressionRuntimeVirtualTextureSampleParameter::GetParameterValue

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSampleParameter.h, строка 47 · function

```
bool UMaterialExpressionRuntimeVirtualTextureSampleParameter::GetParameterValue(FMaterialParameterMetadata & OutMeta) const
```

AST · строки 47–55

```
49 Записывает в OutMeta.Value значение VirtualTexture
50 Записывает в OutMeta.Description значение Desc
51 Записывает в OutMeta.ExpressionGuid значение ExpressionGUID
52 Записывает в OutMeta.Group значение Group
53 Записывает в OutMeta.SortPriority значение SortPriority
54 Возвращает true
```

<a id="sym-1375886"></a>

## UMaterialExpressionRuntimeVirtualTextureSampleParameter::SetParameterValue

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSampleParameter.h, строка 56 · function

```
bool UMaterialExpressionRuntimeVirtualTextureSampleParameter::SetParameterValue(const FName & Name,const FMaterialParameterMetadata & Meta,EMaterialExpressionSetParameterValueFlags Flags)
```

AST · строки 56–71

```
58 Если (Meta.Value.Type == EMaterialParameterType::RuntimeVirtualTexture)
60   Если (SetParameterValue(Name, Meta.Value.RuntimeVirtualTexture, Flags))
62     Если (EnumHasAnyFlags(Flags, EMaterialExpressionSetParameterValueFlags::AssignGroupAndSortPriority))
64       Записывает в Group значение Meta.Group
65       Записывает в SortPriority значение Meta.SortPriority
67     Возвращает true
70 Возвращает false
```

<a id="sym-1375887"></a>

## UMaterialExpressionRuntimeVirtualTextureSampleParameter::GetParameterExpressionId

Source/Runtime/Engine/Public/Materials/MaterialExpressionRuntimeVirtualTextureSampleParameter.h, строка 73 · function

```
FGuid & UMaterialExpressionRuntimeVirtualTextureSampleParameter::GetParameterExpressionId()
```

Границы Ctags · строки 73–73

```
73 Возвращает ExpressionGUID
```

<a id="sym-1375888"></a>

## UMaterialExpressionSRGBColorToWorkingColorSpace::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionSRGBColorToWorkingColorSpace.h, строка 24 · prototype

```
void UMaterialExpressionSRGBColorToWorkingColorSpace::Build(MIR::FEmitter & Em)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336366)

<a id="sym-1375889"></a>

## UMaterialExpressionSRGBColorToWorkingColorSpace::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionSRGBColorToWorkingColorSpace.h, строка 25 · prototype

```
int32 UMaterialExpressionSRGBColorToWorkingColorSpace::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335161)

<a id="sym-1375890"></a>

## UMaterialExpressionSRGBColorToWorkingColorSpace::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionSRGBColorToWorkingColorSpace.h, строка 26 · prototype

```
void UMaterialExpressionSRGBColorToWorkingColorSpace::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335162)

<a id="sym-1375891"></a>

## UMaterialExpressionSRGBColorToWorkingColorSpace::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionSRGBColorToWorkingColorSpace.h, строка 27 · function

```
FText UMaterialExpressionSRGBColorToWorkingColorSpace::GetKeywords() const
```

AST · строки 27–27

```
27 Возвращает FText::FromString(TEXT("srgb workingcolorspace"))
```

<a id="sym-1375892"></a>

## UMaterialExpressionSamplePhysicsVectorField::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionSamplePhysicsField.h, строка 36 · prototype

```
FName UMaterialExpressionSamplePhysicsVectorField::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335691)

<a id="sym-1375893"></a>

## UMaterialExpressionSamplePhysicsVectorField::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionSamplePhysicsField.h, строка 37 · prototype

```
void UMaterialExpressionSamplePhysicsVectorField::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335692)

<a id="sym-1375894"></a>

## UMaterialExpressionSamplePhysicsVectorField::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionSamplePhysicsField.h, строка 38 · prototype

```
void UMaterialExpressionSamplePhysicsVectorField::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336356)

<a id="sym-1375895"></a>

## UMaterialExpressionSamplePhysicsVectorField::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionSamplePhysicsField.h, строка 39 · prototype

```
int32 UMaterialExpressionSamplePhysicsVectorField::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335693)

<a id="sym-1375896"></a>

## UMaterialExpressionSamplePhysicsVectorField::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionSamplePhysicsField.h, строка 40 · prototype

```
void UMaterialExpressionSamplePhysicsVectorField::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335694)

<a id="sym-1375897"></a>

## UMaterialExpressionEvalPhysicsVectorField::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionSamplePhysicsField.h, строка 55 · prototype

```
void UMaterialExpressionEvalPhysicsVectorField::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336359)

<a id="sym-1375898"></a>

## UMaterialExpressionEvalPhysicsVectorField::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionSamplePhysicsField.h, строка 56 · prototype

```
int32 UMaterialExpressionEvalPhysicsVectorField::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335695)

<a id="sym-1375899"></a>

## UMaterialExpressionEvalPhysicsVectorField::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionSamplePhysicsField.h, строка 57 · prototype

```
void UMaterialExpressionEvalPhysicsVectorField::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335696)

<a id="sym-1375900"></a>

## UMaterialExpressionSamplePhysicsScalarField::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionSamplePhysicsField.h, строка 82 · prototype

```
FName UMaterialExpressionSamplePhysicsScalarField::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335697)

<a id="sym-1375901"></a>

## UMaterialExpressionSamplePhysicsScalarField::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionSamplePhysicsField.h, строка 83 · prototype

```
void UMaterialExpressionSamplePhysicsScalarField::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335698)

<a id="sym-1375902"></a>

## UMaterialExpressionSamplePhysicsScalarField::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionSamplePhysicsField.h, строка 84 · prototype

```
void UMaterialExpressionSamplePhysicsScalarField::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336355)

<a id="sym-1375903"></a>

## UMaterialExpressionSamplePhysicsScalarField::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionSamplePhysicsField.h, строка 85 · prototype

```
int32 UMaterialExpressionSamplePhysicsScalarField::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335699)

<a id="sym-1375904"></a>

## UMaterialExpressionSamplePhysicsScalarField::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionSamplePhysicsField.h, строка 86 · prototype

```
void UMaterialExpressionSamplePhysicsScalarField::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335700)

<a id="sym-1375905"></a>

## UMaterialExpressionEvalPhysicsScalarField::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionSamplePhysicsField.h, строка 101 · prototype

```
void UMaterialExpressionEvalPhysicsScalarField::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336358)

<a id="sym-1375906"></a>

## UMaterialExpressionEvalPhysicsScalarField::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionSamplePhysicsField.h, строка 102 · prototype

```
int32 UMaterialExpressionEvalPhysicsScalarField::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335701)

<a id="sym-1375907"></a>

## UMaterialExpressionEvalPhysicsScalarField::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionSamplePhysicsField.h, строка 103 · prototype

```
void UMaterialExpressionEvalPhysicsScalarField::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335702)

<a id="sym-1375908"></a>

## UMaterialExpressionSamplePhysicsIntegerField::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionSamplePhysicsField.h, строка 128 · prototype

```
FName UMaterialExpressionSamplePhysicsIntegerField::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335703)

<a id="sym-1375909"></a>

## UMaterialExpressionSamplePhysicsIntegerField::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionSamplePhysicsField.h, строка 129 · prototype

```
void UMaterialExpressionSamplePhysicsIntegerField::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335704)

<a id="sym-1375910"></a>

## UMaterialExpressionSamplePhysicsIntegerField::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionSamplePhysicsField.h, строка 130 · prototype

```
void UMaterialExpressionSamplePhysicsIntegerField::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336354)

<a id="sym-1375911"></a>

## UMaterialExpressionSamplePhysicsIntegerField::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionSamplePhysicsField.h, строка 131 · prototype

```
int32 UMaterialExpressionSamplePhysicsIntegerField::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335705)

<a id="sym-1375912"></a>

## UMaterialExpressionSamplePhysicsIntegerField::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionSamplePhysicsField.h, строка 132 · prototype

```
void UMaterialExpressionSamplePhysicsIntegerField::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335706)

<a id="sym-1375913"></a>

## UMaterialExpressionEvalPhysicsIntegerField::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionSamplePhysicsField.h, строка 148 · prototype

```
void UMaterialExpressionEvalPhysicsIntegerField::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336357)

<a id="sym-1375914"></a>

## UMaterialExpressionEvalPhysicsIntegerField::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionSamplePhysicsField.h, строка 149 · prototype

```
int32 UMaterialExpressionEvalPhysicsIntegerField::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335707)

<a id="sym-1375915"></a>

## UMaterialExpressionEvalPhysicsIntegerField::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionSamplePhysicsField.h, строка 150 · prototype

```
void UMaterialExpressionEvalPhysicsIntegerField::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335708)

<a id="sym-1375916"></a>

## UMaterialExpressionSaturate::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionSaturate.h, строка 23 · prototype

```
void UMaterialExpressionSaturate::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336111)

<a id="sym-1375917"></a>

## UMaterialExpressionSaturate::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionSaturate.h, строка 24 · prototype

```
int32 UMaterialExpressionSaturate::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334794)

<a id="sym-1375918"></a>

## UMaterialExpressionSaturate::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionSaturate.h, строка 25 · prototype

```
void UMaterialExpressionSaturate::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334795)

<a id="sym-1375919"></a>

## UMaterialExpressionSaturate::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionSaturate.h, строка 26 · prototype

```
void UMaterialExpressionSaturate::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334796)

<a id="sym-1375920"></a>

## UMaterialExpressionScalarParameter::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionScalarParameter.h, строка 64 · prototype

```
void UMaterialExpressionScalarParameter::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335001)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1375921"></a>

## UMaterialExpressionScalarParameter::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionScalarParameter.h, строка 68 · prototype

```
void UMaterialExpressionScalarParameter::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336062)

Комментарий исходника

```
~ Begin UMaterialExpression Interface
```

<a id="sym-1375922"></a>

## UMaterialExpressionScalarParameter::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionScalarParameter.h, строка 69 · prototype

```
int32 UMaterialExpressionScalarParameter::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334996)

<a id="sym-1375923"></a>

## UMaterialExpressionScalarParameter::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionScalarParameter.h, строка 70 · prototype

```
void UMaterialExpressionScalarParameter::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334997)

<a id="sym-1375924"></a>

## UMaterialExpressionScalarParameter::GetParameterValue

Source/Runtime/Engine/Public/Materials/MaterialExpressionScalarParameter.h, строка 71 · prototype

```
bool UMaterialExpressionScalarParameter::GetParameterValue(FMaterialParameterMetadata & OutMeta) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334998)

<a id="sym-1375925"></a>

## UMaterialExpressionScalarParameter::SetParameterValue

Source/Runtime/Engine/Public/Materials/MaterialExpressionScalarParameter.h, строка 72 · prototype

```
bool UMaterialExpressionScalarParameter::SetParameterValue(const FName & Name,const FMaterialParameterMetadata & Meta,EMaterialExpressionSetParameterValueFlags Flags)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334999)

<a id="sym-1375926"></a>

## UMaterialExpressionScalarParameter::HasClassAndNameCollision

Source/Runtime/Engine/Public/Materials/MaterialExpressionScalarParameter.h, строка 73 · prototype

```
bool UMaterialExpressionScalarParameter::HasClassAndNameCollision(UMaterialExpression * OtherExpression) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335003)

<a id="sym-1375927"></a>

## UMaterialExpressionScalarParameter::ValidateParameterName

Source/Runtime/Engine/Public/Materials/MaterialExpressionScalarParameter.h, строка 74 · prototype

```
void UMaterialExpressionScalarParameter::ValidateParameterName(const bool bAllowDuplicateName)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335002)

<a id="sym-1375928"></a>

## UMaterialExpressionScalarParameter::SetParameterValue

Source/Runtime/Engine/Public/Materials/MaterialExpressionScalarParameter.h, строка 77 · prototype

```
bool UMaterialExpressionScalarParameter::SetParameterValue(FName InParameterName,float InValue,EMaterialExpressionSetParameterValueFlags Flags=EMaterialExpressionSetParameterValueFlags::None)
```

[Разбор связанной реализации](symbols-1335.md#sym-1335000)

<a id="sym-1375929"></a>

## UMaterialExpressionScalarParameter::IsUsedAsAtlasPosition

Source/Runtime/Engine/Public/Materials/MaterialExpressionScalarParameter.h, строка 81 · function

```
bool UMaterialExpressionScalarParameter::IsUsedAsAtlasPosition() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 81–81

```
81 Возвращает false
```

<a id="sym-1375930"></a>

## UMaterialExpressionSceneColor::PostLoad

Source/Runtime/Engine/Public/Materials/MaterialExpressionSceneColor.h, строка 50 · prototype

```
void UMaterialExpressionSceneColor::PostLoad()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335178)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1375931"></a>

## UMaterialExpressionSceneColor::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionSceneColor.h, строка 55 · prototype

```
void UMaterialExpressionSceneColor::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336150)

<a id="sym-1375932"></a>

## UMaterialExpressionSceneColor::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionSceneColor.h, строка 56 · prototype

```
int32 UMaterialExpressionSceneColor::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335179)

<a id="sym-1375933"></a>

## UMaterialExpressionSceneColor::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionSceneColor.h, строка 57 · prototype

```
void UMaterialExpressionSceneColor::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335180)

<a id="sym-1375934"></a>

## UMaterialExpressionSceneColor::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionSceneColor.h, строка 58 · prototype

```
FName UMaterialExpressionSceneColor::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335211)

<a id="sym-1375935"></a>

## UMaterialExpressionSceneDepth::PostLoad

Source/Runtime/Engine/Public/Materials/MaterialExpressionSceneDepth.h, строка 41 · prototype

```
void UMaterialExpressionSceneDepth::PostLoad()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335167)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1375936"></a>

## UMaterialExpressionSceneDepth::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionSceneDepth.h, строка 46 · prototype

```
void UMaterialExpressionSceneDepth::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336151)

<a id="sym-1375937"></a>

## UMaterialExpressionSceneDepth::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionSceneDepth.h, строка 47 · prototype

```
int32 UMaterialExpressionSceneDepth::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335168)

<a id="sym-1375938"></a>

## UMaterialExpressionSceneDepth::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionSceneDepth.h, строка 48 · prototype

```
void UMaterialExpressionSceneDepth::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335169)

<a id="sym-1375939"></a>

## UMaterialExpressionSceneDepth::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionSceneDepth.h, строка 49 · prototype

```
FName UMaterialExpressionSceneDepth::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335170)

<a id="sym-1375940"></a>

## UMaterialExpressionSceneDepthWithoutWater::UMaterialExpressionSceneDepthWithoutWater

Source/Runtime/Engine/Public/Materials/MaterialExpressionSceneDepthWithoutWater.h, строка 19 · prototype

```
UMaterialExpressionSceneDepthWithoutWater::UMaterialExpressionSceneDepthWithoutWater()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335909)

<a id="sym-1375941"></a>

## UMaterialExpressionSceneDepthWithoutWater::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionSceneDepthWithoutWater.h, строка 46 · prototype

```
void UMaterialExpressionSceneDepthWithoutWater::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336152)

<a id="sym-1375942"></a>

## UMaterialExpressionSceneDepthWithoutWater::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionSceneDepthWithoutWater.h, строка 47 · prototype

```
int32 UMaterialExpressionSceneDepthWithoutWater::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335910)

<a id="sym-1375943"></a>

## UMaterialExpressionSceneDepthWithoutWater::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionSceneDepthWithoutWater.h, строка 48 · prototype

```
void UMaterialExpressionSceneDepthWithoutWater::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335911)

<a id="sym-1375944"></a>

## UMaterialExpressionSceneDepthWithoutWater::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionSceneDepthWithoutWater.h, строка 49 · prototype

```
FName UMaterialExpressionSceneDepthWithoutWater::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335912)

<a id="sym-1375945"></a>

## UMaterialExpressionSceneTexelSize::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionSceneTexelSize.h, строка 20 · prototype

```
void UMaterialExpressionSceneTexelSize::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336225)

<a id="sym-1375946"></a>

## UMaterialExpressionSceneTexelSize::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionSceneTexelSize.h, строка 21 · prototype

```
int32 UMaterialExpressionSceneTexelSize::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335157)

<a id="sym-1375947"></a>

## UMaterialExpressionSceneTexelSize::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionSceneTexelSize.h, строка 22 · prototype

```
void UMaterialExpressionSceneTexelSize::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335158)

<a id="sym-1375948"></a>

## UMaterialExpressionSceneTexture::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionSceneTexture.h, строка 32 · prototype

```
void UMaterialExpressionSceneTexture::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336148)

<a id="sym-1375949"></a>

## UMaterialExpressionSceneTexture::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionSceneTexture.h, строка 33 · prototype

```
int32 UMaterialExpressionSceneTexture::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335172)

<a id="sym-1375950"></a>

## UMaterialExpressionSceneTexture::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionSceneTexture.h, строка 34 · prototype

```
void UMaterialExpressionSceneTexture::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335173)

<a id="sym-1375951"></a>

## UMaterialExpressionScreenPosition::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionScreenPosition.h, строка 19 · prototype

```
int32 UMaterialExpressionScreenPosition::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335148)

<a id="sym-1375952"></a>

## UMaterialExpressionScreenPosition::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionScreenPosition.h, строка 20 · prototype

```
void UMaterialExpressionScreenPosition::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335149)

<a id="sym-1375953"></a>

## UMaterialExpressionSetMaterialAttributes::PreEditChange

Source/Runtime/Engine/Public/Materials/MaterialExpressionSetMaterialAttributes.h, строка 30 · prototype

```
void UMaterialExpressionSetMaterialAttributes::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334907)

<a id="sym-1375954"></a>

## UMaterialExpressionSetMaterialAttributes::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionSetMaterialAttributes.h, строка 31 · prototype

```
void UMaterialExpressionSetMaterialAttributes::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334908)

<a id="sym-1375955"></a>

## UMaterialExpressionSetMaterialAttributes::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionSetMaterialAttributes.h, строка 37 · prototype

```
void UMaterialExpressionSetMaterialAttributes::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336256)

<a id="sym-1375956"></a>

## UMaterialExpressionSetMaterialAttributes::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionSetMaterialAttributes.h, строка 38 · prototype

```
int32 UMaterialExpressionSetMaterialAttributes::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334894)

<a id="sym-1375957"></a>

## UMaterialExpressionSetMaterialAttributes::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionSetMaterialAttributes.h, строка 39 · prototype

```
void UMaterialExpressionSetMaterialAttributes::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334895)

<a id="sym-1375958"></a>

## UMaterialExpressionSetMaterialAttributes::GetInputsView

Source/Runtime/Engine/Public/Materials/MaterialExpressionSetMaterialAttributes.h, строка 40 · prototype

```
TArrayView<FExpressionInput * > UMaterialExpressionSetMaterialAttributes::GetInputsView()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334896)

<a id="sym-1375959"></a>

## UMaterialExpressionSetMaterialAttributes::GetInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionSetMaterialAttributes.h, строка 41 · prototype

```
FExpressionInput * UMaterialExpressionSetMaterialAttributes::GetInput(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334897)

<a id="sym-1375960"></a>

## UMaterialExpressionSetMaterialAttributes::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionSetMaterialAttributes.h, строка 42 · prototype

```
FName UMaterialExpressionSetMaterialAttributes::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334898)

<a id="sym-1375961"></a>

## UMaterialExpressionSetMaterialAttributes::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionSetMaterialAttributes.h, строка 43 · prototype

```
EMaterialValueType UMaterialExpressionSetMaterialAttributes::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334899)

<a id="sym-1375962"></a>

## UMaterialExpressionSetMaterialAttributes::IsInputConnectionRequired

Source/Runtime/Engine/Public/Materials/MaterialExpressionSetMaterialAttributes.h, строка 44 · function

```
bool UMaterialExpressionSetMaterialAttributes::IsInputConnectionRequired(int32 InputIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-1375963"></a>

## UMaterialExpressionSetMaterialAttributes::IsResultMaterialAttributes

Source/Runtime/Engine/Public/Materials/MaterialExpressionSetMaterialAttributes.h, строка 45 · function

```
bool UMaterialExpressionSetMaterialAttributes::IsResultMaterialAttributes(int32 OutputIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-1375964"></a>

## UMaterialExpressionSetMaterialAttributes::CompilePreview

Source/Runtime/Engine/Public/Materials/MaterialExpressionSetMaterialAttributes.h, строка 46 · prototype

```
int32 UMaterialExpressionSetMaterialAttributes::CompilePreview(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334909)

<a id="sym-1375965"></a>

## UMaterialExpressionSetMaterialAttributes::CreateOrGetInputAttribute

Source/Runtime/Engine/Public/Materials/MaterialExpressionSetMaterialAttributes.h, строка 48 · prototype

```
int32 UMaterialExpressionSetMaterialAttributes::CreateOrGetInputAttribute(EMaterialProperty Attribute)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334900)

<a id="sym-1375966"></a>

## UMaterialExpressionSetMaterialAttributes::ConnectInputAttribute

Source/Runtime/Engine/Public/Materials/MaterialExpressionSetMaterialAttributes.h, строка 49 · prototype

```
bool UMaterialExpressionSetMaterialAttributes::ConnectInputAttribute(EMaterialProperty Attribute,UMaterialExpression * Expression,int32 OutputIndex=0)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334901)

<a id="sym-1375967"></a>

## UMaterialExpressionSetMaterialAttributes::GetSubstrateMaterialInputIndex

Source/Runtime/Engine/Public/Materials/MaterialExpressionSetMaterialAttributes.h, строка 50 · prototype

```
bool UMaterialExpressionSetMaterialAttributes::GetSubstrateMaterialInputIndex(int32 OutputIndex,int32 & InputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334902)

<a id="sym-1375968"></a>

## UMaterialExpressionSetMaterialAttributes::IsResultSubstrateMaterial

Source/Runtime/Engine/Public/Materials/MaterialExpressionSetMaterialAttributes.h, строка 51 · prototype

```
bool UMaterialExpressionSetMaterialAttributes::IsResultSubstrateMaterial(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334903)

<a id="sym-1375969"></a>

## UMaterialExpressionSetMaterialAttributes::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Public/Materials/MaterialExpressionSetMaterialAttributes.h, строка 52 · prototype

```
void UMaterialExpressionSetMaterialAttributes::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334904)

<a id="sym-1375970"></a>

## UMaterialExpressionSetMaterialAttributes::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Public/Materials/MaterialExpressionSetMaterialAttributes.h, строка 53 · prototype

```
FSubstrateOperator * UMaterialExpressionSetMaterialAttributes::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,UMaterialExpression * Parent,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334905)

<a id="sym-1375971"></a>

## UMaterialExpressionSetMaterialAttributes::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionSetMaterialAttributes.h, строка 54 · prototype

```
void UMaterialExpressionSetMaterialAttributes::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334906)

<a id="sym-1375972"></a>

## UMaterialExpressionSetMaterialAttributes::GetConnectedInputs

Source/Runtime/Engine/Public/Materials/MaterialExpressionSetMaterialAttributes.h, строка 56 · prototype

```
uint64 UMaterialExpressionSetMaterialAttributes::GetConnectedInputs() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334893)

<a id="sym-1375973"></a>

## UMaterialExpressionShaderStageSwitch::ShouldUsePixelShaderInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionShaderStageSwitch.h, строка 20 · function

```
bool UMaterialExpressionShaderStageSwitch::ShouldUsePixelShaderInput(EShaderFrequency InShaderFrequency)
```

AST · строки 20–24

```
23 Возвращает (InShaderFrequency == SF_Pixel || InShaderFrequency == SF_Compute)
```

<a id="sym-1375974"></a>

## UMaterialExpressionShaderStageSwitch::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionShaderStageSwitch.h, строка 34 · prototype

```
void UMaterialExpressionShaderStageSwitch::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336075)

<a id="sym-1375975"></a>

## UMaterialExpressionShaderStageSwitch::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionShaderStageSwitch.h, строка 35 · prototype

```
int32 UMaterialExpressionShaderStageSwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335574)

<a id="sym-1375976"></a>

## UMaterialExpressionShaderStageSwitch::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionShaderStageSwitch.h, строка 36 · prototype

```
void UMaterialExpressionShaderStageSwitch::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335575)

<a id="sym-1375977"></a>

## UMaterialExpressionShaderStageSwitch::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionShaderStageSwitch.h, строка 37 · prototype

```
void UMaterialExpressionShaderStageSwitch::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335576)

<a id="sym-1375978"></a>

## UMaterialExpressionShaderStageSwitch::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionShaderStageSwitch.h, строка 38 · function

```
FText UMaterialExpressionShaderStageSwitch::GetKeywords() const
```

AST · строки 38–38

```
38 Возвращает FText::FromString(TEXT("vertex pixel shader"))
```

<a id="sym-1375979"></a>

## CompileShadingModelBlendFunction

Source/Runtime/Engine/Public/Materials/MaterialExpressionShadingModel.h, строка 21 · prototype

```
int32 CompileShadingModelBlendFunction(FMaterialCompiler * Compiler,int32 A,int32 B,int32 Alpha)
```

Комментарий исходника

```
Compile a select "blend" between ShadingModels

@param Compiler				The compiler to add code to
@param A						Select A if Alpha is less than 0.5f
@param B						Select B if Alpha is greater or equal to 0.5f
@param Alpha					Bland factor [0..1]
@return						Index to a new code chunk
```

<a id="sym-1375980"></a>

## UMaterialExpressionShadingModel::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionShadingModel.h, строка 30 · prototype

```
void UMaterialExpressionShadingModel::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336155)

<a id="sym-1375981"></a>

## UMaterialExpressionShadingModel::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionShadingModel.h, строка 31 · prototype

```
int32 UMaterialExpressionShadingModel::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335858)

<a id="sym-1375982"></a>

## UMaterialExpressionShadingModel::CompilePreview

Source/Runtime/Engine/Public/Materials/MaterialExpressionShadingModel.h, строка 32 · prototype

```
int32 UMaterialExpressionShadingModel::CompilePreview(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335859)

<a id="sym-1375983"></a>

## UMaterialExpressionShadingModel::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionShadingModel.h, строка 33 · prototype

```
EMaterialValueType UMaterialExpressionShadingModel::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335861)

<a id="sym-1375984"></a>

## UMaterialExpressionShadingModel::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionShadingModel.h, строка 34 · prototype

```
void UMaterialExpressionShadingModel::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335860)

<a id="sym-1375985"></a>

## UMaterialExpressionShadingPathSwitch::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionShadingPathSwitch.h, строка 32 · prototype

```
void UMaterialExpressionShadingPathSwitch::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336076)

<a id="sym-1375986"></a>

## UMaterialExpressionShadingPathSwitch::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionShadingPathSwitch.h, строка 33 · prototype

```
int32 UMaterialExpressionShadingPathSwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335105)

<a id="sym-1375987"></a>

## UMaterialExpressionShadingPathSwitch::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionShadingPathSwitch.h, строка 34 · prototype

```
void UMaterialExpressionShadingPathSwitch::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335106)

<a id="sym-1375988"></a>

## UMaterialExpressionShadingPathSwitch::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionShadingPathSwitch.h, строка 36 · prototype

```
FName UMaterialExpressionShadingPathSwitch::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335107)

<a id="sym-1375989"></a>

## UMaterialExpressionShadingPathSwitch::IsInputConnectionRequired

Source/Runtime/Engine/Public/Materials/MaterialExpressionShadingPathSwitch.h, строка 37 · prototype

```
bool UMaterialExpressionShadingPathSwitch::IsInputConnectionRequired(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335108)

<a id="sym-1375990"></a>

## UMaterialExpressionShadingPathSwitch::IsResultMaterialAttributes

Source/Runtime/Engine/Public/Materials/MaterialExpressionShadingPathSwitch.h, строка 38 · prototype

```
bool UMaterialExpressionShadingPathSwitch::IsResultMaterialAttributes(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335109)

<a id="sym-1375991"></a>

## UMaterialExpressionShadingPathSwitch::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionShadingPathSwitch.h, строка 39 · function

```
EMaterialValueType UMaterialExpressionShadingPathSwitch::GetInputValueType(int32 InputIndex)
```

AST · строки 39–39

```
39 Возвращает MCT_Unknown
```

<a id="sym-1375992"></a>

## UMaterialExpressionShadingPathSwitch::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionShadingPathSwitch.h, строка 40 · function

```
EMaterialValueType UMaterialExpressionShadingPathSwitch::GetOutputValueType(int32 InputIndex)
```

AST · строки 40–40

```
40 Возвращает MCT_Unknown
```

<a id="sym-1375993"></a>

## UMaterialExpressionShadingPathSwitch::IsResultSubstrateMaterial

Source/Runtime/Engine/Public/Materials/MaterialExpressionShadingPathSwitch.h, строка 42 · prototype

```
bool UMaterialExpressionShadingPathSwitch::IsResultSubstrateMaterial(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335110)

<a id="sym-1375994"></a>

## UMaterialExpressionShadingPathSwitch::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Public/Materials/MaterialExpressionShadingPathSwitch.h, строка 43 · prototype

```
void UMaterialExpressionShadingPathSwitch::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335111)

<a id="sym-1375995"></a>

## UMaterialExpressionShadingPathSwitch::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Public/Materials/MaterialExpressionShadingPathSwitch.h, строка 44 · prototype

```
FSubstrateOperator * UMaterialExpressionShadingPathSwitch::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335112)

<a id="sym-1375996"></a>

## UMaterialExpressionShadingPathSwitch::GetShadingPathToCompile

Source/Runtime/Engine/Public/Materials/MaterialExpressionShadingPathSwitch.h, строка 50 · prototype

```
ERHIShadingPath::Type UMaterialExpressionShadingPathSwitch::GetShadingPathToCompile(EShaderPlatform ShaderPlatform,ERHIFeatureLevel::Type FeatureLevel,EMaterialQualityLevel::Type MaterialQualityLevel)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335103)

<a id="sym-1375997"></a>

## UMaterialExpressionShadingPathSwitch::GetEffectiveInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionShadingPathSwitch.h, строка 51 · prototype

```
FExpressionInput * UMaterialExpressionShadingPathSwitch::GetEffectiveInput(class FMaterialCompiler * Compiler)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335104)

<a id="sym-1375998"></a>

## UMaterialExpressionShadowReplace::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionShadowReplace.h, строка 27 · prototype

```
void UMaterialExpressionShadowReplace::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336083)

<a id="sym-1375999"></a>

## UMaterialExpressionShadowReplace::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionShadowReplace.h, строка 28 · prototype

```
int32 UMaterialExpressionShadowReplace::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335571)

<a id="sym-1376000"></a>

## UMaterialExpressionShadowReplace::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionShadowReplace.h, строка 29 · prototype

```
void UMaterialExpressionShadowReplace::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335572)

