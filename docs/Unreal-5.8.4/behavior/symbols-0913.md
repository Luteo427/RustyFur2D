# Записи 912001–913000

[По модулям](README.md) · [Предыдущий том](symbols-0912.md) · [Следующий том](symbols-0914.md)

<a id="sym-912001"></a>

## UText3DComponent::OnHiddenInGameChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 456 · prototype

```
void UText3DComponent::OnHiddenInGameChanged()
```

[Разбор связанной реализации](symbols-0912.md#sym-911373)

Комментарий исходника

```
Intercept and propagate a change on this component to all children.
```

<a id="sym-912002"></a>

## UText3DComponent::OnComponentCreated

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 460 · prototype

```
void UText3DComponent::OnComponentCreated()
```

[Разбор связанной реализации](symbols-0912.md#sym-911279)

Комментарий исходника

```
~ Begin UActorComponent
```

<a id="sym-912003"></a>

## UText3DComponent::OnComponentDestroyed

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 461 · prototype

```
void UText3DComponent::OnComponentDestroyed(bool bInDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-0912.md#sym-911280)

<a id="sym-912004"></a>

## UText3DComponent::OnRegister

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 462 · prototype

```
void UText3DComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0912.md#sym-911291)

<a id="sym-912005"></a>

## UText3DComponent::OnUnregister

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 463 · prototype

```
void UText3DComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0912.md#sym-911292)

<a id="sym-912006"></a>

## UText3DComponent::PostApplyToComponent

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 464 · prototype

```
void UText3DComponent::PostApplyToComponent()
```

[Разбор связанной реализации](symbols-0912.md#sym-911293)

<a id="sym-912007"></a>

## UText3DComponent::GetComponentInstanceData

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 465 · prototype

```
TStructOnScope<FActorComponentInstanceData> UText3DComponent::GetComponentInstanceData() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911294)

<a id="sym-912008"></a>

## UText3DComponent::Serialize

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 469 · prototype

```
void UText3DComponent::Serialize(FArchive & InArchive)
```

[Разбор связанной реализации](symbols-0912.md#sym-911295)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-912009"></a>

## UText3DComponent::PostLoad

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 470 · prototype

```
void UText3DComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0912.md#sym-911281)

<a id="sym-912010"></a>

## UText3DComponent::PostEditImport

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 471 · prototype

```
void UText3DComponent::PostEditImport()
```

[Разбор связанной реализации](symbols-0912.md#sym-911296)

<a id="sym-912011"></a>

## UText3DComponent::PostDuplicate

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 472 · prototype

```
void UText3DComponent::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0912.md#sym-911297)

<a id="sym-912012"></a>

## UText3DComponent::PostCDOCompiled

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 474 · prototype

```
void UText3DComponent::PostCDOCompiled(const FPostCDOCompiledContext & InContext)
```

[Разбор связанной реализации](symbols-0912.md#sym-911298)

<a id="sym-912013"></a>

## UText3DComponent::PostEditChangeProperty

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 475 · prototype

```
void UText3DComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0912.md#sym-911299)

<a id="sym-912014"></a>

## UText3DComponent::PostTransacted

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 476 · prototype

```
void UText3DComponent::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0912.md#sym-911300)

<a id="sym-912015"></a>

## UText3DComponent::DECLARE_DELEGATE_RetVal_OneParam

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 483 · prototype

```
UText3DComponent::DECLARE_DELEGATE_RetVal_OneParam(UFont *,FOnResolveFontByName,const FString & InFontName)
```

Явное объявление · строки 483–483

```
Объявляет одноадресный делегат. Аргументы объявления — (UFont *,FOnResolveFontByName,const FString & InFontName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-912016"></a>

## UText3DComponent::SetFontByName

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 487 · prototype

```
void UText3DComponent::SetFontByName(const FString & InFontName)
```

[Разбор связанной реализации](symbols-0912.md#sym-911301)

Комментарий исходника

```
Legacy : used to resolve font by their names
```

<a id="sym-912017"></a>

## UText3DComponent::ForceUpdateText

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 491 · prototype

```
void UText3DComponent::ForceUpdateText()
```

[Разбор связанной реализации](symbols-0912.md#sym-911302)

Комментарий исходника

```
Refresh text to force update render state
```

<a id="sym-912018"></a>

## UText3DComponent::OpenProjectSettings

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 495 · prototype

```
void UText3DComponent::OpenProjectSettings()
```

[Разбор связанной реализации](symbols-0912.md#sym-911303)

Комментарий исходника

```
Open Text project settings editor window
```

<a id="sym-912019"></a>

## UText3DComponent::GetTypefaceNames

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 500 · prototype

```
TArray<FName> UText3DComponent::GetTypefaceNames() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911366)

Комментарий исходника

```
Get the type faces supported for the current font
```

<a id="sym-912020"></a>

## UText3DComponent::FormatText

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 507 · prototype

```
void UText3DComponent::FormatText(FText & InOutText) const
```

[Разбор связанной реализации](symbols-0912.md#sym-911374)

Комментарий исходника

```
Will be called when text geometry is generated.
Override it to customize text formatting in the final geometry, without affecting the Text property.
Use GetFormattedText() to retrieve a FText with the result of this formatting.
```

<a id="sym-912021"></a>

## UText3DComponent::OnTextRendererClassChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 510 · prototype

```
void UText3DComponent::OnTextRendererClassChanged()
```

[Разбор связанной реализации](symbols-0912.md#sym-911362)

Комментарий исходника

```
Called when TextRendererClass is changed
```

<a id="sym-912022"></a>

## UText3DComponent::OnTextChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 513 · prototype

```
void UText3DComponent::OnTextChanged()
```

[Разбор связанной реализации](symbols-0912.md#sym-911364)

Комментарий исходника

```
Called when Text is changed
```

<a id="sym-912023"></a>

## UText3DComponent::OnFontPropertiesChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 516 · prototype

```
void UText3DComponent::OnFontPropertiesChanged()
```

[Разбор связанной реализации](symbols-0912.md#sym-911365)

Комментарий исходника

```
Called when font options are changed
```

<a id="sym-912024"></a>

## UText3DComponent::IsTypefaceAvailable

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 598 · prototype

```
bool UText3DComponent::IsTypefaceAvailable(FName InTypeface) const
```

[Разбор связанной реализации](symbols-0912.md#sym-911285)

<a id="sym-912025"></a>

## UText3DComponent::GetAvailableTypefaces

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 599 · prototype

```
TArrayView<const FTypefaceEntry> UText3DComponent::GetAvailableTypefaces() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911286)

<a id="sym-912026"></a>

## UText3DComponent::UpdateStatistics

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 601 · prototype

```
void UText3DComponent::UpdateStatistics()
```

[Разбор связанной реализации](symbols-0912.md#sym-911288)

<a id="sym-912027"></a>

## UText3DComponent::OnComponentTransformed

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 603 · prototype

```
void UText3DComponent::OnComponentTransformed(USceneComponent *,EUpdateTransformFlags,ETeleportType)
```

[Разбор связанной реализации](symbols-0912.md#sym-911289)

<a id="sym-912028"></a>

## UText3DComponent::IsCompiledFromBlueprint

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 605 · prototype

```
bool UText3DComponent::IsCompiledFromBlueprint() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911290)

<a id="sym-912029"></a>

## UE::Text3D::FText3DBuildContext::FText3DBuildContext

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DDelegates.h, строка 15 · prototype

```
UE::Text3D::FText3DBuildContext::FText3DBuildContext(const Renderer::FUpdateParameters & InUpdateParameters)
```

[Разбор связанной реализации](symbols-0912.md#sym-911389)

<a id="sym-912030"></a>

## UE::Text3D::BroadcastPreRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DDelegates.h, строка 22 · prototype

```
void UE::Text3D::BroadcastPreRendererUpdate(const FText3DBuildContext & InBuildContext)
```

[Разбор связанной реализации](symbols-0912.md#sym-911390)

Комментарий исходника

```
Called before the Text3D renderer update
```

<a id="sym-912031"></a>

## UE::Text3D::BroadcastPostRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DDelegates.h, строка 24 · prototype

```
void UE::Text3D::BroadcastPostRendererUpdate(const FText3DBuildContext & InBuildContext)
```

[Разбор связанной реализации](symbols-0912.md#sym-911391)

Комментарий исходника

```
Called after the Text3D renderer update
```

<a id="sym-912032"></a>

## UE::Text3D::OnText3DPreRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DDelegates.h, строка 27 · prototype

```
UE_INTERNAL UE_API TMulticastDelegateRegistration<void (const FText3DBuildContext &)> & UE::Text3D::OnText3DPreRendererUpdate()
```

Комментарий исходника

```
Delegate called before the Text3D renderer update
```

<a id="sym-912033"></a>

## UE::Text3D::OnText3DPostRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DDelegates.h, строка 29 · prototype

```
UE_INTERNAL UE_API TMulticastDelegateRegistration<void (const FText3DBuildContext &)> & UE::Text3D::OnText3DPostRendererUpdate()
```

Комментарий исходника

```
Delegate called after the Text3D renderer update
```

<a id="sym-912034"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DTypes.h, строка 32 · prototype

```
ENUM_CLASS_FLAGS(EText3DRendererFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-912035"></a>

## FText3DFontFamily::AddFontFace

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DTypes.h, строка 151 · function

```
void FText3DFontFamily::AddFontFace(const FString & InFontFaceName,const FString & InFontFacePath)
```

AST · строки 151–159

```
153 Если (FontFacePaths.Contains(InFontFaceName))
155   Завершает вызов без значения
158 Вызывает FontFacePaths.Add(InFontFaceName, InFontFacePath)
```

<a id="sym-912036"></a>

## FText3DMaterialKey::FText3DMaterialKey

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DTypes.h, строка 174 · prototype

```
FText3DMaterialKey::FText3DMaterialKey()
```

Явное объявление · строки 174–174

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-912037"></a>

## FText3DMaterialKey::FText3DMaterialKey

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DTypes.h, строка 175 · function

```
FText3DMaterialKey::FText3DMaterialKey(EText3DMaterialBlendMode InBlend,bool bInIsUnlit)
```

AST · строки 175–178

```
176 Инициализирует — : BlendMode(InBlend) , bIsUnlit(bInIsUnlit)
178 Пустое тело функции.
```

<a id="sym-912038"></a>

## FText3DMaterialKey::operator ==

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DTypes.h, строка 180 · function

```
bool FText3DMaterialKey::operator ==(const FText3DMaterialKey & Other) const
```

AST · строки 180–184

```
182 Возвращает BlendMode == Other.BlendMode && bIsUnlit == Other.bIsUnlit
```

<a id="sym-912039"></a>

## FText3DMaterialKey::operator !=

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DTypes.h, строка 186 · function

```
bool FText3DMaterialKey::operator !=(const FText3DMaterialKey & Other) const
```

AST · строки 186–189

```
188 Возвращает !(*this == Other)
```

<a id="sym-912040"></a>

## GetTypeHash

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DTypes.h, строка 191 · function

```
uint32 GetTypeHash(const FText3DMaterialKey & InMaterialSettings)
```

AST · строки 191–194

```
193 Возвращает HashCombineFast(GetTypeHash(InMaterialSettings.BlendMode), GetTypeHash(InMaterialSettings.bIsUnlit))
```

<a id="sym-912041"></a>

## FText3DMaterialGroupKey::FText3DMaterialGroupKey

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DTypes.h, строка 208 · prototype

```
FText3DMaterialGroupKey::FText3DMaterialGroupKey()
```

Явное объявление · строки 208–208

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-912042"></a>

## FText3DMaterialGroupKey::FText3DMaterialGroupKey

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DTypes.h, строка 209 · function

```
FText3DMaterialGroupKey::FText3DMaterialGroupKey(FText3DMaterialKey InKey,EText3DGroupType InGroup,FName InTag)
```

AST · строки 209–213

```
210 Инициализирует — : Key(InKey) , Group(InGroup) , Tag(InTag)
213 Пустое тело функции.
```

<a id="sym-912043"></a>

## FText3DMaterialGroupKey::operator ==

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DTypes.h, строка 215 · function

```
bool FText3DMaterialGroupKey::operator ==(const FText3DMaterialGroupKey & Other) const
```

AST · строки 215–220

```
217 Возвращает Key == Other.Key && Group == Other.Group && Tag == Other.Tag
```

<a id="sym-912044"></a>

## FText3DMaterialGroupKey::operator !=

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DTypes.h, строка 222 · function

```
bool FText3DMaterialGroupKey::operator !=(const FText3DMaterialGroupKey & Other) const
```

AST · строки 222–225

```
224 Возвращает !(*this == Other)
```

<a id="sym-912045"></a>

## GetTypeHash

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DTypes.h, строка 227 · function

```
uint32 GetTypeHash(const FText3DMaterialGroupKey & InMaterialSettings)
```

AST · строки 227–233

```
229 Возвращает HashCombineFast( HashCombineFast(GetTypeHash(InMaterialSettings.Key), GetTypeHash(InMaterialSettings.Group)), GetTypeHash(InMaterialSettings.Tag) )
```

<a id="sym-912046"></a>

## GetTypeHash

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DTypes.h, строка 279 · function

```
uint32 GetTypeHash(const FGlyphMeshParameters & InElement)
```

AST · строки 279–292

```
281 Объявляет — uint32 HashParameters = 0;
282 Записывает в HashParameters значение HashCombine(HashParameters, GetTypeHash(InElement.Extrude))
283 Записывает в HashParameters значение HashCombine(HashParameters, GetTypeHash(InElement.Bevel))
284 Записывает в HashParameters значение HashCombine(HashParameters, GetTypeHash(InElement.BevelType))
285 Записывает в HashParameters значение HashCombine(HashParameters, GetTypeHash(InElement.BevelSegments))
286 Записывает в HashParameters значение HashCombine(HashParameters, GetTypeHash(InElement.bOutline))
287 Записывает в HashParameters значение HashCombine(HashParameters, GetTypeHash(InElement.OutlineExpand))
288 Записывает в HashParameters значение HashCombine(HashParameters, GetTypeHash(InElement.OutlineType))
289 Записывает в HashParameters значение HashCombine(HashParameters, GetTypeHash(InElement.PivotOffset))
290 Записывает в HashParameters значение HashCombine(HashParameters, GetTypeHash(InElement.MeshType))
291 Возвращает HashParameters
```

<a id="sym-912047"></a>

## FText3DMaterialOverride::operator ==

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DTypes.h, строка 333 · function

```
bool FText3DMaterialOverride::operator ==(const FText3DMaterialOverride & Other) const
```

Результат определяет оператор == для левого операнда Tag и правого операнда Other.Tag.

AST · строки 333–336

```
335 Возвращает Tag == Other.Tag
```

<a id="sym-912048"></a>

## FText3DMaterialOverride::operator !=

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DTypes.h, строка 338 · function

```
bool FText3DMaterialOverride::operator !=(const FText3DMaterialOverride & Other) const
```

AST · строки 338–341

```
340 Возвращает !(*this == Other)
```

<a id="sym-912049"></a>

## GetTypeHash

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DTypes.h, строка 343 · function

```
uint32 GetTypeHash(const FText3DMaterialOverride & InElement)
```

Возвращает результат GetTypeHash с аргументами InElement.Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–346

```
345 Возвращает GetTypeHash(InElement.Tag)
```

<a id="sym-912050"></a>

## UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::FCachedFontFaceGlyphHandle

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DTypes.h, строка 392 · prototype

```
UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::FCachedFontFaceGlyphHandle()
```

Явное объявление · строки 392–392

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-912051"></a>

## UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::FCachedFontFaceGlyphHandle

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DTypes.h, строка 393 · prototype

```
UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::FCachedFontFaceGlyphHandle(const FText3DFontFaceCache & InFontFaceCache,uint32 InGlyphIndex,const FGlyphMeshParameters & InGlyphMeshParameters)
```

[Разбор связанной реализации](symbols-0912.md#sym-911411)

<a id="sym-912052"></a>

## UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::FCachedFontFaceGlyphHandle

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DTypes.h, строка 394 · prototype

```
UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::FCachedFontFaceGlyphHandle(const FCachedFontFaceGlyphHandle & InOther)
```

[Разбор связанной реализации](symbols-0912.md#sym-911412)

<a id="sym-912053"></a>

## UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::FCachedFontFaceGlyphHandle

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DTypes.h, строка 395 · prototype

```
UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::FCachedFontFaceGlyphHandle(FCachedFontFaceGlyphHandle && InOther)
```

[Разбор связанной реализации](symbols-0912.md#sym-911413)

<a id="sym-912054"></a>

## UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::~FCachedFontFaceGlyphHandle

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DTypes.h, строка 396 · prototype

```
UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::~FCachedFontFaceGlyphHandle()
```

[Разбор связанной реализации](symbols-0912.md#sym-911414)

<a id="sym-912055"></a>

## UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::operator =

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DTypes.h, строка 398 · prototype

```
FCachedFontFaceGlyphHandle & UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::operator =(const FCachedFontFaceGlyphHandle & InOther)
```

[Разбор связанной реализации](symbols-0912.md#sym-911415)

<a id="sym-912056"></a>

## UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::operator =

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DTypes.h, строка 399 · prototype

```
FCachedFontFaceGlyphHandle & UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::operator =(FCachedFontFaceGlyphHandle && InOther)
```

[Разбор связанной реализации](symbols-0912.md#sym-911416)

<a id="sym-912057"></a>

## UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::Unset

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DTypes.h, строка 401 · prototype

```
void UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::Unset()
```

[Разбор связанной реализации](symbols-0912.md#sym-911417)

<a id="sym-912058"></a>

## UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::Resolve

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DTypes.h, строка 403 · prototype

```
const FText3DCachedMesh * UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::Resolve() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911418)

<a id="sym-912059"></a>

## UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::Resolve

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DTypes.h, строка 404 · prototype

```
FText3DCachedMesh * UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::Resolve()
```

[Разбор связанной реализации](symbols-0912.md#sym-911419)

<a id="sym-912060"></a>

## UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::IsValid

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DTypes.h, строка 406 · function

```
bool UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::IsValid() const
```

AST · строки 406–409

```
408 Возвращает FontFaceHash != 0 && GlyphMeshHash != 0
```

<a id="sym-912061"></a>

## UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::GetGlyphIndex

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DTypes.h, строка 411 · function

```
uint32 UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::GetGlyphIndex() const
```

AST · строки 411–414

```
413 Возвращает GlyphIndex
```

<a id="sym-912062"></a>

## UText3DTokenBase::SetTokenName

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Tokens/Text3DTokenBase.h, строка 15 · prototype

```
void UText3DTokenBase::SetTokenName(FName InName)
```

[Разбор связанной реализации](symbols-0912.md#sym-911421)

<a id="sym-912063"></a>

## UText3DTokenBase::GetTokenName

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Tokens/Text3DTokenBase.h, строка 16 · function

```
FName UText3DTokenBase::GetTokenName() const
```

AST · строки 16–19

```
18 Возвращает TokenName
```

<a id="sym-912064"></a>

## UText3DTokenBase::SetContent

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Tokens/Text3DTokenBase.h, строка 21 · prototype

```
void UText3DTokenBase::SetContent(const FText & InContent)
```

[Разбор связанной реализации](symbols-0912.md#sym-911422)

<a id="sym-912065"></a>

## UText3DTokenBase::GetContent

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Tokens/Text3DTokenBase.h, строка 22 · function

```
const FText & UText3DTokenBase::GetContent() const
```

Границы Ctags · строки 22–25

```
24 Возвращает Content
```

<a id="sym-912066"></a>

## UText3DTokenBase::CollectTokens

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Tokens/Text3DTokenBase.h, строка 28 · prototype

```
void UText3DTokenBase::CollectTokens(FFormatNamedArguments & InNamedArguments)
```

[Разбор связанной реализации](symbols-0912.md#sym-911424)

Комментарий исходника

```
Collects named tokens and their content for replacement
```

<a id="sym-912067"></a>

## UText3DTokenBase::PostEditChangeProperty

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Tokens/Text3DTokenBase.h, строка 33 · prototype

```
void UText3DTokenBase::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0912.md#sym-911420)

<a id="sym-912068"></a>

## UText3DTokenBase::OnTokenPropertiesChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Tokens/Text3DTokenBase.h, строка 37 · prototype

```
void UText3DTokenBase::OnTokenPropertiesChanged()
```

[Разбор связанной реализации](symbols-0912.md#sym-911423)

<a id="sym-912069"></a>

## UE::Text3D::Utilities::FindBuildSystem

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Utilities/Text3DUtilities.h, строка 20 · prototype

```
IText3DBuildSystemInterface * UE::Text3D::Utilities::FindBuildSystem(const UObject * InWorldContextObject)
```

Комментарий исходника

```
Finds the text build system for the given world context object
```

<a id="sym-912070"></a>

## UE::Text3D::Utilities::Font::GetSanitizeFontName

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Utilities/Text3DUtilities.h, строка 25 · prototype

```
bool UE::Text3D::Utilities::Font::GetSanitizeFontName(const UFont * InFont,FString & OutFontName)
```

[Разбор связанной реализации](symbols-0912.md#sym-911432)

Комментарий исходника

```
Get proper font name without invalid chars
```

<a id="sym-912071"></a>

## UE::Text3D::Utilities::Font::GetFontName

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Utilities/Text3DUtilities.h, строка 28 · prototype

```
bool UE::Text3D::Utilities::Font::GetFontName(const UFont * InFont,FString & OutFontName)
```

[Разбор связанной реализации](symbols-0912.md#sym-911433)

Комментарий исходника

```
Get font name based on object/import/legacy name
```

<a id="sym-912072"></a>

## UE::Text3D::Utilities::Font::SanitizeFontName

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Utilities/Text3DUtilities.h, строка 31 · prototype

```
void UE::Text3D::Utilities::Font::SanitizeFontName(FString & InOutFontName)
```

[Разбор связанной реализации](symbols-0912.md#sym-911434)

Комментарий исходника

```
Replace invalid object name chars and spaces
```

<a id="sym-912073"></a>

## UE::Text3D::Utilities::Font::GetFontStyle

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Utilities/Text3DUtilities.h, строка 34 · prototype

```
bool UE::Text3D::Utilities::Font::GetFontStyle(const UFont * InFont,EText3DFontStyleFlags & OutFontStyleFlags)
```

[Разбор связанной реализации](symbols-0912.md#sym-911435)

Комментарий исходника

```
Detect font style (italic, bold, monospaced)
```

<a id="sym-912074"></a>

## UE::Text3D::Utilities::Font::GetFontStyle

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Utilities/Text3DUtilities.h, строка 37 · prototype

```
bool UE::Text3D::Utilities::Font::GetFontStyle(const FText3DFontFamily & InFontFamily,EText3DFontStyleFlags & OutFontStyleFlags)
```

[Разбор связанной реализации](symbols-0912.md#sym-911436)

Комментарий исходника

```
Detect font style (italic, bold, monospaced)
```

<a id="sym-912075"></a>

## UE::Text3D::Utilities::Font::GetFontFaces

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Utilities/Text3DUtilities.h, строка 40 · prototype

```
bool UE::Text3D::Utilities::Font::GetFontFaces(const UFont * InFont,TArray<UFontFace * > & OutFontFaces)
```

[Разбор связанной реализации](symbols-0912.md#sym-911437)

Комментарий исходника

```
Get font faces that compose the font
```

<a id="sym-912076"></a>

## UE::Text3D::Utilities::Conversion::PickAssetPath

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Utilities/Text3DUtilities.h, строка 47 · prototype

```
bool UE::Text3D::Utilities::Conversion::PickAssetPath(const FString & InDefaultPath,FString & OutPickedPath)
```

[Разбор связанной реализации](symbols-0912.md#sym-911438)

Комментарий исходника

```
Pick in which folder the asset object will be saved
```

<a id="sym-912077"></a>

## UE::Text3D::Utilities::Conversion::ConvertToStaticMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Utilities/Text3DUtilities.h, строка 50 · prototype

```
AStaticMeshActor * UE::Text3D::Utilities::Conversion::ConvertToStaticMesh(const UText3DComponent * InComponent)
```

[Разбор связанной реализации](symbols-0912.md#sym-911439)

Комментарий исходника

```
Converts the text component in a static mesh object and spawns a static mesh actor
```

<a id="sym-912078"></a>

## UAssetDefinition_Text3DStyleSet::GetAssetDisplayName

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/AssetTypeActions/AssetDefinition_Text3DStyleSet.cpp, строка 7 · function

```
FText UAssetDefinition_Text3DStyleSet::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_Text3DStyleSet", "Text3D Style Set". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_Text3DStyleSet", "Text3D Style Set")
```

<a id="sym-912079"></a>

## UAssetDefinition_Text3DStyleSet::GetAssetColor

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/AssetTypeActions/AssetDefinition_Text3DStyleSet.cpp, строка 12 · function

```
FLinearColor UAssetDefinition_Text3DStyleSet::GetAssetColor() const
```

AST · строки 12–15

```
14 Возвращает FLinearColor(FColor(128, 255, 128))
```

<a id="sym-912080"></a>

## UAssetDefinition_Text3DStyleSet::GetAssetClass

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/AssetTypeActions/AssetDefinition_Text3DStyleSet.cpp, строка 17 · function

```
TSoftClassPtr<UObject> UAssetDefinition_Text3DStyleSet::GetAssetClass() const
```

Возвращает результат UText3DStyleSet::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает UText3DStyleSet::StaticClass()
```

<a id="sym-912081"></a>

## UAssetDefinition_Text3DStyleSet::GetAssetDisplayName

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/AssetTypeActions/AssetDefinition_Text3DStyleSet.h, строка 16 · prototype

```
FText UAssetDefinition_Text3DStyleSet::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912078)

Комментарий исходника

```
~ Begin UAssetDefinition
```

<a id="sym-912082"></a>

## UAssetDefinition_Text3DStyleSet::GetAssetColor

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/AssetTypeActions/AssetDefinition_Text3DStyleSet.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_Text3DStyleSet::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912079)

<a id="sym-912083"></a>

## UAssetDefinition_Text3DStyleSet::GetAssetClass

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/AssetTypeActions/AssetDefinition_Text3DStyleSet.h, строка 18 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_Text3DStyleSet::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912080)

<a id="sym-912084"></a>

## FText3DEditorFontSelectorCommands::FText3DEditorFontSelectorCommands

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Commands/Text3DEditorFontSelectorCommands.cpp, строка 7 · function

```
FText3DEditorFontSelectorCommands::FText3DEditorFontSelectorCommands()
```

AST · строки 7–13

```
8 Инициализирует — : TCommands<FText3DEditorFontSelectorCommands>(UE_MODULE_NAME , LOCTEXT("FontSelectorCommandDesc", "Text3D Font Selector Commands") , NAME_None , FAppStyle::GetAppStyleSetName())
12 Пустое тело функции.
```

<a id="sym-912085"></a>

## FText3DEditorFontSelectorCommands::RegisterCommands

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Commands/Text3DEditorFontSelectorCommands.cpp, строка 15 · function

```
void FText3DEditorFontSelectorCommands::RegisterCommands()
```

AST · строки 15–34

```
17 Вызывает UI_COMMAND(ShowMonospacedFonts , "Monospaced" , "Filter monospaced fonts" , EUserInterfaceActionType::ToggleButton , FInputChord())
23 Вызывает UI_COMMAND(ShowBoldFonts , "Bold" , "Filter fonts with bold typefaces available" , EUserInterfaceActionType::ToggleButton , FInputChord())
29 Вызывает UI_COMMAND(ShowItalicFonts , "Italic" , "Filter fonts with italic typefaces available" , EUserInterfaceActionType::ToggleButton , FInputChord())
```

<a id="sym-912086"></a>

## FText3DEditorFontSelectorCommands::FText3DEditorFontSelectorCommands

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Commands/Text3DEditorFontSelectorCommands.h, строка 11 · prototype

```
FText3DEditorFontSelectorCommands::FText3DEditorFontSelectorCommands()
```

[Разбор связанной реализации](symbols-0913.md#sym-912084)

<a id="sym-912087"></a>

## FText3DEditorFontSelectorCommands::RegisterCommands

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Commands/Text3DEditorFontSelectorCommands.h, строка 14 · prototype

```
void FText3DEditorFontSelectorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0913.md#sym-912085)

Комментарий исходника

```
~ Begin TCommands
```

<a id="sym-912088"></a>

## UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::MakeInstance

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorCharacterPropertyTypeCustomization.cpp, строка 20 · function

```
TSharedRef<IPropertyTypeCustomization> UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::MakeInstance()
```

AST · строки 20–23

```
22 Возвращает MakeShared<FText3DEditorCharacterPropertyTypeCustomization>()
```

<a id="sym-912089"></a>

## UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorCharacterPropertyTypeCustomization.cpp, строка 25 · function

```
void UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InUtils)
```

AST · строки 25–139

```
27 Объявляет — TArray<UObject*> Objects;
28 Вызывает InPropertyHandle->GetOuterObjects(Objects)
29 Если (Objects.Num() != 1)
31   Завершает вызов без значения
34 Объявляет — UText3DCharacterExtensionBase* CharacterExtension = Cast<UText3DCharacterExtensionBase>(Objects[0]);
35 Если (!CharacterExtension)
37   Завершает вызов без значения
40 Записывает в PropertyUtilitiesWeak значение InUtils.GetPropertyUtilities().ToWeakPtr()
41 Записывает в CharacterExtensionWeak значение CharacterExtension
42 Записывает в CharacterPropertyHandleWeak значение InPropertyHandle
44 Вызывает InPropertyHandle->SetOnPropertyResetToDefault(FSimpleDelegate::CreateSPLambda(this, [this]() { if (const TSharedPtr<IPropertyHandle> PropertyHandle = CharacterPropertyHandleWeak.Pin()) { PropertyHandle->SetValue(0); OnTextCharacterChanged(); if (const TSharedPtr<IPropertyUtilities> Utilities = PropertyUtilitiesWeak.Pin()) { Utilities->RequestForceRefresh(); } } }))
57 Вызывает OnTextCharacterChanged()
59 Если (UText3DComponent* Text3DComponent = CharacterExtension->GetText3DComponent())
61   Вызывает Text3DComponent->OnTextPostUpdate().AddSPLambda(this, [this](UText3DComponent* InComponent, EText3DRendererFlags InFlags) { if (EnumHasAnyFlags(InFlags, EText3DRendererFlags::Geometry)) { const TOptional<uint16> MaxIndex = GetCharacterLastIndex(); if (ActiveIndex > MaxIndex.Get(0)) { OnTextCharacterChanged(); if (const TSharedPtr<IPropertyHandle> ParentProperty = CharacterPropertyHandleWeak.Pin()) { ParentProperty->RequestRebuildChildren(); } } } })
79 Операция — InHeaderRow .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ InPropertyHandle->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(5.f, 0.f) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FText3DEditorCharacterPropertyTypeCustomization::GetCharacterText) ] ] .ValueContent() [ SNew(SSpinBox<uint16>) .MinValue(0) .MaxValue(this, &FText3DEditorCharacterPropertyTypeCustomization::GetCharacterLastIndex) .Delta(1) .EnableSlider(true) .PreventThrottling(true) .Font(IDetailLayoutBuilder::GetDetailFont()) .Value_Lambda([this]() { return ActiveIndex; }) .OnValueChanged_Lambda([this](int32 InNewValue) { ActiveIndex = InNewValue; }) .OnValueCommitted_Lambda([this](int32 InNewValue, ETextCommit::Type InType) { if (UText3DCharacterExtensionBase* Extension = CharacterExtensionWeak.Get()) { if (InType != ETextCommit::Type::OnCleared) { ActiveIndex = InNewValue; Extension->TextCharacterIndex = ActiveIndex; if (const TSharedPtr<IPropertyUtilities> Utilities = PropertyUtilitiesWeak.Pin()) { Utilities->RequestForceRefresh(); } } else { ActiveIndex = Extension->TextCharacterIndex; } } }) ]
```

<a id="sym-912090"></a>

## UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::CustomizeHeader::__anona57e29f60102

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorCharacterPropertyTypeCustomization.cpp, строка 45 · function

```
UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::CustomizeHeader::__anona57e29f60102()
```

Лямбда AST · строки 45–55

```
44 Захват лямбды — [this]
46 Если (const TSharedPtr<IPropertyHandle> PropertyHandle = CharacterPropertyHandleWeak.Pin())
48   Вызывает PropertyHandle->SetValue(0)
49   Вызывает OnTextCharacterChanged()
50   Если (const TSharedPtr<IPropertyUtilities> Utilities = PropertyUtilitiesWeak.Pin())
52     Вызывает Utilities->RequestForceRefresh()
```

<a id="sym-912091"></a>

## UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::CustomizeHeader::__anona57e29f60202

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorCharacterPropertyTypeCustomization.cpp, строка 62 · function

```
UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::CustomizeHeader::__anona57e29f60202(UText3DComponent* InComponent, EText3DRendererFlags InFlags)
```

Лямбда AST · строки 62–76

```
61 Захват лямбды — [this]
63 Если (EnumHasAnyFlags(InFlags, EText3DRendererFlags::Geometry))
65   Объявляет — const TOptional<uint16> MaxIndex = GetCharacterLastIndex();
66   Если (ActiveIndex > MaxIndex.Get(0))
68     Вызывает OnTextCharacterChanged()
70     Если (const TSharedPtr<IPropertyHandle> ParentProperty = CharacterPropertyHandleWeak.Pin())
72       Вызывает ParentProperty->RequestRebuildChildren()
```

<a id="sym-912092"></a>

## UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::CustomizeHeader::__anona57e29f60302

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorCharacterPropertyTypeCustomization.cpp, строка 111 · function

```
UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::CustomizeHeader::__anona57e29f60302()
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — [this]
112 Возвращает ActiveIndex
```

<a id="sym-912093"></a>

## UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::CustomizeHeader::__anona57e29f60402

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorCharacterPropertyTypeCustomization.cpp, строка 115 · function

```
UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::CustomizeHeader::__anona57e29f60402(int32 InNewValue)
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — [this]
116 Записывает в ActiveIndex значение InNewValue
```

<a id="sym-912094"></a>

## UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::CustomizeHeader::__anona57e29f60502

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorCharacterPropertyTypeCustomization.cpp, строка 119 · function

```
UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::CustomizeHeader::__anona57e29f60502(int32 InNewValue, ETextCommit::Type InType)
```

Лямбда AST · строки 119–137

```
118 Захват лямбды — [this]
120 Если (UText3DCharacterExtensionBase* Extension = CharacterExtensionWeak.Get())
122   Если (InType != ETextCommit::Type::OnCleared)
124     Записывает в ActiveIndex значение InNewValue
125     Записывает в Extension->TextCharacterIndex значение ActiveIndex
127     Если (const TSharedPtr<IPropertyUtilities> Utilities = PropertyUtilitiesWeak.Pin())
129       Вызывает Utilities->RequestForceRefresh()
132   Иначе
134     Записывает в ActiveIndex значение Extension->TextCharacterIndex
```

<a id="sym-912095"></a>

## UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorCharacterPropertyTypeCustomization.cpp, строка 141 · function

```
void UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InUtils)
```

AST · строки 141–178

```
143 Если (const UText3DCharacterExtensionBase* Extension = CharacterExtensionWeak.Get())
145   Если (UText3DCharacterBase* Character = Extension->GetCharacter(Extension->TextCharacterIndex))
147     Перебор — for (const FProperty* Property : TFieldRange<FProperty>(Character->GetClass()))
149       Если (!Property || !Property->HasAnyPropertyFlags(CPF_Edit))
151         Переходит к следующей итерации — continue;
154       Объявляет — FAddPropertyParams AddParams;
155       Вызывает AddParams.CreateCategoryNodes(false)
156       Вызывает AddParams.HideRootObjectNode(true)
158       Если (const IDetailPropertyRow* Row = InChildBuilder.AddExternalObjectProperty({Character}, Property->GetFName(), AddParams))
160         Если (const TSharedPtr<IPropertyHandle> RowHandle = Row->GetPropertyHandle())
163           Вызывает RowHandle->SetOnPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateSPLambda(this, [this](const FPropertyChangedEvent& InEvent) { if (InEvent.ChangeType != EPropertyChangeType::Interactive) { if (const TSharedPtr<IPropertyHandle> ParentProperty = CharacterPropertyHandleWeak.Pin()) { ParentProperty->RequestRebuildChildren(); } } }))
```

<a id="sym-912096"></a>

## UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::CustomizeChildren::__anona57e29f60602

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorCharacterPropertyTypeCustomization.cpp, строка 164 · function

```
UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::CustomizeChildren::__anona57e29f60602(const FPropertyChangedEvent& InEvent)
```

Лямбда AST · строки 164–172

```
163 Захват лямбды — [this]
165 Если (InEvent.ChangeType != EPropertyChangeType::Interactive)
167   Если (const TSharedPtr<IPropertyHandle> ParentProperty = CharacterPropertyHandleWeak.Pin())
169     Вызывает ParentProperty->RequestRebuildChildren()
```

<a id="sym-912097"></a>

## UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::GetCharacterText

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorCharacterPropertyTypeCustomization.cpp, строка 180 · function

```
FText UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::GetCharacterText() const
```

AST · строки 180–191

```
182 Если (const UText3DCharacterExtensionBase* Extension = CharacterExtensionWeak.Get())
184   Возвращает FText::Format( LOCTEXT("CharacterCount", "Total: {0}") , FText::AsNumber(Extension->GetCharacterCount()) )
190 Возвращает FText::GetEmpty()
```

<a id="sym-912098"></a>

## UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::GetCharacterLastIndex

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorCharacterPropertyTypeCustomization.cpp, строка 193 · function

```
TOptional<uint16> UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::GetCharacterLastIndex() const
```

AST · строки 193–201

```
195 Если (const UText3DCharacterExtensionBase* Extension = CharacterExtensionWeak.Get())
197   Возвращает FMath::Max(0, Extension->GetCharacterCount() - 1)
200 Возвращает 0
```

<a id="sym-912099"></a>

## UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::OnTextCharacterChanged

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorCharacterPropertyTypeCustomization.cpp, строка 203 · function

```
void UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::OnTextCharacterChanged()
```

AST · строки 203–210

```
205 Если (UText3DCharacterExtensionBase* Extension = CharacterExtensionWeak.Get())
207   Записывает в ActiveIndex значение FMath::Clamp(Extension->TextCharacterIndex, 0, GetCharacterLastIndex().Get(0))
208   Записывает в Extension->TextCharacterIndex значение ActiveIndex
```

<a id="sym-912100"></a>

## UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeIdentifier::IsPropertyTypeCustomized

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorCharacterPropertyTypeCustomization.h, строка 24 · function

```
bool UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeIdentifier::IsPropertyTypeCustomized(const IPropertyHandle & InPropertyHandle) const
```

AST · строки 24–27

```
26 Возвращает InPropertyHandle.HasMetaData(TEXT("TextCharacterSelector"))
```

<a id="sym-912101"></a>

## UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::MakeInstance

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorCharacterPropertyTypeCustomization.h, строка 35 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0913.md#sym-912088)

<a id="sym-912102"></a>

## UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorCharacterPropertyTypeCustomization.h, строка 38 · prototype

```
void UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InUtils)
```

[Разбор связанной реализации](symbols-0913.md#sym-912089)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-912103"></a>

## UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorCharacterPropertyTypeCustomization.h, строка 42 · prototype

```
void UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InUtils)
```

[Разбор связанной реализации](symbols-0913.md#sym-912095)

<a id="sym-912104"></a>

## UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::GetCharacterText

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorCharacterPropertyTypeCustomization.h, строка 48 · prototype

```
FText UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::GetCharacterText() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912097)

<a id="sym-912105"></a>

## UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::GetCharacterLastIndex

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorCharacterPropertyTypeCustomization.h, строка 49 · prototype

```
TOptional<uint16> UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::GetCharacterLastIndex() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912098)

<a id="sym-912106"></a>

## UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::OnTextCharacterChanged

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorCharacterPropertyTypeCustomization.h, строка 50 · prototype

```
void UE::Text3DEditor::Customization::FText3DEditorCharacterPropertyTypeCustomization::OnTextCharacterChanged()
```

[Разбор связанной реализации](symbols-0913.md#sym-912099)

<a id="sym-912107"></a>

## FText3DEditorFontPropertyTypeCustomization::MakeInstance

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorFontPropertyTypeCustomization.cpp, строка 20 · function

```
TSharedRef<IPropertyTypeCustomization> FText3DEditorFontPropertyTypeCustomization::MakeInstance()
```

AST · строки 20–23

```
22 Возвращает MakeShared<FText3DEditorFontPropertyTypeCustomization>()
```

<a id="sym-912108"></a>

## FText3DEditorFontPropertyTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorFontPropertyTypeCustomization.cpp, строка 25 · function

```
void FText3DEditorFontPropertyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InUtils)
```

AST · строки 25–39

```
29 Записывает в FontPropertyHandle значение InPropertyHandle
31 Операция — InHeaderRow.NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SText3DEditorFontSelector, InPropertyHandle) ]
```

<a id="sym-912109"></a>

## FText3DEditorFontPropertyTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorFontPropertyTypeCustomization.cpp, строка 41 · function

```
void FText3DEditorFontPropertyTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InUtils)
```

AST · строки 41–44

```
43 Пустое тело функции.
```

<a id="sym-912110"></a>

## FText3DEditorFontPropertyTypeIdentifier::IsPropertyTypeCustomized

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorFontPropertyTypeCustomization.h, строка 20 · function

```
bool FText3DEditorFontPropertyTypeIdentifier::IsPropertyTypeCustomized(const IPropertyHandle & InPropertyHandle) const
```

AST · строки 20–23

```
22 Возвращает InPropertyHandle.HasMetaData(TEXT("AdvancedFontPicker"))
```

<a id="sym-912111"></a>

## FText3DEditorFontPropertyTypeCustomization::MakeInstance

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorFontPropertyTypeCustomization.h, строка 31 · prototype

```
TSharedRef<IPropertyTypeCustomization> FText3DEditorFontPropertyTypeCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0913.md#sym-912107)

<a id="sym-912112"></a>

## FText3DEditorFontPropertyTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorFontPropertyTypeCustomization.h, строка 34 · prototype

```
void FText3DEditorFontPropertyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InUtils)
```

[Разбор связанной реализации](symbols-0913.md#sym-912108)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-912113"></a>

## FText3DEditorFontPropertyTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorFontPropertyTypeCustomization.h, строка 38 · prototype

```
void FText3DEditorFontPropertyTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InUtils)
```

[Разбор связанной реализации](symbols-0913.md#sym-912109)

<a id="sym-912114"></a>

## FText3DEditorHorizontalPropertyTypeCustomization::MakeInstance

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorHorizontalPropertyTypeCustomization.cpp, строка 8 · function

```
TSharedRef<IPropertyTypeCustomization> FText3DEditorHorizontalPropertyTypeCustomization::MakeInstance()
```

AST · строки 8–11

```
10 Возвращает MakeShared<FText3DEditorHorizontalPropertyTypeCustomization>()
```

<a id="sym-912115"></a>

## FText3DEditorHorizontalPropertyTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorHorizontalPropertyTypeCustomization.cpp, строка 13 · function

```
void FText3DEditorHorizontalPropertyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InRow,IPropertyTypeCustomizationUtils & InUtils)
```

AST · строки 13–23

```
15 Операция — InRow.NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SText3DEditorHorizontalAlignment, InPropertyHandle) ]
```

<a id="sym-912116"></a>

## FText3DEditorHorizontalPropertyTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorHorizontalPropertyTypeCustomization.cpp, строка 25 · function

```
void FText3DEditorHorizontalPropertyTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InBuilder,IPropertyTypeCustomizationUtils & InUtils)
```

AST · строки 25–28

```
26 Пустое тело функции.
```

<a id="sym-912117"></a>

## FText3DEditorHorizontalPropertyTypeIdentifier::IsPropertyTypeCustomized

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorHorizontalPropertyTypeCustomization.h, строка 18 · function

```
bool FText3DEditorHorizontalPropertyTypeIdentifier::IsPropertyTypeCustomized(const IPropertyHandle & InPropertyHandle) const
```

AST · строки 18–21

```
20 Возвращает InPropertyHandle.HasMetaData(TEXT("CustomAlignmentWidget"))
```

<a id="sym-912118"></a>

## FText3DEditorHorizontalPropertyTypeCustomization::MakeInstance

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorHorizontalPropertyTypeCustomization.h, строка 29 · prototype

```
TSharedRef<IPropertyTypeCustomization> FText3DEditorHorizontalPropertyTypeCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0913.md#sym-912114)

<a id="sym-912119"></a>

## FText3DEditorHorizontalPropertyTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorHorizontalPropertyTypeCustomization.h, строка 32 · prototype

```
void FText3DEditorHorizontalPropertyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InRow,IPropertyTypeCustomizationUtils & InUtils)
```

[Разбор связанной реализации](symbols-0913.md#sym-912115)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization interface
```

<a id="sym-912120"></a>

## FText3DEditorHorizontalPropertyTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorHorizontalPropertyTypeCustomization.h, строка 33 · prototype

```
void FText3DEditorHorizontalPropertyTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InBuilder,IPropertyTypeCustomizationUtils & InUtils)
```

[Разбор связанной реализации](symbols-0913.md#sym-912116)

<a id="sym-912121"></a>

## UE::Text3DEditor::Customization::FText3DEditorTextComponentDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorTextComponentDetailCustomization.cpp, строка 17 · function

```
void UE::Text3DEditor::Customization::FText3DEditorTextComponentDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 17–178

```
19 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
20 Объявляет — const FName ComponentClassName = UText3DComponent::StaticClass()->GetFName();
22 Объявляет — const TArray<FName> CategoryNames = { TEXT("Text"), TEXT("Token"), TEXT("Style"), TEXT("Character"), TEXT("Layout"), TEXT("LayoutEffects"), TEXT("Geometry"), TEXT("Material"), TEXT("Rendering"), TEXT("Utilities") };
36 Объявляет — int32 SortOrder = 1100;
37 Перебор — for (FName CategoryName : CategoryNames)
39   Вызывает InDetailBuilder.EditCategory(CategoryName).SetSortOrder(SortOrder)
40   Обновляет SortOrder операцией += с 100
43 Объявляет — static bool bSectionInitialized = false;
44 Если (!bSectionInitialized)
46   Записывает в bSectionInitialized значение true
48   Объявляет — const FName GeometrySectionName = TEXT("Geometry");
49   Объявляет — const TSharedRef<FPropertySection> GeometrySection = PropertyModule.FindOrCreateSection(ComponentClassName, GeometrySectionName, FText::FromName(GeometrySectionName));
50   Вызывает GeometrySection->AddCategory(TEXT("Geometry"))
52   Объявляет — const FName LayoutSectionName = TEXT("Layout");
53   Объявляет — const TSharedRef<FPropertySection> LayoutSection = PropertyModule.FindOrCreateSection(ComponentClassName, LayoutSectionName, FText::FromName(LayoutSectionName));
54   Вызывает LayoutSection->AddCategory(TEXT("Layout"))
55   Вызывает LayoutSection->AddCategory(TEXT("LayoutEffects"))
56   Вызывает LayoutSection->AddCategory(TEXT("Character"))
58   Объявляет — const FName RenderingSectionName = TEXT("Rendering");
59   Объявляет — const TSharedRef<FPropertySection> RenderingSection = PropertyModule.FindOrCreateSection(ComponentClassName, RenderingSectionName, FText::FromName(RenderingSectionName));
60   Вызывает RenderingSection->AddCategory(TEXT("Rendering"))
62   Объявляет — const FName TextSectionName = TEXT("Text");
63   Объявляет — const TSharedRef<FPropertySection> TextSection = PropertyModule.FindOrCreateSection(ComponentClassName, TextSectionName, FText::FromName(TextSectionName));
64   Вызывает TextSection->AddCategory(TEXT("Text"))
65   Вызывает TextSection->AddCategory(TEXT("Token"))
67   Объявляет — const FName StyleSectionName = TEXT("Style");
68   Объявляет — const TSharedRef<FPropertySection> MaterialSection = PropertyModule.FindOrCreateSection(ComponentClassName, StyleSectionName, FText::FromName(StyleSectionName));
69   Вызывает MaterialSection->AddCategory(TEXT("Style"))
70   Вызывает MaterialSection->AddCategory(TEXT("Material"))
72   Объявляет — const FName EffectSectionName = TEXT("Effects");
73   Объявляет — const TSharedRef<FPropertySection> EffectsSection = PropertyModule.FindOrCreateSection(ComponentClassName, EffectSectionName, FText::FromName(EffectSectionName));
74   Вызывает EffectsSection->AddCategory(TEXT("LayoutEffects"))
76   Объявляет — const FName UtilitiesSectionName = TEXT("Utilities");
77   Объявляет — const TSharedRef<FPropertySection> UtilitiesSection = PropertyModule.FindOrCreateSection(ComponentClassName, UtilitiesSectionName, FText::FromName(UtilitiesSectionName));
80 Объявляет — TArray<TWeakObjectPtr<UText3DComponent>> TextComponentsWeak = InDetailBuilder.GetObjectsOfTypeBeingCustomized<UText3DComponent>();
83 Объявляет — TMap<FName, FName> FunctionToCategory;
85 Объявляет — auto AddUFunction = [this, &FunctionToCategory](UObject* InContext, UFunction* InFunction) { // Only CallInEditor function with 0 parameters if (InFunction && !InFunction->HasMetaData(TEXT("DeprecatedFunction")) && InFunction->HasMetaData("CallInEditor") && InFunction->NumParms == 0) { const FName FunctionName = InFunction->GetFName(); TArray<FObjectFunction>& ObjectFunctions = NamedObjectFunctions.FindOrAdd(FunctionName); ObjectFunctions.Add( { .Owner = InContext, .Function = InFunction } ); FunctionToCategory.Add(FunctionName, FName(InFunction->GetMetaData(TEXT("Category")))); } };
105 Перебор — for (const TWeakObjectPtr<UText3DComponent>& TextComponentWeak : TextComponentsWeak)
107   Объявляет — UText3DComponent* TextComponent = TextComponentWeak.Get();
109   Если (!TextComponent)
111     Переходит к следующей итерации — continue;
115   Перебор — for (UFunction* Function : TFieldRange<UFunction>(TextComponent->GetClass(), EFieldIteratorFlags::ExcludeSuper))
117     Вызывает AddUFunction(TextComponent, Function)
121   Если (UText3DRendererBase* Renderer = TextComponent->GetTextRenderer())
123     Перебор — for (UFunction* Function : TFieldRange<UFunction>(Renderer->GetClass(), EFieldIteratorFlags::ExcludeSuper))
125       Вызывает AddUFunction(Renderer, Function)
130 Если (!FunctionToCategory.IsEmpty())
132   Объявляет — TMap<FName, const TSharedPtr<SVerticalBox>> FunctionToWidget;
135   Перебор — for (const TPair<FName, FName>& FunctionToCategoryPair : FunctionToCategory)
137     Объявляет — const FName FunctionsCategoryName = FunctionToCategoryPair.Value;
139     Объявляет — IDetailCategoryBuilder& FunctionsCategory = InDetailBuilder.EditCategory(FunctionsCategoryName, FText::FromName(FunctionsCategoryName), ECategoryPriority::Uncommon);
142     Если (!FunctionsCategoryName.ToString().Contains(TEXT("|")))
144       Объявляет — const TSharedRef<FPropertySection> FunctionsSection = PropertyModule.FindOrCreateSection(ComponentClassName, FunctionsCategoryName, FText::FromName(FunctionsCategoryName));
145       Вызывает FunctionsSection->AddCategory(FunctionsCategoryName)
148     Объявляет — const TSharedPtr<SVerticalBox> FunctionsWidget = SNew(SVerticalBox);
150     Операция — FunctionsCategory.AddCustomRow(FText::GetEmpty()) .WholeRowContent() .HAlign(HAlign_Left) [ FunctionsWidget.ToSharedRef() ]
157     Вызывает FunctionToWidget.Add(FunctionToCategoryPair.Key, FunctionsWidget)
160   Перебор — for (const TPair<FName, const TSharedPtr<SVerticalBox>>& FunctionNameToWidget : FunctionToWidget)
162     Объявляет — const FText ButtonLabel = FText::FromString(FName::NameToDisplayString(FunctionNameToWidget.Key.ToString(), /** IsBool */false));
164     Объявляет — const TSharedPtr<SVerticalBox>& FunctionsWidget = FunctionNameToWidget.Value;
166     Операция — FunctionsWidget->AddSlot() .Padding(0.f, 3.f) .AutoHeight() [ SNew(SButton) .Text(ButtonLabel) .HAlign(HAlign_Center) .VAlign(VAlign_Fill) .OnClicked(this, &FText3DEditorTextComponentDetailCustomization::OnFunctionButtonClicked, FunctionNameToWidget.Key) ]
```

<a id="sym-912122"></a>

## UE::Text3DEditor::Customization::FText3DEditorTextComponentDetailCustomization::CustomizeDetails::__anon038a580d0102

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorTextComponentDetailCustomization.cpp, строка 86 · function

```
UE::Text3DEditor::Customization::FText3DEditorTextComponentDetailCustomization::CustomizeDetails::__anon038a580d0102(UObject* InContext, UFunction* InFunction)
```

Лямбда AST · строки 86–103

```
85 Захват лямбды — [this, &FunctionToCategory]
88 Если (InFunction && !InFunction->HasMetaData(TEXT("DeprecatedFunction")) && InFunction->HasMetaData("CallInEditor") && InFunction->NumParms == 0)
93   Объявляет — const FName FunctionName = InFunction->GetFName();
94   Объявляет — TArray<FObjectFunction>& ObjectFunctions = NamedObjectFunctions.FindOrAdd(FunctionName);
95   Вызывает ObjectFunctions.Add( { .Owner = InContext, .Function = InFunction } )
101   Вызывает FunctionToCategory.Add(FunctionName, FName(InFunction->GetMetaData(TEXT("Category"))))
```

<a id="sym-912123"></a>

## UE::Text3DEditor::Customization::FText3DEditorTextComponentDetailCustomization::OnFunctionButtonClicked

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorTextComponentDetailCustomization.cpp, строка 180 · function

```
FReply UE::Text3DEditor::Customization::FText3DEditorTextComponentDetailCustomization::OnFunctionButtonClicked(FName InFunctionName)
```

AST · строки 180–199

```
182 Если (TArray<FObjectFunction> const* ObjectFunctions = NamedObjectFunctions.Find(InFunctionName))
184   Перебор — for (const FObjectFunction& ObjectFunction : *ObjectFunctions)
186     Объявляет — UObject* Object = ObjectFunction.Owner.Get();
187     Объявляет — UFunction* Function = ObjectFunction.Function.Get();
189     Если (!Object || !Function)
191       Переходит к следующей итерации — continue;
194     Вызывает Object->ProcessEvent(Function, nullptr)
198 Возвращает FReply::Handled()
```

<a id="sym-912124"></a>

## UE::Text3DEditor::Customization::FText3DEditorTextComponentDetailCustomization::MakeInstance

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorTextComponentDetailCustomization.h, строка 22 · function

```
TSharedRef<IDetailCustomization> UE::Text3DEditor::Customization::FText3DEditorTextComponentDetailCustomization::MakeInstance()
```

AST · строки 22–25

```
24 Возвращает MakeShared<FText3DEditorTextComponentDetailCustomization>()
```

<a id="sym-912125"></a>

## UE::Text3DEditor::Customization::FText3DEditorTextComponentDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorTextComponentDetailCustomization.h, строка 28 · prototype

```
void UE::Text3DEditor::Customization::FText3DEditorTextComponentDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0913.md#sym-912121)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-912126"></a>

## UE::Text3DEditor::Customization::FText3DEditorTextComponentDetailCustomization::OnFunctionButtonClicked

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorTextComponentDetailCustomization.h, строка 39 · prototype

```
FReply UE::Text3DEditor::Customization::FText3DEditorTextComponentDetailCustomization::OnFunctionButtonClicked(FName InFunctionName)
```

[Разбор связанной реализации](symbols-0913.md#sym-912123)

Комментарий исходника

```
Execute ufunction with that name on selected objects
```

<a id="sym-912127"></a>

## FText3DEditorVerticalPropertyTypeCustomization::MakeInstance

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorVerticalPropertyTypeCustomization.cpp, строка 8 · function

```
TSharedRef<IPropertyTypeCustomization> FText3DEditorVerticalPropertyTypeCustomization::MakeInstance()
```

AST · строки 8–11

```
10 Возвращает MakeShared<FText3DEditorVerticalPropertyTypeCustomization>()
```

<a id="sym-912128"></a>

## FText3DEditorVerticalPropertyTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorVerticalPropertyTypeCustomization.cpp, строка 13 · function

```
void FText3DEditorVerticalPropertyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InRow,IPropertyTypeCustomizationUtils & InUtils)
```

AST · строки 13–23

```
15 Операция — InRow.NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SText3DEditorVerticalAlignment, InPropertyHandle) ]
```

<a id="sym-912129"></a>

## FText3DEditorVerticalPropertyTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorVerticalPropertyTypeCustomization.cpp, строка 25 · function

```
void FText3DEditorVerticalPropertyTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InBuilder,IPropertyTypeCustomizationUtils & InUtils)
```

AST · строки 25–28

```
26 Пустое тело функции.
```

<a id="sym-912130"></a>

## FText3DEditorVerticalPropertyTypeIdentifier::IsPropertyTypeCustomized

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorVerticalPropertyTypeCustomization.h, строка 18 · function

```
bool FText3DEditorVerticalPropertyTypeIdentifier::IsPropertyTypeCustomized(const IPropertyHandle & InPropertyHandle) const
```

AST · строки 18–21

```
20 Возвращает InPropertyHandle.HasMetaData(TEXT("CustomAlignmentWidget"))
```

<a id="sym-912131"></a>

## FText3DEditorVerticalPropertyTypeCustomization::MakeInstance

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorVerticalPropertyTypeCustomization.h, строка 29 · prototype

```
TSharedRef<IPropertyTypeCustomization> FText3DEditorVerticalPropertyTypeCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0913.md#sym-912127)

<a id="sym-912132"></a>

## FText3DEditorVerticalPropertyTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorVerticalPropertyTypeCustomization.h, строка 32 · prototype

```
void FText3DEditorVerticalPropertyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InRow,IPropertyTypeCustomizationUtils & InUtils)
```

[Разбор связанной реализации](symbols-0913.md#sym-912128)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization interface
```

<a id="sym-912133"></a>

## FText3DEditorVerticalPropertyTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Customizations/Text3DEditorVerticalPropertyTypeCustomization.h, строка 33 · prototype

```
void FText3DEditorVerticalPropertyTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InBuilder,IPropertyTypeCustomizationUtils & InUtils)
```

[Разбор связанной реализации](symbols-0913.md#sym-912129)

<a id="sym-912134"></a>

## UText3DEditorActorFactory::UText3DEditorActorFactory

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Factories/Text3DEditorActorFactory.cpp, строка 8 · function

```
UText3DEditorActorFactory::UText3DEditorActorFactory()
```

AST · строки 8–14

```
10 Записывает в DisplayName значение LOCTEXT("Text3D", "Text 3D")
11 Записывает в NewActorClass значение AText3DActor::StaticClass()
12 Записывает в SpawnPositionOffset значение FVector(0, 0, 0)
13 Записывает в bUseSurfaceOrientation значение false
```

<a id="sym-912135"></a>

## UText3DEditorActorFactory::UText3DEditorActorFactory

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Factories/Text3DEditorActorFactory.h, строка 14 · prototype

```
UText3DEditorActorFactory::UText3DEditorActorFactory()
```

[Разбор связанной реализации](symbols-0913.md#sym-912134)

<a id="sym-912136"></a>

## UText3DEditorStyleSetFactory::UText3DEditorStyleSetFactory

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Factories/Text3DEditorStyleSetFactory.cpp, строка 7 · function

```
UText3DEditorStyleSetFactory::UText3DEditorStyleSetFactory()
```

AST · строки 7–13

```
9 Записывает в SupportedClass значение UText3DStyleSet::StaticClass()
10 Записывает в bCreateNew значение true
11 Записывает в bEditorImport значение false
12 Записывает в bEditAfterNew значение true
```

<a id="sym-912137"></a>

## UText3DEditorStyleSetFactory::FactoryCreateNew

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Factories/Text3DEditorStyleSetFactory.cpp, строка 15 · function

```
UObject * UText3DEditorStyleSetFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

AST · строки 15–23

```
17 Если (!ensure(SupportedClass == InClass))
19   Возвращает nullptr
22 Возвращает NewObject<UText3DStyleSet>(InParent, InName, InFlags)
```

<a id="sym-912138"></a>

## UText3DEditorStyleSetFactory::UText3DEditorStyleSetFactory

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Factories/Text3DEditorStyleSetFactory.h, строка 14 · prototype

```
UText3DEditorStyleSetFactory::UText3DEditorStyleSetFactory()
```

[Разбор связанной реализации](symbols-0913.md#sym-912136)

<a id="sym-912139"></a>

## UText3DEditorStyleSetFactory::FactoryCreateNew

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Factories/Text3DEditorStyleSetFactory.h, строка 17 · prototype

```
UObject * UText3DEditorStyleSetFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

[Разбор связанной реализации](symbols-0913.md#sym-912137)

Комментарий исходника

```
~ Begin UFactory
```

<a id="sym-912140"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Logs/Text3DEditorLogs.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogText3DEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-912141"></a>

## UE::Text3D::Private::Fonts::GetSystemFontInfo

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Platforms/Linux/LinuxSystemFontLoading.cpp, строка 9 · function

```
void UE::Text3D::Private::Fonts::GetSystemFontInfo(TMap<FString,FText3DFontFamily> & OutFontsInfo)
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-912142"></a>

## UE::Text3D::Private::Fonts::ListAvailableFontFiles

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Platforms/Linux/LinuxSystemFontLoading.cpp, строка 13 · function

```
void UE::Text3D::Private::Fonts::ListAvailableFontFiles()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-912143"></a>

## UE::Text3D::Private::Fonts::GetSystemFontInfo

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Platforms/Linux/LinuxSystemFontLoading.h, строка 13 · prototype

```
void UE::Text3D::Private::Fonts::GetSystemFontInfo(TMap<FString,FText3DFontFamily> & OutFontsInfo)
```

[Разбор связанной реализации](symbols-0913.md#sym-912141)

<a id="sym-912144"></a>

## UE::Text3D::Private::Fonts::ListAvailableFontFiles

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Platforms/Linux/LinuxSystemFontLoading.h, строка 14 · prototype

```
void UE::Text3D::Private::Fonts::ListAvailableFontFiles()
```

[Разбор связанной реализации](symbols-0913.md#sym-912142)

<a id="sym-912145"></a>

## UE::Text3D::Private::Fonts::GetSystemFontInfo

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Platforms/Mac/MacSystemFontLoading.cpp, строка 14 · function

```
void UE::Text3D::Private::Fonts::GetSystemFontInfo(TMap<FString,FText3DFontFamily> & OutFontsInfo)
```

AST · строки 14–88

```
17 Объявляет — static CTFontCollectionRef Collection = nullptr;
18 Если (!Collection)
20   Записывает в Collection значение CTFontCollectionCreateFromAvailableFonts(nullptr)
23 Объявляет — CFArrayRef FontDescriptors = CTFontCollectionCreateMatchingFontDescriptors(Collection);
24 Объявляет — CFIndex FontsCount = CFArrayGetCount(FontDescriptors);
25 Цикл — for (CFIndex CurrentFontIndex = 0; CurrentFontIndex < FontsCount; CurrentFontIndex++)
27   Объявляет — CTFontDescriptorRef FontDescriptorRef = (CTFontDescriptorRef) CFArrayGetValueAtIndex(FontDescriptors, CurrentFontIndex);
29   Объявляет — FString FontPath;
30   Если (NSURL* URLAttribute = (NSURL*) CTFontDescriptorCopyAttribute(FontDescriptorRef, kCTFontURLAttribute))
32     Если (NSString* URLString = URLAttribute.absoluteString)
34       Записывает в FontPath значение FString(URLString.UTF8String)
37     Вызывает CFRelease(URLAttribute)
40   Если (FontPath.IsEmpty())
42     Переходит к следующей итерации — continue;
45   Объявляет — FString FontFaceName;
46   Если (NSString* FontFaceNameAttribute = (NSString*) CTFontDescriptorCopyAttribute(FontDescriptorRef, kCTFontStyleNameAttribute))
48     Записывает в FontFaceName значение FString(FontFaceNameAttribute.UTF8String)
49     Вызывает CFRelease(FontFaceNameAttribute)
51   Иначе
53     Переходит к следующей итерации — continue;
56   Объявляет — FString FontFamilyName;
57   Если (NSString* FontFamilyNameAttribute = (NSString*) CTFontDescriptorCopyAttribute(FontDescriptorRef, kCTFontFamilyNameAttribute))
59     Записывает в FontFamilyName значение FString(FontFamilyNameAttribute.UTF8String)
60     Вызывает CFRelease(FontFamilyNameAttribute)
62   Иначе
64     Переходит к следующей итерации — continue;
67   Вызывает FontFaceName.RemoveFromStart(FontFamilyName)
68   Вызывает FontFaceName.RemoveFromStart(TEXT(" "))
70   Если (FontFaceName.IsEmpty())
72     Записывает в FontFaceName значение TEXT("Regular")
76   Вызывает FontPath.RemoveFromStart("file://")
77   Вызывает FontPath.ReplaceInline(TEXT("%20"), TEXT(" "))
79   Если (FPaths::FileExists(FontPath))
81     Объявляет — FText3DFontFamily& FontRetrieveParams = OutFontsInfo.FindOrAdd(FontFamilyName);
82     Записывает в FontRetrieveParams.FontFamilyName значение FontFamilyName
83     Вызывает FontRetrieveParams.AddFontFace(FontFaceName, FontPath)
87 Вызывает CFRelease(FontDescriptors)
```

<a id="sym-912146"></a>

## UE::Text3D::Private::Fonts::ListAvailableFontFiles

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Platforms/Mac/MacSystemFontLoading.cpp, строка 90 · function

```
void UE::Text3D::Private::Fonts::ListAvailableFontFiles()
```

AST · строки 90–113

```
92 Объявляет — TMap<FString, FText3DFontFamily> FontsInfoMap;
93 Вызывает GetSystemFontInfo(FontsInfoMap)
95 Если (FontsInfoMap.IsEmpty())
97   Завершает вызов без значения
100 Вызывает UE_LOGF(LogText3DEditor, Log, "Font Manager Subsystem: listing system fonts and their typefaces:")
101 Перебор — for (const TPair<FString, FText3DFontFamily>& FontsInfoPair : FontsInfoMap)
103   Объявляет — const FText3DFontFamily& FontParameters = FontsInfoPair.Value;
104   Вызывает UE_LOGF(LogText3DEditor, Log, "== Font: %ls ==", *FontParameters.FontFamilyName)
106   Объявляет — int32 FontFaceIndex = 0;
107   Перебор — for (const TPair<FString, FString>& FontFaceName : FontParameters.FontFacePaths)
109     Вызывает UE_LOGF(LogText3DEditor, Log, "\t\tFace Name: %ls found at %ls", *FontFaceName.Key, *FontFaceName.Value)
110     Операция — FontFaceIndex++
```

<a id="sym-912147"></a>

## UE::Text3D::Private::Fonts::GetSystemFontInfo

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Platforms/Mac/MacSystemFontLoading.h, строка 12 · prototype

```
void UE::Text3D::Private::Fonts::GetSystemFontInfo(TMap<FString,FText3DFontFamily> & OutFontsInfo)
```

[Разбор связанной реализации](symbols-0913.md#sym-912145)

<a id="sym-912148"></a>

## UE::Text3D::Private::Fonts::ListAvailableFontFiles

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Platforms/Mac/MacSystemFontLoading.h, строка 13 · prototype

```
void UE::Text3D::Private::Fonts::ListAvailableFontFiles()
```

[Разбор связанной реализации](symbols-0913.md#sym-912146)

<a id="sym-912149"></a>

## UE::Text3D::Private::Fonts::GetLocalizedName

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Platforms/Windows/WindowsSystemFontLoading.cpp, строка 18 · function

```
HRESULT UE::Text3D::Private::Fonts::GetLocalizedName(IDWriteLocalizedStrings * InLocalizedStrings,FString & OutLocalizedName)
```

AST · строки 18–48

```
20 Объявляет — uint32 NameIndex = 0;
21 Объявляет — uint32 NameLength = 0;
22 Объявляет — BOOL NameExists = false;
24 Вызывает InLocalizedStrings->FindLocaleName(L"en-us", &NameIndex, &NameExists)
27 Если (!NameExists)
29   Записывает в NameIndex значение 0
32 Объявляет — HRESULT Result = InLocalizedStrings->GetStringLength(NameIndex, &NameLength);
33 Если (FAILED(Result))
35   Возвращает Result
38 Объявляет — WCHAR* LocalizedString = new WCHAR[NameLength + 1];
39 Записывает в Result значение InLocalizedStrings->GetString(NameIndex, LocalizedString, NameLength + 1)
40 Если (FAILED(Result))
42   Возвращает Result
45 Записывает в OutLocalizedName значение LocalizedString
47 Возвращает Result
```

<a id="sym-912150"></a>

## UE::Text3D::Private::Fonts::GetSystemFontInfo

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Platforms/Windows/WindowsSystemFontLoading.cpp, строка 50 · function

```
void UE::Text3D::Private::Fonts::GetSystemFontInfo(TMap<FString,FText3DFontFamily> & OutFontsInfoMap)
```

AST с фрагментами · строки 50–234

```
56 Объявляет — IDWriteFactory* DirectWriteFactory = nullptr;
57 Объявляет — HRESULT Result = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED, __uuidof(IDWriteFactory), reinterpret_cast<IUnknown**>(&DirectWriteFactory));
58 Если (FAILED(Result))
60   Завершает вызов без значения
63 Объявляет — IDWriteFontCollection* FontCollection = nullptr;
64 Записывает в Result значение DirectWriteFactory->GetSystemFontCollection(&FontCollection)
65 Если (FAILED(Result))
67   Завершает вызов без значения
73 Объявляет — TArray<FString> UsedPaths;
75 Объявляет — const uint32 FamiliesCount = FontCollection->GetFontFamilyCount();
76 Цикл — for (uint32 FontFamilyIndex = 0; FontFamilyIndex < FamiliesCount; FontFamilyIndex++)
78   Объявляет — IDWriteFontFamily* FontFamily = nullptr;
79   Записывает в Result значение FontCollection->GetFontFamily(FontFamilyIndex, &FontFamily)
80   Если (FAILED(Result))
82     Переходит к следующей итерации — continue;
86   Объявляет — IDWriteLocalizedStrings* FamilyNames = nullptr;
87   Записывает в Result значение FontFamily->GetFamilyNames(&FamilyNames)
88   Если (FAILED(Result))
90     Переходит к следующей итерации — continue;
94   Объявляет — FString FamilyName;
95   Записывает в Result значение GetLocalizedName(FamilyNames, FamilyName)
96   Если (FAILED(Result))
98     Переходит к следующей итерации — continue;
101   Объявляет — FText3DFontFamily FontInfo;
103   Объявляет — const uint32 FontsCount = FontFamily->GetFontCount();
104   Цикл — for (uint32 FontIndex = 0; FontIndex < FontsCount; FontIndex++)
106     Объявляет — IDWriteFont* Font = nullptr;
107     Записывает в Result значение FontFamily->GetFont(FontIndex, &Font)
108     Если (FAILED(Result))
110       Переходит к следующей итерации — continue;
113     Объявляет — IDWriteLocalizedStrings* FaceNames = nullptr;
114     Записывает в Result значение Font->GetFaceNames(&FaceNames)
115     Если (FAILED(Result))
117       Переходит к следующей итерации — continue;
120     Объявляет — FString FaceName;
121     Записывает в Result значение GetLocalizedName(FaceNames, FaceName)
122     Если (FAILED(Result))
124       Переходит к следующей итерации — continue;
127     Объявляет — IDWriteFontFace* FontFace = nullptr;
128     Вызывает Font->CreateFontFace(&FontFace)
130     Объявляет — uint32 FilesCount = 0;
131     Записывает в Result значение FontFace->GetFiles(&FilesCount, nullptr)
132     Если (FAILED(Result))
134       Вызывает FontFace->Release()
135       Переходит к следующей итерации — continue;
138     Объявляет — const uint32 FilesNum = FilesCount;
139     Объявляет — IDWriteFontFile** FontFiles = new IDWriteFontFile*[FilesNum];
141     Записывает в Result значение FontFace->GetFiles(&FilesCount, FontFiles)
142     Если (FAILED(Result))
144       Операция — delete[] FontFiles
145       Вызывает FontFace->Release()
146       Переходит к следующей итерации — continue;
149     Цикл — for (uint32 FileIndex = 0; FileIndex < FilesNum; FileIndex++)
151       Объявляет — LPCVOID FontFileReferenceKey;
152       Объявляет — uint32 FontFileReferenceKeySize;
154       Объявляет — IDWriteFontFile* FontFile = FontFiles[FileIndex];
155       Если (!FontFile)
157         Переходит к следующей итерации — continue;
160       Записывает в Result значение FontFile->GetReferenceKey(&FontFileReferenceKey, &FontFileReferenceKeySize)
161       Если (FAILED(Result))
163         Вызывает FontFile->Release()
164         Переходит к следующей итерации — continue;
167       Объявляет — IDWriteFontFileLoader* FontFileLoader;
168       Записывает в Result значение FontFile->GetLoader(&FontFileLoader)
169       Если (FAILED(Result))
171         Вызывает FontFile->Release()
172         Переходит к следующей итерации — continue;
175       Объявляет — IDWriteLocalFontFileLoader* LocalFontFileLoader;
176       Записывает в Result значение FontFileLoader->QueryInterface(__uuidof(IDWriteLocalFontFileLoader), (void**)&LocalFontFileLoader)
177       Если (FAILED(Result))
179         Вызывает FontFileLoader->Release()
180         Вызывает FontFile->Release()
181         Переходит к следующей итерации — continue;
184       Объявляет — uint32 PathLength;
185       Записывает в Result значение LocalFontFileLoader->GetFilePathLengthFromKey(FontFileReferenceKey, FontFileReferenceKeySize, &PathLength)
186       Если (FAILED(Result))
188         Вызывает LocalFontFileLoader->Release()
189         Вызывает FontFileLoader->Release()
190         Вызывает FontFile->Release()
191         Переходит к следующей итерации — continue;
194       Объявляет — WCHAR* FilePath = new WCHAR[PathLength + 1];
195       Записывает в Result значение LocalFontFileLoader->GetFilePathFromKey(FontFileReferenceKey, FontFileReferenceKeySize, FilePath, PathLength + 1)
196       Если (FAILED(Result))
198         Вызывает LocalFontFileLoader->Release()
199         Вызывает FontFileLoader->Release()
200         Вызывает FontFile->Release()
201         Переходит к следующей итерации — continue;
204       Объявляет — const FString& Path = FilePath;
205       Если (UsedPaths.Contains(Path))
207         Вызывает LocalFontFileLoader->Release()
208         Вызывает FontFileLoader->Release()
209         Вызывает FontFile->Release()
210         Переходит к следующей итерации — continue;
213       Вызывает UsedPaths.Add(Path)
215       Записывает в FontInfo.FontFamilyName значение FamilyName
216       Вызывает FontInfo.AddFontFace(FaceName, Path)
218       Вызывает LocalFontFileLoader->Release()
219       Вызывает FontFileLoader->Release()
220       Вызывает FontFile->Release()
223     Операция — delete[] FontFiles
224     Вызывает FontFace->Release()
227   Если (FontInfo.FontFacePaths.IsEmpty())
229     Переходит к следующей итерации — continue;
232   Вызывает OutFontsInfoMap.Add(FamilyName, FontInfo)
```

<a id="sym-912151"></a>

## UE::Text3D::Private::Fonts::ListAvailableFontFiles

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Platforms/Windows/WindowsSystemFontLoading.cpp, строка 236 · function

```
void UE::Text3D::Private::Fonts::ListAvailableFontFiles()
```

AST · строки 236–260

```
238 Объявляет — TMap<FString, FText3DFontFamily> FontsInfoMap;
239 Вызывает GetSystemFontInfo(FontsInfoMap)
241 Если (FontsInfoMap.IsEmpty())
243   Завершает вызов без значения
246 Вызывает UE_LOGF(LogText3DEditor, Log, "Font Manager Subsystem: listing system fonts and their typefaces:")
248 Перебор — for (const TPair<FString, FText3DFontFamily>& FontsInfoPair : FontsInfoMap)
250   Объявляет — const FText3DFontFamily& FontParameters = FontsInfoPair.Value;
251   Вызывает UE_LOGF(LogText3DEditor, Log, "== Font: %ls ==", *FontParameters.FontFamilyName)
253   Объявляет — int32 FontFaceIndex = 0;
254   Перебор — for (const TPair<FString, FString>& FontFaceName : FontParameters.FontFacePaths)
256     Вызывает UE_LOGF(LogText3DEditor, Log, "\t\tFace Name: %ls found at %ls", *FontFaceName.Key, *FontFaceName.Value)
257     Операция — FontFaceIndex++
```

<a id="sym-912152"></a>

## UE::Text3D::Private::Fonts::GetSystemFontInfo

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Platforms/Windows/WindowsSystemFontLoading.h, строка 12 · prototype

```
void UE::Text3D::Private::Fonts::GetSystemFontInfo(TMap<FString,FText3DFontFamily> & OutFontsInfo)
```

[Разбор связанной реализации](symbols-0913.md#sym-912150)

<a id="sym-912153"></a>

## UE::Text3D::Private::Fonts::ListAvailableFontFiles

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Platforms/Windows/WindowsSystemFontLoading.h, строка 13 · prototype

```
void UE::Text3D::Private::Fonts::ListAvailableFontFiles()
```

[Разбор связанной реализации](symbols-0913.md#sym-912151)

<a id="sym-912154"></a>

## FText3DEditorStyle::FText3DEditorStyle

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Styles/Text3DEditorStyle.cpp, строка 9 · function

```
FText3DEditorStyle::FText3DEditorStyle()
```

AST · строки 9–33

```
10 Инициализирует — : FSlateStyleSet(UE_MODULE_NAME)
12 Объявляет — const FVector2f Icon16x16(16.f, 16.f);
14 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
16 Вызывает check(Plugin.IsValid())
18 Записывает в ContentRootDir значение FPaths::Combine(Plugin->GetBaseDir(), TEXT("Resources"))
21 Вызывает Set("ClassIcon.Text3DActor", new IMAGE_BRUSH("Text3DActor_16x", Icon16x16))
22 Вызывает Set("ClassThumbnail.Text3DActor", new IMAGE_BRUSH("Text3DActor_64x", FVector2D (64.0f, 64.0f)))
25 Вызывает Set("Icons.Alignment.Left", new IMAGE_BRUSH_SVG("AlignLeft", Icon16x16))
26 Вызывает Set("Icons.Alignment.Center_Y", new IMAGE_BRUSH_SVG("AlignCenterHoriz", Icon16x16))
27 Вызывает Set("Icons.Alignment.Right", new IMAGE_BRUSH_SVG("AlignRight", Icon16x16))
28 Вызывает Set("Icons.Alignment.Top", new IMAGE_BRUSH_SVG("AlignTop", Icon16x16))
29 Вызывает Set("Icons.Alignment.Center_Z", new IMAGE_BRUSH_SVG("AlignCenterVert", Icon16x16))
30 Вызывает Set("Icons.Alignment.Bottom", new IMAGE_BRUSH_SVG("AlignBottom", Icon16x16))
32 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-912155"></a>

## FText3DEditorStyle::~FText3DEditorStyle

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Styles/Text3DEditorStyle.cpp, строка 35 · function

```
FText3DEditorStyle::~FText3DEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-912156"></a>

## FText3DEditorStyle::FText3DEditorStyle

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Styles/Text3DEditorStyle.h, строка 10 · prototype

```
FText3DEditorStyle::FText3DEditorStyle()
```

[Разбор связанной реализации](symbols-0913.md#sym-912154)

<a id="sym-912157"></a>

## FText3DEditorStyle::Get

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Styles/Text3DEditorStyle.h, строка 14 · function

```
FText3DEditorStyle & FText3DEditorStyle::Get()
```

Границы Ctags · строки 14–18

```
16 Объявляет — static FText3DEditorStyle StyleSet;
17 Возвращает StyleSet
```

<a id="sym-912158"></a>

## UText3DEditorFontSubsystem::Get

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.cpp, строка 25 · function

```
UText3DEditorFontSubsystem * UText3DEditorFontSubsystem::Get()
```

AST · строки 25–33

```
27 Если (GEditor)
29   Возвращает GEditor->GetEditorSubsystem<UText3DEditorFontSubsystem>()
32 Возвращает nullptr
```

<a id="sym-912159"></a>

## UText3DEditorFontSubsystem::IsFontFileSupported

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.cpp, строка 35 · function

```
bool UText3DEditorFontSubsystem::IsFontFileSupported(const FString & InFontFilePath)
```

AST · строки 35–40

```
37 Объявляет — const FString FileName = FPaths::GetCleanFilename(InFontFilePath);
38 Объявляет — const FString Extension = FPaths::GetExtension(FileName).ToLower();
39 Возвращает Extension == TEXT("ttf") || Extension == TEXT("otf")
```

<a id="sym-912160"></a>

## UText3DEditorFontSubsystem::ImportSystemFont

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.cpp, строка 42 · function

```
bool UText3DEditorFontSubsystem::ImportSystemFont(const FString & InFontName)
```

AST · строки 42–113

```
44 Объявляет — const UText3DProjectSettings* Text3DSettings = UText3DProjectSettings::Get();
45 Если (!Text3DSettings)
47   Возвращает false
50 Объявляет — const FText3DEditorFont* EditorFont = SystemFonts.Find(InFontName);
51 Если (!EditorFont)
53   Возвращает false
56 Если (IsProjectFontUpToDate(InFontName))
58   Возвращает false
61 Если (!IsValid(EditorFont->Font))
63   Возвращает false
66 Если (EditorFont->Font->IsAsset())
68   Возвращает false
71 Объявляет — const FString FontPackageName = TEXT("/") + Text3DSettings->GetFontDirectory().TrimChar('/') + TEXT("/Fonts/") + InFontName;
72 Объявляет — UPackage* FontPackage = CreatePackage(*FontPackageName);
74 Если (!IsValid(FontPackage))
76   Возвращает false
79 Если (!UPackage::IsEmptyPackage(FontPackage))
81   Возвращает false
84 Объявляет — const FString FontAssetFileName = FPackageName::LongPackageNameToFilename(FontPackage->GetPathName(), FPackageName::GetAssetPackageExtension());
86 Вызывает FontPackage->AddToRoot()
87 Вызывает FontPackage->FullyLoad()
89 Вызывает EditorFont->Font->Rename(nullptr, FontPackage, REN_NonTransactional | REN_DoNotDirty)
90 Вызывает FontPackage->MarkPackageDirty()
91 Вызывает PackagesToSave.Add(FontPackage)
93 Перебор — for (UFontFace* FontFace: EditorFont->FontFaces)
95   Если (FontFace)
97     Объявляет — const FString FontFacePackageName = TEXT("/") + Text3DSettings->GetFontDirectory().TrimChar('/') + TEXT("/FontFaces/") + FontFace->GetName();
98     Если (UPackage* FontFacePackage = CreatePackage(*FontFacePackageName))
100       Вызывает FontFace->Rename(nullptr, FontFacePackage, REN_NonTransactional | REN_DoNotDirty)
101       Вызывает FontFacePackage->MarkPackageDirty()
102       Вызывает FAssetRegistryModule::AssetCreated(FontFace)
103       Вызывает PackagesToSave.Add(FontFacePackage)
108 Вызывает FAssetRegistryModule::AssetCreated(EditorFont->Font)
110 Вызывает RegisterProjectFont(EditorFont->Font)
112 Возвращает true
```

<a id="sym-912161"></a>

## UText3DEditorFontSubsystem::GetProjectFontNames

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.cpp, строка 115 · function

```
TArray<FString> UText3DEditorFontSubsystem::GetProjectFontNames() const
```

AST · строки 115–120

```
117 Объявляет — TArray<FString> FontNames;
118 Вызывает ProjectFonts.GenerateKeyArray(FontNames)
119 Возвращает FontNames
```

<a id="sym-912162"></a>

## UText3DEditorFontSubsystem::GetSystemFontNames

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.cpp, строка 122 · function

```
TArray<FString> UText3DEditorFontSubsystem::GetSystemFontNames() const
```

AST · строки 122–127

```
124 Объявляет — TArray<FString> FontNames;
125 Вызывает SystemFonts.GenerateKeyArray(FontNames)
126 Возвращает FontNames
```

<a id="sym-912163"></a>

## UText3DEditorFontSubsystem::GetFavoriteFontNames

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.cpp, строка 129 · function

```
TArray<FString> UText3DEditorFontSubsystem::GetFavoriteFontNames() const
```

AST · строки 129–145

```
131 Объявляет — TArray<FString> FavoriteFontNames;
133 Если (const UText3DProjectSettings* Text3DSettings = UText3DProjectSettings::Get())
135   Перебор — for (const FString& FavoriteFontName : Text3DSettings->GetFavoriteFonts())
137     Если (!!GetEditorFont(FavoriteFontName))
139       Вызывает FavoriteFontNames.Emplace(FavoriteFontName)
144 Возвращает FavoriteFontNames
```

<a id="sym-912164"></a>

## UText3DEditorFontSubsystem::GetEditorFont

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.cpp, строка 147 · function

```
const FText3DEditorFont * UText3DEditorFontSubsystem::GetEditorFont(const FString & InFontName) const
```

AST · строки 147–157

```
149 Объявляет — const FText3DEditorFont* EditorFont = GetProjectFont(InFontName);
151 Если (!EditorFont)
153   Записывает в EditorFont значение GetSystemFont(InFontName)
156 Возвращает EditorFont
```

<a id="sym-912165"></a>

## UText3DEditorFontSubsystem::GetSystemFont

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.cpp, строка 159 · function

```
const FText3DEditorFont * UText3DEditorFontSubsystem::GetSystemFont(const FString & InFontName) const
```

AST · строки 159–164

```
161 Объявляет — FString SanitizedFontName = InFontName;
162 Вызывает UE::Text3D::Utilities::Font::SanitizeFontName(SanitizedFontName)
163 Возвращает SystemFonts.Find(SanitizedFontName)
```

<a id="sym-912166"></a>

## UText3DEditorFontSubsystem::GetProjectFont

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.cpp, строка 166 · function

```
const FText3DEditorFont * UText3DEditorFontSubsystem::GetProjectFont(const FString & InFontName) const
```

AST · строки 166–171

```
168 Объявляет — FString SanitizedFontName = InFontName;
169 Вызывает UE::Text3D::Utilities::Font::SanitizeFontName(SanitizedFontName)
170 Возвращает ProjectFonts.Find(SanitizedFontName)
```

<a id="sym-912167"></a>

## UText3DEditorFontSubsystem::FindEditorFont

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.cpp, строка 173 · function

```
const FText3DEditorFont * UText3DEditorFontSubsystem::FindEditorFont(const UFont * InFont) const
```

AST · строки 173–188

```
175 Если (!IsValid(InFont))
177   Возвращает nullptr
180 Объявляет — FString SanitizedFontName;
181 Если (!UE::Text3D::Utilities::Font::GetSanitizeFontName(InFont, SanitizedFontName))
183   Вызывает UE_LOGF(LogText3DEditor, Warning, "Could not retrieve sanitized font name %ls", *InFont->GetName())
184   Возвращает nullptr
187 Возвращает GetEditorFont(SanitizedFontName)
```

<a id="sym-912168"></a>

## UText3DEditorFontSubsystem::Initialize

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.cpp, строка 190 · function

```
void UText3DEditorFontSubsystem::Initialize(FSubsystemCollectionBase & InCollection)
```

AST · строки 190–206

```
192 Вызывает Super::Initialize(InCollection)
194 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
196 Если (AssetRegistryModule.IsValid())
198   Вызывает AssetRegistryModule.Get().OnFilesLoaded().AddUObject(this, &UText3DEditorFontSubsystem::OnAssetLoaded)
199   Вызывает AssetRegistryModule.Get().OnAssetAdded().AddUObject(this, &UText3DEditorFontSubsystem::OnAssetAdded)
200   Вызывает AssetRegistryModule.Get().OnInMemoryAssetDeleted().AddUObject(this, &UText3DEditorFontSubsystem::OnAssetDeleted)
203 Вызывает FEditorDelegates::PreSaveWorldWithContext.AddUObject(this, &UText3DEditorFontSubsystem::OnSaveImportedFonts)
205 Вызывает UText3DComponent::OnResolveFontByNameDelegate.BindUObject(this, &UText3DEditorFontSubsystem::ResolveFontByName)
```

<a id="sym-912169"></a>

## UText3DEditorFontSubsystem::Deinitialize

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.cpp, строка 208 · function

```
void UText3DEditorFontSubsystem::Deinitialize()
```

AST · строки 208–224

```
210 Вызывает Super::Deinitialize()
212 Объявляет — FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>(TEXT("AssetRegistry"));
214 Если (AssetRegistryModule && AssetRegistryModule->IsValid())
216   Вызывает AssetRegistryModule->Get().OnFilesLoaded().RemoveAll(this)
217   Вызывает AssetRegistryModule->Get().OnAssetAdded().RemoveAll(this)
218   Вызывает AssetRegistryModule->Get().OnInMemoryAssetDeleted().RemoveAll(this)
221 Вызывает FEditorDelegates::PreSaveWorldWithContext.RemoveAll(this)
223 Вызывает UText3DComponent::OnResolveFontByNameDelegate.Unbind()
```

<a id="sym-912170"></a>

## UText3DEditorFontSubsystem::IsProjectFontUpToDate

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.cpp, строка 226 · function

```
bool UText3DEditorFontSubsystem::IsProjectFontUpToDate(const FString & InFontName)
```

AST · строки 226–242

```
228 Объявляет — const FText3DEditorFont* SystemFont = SystemFonts.Find(InFontName);
229 Если (!SystemFont || !IsValid(SystemFont->Font))
231   Возвращает false
234 Объявляет — const FText3DEditorFont* ProjectFont = ProjectFonts.Find(InFontName);
235 Если (!ProjectFont || !IsValid(ProjectFont->Font))
237   Возвращает false
240 Возвращает SystemFont->FontStyleFlags == ProjectFont->FontStyleFlags && SystemFont->FontFaces.Num() == ProjectFont->FontFaces.Num()
```

<a id="sym-912171"></a>

## UText3DEditorFontSubsystem::OnSaveImportedFonts

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.cpp, строка 244 · function

```
void UText3DEditorFontSubsystem::OnSaveImportedFonts(UWorld * InWorld,FObjectPreSaveContext InContext)
```

AST · строки 244–258

```
246 Перебор — for (UPackage* Package : PackagesToSave)
248   Объявляет — const FString FontAssetFileName = FPackageName::LongPackageNameToFilename(Package->GetPathName(), FPackageName::GetAssetPackageExtension());
249   Если (!FPlatformFileManager::Get().GetPlatformFile().IsReadOnly(*FontAssetFileName))
251     Объявляет — FSavePackageArgs FontSavePackageArgs;
252     Записывает в FontSavePackageArgs.TopLevelFlags значение RF_Public | RF_Standalone
253     Вызывает UPackage::SavePackage(Package, nullptr, *FontAssetFileName, FontSavePackageArgs)
257 Вызывает PackagesToSave.Empty()
```

<a id="sym-912172"></a>

## UText3DEditorFontSubsystem::OnAssetLoaded

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.cpp, строка 260 · function

```
void UText3DEditorFontSubsystem::OnAssetLoaded()
```

AST · строки 260–265

```
262 Записывает в bInitialized значение true
263 Вызывает LoadProjectFonts()
264 Вызывает LoadSystemFonts()
```

<a id="sym-912173"></a>

## UText3DEditorFontSubsystem::OnAssetAdded

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.cpp, строка 267 · function

```
void UText3DEditorFontSubsystem::OnAssetAdded(const FAssetData & InAssetData)
```

AST · строки 267–283

```
269 Если (!bInitialized)
271   Завершает вызов без значения
274 Если (InAssetData.AssetClassPath != UFont::StaticClass()->GetClassPathName())
276   Завершает вызов без значения
279 Если (UFont* Font = Cast<UFont>(InAssetData.GetAsset()))
281   Вызывает RegisterProjectFont(Font)
```

<a id="sym-912174"></a>

## UText3DEditorFontSubsystem::OnAssetDeleted

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.cpp, строка 285 · function

```
void UText3DEditorFontSubsystem::OnAssetDeleted(UObject * InObject)
```

AST · строки 285–301

```
287 Если (!bInitialized)
289   Завершает вызов без значения
292 Если (!IsValid(InObject))
294   Завершает вызов без значения
297 Если (const UFont* Font = Cast<UFont>(InObject))
299   Вызывает UnregisterProjectFont(Font)
```

<a id="sym-912175"></a>

## UText3DEditorFontSubsystem::LoadProjectFonts

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.cpp, строка 303 · function

```
void UText3DEditorFontSubsystem::LoadProjectFonts()
```

AST · строки 303–330

```
305 Если (!bInitialized)
307   Завершает вызов без значения
310 Вызывает ProjectFonts.Empty()
312 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry");
314 Объявляет — TArray<FAssetData> AssetDataList;
315 Объявляет — const UClass* Class = UFont::StaticClass();
317 Объявляет — const FTopLevelAssetPath AssetPath(Class->GetPathName());
318 Вызывает AssetRegistryModule.Get().GetAssetsByClass(AssetPath, AssetDataList)
320 Перебор — for (const FAssetData& AssetData : AssetDataList)
322   Объявляет — UFont* Font = Cast<UFont>(AssetData.GetAsset());
324   Если (IsValid(Font) && Font->GetPackage())
326     Вызывает Font->GetPackage()->FullyLoad()
327     Вызывает RegisterProjectFont(Font)
```

<a id="sym-912176"></a>

## UText3DEditorFontSubsystem::LoadSystemFonts

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.cpp, строка 332 · function

```
void UText3DEditorFontSubsystem::LoadSystemFonts()
```

AST · строки 332–358

```
334 Если (!bInitialized || !FSlateApplication::IsInitialized())
336   Завершает вызов без значения
339 Вызывает SystemFonts.Empty()
341 Объявляет — TMap<FString, FText3DFontFamily> FontFamilies;
342 Вызывает UE::Text3D::Private::Fonts::GetSystemFontInfo(FontFamilies)
344 Если (FontFamilies.IsEmpty())
346   Завершает вызов без значения
349 Перебор — for (const TPair<FString, FText3DFontFamily>& FontFamilyPair : FontFamilies)
351   Вызывает RegisterSystemFont(FontFamilyPair.Value)
354 Если (UText3DProjectSettings* Text3DSettings = UText3DProjectSettings::GetMutable())
356   Записывает в Text3DSettings->SystemFontNames значение GetSystemFontNames()
```

<a id="sym-912177"></a>

## UText3DEditorFontSubsystem::UnregisterProjectFont

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.cpp, строка 360 · function

```
bool UText3DEditorFontSubsystem::UnregisterProjectFont(const UFont * InFont)
```

AST · строки 360–384

```
362 Если (!IsValid(InFont))
364   Возвращает false
367 Объявляет — FString FontName;
368 Если (!UE::Text3D::Utilities::Font::GetSanitizeFontName(InFont, FontName))
370   Возвращает false
373 Объявляет — FText3DEditorFont* EditorFont = ProjectFonts.Find(FontName);
374 Если (!EditorFont)
376   Возвращает false
379 Вызывает OnProjectFontUnregisteredDelegate.Broadcast(FontName)
381 Вызывает ProjectFonts.Remove(FontName)
383 Возвращает true
```

<a id="sym-912178"></a>

## UText3DEditorFontSubsystem::RegisterSystemFont

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.cpp, строка 386 · function

```
bool UText3DEditorFontSubsystem::RegisterSystemFont(const FText3DFontFamily & InFontFamily)
```

AST · строки 386–465

```
388 Если (InFontFamily.FontFacePaths.IsEmpty())
390   Возвращает false
393 Объявляет — FString SanitizedFontFamilyName = InFontFamily.FontFamilyName;
394 Вызывает UE::Text3D::Utilities::Font::SanitizeFontName(SanitizedFontFamilyName)
396 Объявляет — UFont* NewFont = NewObject<UFont>(this, *SanitizedFontFamilyName, RF_Public | RF_Standalone);
397 Записывает в NewFont->ImportOptions.FontName значение SanitizedFontFamilyName
398 Записывает в NewFont->LegacyFontName значение FName(SanitizedFontFamilyName)
399 Записывает в NewFont->FontCacheType значение EFontCacheType::Runtime
401 Объявляет — UFontFileImportFactory* FontFaceFactory = NewObject<UFontFileImportFactory>();
402 Вызывает FontFaceFactory->SetAutomatedAssetImportData(NewObject<UAutomatedAssetImportData>())
404 Перебор — for (const TPair<FString, FString>& FontFacePath : InFontFamily.FontFacePaths)
406   Если (!IsFontFileSupported(FontFacePath.Value))
408     Переходит к следующей итерации — continue;
411   Объявляет — FString SanitizedFontFaceName = FontFacePath.Key;
412   Вызывает UE::Text3D::Utilities::Font::SanitizeFontName(SanitizedFontFaceName)
413   Объявляет — const FString FontFaceAssetName = SanitizedFontFamilyName + "_" + SanitizedFontFaceName;
415   Объявляет — bool bCanceled = false;
416   Если (UFontFace* NewFontFace = Cast<UFontFace>(FontFaceFactory->ImportObject(UFontFace::StaticClass(), this, *FontFaceAssetName, RF_Public | RF_Standalone, FontFacePath.Value, TEXT(""), bCanceled)))
418     Объявляет — FTypefaceEntry& Entry = NewFont->GetMutableInternalCompositeFont().DefaultTypeface.Fonts.AddDefaulted_GetRef();
419     Записывает в Entry.Name значение FName(FName::NameToDisplayString(SanitizedFontFaceName, false))
420     Записывает в Entry.Font значение FFontData(NewFontFace)
424 Вызывает FontFaceFactory->MarkAsGarbage()
427 Если (const UText3DProjectSettings* Text3DProjectSettings = UText3DProjectSettings::Get())
429   Объявляет — FTypefaceEntry& FallbackTypefaceEntry = NewFont->GetMutableInternalCompositeFont().FallbackTypeface.Typeface.Fonts.AddDefaulted_GetRef();
430   Записывает в FallbackTypefaceEntry.Font значение FFontData(Text3DProjectSettings->GetFallbackFontFace())
431   Записывает в FallbackTypefaceEntry.Name значение FName("Regular")
434 Объявляет — TArray<UFontFace*> FontFaces;
435 Вызывает UE::Text3D::Utilities::Font::GetFontFaces(NewFont, FontFaces)
437 Объявляет — EText3DFontStyleFlags FontStyleFlags;
438 Вызывает UE::Text3D::Utilities::Font::GetFontStyle(NewFont, FontStyleFlags)
440 Объявляет — FText3DEditorFont& RegisteredFont = SystemFonts.FindOrAdd(SanitizedFontFamilyName);
442 Объявляет — const bool bHasChanged = RegisteredFont.FontName != SanitizedFontFamilyName || RegisteredFont.Font != NewFont || RegisteredFont.FontLocationFlags != EText3DEditorFontLocationFlags::System || RegisteredFont.FontStyleFlags != FontStyleFlags || RegisteredFont.FontFaces.Num() != FontFaces.Num();
448 Записывает в RegisteredFont.FontName значение SanitizedFontFamilyName
449 Записывает в RegisteredFont.FontLocationFlags значение EText3DEditorFontLocationFlags::System
450 Записывает в RegisteredFont.FontStyleFlags значение FontStyleFlags
451 Записывает в RegisteredFont.Font значение NewFont
452 Записывает в RegisteredFont.FontFaces значение FontFaces
454 Если (bHasChanged)
456   Вызывает SystemFonts.KeyStableSort([](const FString& InFontA, const FString& InFontB) { return InFontA < InFontB; })
461   Вызывает OnSystemFontRegisteredDelegate.Broadcast(SanitizedFontFamilyName)
464 Возвращает true
```

<a id="sym-912179"></a>

## UText3DEditorFontSubsystem::RegisterSystemFont::__anon6e6d5f850102

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.cpp, строка 457 · function

```
UText3DEditorFontSubsystem::RegisterSystemFont::__anon6e6d5f850102(const FString& InFontA, const FString& InFontB)
```

Лямбда AST · строки 457–459

```
456 Захват лямбды — []
458 Возвращает InFontA < InFontB
```

<a id="sym-912180"></a>

## UText3DEditorFontSubsystem::UnregisterSystemFont

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.cpp, строка 467 · function

```
bool UText3DEditorFontSubsystem::UnregisterSystemFont(const FString & InFontName)
```

AST · строки 467–480

```
469 Объявляет — FText3DEditorFont* EditorFont = ProjectFonts.Find(InFontName);
470 Если (!EditorFont)
472   Возвращает false
475 Вызывает OnSystemFontUnregisteredDelegate.Broadcast(InFontName)
477 Вызывает SystemFonts.Remove(InFontName)
479 Возвращает true
```

<a id="sym-912181"></a>

## UText3DEditorFontSubsystem::ResolveFontByName

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.cpp, строка 482 · function

```
UFont * UText3DEditorFontSubsystem::ResolveFontByName(const FString & InFontName)
```

AST · строки 482–490

```
484 Если (const FText3DEditorFont* EditorFont = GetProjectFont(InFontName))
486   Возвращает EditorFont->Font
489 Возвращает nullptr
```

<a id="sym-912182"></a>

## UText3DEditorFontSubsystem::RegisterProjectFont

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.cpp, строка 492 · function

```
bool UText3DEditorFontSubsystem::RegisterProjectFont(UFont * InFont)
```

AST · строки 492–563

```
494 Если (!IsValid(InFont))
496   Возвращает false
499 Если (InFont->ImportOptions.bUseDistanceFieldAlpha)
501   Вызывает UE_LOGF(LogText3DEditor, Log, "Ignoring distance field font %ls", *InFont->GetName())
502   Возвращает false
505 Если (!InFont->IsAsset())
507   Вызывает UE_LOGF(LogText3DEditor, Log, "Cannot register font that is not an asset %ls", *InFont->GetName())
508   Возвращает false
511 Если (!InFont->GetCompositeFont() || InFont->GetCompositeFont()->DefaultTypeface.Fonts.IsEmpty() || InFont->RuntimeFontSource != ERuntimeFontSource::Asset)
513   Вызывает UE_LOGF(LogText3DEditor, Log, "No composite font found for font %ls", *InFont->GetName())
514   Возвращает false
517 Объявляет — FString SanitizedFontName;
518 Если (!UE::Text3D::Utilities::Font::GetSanitizeFontName(InFont, SanitizedFontName))
520   Вызывает UE_LOGF(LogText3DEditor, Warning, "Could not retrieve sanitized font name %ls", *InFont->GetName())
521   Возвращает false
524 Объявляет — EText3DFontStyleFlags FontStyleFlags;
525 Если (!UE::Text3D::Utilities::Font::GetFontStyle(InFont, FontStyleFlags))
527   Вызывает UE_LOGF(LogText3DEditor, Warning, "Could not retrieve font style for %ls", *InFont->GetName())
528   Возвращает false
531 Объявляет — TArray<UFontFace*> FontFaces;
532 Если (!UE::Text3D::Utilities::Font::GetFontFaces(InFont, FontFaces))
534   Вызывает UE_LOGF(LogText3DEditor, Warning, "Could not retrieve font faces for %ls", *InFont->GetName())
535   Возвращает false
538 Объявляет — FText3DEditorFont& RegisteredFont = ProjectFonts.FindOrAdd(SanitizedFontName);
540 Объявляет — const bool bHasChanged = RegisteredFont.FontName != SanitizedFontName || RegisteredFont.Font != InFont || RegisteredFont.FontLocationFlags != EText3DEditorFontLocationFlags::Project || RegisteredFont.FontStyleFlags != FontStyleFlags || RegisteredFont.FontFaces.Num() != FontFaces.Num();
546 Записывает в RegisteredFont.FontName значение SanitizedFontName
547 Записывает в RegisteredFont.Font значение InFont
548 Записывает в RegisteredFont.FontLocationFlags значение EText3DEditorFontLocationFlags::Project
549 Записывает в RegisteredFont.FontStyleFlags значение FontStyleFlags
550 Записывает в RegisteredFont.FontFaces значение FontFaces
552 Если (bHasChanged)
554   Вызывает ProjectFonts.KeyStableSort([](const FString& InFontA, const FString& InFontB) { return InFontA < InFontB; })
559   Вызывает OnProjectFontRegisteredDelegate.Broadcast(SanitizedFontName)
562 Возвращает true
```

<a id="sym-912183"></a>

## UText3DEditorFontSubsystem::RegisterProjectFont::__anon6e6d5f850202

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.cpp, строка 555 · function

```
UText3DEditorFontSubsystem::RegisterProjectFont::__anon6e6d5f850202(const FString& InFontA, const FString& InFontB)
```

Лямбда AST · строки 555–557

```
554 Захват лямбды — []
556 Возвращает InFontA < InFontB
```

<a id="sym-912184"></a>

## UText3DEditorFontSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.h, строка 58 · prototype

```
UText3DEditorFontSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam(FOnProjectFontRegistered,const FString & InFontName)
```

Явное объявление · строки 58–58

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnProjectFontRegistered,const FString & InFontName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-912185"></a>

## UText3DEditorFontSubsystem::IsFontFileSupported

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.h, строка 65 · prototype

```
bool UText3DEditorFontSubsystem::IsFontFileSupported(const FString & InFontFilePath)
```

[Разбор связанной реализации](symbols-0913.md#sym-912159)

<a id="sym-912186"></a>

## UText3DEditorFontSubsystem::OnProjectFontRegistered

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.h, строка 67 · function

```
FOnProjectFontRegistered::RegistrationType & UText3DEditorFontSubsystem::OnProjectFontRegistered()
```

Границы Ctags · строки 67–70

```
69 Возвращает OnProjectFontRegisteredDelegate
```

<a id="sym-912187"></a>

## UText3DEditorFontSubsystem::OnProjectFontUnregistered

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.h, строка 72 · function

```
FOnProjectFontUnregistered::RegistrationType & UText3DEditorFontSubsystem::OnProjectFontUnregistered()
```

Границы Ctags · строки 72–75

```
74 Возвращает OnProjectFontUnregisteredDelegate
```

<a id="sym-912188"></a>

## UText3DEditorFontSubsystem::OnSystemFontRegistered

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.h, строка 77 · function

```
FOnSystemFontRegistered::RegistrationType & UText3DEditorFontSubsystem::OnSystemFontRegistered()
```

Границы Ctags · строки 77–80

```
79 Возвращает OnSystemFontRegisteredDelegate
```

<a id="sym-912189"></a>

## UText3DEditorFontSubsystem::OnSystemFontUnregistered

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.h, строка 82 · function

```
FOnSystemFontUnregistered::RegistrationType & UText3DEditorFontSubsystem::OnSystemFontUnregistered()
```

Границы Ctags · строки 82–85

```
84 Возвращает OnSystemFontUnregisteredDelegate
```

<a id="sym-912190"></a>

## UText3DEditorFontSubsystem::ImportSystemFont

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.h, строка 88 · prototype

```
bool UText3DEditorFontSubsystem::ImportSystemFont(const FString & InFontName)
```

[Разбор связанной реализации](symbols-0913.md#sym-912160)

Комментарий исходника

```
Imports system font into project font
```

<a id="sym-912191"></a>

## UText3DEditorFontSubsystem::GetProjectFontNames

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.h, строка 90 · prototype

```
TArray<FString> UText3DEditorFontSubsystem::GetProjectFontNames() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912161)

<a id="sym-912192"></a>

## UText3DEditorFontSubsystem::GetSystemFontNames

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.h, строка 91 · prototype

```
TArray<FString> UText3DEditorFontSubsystem::GetSystemFontNames() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912162)

<a id="sym-912193"></a>

## UText3DEditorFontSubsystem::GetFavoriteFontNames

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.h, строка 92 · prototype

```
TArray<FString> UText3DEditorFontSubsystem::GetFavoriteFontNames() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912163)

<a id="sym-912194"></a>

## UText3DEditorFontSubsystem::GetEditorFont

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.h, строка 94 · prototype

```
const FText3DEditorFont * UText3DEditorFontSubsystem::GetEditorFont(const FString & InFontName) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912164)

<a id="sym-912195"></a>

## UText3DEditorFontSubsystem::GetSystemFont

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.h, строка 95 · prototype

```
const FText3DEditorFont * UText3DEditorFontSubsystem::GetSystemFont(const FString & InFontName) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912165)

<a id="sym-912196"></a>

## UText3DEditorFontSubsystem::GetProjectFont

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.h, строка 96 · prototype

```
const FText3DEditorFont * UText3DEditorFontSubsystem::GetProjectFont(const FString & InFontName) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912166)

<a id="sym-912197"></a>

## UText3DEditorFontSubsystem::FindEditorFont

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.h, строка 97 · prototype

```
const FText3DEditorFont * UText3DEditorFontSubsystem::FindEditorFont(const UFont * InFont) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912167)

<a id="sym-912198"></a>

## UText3DEditorFontSubsystem::Initialize

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.h, строка 101 · prototype

```
void UText3DEditorFontSubsystem::Initialize(FSubsystemCollectionBase & InCollection)
```

[Разбор связанной реализации](symbols-0913.md#sym-912168)

Комментарий исходника

```
~ Begin UEditorSubsystem
```

<a id="sym-912199"></a>

## UText3DEditorFontSubsystem::Deinitialize

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.h, строка 102 · prototype

```
void UText3DEditorFontSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0913.md#sym-912169)

<a id="sym-912200"></a>

## UText3DEditorFontSubsystem::IsProjectFontUpToDate

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.h, строка 105 · prototype

```
bool UText3DEditorFontSubsystem::IsProjectFontUpToDate(const FString & InFontName)
```

[Разбор связанной реализации](symbols-0913.md#sym-912170)

<a id="sym-912201"></a>

## UText3DEditorFontSubsystem::OnSaveImportedFonts

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.h, строка 106 · prototype

```
void UText3DEditorFontSubsystem::OnSaveImportedFonts(UWorld * InWorld,FObjectPreSaveContext InContext)
```

[Разбор связанной реализации](symbols-0913.md#sym-912171)

<a id="sym-912202"></a>

## UText3DEditorFontSubsystem::OnAssetLoaded

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.h, строка 108 · prototype

```
void UText3DEditorFontSubsystem::OnAssetLoaded()
```

[Разбор связанной реализации](symbols-0913.md#sym-912172)

<a id="sym-912203"></a>

## UText3DEditorFontSubsystem::OnAssetAdded

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.h, строка 109 · prototype

```
void UText3DEditorFontSubsystem::OnAssetAdded(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0913.md#sym-912173)

<a id="sym-912204"></a>

## UText3DEditorFontSubsystem::OnAssetDeleted

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.h, строка 110 · prototype

```
void UText3DEditorFontSubsystem::OnAssetDeleted(UObject * InObject)
```

[Разбор связанной реализации](symbols-0913.md#sym-912174)

<a id="sym-912205"></a>

## UText3DEditorFontSubsystem::LoadProjectFonts

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.h, строка 112 · prototype

```
void UText3DEditorFontSubsystem::LoadProjectFonts()
```

[Разбор связанной реализации](symbols-0913.md#sym-912175)

<a id="sym-912206"></a>

## UText3DEditorFontSubsystem::RegisterProjectFont

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.h, строка 113 · prototype

```
bool UText3DEditorFontSubsystem::RegisterProjectFont(UFont * InFont)
```

[Разбор связанной реализации](symbols-0913.md#sym-912182)

<a id="sym-912207"></a>

## UText3DEditorFontSubsystem::UnregisterProjectFont

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.h, строка 114 · prototype

```
bool UText3DEditorFontSubsystem::UnregisterProjectFont(const UFont * InFont)
```

[Разбор связанной реализации](symbols-0913.md#sym-912177)

<a id="sym-912208"></a>

## UText3DEditorFontSubsystem::LoadSystemFonts

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.h, строка 116 · prototype

```
void UText3DEditorFontSubsystem::LoadSystemFonts()
```

[Разбор связанной реализации](symbols-0913.md#sym-912176)

<a id="sym-912209"></a>

## UText3DEditorFontSubsystem::RegisterSystemFont

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.h, строка 117 · prototype

```
bool UText3DEditorFontSubsystem::RegisterSystemFont(const FText3DFontFamily & InFontFamily)
```

[Разбор связанной реализации](symbols-0913.md#sym-912178)

<a id="sym-912210"></a>

## UText3DEditorFontSubsystem::UnregisterSystemFont

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.h, строка 118 · prototype

```
bool UText3DEditorFontSubsystem::UnregisterSystemFont(const FString & InFontName)
```

[Разбор связанной реализации](symbols-0913.md#sym-912180)

<a id="sym-912211"></a>

## UText3DEditorFontSubsystem::ResolveFontByName

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Subsystems/Text3DEditorFontSubsystem.h, строка 120 · prototype

```
UFont * UText3DEditorFontSubsystem::ResolveFontByName(const FString & InFontName)
```

[Разбор связанной реализации](symbols-0913.md#sym-912181)

<a id="sym-912212"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Text3DEditorModule.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY(LogText3DEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-912213"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Text3DEditorModule.cpp, строка 23 · function

```
IMPLEMENT_MODULE(FText3DEditorModule,Text3DEditor)
```

Границы Ctags · строки 23–54

```
27 Объявляет — using namespace UE::Text3DEditor::Customization;
30 Вызывает FText3DEditorStyle::Get()
32 Вызывает FText3DEditorFontSelectorCommands::Register()
34 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
36 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(RegisteredTypeNames.Add_GetRef(StaticEnum<EText3DHorizontalTextAlignment>()->GetFName()) , FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FText3DEditorHorizontalPropertyTypeCustomization::MakeInstance) , MakeShared<FText3DEditorHorizontalPropertyTypeIdentifier>())
40 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(RegisteredTypeNames.Add_GetRef(StaticEnum<EText3DVerticalTextAlignment>()->GetFName()) , FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FText3DEditorVerticalPropertyTypeCustomization::MakeInstance) , MakeShared<FText3DEditorVerticalPropertyTypeIdentifier>())
44 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(RegisteredTypeNames.Add_GetRef(UFont::StaticClass()->GetFName()) , FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FText3DEditorFontPropertyTypeCustomization::MakeInstance) , MakeShared<FText3DEditorFontPropertyTypeIdentifier>())
48 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(RegisteredTypeNames.Add_GetRef(FUInt16Property::StaticClass()->GetFName()) , FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FText3DEditorCharacterPropertyTypeCustomization::MakeInstance) , MakeShared<FText3DEditorCharacterPropertyTypeIdentifier>())
52 Вызывает PropertyModule.RegisterCustomClassLayout(RegisteredTypeNames.Add_GetRef(UText3DComponent::StaticClass()->GetFName()) , FOnGetDetailCustomizationInstance::CreateStatic(&FText3DEditorTextComponentDetailCustomization::MakeInstance))
```

<a id="sym-912214"></a>

## FText3DEditorModule::ShutdownModule

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Text3DEditorModule.cpp, строка 56 · function

```
void FText3DEditorModule::ShutdownModule()
```

AST · строки 56–70

```
58 Вызывает FText3DEditorFontSelectorCommands::Unregister()
60 Если (FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>(TEXT("PropertyEditor")))
62   Перебор — for (const FName& RegisteredTypeName : RegisteredTypeNames)
64     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(RegisteredTypeName)
65     Вызывает PropertyModule->UnregisterCustomClassLayout(RegisteredTypeName)
69 Вызывает RegisteredTypeNames.Empty()
```

<a id="sym-912215"></a>

## FText3DEditorModule::FText3DEditorModule

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Text3DEditorModule.h, строка 12 · prototype

```
FText3DEditorModule::FText3DEditorModule()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-912216"></a>

## FText3DEditorModule::StartupModule

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Text3DEditorModule.h, строка 15 · prototype

```
void FText3DEditorModule::StartupModule()
```

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-912217"></a>

## FText3DEditorModule::ShutdownModule

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Text3DEditorModule.h, строка 16 · prototype

```
void FText3DEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0913.md#sym-912214)

<a id="sym-912218"></a>

## SText3DEditorFontField::Construct

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontField.cpp, строка 25 · function

```
void SText3DEditorFontField::Construct(const FArguments & InArgs)
```

AST · строки 25–103

```
27 Записывает в FontItemWeak значение InArgs._FontItem
29 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
31 Операция — ChildSlot [ SNew(SBox) .MinDesiredWidth(400.f) .MaxDesiredWidth(400.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Clipping(EWidgetClipping::ClipToBoundsAlways) // we don't want list elements to render outside the box .ToolTipText(this, &SText3DEditorFontField::GetFontTooltipText) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SScaleBox) .Visibility(InArgs._ShowFavoriteButton ? EVisibility::Visible : EVisibility::Collapsed) .Stretch(EStretch::ScaleToFit) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("ToggleFavorite", "Mark Font as Favorite")) .OnClicked(this, &SText3DEditorFontField::OnToggleFavoriteClicked) .Visibility(this, &SText3DEditorFontField::GetFavoriteVisibility) [ SNew(SImage) .ColorAndOpacity(this, &SText3DEditorFontField::GetToggleFavoriteColor) .Image(FAppStyle::GetBrush("Icons.Star")) .DesiredSizeOverride(Icon16x16) ] ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SAssignNew(LeftFontNameText, STextBlock) .ColorAndOpacity(FSlateColor(EStyleColor::White)) .Justification(ETextJustify::Left) .OverflowPolicy(ETextOverflowPolicy::Clip) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SAssignNew(RightFontNameText, STextBlock) .ColorAndOpacity(FSlateColor(EStyleColor::White)) .Justification(ETextJustify::Right) .OverflowPolicy(ETextOverflowPolicy::Clip) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SText3DEditorFontField::OnBrowseToAssetClicked) .ToolTipText(LOCTEXT( "BrowseButtonToolTipText", "Browse to Font asset in Content Browser")) .Visibility(this, &SText3DEditorFontField::GetLocallyAvailableIconVisibility) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.BrowseContent")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ]
102 Вызывает UpdateFont()
```

<a id="sym-912219"></a>

## SText3DEditorFontField::UpdateFont

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontField.cpp, строка 105 · function

```
void SText3DEditorFontField::UpdateFont()
```

AST · строки 105–130

```
107 Объявляет — const TSharedPtr<FString> FontItem = FontItemWeak.Pin();
109 Если (!FontItem.IsValid())
111   Завершает вызов без значения
114 Объявляет — const UText3DEditorFontSubsystem* FontEditorSubsystem = UText3DEditorFontSubsystem::Get();
115 Объявляет — const FText3DEditorFont* EditorFont = FontEditorSubsystem->GetEditorFont(*FontItem.Get());
117 Если (EditorFont && EditorFont->Font)
119   Вызывает LeftFontNameText->SetText(FText::FromString(EditorFont->FontName))
121   Вызывает RightFontNameText->SetText(FText::FromName(EditorFont->Font->LegacyFontName))
122   Вызывает RightFontNameText->SetVisibility(EditorFont->Font->LegacyFontName.IsNone() ? EVisibility::Collapsed : EVisibility::Visible)
124   Если (EditorFont->Font->GetCompositeFont())
126     Объявляет — FSlateFontInfo SlateFont(EditorFont->Font, UE::AvaTextEditor::Private::DefaultFontSize);
127     Вызывает LeftFontNameText->SetFont(SlateFont)
```

<a id="sym-912220"></a>

## SText3DEditorFontField::GetFavoriteState

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontField.cpp, строка 132 · function

```
ECheckBoxState SText3DEditorFontField::GetFavoriteState() const
```

AST · строки 132–143

```
134 Если (const TSharedPtr<FString> FontItem = FontItemWeak.Pin())
136   Если (const UText3DProjectSettings* Text3DSettings = UText3DProjectSettings::Get())
138     Возвращает Text3DSettings->GetFavoriteFonts().Contains(*FontItem.Get()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
142 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-912221"></a>

## SText3DEditorFontField::GetToggleFavoriteColor

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontField.cpp, строка 145 · function

```
FSlateColor SText3DEditorFontField::GetToggleFavoriteColor() const
```

AST · строки 145–148

```
147 Возвращает GetFavoriteState() == ECheckBoxState::Checked ? FSlateColor(EStyleColor::AccentBlue) : FSlateColor(EStyleColor::Foreground)
```

<a id="sym-912222"></a>

## SText3DEditorFontField::OnToggleFavoriteClicked

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontField.cpp, строка 150 · function

```
FReply SText3DEditorFontField::OnToggleFavoriteClicked()
```

AST · строки 150–175

```
152 Объявляет — const TSharedPtr<FString> FontItem = FontItemWeak.Pin();
154 Если (!FontItem.IsValid())
156   Возвращает FReply::Handled()
159 Объявляет — UText3DProjectSettings* Text3DSettings = UText3DProjectSettings::GetMutable();
160 Если (!Text3DSettings)
162   Возвращает FReply::Handled()
165 Если (GetFavoriteState() == ECheckBoxState::Checked)
167   Вызывает Text3DSettings->RemoveFavoriteFont(*FontItem.Get())
169 Иначе
171   Вызывает Text3DSettings->AddFavoriteFont(*FontItem.Get())
174 Возвращает FReply::Handled()
```

<a id="sym-912223"></a>

## SText3DEditorFontField::GetFavoriteVisibility

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontField.cpp, строка 177 · function

```
EVisibility SText3DEditorFontField::GetFavoriteVisibility() const
```

AST · строки 177–183

```
179 Возвращает IsHovered() || GetFavoriteState() == ECheckBoxState::Checked ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-912224"></a>

## SText3DEditorFontField::OnBrowseToAssetClicked

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontField.cpp, строка 185 · function

```
FReply SText3DEditorFontField::OnBrowseToAssetClicked() const
```

AST · строки 185–204

```
187 Объявляет — const TSharedPtr<FString> FontItem = FontItemWeak.Pin();
189 Если (!FontItem.IsValid())
191   Возвращает FReply::Handled()
194 Объявляет — UText3DEditorFontSubsystem* FontEditorSubsystem = UText3DEditorFontSubsystem::Get();
195 Объявляет — const FText3DEditorFont* EditorFont = FontEditorSubsystem->GetProjectFont(*FontItem.Get());
197 Если (EditorFont && EditorFont->Font)
199   Объявляет — const TArray<UObject*> ObjectsToFocus {EditorFont->Font};
200   Вызывает GEditor->SyncBrowserToObjects(ObjectsToFocus)
203 Возвращает FReply::Handled()
```

<a id="sym-912225"></a>

## SText3DEditorFontField::GetLocallyAvailableIconVisibility

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontField.cpp, строка 206 · function

```
EVisibility SText3DEditorFontField::GetLocallyAvailableIconVisibility() const
```

AST · строки 206–218

```
208 Объявляет — const TSharedPtr<FString> FontItem = FontItemWeak.Pin();
210 Если (!FontItem.IsValid())
212   Возвращает EVisibility::Collapsed
215 Объявляет — UText3DEditorFontSubsystem* FontEditorSubsystem = UText3DEditorFontSubsystem::Get();
216 Объявляет — const FText3DEditorFont* EditorFont = FontEditorSubsystem->GetProjectFont(*FontItem.Get());
217 Возвращает EditorFont && EditorFont->Font ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-912226"></a>

## SText3DEditorFontField::GetFontTooltipText

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontField.cpp, строка 220 · function

```
FText SText3DEditorFontField::GetFontTooltipText() const
```

AST · строки 220–228

```
222 Если (!GetLocallyAvailableIconVisibility().IsVisible())
224   Возвращает LOCTEXT("SelectToImportSystemFont", "Select and import system font into project")
227 Возвращает LOCTEXT("ProjectFontAvailable", "Select to use project font")
```

<a id="sym-912227"></a>

## SText3DEditorFontField::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontField.h, строка 18 · function

```
SText3DEditorFontField::SLATE_BEGIN_ARGS(SText3DEditorFontField)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-912228"></a>

## SText3DEditorFontField::SLATE_ARGUMENT

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontField.h, строка 19 · prototype

```
SText3DEditorFontField::SLATE_ARGUMENT(TSharedPtr<FString>,FontItem)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-912229"></a>

## SText3DEditorFontField::UpdateFont

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontField.h, строка 26 · prototype

```
void SText3DEditorFontField::UpdateFont()
```

[Разбор связанной реализации](symbols-0913.md#sym-912219)

<a id="sym-912230"></a>

## SText3DEditorFontField::OnToggleFavoriteClicked

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontField.h, строка 28 · prototype

```
FReply SText3DEditorFontField::OnToggleFavoriteClicked()
```

[Разбор связанной реализации](symbols-0913.md#sym-912222)

<a id="sym-912231"></a>

## SText3DEditorFontField::GetFavoriteState

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontField.h, строка 29 · prototype

```
ECheckBoxState SText3DEditorFontField::GetFavoriteState() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912220)

<a id="sym-912232"></a>

## SText3DEditorFontField::GetToggleFavoriteColor

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontField.h, строка 30 · prototype

```
FSlateColor SText3DEditorFontField::GetToggleFavoriteColor() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912221)

<a id="sym-912233"></a>

## SText3DEditorFontField::GetFavoriteVisibility

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontField.h, строка 31 · prototype

```
EVisibility SText3DEditorFontField::GetFavoriteVisibility() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912223)

<a id="sym-912234"></a>

## SText3DEditorFontField::OnBrowseToAssetClicked

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontField.h, строка 33 · prototype

```
FReply SText3DEditorFontField::OnBrowseToAssetClicked() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912224)

<a id="sym-912235"></a>

## SText3DEditorFontField::GetLocallyAvailableIconVisibility

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontField.h, строка 34 · prototype

```
EVisibility SText3DEditorFontField::GetLocallyAvailableIconVisibility() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912225)

<a id="sym-912236"></a>

## SText3DEditorFontField::GetFontTooltipText

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontField.h, строка 36 · prototype

```
FText SText3DEditorFontField::GetFontTooltipText() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912226)

<a id="sym-912237"></a>

## SText3DEditorFontSearchSettingsMenu::Construct

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSearchSettingsMenu.cpp, строка 13 · function

```
void SText3DEditorFontSearchSettingsMenu::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 13–37

```
15 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
16 Вызывает check(ToolMenus)
18 Вызывает BindCommands()
20 Объявляет — static const FName FontSearchSettingsToolbar = TEXT("FontSearchSettingsToolbar");
21 Если (!ToolMenus->IsMenuRegistered(FontSearchSettingsToolbar))
23   Объявляет — UToolMenu* ToolBar = ToolMenus->RegisterMenu(FontSearchSettingsToolbar, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
24   Вызывает ToolBar->SetStyleSet(&FAppStyle::Get())
25   Записывает в ToolBar->StyleName значение "ViewportLayoutToolbar"
27   Объявляет — const FText3DEditorFontSelectorCommands& FontSelectorCommands = FText3DEditorFontSelectorCommands::Get();
28   Вызывает ToolBar->AddMenuEntry(TEXT("ShowMonospacedFonts"), FToolMenuEntry::InitToolBarButton(FontSelectorCommands.ShowMonospacedFonts))
29   Вызывает ToolBar->AddMenuEntry(TEXT("ShowBoldFonts"), FToolMenuEntry::InitToolBarButton(FontSelectorCommands.ShowBoldFonts))
30   Вызывает ToolBar->AddMenuEntry(TEXT("ShowItalicFonts"), FToolMenuEntry::InitToolBarButton(FontSelectorCommands.ShowItalicFonts))
33 Операция — ChildSlot [ ToolMenus->GenerateWidget(FontSearchSettingsToolbar, FToolMenuContext(CommandList)) ]
```

<a id="sym-912238"></a>

## SText3DEditorFontSearchSettingsMenu::BindCommands

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSearchSettingsMenu.cpp, строка 39 · function

```
void SText3DEditorFontSearchSettingsMenu::BindCommands()
```

AST · строки 39–62

```
41 Объявляет — const FText3DEditorFontSelectorCommands& FontSelectorCommands = FText3DEditorFontSelectorCommands::Get();
43 Записывает в CommandList значение MakeShared<FUICommandList>()
46 Вызывает CommandList->MapAction(FontSelectorCommands.ShowMonospacedFonts , FExecuteAction::CreateSP(this, &SText3DEditorFontSearchSettingsMenu::ShowMonospacedToggle_Execute) , FCanExecuteAction::CreateSP(this, &SText3DEditorFontSearchSettingsMenu::ShowMonospacedToggle_CanExecute) , FIsActionChecked::CreateSP(this, &SText3DEditorFontSearchSettingsMenu::ShowMonospacedToggle_IsChecked))
52 Вызывает CommandList->MapAction(FontSelectorCommands.ShowBoldFonts , FExecuteAction::CreateSP(this, &SText3DEditorFontSearchSettingsMenu::ShowBoldToggle_Execute) , FCanExecuteAction::CreateSP(this, &SText3DEditorFontSearchSettingsMenu::ShowBoldToggle_CanExecute) , FIsActionChecked::CreateSP(this, &SText3DEditorFontSearchSettingsMenu::ShowBoldToggle_IsChecked))
58 Вызывает CommandList->MapAction(FontSelectorCommands.ShowItalicFonts , FExecuteAction::CreateSP(this, &SText3DEditorFontSearchSettingsMenu::ShowItalicToggle_Execute) , FCanExecuteAction::CreateSP(this, &SText3DEditorFontSearchSettingsMenu::ShowItalicToggle_CanExecute) , FIsActionChecked::CreateSP(this, &SText3DEditorFontSearchSettingsMenu::ShowItalicToggle_IsChecked))
```

<a id="sym-912239"></a>

## SText3DEditorFontSearchSettingsMenu::ShowMonospacedToggle_IsChecked

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSearchSettingsMenu.cpp, строка 64 · function

```
bool SText3DEditorFontSearchSettingsMenu::ShowMonospacedToggle_IsChecked()
```

AST · строки 64–72

```
66 Если (const UText3DProjectSettings* Text3DSettings = UText3DProjectSettings::Get())
68   Возвращает Text3DSettings->GetShowOnlyMonospaced()
71 Возвращает false
```

<a id="sym-912240"></a>

## SText3DEditorFontSearchSettingsMenu::ShowBoldToggle_IsChecked

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSearchSettingsMenu.cpp, строка 74 · function

```
bool SText3DEditorFontSearchSettingsMenu::ShowBoldToggle_IsChecked()
```

AST · строки 74–82

```
76 Если (const UText3DProjectSettings* Text3DSettings = UText3DProjectSettings::Get())
78   Возвращает Text3DSettings->GetShowOnlyBold()
81 Возвращает false
```

<a id="sym-912241"></a>

## SText3DEditorFontSearchSettingsMenu::ShowItalicToggle_IsChecked

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSearchSettingsMenu.cpp, строка 84 · function

```
bool SText3DEditorFontSearchSettingsMenu::ShowItalicToggle_IsChecked()
```

AST · строки 84–92

```
86 Если (const UText3DProjectSettings* Text3DSettings = UText3DProjectSettings::Get())
88   Возвращает Text3DSettings->GetShowOnlyItalic()
91 Возвращает false
```

<a id="sym-912242"></a>

## SText3DEditorFontSearchSettingsMenu::ShowMonospacedToggle_Execute

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSearchSettingsMenu.cpp, строка 94 · function

```
void SText3DEditorFontSearchSettingsMenu::ShowMonospacedToggle_Execute()
```

AST · строки 94–100

```
96 Если (UText3DProjectSettings* Text3DSettings = UText3DProjectSettings::GetMutable())
98   Вызывает Text3DSettings->SetShowOnlyMonospaced(!Text3DSettings->GetShowOnlyMonospaced())
```

<a id="sym-912243"></a>

## SText3DEditorFontSearchSettingsMenu::ShowBoldToggle_Execute

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSearchSettingsMenu.cpp, строка 102 · function

```
void SText3DEditorFontSearchSettingsMenu::ShowBoldToggle_Execute()
```

AST · строки 102–108

```
104 Если (UText3DProjectSettings* Text3DSettings = UText3DProjectSettings::GetMutable())
106   Вызывает Text3DSettings->SetShowOnlyBold(!Text3DSettings->GetShowOnlyBold())
```

<a id="sym-912244"></a>

## SText3DEditorFontSearchSettingsMenu::ShowItalicToggle_Execute

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSearchSettingsMenu.cpp, строка 110 · function

```
void SText3DEditorFontSearchSettingsMenu::ShowItalicToggle_Execute()
```

AST · строки 110–116

```
112 Если (UText3DProjectSettings* Text3DSettings = UText3DProjectSettings::GetMutable())
114   Вызывает Text3DSettings->SetShowOnlyItalic(!Text3DSettings->GetShowOnlyItalic())
```

<a id="sym-912245"></a>

## SText3DEditorFontSearchSettingsMenu::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSearchSettingsMenu.h, строка 14 · function

```
SText3DEditorFontSearchSettingsMenu::SLATE_BEGIN_ARGS(SText3DEditorFontSearchSettingsMenu)
```

AST · строки 14–15

```
15 Пустое тело функции.
```

<a id="sym-912246"></a>

## SText3DEditorFontSearchSettingsMenu::SLATE_END_ARGS

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSearchSettingsMenu.h, строка 16 · prototype

```
SText3DEditorFontSearchSettingsMenu::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-912247"></a>

## SText3DEditorFontSearchSettingsMenu::BindCommands

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSearchSettingsMenu.h, строка 21 · prototype

```
void SText3DEditorFontSearchSettingsMenu::BindCommands()
```

[Разбор связанной реализации](symbols-0913.md#sym-912238)

<a id="sym-912248"></a>

## SText3DEditorFontSearchSettingsMenu::ShowMonospacedToggle_IsChecked

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSearchSettingsMenu.h, строка 23 · prototype

```
bool SText3DEditorFontSearchSettingsMenu::ShowMonospacedToggle_IsChecked()
```

[Разбор связанной реализации](symbols-0913.md#sym-912239)

<a id="sym-912249"></a>

## SText3DEditorFontSearchSettingsMenu::ShowBoldToggle_IsChecked

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSearchSettingsMenu.h, строка 24 · prototype

```
bool SText3DEditorFontSearchSettingsMenu::ShowBoldToggle_IsChecked()
```

[Разбор связанной реализации](symbols-0913.md#sym-912240)

<a id="sym-912250"></a>

## SText3DEditorFontSearchSettingsMenu::ShowItalicToggle_IsChecked

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSearchSettingsMenu.h, строка 25 · prototype

```
bool SText3DEditorFontSearchSettingsMenu::ShowItalicToggle_IsChecked()
```

[Разбор связанной реализации](symbols-0913.md#sym-912241)

<a id="sym-912251"></a>

## SText3DEditorFontSearchSettingsMenu::ShowMonospacedToggle_Execute

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSearchSettingsMenu.h, строка 27 · prototype

```
void SText3DEditorFontSearchSettingsMenu::ShowMonospacedToggle_Execute()
```

[Разбор связанной реализации](symbols-0913.md#sym-912242)

<a id="sym-912252"></a>

## SText3DEditorFontSearchSettingsMenu::ShowBoldToggle_Execute

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSearchSettingsMenu.h, строка 28 · prototype

```
void SText3DEditorFontSearchSettingsMenu::ShowBoldToggle_Execute()
```

[Разбор связанной реализации](symbols-0913.md#sym-912243)

<a id="sym-912253"></a>

## SText3DEditorFontSearchSettingsMenu::ShowItalicToggle_Execute

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSearchSettingsMenu.h, строка 29 · prototype

```
void SText3DEditorFontSearchSettingsMenu::ShowItalicToggle_Execute()
```

[Разбор связанной реализации](symbols-0913.md#sym-912244)

<a id="sym-912254"></a>

## SText3DEditorFontSearchSettingsMenu::ShowMonospacedToggle_CanExecute

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSearchSettingsMenu.h, строка 31 · function

```
bool SText3DEditorFontSearchSettingsMenu::ShowMonospacedToggle_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–34

```
33 Возвращает true
```

<a id="sym-912255"></a>

## SText3DEditorFontSearchSettingsMenu::ShowBoldToggle_CanExecute

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSearchSettingsMenu.h, строка 36 · function

```
bool SText3DEditorFontSearchSettingsMenu::ShowBoldToggle_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–39

```
38 Возвращает true
```

<a id="sym-912256"></a>

## SText3DEditorFontSearchSettingsMenu::ShowItalicToggle_CanExecute

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSearchSettingsMenu.h, строка 41 · function

```
bool SText3DEditorFontSearchSettingsMenu::ShowItalicToggle_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–44

```
43 Возвращает true
```

<a id="sym-912257"></a>

## UE::Private::Text3D::SFontSelectorRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 38 · function

```
UE::Private::Text3D::SFontSelectorRow::SLATE_BEGIN_ARGS(SFontSelectorRow)
```

AST · строки 38–42

```
39 Инициализирует — : _Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("ComboBox.Row")) , _Content() , _Padding(FMargin(0))
42 Пустое тело функции.
```

<a id="sym-912258"></a>

## UE::Private::Text3D::SFontSelectorRow::SLATE_STYLE_ARGUMENT

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 43 · function

```
UE::Private::Text3D::SFontSelectorRow::SLATE_STYLE_ARGUMENT(FTableRowStyle,Style)
```

Границы Ctags · строки 43–60

```
50 Вызывает STableRow<TSharedPtr<FString>>::Construct( STableRow<TSharedPtr<FString>>::FArguments() .Style(InArgs._Style) .Padding(InArgs._Padding) .Content() [ InArgs._Content.Widget ] , InOwnerTable )
```

<a id="sym-912259"></a>

## SText3DEditorFontSelector::~SText3DEditorFontSelector

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 64 · function

```
SText3DEditorFontSelector::~SText3DEditorFontSelector()
```

AST · строки 64–70

```
66 Если (UObjectInitialized())
68   Вызывает UnbindDelegates()
```

<a id="sym-912260"></a>

## SText3DEditorFontSelector::Construct

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 72 · function

```
void SText3DEditorFontSelector::Construct(const FArguments & InArgs,const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 72–217

```
74 Записывает в FontPropertyHandle значение InPropertyHandle
76 Вызывает FontPropertyHandle->SetOnPropertyResetToDefault(FSimpleDelegate::CreateSP(this, &SText3DEditorFontSelector::OnPropertyResetToDefault))
78 Объявляет — const TSharedPtr<SWidget> ComboBoxMenuContent = SNew(SBorder) .Padding(2.0f) .BorderBackgroundColor(FSlateColor(EStyleColor::AccentBlue)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(7.0f, 6.0f) .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(SearchBox, SSearchBox) .OnTextChanged(this, &SText3DEditorFontSelector::OnFilterTextChanged) .OnKeyDownHandler(this, &SText3DEditorFontSelector::OnSearchFieldKeyDown) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SText3DEditorFontSearchSettingsMenu) ] ] // FAVORITE FONTS SECTION // + SVerticalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Center) .Padding(2.0f) [ SAssignNew(FavoriteSeparator, SBox) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SAssignNew(FavoriteLabel, STextBlock) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .MaxDesiredHeight(200.0f) .VAlign(VAlign_Fill) [ SAssignNew(FavoriteFontsListView, SListView<TSharedPtr<FString>>) .ListItemsSource(&FavoriteFontsItems) .OnGenerateRow(this, &SText3DEditorFontSelector::GenerateMenuItemRow) .OnSelectionChanged(this, &SText3DEditorFontSelector::OnFavoriteFontItemSelectionChanged) .SelectionMode(ESelectionMode::Single) .ConsumeMouseWheel(EConsumeMouseWheel::Always) ] ] // PROJECT FONTS SECTION // + SVerticalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Center) .Padding(2.0f) [ SAssignNew(ProjectSeparator, SBox) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SAssignNew(ProjectLabel, STextBlock) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .MaxDesiredHeight(200.0f) .VAlign(VAlign_Fill) [ SAssignNew(ProjectFontsListView, SListView<TSharedPtr<FString>>) .ListItemsSource(&ProjectFontsItems) .OnGenerateRow(this, &SText3DEditorFontSelector::GenerateMenuItemRow) .OnSelectionChanged(this, &SText3DEditorFontSelector::OnProjectFontItemSelectionChanged) .SelectionMode(ESelectionMode::Single) .ConsumeMouseWheel(EConsumeMouseWheel::Always) ] ] // SYSTEM FONTS SECTION // + SVerticalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Center) .Padding(2.0f) [ SAssignNew(SystemSeparator, SBox) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SAssignNew(SystemLabel, STextBlock) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .MaxDesiredHeight(200.0f) .VAlign(VAlign_Fill) [ SAssignNew(SystemFontsListView, SListView<TSharedPtr<FString>>) .ListItemsSource(&SystemFontItems) .OnGenerateRow(this, &SText3DEditorFontSelector::GenerateMenuItemRow) .OnSelectionChanged(this, &SText3DEditorFontSelector::OnSystemFontItemSelectionChanged) .SelectionMode(ESelectionMode::Single) .ConsumeMouseWheel(EConsumeMouseWheel::Always) ] ] ];
190 Операция — ChildSlot .Padding(0.f) [ SAssignNew(ComboButton, SComboButton) .CollapseMenuOnParentFocus(true) .Method(EPopupMethod::UseCurrentWindow) .MenuPlacement(EMenuPlacement::MenuPlacement_MenuLeft) .ContentPadding(0.f) .ButtonContent() [ SAssignNew(FontContainer, SBox) .Padding(0.f) ] .MenuContent() [ ComboBoxMenuContent.ToSharedRef() ] .HasDownArrow(true) .IsFocusable(true) .ForegroundColor(FSlateColor(EStyleColor::Dropdown)) .OnMenuOpenChanged(this, &SText3DEditorFontSelector::OnMenuOpenChanged) ]
213 Вызывает UnbindDelegates()
214 Вызывает BindDelegates()
216 Вызывает UpdateItems()
```

<a id="sym-912261"></a>

## SText3DEditorFontSelector::UpdateSeparatorsVisibility

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 219 · function

```
void SText3DEditorFontSelector::UpdateSeparatorsVisibility() const
```

AST · строки 219–250

```
221 Если (SystemFontItems.IsEmpty())
223   Вызывает SystemSeparator->SetVisibility(EVisibility::Collapsed)
225 Иначе
227   Вызывает SystemSeparator->SetVisibility(EVisibility::Visible)
228   Вызывает SystemLabel->SetText(GetSystemFontLabel())
231 Если (FavoriteFontsItems.IsEmpty())
233   Вызывает FavoriteSeparator->SetVisibility(EVisibility::Collapsed)
235 Иначе
237   Вызывает FavoriteSeparator->SetVisibility(EVisibility::Visible)
238   Вызывает FavoriteLabel->SetText(GetFavoriteFontLabel())
241 Если (ProjectFontsItems.IsEmpty())
243   Вызывает ProjectSeparator->SetVisibility(EVisibility::Collapsed)
245 Иначе
247   Вызывает ProjectSeparator->SetVisibility(EVisibility::Visible)
248   Вызывает ProjectLabel->SetText(GetProjectFontLabel())
```

<a id="sym-912262"></a>

## SText3DEditorFontSelector::BindDelegates

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 252 · function

```
void SText3DEditorFontSelector::BindDelegates()
```

AST · строки 252–266

```
254 Если (UText3DEditorFontSubsystem* FontSubsystem = UText3DEditorFontSubsystem::Get())
256   Вызывает FontSubsystem->OnProjectFontRegistered().AddSP(this, &SText3DEditorFontSelector::OnProjectFontRegistered)
257   Вызывает FontSubsystem->OnProjectFontUnregistered().AddSP(this, &SText3DEditorFontSelector::OnProjectFontUnregistered)
258   Вызывает FontSubsystem->OnSystemFontRegistered().AddSP(this, &SText3DEditorFontSelector::OnSystemFontRegistered)
259   Вызывает FontSubsystem->OnSystemFontUnregistered().AddSP(this, &SText3DEditorFontSelector::OnSystemFontUnregistered)
262 Если (UText3DProjectSettings* Text3DSettings = UText3DProjectSettings::GetMutable())
264   Вызывает Text3DSettings->OnSettingChanged().AddSP(this, &SText3DEditorFontSelector::OnSettingsChanged)
```

<a id="sym-912263"></a>

## SText3DEditorFontSelector::UnbindDelegates

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 268 · function

```
void SText3DEditorFontSelector::UnbindDelegates() const
```

AST · строки 268–282

```
270 Если (UText3DEditorFontSubsystem* FontSubsystem = UText3DEditorFontSubsystem::Get())
272   Вызывает FontSubsystem->OnProjectFontRegistered().RemoveAll(this)
273   Вызывает FontSubsystem->OnProjectFontUnregistered().RemoveAll(this)
274   Вызывает FontSubsystem->OnSystemFontRegistered().RemoveAll(this)
275   Вызывает FontSubsystem->OnSystemFontUnregistered().RemoveAll(this)
278 Если (UText3DProjectSettings* Text3DSettings = UText3DProjectSettings::GetMutable())
280   Вызывает Text3DSettings->OnSettingChanged().RemoveAll(this)
```

<a id="sym-912264"></a>

## SText3DEditorFontSelector::UpdateItems

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 284 · function

```
void SText3DEditorFontSelector::UpdateItems()
```

AST · строки 284–378

```
286 Объявляет — const UText3DEditorFontSubsystem* Text3DFontSubsystem = UText3DEditorFontSubsystem::Get();
288 Объявляет — TArray<FString> FavoriteFontNames = Text3DFontSubsystem->GetFavoriteFontNames();
289 Объявляет — TArray<FString> SystemFontNames = Text3DFontSubsystem->GetSystemFontNames();
290 Объявляет — TArray<FString> ProjectFontNames = Text3DFontSubsystem->GetProjectFontNames();
293 Вызывает ApplyItemFilters(FavoriteFontNames)
294 Вызывает ApplyItemFilters(SystemFontNames)
295 Вызывает ApplyItemFilters(ProjectFontNames)
298 Цикл — for (TArray<TSharedPtr<FString>>::TIterator It(FavoriteFontsItems); It; ++It)
300   Если (!It->IsValid())
302     Вызывает It.RemoveCurrent()
305   Объявляет — const FString& Item = *It->Get();
306   Если (!FavoriteFontNames.Contains(Item))
308     Вызывает It.RemoveCurrent()
310   Иначе
312     Вызывает FavoriteFontNames.Remove(Item)
316 Цикл — for (TArray<TSharedPtr<FString>>::TIterator It(ProjectFontsItems); It; ++It)
318   Если (!It->IsValid())
320     Вызывает It.RemoveCurrent()
323   Объявляет — const FString& Item = *It->Get();
324   Если (!ProjectFontNames.Contains(Item))
326     Вызывает It.RemoveCurrent()
328   Иначе
330     Вызывает ProjectFontNames.Remove(Item)
334 Цикл — for (TArray<TSharedPtr<FString>>::TIterator It(SystemFontItems); It; ++It)
336   Если (!It->IsValid())
338     Вызывает It.RemoveCurrent()
341   Объявляет — const FString& Item = *It->Get();
342   Если (!SystemFontNames.Contains(Item))
344     Вызывает It.RemoveCurrent()
346   Иначе
348     Вызывает SystemFontNames.Remove(Item)
353 Перебор — for (const FString& FavoriteFontName : FavoriteFontNames)
355   Вызывает FavoriteFontsItems.Add(MakeShared<FString>(FavoriteFontName))
358 Перебор — for (const FString& ProjectFontName : ProjectFontNames)
360   Вызывает ProjectFontsItems.Add(MakeShared<FString>(ProjectFontName))
363 Перебор — for (const FString& SystemFontName : SystemFontNames)
365   Вызывает SystemFontItems.Add(MakeShared<FString>(SystemFontName))
368 Вызывает UpdateSelectedItem()
369 Вызывает UpdateSeparatorsVisibility()
371 Вызывает FavoriteFontsListView->ClearSelection()
372 Вызывает ProjectFontsListView->ClearSelection()
373 Вызывает SystemFontsListView->ClearSelection()
375 Вызывает FavoriteFontsListView->RequestListRefresh()
376 Вызывает ProjectFontsListView->RequestListRefresh()
377 Вызывает SystemFontsListView->RequestListRefresh()
```

<a id="sym-912265"></a>

## SText3DEditorFontSelector::ApplyItemFilters

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 380 · function

```
void SText3DEditorFontSelector::ApplyItemFilters(TArray<FString> & OutFilteredFontItems) const
```

AST · строки 380–420

```
382 Объявляет — const FString SearchText = SearchBox->GetText().ToString();
383 Объявляет — UText3DEditorFontSubsystem* Text3DFontSubsystem = UText3DEditorFontSubsystem::Get();
384 Объявляет — const UText3DProjectSettings* Text3DSettings = UText3DProjectSettings::Get();
386 Цикл — for (TArray<FString>::TIterator It(OutFilteredFontItems); It; ++It)
388   Объявляет — const FString& Item = *It;
389   Если (!SearchText.IsEmpty() && !Item.Contains(SearchText))
391     Вызывает It.RemoveCurrent()
392     Переходит к следующей итерации — continue;
395   Объявляет — const FText3DEditorFont* EditorFont = Text3DFontSubsystem->GetEditorFont(Item);
396   Если (!EditorFont)
398     Вызывает It.RemoveCurrent()
399     Переходит к следующей итерации — continue;
402   Если (Text3DSettings->GetShowOnlyMonospaced() && !EnumHasAnyFlags(EditorFont->FontStyleFlags, EText3DFontStyleFlags::Monospace))
404     Вызывает It.RemoveCurrent()
405     Переходит к следующей итерации — continue;
408   Если (Text3DSettings->GetShowOnlyBold() && !EnumHasAnyFlags(EditorFont->FontStyleFlags, EText3DFontStyleFlags::Bold))
410     Вызывает It.RemoveCurrent()
411     Переходит к следующей итерации — continue;
414   Если (Text3DSettings->GetShowOnlyItalic() && !EnumHasAnyFlags(EditorFont->FontStyleFlags, EText3DFontStyleFlags::Italic))
416     Вызывает It.RemoveCurrent()
417     Переходит к следующей итерации — continue;
```

<a id="sym-912266"></a>

## SText3DEditorFontSelector::OnProjectFontRegistered

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 422 · function

```
void SText3DEditorFontSelector::OnProjectFontRegistered(const FString & InFontName)
```

Передаёт управление UpdateItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 422–425

```
424 Вызывает UpdateItems()
```

<a id="sym-912267"></a>

## SText3DEditorFontSelector::OnProjectFontUnregistered

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 427 · function

```
void SText3DEditorFontSelector::OnProjectFontUnregistered(const FString & InFontName)
```

Передаёт управление UpdateItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 427–430

```
429 Вызывает UpdateItems()
```

<a id="sym-912268"></a>

## SText3DEditorFontSelector::OnSystemFontRegistered

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 432 · function

```
void SText3DEditorFontSelector::OnSystemFontRegistered(const FString & String)
```

Передаёт управление UpdateItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 432–435

```
434 Вызывает UpdateItems()
```

<a id="sym-912269"></a>

## SText3DEditorFontSelector::OnSystemFontUnregistered

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 437 · function

```
void SText3DEditorFontSelector::OnSystemFontUnregistered(const FString & String)
```

Передаёт управление UpdateItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 437–440

```
439 Вызывает UpdateItems()
```

<a id="sym-912270"></a>

## SText3DEditorFontSelector::OnSettingsChanged

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 442 · function

```
void SText3DEditorFontSelector::OnSettingsChanged(UObject *,FPropertyChangedEvent &)
```

Передаёт управление UpdateItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 442–445

```
444 Вызывает UpdateItems()
```

<a id="sym-912271"></a>

## SText3DEditorFontSelector::OnFavoriteFontItemSelectionChanged

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 447 · function

```
void SText3DEditorFontSelector::OnFavoriteFontItemSelectionChanged(TSharedPtr<FString> InItem,ESelectInfo::Type InSelectInfo)
```

Передаёт управление OnFontItemSelectionChanged с аргументами InItem, InSelectInfo. Сам вызов записан как отдельная инструкция.

AST · строки 447–450

```
449 Вызывает OnFontItemSelectionChanged(InItem, InSelectInfo)
```

<a id="sym-912272"></a>

## SText3DEditorFontSelector::OnProjectFontItemSelectionChanged

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 452 · function

```
void SText3DEditorFontSelector::OnProjectFontItemSelectionChanged(TSharedPtr<FString> InItem,ESelectInfo::Type InSelectInfo)
```

Передаёт управление OnFontItemSelectionChanged с аргументами InItem, InSelectInfo. Сам вызов записан как отдельная инструкция.

AST · строки 452–455

```
454 Вызывает OnFontItemSelectionChanged(InItem, InSelectInfo)
```

<a id="sym-912273"></a>

## SText3DEditorFontSelector::OnSystemFontItemSelectionChanged

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 457 · function

```
void SText3DEditorFontSelector::OnSystemFontItemSelectionChanged(TSharedPtr<FString> InItem,ESelectInfo::Type InSelectInfo)
```

Передаёт управление OnFontItemSelectionChanged с аргументами InItem, InSelectInfo. Сам вызов записан как отдельная инструкция.

AST · строки 457–460

```
459 Вызывает OnFontItemSelectionChanged(InItem, InSelectInfo)
```

<a id="sym-912274"></a>

## SText3DEditorFontSelector::OnSearchFieldKeyDown

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 462 · function

```
FReply SText3DEditorFontSelector::OnSearchFieldKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 462–471

```
464 Если (InKeyEvent.GetKey() == EKeys::Escape)
466   Вызывает FSlateApplication::Get().DismissAllMenus()
467   Возвращает FReply::Handled()
470 Возвращает FReply::Unhandled()
```

<a id="sym-912275"></a>

## SText3DEditorFontSelector::GenerateMenuItemRow

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 473 · function

```
TSharedRef<ITableRow> SText3DEditorFontSelector::GenerateMenuItemRow(TSharedPtr<FString> InItem,const TSharedRef<STableViewBase> & InOwnerTable) const
```

AST · строки 473–483

```
475 Возвращает SNew(UE::Private::Text3D::SFontSelectorRow, InOwnerTable) .Padding(FMargin(5.f)) .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("ComboBox.Row")) [ SNew(SText3DEditorFontField) .FontItem(InItem) .ShowFavoriteButton(true) ]
```

<a id="sym-912276"></a>

## SText3DEditorFontSelector::OnMenuOpenChanged

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 485 · function

```
void SText3DEditorFontSelector::OnMenuOpenChanged(bool bInOpen)
```

AST · строки 485–493

```
487 Если (bInOpen)
489   Вызывает SystemFontsListView->ClearSelection()
490   Вызывает ProjectFontsListView->ClearSelection()
491   Вызывает FavoriteFontsListView->ClearSelection()
```

<a id="sym-912277"></a>

## SText3DEditorFontSelector::GetFavoriteFontLabel

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 495 · function

```
FText SText3DEditorFontSelector::GetFavoriteFontLabel() const
```

AST · строки 495–498

```
497 Возвращает FText::FromString(TEXT("Favorite ") + FString::FromInt(FavoriteFontsItems.Num()))
```

<a id="sym-912278"></a>

## SText3DEditorFontSelector::GetProjectFontLabel

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 500 · function

```
FText SText3DEditorFontSelector::GetProjectFontLabel() const
```

AST · строки 500–503

```
502 Возвращает FText::FromString(TEXT("Project ") + FString::FromInt(ProjectFontsItems.Num()))
```

<a id="sym-912279"></a>

## SText3DEditorFontSelector::GetSystemFontLabel

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 505 · function

```
FText SText3DEditorFontSelector::GetSystemFontLabel() const
```

AST · строки 505–508

```
507 Возвращает FText::FromString(TEXT("System ") + FString::FromInt(SystemFontItems.Num()))
```

<a id="sym-912280"></a>

## SText3DEditorFontSelector::OnFontItemSelectionChanged

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 510 · function

```
void SText3DEditorFontSelector::OnFontItemSelectionChanged(TSharedPtr<FString> InItem,ESelectInfo::Type SelectInfo)
```

AST · строки 510–542

```
512 Если (!InItem || SelectInfo == ESelectInfo::Type::OnNavigation)
514   Завершает вызов без значения
517 Объявляет — bool bNeedImport = false;
518 Если (ProjectFontsItems.Contains(InItem))
520   Записывает в bNeedImport значение false
522 Иначе
522   Если (SystemFontItems.Contains(InItem))
524     Записывает в bNeedImport значение true
527 Объявляет — UText3DEditorFontSubsystem* FontSubsystem = UText3DEditorFontSubsystem::Get();
528 Объявляет — const FText3DEditorFont* EditorFont = FontSubsystem->GetEditorFont(*InItem.Get());
530 Если (EditorFont && EditorFont->Font)
532   Если (bNeedImport || EnumHasAnyFlags(EditorFont->FontLocationFlags, EText3DEditorFontLocationFlags::System))
534     Вызывает FontSubsystem->ImportSystemFont(EditorFont->FontName)
537   Вызывает FontPropertyHandle->SetValue(EditorFont->Font)
538   Вызывает UpdateSelectedItem()
541 Вызывает ComboButton->SetIsOpen(false)
```

<a id="sym-912281"></a>

## SText3DEditorFontSelector::OnPropertyResetToDefault

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 544 · function

```
void SText3DEditorFontSelector::OnPropertyResetToDefault()
```

AST · строки 544–551

```
546 Если (const UText3DProjectSettings* Text3DSettings = UText3DProjectSettings::Get())
548   Вызывает FontPropertyHandle->SetValue(Text3DSettings->GetFallbackFont())
549   Вызывает UpdateSelectedItem()
```

<a id="sym-912282"></a>

## SText3DEditorFontSelector::UpdateSelectedItem

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 553 · function

```
void SText3DEditorFontSelector::UpdateSelectedItem()
```

AST · строки 553–650

```
555 Если (!FontPropertyHandle.IsValid())
557   Завершает вызов без значения
560 Объявляет — UFont* SelectedFont = nullptr;
561 Объявляет — bool bMultiSelect = false;
563 Объявляет — TArray<FString> FontObjectPaths;
564 Вызывает FontPropertyHandle->GetPerObjectValues(FontObjectPaths)
566 Перебор — for (TEnumerateRef<FString> FontObjectPath : EnumerateRange(FontObjectPaths))
568   Объявляет — UFont* Font = FindObject<UFont>(nullptr, **FontObjectPath);
570   Если (FontObjectPath.GetIndex() == 0)
572     Записывает в SelectedFont значение Font
575   Если (Font != SelectedFont)
577     Записывает в SelectedFont значение nullptr
578     Записывает в bMultiSelect значение true
579     Выходит из ближайшего цикла или switch — break;
583 Объявляет — UText3DEditorFontSubsystem* Text3DFontSubsystem = UText3DEditorFontSubsystem::Get();
585 Если (!SelectedFont)
587   Если (bMultiSelect)
589     Вызывает FontContainer->SetContent( SNew(STextBlock) .ColorAndOpacity(FSlateColor(EStyleColor::White)) .Text(FText::FromString("Multiple Values")) )
595   Иначе
597     Вызывает FontContainer->SetContent( SNew(STextBlock) .ColorAndOpacity(FSlateColor(EStyleColor::White)) .Text(FText::FromString("No Font Selected")) )
604 Иначе
604   Если (const FText3DEditorFont* Font = Text3DFontSubsystem->FindEditorFont(SelectedFont))
606     Объявляет — TSharedPtr<FString>* FoundItem = nullptr;
608     Если (EnumHasAnyFlags(Font->FontLocationFlags, EText3DEditorFontLocationFlags::Project))
610       Записывает в FoundItem значение ProjectFontsItems.FindByPredicate([Font](const TSharedPtr<FString>& InFontItem) { return InFontItem.IsValid() && (*InFontItem.Get()) == Font->FontName; })
615       Если (FoundItem)
617         Вызывает ProjectFontsListView->RequestNavigateToItem(*FoundItem)
620     Иначе
620       Если (EnumHasAnyFlags(Font->FontLocationFlags, EText3DEditorFontLocationFlags::System))
622         Записывает в FoundItem значение SystemFontItems.FindByPredicate([Font](const TSharedPtr<FString>& InFontItem) { return InFontItem.IsValid() && (*InFontItem.Get()) == Font->FontName; })
627         Если (FoundItem)
629           Вызывает SystemFontsListView->RequestNavigateToItem(*FoundItem)
633     Если (FoundItem)
635       Вызывает FontContainer->SetContent( SNew(SText3DEditorFontField) .FontItem(*FoundItem) .ShowFavoriteButton(false) )
642   Иначе
644     Вызывает FontContainer->SetContent( SNew(STextBlock) .ColorAndOpacity(FSlateColor(EStyleColor::White)) .Text(FText::FromString("Unknown Font")) )
```

<a id="sym-912283"></a>

## SText3DEditorFontSelector::UpdateSelectedItem::__anonf9202edf0102

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 611 · function

```
SText3DEditorFontSelector::UpdateSelectedItem::__anonf9202edf0102(const TSharedPtr<FString>& InFontItem)
```

Лямбда AST · строки 611–613

```
610 Захват лямбды — [Font]
612 Возвращает InFontItem.IsValid() && (*InFontItem.Get()) == Font->FontName
```

<a id="sym-912284"></a>

## SText3DEditorFontSelector::UpdateSelectedItem::__anonf9202edf0202

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 623 · function

```
SText3DEditorFontSelector::UpdateSelectedItem::__anonf9202edf0202(const TSharedPtr<FString>& InFontItem)
```

Лямбда AST · строки 623–625

```
622 Захват лямбды — [Font]
624 Возвращает InFontItem.IsValid() && (*InFontItem.Get()) == Font->FontName
```

<a id="sym-912285"></a>

## SText3DEditorFontSelector::OnFilterTextChanged

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.cpp, строка 652 · function

```
void SText3DEditorFontSelector::OnFilterTextChanged(const FText & Text)
```

Передаёт управление UpdateItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 652–655

```
654 Вызывает UpdateItems()
```

<a id="sym-912286"></a>

## SText3DEditorFontSelector::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.h, строка 21 · function

```
SText3DEditorFontSelector::SLATE_BEGIN_ARGS(SText3DEditorFontSelector)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-912287"></a>

## SText3DEditorFontSelector::~SText3DEditorFontSelector

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.h, строка 25 · prototype

```
SLATE_END_ARGS () SText3DEditorFontSelector::~SText3DEditorFontSelector()
```

Реализация для этой записи пока не установлена.

<a id="sym-912288"></a>

## SText3DEditorFontSelector::Construct

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.h, строка 27 · prototype

```
void SText3DEditorFontSelector::Construct(const FArguments & InArgs,const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0913.md#sym-912260)

<a id="sym-912289"></a>

## SText3DEditorFontSelector::BindDelegates

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.h, строка 30 · prototype

```
void SText3DEditorFontSelector::BindDelegates()
```

[Разбор связанной реализации](symbols-0913.md#sym-912262)

<a id="sym-912290"></a>

## SText3DEditorFontSelector::UnbindDelegates

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.h, строка 31 · prototype

```
void SText3DEditorFontSelector::UnbindDelegates() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912263)

<a id="sym-912291"></a>

## SText3DEditorFontSelector::UpdateItems

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.h, строка 32 · prototype

```
void SText3DEditorFontSelector::UpdateItems()
```

[Разбор связанной реализации](symbols-0913.md#sym-912264)

<a id="sym-912292"></a>

## SText3DEditorFontSelector::ApplyItemFilters

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.h, строка 33 · prototype

```
void SText3DEditorFontSelector::ApplyItemFilters(TArray<FString> & OutFilteredFontItems) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912265)

<a id="sym-912293"></a>

## SText3DEditorFontSelector::UpdateSeparatorsVisibility

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.h, строка 34 · prototype

```
void SText3DEditorFontSelector::UpdateSeparatorsVisibility() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912261)

<a id="sym-912294"></a>

## SText3DEditorFontSelector::OnProjectFontRegistered

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.h, строка 36 · prototype

```
void SText3DEditorFontSelector::OnProjectFontRegistered(const FString & InFontName)
```

[Разбор связанной реализации](symbols-0913.md#sym-912266)

<a id="sym-912295"></a>

## SText3DEditorFontSelector::OnProjectFontUnregistered

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.h, строка 37 · prototype

```
void SText3DEditorFontSelector::OnProjectFontUnregistered(const FString & InFontName)
```

[Разбор связанной реализации](symbols-0913.md#sym-912267)

<a id="sym-912296"></a>

## SText3DEditorFontSelector::OnSystemFontRegistered

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.h, строка 38 · prototype

```
void SText3DEditorFontSelector::OnSystemFontRegistered(const FString & String)
```

[Разбор связанной реализации](symbols-0913.md#sym-912268)

<a id="sym-912297"></a>

## SText3DEditorFontSelector::OnSystemFontUnregistered

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.h, строка 39 · prototype

```
void SText3DEditorFontSelector::OnSystemFontUnregistered(const FString & String)
```

[Разбор связанной реализации](symbols-0913.md#sym-912269)

<a id="sym-912298"></a>

## SText3DEditorFontSelector::OnSettingsChanged

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.h, строка 40 · prototype

```
void SText3DEditorFontSelector::OnSettingsChanged(UObject *,FPropertyChangedEvent &)
```

[Разбор связанной реализации](symbols-0913.md#sym-912270)

<a id="sym-912299"></a>

## SText3DEditorFontSelector::OnFavoriteFontItemSelectionChanged

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.h, строка 42 · prototype

```
void SText3DEditorFontSelector::OnFavoriteFontItemSelectionChanged(TSharedPtr<FString> InItem,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0913.md#sym-912271)

<a id="sym-912300"></a>

## SText3DEditorFontSelector::OnProjectFontItemSelectionChanged

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.h, строка 43 · prototype

```
void SText3DEditorFontSelector::OnProjectFontItemSelectionChanged(TSharedPtr<FString> InItem,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0913.md#sym-912272)

<a id="sym-912301"></a>

## SText3DEditorFontSelector::OnSystemFontItemSelectionChanged

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.h, строка 44 · prototype

```
void SText3DEditorFontSelector::OnSystemFontItemSelectionChanged(TSharedPtr<FString> InItem,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0913.md#sym-912273)

<a id="sym-912302"></a>

## SText3DEditorFontSelector::OnFontItemSelectionChanged

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.h, строка 46 · prototype

```
void SText3DEditorFontSelector::OnFontItemSelectionChanged(TSharedPtr<FString> InItem,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0913.md#sym-912280)

<a id="sym-912303"></a>

## SText3DEditorFontSelector::OnPropertyResetToDefault

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.h, строка 47 · prototype

```
void SText3DEditorFontSelector::OnPropertyResetToDefault()
```

[Разбор связанной реализации](symbols-0913.md#sym-912281)

<a id="sym-912304"></a>

## SText3DEditorFontSelector::UpdateSelectedItem

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.h, строка 48 · prototype

```
void SText3DEditorFontSelector::UpdateSelectedItem()
```

[Разбор связанной реализации](symbols-0913.md#sym-912282)

<a id="sym-912305"></a>

## SText3DEditorFontSelector::OnSearchFieldKeyDown

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.h, строка 50 · prototype

```
FReply SText3DEditorFontSelector::OnSearchFieldKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0913.md#sym-912274)

<a id="sym-912306"></a>

## SText3DEditorFontSelector::OnFilterTextChanged

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.h, строка 51 · prototype

```
void SText3DEditorFontSelector::OnFilterTextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-0913.md#sym-912285)

<a id="sym-912307"></a>

## SText3DEditorFontSelector::GenerateMenuItemRow

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.h, строка 53 · prototype

```
TSharedRef<ITableRow> SText3DEditorFontSelector::GenerateMenuItemRow(TSharedPtr<FString> InItem,const TSharedRef<STableViewBase> & InOwnerTable) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912275)

<a id="sym-912308"></a>

## SText3DEditorFontSelector::OnMenuOpenChanged

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.h, строка 54 · prototype

```
void SText3DEditorFontSelector::OnMenuOpenChanged(bool bInOpen)
```

[Разбор связанной реализации](symbols-0913.md#sym-912276)

<a id="sym-912309"></a>

## SText3DEditorFontSelector::GetFavoriteFontLabel

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.h, строка 56 · prototype

```
FText SText3DEditorFontSelector::GetFavoriteFontLabel() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912277)

<a id="sym-912310"></a>

## SText3DEditorFontSelector::GetProjectFontLabel

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.h, строка 57 · prototype

```
FText SText3DEditorFontSelector::GetProjectFontLabel() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912278)

<a id="sym-912311"></a>

## SText3DEditorFontSelector::GetSystemFontLabel

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorFontSelector.h, строка 58 · prototype

```
FText SText3DEditorFontSelector::GetSystemFontLabel() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912279)

<a id="sym-912312"></a>

## SText3DEditorHorizontalAlignment::Construct

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorHorizontalAlignment.cpp, строка 16 · function

```
void SText3DEditorHorizontalAlignment::Construct(const FArguments & InArgs,const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 16–44

```
18 Записывает в PropertyHandle значение InPropertyHandle
19 Записывает в AlignmentChangedDelegate значение InArgs._OnHorizontalAlignmentChanged
21 Операция — ChildSlot [ SNew(SBox) .Padding(FMargin(0.f)) [ SNew(SGridPanel) + SGridPanel::Slot(1, 0) [ MakeAlignmentButton(EText3DHorizontalTextAlignment::Left, "Icons.Alignment.Left", LOCTEXT("AlignSelectedTextLeft", "Align Text to the Left")) ] + SGridPanel::Slot(2, 0) [ MakeAlignmentButton(EText3DHorizontalTextAlignment::Center, "Icons.Alignment.Center_Y", LOCTEXT("AlignSelectedTextCenter", "Align Text to Center")) ] + SGridPanel::Slot(3, 0) [ MakeAlignmentButton(EText3DHorizontalTextAlignment::Right, "Icons.Alignment.Right", LOCTEXT("AlignSelectedTextRight", "Align Text to the Right")) ] ] ]
42 Вызывает PropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &SText3DEditorHorizontalAlignment::OnPropertyChanged))
```

<a id="sym-912313"></a>

## SText3DEditorHorizontalAlignment::MakeAlignmentButton

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorHorizontalAlignment.cpp, строка 46 · function

```
TSharedRef<SButton> SText3DEditorHorizontalAlignment::MakeAlignmentButton(EText3DHorizontalTextAlignment InAlignment,FName InBrushName,const FText & InTooltip)
```

AST · строки 46–59

```
48 Возвращает SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ContentPadding(FMargin(2.f)) .OnClicked(this, &SText3DEditorHorizontalAlignment::OnAlignmentButtonClicked, InAlignment) .ToolTipText(InTooltip) [ SNew(SImage) .Image(FText3DEditorStyle::Get().GetBrush(InBrushName)) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .ColorAndOpacity(this, &SText3DEditorHorizontalAlignment::GetButtonColorAndOpacity, InAlignment) ]
```

<a id="sym-912314"></a>

## SText3DEditorHorizontalAlignment::GetButtonColorAndOpacity

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorHorizontalAlignment.cpp, строка 61 · function

```
FSlateColor SText3DEditorHorizontalAlignment::GetButtonColorAndOpacity(EText3DHorizontalTextAlignment InAlignment) const
```

AST · строки 61–66

```
63 Возвращает InAlignment == GetPropertyAlignment() ? FSlateColor(EStyleColor::AccentBlue).GetSpecifiedColor() : FSlateColor(EStyleColor::Foreground).GetSpecifiedColor()
```

<a id="sym-912315"></a>

## SText3DEditorHorizontalAlignment::OnAlignmentButtonClicked

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorHorizontalAlignment.cpp, строка 68 · function

```
FReply SText3DEditorHorizontalAlignment::OnAlignmentButtonClicked(EText3DHorizontalTextAlignment InAlignment)
```

AST · строки 68–76

```
70 Если (PropertyHandle.IsValid())
72   Вызывает PropertyHandle->SetValue(static_cast<uint8>(InAlignment))
75 Возвращает FReply::Handled()
```

<a id="sym-912316"></a>

## SText3DEditorHorizontalAlignment::GetPropertyAlignment

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorHorizontalAlignment.cpp, строка 78 · function

```
EText3DHorizontalTextAlignment SText3DEditorHorizontalAlignment::GetPropertyAlignment() const
```

AST · строки 78–88

```
80 Если (PropertyHandle.IsValid())
82   Объявляет — uint8 Value;
83   Вызывает PropertyHandle->GetValue(Value)
84   Возвращает static_cast<EText3DHorizontalTextAlignment>(Value)
87 Возвращает EText3DHorizontalTextAlignment::Left
```

<a id="sym-912317"></a>

## SText3DEditorHorizontalAlignment::OnPropertyChanged

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorHorizontalAlignment.cpp, строка 90 · function

```
void SText3DEditorHorizontalAlignment::OnPropertyChanged()
```

AST · строки 90–93

```
92 Вызывает AlignmentChangedDelegate.ExecuteIfBound(GetPropertyAlignment())
```

<a id="sym-912318"></a>

## SText3DEditorHorizontalAlignment::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorHorizontalAlignment.h, строка 19 · function

```
SText3DEditorHorizontalAlignment::SLATE_BEGIN_ARGS(SText3DEditorHorizontalAlignment)
```

AST · строки 19–21

```
20 Инициализирует — : _OnHorizontalAlignmentChanged()
21 Пустое тело функции.
```

<a id="sym-912319"></a>

## SText3DEditorHorizontalAlignment::SLATE_EVENT

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorHorizontalAlignment.h, строка 22 · prototype

```
SText3DEditorHorizontalAlignment::SLATE_EVENT(FOnHorizontalAlignmentChanged,OnHorizontalAlignmentChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-912320"></a>

## SText3DEditorHorizontalAlignment::MakeAlignmentButton

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorHorizontalAlignment.h, строка 28 · prototype

```
TSharedRef<SButton> SText3DEditorHorizontalAlignment::MakeAlignmentButton(EText3DHorizontalTextAlignment InAlignment,FName InBrushName,const FText & InTooltip)
```

[Разбор связанной реализации](symbols-0913.md#sym-912313)

<a id="sym-912321"></a>

## SText3DEditorHorizontalAlignment::GetButtonColorAndOpacity

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorHorizontalAlignment.h, строка 29 · prototype

```
FSlateColor SText3DEditorHorizontalAlignment::GetButtonColorAndOpacity(EText3DHorizontalTextAlignment InAlignment) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912314)

<a id="sym-912322"></a>

## SText3DEditorHorizontalAlignment::OnAlignmentButtonClicked

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorHorizontalAlignment.h, строка 30 · prototype

```
FReply SText3DEditorHorizontalAlignment::OnAlignmentButtonClicked(EText3DHorizontalTextAlignment InAlignment)
```

[Разбор связанной реализации](symbols-0913.md#sym-912315)

<a id="sym-912323"></a>

## SText3DEditorHorizontalAlignment::GetPropertyAlignment

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorHorizontalAlignment.h, строка 31 · prototype

```
EText3DHorizontalTextAlignment SText3DEditorHorizontalAlignment::GetPropertyAlignment() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912316)

<a id="sym-912324"></a>

## SText3DEditorHorizontalAlignment::OnPropertyChanged

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorHorizontalAlignment.h, строка 32 · prototype

```
void SText3DEditorHorizontalAlignment::OnPropertyChanged()
```

[Разбор связанной реализации](symbols-0913.md#sym-912317)

<a id="sym-912325"></a>

## SText3DEditorVerticalAlignment::Construct

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorVerticalAlignment.cpp, строка 16 · function

```
void SText3DEditorVerticalAlignment::Construct(const FArguments & InArgs,const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 16–47

```
18 Записывает в PropertyHandle значение InPropertyHandle
19 Записывает в AlignmentChangedDelegate значение InArgs._OnVerticalAlignmentChanged
21 Операция — ChildSlot [ SNew(SBox) .Padding(FMargin(0.f)) [ SNew(SGridPanel) + SGridPanel::Slot(0, 0) [ MakeAlignmentButton(EText3DVerticalTextAlignment::FirstLine, "Icons.Alignment.Top", LOCTEXT("AlignSelectedTextFirstLine", "Align Text to First Line")) ] + SGridPanel::Slot(1, 0) [ MakeAlignmentButton(EText3DVerticalTextAlignment::Top, "Icons.Alignment.Top", LOCTEXT("AlignSelectedTextTop", "Align Text to Top")) ] + SGridPanel::Slot(2, 0) [ MakeAlignmentButton(EText3DVerticalTextAlignment::Center, "Icons.Alignment.Center_Z", LOCTEXT("AlignSelectedTextCenter", "Align Text to Center")) ] + SGridPanel::Slot(3, 0) [ MakeAlignmentButton(EText3DVerticalTextAlignment::Bottom, "Icons.Alignment.Bottom", LOCTEXT("AlignSelectedTextBottom", "Align Text to Bottom")) ] ] ]
46 Вызывает PropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &SText3DEditorVerticalAlignment::OnPropertyChanged))
```

<a id="sym-912326"></a>

## SText3DEditorVerticalAlignment::MakeAlignmentButton

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorVerticalAlignment.cpp, строка 49 · function

```
TSharedRef<SButton> SText3DEditorVerticalAlignment::MakeAlignmentButton(EText3DVerticalTextAlignment InAlignment,FName InBrushName,const FText & InTooltip)
```

AST · строки 49–62

```
51 Возвращает SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ContentPadding(FMargin(2.f)) .OnClicked(this, &SText3DEditorVerticalAlignment::OnAlignmentButtonClicked, InAlignment) .ToolTipText(InTooltip) [ SNew(SImage) .Image(FText3DEditorStyle::Get().GetBrush(InBrushName)) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .ColorAndOpacity(this, &SText3DEditorVerticalAlignment::GetButtonColorAndOpacity, InAlignment) ]
```

<a id="sym-912327"></a>

## SText3DEditorVerticalAlignment::GetButtonColorAndOpacity

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorVerticalAlignment.cpp, строка 64 · function

```
FSlateColor SText3DEditorVerticalAlignment::GetButtonColorAndOpacity(EText3DVerticalTextAlignment InAlignment) const
```

AST · строки 64–69

```
66 Возвращает InAlignment == GetPropertyAlignment() ? FSlateColor(EStyleColor::AccentBlue).GetSpecifiedColor() : FSlateColor(EStyleColor::Foreground).GetSpecifiedColor()
```

<a id="sym-912328"></a>

## SText3DEditorVerticalAlignment::OnAlignmentButtonClicked

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorVerticalAlignment.cpp, строка 71 · function

```
FReply SText3DEditorVerticalAlignment::OnAlignmentButtonClicked(EText3DVerticalTextAlignment InAlignment)
```

AST · строки 71–79

```
73 Если (PropertyHandle.IsValid())
75   Вызывает PropertyHandle->SetValue(static_cast<uint8>(InAlignment))
78 Возвращает FReply::Handled()
```

<a id="sym-912329"></a>

## SText3DEditorVerticalAlignment::GetPropertyAlignment

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorVerticalAlignment.cpp, строка 81 · function

```
EText3DVerticalTextAlignment SText3DEditorVerticalAlignment::GetPropertyAlignment() const
```

AST · строки 81–91

```
83 Если (PropertyHandle.IsValid())
85   Объявляет — uint8 Value;
86   Вызывает PropertyHandle->GetValue(Value)
87   Возвращает static_cast<EText3DVerticalTextAlignment>(Value)
90 Возвращает EText3DVerticalTextAlignment::FirstLine
```

<a id="sym-912330"></a>

## SText3DEditorVerticalAlignment::OnPropertyChanged

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorVerticalAlignment.cpp, строка 93 · function

```
void SText3DEditorVerticalAlignment::OnPropertyChanged()
```

AST · строки 93–96

```
95 Вызывает AlignmentChangedDelegate.ExecuteIfBound(GetPropertyAlignment())
```

<a id="sym-912331"></a>

## SText3DEditorVerticalAlignment::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorVerticalAlignment.h, строка 18 · function

```
SText3DEditorVerticalAlignment::SLATE_BEGIN_ARGS(SText3DEditorVerticalAlignment)
```

AST · строки 18–20

```
19 Инициализирует — : _OnVerticalAlignmentChanged()
20 Пустое тело функции.
```

<a id="sym-912332"></a>

## SText3DEditorVerticalAlignment::SLATE_EVENT

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorVerticalAlignment.h, строка 21 · prototype

```
SText3DEditorVerticalAlignment::SLATE_EVENT(FOnVerticalAlignmentChanged,OnVerticalAlignmentChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-912333"></a>

## SText3DEditorVerticalAlignment::MakeAlignmentButton

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorVerticalAlignment.h, строка 27 · prototype

```
TSharedRef<SButton> SText3DEditorVerticalAlignment::MakeAlignmentButton(EText3DVerticalTextAlignment InAlignment,FName InBrushName,const FText & InTooltip)
```

[Разбор связанной реализации](symbols-0913.md#sym-912326)

<a id="sym-912334"></a>

## SText3DEditorVerticalAlignment::GetButtonColorAndOpacity

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorVerticalAlignment.h, строка 28 · prototype

```
FSlateColor SText3DEditorVerticalAlignment::GetButtonColorAndOpacity(EText3DVerticalTextAlignment InAlignment) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912327)

<a id="sym-912335"></a>

## SText3DEditorVerticalAlignment::OnAlignmentButtonClicked

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorVerticalAlignment.h, строка 29 · prototype

```
FReply SText3DEditorVerticalAlignment::OnAlignmentButtonClicked(EText3DVerticalTextAlignment InAlignment)
```

[Разбор связанной реализации](symbols-0913.md#sym-912328)

<a id="sym-912336"></a>

## SText3DEditorVerticalAlignment::GetPropertyAlignment

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorVerticalAlignment.h, строка 30 · prototype

```
EText3DVerticalTextAlignment SText3DEditorVerticalAlignment::GetPropertyAlignment() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912329)

<a id="sym-912337"></a>

## SText3DEditorVerticalAlignment::OnPropertyChanged

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Private/Widgets/SText3DEditorVerticalAlignment.h, строка 31 · prototype

```
void SText3DEditorVerticalAlignment::OnPropertyChanged()
```

[Разбор связанной реализации](symbols-0913.md#sym-912330)

<a id="sym-912338"></a>

## UE::TextureShare::BlueprintContainers::GetValidTextureShareObjectName

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Blueprints/TextureShareBlueprintContainers.cpp, строка 9 · function

```
FString UE::TextureShare::BlueprintContainers::GetValidTextureShareObjectName(const FString & InShareName)
```

AST · строки 9–12

```
11 Возвращает InShareName.IsEmpty() ? UE::TextureShareCoreStrings::DefaultShareName : InShareName
```

<a id="sym-912339"></a>

## FTextureShareObjectDesc::GetTextureShareObjectName

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Blueprints/TextureShareBlueprintContainers.cpp, строка 19 · function

```
FString FTextureShareObjectDesc::GetTextureShareObjectName() const
```

Возвращает результат GetValidTextureShareObjectName с аргументами ShareName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает GetValidTextureShareObjectName(ShareName)
```

<a id="sym-912340"></a>

## UTextureShareObject::UTextureShareObject

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Blueprints/TextureShareBlueprintContainers.cpp, строка 27 · function

```
UTextureShareObject::UTextureShareObject()
```

AST · строки 27–30

```
28 Пустое тело функции.
```

<a id="sym-912341"></a>

## UTextureShareObject::~UTextureShareObject

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Blueprints/TextureShareBlueprintContainers.cpp, строка 31 · function

```
UTextureShareObject::~UTextureShareObject()
```

AST · строки 31–34

```
32 Пустое тело функции.
```

<a id="sym-912342"></a>

## UTextureShareObject::SendCustomData

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Blueprints/TextureShareBlueprintContainers.cpp, строка 36 · function

```
void UTextureShareObject::SendCustomData(const TMap<FString,FString> & InSendParameters)
```

AST · строки 36–40

```
38 Вызывает CustomData.SendParameters.Empty()
39 Вызывает CustomData.SendParameters.Append(InSendParameters)
```

<a id="sym-912343"></a>

## UTextureShare::UTextureShare

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Blueprints/TextureShareBlueprintContainers.cpp, строка 45 · function

```
UTextureShare::UTextureShare()
```

Передаёт управление GetOrCreateTextureShareObject с аргументами UE::TextureShareCoreStrings::DefaultShareName. Сам вызов записан как отдельная инструкция.

AST · строки 45–49

```
48 Вызывает GetOrCreateTextureShareObject(UE::TextureShareCoreStrings::DefaultShareName)
```

<a id="sym-912344"></a>

## UTextureShare::~UTextureShare

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Blueprints/TextureShareBlueprintContainers.cpp, строка 51 · function

```
UTextureShare::~UTextureShare()
```

Передаёт управление TextureShareObjects.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает TextureShareObjects.Empty()
```

<a id="sym-912345"></a>

## UTextureShare::GetTextureShareObjectNames

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Blueprints/TextureShareBlueprintContainers.cpp, строка 56 · function

```
TSet<FString> UTextureShare::GetTextureShareObjectNames() const
```

AST · строки 56–68

```
58 Объявляет — TSet<FString> Result;
59 Перебор — for (const TObjectPtr<UTextureShareObject>& TextureShareObjectIt : TextureShareObjects)
61   Если (IsValid(TextureShareObjectIt) && TextureShareObjectIt->bEnable)
63     Вызывает Result.Add(TextureShareObjectIt->Desc.GetTextureShareObjectName().ToLower())
67 Возвращает Result
```

<a id="sym-912346"></a>

## UTextureShare::GetTextureShareObject

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Blueprints/TextureShareBlueprintContainers.cpp, строка 70 · function

```
UTextureShareObject * UTextureShare::GetTextureShareObject(const FString & InShareName) const
```

AST · строки 70–84

```
72 Объявляет — TObjectPtr<UTextureShareObject> const* ExistObject = TextureShareObjects.FindByPredicate( [InShareName](const TObjectPtr<UTextureShareObject>& TextureShareObjectIt) { if (IsValid(TextureShareObjectIt) && TextureShareObjectIt->bEnable) { const FString ShareName = TextureShareObjectIt->Desc.GetTextureShareObjectName().ToLower(); return ShareName == InShareName; } return false; });
83 Возвращает ExistObject ? *ExistObject : nullptr
```

<a id="sym-912347"></a>

## UTextureShare::GetTextureShareObject::__anonb6058ada0102

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Blueprints/TextureShareBlueprintContainers.cpp, строка 74 · function

```
UTextureShare::GetTextureShareObject::__anonb6058ada0102(const TObjectPtr<UTextureShareObject>& TextureShareObjectIt)
```

Лямбда AST · строки 74–81

```
73 Захват лямбды — [InShareName]
75 Если (IsValid(TextureShareObjectIt) && TextureShareObjectIt->bEnable)
77   Объявляет — const FString ShareName = TextureShareObjectIt->Desc.GetTextureShareObjectName().ToLower();
78   Возвращает ShareName == InShareName
80 Возвращает false
```

<a id="sym-912348"></a>

## UTextureShare::GetTextureShareObjects

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Blueprints/TextureShareBlueprintContainers.cpp, строка 86 · function

```
const TArray<UTextureShareObject * > UTextureShare::GetTextureShareObjects() const
```

AST · строки 86–98

```
88 Объявляет — TArray<UTextureShareObject*> OutTextureShareObjects;
89 Перебор — for (const TObjectPtr<UTextureShareObject>& TextureShareObjectIt : TextureShareObjects)
91   Если (IsValid(TextureShareObjectIt))
93     Вызывает OutTextureShareObjects.Add(TextureShareObjectIt.Get())
97 Возвращает OutTextureShareObjects
```

<a id="sym-912349"></a>

## UTextureShare::RemoveTextureShareObject

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Blueprints/TextureShareBlueprintContainers.cpp, строка 100 · function

```
bool UTextureShare::RemoveTextureShareObject(const FString & InShareName)
```

AST · строки 100–120

```
102 Объявляет — const FString ShareName = GetValidTextureShareObjectName(InShareName);
104 Объявляет — const int32 Index = TextureShareObjects.IndexOfByPredicate( [ShareName](const TObjectPtr<UTextureShareObject>& ObjectIt) { return IsValid(ObjectIt) && ObjectIt->Desc.GetTextureShareObjectName() == ShareName; } );
111 Если (TextureShareObjects.IsValidIndex(Index) && IsValid(TextureShareObjects[Index]))
113   Вызывает TextureShareObjects[Index]->ConditionalBeginDestroy()
114   Вызывает TextureShareObjects.RemoveAt(Index)
116   Возвращает true
119 Возвращает false
```

<a id="sym-912350"></a>

## UTextureShare::RemoveTextureShareObject::__anonb6058ada0202

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Blueprints/TextureShareBlueprintContainers.cpp, строка 106 · function

```
UTextureShare::RemoveTextureShareObject::__anonb6058ada0202(const TObjectPtr<UTextureShareObject>& ObjectIt)
```

Лямбда AST · строки 106–108

```
105 Захват лямбды — [ShareName]
107 Возвращает IsValid(ObjectIt) && ObjectIt->Desc.GetTextureShareObjectName() == ShareName
```

<a id="sym-912351"></a>

## UTextureShare::GetOrCreateTextureShareObject

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Blueprints/TextureShareBlueprintContainers.cpp, строка 122 · function

```
UTextureShareObject * UTextureShare::GetOrCreateTextureShareObject(const FString & InShareName)
```

AST · строки 122–144

```
124 Объявляет — const FString ShareName = GetValidTextureShareObjectName(InShareName);
126 Перебор — for(TObjectPtr<UTextureShareObject>& ObjectIt : TextureShareObjects)
128   Если (IsValid(ObjectIt) && ObjectIt->Desc.GetTextureShareObjectName() == ShareName)
130     Возвращает ObjectIt
135 Объявляет — UTextureShareObject* NewTextureShareObject = NewObject<UTextureShareObject>(GetTransientPackage(), NAME_None, RF_Transient | RF_ArchetypeObject | RF_Public | RF_Transactional);
136 Если (NewTextureShareObject)
138   Записывает в NewTextureShareObject->Desc.ShareName значение InShareName
140   Вызывает TextureShareObjects.Add(NewTextureShareObject)
143 Возвращает NewTextureShareObject
```

<a id="sym-912352"></a>

## FTextureShareData::FindResourceRequest

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Containers/TextureShareContainers.h, строка 15 · function

```
const FTextureShareCoreResourceRequest * FTextureShareData::FindResourceRequest(const FTextureShareCoreResourceDesc & InResourceDesc) const
```

AST · строки 15–26

```
17 Перебор — for (const FTextureShareCoreObjectData& ObjectDataIt : ReceivedObjectsData)
19   Если (const FTextureShareCoreResourceRequest* ExistResourceRequest = ObjectDataIt.Data.ResourceRequests.FindByEqualsFunc(InResourceDesc))
21     Возвращает ExistResourceRequest
25 Возвращает nullptr
```

<a id="sym-912353"></a>

## FTextureShareColorDesc::FTextureShareColorDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Containers/TextureShareContainers_Color.h, строка 14 · prototype

```
FTextureShareColorDesc::FTextureShareColorDesc()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-912354"></a>

## FTextureShareColorDesc::FTextureShareColorDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Containers/TextureShareContainers_Color.h, строка 17 · function

```
FTextureShareColorDesc::FTextureShareColorDesc(const float InCustomGamma)
```

AST · строки 17–20

```
18 Инициализирует — : GammaType(ETextureShareResourceGammaType::Custom) , CustomGamma(InCustomGamma)
20 Пустое тело функции.
```

<a id="sym-912355"></a>

## FTextureShareColorDesc::FTextureShareColorDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Containers/TextureShareContainers_Color.h, строка 22 · function

```
FTextureShareColorDesc::FTextureShareColorDesc(const ETextureShareResourceGammaType InGammaType)
```

AST · строки 22–24

```
23 Инициализирует — : GammaType(InGammaType)
24 Пустое тело функции.
```

<a id="sym-912356"></a>

## FTextureShareColorDesc::IsGammaDefined

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Containers/TextureShareContainers_Color.h, строка 27 · function

```
bool FTextureShareColorDesc::IsGammaDefined() const
```

AST · строки 27–39

```
29 Выбор ветви — switch (GammaType)
31   Ветка ETextureShareResourceGammaType::Custom
32     Возвращает CustomGamma > 0.f
34   Ветка default
35     Выходит из ближайшего цикла или switch — break;
38 Возвращает false
```

<a id="sym-912357"></a>

## FTextureShareColorDesc::ShouldConvertGamma

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Containers/TextureShareContainers_Color.h, строка 42 · function

```
bool FTextureShareColorDesc::ShouldConvertGamma(const FTextureShareColorDesc & InDestColor) const
```

AST · строки 42–45

```
44 Возвращает IsGammaDefined() && InDestColor.IsGammaDefined()
```

<a id="sym-912358"></a>

## FTextureShareColorDesc::operator ==

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Containers/TextureShareContainers_Color.h, строка 48 · function

```
bool FTextureShareColorDesc::operator ==(const FTextureShareColorDesc & InDestColor) const
```

AST · строки 48–52

```
50 Возвращает GammaType == InDestColor.GammaType && CustomGamma == InDestColor.CustomGamma
```

<a id="sym-912359"></a>

## FTextureShareSceneViewInfo::FTextureShareSceneViewInfo

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Containers/TextureShareContainers_Views.h, строка 24 · prototype

```
FTextureShareSceneViewInfo::FTextureShareSceneViewInfo()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-912360"></a>

## FTextureShareSceneViewInfo::FTextureShareSceneViewInfo

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Containers/TextureShareContainers_Views.h, строка 26 · function

```
FTextureShareSceneViewInfo::FTextureShareSceneViewInfo(const FTextureShareCoreViewDesc & InViewDesc,const int32 InStereoViewIndex,const EStereoscopicPass InStereoscopicPass)
```

AST · строки 26–28

```
27 Инициализирует — : ViewDesc(InViewDesc), StereoViewIndex(InStereoViewIndex), StereoscopicPass(InStereoscopicPass)
28 Пустое тело функции.
```

<a id="sym-912361"></a>

## FTextureShareSceneViewInfo::Equals

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Containers/TextureShareContainers_Views.h, строка 31 · function

```
bool FTextureShareSceneViewInfo::Equals(const int32 InStereoViewIndex,const EStereoscopicPass InStereoscopicPass) const
```

AST · строки 31–34

```
33 Возвращает StereoViewIndex == InStereoViewIndex && StereoscopicPass == InStereoscopicPass
```

<a id="sym-912362"></a>

## FTextureShareViewsData::Find

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Containers/TextureShareContainers_Views.h, строка 45 · function

```
const FTextureShareSceneViewInfo * FTextureShareViewsData::Find(const int32 InStereoViewIndex,const EStereoscopicPass InStereoscopicPass) const
```

AST · строки 45–51

```
47 Возвращает Views.FindByPredicate([InStereoViewIndex, InStereoscopicPass](const FTextureShareSceneViewInfo& ViewInfoIt) { return ViewInfoIt.Equals(InStereoViewIndex, InStereoscopicPass); })
```

<a id="sym-912363"></a>

## FTextureShareViewsData::Find::__anona29a05e50102

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Containers/TextureShareContainers_Views.h, строка 48 · function

```
FTextureShareViewsData::Find::__anona29a05e50102(const FTextureShareSceneViewInfo& ViewInfoIt)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — [InStereoViewIndex, InStereoscopicPass]
49 Возвращает ViewInfoIt.Equals(InStereoViewIndex, InStereoscopicPass)
```

<a id="sym-912364"></a>

## FTextureShareViewsData::Add

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Containers/TextureShareContainers_Views.h, строка 53 · function

```
bool FTextureShareViewsData::Add(const FTextureShareCoreViewDesc & InViewDesc,const int32 InStereoViewIndex,const EStereoscopicPass InStereoscopicPass)
```

AST · строки 53–63

```
55 Если (Find(InStereoViewIndex, InStereoscopicPass) == nullptr)
57   Вызывает Views.Add(FTextureShareSceneViewInfo(InViewDesc, InStereoViewIndex, InStereoscopicPass))
59   Возвращает true
62 Возвращает false
```

<a id="sym-912365"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Containers/TextureShareEnums.h, строка 33 · prototype

```
ENUM_CLASS_FLAGS(ETextureShareObjectProxyFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-912366"></a>

## UE::TextureShare::GameSettings::GetConfigDefaultGamePath

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/Settings/TextureShareSettings.cpp, строка 15 · function

```
const FString UE::TextureShare::GameSettings::GetConfigDefaultGamePath()
```

AST · строки 15–19

```
17 Объявляет — static FString ConfigDefaultGamePath = FString::Printf(TEXT("%sDefaultGame.ini"), *FPaths::SourceConfigDir());
18 Возвращает ConfigDefaultGamePath
```

<a id="sym-912367"></a>

## UE::TextureShare::GameSettings::ClearReadOnlyForConfigDefaultGame

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/Settings/TextureShareSettings.cpp, строка 21 · function

```
void UE::TextureShare::GameSettings::ClearReadOnlyForConfigDefaultGame()
```

AST · строки 21–27

```
23 Если (FPlatformFileManager::Get().GetPlatformFile().IsReadOnly(*GetConfigDefaultGamePath()))
25   Вызывает FPlatformFileManager::Get().GetPlatformFile().SetReadOnly(*GetConfigDefaultGamePath(), false)
```

<a id="sym-912368"></a>

## FTextureShareSettings::GetSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/Settings/TextureShareSettings.cpp, строка 45 · function

```
FTextureShareSettings FTextureShareSettings::GetSettings()
```

AST · строки 45–54

```
47 Объявляет — FTextureShareSettings PluginSettings;
49 Вызывает LOAD_SETTING(Bool, bCreateDefaults)
50 Вызывает LOAD_SETTING(String, ProcessName)
53 Возвращает PluginSettings
```

<a id="sym-912369"></a>

## UTextureShareSettings::UTextureShareSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/Settings/TextureShareSettings.cpp, строка 64 · function

```
UTextureShareSettings::UTextureShareSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 64–71

```
65 Инициализирует — : Super(ObjectInitializer)
67 Ветка препроцессора — #if WITH_EDITOR
68   Вызывает GET_MEMBER_NAME_CHECKED(UTextureShareSettings, bCreateDefaults)
69   Вызывает GET_MEMBER_NAME_CHECKED(UTextureShareSettings, ProcessName)
```

<a id="sym-912370"></a>

## UTextureShareSettings::PostEditChangeProperty

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/Settings/TextureShareSettings.cpp, строка 74 · function

```
void UTextureShareSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 74–98

```
76 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
77 Если (PropertyChangedEvent.Property != nullptr)
79   Объявляет — bool bGConfigChanged = false;
80   Объявляет — const FName PropertyName(PropertyChangedEvent.Property->GetFName());
82   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTextureShareSettings, bCreateDefaults))
84     Вызывает SAVE_SETTING(Bool, bCreateDefaults)
87   Иначе
87     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTextureShareSettings, ProcessName))
89       Вызывает SAVE_STRING_SETTING(ProcessName)
93   Если (bGConfigChanged)
95     Вызывает GConfig->Flush(false, GetConfigDefaultGamePath())
```

<a id="sym-912371"></a>

## FTextureShareSettings::GetSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/Settings/TextureShareSettings.h, строка 18 · prototype

```
FTextureShareSettings FTextureShareSettings::GetSettings()
```

[Разбор связанной реализации](symbols-0913.md#sym-912368)

<a id="sym-912372"></a>

## UTextureShareSettings::UTextureShareSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/Settings/TextureShareSettings.h, строка 37 · prototype

```
UTextureShareSettings::UTextureShareSettings(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0913.md#sym-912369)

<a id="sym-912373"></a>

## UTextureShareSettings::PostEditChangeProperty

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/Settings/TextureShareSettings.h, строка 46 · prototype

```
void UTextureShareSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0913.md#sym-912370)

<a id="sym-912374"></a>

## UE::TextureShare::SceneViewExtension::GetTextureShareAPI

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.cpp, строка 29 · function

```
ITextureShareAPI & UE::TextureShare::SceneViewExtension::GetTextureShareAPI()
```

Границы Ctags · строки 29–34

```
31 Объявляет — static ITextureShareAPI& TextureShareAPISingleton = ITextureShare::Get().GetTextureShareAPI();
33 Возвращает TextureShareAPISingleton
```

<a id="sym-912375"></a>

## UE::TextureShare::SceneViewExtension::GetTextureShareCoreSceneViewMatrices

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.cpp, строка 36 · function

```
void UE::TextureShare::SceneViewExtension::GetTextureShareCoreSceneViewMatrices(const FViewMatrices & InViewMatrices,FTextureShareCoreSceneViewMatrices & OutViewMatrices)
```

AST · строки 36–48

```
38 Записывает в OutViewMatrices.ProjectionMatrix значение InViewMatrices.GetViewToClip()
39 Записывает в OutViewMatrices.ProjectionNoAAMatrix значение InViewMatrices.GetViewToClipNoAA()
40 Записывает в OutViewMatrices.ViewMatrix значение InViewMatrices.GetWorldToView()
41 Записывает в OutViewMatrices.ViewProjectionMatrix значение InViewMatrices.GetWorldToClip()
42 Записывает в OutViewMatrices.TranslatedViewProjectionMatrix значение InViewMatrices.GetTranslatedWorldToClip()
43 Записывает в OutViewMatrices.PreViewTranslation значение InViewMatrices.GetPreViewTranslation()
44 Записывает в OutViewMatrices.ViewOrigin значение InViewMatrices.GetViewOrigin()
45 Записывает в OutViewMatrices.ProjectionScale значение InViewMatrices.GetProjectionScale()
46 Записывает в OutViewMatrices.TemporalAAProjectionJitter значение InViewMatrices.GetTemporalAAJitter()
47 Записывает в OutViewMatrices.ScreenScale значение InViewMatrices.GetScreenScale()
```

<a id="sym-912376"></a>

## UE::TextureShare::SceneViewExtension::GetTextureShareCoreSceneView

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.cpp, строка 50 · function

```
void UE::TextureShare::SceneViewExtension::GetTextureShareCoreSceneView(const FSceneView & InSceneView,FTextureShareCoreSceneView & OutSceneView)
```

AST · строки 50–67

```
52 Вызывает GetTextureShareCoreSceneViewMatrices(InSceneView.ViewMatrices, OutSceneView.ViewMatrices)
54 Записывает в OutSceneView.UnscaledViewRect значение InSceneView.UnscaledViewRect
55 Записывает в OutSceneView.UnconstrainedViewRect значение InSceneView.UnconstrainedViewRect
56 Записывает в OutSceneView.ViewLocation значение InSceneView.ViewLocation
57 Записывает в OutSceneView.ViewRotation значение InSceneView.ViewRotation
58 Записывает в OutSceneView.BaseHmdOrientation значение InSceneView.BaseHmdOrientation
59 Записывает в OutSceneView.BaseHmdLocation значение InSceneView.BaseHmdLocation
60 Записывает в OutSceneView.WorldToMetersScale значение InSceneView.WorldToMetersScale
62 Записывает в OutSceneView.StereoViewIndex значение InSceneView.StereoViewIndex
63 Записывает в OutSceneView.PrimaryViewIndex значение InSceneView.PrimaryViewIndex
65 Записывает в OutSceneView.FOV значение InSceneView.FOV
66 Записывает в OutSceneView.DesiredFOV значение InSceneView.DesiredFOV
```

<a id="sym-912377"></a>

## UE::TextureShare::SceneViewExtension::GetTextureShareCoreSceneGameTime

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.cpp, строка 69 · function

```
void UE::TextureShare::SceneViewExtension::GetTextureShareCoreSceneGameTime(const FGameTime & InGameTime,FTextureShareCoreSceneGameTime & OutGameTime)
```

AST · строки 69–75

```
71 Записывает в OutGameTime.RealTimeSeconds значение InGameTime.GetRealTimeSeconds()
72 Записывает в OutGameTime.WorldTimeSeconds значение InGameTime.GetWorldTimeSeconds()
73 Записывает в OutGameTime.DeltaRealTimeSeconds значение InGameTime.GetDeltaRealTimeSeconds()
74 Записывает в OutGameTime.DeltaWorldTimeSeconds значение InGameTime.GetDeltaWorldTimeSeconds()
```

<a id="sym-912378"></a>

## UE::TextureShare::SceneViewExtension::GetTextureShareCoreSceneViewFamily

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.cpp, строка 77 · function

```
void UE::TextureShare::SceneViewExtension::GetTextureShareCoreSceneViewFamily(const FSceneViewFamily & InViewFamily,FTextureShareCoreSceneViewFamily & OutViewFamily)
```

AST · строки 77–84

```
79 Вызывает GetTextureShareCoreSceneGameTime(InViewFamily.Time, OutViewFamily.GameTime)
81 Записывает в OutViewFamily.FrameNumber значение InViewFamily.FrameNumber
82 Записывает в OutViewFamily.bIsHDR значение InViewFamily.bIsHDR
83 Записывает в OutViewFamily.SecondaryViewFraction значение InViewFamily.SecondaryViewFraction
```

<a id="sym-912379"></a>

## FTextureShareSceneView::FTextureShareSceneView

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.cpp, строка 87 · function

```
FTextureShareSceneView::FTextureShareSceneView(const FSceneViewFamily & InViewFamily,const FSceneView & InSceneView,const FTextureShareSceneViewInfo & InViewInfo)
```

AST · строки 87–101

```
88 Инициализирует — : ViewInfo(InViewInfo) , SceneView(InSceneView)
91 Ветка препроцессора — #if WITH_MGPU
92   Вызывает checkSlow(InSceneView.bIsViewInfo)
93   Объявляет — const FViewInfo& InSceneViewInfo = static_cast<const FViewInfo&>(InSceneView);
94   Объявляет — const uint32 GPUIndex_RenderingThread = InSceneViewInfo.GPUMask.GetFirstIndex();
96   Записывает в GPUIndex значение (GPUIndex_RenderingThread < GNumExplicitGPUsForRendering) ? GPUIndex_RenderingThread : -1
99 Записывает в UnconstrainedViewRect значение SceneView.UnconstrainedViewRect
100 Записывает в UnscaledViewRect значение SceneView.UnscaledViewRect
```

<a id="sym-912380"></a>

## FTextureShareSceneViewExtension::GetSceneViewData_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.cpp, строка 106 · function

```
void FTextureShareSceneViewExtension::GetSceneViewData_RenderThread(const FTextureShareSceneView & InView,ITextureShareObjectProxy & ObjectProxy)
```

AST · строки 106–139

```
108 Если (!bUseThisViewExtension)
111   Завершает вызов без значения
114 Объявляет — using namespace UE::TextureShare::SceneViewExtension;
116 Объявляет — const FSceneView& InSceneView = InView.SceneView;
117 Если (InSceneView.Family)
119   Объявляет — const FSceneViewFamily& InViewFamily = *InSceneView.Family;
122   Объявляет — FTextureShareCoreSceneViewData SceneViewData(InView.ViewInfo.ViewDesc);
125   Вызывает GetTextureShareCoreSceneView(InSceneView, SceneViewData.View)
126   Вызывает GetTextureShareCoreSceneViewFamily(InViewFamily, SceneViewData.ViewFamily)
129   Объявляет — TArraySerializable<FTextureShareCoreSceneViewData>& DstSceneData = ObjectProxy.GetCoreProxyData_RenderThread().SceneData;
130   Если (FTextureShareCoreSceneViewData* ExistValue = DstSceneData.FindByEqualsFunc(SceneViewData.ViewDesc))
132     Записывает в *ExistValue значение SceneViewData
134   Иначе
136     Вызывает DstSceneData.Add(SceneViewData)
```

<a id="sym-912381"></a>

## FTextureShareSceneViewExtension::ShareSceneViewColors_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.cpp, строка 141 · function

```
void FTextureShareSceneViewExtension::ShareSceneViewColors_RenderThread(FRDGBuilder & GraphBuilder,const FSceneTextures & SceneTextures,const FTextureShareSceneView & InView) const
```

AST · строки 141–194

```
143 Если (!bUseThisViewExtension)
146   Завершает вызов без значения
149 Объявляет — using namespace UE::TextureShare::SceneViewExtension;
150 Объявляет — TSharedPtr<ITextureShareObjectProxy, ESPMode::ThreadSafe> ObjectProxy = GetTextureShareAPI().GetObjectProxy_RenderThread(SharedThis(this));
151 Если (!ObjectProxy.IsValid())
153   Завершает вызов без значения
156 Объявляет — const auto AddShareTexturePass = [&]( const TCHAR* InTextureName, const FRDGTextureRef& InTextureRef, const FTextureShareColorDesc& InColorDesc, const FIntRect* CustomSrcRect = nullptr) { // Send resource ObjectProxy->ShareResource_RenderThread( GraphBuilder, FTextureShareCoreResourceDesc(InTextureName, InView.ViewInfo.ViewDesc, ETextureShareTextureOp::Read), InTextureRef, InColorDesc, InView.GPUIndex, CustomSrcRect ? CustomSrcRect : &InView.UnconstrainedViewRect); };
173 Объявляет — const float SceneColorsGamma = 1.0f;
175 Объявляет — const FTextureShareColorDesc SceneColorDesc(SceneColorsGamma);
178 Объявляет — const FTextureShareColorDesc DataColorDesc(ETextureShareResourceGammaType::None);
180 Вызывает AddShareTexturePass(UE::TextureShareStrings::SceneTextures::SceneColor, SceneTextures.Color.Resolve, SceneColorDesc)
182 Вызывает AddShareTexturePass(UE::TextureShareStrings::SceneTextures::SceneDepth, SceneTextures.Depth.Resolve, DataColorDesc)
185 Объявляет — const FIntRect SmallDepthRect = GetDownscaledRect(InView.UnconstrainedViewRect, SceneTextures.Config.SmallDepthDownsampleFactor);
186 Вызывает AddShareTexturePass(UE::TextureShareStrings::SceneTextures::SmallDepthZ, SceneTextures.SmallDepth, DataColorDesc, &SmallDepthRect)
188 Вызывает AddShareTexturePass(UE::TextureShareStrings::SceneTextures::GBufferA, SceneTextures.GBufferA, DataColorDesc)
189 Вызывает AddShareTexturePass(UE::TextureShareStrings::SceneTextures::GBufferB, SceneTextures.GBufferB, DataColorDesc)
190 Вызывает AddShareTexturePass(UE::TextureShareStrings::SceneTextures::GBufferC, SceneTextures.GBufferC, DataColorDesc)
191 Вызывает AddShareTexturePass(UE::TextureShareStrings::SceneTextures::GBufferD, SceneTextures.GBufferD, DataColorDesc)
192 Вызывает AddShareTexturePass(UE::TextureShareStrings::SceneTextures::GBufferE, SceneTextures.GBufferE, DataColorDesc)
193 Вызывает AddShareTexturePass(UE::TextureShareStrings::SceneTextures::GBufferF, SceneTextures.GBufferF, DataColorDesc)
```

<a id="sym-912382"></a>

## FTextureShareSceneViewExtension::ShareSceneViewColors_RenderThread::__anon3dbd212e0102

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.cpp, строка 161 · function

```
FTextureShareSceneViewExtension::ShareSceneViewColors_RenderThread::__anon3dbd212e0102( const TCHAR* InTextureName, const FRDGTextureRef& InTextureRef, const FTextureShareColorDesc& InColorDesc, const FIntRect* CustomSrcRect = nullptr)
```

Лямбда AST · строки 161–170

```
156 Захват лямбды — [&]
163 Вызывает ObjectProxy->ShareResource_RenderThread( GraphBuilder, FTextureShareCoreResourceDesc(InTextureName, InView.ViewInfo.ViewDesc, ETextureShareTextureOp::Read), InTextureRef, InColorDesc, InView.GPUIndex, CustomSrcRect ? CustomSrcRect : &InView.UnconstrainedViewRect)
```

<a id="sym-912383"></a>

## FTextureShareSceneViewExtension::FTextureShareSceneViewExtension

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.cpp, строка 197 · function

```
FTextureShareSceneViewExtension::FTextureShareSceneViewExtension(const FAutoRegister & AutoRegister,FViewport * InLinkedViewport)
```

AST · строки 197–200

```
198 Инициализирует — : FSceneViewExtensionBase(AutoRegister) , LinkedViewport(InLinkedViewport)
200 Пустое тело функции.
```

<a id="sym-912384"></a>

## FTextureShareSceneViewExtension::~FTextureShareSceneViewExtension

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.cpp, строка 202 · function

```
FTextureShareSceneViewExtension::~FTextureShareSceneViewExtension()
```

AST · строки 202–203

```
203 Пустое тело функции.
```

<a id="sym-912385"></a>

## FTextureShareSceneViewExtension::IsStereoRenderingAllowed

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.cpp, строка 206 · function

```
bool FTextureShareSceneViewExtension::IsStereoRenderingAllowed() const
```

AST · строки 206–209

```
208 Возвращает LinkedViewport && LinkedViewport->IsStereoRenderingAllowed()
```

<a id="sym-912386"></a>

## FTextureShareSceneViewExtension::IsActiveThisFrame_Internal

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.cpp, строка 211 · function

```
bool FTextureShareSceneViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

AST · строки 211–214

```
213 Возвращает bUseThisViewExtension && (LinkedViewport == Context.Viewport)
```

<a id="sym-912387"></a>

## FTextureShareSceneViewExtension::IsEnabled_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.cpp, строка 216 · function

```
bool FTextureShareSceneViewExtension::IsEnabled_RenderThread() const
```

AST · строки 216–231

```
218 Если (Views.IsEmpty())
221   Возвращает false
224 Если (!bUseThisViewExtension)
227   Возвращает false
230 Возвращает true
```

<a id="sym-912388"></a>

## FTextureShareSceneViewExtension::BeginRenderViewFamily

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.cpp, строка 233 · function

```
void FTextureShareSceneViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 233–253

```
235 Если (!bUseThisViewExtension)
238   Завершает вызов без значения
241 Объявляет — using namespace UE::TextureShare::SceneViewExtension;
242 Объявляет — TSharedPtr<ITextureShareObject, ESPMode::ThreadSafe> Object = GetTextureShareAPI().GetObject(SharedThis(this));
243 Если (!Object.IsValid())
245   Завершает вызов без значения
249 Если (GetTextureShareAPI().GetCallbacks().OnTextureShareBeginRenderViewFamily().IsBound())
251   Вызывает GetTextureShareAPI().GetCallbacks().OnTextureShareBeginRenderViewFamily().Broadcast(InViewFamily, *Object)
```

<a id="sym-912389"></a>

## FTextureShareSceneViewExtension::PreRenderViewFamily_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.cpp, строка 255 · function

```
void FTextureShareSceneViewExtension::PreRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

AST · строки 255–295

```
257 Если (!bUseThisViewExtension)
260   Завершает вызов без значения
264 Вызывает Views.Empty()
266 Объявляет — using namespace UE::TextureShare::SceneViewExtension;
267 Объявляет — TSharedPtr<ITextureShareObjectProxy, ESPMode::ThreadSafe> ObjectProxy = GetTextureShareAPI().GetObjectProxy_RenderThread(SharedThis(this));
268 Если (!ObjectProxy.IsValid())
270   Завершает вызов без значения
274 Перебор — for (const FSceneView* SceneViewIt : InViewFamily.Views)
276   Если (SceneViewIt)
278     Если (const FTextureShareSceneViewInfo* ViewInfo = ObjectProxy->GetData_RenderThread().Views.Find(SceneViewIt->StereoViewIndex, SceneViewIt->StereoPass))
280       Вызывает Views.Add(FTextureShareSceneView(InViewFamily, *SceneViewIt, *ViewInfo))
285 Если (!IsEnabled_RenderThread())
287   Завершает вызов без значения
291 Вызывает AddPass(GraphBuilder, RDG_EVENT_NAME("PreRenderViewFamily_RenderThread"), [this, &InViewFamily](FRHICommandListImmediate& RHICmdList) { PreRenderViewFamily_RenderThread(RHICmdList, InViewFamily); })
```

<a id="sym-912390"></a>

## FTextureShareSceneViewExtension::PreRenderViewFamily_RenderThread::__anon3dbd212e0202

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.cpp, строка 292 · function

```
FTextureShareSceneViewExtension::PreRenderViewFamily_RenderThread::__anon3dbd212e0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 292–294

```
291 Захват лямбды — [this, &InViewFamily]
293 Вызывает PreRenderViewFamily_RenderThread(RHICmdList, InViewFamily)
```

<a id="sym-912391"></a>

## FTextureShareSceneViewExtension::PostRenderViewFamily_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.cpp, строка 297 · function

```
void FTextureShareSceneViewExtension::PostRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

AST · строки 297–308

```
299 Если (!IsEnabled_RenderThread())
301   Завершает вызов без значения
304 Вызывает AddPass(GraphBuilder, RDG_EVENT_NAME("PostRenderViewFamily_RenderThread"), [this, &InViewFamily](FRHICommandListImmediate& RHICmdList) { PostRenderViewFamily_RenderThread(RHICmdList, InViewFamily); })
```

<a id="sym-912392"></a>

## FTextureShareSceneViewExtension::PostRenderViewFamily_RenderThread::__anon3dbd212e0302

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.cpp, строка 305 · function

```
FTextureShareSceneViewExtension::PostRenderViewFamily_RenderThread::__anon3dbd212e0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 305–307

```
304 Захват лямбды — [this, &InViewFamily]
306 Вызывает PostRenderViewFamily_RenderThread(RHICmdList, InViewFamily)
```

<a id="sym-912393"></a>

## FTextureShareSceneViewExtension::PreRenderViewFamily_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.cpp, строка 310 · function

```
void FTextureShareSceneViewExtension::PreRenderViewFamily_RenderThread(FRHICommandListImmediate & RHICmdList,FSceneViewFamily & InViewFamily)
```

AST · строки 310–329

```
312 Если (!IsEnabled_RenderThread())
314   Завершает вызов без значения
317 Объявляет — using namespace UE::TextureShare::SceneViewExtension;
318 Объявляет — TSharedPtr<ITextureShareObjectProxy, ESPMode::ThreadSafe> ObjectProxy = GetTextureShareAPI().GetObjectProxy_RenderThread(SharedThis(this));
319 Если (!ObjectProxy.IsValid())
321   Завершает вызов без значения
325 Если (GetTextureShareAPI().GetCallbacks().OnTextureSharePreRenderViewFamily_RenderThread().IsBound())
327   Вызывает GetTextureShareAPI().GetCallbacks().OnTextureSharePreRenderViewFamily_RenderThread().Broadcast(RHICmdList, *ObjectProxy)
```

<a id="sym-912394"></a>

## FTextureShareSceneViewExtension::PostRenderViewFamily_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.cpp, строка 331 · function

```
void FTextureShareSceneViewExtension::PostRenderViewFamily_RenderThread(FRHICommandListImmediate & RHICmdList,FSceneViewFamily & InViewFamily)
```

AST · строки 331–411

```
333 Если (!IsEnabled_RenderThread())
335   Завершает вызов без значения
338 Объявляет — using namespace UE::TextureShare::SceneViewExtension;
339 Объявляет — TSharedPtr<ITextureShareObjectProxy, ESPMode::ThreadSafe> ObjectProxy = GetTextureShareAPI().GetObjectProxy_RenderThread(SharedThis(this));
340 Если (!ObjectProxy.IsValid())
342   Завершает вызов без значения
345 Если (!InViewFamily.RenderTarget)
347   Завершает вызов без значения
351 Объявляет — const bool bEnableReceiving = EnumHasAnyFlags(ObjectProxy->GetObjectProxyFlags(), ETextureShareObjectProxyFlags::WritableSceneTextures);
353 Объявляет — bool bUseFrameSceneFinalColorEnd = false;
355 Перебор — for (const FTextureShareSceneView& ViewIt : Views)
358   Вызывает GetSceneViewData_RenderThread(ViewIt, *ObjectProxy)
361   Если (const FTextureShareCoreResourceRequest* ExistResourceRequest = ObjectProxy->GetData_RenderThread().FindResourceRequest(FTextureShareCoreResourceDesc(UE::TextureShareStrings::SceneTextures::FinalColor, ViewIt.ViewInfo.ViewDesc, ETextureShareTextureOp::Undefined)))
363     Объявляет — FTextureRHIRef RenderTargetTexture = InViewFamily.RenderTarget->GetRenderTargetTexture();
364     Если (RenderTargetTexture.IsValid())
366       Объявляет — const float DisplayGamma = InViewFamily.RenderTarget->GetDisplayGamma();
369       Объявляет — const FTextureShareColorDesc UEResourceColorDesc(DisplayGamma);
372       Объявляет — const FTextureShareCoreResourceDesc SendResourceDesc(UE::TextureShareStrings::SceneTextures::FinalColor, ViewIt.ViewInfo.ViewDesc, ETextureShareTextureOp::Read);
374       Вызывает ObjectProxy->ShareResource_RenderThread( RHICmdList, SendResourceDesc, RenderTargetTexture, UEResourceColorDesc, ViewIt.GPUIndex, &ViewIt.UnscaledViewRect)
382       Если (bEnableReceiving)
385         Объявляет — const FTextureShareCoreResourceDesc ReceiveResourceDesc(UE::TextureShareStrings::SceneTextures::FinalColor, ViewIt.ViewInfo.ViewDesc, ETextureShareTextureOp::Write, ETextureShareSyncStep::FrameSceneFinalColorEnd);
386         Если (ObjectProxy->ShareResource_RenderThread( RHICmdList, ReceiveResourceDesc, RenderTargetTexture, UEResourceColorDesc, ViewIt.GPUIndex, &ViewIt.UnscaledViewRect))
394           Записывает в bUseFrameSceneFinalColorEnd значение true
401 Если (bUseFrameSceneFinalColorEnd)
403   Вызывает ObjectProxy->FrameSync_RenderThread(RHICmdList, ETextureShareSyncStep::FrameSceneFinalColorEnd)
407 Если (GetTextureShareAPI().GetCallbacks().OnTextureSharePostRenderViewFamily_RenderThread().IsBound())
409   Вызывает GetTextureShareAPI().GetCallbacks().OnTextureSharePostRenderViewFamily_RenderThread().Broadcast(RHICmdList, *ObjectProxy)
```

<a id="sym-912395"></a>

## FTextureShareSceneViewExtension::OnResolvedSceneColor_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.cpp, строка 413 · function

```
void FTextureShareSceneViewExtension::OnResolvedSceneColor_RenderThread(FRDGBuilder & GraphBuilder,const FSceneTextures & SceneTextures) const
```

AST · строки 413–425

```
415 Если (!IsEnabled_RenderThread())
417   Завершает вызов без значения
421 Перебор — for (const FTextureShareSceneView& ViewIt : Views)
423   Вызывает ShareSceneViewColors_RenderThread(GraphBuilder, SceneTextures, ViewIt)
```

<a id="sym-912396"></a>

## FTextureShareSceneView::FTextureShareSceneView

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.h, строка 22 · prototype

```
FTextureShareSceneView::FTextureShareSceneView(const FSceneViewFamily & InViewFamily,const FSceneView & InSceneView,const FTextureShareSceneViewInfo & InViewInfo)
```

[Разбор связанной реализации](symbols-0913.md#sym-912379)

<a id="sym-912397"></a>

## FTextureShareSceneViewExtension::GetRTTI

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.h, строка 42 · function

```
FName FTextureShareSceneViewExtension::GetRTTI() const
```

Возвращает результат TEXT с аргументами "FTextureShareSceneViewExtension". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает TEXT("FTextureShareSceneViewExtension")
```

<a id="sym-912398"></a>

## FTextureShareSceneViewExtension::FTextureShareSceneViewExtension

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.h, строка 45 · prototype

```
FTextureShareSceneViewExtension::FTextureShareSceneViewExtension(const FAutoRegister &,FViewport * InLinkedViewport)
```

[Разбор связанной реализации](symbols-0913.md#sym-912383)

<a id="sym-912399"></a>

## FTextureShareSceneViewExtension::~FTextureShareSceneViewExtension

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.h, строка 46 · prototype

```
FTextureShareSceneViewExtension::~FTextureShareSceneViewExtension()
```

[Разбор связанной реализации](symbols-0913.md#sym-912384)

<a id="sym-912400"></a>

## FTextureShareSceneViewExtension::GetPriority

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.h, строка 50 · function

```
int32 FTextureShareSceneViewExtension::GetPriority() const
```

AST · строки 50–50

```
50 Возвращает -1
```

<a id="sym-912401"></a>

## FTextureShareSceneViewExtension::BeginRenderViewFamily

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.h, строка 52 · prototype

```
void FTextureShareSceneViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0913.md#sym-912388)

<a id="sym-912402"></a>

## FTextureShareSceneViewExtension::PreRenderViewFamily_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.h, строка 54 · prototype

```
void FTextureShareSceneViewExtension::PreRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0913.md#sym-912389)

<a id="sym-912403"></a>

## FTextureShareSceneViewExtension::PostRenderViewFamily_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.h, строка 55 · prototype

```
void FTextureShareSceneViewExtension::PostRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0913.md#sym-912391)

<a id="sym-912404"></a>

## FTextureShareSceneViewExtension::OnResolvedSceneColor_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.h, строка 57 · prototype

```
void FTextureShareSceneViewExtension::OnResolvedSceneColor_RenderThread(FRDGBuilder & GraphBuilder,const FSceneTextures & SceneTextures) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912395)

<a id="sym-912405"></a>

## FTextureShareSceneViewExtension::IsActiveThisFrame_Internal

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.h, строка 59 · prototype

```
bool FTextureShareSceneViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912386)

<a id="sym-912406"></a>

## FTextureShareSceneViewExtension::GetSceneViewData_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.h, строка 63 · prototype

```
void FTextureShareSceneViewExtension::GetSceneViewData_RenderThread(const FTextureShareSceneView & InView,ITextureShareObjectProxy & ObjectProxy)
```

[Разбор связанной реализации](symbols-0913.md#sym-912380)

<a id="sym-912407"></a>

## FTextureShareSceneViewExtension::ShareSceneViewColors_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.h, строка 64 · prototype

```
void FTextureShareSceneViewExtension::ShareSceneViewColors_RenderThread(FRDGBuilder & GraphBuilder,const FSceneTextures & SceneTextures,const FTextureShareSceneView & InView) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912381)

<a id="sym-912408"></a>

## FTextureShareSceneViewExtension::IsA

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.h, строка 68 · function

```
bool FTextureShareSceneViewExtension::IsA(const FTextureShareSceneViewExtension && Other) const
```

AST · строки 68–71

```
70 Возвращает GetRTTI() == Other.GetRTTI()
```

<a id="sym-912409"></a>

## FTextureShareSceneViewExtension::IsStereoRenderingAllowed

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.h, строка 73 · prototype

```
bool FTextureShareSceneViewExtension::IsStereoRenderingAllowed() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912385)

<a id="sym-912410"></a>

## FTextureShareSceneViewExtension::Release_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.h, строка 76 · function

```
void FTextureShareSceneViewExtension::Release_RenderThread()
```

Выполняет присваивание bUseThisViewExtension из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–79

```
78 Записывает в bUseThisViewExtension значение false
```

<a id="sym-912411"></a>

## FTextureShareSceneViewExtension::PreRenderViewFamily_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.h, строка 82 · prototype

```
void FTextureShareSceneViewExtension::PreRenderViewFamily_RenderThread(FRHICommandListImmediate & RHICmdList,FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0913.md#sym-912393)

<a id="sym-912412"></a>

## FTextureShareSceneViewExtension::PostRenderViewFamily_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.h, строка 83 · prototype

```
void FTextureShareSceneViewExtension::PostRenderViewFamily_RenderThread(FRHICommandListImmediate & RHICmdList,FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0913.md#sym-912394)

<a id="sym-912413"></a>

## FTextureShareSceneViewExtension::IsEnabled_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/ViewExtension/TextureShareSceneViewExtension.h, строка 86 · prototype

```
bool FTextureShareSceneViewExtension::IsEnabled_RenderThread() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912387)

Комментарий исходника

```
true, if this VE can be used.
```

<a id="sym-912414"></a>

## UE::TextureShare::WorldSubsystem::TextureShareAPI

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystem.cpp, строка 29 · function

```
ITextureShareAPI & UE::TextureShare::WorldSubsystem::TextureShareAPI()
```

Границы Ctags · строки 29–33

```
31 Объявляет — static ITextureShareAPI& TextureShareAPISingletone = ITextureShare::Get().GetTextureShareAPI();
32 Возвращает TextureShareAPISingletone
```

<a id="sym-912415"></a>

## UTextureShareWorldSubsystem::UTextureShareWorldSubsystem

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystem.cpp, строка 40 · function

```
UTextureShareWorldSubsystem::UTextureShareWorldSubsystem()
```

AST · строки 40–48

```
42 Объявляет — FTextureShareSettings PluginSettings = FTextureShareSettings::GetSettings();
43 Если (PluginSettings.bCreateDefaults)
46   Записывает в TextureShare значение NewObject<UTextureShare>(GetTransientPackage(), NAME_None, RF_Transient | RF_ArchetypeObject | RF_Public | RF_Transactional)
```

<a id="sym-912416"></a>

## UTextureShareWorldSubsystem::~UTextureShareWorldSubsystem

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystem.cpp, строка 50 · function

```
UTextureShareWorldSubsystem::~UTextureShareWorldSubsystem()
```

Выполняет присваивание TextureShare из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–53

```
52 Записывает в TextureShare значение nullptr
```

<a id="sym-912417"></a>

## UTextureShareWorldSubsystem::GetStatId

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystem.cpp, строка 56 · function

```
TStatId UTextureShareWorldSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UTextureShareWorldSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UTextureShareWorldSubsystem, STATGROUP_Tickables)
```

<a id="sym-912418"></a>

## UTextureShareWorldSubsystem::Initialize

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystem.cpp, строка 61 · function

```
void UTextureShareWorldSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

Передаёт управление Super::Initialize с аргументами Collection. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает Super::Initialize(Collection)
```

<a id="sym-912419"></a>

## UTextureShareWorldSubsystem::Deinitialize

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystem.cpp, строка 66 · function

```
void UTextureShareWorldSubsystem::Deinitialize()
```

AST · строки 66–74

```
68 Если (UWorld* World = GetWorld())
70   Вызывает OnWorldEndPlay(*World)
73 Вызывает Super::Deinitialize()
```

<a id="sym-912420"></a>

## UTextureShareWorldSubsystem::Release

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystem.cpp, строка 77 · function

```
void UTextureShareWorldSubsystem::Release()
```

AST · строки 77–89

```
80 Перебор — for (const FString& TextureShareNameIt : NamesOfExistingObjects)
82   Если (!TextureShareNameIt.IsEmpty())
84     Вызывает TextureShareAPI().RemoveObject(TextureShareNameIt)
88 Вызывает NamesOfExistingObjects.Empty()
```

<a id="sym-912421"></a>

## UTextureShareWorldSubsystem::OnWorldBeginPlay

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystem.cpp, строка 92 · function

```
void UTextureShareWorldSubsystem::OnWorldBeginPlay(UWorld & InWorld)
```

AST · строки 92–107

```
94 Записывает в bWorldPlay значение true
96 Вызывает UE_TS_LOG(LogTextureShareWorldSubsystem, Verbose, TEXT("OnWorldBeginPlay"))
98 Объявляет — FTextureShareSettings PluginSettings = FTextureShareSettings::GetSettings();
99 Если (!PluginSettings.ProcessName.IsEmpty())
101   Вызывает TextureShareAPI().SetProcessName(PluginSettings.ProcessName)
104 Вызывает TextureShareAPI().OnWorldBeginPlay(InWorld)
106 Вызывает Super::OnWorldBeginPlay(InWorld)
```

<a id="sym-912422"></a>

## UTextureShareWorldSubsystem::OnWorldEndPlay

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystem.cpp, строка 109 · function

```
void UTextureShareWorldSubsystem::OnWorldEndPlay(UWorld & InWorld)
```

AST · строки 109–120

```
111 Если (bWorldPlay)
113   Вызывает UE_TS_LOG(LogTextureShareWorldSubsystem, Verbose, TEXT("OnWorldEndPlay"))
115   Вызывает TextureShareAPI().OnWorldEndPlay(InWorld)
117   Записывает в bWorldPlay значение false
118   Вызывает Release()
```

<a id="sym-912423"></a>

## UTextureShareWorldSubsystem::Tick

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystem.cpp, строка 122 · function

```
void UTextureShareWorldSubsystem::Tick(float DeltaTime)
```

AST · строки 122–226

```
124 Если (bWorldPlay)
126   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TextureShare::WorldSubsystem::Tick)
128   Если (CVarTextureShareUseWorldSubsystem.GetValueOnGameThread() > 0)
130     Если (TextureShare && TextureShare->IsEnabled())
134       Объявляет — const TSet<FString> PrevFrameObjectNames(NamesOfExistingObjects);
135       Записывает в NamesOfExistingObjects значение TextureShare->GetTextureShareObjectNames()
138       Перебор — for (const FString& ShareNameIt : PrevFrameObjectNames)
140         Если (NamesOfExistingObjects.Contains(ShareNameIt) == false)
142           Если (!ShareNameIt.IsEmpty())
144             Вызывает TextureShareAPI().RemoveObject(ShareNameIt)
151     Если (UWorld* World = GetWorld())
153       Если (UGameViewportClient* GameViewportClient = World->GetGameViewport())
155         Если (FViewport* DstViewport = GameViewportClient->Viewport)
158           Перебор — for (const FString& ShareNameIt : NamesOfExistingObjects)
160             Если (UTextureShareObject* BPTextureShareObject = TextureShare->GetTextureShareObject(ShareNameIt))
162               Объявляет — static ITextureShareAPI& TextureShareAPI = ITextureShare::Get().GetTextureShareAPI();
163               Объявляет — const TSharedPtr<ITextureShareObject, ESPMode::ThreadSafe> TextureShareObject = TextureShareAPI.GetOrCreateObject( BPTextureShareObject->Desc.GetTextureShareObjectName());
166               Если (TextureShareObject.IsValid())
169                 Вызывает TextureShareObject->SetProcessId(TextureShare->ProcessName)
172                 Объявляет — const FTextureShareObjectSyncSettings InBPSyncSettings = BPTextureShareObject->Desc.Settings;
174                 Объявляет — FTextureShareCoreSyncSettings InOutSyncSetting = TextureShareObject->GetSyncSetting();
176                 Записывает в InOutSyncSetting.TimeoutSettings.FrameBeginTimeOut значение InBPSyncSettings.FrameConnectTimeOut
177                 Записывает в InOutSyncSetting.TimeoutSettings.FrameSyncTimeOut значение InBPSyncSettings.FrameSyncTimeOut
179                 Записывает в InOutSyncSetting.FrameSyncSettings значение TextureShareObject->GetFrameSyncSettings(ETextureShareFrameSyncTemplate::Default)
181                 Вызывает TextureShareObject->SetSyncSetting(InOutSyncSetting)
185                 Объявляет — TSharedRef<FTextureShareWorldSubsystemContext, ESPMode::ThreadSafe> TextureShareContext = MakeShared<FTextureShareWorldSubsystemContext, ESPMode::ThreadSafe>();
191                 Перебор — for (const FTextureShareSendTextureDesc& SendTextureDescIt : BPTextureShareObject->Textures.SendTextures)
193                   Объявляет — FTextureShareWorldSubsystemTextureProxy SendTextureProxy(SendTextureDescIt);
194                   Если (SendTextureProxy.IsEnabled())
196                     Вызывает TextureShareContext->Send.Emplace(SendTextureDescIt.Name, SendTextureProxy)
201                 Перебор — for (const FTextureShareReceiveTextureDesc& ReceiveTextureDescIt : BPTextureShareObject->Textures.ReceiveTextures)
203                   Объявляет — FTextureShareWorldSubsystemRenderTargetResourceProxy ReceiveRTTProxy(ReceiveTextureDescIt);
204                   Если (ReceiveRTTProxy.IsEnabled())
206                     Вызывает TextureShareContext->Receive.Emplace(ReceiveTextureDescIt.Name, ReceiveRTTProxy)
212                 Вызывает TextureShareObject->SetTextureShareContext(TextureShareContext)
215                 Вызывает TextureShareContext->Tick(*TextureShareObject, *BPTextureShareObject, DstViewport)
225 Вызывает Super::Tick(DeltaTime)
```

<a id="sym-912424"></a>

## UTextureShareWorldSubsystem::UTextureShareWorldSubsystem

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystem.h, строка 24 · prototype

```
UTextureShareWorldSubsystem::UTextureShareWorldSubsystem()
```

[Разбор связанной реализации](symbols-0913.md#sym-912415)

<a id="sym-912425"></a>

## UTextureShareWorldSubsystem::~UTextureShareWorldSubsystem

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystem.h, строка 25 · prototype

```
UTextureShareWorldSubsystem::~UTextureShareWorldSubsystem()
```

[Разбор связанной реализации](symbols-0913.md#sym-912416)

<a id="sym-912426"></a>

## UTextureShareWorldSubsystem::OnWorldBeginPlay

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystem.h, строка 28 · prototype

```
void UTextureShareWorldSubsystem::OnWorldBeginPlay(UWorld & InWorld)
```

[Разбор связанной реализации](symbols-0913.md#sym-912421)

<a id="sym-912427"></a>

## UTextureShareWorldSubsystem::OnWorldEndPlay

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystem.h, строка 29 · prototype

```
void UTextureShareWorldSubsystem::OnWorldEndPlay(UWorld & InWorld)
```

[Разбор связанной реализации](symbols-0913.md#sym-912422)

<a id="sym-912428"></a>

## UTextureShareWorldSubsystem::IsTickable

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystem.h, строка 33 · function

```
bool UTextureShareWorldSubsystem::IsTickable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-912429"></a>

## UTextureShareWorldSubsystem::IsTickableInEditor

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystem.h, строка 34 · function

```
bool UTextureShareWorldSubsystem::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-912430"></a>

## UTextureShareWorldSubsystem::Tick

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystem.h, строка 35 · prototype

```
void UTextureShareWorldSubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0913.md#sym-912423)

<a id="sym-912431"></a>

## UTextureShareWorldSubsystem::GetStatId

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystem.h, строка 36 · prototype

```
TStatId UTextureShareWorldSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912417)

<a id="sym-912432"></a>

## UTextureShareWorldSubsystem::Initialize

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystem.h, строка 41 · prototype

```
void UTextureShareWorldSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0913.md#sym-912418)

Комментарий исходника

```
~USubsystem implementation Begin
```

<a id="sym-912433"></a>

## UTextureShareWorldSubsystem::Deinitialize

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystem.h, строка 42 · prototype

```
void UTextureShareWorldSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0913.md#sym-912419)

<a id="sym-912434"></a>

## UTextureShareWorldSubsystem::GetTextureShare

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystem.h, строка 48 · function

```
UTextureShare * UTextureShareWorldSubsystem::GetTextureShare() const
```

AST · строки 48–51

```
50 Возвращает TextureShare
```

<a id="sym-912435"></a>

## UTextureShareWorldSubsystem::Release

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystem.h, строка 60 · prototype

```
void UTextureShareWorldSubsystem::Release()
```

[Разбор связанной реализации](symbols-0913.md#sym-912420)

Комментарий исходника

```
Release objects and resources
```

<a id="sym-912436"></a>

## UE::TextureShareWorldSubsystemContext::GetTextureShareAPI

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.cpp, строка 24 · function

```
ITextureShareAPI & UE::TextureShareWorldSubsystemContext::GetTextureShareAPI()
```

Границы Ctags · строки 24–29

```
26 Объявляет — static ITextureShareAPI& TextureShareAPISingleton = ITextureShare::Get().GetTextureShareAPI();
28 Возвращает TextureShareAPISingleton
```

<a id="sym-912437"></a>

## UE::TextureShareWorldSubsystemContext::GetBackbufferGamma

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.cpp, строка 31 · function

```
float UE::TextureShareWorldSubsystemContext::GetBackbufferGamma()
```

AST · строки 31–35

```
34 Возвращает 2.2f
```

<a id="sym-912438"></a>

## UE::TextureShareWorldSubsystemContext::FStereoViewDesc::FStereoViewDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.cpp, строка 40 · function

```
UE::TextureShareWorldSubsystemContext::FStereoViewDesc::FStereoViewDesc(const int32 InStereoViewIndex,const EStereoscopicPass InStereoscopicPass)
```

AST · строки 40–42

```
41 Инициализирует — : StereoViewIndex(InStereoViewIndex), StereoscopicPass(InStereoscopicPass)
42 Пустое тело функции.
```

<a id="sym-912439"></a>

## UE::TextureShareWorldSubsystemContext::FStereoViewDesc::operator ==

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.cpp, строка 44 · function

```
bool UE::TextureShareWorldSubsystemContext::FStereoViewDesc::operator ==(const FStereoViewDesc & In) const
```

AST · строки 44–48

```
46 Возвращает StereoViewIndex == In.StereoViewIndex && StereoscopicPass == In.StereoscopicPass
```

<a id="sym-912440"></a>

## UE::TextureShareWorldSubsystemContext::GetSupportedStereoViews

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.cpp, строка 60 · function

```
const TMap<ETextureShareEyeType,FStereoViewDesc> & UE::TextureShareWorldSubsystemContext::GetSupportedStereoViews()
```

Границы Ctags · строки 60–72

```
62 Объявляет — static TMap<ETextureShareEyeType, FStereoViewDesc> SupportedStereoViews;
63 Если (SupportedStereoViews.IsEmpty())
66   Вызывает SupportedStereoViews.Emplace(ETextureShareEyeType::Default, FStereoViewDesc(INDEX_NONE, EStereoscopicPass::eSSP_FULL))
67   Вызывает SupportedStereoViews.Emplace(ETextureShareEyeType::StereoLeft, FStereoViewDesc(0, EStereoscopicPass::eSSP_PRIMARY))
68   Вызывает SupportedStereoViews.Emplace(ETextureShareEyeType::StereoRight, FStereoViewDesc(1, EStereoscopicPass::eSSP_SECONDARY))
71 Возвращает SupportedStereoViews
```

<a id="sym-912441"></a>

## UE::TextureShareWorldSubsystemContext::IsViewFamilySupported

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.cpp, строка 77 · function

```
bool UE::TextureShareWorldSubsystemContext::IsViewFamilySupported(const FSceneViewFamily & InViewFamily)
```

AST · строки 77–94

```
79 Перебор — for (const FSceneView* SceneViewIt : InViewFamily.Views)
81   Если (SceneViewIt)
83     Если (const ETextureShareEyeType* EyeType = GetSupportedStereoViews().FindKey( FStereoViewDesc(SceneViewIt->StereoViewIndex, SceneViewIt->StereoPass)))
87       Возвращает true
93 Возвращает false
```

<a id="sym-912442"></a>

## FTextureShareWorldSubsystemContext::Tick_GameThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.cpp, строка 97 · function

```
void FTextureShareWorldSubsystemContext::Tick_GameThread(ITextureShareObject & TextureShareObject)
```

AST · строки 97–156

```
99 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TextureShare::WorldSubsystemContext::Tick_GameThread)
101 Объявляет — using namespace UE::TextureShareWorldSubsystemContext;
102 Если (TextureShareObject.BeginFrameSync())
105   Вызывает TextureShareObject.GetCoreData().FrameMarker.NextFrame()
107   Объявляет — FTextureShareCustomData* CustomData = IsValid(TextureShareUObject.Get()) ? &TextureShareUObject->CustomData : nullptr;
110   Если (CustomData && !CustomData->SendParameters.IsEmpty())
112     Перебор — for (const TPair<FString, FString>& ParamIt : CustomData->SendParameters)
114       Вызывает TextureShareObject.GetCoreData().CustomData.Add(FTextureShareCoreCustomData(ParamIt.Key, ParamIt.Value))
118   Если (TextureShareObject.FrameSync(ETextureShareSyncStep::FramePreSetupBegin))
122     Перебор — for (const FTextureShareCoreObjectData& ObjectDataIt : TextureShareObject.GetReceivedCoreObjectData())
124       Перебор — for (const FTextureShareCoreResourceRequest& RequestIt : ObjectDataIt.Data.ResourceRequests)
127         Объявляет — const FTextureShareCoreViewDesc& ViewDesc = RequestIt.ResourceDesc.ViewDesc;
128         Если (const FStereoViewDesc* StereoViewDesc = GetSupportedStereoViews().Find(ViewDesc.EyeType))
130           Вызывает TextureShareObject.GetData().Views.Add(ViewDesc, StereoViewDesc->StereoViewIndex, StereoViewDesc->StereoscopicPass)
137     Если (CustomData)
139       Вызывает CustomData->ReceivedParameters.Empty()
140       Перебор — for (const FTextureShareCoreObjectData& ObjectDataIt : TextureShareObject.GetReceivedCoreObjectData())
142         Перебор — for (const FTextureShareCoreCustomData& ParamIt : ObjectDataIt.Data.CustomData)
144           Вызывает CustomData->ReceivedParameters.Emplace(ParamIt.Key, ParamIt.Value)
150   Записывает в bGameThreadSynchronized значение TextureShareObject.EndFrameSync()
152   Вызывает UE_TS_LOG(LogTextureShareWorldSubsystem, Log, TEXT("%s:Tick_GameThread() %s"), *TextureShareObject.GetName(), bGameThreadSynchronized ? TEXT("successfully completed") : TEXT("Failed."))
```

<a id="sym-912443"></a>

## FTextureShareWorldSubsystemContext::Tick

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.cpp, строка 158 · function

```
void FTextureShareWorldSubsystemContext::Tick(ITextureShareObject & Object,UTextureShareObject & InOutTextureShareUObject,FViewport * InViewport)
```

AST · строки 158–176

```
163 Объявляет — using namespace UE::TextureShareWorldSubsystemContext;
165 Вызывает check(IsInGameThread())
168 Записывает в TextureShareUObject значение &InOutTextureShareUObject
170 Вызывает Object.BeginSession(InViewport)
173 Вызывает Object.GetProxy()->SetObjectProxyFlags(Object.GetProxy()->GetObjectProxyFlags() | ETextureShareObjectProxyFlags::WritableSceneTextures)
```

<a id="sym-912444"></a>

## FTextureShareWorldSubsystemContext::ShouldUseBackbufferTexture

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.cpp, строка 178 · function

```
bool FTextureShareWorldSubsystemContext::ShouldUseBackbufferTexture(const ITextureShareObjectProxy & ObjectProxy) const
```

AST · строки 178–185

```
181 Объявляет — const FTextureShareCoreResourceRequest* AnyBackbufferResourceRequest = ObjectProxy.GetData_RenderThread().FindResourceRequest( FTextureShareCoreResourceDesc(UE::TextureShareStrings::SceneTextures::Backbuffer, ETextureShareTextureOp::Undefined));
184 Возвращает AnyBackbufferResourceRequest != nullptr
```

<a id="sym-912445"></a>

## FTextureShareWorldSubsystemContext::ShareResources_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.cpp, строка 187 · function

```
void FTextureShareWorldSubsystemContext::ShareResources_RenderThread(FRHICommandListImmediate & RHICmdList,const ITextureShareObjectProxy & ObjectProxy) const
```

AST · строки 187–253

```
189 Если (!ObjectProxy.IsFrameSyncActive_RenderThread())
191   Завершает вызов без значения
195 Объявляет — const int32 GPUIndex = -1;
198 Перебор — for (const TPair<FString, FTextureShareWorldSubsystemTextureProxy>& SendIt : Send)
201   Если (const FTextureShareCoreResourceRequest* ExistResourceRequest = ObjectProxy.GetData_RenderThread().FindResourceRequest( FTextureShareCoreResourceDesc( SendIt.Key.ToLower(), ETextureShareTextureOp::Read)) )
207     Если (FRHITexture* RHITextureToSend = SendIt.Value.Texture ? SendIt.Value.Texture->GetTexture2DRHI() : nullptr)
210       Вызывает ObjectProxy.ShareResource_RenderThread( RHICmdList, *ExistResourceRequest, RHITextureToSend, SendIt.Value.ColorDesc, GPUIndex, SendIt.Value.GetRectIfDefined() )
223 Перебор — for (const TPair<FString, FTextureShareWorldSubsystemRenderTargetResourceProxy>& ReceiveIt : Receive)
226   Если (const FTextureShareCoreResourceRequest* ExistResourceRequest = ObjectProxy.GetData_RenderThread().FindResourceRequest( FTextureShareCoreResourceDesc( ReceiveIt.Key.ToLower(), ETextureShareTextureOp::Write, ETextureShareSyncStep::FrameProxyPreRenderEnd)))
232     Если (FTextureRenderTargetResource* const DestRTT = ReceiveIt.Value.RenderTarget)
235       Вызывает ObjectProxy.ShareRenderTargetResource_RenderThread( RHICmdList, *ExistResourceRequest, DestRTT, ReceiveIt.Value.ColorDesc, GPUIndex, ReceiveIt.Value.GetRectIfDefined())
246 Вызывает ObjectProxy.FrameSync_RenderThread(RHICmdList, ETextureShareSyncStep::FrameProxyPreRenderEnd)
249 Если (!ShouldUseBackbufferTexture(ObjectProxy))
251   Вызывает ObjectProxy.EndFrameSync_RenderThread(RHICmdList)
```

<a id="sym-912446"></a>

## FTextureShareWorldSubsystemContext::OnTextureSharePreRenderViewFamily_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.cpp, строка 255 · function

```
void FTextureShareWorldSubsystemContext::OnTextureSharePreRenderViewFamily_RenderThread(FRHICommandListImmediate & RHICmdList,const ITextureShareObjectProxy & ObjectProxy)
```

AST · строки 255–268

```
258 Если (!bGameThreadSynchronized || ObjectProxy.GetTextureShareContext_RenderThread() != this)
260   Завершает вызов без значения
263 Вызывает UE_TS_LOG(LogTextureShareWorldSubsystem, Log, TEXT("%s:OnTextureSharePreRenderViewFamily_RenderThread()"), *ObjectProxy.GetName_RenderThread())
265 Записывает в bRenderThreadFrameStarted значение true
267 Вызывает ObjectProxy.BeginFrameSync_RenderThread(RHICmdList)
```

<a id="sym-912447"></a>

## FTextureShareWorldSubsystemContext::OnTextureSharePostRenderViewFamily_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.cpp, строка 270 · function

```
void FTextureShareWorldSubsystemContext::OnTextureSharePostRenderViewFamily_RenderThread(FRHICommandListImmediate & RHICmdList,const ITextureShareObjectProxy & ObjectProxy)
```

AST · строки 270–281

```
273 Если (!bGameThreadSynchronized || ObjectProxy.GetTextureShareContext_RenderThread() != this)
275   Завершает вызов без значения
278 Вызывает UE_TS_LOG(LogTextureShareWorldSubsystem, Log, TEXT("%s:OnTextureSharePostRenderViewFamily_RenderThread()"), *ObjectProxy.GetName_RenderThread())
280 Вызывает ShareResources_RenderThread(RHICmdList, ObjectProxy)
```

<a id="sym-912448"></a>

## FTextureShareWorldSubsystemContext::GameViewportEndDraw_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.cpp, строка 283 · function

```
void FTextureShareWorldSubsystemContext::GameViewportEndDraw_RenderThread(FRHICommandListImmediate & RHICmdList,const ITextureShareObjectProxy & ObjectProxy)
```

AST · строки 283–304

```
287 Если (bRenderThreadFrameStarted)
289   Завершает вызов без значения
293 Если (!bGameThreadSynchronized || ObjectProxy.GetTextureShareContext_RenderThread() != this)
295   Завершает вызов без значения
298 Вызывает UE_TS_LOG(LogTextureShareWorldSubsystem, Log, TEXT("%s:GameViewportEndDraw_RenderThread()"), *ObjectProxy.GetName_RenderThread())
301 Записывает в bRenderThreadFrameStarted значение true
302 Вызывает ObjectProxy.BeginFrameSync_RenderThread(RHICmdList)
303 Вызывает ShareResources_RenderThread(RHICmdList, ObjectProxy)
```

<a id="sym-912449"></a>

## FTextureShareWorldSubsystemContext::OnTextureShareBackBufferReadyToPresent_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.cpp, строка 306 · function

```
void FTextureShareWorldSubsystemContext::OnTextureShareBackBufferReadyToPresent_RenderThread(SWindow & SlateWindow,const FTextureRHIRef & InBackbuffer,const ITextureShareObjectProxy & ObjectProxy)
```

AST · строки 306–360

```
309 Если (!bGameThreadSynchronized || ObjectProxy.GetTextureShareContext_RenderThread() != this)
311   Завершает вызов без значения
314 Если (!ShouldUseBackbufferTexture(ObjectProxy))
316   Завершает вызов без значения
319 Объявляет — using namespace UE::TextureShareWorldSubsystemContext;
320 Вызывает UE_TS_LOG(LogTextureShareWorldSubsystem, Log, TEXT("%s:OnTextureShareBackBufferReadyToPresent_RenderThread()"), *ObjectProxy.GetName_RenderThread())
322 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
324 Если (ObjectProxy.IsFrameSyncActive_RenderThread())
327   Объявляет — FRHITexture* RHIBackbufferTexture = InBackbuffer.IsValid() ? InBackbuffer.GetReference() : nullptr;
328   Если (RHIBackbufferTexture && ObjectProxy.IsFrameSyncActive_RenderThread())
332     Объявляет — const int32 GPUIndex = -1;
334     Объявляет — const float BackbufferGamma = GetBackbufferGamma();
337     Объявляет — const FTextureShareColorDesc BackbufferColorDesc(BackbufferGamma);
340     Вызывает ObjectProxy.ShareResource_RenderThread(RHICmdList, FTextureShareCoreResourceDesc( UE::TextureShareStrings::SceneTextures::Backbuffer, ETextureShareTextureOp::Read), RHIBackbufferTexture, BackbufferColorDesc, GPUIndex)
347     Вызывает ObjectProxy.ShareResource_RenderThread(RHICmdList, FTextureShareCoreResourceDesc( UE::TextureShareStrings::SceneTextures::Backbuffer, ETextureShareTextureOp::Write, ETextureShareSyncStep::FrameProxyBackBufferReadyToPresentEnd), RHIBackbufferTexture, BackbufferColorDesc, GPUIndex)
356 Вызывает ObjectProxy.FrameSync_RenderThread(RHICmdList, ETextureShareSyncStep::FrameProxyBackBufferReadyToPresentEnd)
359 Вызывает ObjectProxy.EndFrameSync_RenderThread(RHICmdList)
```

<a id="sym-912450"></a>

## FTextureShareWorldSubsystemContext::OnTextureShareGameViewportBeginDraw

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.cpp, строка 362 · function

```
void FTextureShareWorldSubsystemContext::OnTextureShareGameViewportBeginDraw(ITextureShareObject & Object)
```

AST · строки 362–380

```
365 Если (Object.GetTextureShareContext() != this)
367   Завершает вызов без значения
370 Вызывает UE_TS_LOG(LogTextureShareWorldSubsystem, Log, TEXT("%s:OnTextureShareGameViewportBeginDraw()"), *Object.GetName())
372 Если (!bGameThreadUpdated)
375   Записывает в bGameThreadUpdated значение true
378   Вызывает Tick_GameThread(Object)
```

<a id="sym-912451"></a>

## FTextureShareWorldSubsystemContext::OnTextureShareGameViewportEndDraw

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.cpp, строка 382 · function

```
void FTextureShareWorldSubsystemContext::OnTextureShareGameViewportEndDraw(ITextureShareObject & Object)
```

AST · строки 382–406

```
384 Если (!bGameThreadSynchronized)
387   Завершает вызов без значения
391 Если (Object.GetTextureShareContext() != this)
393   Завершает вызов без значения
396 Вызывает UE_TS_LOG(LogTextureShareWorldSubsystem, Log, TEXT("%s:OnTextureShareGameViewportEndDraw()"), *Object.GetName())
398 Вызывает ENQUEUE_RENDER_COMMAND(TextureShareWorldSubsystemContext_EndDraw)( [ Context = SharedThis(this), ObjectProxyRef = Object.GetProxy() ](FRHICommandListImmediate& RHICmdList) { Context->GameViewportEndDraw_RenderThread(RHICmdList, *ObjectProxyRef); })
```

<a id="sym-912452"></a>

## FTextureShareWorldSubsystemContext::OnTextureShareGameViewportEndDraw::__anonfc4ade230102

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.cpp, строка 403 · function

```
FTextureShareWorldSubsystemContext::OnTextureShareGameViewportEndDraw::__anonfc4ade230102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 403–405

```
399 Захват лямбды — [ Context = SharedThis(this), ObjectProxyRef = Object.GetProxy() ]
404 Вызывает Context->GameViewportEndDraw_RenderThread(RHICmdList, *ObjectProxyRef)
```

<a id="sym-912453"></a>

## FTextureShareWorldSubsystemContext::OnTextureShareBeginRenderViewFamily

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.cpp, строка 408 · function

```
void FTextureShareWorldSubsystemContext::OnTextureShareBeginRenderViewFamily(FSceneViewFamily & ViewFamily,ITextureShareObject & Object)
```

AST · строки 408–434

```
411 Если (Object.GetTextureShareContext() != this)
413   Завершает вызов без значения
417 Объявляет — using namespace UE::TextureShareWorldSubsystemContext;
418 Если (!IsViewFamilySupported(ViewFamily))
420   Завершает вызов без значения
423 Вызывает UE_TS_LOG(LogTextureShareWorldSubsystem, Log, TEXT("%s:OnTextureShareBeginRenderViewFamily()"), *Object.GetName())
426 Если (!bGameThreadUpdated)
429   Записывает в bGameThreadUpdated значение true
432   Вызывает Tick_GameThread(Object)
```

<a id="sym-912454"></a>

## FTextureShareWorldSubsystemContext::RegisterTextureShareContextCallbacks

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.cpp, строка 436 · function

```
void FTextureShareWorldSubsystemContext::RegisterTextureShareContextCallbacks()
```

AST · строки 436–451

```
438 Объявляет — using namespace UE::TextureShareWorldSubsystemContext;
440 Вызывает check(IsInGameThread())
442 Если (!bGameThreadCallbacksRegistered)
444   Записывает в bGameThreadCallbacksRegistered значение true
447   Вызывает GetTextureShareAPI().GetCallbacks().OnTextureShareBeginRenderViewFamily().AddRaw(this, &FTextureShareWorldSubsystemContext::OnTextureShareBeginRenderViewFamily)
448   Вызывает GetTextureShareAPI().GetCallbacks().OnTextureShareGameViewportBeginDraw().AddRaw(this, &FTextureShareWorldSubsystemContext::OnTextureShareGameViewportBeginDraw)
449   Вызывает GetTextureShareAPI().GetCallbacks().OnTextureShareGameViewportEndDraw().AddRaw(this, &FTextureShareWorldSubsystemContext::OnTextureShareGameViewportEndDraw)
```

<a id="sym-912455"></a>

## FTextureShareWorldSubsystemContext::UnregisterTextureShareContextCallbacks

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.cpp, строка 453 · function

```
void FTextureShareWorldSubsystemContext::UnregisterTextureShareContextCallbacks()
```

AST · строки 453–468

```
455 Объявляет — using namespace UE::TextureShareWorldSubsystemContext;
457 Вызывает check(IsInRenderingThread())
459 Если (bGameThreadCallbacksRegistered)
461   Записывает в bGameThreadCallbacksRegistered значение false
464   Вызывает GetTextureShareAPI().GetCallbacks().OnTextureShareBeginRenderViewFamily().RemoveAll(this)
465   Вызывает GetTextureShareAPI().GetCallbacks().OnTextureShareGameViewportBeginDraw().RemoveAll(this)
466   Вызывает GetTextureShareAPI().GetCallbacks().OnTextureShareGameViewportEndDraw().RemoveAll(this)
```

<a id="sym-912456"></a>

## FTextureShareWorldSubsystemContext::RegisterTextureShareContextCallbacks_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.cpp, строка 470 · function

```
void FTextureShareWorldSubsystemContext::RegisterTextureShareContextCallbacks_RenderThread()
```

AST · строки 470–485

```
472 Объявляет — using namespace UE::TextureShareWorldSubsystemContext;
474 Вызывает check(IsInRenderingThread())
476 Если (!bRTCallbacksRegistered)
478   Записывает в bRTCallbacksRegistered значение true
481   Вызывает GetTextureShareAPI().GetCallbacks().OnTextureSharePreRenderViewFamily_RenderThread().AddRaw(this, &FTextureShareWorldSubsystemContext::OnTextureSharePreRenderViewFamily_RenderThread)
482   Вызывает GetTextureShareAPI().GetCallbacks().OnTextureSharePostRenderViewFamily_RenderThread().AddRaw(this, &FTextureShareWorldSubsystemContext::OnTextureSharePostRenderViewFamily_RenderThread)
483   Вызывает GetTextureShareAPI().GetCallbacks().OnTextureShareBackBufferReadyToPresent_RenderThread().AddRaw(this, &FTextureShareWorldSubsystemContext::OnTextureShareBackBufferReadyToPresent_RenderThread)
```

<a id="sym-912457"></a>

## FTextureShareWorldSubsystemContext::UnregisterTextureShareContextCallbacks_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.cpp, строка 488 · function

```
void FTextureShareWorldSubsystemContext::UnregisterTextureShareContextCallbacks_RenderThread()
```

AST · строки 488–503

```
490 Объявляет — using namespace UE::TextureShareWorldSubsystemContext;
492 Вызывает check(IsInRenderingThread())
494 Если (bRTCallbacksRegistered)
496   Записывает в bRTCallbacksRegistered значение false
499   Вызывает GetTextureShareAPI().GetCallbacks().OnTextureSharePreRenderViewFamily_RenderThread().RemoveAll(this)
500   Вызывает GetTextureShareAPI().GetCallbacks().OnTextureSharePostRenderViewFamily_RenderThread().RemoveAll(this)
501   Вызывает GetTextureShareAPI().GetCallbacks().OnTextureShareBackBufferReadyToPresent_RenderThread().RemoveAll(this)
```

<a id="sym-912458"></a>

## FTextureShareWorldSubsystemContext::~FTextureShareWorldSubsystemContext

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.h, строка 23 · prototype

```
FTextureShareWorldSubsystemContext::~FTextureShareWorldSubsystemContext()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-912459"></a>

## FTextureShareWorldSubsystemContext::RegisterTextureShareContextCallbacks

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.h, строка 25 · prototype

```
void FTextureShareWorldSubsystemContext::RegisterTextureShareContextCallbacks()
```

[Разбор связанной реализации](symbols-0913.md#sym-912454)

<a id="sym-912460"></a>

## FTextureShareWorldSubsystemContext::UnregisterTextureShareContextCallbacks

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.h, строка 26 · prototype

```
void FTextureShareWorldSubsystemContext::UnregisterTextureShareContextCallbacks()
```

[Разбор связанной реализации](symbols-0913.md#sym-912455)

<a id="sym-912461"></a>

## FTextureShareWorldSubsystemContext::RegisterTextureShareContextCallbacks_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.h, строка 28 · prototype

```
void FTextureShareWorldSubsystemContext::RegisterTextureShareContextCallbacks_RenderThread()
```

[Разбор связанной реализации](symbols-0913.md#sym-912456)

<a id="sym-912462"></a>

## FTextureShareWorldSubsystemContext::UnregisterTextureShareContextCallbacks_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.h, строка 29 · prototype

```
void FTextureShareWorldSubsystemContext::UnregisterTextureShareContextCallbacks_RenderThread()
```

[Разбор связанной реализации](symbols-0913.md#sym-912457)

<a id="sym-912463"></a>

## FTextureShareWorldSubsystemContext::Tick

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.h, строка 38 · prototype

```
void FTextureShareWorldSubsystemContext::Tick(ITextureShareObject & Object,UTextureShareObject & TextureShareUObject,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0913.md#sym-912443)

Комментарий исходника

```
Implement tick for the TextureShare object.
@param TextureShareObject  - (in) TS object to process
@param TextureShareUObject - (in,out) TS UObject.
@param Viewport            - the viewport that shared by TS
```

<a id="sym-912464"></a>

## FTextureShareWorldSubsystemContext::GameViewportEndDraw_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.h, строка 44 · prototype

```
void FTextureShareWorldSubsystemContext::GameViewportEndDraw_RenderThread(FRHICommandListImmediate & RHICmdList,const ITextureShareObjectProxy & ObjectProxy)
```

[Разбор связанной реализации](symbols-0913.md#sym-912448)

Комментарий исходника

```
Called on rendering thread, after viewfamily is rendered.
```

<a id="sym-912465"></a>

## FTextureShareWorldSubsystemContext::OnTextureShareBeginRenderViewFamily

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.h, строка 50 · prototype

```
void FTextureShareWorldSubsystemContext::OnTextureShareBeginRenderViewFamily(FSceneViewFamily & ViewFamily,ITextureShareObject & Object)
```

[Разбор связанной реализации](symbols-0913.md#sym-912453)

Комментарий исходника

```
Called for each view family that are rendered in the frame.
```

<a id="sym-912466"></a>

## FTextureShareWorldSubsystemContext::OnTextureSharePreRenderViewFamily_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.h, строка 53 · prototype

```
void FTextureShareWorldSubsystemContext::OnTextureSharePreRenderViewFamily_RenderThread(FRHICommandListImmediate & RHICmdList,const ITextureShareObjectProxy & ObjectProxy)
```

[Разбор связанной реализации](symbols-0913.md#sym-912446)

Комментарий исходника

```
Called from the FTextureShareSceneViewExtension in the rendering thread just before rendering starts.
```

<a id="sym-912467"></a>

## FTextureShareWorldSubsystemContext::OnTextureSharePostRenderViewFamily_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.h, строка 56 · prototype

```
void FTextureShareWorldSubsystemContext::OnTextureSharePostRenderViewFamily_RenderThread(FRHICommandListImmediate & RHICmdList,const ITextureShareObjectProxy & ObjectProxy)
```

[Разбор связанной реализации](symbols-0913.md#sym-912447)

Комментарий исходника

```
Called from the FTextureShareSceneViewExtension in the rendering thread immediately after rendering completes.
```

<a id="sym-912468"></a>

## FTextureShareWorldSubsystemContext::OnTextureShareBackBufferReadyToPresent_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.h, строка 59 · prototype

```
void FTextureShareWorldSubsystemContext::OnTextureShareBackBufferReadyToPresent_RenderThread(SWindow & SlateWindow,const FTextureRHIRef & RHITexture,const ITextureShareObjectProxy & ObjectProxy)
```

[Разбор связанной реализации](symbols-0913.md#sym-912449)

Комментарий исходника

```
Called from the FTextureShareSceneViewExtension in the rendering thread just before present.
```

<a id="sym-912469"></a>

## FTextureShareWorldSubsystemContext::OnTextureShareGameViewportBeginDraw

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.h, строка 62 · prototype

```
void FTextureShareWorldSubsystemContext::OnTextureShareGameViewportBeginDraw(ITextureShareObject & Object)
```

[Разбор связанной реализации](symbols-0913.md#sym-912450)

Комментарий исходника

```
GameViewport event onBeginDraw.
```

<a id="sym-912470"></a>

## FTextureShareWorldSubsystemContext::OnTextureShareGameViewportEndDraw

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.h, строка 65 · prototype

```
void FTextureShareWorldSubsystemContext::OnTextureShareGameViewportEndDraw(ITextureShareObject & Object)
```

[Разбор связанной реализации](symbols-0913.md#sym-912451)

Комментарий исходника

```
GameViewport event onEndDraw.
```

<a id="sym-912471"></a>

## FTextureShareWorldSubsystemContext::Tick_GameThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.h, строка 70 · prototype

```
void FTextureShareWorldSubsystemContext::Tick_GameThread(ITextureShareObject & TextureShareObject)
```

[Разбор связанной реализации](symbols-0913.md#sym-912442)

Комментарий исходника

```
Update TS object on the game thread.
```

<a id="sym-912472"></a>

## FTextureShareWorldSubsystemContext::ShouldUseBackbufferTexture

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.h, строка 73 · prototype

```
bool FTextureShareWorldSubsystemContext::ShouldUseBackbufferTexture(const ITextureShareObjectProxy & ObjectProxy) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912444)

Комментарий исходника

```
Returns true is backbuffer texture is shared.
```

<a id="sym-912473"></a>

## FTextureShareWorldSubsystemContext::ShareResources_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemContext.h, строка 78 · prototype

```
void FTextureShareWorldSubsystemContext::ShareResources_RenderThread(FRHICommandListImmediate & RHICmdList,const ITextureShareObjectProxy & ObjectProxy) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912445)

Комментарий исходника

```
Share resources of this context
```

<a id="sym-912474"></a>

## FTextureShareWorldSubsystemProxyBase::IsRectValid

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemProxy.cpp, строка 7 · function

```
bool FTextureShareWorldSubsystemProxyBase::IsRectValid() const
```

AST · строки 7–18

```
9 Если (const FIntRect* DefinedRectPtr = GetRectIfDefined())
11   Если (DefinedRectPtr->Size().GetMin() <= 0)
13     Возвращает false
17 Возвращает true
```

<a id="sym-912475"></a>

## FTextureShareWorldSubsystemProxyBase::GetRectIfDefined

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemProxy.cpp, строка 20 · function

```
const FIntRect * FTextureShareWorldSubsystemProxyBase::GetRectIfDefined() const
```

AST · строки 20–28

```
22 Если (!Rect.IsEmpty())
24   Возвращает &Rect
27 Возвращает nullptr
```

<a id="sym-912476"></a>

## FTextureShareWorldSubsystemTextureProxy::FTextureShareWorldSubsystemTextureProxy

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemProxy.cpp, строка 30 · function

```
FTextureShareWorldSubsystemTextureProxy::FTextureShareWorldSubsystemTextureProxy(const FTextureShareSendTextureDesc & InSendTextureDesc)
```

AST · строки 30–48

```
32 Если (UTexture* SrcTexture = InSendTextureDesc.Texture)
35   Записывает в Texture значение SrcTexture->GetResource()
40   Объявляет — const float TexturesGamma = 1.0f;
43   Объявляет — const FTextureShareColorDesc TextureColorDesc(TexturesGamma);
45   Записывает в ColorDesc значение TextureColorDesc
```

<a id="sym-912477"></a>

## FTextureShareWorldSubsystemTextureProxy::IsEnabled

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemProxy.cpp, строка 51 · function

```
bool FTextureShareWorldSubsystemTextureProxy::IsEnabled() const
```

AST · строки 51–54

```
53 Возвращает Texture && IsRectValid()
```

<a id="sym-912478"></a>

## FTextureShareWorldSubsystemRenderTargetResourceProxy::FTextureShareWorldSubsystemRenderTargetResourceProxy

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemProxy.cpp, строка 56 · function

```
FTextureShareWorldSubsystemRenderTargetResourceProxy::FTextureShareWorldSubsystemRenderTargetResourceProxy(const FTextureShareReceiveTextureDesc & InReceiveTextureDesc)
```

AST · строки 56–73

```
58 Если (FTextureRenderTargetResource* ReceiveTexture = InReceiveTextureDesc.Texture ? InReceiveTextureDesc.Texture->GameThread_GetRenderTargetResource() : nullptr)
60   Записывает в RenderTarget значение ReceiveTexture
65   Объявляет — const float TexturesGamma = 1.0f;
68   Объявляет — const FTextureShareColorDesc TextureColorDesc(TexturesGamma);
70   Записывает в ColorDesc значение TextureColorDesc
```

<a id="sym-912479"></a>

## FTextureShareWorldSubsystemRenderTargetResourceProxy::IsEnabled

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemProxy.cpp, строка 76 · function

```
bool FTextureShareWorldSubsystemRenderTargetResourceProxy::IsEnabled() const
```

AST · строки 76–79

```
78 Возвращает RenderTarget && IsRectValid()
```

<a id="sym-912480"></a>

## FTextureShareWorldSubsystemProxyBase::IsRectValid

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemProxy.h, строка 16 · prototype

```
bool FTextureShareWorldSubsystemProxyBase::IsRectValid() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912474)

Комментарий исходника

```
Is rect valid and can be used.
```

<a id="sym-912481"></a>

## FTextureShareWorldSubsystemProxyBase::GetRectIfDefined

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemProxy.h, строка 19 · prototype

```
const FIntRect * FTextureShareWorldSubsystemProxyBase::GetRectIfDefined() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912475)

Комментарий исходника

```
Returns a pointer to the region if defined, or nullptr.
```

<a id="sym-912482"></a>

## FTextureShareWorldSubsystemTextureProxy::FTextureShareWorldSubsystemTextureProxy

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemProxy.h, строка 32 · prototype

```
FTextureShareWorldSubsystemTextureProxy::FTextureShareWorldSubsystemTextureProxy(const FTextureShareSendTextureDesc & InSendTextureDesc)
```

[Разбор связанной реализации](symbols-0913.md#sym-912476)

<a id="sym-912483"></a>

## FTextureShareWorldSubsystemTextureProxy::IsEnabled

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemProxy.h, строка 35 · prototype

```
bool FTextureShareWorldSubsystemTextureProxy::IsEnabled() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912477)

Комментарий исходника

```
Is this proxy can be used.
```

<a id="sym-912484"></a>

## FTextureShareWorldSubsystemRenderTargetResourceProxy::FTextureShareWorldSubsystemRenderTargetResourceProxy

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemProxy.h, строка 45 · prototype

```
FTextureShareWorldSubsystemRenderTargetResourceProxy::FTextureShareWorldSubsystemRenderTargetResourceProxy(const FTextureShareReceiveTextureDesc & InReceiveTextureDesc)
```

[Разбор связанной реализации](symbols-0913.md#sym-912478)

<a id="sym-912485"></a>

## FTextureShareWorldSubsystemRenderTargetResourceProxy::IsEnabled

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Game/WorldSubsystem/TextureShareWorldSubsystemProxy.h, строка 48 · prototype

```
bool FTextureShareWorldSubsystemRenderTargetResourceProxy::IsEnabled() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912479)

Комментарий исходника

```
Is this proxy can be used.
```

<a id="sym-912486"></a>

## ITextureShareAPI::~ITextureShareAPI

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareAPI.h, строка 20 · prototype

```
ITextureShareAPI::~ITextureShareAPI()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-912487"></a>

## ITextureShareAPI::OnWorldBeginPlay

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareAPI.h, строка 30 · prototype

```
void ITextureShareAPI::OnWorldBeginPlay(UWorld & InWorld)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912488"></a>

## ITextureShareAPI::OnWorldEndPlay

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareAPI.h, строка 39 · prototype

```
void ITextureShareAPI::OnWorldEndPlay(UWorld & InWorld)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912489"></a>

## ITextureShareAPI::GetOrCreateObject

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareAPI.h, строка 49 · prototype

```
TSharedPtr<ITextureShareObject,ESPMode::ThreadSafe> ITextureShareAPI::GetOrCreateObject(const FString & ShareName,const ETextureShareProcessType InProcessType=ETextureShareProcessType::Undefined)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912490"></a>

## ITextureShareAPI::RemoveObject

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareAPI.h, строка 58 · prototype

```
bool ITextureShareAPI::RemoveObject(const FString & ShareName)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912491"></a>

## ITextureShareAPI::IsObjectExist

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareAPI.h, строка 67 · prototype

```
bool ITextureShareAPI::IsObjectExist(const FString & ShareName) const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912492"></a>

## ITextureShareAPI::GetObject

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareAPI.h, строка 77 · prototype

```
TSharedPtr<ITextureShareObject,ESPMode::ThreadSafe> ITextureShareAPI::GetObject(const FString & ShareName) const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912493"></a>

## ITextureShareAPI::GetObjectProxy_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareAPI.h, строка 86 · prototype

```
TSharedPtr<ITextureShareObjectProxy,ESPMode::ThreadSafe> ITextureShareAPI::GetObjectProxy_RenderThread(const FString & ShareName) const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912494"></a>

## ITextureShareAPI::GetObject

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareAPI.h, строка 95 · prototype

```
TSharedPtr<ITextureShareObject,ESPMode::ThreadSafe> ITextureShareAPI::GetObject(const TSharedRef<const FSceneViewExtensionBase,ESPMode::ThreadSafe> & InViewExtension) const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912495"></a>

## ITextureShareAPI::GetObjectProxy_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareAPI.h, строка 104 · prototype

```
TSharedPtr<ITextureShareObjectProxy,ESPMode::ThreadSafe> ITextureShareAPI::GetObjectProxy_RenderThread(const TSharedRef<const FSceneViewExtensionBase,ESPMode::ThreadSafe> & InViewExtension) const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912496"></a>

## ITextureShareAPI::GetInterprocessObjects

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareAPI.h, строка 115 · prototype

```
bool ITextureShareAPI::GetInterprocessObjects(const FString & InShareName,TArray<struct FTextureShareCoreObjectDesc> & OutInterprocessObjects) const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912497"></a>

## ITextureShareAPI::GetProcessDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareAPI.h, строка 120 · prototype

```
const struct FTextureShareCoreObjectProcessDesc & ITextureShareAPI::GetProcessDesc() const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912498"></a>

## ITextureShareAPI::SetProcessName

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareAPI.h, строка 127 · prototype

```
void ITextureShareAPI::SetProcessName(const FString & InProcessId)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912499"></a>

## ITextureShareAPI::GetCallbacks

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareAPI.h, строка 135 · prototype

```
ITextureShareCallbacks & ITextureShareAPI::GetCallbacks()
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912500"></a>

## ITextureShareAPI::DisableWorldSubsystem

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareAPI.h, строка 146 · function

```
void ITextureShareAPI::DisableWorldSubsystem(const uint8 * InObject)
```

Границы Ctags · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-912501"></a>

## ITextureShareAPI::EnableWorldSubsystem

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareAPI.h, строка 156 · function

```
void ITextureShareAPI::EnableWorldSubsystem(const uint8 * InObject)
```

Границы Ctags · строки 156–156

```
156 Пустое тело функции.
```

<a id="sym-912502"></a>

## ITextureShareAPI::IsWorldSubsystemEnabled

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareAPI.h, строка 162 · function

```
bool ITextureShareAPI::IsWorldSubsystemEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 162–162

```
162 Возвращает false
```

<a id="sym-912503"></a>

## ITextureShareCallbacks::Get

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 47 · prototype

```
ITextureShareCallbacks & ITextureShareCallbacks::Get()
```

[Разбор связанной реализации](symbols-0913.md#sym-912640)

<a id="sym-912504"></a>

## ITextureShareCallbacks::~ITextureShareCallbacks

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 49 · prototype

```
ITextureShareCallbacks::~ITextureShareCallbacks()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-912505"></a>

## ITextureShareCallbacks::DECLARE_EVENT_OneParam

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 56 · prototype

```
ITextureShareCallbacks::DECLARE_EVENT_OneParam(ITextureShareCallbacks,FTextureShareGameViewportBeginDrawEvent,ITextureShareObject &)
```

Явное объявление · строки 56–56

```
Объявляет событие. Аргументы объявления — (ITextureShareCallbacks,FTextureShareGameViewportBeginDrawEvent,ITextureShareObject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-912506"></a>

## ITextureShareCallbacks::OnTextureShareGameViewportBeginDraw

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 57 · prototype

```
FTextureShareGameViewportBeginDrawEvent & ITextureShareCallbacks::OnTextureShareGameViewportBeginDraw()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912507"></a>

## ITextureShareCallbacks::DECLARE_EVENT_OneParam

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 63 · prototype

```
ITextureShareCallbacks::DECLARE_EVENT_OneParam(ITextureShareCallbacks,FTextureShareGameViewportDrawEvent,ITextureShareObject &)
```

Явное объявление · строки 63–63

```
Объявляет событие. Аргументы объявления — (ITextureShareCallbacks,FTextureShareGameViewportDrawEvent,ITextureShareObject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-912508"></a>

## ITextureShareCallbacks::OnTextureShareGameViewportDraw

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 64 · prototype

```
FTextureShareGameViewportDrawEvent & ITextureShareCallbacks::OnTextureShareGameViewportDraw()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912509"></a>

## ITextureShareCallbacks::DECLARE_EVENT_OneParam

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 70 · prototype

```
ITextureShareCallbacks::DECLARE_EVENT_OneParam(ITextureShareCallbacks,FTextureShareGameViewportEndDrawEvent,ITextureShareObject &)
```

Явное объявление · строки 70–70

```
Объявляет событие. Аргументы объявления — (ITextureShareCallbacks,FTextureShareGameViewportEndDrawEvent,ITextureShareObject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-912510"></a>

## ITextureShareCallbacks::OnTextureShareGameViewportEndDraw

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 71 · prototype

```
FTextureShareGameViewportEndDrawEvent & ITextureShareCallbacks::OnTextureShareGameViewportEndDraw()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912511"></a>

## ITextureShareCallbacks::DECLARE_EVENT_TwoParams

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 75 · prototype

```
ITextureShareCallbacks::DECLARE_EVENT_TwoParams(ITextureShareCallbacks,FTextureShareBeginRenderViewFamilyEvent,FSceneViewFamily &,ITextureShareObject &)
```

Явное объявление · строки 75–75

```
Объявляет событие. Аргументы объявления — (ITextureShareCallbacks,FTextureShareBeginRenderViewFamilyEvent,FSceneViewFamily &,ITextureShareObject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-912512"></a>

## ITextureShareCallbacks::OnTextureShareBeginRenderViewFamily

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 76 · prototype

```
FTextureShareBeginRenderViewFamilyEvent & ITextureShareCallbacks::OnTextureShareBeginRenderViewFamily()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912513"></a>

## ITextureShareCallbacks::DECLARE_EVENT_OneParam

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 79 · prototype

```
ITextureShareCallbacks::DECLARE_EVENT_OneParam(ITextureShareCallbacks,FTextureShareBeginSessionEvent,ITextureShareObject &)
```

Явное объявление · строки 79–79

```
Объявляет событие. Аргументы объявления — (ITextureShareCallbacks,FTextureShareBeginSessionEvent,ITextureShareObject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-912514"></a>

## ITextureShareCallbacks::OnTextureShareBeginSession

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 80 · prototype

```
FTextureShareBeginSessionEvent & ITextureShareCallbacks::OnTextureShareBeginSession()
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912515"></a>

## ITextureShareCallbacks::DECLARE_EVENT_OneParam

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 83 · prototype

```
ITextureShareCallbacks::DECLARE_EVENT_OneParam(ITextureShareCallbacks,FTextureShareEndSessionEvent,ITextureShareObject &)
```

Явное объявление · строки 83–83

```
Объявляет событие. Аргументы объявления — (ITextureShareCallbacks,FTextureShareEndSessionEvent,ITextureShareObject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-912516"></a>

## ITextureShareCallbacks::OnTextureShareEndSession

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 84 · prototype

```
FTextureShareEndSessionEvent & ITextureShareCallbacks::OnTextureShareEndSession()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912517"></a>

## ITextureShareCallbacks::DECLARE_EVENT_OneParam

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 87 · prototype

```
ITextureShareCallbacks::DECLARE_EVENT_OneParam(ITextureShareCallbacks,FTextureSharePreBeginFrameSyncEvent,ITextureShareObject &)
```

Явное объявление · строки 87–87

```
Объявляет событие. Аргументы объявления — (ITextureShareCallbacks,FTextureSharePreBeginFrameSyncEvent,ITextureShareObject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-912518"></a>

## ITextureShareCallbacks::OnTextureSharePreBeginFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 88 · prototype

```
FTextureSharePreBeginFrameSyncEvent & ITextureShareCallbacks::OnTextureSharePreBeginFrameSync()
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912519"></a>

## ITextureShareCallbacks::DECLARE_EVENT_OneParam

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 91 · prototype

```
ITextureShareCallbacks::DECLARE_EVENT_OneParam(ITextureShareCallbacks,FTextureShareBeginFrameSyncEvent,ITextureShareObject &)
```

Явное объявление · строки 91–91

```
Объявляет событие. Аргументы объявления — (ITextureShareCallbacks,FTextureShareBeginFrameSyncEvent,ITextureShareObject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-912520"></a>

## ITextureShareCallbacks::OnTextureShareBeginFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 92 · prototype

```
FTextureShareBeginFrameSyncEvent & ITextureShareCallbacks::OnTextureShareBeginFrameSync()
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912521"></a>

## ITextureShareCallbacks::DECLARE_EVENT_OneParam

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 95 · prototype

```
ITextureShareCallbacks::DECLARE_EVENT_OneParam(ITextureShareCallbacks,FTextureShareEndFrameSyncEvent,ITextureShareObject &)
```

Явное объявление · строки 95–95

```
Объявляет событие. Аргументы объявления — (ITextureShareCallbacks,FTextureShareEndFrameSyncEvent,ITextureShareObject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-912522"></a>

## ITextureShareCallbacks::OnTextureShareEndFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 96 · prototype

```
FTextureShareEndFrameSyncEvent & ITextureShareCallbacks::OnTextureShareEndFrameSync()
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912523"></a>

## ITextureShareCallbacks::DECLARE_EVENT_TwoParams

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 99 · prototype

```
ITextureShareCallbacks::DECLARE_EVENT_TwoParams(ITextureShareCallbacks,FTextureShareFrameSyncEvent,ITextureShareObject &,const ETextureShareSyncStep)
```

Явное объявление · строки 99–99

```
Объявляет событие. Аргументы объявления — (ITextureShareCallbacks,FTextureShareFrameSyncEvent,ITextureShareObject &,const ETextureShareSyncStep). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-912524"></a>

## ITextureShareCallbacks::OnTextureShareFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 100 · prototype

```
FTextureShareFrameSyncEvent & ITextureShareCallbacks::OnTextureShareFrameSync()
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912525"></a>

## ITextureShareCallbacks::DECLARE_EVENT_TwoParams

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 108 · prototype

```
ITextureShareCallbacks::DECLARE_EVENT_TwoParams(ITextureShareCallbacks,FTextureSharePreBeginFrameSyncEvent_RenderThread,FRHICommandListImmediate &,const ITextureShareObjectProxy &)
```

Явное объявление · строки 108–108

```
Объявляет событие. Аргументы объявления — (ITextureShareCallbacks,FTextureSharePreBeginFrameSyncEvent_RenderThread,FRHICommandListImmediate &,const ITextureShareObjectProxy &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-912526"></a>

## ITextureShareCallbacks::OnTextureSharePreBeginFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 109 · prototype

```
FTextureSharePreBeginFrameSyncEvent_RenderThread & ITextureShareCallbacks::OnTextureSharePreBeginFrameSync_RenderThread()
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912527"></a>

## ITextureShareCallbacks::DECLARE_EVENT_TwoParams

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 112 · prototype

```
ITextureShareCallbacks::DECLARE_EVENT_TwoParams(ITextureShareCallbacks,FTextureShareBeginFrameSyncEvent_RenderThread,FRHICommandListImmediate &,const ITextureShareObjectProxy &)
```

Явное объявление · строки 112–112

```
Объявляет событие. Аргументы объявления — (ITextureShareCallbacks,FTextureShareBeginFrameSyncEvent_RenderThread,FRHICommandListImmediate &,const ITextureShareObjectProxy &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-912528"></a>

## ITextureShareCallbacks::OnTextureShareBeginFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 113 · prototype

```
FTextureShareBeginFrameSyncEvent_RenderThread & ITextureShareCallbacks::OnTextureShareBeginFrameSync_RenderThread()
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912529"></a>

## ITextureShareCallbacks::DECLARE_EVENT_TwoParams

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 116 · prototype

```
ITextureShareCallbacks::DECLARE_EVENT_TwoParams(ITextureShareCallbacks,FTextureShareEndFrameSyncEvent_RenderThread,FRHICommandListImmediate &,const ITextureShareObjectProxy &)
```

Явное объявление · строки 116–116

```
Объявляет событие. Аргументы объявления — (ITextureShareCallbacks,FTextureShareEndFrameSyncEvent_RenderThread,FRHICommandListImmediate &,const ITextureShareObjectProxy &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-912530"></a>

## ITextureShareCallbacks::OnTextureShareEndFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 117 · prototype

```
FTextureShareEndFrameSyncEvent_RenderThread & ITextureShareCallbacks::OnTextureShareEndFrameSync_RenderThread()
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912531"></a>

## ITextureShareCallbacks::DECLARE_EVENT_ThreeParams

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 120 · prototype

```
ITextureShareCallbacks::DECLARE_EVENT_ThreeParams(ITextureShareCallbacks,FTextureShareFrameSyncEvent_RenderThread,FRHICommandListImmediate &,const ITextureShareObjectProxy &,const ETextureShareSyncStep)
```

Явное объявление · строки 120–120

```
Объявляет событие. Аргументы объявления — (ITextureShareCallbacks,FTextureShareFrameSyncEvent_RenderThread,FRHICommandListImmediate &,const ITextureShareObjectProxy &,const ETextureShareSyncStep). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-912532"></a>

## ITextureShareCallbacks::OnTextureShareFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 121 · prototype

```
FTextureShareFrameSyncEvent_RenderThread & ITextureShareCallbacks::OnTextureShareFrameSync_RenderThread()
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912533"></a>

## ITextureShareCallbacks::DECLARE_EVENT_TwoParams

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 124 · prototype

```
ITextureShareCallbacks::DECLARE_EVENT_TwoParams(ITextureShareCallbacks,FTextureSharePreRenderViewFamily_RenderThread,FRHICommandListImmediate &,const ITextureShareObjectProxy &)
```

Явное объявление · строки 124–124

```
Объявляет событие. Аргументы объявления — (ITextureShareCallbacks,FTextureSharePreRenderViewFamily_RenderThread,FRHICommandListImmediate &,const ITextureShareObjectProxy &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-912534"></a>

## ITextureShareCallbacks::OnTextureSharePreRenderViewFamily_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 125 · prototype

```
FTextureSharePreRenderViewFamily_RenderThread & ITextureShareCallbacks::OnTextureSharePreRenderViewFamily_RenderThread()
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912535"></a>

## ITextureShareCallbacks::DECLARE_EVENT_TwoParams

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 128 · prototype

```
ITextureShareCallbacks::DECLARE_EVENT_TwoParams(ITextureShareCallbacks,FTextureSharePostRenderViewFamily_RenderThread,FRHICommandListImmediate &,const ITextureShareObjectProxy &)
```

Явное объявление · строки 128–128

```
Объявляет событие. Аргументы объявления — (ITextureShareCallbacks,FTextureSharePostRenderViewFamily_RenderThread,FRHICommandListImmediate &,const ITextureShareObjectProxy &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-912536"></a>

## ITextureShareCallbacks::OnTextureSharePostRenderViewFamily_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 129 · prototype

```
FTextureSharePostRenderViewFamily_RenderThread & ITextureShareCallbacks::OnTextureSharePostRenderViewFamily_RenderThread()
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912537"></a>

## ITextureShareCallbacks::DECLARE_EVENT_ThreeParams

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 132 · prototype

```
ITextureShareCallbacks::DECLARE_EVENT_ThreeParams(ITextureShareCallbacks,FTextureShareBackBufferReadyToPresentEvent_RenderThread,SWindow &,const FTextureRHIRef &,const ITextureShareObjectProxy &)
```

Явное объявление · строки 132–132

```
Объявляет событие. Аргументы объявления — (ITextureShareCallbacks,FTextureShareBackBufferReadyToPresentEvent_RenderThread,SWindow &,const FTextureRHIRef &,const ITextureShareObjectProxy &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-912538"></a>

## ITextureShareCallbacks::OnTextureShareBackBufferReadyToPresent_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareCallbacks.h, строка 133 · prototype

```
FTextureShareBackBufferReadyToPresentEvent_RenderThread & ITextureShareCallbacks::OnTextureShareBackBufferReadyToPresent_RenderThread()
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912539"></a>

## ITextureShareObject::~ITextureShareObject

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObject.h, строка 16 · prototype

```
ITextureShareObject::~ITextureShareObject()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-912540"></a>

## ITextureShareObject::SetTextureShareContext

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObject.h, строка 28 · prototype

```
void ITextureShareObject::SetTextureShareContext(const TSharedPtr<ITextureShareContext,ESPMode::ThreadSafe> & InTextureShareContext)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912541"></a>

## ITextureShareObject::GetTextureShareContext

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObject.h, строка 31 · prototype

```
const ITextureShareContext * ITextureShareObject::GetTextureShareContext() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912542"></a>

## ITextureShareObject::GetName

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObject.h, строка 39 · prototype

```
const FString & ITextureShareObject::GetName() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912543"></a>

## ITextureShareObject::GetObjectDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObject.h, строка 44 · prototype

```
FTextureShareCoreObjectDesc ITextureShareObject::GetObjectDesc() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912544"></a>

## ITextureShareObject::IsActive

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObject.h, строка 49 · prototype

```
bool ITextureShareObject::IsActive() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912545"></a>

## ITextureShareObject::IsFrameSyncActive

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObject.h, строка 54 · prototype

```
bool ITextureShareObject::IsFrameSyncActive() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912546"></a>

## ITextureShareObject::SetProcessId

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObject.h, строка 67 · prototype

```
bool ITextureShareObject::SetProcessId(const FString & InProcessId)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912547"></a>

## ITextureShareObject::SetSyncSetting

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObject.h, строка 77 · prototype

```
bool ITextureShareObject::SetSyncSetting(const FTextureShareCoreSyncSettings & InSyncSetting)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912548"></a>

## ITextureShareObject::GetSyncSetting

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObject.h, строка 82 · prototype

```
FTextureShareCoreSyncSettings ITextureShareObject::GetSyncSetting() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912549"></a>

## ITextureShareObject::GetFrameSyncSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObject.h, строка 92 · prototype

```
FTextureShareCoreFrameSyncSettings ITextureShareObject::GetFrameSyncSettings(const ETextureShareFrameSyncTemplate InType) const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912550"></a>

## ITextureShareObject::BeginSession

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObject.h, строка 104 · prototype

```
bool ITextureShareObject::BeginSession(class FViewport * InViewport=nullptr)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912551"></a>

## ITextureShareObject::EndSession

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObject.h, строка 111 · prototype

```
bool ITextureShareObject::EndSession()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912552"></a>

## ITextureShareObject::IsSessionActive

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObject.h, строка 116 · prototype

```
bool ITextureShareObject::IsSessionActive() const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912553"></a>

## ITextureShareObject::BeginFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObject.h, строка 128 · prototype

```
bool ITextureShareObject::BeginFrameSync()
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912554"></a>

## ITextureShareObject::FrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObject.h, строка 139 · prototype

```
bool ITextureShareObject::FrameSync(const ETextureShareSyncStep InSyncStep)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912555"></a>

## ITextureShareObject::EndFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObject.h, строка 147 · prototype

```
bool ITextureShareObject::EndFrameSync()
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912556"></a>

## ITextureShareObject::GetConnectedInterprocessObjects

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObject.h, строка 156 · prototype

```
TArray<FTextureShareCoreObjectDesc> ITextureShareObject::GetConnectedInterprocessObjects() const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912557"></a>

## ITextureShareObject::GetCoreData

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObject.h, строка 165 · prototype

```
FTextureShareCoreData & ITextureShareObject::GetCoreData()
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912558"></a>

## ITextureShareObject::GetCoreData

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObject.h, строка 166 · prototype

```
const FTextureShareCoreData & ITextureShareObject::GetCoreData() const
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912559"></a>

## ITextureShareObject::GetReceivedCoreObjectData

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObject.h, строка 171 · prototype

```
TArray<FTextureShareCoreObjectData> ITextureShareObject::GetReceivedCoreObjectData() const
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912560"></a>

## ITextureShareObject::GetData

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObject.h, строка 176 · prototype

```
FTextureShareData & ITextureShareObject::GetData()
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912561"></a>

## ITextureShareObject::GetViewExtension

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObject.h, строка 181 · prototype

```
TSharedPtr<class FTextureShareSceneViewExtension,ESPMode::ThreadSafe> ITextureShareObject::GetViewExtension() const
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912562"></a>

## ITextureShareObject::GetProxy

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObject.h, строка 187 · prototype

```
TSharedRef<class ITextureShareObjectProxy,ESPMode::ThreadSafe> ITextureShareObject::GetProxy() const
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912563"></a>

## ITextureShareObjectProxy::~ITextureShareObjectProxy

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObjectProxy.h, строка 21 · prototype

```
ITextureShareObjectProxy::~ITextureShareObjectProxy()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-912564"></a>

## ITextureShareObjectProxy::GetTextureShareContext_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObjectProxy.h, строка 25 · prototype

```
const ITextureShareContext * ITextureShareObjectProxy::GetTextureShareContext_RenderThread() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912565"></a>

## ITextureShareObjectProxy::GetName_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObjectProxy.h, строка 33 · prototype

```
const FString & ITextureShareObjectProxy::GetName_RenderThread() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912566"></a>

## ITextureShareObjectProxy::GetObjectDesc_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObjectProxy.h, строка 38 · prototype

```
FTextureShareCoreObjectDesc ITextureShareObjectProxy::GetObjectDesc_RenderThread() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912567"></a>

## ITextureShareObjectProxy::IsActive_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObjectProxy.h, строка 43 · prototype

```
bool ITextureShareObjectProxy::IsActive_RenderThread() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912568"></a>

## ITextureShareObjectProxy::IsFrameSyncActive_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObjectProxy.h, строка 48 · prototype

```
bool ITextureShareObjectProxy::IsFrameSyncActive_RenderThread() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912569"></a>

## ITextureShareObjectProxy::BeginFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObjectProxy.h, строка 57 · prototype

```
bool ITextureShareObjectProxy::BeginFrameSync_RenderThread(FRHICommandListImmediate & RHICmdList) const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912570"></a>

## ITextureShareObjectProxy::FrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObjectProxy.h, строка 68 · prototype

```
bool ITextureShareObjectProxy::FrameSync_RenderThread(FRHICommandListImmediate & RHICmdList,const ETextureShareSyncStep InSyncStep) const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912571"></a>

## ITextureShareObjectProxy::EndFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObjectProxy.h, строка 75 · prototype

```
bool ITextureShareObjectProxy::EndFrameSync_RenderThread(FRHICommandListImmediate & RHICmdList) const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912572"></a>

## ITextureShareObjectProxy::ShareResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObjectProxy.h, строка 92 · prototype

```
bool ITextureShareObjectProxy::ShareResource_RenderThread(FRHICommandListImmediate & RHICmdList,const FTextureShareCoreResourceDesc & InResourceDesc,FRHITexture * InTexture,const FTextureShareColorDesc & InTextureColorDesc,const int32 InTextureGPUIndex,const FIntRect * InTextureRect=nullptr) const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912573"></a>

## ITextureShareObjectProxy::ShareResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObjectProxy.h, строка 112 · prototype

```
bool ITextureShareObjectProxy::ShareResource_RenderThread(FRDGBuilder & GraphBuilder,const FTextureShareCoreResourceDesc & InResourceDesc,const FRDGTextureRef & InTextureRef,const FTextureShareColorDesc & InTextureColorDesc,const int32 InTextureGPUIndex,const FIntRect * InTextureRect=nullptr) const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912574"></a>

## ITextureShareObjectProxy::ShareResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObjectProxy.h, строка 132 · prototype

```
bool ITextureShareObjectProxy::ShareResource_RenderThread(FRHICommandListImmediate & RHICmdList,const FTextureShareCoreResourceRequest & InResourceRequest,FRHITexture * InTexture,const FTextureShareColorDesc & InTextureColorDesc,const int32 InTextureGPUIndex,const FIntRect * InTextureRect=nullptr) const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912575"></a>

## ITextureShareObjectProxy::ShareRenderTargetResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObjectProxy.h, строка 152 · prototype

```
bool ITextureShareObjectProxy::ShareRenderTargetResource_RenderThread(FRHICommandListImmediate & RHICmdList,const FTextureShareCoreResourceRequest & InResourceRequest,FTextureRenderTargetResource * InRenderTargetResource,const FTextureShareColorDesc & InRenderTargetColorDesc,const int32 InRenderTargetGPUIndex,const FIntRect * InRenderTargetRect=nullptr) const
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912576"></a>

## ITextureShareObjectProxy::ShareResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObjectProxy.h, строка 172 · prototype

```
bool ITextureShareObjectProxy::ShareResource_RenderThread(FRDGBuilder & GraphBuilder,const FTextureShareCoreResourceRequest & InResourceRequest,const FRDGTextureRef & InTextureRef,const FTextureShareColorDesc & InTextureColorDesc,const int32 InTextureGPUIndex,const FIntRect * InTextureRect=nullptr) const
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912577"></a>

## ITextureShareObjectProxy::GetCoreProxyData_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObjectProxy.h, строка 187 · prototype

```
FTextureShareCoreProxyData & ITextureShareObjectProxy::GetCoreProxyData_RenderThread()
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912578"></a>

## ITextureShareObjectProxy::GetCoreProxyData_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObjectProxy.h, строка 188 · prototype

```
const FTextureShareCoreProxyData & ITextureShareObjectProxy::GetCoreProxyData_RenderThread() const
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912579"></a>

## ITextureShareObjectProxy::GetReceivedCoreObjectProxyData_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObjectProxy.h, строка 193 · prototype

```
TArray<FTextureShareCoreObjectProxyData> ITextureShareObjectProxy::GetReceivedCoreObjectProxyData_RenderThread() const
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912580"></a>

## ITextureShareObjectProxy::GetObjectProxyFlags

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObjectProxy.h, строка 198 · prototype

```
ETextureShareObjectProxyFlags ITextureShareObjectProxy::GetObjectProxyFlags() const
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912581"></a>

## ITextureShareObjectProxy::SetObjectProxyFlags

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObjectProxy.h, строка 203 · prototype

```
void ITextureShareObjectProxy::SetObjectProxyFlags(const ETextureShareObjectProxyFlags InFlags)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912582"></a>

## ITextureShareObjectProxy::GetData_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObjectProxy.h, строка 208 · prototype

```
const FTextureShareData & ITextureShareObjectProxy::GetData_RenderThread() const
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912583"></a>

## ITextureShareObjectProxy::GetViewExtension_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObjectProxy.h, строка 213 · prototype

```
const TSharedPtr<FTextureShareSceneViewExtension,ESPMode::ThreadSafe> & ITextureShareObjectProxy::GetViewExtension_RenderThread() const
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912584"></a>

## ITextureShareObjectProxy::ShareResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObjectProxy.h, строка 228 · function

```
bool ITextureShareObjectProxy::ShareResource_RenderThread(FRHICommandListImmediate & RHICmdList,const FTextureShareCoreResourceDesc & InResourceDesc,FRHITexture * InTexture,const int32 InTextureGPUIndex,const FIntRect * InTextureRect=nullptr) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 228–228

```
228 Возвращает false
```

<a id="sym-912585"></a>

## ITextureShareObjectProxy::ShareResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObjectProxy.h, строка 242 · function

```
bool ITextureShareObjectProxy::ShareResource_RenderThread(FRDGBuilder & GraphBuilder,const FTextureShareCoreResourceDesc & InResourceDesc,const FRDGTextureRef & InTextureRef,const int32 InTextureGPUIndex,const FIntRect * InTextureRect=nullptr) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 242–242

```
242 Возвращает false
```

<a id="sym-912586"></a>

## ITextureShareObjectProxy::ShareResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObjectProxy.h, строка 256 · function

```
bool ITextureShareObjectProxy::ShareResource_RenderThread(FRHICommandListImmediate & RHICmdList,const FTextureShareCoreResourceRequest & InResourceRequest,FRHITexture * InTexture,const int32 InTextureGPUIndex,const FIntRect * InTextureRect=nullptr) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 256–256

```
256 Возвращает false
```

<a id="sym-912587"></a>

## ITextureShareObjectProxy::ShareResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/ITextureShareObjectProxy.h, строка 270 · function

```
bool ITextureShareObjectProxy::ShareResource_RenderThread(FRDGBuilder & GraphBuilder,const FTextureShareCoreResourceRequest & InResourceRequest,const FRDGTextureRef & InTextureRef,const int32 InTextureGPUIndex,const FIntRect * InTextureRect=nullptr) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 270–270

```
270 Возвращает false
```

<a id="sym-912588"></a>

## UE::TextureShare::APIHelpers::TextureShareCoreAPI

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.cpp, строка 23 · function

```
ITextureShareCoreAPI & UE::TextureShare::APIHelpers::TextureShareCoreAPI()
```

Границы Ctags · строки 23–27

```
25 Объявляет — static ITextureShareCoreAPI& TextureShareCoreAPISingleton = ITextureShareCore::Get().GetTextureShareCoreAPI();
26 Возвращает TextureShareCoreAPISingleton
```

<a id="sym-912589"></a>

## UE::TextureShare::APIHelpers::GetTextureShareDeviceType

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.cpp, строка 29 · function

```
ETextureShareDeviceType UE::TextureShare::APIHelpers::GetTextureShareDeviceType()
```

AST · строки 29–42

```
31 Выбор ветви — switch (RHIGetInterfaceType())
33   Ветка ERHIInterfaceType::D3D11
33     Возвращает ETextureShareDeviceType::D3D11
34   Ветка ERHIInterfaceType::D3D12
34     Возвращает ETextureShareDeviceType::D3D12
35   Ветка ERHIInterfaceType::Vulkan
35     Возвращает ETextureShareDeviceType::Vulkan
37   Ветка default
38     Выходит из ближайшего цикла или switch — break;
41 Возвращает ETextureShareDeviceType::Undefined
```

<a id="sym-912590"></a>

## FTextureShareAPI::FTextureShareAPI

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.cpp, строка 49 · function

```
FTextureShareAPI::FTextureShareAPI()
```

Передаёт управление UE_LOGF с аргументами LogTextureShare, Log, "TextureShare API has been instantiated". Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает UE_LOGF(LogTextureShare, Log, "TextureShare API has been instantiated")
```

<a id="sym-912591"></a>

## FTextureShareAPI::~FTextureShareAPI

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.cpp, строка 54 · function

```
FTextureShareAPI::~FTextureShareAPI()
```

AST · строки 54–62

```
56 Объявляет — FScopeLock Lock(&ThreadDataCS);
58 Вызывает RemoveTextureShareObjectInstances()
59 Вызывает UnregisterRendererModuleCallbacks()
61 Вызывает UE_LOGF(LogTextureShare, Log, "TextureShare API has been destroyed")
```

<a id="sym-912592"></a>

## FTextureShareAPI::GetOrCreateObject

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.cpp, строка 65 · function

```
TSharedPtr<ITextureShareObject,ESPMode::ThreadSafe> FTextureShareAPI::GetOrCreateObject(const FString & ShareName,const ETextureShareProcessType InProcessType)
```

AST · строки 65–114

```
67 Вызывает check(IsInGameThread())
69 Объявляет — FScopeLock Lock(&ThreadDataCS);
71 Объявляет — const FString& ShareNameLwr = ShareName.ToLower();
72 Если (const TSharedPtr<FTextureShareObject, ESPMode::ThreadSafe>* ExistObjectPtr = Objects.Find(ShareNameLwr))
74   Возвращает *ExistObjectPtr
78 Объявляет — TSharedPtr<ITextureShareCoreObject, ESPMode::ThreadSafe> CoreObject = TextureShareCoreAPI().GetOrCreateCoreObject(ShareName, InProcessType);
79 Если (CoreObject.IsValid())
82   Вызывает CoreObject->SetDeviceType(GetTextureShareDeviceType())
85   Объявляет — const TSharedPtr<FTextureShareObject, ESPMode::ThreadSafe> NewObject(new FTextureShareObject(CoreObject.ToSharedRef()));
86   Если (NewObject.IsValid())
89     Вызывает Objects.Emplace(ShareNameLwr, NewObject)
92     Вызывает ENQUEUE_RENDER_COMMAND(TextureShare_CreateObjectProxy)( [TextureShareAPI = this, ShareNameLwr, NewObjectProxy = NewObject->GetObjectProxyRef()](FRHICommandListImmediate& RHICmdList) { TextureShareAPI->ObjectProxies.Emplace(ShareNameLwr, NewObjectProxy); })
99     Вызывает RegisterRendererModuleCallbacks()
101     Вызывает UE_LOGF(LogTextureShare, Log, "Created new TextureShare object '%ls'", *ShareName)
103     Возвращает NewObject
107   Вызывает CoreObject.Reset()
108   Вызывает TextureShareCoreAPI().RemoveCoreObject(ShareName)
111 Вызывает UE_LOGF(LogTextureShare, Error, "CreateTextureShareObject '%ls' failed", *ShareName)
113 Возвращает nullptr
```

<a id="sym-912593"></a>

## FTextureShareAPI::GetOrCreateObject::__anon4e78aca70102

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.cpp, строка 94 · function

```
FTextureShareAPI::GetOrCreateObject::__anon4e78aca70102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 94–96

```
93 Захват лямбды — [TextureShareAPI = this, ShareNameLwr, NewObjectProxy = NewObject->GetObjectProxyRef()]
95 Вызывает TextureShareAPI->ObjectProxies.Emplace(ShareNameLwr, NewObjectProxy)
```

<a id="sym-912594"></a>

## FTextureShareAPI::RemoveObject

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.cpp, строка 116 · function

```
bool FTextureShareAPI::RemoveObject(const FString & ShareName)
```

AST · строки 116–140

```
119 Объявляет — FScopeLock Lock(&ThreadDataCS);
121 Объявляет — const FString& ShareNameLwr = ShareName.ToLower();
122 Если (!Objects.Contains(ShareNameLwr))
124   Вызывает UE_LOGF(LogTextureShare, Error, "Can't remove TextureShare '%ls' - not exist", *ShareName)
125   Возвращает false
128 Вызывает Objects[ShareNameLwr].Reset()
129 Вызывает Objects.Remove(ShareNameLwr)
131 Вызывает ENQUEUE_RENDER_COMMAND(TextureShare_RemoveObjectProxy)( [TextureShareAPI = this, ShareNameLwr](FRHICommandListImmediate& RHICmdList) { TextureShareAPI->ObjectProxies.Remove(ShareNameLwr); })
137 Вызывает UE_LOGF(LogTextureShare, Log, "Removed TextureShare object '%ls'", *ShareName)
139 Возвращает true
```

<a id="sym-912595"></a>

## FTextureShareAPI::RemoveObject::__anon4e78aca70202

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.cpp, строка 133 · function

```
FTextureShareAPI::RemoveObject::__anon4e78aca70202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 133–135

```
132 Захват лямбды — [TextureShareAPI = this, ShareNameLwr]
134 Вызывает TextureShareAPI->ObjectProxies.Remove(ShareNameLwr)
```

<a id="sym-912596"></a>

## FTextureShareAPI::IsObjectExist

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.cpp, строка 142 · function

```
bool FTextureShareAPI::IsObjectExist(const FString & ShareName) const
```

AST · строки 142–149

```
144 Вызывает check(IsInGameThread())
146 Объявляет — FScopeLock Lock(&ThreadDataCS);
148 Возвращает Objects.Contains(ShareName.ToLower())
```

<a id="sym-912597"></a>

## FTextureShareAPI::GetObject

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.cpp, строка 152 · function

```
TSharedPtr<ITextureShareObject,ESPMode::ThreadSafe> FTextureShareAPI::GetObject(const FString & ShareName) const
```

AST · строки 152–164

```
154 Вызывает check(IsInGameThread())
156 Объявляет — FScopeLock Lock(&ThreadDataCS);
158 Если (const TSharedPtr<FTextureShareObject, ESPMode::ThreadSafe>* ExistObject = Objects.Find(ShareName.ToLower()))
160   Возвращает *ExistObject
163 Возвращает nullptr
```

<a id="sym-912598"></a>

## FTextureShareAPI::GetObjectProxy_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.cpp, строка 166 · function

```
TSharedPtr<ITextureShareObjectProxy,ESPMode::ThreadSafe> FTextureShareAPI::GetObjectProxy_RenderThread(const FString & ShareName) const
```

AST · строки 166–176

```
168 Вызывает check(IsInRenderingThread())
170 Если (const TSharedPtr<FTextureShareObjectProxy, ESPMode::ThreadSafe>* ExistObject = ObjectProxies.Find(ShareName.ToLower()))
172   Возвращает *ExistObject
175 Возвращает nullptr
```

<a id="sym-912599"></a>

## FTextureShareAPI::GetObject

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.cpp, строка 178 · function

```
TSharedPtr<ITextureShareObject,ESPMode::ThreadSafe> FTextureShareAPI::GetObject(const TSharedRef<const FSceneViewExtensionBase,ESPMode::ThreadSafe> & InViewExtension) const
```

AST · строки 178–193

```
180 Вызывает check(IsInGameThread())
182 Объявляет — FScopeLock Lock(&ThreadDataCS);
184 Перебор — for (const TPair<FString, TSharedPtr<FTextureShareObject, ESPMode::ThreadSafe>>& ObjectIt : Objects)
186   Если (ObjectIt.Value.IsValid() && ObjectIt.Value->GetViewExtension() == InViewExtension)
188     Возвращает ObjectIt.Value
192 Возвращает nullptr
```

<a id="sym-912600"></a>

## FTextureShareAPI::GetObjectProxy_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.cpp, строка 195 · function

```
TSharedPtr<ITextureShareObjectProxy,ESPMode::ThreadSafe> FTextureShareAPI::GetObjectProxy_RenderThread(const TSharedRef<const FSceneViewExtensionBase,ESPMode::ThreadSafe> & InViewExtension) const
```

AST · строки 195–208

```
197 Вызывает check(IsInRenderingThread())
199 Перебор — for (const TPair<FString, TSharedPtr<FTextureShareObjectProxy, ESPMode::ThreadSafe>>& ObjectProxyIt : ObjectProxies)
201   Если (ObjectProxyIt.Value.IsValid() && ObjectProxyIt.Value->GetViewExtension_RenderThread() == InViewExtension)
203     Возвращает ObjectProxyIt.Value
207 Возвращает nullptr
```

<a id="sym-912601"></a>

## FTextureShareAPI::GetInterprocessObjects

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.cpp, строка 211 · function

```
bool FTextureShareAPI::GetInterprocessObjects(const FString & InShareName,TArray<FTextureShareCoreObjectDesc> & OutInterprocessObjects) const
```

AST · строки 211–223

```
213 Объявляет — TArraySerializable<FTextureShareCoreObjectDesc> InterprocessObjects;
214 Если (TextureShareCoreAPI().GetInterprocessObjects(InShareName, InterprocessObjects))
216   Вызывает OutInterprocessObjects.Empty()
217   Вызывает OutInterprocessObjects.Append(InterprocessObjects)
219   Возвращает true
222 Возвращает false
```

<a id="sym-912602"></a>

## FTextureShareAPI::GetProcessDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.cpp, строка 225 · function

```
const FTextureShareCoreObjectProcessDesc & FTextureShareAPI::GetProcessDesc() const
```

Границы Ctags · строки 225–228

```
227 Возвращает TextureShareCoreAPI().GetProcessDesc()
```

<a id="sym-912603"></a>

## FTextureShareAPI::SetProcessName

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.cpp, строка 230 · function

```
void FTextureShareAPI::SetProcessName(const FString & InProcessId)
```

AST · строки 230–233

```
232 Вызывает TextureShareCoreAPI().SetProcessName(InProcessId)
```

<a id="sym-912604"></a>

## FTextureShareAPI::RemoveTextureShareObjectInstances

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.cpp, строка 236 · function

```
void FTextureShareAPI::RemoveTextureShareObjectInstances()
```

AST · строки 236–250

```
239 Объявляет — FScopeLock Lock(&ThreadDataCS);
242 Вызывает Objects.Empty()
245 Вызывает ENQUEUE_RENDER_COMMAND(TextureShare_RemoveAll)( [TextureShareAPI = this](FRHICommandListImmediate& RHICmdList) { TextureShareAPI->ObjectProxies.Empty(); })
```

<a id="sym-912605"></a>

## FTextureShareAPI::RemoveTextureShareObjectInstances::__anon4e78aca70302

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.cpp, строка 247 · function

```
FTextureShareAPI::RemoveTextureShareObjectInstances::__anon4e78aca70302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 247–249

```
246 Захват лямбды — [TextureShareAPI = this]
248 Вызывает TextureShareAPI->ObjectProxies.Empty()
```

<a id="sym-912606"></a>

## FTextureShareAPI::OnResolvedSceneColor_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.cpp, строка 253 · function

```
void FTextureShareAPI::OnResolvedSceneColor_RenderThread(FRDGBuilder & GraphBuilder,const FSceneTextures & SceneTextures)
```

AST · строки 253–265

```
255 Вызывает check(IsInRenderingThread())
257 Перебор — for (TPair<FString, TSharedPtr<FTextureShareObjectProxy, ESPMode::ThreadSafe>>& ProxyIt : ObjectProxies)
259   Объявляет — const TSharedPtr<FTextureShareSceneViewExtension, ESPMode::ThreadSafe> ViewExtensionPtr = ProxyIt.Value.IsValid() ? ProxyIt.Value->GetViewExtension_RenderThread() : nullptr;
260   Если (ViewExtensionPtr.IsValid())
262     Вызывает ViewExtensionPtr->OnResolvedSceneColor_RenderThread(GraphBuilder, SceneTextures)
```

<a id="sym-912607"></a>

## FTextureShareAPI::OnBackBufferReadyToPresent_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.cpp, строка 267 · function

```
void FTextureShareAPI::OnBackBufferReadyToPresent_RenderThread(SWindow & Window,ISlateViewportProvider & ViewportProvider)
```

AST · строки 267–282

```
269 Вызывает check(IsInRenderingThread())
271 Перебор — for (TPair<FString, TSharedPtr<FTextureShareObjectProxy, ESPMode::ThreadSafe>>& ObjectProxyIt : ObjectProxies)
273   Если (ObjectProxyIt.Value.IsValid())
276     Если (Callbacks.OnTextureShareBackBufferReadyToPresent_RenderThread().IsBound())
278       Вызывает Callbacks.OnTextureShareBackBufferReadyToPresent_RenderThread().Broadcast(Window, ViewportProvider.GetBackBufferResource(), *ObjectProxyIt.Value)
```

<a id="sym-912608"></a>

## FTextureShareAPI::OnGameViewportBeginDraw

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.cpp, строка 284 · function

```
void FTextureShareAPI::OnGameViewportBeginDraw()
```

AST · строки 284–299

```
286 Вызывает check(IsInGameThread())
288 Перебор — for (TPair<FString, TSharedPtr<FTextureShareObject, ESPMode::ThreadSafe>>& ObjectIt : Objects)
290   Если (ObjectIt.Value.IsValid())
293     Если (Callbacks.OnTextureShareGameViewportBeginDraw().IsBound())
295       Вызывает Callbacks.OnTextureShareGameViewportBeginDraw().Broadcast(*ObjectIt.Value)
```

<a id="sym-912609"></a>

## FTextureShareAPI::OnGameViewportDraw

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.cpp, строка 301 · function

```
void FTextureShareAPI::OnGameViewportDraw()
```

AST · строки 301–316

```
303 Вызывает check(IsInGameThread())
305 Перебор — for (TPair<FString, TSharedPtr<FTextureShareObject, ESPMode::ThreadSafe>>& ObjectIt : Objects)
307   Если (ObjectIt.Value.IsValid())
310     Если (Callbacks.OnTextureShareGameViewportDraw().IsBound())
312       Вызывает Callbacks.OnTextureShareGameViewportDraw().Broadcast(*ObjectIt.Value)
```

<a id="sym-912610"></a>

## FTextureShareAPI::OnGameViewportEndDraw

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.cpp, строка 318 · function

```
void FTextureShareAPI::OnGameViewportEndDraw()
```

AST · строки 318–333

```
320 Вызывает check(IsInGameThread())
322 Перебор — for (TPair<FString, TSharedPtr<FTextureShareObject, ESPMode::ThreadSafe>>& ObjectIt : Objects)
324   Если (ObjectIt.Value.IsValid())
327     Если (Callbacks.OnTextureShareGameViewportEndDraw().IsBound())
329       Вызывает Callbacks.OnTextureShareGameViewportEndDraw().Broadcast(*ObjectIt.Value)
```

<a id="sym-912611"></a>

## FTextureShareAPI::OnWorldBeginPlay

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.cpp, строка 336 · function

```
void FTextureShareAPI::OnWorldBeginPlay(UWorld & InWorld)
```

AST · строки 336–337

```
337 Пустое тело функции.
```

<a id="sym-912612"></a>

## FTextureShareAPI::OnWorldEndPlay

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.cpp, строка 339 · function

```
void FTextureShareAPI::OnWorldEndPlay(UWorld & InWorld)
```

AST · строки 339–340

```
340 Пустое тело функции.
```

<a id="sym-912613"></a>

## FTextureShareAPI::RegisterRendererModuleCallbacks

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.cpp, строка 343 · function

```
void FTextureShareAPI::RegisterRendererModuleCallbacks()
```

AST · строки 343–379

```
345 Если (!ResolvedSceneColorCallbackHandle.IsValid())
347   Если (IRendererModule* RendererModule = FModuleManager::GetModulePtr<IRendererModule>(RendererModuleName))
349     Вызывает UE_LOGF(LogTextureShare, Verbose, "Add Renderer module callbacks")
350     Записывает в ResolvedSceneColorCallbackHandle значение RendererModule->GetResolvedSceneColorCallbacks().AddRaw(this, &FTextureShareAPI::OnResolvedSceneColor_RenderThread)
354 Если (!OnBackBufferReadyToPresentHandle.IsValid())
356   Если (FSlateApplication::IsInitialized())
358     Записывает в OnBackBufferReadyToPresentHandle значение FSlateApplication::Get().GetRenderer()->OnBackBufferReadyToPresent().AddRaw(this, &FTextureShareAPI::OnBackBufferReadyToPresent_RenderThread)
362 Если (GEngine && GEngine->GameViewport)
364   Если (!OnGameViewportBeginDrawHandle.IsValid())
366     Записывает в OnGameViewportBeginDrawHandle значение GEngine->GameViewport->OnBeginDraw().AddRaw(this, &FTextureShareAPI::OnGameViewportBeginDraw)
369   Если (!OnGameViewportDrawHandle.IsValid())
371     Записывает в OnGameViewportDrawHandle значение GEngine->GameViewport->OnBeginDraw().AddRaw(this, &FTextureShareAPI::OnGameViewportDraw)
374   Если (!OnGameViewportEndDrawHandle.IsValid())
376     Записывает в OnGameViewportEndDrawHandle значение GEngine->GameViewport->OnEndDraw().AddRaw(this, &FTextureShareAPI::OnGameViewportEndDraw)
```

<a id="sym-912614"></a>

## FTextureShareAPI::UnregisterRendererModuleCallbacks

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.cpp, строка 381 · function

```
void FTextureShareAPI::UnregisterRendererModuleCallbacks()
```

AST · строки 381–419

```
383 Если (ResolvedSceneColorCallbackHandle.IsValid())
385   Если (IRendererModule* RendererModule = FModuleManager::GetModulePtr<IRendererModule>(RendererModuleName))
387     Вызывает UE_LOGF(LogTextureShare, Verbose, "Remove Renderer module callbacks")
388     Вызывает RendererModule->GetResolvedSceneColorCallbacks().Remove(ResolvedSceneColorCallbackHandle)
391   Вызывает ResolvedSceneColorCallbackHandle.Reset()
394 Если (OnBackBufferReadyToPresentHandle.IsValid())
396   Если (FSlateApplication::IsInitialized())
398     Вызывает FSlateApplication::Get().GetRenderer()->OnBackBufferReadyToPresent().Remove(OnBackBufferReadyToPresentHandle)
402 Если (GEngine && GEngine->GameViewport)
404   Если (OnGameViewportBeginDrawHandle.IsValid())
406     Вызывает GEngine->GameViewport->OnBeginDraw().Remove(OnGameViewportBeginDrawHandle)
409   Если (OnGameViewportDrawHandle.IsValid())
411     Вызывает GEngine->GameViewport->OnBeginDraw().Remove(OnGameViewportDrawHandle)
414   Если (OnGameViewportEndDrawHandle.IsValid())
416     Вызывает GEngine->GameViewport->OnEndDraw().Remove(OnGameViewportEndDrawHandle)
```

<a id="sym-912615"></a>

## FTextureShareAPI::FTextureShareAPI

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.h, строка 21 · prototype

```
FTextureShareAPI::FTextureShareAPI()
```

[Разбор связанной реализации](symbols-0913.md#sym-912590)

<a id="sym-912616"></a>

## FTextureShareAPI::~FTextureShareAPI

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.h, строка 22 · prototype

```
FTextureShareAPI::~FTextureShareAPI()
```

[Разбор связанной реализации](symbols-0913.md#sym-912591)

<a id="sym-912617"></a>

## FTextureShareAPI::GetOrCreateObject

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.h, строка 26 · prototype

```
TSharedPtr<ITextureShareObject,ESPMode::ThreadSafe> FTextureShareAPI::GetOrCreateObject(const FString & ShareName,const ETextureShareProcessType InProcessType=ETextureShareProcessType::Undefined)
```

[Разбор связанной реализации](symbols-0913.md#sym-912592)

Комментарий исходника

```
~ ITextureShareAPI
```

<a id="sym-912618"></a>

## FTextureShareAPI::RemoveObject

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.h, строка 27 · prototype

```
bool FTextureShareAPI::RemoveObject(const FString & ShareName)
```

[Разбор связанной реализации](symbols-0913.md#sym-912594)

<a id="sym-912619"></a>

## FTextureShareAPI::IsObjectExist

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.h, строка 28 · prototype

```
bool FTextureShareAPI::IsObjectExist(const FString & ShareName) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912596)

<a id="sym-912620"></a>

## FTextureShareAPI::GetObject

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.h, строка 30 · prototype

```
TSharedPtr<ITextureShareObject,ESPMode::ThreadSafe> FTextureShareAPI::GetObject(const FString & ShareName) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912597)

<a id="sym-912621"></a>

## FTextureShareAPI::GetObjectProxy_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.h, строка 31 · prototype

```
TSharedPtr<ITextureShareObjectProxy,ESPMode::ThreadSafe> FTextureShareAPI::GetObjectProxy_RenderThread(const FString & ShareName) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912598)

<a id="sym-912622"></a>

## FTextureShareAPI::GetObject

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.h, строка 33 · prototype

```
TSharedPtr<ITextureShareObject,ESPMode::ThreadSafe> FTextureShareAPI::GetObject(const TSharedRef<const FSceneViewExtensionBase,ESPMode::ThreadSafe> & InViewExtension) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912599)

<a id="sym-912623"></a>

## FTextureShareAPI::GetObjectProxy_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.h, строка 34 · prototype

```
TSharedPtr<ITextureShareObjectProxy,ESPMode::ThreadSafe> FTextureShareAPI::GetObjectProxy_RenderThread(const TSharedRef<const FSceneViewExtensionBase,ESPMode::ThreadSafe> & InViewExtension) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912600)

<a id="sym-912624"></a>

## FTextureShareAPI::GetInterprocessObjects

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.h, строка 37 · prototype

```
bool FTextureShareAPI::GetInterprocessObjects(const FString & InShareName,TArray<struct FTextureShareCoreObjectDesc> & OutInterprocessObjects) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912601)

<a id="sym-912625"></a>

## FTextureShareAPI::GetProcessDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.h, строка 39 · prototype

```
const struct FTextureShareCoreObjectProcessDesc & FTextureShareAPI::GetProcessDesc() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912602)

<a id="sym-912626"></a>

## FTextureShareAPI::SetProcessName

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.h, строка 40 · prototype

```
void FTextureShareAPI::SetProcessName(const FString & InProcessId)
```

[Разбор связанной реализации](symbols-0913.md#sym-912603)

<a id="sym-912627"></a>

## FTextureShareAPI::OnWorldBeginPlay

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.h, строка 42 · prototype

```
void FTextureShareAPI::OnWorldBeginPlay(UWorld & InWorld)
```

[Разбор связанной реализации](symbols-0913.md#sym-912611)

<a id="sym-912628"></a>

## FTextureShareAPI::OnWorldEndPlay

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.h, строка 43 · prototype

```
void FTextureShareAPI::OnWorldEndPlay(UWorld & InWorld)
```

[Разбор связанной реализации](symbols-0913.md#sym-912612)

<a id="sym-912629"></a>

## FTextureShareAPI::GetCallbacks

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.h, строка 45 · function

```
ITextureShareCallbacks & FTextureShareAPI::GetCallbacks()
```

Границы Ctags · строки 45–48

```
47 Возвращает Callbacks
```

<a id="sym-912630"></a>

## FTextureShareAPI::RemoveTextureShareObjectInstances

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.h, строка 55 · prototype

```
void FTextureShareAPI::RemoveTextureShareObjectInstances()
```

[Разбор связанной реализации](symbols-0913.md#sym-912604)

<a id="sym-912631"></a>

## FTextureShareAPI::OnResolvedSceneColor_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.h, строка 59 · prototype

```
void FTextureShareAPI::OnResolvedSceneColor_RenderThread(FRDGBuilder & GraphBuilder,const FSceneTextures & SceneTextures)
```

[Разбор связанной реализации](symbols-0913.md#sym-912606)

Комментарий исходника

```
Rendered callback (get scene textures to share)
```

<a id="sym-912632"></a>

## FTextureShareAPI::OnBackBufferReadyToPresent_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.h, строка 62 · prototype

```
void FTextureShareAPI::OnBackBufferReadyToPresent_RenderThread(SWindow & Window,ISlateViewportProvider & ViewportProvider)
```

[Разбор связанной реализации](symbols-0913.md#sym-912607)

Комментарий исходника

```
Slate app callback before present to share app backbuffer
```

<a id="sym-912633"></a>

## FTextureShareAPI::OnGameViewportBeginDraw

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.h, строка 65 · prototype

```
void FTextureShareAPI::OnGameViewportBeginDraw()
```

[Разбор связанной реализации](symbols-0913.md#sym-912608)

Комментарий исходника

```
GameViewport event onBeginDraw.
```

<a id="sym-912634"></a>

## FTextureShareAPI::OnGameViewportDraw

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.h, строка 68 · prototype

```
void FTextureShareAPI::OnGameViewportDraw()
```

[Разбор связанной реализации](symbols-0913.md#sym-912609)

Комментарий исходника

```
GameViewport event onDraw.
```

<a id="sym-912635"></a>

## FTextureShareAPI::OnGameViewportEndDraw

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.h, строка 71 · prototype

```
void FTextureShareAPI::OnGameViewportEndDraw()
```

[Разбор связанной реализации](symbols-0913.md#sym-912610)

Комментарий исходника

```
GameViewport event onEndDraw.
```

<a id="sym-912636"></a>

## FTextureShareAPI::RegisterRendererModuleCallbacks

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.h, строка 73 · prototype

```
void FTextureShareAPI::RegisterRendererModuleCallbacks()
```

[Разбор связанной реализации](symbols-0913.md#sym-912613)

<a id="sym-912637"></a>

## FTextureShareAPI::UnregisterRendererModuleCallbacks

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.h, строка 74 · prototype

```
void FTextureShareAPI::UnregisterRendererModuleCallbacks()
```

[Разбор связанной реализации](symbols-0913.md#sym-912614)

<a id="sym-912638"></a>

## FTextureShareAPI::RegisterSettings_Editor

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.h, строка 77 · prototype

```
void FTextureShareAPI::RegisterSettings_Editor()
```

Реализация для этой записи пока не установлена.

<a id="sym-912639"></a>

## FTextureShareAPI::UnregisterSettings_Editor

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareAPI.h, строка 78 · prototype

```
void FTextureShareAPI::UnregisterSettings_Editor()
```

Реализация для этой записи пока не установлена.

<a id="sym-912640"></a>

## ITextureShareCallbacks::Get

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareCallbacks.cpp, строка 9 · function

```
ITextureShareCallbacks & ITextureShareCallbacks::Get()
```

Границы Ctags · строки 9–14

```
11 Объявляет — static ITextureShareCallbacks& TSCallbacksAPI = ITextureShare::Get().GetTextureShareAPI().GetCallbacks();
13 Возвращает TSCallbacksAPI
```

<a id="sym-912641"></a>

## FTextureShareCallbacks::~FTextureShareCallbacks

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareCallbacks.h, строка 14 · prototype

```
FTextureShareCallbacks::~FTextureShareCallbacks()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-912642"></a>

## FTextureShareCallbacks::OnTextureShareGameViewportBeginDraw

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareCallbacks.h, строка 17 · function

```
FTextureShareGameViewportBeginDrawEvent & FTextureShareCallbacks::OnTextureShareGameViewportBeginDraw()
```

Границы Ctags · строки 17–20

```
19 Возвращает TextureShareGameViewportBeginDrawEvent
```

<a id="sym-912643"></a>

## FTextureShareCallbacks::OnTextureShareGameViewportDraw

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareCallbacks.h, строка 22 · function

```
FTextureShareGameViewportDrawEvent & FTextureShareCallbacks::OnTextureShareGameViewportDraw()
```

Границы Ctags · строки 22–25

```
24 Возвращает TextureShareGameViewportDrawEvent
```

<a id="sym-912644"></a>

## FTextureShareCallbacks::OnTextureShareGameViewportEndDraw

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareCallbacks.h, строка 27 · function

```
FTextureShareGameViewportEndDrawEvent & FTextureShareCallbacks::OnTextureShareGameViewportEndDraw()
```

Границы Ctags · строки 27–30

```
29 Возвращает TextureShareGameViewportEndDrawEvent
```

<a id="sym-912645"></a>

## FTextureShareCallbacks::OnTextureShareBeginRenderViewFamily

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareCallbacks.h, строка 32 · function

```
FTextureShareBeginRenderViewFamilyEvent & FTextureShareCallbacks::OnTextureShareBeginRenderViewFamily()
```

Границы Ctags · строки 32–35

```
34 Возвращает TextureShareBeginRenderViewFamilyEvent
```

<a id="sym-912646"></a>

## FTextureShareCallbacks::OnTextureShareBeginSession

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareCallbacks.h, строка 37 · function

```
FTextureShareBeginSessionEvent & FTextureShareCallbacks::OnTextureShareBeginSession()
```

Границы Ctags · строки 37–40

```
39 Возвращает TextureShareBeginSessionEvent
```

<a id="sym-912647"></a>

## FTextureShareCallbacks::OnTextureShareEndSession

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareCallbacks.h, строка 42 · function

```
FTextureShareEndSessionEvent & FTextureShareCallbacks::OnTextureShareEndSession()
```

Границы Ctags · строки 42–45

```
44 Возвращает TextureShareEndSessionEvent
```

<a id="sym-912648"></a>

## FTextureShareCallbacks::OnTextureSharePreBeginFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareCallbacks.h, строка 48 · function

```
FTextureSharePreBeginFrameSyncEvent & FTextureShareCallbacks::OnTextureSharePreBeginFrameSync()
```

Границы Ctags · строки 48–51

```
50 Возвращает TextureSharePreBeginFrameSyncEvent
```

<a id="sym-912649"></a>

## FTextureShareCallbacks::OnTextureShareBeginFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareCallbacks.h, строка 53 · function

```
FTextureShareBeginFrameSyncEvent & FTextureShareCallbacks::OnTextureShareBeginFrameSync()
```

Границы Ctags · строки 53–56

```
55 Возвращает TextureShareBeginFrameSyncEvent
```

<a id="sym-912650"></a>

## FTextureShareCallbacks::OnTextureShareEndFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareCallbacks.h, строка 58 · function

```
FTextureShareEndFrameSyncEvent & FTextureShareCallbacks::OnTextureShareEndFrameSync()
```

Границы Ctags · строки 58–61

```
60 Возвращает TextureShareEndFrameSyncEvent
```

<a id="sym-912651"></a>

## FTextureShareCallbacks::OnTextureShareFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareCallbacks.h, строка 63 · function

```
FTextureShareFrameSyncEvent & FTextureShareCallbacks::OnTextureShareFrameSync()
```

Границы Ctags · строки 63–66

```
65 Возвращает TextureShareFrameSyncEvent
```

<a id="sym-912652"></a>

## FTextureShareCallbacks::OnTextureSharePreBeginFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareCallbacks.h, строка 68 · function

```
FTextureSharePreBeginFrameSyncEvent_RenderThread & FTextureShareCallbacks::OnTextureSharePreBeginFrameSync_RenderThread()
```

Границы Ctags · строки 68–71

```
70 Возвращает TextureSharePreBeginFrameSyncEvent_RenderThread
```

<a id="sym-912653"></a>

## FTextureShareCallbacks::OnTextureShareBeginFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareCallbacks.h, строка 73 · function

```
FTextureShareBeginFrameSyncEvent_RenderThread & FTextureShareCallbacks::OnTextureShareBeginFrameSync_RenderThread()
```

Границы Ctags · строки 73–76

```
75 Возвращает TextureShareBeginFrameSyncEvent_RenderThread
```

<a id="sym-912654"></a>

## FTextureShareCallbacks::OnTextureShareEndFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareCallbacks.h, строка 78 · function

```
FTextureShareEndFrameSyncEvent_RenderThread & FTextureShareCallbacks::OnTextureShareEndFrameSync_RenderThread()
```

Границы Ctags · строки 78–81

```
80 Возвращает TextureShareEndFrameSyncEvent_RenderThread
```

<a id="sym-912655"></a>

## FTextureShareCallbacks::OnTextureShareFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareCallbacks.h, строка 83 · function

```
FTextureShareFrameSyncEvent_RenderThread & FTextureShareCallbacks::OnTextureShareFrameSync_RenderThread()
```

Границы Ctags · строки 83–86

```
85 Возвращает TextureShareFrameSyncEvent_RenderThread
```

<a id="sym-912656"></a>

## FTextureShareCallbacks::OnTextureSharePreRenderViewFamily_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareCallbacks.h, строка 88 · function

```
FTextureSharePreRenderViewFamily_RenderThread & FTextureShareCallbacks::OnTextureSharePreRenderViewFamily_RenderThread()
```

Границы Ctags · строки 88–91

```
90 Возвращает TextureSharePreRenderViewFamily_RenderThread
```

<a id="sym-912657"></a>

## FTextureShareCallbacks::OnTextureSharePostRenderViewFamily_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareCallbacks.h, строка 93 · function

```
FTextureSharePostRenderViewFamily_RenderThread & FTextureShareCallbacks::OnTextureSharePostRenderViewFamily_RenderThread()
```

Границы Ctags · строки 93–96

```
95 Возвращает TextureSharePostRenderViewFamily_RenderThread
```

<a id="sym-912658"></a>

## FTextureShareCallbacks::OnTextureShareBackBufferReadyToPresent_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareCallbacks.h, строка 98 · function

```
FTextureShareBackBufferReadyToPresentEvent_RenderThread & FTextureShareCallbacks::OnTextureShareBackBufferReadyToPresent_RenderThread()
```

Границы Ctags · строки 98–101

```
100 Возвращает TextureShareBackBufferReadyToPresentEvent_RenderThread
```

<a id="sym-912659"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogTextureShare)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-912660"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareLog.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogTextureShareObject)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-912661"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareLog.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogTextureShareObjectProxy)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-912662"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareLog.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogTextureShareWorldSubsystem)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-912663"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareLog.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogTextureShareResource)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-912664"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareLog.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureShare,Warning,Warning)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-912665"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareLog.h, строка 19 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureShareObject,Warning,Warning)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-912666"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareLog.h, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureShareObjectProxy,Warning,Warning)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-912667"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareLog.h, строка 21 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureShareWorldSubsystem,Warning,Warning)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-912668"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareLog.h, строка 22 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureShareResource,Warning,Warning)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-912669"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareLog.h, строка 25 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureShare,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-912670"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareLog.h, строка 26 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureShareObject,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-912671"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareLog.h, строка 27 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureShareObjectProxy,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-912672"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareLog.h, строка 28 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureShareWorldSubsystem,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-912673"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareLog.h, строка 29 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureShareResource,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-912674"></a>

## FTextureShareModule::StartupModule

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareModule.cpp, строка 17 · function

```
void FTextureShareModule::StartupModule()
```

AST · строки 17–30

```
19 Ветка препроцессора — #if WITH_EDITOR
20   Вызывает RegisterSettings_Editor()
23 Если (!AllShaderSourceDirectoryMappings().Contains(TEXTURESHARE_SHADERS_MAP))
25   Объявляет — FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("TextureShare"))->GetBaseDir(), TEXT("Shaders"));
26   Вызывает AddShaderSourceDirectoryMapping(TEXTURESHARE_SHADERS_MAP, PluginShaderDir)
29 Вызывает UE_LOGF(LogTextureShare, Log, "TextureShare module has started")
```

<a id="sym-912675"></a>

## FTextureShareModule::ShutdownModule

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareModule.cpp, строка 32 · function

```
void FTextureShareModule::ShutdownModule()
```

AST · строки 32–44

```
34 Ветка препроцессора — #if WITH_EDITOR
35   Если (UObjectInitialized())
37     Вызывает UnregisterSettings_Editor()
41 Вызывает TextureShareAPI.Reset()
43 Вызывает UE_LOGF(LogTextureShare, Log, "TextureShare module shutdown")
```

<a id="sym-912676"></a>

## FTextureShareModule::FTextureShareModule

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareModule.cpp, строка 49 · function

```
FTextureShareModule::FTextureShareModule()
```

Передаёт управление UE_LOGF с аргументами LogTextureShare, Log, "TextureShare module has been instantiated". Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает UE_LOGF(LogTextureShare, Log, "TextureShare module has been instantiated")
```

<a id="sym-912677"></a>

## FTextureShareModule::~FTextureShareModule

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareModule.cpp, строка 54 · function

```
FTextureShareModule::~FTextureShareModule()
```

Передаёт управление UE_LOGF с аргументами LogTextureShare, Log, "TextureShare module has been destroyed". Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает UE_LOGF(LogTextureShare, Log, "TextureShare module has been destroyed")
```

<a id="sym-912678"></a>

## FTextureShareModule::GetTextureShareAPI

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareModule.cpp, строка 59 · function

```
ITextureShareAPI & FTextureShareModule::GetTextureShareAPI()
```

Границы Ctags · строки 59–69

```
61 Если (!TextureShareAPI.IsValid())
63   Записывает в TextureShareAPI значение MakeUnique<FTextureShareAPI>()
66 Вызывает check(TextureShareAPI.IsValid())
68 Возвращает *TextureShareAPI.Get()
```

<a id="sym-912679"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareModule.cpp, строка 71 · prototype

```
IMPLEMENT_MODULE(FTextureShareModule,TextureShare)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-912680"></a>

## FTextureShareModule::FTextureShareModule

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareModule.h, строка 13 · prototype

```
FTextureShareModule::FTextureShareModule()
```

[Разбор связанной реализации](symbols-0913.md#sym-912676)

<a id="sym-912681"></a>

## FTextureShareModule::~FTextureShareModule

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareModule.h, строка 14 · prototype

```
FTextureShareModule::~FTextureShareModule()
```

[Разбор связанной реализации](symbols-0913.md#sym-912677)

<a id="sym-912682"></a>

## FTextureShareModule::StartupModule

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareModule.h, строка 18 · prototype

```
void FTextureShareModule::StartupModule()
```

[Разбор связанной реализации](symbols-0913.md#sym-912674)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-912683"></a>

## FTextureShareModule::ShutdownModule

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareModule.h, строка 19 · prototype

```
void FTextureShareModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0913.md#sym-912675)

<a id="sym-912684"></a>

## FTextureShareModule::GetTextureShareAPI

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareModule.h, строка 24 · prototype

```
class:ITextureShareAPI & FTextureShareModule::GetTextureShareAPI()
```

[Разбор связанной реализации](symbols-0913.md#sym-912678)

Комментарий исходника

```
ITextureShare
```

<a id="sym-912685"></a>

## FTextureShareModule::RegisterSettings_Editor

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareModule.h, строка 32 · prototype

```
void FTextureShareModule::RegisterSettings_Editor()
```

[Разбор связанной реализации](symbols-0913.md#sym-912687)

<a id="sym-912686"></a>

## FTextureShareModule::UnregisterSettings_Editor

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareModule.h, строка 33 · prototype

```
void FTextureShareModule::UnregisterSettings_Editor()
```

[Разбор связанной реализации](symbols-0913.md#sym-912688)

<a id="sym-912687"></a>

## FTextureShareModule::RegisterSettings_Editor

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareModule_Editor.cpp, строка 18 · function

```
void FTextureShareModule::RegisterSettings_Editor()
```

AST · строки 18–31

```
20 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
22   Вызывает SettingsModule->RegisterSettings( UTextureShareSettings::Container, UTextureShareSettings::Category, UTextureShareSettings::Section, LOCTEXT("RuntimeSettingsName", "TextureShare"), LOCTEXT("RuntimeSettingsDescription", "Configure TextureShare"), GetMutableDefault<UTextureShareSettings>() )
```

<a id="sym-912688"></a>

## FTextureShareModule::UnregisterSettings_Editor

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Module/TextureShareModule_Editor.cpp, строка 32 · function

```
void FTextureShareModule::UnregisterSettings_Editor()
```

AST · строки 32–38

```
34 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
36   Вызывает SettingsModule->UnregisterSettings(UTextureShareSettings::Container, UTextureShareSettings::Category, UTextureShareSettings::Section)
```

<a id="sym-912689"></a>

## FTextureShareObject::FTextureShareObject

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.cpp, строка 17 · function

```
FTextureShareObject::FTextureShareObject(const TSharedRef<ITextureShareCoreObject,ESPMode::ThreadSafe> & InCoreObject)
```

AST · строки 17–21

```
18 Инициализирует — : CoreObject(InCoreObject) , ObjectProxy(new FTextureShareObjectProxy(CoreObject)) , TextureShareData(MakeShared<FTextureShareData, ESPMode::ThreadSafe>())
21 Пустое тело функции.
```

<a id="sym-912690"></a>

## FTextureShareObject::~FTextureShareObject

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.cpp, строка 23 · function

```
FTextureShareObject::~FTextureShareObject()
```

Передаёт управление EndSession без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает EndSession()
```

<a id="sym-912691"></a>

## FTextureShareObject::SetTextureShareContext

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.cpp, строка 28 · function

```
void FTextureShareObject::SetTextureShareContext(const TSharedPtr<ITextureShareContext,ESPMode::ThreadSafe> & InTextureShareContext)
```

AST · строки 28–37

```
30 Записывает в TextureShareContext значение InTextureShareContext
33 Если (TextureShareContext.IsValid())
35   Вызывает TextureShareContext->RegisterTextureShareContextCallbacks()
```

<a id="sym-912692"></a>

## FTextureShareObject::GetTextureShareContext

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.cpp, строка 39 · function

```
const ITextureShareContext * FTextureShareObject::GetTextureShareContext() const
```

Возвращает результат TextureShareContext.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает TextureShareContext.Get()
```

<a id="sym-912693"></a>

## FTextureShareObject::GetName

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.cpp, строка 45 · function

```
const FString & FTextureShareObject::GetName() const
```

Возвращает результат CoreObject->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 45–48

```
47 Возвращает CoreObject->GetName()
```

<a id="sym-912694"></a>

## FTextureShareObject::GetObjectDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.cpp, строка 50 · function

```
FTextureShareCoreObjectDesc FTextureShareObject::GetObjectDesc() const
```

Возвращает результат CoreObject->GetObjectDesc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает CoreObject->GetObjectDesc()
```

<a id="sym-912695"></a>

## FTextureShareObject::IsActive

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.cpp, строка 55 · function

```
bool FTextureShareObject::IsActive() const
```

Возвращает результат CoreObject->IsActive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает CoreObject->IsActive()
```

<a id="sym-912696"></a>

## FTextureShareObject::IsFrameSyncActive

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.cpp, строка 60 · function

```
bool FTextureShareObject::IsFrameSyncActive() const
```

AST · строки 60–63

```
62 Возвращает bFrameSyncActive && CoreObject->IsFrameSyncActive()
```

<a id="sym-912697"></a>

## FTextureShareObject::SetProcessId

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.cpp, строка 65 · function

```
bool FTextureShareObject::SetProcessId(const FString & InProcessId)
```

Возвращает результат CoreObject->SetProcessId с аргументами InProcessId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает CoreObject->SetProcessId(InProcessId)
```

<a id="sym-912698"></a>

## FTextureShareObject::SetSyncSetting

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.cpp, строка 70 · function

```
bool FTextureShareObject::SetSyncSetting(const FTextureShareCoreSyncSettings & InSyncSetting)
```

Возвращает результат CoreObject->SetSyncSettings с аргументами InSyncSetting. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает CoreObject->SetSyncSettings(InSyncSetting)
```

<a id="sym-912699"></a>

## FTextureShareObject::GetSyncSetting

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.cpp, строка 75 · function

```
FTextureShareCoreSyncSettings FTextureShareObject::GetSyncSetting() const
```

Возвращает результат CoreObject->GetSyncSettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает CoreObject->GetSyncSettings()
```

<a id="sym-912700"></a>

## FTextureShareObject::GetFrameSyncSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.cpp, строка 80 · function

```
FTextureShareCoreFrameSyncSettings FTextureShareObject::GetFrameSyncSettings(const ETextureShareFrameSyncTemplate InType) const
```

Возвращает результат CoreObject->GetFrameSyncSettings с аргументами InType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает CoreObject->GetFrameSyncSettings(InType)
```

<a id="sym-912701"></a>

## FTextureShareObject::BeginSession

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.cpp, строка 86 · function

```
bool FTextureShareObject::BeginSession(FViewport * InViewport)
```

AST · строки 86–110

```
88 Если (!bSessionActive && CoreObject->BeginSession())
90   Записывает в bSessionActive значение true
92   Вызывает UE_TS_LOG(LogTextureShareObject, Log, TEXT("%s:BeginSession"), *GetName())
94   Вызывает FTextureShareObjectProxy::BeginSession_GameThread(*this)
96   Если (InViewport)
98     Вызывает UpdateViewExtension(InViewport)
101   Если (ITextureShareCallbacks::Get().OnTextureShareBeginSession().IsBound())
103     Вызывает ITextureShareCallbacks::Get().OnTextureShareBeginSession().Broadcast(*this)
106   Возвращает true
109 Возвращает false
```

<a id="sym-912702"></a>

## FTextureShareObject::EndSession

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.cpp, строка 112 · function

```
bool FTextureShareObject::EndSession()
```

AST · строки 112–131

```
114 Если (bSessionActive)
116   Записывает в bSessionActive значение false
118   Вызывает UE_TS_LOG(LogTextureShareObject, Log, TEXT("%s:EndSession"), *GetName())
120   Вызывает FTextureShareObjectProxy::EndSession_GameThread(*this)
122   Если (ITextureShareCallbacks::Get().OnTextureShareEndSession().IsBound())
124     Вызывает ITextureShareCallbacks::Get().OnTextureShareEndSession().Broadcast(*this)
127   Возвращает true
130 Возвращает false
```

<a id="sym-912703"></a>

## FTextureShareObject::IsSessionActive

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.cpp, строка 133 · function

```
bool FTextureShareObject::IsSessionActive() const
```

Возвращает результат CoreObject->IsSessionActive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает CoreObject->IsSessionActive()
```

<a id="sym-912704"></a>

## FTextureShareObject::BeginFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.cpp, строка 139 · function

```
bool FTextureShareObject::BeginFrameSync()
```

AST · строки 139–179

```
141 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("TextureShare::BeginFrameSync(%s)"), *GetName()))
143 Если (ITextureShareCallbacks::Get().OnTextureSharePreBeginFrameSync().IsBound())
145   Вызывает ITextureShareCallbacks::Get().OnTextureSharePreBeginFrameSync().Broadcast(*this)
149 Вызывает FTextureShareObjectProxy::OnTextureSharePreBeginFrameSync_GameThread(*this)
151 Если (!CoreObject->IsBeginFrameSyncActive())
153   Возвращает false
156 Вызывает UE_TS_LOG(LogTextureShareObject, Log, TEXT("%s:BeginFrameSync"), *GetName())
158 Если (!CoreObject->LockThreadMutex(ETextureShareThreadMutex::GameThread))
160   Возвращает false
163 Если (!CoreObject->BeginFrameSync())
165   Вызывает CoreObject->UnlockThreadMutex(ETextureShareThreadMutex::GameThread)
167   Возвращает false
171 Записывает в bFrameSyncActive значение true
173 Если (ITextureShareCallbacks::Get().OnTextureShareBeginFrameSync().IsBound())
175   Вызывает ITextureShareCallbacks::Get().OnTextureShareBeginFrameSync().Broadcast(*this)
178 Возвращает true
```

<a id="sym-912705"></a>

## FTextureShareObject::EndFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.cpp, строка 181 · function

```
bool FTextureShareObject::EndFrameSync()
```

AST · строки 181–226

```
183 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("TextureShare::EndFrameSync(%s)"), *GetName()))
185 Если (!IsFrameSyncActive())
187   Вызывает UE_TS_LOG(LogTextureShareObject, Log, TEXT("%s:EndFrameSync: Canceled"), *GetName())
189   Записывает в bFrameSyncActive значение false
192   Записывает в TextureShareData значение MakeShared<FTextureShareData, ESPMode::ThreadSafe>()
194   Вызывает CoreObject->UnlockThreadMutex(ETextureShareThreadMutex::GameThread)
196   Возвращает false
200 Вызывает FrameSync(ETextureShareSyncStep::FrameFlush)
202 Вызывает UE_TS_LOG(LogTextureShareObject, Log, TEXT("%s:EndFrameSync"), *GetName())
205 Объявляет — const bool bResult = CoreObject->EndFrameSync();
207 Если (ITextureShareCallbacks::Get().OnTextureShareEndFrameSync().IsBound())
209   Вызывает ITextureShareCallbacks::Get().OnTextureShareEndFrameSync().Broadcast(*this)
212 Записывает в bFrameSyncActive значение false
215 Записывает в TextureShareData->ObjectData значение CoreObject->GetData()
216 Вызывает TextureShareData->ReceivedObjectsData.Append(CoreObject->GetReceivedData())
218 Вызывает FTextureShareObjectProxy::UpdateProxy_GameThread(*this)
221 Записывает в TextureShareData значение MakeShared<FTextureShareData, ESPMode::ThreadSafe>()
223 Вызывает CoreObject->UnlockThreadMutex(ETextureShareThreadMutex::RenderingThread)
225 Возвращает bResult
```

<a id="sym-912706"></a>

## FTextureShareObject::FrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.cpp, строка 228 · function

```
bool FTextureShareObject::FrameSync(const ETextureShareSyncStep InSyncStep)
```

AST · строки 228–258

```
230 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("TextureShare::FrameSync(%s, %s)"), *GetName(), GetTEXT(InSyncStep)))
232 Если (IsFrameSyncActive())
234   Вызывает UE_TS_LOG(LogTextureShareObject, Log, TEXT("%s:FrameSync(%s)"), *GetName(), GetTEXT(InSyncStep))
237   Объявляет — ETextureShareSyncStep SkippedSyncStep;
238   Цикл с условием — while (CoreObject->FindSkippedSyncStep(InSyncStep, SkippedSyncStep))
240     Если (!DoFrameSync(SkippedSyncStep))
242       Выходит из ближайшего цикла или switch — break;
247   Если (DoFrameSync(InSyncStep))
249     Возвращает true
252   Вызывает CoreObject->UnlockThreadMutex(ETextureShareThreadMutex::GameThread)
255 Вызывает UE_TS_LOG(LogTextureShareObject, Error, TEXT("%s:FrameSync(%s) failed"), *GetName(), GetTEXT(InSyncStep))
257 Возвращает false
```

<a id="sym-912707"></a>

## FTextureShareObject::DoFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.cpp, строка 261 · function

```
bool FTextureShareObject::DoFrameSync(const ETextureShareSyncStep InSyncStep)
```

AST · строки 261–276

```
263 Вызывает UE_TS_LOG(LogTextureShareObject, Log, TEXT("%s:DoFrameSync(%s)"), *GetName(), GetTEXT(InSyncStep))
265 Если (CoreObject->FrameSync(InSyncStep))
267   Если (ITextureShareCallbacks::Get().OnTextureShareFrameSync().IsBound())
269     Вызывает ITextureShareCallbacks::Get().OnTextureShareFrameSync().Broadcast(*this, InSyncStep)
272   Возвращает true
275 Возвращает false
```

<a id="sym-912708"></a>

## FTextureShareObject::GetConnectedInterprocessObjects

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.cpp, строка 279 · function

```
TArray<FTextureShareCoreObjectDesc> FTextureShareObject::GetConnectedInterprocessObjects() const
```

Возвращает результат CoreObject->GetConnectedInterprocessObjects без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает CoreObject->GetConnectedInterprocessObjects()
```

<a id="sym-912709"></a>

## FTextureShareObject::GetCoreData

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.cpp, строка 284 · function

```
FTextureShareCoreData & FTextureShareObject::GetCoreData()
```

Возвращает результат CoreObject->GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 284–287

```
286 Возвращает CoreObject->GetData()
```

<a id="sym-912710"></a>

## FTextureShareObject::GetCoreData

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.cpp, строка 289 · function

```
const FTextureShareCoreData & FTextureShareObject::GetCoreData() const
```

Возвращает результат CoreObject->GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 289–292

```
291 Возвращает CoreObject->GetData()
```

<a id="sym-912711"></a>

## FTextureShareObject::GetReceivedCoreObjectData

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.cpp, строка 294 · function

```
TArray<FTextureShareCoreObjectData> FTextureShareObject::GetReceivedCoreObjectData() const
```

Возвращает результат CoreObject->GetReceivedData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает CoreObject->GetReceivedData()
```

<a id="sym-912712"></a>

## FTextureShareObject::GetData

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.cpp, строка 300 · function

```
FTextureShareData & FTextureShareObject::GetData()
```

Границы Ctags · строки 300–303

```
302 Возвращает *TextureShareData
```

<a id="sym-912713"></a>

## FTextureShareObject::GetViewExtension

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.cpp, строка 305 · function

```
TSharedPtr<FTextureShareSceneViewExtension,ESPMode::ThreadSafe> FTextureShareObject::GetViewExtension() const
```

AST · строки 305–308

```
307 Возвращает ViewExtension
```

<a id="sym-912714"></a>

## FTextureShareObject::GetProxy

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.cpp, строка 310 · function

```
TSharedRef<ITextureShareObjectProxy,ESPMode::ThreadSafe> FTextureShareObject::GetProxy() const
```

AST · строки 310–313

```
312 Возвращает ObjectProxy
```

<a id="sym-912715"></a>

## FTextureShareObject::UpdateViewExtension

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.cpp, строка 315 · function

```
void FTextureShareObject::UpdateViewExtension(FViewport * InViewport)
```

AST · строки 315–324

```
317 Вызывает check(InViewport)
319 Если (!ViewExtension.IsValid() || ViewExtension->LinkedViewport != InViewport)
322   Записывает в ViewExtension значение FSceneViewExtensions::NewExtension<FTextureShareSceneViewExtension>(InViewport)
```

<a id="sym-912716"></a>

## FTextureShareObject::FTextureShareObject

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.h, строка 21 · prototype

```
FTextureShareObject::FTextureShareObject(const TSharedRef<ITextureShareCoreObject,ESPMode::ThreadSafe> & InCoreObject)
```

[Разбор связанной реализации](symbols-0913.md#sym-912689)

<a id="sym-912717"></a>

## FTextureShareObject::~FTextureShareObject

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.h, строка 22 · prototype

```
FTextureShareObject::~FTextureShareObject()
```

[Разбор связанной реализации](symbols-0913.md#sym-912690)

<a id="sym-912718"></a>

## FTextureShareObject::SetTextureShareContext

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.h, строка 26 · prototype

```
void FTextureShareObject::SetTextureShareContext(const TSharedPtr<ITextureShareContext,ESPMode::ThreadSafe> & InTextureShareContext)
```

[Разбор связанной реализации](symbols-0913.md#sym-912691)

Комментарий исходника

```
~ITextureShareObject
```

<a id="sym-912719"></a>

## FTextureShareObject::GetTextureShareContext

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.h, строка 27 · prototype

```
const ITextureShareContext * FTextureShareObject::GetTextureShareContext() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912692)

<a id="sym-912720"></a>

## FTextureShareObject::GetName

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.h, строка 29 · prototype

```
const FString & FTextureShareObject::GetName() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912693)

<a id="sym-912721"></a>

## FTextureShareObject::GetObjectDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.h, строка 30 · prototype

```
FTextureShareCoreObjectDesc FTextureShareObject::GetObjectDesc() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912694)

<a id="sym-912722"></a>

## FTextureShareObject::IsActive

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.h, строка 32 · prototype

```
bool FTextureShareObject::IsActive() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912695)

<a id="sym-912723"></a>

## FTextureShareObject::IsFrameSyncActive

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.h, строка 33 · prototype

```
bool FTextureShareObject::IsFrameSyncActive() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912696)

<a id="sym-912724"></a>

## FTextureShareObject::SetProcessId

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.h, строка 35 · prototype

```
bool FTextureShareObject::SetProcessId(const FString & InProcessId)
```

[Разбор связанной реализации](symbols-0913.md#sym-912697)

<a id="sym-912725"></a>

## FTextureShareObject::SetSyncSetting

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.h, строка 37 · prototype

```
bool FTextureShareObject::SetSyncSetting(const FTextureShareCoreSyncSettings & InSyncSetting)
```

[Разбор связанной реализации](symbols-0913.md#sym-912698)

<a id="sym-912726"></a>

## FTextureShareObject::GetSyncSetting

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.h, строка 38 · prototype

```
FTextureShareCoreSyncSettings FTextureShareObject::GetSyncSetting() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912699)

<a id="sym-912727"></a>

## FTextureShareObject::GetFrameSyncSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.h, строка 40 · prototype

```
FTextureShareCoreFrameSyncSettings FTextureShareObject::GetFrameSyncSettings(const ETextureShareFrameSyncTemplate InType) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912700)

<a id="sym-912728"></a>

## FTextureShareObject::BeginSession

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.h, строка 42 · prototype

```
bool FTextureShareObject::BeginSession(FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0913.md#sym-912701)

<a id="sym-912729"></a>

## FTextureShareObject::EndSession

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.h, строка 43 · prototype

```
bool FTextureShareObject::EndSession()
```

[Разбор связанной реализации](symbols-0913.md#sym-912702)

<a id="sym-912730"></a>

## FTextureShareObject::IsSessionActive

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.h, строка 44 · prototype

```
bool FTextureShareObject::IsSessionActive() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912703)

<a id="sym-912731"></a>

## FTextureShareObject::BeginFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.h, строка 46 · prototype

```
bool FTextureShareObject::BeginFrameSync()
```

[Разбор связанной реализации](symbols-0913.md#sym-912704)

<a id="sym-912732"></a>

## FTextureShareObject::FrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.h, строка 47 · prototype

```
bool FTextureShareObject::FrameSync(const ETextureShareSyncStep InSyncStep)
```

[Разбор связанной реализации](symbols-0913.md#sym-912706)

<a id="sym-912733"></a>

## FTextureShareObject::EndFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.h, строка 48 · prototype

```
bool FTextureShareObject::EndFrameSync()
```

[Разбор связанной реализации](symbols-0913.md#sym-912705)

<a id="sym-912734"></a>

## FTextureShareObject::GetConnectedInterprocessObjects

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.h, строка 50 · prototype

```
TArray<FTextureShareCoreObjectDesc> FTextureShareObject::GetConnectedInterprocessObjects() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912708)

<a id="sym-912735"></a>

## FTextureShareObject::GetCoreData

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.h, строка 52 · prototype

```
FTextureShareCoreData & FTextureShareObject::GetCoreData()
```

[Разбор связанной реализации](symbols-0913.md#sym-912709)

<a id="sym-912736"></a>

## FTextureShareObject::GetCoreData

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.h, строка 53 · prototype

```
const FTextureShareCoreData & FTextureShareObject::GetCoreData() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912710)

<a id="sym-912737"></a>

## FTextureShareObject::GetReceivedCoreObjectData

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.h, строка 55 · prototype

```
TArray<FTextureShareCoreObjectData> FTextureShareObject::GetReceivedCoreObjectData() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912711)

<a id="sym-912738"></a>

## FTextureShareObject::GetData

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.h, строка 57 · prototype

```
FTextureShareData & FTextureShareObject::GetData()
```

[Разбор связанной реализации](symbols-0913.md#sym-912712)

<a id="sym-912739"></a>

## FTextureShareObject::GetViewExtension

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.h, строка 59 · prototype

```
TSharedPtr<FTextureShareSceneViewExtension,ESPMode::ThreadSafe> FTextureShareObject::GetViewExtension() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912713)

<a id="sym-912740"></a>

## FTextureShareObject::GetProxy

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.h, строка 61 · prototype

```
TSharedRef<ITextureShareObjectProxy,ESPMode::ThreadSafe> FTextureShareObject::GetProxy() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912714)

<a id="sym-912741"></a>

## FTextureShareObject::GetObjectProxyRef

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.h, строка 65 · function

```
const TSharedRef<FTextureShareObjectProxy,ESPMode::ThreadSafe> & FTextureShareObject::GetObjectProxyRef() const
```

Границы Ctags · строки 65–68

```
67 Возвращает ObjectProxy
```

<a id="sym-912742"></a>

## FTextureShareObject::UpdateViewExtension

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.h, строка 71 · prototype

```
void FTextureShareObject::UpdateViewExtension(FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0913.md#sym-912715)

<a id="sym-912743"></a>

## FTextureShareObject::DoFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObject.h, строка 77 · prototype

```
bool FTextureShareObject::DoFrameSync(const ETextureShareSyncStep InSyncStep)
```

[Разбор связанной реализации](symbols-0913.md#sym-912707)

Комментарий исходника

```
Implementing the synchronization step (calling a function from TextureShareCore) and handling callbacks
This function can be called multiple times from FrameSync() to add missing synchronization steps.
```

<a id="sym-912744"></a>

## FTextureShareObjectProxy::FTextureShareObjectProxy

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 25 · function

```
FTextureShareObjectProxy::FTextureShareObjectProxy(const TSharedRef<ITextureShareCoreObject,ESPMode::ThreadSafe> & InCoreObject)
```

AST · строки 25–28

```
26 Инициализирует — : CoreObject(InCoreObject) , TextureShareData(MakeShared<FTextureShareData, ESPMode::ThreadSafe>())
28 Пустое тело функции.
```

<a id="sym-912745"></a>

## FTextureShareObjectProxy::~FTextureShareObjectProxy

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 30 · function

```
FTextureShareObjectProxy::~FTextureShareObjectProxy()
```

AST · строки 30–38

```
32 Вызывает EndSession_RenderThread()
35 Вызывает AssignNewContext_RenderThread(nullptr)
36 Вызывает AssignNewViewExtension_RenderThread(nullptr)
37 Вызывает ReleaseCoreObject_RenderThread()
```

<a id="sym-912746"></a>

## FTextureShareObjectProxy::AssignNewContext_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 40 · function

```
void FTextureShareObjectProxy::AssignNewContext_RenderThread(const TSharedPtr<ITextureShareContext,ESPMode::ThreadSafe> & InTextureShareContext)
```

AST · строки 40–75

```
42 Если (TextureShareContext == InTextureShareContext)
45   Завершает вызов без значения
48 Если (TextureShareContext.IsValid())
51   Вызывает TextureShareContext->UnregisterTextureShareContextCallbacks_RenderThread()
55 Вызывает AsyncTask( ENamedThreads::GameThread_Local, [TextureShareContext = TextureShareContext]() { // Wait for the rendering thread to finish so that the last TSharedPtr<> is in the game thread. while ((TextureShareContext.IsValid() && !TextureShareContext.IsUnique())) { // 1ms FPlatformProcess::SleepNoStats(0.0001f); } })
68 Записывает в TextureShareContext значение InTextureShareContext
70 Если (TextureShareContext.IsValid())
73   Вызывает TextureShareContext->RegisterTextureShareContextCallbacks_RenderThread()
```

<a id="sym-912747"></a>

## FTextureShareObjectProxy::AssignNewContext_RenderThread::__anon383e6c770102

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 58 · function

```
FTextureShareObjectProxy::AssignNewContext_RenderThread::__anon383e6c770102()
```

Лямбда AST · строки 58–65

```
57 Захват лямбды — [TextureShareContext = TextureShareContext]
60 Цикл с условием — while ((TextureShareContext.IsValid() && !TextureShareContext.IsUnique()))
63   Вызывает FPlatformProcess::SleepNoStats(0.0001f)
```

<a id="sym-912748"></a>

## FTextureShareObjectProxy::AssignNewViewExtension_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 78 · function

```
void FTextureShareObjectProxy::AssignNewViewExtension_RenderThread(const TSharedPtr<FTextureShareSceneViewExtension,ESPMode::ThreadSafe> & InViewExtension)
```

AST · строки 78–107

```
80 Если (ViewExtension == InViewExtension)
83   Завершает вызов без значения
87 Если (ViewExtension.IsValid())
89   Вызывает ViewExtension->Release_RenderThread()
93 Вызывает AsyncTask( ENamedThreads::GameThread_Local, [ViewExtension = ViewExtension]() { // Wait for the rendering thread to finish so that the last TSharedPtr<> is in the game thread. while ((ViewExtension.IsValid() && !ViewExtension.IsUnique())) { // 1ms FPlatformProcess::SleepNoStats(0.0001f); } })
106 Записывает в ViewExtension значение InViewExtension
```

<a id="sym-912749"></a>

## FTextureShareObjectProxy::AssignNewViewExtension_RenderThread::__anon383e6c770202

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 96 · function

```
FTextureShareObjectProxy::AssignNewViewExtension_RenderThread::__anon383e6c770202()
```

Лямбда AST · строки 96–103

```
95 Захват лямбды — [ViewExtension = ViewExtension]
98 Цикл с условием — while ((ViewExtension.IsValid() && !ViewExtension.IsUnique()))
101   Вызывает FPlatformProcess::SleepNoStats(0.0001f)
```

<a id="sym-912750"></a>

## FTextureShareObjectProxy::ReleaseCoreObject_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 110 · function

```
void FTextureShareObjectProxy::ReleaseCoreObject_RenderThread()
```

AST · строки 110–122

```
113 Вызывает AsyncTask( ENamedThreads::GameThread_Local, [CoreObject = CoreObject]() { // Now the TextureShareContext destructor is called in the game thread // Finally release CoreObject CoreObject->RemoveObject(); })
```

<a id="sym-912751"></a>

## FTextureShareObjectProxy::ReleaseCoreObject_RenderThread::__anon383e6c770302

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 116 · function

```
FTextureShareObjectProxy::ReleaseCoreObject_RenderThread::__anon383e6c770302()
```

Лямбда AST · строки 116–121

```
115 Захват лямбды — [CoreObject = CoreObject]
120 Вызывает CoreObject->RemoveObject()
```

<a id="sym-912752"></a>

## FTextureShareObjectProxy::GetTextureShareContext_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 125 · function

```
const ITextureShareContext * FTextureShareObjectProxy::GetTextureShareContext_RenderThread() const
```

Возвращает результат TextureShareContext.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает TextureShareContext.Get()
```

<a id="sym-912753"></a>

## FTextureShareObjectProxy::GetObjectProxyFlags

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 130 · function

```
ETextureShareObjectProxyFlags FTextureShareObjectProxy::GetObjectProxyFlags() const
```

AST · строки 130–142

```
132 Объявляет — ETextureShareObjectProxyFlags OutFlags = ObjectProxyFlags;
135 Если (ViewExtension.IsValid())
137   Вызывает EnumAddFlags(OutFlags, ETextureShareObjectProxyFlags::ViewExtensionUsed)
141 Возвращает OutFlags
```

<a id="sym-912754"></a>

## FTextureShareObjectProxy::SetObjectProxyFlags

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 144 · function

```
void FTextureShareObjectProxy::SetObjectProxyFlags(const ETextureShareObjectProxyFlags InFlags)
```

AST · строки 144–154

```
147 Объявляет — const ETextureShareObjectProxyFlags NewFlags = InFlags & (~ETextureShareObjectProxyFlags::InternalFlags);
150 Объявляет — const ETextureShareObjectProxyFlags InternalFlags = ObjectProxyFlags & ETextureShareObjectProxyFlags::InternalFlags;
153 Записывает в ObjectProxyFlags значение NewFlags | InternalFlags
```

<a id="sym-912755"></a>

## FTextureShareObjectProxy::GetName_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 157 · function

```
const FString & FTextureShareObjectProxy::GetName_RenderThread() const
```

Границы Ctags · строки 157–162

```
159 Вызывает check(IsInRenderingThread())
161 Возвращает CoreObject->GetName()
```

<a id="sym-912756"></a>

## FTextureShareObjectProxy::GetObjectDesc_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 164 · function

```
FTextureShareCoreObjectDesc FTextureShareObjectProxy::GetObjectDesc_RenderThread() const
```

AST · строки 164–169

```
166 Вызывает check(IsInRenderingThread())
168 Возвращает CoreObject->GetObjectDesc_RenderThread()
```

<a id="sym-912757"></a>

## FTextureShareObjectProxy::IsActive_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 171 · function

```
bool FTextureShareObjectProxy::IsActive_RenderThread() const
```

AST · строки 171–176

```
173 Вызывает check(IsInRenderingThread())
175 Возвращает CoreObject->IsActive_RenderThread()
```

<a id="sym-912758"></a>

## FTextureShareObjectProxy::IsFrameSyncActive_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 179 · function

```
bool FTextureShareObjectProxy::IsFrameSyncActive_RenderThread() const
```

AST · строки 179–185

```
181 Вызывает check(IsInRenderingThread())
183 Возвращает EnumHasAllFlags(ObjectProxyFlags, ETextureShareObjectProxyFlags::SessionStarted | ETextureShareObjectProxyFlags::FrameProxySyncActive) && CoreObject->IsFrameSyncActive_RenderThread()
```

<a id="sym-912759"></a>

## FTextureShareObjectProxy::BeginFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 187 · function

```
bool FTextureShareObjectProxy::BeginFrameSync_RenderThread(FRHICommandListImmediate & RHICmdList) const
```

AST · строки 187–246

```
189 Вызывает check(IsInRenderingThread())
191 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("TextureShare::BeginFrameSync_RenderThread(%s)"), *GetName_RenderThread()))
193 Если (!CoreObject->IsBeginFrameSyncActive_RenderThread())
195   Вызывает EnumRemoveFlags(ObjectProxyFlags, ETextureShareObjectProxyFlags::FrameProxySyncActive)
196   Вызывает UE_TS_LOG(LogTextureShareObjectProxy, Error, TEXT("%s:BeginFrameSync_RenderThread() Failed: no active sync"), *GetName_RenderThread())
198   Возвращает false
201 Если (!CoreObject->LockThreadMutex(ETextureShareThreadMutex::RenderingThread))
203   Вызывает EnumRemoveFlags(ObjectProxyFlags, ETextureShareObjectProxyFlags::FrameProxySyncActive)
204   Вызывает UE_TS_LOG(LogTextureShareObjectProxy, Error, TEXT("%s:BeginFrameSync_RenderThread() Failed: Tread mutex failed"), *GetName_RenderThread())
206   Возвращает false
209 Вызывает UE_TS_LOG(LogTextureShareObjectProxy, Log, TEXT("%s:BeginFrameSync_RenderThread()"), *GetName_RenderThread())
211 Если (!CoreObject->BeginFrameSync_RenderThread())
213   Вызывает EnumRemoveFlags(ObjectProxyFlags, ETextureShareObjectProxyFlags::FrameProxySyncActive)
214   Вызывает UE_TS_LOG(LogTextureShareObjectProxy, Error, TEXT("%s:BeginFrameSync_RenderThread() Failed to begin proxy frame sync"), *GetName_RenderThread())
216   Вызывает CoreObject->UnlockThreadMutex(ETextureShareThreadMutex::GameThread)
218   Возвращает false
222 Объявляет — FTextureShareCoreProxyData& CoreProxyDataRef = CoreObject->GetProxyData_RenderThread();
225 Записывает в CoreProxyDataRef.FrameMarker значение TextureShareData->ObjectData.FrameMarker
228 Вызывает CoreProxyDataRef.RemoteFrameMarkers.Empty()
231 Перебор — for (const FTextureShareCoreObjectData& ObjectDataIt : TextureShareData->ReceivedObjectsData)
233   Вызывает CoreProxyDataRef.RemoteFrameMarkers.Add(FTextureShareCoreObjectFrameMarker(ObjectDataIt.Desc, ObjectDataIt.Data.FrameMarker))
236 Вызывает EnumAddFlags(ObjectProxyFlags, ETextureShareObjectProxyFlags::FrameProxySyncActive)
238 Вызывает UE_TS_LOG(LogTextureShareObjectProxy, Log, TEXT("%s:BeginFrameSync_RenderThread() Completed"), *GetName_RenderThread())
240 Если (ITextureShareCallbacks::Get().OnTextureShareBeginFrameSync_RenderThread().IsBound())
242   Вызывает ITextureShareCallbacks::Get().OnTextureShareBeginFrameSync_RenderThread().Broadcast(RHICmdList, *this)
245 Возвращает true
```

<a id="sym-912760"></a>

## FTextureShareObjectProxy::EndFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 248 · function

```
bool FTextureShareObjectProxy::EndFrameSync_RenderThread(FRHICommandListImmediate & RHICmdList) const
```

AST · строки 248–288

```
250 Вызывает check(IsInRenderingThread())
252 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("TextureShare::EndFrameSync_RenderThread(%s)"), *GetName_RenderThread()))
254 Если (!EnumHasAnyFlags(ObjectProxyFlags, ETextureShareObjectProxyFlags::FrameProxySyncActive))
256   Возвращает false
259 Если (!IsFrameSyncActive_RenderThread())
261   Вызывает UE_TS_LOG(LogTextureShareObjectProxy, Error, TEXT("%s:EndFrameSync_RenderThread() Failed: no active sync"), *GetName_RenderThread())
263   Вызывает EnumRemoveFlags(ObjectProxyFlags, ETextureShareObjectProxyFlags::FrameProxySyncActive)
266   Вызывает CoreObject->UnlockThreadMutex(ETextureShareThreadMutex::GameThread)
268   Возвращает false
271 Вызывает UE_TS_LOG(LogTextureShareObjectProxy, Log, TEXT("%s:EndFrameSync_RenderThread()"), *GetName_RenderThread())
274 Вызывает FrameSync_RenderThread(RHICmdList, ETextureShareSyncStep::FrameProxyFlush)
276 Объявляет — const bool bResult = CoreObject->EndFrameSync_RenderThread();
278 Вызывает EnumRemoveFlags(ObjectProxyFlags, ETextureShareObjectProxyFlags::FrameProxySyncActive)
280 Если (ITextureShareCallbacks::Get().OnTextureShareEndFrameSync_RenderThread().IsBound())
282   Вызывает ITextureShareCallbacks::Get().OnTextureShareEndFrameSync_RenderThread().Broadcast(RHICmdList, *this)
285 Вызывает CoreObject->UnlockThreadMutex(ETextureShareThreadMutex::GameThread)
287 Возвращает bResult
```

<a id="sym-912761"></a>

## FTextureShareObjectProxy::FrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 290 · function

```
bool FTextureShareObjectProxy::FrameSync_RenderThread(FRHICommandListImmediate & RHICmdList,const ETextureShareSyncStep InSyncStep) const
```

AST · строки 290–341

```
292 Вызывает check(IsInRenderingThread())
294 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("TextureShare::FrameSync_RenderThread(%s, %s)"), *GetName_RenderThread(), GetTEXT(InSyncStep)))
296 Если (!ResourcesProxy.IsValid())
298   Вызывает UE_TS_LOG(LogTextureShareObjectProxy, Error, TEXT("%s:FrameSync_RenderThread(%s) Failed - Resources proxy invalid. Maybe session isn't started"), *GetName_RenderThread(), GetTEXT(InSyncStep))
300   Вызывает CoreObject->UnlockThreadMutex(ETextureShareThreadMutex::GameThread)
302   Возвращает false
305 Если (!IsFrameSyncActive_RenderThread())
307   Вызывает UE_TS_LOG(LogTextureShareObjectProxy, Error, TEXT("%s:FrameSync_RenderThread(%s) Failed - No active frame sync"), *GetName_RenderThread(), GetTEXT(InSyncStep))
309   Вызывает CoreObject->UnlockThreadMutex(ETextureShareThreadMutex::GameThread)
311   Возвращает false
314 Вызывает UE_TS_LOG(LogTextureShareObjectProxy, Log, TEXT("%s:FrameSync_RenderThread(%s)"), *GetName_RenderThread(), GetTEXT(InSyncStep))
317 Объявляет — ETextureShareSyncStep SkippedSyncStep;
318 Цикл с условием — while (CoreObject->FindSkippedSyncStep_RenderThread(InSyncStep, SkippedSyncStep))
320   Если (!DoFrameSync_RenderThread(RHICmdList, SkippedSyncStep))
322     Вызывает UE_TS_LOG(LogTextureShareObjectProxy, Error, TEXT("%s:FrameSync_RenderThread(%s) failed handle skipped syncstep '%s'"), *GetName_RenderThread(), GetTEXT(InSyncStep), GetTEXT(SkippedSyncStep))
324     Вызывает CoreObject->UnlockThreadMutex(ETextureShareThreadMutex::GameThread)
326     Возвращает false
331 Если (!DoFrameSync_RenderThread(RHICmdList, InSyncStep))
333   Вызывает UE_TS_LOG(LogTextureShareObjectProxy, Error, TEXT("%s:FrameSync_RenderThread(%s) failed"), *GetName_RenderThread(), GetTEXT(InSyncStep))
335   Вызывает CoreObject->UnlockThreadMutex(ETextureShareThreadMutex::GameThread)
337   Возвращает false
340 Возвращает true
```

<a id="sym-912762"></a>

## FTextureShareObjectProxy::DoFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 344 · function

```
bool FTextureShareObjectProxy::DoFrameSync_RenderThread(FRHICommandListImmediate & RHICmdList,const ETextureShareSyncStep InSyncStep) const
```

AST · строки 344–395

```
346 Если (!ResourcesProxy.IsValid())
348   Вызывает UE_TS_LOG(LogTextureShareObjectProxy, Error, TEXT("%s:DoFrameSync_RenderThread(%s) Failed - Resources proxy invalid. Maybe session isn't started"), *GetName_RenderThread(), GetTEXT(InSyncStep))
350   Возвращает false
353 Если (!IsFrameSyncActive_RenderThread())
355   Вызывает UE_TS_LOG(LogTextureShareObjectProxy, Error, TEXT("%s:DoFrameSync_RenderThread(%s) Failed - No active frame sync"), *GetName_RenderThread(), GetTEXT(InSyncStep))
357   Возвращает false
360 Вызывает UE_TS_LOG(LogTextureShareObjectProxy, Log, TEXT("%s:DoFrameSync_RenderThread(%s)"), *GetName_RenderThread(), GetTEXT(InSyncStep))
362 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, TextureShareObjectProxyFrameSync, "TextureShareObjectProxyFrameSync")
364 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("TextureShare::DoFrameSync_RenderThread(%s, %s)"), *GetName_RenderThread(), GetTEXT(InSyncStep)))
367 Вызывает ResourcesProxy->RunCrossGPUTransfer_RenderThread(ECrossGPUTransferType::BeforeSync, RHICmdList, InSyncStep)
370 Вызывает ResourcesProxy->RunRegisterResourceHandles_RenderThread(RHICmdList)
373 Вызывает ResourcesProxy->RHIThreadFlush_RenderThread(RHICmdList)
376 Если (!CoreObject->FrameSync_RenderThread(InSyncStep) || !ResourcesProxy.IsValid())
378   Вызывает UE_TS_LOG(LogTextureShareObjectProxy, Error, TEXT("%s:DoFrameSync_RenderThread(%s) Failed"), *GetName_RenderThread(), GetTEXT(InSyncStep))
380   Возвращает false
384 Вызывает ResourcesProxy->RunCrossGPUTransfer_RenderThread(ECrossGPUTransferType::AfterSync, RHICmdList, InSyncStep)
387 Вызывает ResourcesProxy->RunReceiveResources_RenderThread(RHICmdList, InSyncStep)
389 Если (ITextureShareCallbacks::Get().OnTextureShareFrameSync_RenderThread().IsBound())
391   Вызывает ITextureShareCallbacks::Get().OnTextureShareFrameSync_RenderThread().Broadcast(RHICmdList, *this, InSyncStep)
394 Возвращает true
```

<a id="sym-912763"></a>

## FTextureShareObjectProxy::GetData_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 398 · function

```
const FTextureShareData & FTextureShareObjectProxy::GetData_RenderThread() const
```

Границы Ctags · строки 398–403

```
400 Вызывает check(IsInRenderingThread())
402 Возвращает *TextureShareData
```

<a id="sym-912764"></a>

## FTextureShareObjectProxy::GetCoreProxyData_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 405 · function

```
FTextureShareCoreProxyData & FTextureShareObjectProxy::GetCoreProxyData_RenderThread()
```

Границы Ctags · строки 405–410

```
407 Вызывает check(IsInRenderingThread())
409 Возвращает CoreObject->GetProxyData_RenderThread()
```

<a id="sym-912765"></a>

## FTextureShareObjectProxy::GetCoreProxyData_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 412 · function

```
const FTextureShareCoreProxyData & FTextureShareObjectProxy::GetCoreProxyData_RenderThread() const
```

Границы Ctags · строки 412–417

```
414 Вызывает check(IsInRenderingThread())
416 Возвращает CoreObject->GetProxyData_RenderThread()
```

<a id="sym-912766"></a>

## FTextureShareObjectProxy::GetReceivedCoreObjectProxyData_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 419 · function

```
TArray<FTextureShareCoreObjectProxyData> FTextureShareObjectProxy::GetReceivedCoreObjectProxyData_RenderThread() const
```

AST · строки 419–424

```
421 Вызывает check(IsInRenderingThread())
423 Возвращает CoreObject->GetReceivedProxyData_RenderThread()
```

<a id="sym-912767"></a>

## RDG_TEXTURE_ACCESS

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 428 · function

```
FSendTextureParameters, RDG_TEXTURE_ACCESS(Texture,ERHIAccess::CopySrc)
```

Границы Ctags · строки 428–489

```
443 Если (HasBeenProduced(InTextureRef))
445   Объявляет — FIntRect InViewRect = (InTextureRect) ? *InTextureRect : FIntRect();
447   Выбор ветви — switch (InResourceDesc.OperationType)
449     Ветка ETextureShareTextureOp::Read
451       Объявляет — FSendTextureParameters* PassParameters = GraphBuilder.AllocParameters<FSendTextureParameters>();
452       Записывает в PassParameters->Texture значение InTextureRef
454       Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("TextureShare_SendRDGTexture_%s", *InResourceDesc.ResourceName), PassParameters, ERDGPassFlags::Copy | ERDGPassFlags::NeverCull, [ObjectProxy = SharedThis(this), InResourceDesc, InTextureRef, InTextureColorDesc, InTextureGPUIndex, InViewRect](FRHICommandListImmediate& RHICmdList) { ObjectProxy->ShareResource_RenderThread(RHICmdList, InResourceDesc, InTextureRef->GetRHI(), InTextureColorDesc, InTextureGPUIndex, &InViewRect); })
463       Возвращает true
466     Ветка ETextureShareTextureOp::Write
468       Объявляет — FReceiveTextureParameters* PassParameters = GraphBuilder.AllocParameters<FReceiveTextureParameters>();
469       Записывает в PassParameters->Texture значение InTextureRef
471       Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("TextureShare_ReceiveRDGTexture_%s", *InResourceDesc.ResourceName), PassParameters, ERDGPassFlags::Copy | ERDGPassFlags::NeverCull, [ObjectProxy = SharedThis(this), InResourceDesc, InTextureRef, InTextureColorDesc, InTextureGPUIndex, InViewRect](FRHICommandListImmediate& RHICmdList) { ObjectProxy->ShareResource_RenderThread(RHICmdList, InResourceDesc, InTextureRef->GetRHI(), InTextureColorDesc, InTextureGPUIndex, &InViewRect); })
480       Возвращает true
483     Ветка default
484       Выходит из ближайшего цикла или switch — break;
488 Возвращает false
```

<a id="sym-912768"></a>

## RDG_TEXTURE_ACCESS::__anon383e6c770402

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 459 · function

```
RDG_TEXTURE_ACCESS::__anon383e6c770402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 459–461

```
458 Захват лямбды — [ObjectProxy = SharedThis(this), InResourceDesc, InTextureRef, InTextureColorDesc, InTextureGPUIndex, InViewRect]
460 Вызывает ObjectProxy->ShareResource_RenderThread(RHICmdList, InResourceDesc, InTextureRef->GetRHI(), InTextureColorDesc, InTextureGPUIndex, &InViewRect)
```

<a id="sym-912769"></a>

## RDG_TEXTURE_ACCESS::__anon383e6c770502

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 476 · function

```
RDG_TEXTURE_ACCESS::__anon383e6c770502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 476–478

```
475 Захват лямбды — [ObjectProxy = SharedThis(this), InResourceDesc, InTextureRef, InTextureColorDesc, InTextureGPUIndex, InViewRect]
477 Вызывает ObjectProxy->ShareResource_RenderThread(RHICmdList, InResourceDesc, InTextureRef->GetRHI(), InTextureColorDesc, InTextureGPUIndex, &InViewRect)
```

<a id="sym-912770"></a>

## FTextureShareObjectProxy::ShareResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 491 · function

```
bool FTextureShareObjectProxy::ShareResource_RenderThread(FRDGBuilder & GraphBuilder,const FTextureShareCoreResourceRequest & InResourceRequest,const FRDGTextureRef & InTextureRef,const FTextureShareColorDesc & InTextureColorDesc,const int32 InTextureGPUIndex,const FIntRect * InTextureRect) const
```

AST · строки 491–545

```
499 Если (HasBeenProduced(InTextureRef))
501   Объявляет — FIntRect InViewRect = (InTextureRect) ? *InTextureRect : FIntRect();
503   Выбор ветви — switch (InResourceRequest.ResourceDesc.OperationType)
505     Ветка ETextureShareTextureOp::Read
507       Объявляет — FSendTextureParameters* PassParameters = GraphBuilder.AllocParameters<FSendTextureParameters>();
508       Записывает в PassParameters->Texture значение InTextureRef
510       Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("TextureShare_SendRDGTexture_%s", *InResourceRequest.ResourceDesc.ResourceName), PassParameters, ERDGPassFlags::Copy | ERDGPassFlags::NeverCull, [ObjectProxy = SharedThis(this), InResourceRequest, InTextureRef, InTextureColorDesc, InTextureGPUIndex, InViewRect](FRHICommandListImmediate& RHICmdList) { ObjectProxy->ShareResource_RenderThread(RHICmdList, InResourceRequest, InTextureRef->GetRHI(), InTextureColorDesc, InTextureGPUIndex, &InViewRect); })
519       Возвращает true
522     Ветка ETextureShareTextureOp::Write
524       Объявляет — FReceiveTextureParameters* PassParameters = GraphBuilder.AllocParameters<FReceiveTextureParameters>();
525       Записывает в PassParameters->Texture значение InTextureRef
527       Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("TextureShare_ReceiveRDGTexture_%s", *InResourceRequest.ResourceDesc.ResourceName), PassParameters, ERDGPassFlags::Copy | ERDGPassFlags::NeverCull, [ObjectProxy = SharedThis(this), InResourceRequest, InTextureRef, InTextureColorDesc, InTextureGPUIndex, InViewRect](FRHICommandListImmediate& RHICmdList) { ObjectProxy->ShareResource_RenderThread(RHICmdList, InResourceRequest, InTextureRef->GetRHI(), InTextureColorDesc, InTextureGPUIndex, &InViewRect); })
536       Возвращает true
539     Ветка default
540       Выходит из ближайшего цикла или switch — break;
544 Возвращает false
```

<a id="sym-912771"></a>

## FTextureShareObjectProxy::ShareResource_RenderThread::__anon383e6c770602

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 515 · function

```
FTextureShareObjectProxy::ShareResource_RenderThread::__anon383e6c770602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 515–517

```
514 Захват лямбды — [ObjectProxy = SharedThis(this), InResourceRequest, InTextureRef, InTextureColorDesc, InTextureGPUIndex, InViewRect]
516 Вызывает ObjectProxy->ShareResource_RenderThread(RHICmdList, InResourceRequest, InTextureRef->GetRHI(), InTextureColorDesc, InTextureGPUIndex, &InViewRect)
```

<a id="sym-912772"></a>

## FTextureShareObjectProxy::ShareResource_RenderThread::__anon383e6c770702

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 532 · function

```
FTextureShareObjectProxy::ShareResource_RenderThread::__anon383e6c770702(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 532–534

```
531 Захват лямбды — [ObjectProxy = SharedThis(this), InResourceRequest, InTextureRef, InTextureColorDesc, InTextureGPUIndex, InViewRect]
533 Вызывает ObjectProxy->ShareResource_RenderThread(RHICmdList, InResourceRequest, InTextureRef->GetRHI(), InTextureColorDesc, InTextureGPUIndex, &InViewRect)
```

<a id="sym-912773"></a>

## FTextureShareObjectProxy::ShareResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 548 · function

```
bool FTextureShareObjectProxy::ShareResource_RenderThread(FRHICommandListImmediate & RHICmdList,const FTextureShareCoreResourceDesc & InResourceDesc,FRHITexture * InTexture,const FTextureShareColorDesc & InTextureColorDesc,const int32 InTextureGPUIndex,const FIntRect * InTextureRect) const
```

AST · строки 548–568

```
556 Вызывает check(IsInRenderingThread())
558 Если (InTexture && InTexture->IsValid() && ResourcesProxy.IsValid() && IsFrameSyncActive_RenderThread())
561   Если (const FTextureShareCoreResourceRequest* ExistResourceRequest = GetData_RenderThread().FindResourceRequest(InResourceDesc))
563     Возвращает ShareResource_RenderThread(RHICmdList, *ExistResourceRequest, InTexture, InTextureColorDesc, InTextureGPUIndex, InTextureRect)
567 Возвращает false
```

<a id="sym-912774"></a>

## FTextureShareObjectProxy::ShareResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 571 · function

```
bool FTextureShareObjectProxy::ShareResource_RenderThread(FRHICommandListImmediate & RHICmdList,const FTextureShareCoreResourceRequest & InResourceRequest,FRHITexture * InTexture,const FTextureShareColorDesc & InTextureColorDesc,const int32 InTextureGPUIndex,const FIntRect * InTextureRect) const
```

AST · строки 571–626

```
579 Если (FTextureShareResource* SharedResource = ResourcesProxy->GetSharedTexture_RenderThread(RHICmdList, CoreObject, InTexture, InResourceRequest))
581   Вызывает UE_TS_LOG(LogTextureShareObjectProxy, Log, TEXT("%s:ShareResource_RenderThread(%s, from GPU=%d)"), *GetName_RenderThread(), *ToString(InResourceRequest), InTextureGPUIndex)
583   Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, TextureShareObjectProxyShareResource, "TextureShareObjectProxyShareResource")
585   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("TextureShare::ShareResource_RenderThread(%s)"), *GetName_RenderThread()))
587   Выбор ветви — switch (InResourceRequest.ResourceDesc.OperationType)
590     Ветка ETextureShareTextureOp::Read
592       Если (ResourcesProxy->WriteToShareTexture_RenderThread(RHICmdList, InTexture, InTextureColorDesc, InTextureRect, SharedResource))
595         Вызывает ResourcesProxy->PushRegisterResource_RenderThread(InResourceRequest, SharedResource)
598         Вызывает ResourcesProxy->PushCrossGPUTransfer_RenderThread(ECrossGPUTransferType::BeforeSync, SharedResource, InTextureGPUIndex, InResourceRequest.GPUIndex)
600         Возвращает true
602       Выходит из ближайшего цикла или switch — break;
605     Ветка ETextureShareTextureOp::Write
607       Вызывает ResourcesProxy->PushRegisterResource_RenderThread(InResourceRequest, SharedResource)
610       Вызывает ResourcesProxy->PushCrossGPUTransfer_RenderThread(ECrossGPUTransferType::AfterSync, SharedResource, InResourceRequest.GPUIndex, InTextureGPUIndex)
613       Вызывает ResourcesProxy->PushReceiveResource_RenderThread(InResourceRequest, SharedResource, InTexture, InTextureColorDesc, InTextureRect)
615       Возвращает true
617     Ветка default
618       Выходит из ближайшего цикла или switch — break;
622 Вызывает UE_TS_LOG(LogTextureShareObjectProxy, Verbose, TEXT("%s:ShareResource_RenderThread('%s.%s', %s, LocalGPU=%d, RemoteGPU=%d) Skipped"), *GetName_RenderThread(), *InResourceRequest.ResourceDesc.ViewDesc.Id, *InResourceRequest.ResourceDesc.ResourceName, GetTEXT(InResourceRequest.ResourceDesc.OperationType), InTextureGPUIndex, InResourceRequest.GPUIndex)
625 Возвращает false
```

<a id="sym-912775"></a>

## FTextureShareObjectProxy::ShareRenderTargetResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 629 · function

```
bool FTextureShareObjectProxy::ShareRenderTargetResource_RenderThread(FRHICommandListImmediate & RHICmdList,const FTextureShareCoreResourceRequest & InResourceRequest,FTextureRenderTargetResource * InRenderTargetResource,const FTextureShareColorDesc & InRenderTargetColorDesc,const int32 InRenderTargetGPUIndex,const FIntRect * InRenderTargetRect) const
```

AST · строки 629–689

```
637 Если (!InRenderTargetResource || !InRenderTargetResource->TextureRHI)
639   Возвращает false
642 Если (FTextureShareResource* SharedResource = ResourcesProxy->GetSharedTexture_RenderThread(RHICmdList, CoreObject, InRenderTargetResource->TextureRHI, InResourceRequest))
644   Вызывает UE_TS_LOG(LogTextureShareObjectProxy, Log, TEXT("%s:ShareRenderTargetResource_RenderThread(%s, from GPU=%d)"), *GetName_RenderThread(), *ToString(InResourceRequest), InRenderTargetGPUIndex)
646   Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, TextureShareObjectProxyShareRenderTargetResource, "TextureShareObjectProxyShareRenderTargetResource")
648   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("TextureShare::ShareRenderTargetResource_RenderThread(%s)"), *GetName_RenderThread()))
650   Выбор ветви — switch (InResourceRequest.ResourceDesc.OperationType)
653     Ветка ETextureShareTextureOp::Read
655       Если (ResourcesProxy->WriteToShareTexture_RenderThread(RHICmdList, InRenderTargetResource->TextureRHI, InRenderTargetColorDesc, InRenderTargetRect, SharedResource))
658         Вызывает ResourcesProxy->PushRegisterResource_RenderThread(InResourceRequest, SharedResource)
661         Вызывает ResourcesProxy->PushCrossGPUTransfer_RenderThread(ECrossGPUTransferType::BeforeSync, SharedResource, InRenderTargetGPUIndex, InResourceRequest.GPUIndex)
663         Возвращает true
665       Выходит из ближайшего цикла или switch — break;
668     Ветка ETextureShareTextureOp::Write
670       Вызывает ResourcesProxy->PushRegisterResource_RenderThread(InResourceRequest, SharedResource)
673       Вызывает ResourcesProxy->PushCrossGPUTransfer_RenderThread(ECrossGPUTransferType::AfterSync, SharedResource, InResourceRequest.GPUIndex, InRenderTargetGPUIndex)
676       Вызывает ResourcesProxy->PushReceiveResource_RenderThread(InResourceRequest, SharedResource, InRenderTargetResource, InRenderTargetColorDesc, InRenderTargetRect)
678       Возвращает true
680     Ветка default
681       Выходит из ближайшего цикла или switch — break;
685 Вызывает UE_TS_LOG(LogTextureShareObjectProxy, Verbose, TEXT("%s:ShareRenderTargetResource_RenderThread('%s.%s', %s, LocalGPU=%d, RemoteGPU=%d) Skipped"), *GetName_RenderThread(), *InResourceRequest.ResourceDesc.ViewDesc.Id, *InResourceRequest.ResourceDesc.ResourceName, GetTEXT(InResourceRequest.ResourceDesc.OperationType), InRenderTargetGPUIndex, InResourceRequest.GPUIndex)
688 Возвращает false
```

<a id="sym-912776"></a>

## FTextureShareObjectProxy::BeginSession_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 692 · function

```
bool FTextureShareObjectProxy::BeginSession_RenderThread()
```

AST · строки 692–709

```
694 Если (!EnumHasAnyFlags(ObjectProxyFlags, ETextureShareObjectProxyFlags::SessionStarted))
696   Вызывает UE_TS_LOG(LogTextureShareObjectProxy, Log, TEXT("%s:BeginSession_RenderThread()"), *GetName_RenderThread())
699   Вызывает CoreObject->LockThreadMutex(ETextureShareThreadMutex::RenderingThread, true)
701   Записывает в ResourcesProxy значение MakeUnique<FTextureShareResourcesProxy>()
703   Вызывает EnumAddFlags(ObjectProxyFlags, ETextureShareObjectProxyFlags::SessionStarted)
705   Возвращает true
708 Возвращает false
```

<a id="sym-912777"></a>

## FTextureShareObjectProxy::EndSession_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 711 · function

```
bool FTextureShareObjectProxy::EndSession_RenderThread()
```

AST · строки 711–725

```
713 Если (EnumHasAnyFlags(ObjectProxyFlags, ETextureShareObjectProxyFlags::SessionStarted))
715   Вызывает UE_TS_LOG(LogTextureShareObjectProxy, Log, TEXT("%s:EndSession_RenderThread()"), *GetName_RenderThread())
717   Вызывает EnumRemoveFlags(ObjectProxyFlags, ETextureShareObjectProxyFlags::SessionStarted)
719   Вызывает ResourcesProxy.Reset()
721   Возвращает CoreObject->EndSession()
724 Возвращает false
```

<a id="sym-912778"></a>

## FTextureShareObjectProxy::HandleNewFrame_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 727 · function

```
void FTextureShareObjectProxy::HandleNewFrame_RenderThread(const TSharedRef<FTextureShareData,ESPMode::ThreadSafe> & InTextureShareData,const TSharedPtr<ITextureShareContext,ESPMode::ThreadSafe> & InTextureShareContext,const TSharedPtr<FTextureShareSceneViewExtension,ESPMode::ThreadSafe> & InViewExtension)
```

AST · строки 727–751

```
732 Вызывает check(IsInRenderingThread())
734 Вызывает UE_TS_LOG(LogTextureShareObjectProxy, Log, TEXT("%s:HandleNewFrame_RenderThread()"), *GetName_RenderThread())
737 Записывает в TextureShareData значение InTextureShareData
739 Вызывает AssignNewContext_RenderThread(InTextureShareContext)
740 Вызывает AssignNewViewExtension_RenderThread(InViewExtension)
743 Если (ResourcesProxy.IsValid())
746   Вызывает ResourcesProxy->Empty()
749   Вызывает ResourcesProxy->ForceRHIFlushFlush_RenderThread()
```

<a id="sym-912779"></a>

## FTextureShareObjectProxy::BeginSession_GameThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 754 · function

```
void FTextureShareObjectProxy::BeginSession_GameThread(const FTextureShareObject & In)
```

AST · строки 754–763

```
756 Вызывает UE_TS_LOG(LogTextureShareObjectProxy, Log, TEXT("%s:BeginSession_GameThread()"), *In.GetName())
758 Вызывает ENQUEUE_RENDER_COMMAND(TextureShare_BeginSession)( [ObjectProxyRef = In.GetObjectProxyRef()](FRHICommandListImmediate& RHICmdList) { ObjectProxyRef->BeginSession_RenderThread(); })
```

<a id="sym-912780"></a>

## FTextureShareObjectProxy::BeginSession_GameThread::__anon383e6c770802

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 760 · function

```
FTextureShareObjectProxy::BeginSession_GameThread::__anon383e6c770802(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 760–762

```
759 Захват лямбды — [ObjectProxyRef = In.GetObjectProxyRef()]
761 Вызывает ObjectProxyRef->BeginSession_RenderThread()
```

<a id="sym-912781"></a>

## FTextureShareObjectProxy::EndSession_GameThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 765 · function

```
void FTextureShareObjectProxy::EndSession_GameThread(const FTextureShareObject & In)
```

AST · строки 765–774

```
767 Вызывает UE_TS_LOG(LogTextureShareObjectProxy, Log, TEXT("%s:EndSession_GameThread()"), *In.GetName())
769 Вызывает ENQUEUE_RENDER_COMMAND(TextureShare_EndSession)( [ObjectProxyRef = In.GetObjectProxyRef()](FRHICommandListImmediate& RHICmdList) { ObjectProxyRef->EndSession_RenderThread(); })
```

<a id="sym-912782"></a>

## FTextureShareObjectProxy::EndSession_GameThread::__anon383e6c770902

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 771 · function

```
FTextureShareObjectProxy::EndSession_GameThread::__anon383e6c770902(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 771–773

```
770 Захват лямбды — [ObjectProxyRef = In.GetObjectProxyRef()]
772 Вызывает ObjectProxyRef->EndSession_RenderThread()
```

<a id="sym-912783"></a>

## FTextureShareObjectProxy::UpdateProxy_GameThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 776 · function

```
void FTextureShareObjectProxy::UpdateProxy_GameThread(const FTextureShareObject & In)
```

AST · строки 776–790

```
778 Вызывает UE_TS_LOG(LogTextureShareObjectProxy, Log, TEXT("%s:UpdateProxy_GameThread()"), *In.GetName())
780 Вызывает ENQUEUE_RENDER_COMMAND(TextureShare_UpdateObjectProxy)( [ ObjectProxyRef = In.GetObjectProxyRef(), NewTextureShareData = In.TextureShareData, NewTextureShareContext = In.TextureShareContext, SceneViewExtension = In.ViewExtension ](FRHICommandListImmediate& RHICmdList) { ObjectProxyRef->HandleNewFrame_RenderThread(NewTextureShareData, NewTextureShareContext, SceneViewExtension); })
```

<a id="sym-912784"></a>

## FTextureShareObjectProxy::UpdateProxy_GameThread::__anon383e6c770a02

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 787 · function

```
FTextureShareObjectProxy::UpdateProxy_GameThread::__anon383e6c770a02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 787–789

```
781 Захват лямбды — [ ObjectProxyRef = In.GetObjectProxyRef(), NewTextureShareData = In.TextureShareData, NewTextureShareContext = In.TextureShareContext, SceneViewExtension = In.ViewExtension ]
788 Вызывает ObjectProxyRef->HandleNewFrame_RenderThread(NewTextureShareData, NewTextureShareContext, SceneViewExtension)
```

<a id="sym-912785"></a>

## FTextureShareObjectProxy::OnTextureSharePreBeginFrameSync_GameThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 792 · function

```
void FTextureShareObjectProxy::OnTextureSharePreBeginFrameSync_GameThread(const FTextureShareObject & In)
```

AST · строки 792–809

```
794 Вызывает ENQUEUE_RENDER_COMMAND(TextureShare_OnBeginFrameSyncEvent)( [ ObjectProxyRef = In.GetObjectProxyRef(), NewTextureShareContext = In.TextureShareContext ](FRHICommandListImmediate& RHICmdList) { // Always assign new context right before the new frame ObjectProxyRef->AssignNewContext_RenderThread(NewTextureShareContext); if (ITextureShareCallbacks::Get().OnTextureSharePreBeginFrameSync_RenderThread().IsBound()) { ITextureShareCallbacks::Get().OnTextureSharePreBeginFrameSync_RenderThread().Broadcast(RHICmdList, *ObjectProxyRef); } })
```

<a id="sym-912786"></a>

## FTextureShareObjectProxy::OnTextureSharePreBeginFrameSync_GameThread::__anon383e6c770b02

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.cpp, строка 799 · function

```
FTextureShareObjectProxy::OnTextureSharePreBeginFrameSync_GameThread::__anon383e6c770b02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 799–808

```
795 Захват лямбды — [ ObjectProxyRef = In.GetObjectProxyRef(), NewTextureShareContext = In.TextureShareContext ]
801 Вызывает ObjectProxyRef->AssignNewContext_RenderThread(NewTextureShareContext)
803 Если (ITextureShareCallbacks::Get().OnTextureSharePreBeginFrameSync_RenderThread().IsBound())
805   Вызывает ITextureShareCallbacks::Get().OnTextureSharePreBeginFrameSync_RenderThread().Broadcast(RHICmdList, *ObjectProxyRef)
```

<a id="sym-912787"></a>

## FTextureShareObjectProxy::FTextureShareObjectProxy

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 23 · prototype

```
FTextureShareObjectProxy::FTextureShareObjectProxy(const TSharedRef<ITextureShareCoreObject,ESPMode::ThreadSafe> & InCoreObject)
```

[Разбор связанной реализации](symbols-0913.md#sym-912744)

<a id="sym-912788"></a>

## FTextureShareObjectProxy::~FTextureShareObjectProxy

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 24 · prototype

```
FTextureShareObjectProxy::~FTextureShareObjectProxy()
```

[Разбор связанной реализации](symbols-0913.md#sym-912745)

<a id="sym-912789"></a>

## FTextureShareObjectProxy::GetTextureShareContext_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 28 · prototype

```
const ITextureShareContext * FTextureShareObjectProxy::GetTextureShareContext_RenderThread() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912752)

Комментарий исходника

```
ITextureShareObjectProxy
```

<a id="sym-912790"></a>

## FTextureShareObjectProxy::GetName_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 30 · prototype

```
const FString & FTextureShareObjectProxy::GetName_RenderThread() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912755)

<a id="sym-912791"></a>

## FTextureShareObjectProxy::GetObjectDesc_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 31 · prototype

```
FTextureShareCoreObjectDesc FTextureShareObjectProxy::GetObjectDesc_RenderThread() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912756)

<a id="sym-912792"></a>

## FTextureShareObjectProxy::IsActive_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 33 · prototype

```
bool FTextureShareObjectProxy::IsActive_RenderThread() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912757)

<a id="sym-912793"></a>

## FTextureShareObjectProxy::IsFrameSyncActive_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 34 · prototype

```
bool FTextureShareObjectProxy::IsFrameSyncActive_RenderThread() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912758)

<a id="sym-912794"></a>

## FTextureShareObjectProxy::BeginFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 36 · prototype

```
bool FTextureShareObjectProxy::BeginFrameSync_RenderThread(FRHICommandListImmediate & RHICmdList) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912759)

<a id="sym-912795"></a>

## FTextureShareObjectProxy::FrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 37 · prototype

```
bool FTextureShareObjectProxy::FrameSync_RenderThread(FRHICommandListImmediate & RHICmdList,const ETextureShareSyncStep InSyncStep) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912761)

<a id="sym-912796"></a>

## FTextureShareObjectProxy::EndFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 38 · prototype

```
bool FTextureShareObjectProxy::EndFrameSync_RenderThread(FRHICommandListImmediate & RHICmdList) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912760)

<a id="sym-912797"></a>

## FTextureShareObjectProxy::GetCoreProxyData_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 40 · prototype

```
FTextureShareCoreProxyData & FTextureShareObjectProxy::GetCoreProxyData_RenderThread()
```

[Разбор связанной реализации](symbols-0913.md#sym-912764)

<a id="sym-912798"></a>

## FTextureShareObjectProxy::GetCoreProxyData_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 41 · prototype

```
const FTextureShareCoreProxyData & FTextureShareObjectProxy::GetCoreProxyData_RenderThread() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912765)

<a id="sym-912799"></a>

## FTextureShareObjectProxy::GetReceivedCoreObjectProxyData_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 43 · prototype

```
TArray<FTextureShareCoreObjectProxyData> FTextureShareObjectProxy::GetReceivedCoreObjectProxyData_RenderThread() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912766)

<a id="sym-912800"></a>

## FTextureShareObjectProxy::GetData_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 45 · prototype

```
const FTextureShareData & FTextureShareObjectProxy::GetData_RenderThread() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912763)

<a id="sym-912801"></a>

## FTextureShareObjectProxy::GetViewExtension_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 47 · function

```
const TSharedPtr<FTextureShareSceneViewExtension,ESPMode::ThreadSafe> & FTextureShareObjectProxy::GetViewExtension_RenderThread() const
```

Границы Ctags · строки 47–50

```
49 Возвращает ViewExtension
```

<a id="sym-912802"></a>

## FTextureShareObjectProxy::GetObjectProxyFlags

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 52 · prototype

```
ETextureShareObjectProxyFlags FTextureShareObjectProxy::GetObjectProxyFlags() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912753)

<a id="sym-912803"></a>

## FTextureShareObjectProxy::SetObjectProxyFlags

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 53 · prototype

```
void FTextureShareObjectProxy::SetObjectProxyFlags(const ETextureShareObjectProxyFlags InFlags)
```

[Разбор связанной реализации](symbols-0913.md#sym-912754)

<a id="sym-912804"></a>

## FTextureShareObjectProxy::ShareResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 55 · prototype

```
bool FTextureShareObjectProxy::ShareResource_RenderThread(FRHICommandListImmediate & RHICmdList,const FTextureShareCoreResourceDesc & InResourceDesc,FRHITexture * InTexture,const FTextureShareColorDesc & InTextureColorDesc,const int32 InTextureGPUIndex,const FIntRect * InTextureRect=nullptr) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912773)

<a id="sym-912805"></a>

## FTextureShareObjectProxy::ShareResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 63 · prototype

```
bool FTextureShareObjectProxy::ShareResource_RenderThread(FRDGBuilder & GraphBuilder,const FTextureShareCoreResourceDesc & InResourceDesc,const FRDGTextureRef & InTextureRef,const FTextureShareColorDesc & InTextureColorDesc,const int32 InTextureGPUIndex,const FIntRect * InTextureRect=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-912806"></a>

## FTextureShareObjectProxy::ShareResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 71 · prototype

```
bool FTextureShareObjectProxy::ShareResource_RenderThread(FRHICommandListImmediate & RHICmdList,const FTextureShareCoreResourceRequest & InResourceRequest,FRHITexture * InTexture,const FTextureShareColorDesc & InTextureColorDesc,const int32 InTextureGPUIndex,const FIntRect * InTextureRect=nullptr) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912774)

<a id="sym-912807"></a>

## FTextureShareObjectProxy::ShareResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 79 · prototype

```
bool FTextureShareObjectProxy::ShareResource_RenderThread(FRDGBuilder & GraphBuilder,const FTextureShareCoreResourceRequest & InResourceRequest,const FRDGTextureRef & InTextureRef,const FTextureShareColorDesc & InTextureColorDesc,const int32 InTextureGPUIndex,const FIntRect * InTextureRect=nullptr) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912770)

<a id="sym-912808"></a>

## FTextureShareObjectProxy::ShareRenderTargetResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 87 · prototype

```
bool FTextureShareObjectProxy::ShareRenderTargetResource_RenderThread(FRHICommandListImmediate & RHICmdList,const FTextureShareCoreResourceRequest & InResourceRequest,FTextureRenderTargetResource * InRenderTargetResource,const FTextureShareColorDesc & InRenderTargetColorDesc,const int32 InRenderTargetGPUIndex,const FIntRect * InRenderTargetRect=nullptr) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912775)

<a id="sym-912809"></a>

## FTextureShareObjectProxy::BeginSession_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 98 · prototype

```
bool FTextureShareObjectProxy::BeginSession_RenderThread()
```

[Разбор связанной реализации](symbols-0913.md#sym-912776)

<a id="sym-912810"></a>

## FTextureShareObjectProxy::EndSession_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 99 · prototype

```
bool FTextureShareObjectProxy::EndSession_RenderThread()
```

[Разбор связанной реализации](symbols-0913.md#sym-912777)

<a id="sym-912811"></a>

## FTextureShareObjectProxy::HandleNewFrame_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 102 · prototype

```
void FTextureShareObjectProxy::HandleNewFrame_RenderThread(const TSharedRef<FTextureShareData,ESPMode::ThreadSafe> & InTextureShareData,const TSharedPtr<ITextureShareContext,ESPMode::ThreadSafe> & InTextureShareContext,const TSharedPtr<FTextureShareSceneViewExtension,ESPMode::ThreadSafe> & InViewExtension)
```

[Разбор связанной реализации](symbols-0913.md#sym-912778)

Комментарий исходника

```
Set the data from the game thread to the proxy object.
```

<a id="sym-912812"></a>

## FTextureShareObjectProxy::DoFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 107 · prototype

```
bool FTextureShareObjectProxy::DoFrameSync_RenderThread(FRHICommandListImmediate & RHICmdList,const ETextureShareSyncStep InSyncStep) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912762)

<a id="sym-912813"></a>

## FTextureShareObjectProxy::AssignNewContext_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 110 · prototype

```
void FTextureShareObjectProxy::AssignNewContext_RenderThread(const TSharedPtr<ITextureShareContext,ESPMode::ThreadSafe> & InTextureShareContext)
```

[Разбор связанной реализации](symbols-0913.md#sym-912746)

Комментарий исходника

```
This function assigns a new context to the proxy object and handles multithreading issues.
```

<a id="sym-912814"></a>

## FTextureShareObjectProxy::AssignNewViewExtension_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 113 · prototype

```
void FTextureShareObjectProxy::AssignNewViewExtension_RenderThread(const TSharedPtr<FTextureShareSceneViewExtension,ESPMode::ThreadSafe> & InViewExtension)
```

[Разбор связанной реализации](symbols-0913.md#sym-912748)

Комментарий исходника

```
This function assigns a new ViewExtension to the proxy object and handles multithreading issues.
```

<a id="sym-912815"></a>

## FTextureShareObjectProxy::ReleaseCoreObject_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 116 · prototype

```
void FTextureShareObjectProxy::ReleaseCoreObject_RenderThread()
```

[Разбор связанной реализации](symbols-0913.md#sym-912750)

Комментарий исходника

```
The CoreObject should be destroyed in the game thread.
```

<a id="sym-912816"></a>

## FTextureShareObjectProxy::BeginSession_GameThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 118 · prototype

```
void FTextureShareObjectProxy::BeginSession_GameThread(const FTextureShareObject & In)
```

[Разбор связанной реализации](symbols-0913.md#sym-912779)

<a id="sym-912817"></a>

## FTextureShareObjectProxy::EndSession_GameThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 119 · prototype

```
void FTextureShareObjectProxy::EndSession_GameThread(const FTextureShareObject & In)
```

[Разбор связанной реализации](symbols-0913.md#sym-912781)

<a id="sym-912818"></a>

## FTextureShareObjectProxy::UpdateProxy_GameThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 120 · prototype

```
void FTextureShareObjectProxy::UpdateProxy_GameThread(const FTextureShareObject & In)
```

[Разбор связанной реализации](symbols-0913.md#sym-912783)

<a id="sym-912819"></a>

## FTextureShareObjectProxy::OnTextureSharePreBeginFrameSync_GameThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Object/TextureShareObjectProxy.h, строка 124 · prototype

```
void FTextureShareObjectProxy::OnTextureSharePreBeginFrameSync_GameThread(const FTextureShareObject & In)
```

[Разбор связанной реализации](symbols-0913.md#sym-912785)

Комментарий исходника

```
Called from the FTextureShareObject::BeginFrameSync().
```

<a id="sym-912820"></a>

## FTextureShareResource::FTextureShareResource

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.cpp, строка 20 · function

```
FTextureShareResource::FTextureShareResource(const TSharedRef<ITextureShareCoreObject,ESPMode::ThreadSafe> & InCoreObject,const FTextureShareCoreResourceDesc & InResourceDesc,const FTextureShareResourceSettings & InResourceSettings)
```

AST · строки 20–28

```
21 Инициализирует — : CoreObject(InCoreObject) , ResourceDesc(InResourceDesc) , ResourceSettings(InResourceSettings)
25 Записывает в bSRGB значение InResourceSettings.bShouldUseSRGB
27 Записывает в bGreyScaleFormat значение false
```

<a id="sym-912821"></a>

## FTextureShareResource::~FTextureShareResource

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.cpp, строка 30 · function

```
FTextureShareResource::~FTextureShareResource()
```

AST · строки 30–31

```
31 Пустое тело функции.
```

<a id="sym-912822"></a>

## FTextureShareResource::GetCoreObjectName

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.cpp, строка 33 · function

```
const FString & FTextureShareResource::GetCoreObjectName() const
```

Возвращает результат CoreObject->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 33–36

```
35 Возвращает CoreObject->GetName()
```

<a id="sym-912823"></a>

## FCachedSharedResource::FCachedSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.cpp, строка 41 · prototype

```
FCachedSharedResource::FCachedSharedResource()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-912824"></a>

## FCachedSharedResource::FCachedSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.cpp, строка 42 · function

```
FCachedSharedResource::FCachedSharedResource(const void * InNativeResourcePtr,const uint32 InGPUIndex,const FTextureRHIRef & InTextureRHI)
```

AST · строки 42–44

```
43 Инициализирует — : NativeResourcePtr(InNativeResourcePtr), TextureRHI(InTextureRHI), GPUIndex(InGPUIndex)
44 Пустое тело функции.
```

<a id="sym-912825"></a>

## FTextureShareResource::HandleFrameBegin_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.cpp, строка 102 · function

```
void FTextureShareResource::HandleFrameBegin_RenderThread()
```

AST · строки 102–108

```
104 Перебор — for (FCachedSharedResource& ResourceIt : CachedSharedResources)
106   Записывает в ResourceIt.bUnused значение true
```

<a id="sym-912826"></a>

## FTextureShareResource::HandleFrameEnd_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.cpp, строка 110 · function

```
void FTextureShareResource::HandleFrameEnd_RenderThread()
```

AST · строки 110–121

```
112 Цикл — for (int32 Index = 0; Index < CachedSharedResources.Num(); ++Index)
114   Если (CachedSharedResources[Index].bUnused)
116     Вызывает CachedSharedResources.RemoveAtSwap(Index, EAllowShrinking::No)
118     Операция — Index--
```

<a id="sym-912827"></a>

## FTextureShareResource::RegisterResourceHandle_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.cpp, строка 124 · function

```
bool FTextureShareResource::RegisterResourceHandle_RenderThread(FRHICommandListImmediate & RHICmdList,const FTextureShareCoreResourceRequest & InResourceRequest)
```

AST · строки 124–144

```
126 Выбор ветви — switch (CoreObject->GetObjectDesc_RenderThread().ProcessDesc.DeviceType)
128   Ветка ETextureShareDeviceType::D3D11
129     Возвращает D3D11RegisterResourceHandle_RenderThread(RHICmdList, InResourceRequest)
131   Ветка ETextureShareDeviceType::D3D12
132     Возвращает D3D12RegisterResourceHandle_RenderThread(RHICmdList, InResourceRequest)
134   Ветка препроцессора — #if TEXTURESHARE_VULKAN
135     Ветка ETextureShareDeviceType::Vulkan
136       Возвращает VulkanRegisterResourceHandle_RenderThread(RHICmdList, InResourceRequest)
139   Ветка default
140     Выходит из ближайшего цикла или switch — break;
143 Возвращает false
```

<a id="sym-912828"></a>

## FTextureShareResource::ReleaseTextureShareHandle_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.cpp, строка 146 · function

```
bool FTextureShareResource::ReleaseTextureShareHandle_RenderThread()
```

AST · строки 146–166

```
148 Выбор ветви — switch (CoreObject->GetObjectDesc_RenderThread().ProcessDesc.DeviceType)
150   Ветка ETextureShareDeviceType::D3D11
151     Возвращает D3D11ReleaseTextureShareHandle_RenderThread()
153   Ветка ETextureShareDeviceType::D3D12
154     Возвращает D3D12ReleaseTextureShareHandle_RenderThread()
156   Ветка препроцессора — #if TEXTURESHARE_VULKAN
157     Ветка ETextureShareDeviceType::Vulkan
158       Возвращает VulkanReleaseTextureShareHandle_RenderThread()
161   Ветка default
162     Выходит из ближайшего цикла или switch — break;
165 Возвращает false
```

<a id="sym-912829"></a>

## FTextureShareResource::InitRHI

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.cpp, строка 169 · function

```
void FTextureShareResource::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 169–184

```
171 Объявляет — FTextureRHIRef NewTextureRHI;
172 Выбор ветви — switch (CoreObject->GetObjectDesc_RenderThread().ProcessDesc.DeviceType)
174   Ветка ETextureShareDeviceType::D3D12
175     Вызывает InitDynamicRHI_D3D12(RHICmdList, NewTextureRHI)
176     Выходит из ближайшего цикла или switch — break;
178   Ветка default
179     Вызывает InitDynamicRHI_Default(RHICmdList, NewTextureRHI)
180     Выходит из ближайшего цикла или switch — break;
181 Операция — ;
183 Записывает в TextureRHI значение (FTextureRHIRef&)NewTextureRHI
```

<a id="sym-912830"></a>

## FTextureShareResource::InitDynamicRHI_Default

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.cpp, строка 186 · function

```
void FTextureShareResource::InitDynamicRHI_Default(FRHICommandListBase & RHICmdList,FTextureRHIRef & OutTextureRHI)
```

AST · строки 186–205

```
188 Объявляет — FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("TextureShareResource"), GetSizeX(), GetSizeY(), ResourceSettings.Format) .SetClearValue(FClearValueBinding::Black) .SetFlags(ETextureCreateFlags::ResolveTargetable | ETextureCreateFlags::Shared);
194 Если (bSRGB)
196   Вызывает Desc.AddFlags(ETextureCreateFlags::SRGB)
199 Если (CoreObject->GetObjectDesc_RenderThread().ProcessDesc.DeviceType == ETextureShareDeviceType::Vulkan)
201   Вызывает Desc.AddFlags(ETextureCreateFlags::External)
204 Записывает в OutTextureRHI значение RHICmdList.CreateTexture(Desc)
```

<a id="sym-912831"></a>

## FTextureShareExternalTextureRHI::FTextureShareExternalTextureRHI

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.h, строка 21 · function

```
FTextureShareExternalTextureRHI::FTextureShareExternalTextureRHI(const FTextureRHIRef InTextureRHI,const FTextureShareCoreResourceHandle * InResourceHandle,const uint32 InGPUIndex=0)
```

AST · строки 21–23

```
22 Инициализирует — : TextureRHI(InTextureRHI), ResourceHandle(InResourceHandle), GPUIndex(InGPUIndex)
23 Пустое тело функции.
```

<a id="sym-912832"></a>

## FTextureShareResource::FTextureShareResource

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.h, строка 37 · prototype

```
FTextureShareResource::FTextureShareResource(const TSharedRef<ITextureShareCoreObject,ESPMode::ThreadSafe> & InCoreObject,const FTextureShareCoreResourceDesc & InResourceDesc,const FTextureShareResourceSettings & InResourceSettings)
```

[Разбор связанной реализации](symbols-0913.md#sym-912820)

<a id="sym-912833"></a>

## FTextureShareResource::~FTextureShareResource

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.h, строка 38 · prototype

```
FTextureShareResource::~FTextureShareResource()
```

[Разбор связанной реализации](symbols-0913.md#sym-912821)

<a id="sym-912834"></a>

## FTextureShareResource::GetResourceDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.h, строка 41 · function

```
const FTextureShareCoreResourceDesc & FTextureShareResource::GetResourceDesc() const
```

Границы Ctags · строки 41–44

```
43 Возвращает ResourceDesc
```

<a id="sym-912835"></a>

## FTextureShareResource::GetResourceSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.h, строка 46 · function

```
const FTextureShareResourceSettings & FTextureShareResource::GetResourceSettings() const
```

Границы Ctags · строки 46–49

```
48 Возвращает ResourceSettings
```

<a id="sym-912836"></a>

## FTextureShareResource::GetResourceTextureRHI

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.h, строка 51 · function

```
const FTextureRHIRef & FTextureShareResource::GetResourceTextureRHI() const
```

Границы Ctags · строки 51–54

```
53 Возвращает (const FTextureRHIRef&)TextureRHI
```

<a id="sym-912837"></a>

## FTextureShareResource::GetCoreObjectName

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.h, строка 56 · prototype

```
const FString & FTextureShareResource::GetCoreObjectName() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912822)

<a id="sym-912838"></a>

## FTextureShareResource::RegisterResourceHandle_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.h, строка 58 · prototype

```
bool FTextureShareResource::RegisterResourceHandle_RenderThread(FRHICommandListImmediate & RHICmdList,const FTextureShareCoreResourceRequest & InResourceRequest)
```

[Разбор связанной реализации](symbols-0913.md#sym-912827)

<a id="sym-912839"></a>

## FTextureShareResource::ReleaseTextureShareHandle_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.h, строка 59 · prototype

```
bool FTextureShareResource::ReleaseTextureShareHandle_RenderThread()
```

[Разбор связанной реализации](symbols-0913.md#sym-912828)

<a id="sym-912840"></a>

## FTextureShareResource::HandleFrameBegin_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.h, строка 64 · prototype

```
void FTextureShareResource::HandleFrameBegin_RenderThread()
```

[Разбор связанной реализации](symbols-0913.md#sym-912825)

Комментарий исходника

```
[experimental]
Mark all resources in cache as unused. Later, when the resources are used within the frame, this flag is cleared.
```

<a id="sym-912841"></a>

## FTextureShareResource::HandleFrameEnd_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.h, строка 69 · prototype

```
void FTextureShareResource::HandleFrameEnd_RenderThread()
```

[Разбор связанной реализации](symbols-0913.md#sym-912826)

Комментарий исходника

```
[experimental]
Release all unused resources from cache.
```

<a id="sym-912842"></a>

## FTextureShareResource::InitRHI

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.h, строка 72 · prototype

```
void FTextureShareResource::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0913.md#sym-912829)

<a id="sym-912843"></a>

## FTextureShareResource::GetSizeX

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.h, строка 75 · function

```
uint32 FTextureShareResource::GetSizeX() const
```

AST · строки 75–78

```
77 Возвращает ResourceSettings.Size.X
```

<a id="sym-912844"></a>

## FTextureShareResource::GetSizeY

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.h, строка 81 · function

```
uint32 FTextureShareResource::GetSizeY() const
```

AST · строки 81–84

```
83 Возвращает ResourceSettings.Size.Y
```

<a id="sym-912845"></a>

## FTextureShareResource::GetFriendlyName

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.h, строка 86 · function

```
FString FTextureShareResource::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "TextureShareResource". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает TEXT("TextureShareResource")
```

<a id="sym-912846"></a>

## FTextureShareResource::InitDynamicRHI_Default

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.h, строка 92 · prototype

```
void FTextureShareResource::InitDynamicRHI_Default(FRHICommandListBase & RHICmdList,FTextureRHIRef & OutTextureRHI)
```

[Разбор связанной реализации](symbols-0913.md#sym-912830)

<a id="sym-912847"></a>

## FTextureShareResource::InitDynamicRHI_D3D12

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.h, строка 93 · prototype

```
void FTextureShareResource::InitDynamicRHI_D3D12(FRHICommandListBase & RHICmdList,FTextureRHIRef & OutTextureRHI)
```

[Разбор связанной реализации](symbols-0913.md#sym-912886)

<a id="sym-912848"></a>

## FTextureShareResource::D3D11RegisterResourceHandle_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.h, строка 95 · prototype

```
bool FTextureShareResource::D3D11RegisterResourceHandle_RenderThread(FRHICommandListImmediate & RHICmdList,const FTextureShareCoreResourceRequest & InResourceRequest)
```

[Разбор связанной реализации](symbols-0913.md#sym-912882)

<a id="sym-912849"></a>

## FTextureShareResource::D3D11ReleaseTextureShareHandle_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.h, строка 96 · prototype

```
bool FTextureShareResource::D3D11ReleaseTextureShareHandle_RenderThread()
```

[Разбор связанной реализации](symbols-0913.md#sym-912883)

<a id="sym-912850"></a>

## FTextureShareResource::D3D12RegisterResourceHandle_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.h, строка 98 · prototype

```
bool FTextureShareResource::D3D12RegisterResourceHandle_RenderThread(FRHICommandListImmediate & RHICmdList,const FTextureShareCoreResourceRequest & InResourceRequest)
```

[Разбор связанной реализации](symbols-0913.md#sym-912887)

<a id="sym-912851"></a>

## FTextureShareResource::D3D12ReleaseTextureShareHandle_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.h, строка 99 · prototype

```
bool FTextureShareResource::D3D12ReleaseTextureShareHandle_RenderThread()
```

[Разбор связанной реализации](symbols-0913.md#sym-912888)

<a id="sym-912852"></a>

## FTextureShareResource::VulkanRegisterResourceHandle_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.h, строка 103 · prototype

```
bool FTextureShareResource::VulkanRegisterResourceHandle_RenderThread(FRHICommandListImmediate & RHICmdList,const FTextureShareCoreResourceRequest & InResourceRequest)
```

[Разбор связанной реализации](symbols-0913.md#sym-912891)

<a id="sym-912853"></a>

## FTextureShareResource::VulkanReleaseTextureShareHandle_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource.h, строка 104 · prototype

```
bool FTextureShareResource::VulkanReleaseTextureShareHandle_RenderThread()
```

[Разбор связанной реализации](symbols-0913.md#sym-912892)

<a id="sym-912854"></a>

## UE::TextureShare::PixelFormats::GetPixelFormatFromDXGI

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourceSettings.cpp, строка 14 · function

```
bool UE::TextureShare::PixelFormats::GetPixelFormatFromDXGI(const DXGI_FORMAT InFormat,EPixelFormat & OutPixelFormat)
```

AST · строки 14–32

```
16 Если (InFormat != DXGI_FORMAT_UNKNOWN)
18   Цикл — for (uint32 PixelFormat = 0; PixelFormat < EPixelFormat::PF_MAX; ++PixelFormat)
20     Если (GPixelFormats[PixelFormat].Supported && GPixelFormats[PixelFormat].PlatformFormat == InFormat)
24       Записывает в OutPixelFormat значение (EPixelFormat)PixelFormat
26       Возвращает true
31 Возвращает false
```

<a id="sym-912855"></a>

## UE::TextureShare::PixelFormats::FDXGIFormatMap::FindSharedPixelFormat

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourceSettings.cpp, строка 41 · function

```
EPixelFormat UE::TextureShare::PixelFormats::FDXGIFormatMap::FindSharedPixelFormat() const
```

AST · строки 41–64

```
43 Объявляет — EPixelFormat PixelFormat;
45 Если (GetPixelFormatFromDXGI(UnormFormat, PixelFormat))
47   Возвращает PixelFormat
50 Если (GetPixelFormatFromDXGI(TypelessFormat, PixelFormat))
52   Возвращает PixelFormat
55 Перебор — for (const DXGI_FORMAT& FormatIt : FullyTypedFormats)
57   Если (GetPixelFormatFromDXGI(FormatIt, PixelFormat))
59     Возвращает PixelFormat
63 Возвращает PF_Unknown
```

<a id="sym-912856"></a>

## UE::TextureShare::PixelFormats::FindDXGIFormatMap

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourceSettings.cpp, строка 175 · function

```
const FDXGIFormatMap * UE::TextureShare::PixelFormats::FindDXGIFormatMap(const DXGI_FORMAT InFormat)
```

AST · строки 175–188

```
177 Если (InFormat != DXGI_FORMAT_UNKNOWN)
179   Возвращает DXGIFormatGroups.FindByPredicate([InFormat](const FDXGIFormatMap& In) { return In.TypelessFormat == InFormat || In.UnormFormat == InFormat || (In.FullyTypedFormats.Find(InFormat) != INDEX_NONE); })
187 Возвращает nullptr
```

<a id="sym-912857"></a>

## UE::TextureShare::PixelFormats::FindDXGIFormatMap::__anon9b90b93b0102

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourceSettings.cpp, строка 180 · function

```
UE::TextureShare::PixelFormats::FindDXGIFormatMap::__anon9b90b93b0102(const FDXGIFormatMap& In)
```

Лямбда AST · строки 180–184

```
179 Захват лямбды — [InFormat]
181 Возвращает In.TypelessFormat == InFormat || In.UnormFormat == InFormat || (In.FullyTypedFormats.Find(InFormat) != INDEX_NONE)
```

<a id="sym-912858"></a>

## UE::TextureShare::PixelFormats::FTextureSharePixelFormats::FTextureSharePixelFormats

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourceSettings.cpp, строка 196 · function

```
UE::TextureShare::PixelFormats::FTextureSharePixelFormats::FTextureSharePixelFormats()
```

AST · строки 196–212

```
198 Вызывает DXGIFormatsMap.AddZeroed(DXGI_FORMAT_MAX)
200 Цикл — for (int32 DXGIFormatIndex = 0; DXGIFormatIndex < DXGI_FORMAT_MAX; ++DXGIFormatIndex)
202   Объявляет — DXGI_FORMAT DXGIFormatIt = (DXGI_FORMAT)DXGIFormatIndex;
203   Если (const FDXGIFormatMap* DXGIFormatMap = FindDXGIFormatMap(DXGIFormatIt))
205     Записывает в DXGIFormatsMap[DXGIFormatIndex] значение DXGIFormatMap->FindSharedPixelFormat()
207   Иначе
209     Записывает в DXGIFormatsMap[DXGIFormatIndex] значение PF_Unknown
```

<a id="sym-912859"></a>

## UE::TextureShare::PixelFormats::FTextureSharePixelFormats::~FTextureSharePixelFormats

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourceSettings.cpp, строка 214 · prototype

```
UE::TextureShare::PixelFormats::FTextureSharePixelFormats::~FTextureSharePixelFormats()
```

Явное объявление · строки 214–214

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-912860"></a>

## UE::TextureShare::PixelFormats::FTextureSharePixelFormats::GetSharedPixelFormatFromDXGI

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourceSettings.cpp, строка 216 · function

```
EPixelFormat UE::TextureShare::PixelFormats::FTextureSharePixelFormats::GetSharedPixelFormatFromDXGI(const DXGI_FORMAT InDXGIFormat)
```

AST · строки 216–226

```
218 Если (InDXGIFormat != DXGI_FORMAT_UNKNOWN)
220   Объявляет — static FTextureSharePixelFormats TextureSharePixelFormats;
222   Возвращает TextureSharePixelFormats.FindPixelFormat(InDXGIFormat)
225 Возвращает PF_Unknown
```

<a id="sym-912861"></a>

## UE::TextureShare::PixelFormats::FTextureSharePixelFormats::FindPixelFormat

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourceSettings.cpp, строка 229 · function

```
EPixelFormat UE::TextureShare::PixelFormats::FTextureSharePixelFormats::FindPixelFormat(const DXGI_FORMAT InDXGIFormat) const
```

AST · строки 229–237

```
231 Если ((int32)(InDXGIFormat) >= 0 && (int32)(InDXGIFormat) < DXGIFormatsMap.Num())
233   Возвращает DXGIFormatsMap[(int32)(InDXGIFormat)]
236 Возвращает PF_Unknown
```

<a id="sym-912862"></a>

## FTextureShareResourceSettings::FTextureShareResourceSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourceSettings.cpp, строка 248 · function

```
FTextureShareResourceSettings::FTextureShareResourceSettings(const FTextureShareCoreResourceRequest & InResourceRequest,FRHITexture * InTexture)
```

AST · строки 248–337

```
250 Вызывает check(InTexture)
255 Записывает в Size значение InResourceRequest.Size
257 Если (Size.GetMin() < 1)
260   Объявляет — const FIntVector InSizeXYZ(InTexture->GetSizeXYZ());
261   Записывает в Size значение FIntPoint(InSizeXYZ.X, InSizeXYZ.Y)
266 Если (InResourceRequest.Gamma > 0)
268   Операция — new(&ColorDesc)FTextureShareColorDesc(InResourceRequest.Gamma)
274 Записывает в Format значение InResourceRequest.PixelFormat
276 Если (Format == EPixelFormat::PF_Unknown)
279   Записывает в Format значение FTextureSharePixelFormats::GetSharedPixelFormatFromDXGI(InResourceRequest.Format)
282 Если (Format == EPixelFormat::PF_Unknown)
285   Записывает в Format значение InTexture->GetFormat()
291 Выбор ветви — switch (Format)
293   Ветка PF_A2B10G10R10
294   Ветка PF_R8G8B8A8
295   Ветка PF_A8R8G8B8
296   Ветка PF_B8G8R8A8
297   Ветка PF_FloatRGBA
299     Выходит из ближайшего цикла или switch — break;
302   Ветка PF_A16B16G16R16
303   Ветка PF_R16G16B16A16_UNORM
304   Ветка PF_R16G16B16A16_SNORM
305   Ветка PF_R16G16B16A16_UINT
306   Ветка PF_R16G16B16A16_SINT
307   Ветка PF_G16R16
308   Ветка PF_G16R16F
309   Ветка PF_G16R16F_FILTER
310   Ветка PF_G16R16_SNORM
311   Ветка PF_R16G16_UINT
312   Ветка PF_R16_UINT
313   Ветка PF_R16_SINT
314   Ветка PF_G16
316     Записывает в Format значение PF_A16B16G16R16
317     Выходит из ближайшего цикла или switch — break;
319   Ветка default
324     Записывает в Format значение EPixelFormat::PF_A32B32G32R32F
325     Выходит из ближайшего цикла или switch — break;
329 Объявляет — const uint32 InNumMips = InTexture->GetNumMips();
330 Если (InResourceRequest.NumMips > 1 && InNumMips > 1)
332   Записывает в NumMips значение FMath::Min(InNumMips, InResourceRequest.NumMips)
336 Записывает в bShouldUseSRGB значение EnumHasAnyFlags(InTexture->GetFlags(), TexCreate_SRGB)
```

<a id="sym-912863"></a>

## FTextureShareResourceSettings::Equals

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourceSettings.cpp, строка 339 · function

```
bool FTextureShareResourceSettings::Equals(const FTextureShareResourceSettings & In) const
```

AST · строки 339–346

```
341 Возвращает Size == In.Size && Format == In.Format && NumMips == In.NumMips && bShouldUseSRGB == In.bShouldUseSRGB && ColorDesc == In.ColorDesc
```

<a id="sym-912864"></a>

## FTextureShareResourceSettings::FTextureShareResourceSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourceSettings.h, строка 17 · prototype

```
FTextureShareResourceSettings::FTextureShareResourceSettings()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-912865"></a>

## FTextureShareResourceSettings::FTextureShareResourceSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourceSettings.h, строка 18 · prototype

```
FTextureShareResourceSettings::FTextureShareResourceSettings(const FTextureShareCoreResourceRequest & InResourceRequest,FRHITexture * InTexture)
```

[Разбор связанной реализации](symbols-0913.md#sym-912862)

<a id="sym-912866"></a>

## FTextureShareResourceSettings::Initialize

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourceSettings.h, строка 21 · prototype

```
bool FTextureShareResourceSettings::Initialize(const FTextureShareCoreResourceRequest & InResourceRequest)
```

Комментарий исходника

```
Initialize the resource based on the request information.
```

<a id="sym-912867"></a>

## FTextureShareResourceSettings::Equals

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourceSettings.h, строка 24 · prototype

```
bool FTextureShareResourceSettings::Equals(const FTextureShareResourceSettings & In) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912863)

Комментарий исходника

```
Return true if the settings are equal and this resource can be reused.
```

<a id="sym-912868"></a>

## UE::TextureShare::ResourceUtils::GetTextureRect

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourceUtils.cpp, строка 28 · function

```
FIntRect UE::TextureShare::ResourceUtils::GetTextureRect(FRHITexture * InTexture,const FIntRect * InRect=nullptr)
```

AST · строки 28–42

```
31 Объявляет — FIntRect OutRect(FIntPoint(EForceInit::ForceInitToZero), InTexture->GetDesc().Extent);
32 Если (InRect)
34   Записывает в OutRect.Max.X значение FMath::Clamp(InRect->Max.X, 0, OutRect.Max.X)
35   Записывает в OutRect.Max.Y значение FMath::Clamp(InRect->Max.Y, 0, OutRect.Max.Y)
37   Записывает в OutRect.Min.X значение FMath::Clamp(InRect->Min.X, 0, OutRect.Max.X)
38   Записывает в OutRect.Min.Y значение FMath::Clamp(InRect->Min.Y, 0, OutRect.Max.X)
41 Возвращает OutRect
```

<a id="sym-912869"></a>

## UE::TextureShare::ResourceUtils::ShouldUseResampleShader

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourceUtils.cpp, строка 52 · function

```
bool UE::TextureShare::ResourceUtils::ShouldUseResampleShader(FRHITexture * SrcTexture,FRHITexture * DestTexture,const FTextureShareColorDesc & SrcTextureColorDesc,const FTextureShareColorDesc & DestTextureColorDesc,const FIntRect & SrcTextureRect,const FIntRect & DestTextureRect)
```

AST · строки 52–82

```
61 Если (SrcTextureRect.Size() != DestTextureRect.Size())
63   Возвращает true
67 Объявляет — const EPixelFormat InSrcFormat = SrcTexture->GetFormat();
68 Объявляет — const EPixelFormat InDestFormat = DestTexture->GetFormat();
69 Если (InSrcFormat != InDestFormat)
71   Возвращает true
76 Если (SrcTextureColorDesc.ShouldConvertGamma(DestTextureColorDesc))
78   Возвращает true
81 Возвращает false
```

<a id="sym-912870"></a>

## UE::TextureShare::ResourceUtils::GetRenderTargetPoolResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourceUtils.cpp, строка 92 · function

```
FRHITexture * UE::TextureShare::ResourceUtils::GetRenderTargetPoolResource_RenderThread(FRHICommandListImmediate & RHICmdList,TArray<TRefCountPtr<IPooledRenderTarget>> & InOutPoolResources,const FIntPoint & InSize,const EPixelFormat InFormat,const bool bIsRTT)
```

AST · строки 92–123

```
99 Объявляет — const ETextureCreateFlags TargetableFlags = bIsRTT ? TexCreate_RenderTargetable : TexCreate_ShaderResource;
100 Объявляет — const FPooledRenderTargetDesc NewResourceDesc = FPooledRenderTargetDesc::Create2DDesc( InSize, InFormat, FClearValueBinding::None, TexCreate_None, TargetableFlags, false);
107 Объявляет — TRefCountPtr<IPooledRenderTarget> RenderTargetPoolResource;
108 Вызывает GRenderTargetPool.FindFreeElement(RHICmdList, NewResourceDesc, RenderTargetPoolResource, TEXT("TextureShare_ResampleTexture"))
110 Если (RenderTargetPoolResource.IsValid())
112   Если (FRHITexture* RHITexture = RenderTargetPoolResource->GetRHI())
116     Вызывает InOutPoolResources.Add(RenderTargetPoolResource)
118     Возвращает RHITexture
122 Возвращает nullptr
```

<a id="sym-912871"></a>

## UE::TextureShare::ResourceUtils::FTextureShareScreenResamplePS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourceUtils.cpp, строка 140 · prototype

```
UE::TextureShare::ResourceUtils::FTextureShareScreenResamplePS::DECLARE_GLOBAL_SHADER(FTextureShareScreenResamplePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-912872"></a>

## UE::TextureShare::ResourceUtils::FTextureShareScreenResamplePS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourceUtils.cpp, строка 141 · prototype

```
UE::TextureShare::ResourceUtils::FTextureShareScreenResamplePS::SHADER_USE_PARAMETER_STRUCT(FTextureShareScreenResamplePS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-912873"></a>

## FTextureShareResourceUtils::ResampleCopyTexture_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourceUtils.cpp, строка 149 · function

```
bool FTextureShareResourceUtils::ResampleCopyTexture_RenderThread(FRHICommandListImmediate & RHICmdList,FRHITexture * SrcTexture,FRHITexture * DestTexture,const FTextureShareColorDesc & SrcTextureColorDesc,const FTextureShareColorDesc & DestTextureColorDesc,const FIntRect * SrcTextureRect,const FIntRect * DestTextureRect)
```

AST · строки 149–232

```
158 Объявляет — using namespace UE::TextureShare::ResourceUtils;
160 Если (SrcTexture == DestTexture || !SrcTexture || !DestTexture)
162   Возвращает false
165 Объявляет — const FIntRect SrcRect = GetTextureRect(SrcTexture, SrcTextureRect);
166 Объявляет — const FIntRect DestRect = GetTextureRect(DestTexture, DestTextureRect);
172 Объявляет — float SimpleGammaConversionValue = 1.f;
173 Если (SrcTextureColorDesc.ShouldConvertGamma(DestTextureColorDesc))
175   Записывает в SimpleGammaConversionValue значение SrcTextureColorDesc.CustomGamma / DestTextureColorDesc.CustomGamma
179 Объявляет — FRHIRenderPassInfo RPInfo(DestTexture, ERenderTargetActions::Load_Store);
180 Вызывает RHICmdList.Transition(FRHITransitionInfo(DestTexture, ERHIAccess::Unknown, ERHIAccess::RTV))
181 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("TextureShare_ResampleTexture"))
183 Объявляет — const FIntPoint SrcTextureSize = SrcTexture->GetDesc().Extent;
184 Объявляет — const FIntPoint DestTextureSize = DestTexture->GetDesc().Extent;
186 Вызывает RHICmdList.SetViewport(0.f, 0.f, 0.0f, DestTextureSize.X, DestTextureSize.Y, 1.0f)
188 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
189 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
190 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
191 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
192 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
194 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
195 Объявляет — TShaderMapRef<FScreenVS> VertexShader(ShaderMap);
196 Объявляет — TShaderMapRef<FTextureShareScreenResamplePS> PixelShader(ShaderMap);
198 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
199 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
200 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
201 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
203 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
205 Объявляет — FScreenResamplePSParameters PSParameters;
207 Записывает в PSParameters.InTexture значение SrcTexture
208 Записывает в PSParameters.InTextureSampler значение (SrcRect.Size() == DestRect.Size()) ? TStaticSamplerState<SF_Point>::GetRHI() : TStaticSamplerState<SF_Bilinear>::GetRHI()
212 Записывает в PSParameters.GammaModifier значение SimpleGammaConversionValue
214 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PSParameters)
218 Вызывает UE::Renderer::PostProcess::DrawRectangle( RHICmdList, VertexShader, DestRect.Min.X, DestRect.Min.Y, DestRect.Size().X, DestRect.Size().Y, SrcRect.Min.X, SrcRect.Min.Y, SrcRect.Size().X, SrcRect.Size().Y, DestTextureSize, SrcTextureSize )
228 Вызывает RHICmdList.EndRenderPass()
229 Вызывает RHICmdList.Transition(FRHITransitionInfo(DestTexture, ERHIAccess::Unknown, ERHIAccess::SRVMask))
231 Возвращает true
```

<a id="sym-912874"></a>

## FTextureShareResourceUtils::DirectCopyTexture_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourceUtils.cpp, строка 234 · function

```
bool FTextureShareResourceUtils::DirectCopyTexture_RenderThread(FRHICommandListImmediate & RHICmdList,FRHITexture * SrcTexture,FRHITexture * DestTexture,const FIntRect * SrcTextureRect,const FIntRect * DestTextureRect)
```

AST · строки 234–271

```
241 Объявляет — using namespace UE::TextureShare::ResourceUtils;
243 Если (SrcTexture == DestTexture || !SrcTexture || !DestTexture)
245   Возвращает false
248 Объявляет — const FIntRect SrcRect = GetTextureRect(SrcTexture, SrcTextureRect);
249 Объявляет — const FIntRect DestRect = GetTextureRect(DestTexture, DestTextureRect);
251 Объявляет — const FIntPoint InRectSize = SrcRect.Size();
253 Объявляет — FRHICopyTextureInfo Params = {};
254 Записывает в Params.Size значение FIntVector(InRectSize.X, InRectSize.Y, 0)
255 Записывает в Params.SourcePosition значение FIntVector(SrcRect.Min.X, SrcRect.Min.Y, 0)
256 Записывает в Params.DestPosition значение FIntVector(DestRect.Min.X, DestRect.Min.Y, 0)
258 Вызывает RHICmdList.Transition({ FRHITransitionInfo(SrcTexture, ERHIAccess::RTV, ERHIAccess::CopySrc), FRHITransitionInfo(DestTexture, ERHIAccess::Unknown, ERHIAccess::CopyDest), })
263 Вызывает RHICmdList.CopyTexture(SrcTexture, DestTexture, Params)
265 Вызывает RHICmdList.Transition({ FRHITransitionInfo(SrcTexture, ERHIAccess::CopySrc, ERHIAccess::SRVMask), FRHITransitionInfo(DestTexture, ERHIAccess::CopyDest, ERHIAccess::SRVMask), })
270 Возвращает true
```

<a id="sym-912875"></a>

## FTextureShareResourceUtils::WriteToShareTexture_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourceUtils.cpp, строка 273 · function

```
bool FTextureShareResourceUtils::WriteToShareTexture_RenderThread(FRHICommandListImmediate & RHICmdList,TArray<TRefCountPtr<IPooledRenderTarget>> & InOutPoolResources,FRHITexture * SrcTexture,FRHITexture * DestSharedTexture,const FTextureShareColorDesc & SrcColorDesc,const FTextureShareColorDesc & DestColorDesc,const FIntRect * SrcTextureRectPtr)
```

AST · строки 273–315

```
282 Объявляет — using namespace UE::TextureShare::ResourceUtils;
284 Если (SrcTexture == DestSharedTexture || !SrcTexture || !DestSharedTexture)
286   Возвращает false
289 Объявляет — const FIntRect SrcRect = GetTextureRect(SrcTexture, SrcTextureRectPtr);
290 Объявляет — const FIntRect DestRect = GetTextureRect(DestSharedTexture);
291 Если (ShouldUseResampleShader(SrcTexture, DestSharedTexture, SrcColorDesc, DestColorDesc, SrcRect, DestRect))
293   Объявляет — const EPixelFormat DestFormat = DestSharedTexture->GetFormat();
294   Если (FRHITexture* TemporaryRTT = GetRenderTargetPoolResource_RenderThread( RHICmdList,InOutPoolResources, DestRect.Size(), DestFormat, true))
298     Вызывает SCOPE_CYCLE_COUNTER(STAT_TextureShare_ResampleTempRTT)
299     Вызывает ResampleCopyTexture_RenderThread(RHICmdList, SrcTexture, TemporaryRTT, SrcColorDesc, DestColorDesc, &SrcRect, nullptr)
302     Вызывает SCOPE_CYCLE_COUNTER(STAT_TextureShare_CopyShared)
303     Вызывает DirectCopyTexture_RenderThread(RHICmdList, TemporaryRTT, DestSharedTexture, nullptr, &DestRect)
305     Возвращает true
309   Возвращает false
313 Вызывает SCOPE_CYCLE_COUNTER(STAT_TextureShare_CopyShared)
314 Возвращает DirectCopyTexture_RenderThread(RHICmdList, SrcTexture, DestSharedTexture, &SrcRect, &DestRect)
```

<a id="sym-912876"></a>

## FTextureShareResourceUtils::ReadFromShareTexture_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourceUtils.cpp, строка 317 · function

```
bool FTextureShareResourceUtils::ReadFromShareTexture_RenderThread(FRHICommandListImmediate & RHICmdList,TArray<TRefCountPtr<IPooledRenderTarget>> & InOutPoolResources,FRHITexture * SrcSharedTexture,FRHITexture * DestTexture,const FTextureShareColorDesc & SrcColorDesc,const FTextureShareColorDesc & DestColorDesc,const FIntRect * DestTextureRectPtr)
```

AST · строки 317–376

```
326 Объявляет — using namespace UE::TextureShare::ResourceUtils;
328 Если (SrcSharedTexture == DestTexture || !SrcSharedTexture || !DestTexture)
330   Возвращает false
333 Объявляет — const FIntRect SrcRect = GetTextureRect(SrcSharedTexture);
334 Объявляет — const FIntRect DestRect = GetTextureRect(DestTexture, DestTextureRectPtr);
335 Если (ShouldUseResampleShader(SrcSharedTexture, DestTexture, SrcColorDesc, DestColorDesc, SrcRect, DestRect))
337   Объявляет — const EPixelFormat SrcFormat = SrcSharedTexture->GetFormat();
338   Объявляет — const EPixelFormat DestFormat = DestTexture->GetFormat();
341   Если (FRHITexture* SrcTextureSRV = GetRenderTargetPoolResource_RenderThread(RHICmdList, InOutPoolResources, SrcRect.Size(), SrcFormat, false))
344     Вызывает SCOPE_CYCLE_COUNTER(STAT_TextureShare_CopyShared)
345     Вызывает DirectCopyTexture_RenderThread(RHICmdList, SrcSharedTexture, SrcTextureSRV, &SrcRect, nullptr)
348     Объявляет — const bool bDestTextureRenderTargetable = EnumHasAnyFlags(DestTexture->GetDesc().Flags, TexCreate_RenderTargetable);
349     Если (bDestTextureRenderTargetable)
352       Вызывает SCOPE_CYCLE_COUNTER(STAT_TextureShare_ResampleTempRTT)
353       Вызывает ResampleCopyTexture_RenderThread(RHICmdList, SrcTextureSRV, DestTexture, SrcColorDesc, DestColorDesc, nullptr, &DestRect)
355       Возвращает true
359     Если (FRHITexture* TemporaryRTT = GetRenderTargetPoolResource_RenderThread(RHICmdList, InOutPoolResources, DestRect.Size(), DestFormat, true))
362       Вызывает SCOPE_CYCLE_COUNTER(STAT_TextureShare_ResampleTempRTT)
363       Вызывает ResampleCopyTexture_RenderThread(RHICmdList, SrcTextureSRV, TemporaryRTT, SrcColorDesc, DestColorDesc, nullptr, nullptr)
366       Вызывает DirectCopyTexture_RenderThread(RHICmdList, TemporaryRTT, DestTexture, nullptr, &DestRect)
368       Возвращает true
374 Вызывает SCOPE_CYCLE_COUNTER(STAT_TextureShare_CopyShared)
375 Возвращает DirectCopyTexture_RenderThread(RHICmdList, SrcSharedTexture, DestTexture, &SrcRect, &DestRect)
```

<a id="sym-912877"></a>

## FTextureShareResourceUtils::WriteToShareTexture_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourceUtils.h, строка 31 · prototype

```
bool FTextureShareResourceUtils::WriteToShareTexture_RenderThread(FRHICommandListImmediate & RHICmdList,TArray<TRefCountPtr<IPooledRenderTarget>> & InOutPoolResources,FRHITexture * SrcTexture,FRHITexture * DestSharedTexture,const FTextureShareColorDesc & SrcColorDesc,const FTextureShareColorDesc & DestColorDesc,const FIntRect * SrcTextureRectPtr=nullptr)
```

[Разбор связанной реализации](symbols-0913.md#sym-912875)

Комментарий исходника

```
Read the shared resoure to the texture.
@param InOutPoolResources - All temporarily created resources will be added to this array.
@param SrcTexture         - Src texture
@param DestSharedTexture  - Dest texture (shared resource)
@param SrcColorDesc       - Source texture color information (gamma, etc)
@param DestColorDesc      - Dest texture color information (gamma, etc)
@param SrcTextureRectPtr  - Src texture region (nullptr if the whole texture is used)

@return - true if any RHI command has been used.
```

<a id="sym-912878"></a>

## FTextureShareResourceUtils::ReadFromShareTexture_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourceUtils.h, строка 50 · prototype

```
bool FTextureShareResourceUtils::ReadFromShareTexture_RenderThread(FRHICommandListImmediate & RHICmdList,TArray<TRefCountPtr<IPooledRenderTarget>> & InOutPoolResources,FRHITexture * SrcSharedTexture,FRHITexture * DestTexture,const FTextureShareColorDesc & SrcColorDesc,const FTextureShareColorDesc & DestColorDesc,const FIntRect * DestTextureRectPtr=nullptr)
```

[Разбор связанной реализации](symbols-0913.md#sym-912876)

Комментарий исходника

```
Write the shared resource to the texture
@param InOutPoolResources - All temporarily created resources will be added to this array.
@param SrcSharedTexture   - Src texture
@param DestTexture  - Dest texture (shared resource)
@param SrcColorDesc       - Source texture color information (gamma, etc)
@param DestColorDesc      - Dest texture color information (gamma, etc)
@param DestTextureRectPtr - Src texture region (nullptr if the whole texture is used)

@return - true if any RHI command has been used.
```

<a id="sym-912879"></a>

## FTextureShareResourceUtils::DirectCopyTexture_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourceUtils.h, строка 68 · prototype

```
bool FTextureShareResourceUtils::DirectCopyTexture_RenderThread(FRHICommandListImmediate & RHICmdList,FRHITexture * SrcTexture,FRHITexture * DestTexture,const FIntRect * SrcTextureRect,const FIntRect * DestTextureRect)
```

[Разбор связанной реализации](symbols-0913.md#sym-912874)

Комментарий исходника

```
Copying a texture region.
@param SrcTexture      - Src texture
@param DestTexture     - Dest texture
@param SrcTextureRect  - Src texture region
@param DestTextureRect - Dest texture region

@return - true if RHI commands were used to copy the texture.
```

<a id="sym-912880"></a>

## FTextureShareResourceUtils::ResampleCopyTexture_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourceUtils.h, строка 87 · prototype

```
bool FTextureShareResourceUtils::ResampleCopyTexture_RenderThread(FRHICommandListImmediate & RHICmdList,FRHITexture * SrcTexture,FRHITexture * DestTexture,const FTextureShareColorDesc & SrcTextureColorDesc,const FTextureShareColorDesc & DestTextureColorDesc,const FIntRect * SrcTextureRect,const FIntRect * DestTextureRect)
```

[Разбор связанной реализации](symbols-0913.md#sym-912873)

Комментарий исходника

```
Copies src-texture to dest-texture with changes in size, texture format and color.

@param SrcTexture           - Src texture
@param DestTexture          - Dest texture
@param SrcTextureColorDesc  - Source texture color information (gamme, etc)
@param DestTextureColorDesc - Dest texture color information (gamme, etc)
@param SrcTextureRect       - Src texture region
@param DestTextureRect      - Dest texture region

@return - true if RHI commands were used to copy the texture.
```

<a id="sym-912881"></a>

## UE::TextureShare::Resource_D3D11::GetD3D11ResourcesCache

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource_D3D11.cpp, строка 15 · function

```
TSharedPtr<ITextureShareCoreD3D11ResourcesCache,ESPMode::ThreadSafe> UE::TextureShare::Resource_D3D11::GetD3D11ResourcesCache()
```

AST · строки 15–20

```
17 Объявляет — static ITextureShareCoreAPI& TextureShareCoreAPI = ITextureShareCore::Get().GetTextureShareCoreAPI();
19 Возвращает TextureShareCoreAPI.GetD3D11ResourcesCache()
```

<a id="sym-912882"></a>

## FTextureShareResource::D3D11RegisterResourceHandle_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource_D3D11.cpp, строка 27 · function

```
bool FTextureShareResource::D3D11RegisterResourceHandle_RenderThread(FRHICommandListImmediate & RHICmdList,const FTextureShareCoreResourceRequest & InResourceRequest)
```

AST · строки 27–52

```
29 Если (IsRHID3D11() && TextureRHI.IsValid())
31   Объявляет — TSharedPtr<ITextureShareCoreD3D11ResourcesCache, ESPMode::ThreadSafe> D3D11ResourcesCache = GetD3D11ResourcesCache();
32   Если (D3D11ResourcesCache.IsValid())
34     Объявляет — ID3D11DynamicRHI* D3D11RHI = GetID3D11DynamicRHI();
35     Объявляет — ID3D11Device* D3D11DevicePtr = D3D11RHI->RHIGetDevice();
36     Объявляет — ID3D11Texture2D* D3D11ResourcePtr = (ID3D11Texture2D*)D3D11RHI->RHIGetResource(TextureRHI);
38     Если (D3D11DevicePtr && D3D11ResourcePtr)
40       Объявляет — FTextureShareCoreResourceHandle ResourceHandle;
41       Если (D3D11ResourcesCache->CreateSharedResource(CoreObject->GetObjectDesc_RenderThread(), D3D11DevicePtr, D3D11ResourcePtr, ResourceDesc, ResourceHandle))
43         Вызывает CoreObject->GetProxyData_RenderThread().ResourceHandles.Add(ResourceHandle)
45         Возвращает true
51 Возвращает false
```

<a id="sym-912883"></a>

## FTextureShareResource::D3D11ReleaseTextureShareHandle_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource_D3D11.cpp, строка 54 · function

```
bool FTextureShareResource::D3D11ReleaseTextureShareHandle_RenderThread()
```

AST · строки 54–70

```
56 Если (IsRHID3D11() && TextureRHI.IsValid())
58   Объявляет — ID3D11DynamicRHI* D3D11RHI = GetID3D11DynamicRHI();
59   Если (ID3D11Texture2D* D3D11ResourcePtr = (ID3D11Texture2D*)D3D11RHI->RHIGetResource(TextureRHI))
61     Объявляет — TSharedPtr<ITextureShareCoreD3D11ResourcesCache, ESPMode::ThreadSafe> D3D11ResourcesCache = GetD3D11ResourcesCache();
62     Если (D3D11ResourcesCache.IsValid())
64       Возвращает D3D11ResourcesCache->RemoveSharedResource(CoreObject->GetObjectDesc_RenderThread(), D3D11ResourcePtr)
69 Возвращает false
```

<a id="sym-912884"></a>

## UE::TextureShare::Resource_D3D12::FindSharedResourceDXGIFormat

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource_D3D12.cpp, строка 18 · function

```
DXGI_FORMAT UE::TextureShare::Resource_D3D12::FindSharedResourceDXGIFormat(DXGI_FORMAT InFormat,bool bSRGB)
```

AST · строки 18–69

```
20 Если (bSRGB)
22   Выбор ветви — switch (InFormat)
24     Ветка DXGI_FORMAT_B8G8R8X8_TYPELESS
24       Возвращает DXGI_FORMAT_B8G8R8X8_UNORM_SRGB
25     Ветка DXGI_FORMAT_B8G8R8A8_TYPELESS
25       Возвращает DXGI_FORMAT_B8G8R8A8_UNORM_SRGB
26     Ветка DXGI_FORMAT_R8G8B8A8_TYPELESS
26       Возвращает DXGI_FORMAT_R8G8B8A8_UNORM_SRGB
27     Ветка DXGI_FORMAT_BC1_TYPELESS
27       Возвращает DXGI_FORMAT_BC1_UNORM_SRGB
28     Ветка DXGI_FORMAT_BC2_TYPELESS
28       Возвращает DXGI_FORMAT_BC2_UNORM_SRGB
29     Ветка DXGI_FORMAT_BC3_TYPELESS
29       Возвращает DXGI_FORMAT_BC3_UNORM_SRGB
30     Ветка DXGI_FORMAT_BC7_TYPELESS
30       Возвращает DXGI_FORMAT_BC7_UNORM_SRGB
31   Операция — ;
33 Иначе
35   Выбор ветви — switch (InFormat)
37     Ветка DXGI_FORMAT_B8G8R8X8_TYPELESS
37       Возвращает DXGI_FORMAT_B8G8R8X8_UNORM
38     Ветка DXGI_FORMAT_B8G8R8A8_TYPELESS
38       Возвращает DXGI_FORMAT_B8G8R8A8_UNORM
39     Ветка DXGI_FORMAT_R8G8B8A8_TYPELESS
39       Возвращает DXGI_FORMAT_R8G8B8A8_UNORM
40     Ветка DXGI_FORMAT_BC1_TYPELESS
40       Возвращает DXGI_FORMAT_BC1_UNORM
41     Ветка DXGI_FORMAT_BC2_TYPELESS
41       Возвращает DXGI_FORMAT_BC2_UNORM
42     Ветка DXGI_FORMAT_BC3_TYPELESS
42       Возвращает DXGI_FORMAT_BC3_UNORM
43     Ветка DXGI_FORMAT_BC7_TYPELESS
43       Возвращает DXGI_FORMAT_BC7_UNORM
44   Операция — ;
46 Выбор ветви — switch (InFormat)
48   Ветка DXGI_FORMAT_R32G32B32A32_TYPELESS
48     Возвращает DXGI_FORMAT_R32G32B32A32_UINT
49   Ветка DXGI_FORMAT_R32G32B32_TYPELESS
49     Возвращает DXGI_FORMAT_R32G32B32_UINT
50   Ветка DXGI_FORMAT_R16G16B16A16_TYPELESS
50     Возвращает DXGI_FORMAT_R16G16B16A16_UNORM
51   Ветка DXGI_FORMAT_R32G32_TYPELESS
51     Возвращает DXGI_FORMAT_R32G32_UINT
52   Ветка DXGI_FORMAT_R10G10B10A2_TYPELESS
52     Возвращает DXGI_FORMAT_R10G10B10A2_UNORM
53   Ветка DXGI_FORMAT_R16G16_TYPELESS
53     Возвращает DXGI_FORMAT_R16G16_UNORM
54   Ветка DXGI_FORMAT_R8G8_TYPELESS
54     Возвращает DXGI_FORMAT_R8G8_UNORM
55   Ветка DXGI_FORMAT_R8_TYPELESS
55     Возвращает DXGI_FORMAT_R8_UNORM
57   Ветка DXGI_FORMAT_BC4_TYPELESS
57     Возвращает DXGI_FORMAT_BC4_UNORM
58   Ветка DXGI_FORMAT_BC5_TYPELESS
58     Возвращает DXGI_FORMAT_BC5_UNORM
62   Ветка DXGI_FORMAT_R24G8_TYPELESS
62     Возвращает DXGI_FORMAT_R24_UNORM_X8_TYPELESS
63   Ветка DXGI_FORMAT_R32_TYPELESS
63     Возвращает DXGI_FORMAT_R32_FLOAT
64   Ветка DXGI_FORMAT_R16_TYPELESS
64     Возвращает DXGI_FORMAT_R16_UNORM
66   Ветка DXGI_FORMAT_R32G8X24_TYPELESS
66     Возвращает DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS
68 Возвращает InFormat
```

<a id="sym-912885"></a>

## UE::TextureShare::Resource_D3D12::GetD3D12ResourcesCache

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource_D3D12.cpp, строка 71 · function

```
TSharedPtr<ITextureShareCoreD3D12ResourcesCache,ESPMode::ThreadSafe> UE::TextureShare::Resource_D3D12::GetD3D12ResourcesCache()
```

AST · строки 71–76

```
73 Объявляет — static ITextureShareCoreAPI& TextureShareCoreAPI = ITextureShareCore::Get().GetTextureShareCoreAPI();
75 Возвращает TextureShareCoreAPI.GetD3D12ResourcesCache()
```

<a id="sym-912886"></a>

## FTextureShareResource::InitDynamicRHI_D3D12

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource_D3D12.cpp, строка 84 · function

```
void FTextureShareResource::InitDynamicRHI_D3D12(FRHICommandListBase & RHICmdList,FTextureRHIRef & OutTextureRHI)
```

AST · строки 84–113

```
86 Выбор ветви — switch (ResourceDesc.ResourceType)
88   Ветка ETextureShareResourceType::CrossAdapter
91     Объявляет — TSharedPtr<ITextureShareCoreD3D12ResourcesCache, ESPMode::ThreadSafe> D3D12ResourcesCache = GetD3D12ResourcesCache();
92     Если (D3D12ResourcesCache.IsValid())
94       Если (ID3D12Device* D3D12DevicePtr = GetID3D12DynamicRHI()->RHIGetDevice_NoMGPU())
96         Объявляет — const DXGI_FORMAT PlatformResourceFormat = FindSharedResourceDXGIFormat((DXGI_FORMAT)GPixelFormats[ResourceSettings.Format].PlatformFormat, ResourceSettings.bShouldUseSRGB);
97         Объявляет — FTextureShareCoreResourceHandle ResourceHandle;
98         Если (ID3D12Resource* D3D12CrossAdapterResource = D3D12ResourcesCache->CreateCrossAdapterResource(CoreObject->GetObjectDesc_RenderThread(), D3D12DevicePtr, GetSizeX(), GetSizeY(), PlatformResourceFormat, ResourceDesc, ResourceHandle))
100           Записывает в OutTextureRHI значение GetID3D12DynamicRHI()->RHICreateTexture2DFromResource(ResourceSettings.Format, TexCreate_None, FClearValueBinding::None, D3D12CrossAdapterResource)
102           Завершает вызов без значения
107     Выходит из ближайшего цикла или switch — break;
109   Ветка default
110     Вызывает InitDynamicRHI_Default(RHICmdList, OutTextureRHI)
111     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-912887"></a>

## FTextureShareResource::D3D12RegisterResourceHandle_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource_D3D12.cpp, строка 115 · function

```
bool FTextureShareResource::D3D12RegisterResourceHandle_RenderThread(FRHICommandListImmediate & RHICmdList,const FTextureShareCoreResourceRequest & InResourceRequest)
```

AST · строки 115–161

```
117 Если (IsRHID3D12() && TextureRHI.IsValid())
119   Объявляет — ID3D12DynamicRHI* D3D12RHI = GetID3D12DynamicRHI();
120   Объявляет — ID3D12Device* D3D12DevicePtr = D3D12RHI->RHIGetDevice_NoMGPU();
121   Объявляет — ID3D12Resource* D3D12ResourcePtr = (ID3D12Resource*)D3D12RHI->RHIGetResource(TextureRHI);
123   Если (D3D12DevicePtr && D3D12ResourcePtr)
125     Объявляет — TSharedPtr<ITextureShareCoreD3D12ResourcesCache, ESPMode::ThreadSafe> D3D12ResourcesCache = GetD3D12ResourcesCache();
126     Если (D3D12ResourcesCache.IsValid())
128       Объявляет — bool bResourceHandleValid = false;
129       Объявляет — FTextureShareCoreResourceHandle ResourceHandle;
130       Выбор ветви — switch (ResourceDesc.ResourceType)
132         Ветка ETextureShareResourceType::CrossAdapter
134           Объявляет — const DXGI_FORMAT PlatformResourceFormat = FindSharedResourceDXGIFormat((DXGI_FORMAT)GPixelFormats[ResourceSettings.Format].PlatformFormat, ResourceSettings.bShouldUseSRGB);
135           Записывает в bResourceHandleValid значение D3D12ResourcesCache->CreateCrossAdapterResource(CoreObject->GetObjectDesc_RenderThread(), D3D12DevicePtr, GetSizeX(), GetSizeY(), PlatformResourceFormat, ResourceDesc, ResourceHandle) != nullptr
136           Выходит из ближайшего цикла или switch — break;
139         Ветка ETextureShareResourceType::Default
141           Объявляет — const uint32 GPUIndex = InResourceRequest.GPUIndex;
142           Записывает в bResourceHandleValid значение D3D12ResourcesCache->CreateSharedResource(CoreObject->GetObjectDesc_RenderThread(), D3D12DevicePtr, D3D12ResourcePtr, GPUIndex, ResourceDesc, ResourceHandle)
143           Выходит из ближайшего цикла или switch — break;
146         Ветка default
147           Выходит из ближайшего цикла или switch — break;
150       Если (bResourceHandleValid)
152         Вызывает CoreObject->GetProxyData_RenderThread().ResourceHandles.Add(ResourceHandle)
154         Возвращает true
160 Возвращает false
```

<a id="sym-912888"></a>

## FTextureShareResource::D3D12ReleaseTextureShareHandle_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource_D3D12.cpp, строка 163 · function

```
bool FTextureShareResource::D3D12ReleaseTextureShareHandle_RenderThread()
```

AST · строки 163–182

```
165 Если (IsRHID3D12() && TextureRHI.IsValid())
167   Объявляет — ID3D12DynamicRHI* D3D12RHI = GetID3D12DynamicRHI();
168   Объявляет — ID3D12Device* D3D12DevicePtr = D3D12RHI->RHIGetDevice_NoMGPU();
169   Объявляет — ID3D12Resource* D3D12ResourcePtr = (ID3D12Resource*)D3D12RHI->RHIGetResource(TextureRHI);
171   Если (D3D12DevicePtr && D3D12ResourcePtr)
173     Объявляет — TSharedPtr<ITextureShareCoreD3D12ResourcesCache, ESPMode::ThreadSafe> D3D12ResourcesCache = GetD3D12ResourcesCache();
174     Если (D3D12ResourcesCache.IsValid())
176       Возвращает D3D12ResourcesCache->RemoveSharedResource(CoreObject->GetObjectDesc_RenderThread(), D3D12ResourcePtr)
181 Возвращает false
```

<a id="sym-912889"></a>

## UE::TextureShare::Resource_Vulkan::GetVulkanResourcesCache

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource_Vulkan.cpp, строка 20 · function

```
TSharedPtr<ITextureShareCoreVulkanResourcesCache,ESPMode::ThreadSafe> UE::TextureShare::Resource_Vulkan::GetVulkanResourcesCache()
```

AST · строки 20–25

```
22 Объявляет — static ITextureShareCoreAPI& TextureShareCoreAPI = ITextureShareCore::Get().GetTextureShareCoreAPI();
24 Возвращает TextureShareCoreAPI.GetVulkanResourcesCache()
```

<a id="sym-912890"></a>

## UE::TextureShare::Resource_Vulkan::GetDeviceVulkanContext

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource_Vulkan.cpp, строка 27 · function

```
FTextureShareDeviceVulkanContext UE::TextureShare::Resource_Vulkan::GetDeviceVulkanContext()
```

AST · строки 27–35

```
29 Если (FVulkanDynamicRHI* DynamicRHI = static_cast<FVulkanDynamicRHI*>(GDynamicRHI->GetNonValidationRHI()))
31   Возвращает FTextureShareDeviceVulkanContext(DynamicRHI->GetInstance(), DynamicRHI->GetDevice()->GetPhysicalHandle(), DynamicRHI->GetDevice()->GetInstanceHandle())
34 Возвращает FTextureShareDeviceVulkanContext()
```

<a id="sym-912891"></a>

## FTextureShareResource::VulkanRegisterResourceHandle_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource_Vulkan.cpp, строка 42 · function

```
bool FTextureShareResource::VulkanRegisterResourceHandle_RenderThread(FRHICommandListImmediate & RHICmdList,const FTextureShareCoreResourceRequest & InResourceRequest)
```

AST · строки 42–69

```
44 Если (TextureRHI.IsValid())
46   Объявляет — TSharedPtr<ITextureShareCoreVulkanResourcesCache, ESPMode::ThreadSafe> VulkanResourcesCache = GetVulkanResourcesCache();
47   Если (VulkanResourcesCache.IsValid())
49     Объявляет — FTextureShareDeviceVulkanContext DeviceVulkanContext = GetDeviceVulkanContext();
50     Если (DeviceVulkanContext.IsValid())
52       Если (FVulkanTexture2D* VulkanTexturePtr = static_cast<FVulkanTexture2D*>(TextureRHI.GetReference()))
54         Объявляет — const FTextureShareDeviceVulkanResource VulkanResource(VulkanTexturePtr->Surface.GetAllocationHandle(), VulkanTexturePtr->Surface.GetAllocationOffset());
56         Объявляет — FTextureShareCoreResourceHandle ResourceHandle;
57         Если (VulkanResourcesCache->CreateSharedResource(CoreObject->GetObjectDesc_RenderThread(), DeviceVulkanContext, VulkanResource, ResourceDesc, ResourceHandle))
59           Вызывает CoreObject->GetProxyData_RenderThread().ResourceHandles.Add(ResourceHandle)
61           Возвращает true
68 Возвращает false
```

<a id="sym-912892"></a>

## FTextureShareResource::VulkanReleaseTextureShareHandle_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResource_Vulkan.cpp, строка 71 · function

```
bool FTextureShareResource::VulkanReleaseTextureShareHandle_RenderThread()
```

AST · строки 71–92

```
73 Если (TextureRHI.IsValid())
75   Объявляет — TSharedPtr<ITextureShareCoreVulkanResourcesCache, ESPMode::ThreadSafe> VulkanResourcesCache = GetVulkanResourcesCache();
76   Если (VulkanResourcesCache.IsValid())
78     Объявляет — FTextureShareDeviceVulkanContext DeviceVulkanContext = GetDeviceVulkanContext();
79     Если (DeviceVulkanContext.IsValid())
81       Если (FVulkanTexture2D* VulkanTexturePtr = static_cast<FVulkanTexture2D*>(TextureRHI.GetReference()))
83         Объявляет — const FTextureShareDeviceVulkanResource VulkanResource(VulkanTexturePtr->Surface.GetAllocationHandle(), VulkanTexturePtr->Surface.GetAllocationOffset());
85         Возвращает VulkanResourcesCache->RemoveSharedResource(CoreObject->GetObjectDesc_RenderThread(), DeviceVulkanContext, VulkanResource)
91 Возвращает false
```

<a id="sym-912893"></a>

## FTextureShareResourcesPool::FTextureShareResourcesPool

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesPool.cpp, строка 13 · function

```
FTextureShareResourcesPool::FTextureShareResourcesPool()
```

AST · строки 13–14

```
14 Пустое тело функции.
```

<a id="sym-912894"></a>

## FTextureShareResourcesPool::~FTextureShareResourcesPool

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesPool.cpp, строка 16 · function

```
FTextureShareResourcesPool::~FTextureShareResourcesPool()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает Release()
```

<a id="sym-912895"></a>

## FTextureShareResourcesPool::GetSharedResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesPool.cpp, строка 22 · function

```
FTextureShareResource * FTextureShareResourcesPool::GetSharedResource_RenderThread(FRHICommandListImmediate & RHICmdList,const TSharedRef<ITextureShareCoreObject,ESPMode::ThreadSafe> & InCoreObject,FRHITexture * InSrcTexture,const FTextureShareCoreResourceRequest & InResourceRequest)
```

AST · строки 22–47

```
24 Вызывает check(IsInRenderingThread())
25 Вызывает check(InSrcTexture)
27 Объявляет — const FTextureShareCoreResourceDesc& InResourceDesc = InResourceRequest.ResourceDesc;
28 Объявляет — const FTextureShareResourceSettings InResourceSettings(InResourceRequest, InSrcTexture);
31 Объявляет — FTextureShareResource* SharedResource = FindExistTextureShareResource_RenderThread(InResourceDesc);
33 Если (SharedResource)
35   Если (SharedResource->GetResourceSettings().Equals(InResourceSettings))
38     Возвращает SharedResource
42   Вызывает ReleaseTextureShareResource_RenderThread(SharedResource)
46 Возвращает CreateTextureShareResource_RenderThread(InCoreObject, InResourceDesc, InResourceSettings)
```

<a id="sym-912896"></a>

## FTextureShareResourcesPool::CreateTextureShareResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesPool.cpp, строка 49 · function

```
FTextureShareResource * FTextureShareResourcesPool::CreateTextureShareResource_RenderThread(const TSharedRef<ITextureShareCoreObject,ESPMode::ThreadSafe> & InCoreObject,const FTextureShareCoreResourceDesc & InResourceDesc,const FTextureShareResourceSettings & InResourceSettings)
```

AST · строки 49–60

```
51 Если (FTextureShareResource* NewResource = new FTextureShareResource(InCoreObject, InResourceDesc, InResourceSettings))
53   Вызывает TextureResources.Add(NewResource)
54   Вызывает NewResource->InitResource(FRHICommandListImmediate::Get())
56   Возвращает NewResource
59 Возвращает nullptr
```

<a id="sym-912897"></a>

## FTextureShareResourcesPool::FindExistTextureShareResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesPool.cpp, строка 62 · function

```
FTextureShareResource * FTextureShareResourcesPool::FindExistTextureShareResource_RenderThread(const FTextureShareCoreResourceDesc & InResourceDesc) const
```

AST · строки 62–69

```
64 Объявляет — FTextureShareResource* const* Result = TextureResources.FindByPredicate([InResourceDesc](const FTextureShareResource* It) { return It && It->GetResourceDesc().EqualsFunc(InResourceDesc); });
68 Возвращает Result ? *Result : nullptr
```

<a id="sym-912898"></a>

## FTextureShareResourcesPool::FindExistTextureShareResource_RenderThread::__anonea801f170102

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesPool.cpp, строка 64 · function

```
FTextureShareResourcesPool::FindExistTextureShareResource_RenderThread::__anonea801f170102(const FTextureShareResource* It)
```

Лямбда AST · строки 64–66

```
64 Захват лямбды — [InResourceDesc]
65 Возвращает It && It->GetResourceDesc().EqualsFunc(InResourceDesc)
```

<a id="sym-912899"></a>

## FTextureShareResourcesPool::ReleaseTextureShareResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesPool.cpp, строка 71 · function

```
void FTextureShareResourcesPool::ReleaseTextureShareResource_RenderThread(FTextureShareResource * & InOutResource)
```

AST · строки 71–87

```
73 Если (InOutResource)
75   Объявляет — int32 ResourceIndex = INDEX_NONE;
76   Если (TextureResources.Find(InOutResource, ResourceIndex))
78     Вызывает TextureResources.RemoveAt(ResourceIndex)
81   Вызывает InOutResource->ReleaseTextureShareHandle_RenderThread()
82   Вызывает InOutResource->ReleaseResource()
84   Операция — delete InOutResource
85   Записывает в InOutResource значение nullptr
```

<a id="sym-912900"></a>

## FTextureShareResourcesPool::Release

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesPool.cpp, строка 89 · function

```
void FTextureShareResourcesPool::Release()
```

AST · строки 89–106

```
91 Вызывает ENQUEUE_RENDER_COMMAND(TextureShare_ResourcesPool)( [ReleasedResources = MoveTempIfPossible(TextureResources)](FRHICommandListImmediate& RHICmdList) { for (FTextureShareResource* ResourceIt : ReleasedResources) { if (ResourceIt) { ResourceIt->ReleaseTextureShareHandle_RenderThread(); ResourceIt->ReleaseResource(); delete ResourceIt; } } })
105 Вызывает TextureResources.Empty()
```

<a id="sym-912901"></a>

## FTextureShareResourcesPool::Release::__anonea801f170202

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesPool.cpp, строка 93 · function

```
FTextureShareResourcesPool::Release::__anonea801f170202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 93–103

```
92 Захват лямбды — [ReleasedResources = MoveTempIfPossible(TextureResources)]
94 Перебор — for (FTextureShareResource* ResourceIt : ReleasedResources)
96   Если (ResourceIt)
98     Вызывает ResourceIt->ReleaseTextureShareHandle_RenderThread()
99     Вызывает ResourceIt->ReleaseResource()
100     Операция — delete ResourceIt
```

<a id="sym-912902"></a>

## FTextureShareResourcesPool::FTextureShareResourcesPool

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesPool.h, строка 17 · prototype

```
FTextureShareResourcesPool::FTextureShareResourcesPool()
```

[Разбор связанной реализации](symbols-0913.md#sym-912893)

<a id="sym-912903"></a>

## FTextureShareResourcesPool::~FTextureShareResourcesPool

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesPool.h, строка 18 · prototype

```
FTextureShareResourcesPool::~FTextureShareResourcesPool()
```

[Разбор связанной реализации](symbols-0913.md#sym-912894)

<a id="sym-912904"></a>

## FTextureShareResourcesPool::Release

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesPool.h, строка 20 · prototype

```
void FTextureShareResourcesPool::Release()
```

[Разбор связанной реализации](symbols-0913.md#sym-912900)

<a id="sym-912905"></a>

## FTextureShareResourcesPool::GetSharedResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesPool.h, строка 23 · prototype

```
FTextureShareResource * FTextureShareResourcesPool::GetSharedResource_RenderThread(FRHICommandListImmediate & RHICmdList,const TSharedRef<ITextureShareCoreObject,ESPMode::ThreadSafe> & InCoreObject,FRHITexture * InSrcTexture,const FTextureShareCoreResourceRequest & InResourceRequest)
```

[Разбор связанной реализации](symbols-0913.md#sym-912895)

<a id="sym-912906"></a>

## FTextureShareResourcesPool::IsRHICommandsListChanged_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesPool.h, строка 25 · function

```
bool FTextureShareResourcesPool::IsRHICommandsListChanged_RenderThread() const
```

AST · строки 25–29

```
27 Вызывает check(IsInRenderingThread())
28 Возвращает bIsRHICommandsListChanged
```

<a id="sym-912907"></a>

## FTextureShareResourcesPool::ClearFlagRHICommandsListChanged_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesPool.h, строка 31 · function

```
void FTextureShareResourcesPool::ClearFlagRHICommandsListChanged_RenderThread()
```

AST · строки 31–35

```
33 Вызывает check(IsInRenderingThread())
34 Записывает в bIsRHICommandsListChanged значение false
```

<a id="sym-912908"></a>

## FTextureShareResourcesPool::FindExistTextureShareResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesPool.h, строка 38 · prototype

```
FTextureShareResource * FTextureShareResourcesPool::FindExistTextureShareResource_RenderThread(const FTextureShareCoreResourceDesc & InResourceDesc) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912897)

<a id="sym-912909"></a>

## FTextureShareResourcesPool::CreateTextureShareResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesPool.h, строка 39 · prototype

```
FTextureShareResource * FTextureShareResourcesPool::CreateTextureShareResource_RenderThread(const TSharedRef<ITextureShareCoreObject,ESPMode::ThreadSafe> & InCoreObject,const FTextureShareCoreResourceDesc & InResourceDesc,const FTextureShareResourceSettings & InResourceSettings)
```

[Разбор связанной реализации](symbols-0913.md#sym-912896)

<a id="sym-912910"></a>

## FTextureShareResourcesPool::ReleaseTextureShareResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesPool.h, строка 40 · prototype

```
void FTextureShareResourcesPool::ReleaseTextureShareResource_RenderThread(FTextureShareResource * & InOutResource)
```

[Разбор связанной реализации](symbols-0913.md#sym-912899)

<a id="sym-912911"></a>

## FTextureShareResourcesProxy::FTextureShareResourcesProxy

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.cpp, строка 38 · function

```
FTextureShareResourcesProxy::FTextureShareResourcesProxy()
```

AST · строки 38–42

```
40 Записывает в SendResourcesPool значение MakeUnique<FTextureShareResourcesPool>()
41 Записывает в ReceiveResourcesPool значение MakeUnique<FTextureShareResourcesPool>()
```

<a id="sym-912912"></a>

## FTextureShareResourcesProxy::~FTextureShareResourcesProxy

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.cpp, строка 44 · function

```
FTextureShareResourcesProxy::~FTextureShareResourcesProxy()
```

AST · строки 44–45

```
45 Пустое тело функции.
```

<a id="sym-912913"></a>

## FTextureShareResourcesProxy::Empty

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.cpp, строка 48 · function

```
void FTextureShareResourcesProxy::Empty()
```

AST · строки 48–56

```
51 Вызывает ResourceCrossGPUTransferPreSyncData.Empty()
52 Вызывает ResourceCrossGPUTransferPostSyncData.Empty()
54 Вызывает RegisteredResources.Empty()
55 Вызывает ReceiveResourceData.Empty()
```

<a id="sym-912914"></a>

## FTextureShareResourcesProxy::RHIThreadFlush_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.cpp, строка 59 · function

```
void FTextureShareResourcesProxy::RHIThreadFlush_RenderThread(FRHICommandListImmediate & RHICmdList)
```

AST · строки 59–95

```
61 Вызывает check(IsInRenderingThread())
63 Объявляет — bool bRHIFlushRequired = false;
65 Если (SendResourcesPool.IsValid() && SendResourcesPool->IsRHICommandsListChanged_RenderThread())
67   Вызывает SendResourcesPool->ClearFlagRHICommandsListChanged_RenderThread()
68   Записывает в bRHIFlushRequired значение true
71 Если (ReceiveResourcesPool.IsValid() && ReceiveResourcesPool->IsRHICommandsListChanged_RenderThread())
73   Вызывает ReceiveResourcesPool->ClearFlagRHICommandsListChanged_RenderThread()
74   Записывает в bRHIFlushRequired значение true
77 Если (bRHIFlushRequired || bRHIThreadChanged || bForceRHIFlush || PooledTempRTTs.Num())
79   Вызывает UE_TS_LOG(LogTextureShareResource, Log, TEXT("RHIThreadFlush_RenderThread( %s%s%s%s)"), bRHIFlushRequired ? TEXT("bRHIFlushRequired ") : TEXT(""), bRHIThreadChanged ? TEXT("bRHIThreadChanged ") : TEXT(""), bForceRHIFlush ? TEXT("bForceRHIFlush ") : TEXT(""), PooledTempRTTs.Num() ? TEXT("PooledTempRTTs ") : TEXT("") )
86   Записывает в bRHIThreadChanged значение false
87   Записывает в bForceRHIFlush значение false
90   Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
93   Вызывает PooledTempRTTs.Empty()
```

<a id="sym-912915"></a>

## FTextureShareResourcesProxy::PushCrossGPUTransfer_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.cpp, строка 97 · function

```
void FTextureShareResourcesProxy::PushCrossGPUTransfer_RenderThread(const ECrossGPUTransferType InType,FTextureShareResource * InSharedResource,const int32 InSrcGPUIndex,const int32 InDstGPUIndex)
```

AST · строки 97–113

```
99 Если (InSharedResource && (InSrcGPUIndex >= 0 || InDstGPUIndex >= 0))
101   Выбор ветви — switch (InType)
103     Ветка ECrossGPUTransferType::BeforeSync
104       Вызывает ResourceCrossGPUTransferPreSyncData.AddUnique(FResourceCrossGPUTransferData(InSharedResource, InSrcGPUIndex, InDstGPUIndex))
105       Выходит из ближайшего цикла или switch — break;
106     Ветка ECrossGPUTransferType::AfterSync
107       Вызывает ResourceCrossGPUTransferPostSyncData.AddUnique(FResourceCrossGPUTransferData(InSharedResource, InSrcGPUIndex, InDstGPUIndex))
108       Выходит из ближайшего цикла или switch — break;
109     Ветка default
110       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-912916"></a>

## FTextureShareResourcesProxy::RunCrossGPUTransfer_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.cpp, строка 115 · function

```
void FTextureShareResourcesProxy::RunCrossGPUTransfer_RenderThread(const ECrossGPUTransferType InType,FRHICommandListImmediate & RHICmdList,const ETextureShareSyncStep InSyncStep)
```

AST · строки 115–130

```
117 Выбор ветви — switch (InType)
119   Ветка ECrossGPUTransferType::BeforeSync
120     Вызывает DoCrossGPUTransfers_RenderThread(RHICmdList, InSyncStep, ResourceCrossGPUTransferPreSyncData)
121     Выходит из ближайшего цикла или switch — break;
123   Ветка ECrossGPUTransferType::AfterSync
124     Вызывает DoCrossGPUTransfers_RenderThread(RHICmdList, InSyncStep, ResourceCrossGPUTransferPostSyncData)
125     Выходит из ближайшего цикла или switch — break;
127   Ветка default
128     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-912917"></a>

## FTextureShareResourcesProxy::DoCrossGPUTransfers_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.cpp, строка 132 · function

```
void FTextureShareResourcesProxy::DoCrossGPUTransfers_RenderThread(FRHICommandListImmediate & RHICmdList,const ETextureShareSyncStep InSyncStep,TArray<FResourceCrossGPUTransferData> & InOutData)
```

AST · строки 132–176

```
134 Вызывает check(IsInRenderingThread())
135 Объявляет — TArray<FResourceCrossGPUTransferData> DelayedData;
137 Ветка препроцессора — #if WITH_MGPU
139   Объявляет — TArray<FTransferResourceParams> TransferResources;
141   Перебор — for (const FResourceCrossGPUTransferData& CrossGPUDataIt : InOutData)
143     Если (CrossGPUDataIt.SharedResource && CrossGPUDataIt.SharedResource->IsInitialized())
145       Объявляет — const ETextureShareSyncStep ResourceSyncStep = CrossGPUDataIt.SharedResource->GetResourceDesc().SyncStep;
146       Если (ResourceSyncStep != ETextureShareSyncStep::Undefined && ResourceSyncStep > InSyncStep)
148         Вызывает DelayedData.Add(CrossGPUDataIt)
150       Иначе
152         Объявляет — const FRHIGPUMask SrcGPUMask = (CrossGPUDataIt.SrcGPUIndex > 0) ? FRHIGPUMask::FromIndex(CrossGPUDataIt.SrcGPUIndex) : FRHIGPUMask::GPU0();
153         Объявляет — const FRHIGPUMask DestGPUMask = (CrossGPUDataIt.DestGPUIndex > 0) ? FRHIGPUMask::FromIndex(CrossGPUDataIt.DestGPUIndex) : FRHIGPUMask::GPU0();
154         Если (SrcGPUMask != DestGPUMask)
157           Объявляет — const FIntRect TransferRect(FIntPoint(0, 0), FIntPoint(CrossGPUDataIt.SharedResource->GetSizeX(), CrossGPUDataIt.SharedResource->GetSizeY()));
158           Если (TransferRect.Width() > 0 && TransferRect.Height() > 0)
160             Вызывает TransferResources.Add(FTransferResourceParams(CrossGPUDataIt.SharedResource->GetTextureRHI(), TransferRect, SrcGPUMask.GetFirstIndex(), DestGPUMask.GetFirstIndex(), true, true))
167   Если (TransferResources.Num() > 0)
169     Вызывает RHICmdList.TransferResources(TransferResources)
174 Вызывает InOutData.Empty()
175 Вызывает InOutData.Append(DelayedData)
```

<a id="sym-912918"></a>

## FTextureShareResourcesProxy::PushReceiveResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.cpp, строка 178 · function

```
void FTextureShareResourcesProxy::PushReceiveResource_RenderThread(const FTextureShareCoreResourceRequest & InResourceRequest,FTextureShareResource * InSrcSharedResource,FRHITexture * InDestTexture,const FTextureShareColorDesc & InDestTextureColorDesc,const FIntRect * InDestTextureSubRect)
```

AST · строки 178–190

```
185 Если (InSrcSharedResource && InDestTexture)
187   Вызывает UE_TS_LOG(LogTextureShareResource, Log, TEXT("%s:PushReceiveResource_RenderThread(%s.%s)"), *InSrcSharedResource->GetCoreObjectName(), *InSrcSharedResource->GetResourceDesc().ViewDesc.Id, *InSrcSharedResource->GetResourceDesc().ResourceName)
188   Вызывает ReceiveResourceData.AddUnique(FReceiveResourceData(InResourceRequest, InSrcSharedResource, InDestTexture, InDestTextureColorDesc, InDestTextureSubRect))
```

<a id="sym-912919"></a>

## FTextureShareResourcesProxy::PushReceiveResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.cpp, строка 192 · function

```
void FTextureShareResourcesProxy::PushReceiveResource_RenderThread(const FTextureShareCoreResourceRequest & InResourceRequest,FTextureShareResource * InSrcSharedResource,FTextureRenderTargetResource * InDestRTT,const FTextureShareColorDesc & InDestRTTColorDesc,const FIntRect * InDestTextureSubRect)
```

AST · строки 192–204

```
199 Если (InSrcSharedResource && InDestRTT)
201   Вызывает UE_TS_LOG(LogTextureShareResource, Log, TEXT("%s:PushReceiveResource_RenderThread(%s.%s) [RTT]"), *InSrcSharedResource->GetCoreObjectName(), *InSrcSharedResource->GetResourceDesc().ViewDesc.Id, *InSrcSharedResource->GetResourceDesc().ResourceName)
202   Вызывает ReceiveResourceData.AddUnique(FReceiveResourceData(InResourceRequest, InSrcSharedResource, InDestRTT, InDestRTTColorDesc, InDestTextureSubRect))
```

<a id="sym-912920"></a>

## FTextureShareResourcesProxy::RunReceiveResources_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.cpp, строка 206 · function

```
void FTextureShareResourcesProxy::RunReceiveResources_RenderThread(FRHICommandListImmediate & RHICmdList,const ETextureShareSyncStep InSyncStep)
```

AST · строки 206–241

```
209 Объявляет — using namespace UE::TextureShareCore;
210 Вызывает UE_TS_LOG(LogTextureShareResource, Log, TEXT("RunReceiveResources_RenderThread(%s) %d"), GetTEXT(InSyncStep), ReceiveResourceData.Num())
213 Объявляет — TArray<FReceiveResourceData> DelayedData;
214 Перебор — for (FReceiveResourceData& ResourceDataIt : ReceiveResourceData)
216   Объявляет — const ETextureShareSyncStep ResourceSyncStep = ResourceDataIt.ResourceRequest.ResourceDesc.SyncStep;
217   Если (ResourceSyncStep != ETextureShareSyncStep::Undefined && ResourceSyncStep > InSyncStep)
219     Вызывает DelayedData.Add(ResourceDataIt)
221   Иначе
224     Объявляет — const FIntRect* DestTextureRect = ResourceDataIt.InDestTextureSubRect.IsEmpty() ? nullptr : &ResourceDataIt.InDestTextureSubRect;
226     Если (ResourceDataIt.DestTexture)
229       Вызывает ReadFromShareTexture_RenderThread(RHICmdList, ResourceDataIt.SrcSharedResource, ResourceDataIt.DestTexture, ResourceDataIt.DestColorDesc, DestTextureRect)
231     Иначе
231       Если (ResourceDataIt.DestRTT)
234         Вызывает ReadFromShareTexture_RenderThread(RHICmdList, ResourceDataIt.SrcSharedResource, ResourceDataIt.DestRTT->TextureRHI, ResourceDataIt.DestColorDesc, DestTextureRect)
239 Вызывает ReceiveResourceData.Empty()
240 Вызывает ReceiveResourceData.Append(DelayedData)
```

<a id="sym-912921"></a>

## FTextureShareResourcesProxy::PushRegisterResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.cpp, строка 243 · function

```
void FTextureShareResourcesProxy::PushRegisterResource_RenderThread(const FTextureShareCoreResourceRequest & InResourceRequest,FTextureShareResource * InSharedResource)
```

AST · строки 243–249

```
245 Если (InSharedResource)
247   Вызывает RegisteredResources.AddUnique(FRegisteredResourceData(InResourceRequest, InSharedResource))
```

<a id="sym-912922"></a>

## FTextureShareResourcesProxy::RunRegisterResourceHandles_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.cpp, строка 251 · function

```
void FTextureShareResourcesProxy::RunRegisterResourceHandles_RenderThread(FRHICommandListImmediate & RHICmdList)
```

AST · строки 251–262

```
253 Перебор — for (FRegisteredResourceData& ResourceIt : RegisteredResources)
255   Если (ResourceIt.SharedResource)
257     Вызывает ResourceIt.SharedResource->RegisterResourceHandle_RenderThread(RHICmdList, ResourceIt.ResourceRequest)
259 Операция — ;
261 Вызывает RegisteredResources.Empty()
```

<a id="sym-912923"></a>

## FTextureShareResourcesProxy::GetSharedTexture_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.cpp, строка 264 · function

```
FTextureShareResource * FTextureShareResourcesProxy::GetSharedTexture_RenderThread(FRHICommandListImmediate & RHICmdList,const TSharedRef<ITextureShareCoreObject,ESPMode::ThreadSafe> & InCoreObject,FRHITexture * InSrcTexture,const FTextureShareCoreResourceRequest & InResourceRequest)
```

AST · строки 264–285

```
266 Выбор ветви — switch (InResourceRequest.ResourceDesc.OperationType)
268   Ветка ETextureShareTextureOp::Read
269     Если (SendResourcesPool.IsValid())
271       Возвращает SendResourcesPool->GetSharedResource_RenderThread(RHICmdList, InCoreObject, InSrcTexture, InResourceRequest)
273     Выходит из ближайшего цикла или switch — break;
274   Ветка ETextureShareTextureOp::Write
275     Если (ReceiveResourcesPool.IsValid())
277       Возвращает ReceiveResourcesPool->GetSharedResource_RenderThread(RHICmdList, InCoreObject, InSrcTexture, InResourceRequest)
279     Выходит из ближайшего цикла или switch — break;
280   Ветка default
281     Выходит из ближайшего цикла или switch — break;
284 Возвращает nullptr
```

<a id="sym-912924"></a>

## FTextureShareResourcesProxy::WriteToShareTexture_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.cpp, строка 288 · function

```
bool FTextureShareResourcesProxy::WriteToShareTexture_RenderThread(FRHICommandListImmediate & RHICmdList,FRHITexture * InSrcTexture,const FTextureShareColorDesc & InSrcTextureColorDesc,const FIntRect * InSrcTextureRectPtr,FTextureShareResource * InDestSharedResource)
```

AST · строки 288–318

```
295 Если (InSrcTexture && InDestSharedResource)
297   Если (FRHITexture* DestSharedTexture = InDestSharedResource->GetResourceTextureRHI())
299     Вызывает UE_TS_LOG(LogTextureShareResource, Log, TEXT("%s:WriteToShareTexture_RenderThread(%s.%s)"), *InDestSharedResource->GetCoreObjectName(), *InDestSharedResource->GetResourceDesc().ViewDesc.Id, *InDestSharedResource->GetResourceDesc().ResourceName)
301     Если (FTextureShareResourceUtils::WriteToShareTexture_RenderThread( RHICmdList, PooledTempRTTs, InSrcTexture, DestSharedTexture, InSrcTextureColorDesc, InDestSharedResource->GetResourceSettings().ColorDesc, InSrcTextureRectPtr))
310       Записывает в bRHIThreadChanged значение true
312       Возвращает true
317 Возвращает false
```

<a id="sym-912925"></a>

## FTextureShareResourcesProxy::ReadFromShareTexture_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.cpp, строка 320 · function

```
bool FTextureShareResourcesProxy::ReadFromShareTexture_RenderThread(FRHICommandListImmediate & RHICmdList,FTextureShareResource * InSrcSharedResource,FRHITexture * InDestTexture,const FTextureShareColorDesc & InDestTextureColorDesc,const FIntRect * InDestTextureRectPtr)
```

AST · строки 320–350

```
327 Если (InSrcSharedResource && InDestTexture)
329   Если (FRHITexture* SrcSharedTexture = InSrcSharedResource->GetResourceTextureRHI())
331     Вызывает UE_TS_LOG(LogTextureShareResource, Log, TEXT("%s:ReadFromShareTexture_RenderThread(%s.%s)"), *InSrcSharedResource->GetCoreObjectName(), *InSrcSharedResource->GetResourceDesc().ViewDesc.Id, *InSrcSharedResource->GetResourceDesc().ResourceName)
333     Если (FTextureShareResourceUtils::ReadFromShareTexture_RenderThread( RHICmdList, PooledTempRTTs, SrcSharedTexture, InDestTexture, InSrcSharedResource->GetResourceSettings().ColorDesc, InDestTextureColorDesc, InDestTextureRectPtr))
342       Записывает в bRHIThreadChanged значение true
344       Возвращает true
349 Возвращает false
```

<a id="sym-912926"></a>

## FTextureShareResourcesProxy::FTextureShareResourcesProxy

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.h, строка 30 · prototype

```
FTextureShareResourcesProxy::FTextureShareResourcesProxy()
```

[Разбор связанной реализации](symbols-0913.md#sym-912911)

<a id="sym-912927"></a>

## FTextureShareResourcesProxy::~FTextureShareResourcesProxy

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.h, строка 31 · prototype

```
FTextureShareResourcesProxy::~FTextureShareResourcesProxy()
```

[Разбор связанной реализации](symbols-0913.md#sym-912912)

<a id="sym-912928"></a>

## FTextureShareResourcesProxy::ReadFromShareTexture_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.h, строка 37 · prototype

```
bool FTextureShareResourcesProxy::ReadFromShareTexture_RenderThread(FRHICommandListImmediate & RHICmdList,FTextureShareResource * InSrcSharedResource,FRHITexture * InDestTexture,const FTextureShareColorDesc & InDestTextureColorDesc,const FIntRect * InDestTextureRect)
```

[Разбор связанной реализации](symbols-0913.md#sym-912925)

Комментарий исходника

```
Reads the shared texture into the DestTexture resource.
The gamma will be
```

<a id="sym-912929"></a>

## FTextureShareResourcesProxy::WriteToShareTexture_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.h, строка 47 · prototype

```
bool FTextureShareResourcesProxy::WriteToShareTexture_RenderThread(FRHICommandListImmediate & RHICmdList,FRHITexture * InSrcTexture,const FTextureShareColorDesc & InSrcTextureColorDesc,const FIntRect * InSrcTextureRect,FTextureShareResource * InDestSharedResource)
```

[Разбор связанной реализации](symbols-0913.md#sym-912924)

<a id="sym-912930"></a>

## FTextureShareResourcesProxy::GetSharedTexture_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.h, строка 54 · prototype

```
FTextureShareResource * FTextureShareResourcesProxy::GetSharedTexture_RenderThread(FRHICommandListImmediate & RHICmdList,const TSharedRef<class ITextureShareCoreObject,ESPMode::ThreadSafe> & InCoreObject,FRHITexture * InSrcTexture,const FTextureShareCoreResourceRequest & InResourceRequest)
```

[Разбор связанной реализации](symbols-0913.md#sym-912923)

<a id="sym-912931"></a>

## FTextureShareResourcesProxy::PushCrossGPUTransfer_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.h, строка 61 · prototype

```
void FTextureShareResourcesProxy::PushCrossGPUTransfer_RenderThread(const ECrossGPUTransferType InType,FTextureShareResource * InSharedResource,const int32 InSrcGPUIndex,const int32 InDestGPUIndex)
```

[Разбор связанной реализации](symbols-0913.md#sym-912915)

Комментарий исходника

```
save mgpu transfer and apply all at once before RHI flush
```

<a id="sym-912932"></a>

## FTextureShareResourcesProxy::RunCrossGPUTransfer_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.h, строка 62 · prototype

```
void FTextureShareResourcesProxy::RunCrossGPUTransfer_RenderThread(const ECrossGPUTransferType InType,FRHICommandListImmediate & RHICmdList,const ETextureShareSyncStep InSyncStep)
```

[Разбор связанной реализации](symbols-0913.md#sym-912916)

<a id="sym-912933"></a>

## FTextureShareResourcesProxy::PushReceiveResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.h, строка 65 · prototype

```
void FTextureShareResourcesProxy::PushReceiveResource_RenderThread(const FTextureShareCoreResourceRequest & InResourceRequest,FTextureShareResource * InSrcSharedResource,FRHITexture * InDestTexture,const FTextureShareColorDesc & InDestTextureColorDesc,const FIntRect * InDestTextureSubRect)
```

[Разбор связанной реализации](symbols-0913.md#sym-912918)

Комментарий исходника

```
Support deferred receive (RHI stuff)
```

<a id="sym-912934"></a>

## FTextureShareResourcesProxy::PushReceiveResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.h, строка 72 · prototype

```
void FTextureShareResourcesProxy::PushReceiveResource_RenderThread(const FTextureShareCoreResourceRequest & InResourceRequest,FTextureShareResource * InSrcSharedResource,FTextureRenderTargetResource * InDestRTT,const FTextureShareColorDesc & InDestRTTColorDesc,const FIntRect * InDestTextureSubRect)
```

[Разбор связанной реализации](symbols-0913.md#sym-912919)

<a id="sym-912935"></a>

## FTextureShareResourcesProxy::RunReceiveResources_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.h, строка 79 · prototype

```
void FTextureShareResourcesProxy::RunReceiveResources_RenderThread(FRHICommandListImmediate & RHICmdList,const ETextureShareSyncStep InSyncStep)
```

[Разбор связанной реализации](symbols-0913.md#sym-912920)

<a id="sym-912936"></a>

## FTextureShareResourcesProxy::PushRegisterResource_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.h, строка 82 · prototype

```
void FTextureShareResourcesProxy::PushRegisterResource_RenderThread(const FTextureShareCoreResourceRequest & InResourceRequest,FTextureShareResource * InSharedResource)
```

[Разбор связанной реализации](symbols-0913.md#sym-912921)

Комментарий исходника

```
Collect shared resources
```

<a id="sym-912937"></a>

## FTextureShareResourcesProxy::RunRegisterResourceHandles_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.h, строка 83 · prototype

```
void FTextureShareResourcesProxy::RunRegisterResourceHandles_RenderThread(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0913.md#sym-912922)

<a id="sym-912938"></a>

## FTextureShareResourcesProxy::RHIThreadFlush_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.h, строка 86 · prototype

```
void FTextureShareResourcesProxy::RHIThreadFlush_RenderThread(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0913.md#sym-912914)

Комментарий исходника

```
flush RHI thread if needed
```

<a id="sym-912939"></a>

## FTextureShareResourcesProxy::ForceRHIFlushFlush_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.h, строка 88 · function

```
void FTextureShareResourcesProxy::ForceRHIFlushFlush_RenderThread()
```

AST · строки 88–93

```
90 Вызывает check(IsInRenderingThread())
92 Записывает в bForceRHIFlush значение true
```

<a id="sym-912940"></a>

## FTextureShareResourcesProxy::Empty

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.h, строка 96 · prototype

```
void FTextureShareResourcesProxy::Empty()
```

[Разбор связанной реализации](symbols-0913.md#sym-912913)

Комментарий исходника

```
Reset all deferred ops (in case when frame sync lost)
```

<a id="sym-912941"></a>

## FTextureShareResourcesProxy::FRegisteredResourceData::FRegisteredResourceData

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.h, строка 114 · function

```
FTextureShareResourcesProxy::FRegisteredResourceData::FRegisteredResourceData(const FTextureShareCoreResourceRequest & InResourceRequest,FTextureShareResource * InSharedResource)
```

AST · строки 114–116

```
115 Инициализирует — : ResourceRequest(InResourceRequest), SharedResource(InSharedResource)
116 Пустое тело функции.
```

<a id="sym-912942"></a>

## FTextureShareResourcesProxy::FRegisteredResourceData::operator ==

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.h, строка 118 · function

```
bool FTextureShareResourcesProxy::FRegisteredResourceData::operator ==(const FRegisteredResourceData & In) const
```

Результат определяет оператор == для левого операнда In.SharedResource и правого операнда SharedResource.

AST · строки 118–121

```
120 Возвращает In.SharedResource == SharedResource
```

<a id="sym-912943"></a>

## FTextureShareResourcesProxy::FReceiveResourceData::FReceiveResourceData

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.h, строка 132 · function

```
FTextureShareResourcesProxy::FReceiveResourceData::FReceiveResourceData(const FTextureShareCoreResourceRequest & InResourceRequest,FTextureShareResource * InSrcSharedResource,FRHITexture * InDestTexture,const FTextureShareColorDesc & InDestTextureColorDesc,const FIntRect * InDestTextureSubRect)
```

AST · строки 132–143

```
138 Инициализирует — : ResourceRequest(InResourceRequest) , SrcSharedResource(InSrcSharedResource) , DestTexture(InDestTexture) , DestColorDesc(InDestTextureColorDesc) , InDestTextureSubRect(InDestTextureSubRect ? *InDestTextureSubRect : FIntRect())
143 Пустое тело функции.
```

<a id="sym-912944"></a>

## FTextureShareResourcesProxy::FReceiveResourceData::FReceiveResourceData

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.h, строка 145 · function

```
FTextureShareResourcesProxy::FReceiveResourceData::FReceiveResourceData(const FTextureShareCoreResourceRequest & InResourceRequest,FTextureShareResource * InSrcSharedResource,FTextureRenderTargetResource * InDestRTT,const FTextureShareColorDesc & InDestRTTColorDesc,const FIntRect * InDestTextureSubRect)
```

AST · строки 145–156

```
151 Инициализирует — : ResourceRequest(InResourceRequest) , SrcSharedResource(InSrcSharedResource) , DestRTT(InDestRTT) , DestColorDesc(InDestRTTColorDesc) , InDestTextureSubRect(InDestTextureSubRect ? *InDestTextureSubRect : FIntRect())
156 Пустое тело функции.
```

<a id="sym-912945"></a>

## FTextureShareResourcesProxy::FReceiveResourceData::operator ==

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.h, строка 158 · function

```
bool FTextureShareResourcesProxy::FReceiveResourceData::operator ==(const FReceiveResourceData & In) const
```

AST · строки 158–164

```
160 Возвращает In.SrcSharedResource == SrcSharedResource && In.DestTexture == DestTexture && In.DestRTT == DestRTT && In.DestColorDesc == DestColorDesc
```

<a id="sym-912946"></a>

## FTextureShareResourcesProxy::FResourceCrossGPUTransferData::FResourceCrossGPUTransferData

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.h, строка 182 · function

```
FTextureShareResourcesProxy::FResourceCrossGPUTransferData::FResourceCrossGPUTransferData(FTextureShareResource * InSharedResource,const int32 InSrcGPUIndex,const int32 InDestGPUIndex)
```

AST · строки 182–184

```
183 Инициализирует — : SharedResource(InSharedResource), SrcGPUIndex(InSrcGPUIndex), DestGPUIndex(InDestGPUIndex)
184 Пустое тело функции.
```

<a id="sym-912947"></a>

## FTextureShareResourcesProxy::FResourceCrossGPUTransferData::operator ==

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.h, строка 186 · function

```
bool FTextureShareResourcesProxy::FResourceCrossGPUTransferData::operator ==(const FResourceCrossGPUTransferData & In) const
```

Результат определяет оператор == для левого операнда In.SharedResource и правого операнда SharedResource.

AST · строки 186–189

```
188 Возвращает In.SharedResource == SharedResource
```

<a id="sym-912948"></a>

## FTextureShareResourcesProxy::DoCrossGPUTransfers_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Private/Resources/TextureShareResourcesProxy.h, строка 206 · prototype

```
void FTextureShareResourcesProxy::DoCrossGPUTransfers_RenderThread(FRHICommandListImmediate & RHICmdList,const ETextureShareSyncStep InSyncStep,TArray<FResourceCrossGPUTransferData> & InOutData)
```

[Разбор связанной реализации](symbols-0913.md#sym-912917)

<a id="sym-912949"></a>

## UTextureShareObject::UTextureShareObject

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Public/Blueprints/TextureShareBlueprintContainers.h, строка 18 · prototype

```
UTextureShareObject::UTextureShareObject()
```

[Разбор связанной реализации](symbols-0913.md#sym-912340)

<a id="sym-912950"></a>

## UTextureShareObject::~UTextureShareObject

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Public/Blueprints/TextureShareBlueprintContainers.h, строка 19 · prototype

```
UTextureShareObject::~UTextureShareObject()
```

[Разбор связанной реализации](symbols-0913.md#sym-912341)

<a id="sym-912951"></a>

## UTextureShareObject::SendCustomData

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Public/Blueprints/TextureShareBlueprintContainers.h, строка 24 · prototype

```
void UTextureShareObject::SendCustomData(const TMap<FString,FString> & InSendParameters)
```

[Разбор связанной реализации](symbols-0913.md#sym-912342)

Комментарий исходника

```
Override CustomData SendParameters
```

<a id="sym-912952"></a>

## UTextureShare::UTextureShare

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Public/Blueprints/TextureShareBlueprintContainers.h, строка 54 · prototype

```
UTextureShare::UTextureShare()
```

[Разбор связанной реализации](symbols-0913.md#sym-912343)

<a id="sym-912953"></a>

## UTextureShare::~UTextureShare

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Public/Blueprints/TextureShareBlueprintContainers.h, строка 55 · prototype

```
UTextureShare::~UTextureShare()
```

[Разбор связанной реализации](symbols-0913.md#sym-912344)

<a id="sym-912954"></a>

## UTextureShare::IsEnabled

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Public/Blueprints/TextureShareBlueprintContainers.h, строка 58 · function

```
bool UTextureShare::IsEnabled() const
```

AST · строки 58–61

```
60 Возвращает bEnable && TextureShareObjects.Num() > 0
```

<a id="sym-912955"></a>

## UTextureShare::GetTextureShareObjectNames

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Public/Blueprints/TextureShareBlueprintContainers.h, строка 64 · prototype

```
TSet<FString> UTextureShare::GetTextureShareObjectNames() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912345)

Комментарий исходника

```
return existing textureshare object names (duplicates are ignored)
```

<a id="sym-912956"></a>

## UTextureShare::GetTextureShareObject

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Public/Blueprints/TextureShareBlueprintContainers.h, строка 67 · prototype

```
UTextureShareObject * UTextureShare::GetTextureShareObject(const FString & InShareName) const
```

[Разбор связанной реализации](symbols-0913.md#sym-912346)

Комментарий исходника

```
Return enabled UObject by name
```

<a id="sym-912957"></a>

## UTextureShare::GetOrCreateTextureShareObject

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Public/Blueprints/TextureShareBlueprintContainers.h, строка 72 · prototype

```
UTextureShareObject * UTextureShare::GetOrCreateTextureShareObject(const FString & InShareName)
```

[Разбор связанной реализации](symbols-0913.md#sym-912351)

Комментарий исходника

```
Create new or get exist UTextureShare object
```

<a id="sym-912958"></a>

## UTextureShare::RemoveTextureShareObject

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Public/Blueprints/TextureShareBlueprintContainers.h, строка 75 · prototype

```
bool UTextureShare::RemoveTextureShareObject(const FString & InShareName)
```

[Разбор связанной реализации](symbols-0913.md#sym-912349)

<a id="sym-912959"></a>

## UTextureShare::GetTextureShareObjects

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Public/Blueprints/TextureShareBlueprintContainers.h, строка 78 · prototype

```
const TArray<UTextureShareObject * > UTextureShare::GetTextureShareObjects() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912348)

<a id="sym-912960"></a>

## FTextureShareObjectDesc::GetTextureShareObjectName

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Public/Blueprints/TextureShareBlueprintContainersBase.h, строка 108 · prototype

```
FString FTextureShareObjectDesc::GetTextureShareObjectName() const
```

[Разбор связанной реализации](symbols-0913.md#sym-912339)

<a id="sym-912961"></a>

## ITextureShare::Get

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Public/ITextureShare.h, строка 28 · function

```
ITextureShare & ITextureShare::Get()
```

Границы Ctags · строки 28–31

```
30 Возвращает FModuleManager::LoadModuleChecked<ITextureShare>(ITextureShare::ModuleName)
```

<a id="sym-912962"></a>

## ITextureShare::IsAvailable

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Public/ITextureShare.h, строка 38 · function

```
bool ITextureShare::IsAvailable()
```

AST · строки 38–41

```
40 Возвращает FModuleManager::Get().IsModuleLoaded(ITextureShare::ModuleName)
```

<a id="sym-912963"></a>

## ITextureShare::GetTextureShareAPI

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Public/ITextureShare.h, строка 49 · prototype

```
class:ITextureShareAPI & ITextureShare::GetTextureShareAPI()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-912964"></a>

## ITextureShareContext::~ITextureShareContext

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Public/ITextureShareContext.h, строка 38 · function

```
ITextureShareContext::~ITextureShareContext()
```

AST · строки 38–43

```
40 Вызывает check(IsInGameThread())
42 Вызывает UnregisterTextureShareContextCallbacks()
```

<a id="sym-912965"></a>

## ITextureShareContext::RegisterTextureShareContextCallbacks

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Public/ITextureShareContext.h, строка 46 · function

```
void ITextureShareContext::RegisterTextureShareContextCallbacks()
```

Границы Ctags · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-912966"></a>

## ITextureShareContext::UnregisterTextureShareContextCallbacks

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Public/ITextureShareContext.h, строка 49 · function

```
void ITextureShareContext::UnregisterTextureShareContextCallbacks()
```

Границы Ctags · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-912967"></a>

## ITextureShareContext::RegisterTextureShareContextCallbacks_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Public/ITextureShareContext.h, строка 52 · function

```
void ITextureShareContext::RegisterTextureShareContextCallbacks_RenderThread()
```

Границы Ctags · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-912968"></a>

## ITextureShareContext::UnregisterTextureShareContextCallbacks_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Public/ITextureShareContext.h, строка 55 · function

```
void ITextureShareContext::UnregisterTextureShareContextCallbacks_RenderThread()
```

Границы Ctags · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-912969"></a>

## ITextureShareContext::GetRTTI

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Public/ITextureShareContext.h, строка 58 · function

```
FName ITextureShareContext::GetRTTI() const
```

AST · строки 58–58

```
58 Возвращает NAME_None
```

<a id="sym-912970"></a>

## ITextureShareContext::IsA

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Public/ITextureShareContext.h, строка 61 · function

```
bool ITextureShareContext::IsA(const ITextureShareContext && Other) const
```

AST · строки 61–61

```
61 Возвращает GetRTTI() == Other.GetRTTI()
```

<a id="sym-912971"></a>

## ITextureShareWorldSubsystemContext::~ITextureShareWorldSubsystemContext

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Public/ITextureShareWorldSubsystemContext.h, строка 13 · prototype

```
ITextureShareWorldSubsystemContext::~ITextureShareWorldSubsystemContext()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-912972"></a>

## ITextureShareWorldSubsystemContext::GetRTTI

Plugins/VirtualProduction/TextureShare/Source/TextureShare/Public/ITextureShareWorldSubsystemContext.h, строка 16 · function

```
FName ITextureShareWorldSubsystemContext::GetRTTI() const
```

Возвращает результат TEXT с аргументами "TextureShareWorldSubsystem". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает TEXT("TextureShareWorldSubsystem")
```

<a id="sym-912973"></a>

## FTextureShareCoreObjectData::~FTextureShareCoreObjectData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers.h, строка 22 · prototype

```
FTextureShareCoreObjectData::~FTextureShareCoreObjectData()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-912974"></a>

## FTextureShareCoreObjectData::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers.h, строка 24 · function

```
ITextureShareSerializeStream & FTextureShareCoreObjectData::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 24–27

```
26 Возвращает Stream << Desc << Data
```

<a id="sym-912975"></a>

## FTextureShareCoreObjectProxyData::~FTextureShareCoreObjectProxyData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers.h, строка 44 · prototype

```
FTextureShareCoreObjectProxyData::~FTextureShareCoreObjectProxyData()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-912976"></a>

## FTextureShareCoreObjectProxyData::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers.h, строка 46 · function

```
ITextureShareSerializeStream & FTextureShareCoreObjectProxyData::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 46–49

```
48 Возвращает Stream << Desc << ProxyData
```

<a id="sym-912977"></a>

## FTextureShareCoreCustomData::~FTextureShareCoreCustomData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_CustomData.h, строка 20 · prototype

```
FTextureShareCoreCustomData::~FTextureShareCoreCustomData()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-912978"></a>

## FTextureShareCoreCustomData::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_CustomData.h, строка 22 · function

```
ITextureShareSerializeStream & FTextureShareCoreCustomData::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 22–25

```
24 Возвращает Stream << Key << Value
```

<a id="sym-912979"></a>

## FTextureShareCoreCustomData::FTextureShareCoreCustomData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_CustomData.h, строка 28 · prototype

```
FTextureShareCoreCustomData::FTextureShareCoreCustomData()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-912980"></a>

## FTextureShareCoreCustomData::FTextureShareCoreCustomData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_CustomData.h, строка 30 · function

```
FTextureShareCoreCustomData::FTextureShareCoreCustomData(const wchar_t * InKey,const wchar_t * InValue)
```

AST · строки 30–32

```
31 Инициализирует — : Key(InKey), Value(InValue)
32 Пустое тело функции.
```

<a id="sym-912981"></a>

## FTextureShareCoreCustomData::FTextureShareCoreCustomData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_CustomData.h, строка 34 · function

```
FTextureShareCoreCustomData::FTextureShareCoreCustomData(const FString & InKey,const FString & InValue)
```

AST · строки 34–36

```
35 Инициализирует — : Key(InKey), Value(InValue)
36 Пустое тело функции.
```

<a id="sym-912982"></a>

## FTextureShareCoreCustomData::EqualsFunc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_CustomData.h, строка 38 · function

```
bool FTextureShareCoreCustomData::EqualsFunc(const wchar_t * InKey) const
```

Результат определяет оператор == для левого операнда Key и правого операнда InKey.

AST · строки 38–41

```
40 Возвращает Key == InKey
```

<a id="sym-912983"></a>

## FTextureShareCoreCustomData::EqualsFunc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_CustomData.h, строка 43 · function

```
bool FTextureShareCoreCustomData::EqualsFunc(const FString & InKey) const
```

Результат определяет оператор == для левого операнда Key и правого операнда InKey.

AST · строки 43–46

```
45 Возвращает Key == InKey
```

<a id="sym-912984"></a>

## FTextureShareCoreCustomData::EqualsFunc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_CustomData.h, строка 48 · function

```
bool FTextureShareCoreCustomData::EqualsFunc(const FTextureShareCoreCustomData & InParameter) const
```

Результат определяет оператор == для левого операнда Key и правого операнда InParameter.Key.

AST · строки 48–51

```
50 Возвращает Key == InParameter.Key
```

<a id="sym-912985"></a>

## FTextureShareCoreCustomData::operator ==

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_CustomData.h, строка 53 · function

```
bool FTextureShareCoreCustomData::operator ==(const FTextureShareCoreCustomData & InParameter) const
```

Результат определяет оператор == для левого операнда Key и правого операнда InParameter.Key.

AST · строки 53–56

```
55 Возвращает Key == InParameter.Key
```

<a id="sym-912986"></a>

## FTextureShareCoreData::~FTextureShareCoreData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_Data.h, строка 36 · prototype

```
FTextureShareCoreData::~FTextureShareCoreData()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-912987"></a>

## FTextureShareCoreData::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_Data.h, строка 38 · function

```
ITextureShareSerializeStream & FTextureShareCoreData::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 38–41

```
40 Возвращает Stream << FrameMarker << SupportedViews << ResourceRequests << ManualProjections << ManualProjectionsSources << CustomData
```

<a id="sym-912988"></a>

## FTextureShareCoreData::ResetData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_Data.h, строка 44 · function

```
void FTextureShareCoreData::ResetData()
```

AST · строки 44–51

```
46 Вызывает SupportedViews.Empty()
47 Вызывает ResourceRequests.Empty()
48 Вызывает ManualProjections.Empty()
49 Вызывает ManualProjectionsSources.Empty()
50 Вызывает CustomData.Empty()
```

<a id="sym-912989"></a>

## FTextureShareDeviceVulkanContext::FTextureShareDeviceVulkanContext

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_DeviceVulkan.h, строка 19 · prototype

```
FTextureShareDeviceVulkanContext::FTextureShareDeviceVulkanContext()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-912990"></a>

## FTextureShareDeviceVulkanContext::FTextureShareDeviceVulkanContext

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_DeviceVulkan.h, строка 20 · function

```
FTextureShareDeviceVulkanContext::FTextureShareDeviceVulkanContext(VkInstance InInstance,VkPhysicalDevice InPhysicalDevice,VkDevice InDevice)
```

AST · строки 20–25

```
22 Записывает в Instance значение (Windows::HANDLE)(InInstance)
23 Записывает в PhysicalDevice значение (Windows::HANDLE)(InPhysicalDevice)
24 Записывает в Device значение (Windows::HANDLE)(InDevice)
```

<a id="sym-912991"></a>

## FTextureShareDeviceVulkanContext::IsValid

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_DeviceVulkan.h, строка 27 · function

```
bool FTextureShareDeviceVulkanContext::IsValid() const
```

AST · строки 27–30

```
29 Возвращает Instance != nullptr && Device!= nullptr && PhysicalDevice!=nullptr
```

<a id="sym-912992"></a>

## FTextureShareDeviceVulkanContext::GetInstance

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_DeviceVulkan.h, строка 32 · function

```
VkInstance FTextureShareDeviceVulkanContext::GetInstance() const
```

AST · строки 32–35

```
34 Возвращает (VkInstance)(Instance)
```

<a id="sym-912993"></a>

## FTextureShareDeviceVulkanContext::GetPhysicalDevice

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_DeviceVulkan.h, строка 37 · function

```
VkPhysicalDevice FTextureShareDeviceVulkanContext::GetPhysicalDevice() const
```

AST · строки 37–40

```
39 Возвращает (VkPhysicalDevice)(PhysicalDevice)
```

<a id="sym-912994"></a>

## FTextureShareDeviceVulkanContext::GetDevice

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_DeviceVulkan.h, строка 42 · function

```
VkDevice FTextureShareDeviceVulkanContext::GetDevice() const
```

AST · строки 42–45

```
44 Возвращает (VkDevice)(Device)
```

<a id="sym-912995"></a>

## FTextureShareDeviceVulkanContext::~FTextureShareDeviceVulkanContext

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_DeviceVulkan.h, строка 48 · prototype

```
FTextureShareDeviceVulkanContext::~FTextureShareDeviceVulkanContext()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-912996"></a>

## FTextureShareDeviceVulkanContext::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_DeviceVulkan.h, строка 50 · function

```
ITextureShareSerializeStream & FTextureShareDeviceVulkanContext::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 50–53

```
52 Возвращает Stream << Instance << PhysicalDevice << Device
```

<a id="sym-912997"></a>

## FTextureShareDeviceVulkanResource::FTextureShareDeviceVulkanResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_DeviceVulkan.h, строка 68 · prototype

```
FTextureShareDeviceVulkanResource::FTextureShareDeviceVulkanResource()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-912998"></a>

## FTextureShareDeviceVulkanResource::FTextureShareDeviceVulkanResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_DeviceVulkan.h, строка 70 · function

```
FTextureShareDeviceVulkanResource::FTextureShareDeviceVulkanResource(VkDeviceMemory InAllocationHandle,const uint64 InAllocationOffset=0)
```

AST · строки 70–74

```
72 Записывает в AllocationHandle значение (Windows::HANDLE)(InAllocationHandle)
73 Записывает в AllocationOffset значение InAllocationOffset
```

<a id="sym-912999"></a>

## FTextureShareDeviceVulkanResource::operator ==

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_DeviceVulkan.h, строка 76 · function

```
void FTextureShareDeviceVulkanResource::operator ==(const FTextureShareDeviceVulkanResource & In)
```

AST · строки 76–80

```
78 Записывает в AllocationHandle значение In.AllocationHandle
79 Записывает в AllocationOffset значение In.AllocationOffset
```

<a id="sym-913000"></a>

## FTextureShareDeviceVulkanResource::IsValid

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_DeviceVulkan.h, строка 82 · function

```
bool FTextureShareDeviceVulkanResource::IsValid() const
```

Результат определяет оператор != для левого операнда AllocationHandle и правого операнда nullptr.

AST · строки 82–85

```
84 Возвращает AllocationHandle != nullptr
```

