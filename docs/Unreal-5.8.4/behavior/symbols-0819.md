# Записи 818001–819000

[По модулям](README.md) · [Предыдущий том](symbols-0818.md) · [Следующий том](symbols-0820.md)

<a id="sym-818001"></a>

## UTG_Expression_Material::GetCategory

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Material.h, строка 84 · function

```
FName UTG_Expression_Material::GetCategory() const
```

AST · строки 84–84

```
84 Возвращает TG_Category::Input
```

<a id="sym-818002"></a>

## UTG_Expression_Material::GetMaterial

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Material.h, строка 87 · function

```
TObjectPtr<UMaterialInterface> UTG_Expression_Material::GetMaterial() const
```

AST · строки 87–87

```
87 Возвращает MaterialCopy
```

<a id="sym-818003"></a>

## UTG_Expression_Material::GetRenderedAttributeId

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Material.h, строка 88 · prototype

```
UE_API EDrawMaterialAttributeTarget UTG_Expression_Material::GetRenderedAttributeId()
```

[Разбор связанной реализации](symbols-0818.md#sym-817170)

<a id="sym-818004"></a>

## UTG_Expression_Material::OnReferencedObjectPreSave

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Material.h, строка 92 · prototype

```
UE_API void UTG_Expression_Material::OnReferencedObjectPreSave(UObject * Object,FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817157)

<a id="sym-818005"></a>

## UTG_Expression_MaterialFunction::PostEditChangeProperty

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_MaterialFunction.h, строка 22 · prototype

```
UE_API void UTG_Expression_MaterialFunction::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0818.md#sym-817171)

<a id="sym-818006"></a>

## UTG_Expression_MaterialFunction::PostEditUndo

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_MaterialFunction.h, строка 23 · prototype

```
UE_API void UTG_Expression_MaterialFunction::PostEditUndo()
```

[Разбор связанной реализации](symbols-0818.md#sym-817172)

<a id="sym-818007"></a>

## UTG_Expression_MaterialFunction::SetMaterialFunction

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_MaterialFunction.h, строка 29 · prototype

```
UE_API void UTG_Expression_MaterialFunction::SetMaterialFunction(UMaterialFunctionInterface * InMaterialFunction)
```

[Разбор связанной реализации](symbols-0818.md#sym-817175)

<a id="sym-818008"></a>

## UTG_Expression_MaterialFunction::GetNumVirtualTextureWarmupFrames

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_MaterialFunction.h, строка 35 · function

```
int32 UTG_Expression_MaterialFunction::GetNumVirtualTextureWarmupFrames() const
```

AST · строки 35–35

```
35 Возвращает NumWarmupFrames
```

<a id="sym-818009"></a>

## UTG_Expression_MaterialFunction::CanHandleAsset

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_MaterialFunction.h, строка 37 · prototype

```
UE_API bool UTG_Expression_MaterialFunction::CanHandleAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-0818.md#sym-817176)

<a id="sym-818010"></a>

## UTG_Expression_MaterialFunction::SetAsset

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_MaterialFunction.h, строка 38 · prototype

```
UE_API void UTG_Expression_MaterialFunction::SetAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-0818.md#sym-817177)

<a id="sym-818011"></a>

## UTG_Expression_MaterialFunction::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_MaterialFunction.h, строка 40 · function

```
FText UTG_Expression_MaterialFunction::GetTooltipText() const
```

AST · строки 40–40

```
40 Возвращает FText::FromString(TEXT("Renders a material function output into a quad and makes it available for the texture graph."))
```

<a id="sym-818012"></a>

## UTG_Expression_MaterialFunction::Initialize

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_MaterialFunction.h, строка 43 · prototype

```
UE_API void UTG_Expression_MaterialFunction::Initialize()
```

[Разбор связанной реализации](symbols-0818.md#sym-817173)

<a id="sym-818013"></a>

## UTG_Expression_MaterialFunction::CreateMaterialReference

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_MaterialFunction.h, строка 45 · prototype

```
UE_API UMaterialInterface * UTG_Expression_MaterialFunction::CreateMaterialReference()
```

[Разбор связанной реализации](symbols-0818.md#sym-817181)

<a id="sym-818014"></a>

## UTG_Expression_MaterialFunction::GetMaterial

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_MaterialFunction.h, строка 47 · function

```
TObjectPtr<UMaterialInterface> UTG_Expression_MaterialFunction::GetMaterial() const
```

AST · строки 47–47

```
47 Возвращает ReferenceMaterial
```

<a id="sym-818015"></a>

## UTG_Expression_MaterialFunction::GetRenderedAttributeId

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_MaterialFunction.h, строка 48 · function

```
EDrawMaterialAttributeTarget UTG_Expression_MaterialFunction::GetRenderedAttributeId()
```

AST · строки 48–48

```
48 Возвращает EDrawMaterialAttributeTarget::Emissive
```

<a id="sym-818016"></a>

## UTG_Expression_MaterialFunction::SetMaterialFunctionInternal

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_MaterialFunction.h, строка 51 · prototype

```
UE_API void UTG_Expression_MaterialFunction::SetMaterialFunctionInternal(UMaterialFunctionInterface * InMaterialFunction)
```

[Разбор связанной реализации](symbols-0818.md#sym-817174)

<a id="sym-818017"></a>

## UTG_Expression_MaterialFunction::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_MaterialFunction.h, строка 55 · function

```
FTG_Name UTG_Expression_MaterialFunction::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "MaterialFunction". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает TEXT("MaterialFunction")
```

<a id="sym-818018"></a>

## UTG_Expression_MaterialFunction::CanRenameTitle

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_MaterialFunction.h, строка 56 · prototype

```
UE_API bool UTG_Expression_MaterialFunction::CanRenameTitle() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817178)

<a id="sym-818019"></a>

## UTG_Expression_MaterialFunction::GetCategory

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_MaterialFunction.h, строка 58 · function

```
FName UTG_Expression_MaterialFunction::GetCategory() const
```

AST · строки 58–58

```
58 Возвращает TG_Category::Input
```

<a id="sym-818020"></a>

## UTG_Expression_OutputSettings::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_OutputSettings.h, строка 20 · prototype

```
UTG_Expression_OutputSettings::TG_DECLARE_EXPRESSION(TG_Category::Input)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-818021"></a>

## UTG_Expression_OutputSettings::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_OutputSettings.h, строка 21 · prototype

```
UE_API void UTG_Expression_OutputSettings::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817182)

<a id="sym-818022"></a>

## UTG_Expression_OutputSettings::Validate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_OutputSettings.h, строка 23 · prototype

```
UE_API bool UTG_Expression_OutputSettings::Validate(MixUpdateCyclePtr Cycle)
```

[Разбор связанной реализации](symbols-0818.md#sym-817183)

<a id="sym-818023"></a>

## UTG_Expression_OutputSettings::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_OutputSettings.h, строка 38 · function

```
FTG_Name UTG_Expression_OutputSettings::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает TEXT("Settings")
```

<a id="sym-818024"></a>

## UTG_Expression_OutputSettings::SetTitleName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_OutputSettings.h, строка 39 · prototype

```
UE_API void UTG_Expression_OutputSettings::SetTitleName(FName NewName)
```

[Разбор связанной реализации](symbols-0818.md#sym-817184)

<a id="sym-818025"></a>

## UTG_Expression_OutputSettings::GetTitleName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_OutputSettings.h, строка 40 · prototype

```
UE_API FName UTG_Expression_OutputSettings::GetTitleName() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817185)

<a id="sym-818026"></a>

## UTG_Expression_OutputSettings::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_OutputSettings.h, строка 41 · function

```
FText UTG_Expression_OutputSettings::GetTooltipText() const
```

AST · строки 41–41

```
41 Возвращает FText::FromString(TEXT("Makes the settings for the output."))
```

<a id="sym-818027"></a>

## UTG_Expression_Scalar::TG_DECLARE_INPUT_PARAM_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Scalar.h, строка 17 · prototype

```
UTG_Expression_Scalar::TG_DECLARE_INPUT_PARAM_EXPRESSION(TG_Category::Input)
```

[Одноимённые определения макроса](macros.md#macro-1871)

<a id="sym-818028"></a>

## UTG_Expression_Scalar::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Scalar.h, строка 21 · prototype

```
UE_API void UTG_Expression_Scalar::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817186)

<a id="sym-818029"></a>

## UTG_Expression_Scalar::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Scalar.h, строка 31 · function

```
FTG_Name UTG_Expression_Scalar::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "Scalar". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает TEXT("Scalar")
```

<a id="sym-818030"></a>

## UTG_Expression_Scalar::SetTitleName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Scalar.h, строка 32 · prototype

```
UE_API void UTG_Expression_Scalar::SetTitleName(FName NewName)
```

[Разбор связанной реализации](symbols-0818.md#sym-817187)

<a id="sym-818031"></a>

## UTG_Expression_Scalar::GetTitleName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Scalar.h, строка 33 · prototype

```
UE_API FName UTG_Expression_Scalar::GetTitleName() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817188)

<a id="sym-818032"></a>

## UTG_Expression_Scalar::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Scalar.h, строка 34 · function

```
FText UTG_Expression_Scalar::GetTooltipText() const
```

AST · строки 34–34

```
34 Возвращает FText::FromString(TEXT("Makes a single floating point value available. It is automatically exposed as a graph input parameter."))
```

<a id="sym-818033"></a>

## UTG_Expression_String::TG_DECLARE_INPUT_PARAM_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_String.h, строка 15 · prototype

```
UTG_Expression_String::TG_DECLARE_INPUT_PARAM_EXPRESSION(TG_Category::Input)
```

[Одноимённые определения макроса](macros.md#macro-1871)

<a id="sym-818034"></a>

## UTG_Expression_String::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_String.h, строка 19 · prototype

```
UE_API void UTG_Expression_String::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817189)

<a id="sym-818035"></a>

## UTG_Expression_String::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_String.h, строка 29 · function

```
FTG_Name UTG_Expression_String::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "String". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает TEXT("String")
```

<a id="sym-818036"></a>

## UTG_Expression_String::SetTitleName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_String.h, строка 30 · prototype

```
UE_API void UTG_Expression_String::SetTitleName(FName NewName)
```

[Разбор связанной реализации](symbols-0818.md#sym-817190)

<a id="sym-818037"></a>

## UTG_Expression_String::GetTitleName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_String.h, строка 31 · prototype

```
UE_API FName UTG_Expression_String::GetTitleName() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817191)

<a id="sym-818038"></a>

## UTG_Expression_String::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_String.h, строка 32 · function

```
FText UTG_Expression_String::GetTooltipText() const
```

AST · строки 32–32

```
32 Возвращает FText::FromString(TEXT("String parameter that can be used as input in various places."))
```

<a id="sym-818039"></a>

## UTG_Expression_Texture::TG_DECLARE_INPUT_PARAM_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Texture.h, строка 19 · prototype

```
UTG_Expression_Texture::TG_DECLARE_INPUT_PARAM_EXPRESSION(TG_Category::Input)
```

[Одноимённые определения макроса](macros.md#macro-1871)

<a id="sym-818040"></a>

## UTG_Expression_Texture::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Texture.h, строка 23 · prototype

```
UE_API void UTG_Expression_Texture::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817192)

<a id="sym-818041"></a>

## UTG_Expression_Texture::Validate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Texture.h, строка 25 · prototype

```
UE_API bool UTG_Expression_Texture::Validate(MixUpdateCyclePtr Cycle)
```

[Разбор связанной реализации](symbols-0818.md#sym-817193)

<a id="sym-818042"></a>

## UTG_Expression_Texture::SetSourceInternal

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Texture.h, строка 26 · prototype

```
UE_API void UTG_Expression_Texture::SetSourceInternal()
```

[Разбор связанной реализации](symbols-0818.md#sym-817195)

<a id="sym-818043"></a>

## UTG_Expression_Texture::SetSource

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Texture.h, строка 41 · prototype

```
UE_API void UTG_Expression_Texture::SetSource(UTexture * InSource)
```

[Разбор связанной реализации](symbols-0818.md#sym-817194)

<a id="sym-818044"></a>

## UTG_Expression_Texture::SetTextureInternal

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Texture.h, строка 42 · prototype

```
UE_API void UTG_Expression_Texture::SetTextureInternal()
```

[Разбор связанной реализации](symbols-0818.md#sym-817197)

<a id="sym-818045"></a>

## UTG_Expression_Texture::SetTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Texture.h, строка 43 · prototype

```
UE_API void UTG_Expression_Texture::SetTexture(const FTG_Texture & InTexture)
```

[Разбор связанной реализации](symbols-0818.md#sym-817196)

<a id="sym-818046"></a>

## UTG_Expression_Texture::PostEditChangeProperty

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Texture.h, строка 46 · prototype

```
UE_API void UTG_Expression_Texture::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0818.md#sym-817198)

<a id="sym-818047"></a>

## UTG_Expression_Texture::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Texture.h, строка 49 · function

```
FTG_Name UTG_Expression_Texture::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "Texture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает TEXT("Texture")
```

<a id="sym-818048"></a>

## UTG_Expression_Texture::SetTitleName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Texture.h, строка 50 · prototype

```
UE_API void UTG_Expression_Texture::SetTitleName(FName NewName)
```

[Разбор связанной реализации](symbols-0818.md#sym-817199)

<a id="sym-818049"></a>

## UTG_Expression_Texture::GetTitleName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Texture.h, строка 51 · prototype

```
UE_API FName UTG_Expression_Texture::GetTitleName() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817200)

<a id="sym-818050"></a>

## UTG_Expression_Texture::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Texture.h, строка 52 · function

```
FText UTG_Expression_Texture::GetTooltipText() const
```

AST · строки 52–52

```
52 Возвращает FText::FromString(TEXT("Makes an existing texture asset available. It is automatically exposed as a graph input parameter."))
```

<a id="sym-818051"></a>

## UTG_Expression_Texture::IgnoreInputTextureOnUndo

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Texture.h, строка 53 · function

```
bool UTG_Expression_Texture::IgnoreInputTextureOnUndo() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-818052"></a>

## UTG_Expression_Texture::SetAsset

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Texture.h, строка 55 · prototype

```
UE_API void UTG_Expression_Texture::SetAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-0818.md#sym-817201)

<a id="sym-818053"></a>

## UTG_Expression_Texture::CanHandleAsset

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Texture.h, строка 56 · prototype

```
UE_API bool UTG_Expression_Texture::CanHandleAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-0818.md#sym-817202)

<a id="sym-818054"></a>

## UTG_Expression_TextureDescriptor::TG_DECLARE_INPUT_PARAM_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_TextureDescriptor.h, строка 15 · prototype

```
UTG_Expression_TextureDescriptor::TG_DECLARE_INPUT_PARAM_EXPRESSION(TG_Category::Input)
```

[Одноимённые определения макроса](macros.md#macro-1871)

<a id="sym-818055"></a>

## UTG_Expression_TextureDescriptor::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_TextureDescriptor.h, строка 19 · prototype

```
UE_API void UTG_Expression_TextureDescriptor::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817203)

<a id="sym-818056"></a>

## UTG_Expression_TextureDescriptor::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_TextureDescriptor.h, строка 41 · function

```
FTG_Name UTG_Expression_TextureDescriptor::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "Texture Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает TEXT("Texture Settings")
```

<a id="sym-818057"></a>

## UTG_Expression_TextureDescriptor::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_TextureDescriptor.h, строка 42 · function

```
FText UTG_Expression_TextureDescriptor::GetTooltipText() const
```

AST · строки 42–42

```
42 Возвращает FText::FromString(TEXT("Allows the user to customize texture settings like resolution, format etc."))
```

<a id="sym-818058"></a>

## UTG_Expression_TexturePath::TG_DECLARE_INPUT_PARAM_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_TexturePath.h, строка 19 · prototype

```
UTG_Expression_TexturePath::TG_DECLARE_INPUT_PARAM_EXPRESSION(TG_Category::Input)
```

[Одноимённые определения макроса](macros.md#macro-1871)

<a id="sym-818059"></a>

## UTG_Expression_TexturePath::BuildInputConstantSignature

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_TexturePath.h, строка 24 · prototype

```
UE_API FTG_SignaturePtr UTG_Expression_TexturePath::BuildInputConstantSignature() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817204)

Комментарий исходника

```
Special case for TexturePath Constant signature, we want to keep the Path Input connectable in that case
so do this in the override version of BuildInputConstantSignature()
```

<a id="sym-818060"></a>

## UTG_Expression_TexturePath::ValidateInputPath

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_TexturePath.h, строка 28 · prototype

```
UE_API bool UTG_Expression_TexturePath::ValidateInputPath(FString & ValidatedPath) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817205)

Комментарий исходника

```
Validate the input path, returning the actual path to use
empty if the input path is NOT valid
```

<a id="sym-818061"></a>

## UTG_Expression_TexturePath::ReportError

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_TexturePath.h, строка 30 · prototype

```
UE_API void UTG_Expression_TexturePath::ReportError(MixUpdateCyclePtr Cycle)
```

[Разбор связанной реализации](symbols-0818.md#sym-817209)

<a id="sym-818062"></a>

## UTG_Expression_TexturePath::LoadStaticImage

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_TexturePath.h, строка 31 · prototype

```
UE_API TiledBlobPtr UTG_Expression_TexturePath::LoadStaticImage(FTG_EvaluationContext * InContext,const FString & Filename,BufferDescriptor * DesiredDesc)
```

[Разбор связанной реализации](symbols-0818.md#sym-817206)

<a id="sym-818063"></a>

## UTG_Expression_TexturePath::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_TexturePath.h, строка 34 · prototype

```
UE_API void UTG_Expression_TexturePath::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817207)

<a id="sym-818064"></a>

## UTG_Expression_TexturePath::Validate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_TexturePath.h, строка 35 · prototype

```
UE_API bool UTG_Expression_TexturePath::Validate(MixUpdateCyclePtr Cycle)
```

[Разбор связанной реализации](symbols-0818.md#sym-817208)

<a id="sym-818065"></a>

## UTG_Expression_TexturePath::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_TexturePath.h, строка 47 · function

```
FTG_Name UTG_Expression_TexturePath::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "TexturePath". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает TEXT("TexturePath")
```

<a id="sym-818066"></a>

## UTG_Expression_TexturePath::SetTitleName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_TexturePath.h, строка 48 · prototype

```
UE_API void UTG_Expression_TexturePath::SetTitleName(FName NewName)
```

[Разбор связанной реализации](symbols-0818.md#sym-817210)

<a id="sym-818067"></a>

## UTG_Expression_TexturePath::GetTitleName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_TexturePath.h, строка 49 · prototype

```
UE_API FName UTG_Expression_TexturePath::GetTitleName() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817211)

<a id="sym-818068"></a>

## UTG_Expression_TexturePath::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_TexturePath.h, строка 50 · function

```
FText UTG_Expression_TexturePath::GetTooltipText() const
```

AST · строки 50–50

```
50 Возвращает FText::FromString(TEXT("Loads texture(s) from a path. If the path is a single file name then one texture is loaded. If it's a directory then all textures are loaded from that directory."))
```

<a id="sym-818069"></a>

## UTG_Expression_Vector::TG_DECLARE_INPUT_PARAM_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Vector.h, строка 17 · prototype

```
UTG_Expression_Vector::TG_DECLARE_INPUT_PARAM_EXPRESSION(TG_Category::Input)
```

[Одноимённые определения макроса](macros.md#macro-1871)

<a id="sym-818070"></a>

## UTG_Expression_Vector::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Vector.h, строка 21 · prototype

```
UE_API void UTG_Expression_Vector::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817212)

<a id="sym-818071"></a>

## UTG_Expression_Vector::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Vector.h, строка 31 · function

```
FTG_Name UTG_Expression_Vector::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "Vector". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает TEXT("Vector")
```

<a id="sym-818072"></a>

## UTG_Expression_Vector::SetTitleName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Vector.h, строка 32 · prototype

```
UE_API void UTG_Expression_Vector::SetTitleName(FName NewName)
```

[Разбор связанной реализации](symbols-0818.md#sym-817213)

<a id="sym-818073"></a>

## UTG_Expression_Vector::GetTitleName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Vector.h, строка 33 · prototype

```
UE_API FName UTG_Expression_Vector::GetTitleName() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817214)

<a id="sym-818074"></a>

## UTG_Expression_Vector::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Vector.h, строка 34 · function

```
FText UTG_Expression_Vector::GetTooltipText() const
```

AST · строки 34–34

```
34 Возвращает FText::FromString(TEXT("Makes an XYZ vector available. It is automatically exposed as a graph input parameter."))
```

<a id="sym-818075"></a>

## UTG_Expression_Blend::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Blend.h, строка 20 · prototype

```
UTG_Expression_Blend::TG_DECLARE_EXPRESSION(TG_Category::Maths)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-818076"></a>

## UTG_Expression_Blend::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Blend.h, строка 54 · function

```
FText UTG_Expression_Blend::GetTooltipText() const
```

AST · строки 54–54

```
54 Возвращает FText::FromString(TEXT("Combines two inputs based on a chosen blend type. The second input is multiplied with the Opacity, and if available the Mask as well, before applying the blend."))
```

<a id="sym-818077"></a>

## UTG_Expression_Clamp::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Clamp.h, строка 35 · function

```
FText UTG_Expression_Clamp::GetTooltipText() const
```

AST · строки 35–35

```
35 Возвращает FText::FromString(TEXT("Clamps the input to the given minimum and maximum values, Min \u2264 A \u2264 Max."))
```

<a id="sym-818078"></a>

## UTG_Expression_Clamp::GetCategory

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Clamp.h, строка 36 · function

```
FName UTG_Expression_Clamp::GetCategory() const
```

AST · строки 36–36

```
36 Возвращает TG_Category::Maths
```

<a id="sym-818079"></a>

## UTG_Expression_Clamp::GetEvaluateArgs

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Clamp.h, строка 39 · function

```
std::vector<FTG_Variant> UTG_Expression_Clamp::GetEvaluateArgs()
```

AST · строки 39–39

```
39 Возвращает std::vector<FTG_Variant>({ Input, MinValue, MaxValue })
```

<a id="sym-818080"></a>

## UTG_Expression_Clamp::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Clamp.h, строка 40 · prototype

```
UE_API float UTG_Expression_Clamp::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

[Разбор связанной реализации](symbols-0818.md#sym-817216)

<a id="sym-818081"></a>

## UTG_Expression_Clamp::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Clamp.h, строка 41 · prototype

```
UE_API FTG_Texture UTG_Expression_Clamp::EvaluateTexture(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817217)

<a id="sym-818082"></a>

## UTG_Expression_Clamp::ErrorCheckInputTextures

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Clamp.h, строка 42 · function

```
bool UTG_Expression_Clamp::ErrorCheckInputTextures() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-818083"></a>

## UTG_Expression_SmoothStep::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Clamp.h, строка 65 · function

```
FText UTG_Expression_SmoothStep::GetTooltipText() const
```

AST · строки 65–65

```
65 Возвращает FText::FromString(TEXT("Returns a smooth Hermite interpolation between 0 and 1, if x is in the range [min, max]."))
```

<a id="sym-818084"></a>

## UTG_Expression_SmoothStep::GetCategory

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Clamp.h, строка 66 · function

```
FName UTG_Expression_SmoothStep::GetCategory() const
```

AST · строки 66–66

```
66 Возвращает TG_Category::Maths
```

<a id="sym-818085"></a>

## UTG_Expression_SmoothStep::GetEvaluateArgs

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Clamp.h, строка 69 · function

```
std::vector<FTG_Variant> UTG_Expression_SmoothStep::GetEvaluateArgs()
```

AST · строки 69–69

```
69 Возвращает std::vector<FTG_Variant>({ Input, Min, Max})
```

<a id="sym-818086"></a>

## UTG_Expression_SmoothStep::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Clamp.h, строка 70 · prototype

```
UE_API float UTG_Expression_SmoothStep::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

[Разбор связанной реализации](symbols-0818.md#sym-817219)

<a id="sym-818087"></a>

## UTG_Expression_SmoothStep::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Clamp.h, строка 71 · prototype

```
UE_API FTG_Texture UTG_Expression_SmoothStep::EvaluateTexture(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817220)

<a id="sym-818088"></a>

## UTG_Expression_SmoothStep::ErrorCheckInputTextures

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Clamp.h, строка 72 · function

```
bool UTG_Expression_SmoothStep::ErrorCheckInputTextures() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 72–72

```
72 Возвращает false
```

<a id="sym-818089"></a>

## UTG_Expression_Min::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Clamp.h, строка 92 · function

```
FText UTG_Expression_Min::GetTooltipText() const
```

AST · строки 92–92

```
92 Возвращает FText::FromString(TEXT("Selects the minimum of the two inputs."))
```

<a id="sym-818090"></a>

## UTG_Expression_Min::GetCategory

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Clamp.h, строка 93 · function

```
FName UTG_Expression_Min::GetCategory() const
```

AST · строки 93–93

```
93 Возвращает TG_Category::Maths
```

<a id="sym-818091"></a>

## UTG_Expression_Min::GetEvaluateArgs

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Clamp.h, строка 96 · function

```
std::vector<FTG_Variant> UTG_Expression_Min::GetEvaluateArgs()
```

AST · строки 96–96

```
96 Возвращает std::vector<FTG_Variant>({ Input1, Input2 })
```

<a id="sym-818092"></a>

## UTG_Expression_Min::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Clamp.h, строка 97 · prototype

```
UE_API float UTG_Expression_Min::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

[Разбор связанной реализации](symbols-0818.md#sym-817221)

<a id="sym-818093"></a>

## UTG_Expression_Min::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Clamp.h, строка 98 · prototype

```
UE_API FTG_Texture UTG_Expression_Min::EvaluateTexture(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817222)

<a id="sym-818094"></a>

## UTG_Expression_Max::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Clamp.h, строка 118 · function

```
FText UTG_Expression_Max::GetTooltipText() const
```

AST · строки 118–118

```
118 Возвращает FText::FromString(TEXT("Selects the maximum of the two inputs."))
```

<a id="sym-818095"></a>

## UTG_Expression_Max::GetCategory

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Clamp.h, строка 119 · function

```
FName UTG_Expression_Max::GetCategory() const
```

AST · строки 119–119

```
119 Возвращает TG_Category::Maths
```

<a id="sym-818096"></a>

## UTG_Expression_Max::GetEvaluateArgs

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Clamp.h, строка 122 · function

```
std::vector<FTG_Variant> UTG_Expression_Max::GetEvaluateArgs()
```

AST · строки 122–122

```
122 Возвращает std::vector<FTG_Variant>({ Input1, Input2 })
```

<a id="sym-818097"></a>

## UTG_Expression_Max::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Clamp.h, строка 123 · prototype

```
UE_API float UTG_Expression_Max::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

[Разбор связанной реализации](symbols-0818.md#sym-817223)

<a id="sym-818098"></a>

## UTG_Expression_Max::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Clamp.h, строка 124 · prototype

```
UE_API FTG_Texture UTG_Expression_Max::EvaluateTexture(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817224)

<a id="sym-818099"></a>

## UTG_Expression_IfThenElse::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_IfThenElse.h, строка 48 · function

```
FText UTG_Expression_IfThenElse::GetTooltipText() const
```

AST · строки 48–48

```
48 Возвращает FText::FromString(TEXT("Compares input A with B and depending on the result selects either the Then input or the Else input."))
```

<a id="sym-818100"></a>

## UTG_Expression_IfThenElse::GetCategory

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_IfThenElse.h, строка 49 · function

```
FName UTG_Expression_IfThenElse::GetCategory() const
```

AST · строки 49–49

```
49 Возвращает TG_Category::Maths
```

<a id="sym-818101"></a>

## UTG_Expression_IfThenElse::GetEvaluateArgs

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_IfThenElse.h, строка 52 · function

```
std::vector<FTG_Variant> UTG_Expression_IfThenElse::GetEvaluateArgs()
```

AST · строки 52–52

```
52 Возвращает std::vector<FTG_Variant>({ LHS, RHS, Then, Else })
```

<a id="sym-818102"></a>

## UTG_Expression_IfThenElse::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_IfThenElse.h, строка 53 · prototype

```
UE_API float UTG_Expression_IfThenElse::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

[Разбор связанной реализации](symbols-0818.md#sym-817231)

<a id="sym-818103"></a>

## UTG_Expression_IfThenElse::EvaluateVector_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_IfThenElse.h, строка 54 · prototype

```
UE_API FVector4f UTG_Expression_IfThenElse::EvaluateVector_WithValue(FTG_EvaluationContext * InContext,const FVector4f * const Value,size_t Count)
```

[Разбор связанной реализации](symbols-0818.md#sym-817232)

<a id="sym-818104"></a>

## UTG_Expression_IfThenElse::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_IfThenElse.h, строка 55 · prototype

```
UE_API FTG_Texture UTG_Expression_IfThenElse::EvaluateTexture(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817233)

<a id="sym-818105"></a>

## UTG_Expression_Invert::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Invert.h, строка 24 · prototype

```
UTG_Expression_Invert::TG_DECLARE_EXPRESSION(TG_Category::Maths)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-818106"></a>

## UTG_Expression_Invert::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Invert.h, строка 25 · prototype

```
UE_API void UTG_Expression_Invert::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817234)

<a id="sym-818107"></a>

## UTG_Expression_Invert::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Invert.h, строка 48 · function

```
FText UTG_Expression_Invert::GetTooltipText() const
```

AST · строки 48–48

```
48 Возвращает FText::FromString(TEXT("Inverts the input, i.e. computes one minus the pixel value. Alpha is only inverted if the flag is checked."))
```

<a id="sym-818108"></a>

## UTG_Expression_Trigonometry::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 23 · prototype

```
UE_API float UTG_Expression_Trigonometry::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

[Разбор связанной реализации](symbols-0818.md#sym-817235)

<a id="sym-818109"></a>

## UTG_Expression_Trigonometry::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 24 · prototype

```
UE_API FTG_Texture UTG_Expression_Trigonometry::EvaluateTexture(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817236)

<a id="sym-818110"></a>

## UTG_Expression_Trigonometry::GetEvaluateArgs

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 25 · function

```
std::vector<FTG_Variant> UTG_Expression_Trigonometry::GetEvaluateArgs()
```

AST · строки 25–25

```
25 Возвращает std::vector<FTG_Variant>({ Angle })
```

<a id="sym-818111"></a>

## UTG_Expression_Trigonometry::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 36 · function

```
FText UTG_Expression_Trigonometry::GetTooltipText() const
```

AST · строки 36–36

```
36 Возвращает FText::FromString(TEXT("A variety of Trigonometric functions."))
```

<a id="sym-818112"></a>

## UTG_Expression_Trigonometry::GetCategory

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 37 · function

```
FName UTG_Expression_Trigonometry::GetCategory() const
```

AST · строки 37–37

```
37 Возвращает TG_Category::Maths
```

<a id="sym-818113"></a>

## UTG_Expression_OneInput::GetEvaluateArgs

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 49 · function

```
std::vector<FTG_Variant> UTG_Expression_OneInput::GetEvaluateArgs()
```

AST · строки 49–49

```
49 Возвращает std::vector<FTG_Variant>({ Input })
```

<a id="sym-818114"></a>

## UTG_Expression_OneInput::GetCategory

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 56 · function

```
FName UTG_Expression_OneInput::GetCategory() const
```

AST · строки 56–56

```
56 Возвращает TG_Category::Maths
```

<a id="sym-818115"></a>

## UTG_Expression_Abs::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 68 · prototype

```
UE_API float UTG_Expression_Abs::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

Реализация для этой записи пока не установлена.

<a id="sym-818116"></a>

## UTG_Expression_Abs::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 69 · prototype

```
UE_API FTG_Texture UTG_Expression_Abs::EvaluateTexture(FTG_EvaluationContext * InContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-818117"></a>

## UTG_Expression_Abs::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 72 · function

```
FText UTG_Expression_Abs::GetTooltipText() const
```

AST · строки 72–72

```
72 Возвращает FText::FromString(TEXT("Absolute value of a floating point number."))
```

<a id="sym-818118"></a>

## UTG_Expression_Sqrt::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 84 · prototype

```
UE_API float UTG_Expression_Sqrt::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

Реализация для этой записи пока не установлена.

<a id="sym-818119"></a>

## UTG_Expression_Sqrt::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 85 · prototype

```
UE_API FTG_Texture UTG_Expression_Sqrt::EvaluateTexture(FTG_EvaluationContext * InContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-818120"></a>

## UTG_Expression_Sqrt::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 88 · function

```
FText UTG_Expression_Sqrt::GetTooltipText() const
```

AST · строки 88–88

```
88 Возвращает FText::FromString(TEXT("Square root of a number."))
```

<a id="sym-818121"></a>

## UTG_Expression_Square::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 100 · prototype

```
UE_API float UTG_Expression_Square::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

Реализация для этой записи пока не установлена.

<a id="sym-818122"></a>

## UTG_Expression_Square::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 101 · prototype

```
UE_API FTG_Texture UTG_Expression_Square::EvaluateTexture(FTG_EvaluationContext * InContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-818123"></a>

## UTG_Expression_Square::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 104 · function

```
FText UTG_Expression_Square::GetTooltipText() const
```

AST · строки 104–104

```
104 Возвращает FText::FromString(TEXT("Square of a number."))
```

<a id="sym-818124"></a>

## UTG_Expression_Cube::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 116 · prototype

```
UE_API float UTG_Expression_Cube::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

Реализация для этой записи пока не установлена.

<a id="sym-818125"></a>

## UTG_Expression_Cube::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 117 · prototype

```
UE_API FTG_Texture UTG_Expression_Cube::EvaluateTexture(FTG_EvaluationContext * InContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-818126"></a>

## UTG_Expression_Cube::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 120 · function

```
FText UTG_Expression_Cube::GetTooltipText() const
```

AST · строки 120–120

```
120 Возвращает FText::FromString(TEXT("Cube of a number."))
```

<a id="sym-818127"></a>

## UTG_Expression_Cbrt::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 132 · prototype

```
UE_API float UTG_Expression_Cbrt::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

Реализация для этой записи пока не установлена.

<a id="sym-818128"></a>

## UTG_Expression_Cbrt::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 133 · prototype

```
UE_API FTG_Texture UTG_Expression_Cbrt::EvaluateTexture(FTG_EvaluationContext * InContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-818129"></a>

## UTG_Expression_Cbrt::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 136 · function

```
FText UTG_Expression_Cbrt::GetTooltipText() const
```

AST · строки 136–136

```
136 Возвращает FText::FromString(TEXT("Cubic root of a number."))
```

<a id="sym-818130"></a>

## UTG_Expression_Exp::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 148 · prototype

```
UE_API float UTG_Expression_Exp::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

Реализация для этой записи пока не установлена.

<a id="sym-818131"></a>

## UTG_Expression_Exp::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 149 · prototype

```
UE_API FTG_Texture UTG_Expression_Exp::EvaluateTexture(FTG_EvaluationContext * InContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-818132"></a>

## UTG_Expression_Exp::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 152 · function

```
FText UTG_Expression_Exp::GetTooltipText() const
```

AST · строки 152–152

```
152 Возвращает FText::FromString(TEXT("Base-e exponential function [Exp(Input)]."))
```

<a id="sym-818133"></a>

## UTG_Expression_Log2::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 164 · prototype

```
UE_API float UTG_Expression_Log2::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

Реализация для этой записи пока не установлена.

<a id="sym-818134"></a>

## UTG_Expression_Log2::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 165 · prototype

```
UE_API FTG_Texture UTG_Expression_Log2::EvaluateTexture(FTG_EvaluationContext * InContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-818135"></a>

## UTG_Expression_Log2::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 168 · function

```
FText UTG_Expression_Log2::GetTooltipText() const
```

AST · строки 168–168

```
168 Возвращает FText::FromString(TEXT("Log base-2 of input [Log2(Input)]."))
```

<a id="sym-818136"></a>

## UTG_Expression_Log10::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 180 · prototype

```
UE_API float UTG_Expression_Log10::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

Реализация для этой записи пока не установлена.

<a id="sym-818137"></a>

## UTG_Expression_Log10::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 181 · prototype

```
UE_API FTG_Texture UTG_Expression_Log10::EvaluateTexture(FTG_EvaluationContext * InContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-818138"></a>

## UTG_Expression_Log10::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 184 · function

```
FText UTG_Expression_Log10::GetTooltipText() const
```

AST · строки 184–184

```
184 Возвращает FText::FromString(TEXT("Log base-10 of input [Log10(Input)]."))
```

<a id="sym-818139"></a>

## UTG_Expression_Log::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 196 · prototype

```
UE_API float UTG_Expression_Log::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

Реализация для этой записи пока не установлена.

<a id="sym-818140"></a>

## UTG_Expression_Log::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 197 · prototype

```
UE_API FTG_Texture UTG_Expression_Log::EvaluateTexture(FTG_EvaluationContext * InContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-818141"></a>

## UTG_Expression_Log::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 200 · function

```
FText UTG_Expression_Log::GetTooltipText() const
```

AST · строки 200–200

```
200 Возвращает FText::FromString(TEXT("Log natural (Log base-e) of input [Log(Input)]."))
```

<a id="sym-818142"></a>

## UTG_Expression_Floor::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 212 · prototype

```
UE_API float UTG_Expression_Floor::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

Реализация для этой записи пока не установлена.

<a id="sym-818143"></a>

## UTG_Expression_Floor::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 213 · prototype

```
UE_API FTG_Texture UTG_Expression_Floor::EvaluateTexture(FTG_EvaluationContext * InContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-818144"></a>

## UTG_Expression_Floor::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 216 · function

```
FText UTG_Expression_Floor::GetTooltipText() const
```

AST · строки 216–216

```
216 Возвращает FText::FromString(TEXT("Floor of a number."))
```

<a id="sym-818145"></a>

## UTG_Expression_Ceil::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 228 · prototype

```
UE_API float UTG_Expression_Ceil::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

Реализация для этой записи пока не установлена.

<a id="sym-818146"></a>

## UTG_Expression_Ceil::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 229 · prototype

```
UE_API FTG_Texture UTG_Expression_Ceil::EvaluateTexture(FTG_EvaluationContext * InContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-818147"></a>

## UTG_Expression_Ceil::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 232 · function

```
FText UTG_Expression_Ceil::GetTooltipText() const
```

AST · строки 232–232

```
232 Возвращает FText::FromString(TEXT("Ceiling of a number."))
```

<a id="sym-818148"></a>

## UTG_Expression_Round::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 244 · prototype

```
UE_API float UTG_Expression_Round::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

Реализация для этой записи пока не установлена.

<a id="sym-818149"></a>

## UTG_Expression_Round::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 245 · prototype

```
UE_API FTG_Texture UTG_Expression_Round::EvaluateTexture(FTG_EvaluationContext * InContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-818150"></a>

## UTG_Expression_Round::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_OneInput.h, строка 248 · function

```
FText UTG_Expression_Round::GetTooltipText() const
```

AST · строки 248–248

```
248 Возвращает FText::FromString(TEXT("Round a number."))
```

<a id="sym-818151"></a>

## UTG_Expression_MAD::GetCategory

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_ThreeInputs.h, строка 35 · function

```
FName UTG_Expression_MAD::GetCategory() const
```

AST · строки 35–35

```
35 Возвращает TG_Category::Maths
```

<a id="sym-818152"></a>

## UTG_Expression_MAD::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_ThreeInputs.h, строка 36 · function

```
FTG_Name UTG_Expression_MAD::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "MultiplyAdd". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает TEXT("MultiplyAdd")
```

<a id="sym-818153"></a>

## UTG_Expression_MAD::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_ThreeInputs.h, строка 37 · function

```
FText UTG_Expression_MAD::GetTooltipText() const
```

AST · строки 37–37

```
37 Возвращает FText::FromString(TEXT("Multiplies the first two inputs and then adds the third input, A \u2192 B \u002b C."))
```

<a id="sym-818154"></a>

## UTG_Expression_MAD::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_ThreeInputs.h, строка 40 · prototype

```
UE_API float UTG_Expression_MAD::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

[Разбор связанной реализации](symbols-0818.md#sym-817251)

<a id="sym-818155"></a>

## UTG_Expression_MAD::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_ThreeInputs.h, строка 41 · prototype

```
UE_API FTG_Texture UTG_Expression_MAD::EvaluateTexture(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817252)

<a id="sym-818156"></a>

## UTG_Expression_MAD::GetEvaluateArgs

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_ThreeInputs.h, строка 42 · function

```
std::vector<FTG_Variant> UTG_Expression_MAD::GetEvaluateArgs()
```

AST · строки 42–42

```
42 Возвращает std::vector<FTG_Variant>({ Input1, Input2, Input3 })
```

<a id="sym-818157"></a>

## UTG_Expression_Lerp::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_ThreeInputs.h, строка 67 · function

```
FText UTG_Expression_Lerp::GetTooltipText() const
```

AST · строки 67–67

```
67 Возвращает FText::FromString(TEXT("Calculates Lerp(X, Y, S)."))
```

<a id="sym-818158"></a>

## UTG_Expression_Lerp::GetCategory

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_ThreeInputs.h, строка 68 · function

```
FName UTG_Expression_Lerp::GetCategory() const
```

AST · строки 68–68

```
68 Возвращает TG_Category::Maths
```

<a id="sym-818159"></a>

## UTG_Expression_Lerp::GetEvaluateArgs

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_ThreeInputs.h, строка 71 · function

```
std::vector<FTG_Variant> UTG_Expression_Lerp::GetEvaluateArgs()
```

AST · строки 71–71

```
71 Возвращает std::vector<FTG_Variant>({ Input1, Input2, LerpValue })
```

<a id="sym-818160"></a>

## UTG_Expression_Lerp::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_ThreeInputs.h, строка 72 · prototype

```
UE_API float UTG_Expression_Lerp::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

[Разбор связанной реализации](symbols-0818.md#sym-817253)

<a id="sym-818161"></a>

## UTG_Expression_Lerp::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_ThreeInputs.h, строка 73 · prototype

```
UE_API FTG_Texture UTG_Expression_Lerp::EvaluateTexture(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817254)

<a id="sym-818162"></a>

## UTG_Expression_BasicMath_Op::GetCategory

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 30 · function

```
FName UTG_Expression_BasicMath_Op::GetCategory() const
```

AST · строки 30–30

```
30 Возвращает TG_Category::Maths
```

<a id="sym-818163"></a>

## UTG_Expression_BasicMath_Op::GetEvaluateArgs

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 33 · function

```
std::vector<FTG_Variant> UTG_Expression_BasicMath_Op::GetEvaluateArgs()
```

AST · строки 33–33

```
33 Возвращает std::vector<FTG_Variant>({ Input1, Input2 })
```

<a id="sym-818164"></a>

## UTG_Expression_Multiply::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 45 · function

```
FText UTG_Expression_Multiply::GetTooltipText() const
```

AST · строки 45–45

```
45 Возвращает FText::FromString(TEXT("Multiplies the two inputs, A \u2192 B."))
```

<a id="sym-818165"></a>

## UTG_Expression_Multiply::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 48 · prototype

```
UE_API float UTG_Expression_Multiply::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

[Разбор связанной реализации](symbols-0818.md#sym-817256)

<a id="sym-818166"></a>

## UTG_Expression_Multiply::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 49 · prototype

```
UE_API FTG_Texture UTG_Expression_Multiply::EvaluateTexture(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817257)

<a id="sym-818167"></a>

## UTG_Expression_Divide::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 61 · function

```
FText UTG_Expression_Divide::GetTooltipText() const
```

AST · строки 61–61

```
61 Возвращает FText::FromString(TEXT("Divides the two inputs, A \u00f7 B."))
```

<a id="sym-818168"></a>

## UTG_Expression_Divide::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 64 · prototype

```
UE_API float UTG_Expression_Divide::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

[Разбор связанной реализации](symbols-0818.md#sym-817258)

<a id="sym-818169"></a>

## UTG_Expression_Divide::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 65 · prototype

```
UE_API FTG_Texture UTG_Expression_Divide::EvaluateTexture(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817259)

<a id="sym-818170"></a>

## UTG_Expression_Add::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 77 · function

```
FText UTG_Expression_Add::GetTooltipText() const
```

AST · строки 77–77

```
77 Возвращает FText::FromString(TEXT("Adds up the two inputs, A \u002b B."))
```

<a id="sym-818171"></a>

## UTG_Expression_Add::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 80 · prototype

```
UE_API float UTG_Expression_Add::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

[Разбор связанной реализации](symbols-0818.md#sym-817260)

<a id="sym-818172"></a>

## UTG_Expression_Add::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 81 · prototype

```
UE_API FTG_Texture UTG_Expression_Add::EvaluateTexture(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817261)

<a id="sym-818173"></a>

## UTG_Expression_Subtract::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 93 · function

```
FText UTG_Expression_Subtract::GetTooltipText() const
```

AST · строки 93–93

```
93 Возвращает FText::FromString(TEXT("Subtracts the two inputs, A \u2212 B."))
```

<a id="sym-818174"></a>

## UTG_Expression_Subtract::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 96 · prototype

```
UE_API float UTG_Expression_Subtract::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

[Разбор связанной реализации](symbols-0818.md#sym-817262)

<a id="sym-818175"></a>

## UTG_Expression_Subtract::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 97 · prototype

```
UE_API FTG_Texture UTG_Expression_Subtract::EvaluateTexture(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817263)

<a id="sym-818176"></a>

## UTG_Expression_Dot::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 109 · function

```
FText UTG_Expression_Dot::GetTooltipText() const
```

AST · строки 109–109

```
109 Возвращает FText::FromString(TEXT("Dot product of inputs. A <dot> B."))
```

<a id="sym-818177"></a>

## UTG_Expression_Dot::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 112 · prototype

```
UE_API float UTG_Expression_Dot::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

[Разбор связанной реализации](symbols-0818.md#sym-817264)

<a id="sym-818178"></a>

## UTG_Expression_Dot::EvaluateVector_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 113 · prototype

```
UE_API FVector4f UTG_Expression_Dot::EvaluateVector_WithValue(FTG_EvaluationContext * InContext,const FVector4f * const Value,size_t Count)
```

[Разбор связанной реализации](symbols-0818.md#sym-817265)

<a id="sym-818179"></a>

## UTG_Expression_Dot::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 114 · prototype

```
UE_API FTG_Texture UTG_Expression_Dot::EvaluateTexture(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817266)

<a id="sym-818180"></a>

## UTG_Expression_Dot::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 116 · prototype

```
UE_API void UTG_Expression_Dot::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817268)

<a id="sym-818181"></a>

## UTG_Expression_Dot::EvalExpressionCommonOutputVariantType

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 118 · prototype

```
UE_API FTG_Variant::EType UTG_Expression_Dot::EvalExpressionCommonOutputVariantType() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817267)

<a id="sym-818182"></a>

## UTG_Expression_Cross::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 130 · function

```
FText UTG_Expression_Cross::GetTooltipText() const
```

AST · строки 130–130

```
130 Возвращает FText::FromString(TEXT("Cross product of inputs. A <cross> B."))
```

<a id="sym-818183"></a>

## UTG_Expression_Cross::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 133 · prototype

```
UE_API float UTG_Expression_Cross::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

[Разбор связанной реализации](symbols-0818.md#sym-817269)

<a id="sym-818184"></a>

## UTG_Expression_Cross::EvaluateVector_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 134 · prototype

```
UE_API FVector4f UTG_Expression_Cross::EvaluateVector_WithValue(FTG_EvaluationContext * InContext,const FVector4f * const Value,size_t Count)
```

[Разбор связанной реализации](symbols-0818.md#sym-817270)

<a id="sym-818185"></a>

## UTG_Expression_Cross::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 135 · prototype

```
UE_API FTG_Texture UTG_Expression_Cross::EvaluateTexture(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817271)

<a id="sym-818186"></a>

## UTG_Expression_Step::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 147 · function

```
FText UTG_Expression_Step::GetTooltipText() const
```

AST · строки 147–147

```
147 Возвращает FText::FromString(TEXT("step(y, x) returns 1 if the x parameter is greater than or equal to the y parameter; otherwise, 0."))
```

<a id="sym-818187"></a>

## UTG_Expression_Step::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 150 · prototype

```
UE_API float UTG_Expression_Step::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

[Разбор связанной реализации](symbols-0818.md#sym-817272)

<a id="sym-818188"></a>

## UTG_Expression_Step::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 151 · prototype

```
UE_API FTG_Texture UTG_Expression_Step::EvaluateTexture(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817273)

<a id="sym-818189"></a>

## UTG_Expression_Pow::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 171 · function

```
FText UTG_Expression_Pow::GetTooltipText() const
```

AST · строки 171–171

```
171 Возвращает FText::FromString(TEXT("Calculates Pow(Base, Exponent)."))
```

<a id="sym-818190"></a>

## UTG_Expression_Pow::GetCategory

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 172 · function

```
FName UTG_Expression_Pow::GetCategory() const
```

AST · строки 172–172

```
172 Возвращает TG_Category::Maths
```

<a id="sym-818191"></a>

## UTG_Expression_Pow::GetEvaluateArgs

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 175 · function

```
std::vector<FTG_Variant> UTG_Expression_Pow::GetEvaluateArgs()
```

AST · строки 175–175

```
175 Возвращает std::vector<FTG_Variant>({ Base, Exponent })
```

<a id="sym-818192"></a>

## UTG_Expression_Pow::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 176 · prototype

```
UE_API float UTG_Expression_Pow::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

[Разбор связанной реализации](symbols-0818.md#sym-817274)

<a id="sym-818193"></a>

## UTG_Expression_Pow::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Maths/TG_Expression_Maths_TwoInputs.h, строка 177 · prototype

```
UE_API FTG_Texture UTG_Expression_Pow::EvaluateTexture(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817275)

<a id="sym-818194"></a>

## UTG_Expression_Output::TG_DECLARE_VARIANT_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Output/TG_Expression_Output.h, строка 21 · prototype

```
UTG_Expression_Output::TG_DECLARE_VARIANT_EXPRESSION(TG_Category::Output)
```

[Одноимённые определения макроса](macros.md#macro-1872)

<a id="sym-818195"></a>

## UTG_Expression_Output::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Output/TG_Expression_Output.h, строка 22 · prototype

```
UE_API void UTG_Expression_Output::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817276)

<a id="sym-818196"></a>

## UTG_Expression_Output::Validate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Output/TG_Expression_Output.h, строка 24 · prototype

```
UE_API bool UTG_Expression_Output::Validate(MixUpdateCyclePtr Cycle)
```

[Разбор связанной реализации](symbols-0818.md#sym-817277)

<a id="sym-818197"></a>

## UTG_Expression_Output::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Output/TG_Expression_Output.h, строка 41 · function

```
FTG_Name UTG_Expression_Output::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "Output". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает TEXT("Output")
```

<a id="sym-818198"></a>

## UTG_Expression_Output::SetTitleName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Output/TG_Expression_Output.h, строка 42 · prototype

```
UE_API void UTG_Expression_Output::SetTitleName(FName NewName)
```

[Разбор связанной реализации](symbols-0818.md#sym-817278)

<a id="sym-818199"></a>

## UTG_Expression_Output::GetTitleName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Output/TG_Expression_Output.h, строка 43 · prototype

```
UE_API FName UTG_Expression_Output::GetTitleName() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817279)

<a id="sym-818200"></a>

## UTG_Expression_Output::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Output/TG_Expression_Output.h, строка 44 · function

```
FText UTG_Expression_Output::GetTooltipText() const
```

AST · строки 44–44

```
44 Возвращает FText::FromString(TEXT("Uses the node input as a graph output. It can be exported as a texture asset and is automatically exposed as a graph output parameter. "))
```

<a id="sym-818201"></a>

## UTG_Expression_Output::ShouldShowSettings

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Output/TG_Expression_Output.h, строка 45 · function

```
bool UTG_Expression_Output::ShouldShowSettings() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-818202"></a>

## UTG_Expression_Output::UpdateBufferDescriptorValues

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Output/TG_Expression_Output.h, строка 47 · prototype

```
UE_API void UTG_Expression_Output::UpdateBufferDescriptorValues()
```

[Разбор связанной реализации](symbols-0818.md#sym-817280)

<a id="sym-818203"></a>

## UTG_Expression_Output::InitializeOutputSettings

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Output/TG_Expression_Output.h, строка 48 · prototype

```
UE_API void UTG_Expression_Output::InitializeOutputSettings()
```

[Разбор связанной реализации](symbols-0818.md#sym-817281)

<a id="sym-818204"></a>

## UTG_Expression_Output::SetShouldExport

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Output/TG_Expression_Output.h, строка 50 · prototype

```
UE_API void UTG_Expression_Output::SetShouldExport(bool InShouldExport)
```

[Разбор связанной реализации](symbols-0818.md#sym-817282)

<a id="sym-818205"></a>

## UTG_Expression_Output::GetShouldExport

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Output/TG_Expression_Output.h, строка 52 · function

```
bool UTG_Expression_Output::GetShouldExport() const
```

AST · строки 52–52

```
52 Возвращает OutputSettings.bShouldExport
```

<a id="sym-818206"></a>

## UTG_Expression_Gradient::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Gradient.h, строка 22 · prototype

```
UTG_Expression_Gradient::TG_DECLARE_EXPRESSION(TG_Category::Procedural)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-818207"></a>

## UTG_Expression_Gradient::CanEditChange

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Gradient.h, строка 28 · prototype

```
UE_API bool UTG_Expression_Gradient::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817284)

Комментарий исходника

```
Used to implement EditCondition logic for both Node UI and Details View
```

<a id="sym-818208"></a>

## UTG_Expression_Gradient::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Gradient.h, строка 68 · function

```
FText UTG_Expression_Gradient::GetTooltipText() const
```

AST · строки 68–68

```
68 Возвращает FText::FromString(TEXT("Generates different types of gradients."))
```

<a id="sym-818209"></a>

## UTG_Expression_Noise::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Noise.h, строка 32 · prototype

```
UTG_Expression_Noise::TG_DECLARE_EXPRESSION(TG_Category::Procedural)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-818210"></a>

## UTG_Expression_Noise::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Noise.h, строка 68 · function

```
FText UTG_Expression_Noise::GetTooltipText() const
```

AST · строки 68–68

```
68 Возвращает FText::FromString(TEXT("Generates different types of image noise."))
```

<a id="sym-818211"></a>

## FPatternMaskPlacement_TS::Repeat

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Pattern.h, строка 54 · function

```
Vector2 FPatternMaskPlacement_TS::Repeat() const
```

Возвращает результат Vector2 с аргументами RepeatX, RepeatY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает Vector2(RepeatX, RepeatY)
```

<a id="sym-818212"></a>

## FPatternMaskPlacement_TS::Spacing

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Pattern.h, строка 55 · function

```
Vector2 FPatternMaskPlacement_TS::Spacing() const
```

Возвращает результат Vector2 с аргументами SpacingX, SpacingY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает Vector2(SpacingX, SpacingY)
```

<a id="sym-818213"></a>

## FPatternMaskPlacement_TS::OffsetValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Pattern.h, строка 56 · function

```
Vector2 FPatternMaskPlacement_TS::OffsetValue() const
```

AST · строки 56–56

```
56 Возвращает (OffsetHorizontal ? Vector2( Offset, 0.0f ) : Vector2( 0.0f, Offset ))
```

<a id="sym-818214"></a>

## FPatternMaskPlacement_TS::InitFromString

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Pattern.h, строка 58 · function

```
void FPatternMaskPlacement_TS::InitFromString(const FString & StrVal)
```

AST · строки 58–62

```
60 Объявляет — FOutputDeviceNull NullOut;
61 Вызывает FPatternMaskPlacement_TS::StaticStruct()->ImportText(*StrVal, this, /*OwnerObject*/nullptr, 0, &NullOut, FPatternMaskPlacement_TS::StaticStruct()->GetName(), /*bAllowNativeOverride*/true)
```

<a id="sym-818215"></a>

## FPatternMaskPlacement_TS::ToString

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Pattern.h, строка 64 · function

```
FString FPatternMaskPlacement_TS::ToString() const
```

AST · строки 64–69

```
66 Объявляет — FString ExportString;
67 Вызывает FPatternMaskPlacement_TS::StaticStruct()->ExportText(ExportString, this, this, /*OwnerObject*/nullptr, /*PortFlags*/0, /*ExportRootScope*/nullptr)
68 Возвращает ExportString
```

<a id="sym-818216"></a>

## FPatternMaskJitter_TS::Angle

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Pattern.h, строка 129 · function

```
Vector2 FPatternMaskJitter_TS::Angle() const
```

Возвращает результат Vector2 с аргументами AngleXAmount, AngleYAmount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает Vector2(AngleXAmount, AngleYAmount)
```

<a id="sym-818217"></a>

## FPatternMaskJitter_TS::Tilt

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Pattern.h, строка 130 · function

```
Vector2 FPatternMaskJitter_TS::Tilt() const
```

Возвращает результат Vector2 с аргументами TiltXAmount, TiltYAmount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает Vector2(TiltXAmount, TiltYAmount)
```

<a id="sym-818218"></a>

## FPatternMaskJitter_TS::InitFromString

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Pattern.h, строка 132 · function

```
void FPatternMaskJitter_TS::InitFromString(const FString & StrVal)
```

AST · строки 132–136

```
134 Объявляет — FOutputDeviceNull NullOut;
135 Вызывает FPatternMaskJitter_TS::StaticStruct()->ImportText(*StrVal, this, /*OwnerObject*/nullptr, 0, &NullOut, FPatternMaskJitter_TS::StaticStruct()->GetName(), /*bAllowNativeOverride*/true)
```

<a id="sym-818219"></a>

## FPatternMaskJitter_TS::ToString

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Pattern.h, строка 138 · function

```
FString FPatternMaskJitter_TS::ToString() const
```

AST · строки 138–143

```
140 Объявляет — FString ExportString;
141 Вызывает FPatternMaskJitter_TS::StaticStruct()->ExportText(ExportString, this, this, /*OwnerObject*/nullptr, /*PortFlags*/0, /*ExportRootScope*/nullptr)
142 Возвращает ExportString
```

<a id="sym-818220"></a>

## FPatternMaskBevel_TS::InitFromString

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Pattern.h, строка 159 · function

```
void FPatternMaskBevel_TS::InitFromString(const FString & StrVal)
```

AST · строки 159–163

```
161 Объявляет — FOutputDeviceNull NullOut;
162 Вызывает FPatternMaskBevel_TS::StaticStruct()->ImportText(*StrVal, this, /*OwnerObject*/nullptr, 0, &NullOut, FPatternMaskBevel_TS::StaticStruct()->GetName(), /*bAllowNativeOverride*/true)
```

<a id="sym-818221"></a>

## FPatternMaskBevel_TS::ToString

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Pattern.h, строка 165 · function

```
FString FPatternMaskBevel_TS::ToString() const
```

AST · строки 165–170

```
167 Объявляет — FString ExportString;
168 Вызывает FPatternMaskBevel_TS::StaticStruct()->ExportText(ExportString, this, this, /*OwnerObject*/nullptr, /*PortFlags*/0, /*ExportRootScope*/nullptr)
169 Возвращает ExportString
```

<a id="sym-818222"></a>

## FPatternMaskCutout_TS::InitFromString

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Pattern.h, строка 186 · function

```
void FPatternMaskCutout_TS::InitFromString(const FString & StrVal)
```

AST · строки 186–190

```
188 Объявляет — FOutputDeviceNull NullOut;
189 Вызывает FPatternMaskCutout_TS::StaticStruct()->ImportText(*StrVal, this, /*OwnerObject*/nullptr, 0, &NullOut, FPatternMaskCutout_TS::StaticStruct()->GetName(), /*bAllowNativeOverride*/true)
```

<a id="sym-818223"></a>

## FPatternMaskCutout_TS::ToString

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Pattern.h, строка 192 · function

```
FString FPatternMaskCutout_TS::ToString() const
```

AST · строки 192–197

```
194 Объявляет — FString ExportString;
195 Вызывает FPatternMaskCutout_TS::StaticStruct()->ExportText(ExportString, this, this, /*OwnerObject*/nullptr, /*PortFlags*/0, /*ExportRootScope*/nullptr)
196 Возвращает ExportString
```

<a id="sym-818224"></a>

## FGradientDir_TS::Value

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Pattern.h, строка 213 · function

```
Vector2 FGradientDir_TS::Value() const
```

Возвращает результат Vector2 с аргументами X, Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–213

```
213 Возвращает Vector2(X, Y)
```

<a id="sym-818225"></a>

## FGradientDir_TS::InitFromString

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Pattern.h, строка 215 · function

```
void FGradientDir_TS::InitFromString(const FString & StrVal)
```

AST · строки 215–219

```
217 Объявляет — FOutputDeviceNull NullOut;
218 Вызывает FGradientDir_TS::StaticStruct()->ImportText(*StrVal, this, /*OwnerObject*/nullptr, 0, &NullOut, FGradientDir_TS::StaticStruct()->GetName(), /*bAllowNativeOverride*/true)
```

<a id="sym-818226"></a>

## FGradientDir_TS::ToString

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Pattern.h, строка 221 · function

```
FString FGradientDir_TS::ToString() const
```

AST · строки 221–226

```
223 Объявляет — FString ExportString;
224 Вызывает FGradientDir_TS::StaticStruct()->ExportText(ExportString, this, this, /*OwnerObject*/nullptr, /*PortFlags*/0, /*ExportRootScope*/nullptr)
225 Возвращает ExportString
```

<a id="sym-818227"></a>

## UTG_Expression_Pattern::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Pattern.h, строка 236 · prototype

```
UTG_Expression_Pattern::TG_DECLARE_EXPRESSION(TG_Category::Procedural)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-818228"></a>

## UTG_Expression_Pattern::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Pattern.h, строка 268 · function

```
FText UTG_Expression_Pattern::GetTooltipText() const
```

AST · строки 268–268

```
268 Возвращает FText::FromString(TEXT("Generates different types of geometric patterns."))
```

<a id="sym-818229"></a>

## UTG_Expression_Shape::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Shape.h, строка 35 · prototype

```
UTG_Expression_Shape::TG_DECLARE_EXPRESSION(TG_Category::Procedural)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-818230"></a>

## UTG_Expression_Shape::CanEditChange

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Shape.h, строка 41 · prototype

```
UE_API bool UTG_Expression_Shape::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817288)

Комментарий исходника

```
Used to implement EditCondition logic for both Node UI and Details View
```

<a id="sym-818231"></a>

## UTG_Expression_Shape::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Shape.h, строка 84 · function

```
FText UTG_Expression_Shape::GetTooltipText() const
```

AST · строки 84–84

```
84 Возвращает FText::FromString(TEXT("Generates different types of geometric shapes."))
```

<a id="sym-818232"></a>

## UTG_Expression_Transform::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Transform.h, строка 24 · prototype

```
UTG_Expression_Transform::TG_DECLARE_EXPRESSION(TG_Category::Procedural)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-818233"></a>

## UTG_Expression_Transform::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Transform.h, строка 25 · prototype

```
UE_API void UTG_Expression_Transform::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817289)

<a id="sym-818234"></a>

## UTG_Expression_Transform::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Procedural/TG_Expression_Transform.h, строка 98 · function

```
FText UTG_Expression_Transform::GetTooltipText() const
```

AST · строки 98–98

```
98 Возвращает FText::FromString(TEXT("Performs translation, rotation and repetition of an image"))
```

<a id="sym-818235"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 16 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnTSExpressionChanged,UTG_Expression *)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTSExpressionChanged,UTG_Expression *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-818236"></a>

## UTG_Expression::GetExpressionClassVersion

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 48 · function

```
int32 UTG_Expression::GetExpressionClassVersion() const
```

AST · строки 48–48

```
48 Возвращает 0
```

<a id="sym-818237"></a>

## UTG_Expression::ShouldShowSettings

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 49 · function

```
bool UTG_Expression::ShouldShowSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-818238"></a>

## UTG_Expression::Serialize

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 57 · prototype

```
UE_API void UTG_Expression::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0818.md#sym-817290)

Комментарий исходника

```
Override serialization to save Class Serialization version
```

<a id="sym-818239"></a>

## UTG_Expression::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 60 · prototype

```
UE_API FTG_Name UTG_Expression::GetDefaultName() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817294)

<a id="sym-818240"></a>

## UTG_Expression::GetCategory

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 61 · function

```
FName UTG_Expression::GetCategory() const
```

AST · строки 61–61

```
61 Возвращает TG_Category::Default
```

<a id="sym-818241"></a>

## UTG_Expression::GetSignature

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 62 · function

```
FTG_SignaturePtr UTG_Expression::GetSignature() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 62–62

```
62 Возвращает nullptr
```

<a id="sym-818242"></a>

## UTG_Expression::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 63 · function

```
FText UTG_Expression::GetTooltipText() const
```

AST · строки 63–63

```
63 Возвращает FText::FromString(TEXT("Texture Graph Node"))
```

<a id="sym-818243"></a>

## UTG_Expression::SetTitleName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 65 · function

```
void UTG_Expression::SetTitleName(FName NewName)
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-818244"></a>

## UTG_Expression::GetTitleName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 66 · function

```
FName UTG_Expression::GetTitleName() const
```

Возвращает результат GetDefaultName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает GetDefaultName()
```

<a id="sym-818245"></a>

## UTG_Expression::CanRenameTitle

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 67 · prototype

```
UE_API bool UTG_Expression::CanRenameTitle() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817301)

<a id="sym-818246"></a>

## UTG_Expression::CanHandleAsset

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 69 · function

```
bool UTG_Expression::CanHandleAsset(UObject * Asset)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–69

```
69 Возвращает false
```

<a id="sym-818247"></a>

## UTG_Expression::SetAsset

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 70 · function

```
void UTG_Expression::SetAsset(UObject * Asset)
```

AST · строки 70–70

```
70 Вызывает check(CanHandleAsset((Asset)))
```

<a id="sym-818248"></a>

## UTG_Expression::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 73 · function

```
void UTG_Expression::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-818249"></a>

## UTG_Expression::PropertyChangeTriggered

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 76 · prototype

```
UE_API void UTG_Expression::PropertyChangeTriggered(FProperty * Property,EPropertyChangeType::Type ChangeType)
```

[Разбор связанной реализации](symbols-0818.md#sym-817300)

<a id="sym-818250"></a>

## UTG_Expression::CanEditChange

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 77 · prototype

```
UE_API bool UTG_Expression::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817298)

<a id="sym-818251"></a>

## UTG_Expression::Validate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 81 · function

```
bool UTG_Expression::Validate(MixUpdateCyclePtr Cycle)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 81–81

```
81 Возвращает true
```

<a id="sym-818252"></a>

## UTG_Expression::ValidateGenerateConformer

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 84 · prototype

```
UE_API void UTG_Expression::ValidateGenerateConformer(UTG_Pin * InPin)
```

[Разбор связанной реализации](symbols-0818.md#sym-817302)

Комментарий исходника

```
Validate that the expression conforms to a conformant function (e.g. Clamp etc.)
```

<a id="sym-818253"></a>

## UTG_Expression::GetParentNode

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 87 · prototype

```
UE_API UTG_Node * UTG_Expression::GetParentNode() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817291)

Комментарий исходника

```
Expression notifies its parent node on key events
```

<a id="sym-818254"></a>

## UTG_Expression::Initialize

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 96 · function

```
void UTG_Expression::Initialize()
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-818255"></a>

## UTG_Expression::SetupAndEvaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 102 · prototype

```
UE_API void UTG_Expression::SetupAndEvaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817307)

Комментарий исходника

```
Called first from the Graph::Evaluate/Traverse which then call the Evaluate function.
This is where the Var values are copied over to the matching Expression's properties
This is NOT the function you want to derive, unless you know exactly what you are doing.
Instead overwrite the Execute function.
```

<a id="sym-818256"></a>

## UTG_Expression::CopyVarToExpressionArgument

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 104 · prototype

```
UE_API void UTG_Expression::CopyVarToExpressionArgument(const FTG_Argument & Arg,FTG_Var * InVar)
```

[Разбор связанной реализации](symbols-0818.md#sym-817308)

<a id="sym-818257"></a>

## UTG_Expression::CopyVarFromExpressionArgument

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 105 · prototype

```
UE_API void UTG_Expression::CopyVarFromExpressionArgument(const FTG_Argument & Arg,FTG_Var * InVar)
```

[Разбор связанной реализации](symbols-0818.md#sym-817309)

<a id="sym-818258"></a>

## UTG_Expression::CopyVarGeneric

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 106 · function

```
void UTG_Expression::CopyVarGeneric(const FTG_Argument & Arg,FTG_Var * InVar,bool CopyVarToArg)
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-818259"></a>

## UTG_Expression::LogEvaluation

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 110 · prototype

```
UE_API void UTG_Expression::LogEvaluation(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817310)

Комментарий исходника

```
Log the actual values for vars and the expression evaluation
Called from SetupAndEvaluate call if Context ask for it
```

<a id="sym-818260"></a>

## UTG_Expression::GetSignatureInitArgsFromClass

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 112 · prototype

```
UE_API FTG_Signature::FInit UTG_Expression::GetSignatureInitArgsFromClass() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817295)

<a id="sym-818261"></a>

## UTG_Expression::BuildSignatureFromClass

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 116 · prototype

```
UE_API FTG_SignaturePtr UTG_Expression::BuildSignatureFromClass() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817296)

Комментарий исходника

```
Build the signature of the expression by collecting the FTG_ExpressionXXX UProperties of the class
```

<a id="sym-818262"></a>

## UTG_Expression::BuildSignatureDynamically

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 119 · function

```
FTG_SignaturePtr UTG_Expression::BuildSignatureDynamically() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 119–119

```
119 Возвращает nullptr
```

<a id="sym-818263"></a>

## UTG_Expression::NotifyExpressionChanged

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 126 · prototype

```
UE_API void UTG_Expression::NotifyExpressionChanged(const FPropertyChangedEvent & PropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817292)

Комментарий исходника

```
If some state has changed in the expression that affects its representation
triggered when a property has changed and needs to be copied over to its corresponding Var
NB: required to be public for calling from TG_Variant customization
```

<a id="sym-818264"></a>

## UTG_Expression::NotifySignatureChanged

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 131 · prototype

```
UE_API void UTG_Expression::NotifySignatureChanged() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817293)

Комментарий исходника

```
If the signature changes and the node need to regenerate its own signature.
Only concrete implementation for Dynamic Expression
```

<a id="sym-818265"></a>

## UTG_Expression::ResetCommonInputVariantType

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 136 · function

```
bool UTG_Expression::ResetCommonInputVariantType(FTG_Variant::EType InType=FTG_Variant::EType::Invalid) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 136–136

```
136 Возвращает false
```

<a id="sym-818266"></a>

## UTG_Expression::NotifyCommonInputVariantTypeChanged

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 137 · function

```
void UTG_Expression::NotifyCommonInputVariantTypeChanged(FTG_Variant::EType NewType=FTG_Variant::EType::Invalid) const
```

AST · строки 137–140

```
138 Если (ResetCommonInputVariantType(NewType))
139   Вызывает NotifySignatureChanged()
```

<a id="sym-818267"></a>

## UTG_Expression::GetCommonInputVariantType

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 141 · function

```
FTG_Variant::EType UTG_Expression::GetCommonInputVariantType() const
```

AST · строки 141–141

```
141 Возвращает FTG_Variant::EType::Scalar
```

<a id="sym-818268"></a>

## UTG_Expression::EvalExpressionCommonInputVariantType

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 150 · prototype

```
UE_API FTG_Variant::EType UTG_Expression::EvalExpressionCommonInputVariantType() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817311)

Комментарий исходника

```
Variant expression API:
Eval the common input variant type used by the expression (only if it is variant)
by looking at the various input pins connected or default types and come up with a "common input" type used for
how to interpret all the input variants
Default implementation: The common variant type is found as the type that superseeds all the variant input arguments
currently fed from other nodes
This call can be modified in a specific class to get a different behavior.
```

<a id="sym-818269"></a>

## UTG_Expression::EvalExpressionCommonOutputVariantType

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 156 · prototype

```
UE_API FTG_Variant::EType UTG_Expression::EvalExpressionCommonOutputVariantType() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817312)

Комментарий исходника

```
Variant expression API:
Similarly, this call eval the common output variant type used by the expression (only if it is variant)
Default implementation: the common output variant is the same as the common input variant.
this call can be modified in a specific class to get a differnet behavior, see Expression_Dot for an example.
```

<a id="sym-818270"></a>

## UTG_Expression::IgnoreInputTextureOnUndo

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 158 · function

```
bool UTG_Expression::IgnoreInputTextureOnUndo() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 158–158

```
158 Возвращает true
```

<a id="sym-818271"></a>

## UTG_Expression::FeedbackPinValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 162 · function

```
bool UTG_Expression::FeedbackPinValue(const FName & InPinName,const T & InValue)
```

AST · строки 162–174

```
164 Объявляет — UTG_Node* ParentNode = GetParentNode();
165 Если (ParentNode)
167   Объявляет — UTG_Pin* Pin = ParentNode->GetPin(InPinName);
168   Если (Pin)
170     Возвращает Pin->SetValue(InValue)
173 Возвращает false
```

<a id="sym-818272"></a>

## UTG_Expression::PostEditChangeProperty

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 177 · prototype

```
UE_API void UTG_Expression::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0818.md#sym-817297)

<a id="sym-818273"></a>

## UTG_Expression::PostEditUndo

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 178 · prototype

```
UE_API void UTG_Expression::PostEditUndo()
```

[Разбор связанной реализации](symbols-0818.md#sym-817299)

<a id="sym-818274"></a>

## UTG_Expression_Null::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression.h, строка 234 · prototype

```
UTG_Expression_Null::TG_DECLARE_EXPRESSION(TG_Category::Default)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-818275"></a>

## UTG_Expression_MaterialBase::TG_DECLARE_DYNAMIC_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_MaterialBase.h, строка 44 · prototype

```
UTG_Expression_MaterialBase::TG_DECLARE_DYNAMIC_EXPRESSION(TG_Category::Default)
```

[Одноимённые определения макроса](macros.md#macro-1869)

<a id="sym-818276"></a>

## UTG_Expression_MaterialBase::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_MaterialBase.h, строка 60 · prototype

```
UE_API void UTG_Expression_MaterialBase::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817319)

<a id="sym-818277"></a>

## UTG_Expression_MaterialBase::Validate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_MaterialBase.h, строка 63 · prototype

```
UE_API bool UTG_Expression_MaterialBase::Validate(MixUpdateCyclePtr Cycle)
```

[Разбор связанной реализации](symbols-0818.md#sym-817314)

Комментарий исходника

```
Validate internal checks, warnings and errors
```

<a id="sym-818278"></a>

## UTG_Expression_MaterialBase::GetAvailableMaterialAttributeIds

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_MaterialBase.h, строка 66 · function

```
const TArray<EDrawMaterialAttributeTarget> & UTG_Expression_MaterialBase::GetAvailableMaterialAttributeIds() const
```

Границы Ctags · строки 66–66

```
66 Возвращает AvailableMaterialAttributeIds
```

<a id="sym-818279"></a>

## UTG_Expression_MaterialBase::GetAvailableMaterialAttributeNames

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_MaterialBase.h, строка 67 · function

```
const TArray<FName> & UTG_Expression_MaterialBase::GetAvailableMaterialAttributeNames() const
```

Границы Ctags · строки 67–67

```
67 Возвращает AvailableMaterialAttributeNames
```

<a id="sym-818280"></a>

## UTG_Expression_MaterialBase::CPPTypeNameFromMaterialParamType

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_MaterialBase.h, строка 69 · prototype

```
UE_API FName UTG_Expression_MaterialBase::CPPTypeNameFromMaterialParamType(EMaterialParameterType InMatType)
```

[Разбор связанной реализации](symbols-0818.md#sym-817323)

<a id="sym-818281"></a>

## UTG_Expression_MaterialBase::GetNumVirtualTextureWarmupFrames

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_MaterialBase.h, строка 72 · function

```
int32 UTG_Expression_MaterialBase::GetNumVirtualTextureWarmupFrames() const
```

AST · строки 72–72

```
72 Возвращает 0
```

<a id="sym-818282"></a>

## UTG_Expression_MaterialBase::FArgToMaterialParamInfo::operator ==

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_MaterialBase.h, строка 95 · function

```
bool UTG_Expression_MaterialBase::FArgToMaterialParamInfo::operator ==(const FName & InArgName) const
```

Результат определяет оператор == для левого операнда ArgName и правого операнда InArgName.

AST · строки 95–95

```
95 Возвращает ArgName == InArgName
```

<a id="sym-818283"></a>

## UTG_Expression_MaterialBase::Initialize

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_MaterialBase.h, строка 101 · prototype

```
UE_API void UTG_Expression_MaterialBase::Initialize()
```

[Разбор связанной реализации](symbols-0818.md#sym-817317)

<a id="sym-818284"></a>

## UTG_Expression_MaterialBase::GenerateMaterialAttributeOptions

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_MaterialBase.h, строка 103 · prototype

```
UE_API void UTG_Expression_MaterialBase::GenerateMaterialAttributeOptions()
```

[Разбор связанной реализации](symbols-0818.md#sym-817316)

<a id="sym-818285"></a>

## UTG_Expression_MaterialBase::GetEvaluationMaterialInstanceConstant

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_MaterialBase.h, строка 106 · prototype

```
UE_API UMaterialInstanceConstant * UTG_Expression_MaterialBase::GetEvaluationMaterialInstanceConstant(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817318)

Комментарий исходника

```
During evaluation, pick the MIC from the input static switch(es) combination
```

<a id="sym-818286"></a>

## UTG_Expression_MaterialBase::CreateRenderMaterialJob

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_MaterialBase.h, строка 108 · prototype

```
UE_API TiledBlobPtr UTG_Expression_MaterialBase::CreateRenderMaterialJob(FTG_EvaluationContext * InContext,const FString & InName,const FString & InMaterialPath,const BufferDescriptor & InDescriptor,EDrawMaterialAttributeTarget InDrawMaterialAttributeTarget)
```

[Разбор связанной реализации](symbols-0818.md#sym-817320)

<a id="sym-818287"></a>

## UTG_Expression_MaterialBase::CreateRenderMaterialJob

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_MaterialBase.h, строка 109 · prototype

```
UE_API TiledBlobPtr UTG_Expression_MaterialBase::CreateRenderMaterialJob(FTG_EvaluationContext * InContext,const RenderMaterial_BPPtr & InRenderMaterial,const BufferDescriptor & InDescriptor,EDrawMaterialAttributeTarget InDrawMaterialAttributeTarget)
```

[Разбор связанной реализации](symbols-0818.md#sym-817321)

<a id="sym-818288"></a>

## UTG_Expression_MaterialBase::LinkMaterialParameters

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_MaterialBase.h, строка 110 · prototype

```
UE_API void UTG_Expression_MaterialBase::LinkMaterialParameters(FTG_EvaluationContext * InContext,JobUPtr & InMaterialJob,const UMaterialInterface * InMaterial,BufferDescriptor InDescriptor)
```

[Разбор связанной реализации](symbols-0818.md#sym-817322)

<a id="sym-818289"></a>

## UTG_Expression_MaterialBase::CopyVarGeneric

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_MaterialBase.h, строка 112 · prototype

```
UE_API void UTG_Expression_MaterialBase::CopyVarGeneric(const FTG_Argument & Arg,FTG_Var * InVar,bool CopyVarToArg)
```

[Разбор связанной реализации](symbols-0818.md#sym-817326)

<a id="sym-818290"></a>

## UTG_Expression_MaterialBase::SetMaterialInternal

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_MaterialBase.h, строка 113 · prototype

```
UE_API void UTG_Expression_MaterialBase::SetMaterialInternal(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0818.md#sym-817315)

<a id="sym-818291"></a>

## UTG_Expression_MaterialBase::GetRenderedAttributeId

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_MaterialBase.h, строка 115 · function

```
EDrawMaterialAttributeTarget UTG_Expression_MaterialBase::GetRenderedAttributeId()
```

AST · строки 115–115

```
115 Возвращает EDrawMaterialAttributeTarget::Emissive
```

<a id="sym-818292"></a>

## UTG_Expression_MaterialBase::GetMaterial

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_MaterialBase.h, строка 116 · function

```
TObjectPtr<UMaterialInterface> UTG_Expression_MaterialBase::GetMaterial() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 116–116

```
116 Возвращает nullptr
```

<a id="sym-818293"></a>

## UTG_Expression_MaterialBase::AddSignatureParam

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_MaterialBase.h, строка 119 · prototype

```
UE_API void UTG_Expression_MaterialBase::AddSignatureParam(const TArray<FMaterialParameterInfo> & OutParameterInfo,const TArray<FGuid> & OutParameterIds,EMaterialParameterType MatType,FTG_Signature::FInit & SignatureInit) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817324)

<a id="sym-818294"></a>

## UTG_Expression_MaterialBase::ConvertEMaterialPropertyToEDrawMaterialAttributeTarget

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_MaterialBase.h, строка 121 · prototype

```
UE_API EDrawMaterialAttributeTarget UTG_Expression_MaterialBase::ConvertEMaterialPropertyToEDrawMaterialAttributeTarget(EMaterialProperty InMaterialProperty)
```

[Разбор связанной реализации](symbols-0818.md#sym-817313)

<a id="sym-818295"></a>

## UTG_Expression_Variant::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_Variant.h, строка 29 · function

```
float UTG_Expression_Variant::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

AST · строки 29–29

```
29 Возвращает 0.0f
```

<a id="sym-818296"></a>

## UTG_Expression_Variant::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_Variant.h, строка 30 · function

```
FTG_Texture UTG_Expression_Variant::EvaluateTexture(FTG_EvaluationContext * InContext)
```

Возвращает результат FTG_Texture::GetBlack без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает FTG_Texture::GetBlack()
```

<a id="sym-818297"></a>

## UTG_Expression_Variant::GetEvaluateArgs

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_Variant.h, строка 35 · function

```
std::vector<FTG_Variant> UTG_Expression_Variant::GetEvaluateArgs()
```

AST · строки 35–35

```
35 Возвращает std::vector<FTG_Variant>()
```

<a id="sym-818298"></a>

## UTG_Expression_Variant::EvaluateVector_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_Variant.h, строка 40 · prototype

```
UE_API FVector4f UTG_Expression_Variant::EvaluateVector_WithValue(FTG_EvaluationContext * InContext,const FVector4f * const Value,size_t Count)
```

[Разбор связанной реализации](symbols-0818.md#sym-817328)

Комментарий исходника

```
Evaluate vector only needs to be implemented if there vector handling isn't just a
component-wise scalar handling. In our current implementation for instance
Dot and cross product is a good example where special vector handling is required
```

<a id="sym-818299"></a>

## UTG_Expression_Variant::ErrorCheckInputTextures

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_Variant.h, строка 45 · function

```
bool UTG_Expression_Variant::ErrorCheckInputTextures() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-818300"></a>

## UTG_Expression_Variant::EvaluateScalar

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_Variant.h, строка 50 · prototype

```
UE_API float UTG_Expression_Variant::EvaluateScalar(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817327)

Комментарий исходника

```
This only need to be overridden if want to have your own variant implementation
along with the EvaluateTexture(...) method defined above. Most of the time
overriding these will not be required.
```

<a id="sym-818301"></a>

## UTG_Expression_Variant::EvaluateVector

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_Variant.h, строка 51 · prototype

```
UE_API FVector4f UTG_Expression_Variant::EvaluateVector(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817329)

<a id="sym-818302"></a>

## UTG_Expression_Variant::EvaluateColor

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_Variant.h, строка 52 · prototype

```
UE_API FLinearColor UTG_Expression_Variant::EvaluateColor(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817330)

<a id="sym-818303"></a>

## UTG_Expression_Variant::TG_DECLARE_VARIANT_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_Variant.h, строка 55 · prototype

```
UTG_Expression_Variant::TG_DECLARE_VARIANT_EXPRESSION(TG_Category::Default)
```

[Одноимённые определения макроса](macros.md#macro-1872)

<a id="sym-818304"></a>

## UTG_Expression_Variant::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/TG_Expression_Variant.h, строка 60 · prototype

```
UE_API void UTG_Expression_Variant::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817331)

<a id="sym-818305"></a>

## UTG_Expression_MaterialID::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Utilities/TG_Expression_MaterialID.h, строка 20 · prototype

```
UTG_Expression_MaterialID::TG_DECLARE_EXPRESSION(TG_Category::Utilities)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-818306"></a>

## UTG_Expression_MaterialID::Initialize

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Utilities/TG_Expression_MaterialID.h, строка 44 · prototype

```
UE_API void UTG_Expression_MaterialID::Initialize()
```

[Разбор связанной реализации](symbols-0818.md#sym-817333)

<a id="sym-818307"></a>

## UTG_Expression_MaterialID::UpdateActiveColors

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Utilities/TG_Expression_MaterialID.h, строка 47 · prototype

```
UE_API void UTG_Expression_MaterialID::UpdateActiveColors()
```

[Разбор связанной реализации](symbols-0818.md#sym-817334)

<a id="sym-818308"></a>

## UTG_Expression_MaterialID::PostEditChangeProperty

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Utilities/TG_Expression_MaterialID.h, строка 51 · prototype

```
UE_API void UTG_Expression_MaterialID::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0818.md#sym-817336)

<a id="sym-818309"></a>

## UTG_Expression_MaterialID::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Utilities/TG_Expression_MaterialID.h, строка 54 · function

```
FTG_Name UTG_Expression_MaterialID::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "MaterialID". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает TEXT("MaterialID")
```

<a id="sym-818310"></a>

## UTG_Expression_MaterialID::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Utilities/TG_Expression_MaterialID.h, строка 55 · function

```
FText UTG_Expression_MaterialID::GetTooltipText() const
```

AST · строки 55–55

```
55 Возвращает FText::FromString(TEXT("Extracts colors from the texture and creates a mask with selected colors"))
```

<a id="sym-818311"></a>

## UTG_Expression_MaterialID::SetMaterialIdMask

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Utilities/TG_Expression_MaterialID.h, строка 56 · prototype

```
UE_API void UTG_Expression_MaterialID::SetMaterialIdMask(int32 Id,bool bEnable)
```

[Разбор связанной реализации](symbols-0818.md#sym-817335)

<a id="sym-818312"></a>

## UTG_Expression_Utils_MakeVector4::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Utilities/TG_Expression_Utils.h, строка 61 · prototype

```
UTG_Expression_Utils_MakeVector4::TG_DECLARE_EXPRESSION(TG_Category::Utilities)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-818313"></a>

## UTG_Expression_Utils_MakeVector4::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Utilities/TG_Expression_Utils.h, строка 81 · function

```
FTG_Name UTG_Expression_Utils_MakeVector4::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "MakeVector4". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает TEXT("MakeVector4")
```

<a id="sym-818314"></a>

## UTG_Expression_Utils_MakeVector4::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Utilities/TG_Expression_Utils.h, строка 82 · function

```
FText UTG_Expression_Utils_MakeVector4::GetTooltipText() const
```

AST · строки 82–82

```
82 Возвращает FText::FromString(TEXT("Converts a bunch of floating point values to a vector."))
```

<a id="sym-818315"></a>

## UTG_Expression_Utils_Resize::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Utilities/TG_Expression_Utils.h, строка 91 · prototype

```
UTG_Expression_Utils_Resize::TG_DECLARE_EXPRESSION(TG_Category::Utilities)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-818316"></a>

## UTG_Expression_Utils_Resize::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Utilities/TG_Expression_Utils.h, строка 111 · function

```
FTG_Name UTG_Expression_Utils_Resize::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "Resize Texture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает TEXT("Resize Texture")
```

<a id="sym-818317"></a>

## UTG_Expression_Utils_Resize::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Utilities/TG_Expression_Utils.h, строка 112 · function

```
FText UTG_Expression_Utils_Resize::GetTooltipText() const
```

AST · строки 112–112

```
112 Возвращает FText::FromString(TEXT("Resizes an input texture to the given dimensions."))
```

<a id="sym-818318"></a>

## FTG_CustomVersion::FTG_CustomVersion

Plugins/TextureGraph/Source/TextureGraph/Public/TG_CustomVersion.h, строка 33 · function

```
FTG_CustomVersion::FTG_CustomVersion()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-818319"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 34 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnTGNodeSignatureChanged,UTG_Node *)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTGNodeSignatureChanged,UTG_Node *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-818320"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 35 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnTextureGraphChanged,UTG_Graph *,UTG_Node *,bool)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTextureGraphChanged,UTG_Graph *,UTG_Node *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-818321"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 36 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnNodeEvaluation,UTG_Node *,const FTG_EvaluationContext *)
```

Явное объявление · строки 36–36

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNodeEvaluation,UTG_Node *,const FTG_EvaluationContext *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-818322"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 37 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnTGNodeAdded,UTG_Node *)
```

Явное объявление · строки 37–37

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTGNodeAdded,UTG_Node *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-818323"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 38 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnTGNodeRemoved,UTG_Node *,FName)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTGNodeRemoved,UTG_Node *,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-818324"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 39 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnTGNodeRenamed,UTG_Node *,FName)
```

Явное объявление · строки 39–39

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTGNodeRenamed,UTG_Node *,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-818325"></a>

## UTG_Graph::SetupNode

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 53 · prototype

```
UE_API void UTG_Graph::SetupNode(UTG_Node * Node)
```

[Разбор связанной реализации](symbols-0818.md#sym-817347)

Комментарий исходника

```
Inner setup node, used when a new node is created in this graph
The node is initialized, assigned a uuid in the graph
The node pins are created from the expression signature
Notifiers are installed
```

<a id="sym-818326"></a>

## UTG_Graph::RegenerateNode

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 59 · prototype

```
UE_API void UTG_Graph::RegenerateNode(UTG_Node * InNode)
```

[Разбор связанной реализации](symbols-0818.md#sym-817348)

Комментарий исходника

```
Inner recreate node, used when the node's signature has changed,
All the existing pins of the node are killed
The new signature is obtained from the Expression
the new pins are created
```

<a id="sym-818327"></a>

## UTG_Graph::AllocateNodePins

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 62 · prototype

```
UE_API void UTG_Graph::AllocateNodePins(UTG_Node * Node)
```

[Разбор связанной реализации](symbols-0818.md#sym-817349)

Комментарий исходника

```
Inner allocate node pins, used when a node is setup or when a node is regenerated
```

<a id="sym-818328"></a>

## UTG_Graph::KillNodePins

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 64 · prototype

```
UE_API void UTG_Graph::KillNodePins(UTG_Node * Node)
```

[Разбор связанной реализации](symbols-0818.md#sym-817350)

Комментарий исходника

```
Inner kill node pins, used when a node is removed or when a node is regenerated
```

<a id="sym-818329"></a>

## UTG_Graph::AllocatePin

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 67 · prototype

```
UE_API FTG_Id UTG_Graph::AllocatePin(UTG_Node * Node,const FTG_Argument & SourceArg,int32 PinIdx=-1)
```

[Разбор связанной реализации](symbols-0818.md#sym-817351)

Комментарий исходника

```
Inner allocate pin
```

<a id="sym-818330"></a>

## UTG_Graph::KillPin

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 69 · prototype

```
UE_API void UTG_Graph::KillPin(FTG_Id InPin)
```

[Разбор связанной реализации](symbols-0818.md#sym-817352)

Комментарий исходника

```
Inner kill pin
```

<a id="sym-818331"></a>

## UTG_Graph::NotifyGraphChanged

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 82 · prototype

```
UE_API void UTG_Graph::NotifyGraphChanged(UTG_Node * InNode=nullptr,bool bIsTweaking=false)
```

[Разбор связанной реализации](symbols-0818.md#sym-817369)

<a id="sym-818332"></a>

## UTG_Graph::NotifyNodePostEvaluate

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 84 · prototype

```
UE_API void UTG_Graph::NotifyNodePostEvaluate(UTG_Node * InNode,const FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817377)

<a id="sym-818333"></a>

## UTG_Graph::IsValidNode

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 86 · function

```
bool UTG_Graph::IsValidNode(FTG_Id NodeId) const
```

AST · строки 86–86

```
86 Возвращает (NodeId != FTG_Id::INVALID && Nodes.IsValidIndex(NodeId.NodeIdx()))
```

<a id="sym-818334"></a>

## UTG_Graph::IsValidPin

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 87 · function

```
bool UTG_Graph::IsValidPin(FTG_Id PinId) const
```

AST · строки 87–87

```
87 Возвращает IsValidNode(PinId) && Nodes[PinId.NodeIdx()] && Nodes[PinId.NodeIdx()]->Pins.IsValidIndex(PinId.PinIdx())
```

<a id="sym-818335"></a>

## UTG_Graph::OnNodeChanged

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 92 · prototype

```
UE_API void UTG_Graph::OnNodeChanged(UTG_Node * InNode,bool Tweaking)
```

[Разбор связанной реализации](symbols-0818.md#sym-817374)

<a id="sym-818336"></a>

## UTG_Graph::OnNodeSignatureChanged

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 93 · prototype

```
UE_API void UTG_Graph::OnNodeSignatureChanged(UTG_Node * InNode)
```

[Разбор связанной реализации](symbols-0818.md#sym-817375)

<a id="sym-818337"></a>

## UTG_Graph::OnNodePinChanged

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 94 · prototype

```
UE_API void UTG_Graph::OnNodePinChanged(FTG_Id InPinId,UTG_Node * InNode)
```

[Разбор связанной реализации](symbols-0818.md#sym-817376)

<a id="sym-818338"></a>

## UTG_Graph::OnNodeAdded

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 95 · prototype

```
UE_API void UTG_Graph::OnNodeAdded(UTG_Node * InNode)
```

[Разбор связанной реализации](symbols-0818.md#sym-817370)

<a id="sym-818339"></a>

## UTG_Graph::OnNodeRemoved

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 96 · prototype

```
UE_API void UTG_Graph::OnNodeRemoved(UTG_Node * InNode,FName InName)
```

[Разбор связанной реализации](symbols-0818.md#sym-817371)

<a id="sym-818340"></a>

## UTG_Graph::OnNodeRenamed

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 97 · prototype

```
UE_API void UTG_Graph::OnNodeRenamed(UTG_Node * InNode,FName OldName)
```

[Разбор связанной реализации](symbols-0818.md#sym-817372)

<a id="sym-818341"></a>

## UTG_Graph::RenameParam

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 100 · prototype

```
UE_API bool UTG_Graph::RenameParam(FName OldName,FName NewName)
```

[Разбор связанной реализации](symbols-0818.md#sym-817373)

Комментарий исходника

```
Rename existing param
```

<a id="sym-818342"></a>

## UTG_Graph::PostEditChangeProperty

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 104 · prototype

```
UE_API void UTG_Graph::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0818.md#sym-817339)

<a id="sym-818343"></a>

## UTG_Graph::PostEditUndo

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 107 · prototype

```
UE_API void UTG_Graph::PostEditUndo()
```

[Разбор связанной реализации](symbols-0818.md#sym-817341)

Комментарий исходника

```
Override PostEditUndo method of UObject
```

<a id="sym-818344"></a>

## UTG_Graph::Modify

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 111 · prototype

```
UE_API bool UTG_Graph::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0818.md#sym-817340)

Комментарий исходника

```
Overwrite the modify to also mark the transient states as dirty
```

<a id="sym-818345"></a>

## UTG_Graph::Construct

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 120 · prototype

```
UE_API void UTG_Graph::Construct(FString InName)
```

[Разбор связанной реализации](symbols-0818.md#sym-817343)

Комментарий исходника

```
Construct the Graph, can only be done once before "using" the graph
```

<a id="sym-818346"></a>

## UTG_Graph::Serialize

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 123 · prototype

```
UE_API void UTG_Graph::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0818.md#sym-817344)

Комментарий исходника

```
Override Serialize method of UObject
```

<a id="sym-818347"></a>

## UTG_Graph::PostLoad

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 127 · prototype

```
UE_API void UTG_Graph::PostLoad()
```

[Разбор связанной реализации](symbols-0818.md#sym-817345)

Комментарий исходника

```
Override the PostLoad method of UObject to finalize the un-serialization
and fill in the runtime fields of the graph sub objects
```

<a id="sym-818348"></a>

## UTG_Graph::PreSave

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 130 · prototype

```
UE_API void UTG_Graph::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817346)

Комментарий исходника

```
Override PreSave method of UObject
```

<a id="sym-818349"></a>

## UTG_Graph::CreateExpressionNode

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 140 · prototype

```
UE_API UTG_Node * UTG_Graph::CreateExpressionNode(const UClass * ExpressionClass)
```

[Разбор связанной реализации](symbols-0818.md#sym-817355)

Комментарий исходника

```
Create a node from an Expression Class
A new Expression instance is created along with the Node instance
The Node is setup with its input and output pins reflecting
the Signature of the Expression.
```

<a id="sym-818350"></a>

## UTG_Graph::CreateExpressionNode

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 146 · prototype

```
UE_API UTG_Node * UTG_Graph::CreateExpressionNode(UTG_Expression * NewExpression)
```

[Разбор связанной реализации](symbols-0818.md#sym-817356)

Комментарий исходника

```
Create a node from an initialized Expression
A new Node instance is created which uses initialized expression
The Node is setup with its input and output pins reflecting
the Signature of the Expression.
```

<a id="sym-818351"></a>

## UTG_Graph::RemoveNode

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 155 · prototype

```
UE_API void UTG_Graph::RemoveNode(UTG_Node * InNode)
```

[Разбор связанной реализации](symbols-0818.md#sym-817353)

Комментарий исходника

```
Remove the node
The node is destroyed, its Uuid becomes invalid
The associated Expression is dereferenced and potentially GCed
All the associated Pins are destroyed
As a consequence, each pin's
associated connection Edge(s) are destroyed
associated Var is dereferenced and potentially GCed
```

<a id="sym-818352"></a>

## UTG_Graph::AddPostPasteNode

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 158 · prototype

```
UE_API void UTG_Graph::AddPostPasteNode(UTG_Node * NewNode)
```

[Разбор связанной реализации](symbols-0818.md#sym-817354)

Комментарий исходника

```
Accessed from TG_EdGraphNode after a paste of a new node
```

<a id="sym-818353"></a>

## UTG_Graph::Connect

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 162 · prototype

```
UE_API bool UTG_Graph::Connect(UTG_Node & NodeFrom,FTG_Name & PinFrom,UTG_Node & NodeTo,FTG_Name & PinTo)
```

[Разбор связанной реализации](symbols-0818.md#sym-817357)

Комментарий исходника

```
Connect a output pin from a node to the specified input pin of the to node
Return true if the edge is created or false if couldn't create the edge
```

<a id="sym-818354"></a>

## UTG_Graph::ConnectionCausesLoop

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 165 · prototype

```
UE_API bool UTG_Graph::ConnectionCausesLoop(const UTG_Pin * PinFrom,const UTG_Pin * PinTo)
```

[Разбор связанной реализации](symbols-0818.md#sym-817364)

Комментарий исходника

```
Check that the connection from PinFrom to PInTO doesn't create a loop
```

<a id="sym-818355"></a>

## UTG_Graph::ArePinsCompatible

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 171 · prototype

```
UE_API bool UTG_Graph::ArePinsCompatible(const UTG_Pin * PinFrom,const UTG_Pin * PinTo,FName & ConverterKey)
```

[Разбор связанной реализации](symbols-0818.md#sym-817365)

Комментарий исходника

```
Are 2 Pins compatible ?
This function check that the 2 pins can be connected to each other in terms of their argument types
A non empty ConverterKey is also returned if required to achieve a conversion of the pin A to the pin B
The converterKey is then used during the evaluation to find the proper Converter
```

<a id="sym-818356"></a>

## UTG_Graph::RemovePinEdges

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 174 · prototype

```
UE_API void UTG_Graph::RemovePinEdges(UTG_Node & InNode,FTG_Name & InPin)
```

[Разбор связанной реализации](symbols-0818.md#sym-817366)

Комментарий исходника

```
Remove all the edges connected to the specified Pin
```

<a id="sym-818357"></a>

## UTG_Graph::RemoveEdge

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 177 · prototype

```
UE_API void UTG_Graph::RemoveEdge(UTG_Node & NodeFrom,FTG_Name & PinFrom,UTG_Node & NodeTo,FTG_Name & PinTo)
```

[Разбор связанной реализации](symbols-0818.md#sym-817367)

Комментарий исходника

```
Remove a particular edge
```

<a id="sym-818358"></a>

## UTG_Graph::Reset

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 180 · prototype

```
UE_API void UTG_Graph::Reset()
```

[Разбор связанной реализации](symbols-0818.md#sym-817342)

Комментарий исходника

```
Reset the graph empty, destroy any nodes or associated resources
```

<a id="sym-818359"></a>

## UTG_Graph::AppendParamsSignature

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 184 · prototype

```
UE_API void UTG_Graph::AppendParamsSignature(FTG_Arguments & InOutArguments,TArray<FTG_Id> & InParams,TArray<FTG_Id> & OutParams) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817368)

Комментарий исходника

```
Create a Signature from the current graph topology declaring the current Params as Arguments
The signature list the input and output pins of the graph
```

<a id="sym-818360"></a>

## UTG_Graph::GetNode

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 191 · function

```
UTG_Node * UTG_Graph::GetNode(FTG_Id NodeId)
```

AST · строки 191–191

```
191 Возвращает IsValidNode(NodeId) ? Nodes[NodeId.NodeIdx()] : nullptr
```

<a id="sym-818361"></a>

## UTG_Graph::GetNode

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 192 · function

```
const UTG_Node * UTG_Graph::GetNode(FTG_Id NodeId) const
```

AST · строки 192–192

```
192 Возвращает IsValidNode(NodeId) ? Nodes[NodeId.NodeIdx()] : nullptr
```

<a id="sym-818362"></a>

## UTG_Graph::GetPin

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 195 · function

```
UTG_Pin * UTG_Graph::GetPin(FTG_Id PinId)
```

AST · строки 195–195

```
195 Возвращает IsValidPin(PinId) ? Nodes[PinId.NodeIdx()]->Pins[PinId.PinIdx()].Get() : nullptr
```

<a id="sym-818363"></a>

## UTG_Graph::GetPin

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 196 · function

```
const UTG_Pin * UTG_Graph::GetPin(FTG_Id PinId) const
```

AST · строки 196–196

```
196 Возвращает IsValidPin(PinId) ? Nodes[PinId.NodeIdx()]->Pins[PinId.PinIdx()].Get() : nullptr
```

<a id="sym-818364"></a>

## UTG_Graph::GetNodeFromPinId

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 199 · function

```
UTG_Node * UTG_Graph::GetNodeFromPinId(FTG_Id PinId)
```

AST · строки 199–199

```
199 Возвращает GetNode( FTG_Id(PinId.NodeIdx()) )
```

<a id="sym-818365"></a>

## UTG_Graph::GetVar

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 202 · function

```
FTG_Var * UTG_Graph::GetVar(FTG_Id VarId)
```

AST · строки 202–202

```
202 Объявляет — UTG_Pin* Pin = GetPin(VarId);
202 Возвращает (Pin ? Pin->EditSelfVar() : nullptr)
```

<a id="sym-818366"></a>

## UTG_Graph::GetParamIds

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 208 · function

```
FTG_Ids UTG_Graph::GetParamIds() const
```

AST · строки 208–208

```
208 Объявляет — FTG_Ids Array;
208 Вызывает Params.GenerateValueArray(Array)
208 Возвращает Array
```

<a id="sym-818367"></a>

## UTG_Graph::GetParamNames

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 209 · function

```
TArray<FName> UTG_Graph::GetParamNames() const
```

AST · строки 209–209

```
209 Объявляет — TArray<FName> Array;
209 Вызывает Params.GenerateKeyArray(Array)
209 Возвращает Array
```

<a id="sym-818368"></a>

## UTG_Graph::GetParamName

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 211 · prototype

```
UE_API FName UTG_Graph::GetParamName(const FTG_Id & InParamId) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817378)

<a id="sym-818369"></a>

## UTG_Graph::GetInputParamIds

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 213 · prototype

```
UE_API FTG_Ids UTG_Graph::GetInputParamIds() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817379)

<a id="sym-818370"></a>

## UTG_Graph::GetOutputParamIds

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 214 · prototype

```
UE_API FTG_Ids UTG_Graph::GetOutputParamIds() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817381)

<a id="sym-818371"></a>

## UTG_Graph::FindParamPinId

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 217 · function

```
FTG_Id UTG_Graph::FindParamPinId(const FName & InName) const
```

AST · строки 217–217

```
217 Объявляет — auto* PinId = Params.Find(InName);
217 Возвращает (PinId ? (*PinId) : FTG_Id())
```

<a id="sym-818372"></a>

## UTG_Graph::FindParamPin

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 218 · function

```
const UTG_Pin * UTG_Graph::FindParamPin(const FName & InName) const
```

AST · строки 218–218

```
218 Возвращает GetPin(FindParamPinId(InName))
```

<a id="sym-818373"></a>

## UTG_Graph::FindParamPin

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 219 · function

```
UTG_Pin * UTG_Graph::FindParamPin(const FName & InName)
```

AST · строки 219–219

```
219 Возвращает GetPin(FindParamPinId(InName))
```

<a id="sym-818374"></a>

## UTG_Graph::GetOutputParamTextures

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 222 · prototype

```
UE_API int UTG_Graph::GetOutputParamTextures(TArray<FName> & OutNames,FTG_Ids & OutPinIds) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817393)

Комментарий исходника

```
Get the names and ids of the output params which are Textures
```

<a id="sym-818375"></a>

## UTG_Graph::ForEachNodes

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 225 · prototype

```
UE_API void UTG_Graph::ForEachNodes(std::function<void (const UTG_Node *,uint32)> visitor) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817383)

Комментарий исходника

```
Iterate through all the VALID nodes
```

<a id="sym-818376"></a>

## UTG_Graph::ForEachPins

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 228 · prototype

```
UE_API void UTG_Graph::ForEachPins(std::function<void (const UTG_Pin *,uint32,uint32)> visitor) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817384)

Комментарий исходника

```
Iterate through all the VALID pins
```

<a id="sym-818377"></a>

## UTG_Graph::ForEachVars

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 231 · prototype

```
UE_API void UTG_Graph::ForEachVars(std::function<void (const FTG_Var *,uint32,uint32)> visitor) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817386)

Комментарий исходника

```
Iterate through all the VALID vars
```

<a id="sym-818378"></a>

## UTG_Graph::ForEachParams

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 234 · prototype

```
UE_API void UTG_Graph::ForEachParams(std::function<void (const UTG_Pin *,uint32)> visitor) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817388)

Комментарий исходника

```
Iterate through all the VALID Param pins
```

<a id="sym-818379"></a>

## UTG_Graph::ForEachEdges

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 237 · prototype

```
UE_API void UTG_Graph::ForEachEdges(std::function<void (const UTG_Pin *,const UTG_Pin *)> visitor) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817389)

Комментарий исходника

```
Iterate through all the VALID edges
```

<a id="sym-818380"></a>

## UTG_Graph::ForEachOutputSettings

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 240 · prototype

```
UE_API void UTG_Graph::ForEachOutputSettings(std::function<void (const FTG_OutputSettings &)> visitor)
```

[Разбор связанной реализации](symbols-0818.md#sym-817391)

Комментарий исходника

```
Iterate through all the output settings
```

<a id="sym-818381"></a>

## UTG_Graph::GetOutputParamValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 250 · prototype

```
UE_API bool UTG_Graph::GetOutputParamValue(const FName & InName,FTG_Variant & OutVariant) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817395)

Комментарий исходника

```
Get the nammed <InName> output param value as FTG_Variant if it exists.
The value is collected in the <OutVariant> parameter if found.
return true if the correct nammed & typed param was found, false otherwise
```

<a id="sym-818382"></a>

## UTG_Graph::GetAllOutputParamValues

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 254 · prototype

```
UE_API int UTG_Graph::GetAllOutputParamValues(TArray<FTG_Variant> & OutVariants,TArray<FName> * OutNames=nullptr) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817396)

Комментарий исходника

```
Get all the output param's value as FTG_Variant
along with their names optionally
```

<a id="sym-818383"></a>

## UTG_Graph::GetInputParamsVarMap

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 257 · prototype

```
UE_API FTG_VarMap UTG_Graph::GetInputParamsVarMap()
```

[Разбор связанной реализации](symbols-0818.md#sym-817398)

Комментарий исходника

```
Get a map of input parameter vars from the graph
```

<a id="sym-818384"></a>

## UTG_Graph::SetInputParamsFromVarMap

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 260 · prototype

```
UE_API void UTG_Graph::SetInputParamsFromVarMap(FTG_VarMap InMap)
```

[Разбор связанной реализации](symbols-0818.md#sym-817399)

Комментарий исходника

```
Apply an override map of input parameter vars to the graph
```

<a id="sym-818385"></a>

## UTG_Graph::CollectOutputSettings

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 263 · prototype

```
UE_API void UTG_Graph::CollectOutputSettings(TMap<FTG_Id,FTG_OutputSettings> & OutExportSettingsMap) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817358)

Комментарий исходника

```
get a map of output settings from the graph
```

<a id="sym-818386"></a>

## UTG_Graph::SetOutputSettings

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 266 · prototype

```
UE_API void UTG_Graph::SetOutputSettings(const TMap<FTG_Id,FTG_OutputSettings> & OutputSettingsMap)
```

[Разбор связанной реализации](symbols-0818.md#sym-817360)

Комментарий исходника

```
Apply an override map of output settings to the graph
```

<a id="sym-818387"></a>

## UTG_Graph::GatherSourceNodes

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 275 · prototype

```
UE_API TArray<FTG_Id> UTG_Graph::GatherSourceNodes(const UTG_Node * Node) const
```

Комментарий исходника

```
Useful function to navigate the Node
Collect all the DIRECT nodes whose output pins which are
connected to the input pins of this node
```

<a id="sym-818388"></a>

## UTG_Graph::GatherAllSourceNodes

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 279 · prototype

```
UE_API TArray<FTG_Id> UTG_Graph::GatherAllSourceNodes(const UTG_Node * Node) const
```

Комментарий исходника

```
Useful function to navigate the Nodes
Collect all the nodes which are connecting directly or indirectly into the specified node
```

<a id="sym-818389"></a>

## UTG_Graph::Validate

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 284 · prototype

```
UE_API bool UTG_Graph::Validate(MixUpdateCyclePtr Cycle)
```

[Разбор связанной реализации](symbols-0818.md#sym-817362)

Комментарий исходника

```
Validate internal checks, warnings and errors, Returns true if Graph is valid and has no validation errors
```

<a id="sym-818390"></a>

## UTG_Graph::GetTraversal

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 287 · prototype

```
UE_API const FTG_GraphTraversal & UTG_Graph::GetTraversal() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817407)

Комментарий исходника

```
Access the traversal  (update it if needed)
```

<a id="sym-818391"></a>

## UTG_Graph::Traverse

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 297 · prototype

```
UE_API void UTG_Graph::Traverse(NodeVisitorFunction visitor,int32 graph_depth=0) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817408)

Комментарий исходника

```
Traverse!
```

<a id="sym-818392"></a>

## UTG_Graph::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 303 · prototype

```
UE_API void UTG_Graph::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817409)

Комментарий исходника

```
Evaluate the graph
Traverse every nodes in the traversal order and call the node's expression evaluate method
A configured evaluation context with a valid Cycle is required
Evaluation is concretely implemented in FTG_Evaluation struct
```

<a id="sym-818393"></a>

## UTG_Graph::GetExtraEditorNodes

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 306 · function

```
const TArray<TObjectPtr<UObject>> & UTG_Graph::GetExtraEditorNodes() const
```

Границы Ctags · строки 306–306

```
306 Возвращает ExtraEditorNodes
```

<a id="sym-818394"></a>

## UTG_Graph::SetExtraEditorNodes

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 307 · prototype

```
UE_API void UTG_Graph::SetExtraEditorNodes(const TArray<TObjectPtr<const UObject>> & InNodes)
```

[Разбор связанной реализации](symbols-0818.md#sym-817406)

<a id="sym-818395"></a>

## UTG_Graph::GatherOuterNodes

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 312 · prototype

```
UE_API void UTG_Graph::GatherOuterNodes(const TArray<FTG_Ids> & sourceNodesPerNode,TSet<FTG_Id> & nodeReservoirA,TSet<FTG_Id> & nodeReservoirB) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817402)

Комментарий исходника

```
Utility functions used to establish the traversal order
```

<a id="sym-818396"></a>

## UTG_Graph::EvalInOutPins

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 313 · prototype

```
UE_API void UTG_Graph::EvalInOutPins() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817403)

<a id="sym-818397"></a>

## UTG_Graph::EvalTraverseOrder

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 314 · prototype

```
UE_API void UTG_Graph::EvalTraverseOrder() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817405)

<a id="sym-818398"></a>

## UTG_Graph::Log

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 343 · prototype

```
UE_API void UTG_Graph::Log() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817410)

Комментарий исходника

```
Log the graph description to the log output buffer
```

<a id="sym-818399"></a>

## UTG_Graph::LogNodes

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 346 · prototype

```
UE_API FString UTG_Graph::LogNodes(FString InTab=TEXT ("")) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817411)

<a id="sym-818400"></a>

## UTG_Graph::LogParams

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 347 · prototype

```
UE_API FString UTG_Graph::LogParams(FString InTab=TEXT ("")) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817413)

<a id="sym-818401"></a>

## UTG_Graph::LogTraversal

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 348 · prototype

```
UE_API FString UTG_Graph::LogTraversal(FString InTab=TEXT ("")) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817416)

<a id="sym-818402"></a>

## UTG_Graph::LogVars

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 349 · prototype

```
UE_API FString UTG_Graph::LogVars(FString InTab=TEXT ("")) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817414)

<a id="sym-818403"></a>

## UTG_Graph::LogCall

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Graph.h, строка 350 · prototype

```
UE_API FString UTG_Graph::LogCall(const TArray<FTG_Id> & PinInputs,const TArray<FTG_Id> & PinOutputs,int32 InputLogWidth=10)
```

[Разбор связанной реализации](symbols-0818.md#sym-817418)

<a id="sym-818404"></a>

## FVarArgument::Serialize

Plugins/TextureGraph/Source/TextureGraph/Public/TG_GraphEvaluation.h, строка 25 · function

```
bool FVarArgument::Serialize(FArchive & Ar)
```

AST · строки 25–34

```
27 Вызывает FTG_Argument::StaticStruct()->SerializeItem(Ar, ((void*) &Argument), nullptr)
29 Вызывает Argument.SetPersistentSelfVar()
31 Вызывает Var.Serialize(Ar, FTG_Id(), Argument)
33 Возвращает true
```

<a id="sym-818405"></a>

## FTG_OutputVarMap::GetVar

Plugins/TextureGraph/Source/TextureGraph/Public/TG_GraphEvaluation.h, строка 55 · function

```
FTG_Var * FTG_OutputVarMap::GetVar(FName Name)
```

AST · строки 55–65

```
57 Объявляет — auto Element = VarArguments.Find(Name);
59 Если (Element)
61   Возвращает Element->Var
64 Возвращает nullptr
```

<a id="sym-818406"></a>

## FTG_OutputVarMap::GetVarArgument

Plugins/TextureGraph/Source/TextureGraph/Public/TG_GraphEvaluation.h, строка 67 · function

```
const FTG_Argument * FTG_OutputVarMap::GetVarArgument(FName Name)
```

AST · строки 67–77

```
69 Объявляет — auto Element = VarArguments.Find(Name);
71 Если (Element)
73   Возвращает &Element->Argument
76 Возвращает nullptr
```

<a id="sym-818407"></a>

## FTG_OutputVarMap::Empty

Plugins/TextureGraph/Source/TextureGraph/Public/TG_GraphEvaluation.h, строка 79 · function

```
void FTG_OutputVarMap::Empty()
```

Передаёт управление VarArguments.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает VarArguments.Empty()
```

<a id="sym-818408"></a>

## FTG_VarMap::GetVar

Plugins/TextureGraph/Source/TextureGraph/Public/TG_GraphEvaluation.h, строка 93 · function

```
FTG_Var * FTG_VarMap::GetVar(FName Name)
```

AST · строки 93–103

```
95 Объявляет — auto Element = VarArguments.Find(Name);
97 Если (Element)
99   Возвращает &Element->Var
102 Возвращает nullptr
```

<a id="sym-818409"></a>

## FTG_VarMap::GetVarArgument

Plugins/TextureGraph/Source/TextureGraph/Public/TG_GraphEvaluation.h, строка 105 · function

```
const FTG_Argument * FTG_VarMap::GetVarArgument(FName Name)
```

AST · строки 105–115

```
107 Объявляет — auto Element = VarArguments.Find(Name);
109 Если (Element)
111   Возвращает &Element->Argument
114 Возвращает nullptr
```

<a id="sym-818410"></a>

## FTG_VarMap::Empty

Plugins/TextureGraph/Source/TextureGraph/Public/TG_GraphEvaluation.h, строка 117 · function

```
void FTG_VarMap::Empty()
```

Передаёт управление VarArguments.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает VarArguments.Empty()
```

<a id="sym-818411"></a>

## FTG_EvaluationContext::IsTweaking

Plugins/TextureGraph/Source/TextureGraph/Public/TG_GraphEvaluation.h, строка 149 · function

```
bool FTG_EvaluationContext::IsTweaking() const
```

AST · строки 149–152

```
151 Возвращает Cycle ? Cycle->IsTweaking() : false
```

<a id="sym-818412"></a>

## FTG_Evaluation::EvaluateGraph

Plugins/TextureGraph/Source/TextureGraph/Public/TG_GraphEvaluation.h, строка 163 · prototype

```
UE_API void FTG_Evaluation::EvaluateGraph(UTG_Graph * InGraph,FTG_EvaluationContext * Context)
```

[Разбор связанной реализации](symbols-0818.md#sym-817456)

<a id="sym-818413"></a>

## FTG_Evaluation::EvaluateNodeArray

Plugins/TextureGraph/Source/TextureGraph/Public/TG_GraphEvaluation.h, строка 164 · prototype

```
UE_API void FTG_Evaluation::EvaluateNodeArray(UTG_Node * InNode,const TArray<TObjectPtr<UTG_Pin>> & ArrayInputs,const TArray<TObjectPtr<UTG_Pin>> & NonArrayPins,int MaxCount,FTG_EvaluationContext * Context)
```

[Разбор связанной реализации](symbols-0818.md#sym-817458)

<a id="sym-818414"></a>

## FTG_Evaluation::EvaluateNode

Plugins/TextureGraph/Source/TextureGraph/Public/TG_GraphEvaluation.h, строка 166 · prototype

```
UE_API void FTG_Evaluation::EvaluateNode(UTG_Node * InNode,FTG_EvaluationContext * Context)
```

[Разбор связанной реализации](symbols-0818.md#sym-817459)

<a id="sym-818415"></a>

## FTG_Evaluation::TransferVarToPin

Plugins/TextureGraph/Source/TextureGraph/Public/TG_GraphEvaluation.h, строка 168 · prototype

```
UE_API void FTG_Evaluation::TransferVarToPin(UTG_Pin * InPin,FTG_EvaluationContext * Context,int Index)
```

[Разбор связанной реализации](symbols-0818.md#sym-817420)

<a id="sym-818416"></a>

## FTG_Evaluation::FilterArrayInputs

Plugins/TextureGraph/Source/TextureGraph/Public/TG_GraphEvaluation.h, строка 169 · prototype

```
UE_API int FTG_Evaluation::FilterArrayInputs(FTG_EvaluationContext * InContext,const TArray<TObjectPtr<UTG_Pin>> & InPins,TArray<TObjectPtr<UTG_Pin>> & ArrayPins,TArray<TObjectPtr<UTG_Pin>> & NonArrayPins)
```

[Разбор связанной реализации](symbols-0818.md#sym-817419)

<a id="sym-818417"></a>

## FTG_Evaluation::MakeConvertKey

Plugins/TextureGraph/Source/TextureGraph/Public/TG_GraphEvaluation.h, строка 184 · prototype

```
UE_API FName FTG_Evaluation::MakeConvertKey(FName From,FName To)
```

[Разбор связанной реализации](symbols-0818.md#sym-817453)

<a id="sym-818418"></a>

## FTG_Evaluation::MakeConvertKey

Plugins/TextureGraph/Source/TextureGraph/Public/TG_GraphEvaluation.h, строка 185 · prototype

```
UE_API FName FTG_Evaluation::MakeConvertKey(const FTG_Argument & ArgFrom,const FTG_Argument & ArgTo)
```

[Разбор связанной реализации](symbols-0818.md#sym-817454)

<a id="sym-818419"></a>

## FTG_Evaluation::AreArgumentsCompatible

Plugins/TextureGraph/Source/TextureGraph/Public/TG_GraphEvaluation.h, строка 197 · prototype

```
UE_API bool FTG_Evaluation::AreArgumentsCompatible(const FTG_Argument & ArgFrom,const FTG_Argument & ArgTo,FName & ConverterKey)
```

[Разбор связанной реализации](symbols-0818.md#sym-817455)

<a id="sym-818420"></a>

## TG_Hash

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Hash.h, строка 8 · prototype

```
FTG_Hash TG_Hash(FTG_Hash H)
```

[Разбор связанной реализации](symbols-0818.md#sym-817461)

<a id="sym-818421"></a>

## TG_HashName

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Hash.h, строка 9 · prototype

```
FTG_Hash TG_HashName(FTG_Name & Name)
```

[Разбор связанной реализации](symbols-0818.md#sym-817460)

<a id="sym-818422"></a>

## FTG_HelperFunctions::InitTargets

Plugins/TextureGraph/Source/TextureGraph/Public/TG_HelperFunctions.h, строка 20 · prototype

```
UE_API void FTG_HelperFunctions::InitTargets(UTextureGraphBase * InTextureGraph)
```

[Разбор связанной реализации](symbols-0818.md#sym-817472)

<a id="sym-818423"></a>

## FTG_HelperFunctions::GetTexturedOutputs

Plugins/TextureGraph/Source/TextureGraph/Public/TG_HelperFunctions.h, строка 21 · prototype

```
UE_API TArray<BlobPtr> FTG_HelperFunctions::GetTexturedOutputs(const UTG_Node * Node,FTG_EvaluationContext * TextureConversionContext=nullptr)
```

[Разбор связанной реализации](symbols-0818.md#sym-817464)

<a id="sym-818424"></a>

## FTG_HelperFunctions::EnsureOutputIsTexture

Plugins/TextureGraph/Source/TextureGraph/Public/TG_HelperFunctions.h, строка 23 · prototype

```
UE_API void FTG_HelperFunctions::EnsureOutputIsTexture(MixUpdateCyclePtr Cycle,UTG_Node * OutputNode)
```

[Разбор связанной реализации](symbols-0818.md#sym-817465)

<a id="sym-818425"></a>

## FTG_HelperFunctions::InitExportBatch

Plugins/TextureGraph/Source/TextureGraph/Public/TG_HelperFunctions.h, строка 25 · prototype

```
UE_API JobBatchPtr FTG_HelperFunctions::InitExportBatch(UTextureGraphBase * InTextureGraph,FString ExportPath,FString AssetName,FExportSettings & TargetExportSettings,bool OverrideExportPath,bool OverwriteTextures,bool ExportAllOutputs,bool bSave)
```

[Разбор связанной реализации](symbols-0818.md#sym-817466)

<a id="sym-818426"></a>

## FTG_HelperFunctions::ExportAsync

Plugins/TextureGraph/Source/TextureGraph/Public/TG_HelperFunctions.h, строка 26 · prototype

```
UE_API AsyncInt FTG_HelperFunctions::ExportAsync(UTextureGraphBase * InTextureGraph,FString ExportPath,FString AssetName,FExportSettings & TargetExportSettings,bool OverrideExportPath,bool OverwriteTextures=true,bool ExportAllOutputs=false,bool bSave=true)
```

[Разбор связанной реализации](symbols-0818.md#sym-817468)

<a id="sym-818427"></a>

## FTG_HelperFunctions::InitRenderBatch

Plugins/TextureGraph/Source/TextureGraph/Public/TG_HelperFunctions.h, строка 28 · prototype

```
UE_API JobBatchPtr FTG_HelperFunctions::InitRenderBatch(UTextureGraphBase * InTextureGraph,JobBatchPtr ExistingBatch=nullptr)
```

[Разбор связанной реализации](symbols-0818.md#sym-817473)

<a id="sym-818428"></a>

## FTG_HelperFunctions::RenderAsync

Plugins/TextureGraph/Source/TextureGraph/Public/TG_HelperFunctions.h, строка 29 · prototype

```
UE_API AsyncBool FTG_HelperFunctions::RenderAsync(UTextureGraphBase * InTextureGraph,JobBatchPtr ExistingBatch=nullptr)
```

[Разбор связанной реализации](symbols-0818.md#sym-817474)

<a id="sym-818429"></a>

## FTG_HelperFunctions::GetOutputsOfType

Plugins/TextureGraph/Source/TextureGraph/Public/TG_HelperFunctions.h, строка 32 · function

```
TArray<T_Type> FTG_HelperFunctions::GetOutputsOfType(const UTG_Node * Node)
```

AST · строки 32–52

```
34 Объявляет — TArray<T_Type> Outputs;
36 Если (Node)
38   Объявляет — auto OutPinIds = Node->GetOutputPinIds();
39   Перебор — for (auto Id : OutPinIds)
43     Объявляет — auto Pin = Node->GetGraph()->GetPin(Id);
44     Объявляет — T_Type Output;
45     Вызывает Pin->GetValue(Output)
47     Вызывает Outputs.Add(Output)
51 Возвращает Outputs
```

<a id="sym-818430"></a>

## FTG_Material::GENERATED_USTRUCT_BODY

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Material.h, строка 14 · prototype

```
FTG_Material::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-818431"></a>

## FTG_Material::FTG_Material

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Material.h, строка 20 · prototype

```
FTG_Material::FTG_Material()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-818432"></a>

## FTG_Material::FTG_Material

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Material.h, строка 21 · prototype

```
FTG_Material::FTG_Material(const FTG_Material & InSrc)
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-818433"></a>

## FTG_Material::operator =

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Material.h, строка 22 · prototype

```
FTG_Material & FTG_Material::operator =(const FTG_Material & RHS)
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-818434"></a>

## FTG_Material::IsValid

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Material.h, строка 26 · prototype

```
UE_API bool FTG_Material::IsValid() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817483)

Комментарий исходника

```
Check that the referenced asset is valid.
If true, the GetMaterial call will NOT return nullptr
```

<a id="sym-818435"></a>

## FTG_Material::GetMaterial

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Material.h, строка 30 · prototype

```
UE_API UMaterialInterface * FTG_Material::GetMaterial() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817484)

Комментарий исходника

```
Access the referenced Material asset
return a valid MaterialInterface object or null if the reference is invalid.
```

<a id="sym-818436"></a>

## FTG_Material::SetMaterial

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Material.h, строка 33 · prototype

```
UE_API void FTG_Material::SetMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0818.md#sym-817485)

Комментарий исходника

```
Assign the referenced asset from an actual UMaterialInsterface* live object
```

<a id="sym-818437"></a>

## FTG_Material::Serialize

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Material.h, строка 35 · prototype

```
UE_API bool FTG_Material::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0818.md#sym-817488)

<a id="sym-818438"></a>

## FTG_Material::operator ==

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Material.h, строка 37 · prototype

```
bool FTG_Material::operator ==(const FTG_Material & RHS) const
```

Явное объявление · строки 37–37

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-818439"></a>

## FTG_Material::ResetTexturePath

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Material.h, строка 38 · prototype

```
UE_API void FTG_Material::ResetTexturePath()
```

[Разбор связанной реализации](symbols-0818.md#sym-817486)

<a id="sym-818440"></a>

## FTG_Material::InitFromString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Material.h, строка 40 · function

```
void FTG_Material::InitFromString(const FString & StrVal)
```

AST · строки 40–44

```
42 Объявляет — FOutputDeviceNull NullOut;
43 Вызывает FTG_Material::StaticStruct()->ImportText(*StrVal, this, /*OwnerObject*/nullptr, 0, &NullOut, FTG_Material::StaticStruct()->GetName(), /*bAllowNativeOverride*/true)
```

<a id="sym-818441"></a>

## FTG_Material::ToString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Material.h, строка 45 · function

```
FString FTG_Material::ToString() const
```

AST · строки 45–50

```
47 Объявляет — FString ExportString;
48 Вызывает FTG_Material::StaticStruct()->ExportText(ExportString, this, this, /*OwnerObject*/nullptr, /*PortFlags*/0, /*ExportRootScope*/nullptr)
49 Возвращает ExportString
```

<a id="sym-818442"></a>

## UTG_Node::Construct

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 60 · prototype

```
UE_API void UTG_Node::Construct(UTG_Expression * InExpression)
```

[Разбор связанной реализации](symbols-0818.md#sym-817505)

<a id="sym-818443"></a>

## UTG_Node::Initialize

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 67 · prototype

```
UE_API void UTG_Node::Initialize(FTG_Id Id)
```

[Разбор связанной реализации](symbols-0818.md#sym-817507)

Комментарий исходника

```
Initialize the node after being created from the graph or unserialized
This is when the Graph assign itself and the Id to the node
The expression member must be valid:
- assigned with the Construct call above for a brand new node
- or recovered from serialization
```

<a id="sym-818444"></a>

## UTG_Node::GetPinArguments

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 71 · prototype

```
UE_API FTG_Arguments UTG_Node::GetPinArguments() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817541)

Комментарий исходника

```
Evaluate the arguments array deduced from the current array of Pins and the arguments
This is used to compare the validity of the PIn's against the Expression signature
```

<a id="sym-818445"></a>

## UTG_Node::CheckPinSignatureAgainstExpression

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 75 · prototype

```
UE_API bool UTG_Node::CheckPinSignatureAgainstExpression() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817542)

Комментарий исходника

```
Check that the node signature deduced from the pin's array is the same as the signature from the Expression
return false if it is not the case, true otherwise
```

<a id="sym-818446"></a>

## UTG_Node::Serialize

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 80 · prototype

```
UE_API void UTG_Node::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0818.md#sym-817506)

Комментарий исходника

```
Override Serialize method of UObject
```

<a id="sym-818447"></a>

## UTG_Node::GetGraph

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 83 · prototype

```
UE_API UTG_Graph * UTG_Node::GetGraph() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817489)

Комментарий исходника

```
The Graph in which this node exists
```

<a id="sym-818448"></a>

## UTG_Node::GetExpression

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 86 · function

```
UTG_Expression * UTG_Node::GetExpression() const
```

AST · строки 86–86

```
86 Возвращает Expression
```

<a id="sym-818449"></a>

## UTG_Node::GetId

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 89 · function

```
FTG_Id UTG_Node::GetId() const
```

AST · строки 89–89

```
89 Возвращает Id
```

<a id="sym-818450"></a>

## UTG_Node::Validate

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 92 · prototype

```
UE_API bool UTG_Node::Validate(MixUpdateCyclePtr Cycle)
```

[Разбор связанной реализации](symbols-0818.md#sym-817490)

Комментарий исходника

```
Validate internal checks, warnings and errors
```

<a id="sym-818451"></a>

## UTG_Node::GetNodeName

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 95 · prototype

```
UE_API FTG_Name UTG_Node::GetNodeName() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817491)

Комментарий исходника

```
Node name is the title name of the inner expression
```

<a id="sym-818452"></a>

## UTG_Node::GetSignature

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 101 · prototype

```
UE_API const FTG_Signature & UTG_Node::GetSignature() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817498)

<a id="sym-818453"></a>

## UTG_Node::HasInputs

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 103 · function

```
bool UTG_Node::HasInputs() const
```

AST · строки 103–103

```
103 Возвращает GetSignature().HasInputs()
```

<a id="sym-818454"></a>

## UTG_Node::HasOutputs

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 104 · function

```
bool UTG_Node::HasOutputs() const
```

AST · строки 104–104

```
104 Возвращает GetSignature().HasOutputs()
```

<a id="sym-818455"></a>

## UTG_Node::HasPrivates

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 105 · function

```
bool UTG_Node::HasPrivates() const
```

AST · строки 105–105

```
105 Возвращает GetSignature().HasPrivates()
```

<a id="sym-818456"></a>

## UTG_Node::IsParam

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 107 · function

```
bool UTG_Node::IsParam() const
```

AST · строки 107–107

```
107 Возвращает GetSignature().IsParam()
```

<a id="sym-818457"></a>

## UTG_Node::IsInputParam

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 108 · function

```
bool UTG_Node::IsInputParam() const
```

AST · строки 108–108

```
108 Возвращает GetSignature().IsInputParam()
```

<a id="sym-818458"></a>

## UTG_Node::IsOutputParam

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 109 · function

```
bool UTG_Node::IsOutputParam() const
```

AST · строки 109–109

```
109 Возвращает GetSignature().IsOutputParam()
```

<a id="sym-818459"></a>

## UTG_Node::ForEachInputPins

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 120 · prototype

```
UE_API int32 UTG_Node::ForEachInputPins(std::function<void (const UTG_Pin *,uint32)> visitor) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817508)

Комментарий исходника

```
Iterate through all the Input OR Output pins in this node, return the number traversed
```

<a id="sym-818460"></a>

## UTG_Node::ForEachOutputPins

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 121 · prototype

```
UE_API int32 UTG_Node::ForEachOutputPins(std::function<void (const UTG_Pin *,uint32)> visitor) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817509)

<a id="sym-818461"></a>

## UTG_Node::GetInputPins

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 124 · prototype

```
UE_API int32 UTG_Node::GetInputPins(TArray<const UTG_Pin * > & OutPins) const
```

Комментарий исходника

```
Collect the input / output pins
```

<a id="sym-818462"></a>

## UTG_Node::GetOutputPins

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 125 · prototype

```
UE_API int32 UTG_Node::GetOutputPins(TArray<const UTG_Pin * > & OutPins) const
```

Реализация для этой записи пока не установлена.

<a id="sym-818463"></a>

## UTG_Node::GetInputPins

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 126 · prototype

```
UE_API int32 UTG_Node::GetInputPins(TArray<UTG_Pin * > & OutPins) const
```

Реализация для этой записи пока не установлена.

<a id="sym-818464"></a>

## UTG_Node::GetOutputPins

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 127 · prototype

```
UE_API int32 UTG_Node::GetOutputPins(TArray<UTG_Pin * > & OutPins) const
```

Реализация для этой записи пока не установлена.

<a id="sym-818465"></a>

## UTG_Node::GetInputPinIdAt

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 130 · prototype

```
UE_API FTG_Id UTG_Node::GetInputPinIdAt(FTG_Index inIndex) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817519)

Комментарий исходника

```
Get pin Id from index in each scope
```

<a id="sym-818466"></a>

## UTG_Node::GetOutputPinIdAt

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 131 · prototype

```
UE_API FTG_Id UTG_Node::GetOutputPinIdAt(FTG_Index outIndex) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817520)

<a id="sym-818467"></a>

## UTG_Node::GetPrivatePinIdAt

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 132 · prototype

```
UE_API FTG_Id UTG_Node::GetPrivatePinIdAt(FTG_Index privateIndex) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817521)

<a id="sym-818468"></a>

## UTG_Node::GetInputPinIds

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 134 · prototype

```
UE_API TArray<FTG_Id> UTG_Node::GetInputPinIds() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817523)

<a id="sym-818469"></a>

## UTG_Node::GetOutputPinIds

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 135 · prototype

```
UE_API TArray<FTG_Id> UTG_Node::GetOutputPinIds() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817524)

<a id="sym-818470"></a>

## UTG_Node::GetPrivatePinIds

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 136 · prototype

```
UE_API TArray<FTG_Id> UTG_Node::GetPrivatePinIds() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817525)

<a id="sym-818471"></a>

## UTG_Node::GetPinId

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 139 · prototype

```
UE_API FTG_Id UTG_Node::GetPinId(FName Name) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817518)

Комментарий исходника

```
Get/Find the Pin Id for Pins of this Node from its Argument Name
```

<a id="sym-818472"></a>

## UTG_Node::GetInputPinID

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 140 · prototype

```
UE_API FTG_Id UTG_Node::GetInputPinID(FTG_Name & Name) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817526)

<a id="sym-818473"></a>

## UTG_Node::GetOutputPinID

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 141 · prototype

```
UE_API FTG_Id UTG_Node::GetOutputPinID(FTG_Name & Name) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817527)

<a id="sym-818474"></a>

## UTG_Node::GetPrivatePinID

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 142 · prototype

```
UE_API FTG_Id UTG_Node::GetPrivatePinID(FTG_Name & Name) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817528)

<a id="sym-818475"></a>

## UTG_Node::GetInputPinAt

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 144 · prototype

```
UE_API UTG_Pin * UTG_Node::GetInputPinAt(FTG_Index inIndex) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817533)

<a id="sym-818476"></a>

## UTG_Node::GetOutputPinAt

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 145 · prototype

```
UE_API UTG_Pin * UTG_Node::GetOutputPinAt(FTG_Index outIndex) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817534)

<a id="sym-818477"></a>

## UTG_Node::GetPrivatePinAt

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 146 · prototype

```
UE_API UTG_Pin * UTG_Node::GetPrivatePinAt(FTG_Index privateIndex) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817535)

<a id="sym-818478"></a>

## UTG_Node::GetPin

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 148 · prototype

```
UE_API UTG_Pin * UTG_Node::GetPin(FName Name) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817529)

<a id="sym-818479"></a>

## UTG_Node::GetInputPin

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 149 · prototype

```
UE_API UTG_Pin * UTG_Node::GetInputPin(FTG_Name & name) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817530)

<a id="sym-818480"></a>

## UTG_Node::GetOutputPin

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 150 · prototype

```
UE_API UTG_Pin * UTG_Node::GetOutputPin(FTG_Name & name) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817531)

<a id="sym-818481"></a>

## UTG_Node::GetPrivatePin

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 151 · prototype

```
UE_API UTG_Pin * UTG_Node::GetPrivatePin(FTG_Name & name) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817532)

<a id="sym-818482"></a>

## UTG_Node::GetPin

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 153 · prototype

```
UE_API UTG_Pin * UTG_Node::GetPin(FTG_Id pinID) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817536)

<a id="sym-818483"></a>

## UTG_Node::GetInputVarIds

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 155 · prototype

```
UE_API TArray<FTG_Id> UTG_Node::GetInputVarIds() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817537)

<a id="sym-818484"></a>

## UTG_Node::GetOutputVarIds

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 156 · prototype

```
UE_API TArray<FTG_Id> UTG_Node::GetOutputVarIds() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817538)

<a id="sym-818485"></a>

## UTG_Node::GetAllOutputValues

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 165 · prototype

```
UE_API int UTG_Node::GetAllOutputValues(TArray<FTG_Variant> & OutVariants,TArray<FName> * OutNames=nullptr) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817544)

Комментарий исходника

```
Get all the output's values which are compatible with FTG_Variant
along with their names optionally
```

<a id="sym-818486"></a>

## UTG_Node::GetAllOutputValues

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 169 · prototype

```
UE_API int UTG_Node::GetAllOutputValues(TArray<FTG_Texture> & OutTextures,TArray<FName> * OutNames=nullptr) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817545)

Комментарий исходника

```
Get all the output's values which are compatible with FTG_Texture
along with their names optionally
```

<a id="sym-818487"></a>

## UTG_Node::GetExpressionCommonInputVariantType

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 173 · prototype

```
UE_API FTG_Variant::EType UTG_Node::GetExpressionCommonInputVariantType() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817543)

Комментарий исходника

```
Get the current common input variant type of the expression
only valid for expression with FTG_Variant arguments
```

<a id="sym-818488"></a>

## UTG_Node::OnPinConnectionUndo

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 175 · prototype

```
UE_API void UTG_Node::OnPinConnectionUndo(FTG_Id InPinId)
```

[Разбор связанной реализации](symbols-0818.md#sym-817504)

<a id="sym-818489"></a>

## UTG_Node::GetPinAliasNames

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 182 · prototype

```
UE_API TArray<FName> UTG_Node::GetPinAliasNames(uint8 AccessFilter=0) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817495)

Комментарий исходника

```
Return the array of alias name of all the pins
Can be filtered based on the argument access type bitfield
Default is not filtered, aka AccessFilter is 0
```

<a id="sym-818490"></a>

## UTG_Node::ValidateGeneratePinAliasName

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 191 · prototype

```
UE_API FName UTG_Node::ValidateGeneratePinAliasName(FName CandidateName,const FTG_Id & PinId) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817496)

Комментарий исходника

```
Check that a candidate Pin's alias name is unique in the Node's Pins
And in the Graph's Param Pins if it is a Param.
If not edit it to propose a unique name that could work
return the CandidateName as is or the modified version
This is meant to be used from within the Pin::SetAliasName call
or when a new pin is allocated to make sure its default alias name doesn't collide in
the scope of the node or of the graph if it is a param
```

<a id="sym-818491"></a>

## UTG_Node::ValidateGenerateConformer

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 194 · prototype

```
UE_API void UTG_Node::ValidateGenerateConformer(UTG_Pin * NewPin)
```

[Разбор связанной реализации](symbols-0818.md#sym-817497)

Комментарий исходника

```
Validate that the node conforms to a conformant function coming from the Expression
```

<a id="sym-818492"></a>

## UTG_Node::NotifyGraphOfNodeChange

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 197 · prototype

```
UE_API void UTG_Node::NotifyGraphOfNodeChange(bool bIsTweaking)
```

[Разбор связанной реализации](symbols-0818.md#sym-817499)

Комментарий исходника

```
Trigger notification to the graph that the node pin's value (default input or output) has changed
```

<a id="sym-818493"></a>

## UTG_Node::OnExpressionChangedWithoutVar

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 202 · prototype

```
UE_API void UTG_Node::OnExpressionChangedWithoutVar(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0818.md#sym-817500)

<a id="sym-818494"></a>

## UTG_Node::OnSignatureChanged

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 203 · prototype

```
UE_API void UTG_Node::OnSignatureChanged()
```

[Разбор связанной реализации](symbols-0818.md#sym-817501)

<a id="sym-818495"></a>

## UTG_Node::OnPinRenamed

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 204 · prototype

```
UE_API void UTG_Node::OnPinRenamed(FTG_Id InPinId,FName OldName)
```

[Разбор связанной реализации](symbols-0818.md#sym-817502)

<a id="sym-818496"></a>

## UTG_Node::OnPinConnectionChanged

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 206 · prototype

```
UE_API void UTG_Node::OnPinConnectionChanged(FTG_Id InPinId,FTG_Id OldPinId,FTG_Id NewPinId)
```

[Разбор связанной реализации](symbols-0818.md#sym-817503)

<a id="sym-818497"></a>

## UTG_Node::PostEditChangeProperty

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 209 · prototype

```
UE_API void UTG_Node::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0818.md#sym-817492)

<a id="sym-818498"></a>

## UTG_Node::PostEditUndo

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 210 · prototype

```
UE_API void UTG_Node::PostEditUndo()
```

[Разбор связанной реализации](symbols-0818.md#sym-817493)

<a id="sym-818499"></a>

## UTG_Node::OnPostUndo

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 211 · prototype

```
UE_API void UTG_Node::OnPostUndo()
```

[Разбор связанной реализации](symbols-0818.md#sym-817494)

<a id="sym-818500"></a>

## UTG_Node::LogHead

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 224 · prototype

```
UE_API FString UTG_Node::LogHead() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817539)

Комментарий исходника

```
Logging Utilities
```

<a id="sym-818501"></a>

## UTG_Node::LogPins

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Node.h, строка 225 · prototype

```
UE_API FString UTG_Node::LogPins(FString Tab) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817540)

<a id="sym-818502"></a>

## FOutputExpressionInfo::operator ==

Plugins/TextureGraph/Source/TextureGraph/Public/TG_OutputSettings.h, строка 27 · function

```
bool FOutputExpressionInfo::operator ==(const FOutputExpressionInfo & Other) const
```

Результат определяет оператор == для левого операнда OutputName и правого операнда Other.OutputName.

AST · строки 27–30

```
29 Возвращает OutputName == Other.OutputName
```

<a id="sym-818503"></a>

## FTG_OutputSettings::GENERATED_USTRUCT_BODY

Plugins/TextureGraph/Source/TextureGraph/Public/TG_OutputSettings.h, строка 46 · prototype

```
FTG_OutputSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-818504"></a>

## FTG_OutputSettings::GetFullOutputName

Plugins/TextureGraph/Source/TextureGraph/Public/TG_OutputSettings.h, строка 90 · function

```
FString FTG_OutputSettings::GetFullOutputName()
```

AST · строки 90–90

```
90 Возвращает FString::Format(TEXT("{0}"), { BaseName.ToString()})
```

<a id="sym-818505"></a>

## FTG_OutputSettings::operator ==

Plugins/TextureGraph/Source/TextureGraph/Public/TG_OutputSettings.h, строка 93 · function

```
bool FTG_OutputSettings::operator ==(const FTG_OutputSettings & Other) const
```

AST · строки 93–96

```
95 Возвращает OutputName == Other.OutputName && BaseName == Other.BaseName
```

<a id="sym-818506"></a>

## FTG_OutputSettings::Initialize

Plugins/TextureGraph/Source/TextureGraph/Public/TG_OutputSettings.h, строка 98 · prototype

```
UE_API void FTG_OutputSettings::Initialize(FString PathName,FName InName="Output")
```

[Разбор связанной реализации](symbols-0818.md#sym-817549)

<a id="sym-818507"></a>

## FTG_OutputSettings::InitFromString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_OutputSettings.h, строка 100 · function

```
void FTG_OutputSettings::InitFromString(const FString & StrVal)
```

AST · строки 100–104

```
102 Объявляет — FOutputDeviceNull NullOut;
103 Вызывает FTG_OutputSettings::StaticStruct()->ImportText(*StrVal, this, /*OwnerObject*/nullptr, 0, &NullOut, FTG_OutputSettings::StaticStruct()->GetName(), /*bAllowNativeOverride*/true)
```

<a id="sym-818508"></a>

## FTG_OutputSettings::ToString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_OutputSettings.h, строка 106 · function

```
FString FTG_OutputSettings::ToString() const
```

AST · строки 106–111

```
108 Объявляет — FString ExportString;
109 Вызывает FTG_OutputSettings::StaticStruct()->ExportText(ExportString, this, this, /*OwnerObject*/nullptr, /*PortFlags*/0, /*ExportRootScope*/nullptr)
110 Возвращает ExportString
```

<a id="sym-818509"></a>

## FTG_OutputSettings::Set

Plugins/TextureGraph/Source/TextureGraph/Public/TG_OutputSettings.h, строка 113 · prototype

```
UE_API void FTG_OutputSettings::Set(int InWidth,int InHeight,FName Name="None",FName Path="None",ETG_TextureFormat Format=ETG_TextureFormat::BGRA8,ETG_TexturePresetType InTextureType=ETG_TexturePresetType::None,TextureCompressionSettings InCompression=TextureCompressionSettings::TC_Default,TextureGroup InLodGroup=TextureGroup::TEXTUREGROUP_World,bool InbSRGB=false)
```

[Разбор связанной реализации](symbols-0818.md#sym-817546)

<a id="sym-818510"></a>

## FTG_OutputSettings::OnSetTexturePresetType

Plugins/TextureGraph/Source/TextureGraph/Public/TG_OutputSettings.h, строка 116 · prototype

```
UE_API void FTG_OutputSettings::OnSetTexturePresetType(ETG_TexturePresetType Type)
```

[Разбор связанной реализации](symbols-0818.md#sym-817547)

<a id="sym-818511"></a>

## FTG_OutputSettings::Validate

Plugins/TextureGraph/Source/TextureGraph/Public/TG_OutputSettings.h, строка 117 · prototype

```
UE_API bool FTG_OutputSettings::Validate(FString & OutErrors) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817548)

<a id="sym-818512"></a>

## UTG_Pin::Construct

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 38 · prototype

```
UE_API void UTG_Pin::Construct(FTG_Id InId,const FTG_Argument & InArgument)
```

[Разбор связанной реализации](symbols-0818.md#sym-817553)

Комментарий исходника

```
Only accessible by UTG_Graph when allocating a new Pin.
```

<a id="sym-818513"></a>

## UTG_Pin::InitSelfVar

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 41 · prototype

```
UE_API void UTG_Pin::InitSelfVar()
```

[Разбор связанной реализации](symbols-0818.md#sym-817554)

Комментарий исходника

```
Initialize the self var with the matching expression argument
```

<a id="sym-818514"></a>

## UTG_Pin::ResetSelfVarDefault

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 43 · prototype

```
UE_API void UTG_Pin::ResetSelfVarDefault()
```

[Разбор связанной реализации](symbols-0818.md#sym-817555)

<a id="sym-818515"></a>

## UTG_Pin::RemapId

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 46 · prototype

```
UE_API void UTG_Pin::RemapId(FTG_Id InId)
```

[Разбор связанной реализации](symbols-0818.md#sym-817556)

Комментарий исходника

```
Used when remapping a pin to a different id, update the sefl Var if as well
```

<a id="sym-818516"></a>

## UTG_Pin::RemoveAllEdges

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 52 · prototype

```
UE_API void UTG_Pin::RemoveAllEdges()
```

[Разбор связанной реализации](symbols-0818.md#sym-817558)

Комментарий исходника

```
Should be protected, Used by TG_Graph when updating connections
These have NO side effects, they just update the Pin members.
```

<a id="sym-818517"></a>

## UTG_Pin::RemoveEdge

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 53 · prototype

```
UE_API void UTG_Pin::RemoveEdge(FTG_Id OtherPinId)
```

[Разбор связанной реализации](symbols-0818.md#sym-817559)

<a id="sym-818518"></a>

## UTG_Pin::AddEdge

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 54 · prototype

```
UE_API void UTG_Pin::AddEdge(FTG_Id OtherPinId)
```

[Разбор связанной реализации](symbols-0818.md#sym-817560)

<a id="sym-818519"></a>

## UTG_Pin::RemapEdgeId

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 55 · prototype

```
UE_API void UTG_Pin::RemapEdgeId(FTG_Id OldId,FTG_Id NewId)
```

[Разбор связанной реализации](symbols-0818.md#sym-817557)

<a id="sym-818520"></a>

## UTG_Pin::InstallInputVarConverterKey

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 57 · prototype

```
UE_API void UTG_Pin::InstallInputVarConverterKey(FName ConverterKey)
```

[Разбор связанной реализации](symbols-0818.md#sym-817561)

<a id="sym-818521"></a>

## UTG_Pin::RemoveInputVarConverterKey

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 58 · prototype

```
UE_API void UTG_Pin::RemoveInputVarConverterKey()
```

[Разбор связанной реализации](symbols-0818.md#sym-817562)

<a id="sym-818522"></a>

## UTG_Pin::NotifyPinSelfVarChanged

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 92 · prototype

```
UE_API void UTG_Pin::NotifyPinSelfVarChanged(bool bIsTweaking=false)
```

[Разбор связанной реализации](symbols-0818.md#sym-817566)

<a id="sym-818523"></a>

## UTG_Pin::PostEditChangeProperty

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 95 · prototype

```
UE_API void UTG_Pin::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0818.md#sym-817567)

<a id="sym-818524"></a>

## UTG_Pin::Serialize

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 99 · prototype

```
UE_API void UTG_Pin::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0818.md#sym-817552)

Комментарий исходника

```
Override serialization for conditional serialization of SelfVar
```

<a id="sym-818525"></a>

## UTG_Pin::Modify

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 101 · prototype

```
UE_API bool UTG_Pin::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0818.md#sym-817568)

<a id="sym-818526"></a>

## UTG_Pin::IsValid

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 104 · function

```
bool UTG_Pin::IsValid() const
```

Результат определяет оператор != для левого операнда Id и правого операнда FTG_Id::INVALID.

AST · строки 104–104

```
104 Возвращает Id != FTG_Id::INVALID
```

<a id="sym-818527"></a>

## UTG_Pin::GetNodePtr

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 106 · prototype

```
UE_API UTG_Node * UTG_Pin::GetNodePtr() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817551)

<a id="sym-818528"></a>

## UTG_Pin::GetNodeId

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 107 · prototype

```
UE_API FTG_Id UTG_Pin::GetNodeId() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817564)

<a id="sym-818529"></a>

## UTG_Pin::GetId

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 109 · function

```
FTG_Id UTG_Pin::GetId() const
```

AST · строки 109–109

```
109 Возвращает Id
```

<a id="sym-818530"></a>

## UTG_Pin::GetArgument

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 111 · function

```
FTG_Argument UTG_Pin::GetArgument() const
```

AST · строки 111–111

```
111 Возвращает Argument
```

<a id="sym-818531"></a>

## UTG_Pin::GetArgumentName

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 112 · function

```
FTG_Name UTG_Pin::GetArgumentName() const
```

AST · строки 112–112

```
112 Возвращает GetArgument().GetName()
```

<a id="sym-818532"></a>

## UTG_Pin::GetAliasName

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 114 · function

```
FName UTG_Pin::GetAliasName() const
```

AST · строки 114–114

```
114 Возвращает AliasName
```

<a id="sym-818533"></a>

## UTG_Pin::SetAliasName

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 115 · prototype

```
UE_API void UTG_Pin::SetAliasName(FName InAliasName)
```

[Разбор связанной реализации](symbols-0818.md#sym-817565)

<a id="sym-818534"></a>

## UTG_Pin::HasAliasName

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 116 · function

```
bool UTG_Pin::HasAliasName() const
```

AST · строки 116–116

```
116 Возвращает GetArgumentName() != AliasName
```

<a id="sym-818535"></a>

## UTG_Pin::GetArgumentType

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 118 · function

```
FTG_ArgumentType UTG_Pin::GetArgumentType() const
```

AST · строки 118–118

```
118 Возвращает GetArgument().GetType()
```

<a id="sym-818536"></a>

## UTG_Pin::IsInput

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 119 · function

```
bool UTG_Pin::IsInput() const
```

AST · строки 119–119

```
119 Возвращает GetArgument().IsInput()
```

<a id="sym-818537"></a>

## UTG_Pin::IsOutput

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 120 · function

```
bool UTG_Pin::IsOutput() const
```

AST · строки 120–120

```
120 Возвращает GetArgument().IsOutput()
```

<a id="sym-818538"></a>

## UTG_Pin::IsParam

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 121 · function

```
bool UTG_Pin::IsParam() const
```

AST · строки 121–121

```
121 Возвращает GetArgument().IsParam()
```

<a id="sym-818539"></a>

## UTG_Pin::IsSetting

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 122 · function

```
bool UTG_Pin::IsSetting() const
```

AST · строки 122–122

```
122 Возвращает GetArgument().IsSetting()
```

<a id="sym-818540"></a>

## UTG_Pin::IsPrivate

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 123 · function

```
bool UTG_Pin::IsPrivate() const
```

AST · строки 123–123

```
123 Возвращает GetArgument().IsPrivate()
```

<a id="sym-818541"></a>

## UTG_Pin::IsNotConnectable

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 124 · function

```
bool UTG_Pin::IsNotConnectable() const
```

AST · строки 124–124

```
124 Возвращает GetArgument().IsNotConnectable()
```

<a id="sym-818542"></a>

## UTG_Pin::GetArgumentCPPTypeName

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 126 · function

```
FName UTG_Pin::GetArgumentCPPTypeName() const
```

AST · строки 126–126

```
126 Возвращает GetArgument().GetCPPTypeName()
```

<a id="sym-818543"></a>

## UTG_Pin::GetEdges

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 128 · function

```
const TArray<FTG_Id> & UTG_Pin::GetEdges() const
```

Границы Ctags · строки 128–128

```
128 Возвращает Edges
```

<a id="sym-818544"></a>

## UTG_Pin::IsConnected

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 129 · function

```
bool UTG_Pin::IsConnected() const
```

AST · строки 129–129

```
129 Возвращает !Edges.IsEmpty()
```

<a id="sym-818545"></a>

## UTG_Pin::IsValidSelfVar

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 134 · function

```
bool UTG_Pin::IsValidSelfVar() const
```

Возвращает результат SelfVar.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает SelfVar.IsValid()
```

<a id="sym-818546"></a>

## UTG_Pin::GetSelfVar

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 135 · function

```
const FTG_Var * UTG_Pin::GetSelfVar() const
```

Применяет унарный оператор & к SelfVar и возвращает результат.

AST · строки 135–135

```
135 Возвращает &SelfVar
```

<a id="sym-818547"></a>

## UTG_Pin::EditSelfVar

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 136 · function

```
FTG_Var * UTG_Pin::EditSelfVar()
```

Применяет унарный оператор & к SelfVar и возвращает результат.

AST · строки 136–136

```
136 Возвращает &SelfVar
```

<a id="sym-818548"></a>

## UTG_Pin::GetSelfVarId

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 137 · function

```
FTG_Id UTG_Pin::GetSelfVarId() const
```

Возвращает результат GetId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает GetId()
```

<a id="sym-818549"></a>

## UTG_Pin::GetVarId

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 144 · function

```
FTG_Id UTG_Pin::GetVarId() const
```

AST · строки 144–144

```
144 Возвращает ((IsOutput() || Edges.IsEmpty()) ? GetId() : Edges[0])
```

<a id="sym-818550"></a>

## UTG_Pin::ConnectionNeedsConversion

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 148 · function

```
bool UTG_Pin::ConnectionNeedsConversion() const
```

AST · строки 148–148

```
148 Возвращает ((IsInput() || IsSetting()) && IsConnected() && !InputVarConverterKey.IsNone())
```

<a id="sym-818551"></a>

## UTG_Pin::GetInputVarConverterKey

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 149 · function

```
FName UTG_Pin::GetInputVarConverterKey() const
```

AST · строки 149–149

```
149 Возвращает InputVarConverterKey
```

<a id="sym-818552"></a>

## UTG_Pin::EditConvertedVar

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 153 · function

```
FTG_Var * UTG_Pin::EditConvertedVar()
```

Применяет унарный оператор & к ConvertedVar и возвращает результат.

AST · строки 153–153

```
153 Возвращает &ConvertedVar
```

<a id="sym-818553"></a>

## UTG_Pin::LogHead

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 155 · prototype

```
UE_API FString UTG_Pin::LogHead() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817572)

<a id="sym-818554"></a>

## UTG_Pin::Log

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 156 · prototype

```
UE_API FString UTG_Pin::Log(FString Tab) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817574)

<a id="sym-818555"></a>

## UTG_Pin::LogTooltip

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 157 · prototype

```
UE_API FString UTG_Pin::LogTooltip() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817573)

<a id="sym-818556"></a>

## UTG_Pin::GetExpressionProperty

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 161 · prototype

```
UE_API FProperty * UTG_Pin::GetExpressionProperty() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817569)

Комментарий исходника

```
Access the FProperty associated to this pin in the Expression::Class of the node
A valid FProperty is returned if it exists, null otherwise
```

<a id="sym-818557"></a>

## UTG_Pin::NeedsConformance

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 164 · function

```
bool UTG_Pin::NeedsConformance() const
```

Результат определяет оператор != для левого операнда ConformerFunctor и правого операнда nullptr.

AST · строки 164–164

```
164 Возвращает ConformerFunctor != nullptr
```

<a id="sym-818558"></a>

## UTG_Pin::Hash

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 167 · prototype

```
UE_API FTG_Hash UTG_Pin::Hash(const UTG_Pin & Pin)
```

[Разбор связанной реализации](symbols-0818.md#sym-817563)

Комментарий исходника

```
Hashing
```

<a id="sym-818559"></a>

## UTG_Pin::Hash

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 168 · function

```
FTG_Hash UTG_Pin::Hash() const
```

Возвращает результат Hash с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–168

```
168 Возвращает Hash(*this)
```

<a id="sym-818560"></a>

## UTG_Pin::IsArgScalar

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 172 · function

```
bool UTG_Pin::IsArgScalar() const
```

Возвращает результат Argument.IsScalar без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает Argument.IsScalar()
```

<a id="sym-818561"></a>

## UTG_Pin::IsArgBool

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 173 · function

```
bool UTG_Pin::IsArgBool() const
```

Возвращает результат Argument.IsBool без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–173

```
173 Возвращает Argument.IsBool()
```

<a id="sym-818562"></a>

## UTG_Pin::IsArgString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 174 · function

```
bool UTG_Pin::IsArgString() const
```

Возвращает результат Argument.IsString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–174

```
174 Возвращает Argument.IsString()
```

<a id="sym-818563"></a>

## UTG_Pin::IsArgColor

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 175 · function

```
bool UTG_Pin::IsArgColor() const
```

Возвращает результат Argument.IsColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–175

```
175 Возвращает Argument.IsColor()
```

<a id="sym-818564"></a>

## UTG_Pin::IsArgVector

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 176 · function

```
bool UTG_Pin::IsArgVector() const
```

Возвращает результат Argument.IsVector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–176

```
176 Возвращает Argument.IsVector()
```

<a id="sym-818565"></a>

## UTG_Pin::IsArgArray

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 177 · function

```
bool UTG_Pin::IsArgArray() const
```

AST · строки 177–177

```
177 Возвращает Argument.IsArray() || (GetSelfVar() && GetSelfVar()->IsArray())
```

<a id="sym-818566"></a>

## UTG_Pin::IsArgTextureArray

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 178 · function

```
bool UTG_Pin::IsArgTextureArray() const
```

AST · строки 178–178

```
178 Возвращает IsArgArray() && GetSelfVar() && GetSelfVar()->GetAs<FTG_VariantArray>().IsTexture()
```

<a id="sym-818567"></a>

## UTG_Pin::IsArgTexture

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 179 · function

```
bool UTG_Pin::IsArgTexture() const
```

Возвращает результат Argument.IsTexture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает Argument.IsTexture()
```

<a id="sym-818568"></a>

## UTG_Pin::IsArgVariant

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 180 · function

```
bool UTG_Pin::IsArgVariant() const
```

Возвращает результат Argument.IsVariant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает Argument.IsVariant()
```

<a id="sym-818569"></a>

## UTG_Pin::IsArgObject

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 181 · function

```
bool UTG_Pin::IsArgObject(UClass * InClass) const
```

Возвращает результат Argument.IsObject с аргументами InClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает Argument.IsObject(InClass)
```

<a id="sym-818570"></a>

## UTG_Pin::GetValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 188 · prototype

```
UE_API bool UTG_Pin::GetValue(float & OutValue) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817575)

Комментарий исходника

```
Scalar getter only on a scalar argument
```

<a id="sym-818571"></a>

## UTG_Pin::GetValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 191 · prototype

```
UE_API bool UTG_Pin::GetValue(bool & OutValue) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817576)

Комментарий исходника

```
bool getter only on a boolean argument
```

<a id="sym-818572"></a>

## UTG_Pin::GetValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 194 · prototype

```
UE_API bool UTG_Pin::GetValue(FString & OutValue) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817577)

Комментарий исходника

```
String getter only on a FString argument
```

<a id="sym-818573"></a>

## UTG_Pin::GetValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 197 · prototype

```
UE_API bool UTG_Pin::GetValue(FLinearColor & OutValue) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817578)

Комментарий исходника

```
Color or Vector getter only on a vector or color argument
```

<a id="sym-818574"></a>

## UTG_Pin::GetValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 198 · prototype

```
UE_API bool UTG_Pin::GetValue(FVector4f & OutValue) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817579)

<a id="sym-818575"></a>

## UTG_Pin::GetValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 201 · prototype

```
UE_API bool UTG_Pin::GetValue(FTG_Texture & OutValue) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817580)

Комментарий исходника

```
Texture value getter only on a Texture argument
```

<a id="sym-818576"></a>

## UTG_Pin::GetValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 204 · prototype

```
UE_API bool UTG_Pin::GetValue(FTG_VariantArray & OutValue) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817581)

Комментарий исходника

```
Texture value getter only on a Texture argument
```

<a id="sym-818577"></a>

## UTG_Pin::GetValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 208 · prototype

```
UE_API bool UTG_Pin::GetValue(FTG_Variant & OutValue) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817582)

Комментарий исходника

```
Variant value getter only if a Variant argument OR if the argument is one of the supported type by Variant (Scalar/Color/Vector/Texture)
After getting the value, the next step is to check the type contained in the variant.
```

<a id="sym-818578"></a>

## UTG_Pin::GetEvaluatedVarValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 219 · prototype

```
UE_API FString UTG_Pin::GetEvaluatedVarValue() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817570)

Комментарий исходника

```
Useful for the UI:
access the current value of this pin as passed to the evaluation if it is an input
or received from the evaluation if it is an output
if output pin: the selfVar
else if input pin:
if NOT connected: the selfVar
else if connected with a conversion: the convertedVar
else if connected without conversion: the Var from the connected pin
This is MEANT TO BE USED for UI purpose !!!!
```

<a id="sym-818579"></a>

## UTG_Pin::FromString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 224 · prototype

```
UE_API void UTG_Pin::FromString(const FString & InValueStr,bool bIsTweaking=false)
```

[Разбор связанной реализации](symbols-0818.md#sym-817571)

Комментарий исходника

```
Set the self var value from string
Used by UI to assign pin default value
This is the same as the selfvar setter
```

<a id="sym-818580"></a>

## UTG_Pin::SetValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 228 · prototype

```
UE_API bool UTG_Pin::SetValue(float Value)
```

[Разбор связанной реализации](symbols-0818.md#sym-817585)

Комментарий исходника

```
Setters for Scalar, Color, Vector, bool and String  arguments
These check that the arg is of the correct type
```

<a id="sym-818581"></a>

## UTG_Pin::SetValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 229 · function

```
bool UTG_Pin::SetValue(double Value)
```

AST · строки 229–229

```
229 Возвращает SetValue((float)Value)
```

<a id="sym-818582"></a>

## UTG_Pin::SetValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 230 · function

```
bool UTG_Pin::SetValue(uint32 Value)
```

AST · строки 230–230

```
230 Возвращает SetValue((float)Value)
```

<a id="sym-818583"></a>

## UTG_Pin::SetValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 231 · function

```
bool UTG_Pin::SetValue(int32 Value)
```

AST · строки 231–231

```
231 Возвращает SetValue((float)Value)
```

<a id="sym-818584"></a>

## UTG_Pin::SetValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 232 · prototype

```
UE_API bool UTG_Pin::SetValue(bool bValue)
```

[Разбор связанной реализации](symbols-0818.md#sym-817586)

<a id="sym-818585"></a>

## UTG_Pin::SetValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 233 · prototype

```
UE_API bool UTG_Pin::SetValue(FString Value)
```

[Разбор связанной реализации](symbols-0818.md#sym-817587)

<a id="sym-818586"></a>

## UTG_Pin::SetValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 234 · prototype

```
UE_API bool UTG_Pin::SetValue(const FLinearColor & Value)
```

[Разбор связанной реализации](symbols-0818.md#sym-817588)

<a id="sym-818587"></a>

## UTG_Pin::SetValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 235 · prototype

```
UE_API bool UTG_Pin::SetValue(const FVector4f & Value)
```

[Разбор связанной реализации](symbols-0818.md#sym-817589)

<a id="sym-818588"></a>

## UTG_Pin::SetValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 237 · prototype

```
UE_API bool UTG_Pin::SetValue(const float * Value,size_t Count)
```

[Разбор связанной реализации](symbols-0818.md#sym-817583)

<a id="sym-818589"></a>

## UTG_Pin::SetValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 238 · function

```
bool UTG_Pin::SetValue(FTG_Texture &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 238–238

```
238 Возвращает false
```

<a id="sym-818590"></a>

## UTG_Pin::SetValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 239 · function

```
bool UTG_Pin::SetValue(FTG_VariantArray &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 239–239

```
239 Возвращает false
```

<a id="sym-818591"></a>

## UTG_Pin::SetValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 240 · prototype

```
UE_API bool UTG_Pin::SetValue(const FTG_TextureDescriptor & Value)
```

[Разбор связанной реализации](symbols-0818.md#sym-817584)

<a id="sym-818592"></a>

## UTG_Pin::SetValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Pin.h, строка 245 · function

```
bool UTG_Pin::SetValue(const T & Value)
```

AST · строки 245–251

```
247 Вызывает Modify()
248 Записывает в EditSelfVar()->EditAs<T>() значение Value
249 Вызывает NotifyPinSelfVarChanged()
250 Возвращает true
```

<a id="sym-818593"></a>

## FTG_ArgumentType::FTG_ArgumentType

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 50 · function

```
FTG_ArgumentType::FTG_ArgumentType()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-818594"></a>

## FTG_ArgumentType::FTG_ArgumentType

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 51 · function

```
FTG_ArgumentType::FTG_ArgumentType(ETG_Access InAccess)
```

AST · строки 51–51

```
51 Инициализирует — : Flags(static_cast<uint8>(InAccess))
51 Пустое тело функции.
```

<a id="sym-818595"></a>

## FTG_ArgumentType::FTG_ArgumentType

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 52 · function

```
FTG_ArgumentType::FTG_ArgumentType(ETG_Access InAccess,uint8 Flags)
```

AST · строки 52–52

```
52 Инициализирует — : Flags(static_cast<uint8>(InAccess) | Flags)
52 Пустое тело функции.
```

<a id="sym-818596"></a>

## FTG_ArgumentType::GetAccess

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 57 · function

```
ETG_Access FTG_ArgumentType::GetAccess() const
```

AST · строки 57–57

```
57 Возвращает static_cast<ETG_Access>(AccessToUint8(AccessBitMask) & Flags)
```

<a id="sym-818597"></a>

## FTG_ArgumentType::IsInput

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 58 · function

```
bool FTG_ArgumentType::IsInput() const
```

AST · строки 58–58

```
58 Возвращает !IsOutput()
```

<a id="sym-818598"></a>

## FTG_ArgumentType::IsOutput

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 59 · function

```
bool FTG_ArgumentType::IsOutput() const
```

AST · строки 59–59

```
59 Возвращает ((AccessToUint8(AccessBitMask) & Flags) & AccessToUint8(OutputBitMask))
```

<a id="sym-818599"></a>

## FTG_ArgumentType::IsParam

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 60 · function

```
bool FTG_ArgumentType::IsParam() const
```

AST · строки 60–60

```
60 Возвращает ((AccessToUint8(AccessBitMask) & Flags) & AccessToUint8(ParamBitMask))
```

<a id="sym-818600"></a>

## FTG_ArgumentType::IsSetting

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 61 · function

```
bool FTG_ArgumentType::IsSetting() const
```

AST · строки 61–61

```
61 Возвращает ((AccessToUint8(AccessBitMask) & Flags) & AccessToUint8(SettingBitMask))
```

<a id="sym-818601"></a>

## FTG_ArgumentType::IsPrivate

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 62 · function

```
bool FTG_ArgumentType::IsPrivate() const
```

AST · строки 62–62

```
62 Возвращает ((AccessToUint8(AccessBitMask) & Flags) & AccessToUint8(PrivateBitMask))
```

<a id="sym-818602"></a>

## FTG_ArgumentType::MatchAccessFilter

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 63 · function

```
bool FTG_ArgumentType::MatchAccessFilter(uint8 InFilter) const
```

AST · строки 63–63

```
63 Возвращает ((AccessToUint8(AccessBitMask) & Flags) & (InFilter == 0 ? AccessToUint8(AccessBitMask) : InFilter))
```

<a id="sym-818603"></a>

## FTG_ArgumentType::IsPersistentSelfVar

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 65 · function

```
bool FTG_ArgumentType::IsPersistentSelfVar() const
```

AST · строки 65–65

```
65 Возвращает (Flags & AccessToUint8(PersistentSelfVarFlag)) != 0
```

<a id="sym-818604"></a>

## FTG_ArgumentType::SetPersistentSelfVar

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 66 · function

```
void FTG_ArgumentType::SetPersistentSelfVar()
```

AST · строки 66–66

```
66 Записывает в Flags значение Flags | AccessToUint8(PersistentSelfVarFlag)
```

<a id="sym-818605"></a>

## FTG_ArgumentType::IsNotConnectable

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 68 · function

```
bool FTG_ArgumentType::IsNotConnectable() const
```

AST · строки 68–68

```
68 Возвращает (Flags & AccessToUint8(NotConnectableFlag)) != 0
```

<a id="sym-818606"></a>

## FTG_ArgumentType::IsEnum

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 69 · function

```
bool FTG_ArgumentType::IsEnum() const
```

AST · строки 69–69

```
69 Возвращает (Flags & AccessToUint8(EnumFlag)) != 0
```

<a id="sym-818607"></a>

## FTG_ArgumentType::SetNotConnectable

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 70 · function

```
void FTG_ArgumentType::SetNotConnectable()
```

AST · строки 70–70

```
70 Записывает в Flags значение Flags | AccessToUint8(NotConnectableFlag)
```

<a id="sym-818608"></a>

## FTG_ArgumentType::Unparamed

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 73 · function

```
FTG_ArgumentType FTG_ArgumentType::Unparamed() const
```

AST · строки 73–85

```
76 Если (IsParam())
78   Если (IsOutput())
79     Возвращает { ETG_Access::Out }
80   Иначе
81     Возвращает { ETG_Access::In }
84 Возвращает *this
```

<a id="sym-818609"></a>

## FTG_ArgumentType::ToString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 87 · function

```
FString FTG_ArgumentType::ToString() const
```

AST · строки 87–111

```
89 Выбор ветви — switch (GetAccess())
91   Ветка ETG_Access::In
92     Возвращает (IsPersistentSelfVar() ? TEXT("in persistent") : TEXT("in"))
93   Ветка ETG_Access::Out
94     Возвращает (IsPersistentSelfVar() ? TEXT("out persistent") : TEXT("out"))
95   Ветка ETG_Access::InParam
96     Возвращает (IsPersistentSelfVar() ? TEXT("in param persistent") : TEXT("in param"))
97   Ветка ETG_Access::OutParam
98     Возвращает (IsPersistentSelfVar() ? TEXT("out param persistent") : TEXT("out param"))
99   Ветка ETG_Access::InSetting
100     Возвращает (IsPersistentSelfVar() ? TEXT("in setting persistent") : TEXT("in setting"))
101   Ветка ETG_Access::OutSetting
102     Возвращает (IsPersistentSelfVar() ? TEXT("out setting persistent") : TEXT("out setting"))
103   Ветка ETG_Access::InParamSetting
104     Возвращает (IsPersistentSelfVar() ? TEXT("in param setting persistent") : TEXT("in param setting"))
105   Ветка ETG_Access::OutParamSetting
106     Возвращает (IsPersistentSelfVar() ? TEXT("out param setting persistent") : TEXT("out param setting"))
107   Ветка ETG_Access::Private
108     Возвращает (IsPersistentSelfVar() ? TEXT("private persistent") : TEXT("private"))
109 Операция — ;
110 Возвращает FString::Printf(TEXT("undefined"))
```

<a id="sym-818610"></a>

## operator ==

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 113 · function

```
bool operator ==(const FTG_ArgumentType & lhs,const FTG_ArgumentType & rhs)
```

AST · строки 113–115

```
114 Возвращает (lhs.Flags == rhs.Flags)
```

<a id="sym-818611"></a>

## FTG_Argument::GetName

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 141 · function

```
FTG_Name FTG_Argument::GetName() const
```

AST · строки 141–141

```
141 Возвращает Name
```

<a id="sym-818612"></a>

## FTG_Argument::GetType

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 143 · function

```
FTG_ArgumentType FTG_Argument::GetType() const
```

AST · строки 143–143

```
143 Возвращает ArgumentType
```

<a id="sym-818613"></a>

## FTG_Argument::IsInput

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 144 · function

```
bool FTG_Argument::IsInput() const
```

Возвращает результат ArgumentType.IsInput без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает ArgumentType.IsInput()
```

<a id="sym-818614"></a>

## FTG_Argument::IsOutput

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 145 · function

```
bool FTG_Argument::IsOutput() const
```

Возвращает результат ArgumentType.IsOutput без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает ArgumentType.IsOutput()
```

<a id="sym-818615"></a>

## FTG_Argument::IsParam

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 146 · function

```
bool FTG_Argument::IsParam() const
```

Возвращает результат ArgumentType.IsParam без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–146

```
146 Возвращает ArgumentType.IsParam()
```

<a id="sym-818616"></a>

## FTG_Argument::IsSetting

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 147 · function

```
bool FTG_Argument::IsSetting() const
```

Возвращает результат ArgumentType.IsSetting без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–147

```
147 Возвращает ArgumentType.IsSetting()
```

<a id="sym-818617"></a>

## FTG_Argument::IsPrivate

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 148 · function

```
bool FTG_Argument::IsPrivate() const
```

Возвращает результат ArgumentType.IsPrivate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–148

```
148 Возвращает ArgumentType.IsPrivate()
```

<a id="sym-818618"></a>

## FTG_Argument::IsPersistentSelfVar

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 150 · function

```
bool FTG_Argument::IsPersistentSelfVar() const
```

Возвращает результат ArgumentType.IsPersistentSelfVar без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает ArgumentType.IsPersistentSelfVar()
```

<a id="sym-818619"></a>

## FTG_Argument::SetPersistentSelfVar

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 151 · function

```
void FTG_Argument::SetPersistentSelfVar()
```

Передаёт управление ArgumentType.SetPersistentSelfVar без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 151–151

```
151 Вызывает ArgumentType.SetPersistentSelfVar()
```

<a id="sym-818620"></a>

## FTG_Argument::IsNotConnectable

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 153 · function

```
bool FTG_Argument::IsNotConnectable() const
```

Возвращает результат ArgumentType.IsNotConnectable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает ArgumentType.IsNotConnectable()
```

<a id="sym-818621"></a>

## FTG_Argument::SetNotConnectable

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 154 · function

```
void FTG_Argument::SetNotConnectable()
```

Возвращает результат ArgumentType.SetNotConnectable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает ArgumentType.SetNotConnectable()
```

<a id="sym-818622"></a>

## FTG_Argument::GetCPPTypeName

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 156 · function

```
FName FTG_Argument::GetCPPTypeName() const
```

AST · строки 156–156

```
156 Возвращает CPPTypeName
```

<a id="sym-818623"></a>

## FTG_Argument::IsScalar

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 158 · prototype

```
UE_API bool FTG_Argument::IsScalar() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817590)

<a id="sym-818624"></a>

## FTG_Argument::IsBool

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 159 · prototype

```
UE_API bool FTG_Argument::IsBool() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817591)

<a id="sym-818625"></a>

## FTG_Argument::IsString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 160 · prototype

```
UE_API bool FTG_Argument::IsString() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817592)

<a id="sym-818626"></a>

## FTG_Argument::IsColor

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 161 · prototype

```
UE_API bool FTG_Argument::IsColor() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817593)

<a id="sym-818627"></a>

## FTG_Argument::IsVector

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 162 · prototype

```
UE_API bool FTG_Argument::IsVector() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817594)

<a id="sym-818628"></a>

## FTG_Argument::IsTexture

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 163 · prototype

```
UE_API bool FTG_Argument::IsTexture() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817595)

<a id="sym-818629"></a>

## FTG_Argument::IsArray

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 164 · prototype

```
UE_API bool FTG_Argument::IsArray() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817596)

<a id="sym-818630"></a>

## FTG_Argument::IsVariant

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 165 · prototype

```
UE_API bool FTG_Argument::IsVariant() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817597)

<a id="sym-818631"></a>

## FTG_Argument::IsObject

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 166 · prototype

```
UE_API bool FTG_Argument::IsObject(UClass * InClass) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817598)

<a id="sym-818632"></a>

## FTG_Argument::GetMetaData

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 167 · prototype

```
UE_API bool FTG_Argument::GetMetaData(const FName KeyToFind,FString & OutValue)
```

[Разбор связанной реализации](symbols-0818.md#sym-817599)

<a id="sym-818633"></a>

## FTG_Argument::Hash

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 170 · prototype

```
UE_API FTG_Hash FTG_Argument::Hash(const FTG_Argument & Argument)
```

[Разбор связанной реализации](symbols-0818.md#sym-817600)

Комментарий исходника

```
Hashing
```

<a id="sym-818634"></a>

## FTG_Argument::Hash

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 171 · function

```
FTG_Hash FTG_Argument::Hash() const
```

Возвращает результат Hash с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает Hash(*this)
```

<a id="sym-818635"></a>

## operator ==

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 175 · function

```
bool operator ==(const FTG_Argument & lhs,const FTG_Argument & rhs)
```

AST · строки 175–177

```
176 Возвращает (lhs.Name == rhs.Name) && (lhs.CPPTypeName == rhs.CPPTypeName) && (lhs.ArgumentType == rhs.ArgumentType)
```

<a id="sym-818636"></a>

## FTG_Argument::operator ==

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 180 · function

```
bool FTG_Argument::operator ==(const FName & InArgName)
```

AST · строки 180–182

```
181 Возвращает (Name == InArgName)
```

<a id="sym-818637"></a>

## TG_MakeArrayOfArgumentNames

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 186 · prototype

```
TArray<FName> TG_MakeArrayOfArgumentNames(const FTG_Arguments & InArguments)
```

[Разбор связанной реализации](symbols-0818.md#sym-817601)

<a id="sym-818638"></a>

## FTG_ArgumentSet::Get

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 201 · function

```
const FTG_Argument & FTG_ArgumentSet::Get(FTG_Index Index) const
```

Границы Ctags · строки 201–206

```
203 Если (Index >= 0 && Index < Arguments.Num())
204   Возвращает Arguments[Index]
205 Возвращает FTG_Argument::Invalid
```

<a id="sym-818639"></a>

## FTG_ArgumentSet::FindName

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 210 · prototype

```
UE_API FTG_Index FTG_ArgumentSet::FindName(FTG_Name & Name) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817603)

Комментарий исходника

```
Find the Index of an argument at a particular name.
Return INVALID_INDEX if not found
```

<a id="sym-818640"></a>

## FTG_ArgumentSet::FindHash

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 214 · prototype

```
UE_API FTG_Index FTG_ArgumentSet::FindHash(FTG_Hash Hash) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817604)

Комментарий исходника

```
Find the Index of a argument at a particular hash.
Return INVALID_INDEX if not found
```

<a id="sym-818641"></a>

## FTG_ArgumentSet::Hash

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 217 · prototype

```
UE_API FTG_Hash FTG_ArgumentSet::Hash(const FTG_ArgumentSet & Set)
```

[Разбор связанной реализации](symbols-0818.md#sym-817602)

Комментарий исходника

```
Hashing
```

<a id="sym-818642"></a>

## FTG_ArgumentSet::Hash

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 218 · function

```
FTG_Hash FTG_ArgumentSet::Hash() const
```

Возвращает результат Hash с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает Hash(*this)
```

<a id="sym-818643"></a>

## FTG_Signature::FTG_Signature

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 243 · prototype

```
UE_API FTG_Signature::FTG_Signature(const FInit & Init)
```

[Разбор связанной реализации](symbols-0818.md#sym-817605)

<a id="sym-818644"></a>

## FTG_Signature::FTG_Signature

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 244 · function

```
FTG_Signature::FTG_Signature()
```

AST · строки 244–244

```
244 Пустое тело функции.
```

<a id="sym-818645"></a>

## FTG_Signature::FTG_Signature

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 249 · prototype

```
FTG_Signature::FTG_Signature(const FTG_Signature & Other)
```

Явное объявление · строки 249–249

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-818646"></a>

## FTG_Signature::operator =

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 250 · function

```
FTG_Signature & FTG_Signature::operator =(const FTG_Signature & type)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 250–253

```
252 Возвращает *this
```

<a id="sym-818647"></a>

## FTG_Signature::GetName

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 255 · function

```
FTG_Name FTG_Signature::GetName() const
```

AST · строки 255–255

```
255 Возвращает Name
```

<a id="sym-818648"></a>

## FTG_Signature::GetInArguments

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 259 · function

```
const FTG_Arguments & FTG_Signature::GetInArguments() const
```

Границы Ctags · строки 259–259

```
259 Возвращает InArgs.Arguments
```

<a id="sym-818649"></a>

## FTG_Signature::GetOutArguments

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 260 · function

```
const FTG_Arguments & FTG_Signature::GetOutArguments() const
```

Границы Ctags · строки 260–260

```
260 Возвращает OutArgs.Arguments
```

<a id="sym-818650"></a>

## FTG_Signature::GetPrivateArguments

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 261 · function

```
const FTG_Arguments & FTG_Signature::GetPrivateArguments() const
```

Границы Ctags · строки 261–261

```
261 Возвращает PrivateArgs.Arguments
```

<a id="sym-818651"></a>

## FTG_Signature::GetNumArguments

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 264 · function

```
int32 FTG_Signature::GetNumArguments() const
```

AST · строки 264–266

```
264 Возвращает InArgs.Arguments.Num() + OutArgs.Arguments.Num() + PrivateArgs.Arguments.Num()
```

<a id="sym-818652"></a>

## FTG_Signature::GetArgument

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 267 · prototype

```
UE_API const FTG_Argument & FTG_Signature::GetArgument(int32 ArgIdx)
```

[Разбор связанной реализации](symbols-0818.md#sym-817607)

<a id="sym-818653"></a>

## FTG_Signature::GetArguments

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 269 · function

```
FTG_Arguments FTG_Signature::GetArguments() const
```

AST · строки 269–272

```
269 Объявляет — FTG_Arguments Args(InArgs.Arguments);
270 Вызывает Args.Append(OutArgs.Arguments)
271 Вызывает Args.Append(PrivateArgs.Arguments)
272 Возвращает Args
```

<a id="sym-818654"></a>

## FTG_Signature::FindInputArgument

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 276 · function

```
FTG_Index FTG_Signature::FindInputArgument(FTG_Name & InName) const
```

Возвращает результат InArgs.FindName с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–276

```
276 Возвращает InArgs.FindName(InName)
```

<a id="sym-818655"></a>

## FTG_Signature::FindOutputArgument

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 280 · function

```
FTG_Index FTG_Signature::FindOutputArgument(FTG_Name & InName) const
```

Возвращает результат OutArgs.FindName с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–280

```
280 Возвращает OutArgs.FindName(InName)
```

<a id="sym-818656"></a>

## FTG_Signature::FindPrivateArgument

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 284 · function

```
FTG_Index FTG_Signature::FindPrivateArgument(FTG_Name & InName) const
```

Возвращает результат PrivateArgs.FindName с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–284

```
284 Возвращает PrivateArgs.FindName(InName)
```

<a id="sym-818657"></a>

## FTG_Signature::HasInputs

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 286 · function

```
bool FTG_Signature::HasInputs() const
```

AST · строки 286–286

```
286 Возвращает !InArgs.Arguments.IsEmpty()
```

<a id="sym-818658"></a>

## FTG_Signature::HasOutputs

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 287 · function

```
bool FTG_Signature::HasOutputs() const
```

AST · строки 287–287

```
287 Возвращает !OutArgs.Arguments.IsEmpty()
```

<a id="sym-818659"></a>

## FTG_Signature::HasPrivates

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 288 · function

```
bool FTG_Signature::HasPrivates() const
```

AST · строки 288–288

```
288 Возвращает !PrivateArgs.Arguments.IsEmpty()
```

<a id="sym-818660"></a>

## FTG_Signature::IsParam

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 290 · function

```
bool FTG_Signature::IsParam() const
```

AST · строки 290–290

```
290 Возвращает bIsParam
```

<a id="sym-818661"></a>

## FTG_Signature::IsInputParam

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 291 · function

```
bool FTG_Signature::IsInputParam() const
```

AST · строки 291–291

```
291 Возвращает IsParam() && HasOutputs()
```

<a id="sym-818662"></a>

## FTG_Signature::IsOutputParam

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 292 · function

```
bool FTG_Signature::IsOutputParam() const
```

AST · строки 292–292

```
292 Возвращает IsParam() && HasInputs()
```

<a id="sym-818663"></a>

## FTG_Signature::FindArgumentIndexFromName

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 301 · prototype

```
UE_API IndexAccess FTG_Signature::FindArgumentIndexFromName(FTG_Name & InName) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817610)

<a id="sym-818664"></a>

## FTG_Signature::FindArgumentFromName

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 302 · prototype

```
UE_API const FTG_Argument & FTG_Signature::FindArgumentFromName(FTG_Name & InName) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817611)

<a id="sym-818665"></a>

## FTG_Signature::Hash

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 305 · prototype

```
UE_API FTG_Hash FTG_Signature::Hash(const FTG_Signature & Type)
```

[Разбор связанной реализации](symbols-0818.md#sym-817606)

Комментарий исходника

```
Hashing
```

<a id="sym-818666"></a>

## FTG_Signature::Hash

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 306 · function

```
FTG_Hash FTG_Signature::Hash() const
```

Возвращает результат Hash с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–306

```
306 Возвращает Hash(*this)
```

<a id="sym-818667"></a>

## FTG_Signature::FindArgumentFromHash

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 308 · prototype

```
UE_API const FTG_Argument & FTG_Signature::FindArgumentFromHash(FTG_Hash Hash) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817609)

<a id="sym-818668"></a>

## FTG_Signature::FindArgumentIndexFromHash

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 309 · prototype

```
UE_API IndexAccess FTG_Signature::FindArgumentIndexFromHash(FTG_Hash Hash) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817608)

<a id="sym-818669"></a>

## FTG_Signature::GenerateMappingArgIdxTable

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Signature.h, строка 314 · prototype

```
UE_API FTG_Indices FTG_Signature::GenerateMappingArgIdxTable(const FTG_Signature & FromSignature,const FTG_Signature & ToSignature)
```

[Разбор связанной реализации](symbols-0818.md#sym-817612)

Комментарий исходника

```
Generate a mapping table of the argument indices which is an array of index elements
The element at poisiton i indicate the mapping argument index in the FromSignature corresponding to index i in the ToSignature
if the ToSignature argument doesn't have an equivalent, then INVALID_INDEX is at this element
```

<a id="sym-818670"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/TextureGraph/Source/TextureGraph/Public/TG_SystemTypes.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureGraph,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-818671"></a>

## FTG_Id::IndexRaw

Plugins/TextureGraph/Source/TextureGraph/Public/TG_SystemTypes.h, строка 29 · function

```
uint32 FTG_Id::IndexRaw() const
```

AST · строки 29–29

```
29 Возвращает _IndexRaw
```

<a id="sym-818672"></a>

## FTG_Id::NodeIdx

Plugins/TextureGraph/Source/TextureGraph/Public/TG_SystemTypes.h, строка 31 · function

```
int16 FTG_Id::NodeIdx() const
```

AST · строки 31–34

```
33 Возвращает (_IndexRaw >> 16) & 0x0000FFFF
```

<a id="sym-818673"></a>

## FTG_Id::PinIdx

Plugins/TextureGraph/Source/TextureGraph/Public/TG_SystemTypes.h, строка 35 · function

```
int16 FTG_Id::PinIdx() const
```

AST · строки 35–38

```
37 Возвращает (_IndexRaw & 0xFFFF)
```

<a id="sym-818674"></a>

## FTG_Id::FTG_Id

Plugins/TextureGraph/Source/TextureGraph/Public/TG_SystemTypes.h, строка 40 · function

```
FTG_Id::FTG_Id()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-818675"></a>

## FTG_Id::FTG_Id

Plugins/TextureGraph/Source/TextureGraph/Public/TG_SystemTypes.h, строка 42 · function

```
FTG_Id::FTG_Id(int32 InNodeId,int32 InPinId=INVALID_INDEX)
```

AST · строки 42–45

```
43 Инициализирует — : _IndexRaw ( ((InNodeId << 16) & 0xFFFF0000) | (InPinId & 0x0000FFFF) )
44 Пустое тело функции.
```

<a id="sym-818676"></a>

## FTG_Id::IsValid

Plugins/TextureGraph/Source/TextureGraph/Public/TG_SystemTypes.h, строка 47 · function

```
bool FTG_Id::IsValid() const
```

AST · строки 47–50

```
49 Возвращает (NodeIdx() != INVALID_INDEX)
```

<a id="sym-818677"></a>

## FTG_Id::IsNodeId

Plugins/TextureGraph/Source/TextureGraph/Public/TG_SystemTypes.h, строка 52 · function

```
bool FTG_Id::IsNodeId() const
```

AST · строки 52–55

```
54 Возвращает IsValid() && (PinIdx() == INVALID_INDEX)
```

<a id="sym-818678"></a>

## FTG_Id::IsPinId

Plugins/TextureGraph/Source/TextureGraph/Public/TG_SystemTypes.h, строка 57 · function

```
bool FTG_Id::IsPinId() const
```

AST · строки 57–60

```
59 Возвращает IsValid() && (PinIdx() != INVALID_INDEX)
```

<a id="sym-818679"></a>

## FTG_Id::operator ==

Plugins/TextureGraph/Source/TextureGraph/Public/TG_SystemTypes.h, строка 62 · function

```
bool FTG_Id::operator ==(const FTG_Id & Other) const
```

AST · строки 62–65

```
64 Возвращает IndexRaw() == Other.IndexRaw()
```

<a id="sym-818680"></a>

## FTG_Id::operator !=

Plugins/TextureGraph/Source/TextureGraph/Public/TG_SystemTypes.h, строка 67 · function

```
bool FTG_Id::operator !=(const FTG_Id & Other) const
```

AST · строки 67–70

```
69 Возвращает IndexRaw() != Other.IndexRaw()
```

<a id="sym-818681"></a>

## FTG_Id::operator >=

Plugins/TextureGraph/Source/TextureGraph/Public/TG_SystemTypes.h, строка 72 · function

```
bool FTG_Id::operator >=(const FTG_Id & Other) const
```

AST · строки 72–75

```
74 Возвращает IndexRaw() >= Other.IndexRaw()
```

<a id="sym-818682"></a>

## FTG_Id::operator >

Plugins/TextureGraph/Source/TextureGraph/Public/TG_SystemTypes.h, строка 77 · function

```
bool FTG_Id::operator >(const FTG_Id & Other) const
```

AST · строки 77–80

```
79 Возвращает IndexRaw() > Other.IndexRaw()
```

<a id="sym-818683"></a>

## FTG_Id::operator <=

Plugins/TextureGraph/Source/TextureGraph/Public/TG_SystemTypes.h, строка 82 · function

```
bool FTG_Id::operator <=(const FTG_Id & Other) const
```

AST · строки 82–85

```
84 Возвращает IndexRaw() <= Other.IndexRaw()
```

<a id="sym-818684"></a>

## FTG_Id::operator <

Plugins/TextureGraph/Source/TextureGraph/Public/TG_SystemTypes.h, строка 87 · function

```
bool FTG_Id::operator <(const FTG_Id & Other) const
```

AST · строки 87–90

```
89 Возвращает IndexRaw() < Other.IndexRaw()
```

<a id="sym-818685"></a>

## FTG_Id::ToString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_SystemTypes.h, строка 92 · function

```
FString FTG_Id::ToString() const
```

AST · строки 92–98

```
94 Если (PinIdx() == INVALID_INDEX)
95   Возвращает FString::FromInt(NodeIdx())
96 Иначе
97   Возвращает FString::FromInt(NodeIdx()) + TEXT(".") + FString::FromInt(PinIdx())
```

<a id="sym-818686"></a>

## GetTypeHash

Plugins/TextureGraph/Source/TextureGraph/Public/TG_SystemTypes.h, строка 102 · function

```
uint32 GetTypeHash(const FTG_Id & InID)
```

AST · строки 102–105

```
104 Возвращает GetTypeHash(InID.IndexRaw())
```

<a id="sym-818687"></a>

## TG_MakeNameUniqueInCollection

Plugins/TextureGraph/Source/TextureGraph/Public/TG_SystemTypes.h, строка 116 · prototype

```
FName TG_MakeNameUniqueInCollection(FName CandidateName,const TArray<FName> & Collection,FName RecursionPreFix=TEXT ("_"),int32 RecursionCount=0)
```

Комментарий исходника

```
Util function to validate that a name is unique in a collection and make a new candidate name if not
It returns a FName equal to the Candidate if unique in the collection or a proposed edited candidate name which is unique
```

<a id="sym-818688"></a>

## FTG_TextureDescriptor::FTG_TextureDescriptor

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 18 · function

```
GENERATED_USTRUCT_BODY () FTG_TextureDescriptor::FTG_TextureDescriptor()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-818689"></a>

## FTG_TextureDescriptor::FTG_TextureDescriptor

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 22 · function

```
FTG_TextureDescriptor::FTG_TextureDescriptor(BufferDescriptor Desc)
```

AST · строки 22–28

```
24 Записывает в Width значение static_cast<EResolution>(Desc.Width)
25 Записывает в Height значение static_cast<EResolution>(Desc.Height)
26 Записывает в TextureFormat значение TextureHelper::GetTGTextureFormatFromChannelsAndFormat(Desc.ItemsPerPoint, Desc.Format)
27 Записывает в bIsSRGB значение Desc.bIsSRGB
```

<a id="sym-818690"></a>

## FTG_TextureDescriptor::operator ==

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 56 · function

```
bool FTG_TextureDescriptor::operator ==(const FTG_TextureDescriptor & RHS) const
```

AST · строки 56–59

```
58 Возвращает Width == RHS.Width && Height == RHS.Height && TextureFormat == RHS.TextureFormat && bIsSRGB == RHS.bIsSRGB
```

<a id="sym-818691"></a>

## FTG_TextureDescriptor::ToBufferDescriptor

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 63 · function

```
BufferDescriptor FTG_TextureDescriptor::ToBufferDescriptor() const
```

AST · строки 63–77

```
65 Объявляет — uint32 NumChannels = 0;
66 Объявляет — BufferFormat Format = BufferFormat::Auto;
67 Вызывает TextureHelper::GetBufferFormatAndChannelsFromTGTextureFormat(TextureFormat, Format, NumChannels)
68 Объявляет — BufferDescriptor Desc = BufferDescriptor( static_cast<int32>(Width), static_cast<int32>(Height), NumChannels, Format );
75 Записывает в Desc.bIsSRGB значение bIsSRGB
76 Возвращает Desc
```

<a id="sym-818692"></a>

## FTG_TextureDescriptor::operator BufferDescriptor

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 79 · function

```
FTG_TextureDescriptor::operator BufferDescriptor() const
```

Возвращает результат ToBufferDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 79–79

```
79 Возвращает ToBufferDescriptor()
```

<a id="sym-818693"></a>

## FTG_TextureDescriptor::IsDefault

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 80 · function

```
bool FTG_TextureDescriptor::IsDefault() const
```

AST · строки 80–83

```
82 Возвращает Width == EResolution::Auto && Height == EResolution::Auto && TextureFormat == ETG_TextureFormat::Auto
```

<a id="sym-818694"></a>

## FTG_TextureDescriptor::InitFromString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 85 · function

```
void FTG_TextureDescriptor::InitFromString(const FString & StrVal)
```

AST · строки 85–89

```
87 Объявляет — FOutputDeviceNull NullOut;
88 Вызывает FTG_TextureDescriptor::StaticStruct()->ImportText(*StrVal, this, /*OwnerObject*/nullptr, 0, &NullOut, FTG_TextureDescriptor::StaticStruct()->GetName(), /*bAllowNativeOverride*/true)
```

<a id="sym-818695"></a>

## FTG_TextureDescriptor::ToString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 91 · function

```
FString FTG_TextureDescriptor::ToString() const
```

AST · строки 91–96

```
93 Объявляет — FString ExportString;
94 Вызывает FTG_TextureDescriptor::StaticStruct()->ExportText(ExportString, this, this, /*OwnerObject*/nullptr, /*PortFlags*/0, /*ExportRootScope*/nullptr)
95 Возвращает ExportString
```

<a id="sym-818696"></a>

## FTG_Texture::FTG_Texture

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 113 · prototype

```
FTG_Texture::FTG_Texture()
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-818697"></a>

## FTG_Texture::FTG_Texture

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 114 · function

```
FTG_Texture::FTG_Texture(TiledBlobPtr RHS)
```

AST · строки 114–114

```
114 Инициализирует — : RasterBlob(RHS)
114 Пустое тело функции.
```

<a id="sym-818698"></a>

## FTG_Texture::operator TiledBlobPtr

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 116 · function

```
FTG_Texture::operator TiledBlobPtr()
```

Границы Ctags · строки 116–116

```
116 Возвращает RasterBlob
```

<a id="sym-818699"></a>

## FTG_Texture::operator TiledBlobRef

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 117 · function

```
FTG_Texture::operator TiledBlobRef()
```

Границы Ctags · строки 117–117

```
117 Возвращает RasterBlob
```

<a id="sym-818700"></a>

## FTG_Texture::operator bool

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 118 · function

```
FTG_Texture::operator bool() const
```

Границы Ctags · строки 118–118

```
118 Возвращает !!RasterBlob
```

<a id="sym-818701"></a>

## FTG_Texture::operator =

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 120 · function

```
FTG_Texture & FTG_Texture::operator =(TiledBlobRef RHS)
```

Границы Ctags · строки 120–120

```
120 Записывает в RasterBlob значение RHS
120 Вызывает ResetTexturePath()
120 Возвращает *this
```

<a id="sym-818702"></a>

## FTG_Texture::operator =

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 121 · function

```
FTG_Texture & FTG_Texture::operator =(TiledBlobPtr RHS)
```

Границы Ctags · строки 121–121

```
121 Записывает в RasterBlob значение RHS
121 Вызывает ResetTexturePath()
121 Возвращает *this
```

<a id="sym-818703"></a>

## FTG_Texture::operator ==

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 122 · prototype

```
UE_API bool FTG_Texture::operator ==(const FTG_Texture & RHS) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817615)

<a id="sym-818704"></a>

## FTG_Texture::operator ->

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 123 · function

```
TiledBlob * FTG_Texture::operator ->() const
```

Возвращает результат RasterBlob.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает RasterBlob.get()
```

<a id="sym-818705"></a>

## FTG_Texture::ResetTexturePath

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 124 · prototype

```
UE_API void FTG_Texture::ResetTexturePath()
```

[Разбор связанной реализации](symbols-0818.md#sym-817616)

<a id="sym-818706"></a>

## FTG_Texture::GetBlack

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 129 · function

```
FTG_Texture FTG_Texture::GetBlack()
```

AST · строки 129–129

```
129 Возвращает { TextureHelper::GBlack }
```

<a id="sym-818707"></a>

## FTG_Texture::GetWhite

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 130 · function

```
FTG_Texture FTG_Texture::GetWhite()
```

AST · строки 130–130

```
130 Возвращает { TextureHelper::GWhite }
```

<a id="sym-818708"></a>

## FTG_Texture::GetGray

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 131 · function

```
FTG_Texture FTG_Texture::GetGray()
```

AST · строки 131–131

```
131 Возвращает { TextureHelper::GGray }
```

<a id="sym-818709"></a>

## FTG_Texture::GetRed

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 132 · function

```
FTG_Texture FTG_Texture::GetRed()
```

AST · строки 132–132

```
132 Возвращает { TextureHelper::GRed}
```

<a id="sym-818710"></a>

## FTG_Texture::GetGreen

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 133 · function

```
FTG_Texture FTG_Texture::GetGreen()
```

AST · строки 133–133

```
133 Возвращает { TextureHelper::GGreen}
```

<a id="sym-818711"></a>

## FTG_Texture::GetBlue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 134 · function

```
FTG_Texture FTG_Texture::GetBlue()
```

AST · строки 134–134

```
134 Возвращает { TextureHelper::GBlue}
```

<a id="sym-818712"></a>

## FTG_Texture::GetYellow

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 135 · function

```
FTG_Texture FTG_Texture::GetYellow()
```

AST · строки 135–135

```
135 Возвращает { TextureHelper::GYellow}
```

<a id="sym-818713"></a>

## FTG_Texture::GetMagenta

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 136 · function

```
FTG_Texture FTG_Texture::GetMagenta()
```

AST · строки 136–136

```
136 Возвращает { TextureHelper::GMagenta}
```

<a id="sym-818714"></a>

## FTG_Texture::GetWhiteMask

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 137 · function

```
FTG_Texture FTG_Texture::GetWhiteMask()
```

AST · строки 137–137

```
137 Возвращает { TextureHelper::GWhiteMask}
```

<a id="sym-818715"></a>

## FTG_Texture::GetBlackMask

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 138 · function

```
FTG_Texture FTG_Texture::GetBlackMask()
```

AST · строки 138–138

```
138 Возвращает { TextureHelper::GBlackMask}
```

<a id="sym-818716"></a>

## FTG_Texture::GetBufferDescriptor

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Texture.h, строка 144 · function

```
BufferDescriptor FTG_Texture::GetBufferDescriptor() const
```

Возвращает результат Descriptor.ToBufferDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает Descriptor.ToBufferDescriptor()
```

<a id="sym-818717"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 16 · function

```
void TG_Var_SetValueFromString(T & Value,const FString & StrVal)
```

Передаёт управление UE_LOGF с аргументами LogTemp, Warning, "Need To Implement TG_Var_SetValueFromString". Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает UE_LOGF(LogTemp, Warning, "Need To Implement TG_Var_SetValueFromString")
```

<a id="sym-818718"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 23 · function

```
FString TG_Var_LogValue(T & Value)
```

AST · строки 23–27

```
25 Объявляет — FString LogMessage = TEXT("Default Var Log : Need to define a type specific TG_Var_LogValue function");
26 Возвращает LogMessage
```

<a id="sym-818719"></a>

## FTG_Var::VarPropertySerialInfo::ClampedIndex

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 46 · function

```
int32 FTG_Var::VarPropertySerialInfo::ClampedIndex() const
```

AST · строки 46–46

```
46 Возвращает Index >= 0 ? Index : 0
```

<a id="sym-818720"></a>

## FTG_Var::RegisterDefaultSerializers

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 52 · prototype

```
UE_API void FTG_Var::RegisterDefaultSerializers()
```

[Разбор связанной реализации](symbols-0818.md#sym-817684)

<a id="sym-818721"></a>

## FTG_Var::RegisterVarPropertySerializer

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 53 · prototype

```
UE_API void FTG_Var::RegisterVarPropertySerializer(FName CPPTypeName,VarPropertySerializer Serializer)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 13](symbols-0818.md#sym-817775)

<a id="sym-818722"></a>

## FTG_Var::UnregisterVarPropertySerializer

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 54 · prototype

```
UE_API void FTG_Var::UnregisterVarPropertySerializer(FName CPPTypeName)
```

[Разбор связанной реализации](symbols-0818.md#sym-817686)

<a id="sym-818723"></a>

## FTG_Var::CopyGeneric

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 56 · prototype

```
UE_API bool FTG_Var::CopyGeneric(UTG_Expression * Owner,const FTG_Argument & Arg,bool CopyVarToProperty,int Index=-1)
```

[Разбор связанной реализации](symbols-0818.md#sym-817687)

<a id="sym-818724"></a>

## FTG_Var::Serialize

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 71 · prototype

```
UE_API void FTG_Var::Serialize(FArchive & Ar,FTG_Id PinId,const FTG_Argument & Argument)
```

[Разбор связанной реализации](symbols-0818.md#sym-817706)

Комментарий исходника

```
Serialize the var value
Called from the Pin serialize()
```

<a id="sym-818725"></a>

## FTG_Var::FGeneric_Struct_Serializer

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 79 · function

```
void FTG_Var::FGeneric_Struct_Serializer(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 79–102

```
81 Объявляет — FProperty* Property = Info.Owner->GetClass()->FindPropertyByName(Info.Arg.GetName());
84 Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Property);
85 Объявляет — T_ValueType* PropertyValue = StructProperty->ContainerPtrToValuePtr<T_ValueType>(Info.Owner, Info.ClampedIndex());
87 Если (Info.CopyVarToProperty)
89   Если (!Info.Var->IsEmpty() && Info.Var->IsValid())
90     Записывает в *PropertyValue значение Info.Var->GetAs<T_ValueType>()
91   Иначе
93     Объявляет — T_ValueType* DefaultValue = StructProperty->ContainerPtrToValuePtrForDefaults<T_ValueType>(StructProperty->Struct, Info.Owner, Info.ClampedIndex());
94     Если (DefaultValue)
95       Записывает в *PropertyValue значение *DefaultValue
98 Иначе
100   Записывает в Info.Var->EditAs<T_ValueType>() значение *PropertyValue
```

<a id="sym-818726"></a>

## FTG_Var::FTG_Var

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 105 · prototype

```
UE_API FTG_Var::FTG_Var()
```

[Разбор связанной реализации](symbols-0818.md#sym-817656)

<a id="sym-818727"></a>

## FTG_Var::FTG_Var

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 106 · prototype

```
UE_API FTG_Var::FTG_Var(FTG_Id InPinUuid)
```

[Разбор связанной реализации](symbols-0818.md#sym-817657)

<a id="sym-818728"></a>

## FTG_Var::FTG_Var

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 107 · prototype

```
UE_API FTG_Var::FTG_Var(const FTG_Var & InVar)
```

[Разбор связанной реализации](symbols-0818.md#sym-817658)

<a id="sym-818729"></a>

## FTG_Var::operator =

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 109 · function

```
FTG_Var & FTG_Var::operator =(const FTG_Var & InVar)
```

Границы Ctags · строки 109–109

```
109 Записывает в PinId значение InVar.PinId
109 Записывает в Concept значение InVar.Concept
109 Возвращает *this
```

<a id="sym-818730"></a>

## FTG_Var::ShareData

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 111 · function

```
void FTG_Var::ShareData(const FTG_Var & InVar)
```

Выполняет присваивание Concept из InVar.Concept. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–114

```
113 Записывает в Concept значение InVar.Concept
```

<a id="sym-818731"></a>

## FTG_Var::GetId

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 116 · function

```
FTG_Id FTG_Var::GetId() const
```

AST · строки 116–116

```
116 Возвращает PinId
```

<a id="sym-818732"></a>

## FTG_Var::IsValid

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 119 · function

```
bool FTG_Var::IsValid() const
```

Результат определяет оператор != для левого операнда PinId и правого операнда FTG_Id::INVALID.

AST · строки 119–119

```
119 Возвращает PinId != FTG_Id::INVALID
```

<a id="sym-818733"></a>

## FTG_Var::IsEmpty

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 122 · function

```
bool FTG_Var::IsEmpty() const
```

Возвращает результат применения оператора ! к Concept.

AST · строки 122–122

```
122 Возвращает !Concept
```

<a id="sym-818734"></a>

## FTG_Var::IsArray

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 123 · function

```
bool FTG_Var::IsArray() const
```

AST · строки 123–123

```
123 Возвращает Concept && Concept->IsArray()
```

<a id="sym-818735"></a>

## FTG_Var::SetArray

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 124 · function

```
void FTG_Var::SetArray()
```

AST · строки 124–124

```
124 Вызывает check(Concept)
124 Вызывает Concept->SetArray()
```

<a id="sym-818736"></a>

## FTG_Var::LogValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 126 · function

```
FString FTG_Var::LogValue() const
```

AST · строки 126–126

```
126 Если (Concept)
126   Возвращает Concept->LogValue()
126 Иначе
126   Возвращает TEXT("nullptr")
```

<a id="sym-818737"></a>

## FTG_Var::SetValueFromStr

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 128 · function

```
void FTG_Var::SetValueFromStr(FString StrVal)
```

AST · строки 128–128

```
128 Если (Concept)
128   Вызывает Concept->SetValueFromString(StrVal)
```

<a id="sym-818738"></a>

## FTG_Var::CopyTo

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 132 · prototype

```
UE_API void FTG_Var::CopyTo(UTG_Expression * Owner,FTG_Argument & Arg,int Index=-1)
```

[Разбор связанной реализации](symbols-0818.md#sym-817688)

Комментарий исходника

```
Manage data Arg provide the type name and rely on the VarAllocator map to create the concrete cpp type
If Owner is provided then Var can be initialized from the matching owner's property if found
```

<a id="sym-818739"></a>

## FTG_Var::CopyFrom

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 133 · prototype

```
UE_API void FTG_Var::CopyFrom(UTG_Expression * Owner,FTG_Argument & Arg,int Index=-1)
```

[Разбор связанной реализации](symbols-0818.md#sym-817689)

<a id="sym-818740"></a>

## FTG_Var::CopyTo

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 135 · prototype

```
UE_API void FTG_Var::CopyTo(FTG_Var * InVar)
```

[Разбор связанной реализации](symbols-0818.md#sym-817690)

<a id="sym-818741"></a>

## FTG_Var::CopyFrom

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 136 · prototype

```
UE_API void FTG_Var::CopyFrom(FTG_Var * InVar)
```

[Разбор связанной реализации](symbols-0818.md#sym-817691)

<a id="sym-818742"></a>

## FTG_Var::Reset

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 139 · function

```
void FTG_Var::Reset()
```

Выполняет присваивание Concept из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–139

```
139 Записывает в Concept значение nullptr
```

<a id="sym-818743"></a>

## FTG_Var::ResetAs

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 140 · function

```
void FTG_Var::ResetAs() const
```

AST · строки 140–140

```
140 Записывает в Concept значение MakeShared<FModel<T>>()
```

<a id="sym-818744"></a>

## FTG_Var::GetAs

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 141 · function

```
T & FTG_Var::GetAs() const
```

Границы Ctags · строки 141–146

```
143 Если (IsEmpty())
144   Вызывает ResetAs<T>()
145 Возвращает static_cast<FModel<T>*>(Concept.Get())->Value
```

<a id="sym-818745"></a>

## FTG_Var::GetAsWithDefault

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 148 · function

```
T & FTG_Var::GetAsWithDefault(T & Default)
```

Границы Ctags · строки 148–153

```
150 Если (IsEmpty())
151   Возвращает Default
152 Возвращает static_cast<FModel<T>*>(Concept.Get())->Value
```

<a id="sym-818746"></a>

## FTG_Var::SetAs

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 155 · function

```
void FTG_Var::SetAs(const T & InValue)
```

AST · строки 155–160

```
157 Если (IsEmpty())
158   Вызывает ResetAs<T>()
159 Записывает в static_cast<FModel<T>*>(Concept.Get())->Value значение InValue
```

<a id="sym-818747"></a>

## FTG_Var::EditAs

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 162 · function

```
T & FTG_Var::EditAs()
```

Границы Ctags · строки 162–167

```
164 Если (IsEmpty())
165   Вызывает ResetAs<T>()
166 Возвращает static_cast<FModel<T>*>(Concept.Get())->Value
```

<a id="sym-818748"></a>

## FTG_Var::LogHead

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 169 · prototype

```
UE_API FString FTG_Var::LogHead() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817653)

<a id="sym-818749"></a>

## FTG_Var::FConcept::~FConcept

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 175 · prototype

```
FTG_Var::FConcept::~FConcept()
```

Явное объявление · строки 175–175

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-818750"></a>

## FTG_Var::FConcept::LogValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 177 · prototype

```
FString FTG_Var::FConcept::LogValue()
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-818751"></a>

## FTG_Var::FConcept::SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 178 · prototype

```
void FTG_Var::FConcept::SetValueFromString(const FString & String)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-818752"></a>

## FTG_Var::FConcept::Clone

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 179 · prototype

```
TSharedPtr<FConcept> FTG_Var::FConcept::Clone()
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-818753"></a>

## FTG_Var::FConcept::SetArray

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 180 · prototype

```
void FTG_Var::FConcept::SetArray()
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-818754"></a>

## FTG_Var::FConcept::IsArray

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 181 · prototype

```
bool FTG_Var::FConcept::IsArray() const
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-818755"></a>

## FTG_Var::FModel::LogValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 190 · function

```
FString FTG_Var::FModel::LogValue()
```

Возвращает результат TG_Var_LogValue с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает TG_Var_LogValue(Value)
```

<a id="sym-818756"></a>

## FTG_Var::FModel::SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 195 · function

```
void FTG_Var::FModel::SetValueFromString(const FString & StrValue)
```

Передаёт управление TG_Var_SetValueFromString с аргументами Value, StrValue. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает TG_Var_SetValueFromString(Value, StrValue)
```

<a id="sym-818757"></a>

## FTG_Var::FModel::Clone

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 200 · function

```
TSharedPtr<FConcept> FTG_Var::FModel::Clone()
```

AST · строки 200–206

```
202 Объявляет — auto Ptr = MakeShared<FModel<T>>();
203 Записывает в Ptr->Value значение Value
204 Записывает в Ptr->bIsArray значение bIsArray
205 Возвращает Ptr
```

<a id="sym-818758"></a>

## FTG_Var::FModel::SetArray

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 208 · function

```
void FTG_Var::FModel::SetArray()
```

Выполняет присваивание bIsArray из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 208–211

```
210 Записывает в bIsArray значение true
```

<a id="sym-818759"></a>

## FTG_Var::FModel::IsArray

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 212 · function

```
bool FTG_Var::FModel::IsArray() const
```

AST · строки 212–215

```
214 Возвращает bIsArray
```

<a id="sym-818760"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 221 · prototype

```
UE_API FString TG_Var_LogValue(bool & Value)
```

[Разбор связанной реализации](symbols-0818.md#sym-817619)

<a id="sym-818761"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 222 · prototype

```
UE_API FString TG_Var_LogValue(int & Value)
```

[Разбор связанной реализации](symbols-0818.md#sym-817620)

<a id="sym-818762"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 223 · prototype

```
UE_API FString TG_Var_LogValue(float & Value)
```

[Разбор связанной реализации](symbols-0818.md#sym-817621)

<a id="sym-818763"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 224 · prototype

```
UE_API FString TG_Var_LogValue(uint8 & Value)
```

[Разбор связанной реализации](symbols-0818.md#sym-817618)

<a id="sym-818764"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 225 · prototype

```
UE_API FString TG_Var_LogValue(FLinearColor & Value)
```

[Разбор связанной реализации](symbols-0818.md#sym-817624)

<a id="sym-818765"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 226 · prototype

```
UE_API FString TG_Var_LogValue(FVector4f & Value)
```

[Разбор связанной реализации](symbols-0818.md#sym-817625)

<a id="sym-818766"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 227 · prototype

```
UE_API FString TG_Var_LogValue(FVector2f & Value)
```

[Разбор связанной реализации](symbols-0818.md#sym-817626)

<a id="sym-818767"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 228 · prototype

```
UE_API FString TG_Var_LogValue(FName & Value)
```

[Разбор связанной реализации](symbols-0818.md#sym-817622)

<a id="sym-818768"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 229 · prototype

```
UE_API FString TG_Var_LogValue(FString & Value)
```

[Разбор связанной реализации](symbols-0818.md#sym-817623)

<a id="sym-818769"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 230 · prototype

```
UE_API FString TG_Var_LogValue(TObjectPtr<UObject> & Value)
```

[Разбор связанной реализации](symbols-0818.md#sym-817627)

<a id="sym-818770"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 231 · prototype

```
UE_API FString TG_Var_LogValue(struct FTG_Texture & Value)
```

[Разбор связанной реализации](symbols-0818.md#sym-817614)

<a id="sym-818771"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 232 · prototype

```
UE_API FString TG_Var_LogValue(struct FTG_Scalar & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-818772"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 233 · prototype

```
UE_API FString TG_Var_LogValue(struct FTG_OutputSettings & Value)
```

[Разбор связанной реализации](symbols-0818.md#sym-817628)

<a id="sym-818773"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 234 · prototype

```
UE_API FString TG_Var_LogValue(struct FTG_TextureDescriptor & Value)
```

[Разбор связанной реализации](symbols-0818.md#sym-817629)

<a id="sym-818774"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 235 · prototype

```
UE_API FString TG_Var_LogValue(struct FTG_Variant & Value)
```

[Разбор связанной реализации](symbols-0818.md#sym-817734)

<a id="sym-818775"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 236 · prototype

```
UE_API FString TG_Var_LogValue(struct FTG_Material & Value)
```

[Разбор связанной реализации](symbols-0818.md#sym-817482)

<a id="sym-818776"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 239 · prototype

```
UE_API void TG_Var_SetValueFromString(int & Value,const FString & StrVal)
```

[Разбор связанной реализации](symbols-0818.md#sym-817635)

<a id="sym-818777"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 240 · prototype

```
UE_API void TG_Var_SetValueFromString(bool & Value,const FString & StrVal)
```

[Разбор связанной реализации](symbols-0818.md#sym-817636)

<a id="sym-818778"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 241 · prototype

```
UE_API void TG_Var_SetValueFromString(float & Value,const FString & StrVal)
```

[Разбор связанной реализации](symbols-0818.md#sym-817637)

<a id="sym-818779"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 242 · prototype

```
UE_API void TG_Var_SetValueFromString(uint8 & Value,const FString & StrVal)
```

[Разбор связанной реализации](symbols-0818.md#sym-817638)

<a id="sym-818780"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 243 · prototype

```
UE_API void TG_Var_SetValueFromString(TObjectPtr<UObject> & Value,const FString & StrVal)
```

[Разбор связанной реализации](symbols-0818.md#sym-817644)

<a id="sym-818781"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 245 · prototype

```
UE_API void TG_Var_SetValueFromString(FLinearColor & Value,const FString & StrVal)
```

[Разбор связанной реализации](symbols-0818.md#sym-817641)

<a id="sym-818782"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 246 · prototype

```
UE_API void TG_Var_SetValueFromString(FVector4f & Value,const FString & StrVal)
```

[Разбор связанной реализации](symbols-0818.md#sym-817642)

<a id="sym-818783"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 247 · prototype

```
UE_API void TG_Var_SetValueFromString(FVector2f & Value,const FString & StrVal)
```

[Разбор связанной реализации](symbols-0818.md#sym-817643)

<a id="sym-818784"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 248 · prototype

```
UE_API void TG_Var_SetValueFromString(FName & Value,const FString & StrVal)
```

[Разбор связанной реализации](symbols-0818.md#sym-817639)

<a id="sym-818785"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 249 · prototype

```
UE_API void TG_Var_SetValueFromString(FString & Value,const FString & StrVal)
```

[Разбор связанной реализации](symbols-0818.md#sym-817640)

<a id="sym-818786"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 252 · prototype

```
UE_API void TG_Var_SetValueFromString(struct FTG_Scalar & Value,const FString & StrVal)
```

Комментарий исходника

```
template <> UE_API void TG_Var_SetValueFromString(struct FTG_Texture& Value, const FString& StrVal);
```

<a id="sym-818787"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 253 · prototype

```
UE_API void TG_Var_SetValueFromString(struct FTG_OutputSettings & Value,const FString & StrVal)
```

[Разбор связанной реализации](symbols-0818.md#sym-817645)

Комментарий исходника

```
template <> UE_API void TG_Var_SetValueFromString(struct FTG_Texture& Value, const FString& StrVal);
```

<a id="sym-818788"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 254 · prototype

```
UE_API void TG_Var_SetValueFromString(struct FTG_TextureDescriptor & Value,const FString & StrVal)
```

[Разбор связанной реализации](symbols-0818.md#sym-817646)

Комментарий исходника

```
template <> UE_API void TG_Var_SetValueFromString(struct FTG_Texture& Value, const FString& StrVal);
```

<a id="sym-818789"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 255 · prototype

```
UE_API void TG_Var_SetValueFromString(struct FTG_Variant & Value,const FString & StrVal)
```

[Разбор связанной реализации](symbols-0818.md#sym-817735)

Комментарий исходника

```
template <> UE_API void TG_Var_SetValueFromString(struct FTG_Texture& Value, const FString& StrVal);
```

<a id="sym-818790"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Var.h, строка 256 · prototype

```
UE_API void TG_Var_SetValueFromString(struct FTG_Material & Value,const FString & StrVal)
```

[Разбор связанной реализации](symbols-0818.md#sym-817647)

Комментарий исходника

```
template <> UE_API void TG_Var_SetValueFromString(struct FTG_Texture& Value, const FString& StrVal);
```

<a id="sym-818791"></a>

## ENUM_RANGE_BY_FIRST_AND_LAST

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 27 · prototype

```
ENUM_RANGE_BY_FIRST_AND_LAST(ETG_VariantType,ETG_VariantType::Scalar,ETG_VariantType::Texture)
```

[Одноимённые определения макроса](macros.md#macro-512)

<a id="sym-818792"></a>

## FTG_Variant::FTG_Variant

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 41 · prototype

```
UE_API FTG_Variant::FTG_Variant()
```

[Разбор связанной реализации](symbols-0818.md#sym-817707)

<a id="sym-818793"></a>

## FTG_Variant::FTG_Variant

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 42 · prototype

```
UE_API FTG_Variant::FTG_Variant(const FTG_Variant & RHS)
```

[Разбор связанной реализации](symbols-0818.md#sym-817708)

<a id="sym-818794"></a>

## FTG_Variant::FTG_Variant

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 43 · prototype

```
UE_API FTG_Variant::FTG_Variant(float RHS)
```

[Разбор связанной реализации](symbols-0818.md#sym-817709)

<a id="sym-818795"></a>

## FTG_Variant::FTG_Variant

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 44 · prototype

```
UE_API FTG_Variant::FTG_Variant(FVector4f RHS)
```

[Разбор связанной реализации](symbols-0818.md#sym-817710)

<a id="sym-818796"></a>

## FTG_Variant::FTG_Variant

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 45 · prototype

```
UE_API FTG_Variant::FTG_Variant(FLinearColor RHS)
```

[Разбор связанной реализации](symbols-0818.md#sym-817711)

<a id="sym-818797"></a>

## FTG_Variant::FTG_Variant

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 46 · prototype

```
UE_API FTG_Variant::FTG_Variant(FTG_Texture RHS)
```

[Разбор связанной реализации](symbols-0818.md#sym-817712)

<a id="sym-818798"></a>

## FTG_Variant::operator =

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 48 · prototype

```
UE_API FTG_Variant & FTG_Variant::operator =(const FTG_Variant & RHS)
```

[Разбор связанной реализации](symbols-0818.md#sym-817727)

<a id="sym-818799"></a>

## FTG_Variant::operator =

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 49 · prototype

```
UE_API FTG_Variant & FTG_Variant::operator =(const float RHS)
```

[Разбор связанной реализации](symbols-0818.md#sym-817728)

<a id="sym-818800"></a>

## FTG_Variant::operator =

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 50 · prototype

```
UE_API FTG_Variant & FTG_Variant::operator =(const FVector4f RHS)
```

[Разбор связанной реализации](symbols-0818.md#sym-817729)

<a id="sym-818801"></a>

## FTG_Variant::operator =

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 51 · prototype

```
UE_API FTG_Variant & FTG_Variant::operator =(const FLinearColor RHS)
```

[Разбор связанной реализации](symbols-0818.md#sym-817730)

<a id="sym-818802"></a>

## FTG_Variant::operator =

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 52 · prototype

```
UE_API FTG_Variant & FTG_Variant::operator =(const FTG_Texture RHS)
```

[Разбор связанной реализации](symbols-0818.md#sym-817731)

<a id="sym-818803"></a>

## FTG_Variant::operator ==

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 53 · prototype

```
UE_API bool FTG_Variant::operator ==(const FTG_Variant & RHS) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817732)

<a id="sym-818804"></a>

## FTG_Variant::GetNameFromType

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 56 · function

```
FName FTG_Variant::GetNameFromType(ETG_VariantType InType)
```

AST · строки 56–72

```
59 Если (InType == ETG_VariantType::Invalid)
60   Возвращает TEXT("Scalar")
65 Объявляет — static FName VariantType_Names[] = { TEXT("Scalar"), TEXT("Color"), TEXT("Vector"), TEXT("Texture"), };
71 Возвращает VariantType_Names[static_cast<uint32>(InType)]
```

<a id="sym-818805"></a>

## FTG_Variant::GetArgNameFromType

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 75 · function

```
FName FTG_Variant::GetArgNameFromType(ETG_VariantType InType)
```

AST · строки 75–88

```
78 Если (InType == ETG_VariantType::Invalid)
79   Возвращает TEXT("FTG_Variant.Scalar")
81 Объявляет — static FName ArgVariantType_Names[] = { TEXT("FTG_Variant.Scalar"), TEXT("FTG_Variant.Color"), TEXT("FTG_Variant.Vector"), TEXT("FTG_Variant.Texture"), };
87 Возвращает ArgVariantType_Names[static_cast<uint32>(InType)]
```

<a id="sym-818806"></a>

## FTG_Variant::GetTypeFromName

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 93 · function

```
ETG_VariantType FTG_Variant::GetTypeFromName(const FName & InTypeName)
```

AST · строки 93–109

```
98 Объявляет — static TMap<FName, ETG_VariantType> VariantType_NameToEnumTable = { {TEXT("Scalar"), EType::Scalar}, {TEXT("float"), EType::Scalar}, {TEXT("FTG_Variant.Scalar"), EType::Scalar}, {TEXT("Color"), EType::Color}, {TEXT("FLinearColor"), EType::Color}, {TEXT("FTG_Variant.Color"), EType::Color}, {TEXT("Vector"), EType::Vector}, {TEXT("FVector4f"), EType::Vector}, {TEXT("FTG_Variant.Vector"), EType::Vector}, {TEXT("Texture"), EType::Texture}, {TEXT("FTG_Texture"), EType::Texture}, {TEXT("FTG_Variant.Texture"), EType::Texture}, };
104 Объявляет — auto FoundType = VariantType_NameToEnumTable.Find(InTypeName);
105 Если (FoundType)
106   Возвращает (*FoundType)
107 Иначе
108   Возвращает EType::Scalar
```

<a id="sym-818807"></a>

## FTG_Variant::IsScalar

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 112 · function

```
bool FTG_Variant::IsScalar(EType InType)
```

AST · строки 112–112

```
112 Возвращает (InType == EType::Scalar)
```

<a id="sym-818808"></a>

## FTG_Variant::IsColor

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 113 · function

```
bool FTG_Variant::IsColor(EType InType)
```

AST · строки 113–113

```
113 Возвращает (InType == EType::Color)
```

<a id="sym-818809"></a>

## FTG_Variant::IsVector

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 114 · function

```
bool FTG_Variant::IsVector(EType InType)
```

AST · строки 114–114

```
114 Возвращает (InType == EType::Vector)
```

<a id="sym-818810"></a>

## FTG_Variant::IsTexture

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 115 · function

```
bool FTG_Variant::IsTexture(EType InType)
```

AST · строки 115–115

```
115 Возвращает (InType == EType::Texture)
```

<a id="sym-818811"></a>

## FTG_Variant::IsInvalid

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 116 · function

```
bool FTG_Variant::IsInvalid(EType InType)
```

AST · строки 116–116

```
116 Возвращает (InType == EType::Invalid)
```

<a id="sym-818812"></a>

## FTG_Variant::WhichCommonType

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 119 · function

```
EType FTG_Variant::WhichCommonType(EType T0,EType T1)
```

AST · строки 119–125

```
121 Если (T0 >= T1)
122   Возвращает T0
123 Иначе
124   Возвращает T1
```

<a id="sym-818813"></a>

## operator <<

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 126 · function

```
FArchive & operator <<(FArchive & Ar,FTG_Variant & D)
```

Границы Ctags · строки 126–129

```
128 Возвращает Ar << D.Data
```

<a id="sym-818814"></a>

## FTG_Variant::Serialize

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 130 · prototype

```
UE_API bool FTG_Variant::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0818.md#sym-817713)

<a id="sym-818815"></a>

## FTG_Variant::GetType

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 138 · function

```
EType FTG_Variant::GetType() const
```

AST · строки 138–138

```
138 Возвращает (EType) Data.GetIndex()
```

<a id="sym-818816"></a>

## FTG_Variant::ResetTypeAs

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 143 · prototype

```
UE_API bool FTG_Variant::ResetTypeAs(EType InType)
```

[Разбор связанной реализации](symbols-0818.md#sym-817714)

Комментарий исходника

```
Reset the Variant to the specified type,
If the type is changed, the value is reset to 0
return true if the type as mutated
```

<a id="sym-818817"></a>

## FTG_Variant::IsScalar

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 147 · function

```
bool FTG_Variant::IsScalar() const
```

AST · строки 147–147

```
147 Возвращает IsScalar(GetType())
```

<a id="sym-818818"></a>

## FTG_Variant::IsColor

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 148 · function

```
bool FTG_Variant::IsColor() const
```

AST · строки 148–148

```
148 Возвращает IsColor(GetType())
```

<a id="sym-818819"></a>

## FTG_Variant::IsVector

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 149 · function

```
bool FTG_Variant::IsVector() const
```

AST · строки 149–149

```
149 Возвращает IsVector(GetType())
```

<a id="sym-818820"></a>

## FTG_Variant::IsTexture

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 150 · function

```
bool FTG_Variant::IsTexture() const
```

AST · строки 150–150

```
150 Возвращает IsTexture(GetType())
```

<a id="sym-818821"></a>

## FTG_Variant::operator bool

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 153 · prototype

```
UE_API FTG_Variant::operator bool() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817733)

<a id="sym-818822"></a>

## FTG_Variant::GetScalar

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 157 · prototype

```
UE_API const float & FTG_Variant::GetScalar() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817715)

Комментарий исходника

```
Getter and Editor
The getter methods are valid ONLY if the type matches
```

<a id="sym-818823"></a>

## FTG_Variant::GetColor

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 158 · prototype

```
UE_API const FLinearColor & FTG_Variant::GetColor() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817717)

<a id="sym-818824"></a>

## FTG_Variant::GetVector

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 159 · prototype

```
UE_API const FVector4f & FTG_Variant::GetVector() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817722)

<a id="sym-818825"></a>

## FTG_Variant::GetTexture

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 160 · prototype

```
UE_API const FTG_Texture & FTG_Variant::GetTexture() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817724)

<a id="sym-818826"></a>

## FTG_Variant::GetTexture

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 161 · prototype

```
UE_API FTG_Texture & FTG_Variant::GetTexture()
```

[Разбор связанной реализации](symbols-0818.md#sym-817725)

<a id="sym-818827"></a>

## FTG_Variant::GetColor

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 163 · prototype

```
UE_API FLinearColor FTG_Variant::GetColor(FLinearColor Default=FLinearColor::Black)
```

[Разбор связанной реализации](symbols-0818.md#sym-817718)

<a id="sym-818828"></a>

## FTG_Variant::GetVector

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 164 · prototype

```
UE_API FVector4f FTG_Variant::GetVector(FVector4f Default=FVector4f{ 0, 0, 0, 0 })
```

[Разбор связанной реализации](symbols-0818.md#sym-817719)

<a id="sym-818829"></a>

## FTG_Variant::GetTexture

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 165 · prototype

```
UE_API FTG_Texture FTG_Variant::GetTexture(FTG_EvaluationContext * InContext,FTG_Texture Default={ TextureHelper::GBlack },const BufferDescriptor * DesiredDesc=nullptr)
```

[Разбор связанной реализации](symbols-0818.md#sym-817720)

<a id="sym-818830"></a>

## FTG_Variant::EditScalar

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 169 · prototype

```
UE_API float & FTG_Variant::EditScalar()
```

[Разбор связанной реализации](symbols-0818.md#sym-817716)

Комментарий исходника

```
The editor methods are calling ResetTypeAs(expectedType)
and thus the Variant will mutate to the expected type and assigned 0
```

<a id="sym-818831"></a>

## FTG_Variant::EditColor

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 170 · prototype

```
UE_API FLinearColor & FTG_Variant::EditColor()
```

[Разбор связанной реализации](symbols-0818.md#sym-817721)

<a id="sym-818832"></a>

## FTG_Variant::EditVector

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 171 · prototype

```
UE_API FVector4f & FTG_Variant::EditVector()
```

[Разбор связанной реализации](symbols-0818.md#sym-817723)

<a id="sym-818833"></a>

## FTG_Variant::EditTexture

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 172 · prototype

```
UE_API FTG_Texture & FTG_Variant::EditTexture()
```

[Разбор связанной реализации](symbols-0818.md#sym-817726)

<a id="sym-818834"></a>

## FTG_VariantArray::SetNum

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 201 · prototype

```
UE_API void FTG_VariantArray::SetNum(int Count)
```

[Разбор связанной реализации](symbols-0818.md#sym-817736)

<a id="sym-818835"></a>

## FTG_VariantArray::Set

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 202 · prototype

```
UE_API void FTG_VariantArray::Set(int Index,const FTG_Variant & Var)
```

[Разбор связанной реализации](symbols-0818.md#sym-817737)

<a id="sym-818836"></a>

## FTG_VariantArray::Set

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 203 · prototype

```
UE_API void FTG_VariantArray::Set(int Index,const FTG_Texture & Tex)
```

[Разбор связанной реализации](symbols-0818.md#sym-817738)

<a id="sym-818837"></a>

## FTG_VariantArray::CopyFrom

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 204 · prototype

```
UE_API void FTG_VariantArray::CopyFrom(const FTG_VariantArray & RHS)
```

[Разбор связанной реализации](symbols-0818.md#sym-817739)

<a id="sym-818838"></a>

## FTG_VariantArray::SetViewIndex

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 205 · prototype

```
UE_API void FTG_VariantArray::SetViewIndex(int Index)
```

[Разбор связанной реализации](symbols-0818.md#sym-817740)

<a id="sym-818839"></a>

## FTG_VariantArray::IsTexture

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 207 · function

```
bool FTG_VariantArray::IsTexture()
```

AST · строки 207–210

```
209 Возвращает !Array.IsEmpty() && Array[0].IsTexture()
```

<a id="sym-818840"></a>

## FTG_VariantArray::Num

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 212 · function

```
int FTG_VariantArray::Num() const
```

Возвращает результат Array.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает Array.Num()
```

<a id="sym-818841"></a>

## FTG_VariantArray::Get

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 217 · function

```
FTG_Variant & FTG_VariantArray::Get(int Index)
```

Границы Ctags · строки 217–221

```
219 Вызывает check(Index >= 0 && Index < Array.Num())
220 Возвращает Array[Index]
```

<a id="sym-818842"></a>

## FTG_VariantArray::Get

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 223 · function

```
const FTG_Variant & FTG_VariantArray::Get(int Index) const
```

Границы Ctags · строки 223–227

```
225 Вызывает check(Index >= 0 && Index < Array.Num())
226 Возвращает Array[Index]
```

<a id="sym-818843"></a>

## FTG_VariantArray::GetArray

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 229 · function

```
const TArray<FTG_Variant> & FTG_VariantArray::GetArray() const
```

Границы Ctags · строки 229–232

```
231 Возвращает Array
```

<a id="sym-818844"></a>

## FTG_VariantArray::GetViewTexturePtr

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 234 · function

```
FTG_Texture * FTG_VariantArray::GetViewTexturePtr()
```

Границы Ctags · строки 234–240

```
236 Если (ViewIndex >= 0 && ViewIndex < Array.Num() && Array[ViewIndex].IsTexture())
237   Возвращает &(Array[ViewIndex].GetTexture())
239 Возвращает nullptr
```

<a id="sym-818845"></a>

## FTG_VariantArray::GetViewTexture

Plugins/TextureGraph/Source/TextureGraph/Public/TG_Variant.h, строка 242 · function

```
FTG_Texture FTG_VariantArray::GetViewTexture() const
```

AST · строки 242–248

```
244 Если (ViewIndex >= 0 && ViewIndex < Array.Num() && Array[ViewIndex].IsTexture())
245   Возвращает Array[ViewIndex].GetTexture()
247 Возвращает FTG_Texture::GetBlack()
```

<a id="sym-818846"></a>

## UTextureGraphBase::GetMaxWidth

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 22 · prototype

```
EResolution UTextureGraphBase::GetMaxWidth()
```

[Разбор связанной реализации](symbols-0818.md#sym-817766)

<a id="sym-818847"></a>

## UTextureGraphBase::GetMaxHeight

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 24 · prototype

```
EResolution UTextureGraphBase::GetMaxHeight()
```

[Разбор связанной реализации](symbols-0818.md#sym-817768)

<a id="sym-818848"></a>

## UTextureGraphBase::GetMaxBufferChannels

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 26 · prototype

```
int32 UTextureGraphBase::GetMaxBufferChannels()
```

[Разбор связанной реализации](symbols-0818.md#sym-817770)

<a id="sym-818849"></a>

## UTextureGraphBase::GetMaxBufferFormat

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 28 · prototype

```
BufferFormat UTextureGraphBase::GetMaxBufferFormat()
```

[Разбор связанной реализации](symbols-0818.md#sym-817772)

<a id="sym-818850"></a>

## UTextureGraphBase::Serialize

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 31 · prototype

```
void UTextureGraphBase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0818.md#sym-817757)

Комментарий исходника

```
Override Serialize method of UObject
```

<a id="sym-818851"></a>

## UTextureGraphBase::PostLoad

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 34 · prototype

```
void UTextureGraphBase::PostLoad()
```

[Разбор связанной реализации](symbols-0818.md#sym-817758)

Комментарий исходника

```
Override the PostLoad method of UObject to allocate settings
```

<a id="sym-818852"></a>

## UTextureGraphBase::PreSave

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 37 · prototype

```
void UTextureGraphBase::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817759)

Комментарий исходника

```
Override PreSave method of UObject
```

<a id="sym-818853"></a>

## UTextureGraphBase::PostMeshLoad

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 38 · prototype

```
void UTextureGraphBase::PostMeshLoad()
```

[Разбор связанной реализации](symbols-0818.md#sym-817761)

<a id="sym-818854"></a>

## UTextureGraphBase::Graph

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 41 · function

```
const UTG_Graph * UTextureGraphBase::Graph() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 41–41

```
41 Возвращает nullptr
```

<a id="sym-818855"></a>

## UTextureGraphBase::Graph

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 42 · function

```
UTG_Graph * UTextureGraphBase::Graph()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 42–42

```
42 Возвращает nullptr
```

<a id="sym-818856"></a>

## UTextureGraphBase::Construct

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 45 · prototype

```
void UTextureGraphBase::Construct(FString Name)
```

[Разбор связанной реализации](symbols-0818.md#sym-817756)

Комментарий исходника

```
Construct the script giving it its name Initialize to a default one output script
```

<a id="sym-818857"></a>

## UTextureGraphBase::InvalidateAll

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 47 · prototype

```
void UTextureGraphBase::InvalidateAll()
```

[Разбор связанной реализации](symbols-0818.md#sym-817764)

<a id="sym-818858"></a>

## UTextureGraphBase::Update

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 48 · prototype

```
void UTextureGraphBase::Update(MixUpdateCyclePtr InCycle)
```

[Разбор связанной реализации](symbols-0818.md#sym-817760)

<a id="sym-818859"></a>

## UTextureGraphBase::Initialize

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 49 · function

```
void UTextureGraphBase::Initialize()
```

Границы Ctags · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-818860"></a>

## UTextureGraphBase::TriggerUpdate

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 51 · prototype

```
void UTextureGraphBase::TriggerUpdate(bool Tweaking)
```

[Разбор связанной реализации](symbols-0818.md#sym-817763)

<a id="sym-818861"></a>

## UTextureGraphBase::FlushInvalidations

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 52 · prototype

```
void UTextureGraphBase::FlushInvalidations()
```

[Разбор связанной реализации](symbols-0818.md#sym-817762)

<a id="sym-818862"></a>

## UTextureGraphBase::UpdateGlobalTGSettings

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 53 · prototype

```
void UTextureGraphBase::UpdateGlobalTGSettings()
```

[Разбор связанной реализации](symbols-0818.md#sym-817765)

<a id="sym-818863"></a>

## UTextureGraphBase::Log

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 54 · prototype

```
void UTextureGraphBase::Log() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817774)

<a id="sym-818864"></a>

## UTextureGraph::GatherAllDependentGraphs

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 67 · prototype

```
UE_API void UTextureGraph::GatherAllDependentGraphs(TArray<UTextureGraph * > & DependentGraphs) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817753)

<a id="sym-818865"></a>

## UTextureGraph::CheckRecursiveDependency

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 69 · prototype

```
UE_API bool UTextureGraph::CheckRecursiveDependency(const UTextureGraph * InTextureGraph) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817749)

<a id="sym-818866"></a>

## UTextureGraph::Construct

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 72 · prototype

```
UE_API void UTextureGraph::Construct(FString Name)
```

[Разбор связанной реализации](symbols-0818.md#sym-817751)

<a id="sym-818867"></a>

## UTextureGraph::Graph

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 73 · function

```
const UTG_Graph * UTextureGraph::Graph() const
```

AST · строки 73–73

```
73 Возвращает TextureGraph
```

<a id="sym-818868"></a>

## UTextureGraph::Graph

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 74 · function

```
UTG_Graph * UTextureGraph::Graph()
```

AST · строки 74–74

```
74 Возвращает TextureGraph
```

<a id="sym-818869"></a>

## UTextureGraph::IsDependentOn

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 75 · prototype

```
UE_API bool UTextureGraph::IsDependentOn(const UTextureGraph * TextureGraph) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817755)

<a id="sym-818870"></a>

## UTextureGraph::HasCyclicDependency

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 76 · prototype

```
UE_API bool UTextureGraph::HasCyclicDependency() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817752)

<a id="sym-818871"></a>

## UTextureGraphInstance::Construct

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 100 · prototype

```
UE_API void UTextureGraphInstance::Construct(FString Name)
```

[Разбор связанной реализации](symbols-0818.md#sym-817741)

<a id="sym-818872"></a>

## UTextureGraphInstance::CopyParamsToRuntimeGraph

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 102 · prototype

```
UE_API void UTextureGraphInstance::CopyParamsToRuntimeGraph()
```

[Разбор связанной реализации](symbols-0818.md#sym-817742)

<a id="sym-818873"></a>

## UTextureGraphInstance::CheckOutputSettingsMatch

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 103 · prototype

```
UE_API bool UTextureGraphInstance::CheckOutputSettingsMatch(const TObjectPtr<UTextureGraphBase> & Parent) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817745)

<a id="sym-818874"></a>

## UTextureGraphInstance::UpdateOutputSettingsFromGraph

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 104 · prototype

```
UE_API void UTextureGraphInstance::UpdateOutputSettingsFromGraph()
```

[Разбор связанной реализации](symbols-0818.md#sym-817746)

<a id="sym-818875"></a>

## UTextureGraphInstance::SetParent

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 106 · prototype

```
UE_API void UTextureGraphInstance::SetParent(const TObjectPtr<UTextureGraphBase> & Parent)
```

[Разбор связанной реализации](symbols-0818.md#sym-817743)

<a id="sym-818876"></a>

## UTextureGraphInstance::PreSave

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 109 · prototype

```
UE_API void UTextureGraphInstance::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817744)

Комментарий исходника

```
Override PreSave method of UObject
```

<a id="sym-818877"></a>

## UTextureGraphInstance::Graph

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 111 · function

```
const UTG_Graph * UTextureGraphInstance::Graph() const
```

Возвращает результат RuntimeGraph.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает RuntimeGraph.Get()
```

<a id="sym-818878"></a>

## UTextureGraphInstance::Graph

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 112 · prototype

```
UE_API UTG_Graph * UTextureGraphInstance::Graph()
```

[Разбор связанной реализации](symbols-0818.md#sym-817747)

<a id="sym-818879"></a>

## UTextureGraphInstance::Initialize

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraph.h, строка 113 · prototype

```
UE_API void UTextureGraphInstance::Initialize()
```

[Разбор связанной реализации](symbols-0818.md#sym-817748)

<a id="sym-818880"></a>

## FTextureGraphModule::StartupModule

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraphModule.h, строка 14 · prototype

```
void FTextureGraphModule::StartupModule()
```

[Разбор связанной реализации](symbols-0818.md#sym-817775)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-818881"></a>

## FTextureGraphModule::ShutdownModule

Plugins/TextureGraph/Source/TextureGraph/Public/TextureGraphModule.h, строка 15 · prototype

```
void FTextureGraphModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0818.md#sym-817776)

<a id="sym-818882"></a>

## UAssetDefinition_TextureGraph::OpenAssets

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraph.cpp, строка 20 · function

```
EAssetCommandResult UAssetDefinition_TextureGraph::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 20–29

```
22 Перебор — for (UTextureGraph* TextureGraph : OpenArgs.LoadObjects<UTextureGraph>())
24   Объявляет — FTextureGraphEditorModule* TextureEditorModule = &FModuleManager::LoadModuleChecked<FTextureGraphEditorModule>("TextureGraphEditor");
25   Вызывает TextureEditorModule->CreateTextureGraphEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, TextureGraph)
28 Возвращает EAssetCommandResult::Handled
```

<a id="sym-818883"></a>

## UAssetDefinition_TextureGraph::GetAssetOpenSupport

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraph.cpp, строка 31 · function

```
FAssetOpenSupport UAssetDefinition_TextureGraph::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

Возвращает результат FAssetOpenSupport с аргументами OpenSupportArgs.OpenMethod,OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit || OpenSupportArgs.OpenMethod == EAssetOpenMethod::View. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает FAssetOpenSupport(OpenSupportArgs.OpenMethod,OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit || OpenSupportArgs.OpenMethod == EAssetOpenMethod::View)
```

<a id="sym-818884"></a>

## MenuExtension_TextureGraph::ExecuteExportTextureGraph

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraph.cpp, строка 43 · function

```
void MenuExtension_TextureGraph::ExecuteExportTextureGraph(const FToolMenuContext & InContext)
```

AST · строки 43–56

```
45 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
47   Объявляет — const TArray<UTextureGraph*> &TextureGraphs = CBContext->LoadSelectedObjects<UTextureGraph>();
48   Объявляет — const FTextureGraphEditorModule& TextureGraphEditorModule = FModuleManager::Get().LoadModuleChecked<FTextureGraphEditorModule>(TEXT("TextureGraphEditor"));
50   Цикл — for (auto TextureGraphIt = TextureGraphs.CreateConstIterator(); TextureGraphIt; ++TextureGraphIt)
52     Вызывает TextureGraphEditorModule.GetTextureExporter()->SetTextureGraphToExport(*TextureGraphIt)
```

<a id="sym-818885"></a>

## MenuExtension_TextureGraph::ExecuteNewTextureGraphInstance

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraph.cpp, строка 57 · function

```
void MenuExtension_TextureGraph::ExecuteNewTextureGraphInstance(const FToolMenuContext & InContext)
```

AST · строки 57–72

```
59 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
62   Вызывает IAssetTools::Get().CreateAssetsFrom<UTextureGraph>( CBContext->LoadSelectedObjects<UTextureGraph>(), UTextureGraphInstance::StaticClass(), TEXT("_Inst"), [](UTextureGraph* SourceObject) { UTG_InstanceFactory* Factory = NewObject<UTG_InstanceFactory>(); Factory->InitialParent = SourceObject; return Factory; } )
```

<a id="sym-818886"></a>

## MenuExtension_TextureGraph::ExecuteNewTextureGraphInstance::__anonb5cd7a070102

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraph.cpp, строка 64 · function

```
MenuExtension_TextureGraph::ExecuteNewTextureGraphInstance::__anonb5cd7a070102(UTextureGraph* SourceObject)
```

Лямбда AST · строки 64–68

```
63 Захват лямбды — []
65 Объявляет — UTG_InstanceFactory* Factory = NewObject<UTG_InstanceFactory>();
66 Записывает в Factory->InitialParent значение SourceObject
67 Возвращает Factory
```

<a id="sym-818887"></a>

## MenuExtension_TextureGraph::__anonb5cd7a070202

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraph.cpp, строка 74 · function

```
MenuExtension_TextureGraph::__anonb5cd7a070202
```

Лямбда AST · строки 74–114

```
74 Захват лямбды — []
75 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); { UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UTextureGraph::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { { const TAttribute<FText> Label = LOCTEXT("TextureGraph_Export", "Export Texture Graph"); const TAttribute<FText> ToolTip = LOCTEXT("Texture_ExportTextureGraphTooltip", "Allows Exporting Texture Graph with parameter changes."); const FSlateIcon Icon = FSlateIcon(); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteExportTextureGraph); InSection.AddMenuEntry("Texture_Export", Label, ToolTip, Icon, UIAction); } } })); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { { const TAttribute<FText> Label = LOCTEXT("TextureGraph_NewInstance", "Create Texture Graph Instance"); const TAttribute<FText> ToolTip = LOCTEXT("TextureGraph_NewInstanceTooltip", "Creates a parameterized Texture Graph Instance using this Texture Graph as a base"); const FSlateIcon Icon = FSlateIcon(); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewTextureGraphInstance); InSection.AddMenuEntry("TextureGraph_NewInstance", Label, ToolTip, Icon, UIAction); } } })); } }))
```

<a id="sym-818888"></a>

## MenuExtension_TextureGraph::__anonb5cd7a070202::__anonb5cd7a070302

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraph.cpp, строка 76 · function

```
MenuExtension_TextureGraph::__anonb5cd7a070202::__anonb5cd7a070302()
```

Лямбда AST · строки 76–113

```
75 Захват лямбды — []
77 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
80 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UTextureGraph::StaticClass());
82 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
83 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { { const TAttribute<FText> Label = LOCTEXT("TextureGraph_Export", "Export Texture Graph"); const TAttribute<FText> ToolTip = LOCTEXT("Texture_ExportTextureGraphTooltip", "Allows Exporting Texture Graph with parameter changes."); const FSlateIcon Icon = FSlateIcon(); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteExportTextureGraph); InSection.AddMenuEntry("Texture_Export", Label, ToolTip, Icon, UIAction); } } }))
97 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { { const TAttribute<FText> Label = LOCTEXT("TextureGraph_NewInstance", "Create Texture Graph Instance"); const TAttribute<FText> ToolTip = LOCTEXT("TextureGraph_NewInstanceTooltip", "Creates a parameterized Texture Graph Instance using this Texture Graph as a base"); const FSlateIcon Icon = FSlateIcon(); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewTextureGraphInstance); InSection.AddMenuEntry("TextureGraph_NewInstance", Label, ToolTip, Icon, UIAction); } } }))
```

<a id="sym-818889"></a>

## MenuExtension_TextureGraph::__anonb5cd7a070202::__anonb5cd7a070302::__anonb5cd7a070402

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraph.cpp, строка 84 · function

```
MenuExtension_TextureGraph::__anonb5cd7a070202::__anonb5cd7a070302::__anonb5cd7a070402(FToolMenuSection& InSection)
```

Лямбда AST · строки 84–95

```
83 Захват лямбды — []
85 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
88   Объявляет — const TAttribute<FText> Label = LOCTEXT("TextureGraph_Export", "Export Texture Graph");
89   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Texture_ExportTextureGraphTooltip", "Allows Exporting Texture Graph with parameter changes.");
90   Объявляет — const FSlateIcon Icon = FSlateIcon();
91   Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteExportTextureGraph);
92   Вызывает InSection.AddMenuEntry("Texture_Export", Label, ToolTip, Icon, UIAction)
```

<a id="sym-818890"></a>

## MenuExtension_TextureGraph::__anonb5cd7a070202::__anonb5cd7a070302::__anonb5cd7a070502

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraph.cpp, строка 98 · function

```
MenuExtension_TextureGraph::__anonb5cd7a070202::__anonb5cd7a070302::__anonb5cd7a070502(FToolMenuSection& InSection)
```

Лямбда AST · строки 98–109

```
97 Захват лямбды — []
99 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
102   Объявляет — const TAttribute<FText> Label = LOCTEXT("TextureGraph_NewInstance", "Create Texture Graph Instance");
103   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("TextureGraph_NewInstanceTooltip", "Creates a parameterized Texture Graph Instance using this Texture Graph as a base");
104   Объявляет — const FSlateIcon Icon = FSlateIcon();
105   Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewTextureGraphInstance);
106   Вызывает InSection.AddMenuEntry("TextureGraph_NewInstance", Label, ToolTip, Icon, UIAction)
```

<a id="sym-818891"></a>

## UAssetDefinition_TextureGraph::GetAssetDisplayName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraph.h, строка 17 · function

```
FText UAssetDefinition_TextureGraph::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_TextureGraph", "Texture Graph". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_TextureGraph", "Texture Graph")
```

<a id="sym-818892"></a>

## UAssetDefinition_TextureGraph::GetAssetColor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraph.h, строка 18 · function

```
FLinearColor UAssetDefinition_TextureGraph::GetAssetColor() const
```

Возвращает результат FLinearColor с аргументами FColor::Emerald. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor::Emerald)
```

<a id="sym-818893"></a>

## UAssetDefinition_TextureGraph::GetAssetClass

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraph.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_TextureGraph::GetAssetClass() const
```

Возвращает результат UTextureGraph::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UTextureGraph::StaticClass()
```

<a id="sym-818894"></a>

## UAssetDefinition_TextureGraph::GetAssetCategories

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraph.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_TextureGraph::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Texture, NSLOCTEXT("AssetDefinition", "TextureGraph_SubMenu", "Texture Graph"), ECategoryMenuType::Section) };
23 Возвращает Categories
```

<a id="sym-818895"></a>

## UAssetDefinition_TextureGraph::GetAssetOpenSupport

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraph.h, строка 26 · prototype

```
FAssetOpenSupport UAssetDefinition_TextureGraph::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

[Разбор связанной реализации](symbols-0819.md#sym-818883)

<a id="sym-818896"></a>

## UAssetDefinition_TextureGraph::OpenAssets

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraph.h, строка 27 · prototype

```
EAssetCommandResult UAssetDefinition_TextureGraph::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0819.md#sym-818882)

<a id="sym-818897"></a>

## UAssetDefinition_TextureGraphInstance::OpenAssets

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraphInstance.cpp, строка 20 · function

```
EAssetCommandResult UAssetDefinition_TextureGraphInstance::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 20–29

```
22 Перебор — for (UTextureGraphInstance* TextureGraphInstance : OpenArgs.LoadObjects<UTextureGraphInstance>())
24   Объявляет — FTextureGraphEditorModule* TextureEditorModule = &FModuleManager::LoadModuleChecked<FTextureGraphEditorModule>("TextureGraphEditor");
25   Вызывает TextureEditorModule->CreateTextureGraphInstanceEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, TextureGraphInstance)
28 Возвращает EAssetCommandResult::Handled
```

<a id="sym-818898"></a>

## UAssetDefinition_TextureGraphInstance::GetAssetOpenSupport

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraphInstance.cpp, строка 31 · function

```
FAssetOpenSupport UAssetDefinition_TextureGraphInstance::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

Возвращает результат FAssetOpenSupport с аргументами OpenSupportArgs.OpenMethod,OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit || OpenSupportArgs.OpenMethod == EAssetOpenMethod::View. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает FAssetOpenSupport(OpenSupportArgs.OpenMethod,OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit || OpenSupportArgs.OpenMethod == EAssetOpenMethod::View)
```

<a id="sym-818899"></a>

## MenuExtension_TextureGraphInstance::ExecuteExportTextureGraphInstance

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraphInstance.cpp, строка 42 · function

```
void MenuExtension_TextureGraphInstance::ExecuteExportTextureGraphInstance(const FToolMenuContext & InContext)
```

AST · строки 42–55

```
44 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
46   Объявляет — const TArray<UTextureGraphInstance*> &TextureGraphs = CBContext->LoadSelectedObjects<UTextureGraphInstance>();
47   Объявляет — const FTextureGraphEditorModule& TextureGraphEditorModule = FModuleManager::Get().LoadModuleChecked<FTextureGraphEditorModule>(TEXT("TextureGraphEditor"));
49   Цикл — for (auto TextureGraphIt = TextureGraphs.CreateConstIterator(); TextureGraphIt; ++TextureGraphIt)
51     Вызывает TextureGraphEditorModule.GetTextureExporter()->SetTextureGraphToExport((*TextureGraphIt))
```

<a id="sym-818900"></a>

## MenuExtension_TextureGraphInstance::ExecuteNewTextureGraphInstance

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraphInstance.cpp, строка 56 · function

```
void MenuExtension_TextureGraphInstance::ExecuteNewTextureGraphInstance(const FToolMenuContext & InContext)
```

AST · строки 56–71

```
58 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
61   Вызывает IAssetTools::Get().CreateAssetsFrom<UTextureGraphInstance>( CBContext->LoadSelectedObjects<UTextureGraphInstance>(), UTextureGraphInstance::StaticClass(), TEXT("_Inst"), [](UTextureGraphInstance* SourceObject) { UTG_InstanceFactory* Factory = NewObject<UTG_InstanceFactory>(); Factory->InitialParent = SourceObject; return Factory; } )
```

<a id="sym-818901"></a>

## MenuExtension_TextureGraphInstance::ExecuteNewTextureGraphInstance::__anonf96bbe3c0102

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraphInstance.cpp, строка 63 · function

```
MenuExtension_TextureGraphInstance::ExecuteNewTextureGraphInstance::__anonf96bbe3c0102(UTextureGraphInstance* SourceObject)
```

Лямбда AST · строки 63–67

```
62 Захват лямбды — []
64 Объявляет — UTG_InstanceFactory* Factory = NewObject<UTG_InstanceFactory>();
65 Записывает в Factory->InitialParent значение SourceObject
66 Возвращает Factory
```

<a id="sym-818902"></a>

## MenuExtension_TextureGraphInstance::__anonf96bbe3c0202

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraphInstance.cpp, строка 72 · function

```
MenuExtension_TextureGraphInstance::__anonf96bbe3c0202
```

Лямбда AST · строки 72–110

```
72 Захват лямбды — []
73 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); { UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UTextureGraphInstance::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { { const TAttribute<FText> Label = LOCTEXT("TextureGraphInstance_Export", "Export Texture Graph Instance"); const TAttribute<FText> ToolTip = LOCTEXT("Texture_ExportTextureGraphInstanceTooltip", "Allows Exporting Texture Graph Instance."); const FSlateIcon Icon = FSlateIcon(); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteExportTextureGraphInstance); InSection.AddMenuEntry("Texture_Export", Label, ToolTip, Icon, UIAction); } } })); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { { const TAttribute<FText> Label = LOCTEXT("TextureGraph_NewInstance", "Create Texture Graph Instance"); const TAttribute<FText> ToolTip = LOCTEXT("TextureGraph_NewInstanceTooltip", "Creates a parameterized Texture Graph Instance using this Texture Graph as a base"); const FSlateIcon Icon = FSlateIcon(); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewTextureGraphInstance); InSection.AddMenuEntry("TextureGraph_NewInstance", Label, ToolTip, Icon, UIAction); } } })); } }))
```

<a id="sym-818903"></a>

## MenuExtension_TextureGraphInstance::__anonf96bbe3c0202::__anonf96bbe3c0302

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraphInstance.cpp, строка 74 · function

```
MenuExtension_TextureGraphInstance::__anonf96bbe3c0202::__anonf96bbe3c0302()
```

Лямбда AST · строки 74–109

```
73 Захват лямбды — []
75 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
78 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UTextureGraphInstance::StaticClass());
80 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
81 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { { const TAttribute<FText> Label = LOCTEXT("TextureGraphInstance_Export", "Export Texture Graph Instance"); const TAttribute<FText> ToolTip = LOCTEXT("Texture_ExportTextureGraphInstanceTooltip", "Allows Exporting Texture Graph Instance."); const FSlateIcon Icon = FSlateIcon(); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteExportTextureGraphInstance); InSection.AddMenuEntry("Texture_Export", Label, ToolTip, Icon, UIAction); } } }))
95 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { { const TAttribute<FText> Label = LOCTEXT("TextureGraph_NewInstance", "Create Texture Graph Instance"); const TAttribute<FText> ToolTip = LOCTEXT("TextureGraph_NewInstanceTooltip", "Creates a parameterized Texture Graph Instance using this Texture Graph as a base"); const FSlateIcon Icon = FSlateIcon(); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewTextureGraphInstance); InSection.AddMenuEntry("TextureGraph_NewInstance", Label, ToolTip, Icon, UIAction); } } }))
```

<a id="sym-818904"></a>

## MenuExtension_TextureGraphInstance::__anonf96bbe3c0202::__anonf96bbe3c0302::__anonf96bbe3c0402

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraphInstance.cpp, строка 82 · function

```
MenuExtension_TextureGraphInstance::__anonf96bbe3c0202::__anonf96bbe3c0302::__anonf96bbe3c0402(FToolMenuSection& InSection)
```

Лямбда AST · строки 82–93

```
81 Захват лямбды — []
83 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
86   Объявляет — const TAttribute<FText> Label = LOCTEXT("TextureGraphInstance_Export", "Export Texture Graph Instance");
87   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Texture_ExportTextureGraphInstanceTooltip", "Allows Exporting Texture Graph Instance.");
88   Объявляет — const FSlateIcon Icon = FSlateIcon();
89   Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteExportTextureGraphInstance);
90   Вызывает InSection.AddMenuEntry("Texture_Export", Label, ToolTip, Icon, UIAction)
```

<a id="sym-818905"></a>

## MenuExtension_TextureGraphInstance::__anonf96bbe3c0202::__anonf96bbe3c0302::__anonf96bbe3c0502

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraphInstance.cpp, строка 96 · function

```
MenuExtension_TextureGraphInstance::__anonf96bbe3c0202::__anonf96bbe3c0302::__anonf96bbe3c0502(FToolMenuSection& InSection)
```

Лямбда AST · строки 96–107

```
95 Захват лямбды — []
97 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
100   Объявляет — const TAttribute<FText> Label = LOCTEXT("TextureGraph_NewInstance", "Create Texture Graph Instance");
101   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("TextureGraph_NewInstanceTooltip", "Creates a parameterized Texture Graph Instance using this Texture Graph as a base");
102   Объявляет — const FSlateIcon Icon = FSlateIcon();
103   Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewTextureGraphInstance);
104   Вызывает InSection.AddMenuEntry("TextureGraph_NewInstance", Label, ToolTip, Icon, UIAction)
```

<a id="sym-818906"></a>

## UAssetDefinition_TextureGraphInstance::GetAssetDisplayName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraphInstance.h, строка 17 · function

```
FText UAssetDefinition_TextureGraphInstance::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_TextureGraphInstance", "Texture Graph Instance". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_TextureGraphInstance", "Texture Graph Instance")
```

<a id="sym-818907"></a>

## UAssetDefinition_TextureGraphInstance::GetAssetColor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraphInstance.h, строка 18 · function

```
FLinearColor UAssetDefinition_TextureGraphInstance::GetAssetColor() const
```

Возвращает результат FLinearColor с аргументами FColor::Emerald. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor::Emerald)
```

<a id="sym-818908"></a>

## UAssetDefinition_TextureGraphInstance::GetAssetClass

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraphInstance.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_TextureGraphInstance::GetAssetClass() const
```

Возвращает результат UTextureGraphInstance::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UTextureGraphInstance::StaticClass()
```

<a id="sym-818909"></a>

## UAssetDefinition_TextureGraphInstance::GetAssetCategories

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraphInstance.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_TextureGraphInstance::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Texture, NSLOCTEXT("AssetDefinition", "TextureGraphInstance_SubMenu", "Texture Graph"), ECategoryMenuType::Section) };
23 Возвращает Categories
```

<a id="sym-818910"></a>

## UAssetDefinition_TextureGraphInstance::GetAssetOpenSupport

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraphInstance.h, строка 26 · prototype

```
FAssetOpenSupport UAssetDefinition_TextureGraphInstance::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

[Разбор связанной реализации](symbols-0819.md#sym-818898)

<a id="sym-818911"></a>

## UAssetDefinition_TextureGraphInstance::OpenAssets

Plugins/TextureGraph/Source/TextureGraphEditor/Private/AssetDefinition_TextureGraphInstance.h, строка 27 · prototype

```
EAssetCommandResult UAssetDefinition_TextureGraphInstance::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0819.md#sym-818897)

<a id="sym-818912"></a>

## STG_LevelsSettings::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/STG_LevelsSettings.cpp, строка 10 · function

```
void STG_LevelsSettings::Construct(const FArguments & InArgs)
```

AST · строки 10–65

```
12 Записывает в Levels значение InArgs._Levels
13 Записывает в OnValueChanged значение InArgs._OnValueChanged
14 Объявляет — FName Low = (TEXT("Low"));
15 Объявляет — FName Mid = (TEXT("Mid"));
16 Объявляет — FName High = (TEXT("High"));
18 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(FText::FromName(Low)) ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(LowLevelsSlider, SSlider) .OnValueChanged(this, &STG_LevelsSettings::OnLowChanged) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(FText::FromName(Mid)) ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(MidLevelsSlider, SSlider) .OnValueChanged(this, &STG_LevelsSettings::OnMidChanged) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(FText::FromName(High)) ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(HighLevelsSlider, SSlider) .OnValueChanged(this, &STG_LevelsSettings::OnHighChanged) ] ]
64 Вызывает UpdateLevelsWidget()
```

<a id="sym-818913"></a>

## STG_LevelsSettings::UpdateLevelsWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/STG_LevelsSettings.cpp, строка 67 · function

```
void STG_LevelsSettings::UpdateLevelsWidget()
```

AST · строки 67–78

```
73 Вызывает LowLevelsSlider->SetValue(Levels.Low)
74 Вызывает MidLevelsSlider->SetValue(Levels.Mid)
75 Вызывает HighLevelsSlider->SetValue(Levels.High)
77 Вызывает OnValueChanged.ExecuteIfBound(Levels)
```

<a id="sym-818914"></a>

## STG_LevelsSettings::OnLowChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/STG_LevelsSettings.cpp, строка 80 · function

```
void STG_LevelsSettings::OnLowChanged(float InValue)
```

AST · строки 80–84

```
82 Если (Levels.SetLow(InValue))
83   Вызывает UpdateLevelsWidget()
```

<a id="sym-818915"></a>

## STG_LevelsSettings::OnMidChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/STG_LevelsSettings.cpp, строка 85 · function

```
void STG_LevelsSettings::OnMidChanged(float InValue)
```

AST · строки 85–89

```
87 Если (Levels.SetMid(InValue))
88   Вызывает UpdateLevelsWidget()
```

<a id="sym-818916"></a>

## STG_LevelsSettings::OnHighChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/STG_LevelsSettings.cpp, строка 90 · function

```
void STG_LevelsSettings::OnHighChanged(float InValue)
```

AST · строки 90–94

```
92 Если (Levels.SetHigh(InValue))
93   Вызывает UpdateLevelsWidget()
```

<a id="sym-818917"></a>

## DECLARE_DELEGATE_OneParam

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/STG_LevelsSettings.h, строка 10 · prototype

```
DECLARE_DELEGATE_OneParam(FTG_OnLevelsSettingsValueChanged,const FTG_LevelsSettings &)
```

Явное объявление · строки 10–10

```
Объявляет одноадресный делегат. Аргументы объявления — (FTG_OnLevelsSettingsValueChanged,const FTG_LevelsSettings &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-818918"></a>

## STG_LevelsSettings::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/STG_LevelsSettings.h, строка 16 · function

```
STG_LevelsSettings::SLATE_BEGIN_ARGS(STG_LevelsSettings)
```

AST · строки 16–19

```
16 Инициализирует — : _Levels(), _OnValueChanged()
19 Пустое тело функции.
```

<a id="sym-818919"></a>

## STG_LevelsSettings::SLATE_ARGUMENT

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/STG_LevelsSettings.h, строка 20 · prototype

```
STG_LevelsSettings::SLATE_ARGUMENT(FTG_LevelsSettings,Levels)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-818920"></a>

## STG_LevelsSettings::OnLowChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/STG_LevelsSettings.h, строка 27 · prototype

```
void STG_LevelsSettings::OnLowChanged(float InValue)
```

[Разбор связанной реализации](symbols-0819.md#sym-818914)

<a id="sym-818921"></a>

## STG_LevelsSettings::OnMidChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/STG_LevelsSettings.h, строка 28 · prototype

```
void STG_LevelsSettings::OnMidChanged(float InValue)
```

[Разбор связанной реализации](symbols-0819.md#sym-818915)

<a id="sym-818922"></a>

## STG_LevelsSettings::OnHighChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/STG_LevelsSettings.h, строка 29 · prototype

```
void STG_LevelsSettings::OnHighChanged(float InValue)
```

[Разбор связанной реализации](symbols-0819.md#sym-818916)

<a id="sym-818923"></a>

## STG_LevelsSettings::UpdateLevelsWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/STG_LevelsSettings.h, строка 30 · prototype

```
void STG_LevelsSettings::UpdateLevelsWidget()
```

[Разбор связанной реализации](symbols-0819.md#sym-818913)

<a id="sym-818924"></a>

## STG_TextureHistogram::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/STG_TextureHistogram.cpp, строка 13 · function

```
void STG_TextureHistogram::Construct(const FArguments & InArgs)
```

AST · строки 13–30

```
15 Операция — ChildSlot [ SNew(SBox) .MinDesiredHeight(InArgs._Height) [ SNew(SBorder) .ColorAndOpacity(InArgs._BackgroundColor) .Content() [ SAssignNew(HistogramBars, STG_HistogramBlob) .Curves(ETG_HistogramCurves::Luma) .Height(InArgs._Height) ] ] ]
```

<a id="sym-818925"></a>

## STG_TextureHistogram::SetTexture

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/STG_TextureHistogram.cpp, строка 32 · function

```
void STG_TextureHistogram::SetTexture(FTG_Texture & Source,UTextureGraph * InTextureGraph)
```

AST · строки 32–62

```
34 Если (Source.RasterBlob && InTextureGraph)
36   Если (Source.RasterBlob->IsTransient())
37     Завершает вызов без значения
39   Вызывает Source.RasterBlob->OnFinalise() .then([this, InTextureGraph, Source]() mutable { // OnFinalise can sometimes occur after the editor is closed and thus can potentially // deallocate all corresponding slate objects if (DoesSharedInstanceExist() && !Source.RasterBlob->IsTransient()) { T_TextureHistogram::CreateOnService(InTextureGraph, std::static_pointer_cast<TiledBlob>(Source.RasterBlob), 0); return Source->GetHistogram()->OnFinalise(); } return (AsyncBlobResultPtr)(cti::make_ready_continuable<const Blob*>(nullptr)); }) .then([this, Source]() mutable { // OnFinalise can sometimes occur after the editor is closed and thus can potentially // deallocate all corresponding slate objects if (DoesSharedInstanceExist() && !Source.RasterBlob->IsTransient()) { TiledBlobPtr FinalizedHistogram = std::static_pointer_cast<TiledBlob>(Source.RasterBlob->GetHistogram()); HistogramBars->Update(FinalizedHistogram); } })
```

<a id="sym-818926"></a>

## STG_TextureHistogram::SetTexture::__anonf8cc51830102

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/STG_TextureHistogram.cpp, строка 41 · function

```
STG_TextureHistogram::SetTexture::__anonf8cc51830102()
```

Лямбда AST · строки 41–50

```
40 Захват лямбды — [this, InTextureGraph, Source]
44 Если (DoesSharedInstanceExist() && !Source.RasterBlob->IsTransient())
46   Вызывает T_TextureHistogram::CreateOnService(InTextureGraph, std::static_pointer_cast<TiledBlob>(Source.RasterBlob), 0)
47   Возвращает Source->GetHistogram()->OnFinalise()
49 Возвращает (AsyncBlobResultPtr)(cti::make_ready_continuable<const Blob*>(nullptr))
```

<a id="sym-818927"></a>

## STG_TextureHistogram::SetTexture::__anonf8cc51830202

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/STG_TextureHistogram.cpp, строка 52 · function

```
STG_TextureHistogram::SetTexture::__anonf8cc51830202()
```

Лямбда AST · строки 52–60

```
51 Захват лямбды — [this, Source]
55 Если (DoesSharedInstanceExist() && !Source.RasterBlob->IsTransient())
57   Объявляет — TiledBlobPtr FinalizedHistogram = std::static_pointer_cast<TiledBlob>(Source.RasterBlob->GetHistogram());
58   Вызывает HistogramBars->Update(FinalizedHistogram)
```

<a id="sym-818928"></a>

## STG_TextureHistogram::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/STG_TextureHistogram.h, строка 16 · function

```
STG_TextureHistogram::SLATE_BEGIN_ARGS(STG_TextureHistogram)
```

AST · строки 16–20

```
16 Инициализирует — : _HistogramColor(TextureHistogramUtils::LinearWhite), _BackgroundColor(FLinearColor(0.08f, 0.08f, 0.08f, 1.f)), _Height(20.0)
20 Пустое тело функции.
```

<a id="sym-818929"></a>

## STG_TextureHistogram::SLATE_ARGUMENT

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/STG_TextureHistogram.h, строка 21 · prototype

```
STG_TextureHistogram::SLATE_ARGUMENT(FLinearColor,HistogramColor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-818930"></a>

## STG_TextureHistogram::SetTexture

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/STG_TextureHistogram.h, строка 29 · prototype

```
void STG_TextureHistogram::SetTexture(FTG_Texture & Source,UTextureGraph * InTextureGraph)
```

[Разбор связанной реализации](symbols-0819.md#sym-818925)

<a id="sym-818931"></a>

## FTG_LevelsSettingsCustomization::Create

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_LevelsSettingsCustomization.h, строка 23 · function

```
TSharedRef<IPropertyTypeCustomization> FTG_LevelsSettingsCustomization::Create()
```

Возвращает результат MakeShareable с аргументами new FTG_LevelsSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает MakeShareable(new FTG_LevelsSettingsCustomization)
```

<a id="sym-818932"></a>

## FTG_LevelsSettingsCustomization::CustomizeHeader

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_LevelsSettingsCustomization.h, строка 28 · function

```
void FTG_LevelsSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 28–31

```
29 Пустое тело функции.
```

<a id="sym-818933"></a>

## FTG_LevelsSettingsCustomization::CustomizeChildren

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_LevelsSettingsCustomization.h, строка 33 · function

```
void FTG_LevelsSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 33–62

```
35 Записывает в LevelsHandle значение PropertyHandle
36 Вызывает check(LevelsHandle.IsValid())
38 Объявляет — TWeakPtr<IPropertyHandle> LevelsHandlePtr = LevelsHandle;
40 Объявляет — void* LevelsValuePtr;
41 Вызывает LevelsHandle->GetValueData(LevelsValuePtr)
42 Объявляет — FTG_LevelsSettings* LevelsValue = static_cast<FTG_LevelsSettings*>(LevelsValuePtr);
44 Объявляет — FTG_OnLevelsSettingsValueChanged OnLevelsChanged = FTG_OnLevelsSettingsValueChanged::CreateRaw(this, &FTG_LevelsSettingsCustomization::OnValueChanged, LevelsHandlePtr);
47 Объявляет — TSharedPtr<STG_LevelsSettings> LevelSettingsWidget;
48 Операция — ChildBuilder.AddCustomRow(LOCTEXT("Levels", "Levels")) .NameContent() [ SNew(STextBlock) .Text(FText::FromName(TEXT("Levels"))) .Font(CustomizationUtils.GetRegularFont()) ] .ValueContent() .MinDesiredWidth(STG_TextureHistogram::PreferredWidth) [ SAssignNew(LevelSettingsWidget, STG_LevelsSettings) .Levels((*LevelsValue)) .OnValueChanged(OnLevelsChanged) ]
```

<a id="sym-818934"></a>

## FTG_LevelsSettingsCustomization::OnValueChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_LevelsSettingsCustomization.h, строка 65 · function

```
void FTG_LevelsSettingsCustomization::OnValueChanged(const FTG_LevelsSettings & NewValue,TWeakPtr<IPropertyHandle> HandleWeakPtr)
```

AST · строки 65–73

```
67 Объявляет — auto HandleSharedPtr = HandleWeakPtr.Pin();
69 Если (HandleSharedPtr.IsValid())
71   Вызывает ensure(HandleSharedPtr->SetValueFromFormattedString(NewValue.ToString()) == FPropertyAccess::Success)
```

<a id="sym-818935"></a>

## FTG_MaterialCustomization::Create

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_MaterialCustomization.h, строка 17 · function

```
TSharedRef<IPropertyTypeCustomization> FTG_MaterialCustomization::Create()
```

Возвращает результат MakeShareable с аргументами new FTG_MaterialCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает MakeShareable(new FTG_MaterialCustomization)
```

<a id="sym-818936"></a>

## FTG_MaterialCustomization::CustomizeHeader

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_MaterialCustomization.h, строка 22 · function

```
void FTG_MaterialCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-818937"></a>

## FTG_MaterialCustomization::CustomizeChildren

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_MaterialCustomization.h, строка 26 · function

```
void FTG_MaterialCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 26–40

```
28 Объявляет — const FName TGType = FName(TEXT("TGType"));
29 Объявляет — const FName CategoryName = PropertyHandle->GetDefaultCategoryName();
30 Объявляет — const FString ParentTGType = PropertyHandle->GetParentHandle()->GetMetaData(TGType);
33 Объявляет — TSharedPtr<IPropertyHandle> DescPropertyHandle = PropertyHandle->GetChildHandle(TEXT("AssetPath"));
34 Объявляет — FString DisplayName = PropertyHandle->GetPropertyDisplayName().ToString();
36 Вызывает ChildBuilder.AddProperty(DescPropertyHandle.ToSharedRef()) .DisplayName(FText::FromString(DisplayName)) .ShouldAutoExpand(true)
```

<a id="sym-818938"></a>

## FTG_MaterialMappingInfoCustomization::Create

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_MaterialMappingInfoCustomization.h, строка 40 · function

```
TSharedRef<IPropertyTypeCustomization> FTG_MaterialMappingInfoCustomization::Create()
```

Возвращает результат MakeShareable с аргументами new FTG_MaterialMappingInfoCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает MakeShareable(new FTG_MaterialMappingInfoCustomization)
```

<a id="sym-818939"></a>

## FTG_MaterialMappingInfoCustomization::GenerateMaterialInputsArray

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_MaterialMappingInfoCustomization.h, строка 45 · function

```
void FTG_MaterialMappingInfoCustomization::GenerateMaterialInputsArray(TArray<TSharedPtr<FString>> & OutComboBoxStrings,TArray<TSharedPtr<SToolTip>> & OutToolTips,TArray<bool> & OutRestrictedItems,bool bAllowClear,FName FilterStructName)
```

AST с фрагментами · строки 45–63

```
47 Вызывает check(MixSettings)
49 Объявляет — UTextureGraphBase* TextureGraph = Cast<UTextureGraphBase>(MixSettings->Mix());
51 Вызывает OutComboBoxStrings.Add(MakeShared<FString>("None"))
52 Если (TextureGraph->Graph())
54   Вызывает TextureGraph->Graph()->ForEachNodes( [&](const UTG_Node* node, uint32 index) { if(UTG_Expression_Output* OutputExpression = Cast<UTG_Expression_Output>(node->GetExpression())) { OutComboBoxStrings.Add(MakeShared<FString>(OutputExpression->GetTitleName().ToString())); } })
```

<a id="sym-818940"></a>

## FTG_MaterialMappingInfoCustomization::GenerateMaterialInputsArray::__anon52878f560102

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_MaterialMappingInfoCustomization.h, строка 56 · function

```
FTG_MaterialMappingInfoCustomization::GenerateMaterialInputsArray::__anon52878f560102(const UTG_Node* node, uint32 index)
```

Лямбда AST · строки 56–61

```
55 Захват лямбды — [&]
57 Если (UTG_Expression_Output* OutputExpression = Cast<UTG_Expression_Output>(node->GetExpression()))
59   Вызывает OutComboBoxStrings.Add(MakeShared<FString>(OutputExpression->GetTitleName().ToString()))
```

<a id="sym-818941"></a>

## FTG_MaterialMappingInfoCustomization::CustomizeHeader

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_MaterialMappingInfoCustomization.h, строка 65 · function

```
void FTG_MaterialMappingInfoCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 65–68

```
66 Пустое тело функции.
```

<a id="sym-818942"></a>

## FTG_MaterialMappingInfoCustomization::OnGetTypeValueString

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_MaterialMappingInfoCustomization.h, строка 70 · function

```
FString FTG_MaterialMappingInfoCustomization::OnGetTypeValueString()
```

AST · строки 70–76

```
72 Объявляет — FString TargetValue;
73 Вызывает TargetPropertyHandle->GetValue(TargetValue)
75 Возвращает TargetValue
```

<a id="sym-818943"></a>

## FTG_MaterialMappingInfoCustomization::OnTargetSelected

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_MaterialMappingInfoCustomization.h, строка 78 · function

```
void FTG_MaterialMappingInfoCustomization::OnTargetSelected(const FString & UpdatedTargetValue)
```

Передаёт управление TargetPropertyHandle->SetValue с аргументами UpdatedTargetValue. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает TargetPropertyHandle->SetValue(UpdatedTargetValue)
```

<a id="sym-818944"></a>

## FTG_MaterialMappingInfoCustomization::CustomizeChildren

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_MaterialMappingInfoCustomization.h, строка 83 · function

```
void FTG_MaterialMappingInfoCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 83–117

```
85 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
87 Записывает в MaterialInputPropertyHandle значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMaterialMappingInfo, MaterialInput))
88 Записывает в TargetPropertyHandle значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMaterialMappingInfo, Target))
90 Объявляет — FName MaterialInputValue;
91 Вызывает MaterialInputPropertyHandle->GetValue(MaterialInputValue)
93 Объявляет — TArray<UObject*> OuterObjects;
94 Вызывает MaterialInputPropertyHandle->GetOuterObjects(OuterObjects)
96 Записывает в MixSettings значение Cast<UMixSettings>(OuterObjects[0])
98 Объявляет — FName FilterStructName;
100 Объявляет — FPropertyComboBoxArgs TypeArgs(TargetPropertyHandle, FOnGetPropertyComboBoxStrings::CreateSP(this,&FTG_MaterialMappingInfoCustomization::GenerateMaterialInputsArray, true, FilterStructName), FOnGetPropertyComboBoxValue::CreateSP(this, &FTG_MaterialMappingInfoCustomization::OnGetTypeValueString), FOnPropertyComboBoxValueSelected::CreateSP(this, &FTG_MaterialMappingInfoCustomization::OnTargetSelected));
105 Операция — ChildBuilder.AddCustomRow(LOCTEXT("MaterialInput", "Material Input")) .NameContent() [ SNew(STextBlock) .Text(FText::FromName(MaterialInputValue)) .Font(CustomizationUtils.GetRegularFont()) ] .ValueContent() .MaxDesiredWidth(0.0f) [ PropertyCustomizationHelpers::MakePropertyComboBox(TypeArgs) ]
```

<a id="sym-818945"></a>

## FTG_OutputSettingsCustomization::Create

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_OutputSettingsCustomization.h, строка 41 · function

```
TSharedRef<IPropertyTypeCustomization> FTG_OutputSettingsCustomization::Create()
```

Возвращает результат MakeShareable с аргументами new FTG_OutputSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает MakeShareable(new FTG_OutputSettingsCustomization)
```

<a id="sym-818946"></a>

## FTG_OutputSettingsCustomization::CustomizeHeader

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_OutputSettingsCustomization.h, строка 46 · function

```
void FTG_OutputSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 46–77

```
48 Объявляет — FName OutputNameValue = "OutputSettings";
50 Объявляет — TArray<UObject*> OuterObjects;
51 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
53 Вызывает check(OuterObjects[0])
55 Объявляет — auto Expression = Cast<UTG_Expression_OutputSettings>(OuterObjects[0]);
57 Если (Expression)
59   Объявляет — auto Node = Cast<UTG_Node>(Expression->GetOuter());
61   Объявляет — auto Pin = Node->GetPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_OutputSettings, Settings));
63   Записывает в OutputNameValue значение Pin->GetAliasName()
66 Операция — HeaderRow.WholeRowContent() [ SNew(SBox) .VAlign(VAlign_Center) [ //Show the Target Name and is not editable SNew(STextBlock) .Text(FText::FromName(OutputNameValue)) .Font(CustomizationUtils.GetRegularFont()) ] ]
```

<a id="sym-818947"></a>

## FTG_OutputSettingsCustomization::CustomizeChildren

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_OutputSettingsCustomization.h, строка 79 · function

```
void FTG_OutputSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 79–176

```
81 Записывает в PathPropertyHandle значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTG_OutputSettings, FolderPath))
82 Объявляет — auto OutputNamePropertyHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTG_OutputSettings, OutputName));
83 Объявляет — auto BaseNamePropertyHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTG_OutputSettings, BaseName));
85 Объявляет — FString PathValue;
86 Вызывает PathPropertyHandle->GetValue(PathValue)
88 Записывает в PathValue значение "Enter Path"
90 Объявляет — FMargin Margin = FMargin(2, 2);
91 Объявляет — FMargin VMargin = FMargin(0, 2);
94 Объявляет — FMargin SeparatorMargin = FMargin(-12,2,-2,2);
96 Объявляет — TArray<UObject*> OuterObjects;
97 Вызывает OutputNamePropertyHandle->GetOuterObjects(OuterObjects)
99 Вызывает check(OuterObjects[0])
101 Объявляет — auto Expression = Cast<UTG_Expression>(OuterObjects[0]);
103 Если (Expression)
105   Объявляет — auto Node = Cast<UTG_Node>(Expression->GetOuter());
107   Объявляет — auto Pin = Node->GetOutputPinAt(0);
109   Объявляет — auto TextureGraph = Cast<UTextureGraph>(Node->GetGraph()->GetOuter());
110   Объявляет — auto AssetPath = TextureGraph->GetPathName();
111   Записывает в DefaultPath значение FPaths::GetPath(AssetPath)
131 Объявляет — auto& row = ChildBuilder.AddCustomRow(LOCTEXT("Output Settings", "Export Path")) .NameContent() [ PathPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .FillWidth(1) [ PathPropertyHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &FTG_OutputSettingsCustomization::OnBrowseClick) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("Browsepath_ToolTip", "Select the path for the output")) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Icons.BrowseContent")) ] ] ];
167 Вызывает row.ShouldAutoExpand(true)
169 Вызывает ChildBuilder.AddProperty(BaseNamePropertyHandle.ToSharedRef())
171 Объявляет — IDetailGroup& CollapsibleGroup = ChildBuilder.AddGroup("Advanced", FText::FromString("Advanced"));
173 Вызывает CollapsibleGroup.AddPropertyRow(PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTG_OutputSettings, Width)).ToSharedRef())
174 Вызывает CollapsibleGroup.AddPropertyRow(PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTG_OutputSettings, Height)).ToSharedRef())
175 Вызывает CollapsibleGroup.AddPropertyRow(PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTG_OutputSettings, TextureFormat)).ToSharedRef())
```

<a id="sym-818948"></a>

## FTG_OutputSettingsCustomization::OnBrowseClick

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_OutputSettingsCustomization.h, строка 178 · function

```
FReply FTG_OutputSettingsCustomization::OnBrowseClick()
```

AST · строки 178–184

```
180 Объявляет — FString PackagePath;
181 Вызывает BrowseFolderPath(DefaultPath, "/Output", PackagePath)
182 Вызывает PathPropertyHandle->SetValue(PackagePath)
183 Возвращает FReply::Handled()
```

<a id="sym-818949"></a>

## FTG_OutputSettingsCustomization::BrowseFolderPath

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_OutputSettingsCustomization.h, строка 186 · function

```
void FTG_OutputSettingsCustomization::BrowseFolderPath(const FString & DefaultFolder,const FString & NewFolderName,FString & OutPackagePath)
```

AST · строки 186–207

```
188 Объявляет — FString TextureAssetName;
189 Объявляет — FString PackagePathSuggestion = DefaultFolder.IsEmpty() ? GetCurrentFolderInContentBrowser() + NewFolderName : DefaultFolder + NewFolderName;
190 Объявляет — FString Name;
191 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
192 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(PackagePathSuggestion, TEXT(""), PackagePathSuggestion, Name)
194 Объявляет — TSharedPtr<SDlgPickAssetPath> PickAssetPathWidget = SNew(SDlgPickAssetPath) .Title(LOCTEXT("Output Path Selection", "Choose Output Path")) .DefaultAssetPath(FText::FromString(PackagePathSuggestion));
199 Если (PickAssetPathWidget->ShowModal() == EAppReturnType::Ok)
202   Записывает в OutPackagePath значение PickAssetPathWidget->GetFullAssetPath().ToString()
203   Записывает в TextureAssetName значение FPackageName::GetLongPackageAssetName(OutPackagePath)
205   Записывает в OutPackagePath значение OutPackagePath.LeftChop(TextureAssetName.Len() + 1)
```

<a id="sym-818950"></a>

## FTG_OutputSettingsCustomization::GetCurrentFolderInContentBrowser

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_OutputSettingsCustomization.h, строка 209 · function

```
FString FTG_OutputSettingsCustomization::GetCurrentFolderInContentBrowser()
```

AST · строки 209–214

```
211 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
212 Объявляет — const FContentBrowserItemPath CurrentPath = ContentBrowser.GetCurrentPath();
213 Возвращает CurrentPath.HasInternalPath() ? CurrentPath.GetInternalPathString() : FString()
```

<a id="sym-818951"></a>

## FTG_OutputExpressionInfoCustomization::Create

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_OutputSettingsCustomization.h, строка 221 · function

```
TSharedRef<IPropertyTypeCustomization> FTG_OutputExpressionInfoCustomization::Create()
```

Возвращает результат MakeShareable с аргументами new FTG_OutputExpressionInfoCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает MakeShareable(new FTG_OutputExpressionInfoCustomization)
```

<a id="sym-818952"></a>

## FTG_OutputExpressionInfoCustomization::CustomizeHeader

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_OutputSettingsCustomization.h, строка 226 · function

```
void FTG_OutputExpressionInfoCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

Передаёт управление HeaderRow.Visibility с аргументами EVisibility::Collapsed. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает HeaderRow.Visibility(EVisibility::Collapsed)
```

<a id="sym-818953"></a>

## FTG_OutputExpressionInfoCustomization::CustomizeChildren

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_OutputSettingsCustomization.h, строка 231 · function

```
void FTG_OutputExpressionInfoCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 231–272

```
233 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
234 Объявляет — TArray<void*> RawData;
235 Вызывает PropertyHandle->AccessRawData(RawData)
237 Объявляет — FOutputExpressionInfo* OutputExpressionInfo = reinterpret_cast<FOutputExpressionInfo*>(RawData[0]);
238 Объявляет — TArray<UObject*> ExternalObjects;
240 Вызывает PropertyHandle->GetOuterObjects(ExternalObjects)
241 Объявляет — UObject* OutermostObject = ExternalObjects[0]->GetOutermostObject();
242 Объявляет — UTextureGraphBase* TextureGraph = CastChecked<UTextureGraphBase>(OutermostObject);
244 Объявляет — FTG_Id OutputNodeId = OutputExpressionInfo->OutputNodeID;
246 Объявляет — UTG_Expression_Output* OutputExpression = Cast<UTG_Expression_Output>(TextureGraph->Graph()->GetNode(OutputNodeId)->GetExpression());
248 Вызывает ExternalObjects.Empty()
249 Вызывает ExternalObjects.Add(OutputExpression)
251 Объявляет — TObjectPtr<UTG_Pin> TGPin = OutputExpression->GetParentNode()->GetPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_Output, OutputSettings));
252 Объявляет — FProperty* Property = TGPin->GetExpressionProperty();
253 Объявляет — bool bCanEditChange = OutputExpression->CanEditChange(Property);
254 Объявляет — FName NAME_EditCondition(TEXT("EditCondition"));
255 Вызывает Property->SetMetaData(NAME_EditCondition, bCanEditChange ? TEXT("true") : TEXT("false"))
258 Объявляет — IDetailPropertyRow* Row = ChildBuilder.AddExternalObjectProperty(ExternalObjects, GET_MEMBER_NAME_CHECKED(UTG_Expression_Output, OutputSettings), FAddPropertyParams().HideRootObjectNode(true).CreateCategoryNodes(false));
259 Вызывает Row->DisplayName(FText::FromName(OutputExpression->GetTitleName()))
262 Объявляет — TAttribute<bool> OutputSettingsEditCondition = TAttribute<bool>::Create( [this, OutputExpression]() { return OutputExpression->GetShouldExport(); });
268 Вызывает Row->EditCondition(OutputSettingsEditCondition, FOnBooleanValueChanged::CreateLambda([this, OutputExpression](bool NewValue) { OutputExpression->SetShouldExport(NewValue); }))
```

<a id="sym-818954"></a>

## FTG_OutputExpressionInfoCustomization::CustomizeChildren::__anon1988ff110102

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_OutputSettingsCustomization.h, строка 264 · function

```
FTG_OutputExpressionInfoCustomization::CustomizeChildren::__anon1988ff110102()
```

Лямбда AST · строки 264–266

```
263 Захват лямбды — [this, OutputExpression]
265 Возвращает OutputExpression->GetShouldExport()
```

<a id="sym-818955"></a>

## FTG_OutputExpressionInfoCustomization::CustomizeChildren::__anon1988ff110202

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_OutputSettingsCustomization.h, строка 269 · function

```
FTG_OutputExpressionInfoCustomization::CustomizeChildren::__anon1988ff110202(bool NewValue)
```

Лямбда AST · строки 269–271

```
268 Захват лямбды — [this, OutputExpression]
270 Вызывает OutputExpression->SetShouldExport(NewValue)
```

<a id="sym-818956"></a>

## FTG_ParameterInfoCustomization::Create

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_ParameterCustomization.h, строка 29 · function

```
TSharedRef<IPropertyTypeCustomization> FTG_ParameterInfoCustomization::Create()
```

Возвращает результат MakeShareable с аргументами new FTG_ParameterInfoCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает MakeShareable(new FTG_ParameterInfoCustomization)
```

<a id="sym-818957"></a>

## FTG_ParameterInfoCustomization::CustomizeHeader

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_ParameterCustomization.h, строка 34 · function

```
void FTG_ParameterInfoCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 34–37

```
35 Пустое тело функции.
```

<a id="sym-818958"></a>

## FTG_ParameterInfoCustomization::CustomizeChildren

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_ParameterCustomization.h, строка 39 · function

```
void FTG_ParameterInfoCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 39–95

```
41 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
43 Объявляет — TArray<void*> RawData;
44 Вызывает PropertyHandle->AccessRawData(RawData)
46 Объявляет — FTG_ParameterInfo* ParameterInfoPtr = reinterpret_cast<FTG_ParameterInfo*>(RawData[0]);
48 Объявляет — TArray<UObject*> OuterObjects;
50 Если (ParameterInfoPtr != nullptr)
52   Объявляет — FTG_Id id = ParameterInfoPtr->Id;
53   Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
55   Объявляет — UTG_Parameters* paramsOuter = Cast<UTG_Parameters>(OuterObjects[0]);
57   Объявляет — UTG_Pin* PinPtr = paramsOuter->TextureGraph->GetPin(id);
58   Если (PinPtr != nullptr)
60     Если (PinPtr->IsInput())
62       Объявляет — auto ExpressionPtr = PinPtr->GetNodePtr()->GetExpression();
64       Объявляет — TArray<UObject*> ExternalObjects;
65       Вызывает ExternalObjects.Add(ExpressionPtr)
67       Объявляет — FName PinName = PinPtr->GetArgumentName();
72       Объявляет — UTG_Expression_Texture* TextureExpression = Cast<UTG_Expression_Texture>(ExpressionPtr);
73       Если (TextureExpression)
75         Если (PinName == GET_MEMBER_NAME_CHECKED(UTG_Expression_Texture, Source))
78           Завершает вызов без значения
80         Иначе
80           Если (PinName == GET_MEMBER_NAME_CHECKED(UTG_Expression_Texture, Texture))
83             Записывает в PinName значение GET_MEMBER_NAME_CHECKED(UTG_Expression_Texture, Source)
87       Объявляет — IDetailPropertyRow* ParameterDetailsPropertyRow = ChildBuilder.AddExternalObjectProperty(ExternalObjects, PinName, FAddPropertyParams().HideRootObjectNode(true));
88       Если (ParameterDetailsPropertyRow)
90         Вызывает ParameterDetailsPropertyRow->DisplayName(FText::FromName(ParameterInfoPtr->Name))
```

<a id="sym-818959"></a>

## FTG_ScalarTypeIdentifier::IsPropertyTypeCustomized

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_ScalarCustomization.h, строка 21 · function

```
bool FTG_ScalarTypeIdentifier::IsPropertyTypeCustomized(const IPropertyHandle & PropertyHandle) const
```

Возвращает результат PropertyHandle.HasMetaData с аргументами TG_MetadataSpecifiers::MD_ScalarEditor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает PropertyHandle.HasMetaData(TG_MetadataSpecifiers::MD_ScalarEditor)
```

<a id="sym-818960"></a>

## FTG_ScalarCustomization::Create

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_ScalarCustomization.h, строка 36 · function

```
TSharedRef<IPropertyTypeCustomization> FTG_ScalarCustomization::Create()
```

Возвращает результат MakeShareable с аргументами new FTG_ScalarCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает MakeShareable(new FTG_ScalarCustomization)
```

<a id="sym-818961"></a>

## FTG_ScalarCustomization::CustomizeHeader

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_ScalarCustomization.h, строка 41 · function

```
void FTG_ScalarCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 41–91

```
43 Записывает в ScalarHandle значение PropertyHandle
46 Объявляет — float MinAllowedValue = 0.0f;
47 Объявляет — float MinUIValue = 0.0f;
48 Объявляет — float MaxAllowedValue = 1.0f;
49 Объявляет — float MaxUIValue = 1.0f;
50 Объявляет — FText DisplayName;
51 Если (ScalarHandle.IsValid())
53   Если (ScalarHandle->HasMetaData(TEXT("ClampMin")))
55     Записывает в MinAllowedValue значение ScalarHandle->GetFloatMetaData(TEXT("ClampMin"))
57   Если (ScalarHandle->HasMetaData(TEXT("UIMin")))
59     Записывает в MinUIValue значение ScalarHandle->GetFloatMetaData(TEXT("UIMin"))
61   Если (ScalarHandle->HasMetaData(TEXT("ClampMax")))
63     Записывает в MaxAllowedValue значение ScalarHandle->GetFloatMetaData(TEXT("ClampMax"))
65   Если (ScalarHandle->HasMetaData(TEXT("UIMax")))
67     Записывает в MaxUIValue значение ScalarHandle->GetFloatMetaData(TEXT("UIMax"))
69   Записывает в DisplayName значение ScalarHandle->GetPropertyDisplayName()
73 Операция — HeaderRow .NameContent() [ SNew(STextBlock) .Text(DisplayName) .Font(CustomizationUtils.GetRegularFont()) ] .ValueContent() .MinDesiredWidth(STG_TextureHistogram::PreferredWidth) [ SNew(SSlider) .Value(this, &FTG_ScalarCustomization::OnGetValue) .MinValue(MinAllowedValue) .MaxValue(MaxAllowedValue) .OnValueChanged(this, &FTG_ScalarCustomization::OnValueChanged) .OnMouseCaptureBegin(this, &FTG_ScalarCustomization::OnBeginSliderMovement) .OnMouseCaptureEnd(this, &FTG_ScalarCustomization::OnEndSliderMovement) ]
```

<a id="sym-818962"></a>

## FTG_ScalarCustomization::OnGetValue

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_ScalarCustomization.h, строка 93 · function

```
float FTG_ScalarCustomization::OnGetValue() const
```

AST · строки 93–104

```
95 Объявляет — float NumericVal = 0;
96 Если (ScalarHandle.IsValid())
98   Если (ScalarHandle->GetValue(NumericVal) != FPropertyAccess::Fail)
100     Возвращает NumericVal
103 Возвращает NumericVal
```

<a id="sym-818963"></a>

## FTG_ScalarCustomization::OnValueChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_ScalarCustomization.h, строка 106 · function

```
void FTG_ScalarCustomization::OnValueChanged(float NewValue)
```

AST · строки 106–127

```
108 Если (bIsUsingSlider)
110   Если (ScalarHandle.IsValid())
112     Объявляет — float OrgValue(0);
113     Если (ScalarHandle->GetValue(OrgValue) != FPropertyAccess::Fail)
116       Если (OrgValue == NewValue)
118         Завершает вызов без значения
123     Объявляет — EPropertyValueSetFlags::Type Flags = (EPropertyValueSetFlags::InteractiveChange | EPropertyValueSetFlags::NotTransactable);
124     Вызывает ScalarHandle->SetValue(NewValue, Flags)
```

<a id="sym-818964"></a>

## FTG_ScalarCustomization::OnBeginSliderMovement

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_ScalarCustomization.h, строка 129 · function

```
void FTG_ScalarCustomization::OnBeginSliderMovement()
```

AST · строки 129–136

```
131 Записывает в bIsUsingSlider значение true
132 Если (ScalarHandle.IsValid())
134   Вызывает GEditor->BeginTransaction(NSLOCTEXT("GraphEditor", "ChangeNumberPinValueSlider", "Change Number Pin Value slider"))
```

<a id="sym-818965"></a>

## FTG_ScalarCustomization::OnEndSliderMovement

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_ScalarCustomization.h, строка 138 · function

```
void FTG_ScalarCustomization::OnEndSliderMovement()
```

AST · строки 138–149

```
140 Записывает в bIsUsingSlider значение false
143 Объявляет — float OrgValue(0);
144 Если (ScalarHandle->GetValue(OrgValue) != FPropertyAccess::Fail)
146   Вызывает ScalarHandle->SetValue(OrgValue)
148 Вызывает GEditor->EndTransaction()
```

<a id="sym-818966"></a>

## FTG_ScalarCustomization::CustomizeChildren

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_ScalarCustomization.h, строка 152 · function

```
void FTG_ScalarCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 152–154

```
153 Пустое тело функции.
```

<a id="sym-818967"></a>

## FTG_TextureCustomization::Create

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_TextureCustomization.h, строка 20 · function

```
TSharedRef<IPropertyTypeCustomization> FTG_TextureCustomization::Create()
```

Возвращает результат MakeShareable с аргументами new FTG_TextureCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает MakeShareable(new FTG_TextureCustomization)
```

<a id="sym-818968"></a>

## FTG_TextureCustomization::CustomizeHeader

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_TextureCustomization.h, строка 25 · function

```
void FTG_TextureCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 25–71

```
27 Ветка препроцессора — #if 0
28   Объявляет — const FName TGType = FName(TEXT("TGType"));
29   Объявляет — const FName CategoryName = PropertyHandle->GetDefaultCategoryName();
30   Объявляет — const FString ParentTGType = PropertyHandle->GetParentHandle()->GetMetaData(TGType);
32   Объявляет — const bool bShouldShowHistogram = PropertyHandle->HasMetaData(TG_MetadataSpecifiers::MD_HistogramLuminance);
34   Если (ParentTGType == TEXT("TG_Output") || bShouldShowHistogram)
36     Операция — HeaderRow.NameContent() [ PropertyHandle->CreatePropertyNameWidget() ]
42   Если (bShouldShowHistogram)
44     Объявляет — TSharedPtr<STG_TextureHistogram> TextureHistogram;
45     Операция — HeaderRow.ValueContent() .MinDesiredWidth(STG_TextureHistogram::PreferredWidth) [ SAssignNew(TextureHistogram, STG_TextureHistogram) ]
52     Объявляет — TArray<void*> RawData;
53     Вызывает PropertyHandle->AccessRawData(RawData)
54     Объявляет — FTG_Texture* TexturePtr = reinterpret_cast<FTG_Texture*>(RawData[0]);
56     Объявляет — TArray<UObject*> OuterObjects;
57     Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
59     Объявляет — UTG_Expression* InExpressionPtr = nullptr;
60     Если (!OuterObjects.IsEmpty())
62       Записывает в InExpressionPtr значение Cast<UTG_Expression>(OuterObjects[0])
64     Если (InExpressionPtr)
66       Объявляет — UTextureGraph* TextureGraph = Cast<UTextureGraph>(Cast<UTG_Node>(InExpressionPtr->GetOuter())->GetGraph()->GetOuter());
67       Вызывает TextureHistogram->SetTexture(*TexturePtr, TextureGraph)
```

<a id="sym-818969"></a>

## FTG_TextureCustomization::CustomizeChildren

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_TextureCustomization.h, строка 73 · function

```
void FTG_TextureCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 73–89

```
75 Ветка препроцессора — #if 0
76   Объявляет — const FString TGType = PropertyHandle->GetMetaData(FName(TEXT("TGType")));
77   Если (TGType == TEXT("TG_Output"))
80     Объявляет — TSharedPtr<IPropertyHandle> DescPropertyHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTG_Texture, Descriptor));
81     Объявляет — FString DisplayName = PropertyHandle->GetPropertyDisplayName().ToString() + TEXT(" Settings");
83     Вызывает ChildBuilder.AddProperty(DescPropertyHandle.ToSharedRef()) .DisplayName(FText::FromString(DisplayName)) .ShouldAutoExpand(true)
```

<a id="sym-818970"></a>

## FTG_VariantCustomization::Create

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_VariantCustomization.h, строка 19 · function

```
TSharedRef<IPropertyTypeCustomization> FTG_VariantCustomization::Create()
```

Возвращает результат MakeShareable с аргументами new FTG_VariantCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает MakeShareable(new FTG_VariantCustomization)
```

<a id="sym-818971"></a>

## FTG_VariantCustomization::CustomizeHeader

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_VariantCustomization.h, строка 24 · function

```
void FTG_VariantCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-818972"></a>

## FTG_VariantCustomization::CustomizeChildren

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_VariantCustomization.h, строка 28 · function

```
void FTG_VariantCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 28–96

```
30 Объявляет — const FString TGType = PropertyHandle->GetMetaData(FName(TEXT("TGType")));
31 Если (TGType == TEXT("TG_Output"))
34   Объявляет — TArray<UObject*> OuterObjects;
35   Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
36   Вызывает check(OuterObjects[0])
37   Объявляет — UTG_Expression* ParentExpression = Cast<UTG_Expression>(OuterObjects[0]);
38   Объявляет — TArray<void*> VariantPtrs;
39   Вызывает PropertyHandle->AccessRawData(VariantPtrs)
40   Если (VariantPtrs.Num() == 0)
42     Завершает вызов без значения
44   Объявляет — FTG_Variant* VariantPtr = reinterpret_cast<FTG_Variant*>(VariantPtrs[0]);
46   Если (VariantPtr->IsTexture())
48     Объявляет — TSharedRef<FStructOnScope> StructData = MakeShareable(new FStructOnScope(FTG_TextureDescriptor::StaticStruct(), (uint8*)&VariantPtr->GetTexture().Descriptor));
49     Объявляет — IDetailPropertyRow* DetailPropertyRow = ChildBuilder.AddExternalStructureProperty(StructData, NAME_None, FAddPropertyParams().CreateCategoryNodes(false).HideRootObjectNode(true));
50     Вызывает DetailPropertyRow->ShouldAutoExpand(true)
52     Если (TSharedPtr<IPropertyHandle> Handle = DetailPropertyRow->GetPropertyHandle(); Handle.IsValid())
54       Объявляет — FString DisplayName = PropertyHandle->GetPropertyDisplayName().ToString() + TEXT(" Settings");
55       Вызывает DetailPropertyRow->DisplayName(FText::FromString(DisplayName))
58       Объявляет — TSharedPtr<IPropertyUtilities> PropertyUtilities;
59       Записывает в PropertyUtilities значение CustomizationUtils.GetPropertyUtilities()
61       Объявляет — TDelegate<void(const FPropertyChangedEvent&)> OnPropertyChangeWithData = TDelegate<void(const FPropertyChangedEvent&)>::CreateLambda([=, this](const FPropertyChangedEvent& InEvent) { if (PropertyUtilities.IsValid()) { void* StructData = nullptr; const FPropertyAccess::Result Result = Handle->GetValueData(StructData); if (Result == FPropertyAccess::Success) { check(StructData); FTG_TextureDescriptor* Descriptor = static_cast<FTG_TextureDescriptor*>(StructData); VariantPtr->EditTexture().Descriptor = *Descriptor; FPropertyChangedEvent ChangeEvent(InEvent); ChangeEvent.MemberProperty = PropertyHandle->GetProperty(); ParentExpression->NotifyExpressionChanged(ChangeEvent); PropertyUtilities->RequestRefresh(); } } });
81       Объявляет — FSimpleDelegate OnPropertyValuePreChange = FSimpleDelegate::CreateLambda([=, this]() { ParentExpression->Modify(); });
87       Вызывает Handle->SetOnPropertyValuePreChange(OnPropertyValuePreChange)
88       Вызывает Handle->SetOnPropertyValueChangedWithData(OnPropertyChangeWithData)
91       Вызывает Handle->SetOnChildPropertyValuePreChange(OnPropertyValuePreChange)
92       Вызывает Handle->SetOnChildPropertyValueChangedWithData(OnPropertyChangeWithData)
```

<a id="sym-818973"></a>

## FTG_VariantCustomization::CustomizeChildren::__anon435725840102

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_VariantCustomization.h, строка 62 · function

```
FTG_VariantCustomization::CustomizeChildren::__anon435725840102(const FPropertyChangedEvent& InEvent)
```

Лямбда AST · строки 62–79

```
61 Захват лямбды — [=, this]
63 Если (PropertyUtilities.IsValid())
65   Объявляет — void* StructData = nullptr;
66   Объявляет — const FPropertyAccess::Result Result = Handle->GetValueData(StructData);
67   Если (Result == FPropertyAccess::Success)
69     Вызывает check(StructData)
70     Объявляет — FTG_TextureDescriptor* Descriptor = static_cast<FTG_TextureDescriptor*>(StructData);
72     Записывает в VariantPtr->EditTexture().Descriptor значение *Descriptor
73     Объявляет — FPropertyChangedEvent ChangeEvent(InEvent);
74     Записывает в ChangeEvent.MemberProperty значение PropertyHandle->GetProperty()
75     Вызывает ParentExpression->NotifyExpressionChanged(ChangeEvent)
76     Вызывает PropertyUtilities->RequestRefresh()
```

<a id="sym-818974"></a>

## FTG_VariantCustomization::CustomizeChildren::__anon435725840202

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_VariantCustomization.h, строка 82 · function

```
FTG_VariantCustomization::CustomizeChildren::__anon435725840202()
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — [=, this]
83 Вызывает ParentExpression->Modify()
```

<a id="sym-818975"></a>

## FTG_ViewportSettingsCustomization::Create

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_ViewportSettingsCustomization.h, строка 29 · function

```
TSharedRef<IPropertyTypeCustomization> FTG_ViewportSettingsCustomization::Create()
```

Возвращает результат MakeShareable с аргументами new FTG_ViewportSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает MakeShareable(new FTG_ViewportSettingsCustomization)
```

<a id="sym-818976"></a>

## FTG_ViewportSettingsCustomization::CustomizeHeader

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_ViewportSettingsCustomization.h, строка 34 · function

```
void FTG_ViewportSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 34–38

```
36 Записывает в MaterialPropertyHandle значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FViewportSettings, Material))
37 Записывает в MaterialMappingInfosPropertyHandle значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FViewportSettings, MaterialMappingInfos))
```

<a id="sym-818977"></a>

## FTG_ViewportSettingsCustomization::CustomizeChildren

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_ViewportSettingsCustomization.h, строка 40 · function

```
void FTG_ViewportSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 40–65

```
42 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
43 Объявляет — const TSharedPtr<IPropertyUtilities> PropertyUtils = CustomizationUtils.GetPropertyUtilities();
44 Если (PropertyHandle->IsValidHandle())
46   Вызывает ChildBuilder.AddProperty(MaterialPropertyHandle.ToSharedRef())
47   Вызывает MaterialPropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([=, this]() { // refresh details PropertyUtils->ForceRefresh(); }))
53   Объявляет — uint32 NumChildren;
54   Вызывает MaterialMappingInfosPropertyHandle->GetNumChildren(NumChildren)
56   Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
58     Объявляет — TSharedRef<IPropertyHandle> ChildHandle = MaterialMappingInfosPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
59     Если (ChildHandle->IsValidHandle())
61       Вызывает ChildBuilder.AddProperty(ChildHandle)
```

<a id="sym-818978"></a>

## FTG_ViewportSettingsCustomization::CustomizeChildren::__anonabd639a00102

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Customizations/TG_ViewportSettingsCustomization.h, строка 48 · function

```
FTG_ViewportSettingsCustomization::CustomizeChildren::__anonabd639a00102()
```

Лямбда AST · строки 48–51

```
47 Захват лямбды — [=, this]
50 Вызывает PropertyUtils->ForceRefresh()
```

<a id="sym-818979"></a>

## STG_EditorGraphNode::~STG_EditorGraphNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 41 · function

```
STG_EditorGraphNode::~STG_EditorGraphNode()
```

AST · строки 41–55

```
43 Если (TGEditorGraphNode)
45   Вызывает TGEditorGraphNode->OnNodeReconstructDelegate.Remove(OnNodeChangedHandle)
46   Вызывает TGEditorGraphNode->OnNodePostEvaluateDelegate.Remove(OnPostEvaluateHandle)
47   Вызывает TGEditorGraphNode->OnPinSelectionChangeDelegate.Remove(OnPinSelectionChangedHandle)
50 Объявляет — const ThumbnailsServicePtr SvcThumbnail = TextureGraphEngine::GetScheduler()->GetThumbnailsService().lock();
51 Если (SvcThumbnail)
53   Вызывает SvcThumbnail->OnUpdateThumbnailDelegate.Remove(OnUpdateThumbHandle)
```

<a id="sym-818980"></a>

## STG_EditorGraphNode::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 57 · function

```
void STG_EditorGraphNode::Construct(const FArguments & InArgs,UTG_EdGraphNode * InNode)
```

AST · строки 57–81

```
59 Записывает в GraphNode значение InNode
60 Записывает в TGEditorGraphNode значение InNode
62 Если (TGEditorGraphNode)
64   Записывает в OnNodeChangedHandle значение TGEditorGraphNode->OnNodeReconstructDelegate.AddRaw(this, &STG_EditorGraphNode::OnNodeReconstruct)
65   Записывает в OnPostEvaluateHandle значение TGEditorGraphNode->OnNodePostEvaluateDelegate.AddRaw(this, &STG_EditorGraphNode::OnNodePostEvaluate)
66   Записывает в OnPinSelectionChangedHandle значение TGEditorGraphNode->OnPinSelectionChangeDelegate.AddRaw(this, &STG_EditorGraphNode::OnPinSelectionChanged)
68 Объявляет — const ThumbnailsServicePtr SvcThumbnail = TextureGraphEngine::GetScheduler()->GetThumbnailsService().lock();
69 Если (SvcThumbnail)
72   Записывает в OnUpdateThumbHandle значение SvcThumbnail->OnUpdateThumbnailDelegate.AddRaw(this, &STG_EditorGraphNode::OnUpdateThumbnail)
74 Записывает в BodyBrush значение *GetNodeBodyBrush()
75 Записывает в BodyBrush.OutlineSettings.Color значение UTG_EdGraphSchema::NodeBodyColorOutline
77 Записывает в HeaderBrush значение *FTG_Style::Get().GetBrush("TG.Graph.Node.Header")
78 Записывает в HeaderBrush.OutlineSettings.Color значение GetNodeTitleColor().GetSpecifiedColor() * UTG_EdGraphSchema::NodeOutlineColorMultiplier
80 Вызывает UpdateGraphNode()
```

<a id="sym-818981"></a>

## STG_EditorGraphNode::UpdateGraphNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 84 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void STG_EditorGraphNode::UpdateGraphNode()
```

AST · строки 84–332

```
86 Объявляет — const FMargin TitleRightWidgetPadding = FMargin(5, 0, 0, 0);
87 Объявляет — const FMargin TitleOuterMargin = FMargin(4);
89 Вызывает InputPins.Empty()
90 Вызывает OutputPins.Empty()
93 Вызывает RightNodeBox.Reset()
94 Вызывает LeftNodeBox.Reset()
95 Вызывает ParametersBox.Reset()
96 Вызывает LowDetailParametersBox.Reset()
97 Вызывает NodeSettingsBox.Reset()
98 Вызывает NotConnectableParametersBox.Reset()
99 Вызывает NotConnectableInputPinBox.Reset()
112 Объявляет — TSharedPtr<SVerticalBox> MainVerticalBox;
113 Вызывает SetupErrorReporting()
115 Объявляет — TSharedPtr<SNodeTitle> NodeTitle = SNew(SNodeTitle, GraphNode);
118 Записывает в IconColor значение FLinearColor::White
119 Объявляет — const FSlateBrush* IconBrush = nullptr;
120 Если (GraphNode != NULL && GraphNode->ShowPaletteIconOnNode())
122   Записывает в IconBrush значение GraphNode->GetIconAndTint(IconColor).GetOptionalIcon()
125 Записывает в TitleBorderMargin значение FMargin(6)
127 Объявляет — TSharedRef<SOverlay> DefaultTitleAreaWidget = SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SBorder) .BorderImage(&HeaderBrush)//FAppStyle::GetBrush("Graph.Node.ColorSpill") .BorderBackgroundColor(this, &STG_EditorGraphNode::GetNodeTitleColor) .Padding(TitleBorderMargin) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(TitleBorderMargin) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Top) .AutoWidth() [ SNew(SImage) .Image(IconBrush) .ColorAndOpacity(this, &STG_EditorGraphNode::GetNodeTitleIconColor) ] + SHorizontalBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Top) .AutoHeight() [ CreateTitleWidget(NodeTitle) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) [ NodeTitle.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() [ CreateTitleDetailsWidget() ] ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(TitleRightWidgetPadding) .AutoWidth() [ CreateTitleRightWidget() ] ] ];
186 Вызывает SetDefaultTitleAreaWidget(DefaultTitleAreaWidget)
188 Объявляет — TSharedRef<SWidget> TitleAreaWidget = SNew(SLevelOfDetailBranchNode) .UseLowDetailSlot(this, &STG_EditorGraphNode::UseLowDetailNodeTitles) .LowDetail() [ SNew(SBorder) .BorderImage(&HeaderBrush) .Padding(FMargin(75.0f, 22.0f)) // Saving enough space for a 'typical' title so the transition isn't quite so abrupt .BorderBackgroundColor(this, &STG_EditorGraphNode::GetNodeTitleColor) ] .HighDetail() [ DefaultTitleAreaWidget ];
204 Если (!SWidget::GetToolTip().IsValid())
206   Объявляет — TSharedRef<SToolTip> DefaultToolTip = IDocumentation::Get()->CreateToolTip(TAttribute< FText >(this, &SGraphNode::GetNodeTooltip), NULL, GraphNode->GetDocumentationLink(), GraphNode->GetDocumentationExcerptName());
207   Вызывает SetToolTip(DefaultToolTip)
211 Объявляет — FGraphNodeMetaData TagMeta(TEXT("Graphnode"));
212 Вызывает PopulateMetaTag(&TagMeta)
214 Объявляет — TSharedPtr<SVerticalBox> InnerVerticalBox;
216 Записывает в InnerVerticalBox значение SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(TitleOuterMargin) [ TitleAreaWidget ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ CreateNodeContentArea() ]
234 Объявляет — FMargin InnerVerticalBoxMargin = Settings->GetNonPinNodeBodyPadding();
237 Объявляет — int BorderThickness = GetContentAreaBorderThickness();
238 Обновляет InnerVerticalBoxMargin.Left операцией += с BorderThickness
239 Обновляет InnerVerticalBoxMargin.Right операцией += с BorderThickness
241 Объявляет — TSharedPtr<SWidget> EnabledStateWidget = GetEnabledStateWidget();
242 Если (EnabledStateWidget.IsValid())
244   Операция — InnerVerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(FMargin(2 + BorderThickness, 0)) [ EnabledStateWidget.ToSharedRef() ]
254 Операция — InnerVerticalBox->AddSlot() .AutoHeight() .Padding(InnerVerticalBoxMargin) [ ErrorReporting->AsWidget() ]
261 Операция — InnerVerticalBox->AddSlot() .AutoHeight() .Padding(InnerVerticalBoxMargin) [ VisualWarningReporting->AsWidget() ]
268 Операция — this->GetOrAddSlot(ENodeZone::Center) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SOverlay) .AddMetaData<FGraphNodeMetaData>(TagMeta) + SOverlay::Slot() .Padding(Settings->GetNonPinNodeBodyPadding()) [ SNew(SImage) .Image(&BodyBrush) .ColorAndOpacity(this, &STG_EditorGraphNode::GetNodeBodyColor) ] + SOverlay::Slot() [ InnerVerticalBox.ToSharedRef() ] ] ]
292 Объявляет — bool SupportsBubble = true;
293 Если (GraphNode != nullptr)
295   Записывает в SupportsBubble значение GraphNode->SupportsCommentBubble()
298 Если (SupportsBubble)
301   Объявляет — TSharedPtr<SCommentBubble> CommentBubble;
302   Объявляет — const FSlateColor CommentColor = GetDefault<UGraphEditorSettings>()->DefaultCommentNodeTitleColor;
304   Вызывает SAssignNew(CommentBubble, SCommentBubble) .GraphNode(GraphNode) .Text(this, &SGraphNode::GetNodeComment) .OnTextCommitted(this, &SGraphNode::OnCommentTextCommitted) .OnToggled(this, &SGraphNode::OnCommentBubbleToggled) .ColorAndOpacity(CommentColor) .AllowPinning(true) .EnableTitleBarBubble(true) .EnableBubbleCtrls(true) .GraphLOD(this, &SGraphNode::GetCurrentLOD) .IsGraphNodeHovered(this, &SGraphNode::IsHovered)
316   Операция — GetOrAddSlot(ENodeZone::TopCenter) .SlotOffset2f(TAttribute<FVector2f>(CommentBubble.Get(), &SCommentBubble::GetOffset2f)) .SlotSize2f(TAttribute<FVector2f>(CommentBubble.Get(), &SCommentBubble::GetSize2f)) .AllowScaling(TAttribute<bool>(CommentBubble.Get(), &SCommentBubble::IsScalingAllowed)) .VAlign(VAlign_Top) [ CommentBubble.ToSharedRef() ]
326 Вызывает CreateBelowWidgetControls(MainVerticalBox)
327 Вызывает CreatePinWidgets()
328 Вызывает CreateInputSideAddButton(LeftNodeBox)
329 Вызывает CreateOutputSideAddButton(RightNodeBox)
330 Вызывает CreateAdvancedViewArrow(InnerVerticalBox)
```

<a id="sym-818982"></a>

## STG_EditorGraphNode::OnPaint

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 335 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION int32 STG_EditorGraphNode::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 335–378

```
337 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
339 Вызывает ArrangeChildren(AllottedGeometry, ArrangedChildren)
347 Объявляет — int Index = GraphNode->GetGraph()->Nodes.Find(GraphNode);
348 Объявляет — bool bSelected = OwnerGraphPanelPtr.Pin()->GetSelectedGraphNodes().Find(GraphNode) > -1;
349 Объявляет — int32 NodeLayerID = bSelected ? LayerId + (25 * GraphNode->GetGraph()->Nodes.Num()) : LayerId + (25 * Index);
350 Объявляет — int32 MaxLayerId = NodeLayerID;
352 Цикл — for (int32 ChildIndex = 0; ChildIndex < ArrangedChildren.Num(); ++ChildIndex)
354   Объявляет — const FArrangedWidget& CurWidget = ArrangedChildren[ChildIndex];
356   Если (!IsChildWidgetCulled(MyCullingRect, CurWidget))
358     Объявляет — const int32 CurWidgetsMaxLayerId = CurWidget.Widget->Paint(Args.WithNewParent(this), CurWidget.Geometry, MyCullingRect, OutDrawElements, MaxLayerId, InWidgetStyle, ShouldBeEnabled(bParentEnabled));
359     Записывает в MaxLayerId значение FMath::Max(MaxLayerId, CurWidgetsMaxLayerId)
363 Если (bSelected)
365   Объявляет — const FVector2D NodeShadowSize = GetDefault<UGraphEditorSettings>()->GetShadowDeltaSize();
366   Объявляет — const FSlateBrush* ShadowBrush = GetShadowBrush(bSelected);
367   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, NodeLayerID, AllottedGeometry.ToInflatedPaintGeometry(NodeShadowSize), ShadowBrush, ESlateDrawEffect::None, FLinearColor(1.0f, 1.0f, 1.0f, 1.0) )
377 Возвращает MaxLayerId
```

<a id="sym-818983"></a>

## STG_EditorGraphNode::GetShadowBrush

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 380 · function

```
const FSlateBrush * STG_EditorGraphNode::GetShadowBrush(bool bSelected) const
```

AST · строки 380–383

```
382 Возвращает bSelected ? FAppStyle::GetBrush(TEXT("Graph.Node.ShadowSelected")) : FAppStyle::GetBrush(TEXT("Graph.Node.Shadow"))
```

<a id="sym-818984"></a>

## STG_EditorGraphNode::GetContentAreaBorderThickness

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 385 · function

```
int STG_EditorGraphNode::GetContentAreaBorderThickness()
```

AST · строки 385–389

```
387 Объявляет — int BorderThickness = 2;
388 Возвращает BorderThickness
```

<a id="sym-818985"></a>

## STG_EditorGraphNode::CreateNodeContentArea

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 391 · function

```
TSharedRef<SWidget> STG_EditorGraphNode::CreateNodeContentArea()
```

AST · строки 391–504

```
393 Объявляет — const int HAdvanceContentPading = GetContentAreaBorderThickness();
394 Объявляет — const int LowDetailOverrideSettingWidth = 75;
395 Объявляет — const int LowDetailOverrideSettingHeight = 66;
397 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(0, 3)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(1.0f) [ // LEFT SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(LeftNodeBox, SVerticalBox) ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(NotConnectableInputPinBox, SVerticalBox) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ // RIGHT SAssignNew(RightNodeBox, SVerticalBox) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(HAdvanceContentPading, 0) [ SNew(SLevelOfDetailBranchNode) .UseLowDetailSlot(this, &STG_EditorGraphNode::UseLowDetailParameters) .LowDetail() [ SAssignNew(LowDetailParametersBox, SVerticalBox) .Visibility(this, &STG_EditorGraphNode::ShowParameters) //visible when when node have advance display + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SSeparator) .Thickness(2) ] ] .HighDetail() [ SAssignNew(ParametersBox, SVerticalBox) .Visibility(this, &STG_EditorGraphNode::ShowParameters) //visible when when node have advance display + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SSeparator) .Thickness(2) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(HAdvanceContentPading, 0) [ SAssignNew(NotConnectableParametersBox, SVerticalBox) .Visibility(this, &STG_EditorGraphNode::ShowParameters) //visible when when node have advance display ] + SVerticalBox::Slot() .AutoHeight() .Padding(HAdvanceContentPading, 0) [ SNew(SLevelOfDetailBranchNode) .UseLowDetailSlot(this, &STG_EditorGraphNode::UseLowDetailParameters) .LowDetail() [ //Create empty space when showing low lod SNew(SBox) .Visibility(this, &STG_EditorGraphNode::ShowOverrideSettings) .WidthOverride(LowDetailOverrideSettingWidth) .HeightOverride(LowDetailOverrideSettingHeight) ] .HighDetail() [ SAssignNew(NodeSettingsBox, SVerticalBox) .Visibility(this, &STG_EditorGraphNode::ShowOverrideSettings)// Visible only when node is expanded ] ] ]
```

<a id="sym-818986"></a>

## STG_EditorGraphNode::ShowParameters

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 506 · function

```
EVisibility STG_EditorGraphNode::ShowParameters() const
```

AST · строки 506–510

```
508 Объявляет — const bool bShowParameters = GraphNode && (ENodeAdvancedPins::NoPins != GraphNode->AdvancedPinDisplay);
509 Возвращает bShowParameters ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-818987"></a>

## STG_EditorGraphNode::ShowOverrideSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 512 · function

```
EVisibility STG_EditorGraphNode::ShowOverrideSettings() const
```

AST · строки 512–516

```
514 Объявляет — const bool bOverrideSettings = GraphNode && (ENodeAdvancedPins::Shown == GraphNode->AdvancedPinDisplay) && TGEditorGraphNode->GetTextureOutputPins().Num() > 0;
515 Возвращает bOverrideSettings ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-818988"></a>

## STG_EditorGraphNode::CreateNodeSettingsLayout

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 518 · function

```
void STG_EditorGraphNode::CreateNodeSettingsLayout()
```

AST · строки 518–537

```
520 Операция — NodeSettingsBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SSeparator) .Thickness(2) ]
529 Операция — NodeSettingsBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(0,3) [ CreateNodeSettings() ]
```

<a id="sym-818989"></a>

## STG_EditorGraphNode::CreateNodeSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 539 · function

```
TSharedRef<SWidget> STG_EditorGraphNode::CreateNodeSettings()
```

AST · строки 539–589

```
541 Объявляет — auto Widget = SNew(SVerticalBox);
542 Объявляет — const UTG_EdGraphSchema* Schema = Cast<const UTG_EdGraphSchema>(GraphNode->GetSchema());
544 Перебор — for (auto Pin : TGEditorGraphNode->GetTextureOutputPins())
546   Объявляет — UTG_Pin* TGPin = Schema->GetTGPinFromEdPin(Pin);
547   Объявляет — FTG_Texture& Texture = TGPin->GetNodePtr()->GetGraph()->GetVar(TGPin->GetId())->EditAs<FTG_Texture>();
549   Объявляет — TSharedPtr<SGraphPin> NewPin = CreatePinWidget(Pin);
550   Вызывает check(NewPin.IsValid())
551   Вызывает SetPinIcon(NewPin.ToSharedRef())
553   Вызывает this->AddPin(NewPin.ToSharedRef())
581   Операция — Widget->AddSlot().HAlign(HAlign_Fill) .Padding(Settings->GetNonPinNodeBodyPadding()) [ SNew(STG_TextureDescriptor, Pin) ]
588 Возвращает Widget
```

<a id="sym-818990"></a>

## STG_EditorGraphNode::CreateTitleWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 591 · function

```
TSharedRef<SWidget> STG_EditorGraphNode::CreateTitleWidget(TSharedPtr<SNodeTitle> NodeTitle)
```

AST · строки 591–604

```
593 Вызывает SAssignNew(InlineEditableText, SInlineEditableTextBlock) .Style(FTG_Style::Get(), "TG.Graph.Node.NodeTitleInlineEditableText") .Text(NodeTitle.Get(), &SNodeTitle::GetHeadTitle) .OnVerifyTextChanged(this, &STG_EditorGraphNode::OnVerifyNameTextChanged) .OnTextCommitted(this, &STG_EditorGraphNode::OnNameTextCommited) .IsReadOnly(this, &STG_EditorGraphNode::IsNameReadOnly) .IsSelected(this, &STG_EditorGraphNode::IsSelectedExclusively) .OverflowPolicy(GetNameOverflowPolicy())
601 Вызывает InlineEditableText->SetColorAndOpacity(TAttribute<FLinearColor>::Create(TAttribute<FLinearColor>::FGetter::CreateSP(this, &STG_EditorGraphNode::GetNodeTitleTextColor)))
603 Возвращает InlineEditableText.ToSharedRef()
```

<a id="sym-818991"></a>

## STG_EditorGraphNode::UseLowDetailNodeTitles

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 606 · function

```
bool STG_EditorGraphNode::UseLowDetailNodeTitles() const
```

Возвращает результат SGraphNode::UseLowDetailNodeTitles без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 606–609

```
608 Возвращает SGraphNode::UseLowDetailNodeTitles()
```

<a id="sym-818992"></a>

## STG_EditorGraphNode::UseLowDetailParameters

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 611 · function

```
bool STG_EditorGraphNode::UseLowDetailParameters() const
```

AST · строки 611–619

```
613 Если (const SGraphPanel* MyOwnerPanel = GetOwnerPanel().Get())
615   Возвращает (MyOwnerPanel->GetCurrentLOD() <= EGraphRenderingLOD::LowDetail)
618 Возвращает false
```

<a id="sym-818993"></a>

## STG_EditorGraphNode::GetNodeTitleColor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 621 · function

```
FSlateColor STG_EditorGraphNode::GetNodeTitleColor() const
```

AST · строки 621–630

```
623 Объявляет — FLinearColor ReturnTitleColor = GraphNode->IsDeprecated() ? FLinearColor::Red : GetNodeObj()->GetNodeTitleColor();
625 Если (!GraphNode->IsNodeEnabled() || GraphNode->IsDisplayAsDisabledForced() || GraphNode->IsNodeUnrelated())
627   Обновляет ReturnTitleColor операцией *= с FLinearColor(0.5f, 0.5f, 0.5f, 0.4f)
629 Возвращает ReturnTitleColor
```

<a id="sym-818994"></a>

## STG_EditorGraphNode::GetNodeBodyBrush

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 632 · function

```
const FSlateBrush * STG_EditorGraphNode::GetNodeBodyBrush() const
```

AST · строки 632–635

```
634 Возвращает FTG_Style::Get().GetBrush("TG.Graph.Node.Body")
```

<a id="sym-818995"></a>

## STG_EditorGraphNode::GetTitleDetailTextLines

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 637 · function

```
TArray<FString> STG_EditorGraphNode::GetTitleDetailTextLines() const
```

AST · строки 637–644

```
639 Объявляет — auto TGGraphNode = Cast<UTG_EdGraphNode>(GraphNode);
640 Объявляет — FString DetailText = TGGraphNode->GetTitleDetail();
641 Объявляет — TArray<FString> Lines;
642 Вызывает DetailText.ParseIntoArray(Lines, TEXT("\n"), false)
643 Возвращает Lines
```

<a id="sym-818996"></a>

## STG_EditorGraphNode::GetLeftTitleText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 646 · function

```
FText STG_EditorGraphNode::GetLeftTitleText() const
```

AST · строки 646–652

```
648 Объявляет — TArray<FString> Lines = GetTitleDetailTextLines();
649 Объявляет — FString LeftText = Lines.Num() > 0 ? Lines[0] : "";
651 Возвращает FText::FromString(LeftText)
```

<a id="sym-818997"></a>

## STG_EditorGraphNode::GetRightTitleText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 654 · function

```
FText STG_EditorGraphNode::GetRightTitleText() const
```

AST · строки 654–660

```
656 Объявляет — TArray<FString> Lines = GetTitleDetailTextLines();
657 Объявляет — FString RightText = Lines.Num() > 1 ? Lines[1] : "";
659 Возвращает FText::FromString(RightText)
```

<a id="sym-818998"></a>

## STG_EditorGraphNode::CreateTitleDetailsWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 662 · function

```
TSharedRef<SWidget> STG_EditorGraphNode::CreateTitleDetailsWidget()
```

AST · строки 662–701

```
664 Объявляет — auto DetailTextColor = FLinearColor::FromSRGBColor(FColor::FromHex(TEXT("0F6389")));
665 Записывает в DetailTextColor.A значение 1.0
667 Объявляет — FMargin Margin = FMargin(0, 5, 0, 0);
669 Возвращает SNew(SHorizontalBox) .Visibility(this,&STG_EditorGraphNode::IsTitleDetailVisible) + SHorizontalBox::Slot() .Padding(Margin) .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) [ SNew(STextBlock) .TextStyle(&FTG_Style::Get(), TEXT("TG.Graph.Node.NodeTitleExtraLines")) .Text(this,&STG_EditorGraphNode::GetLeftTitleText) ] //Empty space between the Right and Left Detail Text + SHorizontalBox::Slot() .HAlign(HAlign_Left) .Padding(Margin) .AutoWidth() [ SNew(SBox) .MinDesiredWidth(10) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .Padding(Margin) .VAlign(VAlign_Bottom) .AutoWidth() [ SNew(STextBlock) .TextStyle(&FTG_Style::Get(), TEXT("TG.Graph.Node.NodeTitleExtraLines")) .Text(this,&STG_EditorGraphNode::GetRightTitleText) ]
```

<a id="sym-818999"></a>

## STG_EditorGraphNode::IsTitleDetailVisible

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 703 · function

```
EVisibility STG_EditorGraphNode::IsTitleDetailVisible() const
```

AST · строки 703–706

```
705 Возвращает TGEditorGraphNode->GetTitleDetail() == "" ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-819000"></a>

## STG_EditorGraphNode::CreatePinWidgets

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 708 · function

```
void STG_EditorGraphNode::CreatePinWidgets()
```

AST · строки 708–767

```
711 Цикл — for( int32 PinIndex=0; PinIndex < GraphNode->Pins.Num(); ++PinIndex )
713   Объявляет — UEdGraphPin* CurPin = GraphNode->Pins[PinIndex];
715   Объявляет — bool bHideNoConnectionPins = false;
717   Если (OwnerGraphPanelPtr.IsValid())
719     Записывает в bHideNoConnectionPins значение OwnerGraphPanelPtr.Pin()->GetPinVisibility() == SGraphEditor::Pin_HideNoConnection
722   Объявляет — const bool bPinHasConections = CurPin->LinkedTo.Num() > 0;
724   Объявляет — bool bPinDesiresToBeHidden = CurPin->bHidden || (bHideNoConnectionPins && !bPinHasConections);
726   Объявляет — const UTG_EdGraphSchema* Schema = Cast<const UTG_EdGraphSchema>(TGEditorGraphNode->GetSchema());
727   Объявляет — UTG_Pin* TSPin = Schema->GetTGPinFromEdPin(CurPin);
728   Объявляет — FProperty* Property = TSPin->GetExpressionProperty();
729   Если (Property && Property->HasMetaData("HideNodeUI"))
731     Записывает в bPinDesiresToBeHidden значение true
734   Если (!bPinDesiresToBeHidden)
736     Объявляет — TSharedPtr<SGraphPin> NewPin = CreatePinWidget(CurPin);
737     Вызывает check(NewPin.IsValid())
738     Вызывает SetPinIcon(NewPin.ToSharedRef())
740     Вызывает this->AddPin(NewPin.ToSharedRef())
742     Объявляет — bool bShowLabel = true;
744     Если (Property && Property->HasMetaData("PinDisplayName"))
746       Объявляет — FString DisplayName = Property->GetMetaData("PinDisplayName");
747       Если (!DisplayName.IsEmpty())
749         Записывает в CurPin->PinFriendlyName значение FText::FromString(DisplayName)
751       Иначе
753         Вызывает NewPin->SetShowLabel(false)
754         Записывает в bShowLabel значение false
761     Если (!NewPin->GetIsConnectable())
763       Вызывает NewPin->GetPinImageWidget()->SetVisibility(bShowLabel ? EVisibility::Hidden : EVisibility::Collapsed)
```

