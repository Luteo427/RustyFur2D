# Записи 873001–874000

[По модулям](README.md) · [Предыдущий том](symbols-0873.md) · [Следующий том](symbols-0875.md)

<a id="sym-873001"></a>

## UDMXPixelMappingRendererComponent::PostEditUndo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 107 · function

```
void UDMXPixelMappingRendererComponent::PostEditUndo()
```

AST · строки 107–112

```
109 Вызывает Super::PostEditUndo()
111 Вызывает InvalidatePixelMapRenderer()
```

<a id="sym-873002"></a>

## UDMXPixelMappingRendererComponent::PostEditChangeChainProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 116 · function

```
void UDMXPixelMappingRendererComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

AST с фрагментами · строки 116–143

```
119 Вызывает Super::PostEditChangeChainProperty(PropertyChangedChainEvent)
121 Если (PropertyChangedChainEvent.ChangeType != EPropertyChangeType::Interactive)
123   Вызывает UpdatePreprocessRenderer()
124   Вызывает LetChildrenFollowSize()
127 Объявляет — const FName PropertyName = PropertyChangedChainEvent.GetPropertyName();
128 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingRendererComponent, PixelFormat))
130   Вызывает InvalidatePixelMapRenderer()
133 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingRendererComponent, Brightness))
136 Объявляет — const TSharedPtr<IDMXPixelMappingRenderer>& Renderer = GetRenderer();
137 Если (Renderer.IsValid())
139   Вызывает Renderer->SetBrightness(Brightness)
142 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-873003"></a>

## UDMXPixelMappingRendererComponent::UpdatePreprocessRenderer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 146 · function

```
void UDMXPixelMappingRendererComponent::UpdatePreprocessRenderer()
```

AST с фрагментами · строки 146–178

```
148 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!PixelMappingRenderer_DEPRECATED.IsValid())
152 Записывает в PixelMappingRenderer_DEPRECATED значение IDMXPixelMappingRendererModule::Get().CreateRenderer()
153 Вызывает PixelMappingRenderer_DEPRECATED->SetBrightness(Brightness)
155 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS UserWidget = nullptr;
159 Объявляет — const EPixelFormat Format = GetFormatFromDynamicRange();
160 Выбор ветви — switch (RendererType)
162   Ветка (EDMXPixelMappingRendererType::Texture)
163     Вызывает PreprocessRenderer->SetInputTexture(InputTexture.Get(), Format)
164     Выходит из ближайшего цикла или switch — break;
166   Ветка (EDMXPixelMappingRendererType::Material)
167     Вызывает PreprocessRenderer->SetInputMaterial(InputMaterial.Get(), Format)
168     Выходит из ближайшего цикла или switch — break;
170   Ветка (EDMXPixelMappingRendererType::UMG)
171     Записывает в UserWidget значение CreateWidget(TryGetWorld(), InputWidget)
172     Вызывает PreprocessRenderer->SetInputUserWidget(UserWidget.Get(), Format)
173     Выходит из ближайшего цикла или switch — break;
175   Ветка default
176     Вызывает checkf(0, TEXT("Invalid Renderer Type in DMXPixelMappingRendererComponent"))
```

<a id="sym-873004"></a>

## UDMXPixelMappingRendererComponent::InvalidatePixelMapRenderer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 180 · function

```
void UDMXPixelMappingRendererComponent::InvalidatePixelMapRenderer()
```

Выполняет присваивание bInvalidatePixelMap из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–183

```
182 Записывает в bInvalidatePixelMap значение true
```

<a id="sym-873005"></a>

## UDMXPixelMappingRendererComponent::GetPixelMappingComponentModulators

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 185 · function

```
bool UDMXPixelMappingRendererComponent::GetPixelMappingComponentModulators(FDMXEntityFixturePatchRef FixturePatchRef,TArray<UDMXModulator * > & DMXModulators)
```

AST · строки 185–214

```
187 Перебор — for (const UDMXPixelMappingBaseComponent* Child : Children)
189   Если (const UDMXPixelMappingFixtureGroupComponent* GroupComponent = Cast<UDMXPixelMappingFixtureGroupComponent>(Child))
191     Перебор — for (const UDMXPixelMappingBaseComponent* ChildOfGroupComponent : GroupComponent->Children)
193       Если (const UDMXPixelMappingFixtureGroupItemComponent* GroupItemComponent = Cast<UDMXPixelMappingFixtureGroupItemComponent>(ChildOfGroupComponent))
195         Если (GroupItemComponent->FixturePatchRef.GetFixturePatch() == FixturePatchRef.GetFixturePatch())
197           Записывает в DMXModulators значение GroupItemComponent->Modulators
198           Возвращает true
201       Иначе
201         Если (const UDMXPixelMappingMatrixComponent* MatrixComponent = Cast<UDMXPixelMappingMatrixComponent>(ChildOfGroupComponent))
203           Если (MatrixComponent->FixturePatchRef.GetFixturePatch() == FixturePatchRef.GetFixturePatch())
205             Записывает в DMXModulators значение MatrixComponent->Modulators
206             Возвращает true
213 Возвращает false
```

<a id="sym-873006"></a>

## UDMXPixelMappingRendererComponent::GetPixelMapRenderElements

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 216 · function

```
TArray<TSharedRef<UE::DMXPixelMapping::Rendering::FPixelMapRenderElement>> UDMXPixelMappingRendererComponent::GetPixelMapRenderElements() const
```

AST · строки 216–219

```
218 Возвращает PixelMapRenderElements
```

<a id="sym-873007"></a>

## UDMXPixelMappingRendererComponent::ResetDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 221 · function

```
void UDMXPixelMappingRendererComponent::ResetDMX(EDMXPixelMappingResetDMXMode ResetMode)
```

AST · строки 221–230

```
223 Вызывает ForEachChild([&](UDMXPixelMappingBaseComponent* InComponent) { if (UDMXPixelMappingOutputComponent* Component = Cast<UDMXPixelMappingOutputComponent>(InComponent)) { Component->ResetDMX(ResetMode); } }, false)
```

<a id="sym-873008"></a>

## UDMXPixelMappingRendererComponent::ResetDMX::__anond990c8ac0102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 224 · function

```
UDMXPixelMappingRendererComponent::ResetDMX::__anond990c8ac0102(UDMXPixelMappingBaseComponent* InComponent)
```

Лямбда AST · строки 224–229

```
223 Захват лямбды — [&]
225 Если (UDMXPixelMappingOutputComponent* Component = Cast<UDMXPixelMappingOutputComponent>(InComponent))
227   Вызывает Component->ResetDMX(ResetMode)
```

<a id="sym-873009"></a>

## UDMXPixelMappingRendererComponent::SendDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 232 · function

```
void UDMXPixelMappingRendererComponent::SendDMX()
```

AST · строки 232–243

```
234 Вызывает ForEachChild([&](UDMXPixelMappingBaseComponent* InComponent) { if (UDMXPixelMappingOutputComponent* Component = Cast<UDMXPixelMappingOutputComponent>(InComponent)) { SCOPE_CYCLE_COUNTER(STAT_DMXPixelMappingSendDMX); Component->SendDMX(); } }, false)
```

<a id="sym-873010"></a>

## UDMXPixelMappingRendererComponent::SendDMX::__anond990c8ac0202

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 235 · function

```
UDMXPixelMappingRendererComponent::SendDMX::__anond990c8ac0202(UDMXPixelMappingBaseComponent* InComponent)
```

Лямбда AST · строки 235–242

```
234 Захват лямбды — [&]
236 Если (UDMXPixelMappingOutputComponent* Component = Cast<UDMXPixelMappingOutputComponent>(InComponent))
238   Вызывает SCOPE_CYCLE_COUNTER(STAT_DMXPixelMappingSendDMX)
240   Вызывает Component->SendDMX()
```

<a id="sym-873011"></a>

## UDMXPixelMappingRendererComponent::Render

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 245 · function

```
void UDMXPixelMappingRendererComponent::Render()
```

AST · строки 245–292

```
247 Вызывает SCOPE_CYCLE_COUNTER(STAT_DMXPixelMappingRender)
249 Вызывает PreprocessRenderer->Render()
251 Объявляет — UTexture* PreprocessedTexture = PreprocessRenderer->GetRenderedTexture();
252 Если (!PreprocessedTexture)
254   Завершает вызов без значения
258 Объявляет — const FVector2D TextureSize(PreprocessedTexture->GetSurfaceWidth(), PreprocessedTexture->GetSurfaceHeight());
259 Если (GetSize() != TextureSize)
261   Вызывает SetSize(TextureSize)
262   Вызывает LetChildrenFollowSize()
264   Записывает в bInvalidatePixelMap значение true
268 Если (bInvalidatePixelMap)
270   Вызывает PixelMapRenderElements.Reset()
272   Объявляет — constexpr bool bRecursive = true;
273   Вызывает ForEachChild([this](UDMXPixelMappingBaseComponent* Component) { if (UDMXPixelMappingFixtureGroupItemComponent* FixtureGroupItemComponent = Cast<UDMXPixelMappingFixtureGroupItemComponent>(Component)) { PixelMapRenderElements.Add(FixtureGroupItemComponent->GetOrCreatePixelMapRenderElement()); } else if (UDMXPixelMappingMatrixCellComponent* MatrixCellComponent = Cast<UDMXPixelMappingMatrixCellComponent>(Component)) { PixelMapRenderElements.Add(MatrixCellComponent->GetOrCreatePixelMapRenderElement()); } }, bRecursive)
285   Объявляет — const EPixelFormat Format = GetFormatFromDynamicRange();
286   Вызывает PixelMapRenderer->SetElements(PixelMapRenderElements, Format)
288   Записывает в bInvalidatePixelMap значение false
291 Вызывает PixelMapRenderer->Render(PreprocessedTexture, Brightness)
```

<a id="sym-873012"></a>

## UDMXPixelMappingRendererComponent::Render::__anond990c8ac0302

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 274 · function

```
UDMXPixelMappingRendererComponent::Render::__anond990c8ac0302(UDMXPixelMappingBaseComponent* Component)
```

Лямбда AST · строки 274–283

```
273 Захват лямбды — [this]
275 Если (UDMXPixelMappingFixtureGroupItemComponent* FixtureGroupItemComponent = Cast<UDMXPixelMappingFixtureGroupItemComponent>(Component))
277   Вызывает PixelMapRenderElements.Add(FixtureGroupItemComponent->GetOrCreatePixelMapRenderElement())
279 Иначе
279   Если (UDMXPixelMappingMatrixCellComponent* MatrixCellComponent = Cast<UDMXPixelMappingMatrixCellComponent>(Component))
281     Вызывает PixelMapRenderElements.Add(MatrixCellComponent->GetOrCreatePixelMapRenderElement())
```

<a id="sym-873013"></a>

## UDMXPixelMappingRendererComponent::RenderAndSendDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 294 · function

```
void UDMXPixelMappingRendererComponent::RenderAndSendDMX()
```

AST · строки 294–298

```
296 Вызывает Render()
297 Вызывает SendDMX()
```

<a id="sym-873014"></a>

## UDMXPixelMappingRendererComponent::GetUserName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 300 · function

```
FString UDMXPixelMappingRendererComponent::GetUserName() const
```

AST · строки 300–324

```
302 Если (!UserName.IsEmpty())
304   Возвращает UserName
307 Объявляет — constexpr TCHAR NoSourceString[] = TEXT("None");
308 Выбор ветви — switch (RendererType)
310   Ветка (EDMXPixelMappingRendererType::Texture)
311     Возвращает FString::Printf(TEXT("Pixel Mapping: %s"), InputTexture ? *InputTexture->GetName() : NoSourceString)
313   Ветка (EDMXPixelMappingRendererType::Material)
314     Возвращает FString::Printf(TEXT("Pixel Mapping: %s"), InputMaterial ? *InputMaterial->GetName() : NoSourceString)
316   Ветка (EDMXPixelMappingRendererType::UMG)
317     Возвращает FString::Printf(TEXT("Pixel Mapping: %s"), InputWidget ? *InputWidget->GetName() : NoSourceString)
319   Ветка default
320     Вызывает checkf(0, TEXT("Invalid Renderer Type in DMXPixelMappingRendererComponent"))
323 Возвращает FString()
```

<a id="sym-873015"></a>

## UDMXPixelMappingRendererComponent::GetRenderedInputTexture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 326 · function

```
UTexture * UDMXPixelMappingRendererComponent::GetRenderedInputTexture() const
```

AST · строки 326–329

```
328 Возвращает PreprocessRenderer ? PreprocessRenderer->GetRenderedTexture() : nullptr
```

<a id="sym-873016"></a>

## UDMXPixelMappingRendererComponent::OnComponentAddedOrRemoved

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 331 · function

```
void UDMXPixelMappingRendererComponent::OnComponentAddedOrRemoved(UDMXPixelMapping * PixelMapping,UDMXPixelMappingBaseComponent * Component)
```

Передаёт управление InvalidatePixelMapRenderer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 331–334

```
333 Вызывает InvalidatePixelMapRenderer()
```

<a id="sym-873017"></a>

## UDMXPixelMappingRendererComponent::LetChildrenFollowSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 336 · function

```
void UDMXPixelMappingRendererComponent::LetChildrenFollowSize()
```

AST · строки 336–395

```
338 Объявляет — UDMXPixelMapping* PixelMapping = GetPixelMapping();
339 Если (!PixelMapping || !bChildrenFollowSize || !PreprocessRenderer)
341   Завершает вызов без значения
344 Объявляет — const FVector2D NewSize = PreprocessRenderer->GetResultingSize2D();
348 Если (LayoutRect == FVector2D::ZeroVector)
350   Записывает в LayoutRect значение NewSize
351   Завершает вызов без значения
355 Если (NewSize == LayoutRect || NewSize == FVector2D::ZeroVector)
358   Завершает вызов без значения
361 Ветка препроцессора — #if WITH_EDITOR
363   Объявляет — TGuardValue Guard(PixelMapping->bEditorScaleChildrenWithParent, false);
367 Объявляет — const FVector2D Scalar = NewSize / LayoutRect;
369 Объявляет — constexpr bool bRecursive = true;
370 Вызывает ForEachChild( [&Scalar](UDMXPixelMappingBaseComponent* Component) { if (UDMXPixelMappingOutputComponent* OutputComponent = Cast<UDMXPixelMappingOutputComponent>(Component)) { if (OutputComponent->GetClass() == UDMXPixelMappingFixtureGroupComponent::StaticClass() || OutputComponent->GetClass() == UDMXPixelMappingFixtureGroupItemComponent::StaticClass() || OutputComponent->GetClass() == UDMXPixelMappingMatrixComponent::StaticClass()) { OutputComponent->Modify(); const FVector2D NewPosition = OutputComponent->GetPosition() * Scalar; OutputComponent->SetPosition(NewPosition); const FVector2D NewSize = OutputComponent->GetSize() * Scalar; OutputComponent->SetSize(NewSize); } } }, bRecursive)
393 Вызывает Modify()
394 Записывает в LayoutRect значение NewSize
```

<a id="sym-873018"></a>

## UDMXPixelMappingRendererComponent::LetChildrenFollowSize::__anond990c8ac0402

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 372 · function

```
UDMXPixelMappingRendererComponent::LetChildrenFollowSize::__anond990c8ac0402(UDMXPixelMappingBaseComponent* Component)
```

Лямбда AST · строки 372–389

```
371 Захват лямбды — [&Scalar]
373 Если (UDMXPixelMappingOutputComponent* OutputComponent = Cast<UDMXPixelMappingOutputComponent>(Component))
375   Если (OutputComponent->GetClass() == UDMXPixelMappingFixtureGroupComponent::StaticClass() || OutputComponent->GetClass() == UDMXPixelMappingFixtureGroupItemComponent::StaticClass() || OutputComponent->GetClass() == UDMXPixelMappingMatrixComponent::StaticClass())
379     Вызывает OutputComponent->Modify()
381     Объявляет — const FVector2D NewPosition = OutputComponent->GetPosition() * Scalar;
382     Вызывает OutputComponent->SetPosition(NewPosition)
384     Объявляет — const FVector2D NewSize = OutputComponent->GetSize() * Scalar;
385     Вызывает OutputComponent->SetSize(NewSize)
```

<a id="sym-873019"></a>

## UDMXPixelMappingRendererComponent::GetFormatFromDynamicRange

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 397 · function

```
EPixelFormat UDMXPixelMappingRendererComponent::GetFormatFromDynamicRange() const
```

AST · строки 397–430

```
399 Объявляет — UTexture2D* InputTexture2D = Cast<UTexture2D>(InputTexture);
401 Если (PixelFormat == EDMXPixelMappingRendererPixelFormat::Auto && RendererType == EDMXPixelMappingRendererType::Texture && InputTexture2D)
405   Объявляет — const EPixelFormat TexturePixelFormat = InputTexture2D->GetPixelFormat();
410   Если (TexturePixelFormat == PF_G8 || TexturePixelFormat == PF_R8G8 || TexturePixelFormat == PF_B8G8R8A8 || TexturePixelFormat == PF_R16F || TexturePixelFormat == PF_G16R16F || TexturePixelFormat == PF_FloatRGBA || TexturePixelFormat == PF_R32_FLOAT || TexturePixelFormat == PF_G32R32F || TexturePixelFormat == PF_A32B32G32R32F || TexturePixelFormat == PF_A2B10G10R10)
421     Возвращает TexturePixelFormat
424 Иначе
424   Если (PixelFormat == EDMXPixelMappingRendererPixelFormat::RGBA16F)
426     Возвращает PF_FloatRGBA
429 Возвращает PF_B8G8R8A8
```

<a id="sym-873020"></a>

## UDMXPixelMappingRendererComponent::TryGetWorld

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 432 · function

```
UWorld * UDMXPixelMappingRendererComponent::TryGetWorld() const
```

AST · строки 432–447

```
434 Объявляет — UWorld* World = nullptr;
435 Если (GIsEditor)
437   Ветка препроцессора — #if WITH_EDITOR
438     Записывает в World значение GEditor->GetEditorWorldContext().World()
441 Иначе
443   Записывает в World значение GWorld
446 Возвращает World
```

<a id="sym-873021"></a>

## UDMXPixelMappingRendererComponent::GetWorld

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 456 · function

```
UWorld * UDMXPixelMappingRendererComponent::GetWorld() const
```

AST · строки 456–473

```
460 Объявляет — UWorld* World = nullptr;
461 Если (GIsEditor)
463   Ветка препроцессора — #if WITH_EDITOR
464     Записывает в World значение GEditor->GetEditorWorldContext().World()
467 Иначе
469   Записывает в World значение GWorld
472 Возвращает World
```

<a id="sym-873022"></a>

## UDMXPixelMappingRendererComponent::RenderEditorPreviewTexture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 476 · function

```
void UDMXPixelMappingRendererComponent::RenderEditorPreviewTexture()
```

AST с фрагментами · строки 476–509

```
480 Если (!DownsampleBufferTarget_DEPRECATED)
482   Завершает вызов без значения
485 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const TSharedPtr<IDMXPixelMappingRenderer>& Renderer = GetRenderer();
487 Если (!ensure(Renderer))
489   Завершает вызов без значения
492 Объявляет — TArray<FDMXPixelMappingDownsamplePixelPreviewParam> PixelPreviewParams;
493 Вызывает PixelPreviewParams.Reserve(DownsamplePixelCount_DEPRECATED)
495 Вызывает ForEachChild([this, &PixelPreviewParams](UDMXPixelMappingBaseComponent* InComponent) { if (UDMXPixelMappingOutputDMXComponent* Component = Cast<UDMXPixelMappingOutputDMXComponent>(InComponent)) { FDMXPixelMappingDownsamplePixelPreviewParam PixelPreviewParam; PixelPreviewParam.ScreenPixelSize = Component->GetSize(); PixelPreviewParam.ScreenPixelPosition = Component->GetPosition(); PixelPreviewParam.DownsamplePosition = GetPixelPosition(Component->GetDownsamplePixelIndex()); PixelPreviewParams.Add(MoveTemp(PixelPreviewParam)); } }, true)
507 Вызывает Renderer->RenderPreview(GetPreviewRenderTarget()->GetResource(), DownsampleBufferTarget_DEPRECATED->GetResource(), MoveTemp(PixelPreviewParams))
508 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-873023"></a>

## UDMXPixelMappingRendererComponent::RenderEditorPreviewTexture::__anond990c8ac0502

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 495 · function

```
UDMXPixelMappingRendererComponent::RenderEditorPreviewTexture::__anond990c8ac0502(UDMXPixelMappingBaseComponent* InComponent)
```

Лямбда AST · строки 495–505

```
495 Захват лямбды — [this, &PixelPreviewParams]
496 Если (UDMXPixelMappingOutputDMXComponent* Component = Cast<UDMXPixelMappingOutputDMXComponent>(InComponent))
498   Объявляет — FDMXPixelMappingDownsamplePixelPreviewParam PixelPreviewParam;
499   Записывает в PixelPreviewParam.ScreenPixelSize значение Component->GetSize()
500   Записывает в PixelPreviewParam.ScreenPixelPosition значение Component->GetPosition()
501   Записывает в PixelPreviewParam.DownsamplePosition значение GetPixelPosition(Component->GetDownsamplePixelIndex())
503   Вызывает PixelPreviewParams.Add(MoveTemp(PixelPreviewParam))
```

<a id="sym-873024"></a>

## UDMXPixelMappingRendererComponent::GetPreviewRenderTarget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 513 · function

```
UTextureRenderTarget2D * UDMXPixelMappingRendererComponent::GetPreviewRenderTarget()
```

AST с фрагментами · строки 513–526

```
516 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (PreviewRenderTarget_DEPRECATED == nullptr)
520 Записывает в PreviewRenderTarget_DEPRECATED значение CreateRenderTarget(TEXT("DMXPreviewRenderTarget_DEPRECATED"))
523 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return PreviewRenderTarget_DEPRECATED;
```

<a id="sym-873025"></a>

## UDMXPixelMappingRendererComponent::GetPixelPosition

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 530 · function

```
FIntPoint UDMXPixelMappingRendererComponent::GetPixelPosition(int32 InPosition) const
```

AST · строки 530–536

```
534 Объявляет — const int32 YRows = InPosition / MaxDownsampleBufferTargetSize_DEPRECATED.X;
535 Возвращает FIntPoint(InPosition % MaxDownsampleBufferTargetSize_DEPRECATED.X, YRows)
```

<a id="sym-873026"></a>

## UDMXPixelMappingRendererComponent::CreateOrUpdateDownsampleBufferTarget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 538 · function

```
void UDMXPixelMappingRendererComponent::CreateOrUpdateDownsampleBufferTarget()
```

AST с фрагментами · строки 538–586

```
543 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (DownsampleBufferTarget_DEPRECATED == nullptr)
546 Записывает в DownsampleBufferTarget_DEPRECATED значение CreateRenderTarget(TEXT("DMXPixelMappingDownsampleBufferTarget"))
549 Объявляет — const int32 PreviousDownsamplePixelCount = DownsamplePixelCount_DEPRECATED;
550 Объявляет — const int32 TotalDownsamplePixelCount = GetTotalDownsamplePixelCount();
552 Если (TotalDownsamplePixelCount > 0 && TotalDownsamplePixelCount != PreviousDownsamplePixelCount)
556   Если (!ensure(TotalDownsamplePixelCount < (MaxDownsampleBufferTargetSize_DEPRECATED.X * MaxDownsampleBufferTargetSize_DEPRECATED.Y)))
558     Завершает вызов без значения
566   Если (TotalDownsamplePixelCount <= MaxDownsampleBufferTargetSize_DEPRECATED.X)
568     Объявляет — constexpr uint32 TargetSizeY = 1;
569     Вызывает DownsampleBufferTarget_DEPRECATED->ResizeTarget(TotalDownsamplePixelCount, TargetSizeY)
578   Иначе
580     Объявляет — const uint32 TargetSizeY = ((TotalDownsamplePixelCount - 1) / MaxDownsampleBufferTargetSize_DEPRECATED.X) + 1;
581     Вызывает DownsampleBufferTarget_DEPRECATED->ResizeTarget(MaxDownsampleBufferTargetSize_DEPRECATED.X, TargetSizeY)
585 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-873027"></a>

## UDMXPixelMappingRendererComponent::AddPixelToDownsampleSet

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 589 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UDMXPixelMappingRendererComponent::AddPixelToDownsampleSet(FDMXPixelMappingDownsamplePixelParamsV2 && InDownsamplePixelParam)
```

AST · строки 589–595

```
593 Объявляет — const FScopeLock Lock(&DownsampleBufferCS_DEPRECATED);
594 Вызывает DownsamplePixelParams_DEPRECATED.Emplace(InDownsamplePixelParam)
```

<a id="sym-873028"></a>

## UDMXPixelMappingRendererComponent::GetDownsamplePixelNum

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 598 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS int32 UDMXPixelMappingRendererComponent::GetDownsamplePixelNum()
```

AST · строки 598–604

```
602 Объявляет — const FScopeLock Lock(&DownsampleBufferCS_DEPRECATED);
603 Возвращает DownsamplePixelParams_DEPRECATED.Num()
```

<a id="sym-873029"></a>

## UDMXPixelMappingRendererComponent::SetDownsampleBuffer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 606 · function

```
void UDMXPixelMappingRendererComponent::SetDownsampleBuffer(TArray<FLinearColor> && InDownsampleBuffer,FIntRect InRect)
```

AST с фрагментами · строки 606–626

```
610 Вызывает check(IsInRenderingThread())
612 Если (!bWasEverRendered_DEPRECATED)
614   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS for (int32 PixelIndex = 0;
615   Операция — PixelIndex < GetTotalDownsamplePixelCount()
615   Фрагмент с неоднозначным синтаксисом — PixelIndex++)
617   Вызывает ResetColorDownsampleBufferPixel(PixelIndex)
619   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS bWasEverRendered_DEPRECATED = true;
624 Объявляет — FScopeLock ScopeLock(&DownsampleBufferCS_DEPRECATED);
625 Записывает в DownsampleBuffer_DEPRECATED значение MoveTemp(InDownsampleBuffer)
```

<a id="sym-873030"></a>

## UDMXPixelMappingRendererComponent::GetDownsampleBufferPixel

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 628 · function

```
bool UDMXPixelMappingRendererComponent::GetDownsampleBufferPixel(const int32 InDownsamplePixelIndex,FLinearColor & OutLinearColor)
```

AST · строки 628–642

```
632 Объявляет — FScopeLock ScopeLock(&DownsampleBufferCS_DEPRECATED);
635 Если (!DownsampleBuffer_DEPRECATED.IsValidIndex(InDownsamplePixelIndex))
637   Возвращает false
640 Записывает в OutLinearColor значение DownsampleBuffer_DEPRECATED[InDownsamplePixelIndex]
641 Возвращает true
```

<a id="sym-873031"></a>

## UDMXPixelMappingRendererComponent::GetDownsampleBufferPixels

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 644 · function

```
bool UDMXPixelMappingRendererComponent::GetDownsampleBufferPixels(const int32 InDownsamplePixelIndexStart,const int32 InDownsamplePixelIndexEnd,TArray<FLinearColor> & OutLinearColors)
```

AST с фрагментами · строки 644–665

```
648 Объявляет — FScopeLock ScopeLock(&DownsampleBufferCS_DEPRECATED);
651 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!IsPixelRangeValid(InDownsamplePixelIndexStart, InDownsamplePixelIndexEnd))
654 Возвращает false
656 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OutLinearColors.Reset(InDownsamplePixelIndexEnd - InDownsamplePixelIndexStart + 1);
659 Цикл — for (int32 PixelIndex = InDownsamplePixelIndexStart; PixelIndex <= InDownsamplePixelIndexEnd; ++PixelIndex)
661   Вызывает OutLinearColors.Add(DownsampleBuffer_DEPRECATED[PixelIndex])
664 Возвращает true
```

<a id="sym-873032"></a>

## UDMXPixelMappingRendererComponent::ResetColorDownsampleBufferPixel

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 667 · function

```
bool UDMXPixelMappingRendererComponent::ResetColorDownsampleBufferPixel(const int32 InDownsamplePixelIndex)
```

AST · строки 667–680

```
671 Объявляет — FScopeLock ScopeLock(&DownsampleBufferCS_DEPRECATED);
673 Если (DownsampleBuffer_DEPRECATED.IsValidIndex(InDownsamplePixelIndex))
675   Записывает в DownsampleBuffer_DEPRECATED[InDownsamplePixelIndex] значение FLinearColor::Black
676   Возвращает true
679 Возвращает false
```

<a id="sym-873033"></a>

## UDMXPixelMappingRendererComponent::ResetColorDownsampleBufferPixels

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 682 · function

```
bool UDMXPixelMappingRendererComponent::ResetColorDownsampleBufferPixels(const int32 InDownsamplePixelIndexStart,const int32 InDownsamplePixelIndexEnd)
```

AST с фрагментами · строки 682–702

```
686 Объявляет — FScopeLock ScopeLock(&DownsampleBufferCS_DEPRECATED);
689 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!IsPixelRangeValid(InDownsamplePixelIndexStart, InDownsamplePixelIndexEnd))
692 Возвращает false
694 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS for (int32 PixelIndex = InDownsamplePixelIndexStart;
696 Операция — PixelIndex <= InDownsamplePixelIndexEnd
696 Фрагмент с неоднозначным синтаксисом — ++PixelIndex)
698 Записывает в DownsampleBuffer_DEPRECATED[PixelIndex] значение FLinearColor::Black
701 Возвращает true
```

<a id="sym-873034"></a>

## UDMXPixelMappingRendererComponent::EmptyDownsampleBuffer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 704 · function

```
void UDMXPixelMappingRendererComponent::EmptyDownsampleBuffer()
```

AST · строки 704–711

```
708 Объявляет — FScopeLock ScopeLock(&DownsampleBufferCS_DEPRECATED);
710 Вызывает DownsampleBuffer_DEPRECATED.Empty()
```

<a id="sym-873035"></a>

## UDMXPixelMappingRendererComponent::GetTotalDownsamplePixelCount

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 713 · function

```
int32 UDMXPixelMappingRendererComponent::GetTotalDownsamplePixelCount()
```

AST · строки 713–733

```
717 Объявляет — FScopeLock ScopeLock(&DownsampleBufferCS_DEPRECATED);
720 Записывает в DownsamplePixelCount_DEPRECATED значение 0
723 Объявляет — constexpr bool bIsRecursive = true;
724 Вызывает ForEachChildOfClass<UDMXPixelMappingOutputComponent>([&](UDMXPixelMappingOutputComponent* InComponent) { if (Cast<UDMXPixelMappingOutputDMXComponent>(InComponent)) { DownsamplePixelCount_DEPRECATED++; } }, bIsRecursive)
732 Возвращает DownsamplePixelCount_DEPRECATED
```

<a id="sym-873036"></a>

## UDMXPixelMappingRendererComponent::GetTotalDownsamplePixelCount::__anond990c8ac0602

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 725 · function

```
UDMXPixelMappingRendererComponent::GetTotalDownsamplePixelCount::__anond990c8ac0602(UDMXPixelMappingOutputComponent* InComponent)
```

Лямбда AST · строки 725–730

```
724 Захват лямбды — [&]
726 Если (Cast<UDMXPixelMappingOutputDMXComponent>(InComponent))
728   Операция — DownsamplePixelCount_DEPRECATED++
```

<a id="sym-873037"></a>

## UDMXPixelMappingRendererComponent::IsPixelRangeValid

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 735 · function

```
bool UDMXPixelMappingRendererComponent::IsPixelRangeValid(const int32 InDownsamplePixelIndexStart,const int32 InDownsamplePixelIndexEnd) const
```

AST · строки 735–749

```
739 Объявляет — FScopeLock ScopeLock(&DownsampleBufferCS_DEPRECATED);
741 Если (InDownsamplePixelIndexEnd >= InDownsamplePixelIndexStart && DownsampleBuffer_DEPRECATED.IsValidIndex(InDownsamplePixelIndexStart) && DownsampleBuffer_DEPRECATED.IsValidIndex(InDownsamplePixelIndexEnd))
745   Возвращает true
748 Возвращает false
```

<a id="sym-873038"></a>

## UDMXPixelMappingRendererComponent::ResizePreviewRenderTarget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 752 · function

```
void UDMXPixelMappingRendererComponent::ResizePreviewRenderTarget(uint32 InSizeX,uint32 InSizeY)
```

AST с фрагментами · строки 752–765

```
755 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UTextureRenderTarget2D* Target = GetPreviewRenderTarget();
758 Если ((InSizeX > 0 && InSizeY > 0) && (Target->SizeX != InSizeX || Target->SizeY != InSizeY))
760   Вызывает check(Target)
761   Вызывает Target->ResizeTarget(InSizeX, InSizeY)
762   Вызывает Target->UpdateResourceImmediate()
764 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-873039"></a>

## UDMXPixelMappingRendererComponent::CreateRenderTarget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 768 · function

```
UTextureRenderTarget2D * UDMXPixelMappingRendererComponent::CreateRenderTarget(const FName & InBaseName)
```

AST · строки 768–779

```
772 Объявляет — const FName TargetName = MakeUniqueObjectName(this, UTextureRenderTarget2D::StaticClass(), InBaseName);
773 Объявляет — UTextureRenderTarget2D* RenderTarget = NewObject<UTextureRenderTarget2D>(this, TargetName);
774 Записывает в RenderTarget->ClearColor значение ClearTextureColor_DEPRECATED
775 Объявляет — constexpr bool bInForceLinearGamma = false;
776 Вызывает RenderTarget->InitCustomFormat(GetSize().X, GetSize().Y, EPixelFormat::PF_B8G8R8A8, bInForceLinearGamma)
778 Возвращает RenderTarget
```

<a id="sym-873040"></a>

## UDMXPixelMappingRootComponent::PostLoad

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRootComponent.cpp, строка 7 · function

```
void UDMXPixelMappingRootComponent::PostLoad()
```

AST · строки 7–17

```
9 Вызывает Super::PostLoad()
11 Вызывает ForEachChildOfClass<UDMXPixelMappingRendererComponent>([this](UDMXPixelMappingRendererComponent* RendererComponent) { CachedRendererComponentsByName.Add(RendererComponent->GetFName(), RendererComponent); }, false)
16 Вызывает GetOnComponentRenamed().AddUObject(this, &UDMXPixelMappingRootComponent::OnComponentRenamed)
```

<a id="sym-873041"></a>

## UDMXPixelMappingRootComponent::PostLoad::__anon3d1dded90102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRootComponent.cpp, строка 12 · function

```
UDMXPixelMappingRootComponent::PostLoad::__anon3d1dded90102(UDMXPixelMappingRendererComponent* RendererComponent)
```

Лямбда AST · строки 12–14

```
11 Захват лямбды — [this]
13 Вызывает CachedRendererComponentsByName.Add(RendererComponent->GetFName(), RendererComponent)
```

<a id="sym-873042"></a>

## UDMXPixelMappingRootComponent::BeginDestroy

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRootComponent.cpp, строка 19 · function

```
void UDMXPixelMappingRootComponent::BeginDestroy()
```

AST · строки 19–25

```
21 Вызывает Super::BeginDestroy()
24 Вызывает Children.Reset()
```

<a id="sym-873043"></a>

## UDMXPixelMappingRootComponent::GetNamePrefix

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRootComponent.cpp, строка 27 · function

```
const FName & UDMXPixelMappingRootComponent::GetNamePrefix()
```

Границы Ctags · строки 27–31

```
29 Объявляет — static FName NamePrefix = TEXT("Root");
30 Возвращает NamePrefix
```

<a id="sym-873044"></a>

## UDMXPixelMappingRootComponent::AddChild

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRootComponent.cpp, строка 33 · function

```
void UDMXPixelMappingRootComponent::AddChild(UDMXPixelMappingBaseComponent * InComponent)
```

AST · строки 33–41

```
35 Вызывает Super::AddChild(InComponent)
37 Если (UDMXPixelMappingRendererComponent* RendererComponent = Cast<UDMXPixelMappingRendererComponent>(InComponent))
39   Вызывает CachedRendererComponentsByName.FindOrAdd(InComponent->GetFName(), RendererComponent)
```

<a id="sym-873045"></a>

## UDMXPixelMappingRootComponent::RemoveChild

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRootComponent.cpp, строка 43 · function

```
void UDMXPixelMappingRootComponent::RemoveChild(UDMXPixelMappingBaseComponent * InComponent)
```

AST · строки 43–48

```
45 Вызывает Super::RemoveChild(InComponent)
47 Вызывает CachedRendererComponentsByName.Remove(InComponent->GetFName())
```

<a id="sym-873046"></a>

## UDMXPixelMappingRootComponent::ResetDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRootComponent.cpp, строка 50 · function

```
void UDMXPixelMappingRootComponent::ResetDMX(EDMXPixelMappingResetDMXMode ResetMode)
```

AST · строки 50–59

```
52 Вызывает ForEachChild([&](UDMXPixelMappingBaseComponent* InComponent) { if (UDMXPixelMappingRendererComponent* Component = Cast<UDMXPixelMappingRendererComponent>(InComponent)) { Component->ResetDMX(ResetMode); } }, false)
```

<a id="sym-873047"></a>

## UDMXPixelMappingRootComponent::ResetDMX::__anon3d1dded90202

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRootComponent.cpp, строка 53 · function

```
UDMXPixelMappingRootComponent::ResetDMX::__anon3d1dded90202(UDMXPixelMappingBaseComponent* InComponent)
```

Лямбда AST · строки 53–58

```
52 Захват лямбды — [&]
54 Если (UDMXPixelMappingRendererComponent* Component = Cast<UDMXPixelMappingRendererComponent>(InComponent))
56   Вызывает Component->ResetDMX(ResetMode)
```

<a id="sym-873048"></a>

## UDMXPixelMappingRootComponent::SendDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRootComponent.cpp, строка 61 · function

```
void UDMXPixelMappingRootComponent::SendDMX()
```

AST · строки 61–70

```
63 Вызывает ForEachChild([&](UDMXPixelMappingBaseComponent* InComponent) { if (UDMXPixelMappingRendererComponent* Component = Cast<UDMXPixelMappingRendererComponent>(InComponent)) { Component->SendDMX(); } }, false)
```

<a id="sym-873049"></a>

## UDMXPixelMappingRootComponent::SendDMX::__anon3d1dded90302

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRootComponent.cpp, строка 64 · function

```
UDMXPixelMappingRootComponent::SendDMX::__anon3d1dded90302(UDMXPixelMappingBaseComponent* InComponent)
```

Лямбда AST · строки 64–69

```
63 Захват лямбды — [&]
65 Если (UDMXPixelMappingRendererComponent* Component = Cast<UDMXPixelMappingRendererComponent>(InComponent))
67   Вызывает Component->SendDMX()
```

<a id="sym-873050"></a>

## UDMXPixelMappingRootComponent::Render

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRootComponent.cpp, строка 72 · function

```
void UDMXPixelMappingRootComponent::Render()
```

AST · строки 72–88

```
75 Если (LastRenderedFrameNumber < GFrameNumber || GFrameNumber == 0)
78   Записывает в LastRenderedFrameNumber значение GFrameNumber
80   Вызывает ForEachChild([&](UDMXPixelMappingBaseComponent* InComponent) { if (UDMXPixelMappingRendererComponent* Component = Cast<UDMXPixelMappingRendererComponent>(InComponent)) { Component->Render(); } }, false)
```

<a id="sym-873051"></a>

## UDMXPixelMappingRootComponent::Render::__anon3d1dded90402

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRootComponent.cpp, строка 81 · function

```
UDMXPixelMappingRootComponent::Render::__anon3d1dded90402(UDMXPixelMappingBaseComponent* InComponent)
```

Лямбда AST · строки 81–86

```
80 Захват лямбды — [&]
82 Если (UDMXPixelMappingRendererComponent* Component = Cast<UDMXPixelMappingRendererComponent>(InComponent))
84   Вызывает Component->Render()
```

<a id="sym-873052"></a>

## UDMXPixelMappingRootComponent::RenderAndSendDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRootComponent.cpp, строка 90 · function

```
void UDMXPixelMappingRootComponent::RenderAndSendDMX()
```

AST · строки 90–94

```
92 Вызывает Render()
93 Вызывает SendDMX()
```

<a id="sym-873053"></a>

## UDMXPixelMappingRootComponent::CanBeMovedTo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRootComponent.cpp, строка 96 · function

```
bool UDMXPixelMappingRootComponent::CanBeMovedTo(const UDMXPixelMappingBaseComponent * Component) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–99

```
98 Возвращает false
```

<a id="sym-873054"></a>

## UDMXPixelMappingRootComponent::FindRendererComponentByName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRootComponent.cpp, строка 101 · function

```
UDMXPixelMappingRendererComponent * UDMXPixelMappingRootComponent::FindRendererComponentByName(const FName & Name) const
```

AST · строки 101–109

```
103 Если (const TObjectPtr<UDMXPixelMappingRendererComponent>* RendererComponentPtr = CachedRendererComponentsByName.Find(Name))
105   Возвращает *RendererComponentPtr
108 Возвращает nullptr
```

<a id="sym-873055"></a>

## UDMXPixelMappingRootComponent::OnComponentRenamed

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRootComponent.cpp, строка 111 · function

```
void UDMXPixelMappingRootComponent::OnComponentRenamed(UDMXPixelMappingBaseComponent * RenamedComponent)
```

AST · строки 111–118

```
113 Вызывает CachedRendererComponentsByName.Reset()
114 Вызывает ForEachChildOfClass<UDMXPixelMappingRendererComponent>([this](UDMXPixelMappingRendererComponent* RendererComponent) { CachedRendererComponentsByName.Add(RendererComponent->GetFName(), RendererComponent); }, false)
```

<a id="sym-873056"></a>

## UDMXPixelMappingRootComponent::OnComponentRenamed::__anon3d1dded90502

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRootComponent.cpp, строка 115 · function

```
UDMXPixelMappingRootComponent::OnComponentRenamed::__anon3d1dded90502(UDMXPixelMappingRendererComponent* RendererComponent)
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — [this]
116 Вызывает CachedRendererComponentsByName.Add(RendererComponent->GetFName(), RendererComponent)
```

<a id="sym-873057"></a>

## UDMXPixelMappingRootComponent::GetUserName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRootComponent.cpp, строка 120 · function

```
FString UDMXPixelMappingRootComponent::GetUserName() const
```

AST · строки 120–130

```
122 Если (UserName.IsEmpty())
124   Возвращает GetOuter()->GetName()
126 Иначе
128   Возвращает UserName
```

<a id="sym-873058"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::UDEPRECATED_DMXPixelMappingScreenComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingScreenComponent.cpp, строка 33 · function

```
UDEPRECATED_DMXPixelMappingScreenComponent::UDEPRECATED_DMXPixelMappingScreenComponent()
```

AST · строки 33–49

```
34 Инициализирует — : bSendToAllOutputPorts(true)
36 Вызывает SetSize(FVector2D(500.f, 500.f))
38 Записывает в NumXCells значение 10
39 Записывает в NumYCells значение 10
41 Записывает в PixelFormat значение EDMXCellFormat::PF_RGB
42 Записывает в bIgnoreAlphaChannel значение true
44 Записывает в LocalUniverse значение 1
45 Записывает в StartAddress значение 1
46 Записывает в PixelIntensity значение 1
47 Записывает в AlphaIntensity значение 1
48 Записывает в Distribution значение EDMXPixelMappingDistribution::TopLeftToRight
```

<a id="sym-873059"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::PostEditChangeChainProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingScreenComponent.cpp, строка 52 · function

```
void UDEPRECATED_DMXPixelMappingScreenComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

AST · строки 52–98

```
55 Вызывает Super::PostEditChangeChainProperty(PropertyChangedChainEvent)
57 Если (PropertyChangedChainEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UDEPRECATED_DMXPixelMappingScreenComponent, OutputPortReferences))
60   Вызывает OutputPorts.Reset()
61   Перебор — for (const FDMXOutputPortReference& OutputPortReference : OutputPortReferences)
63     Объявляет — const FDMXOutputPortSharedRef* OutputPortPtr = FDMXPortManager::Get().GetOutputPorts().FindByPredicate([&OutputPortReference](const FDMXOutputPortSharedRef& OutputPort) { return OutputPort->GetPortGuid() == OutputPortReference.GetPortGuid(); });
67     Если (OutputPortPtr)
69       Вызывает OutputPorts.Add(*OutputPortPtr)
74 Если (PropertyChangedChainEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UDEPRECATED_DMXPixelMappingScreenComponent, NumXCells) || PropertyChangedChainEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UDEPRECATED_DMXPixelMappingScreenComponent, NumYCells) || PropertyChangedChainEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UDEPRECATED_DMXPixelMappingScreenComponent, LocalUniverse) || PropertyChangedChainEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UDEPRECATED_DMXPixelMappingScreenComponent, StartAddress) || PropertyChangedChainEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UDEPRECATED_DMXPixelMappingScreenComponent, Distribution) || PropertyChangedChainEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UDEPRECATED_DMXPixelMappingScreenComponent, PixelFormat) || PropertyChangedChainEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UDEPRECATED_DMXPixelMappingScreenComponent, bShowAddresses) || PropertyChangedChainEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UDEPRECATED_DMXPixelMappingScreenComponent, bShowUniverse))
83   Если (ScreenComponentBox.IsValid())
85     Объявляет — FDMXPixelMappingScreenComponentGridParams GridParams;
86     Записывает в GridParams.bShowAddresses значение bShowAddresses
87     Записывает в GridParams.bShowUniverse значение bShowUniverse
88     Записывает в GridParams.Distribution значение Distribution
89     Записывает в GridParams.NumXCells значение NumXCells
90     Записывает в GridParams.NumYCells значение NumYCells
91     Записывает в GridParams.PixelFormat значение PixelFormat
92     Записывает в GridParams.LocalUniverse значение LocalUniverse
93     Записывает в GridParams.StartAddress значение StartAddress
95     Вызывает ScreenComponentBox->RebuildGrid(GridParams)
```

<a id="sym-873060"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::PostEditChangeChainProperty::__anon60eba2f50102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingScreenComponent.cpp, строка 63 · function

```
UDEPRECATED_DMXPixelMappingScreenComponent::PostEditChangeChainProperty::__anon60eba2f50102(const FDMXOutputPortSharedRef& OutputPort)
```

Лямбда AST · строки 63–65

```
63 Захват лямбды — [&OutputPortReference]
64 Возвращает OutputPort->GetPortGuid() == OutputPortReference.GetPortGuid()
```

<a id="sym-873061"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::GetPaletteCategory

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingScreenComponent.cpp, строка 102 · function

```
const FText UDEPRECATED_DMXPixelMappingScreenComponent::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Common", "Common". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает LOCTEXT("Common", "Common")
```

<a id="sym-873062"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::GetNamePrefix

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingScreenComponent.cpp, строка 108 · function

```
const FName & UDEPRECATED_DMXPixelMappingScreenComponent::GetNamePrefix()
```

Границы Ctags · строки 108–112

```
110 Объявляет — static FName NamePrefix = TEXT("DEPRECATED DMX Screen");
111 Возвращает NamePrefix
```

<a id="sym-873063"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::AddColorToSendBuffer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingScreenComponent.cpp, строка 114 · function

```
void UDEPRECATED_DMXPixelMappingScreenComponent::AddColorToSendBuffer(const FColor & InColor,TArray<uint8> & OutDMXSendBuffer)
```

AST · строки 114–210

```
116 Если (PixelFormat == EDMXCellFormat::PF_R)
118   Вызывает OutDMXSendBuffer.Add(InColor.R)
120 Иначе
120   Если (PixelFormat == EDMXCellFormat::PF_G)
122     Вызывает OutDMXSendBuffer.Add(InColor.G)
124   Иначе
124     Если (PixelFormat == EDMXCellFormat::PF_B)
126       Вызывает OutDMXSendBuffer.Add(InColor.B)
128     Иначе
128       Если (PixelFormat == EDMXCellFormat::PF_RG)
130         Вызывает OutDMXSendBuffer.Add(InColor.R)
131         Вызывает OutDMXSendBuffer.Add(InColor.G)
133       Иначе
133         Если (PixelFormat == EDMXCellFormat::PF_RB)
135           Вызывает OutDMXSendBuffer.Add(InColor.R)
136           Вызывает OutDMXSendBuffer.Add(InColor.B)
138         Иначе
138           Если (PixelFormat == EDMXCellFormat::PF_GB)
140             Вызывает OutDMXSendBuffer.Add(InColor.G)
141             Вызывает OutDMXSendBuffer.Add(InColor.B)
143           Иначе
143             Если (PixelFormat == EDMXCellFormat::PF_GR)
145               Вызывает OutDMXSendBuffer.Add(InColor.G)
146               Вызывает OutDMXSendBuffer.Add(InColor.R)
148             Иначе
148               Если (PixelFormat == EDMXCellFormat::PF_BR)
150                 Вызывает OutDMXSendBuffer.Add(InColor.B)
151                 Вызывает OutDMXSendBuffer.Add(InColor.R)
153               Иначе
153                 Если (PixelFormat == EDMXCellFormat::PF_BG)
155                   Вызывает OutDMXSendBuffer.Add(InColor.B)
156                   Вызывает OutDMXSendBuffer.Add(InColor.G)
158                 Иначе
158                   Если (PixelFormat == EDMXCellFormat::PF_RGB)
160                     Вызывает OutDMXSendBuffer.Add(InColor.R)
161                     Вызывает OutDMXSendBuffer.Add(InColor.G)
162                     Вызывает OutDMXSendBuffer.Add(InColor.B)
164                   Иначе
164                     Если (PixelFormat == EDMXCellFormat::PF_BRG)
166                       Вызывает OutDMXSendBuffer.Add(InColor.B)
167                       Вызывает OutDMXSendBuffer.Add(InColor.R)
168                       Вызывает OutDMXSendBuffer.Add(InColor.G)
170                     Иначе
170                       Если (PixelFormat == EDMXCellFormat::PF_GRB)
172                         Вызывает OutDMXSendBuffer.Add(InColor.G)
173                         Вызывает OutDMXSendBuffer.Add(InColor.R)
174                         Вызывает OutDMXSendBuffer.Add(InColor.B)
176                       Иначе
176                         Если (PixelFormat == EDMXCellFormat::PF_GBR)
178                           Вызывает OutDMXSendBuffer.Add(InColor.G)
179                           Вызывает OutDMXSendBuffer.Add(InColor.B)
180                           Вызывает OutDMXSendBuffer.Add(InColor.R)
182                         Иначе
182                           Если (PixelFormat == EDMXCellFormat::PF_RGBA)
184                             Вызывает OutDMXSendBuffer.Add(InColor.R)
185                             Вызывает OutDMXSendBuffer.Add(InColor.G)
186                             Вызывает OutDMXSendBuffer.Add(InColor.B)
187                             Вызывает OutDMXSendBuffer.Add(bIgnoreAlphaChannel ? 0 : InColor.A)
189                           Иначе
189                             Если (PixelFormat == EDMXCellFormat::PF_GBRA)
191                               Вызывает OutDMXSendBuffer.Add(InColor.G)
192                               Вызывает OutDMXSendBuffer.Add(InColor.B)
193                               Вызывает OutDMXSendBuffer.Add(InColor.R)
194                               Вызывает OutDMXSendBuffer.Add(bIgnoreAlphaChannel ? 0 : InColor.A)
196                             Иначе
196                               Если (PixelFormat == EDMXCellFormat::PF_BRGA)
198                                 Вызывает OutDMXSendBuffer.Add(InColor.B)
199                                 Вызывает OutDMXSendBuffer.Add(InColor.R)
200                                 Вызывает OutDMXSendBuffer.Add(InColor.G)
201                                 Вызывает OutDMXSendBuffer.Add(bIgnoreAlphaChannel ? 0 : InColor.A)
203                               Иначе
203                                 Если (PixelFormat == EDMXCellFormat::PF_GRBA)
205                                   Вызывает OutDMXSendBuffer.Add(InColor.G)
206                                   Вызывает OutDMXSendBuffer.Add(InColor.R)
207                                   Вызывает OutDMXSendBuffer.Add(InColor.B)
208                                   Вызывает OutDMXSendBuffer.Add(bIgnoreAlphaChannel ? 0 : InColor.A)
```

<a id="sym-873064"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::GetRendererComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingScreenComponent.cpp, строка 212 · function

```
UDMXPixelMappingRendererComponent * UDEPRECATED_DMXPixelMappingScreenComponent::GetRendererComponent() const
```

AST · строки 212–215

```
214 Возвращает Cast<UDMXPixelMappingRendererComponent>(GetParent())
```

<a id="sym-873065"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::SendDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingScreenComponent.cpp, строка 217 · function

```
void UDEPRECATED_DMXPixelMappingScreenComponent::SendDMX()
```

AST · строки 217–316

```
219 Вызывает SCOPE_CYCLE_COUNTER(STAT_DMXPixelMaping_SendScreen)
221 Объявляет — UDMXPixelMappingRendererComponent* RendererComponent = GetRendererComponent();
222 Если (!ensure(RendererComponent))
224   Завершает вызов без значения
227 Если (LocalUniverse < 0)
229   Вызывает UE_LOGF(LogDMXPixelMappingRuntime, Warning, "LocalUniverse < 0")
230   Завершает вызов без значения
234 Объявляет — auto SendDMXToPorts = [this](int32 InUniverseID, const TMap<int32, uint8>& InChannelToValueMap) { if (bSendToAllOutputPorts) { for (const FDMXOutputPortSharedRef& OutputPort : FDMXPortManager::Get().GetOutputPorts()) { OutputPort->SendDMX(InUniverseID, InChannelToValueMap); } } else { for (const FDMXOutputPortSharedRef& OutputPort : OutputPorts) { OutputPort->SendDMX(InUniverseID, InChannelToValueMap); } } };
252 Объявляет — TArray<FLinearColor> UnsortedList;
253 Если (RendererComponent->GetDownsampleBufferPixels(PixelDownsamplePositionRange.Key, PixelDownsamplePositionRange.Value, UnsortedList))
255   Объявляет — TArray<FLinearColor> SortedList;
256   Вызывает SortedList.Reserve(UnsortedList.Num())
257   Вызывает FDMXPixelMappingUtils::TextureDistributionSort<FLinearColor>(Distribution, NumXCells, NumYCells, UnsortedList, SortedList)
260   Если (!FDMXPixelMappingUtils::CanFitCellIntoChannels(PixelFormat, StartAddress))
262     Завершает вызов без значения
266   Объявляет — TArray<uint8> SendBuffer;
267   Перебор — for (const FLinearColor& LinearColor : SortedList)
269     Объявляет — constexpr bool bUseSRGB = true;
270     Объявляет — FColor Color = LinearColor.ToFColor(bUseSRGB);
272     Объявляет — const float MaxValue = 255.f;
273     Записывает в Color.R значение static_cast<uint8>(FMath::Min(Color.R * PixelIntensity, MaxValue))
274     Записывает в Color.G значение static_cast<uint8>(FMath::Min(Color.G * PixelIntensity, MaxValue))
275     Записывает в Color.B значение static_cast<uint8>(FMath::Min(Color.B * PixelIntensity, MaxValue))
276     Записывает в Color.A значение static_cast<uint8>(FMath::Min(Color.A * AlphaIntensity, MaxValue))
276     Операция — ;
277     Вызывает AddColorToSendBuffer(Color, SendBuffer)
281   Объявляет — const uint32 UniverseMaxChannels = FDMXPixelMappingUtils::GetUniverseMaxChannels(PixelFormat, StartAddress);
282   Объявляет — uint32 SendDMXIndex = StartAddress;
283   Объявляет — int32 UniverseToSend = LocalUniverse;
284   Объявляет — const int32 SendBufferNum = SendBuffer.Num();
285   Объявляет — TMap<int32, uint8> ChannelToValueMap;
286   Цикл — for (int32 FragmentMapIndex = 0; FragmentMapIndex < SendBufferNum; FragmentMapIndex++)
289     Если (SendDMXIndex > UniverseMaxChannels)
291       Вызывает SendDMXToPorts(UniverseToSend, ChannelToValueMap)
294       Вызывает ChannelToValueMap.Empty()
295       Записывает в SendDMXIndex значение StartAddress
296       Операция — UniverseToSend++
300     Вызывает ChannelToValueMap.Add(SendDMXIndex, SendBuffer[FragmentMapIndex])
301     Если (!ensureMsgf(SendDMXIndex < UniverseMaxChannels || SendDMXIndex > 0, TEXT("Pixel Mapping Screen Component trying to send out of universe range.")))
303       Выходит из ближайшего цикла или switch — break;
307     Если ((SendBufferNum > FragmentMapIndex + 1) == false)
309       Вызывает SendDMXToPorts(UniverseToSend, ChannelToValueMap)
310       Выходит из ближайшего цикла или switch — break;
313     Операция — SendDMXIndex++
```

<a id="sym-873066"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::SendDMX::__anon60eba2f50202

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingScreenComponent.cpp, строка 235 · function

```
UDEPRECATED_DMXPixelMappingScreenComponent::SendDMX::__anon60eba2f50202(int32 InUniverseID, const TMap<int32, uint8>& InChannelToValueMap)
```

Лямбда AST · строки 235–250

```
234 Захват лямбды — [this]
236 Если (bSendToAllOutputPorts)
238   Перебор — for (const FDMXOutputPortSharedRef& OutputPort : FDMXPortManager::Get().GetOutputPorts())
240     Вызывает OutputPort->SendDMX(InUniverseID, InChannelToValueMap)
243 Иначе
245   Перебор — for (const FDMXOutputPortSharedRef& OutputPort : OutputPorts)
247     Вызывает OutputPort->SendDMX(InUniverseID, InChannelToValueMap)
```

<a id="sym-873067"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::QueueDownsample

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingScreenComponent.cpp, строка 318 · function

```
void UDEPRECATED_DMXPixelMappingScreenComponent::QueueDownsample()
```

AST · строки 318–371

```
321 Объявляет — UDMXPixelMappingRendererComponent* RendererComponent = GetRendererComponent();
322 Если (!ensure(RendererComponent))
324   Завершает вызов без значения
327 Объявляет — UTexture* InputTexture = RendererComponent->GetRenderedInputTexture();
328 Если (!ensure(InputTexture))
330   Завершает вызов без значения
333 Объявляет — const uint32 TextureSizeX = InputTexture->GetResource()->GetSizeX();
334 Объявляет — const uint32 TextureSizeY = InputTexture->GetResource()->GetSizeY();
335 Вызывает check(TextureSizeX > 0 && TextureSizeY > 0)
337 Объявляет — constexpr bool bStaticCalculateUV = true;
338 Объявляет — const FVector2D SizePixel(GetSize().X / NumXCells, GetSize().Y / NumYCells);
339 Объявляет — const FVector2D UVSize(SizePixel.X / TextureSizeX, SizePixel.Y / TextureSizeY);
340 Объявляет — const FVector2D UVCellSize = UVSize / 2.f;
341 Объявляет — const int32 PixelNum = NumXCells * NumYCells;
342 Объявляет — const FVector4 PixelFactor(1.f, 1.f, 1.f, 1.f);
343 Объявляет — const FIntVector4 InvertPixel(0);
346 Записывает в PixelDownsamplePositionRange.Key значение RendererComponent->GetDownsamplePixelNum()
348 Объявляет — int32 IterationCount = 0;
349 Вызывает ForEachPixel([&](const int32 InXYIndex, const int32 XIndex, const int32 YIndex) { const FIntPoint PixelPosition = RendererComponent->GetPixelPosition(InXYIndex + PixelDownsamplePositionRange.Key); const FVector2D UV = FVector2D((GetPosition().X + SizePixel.X * XIndex) / TextureSizeX, (GetPosition().Y + SizePixel.Y * YIndex) / TextureSizeY); FDMXPixelMappingDownsamplePixelParamsV2 DownsamplePixelParam { PixelPosition, UV, UVSize, UVCellSize, CellBlendingQuality, bStaticCalculateUV }; RendererComponent->AddPixelToDownsampleSet(MoveTemp(DownsamplePixelParam)); IterationCount = InXYIndex; })
370 Записывает в PixelDownsamplePositionRange.Value значение PixelDownsamplePositionRange.Key + IterationCount
```

<a id="sym-873068"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::QueueDownsample::__anon60eba2f50302

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingScreenComponent.cpp, строка 350 · function

```
UDEPRECATED_DMXPixelMappingScreenComponent::QueueDownsample::__anon60eba2f50302(const int32 InXYIndex, const int32 XIndex, const int32 YIndex)
```

Лямбда AST · строки 350–367

```
349 Захват лямбды — [&]
351 Объявляет — const FIntPoint PixelPosition = RendererComponent->GetPixelPosition(InXYIndex + PixelDownsamplePositionRange.Key);
352 Объявляет — const FVector2D UV = FVector2D((GetPosition().X + SizePixel.X * XIndex) / TextureSizeX, (GetPosition().Y + SizePixel.Y * YIndex) / TextureSizeY);
354 Объявляет — FDMXPixelMappingDownsamplePixelParamsV2 DownsamplePixelParam { PixelPosition, UV, UVSize, UVCellSize, CellBlendingQuality, bStaticCalculateUV };
364 Вызывает RendererComponent->AddPixelToDownsampleSet(MoveTemp(DownsamplePixelParam))
366 Записывает в IterationCount значение InXYIndex
```

<a id="sym-873069"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::RenderWithInputAndSendDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingScreenComponent.cpp, строка 373 · function

```
void UDEPRECATED_DMXPixelMappingScreenComponent::RenderWithInputAndSendDMX()
```

Передаёт управление RenderAndSendDMX без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 373–377

```
376 Вызывает RenderAndSendDMX()
```

<a id="sym-873070"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::CanBeMovedTo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingScreenComponent.cpp, строка 379 · function

```
bool UDEPRECATED_DMXPixelMappingScreenComponent::CanBeMovedTo(const UDMXPixelMappingBaseComponent * Component) const
```

AST · строки 379–382

```
381 Возвращает Component && Component->IsA<UDMXPixelMappingRendererComponent>()
```

<a id="sym-873071"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::GetScreenPixelSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingScreenComponent.cpp, строка 384 · function

```
const FVector2D UDEPRECATED_DMXPixelMappingScreenComponent::GetScreenPixelSize() const
```

AST · строки 384–387

```
386 Возвращает FVector2D(GetSize().X / NumXCells, GetSize().Y / NumYCells)
```

<a id="sym-873072"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::ForEachPixel

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingScreenComponent.cpp, строка 389 · function

```
void UDEPRECATED_DMXPixelMappingScreenComponent::ForEachPixel(ForEachPixelCallback InCallback)
```

AST · строки 389–400

```
391 Объявляет — int32 IndexXY = 0;
392 Цикл — for (int32 NumYIndex = 0; NumYIndex < NumYCells; ++NumYIndex)
394   Цикл — for (int32 NumXIndex = 0; NumXIndex < NumXCells; ++NumXIndex)
396     Вызывает InCallback(IndexXY, NumXIndex, NumYIndex)
397     Операция — IndexXY++
```

<a id="sym-873073"></a>

## UDMXPixelMapping::UDMXPixelMapping

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMapping.cpp, строка 20 · function

```
UDMXPixelMapping::UDMXPixelMapping()
```

AST · строки 20–26

```
21 Инициализирует — : ResetDMXMode(EDMXPixelMappingResetDMXMode::DoNotSendValues)
23 Ветка препроцессора — #if WITH_EDITOR
24   Записывает в SnapGridColor значение FLinearColor::White.CopyWithNewOpacity(.12f)
```

<a id="sym-873074"></a>

## UDMXPixelMapping::StartSendingDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMapping.cpp, строка 28 · function

```
void UDMXPixelMapping::StartSendingDMX()
```

AST · строки 28–32

```
30 Записывает в bIsPaused значение false
31 Записывает в bIsSendingDMX значение true
```

<a id="sym-873075"></a>

## UDMXPixelMapping::StopSendingDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMapping.cpp, строка 34 · function

```
void UDMXPixelMapping::StopSendingDMX()
```

AST · строки 34–43

```
36 Если (RootComponent)
38   Вызывает RootComponent->ResetDMX(ResetDMXMode)
41 Записывает в bIsPaused значение false
42 Записывает в bIsSendingDMX значение false
```

<a id="sym-873076"></a>

## UDMXPixelMapping::PauseSendingDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMapping.cpp, строка 45 · function

```
void UDMXPixelMapping::PauseSendingDMX()
```

AST · строки 45–49

```
47 Записывает в bIsPaused значение true
48 Записывает в bIsSendingDMX значение false
```

<a id="sym-873077"></a>

## UDMXPixelMapping::Serialize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMapping.cpp, строка 51 · function

```
void UDMXPixelMapping::Serialize(FArchive & Ar)
```

AST · строки 51–56

```
53 Вызывает Super::Serialize(Ar)
55 Вызывает Ar.UsingCustomVersion(FDMXPixelMappingMainStreamObjectVersion::GUID)
```

<a id="sym-873078"></a>

## UDMXPixelMapping::PostLoad

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMapping.cpp, строка 58 · function

```
void UDMXPixelMapping::PostLoad()
```

AST · строки 58–63

```
60 Вызывает Super::PostLoad()
62 Вызывает CreateOrLoadObjects()
```

<a id="sym-873079"></a>

## UDMXPixelMapping::PreloadWithChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMapping.cpp, строка 65 · function

```
void UDMXPixelMapping::PreloadWithChildren()
```

AST · строки 65–76

```
67 Вызывает ConditionalPreload()
69 Вызывает ForEachComponent([this](UDMXPixelMappingBaseComponent* InComponent) { if (InComponent) { InComponent->ConditionalPreload(); } })
```

<a id="sym-873080"></a>

## UDMXPixelMapping::PreloadWithChildren::__anon5fd6d60d0102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMapping.cpp, строка 70 · function

```
UDMXPixelMapping::PreloadWithChildren::__anon5fd6d60d0102(UDMXPixelMappingBaseComponent* InComponent)
```

Лямбда AST · строки 70–75

```
69 Захват лямбды — [this]
71 Если (InComponent)
73   Вызывает InComponent->ConditionalPreload()
```

<a id="sym-873081"></a>

## UDMXPixelMapping::DestroyInvalidComponents

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMapping.cpp, строка 78 · function

```
void UDMXPixelMapping::DestroyInvalidComponents()
```

AST · строки 78–102

```
80 Объявляет — TArray<UDMXPixelMappingBaseComponent*> CachedComponents;
81 Вызывает ForEachComponent([&CachedComponents](UDMXPixelMappingBaseComponent* InComponent) { CachedComponents.Add(InComponent); })
86 Перебор — for (UDMXPixelMappingBaseComponent* Component : CachedComponents)
88   Если (!Component->ValidateProperties())
90     Объявляет — TArray<UDMXPixelMappingBaseComponent*> CachedChildren = Component->Children;
91     Перебор — for (UDMXPixelMappingBaseComponent* Child : CachedChildren)
93       Вызывает Component->RemoveChild(Child)
96     Если (Component->GetParent())
98       Вызывает Component->GetParent()->RemoveChild(Component)
```

<a id="sym-873082"></a>

## UDMXPixelMapping::DestroyInvalidComponents::__anon5fd6d60d0202

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMapping.cpp, строка 82 · function

```
UDMXPixelMapping::DestroyInvalidComponents::__anon5fd6d60d0202(UDMXPixelMappingBaseComponent* InComponent)
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — [&CachedComponents]
83 Вызывает CachedComponents.Add(InComponent)
```

<a id="sym-873083"></a>

## UDMXPixelMapping::CreateOrLoadObjects

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMapping.cpp, строка 104 · function

```
void UDMXPixelMapping::CreateOrLoadObjects()
```

AST · строки 104–114

```
107 Если (RootComponent == nullptr)
109   Объявляет — UDMXPixelMappingRootComponent* DefaultComponent = UDMXPixelMappingRootComponent::StaticClass()->GetDefaultObject<UDMXPixelMappingRootComponent>();
110   Объявляет — FName UniqueName = MakeUniqueObjectName(this, UDMXPixelMappingRootComponent::StaticClass(), DefaultComponent->GetNamePrefix());
112   Записывает в RootComponent значение NewObject<UDMXPixelMappingRootComponent>(this, UDMXPixelMappingRootComponent::StaticClass(), UniqueName, RF_Transactional)
```

<a id="sym-873084"></a>

## UDMXPixelMapping::FindComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMapping.cpp, строка 116 · function

```
UDMXPixelMappingBaseComponent * UDMXPixelMapping::FindComponent(UDMXEntityFixturePatch * FixturePatch) const
```

AST · строки 116–148

```
118 Если (!FixturePatch || !FixturePatch->IsValidLowLevel())
120   Возвращает nullptr
123 Объявляет — UDMXPixelMappingBaseComponent* Component = nullptr;
125 Вызывает ForEachComponent([&Component, FixturePatch](UDMXPixelMappingBaseComponent* InComponent) { if (UDMXPixelMappingFixtureGroupItemComponent* GroupItemComponent = Cast<UDMXPixelMappingFixtureGroupItemComponent>(InComponent)) { if (GroupItemComponent->IsValidLowLevel() && GroupItemComponent->FixturePatchRef.GetFixturePatch() == FixturePatch) { Component = GroupItemComponent; return; } } else if (UDMXPixelMappingMatrixCellComponent* MatrixCellComponent = Cast<UDMXPixelMappingMatrixCellComponent>(InComponent)) { if (UDMXPixelMappingMatrixComponent* ParentMatrixComponent = Cast<UDMXPixelMappingMatrixComponent>(InComponent)) { if (MatrixCellComponent->IsValidLowLevel() && ParentMatrixComponent->FixturePatchRef == FixturePatch) { Component = MatrixCellComponent; return; } } } })
147 Возвращает Component
```

<a id="sym-873085"></a>

## UDMXPixelMapping::FindComponent::__anon5fd6d60d0302

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMapping.cpp, строка 125 · function

```
UDMXPixelMapping::FindComponent::__anon5fd6d60d0302(UDMXPixelMappingBaseComponent* InComponent)
```

Лямбда AST · строки 125–145

```
125 Захват лямбды — [&Component, FixturePatch]
126 Если (UDMXPixelMappingFixtureGroupItemComponent* GroupItemComponent = Cast<UDMXPixelMappingFixtureGroupItemComponent>(InComponent))
128   Если (GroupItemComponent->IsValidLowLevel() && GroupItemComponent->FixturePatchRef.GetFixturePatch() == FixturePatch)
130     Записывает в Component значение GroupItemComponent
131     Завершает вызов без значения
134 Иначе
134   Если (UDMXPixelMappingMatrixCellComponent* MatrixCellComponent = Cast<UDMXPixelMappingMatrixCellComponent>(InComponent))
136     Если (UDMXPixelMappingMatrixComponent* ParentMatrixComponent = Cast<UDMXPixelMappingMatrixComponent>(InComponent))
138       Если (MatrixCellComponent->IsValidLowLevel() && ParentMatrixComponent->FixturePatchRef == FixturePatch)
140         Записывает в Component значение MatrixCellComponent
141         Завершает вызов без значения
```

<a id="sym-873086"></a>

## UDMXPixelMapping::FindComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMapping.cpp, строка 150 · function

```
UDMXPixelMappingBaseComponent * UDMXPixelMapping::FindComponent(const FName & InName) const
```

AST · строки 150–162

```
152 Объявляет — UDMXPixelMappingBaseComponent* FoundComponent = nullptr;
154 Вызывает ForEachComponent([&](UDMXPixelMappingBaseComponent* InComponent) { if (InComponent->GetFName() == InName) { FoundComponent = InComponent; } })
161 Возвращает FoundComponent
```

<a id="sym-873087"></a>

## UDMXPixelMapping::FindComponent::__anon5fd6d60d0402

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMapping.cpp, строка 154 · function

```
UDMXPixelMapping::FindComponent::__anon5fd6d60d0402(UDMXPixelMappingBaseComponent* InComponent)
```

Лямбда AST · строки 154–159

```
154 Захват лямбды — [&]
155 Если (InComponent->GetFName() == InName)
157   Записывает в FoundComponent значение InComponent
```

<a id="sym-873088"></a>

## UDMXPixelMapping::RemoveComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMapping.cpp, строка 164 · function

```
void UDMXPixelMapping::RemoveComponent(UDMXPixelMappingBaseComponent * InComponent)
```

AST · строки 164–182

```
166 Вызывает ensureMsgf(InComponent, TEXT("Trying to remove invalid component."))
168 Если (InComponent)
170   Ветка препроцессора — #if WITH_EDITOR
171     Вызывает ensureMsgf(InComponent->GetParent(), TEXT("Trying to remove component %s but it has no valid parent."), *InComponent->GetUserName())
174   Если (UDMXPixelMappingBaseComponent* Parent = InComponent->GetParent())
176     Если (InComponent && InComponent != RootComponent)
178       Вызывает Parent->RemoveChild(InComponent)
```

<a id="sym-873089"></a>

## UDMXPixelMapping::GetTickableTickType

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMapping.cpp, строка 184 · function

```
ETickableTickType UDMXPixelMapping::GetTickableTickType() const
```

AST · строки 184–187

```
186 Возвращает ETickableTickType::Conditional
```

<a id="sym-873090"></a>

## UDMXPixelMapping::IsTickable

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMapping.cpp, строка 189 · function

```
bool UDMXPixelMapping::IsTickable() const
```

AST · строки 189–192

```
191 Возвращает bIsSendingDMX && !bIsPaused
```

<a id="sym-873091"></a>

## UDMXPixelMapping::Tick

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMapping.cpp, строка 194 · function

```
void UDMXPixelMapping::Tick(float DeltaTime)
```

AST · строки 194–206

```
196 Объявляет — TArray<UDMXPixelMappingRendererComponent*> RendererComponents;
197 Вызывает GetAllComponentsOfClass<UDMXPixelMappingRendererComponent>(RendererComponents)
199 Перебор — for (UDMXPixelMappingRendererComponent* RendererComponent : RendererComponents)
201   Если (RendererComponent)
203     Вызывает RendererComponent->RenderAndSendDMX()
```

<a id="sym-873092"></a>

## UDMXPixelMapping::ForEachComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMapping.cpp, строка 208 · function

```
void UDMXPixelMapping::ForEachComponent(TComponentPredicate Predicate) const
```

AST · строки 208–216

```
210 Если (RootComponent)
212   Вызывает Predicate(RootComponent)
214   Вызывает UDMXPixelMappingBaseComponent::ForComponentAndChildren(RootComponent, Predicate)
```

<a id="sym-873093"></a>

## ADMXPixelMappingActor::ADMXPixelMappingActor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMappingActor.cpp, строка 9 · function

```
ADMXPixelMappingActor::ADMXPixelMappingActor()
```

AST · строки 9–13

```
11 Записывает в RootSceneComponent значение CreateDefaultSubobject<USceneComponent>("SceneComponent")
12 Записывает в RootComponent значение RootSceneComponent
```

<a id="sym-873094"></a>

## ADMXPixelMappingActor::SetPixelMapping

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMappingActor.cpp, строка 15 · function

```
void ADMXPixelMappingActor::SetPixelMapping(UDMXPixelMapping * InPixelMapping)
```

AST · строки 15–23

```
17 Если (!ensureAlwaysMsgf(!PixelMapping, TEXT("Tried to set a Pixel Mapping for %s, but it already has one set. Changing the pixel mapping is not currently supported."), *GetName()))
19   Завершает вызов без значения
22 Записывает в PixelMapping значение InPixelMapping
```

<a id="sym-873095"></a>

## ADMXPixelMappingActor::StartSendingDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMappingActor.cpp, строка 25 · function

```
void ADMXPixelMappingActor::StartSendingDMX()
```

AST · строки 25–31

```
27 Если (PixelMapping)
29   Вызывает PixelMapping->StartSendingDMX()
```

<a id="sym-873096"></a>

## ADMXPixelMappingActor::StopSendingDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMappingActor.cpp, строка 33 · function

```
void ADMXPixelMappingActor::StopSendingDMX()
```

AST · строки 33–39

```
35 Если (PixelMapping)
37   Вызывает PixelMapping->StopSendingDMX()
```

<a id="sym-873097"></a>

## ADMXPixelMappingActor::PauseSendingDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMappingActor.cpp, строка 41 · function

```
void ADMXPixelMappingActor::PauseSendingDMX()
```

AST · строки 41–47

```
43 Если (PixelMapping)
45   Вызывает PixelMapping->PauseSendingDMX()
```

<a id="sym-873098"></a>

## ADMXPixelMappingActor::IsSendingDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMappingActor.cpp, строка 49 · function

```
bool ADMXPixelMappingActor::IsSendingDMX() const
```

AST · строки 49–52

```
51 Возвращает PixelMapping ? PixelMapping->IsSendingDMX() : false
```

<a id="sym-873099"></a>

## ADMXPixelMappingActor::SetStopMode

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMappingActor.cpp, строка 54 · function

```
void ADMXPixelMappingActor::SetStopMode(EDMXPixelMappingResetDMXMode ResetMode)
```

AST · строки 54–60

```
56 Если (PixelMapping)
58   Вызывает PixelMapping->SetResetDMXMode(ResetMode)
```

<a id="sym-873100"></a>

## ADMXPixelMappingActor::PostLoad

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMappingActor.cpp, строка 62 · function

```
void ADMXPixelMappingActor::PostLoad()
```

AST · строки 62–69

```
64 Вызывает Super::PostLoad()
66 Ветка препроцессора — #if WITH_EDITOR
67   Вызывает ApplySendDMXInEditorState()
```

<a id="sym-873101"></a>

## ADMXPixelMappingActor::BeginPlay

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMappingActor.cpp, строка 71 · function

```
void ADMXPixelMappingActor::BeginPlay()
```

AST · строки 71–83

```
73 Вызывает Super::BeginPlay()
75 Если (bAutoActivate)
77   Вызывает StartSendingDMX()
80 Ветка препроцессора — #if WITH_EDITOR
81   Записывает в bIsPlayInWorld значение true
```

<a id="sym-873102"></a>

## ADMXPixelMappingActor::EndPlay

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMappingActor.cpp, строка 85 · function

```
void ADMXPixelMappingActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 85–95

```
87 Вызывает Super::EndPlay(EndPlayReason)
89 Ветка препроцессора — #if WITH_EDITOR
90   Записывает в bIsPlayInWorld значение false
91   Вызывает ApplySendDMXInEditorState()
92   Ветка препроцессора — #else
93     Вызывает StopSendingDMX()
```

<a id="sym-873103"></a>

## ADMXPixelMappingActor::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMappingActor.cpp, строка 98 · function

```
void ADMXPixelMappingActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 98–108

```
100 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
102 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
103 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ADMXPixelMappingActor, bSendDMXInEditor) || PropertyName == GET_MEMBER_NAME_CHECKED(ADMXPixelMappingActor, bAutoActivate))
106   Вызывает ApplySendDMXInEditorState()
```

<a id="sym-873104"></a>

## ADMXPixelMappingActor::ApplySendDMXInEditorState

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMappingActor.cpp, строка 112 · function

```
void ADMXPixelMappingActor::ApplySendDMXInEditorState()
```

AST · строки 112–126

```
114 Если (PixelMapping)
116   Объявляет — const bool bShouldSendDMX = bAutoActivate && (bIsPlayInWorld || bSendDMXInEditor);
117   Если (bShouldSendDMX)
119     Вызывает PixelMapping->StartSendingDMX()
121   Иначе
123     Вызывает PixelMapping->StopSendingDMX()
```

<a id="sym-873105"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMappingRuntimeModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,DMXPixelMappingRuntime)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-873106"></a>

## FDMXPixelMappingRuntimeUtils::ConvertNormalizedAttributeValueToChannelValue

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMappingRuntimeUtils.cpp, строка 13 · function

```
void FDMXPixelMappingRuntimeUtils::ConvertNormalizedAttributeValueToChannelValue(UDMXEntityFixturePatch * InFixturePatch,const FDMXAttributeName & InAttributeName,float InNormalizedValue,TMap<int32,uint8> & InOutChannelToValueMap)
```

AST · строки 13–45

```
15 Если (InFixturePatch)
17   Объявляет — const FDMXFixtureMode* ModePtr = InFixturePatch->GetActiveMode();
19   Если (ModePtr)
21     Объявляет — const int32 StartingChannel = InFixturePatch->GetStartingChannel();
24     Объявляет — TMap<int32, uint8> ChannelToValueMap;
26     Объявляет — const FDMXFixtureFunction* FunctionPtr = ModePtr->Functions.FindByPredicate([InAttributeName](const FDMXFixtureFunction& Function) { return Function.Attribute.Name == InAttributeName; });
30     Если (FunctionPtr)
32       Объявляет — const int32 AttributeStartingChannel = StartingChannel + FunctionPtr->Channel - 1;
34       Объявляет — uint8 NumBytes = static_cast<uint8>(FunctionPtr->DataType) + 1;
36       Объявляет — TArray<uint8> Bytes = FDMXConversions::NormalizedDMXValueToByteArray(InNormalizedValue, FunctionPtr->DataType, FunctionPtr->bUseLSBMode);
38       Цикл — for (int32 IndexByte = 0; IndexByte < Bytes.Num(); IndexByte++)
40         Вызывает InOutChannelToValueMap.Add(AttributeStartingChannel + IndexByte, Bytes[IndexByte])
```

<a id="sym-873107"></a>

## FDMXPixelMappingRuntimeUtils::ConvertNormalizedAttributeValueToChannelValue::__anon0a7dc4c20102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMappingRuntimeUtils.cpp, строка 26 · function

```
FDMXPixelMappingRuntimeUtils::ConvertNormalizedAttributeValueToChannelValue::__anon0a7dc4c20102(const FDMXFixtureFunction& Function)
```

Лямбда AST · строки 26–28

```
26 Захват лямбды — [InAttributeName]
27 Возвращает Function.Attribute.Name == InAttributeName
```

<a id="sym-873108"></a>

## FDMXPixelMappingRuntimeUtils::HandleModulatorPropertyChange

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/DMXPixelMappingRuntimeUtils.cpp, строка 48 · function

```
void FDMXPixelMappingRuntimeUtils::HandleModulatorPropertyChange(UDMXPixelMappingBaseComponent * Component,FPropertyChangedChainEvent & PropertyChangedChainEvent,const TArray<TSubclassOf<UDMXModulator>> & ModulatorClasses,TArray<UDMXModulator * > & InOutModulators)
```

AST · строки 48–122

```
50 Объявляет — UDMXPixelMappingFixtureGroupItemComponent* GroupItemComponent = Cast<UDMXPixelMappingFixtureGroupItemComponent>(Component);
51 Объявляет — UDMXPixelMappingMatrixComponent* MatrixComponent = Cast<UDMXPixelMappingMatrixComponent>(Component);
53 Вызывает ensureMsgf(GroupItemComponent || MatrixComponent, TEXT("Can only call FDMXPixelMappingRuntimeUtils::HandleModulatorPropertyChange with matrix or group item components."))
55 Объявляет — FName PropertyName = PropertyChangedChainEvent.GetPropertyName();
57 Если (PropertyChangedChainEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingFixtureGroupItemComponent, ModulatorClasses) || PropertyChangedChainEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingMatrixComponent, ModulatorClasses))
61   Объявляет — const int32 ArrayIndex = PropertyChangedChainEvent.GetArrayIndex(PropertyName.ToString());
62   Если (PropertyChangedChainEvent.ChangeType == EPropertyChangeType::ArrayClear)
64     Вызывает InOutModulators.Empty()
66   Иначе
66     Если (PropertyChangedChainEvent.ChangeType == EPropertyChangeType::ArrayRemove)
68       Если (InOutModulators.IsValidIndex(ArrayIndex))
70         Вызывает InOutModulators.RemoveAt(ArrayIndex)
73     Иначе
73       Если (PropertyChangedChainEvent.ChangeType == EPropertyChangeType::Duplicate)
76         Если (InOutModulators.IsValidIndex(ArrayIndex))
78           Объявляет — UDMXModulator* DuplicateModulator = DuplicateObject<UDMXModulator>(InOutModulators[ArrayIndex], Component);
80           Если (InOutModulators.IsValidIndex(ArrayIndex + 1))
82             Вызывает InOutModulators.Insert(DuplicateModulator, ArrayIndex + 1)
84           Иначе
86             Вызывает InOutModulators.Add(DuplicateModulator)
92   Если (InOutModulators.Num() > ModulatorClasses.Num())
95     Вызывает InOutModulators.SetNum(ModulatorClasses.Num())
99   Объявляет — int32 ModulatorIndex = 0;
100   Перебор — for (TSubclassOf<UDMXModulator> ModulatorClass : ModulatorClasses)
102     Если (ModulatorClass.Get())
104       Если (!InOutModulators.IsValidIndex(ModulatorIndex))
106         Объявляет — UDMXModulator* NewModulator = NewObject<UDMXModulator>(Component, ModulatorClass, NAME_None, RF_Transactional | RF_Public);
107         Вызывает InOutModulators.Add(NewModulator)
109       Иначе
109         Если (InOutModulators[ModulatorIndex]->GetClass() != ModulatorClass)
111           Записывает в InOutModulators[ModulatorIndex] значение NewObject<UDMXModulator>(Component, ModulatorClass, NAME_None, RF_Transactional | RF_Public)
114       Операция — ModulatorIndex++
116     Иначе
116       Если (InOutModulators.IsValidIndex(ModulatorIndex))
118         Вызывает InOutModulators.RemoveAt(ModulatorIndex)
```

<a id="sym-873109"></a>

## FDMXPixelMappingLayoutToken::FDMXPixelMappingLayoutToken

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/LayoutScripts/DMXPixelMappingLayoutScript.cpp, строка 13 · function

```
FDMXPixelMappingLayoutToken::FDMXPixelMappingLayoutToken(TWeakObjectPtr<UDMXPixelMappingOutputComponent> OutputComponent)
```

AST · строки 13–31

```
15 Если (!OutputComponent.IsValid())
17   Завершает вызов без значения
20 Записывает в Component значение OutputComponent
22 Записывает в PositionX значение OutputComponent->GetPosition().X
23 Записывает в PositionY значение OutputComponent->GetPosition().Y
24 Записывает в SizeX значение OutputComponent->GetSize().X
25 Записывает в SizeY значение OutputComponent->GetSize().Y
28 Записывает в RelativeRotation значение OutputComponent->GetRotation()
30 Вызывает InitializeFixtureID()
```

<a id="sym-873110"></a>

## FDMXPixelMappingLayoutToken::InitializeFixtureID

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/LayoutScripts/DMXPixelMappingLayoutScript.cpp, строка 33 · function

```
void FDMXPixelMappingLayoutToken::InitializeFixtureID()
```

AST · строки 33–76

```
35 Объявляет — UDMXEntityFixturePatch* FixturePatch = nullptr;
36 Если (UDMXPixelMappingFixtureGroupItemComponent* GroupItemComponent = Cast<UDMXPixelMappingFixtureGroupItemComponent>(Component.Get()))
38   Записывает в FixturePatch значение GroupItemComponent->FixturePatchRef.GetFixturePatch()
40 Иначе
40   Если (UDMXPixelMappingMatrixComponent* MatrixComponent = Cast<UDMXPixelMappingMatrixComponent>(Component.Get()))
42     Записывает в FixturePatch значение MatrixComponent->FixturePatchRef.GetFixturePatch()
45 Если (!FixturePatch)
47   Завершает вызов без значения
50 Объявляет — const FGuid& MVRUUID = FixturePatch->GetMVRFixtureUUID();
51 Если (!MVRUUID.IsValid())
53   Завершает вызов без значения
56 Объявляет — const UDMXLibrary* DMXLibrary = FixturePatch->GetParentLibrary();
57 Если (!DMXLibrary)
59   Завершает вызов без значения
63 Объявляет — UDMXMVRGeneralSceneDescription* GeneralSceneDescription = DMXLibrary->GetLazyGeneralSceneDescription();
64 Если (!GeneralSceneDescription)
66   Завершает вызов без значения
69 Объявляет — UDMXMVRFixtureNode* FixtureNode = GeneralSceneDescription->FindFixtureNode(MVRUUID);
70 Если (!FixtureNode)
72   Завершает вызов без значения
75 Вызывает LexTryParseString(FixtureID, *FixtureNode->FixtureID)
```

<a id="sym-873111"></a>

## UDMXPixelMappingLayoutScript_GridLayout::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/LayoutScripts/DMXPixelMappingLayoutScript_GridLayout.cpp, строка 11 · function

```
void UDMXPixelMappingLayoutScript_GridLayout::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 11–29

```
13 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
14 Если (HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
16   Завершает вызов без значения
19 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
21 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingLayoutScript_GridLayout, Columns))
23   Вызывает ClampColumns()
25 Иначе
25   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingLayoutScript_GridLayout, Rows))
27     Вызывает ClampRows()
```

<a id="sym-873112"></a>

## UDMXPixelMappingLayoutScript_GridLayout::Layout_Implementation

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/LayoutScripts/DMXPixelMappingLayoutScript_GridLayout.cpp, строка 32 · function

```
void UDMXPixelMappingLayoutScript_GridLayout::Layout_Implementation(const TArray<FDMXPixelMappingLayoutToken> & InTokens,TArray<FDMXPixelMappingLayoutToken> & OutTokens)
```

AST · строки 32–125

```
35 Объявляет — TArray<int32> PositionIDs;
37 Объявляет — const int32 NumCells = Columns * Rows;
38 Вызывает PositionIDs.Reserve(NumCells)
39 Цикл — for (int32 ID = 0; ID < NumCells; ID++)
41   Вызывает PositionIDs.Add(ID)
43 Объявляет — TArray<int32> DistributedPositionIDs;
44 Вызывает DistributedPositionIDs.Reserve(NumCells)
45 Вызывает FDMXRuntimeUtils::PixelMappingDistributionSort(Distribution, Columns, Rows, PositionIDs, DistributedPositionIDs)
48 Если (Columns == 0 || Rows == 0)
50   Завершает вызов без значения
57 Объявляет — const int32 ActualRows = FMath::RoundFromZero((float)NumTokens / Columns);
60 Объявляет — float ComponentSizeX = ParentComponentSize.X / Columns;
61 Объявляет — float ComponentSizeY = ParentComponentSize.Y / ActualRows;
64 Объявляет — FVector2D AbsolutePosition = ParentComponentPosition;
67 Если (HorizontalAlignment != EHorizontalAlignment::HAlign_Fill)
69   Если (ComponentSizeX > ComponentSizeY)
71     Записывает в ComponentSizeX значение ComponentSizeY
74   Если (HorizontalAlignment == EHorizontalAlignment::HAlign_Center)
76     Записывает в AbsolutePosition.X значение AbsolutePosition.X + (ParentComponentSize.X - ComponentSizeX * Columns) / 2.f
78   Иначе
78     Если (HorizontalAlignment == EHorizontalAlignment::HAlign_Right)
80       Записывает в AbsolutePosition.X значение AbsolutePosition.X + ParentComponentSize.X - ComponentSizeX * Columns
85 Если (VerticalAlignment != EVerticalAlignment::VAlign_Fill)
87   Если (ComponentSizeY > ComponentSizeX)
89     Записывает в ComponentSizeY значение ComponentSizeX
92   Если (VerticalAlignment == EVerticalAlignment::VAlign_Center)
94     Записывает в AbsolutePosition.Y значение AbsolutePosition.Y + (ParentComponentSize.Y - ComponentSizeY * ActualRows) / 2.f
96   Иначе
96     Если (VerticalAlignment == EVerticalAlignment::VAlign_Bottom)
98       Записывает в AbsolutePosition.Y значение AbsolutePosition.Y + ParentComponentSize.Y - ComponentSizeY * ActualRows
103 Объявляет — float ClampedPadding = FMath::Clamp(Padding, 0.f, FMath::Min(ComponentSizeX, ComponentSizeY));
106 Записывает в OutTokens значение InTokens
107 Цикл — for (int32 PositionIDIndex = 0; PositionIDIndex < DistributedPositionIDs.Num(); PositionIDIndex++)
109   Если (OutTokens.IsValidIndex(PositionIDIndex))
111     Объявляет — const int32 Column = DistributedPositionIDs[PositionIDIndex] % Columns;
112     Объявляет — const int32 Row = DistributedPositionIDs[PositionIDIndex] / Columns;
114     Записывает в OutTokens[PositionIDIndex].PositionX значение AbsolutePosition.X + Column * ComponentSizeX + ClampedPadding / 2.f
115     Записывает в OutTokens[PositionIDIndex].PositionY значение AbsolutePosition.Y + Row * ComponentSizeY + ClampedPadding / 2.f
116     Записывает в OutTokens[PositionIDIndex].SizeX значение FMath::Max(UE_SMALL_NUMBER, ComponentSizeX - ClampedPadding)
117     Записывает в OutTokens[PositionIDIndex].SizeY значение FMath::Max(UE_SMALL_NUMBER, ComponentSizeY - ClampedPadding)
118     Записывает в OutTokens[PositionIDIndex].RelativeRotation значение ParentRotation
120   Иначе
122     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-873113"></a>

## UDMXPixelMappingLayoutScript_GridLayout::SetNumTokens

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/LayoutScripts/DMXPixelMappingLayoutScript_GridLayout.cpp, строка 127 · function

```
void UDMXPixelMappingLayoutScript_GridLayout::SetNumTokens(int32 NewNumTokens)
```

AST · строки 127–136

```
129 Если (NumTokens != NewNumTokens)
131   Записывает в NumTokens значение NewNumTokens
133   Вызывает ClampColumns()
134   Вызывает ClampRows()
```

<a id="sym-873114"></a>

## UDMXPixelMappingLayoutScript_GridLayout::ClampColumns

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/LayoutScripts/DMXPixelMappingLayoutScript_GridLayout.cpp, строка 138 · function

```
void UDMXPixelMappingLayoutScript_GridLayout::ClampColumns()
```

AST · строки 138–150

```
141 Записывает в NumTokens значение NumTokens == 0 ? 1 : NumTokens
142 Записывает в Columns значение FMath::Clamp(Columns, 1, NumTokens)
144 Записывает в Rows значение NumTokens / Columns
146 Цикл с условием — while (Columns * Rows < NumTokens)
148   Операция — Rows++
```

<a id="sym-873115"></a>

## UDMXPixelMappingLayoutScript_GridLayout::ClampRows

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/LayoutScripts/DMXPixelMappingLayoutScript_GridLayout.cpp, строка 152 · function

```
void UDMXPixelMappingLayoutScript_GridLayout::ClampRows()
```

AST · строки 152–164

```
155 Записывает в NumTokens значение NumTokens == 0 ? 1 : NumTokens
156 Записывает в Rows значение FMath::Clamp(Rows, 1, NumTokens)
158 Записывает в Columns значение NumTokens / Rows
160 Цикл с условием — while (Columns * Rows < NumTokens)
162   Операция — Columns++
```

<a id="sym-873116"></a>

## UDMXPixelMappingLayoutScript_GridLayout::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/LayoutScripts/DMXPixelMappingLayoutScript_GridLayout.h, строка 27 · prototype

```
void UDMXPixelMappingLayoutScript_GridLayout::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0874.md#sym-873111)

<a id="sym-873117"></a>

## UDMXPixelMappingLayoutScript_GridLayout::Layout_Implementation

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/LayoutScripts/DMXPixelMappingLayoutScript_GridLayout.h, строка 32 · prototype

```
void UDMXPixelMappingLayoutScript_GridLayout::Layout_Implementation(const TArray<FDMXPixelMappingLayoutToken> & InTokens,TArray<FDMXPixelMappingLayoutToken> & OutTokens)
```

[Разбор связанной реализации](symbols-0874.md#sym-873112)

Комментарий исходника

```
~ Begin DMXPixelMappingScript interface
```

<a id="sym-873118"></a>

## UDMXPixelMappingLayoutScript_GridLayout::SetNumTokens

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/LayoutScripts/DMXPixelMappingLayoutScript_GridLayout.h, строка 33 · prototype

```
void UDMXPixelMappingLayoutScript_GridLayout::SetNumTokens(int32 NewNumTokens)
```

[Разбор связанной реализации](symbols-0874.md#sym-873113)

<a id="sym-873119"></a>

## UDMXPixelMappingLayoutScript_GridLayout::ClampColumns

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/LayoutScripts/DMXPixelMappingLayoutScript_GridLayout.h, строка 62 · prototype

```
void UDMXPixelMappingLayoutScript_GridLayout::ClampColumns()
```

[Разбор связанной реализации](symbols-0874.md#sym-873114)

Комментарий исходника

```
Clamps colums to rows given num tokens
```

<a id="sym-873120"></a>

## UDMXPixelMappingLayoutScript_GridLayout::ClampRows

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/LayoutScripts/DMXPixelMappingLayoutScript_GridLayout.h, строка 65 · prototype

```
void UDMXPixelMappingLayoutScript_GridLayout::ClampRows()
```

[Разбор связанной реализации](symbols-0874.md#sym-873115)

Комментарий исходника

```
Clamps colums to rows given num tokens
```

<a id="sym-873121"></a>

## UDMXPixelMappingLayoutScript_LayoutByMVR::Layout_Implementation

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/LayoutScripts/DMXPixelMappingLayoutScript_LayoutByMVR.cpp, строка 15 · function

```
void UDMXPixelMappingLayoutScript_LayoutByMVR::Layout_Implementation(const TArray<FDMXPixelMappingLayoutToken> & InTokens,TArray<FDMXPixelMappingLayoutToken> & OutTokens)
```

AST · строки 15–70

```
17 Объявляет — TMap<const UDMXMVRFixtureNode*, FDMXPixelMappingLayoutToken> FixtureNodeToLayoutTokenMap = GetFixtureNodeToLayoutTokenMap(InTokens);
20 Объявляет — FBox2D MVRBounds(FVector2D::ZeroVector, FVector2D::ZeroVector);
21 Перебор — for (const TTuple<const UDMXMVRFixtureNode*, FDMXPixelMappingLayoutToken>& FixtureNodeToLayoutTokenPair : FixtureNodeToLayoutTokenMap)
23   Объявляет — const FTransform Transform = FixtureNodeToLayoutTokenPair.Key->GetTransformAbsolute();
24   Объявляет — const FVector2D MVRPosition2D = GetPosition2DFromTransform(Transform);
26   Записывает в MVRBounds.Min.X значение FMath::Min(MVRBounds.Min.X, MVRPosition2D.X)
27   Записывает в MVRBounds.Min.Y значение FMath::Min(MVRBounds.Min.Y, MVRPosition2D.Y)
28   Записывает в MVRBounds.Max.X значение FMath::Max(MVRBounds.Max.X, MVRPosition2D.X)
29   Записывает в MVRBounds.Max.Y значение FMath::Max(MVRBounds.Max.Y, MVRPosition2D.Y)
33 Обновляет MVRBounds.Min.X операцией -= с MarginCentimeters.Left
34 Обновляет MVRBounds.Min.Y операцией -= с MarginCentimeters.Top
35 Обновляет MVRBounds.Max.X операцией += с MarginCentimeters.Right
36 Обновляет MVRBounds.Max.Y операцией += с MarginCentimeters.Bottom
39 Если (MVRBounds.GetSize().IsNearlyZero())
41   Завершает вызов без значения
45 Если (ParentComponentSize.IsNearlyZero())
47   Завершает вызов без значения
51 Объявляет — const FVector2D Offset = -MVRBounds.Min;
52 Объявляет — const double RatioX = FMath::IsNearlyZero(MVRBounds.GetSize().X) ? 0.f : (ParentComponentSize.X - ComponentSizePixels) / MVRBounds.GetSize().X;
53 Объявляет — const double RatioY = FMath::IsNearlyZero(MVRBounds.GetSize().Y) ? 0.f : (ParentComponentSize.Y - ComponentSizePixels) / MVRBounds.GetSize().Y;
54 Перебор — for (TTuple<const UDMXMVRFixtureNode*, FDMXPixelMappingLayoutToken>& FixtureNodeToLayoutTokenPair : FixtureNodeToLayoutTokenMap)
57   Записывает в FixtureNodeToLayoutTokenPair.Value.SizeX значение ComponentSizePixels
58   Записывает в FixtureNodeToLayoutTokenPair.Value.SizeY значение ComponentSizePixels
61   Объявляет — const FTransform Transform = FixtureNodeToLayoutTokenPair.Key->GetTransformAbsolute();
62   Объявляет — const FVector2D RelativePosition2D = (GetPosition2DFromTransform(Transform) + Offset) * FVector2D(RatioX, RatioY);
63   Объявляет — const FVector2D AbsolutePosition2D = RelativePosition2D + ParentComponentPosition;
65   Записывает в FixtureNodeToLayoutTokenPair.Value.PositionX значение AbsolutePosition2D.X
66   Записывает в FixtureNodeToLayoutTokenPair.Value.PositionY значение AbsolutePosition2D.Y
68   Вызывает OutTokens.Add(FixtureNodeToLayoutTokenPair.Value)
```

<a id="sym-873122"></a>

## UDMXPixelMappingLayoutScript_LayoutByMVR::GetFixtureNodeToLayoutTokenMap

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/LayoutScripts/DMXPixelMappingLayoutScript_LayoutByMVR.cpp, строка 72 · function

```
TMap<const UDMXMVRFixtureNode *,FDMXPixelMappingLayoutToken> UDMXPixelMappingLayoutScript_LayoutByMVR::GetFixtureNodeToLayoutTokenMap(const TArray<FDMXPixelMappingLayoutToken> & InTokens) const
```

AST · строки 72–114

```
74 Объявляет — TMap<const UDMXMVRFixtureNode*, FDMXPixelMappingLayoutToken> Result;
75 Объявляет — UDMXLibrary* DMXLibrary = GetDMXLibrary(InTokens);
76 Если (!DMXLibrary)
78   Возвращает Result
81 Ветка препроцессора — #if WITH_EDITOR
82   Вызывает DMXLibrary->UpdateGeneralSceneDescription()
85 Объявляет — UDMXMVRGeneralSceneDescription* GeneralSceneDescription = DMXLibrary->GetLazyGeneralSceneDescription();
86 Если (!GeneralSceneDescription)
88   Возвращает Result
91 Объявляет — TArray<UDMXMVRFixtureNode*> FixtureNodes;
92 Вызывает GeneralSceneDescription->GetFixtureNodes(FixtureNodes)
94 Перебор — for (const FDMXPixelMappingLayoutToken& Token : InTokens)
96   Объявляет — UDMXEntityFixturePatch* FixturePatch = GetFixturePatch(Token);
97   Если (!FixturePatch)
99     Переходит к следующей итерации — continue;
102   Объявляет — const UDMXMVRFixtureNode* const* FixtureNodePtr = Algo::FindByPredicate(FixtureNodes, [FixturePatch](const UDMXMVRFixtureNode* FixtureNode) { return FixtureNode->UUID == FixturePatch->GetMVRFixtureUUID(); });
107   Если (FixtureNodePtr)
109     Вызывает Result.Add(*FixtureNodePtr, Token)
113 Возвращает Result
```

<a id="sym-873123"></a>

## UDMXPixelMappingLayoutScript_LayoutByMVR::GetFixtureNodeToLayoutTokenMap::__anond4fc25220102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/LayoutScripts/DMXPixelMappingLayoutScript_LayoutByMVR.cpp, строка 103 · function

```
UDMXPixelMappingLayoutScript_LayoutByMVR::GetFixtureNodeToLayoutTokenMap::__anond4fc25220102(const UDMXMVRFixtureNode* FixtureNode)
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — [FixturePatch]
104 Возвращает FixtureNode->UUID == FixturePatch->GetMVRFixtureUUID()
```

<a id="sym-873124"></a>

## UDMXPixelMappingLayoutScript_LayoutByMVR::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/LayoutScripts/DMXPixelMappingLayoutScript_LayoutByMVR.cpp, строка 116 · function

```
UDMXLibrary * UDMXPixelMappingLayoutScript_LayoutByMVR::GetDMXLibrary(const TArray<FDMXPixelMappingLayoutToken> & InTokens) const
```

AST · строки 116–135

```
118 Объявляет — UDMXLibrary* DMXLibrary = nullptr;
119 Перебор — for (const FDMXPixelMappingLayoutToken& Token : InTokens)
121   Объявляет — UDMXEntityFixturePatch* FixturePatch = GetFixturePatch(Token);
123   Если (FixturePatch && FixturePatch->GetParentLibrary())
125     Если (!ensureMsgf(!DMXLibrary || FixturePatch->GetParentLibrary() == DMXLibrary, TEXT("Unexpected layout tokens source from different DMX Libraries. This is not supported.")))
127       Возвращает nullptr
130     Записывает в DMXLibrary значение FixturePatch->GetParentLibrary()
134 Возвращает DMXLibrary
```

<a id="sym-873125"></a>

## UDMXPixelMappingLayoutScript_LayoutByMVR::GetFixturePatch

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/LayoutScripts/DMXPixelMappingLayoutScript_LayoutByMVR.cpp, строка 137 · function

```
UDMXEntityFixturePatch * UDMXPixelMappingLayoutScript_LayoutByMVR::GetFixturePatch(const FDMXPixelMappingLayoutToken & Token) const
```

AST · строки 137–149

```
139 Если (UDMXPixelMappingFixtureGroupItemComponent* GroupItem = Cast<UDMXPixelMappingFixtureGroupItemComponent>(Token.Component.Get()))
141   Возвращает GroupItem->FixturePatchRef.GetFixturePatch()
143 Иначе
143   Если (UDMXPixelMappingMatrixComponent* Matrix = Cast<UDMXPixelMappingMatrixComponent>(Token.Component.Get()))
145     Возвращает Matrix->FixturePatchRef.GetFixturePatch()
148 Возвращает nullptr
```

<a id="sym-873126"></a>

## UDMXPixelMappingLayoutScript_LayoutByMVR::GetPosition2DFromTransform

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/LayoutScripts/DMXPixelMappingLayoutScript_LayoutByMVR.cpp, строка 151 · function

```
FVector2D UDMXPixelMappingLayoutScript_LayoutByMVR::GetPosition2DFromTransform(const FTransform & Transform) const
```

AST · строки 151–178

```
153 Выбор ветви — switch (ProjectionPlane)
155   Ветка EDMXPixelMappingMVRProjectionPlane::XY
156     Возвращает FVector2D(Transform.GetTranslation().X, Transform.GetTranslation().Y)
158   Ветка EDMXPixelMappingMVRProjectionPlane::XZ
159     Возвращает FVector2D(Transform.GetTranslation().X, Transform.GetTranslation().Z)
161   Ветка EDMXPixelMappingMVRProjectionPlane::YZ
162     Возвращает FVector2D(Transform.GetTranslation().Y, Transform.GetTranslation().Z)
164   Ветка EDMXPixelMappingMVRProjectionPlane::YX
165     Возвращает FVector2D(Transform.GetTranslation().Y, Transform.GetTranslation().X)
167   Ветка EDMXPixelMappingMVRProjectionPlane::ZX
168     Возвращает FVector2D(Transform.GetTranslation().Z, Transform.GetTranslation().X)
170   Ветка EDMXPixelMappingMVRProjectionPlane::ZY
171     Возвращает FVector2D(Transform.GetTranslation().Z, Transform.GetTranslation().Y)
173   Ветка default
174     Вызывает checkf(0, TEXT("Unhandled enum value"))
177 Возвращает FVector2D::ZeroVector
```

<a id="sym-873127"></a>

## UDMXPixelMappingLayoutScript_LayoutByMVR::Layout_Implementation

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/LayoutScripts/DMXPixelMappingLayoutScript_LayoutByMVR.h, строка 40 · prototype

```
void UDMXPixelMappingLayoutScript_LayoutByMVR::Layout_Implementation(const TArray<FDMXPixelMappingLayoutToken> & InTokens,TArray<FDMXPixelMappingLayoutToken> & OutTokens)
```

[Разбор связанной реализации](symbols-0874.md#sym-873121)

Комментарий исходника

```
~ Begin DMXPixelMappingScript interface
```

<a id="sym-873128"></a>

## UDMXPixelMappingLayoutScript_LayoutByMVR::GetFixtureNodeToLayoutTokenMap

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/LayoutScripts/DMXPixelMappingLayoutScript_LayoutByMVR.h, строка 57 · prototype

```
TMap<const UDMXMVRFixtureNode *,FDMXPixelMappingLayoutToken> UDMXPixelMappingLayoutScript_LayoutByMVR::GetFixtureNodeToLayoutTokenMap(const TArray<FDMXPixelMappingLayoutToken> & InTokens) const
```

[Разбор связанной реализации](symbols-0874.md#sym-873122)

Комментарий исходника

```
Returns a map of Fixture Nodes and the Layout Tokens they correspond to
```

<a id="sym-873129"></a>

## UDMXPixelMappingLayoutScript_LayoutByMVR::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/LayoutScripts/DMXPixelMappingLayoutScript_LayoutByMVR.h, строка 60 · prototype

```
UDMXLibrary * UDMXPixelMappingLayoutScript_LayoutByMVR::GetDMXLibrary(const TArray<FDMXPixelMappingLayoutToken> & InTokens) const
```

[Разбор связанной реализации](symbols-0874.md#sym-873124)

Комментарий исходника

```
Returns the DMX Library the components of this script use
```

<a id="sym-873130"></a>

## UDMXPixelMappingLayoutScript_LayoutByMVR::GetFixturePatch

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/LayoutScripts/DMXPixelMappingLayoutScript_LayoutByMVR.h, строка 63 · prototype

```
UDMXEntityFixturePatch * UDMXPixelMappingLayoutScript_LayoutByMVR::GetFixturePatch(const FDMXPixelMappingLayoutToken & Token) const
```

[Разбор связанной реализации](symbols-0874.md#sym-873125)

Комментарий исходника

```
Returns the Fixture Patch of the Token, or nullptr if the token has no patch
```

<a id="sym-873131"></a>

## UDMXPixelMappingLayoutScript_LayoutByMVR::GetPosition2DFromTransform

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/LayoutScripts/DMXPixelMappingLayoutScript_LayoutByMVR.h, строка 66 · prototype

```
FVector2D UDMXPixelMappingLayoutScript_LayoutByMVR::GetPosition2DFromTransform(const FTransform & Transform) const
```

[Разбор связанной реализации](symbols-0874.md#sym-873126)

Комментарий исходника

```
Returns XY in 2D space from transform, depending on ProjectionAxes
```

<a id="sym-873132"></a>

## UDMXModulator_PixelMappingFrameDelay::Modulate_Implementation

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Modulators/DMXModulator_PixelMappingFrameDelay.cpp, строка 6 · function

```
void UDMXModulator_PixelMappingFrameDelay::Modulate_Implementation(UDMXEntityFixturePatch * FixturePatch,const TMap<FDMXAttributeName,float> & InNormalizedAttributeValues,TMap<FDMXAttributeName,float> & OutNormalizedAttributeValues)
```

AST · строки 6–38

```
8 Если (DelayFrames > 0)
10   Объявляет — const int32 WakeFrame = FMath::Clamp(GFrameNumber + DelayFrames, static_cast<uint32>(0), static_cast<uint32>(TNumericLimits<int32>::Max()));
13   Объявляет — const int32 ElementToWakeIndex = Buffer.FindLastByPredicate([](const TSharedRef<FBufferElement>& Element) { return Element->WakeFrame <= GFrameNumber; });
19   Если (ElementToWakeIndex != INDEX_NONE)
21     Записывает в OutNormalizedAttributeValues значение Buffer[ElementToWakeIndex]->NormalizedAttributeValues
25   Вызывает Buffer.RemoveAll([](const TSharedRef<FBufferElement>& Element) { return Element->WakeFrame <= GFrameNumber; })
31   Объявляет — TSharedRef<FBufferElement> NewBufferElement = MakeShared<FBufferElement>(WakeFrame, InNormalizedAttributeValues);
32   Вызывает Buffer.Add(NewBufferElement)
34 Иначе
36   Записывает в OutNormalizedAttributeValues значение InNormalizedAttributeValues
```

<a id="sym-873133"></a>

## UDMXModulator_PixelMappingFrameDelay::Modulate_Implementation::__anon747973960102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Modulators/DMXModulator_PixelMappingFrameDelay.cpp, строка 14 · function

```
UDMXModulator_PixelMappingFrameDelay::Modulate_Implementation::__anon747973960102(const TSharedRef<FBufferElement>& Element)
```

Лямбда AST · строки 14–16

```
13 Захват лямбды — []
15 Возвращает Element->WakeFrame <= GFrameNumber
```

<a id="sym-873134"></a>

## UDMXModulator_PixelMappingFrameDelay::Modulate_Implementation::__anon747973960202

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Modulators/DMXModulator_PixelMappingFrameDelay.cpp, строка 26 · function

```
UDMXModulator_PixelMappingFrameDelay::Modulate_Implementation::__anon747973960202(const TSharedRef<FBufferElement>& Element)
```

Лямбда AST · строки 26–28

```
25 Захват лямбды — []
27 Возвращает Element->WakeFrame <= GFrameNumber
```

<a id="sym-873135"></a>

## UDMXModulator_PixelMappingFrameDelay::ModulateMatrix_Implementation

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Modulators/DMXModulator_PixelMappingFrameDelay.cpp, строка 40 · function

```
void UDMXModulator_PixelMappingFrameDelay::ModulateMatrix_Implementation(UDMXEntityFixturePatch * FixturePatch,const TArray<FDMXNormalizedAttributeValueMap> & InNormalizedMatrixAttributeValues,TArray<FDMXNormalizedAttributeValueMap> & OutNormalizedMatrixAttributeValues)
```

AST · строки 40–72

```
42 Если (DelayFrames > 0)
44   Объявляет — const int32 WakeFrame = FMath::Clamp(GFrameNumber + DelayFrames, static_cast<uint32>(0), static_cast<uint32>(TNumericLimits<int32>::Max()));
47   Объявляет — const int32 ElementToWakeIndex = MatrixBuffer.FindLastByPredicate([](const TSharedRef<FMatrixBufferElement>& Element) { return Element->WakeFrame <= GFrameNumber; });
53   Если (ElementToWakeIndex != INDEX_NONE)
55     Записывает в OutNormalizedMatrixAttributeValues значение MatrixBuffer[ElementToWakeIndex]->NormalizedMatrixAttributeValues
59   Вызывает MatrixBuffer.RemoveAll([](const TSharedRef<FMatrixBufferElement>& Element) { return Element->WakeFrame <= GFrameNumber; })
65   Объявляет — TSharedRef<FMatrixBufferElement> NewMatrixBufferElement = MakeShared<FMatrixBufferElement>(WakeFrame, InNormalizedMatrixAttributeValues);
66   Вызывает MatrixBuffer.Add(NewMatrixBufferElement)
68 Иначе
70   Записывает в OutNormalizedMatrixAttributeValues значение InNormalizedMatrixAttributeValues
```

<a id="sym-873136"></a>

## UDMXModulator_PixelMappingFrameDelay::ModulateMatrix_Implementation::__anon747973960302

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Modulators/DMXModulator_PixelMappingFrameDelay.cpp, строка 48 · function

```
UDMXModulator_PixelMappingFrameDelay::ModulateMatrix_Implementation::__anon747973960302(const TSharedRef<FMatrixBufferElement>& Element)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — []
49 Возвращает Element->WakeFrame <= GFrameNumber
```

<a id="sym-873137"></a>

## UDMXModulator_PixelMappingFrameDelay::ModulateMatrix_Implementation::__anon747973960402

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Modulators/DMXModulator_PixelMappingFrameDelay.cpp, строка 60 · function

```
UDMXModulator_PixelMappingFrameDelay::ModulateMatrix_Implementation::__anon747973960402(const TSharedRef<FMatrixBufferElement>& Element)
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — []
61 Возвращает Element->WakeFrame <= GFrameNumber
```

<a id="sym-873138"></a>

## UDMXModulator_PixelMappingFrameDelay::Modulate_Implementation

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Modulators/DMXModulator_PixelMappingFrameDelay.h, строка 22 · prototype

```
void UDMXModulator_PixelMappingFrameDelay::Modulate_Implementation(UDMXEntityFixturePatch * FixturePatch,const TMap<FDMXAttributeName,float> & InNormalizedAttributeValues,TMap<FDMXAttributeName,float> & OutNormalizedAttributeValues)
```

[Разбор связанной реализации](symbols-0874.md#sym-873132)

Комментарий исходника

```
RGB to CMY implementation
```

<a id="sym-873139"></a>

## UDMXModulator_PixelMappingFrameDelay::ModulateMatrix_Implementation

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Modulators/DMXModulator_PixelMappingFrameDelay.h, строка 25 · prototype

```
void UDMXModulator_PixelMappingFrameDelay::ModulateMatrix_Implementation(UDMXEntityFixturePatch * FixturePatch,const TArray<FDMXNormalizedAttributeValueMap> & InNormalizedMatrixAttributeValues,TArray<FDMXNormalizedAttributeValueMap> & OutNormalizedMatrixAttributeValues)
```

[Разбор связанной реализации](symbols-0874.md#sym-873135)

Комментарий исходника

```
Matrix RGB to CMY implementation
```

<a id="sym-873140"></a>

## UDMXModulator_PixelMappingFrameDelay::FBufferElement::FBufferElement

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Modulators/DMXModulator_PixelMappingFrameDelay.h, строка 36 · function

```
UDMXModulator_PixelMappingFrameDelay::FBufferElement::FBufferElement()
```

AST · строки 36–37

```
37 Пустое тело функции.
```

<a id="sym-873141"></a>

## UDMXModulator_PixelMappingFrameDelay::FBufferElement::FBufferElement

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Modulators/DMXModulator_PixelMappingFrameDelay.h, строка 39 · function

```
UDMXModulator_PixelMappingFrameDelay::FBufferElement::FBufferElement(int32 InWakeFrame,const TMap<FDMXAttributeName,float> & InNormalizedAttributeValues)
```

AST · строки 39–42

```
40 Инициализирует — : NormalizedAttributeValues(InNormalizedAttributeValues) , WakeFrame(InWakeFrame)
42 Пустое тело функции.
```

<a id="sym-873142"></a>

## UDMXModulator_PixelMappingFrameDelay::FMatrixBufferElement::FMatrixBufferElement

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Modulators/DMXModulator_PixelMappingFrameDelay.h, строка 56 · function

```
UDMXModulator_PixelMappingFrameDelay::FMatrixBufferElement::FMatrixBufferElement()
```

AST · строки 56–57

```
57 Пустое тело функции.
```

<a id="sym-873143"></a>

## UDMXModulator_PixelMappingFrameDelay::FMatrixBufferElement::FMatrixBufferElement

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Modulators/DMXModulator_PixelMappingFrameDelay.h, строка 59 · function

```
UDMXModulator_PixelMappingFrameDelay::FMatrixBufferElement::FMatrixBufferElement(int32 InWakeFrame,const TArray<FDMXNormalizedAttributeValueMap> & InNormalizedMatrixAttributeValues)
```

AST · строки 59–62

```
60 Инициализирует — : NormalizedMatrixAttributeValues(InNormalizedMatrixAttributeValues) , WakeFrame(InWakeFrame)
62 Пустое тело функции.
```

<a id="sym-873144"></a>

## FDMXPixelMappingComponentTemplate::FDMXPixelMappingComponentTemplate

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Templates/DMXPixelMappingComponentTemplate.cpp, строка 12 · function

```
FDMXPixelMappingComponentTemplate::FDMXPixelMappingComponentTemplate(TSubclassOf<UDMXPixelMappingBaseComponent> InComponentClass)
```

AST · строки 12–20

```
13 Инициализирует — : ComponentClass(InComponentClass.Get())
15 Вызывает check(InComponentClass)
17 Объявляет — UDMXPixelMappingBaseComponent* DefaultComponent = ComponentClass->GetDefaultObject<UDMXPixelMappingBaseComponent>();
19 Записывает в Name значение FText::FromString(DefaultComponent->GetNamePrefix().ToString())
```

<a id="sym-873145"></a>

## FDMXPixelMappingComponentTemplate::FDMXPixelMappingComponentTemplate

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Templates/DMXPixelMappingComponentTemplate.cpp, строка 22 · function

```
FDMXPixelMappingComponentTemplate::FDMXPixelMappingComponentTemplate(TSubclassOf<UDMXPixelMappingBaseComponent> InComponentClass,const FDMXEntityFixturePatchRef & InFixturePatchRef)
```

AST · строки 22–34

```
23 Инициализирует — : ComponentClass(InComponentClass.Get()) , FixturePatchRef(InFixturePatchRef)
26 Вызывает check(ComponentClass.IsValid())
29 Вызывает check(ComponentClass.Get() == UDMXPixelMappingFixtureGroupItemComponent::StaticClass() || ComponentClass.Get() == UDMXPixelMappingMatrixComponent::StaticClass())
31 Объявляет — UDMXPixelMappingBaseComponent* DefaultComponent = ComponentClass->GetDefaultObject<UDMXPixelMappingBaseComponent>();
33 Записывает в Name значение FText::FromString(DefaultComponent->GetNamePrefix().ToString())
```

<a id="sym-873146"></a>

## FDMXPixelMappingComponentTemplate::GetCategory

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Templates/DMXPixelMappingComponentTemplate.cpp, строка 37 · function

```
FText FDMXPixelMappingComponentTemplate::GetCategory() const
```

AST · строки 37–41

```
39 Объявляет — UDMXPixelMappingOutputComponent* OutputComponent = ComponentClass->GetDefaultObject<UDMXPixelMappingOutputComponent>();
40 Возвращает OutputComponent->GetPaletteCategory()
```

<a id="sym-873147"></a>

## FDMXPixelMappingComponentTemplate::CreateComponentInternal

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Templates/DMXPixelMappingComponentTemplate.cpp, строка 44 · function

```
UDMXPixelMappingBaseComponent * FDMXPixelMappingComponentTemplate::CreateComponentInternal(UDMXPixelMappingRootComponent * InRootComponent)
```

AST · строки 44–100

```
46 Объявляет — const UDMXPixelMapping* PixelMapping = InRootComponent ? InRootComponent->GetPixelMapping() : nullptr;
47 Если (!ensureMsgf(PixelMapping && InRootComponent, TEXT("Tried to create components from template but PixelMapping or RootComponent were invalid.")))
49   Возвращает nullptr
53 Объявляет — UDMXPixelMappingBaseComponent* DefaultComponent = ComponentClass->GetDefaultObject<UDMXPixelMappingBaseComponent>();
54 Объявляет — FName UniqueName = MakeUniqueObjectName(InRootComponent, ComponentClass.Get(), DefaultComponent->GetNamePrefix());
56 Объявляет — UDMXPixelMappingBaseComponent* NewComponent = nullptr;
57 Если (ComponentClass.Get() == UDMXPixelMappingFixtureGroupItemComponent::StaticClass())
60   Объявляет — UDMXPixelMappingFixtureGroupItemComponent* NewGroupItemComponent = NewObject<UDMXPixelMappingFixtureGroupItemComponent>(InRootComponent, ComponentClass.Get(), UniqueName, RF_Transactional | RF_Public);
62   Записывает в NewGroupItemComponent->FixturePatchRef значение FixturePatchRef
64   Записывает в NewComponent значение NewGroupItemComponent
66 Иначе
66   Если (ComponentClass.Get() == UDMXPixelMappingMatrixComponent::StaticClass())
68     Объявляет — UDMXPixelMappingMatrixComponent* NewMatrixComponent = NewObject<UDMXPixelMappingMatrixComponent>(InRootComponent, ComponentClass.Get(), UniqueName, RF_Transactional | RF_Public);
69     Записывает в NewMatrixComponent->FixturePatchRef значение FixturePatchRef
71     Записывает в NewComponent значение NewMatrixComponent
73   Иначе
75     Объявляет — UDMXPixelMappingBaseComponent* NewBaseComponent = NewObject<UDMXPixelMappingBaseComponent>(InRootComponent, ComponentClass.Get(), UniqueName, RF_Transactional | RF_Public);
77     Записывает в NewComponent значение NewBaseComponent
79 Вызывает check(NewComponent)
82 Если (UDMXPixelMappingOutputDMXComponent* NewComponentWithPatch = Cast<UDMXPixelMappingOutputDMXComponent>(NewComponent))
84   Объявляет — const UDMXEntityFixturePatch* Patch = NewComponentWithPatch->FixturePatchRef.GetFixturePatch();
85   Если (Patch)
88     Записывает в UniqueName значение MakeUniqueObjectName(NewComponentWithPatch->GetOuter(), NewComponentWithPatch->GetClass(), *Patch->Name)
89     Объявляет — const FString NewNameStr = UniqueName.ToString();
90     Вызывает NewComponentWithPatch->Rename(*NewNameStr)
92     Ветка препроцессора — #if WITH_EDITOR
94       Записывает в NewComponentWithPatch->bUsePatchColor значение PixelMapping->bNewComponentsUsePatchColor
99 Возвращает NewComponent
```

<a id="sym-873148"></a>

## UDMXPixelMappingSubsystem::GetDMXPixelMappingSubsystem_Pure

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Blueprint/DMXPixelMappingSubsystem.h, строка 19 · prototype

```
UDMXPixelMappingSubsystem * UDMXPixelMappingSubsystem::GetDMXPixelMappingSubsystem_Pure()
```

[Разбор связанной реализации](symbols-0873.md#sym-872815)

Комментарий исходника

```
Get a DMX PixelMapping Subsystem, pure version
```

<a id="sym-873149"></a>

## UDMXPixelMappingSubsystem::GetDMXPixelMappingSubsystem_Callable

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Blueprint/DMXPixelMappingSubsystem.h, строка 23 · prototype

```
UDMXPixelMappingSubsystem * UDMXPixelMappingSubsystem::GetDMXPixelMappingSubsystem_Callable()
```

[Разбор связанной реализации](symbols-0873.md#sym-872816)

Комментарий исходника

```
Get a DMX PixelMapping Subsystem, callable version
```

<a id="sym-873150"></a>

## UDMXPixelMappingSubsystem::GetDMXPixelMapping

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Blueprint/DMXPixelMappingSubsystem.h, строка 27 · prototype

```
UDMXPixelMapping * UDMXPixelMappingSubsystem::GetDMXPixelMapping(UDMXPixelMapping * InPixelMapping)
```

[Разбор связанной реализации](symbols-0873.md#sym-872817)

Комментарий исходника

```
Load Pixel Mapping asset
```

<a id="sym-873151"></a>

## UDMXPixelMappingSubsystem::GetRendererComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Blueprint/DMXPixelMappingSubsystem.h, строка 38 · prototype

```
UDMXPixelMappingRendererComponent * UDMXPixelMappingSubsystem::GetRendererComponent(UDMXPixelMapping * InDMXPixelMapping,const FName & InComponentName)
```

[Разбор связанной реализации](symbols-0873.md#sym-872818)

Комментарий исходника

```
Get Renderer component. Only for K2 blueprint nodes 

@param			InDMXPixelMapping Pixel Mapping UObject Asset
@param			InComponentName Name of looking renderer component

@return Pointer to the component or nullptr
```

<a id="sym-873152"></a>

## UDMXPixelMappingSubsystem::GetOutputDMXComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Blueprint/DMXPixelMappingSubsystem.h, строка 49 · prototype

```
UDMXPixelMappingOutputDMXComponent * UDMXPixelMappingSubsystem::GetOutputDMXComponent(UDMXPixelMapping * InDMXPixelMapping,const FName & InComponentName)
```

[Разбор связанной реализации](symbols-0873.md#sym-872819)

Комментарий исходника

```
Get OutputDMX component. Only for K2 blueprint nodes

@param			InDMXPixelMapping Pixel Mapping UObject Asset
@param			InComponentName Name of looking OutputDMX component

@return Pointer to the component or nullptr
```

<a id="sym-873153"></a>

## UDMXPixelMappingSubsystem::GetFixtureGroupComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Blueprint/DMXPixelMappingSubsystem.h, строка 60 · prototype

```
UDMXPixelMappingFixtureGroupComponent * UDMXPixelMappingSubsystem::GetFixtureGroupComponent(UDMXPixelMapping * InDMXPixelMapping,const FName & InComponentName)
```

[Разбор связанной реализации](symbols-0873.md#sym-872820)

Комментарий исходника

```
Get FixtureGroup component. Only for K2 blueprint nodes

@param			InDMXPixelMapping Pixel Mapping UObject Asset
@param			InComponentName Name of looking FixtureGroup component

@return Pointer to the component or nullptr
```

<a id="sym-873154"></a>

## UDMXPixelMappingSubsystem::GetMatrixComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Blueprint/DMXPixelMappingSubsystem.h, строка 71 · prototype

```
UDMXPixelMappingMatrixComponent * UDMXPixelMappingSubsystem::GetMatrixComponent(UDMXPixelMapping * InDMXPixelMapping,const FName & InComponentName)
```

[Разбор связанной реализации](symbols-0873.md#sym-872821)

Комментарий исходника

```
Get Matrix component. Only for K2 blueprint nodes

@param			InDMXPixelMapping Pixel Mapping UObject Asset
@param			InComponentName Name of looking Matrix component

@return Pointer to the component or nullptr
```

<a id="sym-873155"></a>

## UDMXPixelMappingColorSpace::SetRGBA

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/ColorSpace/DMXPixelMappingColorSpace.h, строка 27 · prototype

```
void UDMXPixelMappingColorSpace::SetRGBA(const FLinearColor & InColor)
```

Явное объявление · строки 27–27

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-873156"></a>

## UDMXPixelMappingColorSpace::ResetToBlack

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/ColorSpace/DMXPixelMappingColorSpace.h, строка 30 · prototype

```
void UDMXPixelMappingColorSpace::ResetToBlack()
```

[Разбор связанной реализации](symbols-0873.md#sym-872822)

Комментарий исходника

```
Resets the color to black, and any luminance to zero
```

<a id="sym-873157"></a>

## UDMXPixelMappingColorSpace::GetAttributeNameToValueMap

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/ColorSpace/DMXPixelMappingColorSpace.h, строка 33 · function

```
const TMap<FDMXAttributeName,float> & UDMXPixelMappingColorSpace::GetAttributeNameToValueMap()
```

Границы Ctags · строки 33–33

```
33 Возвращает AttributeNameToValueMap
```

<a id="sym-873158"></a>

## UDMXPixelMappingColorSpace::GetOnPostEditChangedProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/ColorSpace/DMXPixelMappingColorSpace.h, строка 37 · function

```
FDMXPixelMappingColorSpacePostEditChangePropertyDelegate & UDMXPixelMappingColorSpace::GetOnPostEditChangedProperty()
```

Границы Ctags · строки 37–37

```
37 Возвращает OnPostEditChangeProperty
```

<a id="sym-873159"></a>

## UDMXPixelMappingColorSpace::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/ColorSpace/DMXPixelMappingColorSpace.h, строка 47 · prototype

```
void UDMXPixelMappingColorSpace::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872823)

<a id="sym-873160"></a>

## UDMXPixelMappingColorSpace::SetAttributeValue

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/ColorSpace/DMXPixelMappingColorSpace.h, строка 52 · prototype

```
void UDMXPixelMappingColorSpace::SetAttributeValue(const FDMXAttributeName & AttributeName,float Value)
```

[Разбор связанной реализации](symbols-0873.md#sym-872824)

Комментарий исходника

```
Sets an Attribute Value
```

<a id="sym-873161"></a>

## UDMXPixelMappingColorSpace::ClearCachedAttributeValues

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/ColorSpace/DMXPixelMappingColorSpace.h, строка 55 · prototype

```
void UDMXPixelMappingColorSpace::ClearCachedAttributeValues()
```

[Разбор связанной реализации](symbols-0873.md#sym-872825)

Комментарий исходника

```
Clears cached Attribtues
```

<a id="sym-873162"></a>

## UDMXPixelMappingBaseComponent::DECLARE_EVENT_TwoParams

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 40 · prototype

```
UDMXPixelMappingBaseComponent::DECLARE_EVENT_TwoParams(UDMXPixelMappingBaseComponent,FDMXPixelMappingOnComponentAdded,UDMXPixelMapping *,UDMXPixelMappingBaseComponent *)
```

Явное объявление · строки 40–40

```
Объявляет событие. Аргументы объявления — (UDMXPixelMappingBaseComponent,FDMXPixelMappingOnComponentAdded,UDMXPixelMapping *,UDMXPixelMappingBaseComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-873163"></a>

## UDMXPixelMappingBaseComponent::DECLARE_EVENT_TwoParams

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 41 · prototype

```
UDMXPixelMappingBaseComponent::DECLARE_EVENT_TwoParams(UDMXPixelMappingBaseComponent,FDMXPixelMappingOnComponentRemoved,UDMXPixelMapping *,UDMXPixelMappingBaseComponent *)
```

Явное объявление · строки 41–41

```
Объявляет событие. Аргументы объявления — (UDMXPixelMappingBaseComponent,FDMXPixelMappingOnComponentRemoved,UDMXPixelMapping *,UDMXPixelMappingBaseComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-873164"></a>

## UDMXPixelMappingBaseComponent::DECLARE_EVENT_OneParam

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 42 · prototype

```
UDMXPixelMappingBaseComponent::DECLARE_EVENT_OneParam(UDMXPixelMappingBaseComponent,FDMXPixelMappingOnComponentRenamed,UDMXPixelMappingBaseComponent *)
```

Явное объявление · строки 42–42

```
Объявляет событие. Аргументы объявления — (UDMXPixelMappingBaseComponent,FDMXPixelMappingOnComponentRenamed,UDMXPixelMappingBaseComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-873165"></a>

## UDMXPixelMappingBaseComponent::GetOnComponentAdded

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 46 · prototype

```
FDMXPixelMappingOnComponentAdded & UDMXPixelMappingBaseComponent::GetOnComponentAdded()
```

Комментарий исходника

```
Gets an Event broadcast when a component was added
```

<a id="sym-873166"></a>

## UDMXPixelMappingBaseComponent::GetOnComponentRemoved

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 49 · prototype

```
FDMXPixelMappingOnComponentRemoved & UDMXPixelMappingBaseComponent::GetOnComponentRemoved()
```

[Разбор связанной реализации](symbols-0873.md#sym-872843)

Комментарий исходника

```
Gets an Event broadcast when a component was added
```

<a id="sym-873167"></a>

## UDMXPixelMappingBaseComponent::GetOnComponentRenamed

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 52 · prototype

```
FDMXPixelMappingOnComponentRenamed & UDMXPixelMappingBaseComponent::GetOnComponentRenamed()
```

[Разбор связанной реализации](symbols-0873.md#sym-872844)

Комментарий исходника

```
Gets an Event broadcast this uobject was renamed. Note this is only raised after UObject::Rename, not after SetUserName.
```

<a id="sym-873168"></a>

## UDMXPixelMappingBaseComponent::PostRename

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 55 · prototype

```
void UDMXPixelMappingBaseComponent::PostRename(UObject * OldOuter,const FName OldName)
```

[Разбор связанной реализации](symbols-0873.md#sym-872846)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-873169"></a>

## UDMXPixelMappingBaseComponent::Serialize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 56 · prototype

```
void UDMXPixelMappingBaseComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0873.md#sym-872845)

<a id="sym-873170"></a>

## UDMXPixelMappingBaseComponent::PostEditUndo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 58 · prototype

```
void UDMXPixelMappingBaseComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-0873.md#sym-872847)

<a id="sym-873171"></a>

## UDMXPixelMappingBaseComponent::ValidateProperties

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 67 · function

```
bool UDMXPixelMappingBaseComponent::ValidateProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–67

```
67 Возвращает true
```

<a id="sym-873172"></a>

## UDMXPixelMappingBaseComponent::GetNamePrefix

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 72 · prototype

```
const FName & UDMXPixelMappingBaseComponent::GetNamePrefix()
```

[Разбор связанной реализации](symbols-0873.md#sym-872848)

Комментарий исходника

```
Helper function for generating UObject name, the child should implement their own logic for Prefix name generation.
```

<a id="sym-873173"></a>

## UDMXPixelMappingBaseComponent::GetChildrenCount

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 79 · prototype

```
int32 UDMXPixelMappingBaseComponent::GetChildrenCount() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872849)

Комментарий исходника

```
Get the number of children components
```

<a id="sym-873174"></a>

## UDMXPixelMappingBaseComponent::GetChildAt

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 82 · prototype

```
UDMXPixelMappingBaseComponent * UDMXPixelMappingBaseComponent::GetChildAt(int32 Index) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872856)

Комментарий исходника

```
Get the child component by the given index.
```

<a id="sym-873175"></a>

## UDMXPixelMappingBaseComponent::GetChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 85 · function

```
const TArray<UDMXPixelMappingBaseComponent * > & UDMXPixelMappingBaseComponent::GetChildren() const
```

Границы Ctags · строки 85–85

```
85 Возвращает Children
```

<a id="sym-873176"></a>

## UDMXPixelMappingBaseComponent::GetChildComponentsRecursively

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 88 · prototype

```
void UDMXPixelMappingBaseComponent::GetChildComponentsRecursively(TArray<UDMXPixelMappingBaseComponent * > & Components)
```

[Разбор связанной реализации](symbols-0873.md#sym-872863)

Комментарий исходника

```
Gathers descendant child Components of a parent Component.
```

<a id="sym-873177"></a>

## UDMXPixelMappingBaseComponent::AddChild

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 95 · prototype

```
void UDMXPixelMappingBaseComponent::AddChild(UDMXPixelMappingBaseComponent * InComponent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872857)

Комментарий исходника

```
Add a new child componet

@param InComponent    Component instance object
```

<a id="sym-873178"></a>

## UDMXPixelMappingBaseComponent::RemoveChild

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 98 · prototype

```
void UDMXPixelMappingBaseComponent::RemoveChild(UDMXPixelMappingBaseComponent * InComponent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872858)

Комментарий исходника

```
Remove the child component by the given component object.
```

<a id="sym-873179"></a>

## UDMXPixelMappingBaseComponent::ClearChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 101 · prototype

```
void UDMXPixelMappingBaseComponent::ClearChildren()
```

[Разбор связанной реализации](symbols-0873.md#sym-872859)

Комментарий исходника

```
Remove all children
```

<a id="sym-873180"></a>

## UDMXPixelMappingBaseComponent::CanBeMovedTo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 104 · function

```
bool UDMXPixelMappingBaseComponent::CanBeMovedTo(const UDMXPixelMappingBaseComponent * Component) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 104–107

```
106 Возвращает false
```

<a id="sym-873181"></a>

## UDMXPixelMappingBaseComponent::GetUserFriendlyName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 111 · prototype

```
FString UDMXPixelMappingBaseComponent::GetUserFriendlyName() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872860)

Комментарий исходника

```
DEPRECATED 5.3
```

<a id="sym-873182"></a>

## UDMXPixelMappingBaseComponent::GetUserName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 114 · prototype

```
FString UDMXPixelMappingBaseComponent::GetUserName() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872861)

Комментарий исходника

```
Returns the name of the component. If user name is set returns the custom user name (see SetUserName)
```

<a id="sym-873183"></a>

## UDMXPixelMappingBaseComponent::SetUserName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 117 · prototype

```
void UDMXPixelMappingBaseComponent::SetUserName(const FString & NewName)
```

[Разбор связанной реализации](symbols-0873.md#sym-872862)

Комментарий исходника

```
Sets the custom user name. If set, GetUserName returns this name.
```

<a id="sym-873184"></a>

## UDMXPixelMappingBaseComponent::ForEachChild

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 124 · prototype

```
void UDMXPixelMappingBaseComponent::ForEachChild(TFunctionRef<void (UDMXPixelMappingBaseComponent *)> Predicate,bool bIsRecursive)
```

Комментарий исходника

```
Loop through all child by given Predicate 

@param bIsRecursive		Should it loop recursively
```

<a id="sym-873185"></a>

## UDMXPixelMappingBaseComponent::GetFirstChildOfClass

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 132 · function

```
TComponentClass * UDMXPixelMappingBaseComponent::GetFirstChildOfClass()
```

AST · строки 132–142

```
134 Объявляет — TComponentClass* FoundObject = nullptr;
135 Вызывает ForEachComponentOfClass<TComponentClass>([this, &FoundObject](TComponentClass* InObject) { FoundObject = InObject; return; }, true)
141 Возвращает FoundObject
```

<a id="sym-873186"></a>

## UDMXPixelMappingBaseComponent::GetFirstChildOfClass::__anona3698bf90102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 136 · function

```
UDMXPixelMappingBaseComponent::GetFirstChildOfClass::__anona3698bf90102(TComponentClass* InObject)
```

Лямбда AST · строки 136–139

```
135 Захват лямбды — [this, &FoundObject]
137 Записывает в FoundObject значение InObject
138 Завершает вызов без значения
```

<a id="sym-873187"></a>

## UDMXPixelMappingBaseComponent::ForEachChildOfClass

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 150 · function

```
void UDMXPixelMappingBaseComponent::ForEachChildOfClass(TComponentPredicateType<TComponentClass> Predicate,bool bIsRecursive)
```

AST · строки 150–158

```
152 Вызывает ForEachChild([&Predicate](UDMXPixelMappingBaseComponent* InComponent) { if (TComponentClass* CastComponent = Cast<TComponentClass>(InComponent)) { Predicate(CastComponent); } }, bIsRecursive)
```

<a id="sym-873188"></a>

## UDMXPixelMappingBaseComponent::ForEachChildOfClass::__anona3698bf90202

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 152 · function

```
UDMXPixelMappingBaseComponent::ForEachChildOfClass::__anona3698bf90202(UDMXPixelMappingBaseComponent* InComponent)
```

Лямбда AST · строки 152–157

```
152 Захват лямбды — [&Predicate]
153 Если (TComponentClass* CastComponent = Cast<TComponentClass>(InComponent))
155   Вызывает Predicate(CastComponent)
```

<a id="sym-873189"></a>

## UDMXPixelMappingBaseComponent::GetPixelMapping

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 161 · prototype

```
UDMXPixelMapping * UDMXPixelMappingBaseComponent::GetPixelMapping() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872851)

Комментарий исходника

```
Get Pixel Mapping asset UObject
```

<a id="sym-873190"></a>

## UDMXPixelMappingBaseComponent::GetRootComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 164 · prototype

```
const UDMXPixelMappingRootComponent * UDMXPixelMappingBaseComponent::GetRootComponent() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872852)

Комментарий исходника

```
Get root component of the component tree
```

<a id="sym-873191"></a>

## UDMXPixelMappingBaseComponent::GetRootComponentChecked

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 167 · prototype

```
const UDMXPixelMappingRootComponent * UDMXPixelMappingBaseComponent::GetRootComponentChecked() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872853)

Комментарий исходника

```
Get the root component and not allow a null option.
```

<a id="sym-873192"></a>

## UDMXPixelMappingBaseComponent::GetRendererComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 175 · prototype

```
UDMXPixelMappingRendererComponent * UDMXPixelMappingBaseComponent::GetRendererComponent()
```

[Разбор связанной реализации](symbols-0873.md#sym-872854)

Комментарий исходника

```
Get renderer component associated with current component
It could be this component itself if this component is root component
It could be parent component if that is pixel component
It could be nullptr if that is Root component
```

<a id="sym-873193"></a>

## UDMXPixelMappingBaseComponent::ResetDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 183 · function

```
void UDMXPixelMappingBaseComponent::ResetDMX(EDMXPixelMappingResetDMXMode ResetMode=EDMXPixelMappingResetDMXMode::SendDefaultValues)
```

Границы Ctags · строки 183–183

```
183 Пустое тело функции.
```

<a id="sym-873194"></a>

## UDMXPixelMappingBaseComponent::SendDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 187 · function

```
void UDMXPixelMappingBaseComponent::SendDMX()
```

Границы Ctags · строки 187–187

```
187 Пустое тело функции.
```

<a id="sym-873195"></a>

## UDMXPixelMappingBaseComponent::Render

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 191 · function

```
void UDMXPixelMappingBaseComponent::Render()
```

Границы Ctags · строки 191–191

```
191 Пустое тело функции.
```

<a id="sym-873196"></a>

## UDMXPixelMappingBaseComponent::RenderAndSendDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 195 · function

```
void UDMXPixelMappingBaseComponent::RenderAndSendDMX()
```

Границы Ctags · строки 195–195

```
195 Пустое тело функции.
```

<a id="sym-873197"></a>

## UDMXPixelMappingBaseComponent::GetFirstParentByClass

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 203 · function

```
TComponentClass * UDMXPixelMappingBaseComponent::GetFirstParentByClass(UDMXPixelMappingBaseComponent * InComponent)
```

AST · строки 203–218

```
205 Если (!InComponent->WeakParent.IsValid())
207   Возвращает nullptr
210 Если (TComponentClass* SearchComponentbyType = Cast<TComponentClass>(InComponent->GetParent()))
212   Возвращает SearchComponentbyType
214 Иначе
216   Возвращает GetFirstParentByClass<TComponentClass>(InComponent->GetParent())
```

<a id="sym-873198"></a>

## UDMXPixelMappingBaseComponent::ForComponentAndChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 221 · prototype

```
void UDMXPixelMappingBaseComponent::ForComponentAndChildren(UDMXPixelMappingBaseComponent * Component,TComponentPredicate Predicate)
```

[Разбор связанной реализации](symbols-0873.md#sym-872855)

Комментарий исходника

```
Recursively loop through all child by given Component and Predicate
```

<a id="sym-873199"></a>

## UDMXPixelMappingBaseComponent::GetParent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 228 · function

```
UDMXPixelMappingBaseComponent * UDMXPixelMappingBaseComponent::GetParent() const
```

Возвращает результат WeakParent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–228

```
228 Возвращает WeakParent.Get()
```

<a id="sym-873200"></a>

## UDMXPixelMappingBaseComponent::HasValidParent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 231 · function

```
bool UDMXPixelMappingBaseComponent::HasValidParent() const
```

Возвращает результат WeakParent.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–231

```
231 Возвращает WeakParent.IsValid()
```

<a id="sym-873201"></a>

## UDMXPixelMappingBaseComponent::SetParent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 235 · function

```
void UDMXPixelMappingBaseComponent::SetParent(const TWeakObjectPtr<UDMXPixelMappingBaseComponent> & NewParent)
```

Выполняет присваивание WeakParent из NewParent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 235–235

```
235 Записывает в WeakParent значение NewParent
```

<a id="sym-873202"></a>

## UDMXPixelMappingBaseComponent::NotifyAddedToParent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 248 · prototype

```
void UDMXPixelMappingBaseComponent::NotifyAddedToParent()
```

[Разбор связанной реализации](symbols-0873.md#sym-872865)

Комментарий исходника

```
Called when the component was added to a parent
```

<a id="sym-873203"></a>

## UDMXPixelMappingBaseComponent::NotifyRemovedFromParent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingBaseComponent.h, строка 251 · prototype

```
void UDMXPixelMappingBaseComponent::NotifyRemovedFromParent()
```

[Разбор связанной реализации](symbols-0873.md#sym-872866)

Комментарий исходника

```
Called when the component was added to a parent
```

<a id="sym-873204"></a>

## UDMXPixelMappingFixtureGroupComponent::UDMXPixelMappingFixtureGroupComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupComponent.h, строка 26 · prototype

```
UDMXPixelMappingFixtureGroupComponent::UDMXPixelMappingFixtureGroupComponent()
```

[Разбор связанной реализации](symbols-0873.md#sym-872883)

Комментарий исходника

```
Default Constructor
```

<a id="sym-873205"></a>

## UDMXPixelMappingFixtureGroupComponent::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupComponent.h, строка 30 · prototype

```
void UDMXPixelMappingFixtureGroupComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872884)

<a id="sym-873206"></a>

## UDMXPixelMappingFixtureGroupComponent::PostEditUndo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupComponent.h, строка 31 · prototype

```
void UDMXPixelMappingFixtureGroupComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-0873.md#sym-872885)

<a id="sym-873207"></a>

## UDMXPixelMappingFixtureGroupComponent::GetNamePrefix

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupComponent.h, строка 36 · prototype

```
const FName & UDMXPixelMappingFixtureGroupComponent::GetNamePrefix()
```

[Разбор связанной реализации](symbols-0873.md#sym-872886)

Комментарий исходника

```
~ Begin UDMXPixelMappingBaseComponent implementation
```

<a id="sym-873208"></a>

## UDMXPixelMappingFixtureGroupComponent::AddChild

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupComponent.h, строка 37 · prototype

```
void UDMXPixelMappingFixtureGroupComponent::AddChild(UDMXPixelMappingBaseComponent * InComponent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872887)

<a id="sym-873209"></a>

## UDMXPixelMappingFixtureGroupComponent::CanBeMovedTo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupComponent.h, строка 38 · prototype

```
bool UDMXPixelMappingFixtureGroupComponent::CanBeMovedTo(const UDMXPixelMappingBaseComponent * Component) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872900)

<a id="sym-873210"></a>

## UDMXPixelMappingFixtureGroupComponent::ResetDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupComponent.h, строка 39 · prototype

```
void UDMXPixelMappingFixtureGroupComponent::ResetDMX(EDMXPixelMappingResetDMXMode ResetMode=EDMXPixelMappingResetDMXMode::SendDefaultValues)
```

[Разбор связанной реализации](symbols-0873.md#sym-872888)

<a id="sym-873211"></a>

## UDMXPixelMappingFixtureGroupComponent::SendDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupComponent.h, строка 40 · prototype

```
void UDMXPixelMappingFixtureGroupComponent::SendDMX()
```

[Разбор связанной реализации](symbols-0873.md#sym-872890)

<a id="sym-873212"></a>

## UDMXPixelMappingFixtureGroupComponent::GetUserName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupComponent.h, строка 41 · prototype

```
FString UDMXPixelMappingFixtureGroupComponent::GetUserName() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872894)

<a id="sym-873213"></a>

## UDMXPixelMappingFixtureGroupComponent::SetPosition

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupComponent.h, строка 45 · prototype

```
void UDMXPixelMappingFixtureGroupComponent::SetPosition(const FVector2D & NewPosition)
```

[Разбор связанной реализации](symbols-0873.md#sym-872895)

Комментарий исходника

```
~ Begin UDMXPixelMappingOutputComponent implementation
```

<a id="sym-873214"></a>

## UDMXPixelMappingFixtureGroupComponent::SetPositionRotated

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupComponent.h, строка 46 · prototype

```
void UDMXPixelMappingFixtureGroupComponent::SetPositionRotated(FVector2D NewRotatedPosition)
```

[Разбор связанной реализации](symbols-0873.md#sym-872896)

<a id="sym-873215"></a>

## UDMXPixelMappingFixtureGroupComponent::SetSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupComponent.h, строка 47 · prototype

```
void UDMXPixelMappingFixtureGroupComponent::SetSize(const FVector2D & NewSize)
```

[Разбор связанной реализации](symbols-0873.md#sym-872897)

<a id="sym-873216"></a>

## UDMXPixelMappingFixtureGroupComponent::SetRotation

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupComponent.h, строка 48 · prototype

```
void UDMXPixelMappingFixtureGroupComponent::SetRotation(double NewRotation)
```

[Разбор связанной реализации](symbols-0873.md#sym-872898)

<a id="sym-873217"></a>

## UDMXPixelMappingFixtureGroupComponent::IsExposedToTemplate

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupComponent.h, строка 50 · function

```
bool UDMXPixelMappingFixtureGroupComponent::IsExposedToTemplate()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-873218"></a>

## UDMXPixelMappingFixtureGroupComponent::GetPaletteCategory

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupComponent.h, строка 51 · prototype

```
const FText UDMXPixelMappingFixtureGroupComponent::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-0873.md#sym-872899)

<a id="sym-873219"></a>

## UDMXPixelMappingFixtureGroupComponent::GetOnDMXLibraryChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupComponent.h, строка 56 · function

```
FSimpleMulticastDelegate & UDMXPixelMappingFixtureGroupComponent::GetOnDMXLibraryChanged()
```

Границы Ctags · строки 56–56

```
56 Возвращает OnDMXLibraryChangedDelegate
```

<a id="sym-873220"></a>

## UDMXPixelMappingFixtureGroupComponent::QueueDownsample

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupComponent.h, строка 59 · prototype

```
void UDMXPixelMappingFixtureGroupComponent::QueueDownsample()
```

[Разбор связанной реализации](symbols-0873.md#sym-872892)

<a id="sym-873221"></a>

## UDMXPixelMappingFixtureGroupItemComponent::UDMXPixelMappingFixtureGroupItemComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupItemComponent.h, строка 35 · prototype

```
UDMXPixelMappingFixtureGroupItemComponent::UDMXPixelMappingFixtureGroupItemComponent()
```

[Разбор связанной реализации](symbols-0873.md#sym-872901)

Комментарий исходника

```
Default Constructor
```

<a id="sym-873222"></a>

## UDMXPixelMappingFixtureGroupItemComponent::Serialize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupItemComponent.h, строка 39 · prototype

```
void UDMXPixelMappingFixtureGroupItemComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0873.md#sym-872902)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-873223"></a>

## UDMXPixelMappingFixtureGroupItemComponent::PostInitProperties

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupItemComponent.h, строка 40 · prototype

```
void UDMXPixelMappingFixtureGroupItemComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-0873.md#sym-872903)

<a id="sym-873224"></a>

## UDMXPixelMappingFixtureGroupItemComponent::PostLoad

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupItemComponent.h, строка 41 · prototype

```
void UDMXPixelMappingFixtureGroupItemComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0873.md#sym-872904)

<a id="sym-873225"></a>

## UDMXPixelMappingFixtureGroupItemComponent::BeginDestroy

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupItemComponent.h, строка 42 · prototype

```
void UDMXPixelMappingFixtureGroupItemComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-0873.md#sym-872905)

<a id="sym-873226"></a>

## UDMXPixelMappingFixtureGroupItemComponent::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupItemComponent.h, строка 44 · prototype

```
void UDMXPixelMappingFixtureGroupItemComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872906)

<a id="sym-873227"></a>

## UDMXPixelMappingFixtureGroupItemComponent::PostEditChangeChainProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupItemComponent.h, строка 45 · prototype

```
void UDMXPixelMappingFixtureGroupItemComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872907)

<a id="sym-873228"></a>

## UDMXPixelMappingFixtureGroupItemComponent::GetNamePrefix

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupItemComponent.h, строка 51 · prototype

```
const FName & UDMXPixelMappingFixtureGroupItemComponent::GetNamePrefix()
```

[Разбор связанной реализации](symbols-0873.md#sym-872909)

Комментарий исходника

```
~ Begin UDMXPixelMappingBaseComponent implementation
```

<a id="sym-873229"></a>

## UDMXPixelMappingFixtureGroupItemComponent::ResetDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupItemComponent.h, строка 52 · prototype

```
void UDMXPixelMappingFixtureGroupItemComponent::ResetDMX(EDMXPixelMappingResetDMXMode ResetMode=EDMXPixelMappingResetDMXMode::SendDefaultValues)
```

[Разбор связанной реализации](symbols-0873.md#sym-872911)

<a id="sym-873230"></a>

## UDMXPixelMappingFixtureGroupItemComponent::SendDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupItemComponent.h, строка 53 · prototype

```
void UDMXPixelMappingFixtureGroupItemComponent::SendDMX()
```

[Разбор связанной реализации](symbols-0873.md#sym-872912)

<a id="sym-873231"></a>

## UDMXPixelMappingFixtureGroupItemComponent::GetUserName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupItemComponent.h, строка 54 · prototype

```
FString UDMXPixelMappingFixtureGroupItemComponent::GetUserName() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872908)

<a id="sym-873232"></a>

## UDMXPixelMappingFixtureGroupItemComponent::IsVisible

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupItemComponent.h, строка 59 · prototype

```
bool UDMXPixelMappingFixtureGroupItemComponent::IsVisible() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872910)

<a id="sym-873233"></a>

## UDMXPixelMappingFixtureGroupItemComponent::IsOverParent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupItemComponent.h, строка 61 · prototype

```
bool UDMXPixelMappingFixtureGroupItemComponent::IsOverParent() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872916)

<a id="sym-873234"></a>

## UDMXPixelMappingFixtureGroupItemComponent::SetPosition

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupItemComponent.h, строка 62 · prototype

```
void UDMXPixelMappingFixtureGroupItemComponent::SetPosition(const FVector2D & NewPosition)
```

[Разбор связанной реализации](symbols-0873.md#sym-872914)

<a id="sym-873235"></a>

## UDMXPixelMappingFixtureGroupItemComponent::SetSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupItemComponent.h, строка 63 · prototype

```
void UDMXPixelMappingFixtureGroupItemComponent::SetSize(const FVector2D & NewSize)
```

[Разбор связанной реализации](symbols-0873.md#sym-872915)

<a id="sym-873236"></a>

## UDMXPixelMappingFixtureGroupItemComponent::GetOrCreatePixelMapRenderElement

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupItemComponent.h, строка 67 · prototype

```
TSharedRef<UE::DMXPixelMapping::Rendering::FPixelMapRenderElement> UDMXPixelMappingFixtureGroupItemComponent::GetOrCreatePixelMapRenderElement()
```

[Разбор связанной реализации](symbols-0873.md#sym-872917)

Комментарий исходника

```
Returns the pixel map render element for the matrix cell
```

<a id="sym-873237"></a>

## UDMXPixelMappingFixtureGroupItemComponent::CanBeMovedTo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupItemComponent.h, строка 70 · prototype

```
bool UDMXPixelMappingFixtureGroupItemComponent::CanBeMovedTo(const UDMXPixelMappingBaseComponent * Component) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872919)

Комментарий исходника

```
Check if a Component can be moved under another one (used for copy/move/duplicate)
```

<a id="sym-873238"></a>

## UDMXPixelMappingFixtureGroupItemComponent::UpdateRenderElement

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupItemComponent.h, строка 77 · prototype

```
void UDMXPixelMappingFixtureGroupItemComponent::UpdateRenderElement()
```

[Разбор связанной реализации](symbols-0873.md#sym-872920)

Комментарий исходника

```
Updates the rendered element
```

<a id="sym-873239"></a>

## UDMXPixelMappingFixtureGroupItemComponent::OnColorSpacePostEditChangeProperties

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupItemComponent.h, строка 81 · prototype

```
void UDMXPixelMappingFixtureGroupItemComponent::OnColorSpacePostEditChangeProperties(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872921)

Комментарий исходника

```
Called post edit change properties of the color space member
```

<a id="sym-873240"></a>

## UDMXPixelMappingFixtureGroupItemComponent::GetRendererComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupItemComponent.h, строка 85 · prototype

```
UDMXPixelMappingRendererComponent * UDMXPixelMappingFixtureGroupItemComponent::GetRendererComponent() const
```

Комментарий исходника

```
Helper that returns the renderer component this component belongs to
```

<a id="sym-873241"></a>

## UDMXPixelMappingFixtureGroupItemComponent::QueueDownsample

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupItemComponent.h, строка 97 · prototype

```
void UDMXPixelMappingFixtureGroupItemComponent::QueueDownsample()
```

[Разбор связанной реализации](symbols-0873.md#sym-872913)

Комментарий исходника

```
~ Begin UDMXPixelMappingOutputComponent implementation
```

<a id="sym-873242"></a>

## UDMXPixelMappingFixtureGroupItemComponent::GetDownsamplePixelIndex

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupItemComponent.h, строка 99 · function

```
int32 UDMXPixelMappingFixtureGroupItemComponent::GetDownsamplePixelIndex() const
```

AST · строки 99–99

```
99 Возвращает DownsamplePixelIndex
```

<a id="sym-873243"></a>

## UDMXPixelMappingFixtureGroupItemComponent::RenderWithInputAndSendDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupItemComponent.h, строка 105 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UDMXPixelMappingFixtureGroupItemComponent::RenderWithInputAndSendDMX()
```

[Разбор связанной реализации](symbols-0873.md#sym-872918)

<a id="sym-873244"></a>

## UDMXPixelMappingFixtureGroupItemComponent::CreateAttributeValues

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingFixtureGroupItemComponent.h, строка 111 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TMap<FDMXAttributeName,float> UDMXPixelMappingFixtureGroupItemComponent::CreateAttributeValues() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872923)

Комментарий исходника

```
DEPRECATED 5.2
```

<a id="sym-873245"></a>

## UDMXPixelMappingMatrixCellComponent::UDMXPixelMappingMatrixCellComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixCellComponent.h, строка 35 · prototype

```
UDMXPixelMappingMatrixCellComponent::UDMXPixelMappingMatrixCellComponent()
```

[Разбор связанной реализации](symbols-0873.md#sym-872924)

Комментарий исходника

```
Default Constructor
```

<a id="sym-873246"></a>

## UDMXPixelMappingMatrixCellComponent::PostInitProperties

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixCellComponent.h, строка 38 · prototype

```
void UDMXPixelMappingMatrixCellComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-0873.md#sym-872925)

Комментарий исходника

```
~ Begin UObject implementation
```

<a id="sym-873247"></a>

## UDMXPixelMappingMatrixCellComponent::PostLoad

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixCellComponent.h, строка 39 · prototype

```
void UDMXPixelMappingMatrixCellComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0873.md#sym-872926)

<a id="sym-873248"></a>

## UDMXPixelMappingMatrixCellComponent::BeginDestroy

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixCellComponent.h, строка 40 · prototype

```
void UDMXPixelMappingMatrixCellComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-0873.md#sym-872927)

<a id="sym-873249"></a>

## UDMXPixelMappingMatrixCellComponent::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixCellComponent.h, строка 42 · prototype

```
void UDMXPixelMappingMatrixCellComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872928)

<a id="sym-873250"></a>

## UDMXPixelMappingMatrixCellComponent::GetNamePrefix

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixCellComponent.h, строка 47 · prototype

```
const FName & UDMXPixelMappingMatrixCellComponent::GetNamePrefix()
```

[Разбор связанной реализации](symbols-0873.md#sym-872930)

Комментарий исходника

```
~ Begin UDMXPixelMappingBaseComponent implementation
```

<a id="sym-873251"></a>

## UDMXPixelMappingMatrixCellComponent::GetUserName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixCellComponent.h, строка 48 · prototype

```
FString UDMXPixelMappingMatrixCellComponent::GetUserName() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872931)

<a id="sym-873252"></a>

## UDMXPixelMappingMatrixCellComponent::IsOverParent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixCellComponent.h, строка 52 · prototype

```
bool UDMXPixelMappingMatrixCellComponent::IsOverParent() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872929)

Комментарий исходника

```
~ Begin UDMXPixelMappingOutputComponent implementation
```

<a id="sym-873253"></a>

## UDMXPixelMappingMatrixCellComponent::GetDownsamplePixelIndex

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixCellComponent.h, строка 53 · function

```
int32 UDMXPixelMappingMatrixCellComponent::GetDownsamplePixelIndex() const
```

AST · строки 53–53

```
53 Возвращает DownsamplePixelIndex
```

<a id="sym-873254"></a>

## UDMXPixelMappingMatrixCellComponent::QueueDownsample

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixCellComponent.h, строка 54 · prototype

```
void UDMXPixelMappingMatrixCellComponent::QueueDownsample()
```

[Разбор связанной реализации](symbols-0873.md#sym-872932)

<a id="sym-873255"></a>

## UDMXPixelMappingMatrixCellComponent::SetCellCoordinate

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixCellComponent.h, строка 57 · prototype

```
void UDMXPixelMappingMatrixCellComponent::SetCellCoordinate(FIntPoint InCellCoordinate)
```

[Разбор связанной реализации](symbols-0873.md#sym-872933)

<a id="sym-873256"></a>

## UDMXPixelMappingMatrixCellComponent::GetCellCoordinate

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixCellComponent.h, строка 58 · function

```
const FIntPoint & UDMXPixelMappingMatrixCellComponent::GetCellCoordinate()
```

Границы Ctags · строки 58–58

```
58 Возвращает CellCoordinate
```

<a id="sym-873257"></a>

## UDMXPixelMappingMatrixCellComponent::CanBeMovedTo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixCellComponent.h, строка 61 · prototype

```
bool UDMXPixelMappingMatrixCellComponent::CanBeMovedTo(const UDMXPixelMappingBaseComponent * Component) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872934)

Комментарий исходника

```
Check if a Component can be moved under another one (used for copy/move/duplicate)
```

<a id="sym-873258"></a>

## UDMXPixelMappingMatrixCellComponent::GetOrCreatePixelMapRenderElement

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixCellComponent.h, строка 64 · prototype

```
TSharedRef<UE::DMXPixelMapping::Rendering::FPixelMapRenderElement> UDMXPixelMappingMatrixCellComponent::GetOrCreatePixelMapRenderElement()
```

[Разбор связанной реализации](symbols-0873.md#sym-872935)

Комментарий исходника

```
Returns the pixel map render element for the matrix cell
```

<a id="sym-873259"></a>

## UDMXPixelMappingMatrixCellComponent::GetPixelMapColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixCellComponent.h, строка 67 · prototype

```
FLinearColor UDMXPixelMappingMatrixCellComponent::GetPixelMapColor() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872938)

Комментарий исходника

```
Gets the color of this cell
```

<a id="sym-873260"></a>

## UDMXPixelMappingMatrixCellComponent::UpdateRenderElement

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixCellComponent.h, строка 74 · prototype

```
void UDMXPixelMappingMatrixCellComponent::UpdateRenderElement()
```

[Разбор связанной реализации](symbols-0873.md#sym-872936)

Комментарий исходника

```
Updates the rendered element. Automatically called on property changes
```

<a id="sym-873261"></a>

## UDMXPixelMappingMatrixCellComponent::GetRendererComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixCellComponent.h, строка 77 · prototype

```
UDMXPixelMappingRendererComponent * UDMXPixelMappingMatrixCellComponent::GetRendererComponent() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872937)

Комментарий исходника

```
Helper that returns the renderer component this component belongs to
```

<a id="sym-873262"></a>

## UDMXPixelMappingMatrixComponent::DECLARE_EVENT_TwoParams

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixComponent.h, строка 28 · prototype

```
UDMXPixelMappingMatrixComponent::DECLARE_EVENT_TwoParams(UDMXPixelMappingMatrixComponent,FDMXPixelMappingOnMatrixChanged,UDMXPixelMapping *,UDMXPixelMappingMatrixComponent *)
```

Явное объявление · строки 28–28

```
Объявляет событие. Аргументы объявления — (UDMXPixelMappingMatrixComponent,FDMXPixelMappingOnMatrixChanged,UDMXPixelMapping *,UDMXPixelMappingMatrixComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-873263"></a>

## UDMXPixelMappingMatrixComponent::UDMXPixelMappingMatrixComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixComponent.h, строка 35 · prototype

```
UDMXPixelMappingMatrixComponent::UDMXPixelMappingMatrixComponent()
```

[Разбор связанной реализации](symbols-0873.md#sym-872939)

Комментарий исходника

```
Default Constructor
```

<a id="sym-873264"></a>

## UDMXPixelMappingMatrixComponent::GetOnMatrixChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixComponent.h, строка 39 · function

```
FDMXPixelMappingOnMatrixChanged & UDMXPixelMappingMatrixComponent::GetOnMatrixChanged()
```

Границы Ctags · строки 39–43

```
41 Объявляет — static FDMXPixelMappingOnMatrixChanged OnMatrixChanged_DEPRECATED;
42 Возвращает OnMatrixChanged_DEPRECATED
```

<a id="sym-873265"></a>

## UDMXPixelMappingMatrixComponent::Serialize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixComponent.h, строка 46 · prototype

```
void UDMXPixelMappingMatrixComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0873.md#sym-872940)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-873266"></a>

## UDMXPixelMappingMatrixComponent::PostLoad

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixComponent.h, строка 47 · prototype

```
void UDMXPixelMappingMatrixComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0873.md#sym-872941)

<a id="sym-873267"></a>

## UDMXPixelMappingMatrixComponent::PostInitProperties

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixComponent.h, строка 48 · prototype

```
void UDMXPixelMappingMatrixComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-0873.md#sym-872942)

<a id="sym-873268"></a>

## UDMXPixelMappingMatrixComponent::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixComponent.h, строка 50 · prototype

```
void UDMXPixelMappingMatrixComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872944)

<a id="sym-873269"></a>

## UDMXPixelMappingMatrixComponent::PostEditChangeChainProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixComponent.h, строка 51 · prototype

```
void UDMXPixelMappingMatrixComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872945)

<a id="sym-873270"></a>

## UDMXPixelMappingMatrixComponent::LogInvalidProperties

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixComponent.h, строка 56 · prototype

```
void UDMXPixelMappingMatrixComponent::LogInvalidProperties()
```

[Разбор связанной реализации](symbols-0873.md#sym-872943)

Комментарий исходника

```
Logs properties that were changed in underlying fixture patch or fixture type
```

<a id="sym-873271"></a>

## UDMXPixelMappingMatrixComponent::GetNamePrefix

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixComponent.h, строка 60 · prototype

```
const FName & UDMXPixelMappingMatrixComponent::GetNamePrefix()
```

[Разбор связанной реализации](symbols-0873.md#sym-872948)

Комментарий исходника

```
~Begin UDMXPixelMappingBaseComponent interface
```

<a id="sym-873272"></a>

## UDMXPixelMappingMatrixComponent::ResetDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixComponent.h, строка 61 · prototype

```
void UDMXPixelMappingMatrixComponent::ResetDMX(EDMXPixelMappingResetDMXMode ResetMode=EDMXPixelMappingResetDMXMode::SendDefaultValues)
```

[Разбор связанной реализации](symbols-0873.md#sym-872949)

<a id="sym-873273"></a>

## UDMXPixelMappingMatrixComponent::SendDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixComponent.h, строка 62 · prototype

```
void UDMXPixelMappingMatrixComponent::SendDMX()
```

[Разбор связанной реализации](symbols-0873.md#sym-872950)

<a id="sym-873274"></a>

## UDMXPixelMappingMatrixComponent::CanBeMovedTo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixComponent.h, строка 63 · prototype

```
bool UDMXPixelMappingMatrixComponent::CanBeMovedTo(const UDMXPixelMappingBaseComponent * Component) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872955)

<a id="sym-873275"></a>

## UDMXPixelMappingMatrixComponent::GetUserName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixComponent.h, строка 64 · prototype

```
FString UDMXPixelMappingMatrixComponent::GetUserName() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872956)

<a id="sym-873276"></a>

## UDMXPixelMappingMatrixComponent::SetPosition

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixComponent.h, строка 68 · prototype

```
void UDMXPixelMappingMatrixComponent::SetPosition(const FVector2D & NewPosition)
```

[Разбор связанной реализации](symbols-0873.md#sym-872957)

Комментарий исходника

```
~Begin UDMXPixelMappingOutputComponent interface
```

<a id="sym-873277"></a>

## UDMXPixelMappingMatrixComponent::SetPositionRotated

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixComponent.h, строка 69 · prototype

```
void UDMXPixelMappingMatrixComponent::SetPositionRotated(FVector2D NewRotatedPosition)
```

[Разбор связанной реализации](symbols-0873.md#sym-872958)

<a id="sym-873278"></a>

## UDMXPixelMappingMatrixComponent::SetSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixComponent.h, строка 70 · prototype

```
void UDMXPixelMappingMatrixComponent::SetSize(const FVector2D & NewSize)
```

[Разбор связанной реализации](symbols-0873.md#sym-872959)

<a id="sym-873279"></a>

## UDMXPixelMappingMatrixComponent::SetRotation

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixComponent.h, строка 71 · prototype

```
void UDMXPixelMappingMatrixComponent::SetRotation(double NewRotation)
```

[Разбор связанной реализации](symbols-0873.md#sym-872960)

<a id="sym-873280"></a>

## UDMXPixelMappingMatrixComponent::GetPaletteCategory

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixComponent.h, строка 73 · prototype

```
const FText UDMXPixelMappingMatrixComponent::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-0873.md#sym-872946)

<a id="sym-873281"></a>

## UDMXPixelMappingMatrixComponent::IsOverParent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixComponent.h, строка 75 · prototype

```
bool UDMXPixelMappingMatrixComponent::IsOverParent() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872947)

<a id="sym-873282"></a>

## UDMXPixelMappingMatrixComponent::RenderWithInputAndSendDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixComponent.h, строка 81 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UDMXPixelMappingMatrixComponent::RenderWithInputAndSendDMX()
```

[Разбор связанной реализации](symbols-0873.md#sym-872961)

<a id="sym-873283"></a>

## UDMXPixelMappingMatrixComponent::HandleMatrixChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixComponent.h, строка 86 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UDMXPixelMappingMatrixComponent::HandleMatrixChanged()
```

[Разбор связанной реализации](symbols-0873.md#sym-872962)

Комментарий исходника

```
Handles changes in size or in matrix
```

<a id="sym-873284"></a>

## UDMXPixelMappingMatrixComponent::QueueDownsample

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixComponent.h, строка 89 · prototype

```
void UDMXPixelMappingMatrixComponent::QueueDownsample()
```

[Разбор связанной реализации](symbols-0873.md#sym-872965)

<a id="sym-873285"></a>

## UDMXPixelMappingMatrixComponent::OnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixComponent.h, строка 93 · prototype

```
void UDMXPixelMappingMatrixComponent::OnFixtureTypeChanged(const UDMXEntityFixtureType * FixtureType)
```

[Разбор связанной реализации](symbols-0873.md#sym-872967)

Комментарий исходника

```
Called when the fixture type in use changed
```

<a id="sym-873286"></a>

## UDMXPixelMappingMatrixComponent::OnFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingMatrixComponent.h, строка 96 · prototype

```
void UDMXPixelMappingMatrixComponent::OnFixturePatchChanged(const UDMXEntityFixturePatch * FixturePatch)
```

[Разбор связанной реализации](symbols-0873.md#sym-872968)

Комментарий исходника

```
Called when the fixture patch in use changed
```

<a id="sym-873287"></a>

## UDMXPixelMappingOutputComponent::UDMXPixelMappingOutputComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 30 · prototype

```
UDMXPixelMappingOutputComponent::UDMXPixelMappingOutputComponent()
```

[Разбор связанной реализации](symbols-0873.md#sym-872969)

Комментарий исходника

```
Default Constructor
```

<a id="sym-873288"></a>

## UDMXPixelMappingOutputComponent::PostInitProperties

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 33 · prototype

```
void UDMXPixelMappingOutputComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-0873.md#sym-872970)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-873289"></a>

## UDMXPixelMappingOutputComponent::PostLoad

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 34 · prototype

```
void UDMXPixelMappingOutputComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0873.md#sym-872971)

<a id="sym-873290"></a>

## UDMXPixelMappingOutputComponent::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 36 · prototype

```
void UDMXPixelMappingOutputComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872972)

<a id="sym-873291"></a>

## UDMXPixelMappingOutputComponent::CanBeMovedTo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 42 · prototype

```
bool UDMXPixelMappingOutputComponent::CanBeMovedTo(const UDMXPixelMappingBaseComponent * Component) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872973)

Комментарий исходника

```
~ Begin DMXPixelMappingBaseComponent interface
```

<a id="sym-873292"></a>

## UDMXPixelMappingOutputComponent::IsExposedToTemplate

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 50 · function

```
bool UDMXPixelMappingOutputComponent::IsExposedToTemplate()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-873293"></a>

## UDMXPixelMappingOutputComponent::GetPaletteCategory

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 53 · prototype

```
const FText UDMXPixelMappingOutputComponent::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-0873.md#sym-872974)

Комментарий исходника

```
Returns the text of palette category
```

<a id="sym-873294"></a>

## UDMXPixelMappingOutputComponent::IsVisible

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 56 · prototype

```
bool UDMXPixelMappingOutputComponent::IsVisible() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872975)

Комментарий исходника

```
Whether component should be visible
```

<a id="sym-873295"></a>

## UDMXPixelMappingOutputComponent::IsLockInDesigner

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 59 · function

```
bool UDMXPixelMappingOutputComponent::IsLockInDesigner() const
```

AST · строки 59–59

```
59 Возвращает bLockInDesigner
```

<a id="sym-873296"></a>

## UDMXPixelMappingOutputComponent::SetZOrder

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 62 · prototype

```
void UDMXPixelMappingOutputComponent::SetZOrder(int32 NewZOrder)
```

[Разбор связанной реализации](symbols-0873.md#sym-872976)

Комментарий исходника

```
Sets the ZOrder in the UI
```

<a id="sym-873297"></a>

## UDMXPixelMappingOutputComponent::GetZOrder

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 65 · function

```
int32 UDMXPixelMappingOutputComponent::GetZOrder() const
```

AST · строки 65–65

```
65 Возвращает ZOrder
```

<a id="sym-873298"></a>

## UDMXPixelMappingOutputComponent::GetEditorColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 68 · prototype

```
FLinearColor UDMXPixelMappingOutputComponent::GetEditorColor() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872977)

Комментарий исходника

```
Returns an editor color for the widget
```

<a id="sym-873299"></a>

## UDMXPixelMappingOutputComponent::IsOverParent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 72 · prototype

```
bool UDMXPixelMappingOutputComponent::IsOverParent() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872978)

Комментарий исходника

```
Returns true if the the component's over all its parents.
```

<a id="sym-873300"></a>

## UDMXPixelMappingOutputComponent::IsOverPosition

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 75 · prototype

```
bool UDMXPixelMappingOutputComponent::IsOverPosition(const FVector2D & Position) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872979)

Комментарий исходника

```
Returns true if the component is over specified position
```

<a id="sym-873301"></a>

## UDMXPixelMappingOutputComponent::OverlapsComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 79 · prototype

```
bool UDMXPixelMappingOutputComponent::OverlapsComponent(UDMXPixelMappingOutputComponent * Other) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872980)

Комментарий исходника

```
Returns true if the component overlaps the other
```

<a id="sym-873302"></a>

## UDMXPixelMappingOutputComponent::GetDownsamplePixelIndex

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 83 · function

```
int32 UDMXPixelMappingOutputComponent::GetDownsamplePixelIndex() const
```

AST · строки 83–83

```
83 Возвращает 0
```

<a id="sym-873303"></a>

## UDMXPixelMappingOutputComponent::QueueDownsample

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 87 · function

```
void UDMXPixelMappingOutputComponent::QueueDownsample()
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-873304"></a>

## UDMXPixelMappingOutputComponent::GetPosition

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 90 · prototype

```
FVector2D UDMXPixelMappingOutputComponent::GetPosition() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872981)

Комментарий исходника

```
Returns the absolute position, without rotation
```

<a id="sym-873305"></a>

## UDMXPixelMappingOutputComponent::SetPosition

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 93 · prototype

```
void UDMXPixelMappingOutputComponent::SetPosition(const FVector2D & NewPosition)
```

[Разбор связанной реализации](symbols-0873.md#sym-872982)

Комментарий исходника

```
Sets the absolute position of the component, without rotation.
```

<a id="sym-873306"></a>

## UDMXPixelMappingOutputComponent::GetPositionRotated

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 96 · prototype

```
FVector2D UDMXPixelMappingOutputComponent::GetPositionRotated() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872983)

Комментарий исходника

```
Returns the absolute position with rotation.
```

<a id="sym-873307"></a>

## UDMXPixelMappingOutputComponent::SetPositionRotated

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 99 · prototype

```
void UDMXPixelMappingOutputComponent::SetPositionRotated(FVector2D NewRotatedPosition)
```

[Разбор связанной реализации](symbols-0873.md#sym-872984)

Комментарий исходника

```
Sets the the absolute position with rotation.
```

<a id="sym-873308"></a>

## UDMXPixelMappingOutputComponent::GetEdges

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 102 · prototype

```
void UDMXPixelMappingOutputComponent::GetEdges(FVector2D & A,FVector2D & B,FVector2D & C,FVector2D & D) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872985)

Комментарий исходника

```
Returns the edges of the component, absolute, rotated, clockwise order
```

<a id="sym-873309"></a>

## UDMXPixelMappingOutputComponent::GetSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 105 · prototype

```
FVector2D UDMXPixelMappingOutputComponent::GetSize() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872987)

Комментарий исходника

```
Get the absolute size
```

<a id="sym-873310"></a>

## UDMXPixelMappingOutputComponent::SetSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 108 · prototype

```
void UDMXPixelMappingOutputComponent::SetSize(const FVector2D & NewSize)
```

[Разбор связанной реализации](symbols-0873.md#sym-872986)

Комментарий исходника

```
Sets the absolue size
```

<a id="sym-873311"></a>

## UDMXPixelMappingOutputComponent::GetRotation

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 111 · prototype

```
double UDMXPixelMappingOutputComponent::GetRotation() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872989)

Комментарий исходника

```
Gets the absolute rotation, in degrees
```

<a id="sym-873312"></a>

## UDMXPixelMappingOutputComponent::SetRotation

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 114 · prototype

```
void UDMXPixelMappingOutputComponent::SetRotation(double NewRotation)
```

[Разбор связанной реализации](symbols-0873.md#sym-872988)

Комментарий исходника

```
Sets the absolute rotation, in degrees
```

<a id="sym-873313"></a>

## UDMXPixelMappingOutputComponent::InvalidatePixelMapRenderer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 117 · prototype

```
void UDMXPixelMappingOutputComponent::InvalidatePixelMapRenderer()
```

[Разбор связанной реализации](symbols-0873.md#sym-872990)

Комментарий исходника

```
Invalidates the pixel map, effectively causing the renderer component to aquire a new pixel map
```

<a id="sym-873314"></a>

## UDMXPixelMappingOutputComponent::FindRendererComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 120 · prototype

```
UDMXPixelMappingRendererComponent * UDMXPixelMappingOutputComponent::FindRendererComponent() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872991)

Комментарий исходника

```
Helper that returns render component if available
```

<a id="sym-873315"></a>

## UDMXPixelMappingOutputComponent::ZOrderTopmost

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 125 · prototype

```
void UDMXPixelMappingOutputComponent::ZOrderTopmost()
```

[Разбор связанной реализации](symbols-0873.md#sym-872992)

Комментарий исходника

```
Z-orders this component and its children topmost
```

<a id="sym-873316"></a>

## UDMXPixelMappingOutputComponent::GetLockInDesignerPropertyName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 142 · function

```
FName UDMXPixelMappingOutputComponent::GetLockInDesignerPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXPixelMappingOutputComponent, bLockInDesigner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает GET_MEMBER_NAME_CHECKED(UDMXPixelMappingOutputComponent, bLockInDesigner)
```

<a id="sym-873317"></a>

## UDMXPixelMappingOutputComponent::GetVisibleInDesignerPropertyName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 143 · function

```
FName UDMXPixelMappingOutputComponent::GetVisibleInDesignerPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXPixelMappingOutputComponent, bVisibleInDesigner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает GET_MEMBER_NAME_CHECKED(UDMXPixelMappingOutputComponent, bVisibleInDesigner)
```

<a id="sym-873318"></a>

## UDMXPixelMappingOutputComponent::GetPositionXPropertyName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 144 · function

```
FName UDMXPixelMappingOutputComponent::GetPositionXPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXPixelMappingOutputComponent, PositionX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает GET_MEMBER_NAME_CHECKED(UDMXPixelMappingOutputComponent, PositionX)
```

<a id="sym-873319"></a>

## UDMXPixelMappingOutputComponent::GetPositionYPropertyName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 145 · function

```
FName UDMXPixelMappingOutputComponent::GetPositionYPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXPixelMappingOutputComponent, PositionY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает GET_MEMBER_NAME_CHECKED(UDMXPixelMappingOutputComponent, PositionY)
```

<a id="sym-873320"></a>

## UDMXPixelMappingOutputComponent::GetSizeXPropertyName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 146 · function

```
FName UDMXPixelMappingOutputComponent::GetSizeXPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXPixelMappingOutputComponent, SizeX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–146

```
146 Возвращает GET_MEMBER_NAME_CHECKED(UDMXPixelMappingOutputComponent, SizeX)
```

<a id="sym-873321"></a>

## UDMXPixelMappingOutputComponent::GetSizeYPropertyName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 147 · function

```
FName UDMXPixelMappingOutputComponent::GetSizeYPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXPixelMappingOutputComponent, SizeY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–147

```
147 Возвращает GET_MEMBER_NAME_CHECKED(UDMXPixelMappingOutputComponent, SizeY)
```

<a id="sym-873322"></a>

## UDMXPixelMappingOutputComponent::GetRotationPropertyName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputComponent.h, строка 148 · function

```
FName UDMXPixelMappingOutputComponent::GetRotationPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXPixelMappingOutputComponent, Rotation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–148

```
148 Возвращает GET_MEMBER_NAME_CHECKED(UDMXPixelMappingOutputComponent, Rotation)
```

<a id="sym-873323"></a>

## UDMXPixelMappingOutputDMXComponent::GetEditorColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputDMXComponent.h, строка 26 · prototype

```
FLinearColor UDMXPixelMappingOutputDMXComponent::GetEditorColor() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872994)

<a id="sym-873324"></a>

## UDMXPixelMappingOutputDMXComponent::RenderWithInputAndSendDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputDMXComponent.h, строка 62 · prototype

```
void UDMXPixelMappingOutputDMXComponent::RenderWithInputAndSendDMX()
```

Явное объявление · строки 62–62

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-873325"></a>

## UDMXPixelMappingOutputDMXComponent::CanBeMovedTo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingOutputDMXComponent.h, строка 65 · function

```
bool UDMXPixelMappingOutputDMXComponent::CanBeMovedTo(const UDMXPixelMappingBaseComponent * Component) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–68

```
67 Возвращает false
```

<a id="sym-873326"></a>

## UDMXPixelMappingRendererComponent::UDMXPixelMappingRendererComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 45 · prototype

```
UDMXPixelMappingRendererComponent::UDMXPixelMappingRendererComponent()
```

[Разбор связанной реализации](symbols-0873.md#sym-872995)

Комментарий исходника

```
Default Constructor
```

<a id="sym-873327"></a>

## UDMXPixelMappingRendererComponent::PostInitProperties

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 49 · prototype

```
void UDMXPixelMappingRendererComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-0873.md#sym-872998)

<a id="sym-873328"></a>

## UDMXPixelMappingRendererComponent::Serialize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 50 · prototype

```
void UDMXPixelMappingRendererComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0873.md#sym-872999)

<a id="sym-873329"></a>

## UDMXPixelMappingRendererComponent::PostLoad

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 51 · prototype

```
void UDMXPixelMappingRendererComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0873.md#sym-873000)

<a id="sym-873330"></a>

## UDMXPixelMappingRendererComponent::PostEditUndo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 53 · prototype

```
void UDMXPixelMappingRendererComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-0874.md#sym-873001)

<a id="sym-873331"></a>

## UDMXPixelMappingRendererComponent::PostEditChangeChainProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 54 · prototype

```
void UDMXPixelMappingRendererComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

[Разбор связанной реализации](symbols-0874.md#sym-873002)

<a id="sym-873332"></a>

## UDMXPixelMappingRendererComponent::GetNamePrefix

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 60 · prototype

```
const FName & UDMXPixelMappingRendererComponent::GetNamePrefix()
```

[Разбор связанной реализации](symbols-0873.md#sym-872996)

Комментарий исходника

```
~ Begin UDMXPixelMappingBaseComponent implementation
```

<a id="sym-873333"></a>

## UDMXPixelMappingRendererComponent::CanBeMovedTo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 61 · prototype

```
bool UDMXPixelMappingRendererComponent::CanBeMovedTo(const UDMXPixelMappingBaseComponent * Component) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872997)

<a id="sym-873334"></a>

## UDMXPixelMappingRendererComponent::ResetDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 62 · prototype

```
void UDMXPixelMappingRendererComponent::ResetDMX(EDMXPixelMappingResetDMXMode ResetMode=EDMXPixelMappingResetDMXMode::SendDefaultValues)
```

[Разбор связанной реализации](symbols-0874.md#sym-873007)

<a id="sym-873335"></a>

## UDMXPixelMappingRendererComponent::SendDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 63 · prototype

```
void UDMXPixelMappingRendererComponent::SendDMX()
```

[Разбор связанной реализации](symbols-0874.md#sym-873009)

<a id="sym-873336"></a>

## UDMXPixelMappingRendererComponent::Render

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 64 · prototype

```
void UDMXPixelMappingRendererComponent::Render()
```

[Разбор связанной реализации](symbols-0874.md#sym-873011)

<a id="sym-873337"></a>

## UDMXPixelMappingRendererComponent::RenderAndSendDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 65 · prototype

```
void UDMXPixelMappingRendererComponent::RenderAndSendDMX()
```

[Разбор связанной реализации](symbols-0874.md#sym-873013)

<a id="sym-873338"></a>

## UDMXPixelMappingRendererComponent::GetUserName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 66 · prototype

```
FString UDMXPixelMappingRendererComponent::GetUserName() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873014)

<a id="sym-873339"></a>

## UDMXPixelMappingRendererComponent::GetPreprocessRenderer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 70 · function

```
UDMXPixelMappingPreprocessRenderer * UDMXPixelMappingRendererComponent::GetPreprocessRenderer() const
```

AST · строки 70–70

```
70 Возвращает PreprocessRenderer
```

<a id="sym-873340"></a>

## UDMXPixelMappingRendererComponent::UpdatePreprocessRenderer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 73 · prototype

```
void UDMXPixelMappingRendererComponent::UpdatePreprocessRenderer()
```

[Разбор связанной реализации](symbols-0874.md#sym-873003)

Комментарий исходника

```
Updates the preprocess renderer from the current render type and source texture
```

<a id="sym-873341"></a>

## UDMXPixelMappingRendererComponent::InvalidatePixelMapRenderer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 79 · prototype

```
void UDMXPixelMappingRendererComponent::InvalidatePixelMapRenderer()
```

[Разбор связанной реализации](symbols-0874.md#sym-873004)

Комментарий исходника

```
Invalidates the pixel map, effectively causing a rebuild of the mapping on the next Render call.
Does not rebuild the renderer self. Use InitializeRenderer to rebuild the renderers.
```

<a id="sym-873342"></a>

## UDMXPixelMappingRendererComponent::GetRenderedInputTexture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 82 · prototype

```
UTexture * UDMXPixelMappingRendererComponent::GetRenderedInputTexture() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873015)

Комментарий исходника

```
Gets the rendered input texture, or nullptr if no input texture is currently rendered
```

<a id="sym-873343"></a>

## UDMXPixelMappingRendererComponent::GetPixelMappingComponentModulators

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 89 · prototype

```
bool UDMXPixelMappingRendererComponent::GetPixelMappingComponentModulators(FDMXEntityFixturePatchRef FixturePatchRef,TArray<UDMXModulator * > & DMXModulators)
```

[Разбор связанной реализации](symbols-0874.md#sym-873005)

Комментарий исходника

```
Returns the Modulators of the component corresponding to the patch specified.
Note, this node does a lookup on all fixture patches in use, hence may be slow and shouldn't be called on tick.
```

<a id="sym-873344"></a>

## UDMXPixelMappingRendererComponent::GetPixelMapRenderElements

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 92 · prototype

```
TArray<TSharedRef<UE::DMXPixelMapping::Rendering::FPixelMapRenderElement>> UDMXPixelMappingRendererComponent::GetPixelMapRenderElements() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873006)

Комментарий исходника

```
Returns a copy of the current pixel map render elements
```

<a id="sym-873345"></a>

## UDMXPixelMappingRendererComponent::OnComponentAddedOrRemoved

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 128 · prototype

```
void UDMXPixelMappingRendererComponent::OnComponentAddedOrRemoved(UDMXPixelMapping * PixelMapping,UDMXPixelMappingBaseComponent * Component)
```

[Разбор связанной реализации](symbols-0874.md#sym-873016)

Комментарий исходника

```
Called when a component was added to or removed from the pixel mapping
```

<a id="sym-873346"></a>

## UDMXPixelMappingRendererComponent::LetChildrenFollowSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 131 · prototype

```
void UDMXPixelMappingRendererComponent::LetChildrenFollowSize()
```

[Разбор связанной реализации](symbols-0874.md#sym-873017)

Комментарий исходника

```
When bChildrenFollowSize is true, rearranges children relatively to the current size
```

<a id="sym-873347"></a>

## UDMXPixelMappingRendererComponent::GetFormatFromDynamicRange

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 134 · prototype

```
EPixelFormat UDMXPixelMappingRendererComponent::GetFormatFromDynamicRange() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873019)

Комментарий исходника

```
Returns the pixel format depending on the current dynamic range setting
```

<a id="sym-873348"></a>

## UDMXPixelMappingRendererComponent::TryGetWorld

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 137 · prototype

```
UWorld * UDMXPixelMappingRendererComponent::TryGetWorld() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873020)

Комментарий исходника

```
Tries to get any world. If with editor, returns the editor world, in game returns GWorld
```

<a id="sym-873349"></a>

## UDMXPixelMappingRendererComponent::GetWorld

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 166 · prototype

```
UWorld * UDMXPixelMappingRendererComponent::GetWorld() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873021)

<a id="sym-873350"></a>

## UDMXPixelMappingRendererComponent::GetRenderer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 170 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const TSharedPtr<IDMXPixelMappingRenderer> & UDMXPixelMappingRendererComponent::GetRenderer()
```

Границы Ctags · строки 170–170

```
170 Возвращает PixelMappingRenderer_DEPRECATED
```

<a id="sym-873351"></a>

## UDMXPixelMappingRendererComponent::RenderEditorPreviewTexture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 175 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UDMXPixelMappingRendererComponent::RenderEditorPreviewTexture()
```

[Разбор связанной реализации](symbols-0874.md#sym-873022)

<a id="sym-873352"></a>

## UDMXPixelMappingRendererComponent::GetPreviewRenderTarget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 178 · prototype

```
UTextureRenderTarget2D * UDMXPixelMappingRendererComponent::GetPreviewRenderTarget()
```

[Разбор связанной реализации](symbols-0874.md#sym-873024)

<a id="sym-873353"></a>

## UDMXPixelMappingRendererComponent::GetPixelPosition

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 182 · prototype

```
FIntPoint UDMXPixelMappingRendererComponent::GetPixelPosition(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0874.md#sym-873025)

<a id="sym-873354"></a>

## UDMXPixelMappingRendererComponent::CreateOrUpdateDownsampleBufferTarget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 185 · prototype

```
void UDMXPixelMappingRendererComponent::CreateOrUpdateDownsampleBufferTarget()
```

[Разбор связанной реализации](symbols-0874.md#sym-873026)

<a id="sym-873355"></a>

## UDMXPixelMappingRendererComponent::AddPixelToDownsampleSet

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 189 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UDMXPixelMappingRendererComponent::AddPixelToDownsampleSet(FDMXPixelMappingDownsamplePixelParamsV2 && InDownsamplePixelParam)
```

[Разбор связанной реализации](symbols-0874.md#sym-873027)

<a id="sym-873356"></a>

## UDMXPixelMappingRendererComponent::GetDownsamplePixelNum

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 193 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS int32 UDMXPixelMappingRendererComponent::GetDownsamplePixelNum()
```

[Разбор связанной реализации](symbols-0874.md#sym-873028)

<a id="sym-873357"></a>

## UDMXPixelMappingRendererComponent::SetDownsampleBuffer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 196 · prototype

```
void UDMXPixelMappingRendererComponent::SetDownsampleBuffer(TArray<FLinearColor> && InDownsampleBuffer,FIntRect InRect)
```

[Разбор связанной реализации](symbols-0874.md#sym-873029)

<a id="sym-873358"></a>

## UDMXPixelMappingRendererComponent::GetDownsampleBufferPixel

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 199 · prototype

```
bool UDMXPixelMappingRendererComponent::GetDownsampleBufferPixel(const int32 InDownsamplePixelIndex,FLinearColor & OutLinearColor)
```

[Разбор связанной реализации](symbols-0874.md#sym-873030)

<a id="sym-873359"></a>

## UDMXPixelMappingRendererComponent::GetDownsampleBufferPixels

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 202 · prototype

```
bool UDMXPixelMappingRendererComponent::GetDownsampleBufferPixels(const int32 InDownsamplePixelIndexStart,const int32 InDownsamplePixelIndexEnd,TArray<FLinearColor> & OutLinearColors)
```

[Разбор связанной реализации](symbols-0874.md#sym-873031)

<a id="sym-873360"></a>

## UDMXPixelMappingRendererComponent::ResetColorDownsampleBufferPixel

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 205 · prototype

```
bool UDMXPixelMappingRendererComponent::ResetColorDownsampleBufferPixel(const int32 InDownsamplePixelIndex)
```

[Разбор связанной реализации](symbols-0874.md#sym-873032)

<a id="sym-873361"></a>

## UDMXPixelMappingRendererComponent::ResetColorDownsampleBufferPixels

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 208 · prototype

```
bool UDMXPixelMappingRendererComponent::ResetColorDownsampleBufferPixels(const int32 InDownsamplePixelIndexStart,const int32 InDownsamplePixelIndexEnd)
```

[Разбор связанной реализации](symbols-0874.md#sym-873033)

<a id="sym-873362"></a>

## UDMXPixelMappingRendererComponent::EmptyDownsampleBuffer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 211 · prototype

```
void UDMXPixelMappingRendererComponent::EmptyDownsampleBuffer()
```

[Разбор связанной реализации](symbols-0874.md#sym-873034)

<a id="sym-873363"></a>

## UDMXPixelMappingRendererComponent::GetTotalDownsamplePixelCount

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 215 · prototype

```
int32 UDMXPixelMappingRendererComponent::GetTotalDownsamplePixelCount()
```

[Разбор связанной реализации](symbols-0874.md#sym-873035)

<a id="sym-873364"></a>

## UDMXPixelMappingRendererComponent::IsPixelRangeValid

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 218 · prototype

```
bool UDMXPixelMappingRendererComponent::IsPixelRangeValid(const int32 InDownsamplePixelIndexStart,const int32 InDownsamplePixelIndexEnd) const
```

[Разбор связанной реализации](symbols-0874.md#sym-873037)

<a id="sym-873365"></a>

## UDMXPixelMappingRendererComponent::ResizePreviewRenderTarget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 221 · prototype

```
void UDMXPixelMappingRendererComponent::ResizePreviewRenderTarget(uint32 InSizeX,uint32 InSizeY)
```

[Разбор связанной реализации](symbols-0874.md#sym-873038)

<a id="sym-873366"></a>

## UDMXPixelMappingRendererComponent::CreateRenderTarget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRendererComponent.h, строка 224 · prototype

```
UTextureRenderTarget2D * UDMXPixelMappingRendererComponent::CreateRenderTarget(const FName & InBaseName)
```

[Разбор связанной реализации](symbols-0874.md#sym-873039)

<a id="sym-873367"></a>

## UDMXPixelMappingRootComponent::PostLoad

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRootComponent.h, строка 23 · prototype

```
void UDMXPixelMappingRootComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0874.md#sym-873040)

Комментарий исходника

```
~Begin UObject Interface
```

<a id="sym-873368"></a>

## UDMXPixelMappingRootComponent::BeginDestroy

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRootComponent.h, строка 24 · prototype

```
void UDMXPixelMappingRootComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-0874.md#sym-873042)

<a id="sym-873369"></a>

## UDMXPixelMappingRootComponent::GetNamePrefix

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRootComponent.h, строка 29 · prototype

```
const FName & UDMXPixelMappingRootComponent::GetNamePrefix()
```

[Разбор связанной реализации](symbols-0874.md#sym-873043)

Комментарий исходника

```
~ Begin UDMXPixelMappingBaseComponent implementation
```

<a id="sym-873370"></a>

## UDMXPixelMappingRootComponent::AddChild

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRootComponent.h, строка 30 · prototype

```
void UDMXPixelMappingRootComponent::AddChild(UDMXPixelMappingBaseComponent * InComponent)
```

[Разбор связанной реализации](symbols-0874.md#sym-873044)

<a id="sym-873371"></a>

## UDMXPixelMappingRootComponent::RemoveChild

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRootComponent.h, строка 31 · prototype

```
void UDMXPixelMappingRootComponent::RemoveChild(UDMXPixelMappingBaseComponent * InComponent)
```

[Разбор связанной реализации](symbols-0874.md#sym-873045)

<a id="sym-873372"></a>

## UDMXPixelMappingRootComponent::ResetDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRootComponent.h, строка 32 · prototype

```
void UDMXPixelMappingRootComponent::ResetDMX(EDMXPixelMappingResetDMXMode ResetMode=EDMXPixelMappingResetDMXMode::SendDefaultValues)
```

[Разбор связанной реализации](symbols-0874.md#sym-873046)

<a id="sym-873373"></a>

## UDMXPixelMappingRootComponent::SendDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRootComponent.h, строка 33 · prototype

```
void UDMXPixelMappingRootComponent::SendDMX()
```

[Разбор связанной реализации](symbols-0874.md#sym-873048)

<a id="sym-873374"></a>

## UDMXPixelMappingRootComponent::Render

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRootComponent.h, строка 34 · prototype

```
void UDMXPixelMappingRootComponent::Render()
```

[Разбор связанной реализации](symbols-0874.md#sym-873050)

<a id="sym-873375"></a>

## UDMXPixelMappingRootComponent::RenderAndSendDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRootComponent.h, строка 35 · prototype

```
void UDMXPixelMappingRootComponent::RenderAndSendDMX()
```

[Разбор связанной реализации](symbols-0874.md#sym-873052)

<a id="sym-873376"></a>

## UDMXPixelMappingRootComponent::GetUserName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRootComponent.h, строка 36 · prototype

```
FString UDMXPixelMappingRootComponent::GetUserName() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873057)

<a id="sym-873377"></a>

## UDMXPixelMappingRootComponent::CanBeMovedTo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRootComponent.h, строка 40 · prototype

```
bool UDMXPixelMappingRootComponent::CanBeMovedTo(const UDMXPixelMappingBaseComponent * Component) const
```

[Разбор связанной реализации](symbols-0874.md#sym-873053)

Комментарий исходника

```
Check if a Component can be moved under another one (used for copy/move/duplicate)
```

<a id="sym-873378"></a>

## UDMXPixelMappingRootComponent::FindRendererComponentByName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRootComponent.h, строка 43 · prototype

```
UDMXPixelMappingRendererComponent * UDMXPixelMappingRootComponent::FindRendererComponentByName(const FName & Name) const
```

[Разбор связанной реализации](symbols-0874.md#sym-873054)

Комментарий исходника

```
Finds a renderer component by its name. Faster than UDMXPixelMappingBaseComponent::FindComponentByName
```

<a id="sym-873379"></a>

## UDMXPixelMappingRootComponent::OnComponentRenamed

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingRootComponent.h, строка 47 · prototype

```
void UDMXPixelMappingRootComponent::OnComponentRenamed(UDMXPixelMappingBaseComponent * RenamedComponent)
```

[Разбор связанной реализации](symbols-0874.md#sym-873055)

Комментарий исходника

```
Called when a component in the PixelMapping was renamed
```

<a id="sym-873380"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::UDEPRECATED_DMXPixelMappingScreenComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingScreenComponent.h, строка 35 · prototype

```
UDEPRECATED_DMXPixelMappingScreenComponent::UDEPRECATED_DMXPixelMappingScreenComponent()
```

[Разбор связанной реализации](symbols-0874.md#sym-873058)

Комментарий исходника

```
Default Constructor
```

<a id="sym-873381"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::PostEditChangeChainProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingScreenComponent.h, строка 39 · prototype

```
void UDEPRECATED_DMXPixelMappingScreenComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

[Разбор связанной реализации](symbols-0874.md#sym-873059)

<a id="sym-873382"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::GetNamePrefix

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingScreenComponent.h, строка 44 · prototype

```
const FName & UDEPRECATED_DMXPixelMappingScreenComponent::GetNamePrefix()
```

[Разбор связанной реализации](symbols-0874.md#sym-873062)

Комментарий исходника

```
~ Begin UDMXPixelMappingBaseComponent implementation
```

<a id="sym-873383"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::SendDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingScreenComponent.h, строка 45 · prototype

```
void UDEPRECATED_DMXPixelMappingScreenComponent::SendDMX()
```

[Разбор связанной реализации](symbols-0874.md#sym-873065)

<a id="sym-873384"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::GetPaletteCategory

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingScreenComponent.h, строка 50 · prototype

```
const FText UDEPRECATED_DMXPixelMappingScreenComponent::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-0874.md#sym-873061)

<a id="sym-873385"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::IsExposedToTemplate

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingScreenComponent.h, строка 51 · function

```
bool UDEPRECATED_DMXPixelMappingScreenComponent::IsExposedToTemplate()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-873386"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::QueueDownsample

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingScreenComponent.h, строка 56 · prototype

```
void UDEPRECATED_DMXPixelMappingScreenComponent::QueueDownsample()
```

[Разбор связанной реализации](symbols-0874.md#sym-873067)

<a id="sym-873387"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::RenderWithInputAndSendDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingScreenComponent.h, строка 60 · prototype

```
void UDEPRECATED_DMXPixelMappingScreenComponent::RenderWithInputAndSendDMX()
```

[Разбор связанной реализации](symbols-0874.md#sym-873069)

Комментарий исходника

```
~ Begin UDMXPixelMappingOutputDMXComponent implementation
```

<a id="sym-873388"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::CanBeMovedTo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingScreenComponent.h, строка 64 · prototype

```
bool UDEPRECATED_DMXPixelMappingScreenComponent::CanBeMovedTo(const UDMXPixelMappingBaseComponent * Component) const
```

[Разбор связанной реализации](symbols-0874.md#sym-873070)

Комментарий исходника

```
Check if a Component can be moved under another one (used for copy/move/duplicate)
```

<a id="sym-873389"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::GetScreenPixelSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingScreenComponent.h, строка 67 · prototype

```
const FVector2D UDEPRECATED_DMXPixelMappingScreenComponent::GetScreenPixelSize() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873071)

Комментарий исходника

```
Calculate screen size of the single pixel in screen component
```

<a id="sym-873390"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::ForEachPixel

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingScreenComponent.h, строка 70 · prototype

```
void UDEPRECATED_DMXPixelMappingScreenComponent::ForEachPixel(ForEachPixelCallback InCallback)
```

[Разбор связанной реализации](symbols-0874.md#sym-873072)

Комментарий исходника

```
Loop through X and Y pixels in screen component
```

<a id="sym-873391"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::AddColorToSendBuffer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingScreenComponent.h, строка 74 · prototype

```
void UDEPRECATED_DMXPixelMappingScreenComponent::AddColorToSendBuffer(const FColor & Color,TArray<uint8> & OutDMXSendBuffer)
```

[Разбор связанной реализации](symbols-0874.md#sym-873063)

Комментарий исходника

```
Prepare the final color to send
```

<a id="sym-873392"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::GetOutputPorts

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingScreenComponent.h, строка 86 · function

```
TSet<FDMXOutputPortSharedRef> UDEPRECATED_DMXPixelMappingScreenComponent::GetOutputPorts() const
```

AST · строки 86–86

```
86 Возвращает OutputPorts
```

<a id="sym-873393"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::GetPixelDownsamplePositionRange

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingScreenComponent.h, строка 89 · function

```
const TTuple<int32,int32> UDEPRECATED_DMXPixelMappingScreenComponent::GetPixelDownsamplePositionRange() const
```

AST · строки 89–89

```
89 Возвращает PixelDownsamplePositionRange
```

<a id="sym-873394"></a>

## UDEPRECATED_DMXPixelMappingScreenComponent::GetRendererComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Components/DMXPixelMappingScreenComponent.h, строка 93 · prototype

```
UDMXPixelMappingRendererComponent * UDEPRECATED_DMXPixelMappingScreenComponent::GetRendererComponent() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873064)

Комментарий исходника

```
Helper that returns the renderer component this component belongs to
```

<a id="sym-873395"></a>

## UDMXPixelMapping::UDMXPixelMapping

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 35 · prototype

```
UDMXPixelMapping::UDMXPixelMapping()
```

[Разбор связанной реализации](symbols-0874.md#sym-873073)

<a id="sym-873396"></a>

## UDMXPixelMapping::StartSendingDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 38 · prototype

```
void UDMXPixelMapping::StartSendingDMX()
```

[Разбор связанной реализации](symbols-0874.md#sym-873074)

Комментарий исходника

```
Starts to send DMX
```

<a id="sym-873397"></a>

## UDMXPixelMapping::StopSendingDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 41 · prototype

```
void UDMXPixelMapping::StopSendingDMX()
```

[Разбор связанной реализации](symbols-0874.md#sym-873075)

Комментарий исходника

```
Stops sending DMX
```

<a id="sym-873398"></a>

## UDMXPixelMapping::PauseSendingDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 44 · prototype

```
void UDMXPixelMapping::PauseSendingDMX()
```

[Разбор связанной реализации](symbols-0874.md#sym-873076)

Комментарий исходника

```
Pauses sending DMX
```

<a id="sym-873399"></a>

## UDMXPixelMapping::IsSendingDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 47 · function

```
bool UDMXPixelMapping::IsSendingDMX() const
```

AST · строки 47–47

```
47 Возвращает bIsSendingDMX
```

<a id="sym-873400"></a>

## UDMXPixelMapping::IsPaused

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 50 · function

```
bool UDMXPixelMapping::IsPaused() const
```

AST · строки 50–50

```
50 Возвращает bIsPaused
```

<a id="sym-873401"></a>

## UDMXPixelMapping::SetResetDMXMode

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 53 · function

```
void UDMXPixelMapping::SetResetDMXMode(EDMXPixelMappingResetDMXMode InResetDMXMode)
```

Выполняет присваивание ResetDMXMode из InResetDMXMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–53

```
53 Записывает в ResetDMXMode значение InResetDMXMode
```

<a id="sym-873402"></a>

## UDMXPixelMapping::GetResetDMXMode

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 56 · function

```
EDMXPixelMappingResetDMXMode UDMXPixelMapping::GetResetDMXMode() const
```

AST · строки 56–56

```
56 Возвращает ResetDMXMode
```

<a id="sym-873403"></a>

## UDMXPixelMapping::Serialize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 59 · prototype

```
void UDMXPixelMapping::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0874.md#sym-873077)

Комментарий исходника

```
~ Begin UObject implementation
```

<a id="sym-873404"></a>

## UDMXPixelMapping::PostLoad

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 60 · prototype

```
void UDMXPixelMapping::PostLoad()
```

[Разбор связанной реализации](symbols-0874.md#sym-873078)

<a id="sym-873405"></a>

## UDMXPixelMapping::GetRootComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 65 · function

```
UDMXPixelMappingRootComponent * UDMXPixelMapping::GetRootComponent() const
```

AST · строки 65–65

```
65 Возвращает RootComponent
```

<a id="sym-873406"></a>

## UDMXPixelMapping::CreateOrLoadObjects

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 68 · prototype

```
void UDMXPixelMapping::CreateOrLoadObjects()
```

[Разбор связанной реализации](symbols-0874.md#sym-873083)

Комментарий исходника

```
Checks if nested objects are created, otherwise create them.
```

<a id="sym-873407"></a>

## UDMXPixelMapping::PreloadWithChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 71 · prototype

```
void UDMXPixelMapping::PreloadWithChildren()
```

[Разбор связанной реализации](symbols-0874.md#sym-873079)

Комментарий исходника

```
Recurcevly preload all components in tree.
```

<a id="sym-873408"></a>

## UDMXPixelMapping::DestroyInvalidComponents

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 74 · prototype

```
void UDMXPixelMapping::DestroyInvalidComponents()
```

[Разбор связанной реализации](symbols-0874.md#sym-873081)

Комментарий исходника

```
Destroys invalid components. Useful when fixture type or fixture patch changed
```

<a id="sym-873409"></a>

## UDMXPixelMapping::FindComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 77 · prototype

```
UDMXPixelMappingBaseComponent * UDMXPixelMapping::FindComponent(UDMXEntityFixturePatch * FixturePatch) const
```

[Разбор связанной реализации](symbols-0874.md#sym-873084)

Комментарий исходника

```
Returns the first component that corresponds to the patch or null if none present
```

<a id="sym-873410"></a>

## UDMXPixelMapping::FindComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 80 · prototype

```
UDMXPixelMappingBaseComponent * UDMXPixelMapping::FindComponent(const FName & Name) const
```

[Разбор связанной реализации](symbols-0874.md#sym-873086)

Комментарий исходника

```
Find the component by name.
```

<a id="sym-873411"></a>

## UDMXPixelMapping::FindComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 85 · function

```
UDMXPixelMappingOutputComponent * UDMXPixelMapping::FindComponent(TSharedPtr<SWidget> InWidget) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 85–85

```
85 Возвращает nullptr
```

<a id="sym-873412"></a>

## UDMXPixelMapping::FindComponentOfClass

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 94 · function

```
TComponentClass * UDMXPixelMapping::FindComponentOfClass(const FName & InName) const
```

AST · строки 94–110

```
96 Объявляет — TComponentClass* FoundComponent = nullptr;
98 Вызывает ForEachComponent([&](UDMXPixelMappingBaseComponent* InComponent) { if (TComponentClass* CastComponent = Cast<TComponentClass>(InComponent)) { if (CastComponent->GetFName() == InName) { FoundComponent = CastComponent; return; } } })
109 Возвращает FoundComponent
```

<a id="sym-873413"></a>

## UDMXPixelMapping::FindComponentOfClass::__anond0beefb60102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 98 · function

```
UDMXPixelMapping::FindComponentOfClass::__anond0beefb60102(UDMXPixelMappingBaseComponent* InComponent)
```

Лямбда AST · строки 98–107

```
98 Захват лямбды — [&]
99 Если (TComponentClass* CastComponent = Cast<TComponentClass>(InComponent))
101   Если (CastComponent->GetFName() == InName)
103     Записывает в FoundComponent значение CastComponent
104     Завершает вызов без значения
```

<a id="sym-873414"></a>

## UDMXPixelMapping::GetAllComponentsOfClass

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 117 · function

```
void UDMXPixelMapping::GetAllComponentsOfClass(TArray<TComponentClass * > & OutComponents) const
```

AST · строки 117–125

```
119 Вызывает ForEachComponent([&OutComponents](UDMXPixelMappingBaseComponent* InComponent) { if (TComponentClass* CastComponent = Cast<TComponentClass>(InComponent)) { OutComponents.Add(CastComponent); } })
```

<a id="sym-873415"></a>

## UDMXPixelMapping::GetAllComponentsOfClass::__anond0beefb60202

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 119 · function

```
UDMXPixelMapping::GetAllComponentsOfClass::__anond0beefb60202(UDMXPixelMappingBaseComponent* InComponent)
```

Лямбда AST · строки 119–124

```
119 Захват лямбды — [&OutComponents]
120 Если (TComponentClass* CastComponent = Cast<TComponentClass>(InComponent))
122   Вызывает OutComponents.Add(CastComponent)
```

<a id="sym-873416"></a>

## UDMXPixelMapping::ForEachComponentOfClass

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 131 · function

```
void UDMXPixelMapping::ForEachComponentOfClass(TComponentPredicateType<TComponentClass> Predicate) const
```

AST · строки 131–139

```
133 Вызывает ForEachComponent([&Predicate](UDMXPixelMappingBaseComponent* InComponent) { if (TComponentClass* CastComponent = Cast<TComponentClass>(InComponent)) { Predicate(CastComponent); } })
```

<a id="sym-873417"></a>

## UDMXPixelMapping::ForEachComponentOfClass::__anond0beefb60302

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 133 · function

```
UDMXPixelMapping::ForEachComponentOfClass::__anond0beefb60302(UDMXPixelMappingBaseComponent* InComponent)
```

Лямбда AST · строки 133–138

```
133 Захват лямбды — [&Predicate]
134 Если (TComponentClass* CastComponent = Cast<TComponentClass>(InComponent))
136   Вызывает Predicate(CastComponent)
```

<a id="sym-873418"></a>

## UDMXPixelMapping::GetAllComponentsNamesOfClass

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 146 · function

```
void UDMXPixelMapping::GetAllComponentsNamesOfClass(TArray<TSharedPtr<FName>> & InComponentNames) const
```

AST · строки 146–154

```
148 Вызывает ForEachComponent([&InComponentNames](UDMXPixelMappingBaseComponent* InComponent) { if (TComponentClass* CastComponent = Cast<TComponentClass>(InComponent)) { InComponentNames.Add(MakeShared<FName>(CastComponent->GetFName())); } })
```

<a id="sym-873419"></a>

## UDMXPixelMapping::GetAllComponentsNamesOfClass::__anond0beefb60402

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 148 · function

```
UDMXPixelMapping::GetAllComponentsNamesOfClass::__anond0beefb60402(UDMXPixelMappingBaseComponent* InComponent)
```

Лямбда AST · строки 148–153

```
148 Захват лямбды — [&InComponentNames]
149 Если (TComponentClass* CastComponent = Cast<TComponentClass>(InComponent))
151   Вызывает InComponentNames.Add(MakeShared<FName>(CastComponent->GetFName()))
```

<a id="sym-873420"></a>

## UDMXPixelMapping::ForEachComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 160 · prototype

```
void UDMXPixelMapping::ForEachComponent(TComponentPredicate Predicate) const
```

[Разбор связанной реализации](symbols-0874.md#sym-873092)

Комментарий исходника

```
Recursively Iterates through all compnents
@param Predicate        Callback function
```

<a id="sym-873421"></a>

## UDMXPixelMapping::RemoveComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 166 · prototype

```
void UDMXPixelMapping::RemoveComponent(UDMXPixelMappingBaseComponent * InComponent)
```

[Разбор связанной реализации](symbols-0874.md#sym-873088)

Комментарий исходника

```
Removes the Component from the hierarchy and all sub Components.
@param InComponent        Component for remove
```

<a id="sym-873422"></a>

## UDMXPixelMapping::IsTickableInEditor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 169 · function

```
bool UDMXPixelMapping::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 169–169

```
169 Возвращает true
```

<a id="sym-873423"></a>

## UDMXPixelMapping::GetTickableTickType

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 170 · prototype

```
ETickableTickType UDMXPixelMapping::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873089)

<a id="sym-873424"></a>

## UDMXPixelMapping::IsTickable

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 171 · prototype

```
bool UDMXPixelMapping::IsTickable() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873090)

<a id="sym-873425"></a>

## UDMXPixelMapping::Tick

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 172 · prototype

```
void UDMXPixelMapping::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0874.md#sym-873091)

<a id="sym-873426"></a>

## UDMXPixelMapping::GetStatId

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMapping.h, строка 173 · function

```
TStatId UDMXPixelMapping::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UDMXPixelMapping, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UDMXPixelMapping, STATGROUP_Tickables)
```

<a id="sym-873427"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMappingRuntimeLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDMXPixelMappingRuntime,All,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-873428"></a>

## FDMXPixelMappingRuntimeUtils::ConvertNormalizedAttributeValueToChannelValue

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMappingRuntimeUtils.h, строка 21 · prototype

```
void FDMXPixelMappingRuntimeUtils::ConvertNormalizedAttributeValueToChannelValue(UDMXEntityFixturePatch * InFixturePatch,const FDMXAttributeName & InAttributeName,float InNormalizedValue,TMap<int32,uint8> & InOutChannelToValueMap)
```

[Разбор связанной реализации](symbols-0874.md#sym-873106)

Комментарий исходника

```
Adds a normalized attribute value to a DMX channel value map
```

<a id="sym-873429"></a>

## FDMXPixelMappingRuntimeUtils::HandleModulatorPropertyChange

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMappingRuntimeUtils.h, строка 25 · prototype

```
void FDMXPixelMappingRuntimeUtils::HandleModulatorPropertyChange(UDMXPixelMappingBaseComponent * Component,FPropertyChangedChainEvent & PropertyChangedChainEvent,const TArray<TSubclassOf<UDMXModulator>> & ModulatorClasses,TArray<UDMXModulator * > & InOutModulators)
```

[Разбор связанной реализации](symbols-0874.md#sym-873108)

Комментарий исходника

```
Handles property changes for modulator classes in one place for Matrix and GroupItems, useless for other classes.
```

<a id="sym-873430"></a>

## FDMXPixelMappingRuntimeUtils::FDMXPixelMappingRuntimeUtils

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/DMXPixelMappingRuntimeUtils.h, строка 30 · prototype

```
FDMXPixelMappingRuntimeUtils::FDMXPixelMappingRuntimeUtils()
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-873431"></a>

## FDMXPixelMappingLayoutToken::FDMXPixelMappingLayoutToken

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/LayoutScripts/DMXPixelMappingLayoutScript.h, строка 22 · prototype

```
FDMXPixelMappingLayoutToken::FDMXPixelMappingLayoutToken()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-873432"></a>

## FDMXPixelMappingLayoutToken::FDMXPixelMappingLayoutToken

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/LayoutScripts/DMXPixelMappingLayoutScript.h, строка 23 · prototype

```
FDMXPixelMappingLayoutToken::FDMXPixelMappingLayoutToken(TWeakObjectPtr<UDMXPixelMappingOutputComponent> OutputComponent)
```

[Разбор связанной реализации](symbols-0874.md#sym-873109)

<a id="sym-873433"></a>

## FDMXPixelMappingLayoutToken::InitializeFixtureID

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/LayoutScripts/DMXPixelMappingLayoutScript.h, строка 55 · prototype

```
void FDMXPixelMappingLayoutToken::InitializeFixtureID()
```

[Разбор связанной реализации](symbols-0874.md#sym-873110)

Комментарий исходника

```
Initializes the FixtureID member
```

<a id="sym-873434"></a>

## UDMXPixelMappingLayoutScript::Layout

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/LayoutScripts/DMXPixelMappingLayoutScript.h, строка 80 · prototype

```
void UDMXPixelMappingLayoutScript::Layout(const TArray<FDMXPixelMappingLayoutToken> & InTokens,TArray<FDMXPixelMappingLayoutToken> & OutTokens)
```

Явное объявление · строки 80–80

```
80 Событие UDMXPixelMappingLayoutScript::Layout допускает переопределение в Blueprint. Нативная точка реализации — Layout_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0874.md#sym-873435)

<a id="sym-873435"></a>

## UDMXPixelMappingLayoutScript::Layout_Implementation

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/LayoutScripts/DMXPixelMappingLayoutScript.h, строка 81 · function

```
void UDMXPixelMappingLayoutScript::Layout_Implementation(const TArray<FDMXPixelMappingLayoutToken> & InTokens,TArray<FDMXPixelMappingLayoutToken> & OutTokens)
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-873436"></a>

## UDMXPixelMappingLayoutScript::SetNumTokens

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/LayoutScripts/DMXPixelMappingLayoutScript.h, строка 84 · function

```
void UDMXPixelMappingLayoutScript::SetNumTokens(int32 NewNumTokens)
```

Выполняет присваивание NumTokens из NewNumTokens. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–84

```
84 Записывает в NumTokens значение NewNumTokens
```

<a id="sym-873437"></a>

## UDMXPixelMappingLayoutScript::SetParentComponentPosition

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/LayoutScripts/DMXPixelMappingLayoutScript.h, строка 87 · function

```
void UDMXPixelMappingLayoutScript::SetParentComponentPosition(const FVector2D NewPosition)
```

Выполняет присваивание ParentComponentPosition из NewPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 87–87

```
87 Записывает в ParentComponentPosition значение NewPosition
```

<a id="sym-873438"></a>

## UDMXPixelMappingLayoutScript::SetParentComponentSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/LayoutScripts/DMXPixelMappingLayoutScript.h, строка 90 · function

```
void UDMXPixelMappingLayoutScript::SetParentComponentSize(const FVector2D & NewSize)
```

Выполняет присваивание ParentComponentSize из NewSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–90

```
90 Записывает в ParentComponentSize значение NewSize
```

<a id="sym-873439"></a>

## UDMXPixelMappingLayoutScript::SetParentComponentRotation

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/LayoutScripts/DMXPixelMappingLayoutScript.h, строка 93 · function

```
void UDMXPixelMappingLayoutScript::SetParentComponentRotation(double NewRotation)
```

Выполняет присваивание ParentRotation из NewRotation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–93

```
93 Записывает в ParentRotation значение NewRotation
```

<a id="sym-873440"></a>

## UDMXPixelMappingLayoutScript::SetTextureSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/LayoutScripts/DMXPixelMappingLayoutScript.h, строка 96 · function

```
void UDMXPixelMappingLayoutScript::SetTextureSize(const FVector2D & NewTextureSize)
```

Выполняет присваивание TextureSize из NewTextureSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–96

```
96 Записывает в TextureSize значение NewTextureSize
```

<a id="sym-873441"></a>

## FDMXPixelMappingComponentTemplate::FDMXPixelMappingComponentTemplate

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Templates/DMXPixelMappingComponentTemplate.h, строка 25 · prototype

```
FDMXPixelMappingComponentTemplate::FDMXPixelMappingComponentTemplate(TSubclassOf<UDMXPixelMappingBaseComponent> InComponentClass)
```

[Разбор связанной реализации](symbols-0874.md#sym-873144)

Комментарий исходника

```
Constructor for a template that can be specified by class
```

<a id="sym-873442"></a>

## FDMXPixelMappingComponentTemplate::FDMXPixelMappingComponentTemplate

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Templates/DMXPixelMappingComponentTemplate.h, строка 28 · prototype

```
FDMXPixelMappingComponentTemplate::FDMXPixelMappingComponentTemplate(TSubclassOf<UDMXPixelMappingBaseComponent> InComponentClass,const FDMXEntityFixturePatchRef & InFixturePatchRef)
```

[Разбор связанной реализации](symbols-0874.md#sym-873145)

Комментарий исходника

```
Constructor for a group items template that can hold fixture patches
```

<a id="sym-873443"></a>

## FDMXPixelMappingComponentTemplate::~FDMXPixelMappingComponentTemplate

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Templates/DMXPixelMappingComponentTemplate.h, строка 31 · function

```
FDMXPixelMappingComponentTemplate::~FDMXPixelMappingComponentTemplate()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-873444"></a>

## FDMXPixelMappingComponentTemplate::GetCategory

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Templates/DMXPixelMappingComponentTemplate.h, строка 35 · prototype

```
FText FDMXPixelMappingComponentTemplate::GetCategory() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873146)

Комментарий исходника

```
Gets the category for the Component
```

<a id="sym-873445"></a>

## FDMXPixelMappingComponentTemplate::CreateComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Templates/DMXPixelMappingComponentTemplate.h, строка 43 · function

```
ComponentType * FDMXPixelMappingComponentTemplate::CreateComponent(UDMXPixelMappingRootComponent * InRootComponent)
```

AST · строки 43–46

```
45 Возвращает Cast<ComponentType>(CreateComponentInternal(InRootComponent))
```

<a id="sym-873446"></a>

## FDMXPixelMappingComponentTemplate::CreateComponentInternal

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Public/Templates/DMXPixelMappingComponentTemplate.h, строка 53 · prototype

```
UDMXPixelMappingBaseComponent * FDMXPixelMappingComponentTemplate::CreateComponentInternal(UDMXPixelMappingRootComponent * InRootComponent)
```

[Разбор связанной реализации](symbols-0874.md#sym-873147)

Комментарий исходника

```
Internal create components without typecasting
```

<a id="sym-873447"></a>

## UE::DMX::FDMXMonitoredOutboundDMXData::FDMXMonitoredOutboundDMXData

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Internal/IO/DMXConflictMonitor.h, строка 25 · function

```
UE::DMX::FDMXMonitoredOutboundDMXData::FDMXMonitoredOutboundDMXData(TWeakPtr<FDMXOutputPort> InOutputPort,int32 InLocalUniverseID,TMap<int32,uint8> InChannelToValueMap,FName InTrace)
```

AST · строки 25–34

```
30 Инициализирует — : OutputPort(InOutputPort) , LocalUniverseID(InLocalUniverseID) , ChannelToValueMap(InChannelToValueMap) , Trace(InTrace)
34 Пустое тело функции.
```

<a id="sym-873448"></a>

## UE::DMX::FDMXMonitoredOutboundDMXData::ConflictsWith

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Internal/IO/DMXConflictMonitor.h, строка 37 · prototype

```
bool UE::DMX::FDMXMonitoredOutboundDMXData::ConflictsWith(const FDMXMonitoredOutboundDMXData & Other) const
```

[Разбор связанной реализации](symbols-0874.md#sym-873535)

Комментарий исходника

```
Returns true if this data conflicts with Other
```

<a id="sym-873449"></a>

## UE::DMX::FDMXConflictMonitorUserSession::~FDMXConflictMonitorUserSession

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Internal/IO/DMXConflictMonitor.h, строка 52 · prototype

```
UE::DMX::FDMXConflictMonitorUserSession::~FDMXConflictMonitorUserSession()
```

[Разбор связанной реализации](symbols-0874.md#sym-873538)

<a id="sym-873450"></a>

## UE::DMX::FDMXConflictMonitorUserSession::FDMXConflictMonitorUserSession

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Internal/IO/DMXConflictMonitor.h, строка 61 · prototype

```
UE::DMX::FDMXConflictMonitorUserSession::FDMXConflictMonitorUserSession()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-873451"></a>

## UE::DMX::FDMXConflictMonitorUserSession::FDMXConflictMonitorUserSession

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Internal/IO/DMXConflictMonitor.h, строка 62 · prototype

```
UE::DMX::FDMXConflictMonitorUserSession::FDMXConflictMonitorUserSession(FName InUserName)
```

[Разбор связанной реализации](symbols-0874.md#sym-873539)

<a id="sym-873452"></a>

## UE::DMX::FDMXConflictMonitor::~FDMXConflictMonitor

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Internal/IO/DMXConflictMonitor.h, строка 79 · prototype

```
UE::DMX::FDMXConflictMonitor::~FDMXConflictMonitor()
```

[Разбор связанной реализации](symbols-0874.md#sym-873540)

<a id="sym-873453"></a>

## UE::DMX::FDMXConflictMonitor::Join

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Internal/IO/DMXConflictMonitor.h, строка 85 · prototype

```
TSharedRef<FDMXConflictMonitorUserSession> UE::DMX::FDMXConflictMonitor::Join(const FName & UserName)
```

[Разбор связанной реализации](symbols-0874.md#sym-873541)

Комментарий исходника

```
Joins monitoring for conflicts. Returns a user session.
The monitor actively scans for outbound DMX conflicts while the user session is alive.
```

<a id="sym-873454"></a>

## UE::DMX::FDMXConflictMonitor::IsEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Internal/IO/DMXConflictMonitor.h, строка 88 · prototype

```
bool UE::DMX::FDMXConflictMonitor::IsEnabled()
```

[Разбор связанной реализации](symbols-0874.md#sym-873542)

Комментарий исходника

```
Returns true if the conflict monitor is enabled
```

<a id="sym-873455"></a>

## UE::DMX::FDMXConflictMonitor::Get

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Internal/IO/DMXConflictMonitor.h, строка 91 · prototype

```
FDMXConflictMonitor * UE::DMX::FDMXConflictMonitor::Get()
```

[Разбор связанной реализации](symbols-0874.md#sym-873543)

Комментарий исходника

```
Returns the conflict monitor, or nullptr if it has no users (see Join to add users).
```

<a id="sym-873456"></a>

## UE::DMX::FDMXConflictMonitor::GetOutboundConflictsSynchronous

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Internal/IO/DMXConflictMonitor.h, строка 94 · prototype

```
TMap<FName,TArray<TSharedRef<FDMXMonitoredOutboundDMXData>>> UE::DMX::FDMXConflictMonitor::GetOutboundConflictsSynchronous() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873544)

Комментарий исходника

```
Returns current conflicts, locking.
```

<a id="sym-873457"></a>

## UE::DMX::FDMXConflictMonitor::GetMonitoredOutboundData

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Internal/IO/DMXConflictMonitor.h, строка 97 · function

```
TArray<TSharedRef<FDMXMonitoredOutboundDMXData>> UE::DMX::FDMXConflictMonitor::GetMonitoredOutboundData() const
```

AST · строки 97–97

```
97 Возвращает MonitoredOutboundData
```

<a id="sym-873458"></a>

## UE::DMX::FDMXConflictMonitor::TraceUser

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Internal/IO/DMXConflictMonitor.h, строка 100 · prototype

```
void UE::DMX::FDMXConflictMonitor::TraceUser(const FMinimalName & User)
```

[Разбор связанной реализации](symbols-0874.md#sym-873545)

Комментарий исходника

```
Adds a trace to the queue stack.
```

<a id="sym-873459"></a>

## UE::DMX::FDMXConflictMonitor::PopTrace

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Internal/IO/DMXConflictMonitor.h, строка 103 · prototype

```
void UE::DMX::FDMXConflictMonitor::PopTrace(const FMinimalName & User)
```

[Разбор связанной реализации](symbols-0874.md#sym-873546)

Комментарий исходника

```
Pops the last trace from the trace stack
```

<a id="sym-873460"></a>

## UE::DMX::FDMXConflictMonitor::MonitorOutboundDMX

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Internal/IO/DMXConflictMonitor.h, строка 106 · prototype

```
void UE::DMX::FDMXConflictMonitor::MonitorOutboundDMX(const TSharedRef<FDMXOutputPort> & InOutputPort,int32 InLocalUniverseID,const TMap<int32,uint8> & InChannelToValueMap)
```

[Разбор связанной реализации](symbols-0874.md#sym-873547)

Комментарий исходника

```
Monitors outbound DMX. Can be called from the game thread only.
```

<a id="sym-873461"></a>

## UE::DMX::FDMXConflictMonitor::GetTimeGameThread

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Internal/IO/DMXConflictMonitor.h, строка 109 · function

```
double UE::DMX::FDMXConflictMonitor::GetTimeGameThread() const
```

AST · строки 109–109

```
109 Возвращает TimeGameThread
```

<a id="sym-873462"></a>

## UE::DMX::FDMXConflictMonitor::RemoveUser

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Internal/IO/DMXConflictMonitor.h, строка 113 · prototype

```
void UE::DMX::FDMXConflictMonitor::RemoveUser(const FName & UserName)
```

[Разбор связанной реализации](symbols-0874.md#sym-873550)

Комментарий исходника

```
Removes a user from the monitor. If all user objects left, the monitor is disabled.
```

<a id="sym-873463"></a>

## UE::DMX::Private::Trace::FDMXScopedSendDMXTrace::FDMXScopedSendDMXTrace

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Internal/IO/DMXTrace.h, строка 16 · prototype

```
UE::DMX::Private::Trace::FDMXScopedSendDMXTrace::FDMXScopedSendDMXTrace(const FName & InUser)
```

[Разбор связанной реализации](symbols-0874.md#sym-873696)

<a id="sym-873464"></a>

## UE::DMX::Private::Trace::FDMXScopedSendDMXTrace::~FDMXScopedSendDMXTrace

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Internal/IO/DMXTrace.h, строка 17 · prototype

```
UE::DMX::Private::Trace::FDMXScopedSendDMXTrace::~FDMXScopedSendDMXTrace()
```

[Разбор связанной реализации](symbols-0874.md#sym-873697)

<a id="sym-873465"></a>

## FDMXAttributeName::FDMXAttributeName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXAttribute.cpp, строка 15 · function

```
FDMXAttributeName::FDMXAttributeName()
```

AST · строки 15–18

```
16 Инициализирует — : Name("Color")
17 Пустое тело функции.
```

<a id="sym-873466"></a>

## FDMXAttributeName::FDMXAttributeName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXAttribute.cpp, строка 20 · function

```
FDMXAttributeName::FDMXAttributeName(const FDMXAttribute & InAttribute)
```

Выполняет присваивание Name из InAttribute.Name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–23

```
22 Записывает в Name значение InAttribute.Name
```

<a id="sym-873467"></a>

## FDMXAttributeName::FDMXAttributeName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXAttribute.cpp, строка 25 · function

```
FDMXAttributeName::FDMXAttributeName(const FName & NameAttribute)
```

Выполняет присваивание Name из NameAttribute. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в Name значение NameAttribute
```

<a id="sym-873468"></a>

## FDMXAttributeName::SetFromName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXAttribute.cpp, строка 30 · function

```
void FDMXAttributeName::SetFromName(const FName & InName)
```

AST · строки 30–33

```
32 Записывает в *this значение InName
```

<a id="sym-873469"></a>

## FDMXAttributeName::GetPredefinedValues

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXAttribute.cpp, строка 35 · function

```
TArray<FName> FDMXAttributeName::GetPredefinedValues()
```

AST · строки 35–49

```
37 Объявляет — TArray<FName> Result;
38 Объявляет — const UDMXProtocolSettings* DMXSettings = GetDefault<UDMXProtocolSettings>();
39 Если (!DMXSettings)
41   Возвращает Result
44 Перебор — for (const FDMXAttribute& Attribute : DMXSettings->Attributes)
46   Вызывает Result.Add(Attribute.Name)
48 Возвращает Result
```

<a id="sym-873470"></a>

## FDMXAttributeName::Serialize

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXAttribute.cpp, строка 51 · function

```
bool FDMXAttributeName::Serialize(FArchive & Ar)
```

AST · строки 51–77

```
53 Ветка препроцессора — #if WITH_EDITORONLY_DATA
54   Вызывает Ar.UsingCustomVersion(FDMXProtocolObjectVersion::GUID)
55   Если (Ar.CustomVer(FDMXProtocolObjectVersion::GUID) < FDMXProtocolObjectVersion::FixAttributeNameDefaultValue)
60     Объявляет — const IModuleInterface* DMXProtocolModule = FModuleManager::Get().GetModule("DMXProtocol");
61     Если (DMXProtocolModule != nullptr)
63       Если (const UDMXProtocolSettings* DMXSettings = GetDefault<UDMXProtocolSettings>())
65         Если (DMXSettings->Attributes.Num() > 0)
67           Записывает в Name значение DMXSettings->Attributes.begin()->Name
76 Возвращает false
```

<a id="sym-873471"></a>

## UDMXAttributeNameConversions::Conv_DMXAttributeToString

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXAttribute.cpp, строка 79 · function

```
FString UDMXAttributeNameConversions::Conv_DMXAttributeToString(const FDMXAttributeName & InAttribute)
```

Возвращает результат InAttribute.Name.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает InAttribute.Name.ToString()
```

<a id="sym-873472"></a>

## UDMXAttributeNameConversions::Conv_DMXAttributeToName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXAttribute.cpp, строка 84 · function

```
FName UDMXAttributeNameConversions::Conv_DMXAttributeToName(const FDMXAttributeName & InAttribute)
```

AST · строки 84–87

```
86 Возвращает InAttribute.Name
```

<a id="sym-873473"></a>

## FDMXAttribute::GetKeywords

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXAttribute.cpp, строка 89 · function

```
TArray<FString> FDMXAttribute::GetKeywords() const
```

AST · строки 89–99

```
91 Объявляет — TArray<FString> CleanedKeywords;
92 Вызывает Keywords.ParseIntoArray(CleanedKeywords, TEXT(","))
93 Перебор — for (FString& CleanKeyword : CleanedKeywords)
95   Вызывает CleanKeyword.TrimStartAndEndInline()
98 Возвращает CleanedKeywords
```

<a id="sym-873474"></a>

## FDMXAttribute::CleanupKeywords

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXAttribute.cpp, строка 101 · function

```
void FDMXAttribute::CleanupKeywords()
```

AST · строки 101–109

```
104 Записывает в Keywords значение Keywords.ConvertTabsToSpaces(1)
105 Вызывает Keywords.TrimStartAndEndInline()
106 Объявляет — TArray<FString> KeywordsArray;
107 Вызывает Keywords.ParseIntoArray(KeywordsArray, TEXT(","), true)
108 Записывает в Keywords значение FString::Join(KeywordsArray, TEXT(", "))
```

<a id="sym-873475"></a>

## FDMXConversions::GetSizeOfSignalFormat

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXConversions.cpp, строка 6 · function

```
uint8 FDMXConversions::GetSizeOfSignalFormat(EDMXFixtureSignalFormat SignalFormat)
```

AST · строки 6–9

```
8 Возвращает static_cast<uint8>(SignalFormat) + 1
```

<a id="sym-873476"></a>

## FDMXConversions::GetSignalFormatMaxValue

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXConversions.cpp, строка 11 · function

```
uint32 FDMXConversions::GetSignalFormatMaxValue(EDMXFixtureSignalFormat SignalFormat)
```

AST · строки 11–28

```
13 Выбор ветви — switch (SignalFormat)
15   Ветка EDMXFixtureSignalFormat::E8Bit
16     Возвращает 0x000000FF
17   Ветка EDMXFixtureSignalFormat::E16Bit
18     Возвращает 0x0000FFFF
19   Ветка EDMXFixtureSignalFormat::E24Bit
20     Возвращает 0x00FFFFFF
21   Ветка EDMXFixtureSignalFormat::E32Bit
22     Возвращает 0xFFFFFFFF
23   Ветка default
24     Вызывает checkNoEntry()
27 Возвращает 0
```

<a id="sym-873477"></a>

## FDMXConversions::ClampValueBySignalFormat

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXConversions.cpp, строка 30 · function

```
uint32 FDMXConversions::ClampValueBySignalFormat(uint32 Value,EDMXFixtureSignalFormat SignalFormat)
```

AST · строки 30–33

```
32 Возвращает FMath::Min(Value, GetSignalFormatMaxValue(SignalFormat))
```

<a id="sym-873478"></a>

## UDMXProtocolBlueprintLibrary::SetSendDMXEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolBlueprintLibrary.cpp, строка 13 · function

```
void UDMXProtocolBlueprintLibrary::SetSendDMXEnabled(bool bSendDMXEnabled,bool bAffectEditor)
```

AST · строки 13–20

```
15 Если (bAffectEditor || !GIsEditor)
17   Объявляет — UDMXProtocolSettings* ProtocolSettings = GetMutableDefault<UDMXProtocolSettings>();
18   Вызывает ProtocolSettings->OverrideSendDMXEnabled(bSendDMXEnabled)
```

<a id="sym-873479"></a>

## UDMXProtocolBlueprintLibrary::IsSendDMXEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolBlueprintLibrary.cpp, строка 22 · function

```
bool UDMXProtocolBlueprintLibrary::IsSendDMXEnabled()
```

AST · строки 22–26

```
24 Объявляет — const UDMXProtocolSettings* ProtocolSettings = GetDefault<UDMXProtocolSettings>();
25 Возвращает ProtocolSettings->IsSendDMXEnabled()
```

<a id="sym-873480"></a>

## UDMXProtocolBlueprintLibrary::SetReceiveDMXEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolBlueprintLibrary.cpp, строка 28 · function

```
void UDMXProtocolBlueprintLibrary::SetReceiveDMXEnabled(bool bReceiveDMXEnabled,bool bAffectEditor)
```

AST · строки 28–35

```
30 Если (bAffectEditor || !GIsEditor)
32   Объявляет — UDMXProtocolSettings* ProtocolSettings = GetMutableDefault<UDMXProtocolSettings>();
33   Вызывает ProtocolSettings->OverrideReceiveDMXEnabled(bReceiveDMXEnabled)
```

<a id="sym-873481"></a>

## UDMXProtocolBlueprintLibrary::IsReceiveDMXEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolBlueprintLibrary.cpp, строка 37 · function

```
bool UDMXProtocolBlueprintLibrary::IsReceiveDMXEnabled()
```

AST · строки 37–41

```
39 Объявляет — const UDMXProtocolSettings* ProtocolSettings = GetDefault<UDMXProtocolSettings>();
40 Возвращает ProtocolSettings->IsReceiveDMXEnabled()
```

<a id="sym-873482"></a>

## UDMXProtocolBlueprintLibrary::GetLocalDMXNetworkInterfaceCardIPs

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolBlueprintLibrary.cpp, строка 43 · function

```
TArray<FString> UDMXProtocolBlueprintLibrary::GetLocalDMXNetworkInterfaceCardIPs()
```

AST · строки 43–58

```
45 Объявляет — TArray<FString> NetworkInterfaceCardIPs;
47 Объявляет — TArray<TSharedPtr<FString>> NetworkInterfaceCardIPSharedPtrs = FDMXProtocolUtils::GetLocalNetworkInterfaceCardIPs();
49 Перебор — for (const TSharedPtr<FString>& IP : NetworkInterfaceCardIPSharedPtrs)
51   Если (IP.IsValid())
53     Вызывает NetworkInterfaceCardIPs.Add(*IP)
57 Возвращает NetworkInterfaceCardIPs
```

<a id="sym-873483"></a>

## UDMXProtocolBlueprintLibrary::SetDMXInputPortDeviceAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolBlueprintLibrary.cpp, строка 60 · function

```
void UDMXProtocolBlueprintLibrary::SetDMXInputPortDeviceAddress(FDMXInputPortReference InputPort,const FString & DeviceAddress)
```

AST · строки 60–81

```
62 Объявляет — UDMXProtocolSettings* ProtocolSettings = GetMutableDefault<UDMXProtocolSettings>();
64 Если (ProtocolSettings)
66   Объявляет — FDMXInputPortConfig* InputPortConfigPtr = ProtocolSettings->InputPortConfigs.FindByPredicate([&InputPort](const FDMXInputPortConfig& InputPortConfig) { return InputPortConfig.GetPortGuid() == InputPort.GetPortGuid(); });
71   Если (InputPortConfigPtr)
73     Объявляет — FDMXInputPortConfigParams InputPortConfigParams(*InputPortConfigPtr);
74     Записывает в InputPortConfigParams.DeviceAddress значение DeviceAddress
76     Записывает в *InputPortConfigPtr значение FDMXInputPortConfig(InputPortConfigPtr->GetPortGuid(), InputPortConfigParams)
78     Вызывает FDMXPortManager::Get().UpdateFromProtocolSettings()
```

<a id="sym-873484"></a>

## UDMXProtocolBlueprintLibrary::SetDMXInputPortDeviceAddress::__anonf8edba1f0102

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolBlueprintLibrary.cpp, строка 67 · function

```
UDMXProtocolBlueprintLibrary::SetDMXInputPortDeviceAddress::__anonf8edba1f0102(const FDMXInputPortConfig& InputPortConfig)
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — [&InputPort]
68 Возвращает InputPortConfig.GetPortGuid() == InputPort.GetPortGuid()
```

<a id="sym-873485"></a>

## UDMXProtocolBlueprintLibrary::SetDMXOutputPortDeviceAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolBlueprintLibrary.cpp, строка 83 · function

```
void UDMXProtocolBlueprintLibrary::SetDMXOutputPortDeviceAddress(FDMXOutputPortReference OutputPort,const FString & DeviceAddress)
```

AST · строки 83–104

```
85 Объявляет — UDMXProtocolSettings* ProtocolSettings = GetMutableDefault<UDMXProtocolSettings>();
87 Если (ProtocolSettings)
89   Объявляет — FDMXOutputPortConfig* OutputPortConfigPtr = ProtocolSettings->OutputPortConfigs.FindByPredicate([&OutputPort](const FDMXOutputPortConfig& OutputPortConfig) { return OutputPortConfig.GetPortGuid() == OutputPort.GetPortGuid(); });
94   Если (OutputPortConfigPtr)
96     Объявляет — FDMXOutputPortConfigParams OutputPortConfigParams(*OutputPortConfigPtr);
97     Записывает в OutputPortConfigParams.DeviceAddress значение DeviceAddress
99     Записывает в *OutputPortConfigPtr значение FDMXOutputPortConfig(OutputPortConfigPtr->GetPortGuid(), OutputPortConfigParams)
101     Вызывает FDMXPortManager::Get().UpdateFromProtocolSettings()
```

<a id="sym-873486"></a>

## UDMXProtocolBlueprintLibrary::SetDMXOutputPortDeviceAddress::__anonf8edba1f0202

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolBlueprintLibrary.cpp, строка 90 · function

```
UDMXProtocolBlueprintLibrary::SetDMXOutputPortDeviceAddress::__anonf8edba1f0202(const FDMXOutputPortConfig& OutputPortConfig)
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — [&OutputPort]
91 Возвращает OutputPortConfig.GetPortGuid() == OutputPort.GetPortGuid()
```

<a id="sym-873487"></a>

## UDMXProtocolBlueprintLibrary::SetDMXOutputPortDestinationAddresses

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolBlueprintLibrary.cpp, строка 106 · function

```
void UDMXProtocolBlueprintLibrary::SetDMXOutputPortDestinationAddresses(FDMXOutputPortReference OutputPort,const TArray<FString> & DestinationAddresses)
```

AST · строки 106–133

```
108 Объявляет — UDMXProtocolSettings* ProtocolSettings = GetMutableDefault<UDMXProtocolSettings>();
110 Если (ProtocolSettings)
112   Объявляет — FDMXOutputPortConfig* OutputPortConfigPtr = ProtocolSettings->OutputPortConfigs.FindByPredicate([&OutputPort](const FDMXOutputPortConfig& OutputPortConfig) { return OutputPortConfig.GetPortGuid() == OutputPort.GetPortGuid(); });
117   Если (OutputPortConfigPtr)
119     Объявляет — TArray<FDMXOutputPortDestinationAddress> DestinationAddressesStructs;
120     Перебор — for (const FString& DestinationAddress : DestinationAddresses)
122       Вызывает DestinationAddressesStructs.Add(FDMXOutputPortDestinationAddress(DestinationAddress))
125     Объявляет — FDMXOutputPortConfigParams OutputPortConfigParams(*OutputPortConfigPtr);
126     Записывает в OutputPortConfigParams.DestinationAddresses значение DestinationAddressesStructs
128     Записывает в *OutputPortConfigPtr значение FDMXOutputPortConfig(OutputPortConfigPtr->GetPortGuid(), OutputPortConfigParams)
130     Вызывает FDMXPortManager::Get().UpdateFromProtocolSettings()
```

<a id="sym-873488"></a>

## UDMXProtocolBlueprintLibrary::SetDMXOutputPortDestinationAddresses::__anonf8edba1f0302

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolBlueprintLibrary.cpp, строка 113 · function

```
UDMXProtocolBlueprintLibrary::SetDMXOutputPortDestinationAddresses::__anonf8edba1f0302(const FDMXOutputPortConfig& OutputPortConfig)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — [&OutputPort]
114 Возвращает OutputPortConfig.GetPortGuid() == OutputPort.GetPortGuid()
```

<a id="sym-873489"></a>

## UDMXProtocolBlueprintLibrary::SetDMXOutputPortDestinationAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolBlueprintLibrary.cpp, строка 135 · function

```
void UDMXProtocolBlueprintLibrary::SetDMXOutputPortDestinationAddress(FDMXOutputPortReference OutputPort,const FString & DestinationAddress)
```

AST · строки 135–166

```
139 Объявляет — UDMXProtocolSettings* ProtocolSettings = GetMutableDefault<UDMXProtocolSettings>();
141 Если (ProtocolSettings)
143   Объявляет — FDMXOutputPortConfig* OutputPortConfigPtr = ProtocolSettings->OutputPortConfigs.FindByPredicate([&OutputPort](const FDMXOutputPortConfig& OutputPortConfig) { return OutputPortConfig.GetPortGuid() == OutputPort.GetPortGuid(); });
148   Если (OutputPortConfigPtr)
150     Объявляет — FDMXOutputPortConfigParams OutputPortConfigParams(*OutputPortConfigPtr);
152     Если (OutputPortConfigParams.DestinationAddresses.Num() > 0)
154       Записывает в OutputPortConfigParams.DestinationAddresses[0] значение FDMXOutputPortDestinationAddress(DestinationAddress)
156     Иначе
158       Вызывает OutputPortConfigParams.DestinationAddresses.Add(FDMXOutputPortDestinationAddress(DestinationAddress))
161     Записывает в *OutputPortConfigPtr значение FDMXOutputPortConfig(OutputPortConfigPtr->GetPortGuid(), OutputPortConfigParams)
163     Вызывает FDMXPortManager::Get().UpdateFromProtocolSettings()
```

<a id="sym-873490"></a>

## UDMXProtocolBlueprintLibrary::SetDMXOutputPortDestinationAddress::__anonf8edba1f0402

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolBlueprintLibrary.cpp, строка 144 · function

```
UDMXProtocolBlueprintLibrary::SetDMXOutputPortDestinationAddress::__anonf8edba1f0402(const FDMXOutputPortConfig& OutputPortConfig)
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — [&OutputPort]
145 Возвращает OutputPortConfig.GetPortGuid() == OutputPort.GetPortGuid()
```

<a id="sym-873491"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolModule.cpp, строка 18 · prototype

```
IMPLEMENT_MODULE(FDMXProtocolModule,DMXProtocol)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-873492"></a>

## FDMXProtocolModule::GetOnRequestProtocolRegistration

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolModule.cpp, строка 28 · function

```
FDMXProtocolModule::FDMXOnRequestProtocolRegistrationEvent & FDMXProtocolModule::GetOnRequestProtocolRegistration()
```

Границы Ctags · строки 28–31

```
30 Возвращает OnRequestProtocolRegistrationEvent
```

<a id="sym-873493"></a>

## FDMXProtocolModule::GetOnRequestProtocolBlocklist

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolModule.cpp, строка 33 · function

```
FDMXProtocolModule::FDMXOnRequestProtocolBlocklistEvent & FDMXProtocolModule::GetOnRequestProtocolBlocklist()
```

Границы Ctags · строки 33–36

```
35 Возвращает OnRequestProtocolBlocklistEvent
```

<a id="sym-873494"></a>

## FDMXProtocolModule::RegisterProtocol

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolModule.cpp, строка 38 · function

```
void FDMXProtocolModule::RegisterProtocol(const FName & ProtocolName,IDMXProtocolFactory * Factory)
```

AST · строки 38–62

```
41 Если (!DMXProtocolFactories.Contains(ProtocolName))
44   Вызывает DMXProtocolFactories.Add(ProtocolName, Factory)
46 Иначе
48   Вызывает UE_LOG_DMXPROTOCOL(Verbose, TEXT("Trying to add existing protocol %s"), *ProtocolName.ToString())
51 Объявляет — IDMXProtocolPtr NewProtocol = Factory->CreateProtocol(ProtocolName);
52 Если (NewProtocol.IsValid())
54   Вызывает DMXProtocols.Add(ProtocolName, NewProtocol)
56   Вызывает UE_LOG_DMXPROTOCOL(Log, TEXT("Creating protocol instance for: %s"), *ProtocolName.ToString())
58 Иначе
60   Вызывает UE_LOG_DMXPROTOCOL(Verbose, TEXT("Unable to create Protocol %s"), *ProtocolName.ToString())
```

<a id="sym-873495"></a>

## FDMXProtocolModule::UnregisterProtocol

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolModule.cpp, строка 64 · function

```
void FDMXProtocolModule::UnregisterProtocol(const FName & ProtocolName)
```

AST · строки 64–76

```
66 Если (DMXProtocolFactories.Contains(ProtocolName))
69   Вызывает DMXProtocolFactories.Remove(ProtocolName)
70   Вызывает ShutdownDMXProtocol(ProtocolName)
72 Иначе
74   Вызывает UE_LOG_DMXPROTOCOL(Verbose, TEXT("Trying to remove unexisting protocol %s"), *ProtocolName.ToString())
```

<a id="sym-873496"></a>

## FDMXProtocolModule::Get

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolModule.cpp, строка 78 · function

```
FDMXProtocolModule & FDMXProtocolModule::Get()
```

Границы Ctags · строки 78–81

```
80 Возвращает FModuleManager::GetModuleChecked<FDMXProtocolModule>("DMXProtocol")
```

<a id="sym-873497"></a>

## FDMXProtocolModule::GetProtocol

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolModule.cpp, строка 83 · function

```
IDMXProtocolPtr FDMXProtocolModule::GetProtocol(const FName InProtocolName)
```

AST · строки 83–88

```
85 Объявляет — IDMXProtocolPtr* ProtocolPtr = DMXProtocols.Find(InProtocolName);
87 Возвращает ProtocolPtr ? *ProtocolPtr : nullptr
```

<a id="sym-873498"></a>

## FDMXProtocolModule::GetProtocolFactories

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolModule.cpp, строка 90 · function

```
const TMap<FName,IDMXProtocolFactory * > & FDMXProtocolModule::GetProtocolFactories() const
```

Границы Ctags · строки 90–93

```
92 Возвращает DMXProtocolFactories
```

<a id="sym-873499"></a>

## FDMXProtocolModule::GetProtocols

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolModule.cpp, строка 95 · function

```
const TMap<FName,IDMXProtocolPtr> & FDMXProtocolModule::GetProtocols() const
```

Границы Ctags · строки 95–98

```
97 Возвращает DMXProtocols
```

<a id="sym-873500"></a>

## FDMXProtocolModule::StartupModule

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolModule.cpp, строка 100 · function

```
void FDMXProtocolModule::StartupModule()
```

AST · строки 100–118

```
102 Ветка препроцессора — #if WITH_EDITOR
103   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
106   Если (SettingsModule != nullptr)
108     Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "DMX", LOCTEXT("ProjectSettings_Label", "DMX"), LOCTEXT("ProjectSettings_Description", "Configure DMX plugin global settings"), GetMutableDefault<UDMXProtocolSettings>() )
116 Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
117 Вызывает PluginManager.OnLoadingPhaseComplete().AddRaw(this, &FDMXProtocolModule::OnPluginLoadingPhaseComplete)
```

<a id="sym-873501"></a>

## FDMXProtocolModule::ShutdownModule

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolModule.cpp, строка 120 · function

```
void FDMXProtocolModule::ShutdownModule()
```

AST · строки 120–138

```
122 Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
123 Вызывает PluginManager.OnLoadingPhaseComplete().RemoveAll(this)
125 Вызывает FDMXPortManager::ShutdownManager()
128 Вызывает ShutdownAllDMXProtocols()
130 Ветка препроцессора — #if WITH_EDITOR
132   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
133   Если (SettingsModule)
135     Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "DMX Protocol")
```

<a id="sym-873502"></a>

## FDMXProtocolModule::OnPluginLoadingPhaseComplete

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolModule.cpp, строка 140 · function

```
void FDMXProtocolModule::OnPluginLoadingPhaseComplete(ELoadingPhase::Type LoadingPhase,bool bPhaseSuccessful)
```

AST · строки 140–189

```
142 Если (bPhaseSuccessful && LoadingPhase == ELoadingPhase::PreDefault)
145   Объявляет — TArray<FName> ProtocolBlocklist;
146   Вызывает GetOnRequestProtocolBlocklist().Broadcast(ProtocolBlocklist)
149   Объявляет — TArray<FDMXProtocolRegistrationParams> ProtocolRegistrationParamsArray;
150   Вызывает GetOnRequestProtocolRegistration().Broadcast(ProtocolRegistrationParamsArray)
153   Вызывает ProtocolRegistrationParamsArray.Sort([](const FDMXProtocolRegistrationParams& ParamsA, const FDMXProtocolRegistrationParams& ParamsB) { return (ParamsA.ProtocolName == DefaultProtocolArtNetName) || // Art-Net first if available (ParamsB.ProtocolName != DefaultProtocolArtNetName && ParamsA.ProtocolName == DefaultProtocolSACNName); // sACN 2nd if available })
160   Перебор — for (const FDMXProtocolRegistrationParams& RegistrationParams : ProtocolRegistrationParamsArray)
162     Если (ProtocolBlocklist.Contains(RegistrationParams.ProtocolName))
164       Вызывает UE_LOG_DMXPROTOCOL(Log, TEXT("Blocked registration of DMX Protocol %s as requested per Protocol Blocklist."), *RegistrationParams.ProtocolName.ToString())
166     Иначе
166       Если (ensureMsgf(RegistrationParams.ProtocolFactory, TEXT("No Protocol Factory provided for Protocol %s, protocol cannot be loaded."), *RegistrationParams.ProtocolName.ToString()))
168         Объявляет — IDMXProtocolPtr NewProtocol = RegistrationParams.ProtocolFactory->CreateProtocol(RegistrationParams.ProtocolName);
169         Если (NewProtocol.IsValid())
171           Вызывает DMXProtocolFactories.Add(RegistrationParams.ProtocolName, RegistrationParams.ProtocolFactory)
172           Вызывает DMXProtocols.Add(RegistrationParams.ProtocolName, NewProtocol)
174         Иначе
176           Вызывает UE_LOG_DMXPROTOCOL(Verbose, TEXT("Unable to create Protocol %s"), *RegistrationParams.ProtocolName.ToString())
182   Вызывает FDMXPortManager::StartupManager()
183   Вызывает FDMXPortManager::Get().UpdateFromProtocolSettings()
186   Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
187   Вызывает PluginManager.OnLoadingPhaseComplete().RemoveAll(this)
```

<a id="sym-873503"></a>

## FDMXProtocolModule::OnPluginLoadingPhaseComplete::__anon36a4697b0102

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolModule.cpp, строка 153 · function

```
FDMXProtocolModule::OnPluginLoadingPhaseComplete::__anon36a4697b0102(const FDMXProtocolRegistrationParams& ParamsA, const FDMXProtocolRegistrationParams& ParamsB)
```

Лямбда AST · строки 153–157

```
153 Захват лямбды — []
154 Возвращает (ParamsA.ProtocolName == DefaultProtocolArtNetName) || // Art-Net first if available (ParamsB.ProtocolName != DefaultProtocolArtNetName && ParamsA.ProtocolName == DefaultProtocolSACNName)
```

<a id="sym-873504"></a>

## FDMXProtocolModule::ShutdownDMXProtocol

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolModule.cpp, строка 191 · function

```
void FDMXProtocolModule::ShutdownDMXProtocol(const FName & ProtocolName)
```

AST · строки 191–206

```
193 Если (!ProtocolName.IsNone())
195   Объявляет — IDMXProtocolPtr DMXProtocol;
196   Вызывает DMXProtocols.RemoveAndCopyValue(ProtocolName, DMXProtocol)
197   Если (DMXProtocol.IsValid())
199     Вызывает DMXProtocol->Shutdown()
201   Иначе
203     Вызывает UE_LOG_DMXPROTOCOL(Verbose, TEXT("DMXProtocol instance %s not found, unable to destroy."), *ProtocolName.ToString())
```

<a id="sym-873505"></a>

## FDMXProtocolModule::ShutdownAllDMXProtocols

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolModule.cpp, строка 208 · function

```
void FDMXProtocolModule::ShutdownAllDMXProtocols()
```

AST · строки 208–214

```
210 Цикл — for (TMap<FName, IDMXProtocolPtr>::TIterator It = DMXProtocols.CreateIterator(); It; ++It)
212   Вызывает It->Value->Shutdown()
```

<a id="sym-873506"></a>

## UDMXProtocolSettings::UDMXProtocolSettings

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolSettings.cpp, строка 16 · function

```
UDMXProtocolSettings::UDMXProtocolSettings()
```

AST · строки 16–81

```
17 Инициализирует — : SendingRefreshRate(DMX_RATE) , ReceivingRefreshRate_DEPRECATED(DMX_RATE)
20 Записывает в FixtureCategories значение { TEXT("Static"), TEXT("Matrix/Pixel Bar"), TEXT("Moving Head"), TEXT("Moving Mirror"), TEXT("Strobe"), TEXT("Other") }
31 Записывает в Attributes значение { /* Fixture related */ // Label Keywords { TEXT("Color"), TEXT("ColorWheel, Color1") }, { TEXT("Red"), TEXT("ColorAdd_R") }, { TEXT("Green"), TEXT("ColorAdd_G") }, { TEXT("Blue"), TEXT("ColorAdd_B") }, { TEXT("Cyan"), TEXT("ColorAdd_C, ColorSub_C") }, { TEXT("Magenta"), TEXT("ColorAdd_M, ColorSub_M") }, { TEXT("Yellow"), TEXT("ColorAdd_Y, ColorSub_Y") }, { TEXT("White"), TEXT("ColorAdd_W") }, { TEXT("Amber"), TEXT("ColorAdd_A") }, { TEXT("Dimmer"), TEXT("Intensity, Strength, Brightness") }, { TEXT("Pan"), TEXT("") }, { TEXT("Shutter"), TEXT("Strobe") }, { TEXT("Tilt"), TEXT("") }, { TEXT("Zoom"), TEXT("") }, { TEXT("Focus"), TEXT("") }, { TEXT("Iris"), TEXT("") }, { TEXT("Gobo"), TEXT("GoboWheel, Gobo1") }, { TEXT("Gobo Spin"), TEXT("GoboSpin") }, { TEXT("Gobo Wheel Rotate"),TEXT("GoboWheelSpin, GoboWheelRotate") }, { TEXT("Color Rotation"), TEXT("ColorWheelSpin") }, { TEXT("Shaper Rotation"), TEXT("ShaperRot") }, { TEXT("Effects"), TEXT("Effect, Macro, Effects") }, { TEXT("Frost"), TEXT("") }, { TEXT("Reset"), TEXT("FixtureReset, FixtureGlobalReset, GlobalReset") }, { TEXT("CTC"), TEXT("") }, { TEXT("Tint"), TEXT("") }, { TEXT("Color XF"), TEXT("") }, { TEXT("HSB_Hue"), TEXT("") }, { TEXT("HSB_Saturation"), TEXT("") }, { TEXT("HSB_Brightness"), TEXT("") }, { TEXT("FanMode"), TEXT("") }, { TEXT("CIE_X"), TEXT("") }, { TEXT("CIE_Y"), TEXT("") }, { TEXT("Prism"), TEXT("") }, /* Firework, Fountain related */ // Label Keywords { TEXT("ModeStartStop"), TEXT("") }, { TEXT("Burst"), TEXT("") }, { TEXT("Launch"), TEXT("") }, { TEXT("Velocity"), TEXT("") }, { TEXT("Angle"), TEXT("") }, { TEXT("NumBeams"), TEXT("") } }
```

<a id="sym-873507"></a>

## UDMXProtocolSettings::PostInitProperties

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolSettings.cpp, строка 83 · function

```
void UDMXProtocolSettings::PostInitProperties()
```

AST с фрагментами · строки 83–142

```
85 Вызывает Super::PostInitProperties()
89 Перебор — for (FDMXAttribute& Attribute : Attributes)
91   Вызывает Attribute.CleanupKeywords()
95 Если (FParse::Bool(FCommandLine::Get(), TEXT("DEFAULTSENDDMXENABLED="), bDefaultSendDMXEnabled))
97   Вызывает UE_LOGF(LogDMXProtocol, Log, "Overridden Default Send DMX Enabled from command line, set to %ls.", bDefaultSendDMXEnabled ? TEXT("True") : TEXT("False"))
99 Вызывает OverrideSendDMXEnabled(bDefaultSendDMXEnabled)
101 Если (FParse::Bool(FCommandLine::Get(), TEXT("DEFAULTRECEIVEDMXENABLED="), bDefaultReceiveDMXEnabled))
103   Вызывает UE_LOGF(LogDMXProtocol, Log, "Overridden Default Receive DMX Enabled from command line, set to %ls.", bDefaultReceiveDMXEnabled ? TEXT("True") : TEXT("False"))
105 Вызывает OverrideReceiveDMXEnabled(bDefaultReceiveDMXEnabled)
108 Объявляет — const int32 CustomVersion = GetLinkerCustomVersion(FDMXProtocolObjectVersion::GUID);
109 Если (CustomVersion < FDMXProtocolObjectVersion::OutputPortSupportsManyUnicastAddresses)
111   Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
112   Объявляет — TSharedPtr<FInternetAddr> InternetAddr = SocketSubsystem->CreateInternetAddr();
114   Перебор — for (FDMXOutputPortConfig& OutputPortConfig : OutputPortConfigs)
116     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FString DestinationAddress = OutputPortConfig.GetDestinationAddress();
118     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS bool bIsValidIP = false;
121     Вызывает InternetAddr->SetIp(*DestinationAddress, bIsValidIP)
122     Если (bIsValidIP)
124       Объявляет — FDMXOutputPortConfigParams NewPortParams = FDMXOutputPortConfigParams(OutputPortConfig);
125       Записывает в NewPortParams.DestinationAddresses значение { DestinationAddress }
127       Записывает в OutputPortConfig значение FDMXOutputPortConfig(OutputPortConfig.GetPortGuid(), NewPortParams)
133 Перебор — for (FDMXInputPortConfig& InputPortConfig : InputPortConfigs)
135   Вызывает InputPortConfig.Upgrade()
138 Перебор — for (FDMXOutputPortConfig& OutputPortConfig : OutputPortConfigs)
140   Вызывает OutputPortConfig.Upgrade()
```

<a id="sym-873508"></a>

## UDMXProtocolSettings::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolSettings.cpp, строка 145 · function

```
void UDMXProtocolSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 145–165

```
147 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
149 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
151 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXProtocolSettings, bDefaultReceiveDMXEnabled))
153   Записывает в bOverrideReceiveDMXEnabled значение bDefaultReceiveDMXEnabled
154   Вызывает UDMXProtocolBlueprintLibrary::SetReceiveDMXEnabled(bDefaultReceiveDMXEnabled)
156 Иначе
156   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXProtocolSettings, bDefaultSendDMXEnabled))
158     Записывает в bOverrideSendDMXEnabled значение bDefaultSendDMXEnabled
159     Вызывает UDMXProtocolBlueprintLibrary::SetSendDMXEnabled(bDefaultSendDMXEnabled)
161   Иначе
161     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXProtocolSettings, bAllFixturePatchesReceiveDMXInEditor))
163       Вызывает OnAllFixturePatchesReceiveDMXInEditorEnabled.Broadcast(bAllFixturePatchesReceiveDMXInEditor)
```

<a id="sym-873509"></a>

## UDMXProtocolSettings::PostEditChangeChainProperty

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolSettings.cpp, строка 169 · function

```
void UDMXProtocolSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

AST · строки 169–258

```
171 Объявляет — const FName PropertyName = PropertyChangedChainEvent.GetPropertyName();
172 Объявляет — const FProperty* Property = PropertyChangedChainEvent.Property;
173 Объявляет — const UScriptStruct* InputPortConfigStruct = FDMXInputPortConfig::StaticStruct();
174 Объявляет — const UScriptStruct* OutputPortConfigStruct = FDMXOutputPortConfig::StaticStruct();
175 Объявляет — const UStruct* PropertyOwnerStruct = Property ? Property->GetOwnerStruct() : nullptr;
177 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXProtocolSettings, SendingRefreshRate))
179   Вызывает OnSendingRefresRateChanged.Broadcast()
181 Иначе
181   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXProtocolSettings, FixtureCategories))
183     Если (FixtureCategories.Num() == 0)
185       Вызывает FixtureCategories.Add(TEXT("Other"))
188     Вызывает OnDefaultFixtureCategoriesChanged.Broadcast()
190   Иначе
190     Если ( PropertyName == GET_MEMBER_NAME_CHECKED(UDMXProtocolSettings, Attributes) || PropertyName == GET_MEMBER_NAME_CHECKED(FDMXAttribute, Name) || PropertyName == GET_MEMBER_NAME_CHECKED(FDMXAttribute, Keywords))
195       Если (Attributes.Num() == 0)
197         Вызывает Attributes.Add({ NAME_None, TEXT("") })
200       Перебор — for (FDMXAttribute& Attribute : Attributes)
202         Вызывает Attribute.CleanupKeywords()
205       Вызывает OnDefaultAttributesChanged.Broadcast()
207     Иначе
207       Если ( PropertyName == FDMXOutputPortConfig::GetDestinationAddressesPropertyNameChecked() || PropertyName == GET_MEMBER_NAME_CHECKED(FDMXOutputPortDestinationAddress, DestinationAddressString))
211         Вызывает FDMXPortManager::Get().UpdateFromProtocolSettings()
213       Иначе
213         Если ( PropertyName == GET_MEMBER_NAME_CHECKED(UDMXProtocolSettings, InputPortConfigs) || PropertyName == GET_MEMBER_NAME_CHECKED(UDMXProtocolSettings, OutputPortConfigs) || (InputPortConfigStruct && InputPortConfigStruct == PropertyOwnerStruct) || (OutputPortConfigStruct && OutputPortConfigStruct == PropertyOwnerStruct))
220           Если (PropertyChangedChainEvent.ChangeType == EPropertyChangeType::Duplicate)
222             Объявляет — int32 ChangedIndex = PropertyChangedChainEvent.GetArrayIndex(PropertyName.ToString());
223             Если (ensureAlways(ChangedIndex != INDEX_NONE))
225               Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXProtocolSettings, InputPortConfigs))
227                 Объявляет — const int32 IndexOfDuplicate = InputPortConfigs.FindLastByPredicate([this, ChangedIndex](const FDMXInputPortConfig& InputPortConfig) { return InputPortConfigs[ChangedIndex].GetPortGuid() == InputPortConfig.GetPortGuid(); });
231                 Если (ensureAlways(IndexOfDuplicate != ChangedIndex))
233                   Записывает в InputPortConfigs[IndexOfDuplicate] значение FDMXInputPortConfig(FGuid::NewGuid(), InputPortConfigs[ChangedIndex])
236               Иначе
236                 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXProtocolSettings, OutputPortConfigs))
238                   Объявляет — const int32 IndexOfDuplicate = OutputPortConfigs.FindLastByPredicate([this, ChangedIndex](const FDMXOutputPortConfig& OutputPortConfig) { return OutputPortConfigs[ChangedIndex].GetPortGuid() == OutputPortConfig.GetPortGuid(); });
242                   Если (ensureAlways(IndexOfDuplicate != ChangedIndex))
244                     Записывает в OutputPortConfigs[IndexOfDuplicate] значение FDMXOutputPortConfig(FGuid::NewGuid(), OutputPortConfigs[ChangedIndex])
250           Если (PropertyChangedChainEvent.ChangeType != EPropertyChangeType::Interactive)
252             Объявляет — constexpr bool bForceUpdateRegistrationWithProtocol = true;
253             Вызывает FDMXPortManager::Get().UpdateFromProtocolSettings(bForceUpdateRegistrationWithProtocol)
257 Вызывает Super::PostEditChangeChainProperty(PropertyChangedChainEvent)
```

<a id="sym-873510"></a>

## UDMXProtocolSettings::PostEditChangeChainProperty::__anona3a04fa60102

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolSettings.cpp, строка 227 · function

```
UDMXProtocolSettings::PostEditChangeChainProperty::__anona3a04fa60102(const FDMXInputPortConfig& InputPortConfig)
```

Лямбда AST · строки 227–229

```
227 Захват лямбды — [this, ChangedIndex]
228 Возвращает InputPortConfigs[ChangedIndex].GetPortGuid() == InputPortConfig.GetPortGuid()
```

<a id="sym-873511"></a>

## UDMXProtocolSettings::PostEditChangeChainProperty::__anona3a04fa60202

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolSettings.cpp, строка 238 · function

```
UDMXProtocolSettings::PostEditChangeChainProperty::__anona3a04fa60202(const FDMXOutputPortConfig& OutputPortConfig)
```

Лямбда AST · строки 238–240

```
238 Захват лямбды — [this, ChangedIndex]
239 Возвращает OutputPortConfigs[ChangedIndex].GetPortGuid() == OutputPortConfig.GetPortGuid()
```

<a id="sym-873512"></a>

## UDMXProtocolSettings::OverrideSendDMXEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolSettings.cpp, строка 261 · function

```
void UDMXProtocolSettings::OverrideSendDMXEnabled(bool bEnabled)
```

AST с фрагментами · строки 261–271

```
263 Записывает в bOverrideSendDMXEnabled значение bEnabled
265 Вызывает OnSetSendDMXEnabledDelegate.Broadcast(bEnabled)
268 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OnSetSendDMXEnabled.Broadcast(bEnabled);
270 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-873513"></a>

## UDMXProtocolSettings::OverrideReceiveDMXEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolSettings.cpp, строка 273 · function

```
void UDMXProtocolSettings::OverrideReceiveDMXEnabled(bool bEnabled)
```

AST с фрагментами · строки 273–283

```
275 Записывает в bOverrideReceiveDMXEnabled значение bEnabled
277 Вызывает OnSetReceiveDMXEnabledDelegate.Broadcast(bEnabled)
280 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OnSetReceiveDMXEnabled.Broadcast(bEnabled);
282 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-873514"></a>

## UDMXProtocolSettings::GetUniqueInputPortName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolSettings.cpp, строка 285 · function

```
FString UDMXProtocolSettings::GetUniqueInputPortName() const
```

AST · строки 285–307

```
287 Объявляет — const FString AutoNamePrefix = "InputPort";
288 Объявляет — int32 HighestPortNumber = 0;
290 Перебор — for (const FDMXInputPortConfig& InputPortConfig : InputPortConfigs)
292   Объявляет — const FString& PortName = InputPortConfig.GetPortName();
293   Если (PortName.StartsWith(AutoNamePrefix))
295     Объявляет — int32 PortNameNumericSuffix = 0;
296     Если (LexTryParseString<int32>(PortNameNumericSuffix, *PortName.RightChop(AutoNamePrefix.Len())))
298       Если (PortNameNumericSuffix > HighestPortNumber)
300         Записывает в HighestPortNumber значение PortNameNumericSuffix
306 Возвращает AutoNamePrefix + FString::FromInt(HighestPortNumber + 1)
```

<a id="sym-873515"></a>

## UDMXProtocolSettings::GetUniqueOutputPortName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolSettings.cpp, строка 309 · function

```
FString UDMXProtocolSettings::GetUniqueOutputPortName() const
```

AST · строки 309–331

```
311 Объявляет — const FString AutoNamePrefix = "OutputPort";
312 Объявляет — int32 HighestPortNumber = 0;
314 Перебор — for (const FDMXOutputPortConfig& OutputPortConfig : OutputPortConfigs)
316   Объявляет — const FString& PortName = OutputPortConfig.GetPortName();
317   Если (PortName.StartsWith(AutoNamePrefix))
319     Объявляет — int32 PortNameNumericSuffix = 0;
320     Если (LexTryParseString<int32>(PortNameNumericSuffix, *PortName.RightChop(AutoNamePrefix.Len())))
322       Если (PortNameNumericSuffix > HighestPortNumber)
324         Записывает в HighestPortNumber значение PortNameNumericSuffix
330 Возвращает AutoNamePrefix + FString::FromInt(HighestPortNumber + 1)
```

<a id="sym-873516"></a>

## FDMXProtocolName::FDMXProtocolName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolTypes.cpp, строка 14 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FDMXProtocolName::FDMXProtocolName(IDMXProtocolPtr InProtocol)
```

AST · строки 14–20

```
16 Если (InProtocol.IsValid())
18   Записывает в Name значение InProtocol->GetProtocolName()
```

<a id="sym-873517"></a>

## FDMXProtocolName::FDMXProtocolName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolTypes.cpp, строка 22 · function

```
FDMXProtocolName::FDMXProtocolName(const FName & InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–25

```
24 Записывает в Name значение InName
```

<a id="sym-873518"></a>

## FDMXProtocolName::FDMXProtocolName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolTypes.cpp, строка 27 · function

```
FDMXProtocolName::FDMXProtocolName()
```

AST · строки 27–40

```
32 Объявляет — const IModuleInterface* DMXProtocolModule = FModuleManager::Get().GetModule("DMXProtocol");
33 Если (DMXProtocolModule != nullptr)
35   Записывает в Name значение IDMXProtocol::GetFirstProtocolName()
36   Завершает вызов без значения
39 Записывает в Name значение NAME_None
```

<a id="sym-873519"></a>

## FDMXProtocolName::GetProtocol

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolTypes.cpp, строка 42 · function

```
IDMXProtocolPtr FDMXProtocolName::GetProtocol() const
```

AST · строки 42–49

```
44 Если (Name.IsNone())
46   Возвращает nullptr
48 Возвращает IDMXProtocol::Get(Name)
```

<a id="sym-873520"></a>

## FDMXProtocolName::GetPossibleValues

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolTypes.cpp, строка 51 · function

```
TArray<FName> FDMXProtocolName::GetPossibleValues()
```

Возвращает результат IDMXProtocol::GetProtocolNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–55

```
54 Возвращает IDMXProtocol::GetProtocolNames()
```

<a id="sym-873521"></a>

## FDMXFixtureCategory::GetFirstValue

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolTypes.cpp, строка 62 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FName FDMXFixtureCategory::GetFirstValue()
```

AST · строки 62–72

```
64 Объявляет — const TSet<FName>& FixtureCategories = GetDefault<UDMXProtocolSettings>()->FixtureCategories;
66 Если (const FName* FixtureCategory = FixtureCategories.FindArbitraryElement())
68   Возвращает *FixtureCategory
71 Возвращает FName()
```

<a id="sym-873522"></a>

## FDMXFixtureCategory::GetPredefinedValues

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolTypes.cpp, строка 74 · function

```
TArray<FName> FDMXFixtureCategory::GetPredefinedValues()
```

AST · строки 74–82

```
76 Объявляет — const UDMXProtocolSettings* ProtocolSettings = GetDefault<UDMXProtocolSettings>();
77 Если (ProtocolSettings)
79   Возвращает ProtocolSettings->FixtureCategories.Array()
81 Возвращает TArray<FName>()
```

<a id="sym-873523"></a>

## FDMXFixtureCategory::GetPossibleValues

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolTypes.cpp, строка 84 · function

```
TArray<FName> FDMXFixtureCategory::GetPossibleValues()
```

Возвращает результат GetPredefinedValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–88

```
87 Возвращает GetPredefinedValues()
```

<a id="sym-873524"></a>

## FDMXFixtureCategory::FDMXFixtureCategory

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolTypes.cpp, строка 90 · function

```
FDMXFixtureCategory::FDMXFixtureCategory()
```

AST · строки 90–93

```
92 Записывает в Name значение GetFirstValue()
```

<a id="sym-873525"></a>

## FDMXFixtureCategory::FDMXFixtureCategory

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolTypes.cpp, строка 95 · function

```
FDMXFixtureCategory::FDMXFixtureCategory(const FName & InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–98

```
97 Записывает в Name значение InName
```

<a id="sym-873526"></a>

## UDMXNameContainersConversions::Conv_DMXProtocolNameToString

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolTypes.cpp, строка 100 · function

```
FString UDMXNameContainersConversions::Conv_DMXProtocolNameToString(const FDMXProtocolName & InProtocolName)
```

Возвращает результат InProtocolName.Name.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает InProtocolName.Name.ToString()
```

<a id="sym-873527"></a>

## UDMXNameContainersConversions::Conv_DMXProtocolNameToName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolTypes.cpp, строка 105 · function

```
FName UDMXNameContainersConversions::Conv_DMXProtocolNameToName(const FDMXProtocolName & InProtocolName)
```

AST · строки 105–108

```
107 Возвращает InProtocolName.Name
```

<a id="sym-873528"></a>

## UDMXNameContainersConversions::Conv_DMXFixtureCategoryToString

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolTypes.cpp, строка 110 · function

```
FString UDMXNameContainersConversions::Conv_DMXFixtureCategoryToString(const FDMXFixtureCategory & InFixtureCategory)
```

Возвращает результат InFixtureCategory.Name.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает InFixtureCategory.Name.ToString()
```

<a id="sym-873529"></a>

## UDMXNameContainersConversions::Conv_DMXFixtureCategoryToName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolTypes.cpp, строка 115 · function

```
FName UDMXNameContainersConversions::Conv_DMXFixtureCategoryToName(const FDMXFixtureCategory & InFixtureCategory)
```

AST · строки 115–118

```
117 Возвращает InFixtureCategory.Name
```

<a id="sym-873530"></a>

## FDMXProtocolUtils::GetLocalNetworkInterfaceCardIPs

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolUtils.cpp, строка 11 · function

```
TArray<TSharedPtr<FString>> FDMXProtocolUtils::GetLocalNetworkInterfaceCardIPs()
```

AST · строки 11–33

```
13 Объявляет — TArray<TSharedPtr<FString>> LocalNetworkInterfaceCardIPs;
16 Объявляет — const FString DefaultRouteLocalAdapterAddress = TEXT("0.0.0.0");
17 Вызывает LocalNetworkInterfaceCardIPs.Add(MakeShared<FString>(DefaultRouteLocalAdapterAddress))
20 Объявляет — const FString LocalHostIpAddress = TEXT("127.0.0.1");
21 Вызывает LocalNetworkInterfaceCardIPs.Add(MakeShared<FString>(LocalHostIpAddress))
23 Объявляет — TArray<TSharedPtr<FInternetAddr>> Addresses;
24 Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLocalAdapterAddresses(Addresses)
25 Объявляет — bool bFoundLocalHost = false;
26 Перебор — for (TSharedPtr<FInternetAddr> Address : Addresses)
29   Вызывает LocalNetworkInterfaceCardIPs.AddUnique(MakeShared<FString>(Address->ToString(false)))
32 Возвращает LocalNetworkInterfaceCardIPs
```

<a id="sym-873531"></a>

## FDMXProtocolUtils::CreateInternetAddr

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolUtils.cpp, строка 35 · function

```
TSharedPtr<FInternetAddr> FDMXProtocolUtils::CreateInternetAddr(const FString & IPAddress,int32 Port)
```

AST · строки 35–54

```
37 Если (IPAddress.IsEmpty())
39   Возвращает nullptr
42 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
43 Объявляет — TSharedPtr<FInternetAddr> InternetAddr = SocketSubsystem->CreateInternetAddr();
45 Объявляет — bool bIsValidIP = false;
46 Вызывает InternetAddr->SetIp(*IPAddress, bIsValidIP)
47 Если (!bIsValidIP)
49   Возвращает nullptr
52 Вызывает InternetAddr->SetPort(Port)
53 Возвращает InternetAddr
```

<a id="sym-873532"></a>

## FDMXProtocolUtils::FindLocalNetworkInterfaceCardIPAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolUtils.cpp, строка 56 · function

```
bool FDMXProtocolUtils::FindLocalNetworkInterfaceCardIPAddress(const FString & InIPAddressWithWildcards,FString & OutLocalNetworkInterfaceCardIPAddress)
```

AST · строки 56–92

```
58 Объявляет — TArray<FString> SearchStrings;
59 Объявляет — constexpr bool bCullEmpty = true;
60 Вызывает InIPAddressWithWildcards.ParseIntoArray(SearchStrings, TEXT("."), bCullEmpty)
62 Объявляет — const TArray<TSharedPtr<FString>> LocalNetworkInterfaceCardIPs = FDMXProtocolUtils::GetLocalNetworkInterfaceCardIPs();
64 Объявляет — FString NewIPAddress;
65 Перебор — for (const TSharedPtr<FString>& NetworkInterfaceCardIP : LocalNetworkInterfaceCardIPs)
67   Объявляет — TArray<FString> NetworkInterfaceCardIPSubstrings;
68   Вызывает NetworkInterfaceCardIP->ParseIntoArray(NetworkInterfaceCardIPSubstrings, TEXT("."))
71   Объявляет — bool bMatchesSearchStrings = true;
72   Цикл — for (int32 SubstringIndex = 0; SubstringIndex < NetworkInterfaceCardIPSubstrings.Num(); SubstringIndex++)
74     Если (SearchStrings.IsValidIndex(SubstringIndex))
76       Если (!NetworkInterfaceCardIPSubstrings[SubstringIndex].MatchesWildcard(SearchStrings[SubstringIndex]))
78         Записывает в bMatchesSearchStrings значение false
79         Выходит из ближайшего цикла или switch — break;
84   Если (bMatchesSearchStrings)
86     Записывает в OutLocalNetworkInterfaceCardIPAddress значение *NetworkInterfaceCardIP
87     Возвращает true
91 Возвращает false
```

<a id="sym-873533"></a>

## FDMXProtocolUtils::GenerateUniqueNameFromExisting

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolUtils.cpp, строка 94 · function

```
FString FDMXProtocolUtils::GenerateUniqueNameFromExisting(const TSet<FString> & InExistingNames,const FString & InBaseName)
```

AST · строки 94–134

```
96 Если (!InBaseName.IsEmpty() && !InExistingNames.Contains(InBaseName))
98   Возвращает InBaseName
101 Объявляет — FString FinalName;
102 Объявляет — FString BaseName;
104 Объявляет — int32 Index = 0;
105 Если (InBaseName.IsEmpty())
107   Записывает в BaseName значение TEXT("Default")
109 Иначе
112   Вызывает FDMXProtocolUtils::GetNameAndIndexFromString(InBaseName, BaseName, Index)
115 Объявляет — int32 Count = (Index == 0) ? 1 : Index;
116 Записывает в FinalName значение BaseName
118 Тело цикла — do
121   Объявляет — int32 CountLength = Count > 0 ? (int32)FGenericPlatformMath::LogX(10.0f, Count) + 2 : 2;
124   Если (CountLength + BaseName.Len() >= NAME_SIZE)
126     Записывает в BaseName значение BaseName.Left(NAME_SIZE - CountLength - 1)
129   Записывает в FinalName значение FString::Printf(TEXT("%s_%d"), *BaseName, Count)
130   Операция — ++Count
118 Условие продолжения — (InExistingNames.Contains(FinalName))
133 Возвращает FinalName
```

<a id="sym-873534"></a>

## FDMXProtocolUtils::GetNameAndIndexFromString

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/DMXProtocolUtils.cpp, строка 136 · function

```
bool FDMXProtocolUtils::GetNameAndIndexFromString(const FString & InString,FString & OutName,int32 & OutIndex)
```

AST · строки 136–177

```
138 Записывает в OutName значение InString.TrimEnd()
141 Объявляет — int32 DigitIndex = OutName.Len();
142 Цикл с условием — while (DigitIndex > 0 && OutName[DigitIndex - 1] >= '0' && OutName[DigitIndex - 1] <= '9')
144   Операция — --DigitIndex
147 Объявляет — bool bHadIndex = false;
148 Если (DigitIndex < OutName.Len() && DigitIndex > -1)
150   Записывает в OutIndex значение FCString::Atoi(*OutName.RightChop(DigitIndex))
151   Вызывает OutName.LeftInline(DigitIndex)
152   Записывает в bHadIndex значение true
154 Иначе
156   Записывает в OutIndex значение 0
160 Записывает в OutName значение OutName.TrimEnd()
161 Записывает в DigitIndex значение OutName.Len()
163 Цикл с условием — while (DigitIndex > 0 && (OutName[DigitIndex - 1] == '_' || OutName[DigitIndex - 1] == '.' || OutName[DigitIndex - 1] == '-'))
168   Операция — --DigitIndex
171 Если (DigitIndex < OutName.Len() && DigitIndex > -1)
173   Вызывает OutName.LeftInline(DigitIndex)
176 Возвращает bHadIndex
```

<a id="sym-873535"></a>

## UE::DMX::FDMXMonitoredOutboundDMXData::ConflictsWith

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXConflictMonitor.cpp, строка 17 · function

```
bool UE::DMX::FDMXMonitoredOutboundDMXData::ConflictsWith(const FDMXMonitoredOutboundDMXData & Other) const
```

AST · строки 17–56

```
19 Если (&Other == this || Other.LocalUniverseID != LocalUniverseID)
22   Возвращает false
26 Объявляет — const TSharedPtr<FDMXOutputPort> PinnedOutputPort = OutputPort.Pin();
27 Объявляет — const TSharedPtr<FDMXOutputPort> OtherPinnedOutputPort = OutputPort.Pin();
28 Если (!PinnedOutputPort.IsValid() || !OtherPinnedOutputPort.IsValid())
30   Возвращает false
32 Объявляет — const bool bSameProtocol = PinnedOutputPort->GetProtocol() == OtherPinnedOutputPort->GetProtocol();
33 Если (!bSameProtocol)
35   Возвращает false
38 Объявляет — const bool bSameDeviceAddress = PinnedOutputPort->GetDeviceAddress() == OtherPinnedOutputPort->GetDeviceAddress();
39 Объявляет — const TArray<FString> DestinationAddresses = PinnedOutputPort->GetDestinationAddresses();
40 Объявляет — const bool bSameDestination = Algo::FindByPredicate(OtherPinnedOutputPort->GetDestinationAddresses(), [&DestinationAddresses](const FString& OtherDestinationAddress) { return DestinationAddresses.Contains(OtherDestinationAddress); }) != nullptr;
45 Если (!bSameDeviceAddress && !bSameDestination)
47   Возвращает false
50 Объявляет — const bool bConflictingChannels = Algo::FindByPredicate(ChannelToValueMap, [Other](const TTuple<int32, uint8> ChannelToValuePair) { return Other.ChannelToValueMap.Contains(ChannelToValuePair.Key); }) != nullptr;
55 Возвращает bConflictingChannels
```

<a id="sym-873536"></a>

## UE::DMX::FDMXMonitoredOutboundDMXData::ConflictsWith::__anon8dcfd9040102

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXConflictMonitor.cpp, строка 41 · function

```
UE::DMX::FDMXMonitoredOutboundDMXData::ConflictsWith::__anon8dcfd9040102(const FString& OtherDestinationAddress)
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — [&DestinationAddresses]
42 Возвращает DestinationAddresses.Contains(OtherDestinationAddress)
```

<a id="sym-873537"></a>

## UE::DMX::FDMXMonitoredOutboundDMXData::ConflictsWith::__anon8dcfd9040202

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXConflictMonitor.cpp, строка 51 · function

```
UE::DMX::FDMXMonitoredOutboundDMXData::ConflictsWith::__anon8dcfd9040202(const TTuple<int32, uint8> ChannelToValuePair)
```

Лямбда AST · строки 51–53

```
50 Захват лямбды — [Other]
52 Возвращает Other.ChannelToValueMap.Contains(ChannelToValuePair.Key)
```

<a id="sym-873538"></a>

## UE::DMX::FDMXConflictMonitorUserSession::~FDMXConflictMonitorUserSession

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXConflictMonitor.cpp, строка 58 · function

```
UE::DMX::FDMXConflictMonitorUserSession::~FDMXConflictMonitorUserSession()
```

Передаёт управление FDMXConflictMonitor::RemoveUser с аргументами UserName. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает FDMXConflictMonitor::RemoveUser(UserName)
```

<a id="sym-873539"></a>

## UE::DMX::FDMXConflictMonitorUserSession::FDMXConflictMonitorUserSession

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXConflictMonitor.cpp, строка 63 · function

```
UE::DMX::FDMXConflictMonitorUserSession::FDMXConflictMonitorUserSession(FName InUserName)
```

AST · строки 63–65

```
64 Инициализирует — : UserName(InUserName)
65 Пустое тело функции.
```

<a id="sym-873540"></a>

## UE::DMX::FDMXConflictMonitor::~FDMXConflictMonitor

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXConflictMonitor.cpp, строка 70 · function

```
UE::DMX::FDMXConflictMonitor::~FDMXConflictMonitor()
```

AST · строки 70–73

```
72 Вызывает ensureMsgf(UserNames.IsEmpty(), TEXT("Not all user objects left the monitor before it was shut down."))
```

<a id="sym-873541"></a>

## UE::DMX::FDMXConflictMonitor::Join

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXConflictMonitor.cpp, строка 75 · function

```
TSharedRef<FDMXConflictMonitorUserSession> UE::DMX::FDMXConflictMonitor::Join(const FName & UserName)
```

AST · строки 75–82

```
77 Если (UserNames.IsEmpty())
79   Записывает в Instance значение MakeShared<FDMXConflictMonitor>()
81 Возвращает MakeShared<FDMXConflictMonitorUserSession>(UserName)
```

<a id="sym-873542"></a>

## UE::DMX::FDMXConflictMonitor::IsEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXConflictMonitor.cpp, строка 84 · function

```
bool UE::DMX::FDMXConflictMonitor::IsEnabled()
```

Возвращает результат Instance.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает Instance.IsValid()
```

<a id="sym-873543"></a>

## UE::DMX::FDMXConflictMonitor::Get

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXConflictMonitor.cpp, строка 89 · function

```
FDMXConflictMonitor * UE::DMX::FDMXConflictMonitor::Get()
```

Возвращает результат Instance.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает Instance.Get()
```

<a id="sym-873544"></a>

## UE::DMX::FDMXConflictMonitor::GetOutboundConflictsSynchronous

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXConflictMonitor.cpp, строка 94 · function

```
TMap<FName,TArray<TSharedRef<FDMXMonitoredOutboundDMXData>>> UE::DMX::FDMXConflictMonitor::GetOutboundConflictsSynchronous() const
```

AST · строки 94–98

```
96 Объявляет — const FScopeLock Lock(&MutexAccessConflicts);
97 Возвращает Conflicts
```

<a id="sym-873545"></a>

## UE::DMX::FDMXConflictMonitor::TraceUser

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXConflictMonitor.cpp, строка 100 · function

```
void UE::DMX::FDMXConflictMonitor::TraceUser(const FMinimalName & User)
```

Передаёт управление TraceStack.Add с аргументами User. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает TraceStack.Add(User)
```

<a id="sym-873546"></a>

## UE::DMX::FDMXConflictMonitor::PopTrace

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXConflictMonitor.cpp, строка 105 · function

```
void UE::DMX::FDMXConflictMonitor::PopTrace(const FMinimalName & User)
```

AST · строки 105–110

```
107 Вызывает checkf(User == TraceStack.Last(), TEXT("Detected nested trace, parent is runing out of scope before child. Only nested scopes are supported."))
109 Вызывает TraceStack.Pop()
```

<a id="sym-873547"></a>

## UE::DMX::FDMXConflictMonitor::MonitorOutboundDMX

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXConflictMonitor.cpp, строка 112 · function

```
void UE::DMX::FDMXConflictMonitor::MonitorOutboundDMX(const TSharedRef<FDMXOutputPort> & InOutputPort,int32 InLocalUniverseID,const TMap<int32,uint8> & InChannelToValueMap)
```

AST с фрагментами · строки 112–179

```
114 Вызывает SCOPE_CYCLE_COUNTER(STAT_DMXConflictMonitor)
116 Вызывает check(IsInGameThread())
117 Объявляет — const double StartTime = FPlatformTime::Seconds();
120 Если (FrameNumber != GFrameNumber)
122   Объявляет — UE::Tasks::TTask<void> Task;
125   Если (!Task.IsValid() || Task.IsCompleted())
127     Записывает в Task значение UE::Tasks::Launch(TEXT("FDMXConflictMonitor::MonitorOutboundDMXGameThread"), [DataTaskThread = MonitoredOutboundData, SharedThis = AsShared(), this] { TMap<FName, TArray<TSharedRef<FDMXMonitoredOutboundDMXData>>> ConflictsTaskThread; for (const TSharedRef<FDMXMonitoredOutboundDMXData>& Data : DataTaskThread) { const TSharedRef<FDMXMonitoredOutboundDMXData>* ConflictPtr = Algo::FindByPredicate(DataTaskThread, [Data, &DataTaskThread](const TSharedRef<FDMXMonitoredOutboundDMXData>& Other) { // Avoid self, and duplicates where { snapshot, other } == { other, snapshot } const bool bSelfOrDuplicate = Data->Trace.Compare(Other->Trace) >= 0; return !bSelfOrDuplicate && Other->ConflictsWith(*Data); }); if (ConflictPtr) { TArray<TSharedRef<FDMXMonitoredOutboundDMXData>>& ConflictsWithData = ConflictsTaskThread.FindOrAdd(Data->Trace, TArray<TSharedRef<FDMXMonitoredOutboundDMXData>>({ Data })); ConflictsWithData.Add(*ConflictPtr); } } // Copy to game thread const FScopeLock Lock(&MutexAccessConflicts); Conflicts = ConflictsTaskThread; }, UE::Tasks::ETaskPriority::BackgroundLow )
158   Вызывает MonitoredOutboundData.Reset()
161 Если (!TraceStack.IsEmpty())
163   Объявляет — FString CombinedTrace;
164   Перебор — for (const FMinimalName& Trace : TraceStack)
166     Обновляет CombinedTrace операцией += с FName(Trace).ToString()
167     Если (&Trace != &TraceStack.Last())
169       Обновляет CombinedTrace операцией += с TEXT(",")
172   Вызывает MonitoredOutboundData.Add(MakeShared<FDMXMonitoredOutboundDMXData>(InOutputPort, InLocalUniverseID, InChannelToValueMap, *CombinedTrace))
175 Записывает в FrameNumber значение GFrameNumber
177 Объявляет — const double EndTime = FPlatformTime::Seconds();
178 Записывает в TimeGameThread значение (EndTime - StartTime) * 1000.0
```

<a id="sym-873548"></a>

## UE::DMX::FDMXConflictMonitor::MonitorOutboundDMX::__anon8dcfd9040302

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXConflictMonitor.cpp, строка 128 · function

```
UE::DMX::FDMXConflictMonitor::MonitorOutboundDMX::__anon8dcfd9040302
```

Лямбда AST · строки 128–153

```
127 Захват лямбды — [DataTaskThread = MonitoredOutboundData, SharedThis = AsShared(), this]
129 Объявляет — TMap<FName, TArray<TSharedRef<FDMXMonitoredOutboundDMXData>>> ConflictsTaskThread;
131 Перебор — for (const TSharedRef<FDMXMonitoredOutboundDMXData>& Data : DataTaskThread)
133   Объявляет — const TSharedRef<FDMXMonitoredOutboundDMXData>* ConflictPtr = Algo::FindByPredicate(DataTaskThread, [Data, &DataTaskThread](const TSharedRef<FDMXMonitoredOutboundDMXData>& Other) { // Avoid self, and duplicates where { snapshot, other } == { other, snapshot } const bool bSelfOrDuplicate = Data->Trace.Compare(Other->Trace) >= 0; return !bSelfOrDuplicate && Other->ConflictsWith(*Data); });
142   Если (ConflictPtr)
144     Объявляет — TArray<TSharedRef<FDMXMonitoredOutboundDMXData>>& ConflictsWithData = ConflictsTaskThread.FindOrAdd(Data->Trace, TArray<TSharedRef<FDMXMonitoredOutboundDMXData>>({ Data }));
146     Вызывает ConflictsWithData.Add(*ConflictPtr)
151 Объявляет — const FScopeLock Lock(&MutexAccessConflicts);
152 Записывает в Conflicts значение ConflictsTaskThread
```

<a id="sym-873549"></a>

## UE::DMX::FDMXConflictMonitor::MonitorOutboundDMX::__anon8dcfd9040302::__anon8dcfd9040402

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXConflictMonitor.cpp, строка 134 · function

```
UE::DMX::FDMXConflictMonitor::MonitorOutboundDMX::__anon8dcfd9040302::__anon8dcfd9040402(const TSharedRef<FDMXMonitoredOutboundDMXData>& Other)
```

Лямбда AST · строки 134–140

```
133 Захват лямбды — [Data, &DataTaskThread]
136 Объявляет — const bool bSelfOrDuplicate = Data->Trace.Compare(Other->Trace) >= 0;
137 Возвращает !bSelfOrDuplicate && Other->ConflictsWith(*Data)
```

<a id="sym-873550"></a>

## UE::DMX::FDMXConflictMonitor::RemoveUser

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXConflictMonitor.cpp, строка 181 · function

```
void UE::DMX::FDMXConflictMonitor::RemoveUser(const FName & UserName)
```

AST · строки 181–190

```
183 Вызывает UserNames.Remove(UserName)
184 Если (UserNames.IsEmpty() && ensureMsgf(Instance.IsValid(), TEXT("Unexpected tried to remove a user from conflict monitor, but the conflict monitor instance is invalid.")))
187   Вызывает Instance->MonitoredOutboundData.Reset()
188   Вызывает Instance.Reset()
```

<a id="sym-873551"></a>

## UE::DMX::DMXInputPort::Private::ConsoleCommands::LogInputPortConfiguration

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 38 · function

```
void UE::DMX::DMXInputPort::Private::ConsoleCommands::LogInputPortConfiguration(const FDMXInputPortSharedPtr InputPort)
```

AST · строки 38–61

```
40 Если (InputPort.IsValid())
42   Вызывает UE_LOGF(LogDMXProtocol, Log, "================================================")
43   Вызывает UE_LOGF(LogDMXProtocol, Log, "Configuration of Input Port '%ls':", *InputPort->GetPortName())
44   Вызывает UE_LOGF(LogDMXProtocol, Log, " ")
46   Вызывает UE_LOGF(LogDMXProtocol, Log, "Port Name: %ls", *InputPort->GetPortName())
48   Объявляет — FDMXInputPortConfig PortConfig = InputPort->MakeInputPortConfig();
49   Вызывает UE_LOGF(LogDMXProtocol, Log, "Protocol: %ls", *PortConfig.GetProtocolName().ToString())
50   Вызывает UE_LOGF(LogDMXProtocol, Log, "Communication Type: %i", static_cast<int32>(PortConfig.GetCommunicationType()))
51   Вызывает UE_LOGF(LogDMXProtocol, Log, "Device Address: %ls", *PortConfig.GetDeviceAddress())
53   Вызывает UE_LOGF(LogDMXProtocol, Log, "Local Universe Start: %i", PortConfig.GetLocalUniverseStart())
54   Вызывает UE_LOGF(LogDMXProtocol, Log, "Num Universes: %i", PortConfig.GetNumUniverses())
55   Вызывает UE_LOGF(LogDMXProtocol, Log, "Extern Universe Start: %i", PortConfig.GetExternUniverseStart())
56   Вызывает UE_LOGF(LogDMXProtocol, Log, "Priority Strategy: %i", static_cast<int32>(PortConfig.GetPortPriorityStrategy()))
57   Вызывает UE_LOGF(LogDMXProtocol, Log, "Priority:	%i", PortConfig.GetPriority())
59   Вызывает UE_LOGF(LogDMXProtocol, Log, "================================================")
```

<a id="sym-873552"></a>

## UE::DMX::DMXInputPort::Private::ConsoleCommands::FindInputPortByName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 64 · function

```
const FDMXInputPortSharedPtr UE::DMX::DMXInputPort::Private::ConsoleCommands::FindInputPortByName(const FString & PortName,bool bPrintToLogIfNotFound=true)
```

AST · строки 64–88

```
66 Объявляет — const FDMXInputPortSharedRef* InputPortPtr = FDMXPortManager::Get().GetInputPorts().FindByPredicate([PortName](const FDMXInputPortSharedPtr& InputPort) { return InputPort->GetPortName() == PortName; });
71 Если (InputPortPtr)
73   Возвращает *InputPortPtr
75 Иначе
75   Если (bPrintToLogIfNotFound)
77     Если (PortName.IsEmpty())
79       Вызывает UE_LOGF(LogDMXProtocol, Warning, "No Input Port specified for console command. First argument needs to be a valid Port Name.")
81     Иначе
83       Вызывает UE_LOGF(LogDMXProtocol, Warning, "Could not find Input Port '%ls'. Available Input Ports and their names can be found in in Project settings -> Plugins -> DMX.", *PortName)
87 Возвращает nullptr
```

<a id="sym-873553"></a>

## UE::DMX::DMXInputPort::Private::ConsoleCommands::FindInputPortByName::__anon072404df0102

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 67 · function

```
UE::DMX::DMXInputPort::Private::ConsoleCommands::FindInputPortByName::__anon072404df0102(const FDMXInputPortSharedPtr& InputPort)
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — [PortName]
68 Возвращает InputPort->GetPortName() == PortName
```

<a id="sym-873554"></a>

## UE::DMX::DMXInputPort::Private::ConsoleCommands::VerifyConsoleCommandArguments

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 91 · function

```
bool UE::DMX::DMXInputPort::Private::ConsoleCommands::VerifyConsoleCommandArguments(const FString & ConsoleCommand,int32 MinNumExpectedArgs,const TArray<FString> & Args)
```

AST · строки 91–123

```
93 Объявляет — const FString PortName = Args.Num() > 0 ? Args[0] : FString();
94 Объявляет — const FDMXInputPortSharedPtr InputPort = FindInputPortByName(PortName);
97 Объявляет — const bool bOnlyPortSpecified = Args.Num() == 1;
98 Объявляет — const bool bSecondArgIsQuestionmark = (Args.Num() == 2 && Args[1] == TEXT("?"));
99 Если (InputPort.IsValid() && (bOnlyPortSpecified || bSecondArgIsQuestionmark))
101   Вызывает LogInputPortConfiguration(InputPort)
103   Возвращает false
105 Иначе
105   Если (!InputPort.IsValid())
108     Вызывает UE_LOGF(LogDMXProtocol, Warning, "Console Command %ls failed. Input Port with Name '%ls' does not exist.", *ConsoleCommand, *PortName)
109     Вызывает UE_LOGF(LogDMXProtocol, Warning, "Ports and their Names can be found in Project Settings -> Plugins -> DMX.")
111     Возвращает false
113   Иначе
113     Если (MinNumExpectedArgs > Args.Num())
115       Вызывает UE_LOGF(LogDMXProtocol, Warning, "Console Command %ls failed. Invalid arguments specified.", *ConsoleCommand)
116       Вызывает UE_LOGF(LogDMXProtocol, Warning, "Use '%ls ?' for help. Use '%ls PortName ?' to print the current configuration to logs.", *ConsoleCommand, *ConsoleCommand)
118       Возвращает false
122 Возвращает true
```

<a id="sym-873555"></a>

## UE::DMX::DMXInputPort::Private::ConsoleCommands::__anon072404df0202

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 130 · function

```
UE::DMX::DMXInputPort::Private::ConsoleCommands::__anon072404df0202()
```

Лямбда AST · строки 130–135

```
129 Захват лямбды — []
131 Перебор — for (const FDMXInputPortSharedRef& InputPort : FDMXPortManager::Get().GetInputPorts())
133   Вызывает LogInputPortConfiguration(InputPort)
```

<a id="sym-873556"></a>

## UE::DMX::DMXInputPort::Private::ConsoleCommands::__anon072404df0302

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 143 · function

```
UE::DMX::DMXInputPort::Private::ConsoleCommands::__anon072404df0302(const TArray<FString>& Args)
```

Лямбда AST · строки 143–165

```
142 Захват лямбды — []
144 Объявляет — constexpr int32 MinNumExpectedArgs = 2;
145 Если (!VerifyConsoleCommandArguments(TEXT("DMX.SetInputPortProtocol"), MinNumExpectedArgs, Args))
147   Завершает вызов без значения
150 Объявляет — const FString& PortName = Args[0];
151 Объявляет — const FName ProtocolNameValue = FName(Args[1]);
153 Если (IDMXProtocol::GetProtocolNames().Contains(ProtocolNameValue))
155   Вызывает DMX_OVERRIDE_INPUTPORT_VAR(ProtocolName, PortName, ProtocolNameValue)
157 Иначе
159   Вызывает UE_LOGF(LogDMXProtocol, Warning, "Console command DMX.SetInputPortProtocol failed. Protocol '%ls' does not exist or is not loaded. Available protocols are: ", *ProtocolNameValue.ToString())
160   Перебор — for (const FName& ProtocolName : IDMXProtocol::GetProtocolNames())
162     Вызывает UE_LOGF(LogDMXProtocol, Warning, "%ls", *ProtocolName.ToString())
```

<a id="sym-873557"></a>

## UE::DMX::DMXInputPort::Private::ConsoleCommands::__anon072404df0402

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 173 · function

```
UE::DMX::DMXInputPort::Private::ConsoleCommands::__anon072404df0402(const TArray<FString>& Args)
```

Лямбда AST · строки 173–194

```
172 Захват лямбды — []
174 Объявляет — constexpr int32 MinNumExpectedArgs = 2;
175 Если (!VerifyConsoleCommandArguments(TEXT("DMX.SetInputPortDeviceAddress"), MinNumExpectedArgs, Args))
178   Вызывает UE_LOGF(LogDMXProtocol, Log, "================================================")
179   Вызывает UE_LOGF(LogDMXProtocol, Log, "Logging available Local Network Interface Card IP Addresses:")
180   Объявляет — const TArray<TSharedPtr<FString>> AvailableIPAddresses = FDMXProtocolUtils::GetLocalNetworkInterfaceCardIPs();
181   Цикл — for (int32 IPAddressIndex = 0; IPAddressIndex < AvailableIPAddresses.Num(); IPAddressIndex++)
183     Вызывает UE_LOGF(LogDMXProtocol, Log, "%i: %ls", IPAddressIndex, *(*AvailableIPAddresses[IPAddressIndex]))
185   Вызывает UE_LOGF(LogDMXProtocol, Log, "================================================")
187   Завершает вызов без значения
190 Объявляет — const FString& PortName = Args[0];
191 Объявляет — const FString& DeviceAddressValue = Args[1];
193 Вызывает DMX_OVERRIDE_INPUTPORT_VAR(DeviceAddress, PortName, DeviceAddressValue)
```

<a id="sym-873558"></a>

## UE::DMX::DMXInputPort::Private::ConsoleCommands::__anon072404df0502

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 202 · function

```
UE::DMX::DMXInputPort::Private::ConsoleCommands::__anon072404df0502(const TArray<FString>& Args)
```

Лямбда AST · строки 202–237

```
201 Захват лямбды — []
203 Объявляет — constexpr int32 MinNumExpectedArgs = 2;
204 Если (!VerifyConsoleCommandArguments(TEXT("DMX.SetInputPortLocalUniverseStart"), MinNumExpectedArgs, Args))
206   Завершает вызов без значения
209 Объявляет — const FString& PortName = Args[0];
210 Объявляет — const FDMXInputPortSharedPtr InputPort = FindInputPortByName(PortName);
212 Если (InputPort.IsValid())
214   Если (const IDMXProtocolPtr& Protocol = InputPort->GetProtocol())
216     Объявляет — const FString& LocalUniverseStartValueString = Args[1];
217     Объявляет — int32 LocalUniverseStartValue;
218     Если (LexTryParseString<int32>(LocalUniverseStartValue, *LocalUniverseStartValueString))
220       Объявляет — const int32 NumUniverses = InputPort->GetLocalUniverseEnd() - InputPort->GetLocalUniverseStart() + 1;
222       Объявляет — const int32 ExternUniverseStart = InputPort->ConvertLocalToExternUniverseID(LocalUniverseStartValue);
223       Объявляет — const int32 ExternUniverseEnd = InputPort->ConvertLocalToExternUniverseID(LocalUniverseStartValue + NumUniverses - 1);
225       Если (Protocol->IsValidUniverseID(ExternUniverseStart) && Protocol->IsValidUniverseID(ExternUniverseEnd))
228         Вызывает DMX_OVERRIDE_INPUTPORT_VAR(LocalUniverseStart, PortName, LocalUniverseStartValue)
230       Иначе
232         Вызывает UE_LOGF(LogDMXProtocol, Warning, "Console command DMX.SetInputPortLocalUniverseStart failed. Local Universe Start '%ls' along with Num Universes '%i' results in a Universe range that is not supported by the Protocol of the Port.", *LocalUniverseStartValueString, NumUniverses)
```

<a id="sym-873559"></a>

## UE::DMX::DMXInputPort::Private::ConsoleCommands::__anon072404df0602

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 245 · function

```
UE::DMX::DMXInputPort::Private::ConsoleCommands::__anon072404df0602(const TArray<FString>& Args)
```

Лямбда AST · строки 245–281

```
244 Захват лямбды — []
246 Объявляет — constexpr int32 MinNumExpectedArgs = 2;
247 Если (!VerifyConsoleCommandArguments(TEXT("DMX.SetInputPortNumUniverses"), MinNumExpectedArgs, Args))
249   Завершает вызов без значения
252 Объявляет — const FString& PortName = Args[0];
253 Объявляет — const FDMXInputPortSharedPtr InputPort = FindInputPortByName(PortName);
255 Если (InputPort.IsValid())
257   Если (const IDMXProtocolPtr& Protocol = InputPort->GetProtocol())
259     Объявляет — const FString& NumUniversesValueString = Args[1];
260     Объявляет — int32 NumUniversesValue;
261     Если (LexTryParseString<int32>(NumUniversesValue, *NumUniversesValueString))
263       Объявляет — const int32 LocalUniverseStart = InputPort->GetLocalUniverseStart();
265       Объявляет — const int32 ExternUniverseStart = InputPort->ConvertLocalToExternUniverseID(LocalUniverseStart);
266       Объявляет — const int32 ExternUniverseEnd = ExternUniverseStart + NumUniversesValue - 1;
268       Если (NumUniversesValue > 0 && Protocol->IsValidUniverseID(ExternUniverseStart) && Protocol->IsValidUniverseID(ExternUniverseEnd))
272         Вызывает DMX_OVERRIDE_INPUTPORT_VAR(NumUniverses, PortName, NumUniversesValue)
274       Иначе
276         Вызывает UE_LOGF(LogDMXProtocol, Warning, "Console command DMX.SetInputPortNumUniverses failed. Local Universe Start '%i' along with Num Universes '%ls' results in a Universe range that is not supported by the Protocol of the Port.", LocalUniverseStart, *NumUniversesValueString)
```

<a id="sym-873560"></a>

## UE::DMX::DMXInputPort::Private::ConsoleCommands::__anon072404df0702

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 289 · function

```
UE::DMX::DMXInputPort::Private::ConsoleCommands::__anon072404df0702(const TArray<FString>& Args)
```

Лямбда AST · строки 289–322

```
288 Захват лямбды — []
290 Объявляет — constexpr int32 MinNumExpectedArgs = 2;
291 Если (!VerifyConsoleCommandArguments(TEXT("DMX.SetInputPortExternUniverseStart"), MinNumExpectedArgs, Args))
293   Завершает вызов без значения
296 Объявляет — const FString& PortName = Args[0];
297 Объявляет — const FDMXInputPortSharedPtr InputPort = FindInputPortByName(PortName);
299 Если (InputPort.IsValid())
301   Объявляет — const FString& ExternUniverseStartValueString = Args[1];
302   Объявляет — int32 ExternUniverseStartValue;
303   Если (LexTryParseString<int32>(ExternUniverseStartValue, *ExternUniverseStartValueString))
305     Если (const IDMXProtocolPtr& Protocol = InputPort->GetProtocol())
307       Объявляет — const int32 NumUniverses = InputPort->GetLocalUniverseEnd() - InputPort->GetLocalUniverseStart() + 1;
308       Объявляет — const int32 ExternUniverseEnd = ExternUniverseStartValue + NumUniverses - 1;
310       Если (Protocol->IsValidUniverseID(ExternUniverseStartValue) && Protocol->IsValidUniverseID(ExternUniverseEnd))
313         Вызывает DMX_OVERRIDE_INPUTPORT_VAR(ExternUniverseStart, PortName, ExternUniverseStartValue)
315       Иначе
317         Вызывает UE_LOGF(LogDMXProtocol, Warning, "Console command DMX.SetInputPortExternUniverseStart failed. Extern Universe Start '%ls' along with Num Universes '%i' results in a Universe range that is not supported by the Protocol of the Port.", *ExternUniverseStartValueString, NumUniverses)
```

<a id="sym-873561"></a>

## UE::DMX::DMXInputPort::Private::ConsoleCommands::__anon072404df0802

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 330 · function

```
UE::DMX::DMXInputPort::Private::ConsoleCommands::__anon072404df0802(const TArray<FString>& Args)
```

Лямбда AST · строки 330–354

```
329 Захват лямбды — []
331 Объявляет — constexpr int32 MinNumExpectedArgs = 2;
332 Если (!VerifyConsoleCommandArguments(TEXT("DMX.SetInputPortPriorityStrategy"), MinNumExpectedArgs, Args))
334   Завершает вызов без значения
337 Объявляет — const FString& PortName = Args[0];
338 Объявляет — const FString& PriorityStrategyValueString = Args[1];
339 Объявляет — uint8 PriorityStrategyValue;
340 Если (LexTryParseString<uint8>(PriorityStrategyValue, *PriorityStrategyValueString))
342   Объявляет — const EDMXPortPriorityStrategy PriorityStrategyEnumValue = static_cast<EDMXPortPriorityStrategy>(PriorityStrategyValue);
344   Если (PriorityStrategyEnumValue == EDMXPortPriorityStrategy::None || PriorityStrategyEnumValue == EDMXPortPriorityStrategy::Lowest || PriorityStrategyEnumValue == EDMXPortPriorityStrategy::LowerThan || PriorityStrategyEnumValue == EDMXPortPriorityStrategy::Equal || PriorityStrategyEnumValue == EDMXPortPriorityStrategy::HigherThan || PriorityStrategyEnumValue == EDMXPortPriorityStrategy::Highest)
351     Вызывает DMX_OVERRIDE_INPUTPORT_VAR(PriorityStrategy, PortName, PriorityStrategyEnumValue)
```

<a id="sym-873562"></a>

## UE::DMX::DMXInputPort::Private::ConsoleCommands::__anon072404df0902

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 362 · function

```
UE::DMX::DMXInputPort::Private::ConsoleCommands::__anon072404df0902(const TArray<FString>& Args)
```

Лямбда AST · строки 362–376

```
361 Захват лямбды — []
363 Объявляет — constexpr int32 MinNumExpectedArgs = 2;
364 Если (!VerifyConsoleCommandArguments(TEXT("DMX.SetInputPortPriority"), MinNumExpectedArgs, Args))
366   Завершает вызов без значения
369 Объявляет — const FString& PortName = Args[0];
370 Объявляет — const FString& PriorityValueString = Args[1];
371 Объявляет — int32 PriorityValue;
372 Если (LexTryParseString<int32>(PriorityValue, *PriorityValueString))
374   Вызывает DMX_OVERRIDE_INPUTPORT_VAR(Priority, PortName, PriorityValue)
```

<a id="sym-873563"></a>

## UE::DMX::DMXInputPort::Private::ConsoleCommands::__anon072404df0a02

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 384 · function

```
UE::DMX::DMXInputPort::Private::ConsoleCommands::__anon072404df0a02(const TArray<FString>& Args)
```

Лямбда AST · строки 384–411

```
383 Захват лямбды — []
385 Объявляет — constexpr int32 MinNumExpectedArgs = 1;
386 Если (!VerifyConsoleCommandArguments(TEXT("DMX.ResetInputPortToProjectSettings"), MinNumExpectedArgs, Args))
388   Завершает вызов без значения
391 Объявляет — const FString& PortName = Args[0];
393 Объявляет — const FDMXInputPortSharedPtr InputPort = FindInputPortByName(PortName);
394 Если (InputPort.IsValid())
396   Объявляет — const UDMXProtocolSettings* ProtocolSettings = GetDefault<UDMXProtocolSettings>();
397   Если (ProtocolSettings)
399     Объявляет — const FDMXInputPortConfig* PortConfigPtr = ProtocolSettings->InputPortConfigs.FindByPredicate([InputPort](const FDMXInputPortConfig& InputPortConfig) { return InputPortConfig.GetPortGuid() == InputPort->GetPortGuid(); });
404     Если (PortConfigPtr)
406       Объявляет — FDMXInputPortConfig PortConfig = *PortConfigPtr;
407       Вызывает InputPort->UpdateFromConfig(PortConfig)
```

<a id="sym-873564"></a>

## UE::DMX::DMXInputPort::Private::ConsoleCommands::__anon072404df0a02::__anon072404df0b02

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 400 · function

```
UE::DMX::DMXInputPort::Private::ConsoleCommands::__anon072404df0a02::__anon072404df0b02(const FDMXInputPortConfig& InputPortConfig)
```

Лямбда AST · строки 400–402

```
399 Захват лямбды — [InputPort]
401 Возвращает InputPortConfig.GetPortGuid() == InputPort->GetPortGuid()
```

<a id="sym-873565"></a>

## FDMXInputPort::CreateFromConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 416 · function

```
FDMXInputPortSharedRef FDMXInputPort::CreateFromConfig(FDMXInputPortConfig & InputPortConfig)
```

AST · строки 416–438

```
419 Вызывает check(InputPortConfig.GetPortGuid().IsValid())
421 Объявляет — FDMXInputPortSharedRef NewInputPort = MakeShared<FDMXInputPort, ESPMode::ThreadSafe>();
423 Записывает в NewInputPort->PortGuid значение InputPortConfig.GetPortGuid()
425 Объявляет — UDMXProtocolSettings* Settings = GetMutableDefault<UDMXProtocolSettings>();
426 Вызывает check(Settings)
428 Записывает в NewInputPort->bReceiveDMXEnabled значение Settings->IsReceiveDMXEnabled()
431 Вызывает Settings->GetOnSetReceiveDMXEnabled().AddThreadSafeSP(NewInputPort, &FDMXInputPort::OnSetReceiveDMXEnabled)
433 Вызывает NewInputPort->UpdateFromConfig(InputPortConfig)
435 Вызывает UE_LOGF(LogDMXProtocol, VeryVerbose, "Created input port %ls", *NewInputPort->PortName)
437 Возвращает NewInputPort
```

<a id="sym-873566"></a>

## FDMXInputPort::~FDMXInputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 440 · function

```
FDMXInputPort::~FDMXInputPort()
```

AST · строки 440–446

```
443 Вызывает check(!bRegistered)
445 Вызывает UE_LOGF(LogDMXProtocol, VeryVerbose, "Destroyed input port %ls", *PortName)
```

<a id="sym-873567"></a>

## FDMXInputPort::MakeInputPortConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 448 · function

```
FDMXInputPortConfig FDMXInputPort::MakeInputPortConfig() const
```

AST · строки 448–464

```
450 Объявляет — FDMXInputPortConfigParams Params;
451 Записывает в Params.PortName значение PortName
452 Записывает в Params.ProtocolName значение Protocol.IsValid() ? Protocol->GetProtocolName() : NAME_None
453 Записывает в Params.bAutoCompleteDeviceAddressEnabled значение bAutoCompleteDeviceAddressEnabled
454 Записывает в Params.AutoCompleteDeviceAddress значение AutoCompleteDeviceAddress
455 Записывает в Params.CommunicationType значение CommunicationType
456 Записывает в Params.DeviceAddress значение DeviceAddress
457 Записывает в Params.LocalUniverseStart значение LocalUniverseStart
458 Записывает в Params.NumUniverses значение NumUniverses
459 Записывает в Params.ExternUniverseStart значение ExternUniverseStart
460 Записывает в Params.PriorityStrategy значение PriorityStrategy
461 Записывает в Params.Priority значение Priority
463 Возвращает FDMXInputPortConfig(PortGuid, Params)
```

<a id="sym-873568"></a>

## FDMXInputPort::UpdateFromConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 466 · function

```
void FDMXInputPort::UpdateFromConfig(FDMXInputPortConfig & InOutInputPortConfig,bool bForceUpdateRegistrationWithProtocol)
```

AST · строки 466–558

```
469 Вызывает InOutInputPortConfig.MakeValid()
472 Объявляет — const FDMXInputPortConfig& InputPortConfig = InOutInputPortConfig;
475 Объявляет — const UDMXProtocolSettings* ProtocolSettings = GetDefault<UDMXProtocolSettings>();
476 Объявляет — const bool bConfigIsInProjectSettings = ProtocolSettings->InputPortConfigs.ContainsByPredicate([&InputPortConfig](const FDMXInputPortConfig& Other) { return InputPortConfig.GetPortGuid() == Other.GetPortGuid(); });
479 Вызывает ensureAlwaysMsgf(bConfigIsInProjectSettings, TEXT("Can only use configs with a guid that corresponds to a config in project settings"))
482 Объявляет — const bool bNeedsUpdateRegistration = [this, &InputPortConfig, bForceUpdateRegistrationWithProtocol]() { if (bForceUpdateRegistrationWithProtocol) { return true; } if (IsRegistered() != bReceiveDMXEnabled) { return true; } if (IsRegistered() && FDMXPortManager::Get().AreProtocolsSuspended()) { return true; } FName ProtocolName = Protocol.IsValid() ? Protocol->GetProtocolName() : NAME_None; if (ProtocolName == InputPortConfig.GetProtocolName() && bAutoCompleteDeviceAddressEnabled == InputPortConfig.IsAutoCompleteDeviceAddressEnabled() && AutoCompleteDeviceAddress == InputPortConfig.GetAutoCompleteDeviceAddress() && DeviceAddress == InputPortConfig.GetDeviceAddress() && CommunicationType == InputPortConfig.GetCommunicationType()) { return false; } return true; }();
514 Если (bNeedsUpdateRegistration)
516   Вызывает Unregister()
519 Записывает в Protocol значение IDMXProtocol::Get(InputPortConfig.GetProtocolName())
522 Записывает в PortGuid значение InputPortConfig.GetPortGuid()
523 Записывает в CommunicationType значение InputPortConfig.GetCommunicationType()
524 Записывает в bAutoCompleteDeviceAddressEnabled значение InputPortConfig.IsAutoCompleteDeviceAddressEnabled()
525 Записывает в AutoCompleteDeviceAddress значение InputPortConfig.GetAutoCompleteDeviceAddress()
526 Записывает в DeviceAddress значение InputPortConfig.GetDeviceAddress()
527 Записывает в ExternUniverseStart значение InputPortConfig.GetExternUniverseStart()
528 Записывает в LocalUniverseStart значение InputPortConfig.GetLocalUniverseStart()
529 Записывает в NumUniverses значение InputPortConfig.GetNumUniverses()
530 Записывает в PortName значение InputPortConfig.GetPortName()
531 Записывает в PriorityStrategy значение InputPortConfig.GetPortPriorityStrategy()
532 Записывает в Priority значение InputPortConfig.GetPriority()
535 Если (bPendingRegistration)
537   Завершает вызов без значения
539 Записывает в bPendingRegistration значение true
541 Вызывает AsyncTask(ENamedThreads::GameThread, [bNeedsUpdateRegistration, WeakThis = AsWeak(), this]() { if (!WeakThis.IsValid()) { return; } // Re-register the port if required if (bNeedsUpdateRegistration) { Register(); } bPendingRegistration = false; OnPortUpdated.Broadcast(); })
```

<a id="sym-873569"></a>

## FDMXInputPort::UpdateFromConfig::__anon072404df0c02

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 476 · function

```
FDMXInputPort::UpdateFromConfig::__anon072404df0c02(const FDMXInputPortConfig& Other)
```

Лямбда AST · строки 476–478

```
476 Захват лямбды — [&InputPortConfig]
477 Возвращает InputPortConfig.GetPortGuid() == Other.GetPortGuid()
```

<a id="sym-873570"></a>

## FDMXInputPort::UpdateFromConfig::__anon072404df0d02

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 483 · function

```
FDMXInputPort::UpdateFromConfig::__anon072404df0d02()
```

Лямбда AST · строки 483–511

```
482 Захват лямбды — [this, &InputPortConfig, bForceUpdateRegistrationWithProtocol]
484 Если (bForceUpdateRegistrationWithProtocol)
486   Возвращает true
489 Если (IsRegistered() != bReceiveDMXEnabled)
491   Возвращает true
494 Если (IsRegistered() && FDMXPortManager::Get().AreProtocolsSuspended())
496   Возвращает true
499 Объявляет — FName ProtocolName = Protocol.IsValid() ? Protocol->GetProtocolName() : NAME_None;
501 Если (ProtocolName == InputPortConfig.GetProtocolName() && bAutoCompleteDeviceAddressEnabled == InputPortConfig.IsAutoCompleteDeviceAddressEnabled() && AutoCompleteDeviceAddress == InputPortConfig.GetAutoCompleteDeviceAddress() && DeviceAddress == InputPortConfig.GetDeviceAddress() && CommunicationType == InputPortConfig.GetCommunicationType())
507   Возвращает false
510 Возвращает true
```

<a id="sym-873571"></a>

## FDMXInputPort::UpdateFromConfig::__anon072404df0e02

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 542 · function

```
FDMXInputPort::UpdateFromConfig::__anon072404df0e02()
```

Лямбда AST · строки 542–557

```
541 Захват лямбды — [bNeedsUpdateRegistration, WeakThis = AsWeak(), this]
543 Если (!WeakThis.IsValid())
545   Завершает вызов без значения
549 Если (bNeedsUpdateRegistration)
551   Вызывает Register()
554 Записывает в bPendingRegistration значение false
556 Вызывает OnPortUpdated.Broadcast()
```

<a id="sym-873572"></a>

## FDMXInputPort::IsRegistered

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 560 · function

```
bool FDMXInputPort::IsRegistered() const
```

AST · строки 560–563

```
562 Возвращает bRegistered
```

<a id="sym-873573"></a>

## FDMXInputPort::GetPortGuid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 565 · function

```
const FGuid & FDMXInputPort::GetPortGuid() const
```

Границы Ctags · строки 565–569

```
567 Вызывает check(PortGuid.IsValid())
568 Возвращает PortGuid
```

<a id="sym-873574"></a>

## FDMXInputPort::CheckPriority

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 571 · function

```
bool FDMXInputPort::CheckPriority(const int32 InPriority)
```

AST · строки 571–602

```
573 Если (InPriority > HighestReceivedPriority)
575   Записывает в HighestReceivedPriority значение InPriority
578 Если (InPriority < LowestReceivedPriority)
580   Записывает в LowestReceivedPriority значение InPriority
583 Выбор ветви — switch (PriorityStrategy)
585   Ветка (EDMXPortPriorityStrategy::None)
586     Возвращает true
587   Ветка (EDMXPortPriorityStrategy::HigherThan)
588     Возвращает InPriority > Priority
589   Ветка (EDMXPortPriorityStrategy::Equal)
590     Возвращает InPriority == Priority
591   Ветка (EDMXPortPriorityStrategy::LowerThan)
592     Возвращает InPriority < Priority
593   Ветка (EDMXPortPriorityStrategy::Highest)
594     Возвращает InPriority >= HighestReceivedPriority
595   Ветка (EDMXPortPriorityStrategy::Lowest)
596     Возвращает InPriority <= LowestReceivedPriority
597   Ветка default
598     Выходит из ближайшего цикла или switch — break;
601 Возвращает false
```

<a id="sym-873575"></a>

## FDMXInputPort::AddRawListener

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 604 · function

```
void FDMXInputPort::AddRawListener(TSharedRef<FDMXRawListener> InRawListener)
```

AST · строки 604–611

```
606 Объявляет — const FScopeLock LockRawListeners(&AccessRawListenersMutex);
608 Вызывает check(!RawListeners.Contains(InRawListener))
610 Вызывает RawListeners.Add(InRawListener)
```

<a id="sym-873576"></a>

## FDMXInputPort::RemoveRawListener

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 613 · function

```
void FDMXInputPort::RemoveRawListener(TSharedRef<FDMXRawListener> InRawListenerToRemove)
```

AST · строки 613–618

```
615 Объявляет — const FScopeLock LockRawListeners(&AccessRawListenersMutex);
617 Вызывает RawListeners.Remove(InRawListenerToRemove)
```

<a id="sym-873577"></a>

## FDMXInputPort::Register

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 620 · function

```
bool FDMXInputPort::Register()
```

AST · строки 620–630

```
622 Если (Protocol.IsValid() && IsValidPortSlow() && bReceiveDMXEnabled && !FDMXPortManager::Get().AreProtocolsSuspended())
624   Записывает в bRegistered значение Protocol->RegisterInputPort(SharedThis(this))
626   Возвращает bRegistered
629 Возвращает false
```

<a id="sym-873578"></a>

## FDMXInputPort::Unregister

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 632 · function

```
void FDMXInputPort::Unregister()
```

AST · строки 632–643

```
634 Если (bRegistered)
636   Если (Protocol.IsValid())
638     Вызывает Protocol->UnregisterInputPort(SharedThis(this))
641   Записывает в bRegistered значение false
```

<a id="sym-873579"></a>

## FDMXInputPort::Tick

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 645 · function

```
void FDMXInputPort::Tick(float DeltaTime)
```

AST · строки 645–660

```
647 Вызывает SCOPE_CYCLE_COUNTER(STAT_DMXInputPortTick)
650 Объявляет — FDMXSignalSharedPtr Signal;
652 Если (bUseDefaultInputQueue)
654   Цикл с условием — while (DefaultInputQueue.Dequeue(Signal))
657     Записывает в ExternUniverseToLatestSignalMap.FindOrAdd(Signal->ExternUniverseID) значение Signal
```

<a id="sym-873580"></a>

## FDMXInputPort::GetTickableTickType

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 662 · function

```
ETickableTickType FDMXInputPort::GetTickableTickType() const
```

AST · строки 662–665

```
664 Возвращает ETickableTickType::Always
```

<a id="sym-873581"></a>

## FDMXInputPort::GetStatId

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 667 · function

```
TStatId FDMXInputPort::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FDMXInputPort, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 667–670

```
669 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FDMXInputPort, STATGROUP_Tickables)
```

<a id="sym-873582"></a>

## FDMXInputPort::ClearBuffers

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 672 · function

```
void FDMXInputPort::ClearBuffers()
```

AST · строки 672–688

```
674 Ветка препроцессора — #if UE_BUILD_DEBUG
676   Вызывает check(IsInGameThread())
679 Вызывает AccessRawListenersMutex.Lock()
680 Перебор — for (const TSharedRef<FDMXRawListener>& RawListener : RawListeners)
682   Вызывает RawListener->ClearBuffer()
684 Вызывает AccessRawListenersMutex.Unlock()
686 Вызывает DefaultInputQueue.Empty()
687 Вызывает ExternUniverseToLatestSignalMap.Reset()
```

<a id="sym-873583"></a>

## FDMXInputPort::InputDMXSignal

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 690 · function

```
void FDMXInputPort::InputDMXSignal(const FDMXSignalSharedRef & DMXSignal)
```

AST · строки 690–710

```
692 Если (IsReceiveDMXEnabled())
694   Объявляет — int32 ExternUniverseID = DMXSignal->ExternUniverseID;
695   Если (IsExternUniverseInPortRange(ExternUniverseID))
697     Вызывает AccessRawListenersMutex.Lock()
698     Перебор — for (const TSharedRef<FDMXRawListener>& RawListener : RawListeners)
700       Вызывает RawListener->EnqueueSignal(this, DMXSignal)
702     Вызывает AccessRawListenersMutex.Unlock()
704     Если (bUseDefaultInputQueue)
706       Вызывает DefaultInputQueue.Enqueue(DMXSignal)
```

<a id="sym-873584"></a>

## FDMXInputPort::SingleProducerInputDMXSignal

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 712 · function

```
void FDMXInputPort::SingleProducerInputDMXSignal(const FDMXSignalSharedRef & DMXSignal)
```

AST · строки 712–734

```
716 Если (IsReceiveDMXEnabled())
718   Объявляет — int32 ExternUniverseID = DMXSignal->ExternUniverseID;
719   Если (IsExternUniverseInPortRange(ExternUniverseID))
721     Вызывает AccessRawListenersMutex.Lock()
722     Перебор — for (const TSharedRef<FDMXRawListener>& RawListener : RawListeners)
724       Вызывает RawListener->EnqueueSignal(this, DMXSignal)
726     Вызывает AccessRawListenersMutex.Unlock()
728     Если (bUseDefaultInputQueue)
730       Вызывает DefaultInputQueue.Enqueue(DMXSignal)
```

<a id="sym-873585"></a>

## FDMXInputPort::GameThreadGetDMXSignal

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 736 · function

```
bool FDMXInputPort::GameThreadGetDMXSignal(int32 LocalUniverseID,FDMXSignalSharedPtr & OutDMXSignal)
```

AST · строки 736–752

```
738 Ветка препроцессора — #if UE_BUILD_DEBUG
739   Вызывает check(IsInGameThread())
742 Объявляет — int32 ExternUniverseID = ConvertLocalToExternUniverseID(LocalUniverseID);
744 Объявляет — const FDMXSignalSharedPtr* SignalPtr = ExternUniverseToLatestSignalMap.Find(ExternUniverseID);
745 Если (SignalPtr)
747   Записывает в OutDMXSignal значение *SignalPtr
748   Возвращает true
751 Возвращает false
```

<a id="sym-873586"></a>

## FDMXInputPort::GameThreadGetAllDMXSignals

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 754 · function

```
const TMap<int32,FDMXSignalSharedPtr> & FDMXInputPort::GameThreadGetAllDMXSignals() const
```

Границы Ctags · строки 754–761

```
756 Ветка препроцессора — #if UE_BUILD_DEBUG
757   Вызывает check(IsInGameThread())
760 Возвращает ExternUniverseToLatestSignalMap
```

<a id="sym-873587"></a>

## FDMXInputPort::GameThreadGetDMXSignalFromRemoteUniverse

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 763 · function

```
bool FDMXInputPort::GameThreadGetDMXSignalFromRemoteUniverse(FDMXSignalSharedPtr & OutDMXSignal,int32 RemoteUniverseID,bool bEvenIfNotLoopbackToEngine)
```

AST · строки 763–778

```
766 Ветка препроцессора — #if UE_BUILD_DEBUG
767   Вызывает check(IsInGameThread())
770 Объявляет — const FDMXSignalSharedPtr* SignalPtr = ExternUniverseToLatestSignalMap.Find(RemoteUniverseID);
771 Если (SignalPtr)
773   Записывает в OutDMXSignal значение *SignalPtr
774   Возвращает true
777 Возвращает false
```

<a id="sym-873588"></a>

## FDMXInputPort::GameThreadInjectDMXSignal

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 780 · function

```
void FDMXInputPort::GameThreadInjectDMXSignal(const FDMXSignalSharedRef & DMXSignal)
```

AST · строки 780–789

```
782 Вызывает ensureMsgf(!bUseDefaultInputQueue || !bReceiveDMXEnabled || FDMXPortManager::Get().AreProtocolsSuspended(), TEXT("Potential conflicts between injected and received signals, please revise the implementation."))
784 Объявляет — int32 ExternUniverseID = DMXSignal->ExternUniverseID;
785 Если (IsExternUniverseInPortRange(ExternUniverseID))
787   Записывает в ExternUniverseToLatestSignalMap.FindOrAdd(ExternUniverseID, DMXSignal) значение DMXSignal
```

<a id="sym-873589"></a>

## FDMXInputPort::SetUseDefaultQueue

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 791 · function

```
void FDMXInputPort::SetUseDefaultQueue(bool bUse)
```

Выполняет присваивание bUseDefaultInputQueue из bUse. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 791–794

```
793 Записывает в bUseDefaultInputQueue значение bUse
```

<a id="sym-873590"></a>

## FDMXInputPort::OnSetReceiveDMXEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPort.cpp, строка 796 · function

```
void FDMXInputPort::OnSetReceiveDMXEnabled(bool bEnabled)
```

AST · строки 796–802

```
798 Записывает в bReceiveDMXEnabled значение bEnabled
800 Объявляет — FDMXInputPortConfig InputPortConfig = MakeInputPortConfig();
801 Вызывает UpdateFromConfig(InputPortConfig)
```

<a id="sym-873591"></a>

## FDMXInputPortConfigParams::FDMXInputPortConfigParams

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPortConfig.cpp, строка 13 · function

```
FDMXInputPortConfigParams::FDMXInputPortConfigParams(const FDMXInputPortConfig & InputPortConfig)
```

AST · строки 13–25

```
14 Инициализирует — : PortName(InputPortConfig.GetPortName()) , ProtocolName(InputPortConfig.GetProtocolName()) , CommunicationType(InputPortConfig.GetCommunicationType()) , bAutoCompleteDeviceAddressEnabled(InputPortConfig.IsAutoCompleteDeviceAddressEnabled()) , AutoCompleteDeviceAddress(InputPortConfig.GetAutoCompleteDeviceAddress()) , DeviceAddress(InputPortConfig.GetDeviceAddress()) , LocalUniverseStart(InputPortConfig.GetLocalUniverseStart()) , NumUniverses(InputPortConfig.GetNumUniverses()) , ExternUniverseStart(InputPortConfig.GetExternUniverseStart()) , PriorityStrategy(InputPortConfig.GetPortPriorityStrategy()) , Priority(InputPortConfig.GetPriority())
25 Пустое тело функции.
```

<a id="sym-873592"></a>

## FDMXInputPortConfig::FDMXInputPortConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPortConfig.cpp, строка 28 · function

```
FDMXInputPortConfig::FDMXInputPortConfig()
```

AST · строки 28–30

```
29 Инициализирует — : PortGuid(FGuid::NewGuid())
30 Пустое тело функции.
```

<a id="sym-873593"></a>

## FDMXInputPortConfig::FDMXInputPortConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPortConfig.cpp, строка 32 · function

```
FDMXInputPortConfig::FDMXInputPortConfig(const FGuid & InPortGuid)
```

AST · строки 32–40

```
33 Инициализирует — : PortGuid(InPortGuid)
36 Вызывает check(FModuleManager::Get().IsModuleLoaded("DMXProtocol"))
37 Вызывает check(PortGuid.IsValid())
39 Вызывает MakeValid()
```

<a id="sym-873594"></a>

## FDMXInputPortConfig::FDMXInputPortConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPortConfig.cpp, строка 42 · function

```
FDMXInputPortConfig::FDMXInputPortConfig(const FGuid & InPortGuid,const FDMXInputPortConfigParams & InitializationData)
```

AST с фрагментами · строки 42–62

```
43 Инициализирует — : PortName(InitializationData.PortName) , ProtocolName(InitializationData.ProtocolName) , CommunicationType(InitializationData.CommunicationType) , bAutoCompleteDeviceAddressEnabled(InitializationData.bAutoCompleteDeviceAddressEnabled) , AutoCompleteDeviceAddress(InitializationData.AutoCompleteDeviceAddress) , DeviceAddress(InitializationData.DeviceAddress) , LocalUniverseStart(InitializationData.LocalUniverseStart) , NumUniverses(InitializationData.NumUniverses) , ExternUniverseStart(InitializationData.ExternUniverseStart) , PriorityStrategy(InitializationData.PriorityStrategy) , Priority(InitializationData.Priority) , PortGuid(InPortGuid)
57 Вызывает check(FModuleManager::Get().IsModuleLoaded("DMXProtocol"))
58 Вызывает check(PortGuid.IsValid())
59 Вызывает check(!ProtocolName.IsNone())
61 Вызывает MakeValid()
```

<a id="sym-873595"></a>

## FDMXInputPortConfig::MakeValid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPortConfig.cpp, строка 64 · function

```
void FDMXInputPortConfig::MakeValid()
```

AST · строки 64–127

```
66 Если (!ensureAlwaysMsgf(PortGuid.IsValid(), TEXT("Invalid GUID for Input Port %s. Generating a new one. Blueprint nodes referencing the port will no longer be functional."), *PortName))
68   Записывает в PortGuid значение FGuid::NewGuid()
71 Объявляет — IDMXProtocolPtr Protocol = IDMXProtocol::Get(ProtocolName);
75 Если (!Protocol.IsValid() && !ProtocolName.IsNone())
77   Объявляет — const TArray<FName> ProtocolNames = IDMXProtocol::GetProtocolNames();
78   Если (ProtocolNames.Num() > 0)
80     Записывает в ProtocolName значение ProtocolNames[0]
81     Записывает в Protocol значение IDMXProtocol::Get(ProtocolName)
84   Если (!Protocol.IsValid())
89     Вызывает UE_LOGF(LogDMXProtocol, Warning, "No valid DMX Protocol specified for Input Port %ls. The Port cannot be used.", *PortName)
90     Завершает вызов без значения
94 Если (Protocol.IsValid())
97   Записывает в ExternUniverseStart значение Protocol->MakeValidUniverseID(ExternUniverseStart)
100   Записывает в LocalUniverseStart значение LocalUniverseStart < 1 ? 1 : LocalUniverseStart
103   Объявляет — const int32 MaxNumUniverses = Protocol->GetMaxUniverseID() - Protocol->GetMinUniverseID() + 1;
104   Записывает в NumUniverses значение FMath::Min(NumUniverses, MaxNumUniverses)
107   Объявляет — TArray<EDMXCommunicationType> CommunicationTypes = Protocol->GetInputPortCommunicationTypes();
108   Если (!CommunicationTypes.Contains(CommunicationType))
110     Если (CommunicationTypes.Num() > 0)
112       Записывает в CommunicationType значение CommunicationTypes[0]
114     Иначе
117       Записывает в CommunicationType значение EDMXCommunicationType::InternalOnly
122 Если (PortName.IsEmpty())
124   Объявляет — UDMXProtocolSettings* ProtocolSettings = GetMutableDefault<UDMXProtocolSettings>();
125   Записывает в PortName значение ProtocolSettings->GetUniqueInputPortName()
```

<a id="sym-873596"></a>

## FDMXInputPortConfig::Upgrade

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPortConfig.cpp, строка 129 · function

```
void FDMXInputPortConfig::Upgrade()
```

AST · строки 129–135

```
131 Ветка препроцессора — #if WITH_EDITOR
133   Записывает в bIsExternUnivereStartEditable значение ExternUniverseStart != LocalUniverseStart
```

<a id="sym-873597"></a>

## FDMXInputPortConfig::GetDeviceAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXInputPortConfig.cpp, строка 137 · function

```
FString FDMXInputPortConfig::GetDeviceAddress() const
```

AST · строки 137–160

```
140 Объявляет — const FString DMXInputPortCommandLine = FString::Printf(TEXT("dmxinputportip=%s:"), *PortName);
141 Объявляет — FString OverrideIP;
142 Вызывает FParse::Value(FCommandLine::Get(), *DMXInputPortCommandLine, OverrideIP)
143 Если (!OverrideIP.IsEmpty())
145   Возвращает OverrideIP
149 Если (bAutoCompleteDeviceAddressEnabled)
151   Объявляет — FString NetworkInterfaceCardIPAddress;
152   Если (FDMXProtocolUtils::FindLocalNetworkInterfaceCardIPAddress(AutoCompleteDeviceAddress, NetworkInterfaceCardIPAddress))
154     Возвращает NetworkInterfaceCardIPAddress
159 Возвращает DeviceAddress
```

<a id="sym-873598"></a>

## UE::DMX::DMXOutputPort::Private::ConsoleCommands::LogOutputPortConfiguration

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 45 · function

```
void UE::DMX::DMXOutputPort::Private::ConsoleCommands::LogOutputPortConfiguration(const FDMXOutputPortSharedPtr OutputPort)
```

AST · строки 45–79

```
47 Если (OutputPort.IsValid())
49   Вызывает UE_LOGF(LogDMXProtocol, Log, "================================================")
50   Вызывает UE_LOGF(LogDMXProtocol, Log, "Configuration of Output Port '%ls':", *OutputPort->GetPortName())
51   Вызывает UE_LOGF(LogDMXProtocol, Log, " ")
53   Вызывает UE_LOGF(LogDMXProtocol, Log, "Port Name: %ls", *OutputPort->GetPortName())
55   Объявляет — FDMXOutputPortConfig PortConfig = OutputPort->MakeOutputPortConfig();
56   Вызывает UE_LOGF(LogDMXProtocol, Log, "Protocol: %ls", *PortConfig.GetProtocolName().ToString())
57   Вызывает UE_LOGF(LogDMXProtocol, Log, "Communication Type: %i", static_cast<int32>(PortConfig.GetCommunicationType()))
58   Вызывает UE_LOGF(LogDMXProtocol, Log, "TimeToLive: %i", PortConfig.GetTimeToLive())
59   Вызывает UE_LOGF(LogDMXProtocol, Log, "Device Address: %ls", *PortConfig.GetDeviceAddress())
61   Объявляет — const TArray<FDMXOutputPortDestinationAddress> DestinationAddresses = PortConfig.GetDestinationAddresses();
62   Цикл — for (int32 IndexDestinationAddress = 0; IndexDestinationAddress < DestinationAddresses.Num(); IndexDestinationAddress++)
64     Вызывает UE_LOGF(LogDMXProtocol, Log, "Destination Address [%i]: %ls", IndexDestinationAddress, *DestinationAddresses[IndexDestinationAddress].DestinationAddressString)
67   Вызывает UE_LOGF(LogDMXProtocol, Log, "Input into Engine: %ls", PortConfig.NeedsLoopbackToEngine() ? TEXT("True") : TEXT("False"))
68   Вызывает UE_LOGF(LogDMXProtocol, Log, "Local Universe Start: %i", PortConfig.GetLocalUniverseStart())
69   Вызывает UE_LOGF(LogDMXProtocol, Log, "Num Universes: %i", PortConfig.GetNumUniverses())
70   Вызывает UE_LOGF(LogDMXProtocol, Log, "Extern Universe Start: %i", PortConfig.GetExternUniverseStart())
71   Вызывает UE_LOGF(LogDMXProtocol, Log, "Priority:	%i", PortConfig.GetPriority())
73   Вызывает UE_LOGF(LogDMXProtocol, Log, "Delay: %f", PortConfig.GetDelay())
74   Вызывает UE_LOGF(LogDMXProtocol, Log, "Delay Frame Rate:	%i/%i", PortConfig.GetDelayFrameRate().Numerator, PortConfig.GetDelayFrameRate().Denominator)
76   Вызывает UE_LOGF(LogDMXProtocol, Log, "Delay in Seconds: %f", OutputPort->GetDelaySeconds())
77   Вызывает UE_LOGF(LogDMXProtocol, Log, "================================================")
```

<a id="sym-873599"></a>

## UE::DMX::DMXOutputPort::Private::ConsoleCommands::FindOutputPortByName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 82 · function

```
const FDMXOutputPortSharedPtr UE::DMX::DMXOutputPort::Private::ConsoleCommands::FindOutputPortByName(const FString & PortName,bool bPrintToLogIfNotFound=true)
```

AST · строки 82–106

```
84 Объявляет — const FDMXOutputPortSharedRef* OutputPortPtr = FDMXPortManager::Get().GetOutputPorts().FindByPredicate([PortName](const FDMXOutputPortSharedPtr& OutputPort) { return OutputPort->GetPortName() == PortName; });
89 Если (OutputPortPtr)
91   Возвращает *OutputPortPtr
93 Иначе
93   Если (bPrintToLogIfNotFound)
95     Если (PortName.IsEmpty())
97       Вызывает UE_LOGF(LogDMXProtocol, Warning, "No Ouptut Port specified for console command. First argument needs to be a valid Port Name.")
99     Иначе
101       Вызывает UE_LOGF(LogDMXProtocol, Warning, "Could not find Output Port '%ls'.  Available Output Ports and their names can be found in Project settings -> Plugins -> DMX.", *PortName)
105 Возвращает nullptr
```

<a id="sym-873600"></a>

## UE::DMX::DMXOutputPort::Private::ConsoleCommands::FindOutputPortByName::__anon868b3b200102

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 85 · function

```
UE::DMX::DMXOutputPort::Private::ConsoleCommands::FindOutputPortByName::__anon868b3b200102(const FDMXOutputPortSharedPtr& OutputPort)
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — [PortName]
86 Возвращает OutputPort->GetPortName() == PortName
```

<a id="sym-873601"></a>

## UE::DMX::DMXOutputPort::Private::ConsoleCommands::VerifyConsoleCommandArguments

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 109 · function

```
bool UE::DMX::DMXOutputPort::Private::ConsoleCommands::VerifyConsoleCommandArguments(const FString & ConsoleCommand,int32 MinNumExpectedArgs,const TArray<FString> & Args)
```

AST · строки 109–139

```
111 Объявляет — const FString PortName = Args.Num() > 0 ? Args[0] : FString();
112 Объявляет — const FDMXOutputPortSharedPtr OutputPort = FindOutputPortByName(PortName);
114 Объявляет — const bool bOnlyPortSpecified = Args.Num() == 1;
115 Объявляет — const bool bSecondArgIsQuestionmark = (Args.Num() == 2 && Args[1] == TEXT("?"));
116 Если (OutputPort.IsValid() && (bOnlyPortSpecified || bSecondArgIsQuestionmark))
119   Вызывает LogOutputPortConfiguration(OutputPort)
121   Возвращает false
123 Иначе
123   Если (!OutputPort.IsValid())
126     Вызывает UE_LOGF(LogDMXProtocol, Warning, "Console Command %ls failed. Output Port with Name '%ls' does not exist.", *ConsoleCommand, *PortName)
127     Вызывает UE_LOGF(LogDMXProtocol, Warning, "Ports and their Names can be found in Project Settings -> Plugins -> DMX.")
129     Возвращает false
131   Иначе
131     Если (MinNumExpectedArgs > Args.Num())
133       Вызывает UE_LOGF(LogDMXProtocol, Warning, "Console Command %ls failed. Invalid arguments specified.", *ConsoleCommand)
135       Возвращает false
138 Возвращает true
```

<a id="sym-873602"></a>

## UE::DMX::DMXOutputPort::Private::ConsoleCommands::__anon868b3b200202

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 146 · function

```
UE::DMX::DMXOutputPort::Private::ConsoleCommands::__anon868b3b200202()
```

Лямбда AST · строки 146–151

```
145 Захват лямбды — []
147 Перебор — for (const FDMXOutputPortSharedRef& OutputPort : FDMXPortManager::Get().GetOutputPorts())
149   Вызывает LogOutputPortConfiguration(OutputPort)
```

<a id="sym-873603"></a>

## UE::DMX::DMXOutputPort::Private::ConsoleCommands::__anon868b3b200302

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 159 · function

```
UE::DMX::DMXOutputPort::Private::ConsoleCommands::__anon868b3b200302(const TArray<FString>& Args)
```

Лямбда AST · строки 159–181

```
158 Захват лямбды — []
160 Объявляет — constexpr int32 MinNumExpectedArgs = 2;
161 Если (!VerifyConsoleCommandArguments(TEXT("DMX.SetOutputPortProtocol"), MinNumExpectedArgs, Args))
163   Завершает вызов без значения
166 Объявляет — const FString& PortName = Args[0];
167 Объявляет — const FName ProtocolNameValue = FName(Args[1]);
169 Если (IDMXProtocol::GetProtocolNames().Contains(ProtocolNameValue))
171   Вызывает DMX_OVERRIDE_OUTPUTPORT_VAR(ProtocolName, PortName, ProtocolNameValue)
173 Иначе
175   Вызывает UE_LOGF(LogDMXProtocol, Warning, "Console command DMX.SetOutputPortProtocol failed. Protocol '%ls' does not exist or is not loaded. Available protocols are: ", *ProtocolNameValue.ToString())
176   Перебор — for (const FName& ProtocolName : IDMXProtocol::GetProtocolNames())
178     Вызывает UE_LOGF(LogDMXProtocol, Warning, "%ls", *ProtocolName.ToString())
```

<a id="sym-873604"></a>

## UE::DMX::DMXOutputPort::Private::ConsoleCommands::__anon868b3b200402

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 189 · function

```
UE::DMX::DMXOutputPort::Private::ConsoleCommands::__anon868b3b200402(const TArray<FString>& Args)
```

Лямбда AST · строки 189–221

```
188 Захват лямбды — []
190 Объявляет — constexpr int32 MinNumExpectedArgs = 2;
191 Если (!VerifyConsoleCommandArguments(TEXT("DMX.SetOutputPortCommunicationType"), MinNumExpectedArgs, Args))
193   Завершает вызов без значения
196 Объявляет — const FString& PortName = Args[0];
197 Объявляет — const FString& CommunicationTypeValueString = Args[1];
199 Объявляет — uint8 CommunicationTypeValue;
200 Если (LexTryParseString<uint8>(CommunicationTypeValue, *CommunicationTypeValueString))
202   Объявляет — const EDMXCommunicationType CommunicationTypeEnumValue = static_cast<EDMXCommunicationType>(CommunicationTypeValue);
203   Если (CommunicationTypeEnumValue == EDMXCommunicationType::Broadcast || CommunicationTypeEnumValue == EDMXCommunicationType::Multicast || CommunicationTypeEnumValue == EDMXCommunicationType::Unicast)
207     Объявляет — const FDMXOutputPortSharedPtr OutputPort = FindOutputPortByName(PortName);
209     Если (OutputPort.IsValid())
211       Если (const IDMXProtocolPtr Protocol = OutputPort->GetProtocol())
213         Если (Protocol->GetOutputPortCommunicationTypes().Contains(CommunicationTypeEnumValue))
215           Вызывает DMX_OVERRIDE_OUTPUTPORT_VAR(CommunicationType, PortName, CommunicationTypeEnumValue)
```

<a id="sym-873605"></a>

## UE::DMX::DMXOutputPort::Private::ConsoleCommands::__anon868b3b200502

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 229 · function

```
UE::DMX::DMXOutputPort::Private::ConsoleCommands::__anon868b3b200502(const TArray<FString>& Args)
```

Лямбда AST · строки 229–252

```
228 Захват лямбды — []
230 Объявляет — constexpr int32 MinNumExpectedArgs = 2;
231 Если (!VerifyConsoleCommandArguments(TEXT("DMX.SetOutputPortTimeToLive"), MinNumExpectedArgs, Args))
233   Завершает вызов без значения
236 Объявляет — const FString& PortName = Args[0];
237 Объявляет — const FString& TTLValueString = Args[1];
239 Объявляет — uint8 TTLValue;
240 Если (LexTryParseString<uint8>(TTLValue, *TTLValueString))
242   Объявляет — const FDMXOutputPortSharedPtr OutputPort = FindOutputPortByName(PortName);
244   Если (OutputPort.IsValid())
246     Если (const IDMXProtocolPtr Protocol = OutputPort->GetProtocol())
248       Вызывает DMX_OVERRIDE_OUTPUTPORT_VAR(TimeToLive, PortName, TTLValue)
```

<a id="sym-873606"></a>

## UE::DMX::DMXOutputPort::Private::ConsoleCommands::__anon868b3b200602

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 260 · function

```
UE::DMX::DMXOutputPort::Private::ConsoleCommands::__anon868b3b200602(const TArray<FString>& Args)
```

Лямбда AST · строки 260–280

```
259 Захват лямбды — []
261 Объявляет — constexpr int32 MinNumExpectedArgs = 2;
262 Если (!VerifyConsoleCommandArguments(TEXT("DMX.SetOutputPortDeviceAddress"), MinNumExpectedArgs, Args))
264   Вызывает UE_LOGF(LogDMXProtocol, Log, "================================================")
266   Вызывает UE_LOGF(LogDMXProtocol, Log, "Logging available Local Network Interface Card IP Addresses:")
267   Объявляет — const TArray<TSharedPtr<FString>> AvailableIPAddresses = FDMXProtocolUtils::GetLocalNetworkInterfaceCardIPs();
268   Цикл — for (int32 IPAddressIndex = 0; IPAddressIndex < AvailableIPAddresses.Num(); IPAddressIndex++)
270     Вызывает UE_LOGF(LogDMXProtocol, Log, "%i: %ls", IPAddressIndex, *(*AvailableIPAddresses[IPAddressIndex]))
272   Вызывает UE_LOGF(LogDMXProtocol, Log, "================================================")
273   Завершает вызов без значения
276 Объявляет — const FString& PortName = Args[0];
277 Объявляет — const FString& DeviceAddressValue = Args[1];
279 Вызывает DMX_OVERRIDE_OUTPUTPORT_VAR(DeviceAddress, PortName, DeviceAddressValue)
```

<a id="sym-873607"></a>

## UE::DMX::DMXOutputPort::Private::ConsoleCommands::__anon868b3b200702

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 288 · function

```
UE::DMX::DMXOutputPort::Private::ConsoleCommands::__anon868b3b200702(const TArray<FString>& Args)
```

Лямбда AST · строки 288–304

```
287 Захват лямбды — []
289 Объявляет — constexpr int32 MinNumExpectedArgs = 2;
290 Если (!VerifyConsoleCommandArguments(TEXT("DMX.SetOutputPortDestinationAddresses"), MinNumExpectedArgs, Args))
292   Завершает вызов без значения
295 Объявляет — const FString& PortName = Args[0];
296 Объявляет — TArray<FDMXOutputPortDestinationAddress> DestinationAddressesValue;
297 Цикл — for (int32 ArgIndex = 1; ArgIndex < Args.Num(); ArgIndex++)
299   Объявляет — const FDMXOutputPortDestinationAddress Address = FDMXOutputPortDestinationAddress(Args[ArgIndex]);
300   Вызывает DestinationAddressesValue.Add(Address)
303 Вызывает DMX_OVERRIDE_OUTPUTPORT_VAR(DestinationAddresses, PortName, DestinationAddressesValue)
```

<a id="sym-873608"></a>

## UE::DMX::DMXOutputPort::Private::ConsoleCommands::__anon868b3b200802

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 312 · function

```
UE::DMX::DMXOutputPort::Private::ConsoleCommands::__anon868b3b200802(const TArray<FString>& Args)
```

Лямбда AST · строки 312–323

```
311 Захват лямбды — []
313 Объявляет — constexpr int32 MinNumExpectedArgs = 2;
314 Если (!VerifyConsoleCommandArguments(TEXT("DMX.SetOutputPortInputIntoEngine"), MinNumExpectedArgs, Args))
316   Завершает вызов без значения
319 Объявляет — const FString& PortName = Args[0];
320 Объявляет — const bool bLoopbackToEngine = Args[1] == TEXT("1") || Args[1].Equals(TEXT("true"), ESearchCase::IgnoreCase);
322 Вызывает DMX_OVERRIDE_OUTPUTPORT_VAR(bLoopbackToEngine, PortName, bLoopbackToEngine)
```

<a id="sym-873609"></a>

## UE::DMX::DMXOutputPort::Private::ConsoleCommands::__anon868b3b200902

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 331 · function

```
UE::DMX::DMXOutputPort::Private::ConsoleCommands::__anon868b3b200902(const TArray<FString>& Args)
```

Лямбда AST · строки 331–366

```
330 Захват лямбды — []
332 Объявляет — constexpr int32 MinNumExpectedArgs = 2;
333 Если (!VerifyConsoleCommandArguments(TEXT("DMX.SetOutputPortLocalUniverseStart"), MinNumExpectedArgs, Args))
335   Завершает вызов без значения
338 Объявляет — const FString& PortName = Args[0];
339 Объявляет — const FDMXOutputPortSharedPtr OutputPort = FindOutputPortByName(PortName);
341 Если (OutputPort.IsValid())
343   Если (const IDMXProtocolPtr& Protocol = OutputPort->GetProtocol())
345     Объявляет — const FString& LocalUniverseStartValueString = Args[1];
346     Объявляет — int32 LocalUniverseStartValue;
347     Если (LexTryParseString<int32>(LocalUniverseStartValue, *LocalUniverseStartValueString))
349       Объявляет — const int32 NumUniverses = OutputPort->GetLocalUniverseEnd() - OutputPort->GetLocalUniverseStart() + 1;
351       Объявляет — const int32 ExternUniverseStart = OutputPort->ConvertLocalToExternUniverseID(LocalUniverseStartValue);
352       Объявляет — const int32 ExternUniverseEnd = OutputPort->ConvertLocalToExternUniverseID(LocalUniverseStartValue + NumUniverses - 1);
354       Если (Protocol->IsValidUniverseID(ExternUniverseStart) && Protocol->IsValidUniverseID(ExternUniverseEnd))
357         Вызывает DMX_OVERRIDE_OUTPUTPORT_VAR(LocalUniverseStart, PortName, LocalUniverseStartValue)
359       Иначе
361         Вызывает UE_LOGF(LogDMXProtocol, Warning, "Console command DMX.SetOutputPortLocalUniverseStart failed. Local Universe Start '%ls' along with Num Universes '%i' results in a Universe range that is not supported by the Protocol of the Port.", *LocalUniverseStartValueString, NumUniverses)
```

<a id="sym-873610"></a>

## UE::DMX::DMXOutputPort::Private::ConsoleCommands::__anon868b3b200a02

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 374 · function

```
UE::DMX::DMXOutputPort::Private::ConsoleCommands::__anon868b3b200a02(const TArray<FString>& Args)
```

Лямбда AST · строки 374–410

```
373 Захват лямбды — []
375 Объявляет — constexpr int32 MinNumExpectedArgs = 2;
376 Если (!VerifyConsoleCommandArguments(TEXT("DMX.SetOutputPortNumUniverses"), MinNumExpectedArgs, Args))
378   Завершает вызов без значения
381 Объявляет — const FString& PortName = Args[0];
382 Объявляет — const FDMXOutputPortSharedPtr OutputPort = FindOutputPortByName(PortName);
384 Если (OutputPort.IsValid())
386   Если (const IDMXProtocolPtr& Protocol = OutputPort->GetProtocol())
388     Объявляет — const FString& NumUniversesValueString = Args[1];
389     Объявляет — int32 NumUniversesValue;
390     Если (LexTryParseString<int32>(NumUniversesValue, *NumUniversesValueString))
392       Объявляет — const int32 LocalUniverseStart = OutputPort->GetLocalUniverseStart();
394       Объявляет — const int32 ExternUniverseStart = OutputPort->ConvertLocalToExternUniverseID(LocalUniverseStart);
395       Объявляет — const int32 ExternUniverseEnd = ExternUniverseStart + NumUniversesValue - 1;
397       Если (NumUniversesValue > 0 && Protocol->IsValidUniverseID(ExternUniverseStart) && Protocol->IsValidUniverseID(ExternUniverseEnd))
401         Вызывает DMX_OVERRIDE_OUTPUTPORT_VAR(NumUniverses, PortName, NumUniversesValue)
403       Иначе
405         Вызывает UE_LOGF(LogDMXProtocol, Warning, "Console command DMX.SetOutputPortNumUniverses failed. Local Universe Start '%i' along with Num Universes '%ls' results in a Universe range that is not supported by the Protocol of the Port.", LocalUniverseStart, *NumUniversesValueString)
```

<a id="sym-873611"></a>

## UE::DMX::DMXOutputPort::Private::ConsoleCommands::__anon868b3b200b02

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 418 · function

```
UE::DMX::DMXOutputPort::Private::ConsoleCommands::__anon868b3b200b02(const TArray<FString>& Args)
```

Лямбда AST · строки 418–452

```
417 Захват лямбды — []
419 Объявляет — constexpr int32 MinNumExpectedArgs = 2;
420 Если (!VerifyConsoleCommandArguments(TEXT("DMX.SetOutputPortExternUniverseStart"), MinNumExpectedArgs, Args))
422   Завершает вызов без значения
425 Объявляет — const FString& PortName = Args[0];
426 Объявляет — const FDMXOutputPortSharedPtr OutputPort = FindOutputPortByName(PortName);
429 Если (OutputPort.IsValid())
431   Если (const IDMXProtocolPtr& Protocol = OutputPort->GetProtocol())
433     Объявляет — const FString& ExternUniverseStartValueString = Args[1];
434     Объявляет — int32 ExternUniverseStartValue;
435     Если (LexTryParseString<int32>(ExternUniverseStartValue, *ExternUniverseStartValueString))
437       Объявляет — const int32 NumUniverses = OutputPort->GetLocalUniverseEnd() - OutputPort->GetLocalUniverseStart() + 1;
438       Объявляет — const int32 ExternUniverseEnd = ExternUniverseStartValue + NumUniverses - 1;
440       Если (Protocol->IsValidUniverseID(ExternUniverseStartValue) && Protocol->IsValidUniverseID(ExternUniverseEnd))
443         Вызывает DMX_OVERRIDE_OUTPUTPORT_VAR(ExternUniverseStart, PortName, ExternUniverseStartValue)
445       Иначе
447         Вызывает UE_LOGF(LogDMXProtocol, Warning, "Console command DMX.SetOutputPortExternUniverseStart failed. Extern Universe Start '%ls' along with Num Universes '%i' results in a Universe range that is not supported by the Protocol of the Port.", *ExternUniverseStartValueString, NumUniverses)
```

<a id="sym-873612"></a>

## UE::DMX::DMXOutputPort::Private::ConsoleCommands::__anon868b3b200c02

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 460 · function

```
UE::DMX::DMXOutputPort::Private::ConsoleCommands::__anon868b3b200c02(const TArray<FString>& Args)
```

Лямбда AST · строки 460–474

```
459 Захват лямбды — []
461 Объявляет — constexpr int32 MinNumExpectedArgs = 2;
462 Если (!VerifyConsoleCommandArguments(TEXT("DMX.SetOutputPortPriority"), MinNumExpectedArgs, Args))
464   Завершает вызов без значения
467 Объявляет — const FString& PortName = Args[0];
468 Объявляет — const FString& PriorityValueString = Args[1];
469 Объявляет — int32 PriorityValue;
470 Если (LexTryParseString<int32>(PriorityValue, *PriorityValueString))
472   Вызывает DMX_OVERRIDE_OUTPUTPORT_VAR(Priority, PortName, PriorityValue)
```

<a id="sym-873613"></a>

## UE::DMX::DMXOutputPort::Private::ConsoleCommands::__anon868b3b200d02

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 482 · function

```
UE::DMX::DMXOutputPort::Private::ConsoleCommands::__anon868b3b200d02(const TArray<FString>& Args)
```

Лямбда AST с фрагментами · строки 482–523

```
481 Захват лямбды — []
483 Объявляет — constexpr int32 MinNumExpectedArgs = 2;
484 Если (!VerifyConsoleCommandArguments(TEXT("DMX.SetOutputPortDelay"), MinNumExpectedArgs, Args))
486   Завершает вызов без значения
489 Объявляет — const FString& PortName = Args[0];
490 Объявляет — const FString& DelayValueString = Args[1];
491 Объявляет — double DelayValue;
492 Если (LexTryParseString<double>(DelayValue, *DelayValueString))
494   Объявляет — FFrameRate NewFrameRate = FFrameRate(1, 1);
497   Если (Args.Num() == 3)
499     Объявляет — const FString& DelayFrameRateString = Args[2];
501     Объявляет — TValueOrError<FFrameRate, FExpressionError> ParseResult = ParseFrameRate(*DelayFrameRateString);
502     Если (ParseResult.IsValid())
504       Записывает в NewFrameRate значение ParseResult.GetValue()
506     Иначе
508       Вызывает UE_LOGF(LogDMXProtocol, Warning, "Could not parse frame rate from console command DMX.SetOutputPortDelay. Note, not all decimal numbers are supported. E.g. 0.345s needs to be written as 345/1000.")
512   Если (DelayValue >= 0.0)
514     Объявляет — const FDMXOutputPortSharedPtr OutputPort = FindOutputPortByName(PortName);
516     Если (OutputPort.IsValid())
518       Вызывает DMX_OVERRIDE_OUTPUTPORT_VAR(DelayFrameRate, PortName, NewFrameRate)
519       Вызывает DMX_OVERRIDE_OUTPUTPORT_VAR(Delay, PortName, DelayValue)
```

<a id="sym-873614"></a>

## UE::DMX::DMXOutputPort::Private::ConsoleCommands::__anon868b3b200e02

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 531 · function

```
UE::DMX::DMXOutputPort::Private::ConsoleCommands::__anon868b3b200e02(const TArray<FString>& Args)
```

Лямбда AST · строки 531–558

```
530 Захват лямбды — []
532 Объявляет — constexpr int32 MinNumExpectedArgs = 1;
533 Если (!VerifyConsoleCommandArguments(TEXT("DMX.ResetOutputPortToProjectSettings"), MinNumExpectedArgs, Args))
535   Завершает вызов без значения
538 Объявляет — const FString& PortName = Args[0];
539 Объявляет — const FDMXOutputPortSharedPtr OutputPort = FindOutputPortByName(PortName);
541 Если (OutputPort.IsValid())
543   Объявляет — const UDMXProtocolSettings* ProtocolSettings = GetDefault<UDMXProtocolSettings>();
544   Если (ProtocolSettings)
546     Объявляет — const FDMXOutputPortConfig* PortConfigPtr = ProtocolSettings->OutputPortConfigs.FindByPredicate([OutputPort](const FDMXOutputPortConfig& OutputPortConfig) { return OutputPortConfig.GetPortGuid() == OutputPort->GetPortGuid(); });
551     Если (PortConfigPtr)
553       Объявляет — FDMXOutputPortConfig PortConfig = *PortConfigPtr;
554       Вызывает OutputPort->UpdateFromConfig(PortConfig)
```

<a id="sym-873615"></a>

## UE::DMX::DMXOutputPort::Private::ConsoleCommands::__anon868b3b200e02::__anon868b3b200f02

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 547 · function

```
UE::DMX::DMXOutputPort::Private::ConsoleCommands::__anon868b3b200e02::__anon868b3b200f02(const FDMXOutputPortConfig& OutputPortConfig)
```

Лямбда AST · строки 547–549

```
546 Захват лямбды — [OutputPort]
548 Возвращает OutputPortConfig.GetPortGuid() == OutputPort->GetPortGuid()
```

<a id="sym-873616"></a>

## FDMXOutputPort::CreateFromConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 563 · function

```
FDMXOutputPortSharedRef FDMXOutputPort::CreateFromConfig(FDMXOutputPortConfig & OutputPortConfig)
```

AST · строки 563–595

```
565 Вызывает checkf(IsInGameThread(), TEXT("Only game-thread can create ports."))
568 Вызывает check(OutputPortConfig.GetPortGuid().IsValid())
570 Объявляет — FDMXOutputPortSharedRef NewOutputPort = MakeShared<FDMXOutputPort, ESPMode::ThreadSafe>();
572 Записывает в NewOutputPort->SendDMXEvent значение FPlatformProcess::GetSynchEventFromPool()
573 Вызывает check(NewOutputPort->SendDMXEvent != nullptr)
575 Записывает в NewOutputPort->PortGuid значение OutputPortConfig.GetPortGuid()
577 Объявляет — UDMXProtocolSettings* Settings = GetMutableDefault<UDMXProtocolSettings>();
578 Вызывает check(Settings)
580 Записывает в NewOutputPort->SendRate значение Settings->SendingRefreshRate
581 Вызывает NewOutputPort->CommunicationDeterminator.SetSendEnabled(Settings->IsSendDMXEnabled())
582 Вызывает NewOutputPort->CommunicationDeterminator.SetReceiveEnabled(Settings->IsReceiveDMXEnabled())
584 Вызывает Settings->GetOnSendingRefresRateChanged().AddThreadSafeSP(NewOutputPort, &FDMXOutputPort::OnSendingRefreshRateChanged)
585 Вызывает Settings->GetOnSetSendDMXEnabled().AddThreadSafeSP(NewOutputPort, &FDMXOutputPort::OnSetSendDMXEnabled)
586 Вызывает Settings->GetOnSetReceiveDMXEnabled().AddThreadSafeSP(NewOutputPort, &FDMXOutputPort::OnSetReceiveDMXEnabled)
587 Вызывает NewOutputPort->UpdateFromConfig(OutputPortConfig)
589 Объявляет — const FString SenderThreadName = FString(TEXT("DMXOutputPort_")) + OutputPortConfig.GetPortName();
590 Записывает в NewOutputPort->Thread значение FRunnableThread::Create(&NewOutputPort.Get(), *SenderThreadName, 0U, TPri_TimeCritical, FPlatformAffinity::GetPoolThreadMask())
592 Вызывает UE_LOGF(LogDMXProtocol, VeryVerbose, "Created output port %ls", *NewOutputPort->PortName)
594 Возвращает NewOutputPort
```

<a id="sym-873617"></a>

## FDMXOutputPort::~FDMXOutputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 597 · function

```
FDMXOutputPort::~FDMXOutputPort()
```

AST · строки 597–612

```
600 Вызывает check(DMXSenderArray.Num() == 0)
602 Если (Thread)
604   Вызывает Thread->Kill(true)
605   Операция — delete Thread
608 Вызывает FPlatformProcess::ReturnSynchEventToPool(SendDMXEvent)
609 Записывает в SendDMXEvent значение nullptr
611 Вызывает UE_LOGF(LogDMXProtocol, VeryVerbose, "Destroyed output port %ls", *PortName)
```

<a id="sym-873618"></a>

## FDMXOutputPort::MakeOutputPortConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 614 · function

```
FDMXOutputPortConfig FDMXOutputPort::MakeOutputPortConfig() const
```

AST · строки 614–637

```
616 Вызывает checkf(IsInGameThread(), TEXT("Only game-thread can read port configs."))
618 Объявляет — const FScopeLock Lock(&SendDMXMutex);
620 Объявляет — FDMXOutputPortConfigParams Params;
621 Записывает в Params.PortName значение PortName
622 Записывает в Params.ProtocolName значение Protocol.IsValid() ? Protocol->GetProtocolName() : NAME_None
623 Записывает в Params.CommunicationType значение CommunicationType
624 Записывает в Params.bAutoCompleteDeviceAddressEnabled значение bAutoCompleteDeviceAddressEnabled
625 Записывает в Params.AutoCompleteDeviceAddress значение AutoCompleteDeviceAddress
626 Записывает в Params.DeviceAddress значение DeviceAddress
627 Записывает в Params.DestinationAddresses значение DestinationAddresses
628 Записывает в Params.bLoopbackToEngine значение CommunicationDeterminator.IsLoopbackToEngineEnabled()
629 Записывает в Params.LocalUniverseStart значение LocalUniverseStart
630 Записывает в Params.NumUniverses значение NumUniverses
631 Записывает в Params.ExternUniverseStart значение ExternUniverseStart
632 Записывает в Params.Priority значение Priority
633 Записывает в Params.Delay значение DelaySeconds * DelayFrameRate.AsDecimal()
634 Записывает в Params.DelayFrameRate значение DelayFrameRate
636 Возвращает FDMXOutputPortConfig(PortGuid, Params)
```

<a id="sym-873619"></a>

## FDMXOutputPort::UpdateFromConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 639 · function

```
void FDMXOutputPort::UpdateFromConfig(FDMXOutputPortConfig & InOutOutputPortConfig,bool bForceUpdateRegistrationWithProtocol)
```

AST · строки 639–745

```
641 Вызывает checkf(IsInGameThread(), TEXT("Only game-thread can update a port from a config."))
643 Объявляет — const FScopeLock Lock(&SendDMXMutex);
646 Вызывает InOutOutputPortConfig.MakeValid()
649 Объявляет — const FDMXOutputPortConfig& OutputPortConfig = InOutOutputPortConfig;
652 Объявляет — const UDMXProtocolSettings* ProtocolSettings = GetDefault<UDMXProtocolSettings>();
653 Объявляет — const bool bConfigIsInProjectSettings = ProtocolSettings->OutputPortConfigs.ContainsByPredicate([&OutputPortConfig](const FDMXOutputPortConfig& Other) { return OutputPortConfig.GetPortGuid() == Other.GetPortGuid(); });
656 Вызывает ensureAlwaysMsgf(bConfigIsInProjectSettings, TEXT("Can only use configs with a guid that corresponds to a config in project settings"))
659 Объявляет — const bool bNeedsUpdateRegistration = [this, &OutputPortConfig, bForceUpdateRegistrationWithProtocol]() { if (bForceUpdateRegistrationWithProtocol) { return true; } if (IsRegistered() != CommunicationDeterminator.IsSendDMXEnabled()) { return true; } FName ProtocolName = Protocol.IsValid() ? Protocol->GetProtocolName() : NAME_None; if (ProtocolName == OutputPortConfig.GetProtocolName() && bAutoCompleteDeviceAddressEnabled == OutputPortConfig.IsAutoCompleteDeviceAddressEnabled() && AutoCompleteDeviceAddress == OutputPortConfig.GetAutoCompleteDeviceAddress() && DeviceAddress == OutputPortConfig.GetDeviceAddress() && DestinationAddresses == OutputPortConfig.GetDestinationAddresses() && CommunicationType == OutputPortConfig.GetCommunicationType() && Priority == OutputPortConfig.GetPriority() && DelaySeconds == OutputPortConfig.GetDelay() * OutputPortConfig.GetDelayFrameRate().AsDecimal() && TimeToLive == OutputPortConfig.GetTimeToLive()) { return false; } return true; }();
690 Если (bNeedsUpdateRegistration)
692   Если (IsRegistered())
694     Вызывает Unregister()
698 Записывает в Protocol значение IDMXProtocol::Get(OutputPortConfig.GetProtocolName())
701 Объявляет — const FGuid& ConfigPortGuid = OutputPortConfig.GetPortGuid();
702 Вызывает check(PortGuid.IsValid())
703 Записывает в PortGuid значение ConfigPortGuid
705 Записывает в CommunicationType значение OutputPortConfig.GetCommunicationType()
706 Записывает в TimeToLive значение OutputPortConfig.GetTimeToLive()
707 Записывает в bAutoCompleteDeviceAddressEnabled значение OutputPortConfig.IsAutoCompleteDeviceAddressEnabled()
708 Записывает в AutoCompleteDeviceAddress значение OutputPortConfig.GetAutoCompleteDeviceAddress()
709 Записывает в DeviceAddress значение OutputPortConfig.GetDeviceAddress()
710 Записывает в DestinationAddresses значение OutputPortConfig.GetDestinationAddresses()
711 Записывает в LocalUniverseStart значение OutputPortConfig.GetLocalUniverseStart()
712 Записывает в NumUniverses значение OutputPortConfig.GetNumUniverses()
713 Записывает в ExternUniverseStart значение OutputPortConfig.GetExternUniverseStart()
714 Записывает в PortName значение OutputPortConfig.GetPortName()
715 Записывает в Priority значение OutputPortConfig.GetPriority()
716 Записывает в DelaySeconds значение OutputPortConfig.GetDelay() / OutputPortConfig.GetDelayFrameRate().AsDecimal()
717 Записывает в DelayFrameRate значение OutputPortConfig.GetDelayFrameRate()
719 Вызывает CommunicationDeterminator.SetLoopbackToEngine(OutputPortConfig.NeedsLoopbackToEngine())
722 Если (bPendingRegistration)
724   Завершает вызов без значения
726 Записывает в bPendingRegistration значение true
728 Вызывает AsyncTask(ENamedThreads::GameThread, [bNeedsUpdateRegistration, WeakThis = AsWeak(), this]() { if (!WeakThis.IsValid()) { return; } // Re-register the port if required if (bNeedsUpdateRegistration) { Register(); } bPendingRegistration = false; OnPortUpdated.Broadcast(); })
```

<a id="sym-873620"></a>

## FDMXOutputPort::UpdateFromConfig::__anon868b3b201002

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 653 · function

```
FDMXOutputPort::UpdateFromConfig::__anon868b3b201002(const FDMXOutputPortConfig& Other)
```

Лямбда AST · строки 653–655

```
653 Захват лямбды — [&OutputPortConfig]
654 Возвращает OutputPortConfig.GetPortGuid() == Other.GetPortGuid()
```

<a id="sym-873621"></a>

## FDMXOutputPort::UpdateFromConfig::__anon868b3b201102

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 660 · function

```
FDMXOutputPort::UpdateFromConfig::__anon868b3b201102()
```

Лямбда AST · строки 660–687

```
659 Захват лямбды — [this, &OutputPortConfig, bForceUpdateRegistrationWithProtocol]
661 Если (bForceUpdateRegistrationWithProtocol)
663   Возвращает true
666 Если (IsRegistered() != CommunicationDeterminator.IsSendDMXEnabled())
668   Возвращает true
671 Объявляет — FName ProtocolName = Protocol.IsValid() ? Protocol->GetProtocolName() : NAME_None;
673 Если (ProtocolName == OutputPortConfig.GetProtocolName() && bAutoCompleteDeviceAddressEnabled == OutputPortConfig.IsAutoCompleteDeviceAddressEnabled() && AutoCompleteDeviceAddress == OutputPortConfig.GetAutoCompleteDeviceAddress() && DeviceAddress == OutputPortConfig.GetDeviceAddress() && DestinationAddresses == OutputPortConfig.GetDestinationAddresses() && CommunicationType == OutputPortConfig.GetCommunicationType() && Priority == OutputPortConfig.GetPriority() && DelaySeconds == OutputPortConfig.GetDelay() * OutputPortConfig.GetDelayFrameRate().AsDecimal() && TimeToLive == OutputPortConfig.GetTimeToLive())
683   Возвращает false
686 Возвращает true
```

<a id="sym-873622"></a>

## FDMXOutputPort::UpdateFromConfig::__anon868b3b201202

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 729 · function

```
FDMXOutputPort::UpdateFromConfig::__anon868b3b201202()
```

Лямбда AST · строки 729–744

```
728 Захват лямбды — [bNeedsUpdateRegistration, WeakThis = AsWeak(), this]
730 Если (!WeakThis.IsValid())
732   Завершает вызов без значения
736 Если (bNeedsUpdateRegistration)
738   Вызывает Register()
741 Записывает в bPendingRegistration значение false
743 Вызывает OnPortUpdated.Broadcast()
```

<a id="sym-873623"></a>

## FDMXOutputPort::GetPortGuid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 747 · function

```
const FGuid & FDMXOutputPort::GetPortGuid() const
```

Границы Ctags · строки 747–751

```
749 Вызывает check(PortGuid.IsValid())
750 Возвращает PortGuid
```

<a id="sym-873624"></a>

## FDMXOutputPort::ClearBuffers

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 753 · function

```
void FDMXOutputPort::ClearBuffers()
```

AST · строки 753–770

```
757 Вызывает checkf(IsInGameThread(), TEXT("Only the game-thread can ever clear buffers."))
759 Объявляет — const FScopeLock Lock(&SendDMXMutex);
761 Вызывает ExternUniverseToLatestSignalMap_GameThread.Reset()
762 Вызывает ExternUniverseToLatestSignalMap_PortThread.Reset()
764 Вызывает SignalFragments.Empty()
766 Перебор — for (const TSharedRef<FDMXRawListener>& RawListener : RawListeners)
768   Вызывает RawListener->ClearBuffer()
```

<a id="sym-873625"></a>

## FDMXOutputPort::GetDestinationAddresses

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 772 · function

```
TArray<FString> FDMXOutputPort::GetDestinationAddresses() const
```

AST · строки 772–784

```
774 Объявляет — const FScopeLock Lock(&SendDMXMutex);
776 Объявляет — TArray<FString> Result;
777 Вызывает Result.Reserve(DestinationAddresses.Num())
778 Перебор — for (const FDMXOutputPortDestinationAddress& DestinationAddress : DestinationAddresses)
780   Вызывает Result.Add(DestinationAddress.DestinationAddressString)
783 Возвращает Result
```

<a id="sym-873626"></a>

## FDMXOutputPort::GameThreadGetDMXSignal

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 786 · function

```
bool FDMXOutputPort::GameThreadGetDMXSignal(int32 LocalUniverseID,FDMXSignalSharedPtr & OutDMXSignal,bool bEvenIfNotLoopbackToEngine)
```

AST · строки 786–804

```
788 Вызывает check(IsInGameThread())
790 Объявляет — const bool bNeedsLoopbackToEngine = CommunicationDeterminator.NeedsLoopbackToEngine();
791 Если (bNeedsLoopbackToEngine || bEvenIfNotLoopbackToEngine)
793   Объявляет — int32 ExternUniverseID = ConvertLocalToExternUniverseID(LocalUniverseID);
795   Объявляет — const FDMXSignalSharedPtr* SignalPtr = ExternUniverseToLatestSignalMap_GameThread.Find(ExternUniverseID);
796   Если (SignalPtr)
798     Записывает в OutDMXSignal значение *SignalPtr
799     Возвращает true
803 Возвращает false
```

<a id="sym-873627"></a>

## FDMXOutputPort::GameThreadGetDMXSignalFromRemoteUniverse

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 806 · function

```
bool FDMXOutputPort::GameThreadGetDMXSignalFromRemoteUniverse(FDMXSignalSharedPtr & OutDMXSignal,int32 RemoteUniverseID,bool bEvenIfNotLoopbackToEngine)
```

AST · строки 806–823

```
809 Вызывает check(IsInGameThread())
811 Объявляет — const bool bNeedsLoopbackToEngine = CommunicationDeterminator.NeedsLoopbackToEngine();
812 Если (bNeedsLoopbackToEngine || bEvenIfNotLoopbackToEngine)
814   Объявляет — const FDMXSignalSharedPtr* SignalPtr = ExternUniverseToLatestSignalMap_GameThread.Find(RemoteUniverseID);
815   Если (SignalPtr)
817     Записывает в OutDMXSignal значение *SignalPtr
818     Возвращает true
822 Возвращает false
```

<a id="sym-873628"></a>

## FDMXOutputPort::IsRegistered

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 825 · function

```
bool FDMXOutputPort::IsRegistered() const
```

AST · строки 825–828

```
827 Возвращает bRegistered
```

<a id="sym-873629"></a>

## FDMXOutputPort::AddRawListener

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 830 · function

```
void FDMXOutputPort::AddRawListener(TSharedRef<FDMXRawListener> InRawListener)
```

AST · строки 830–837

```
832 Объявляет — const FScopeLock Lock(&SendDMXMutex);
834 Вызывает check(!RawListeners.Contains(InRawListener))
836 Вызывает RawListeners.Add(InRawListener)
```

<a id="sym-873630"></a>

## FDMXOutputPort::RemoveRawListener

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 839 · function

```
void FDMXOutputPort::RemoveRawListener(TSharedRef<FDMXRawListener> InRawListenerToRemove)
```

AST · строки 839–844

```
841 Объявляет — const FScopeLock Lock(&SendDMXMutex);
843 Вызывает RawListeners.Remove(InRawListenerToRemove)
```

<a id="sym-873631"></a>

## FDMXOutputPort::SendDMX

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 846 · function

```
void FDMXOutputPort::SendDMX(int32 LocalUniverseID,const TMap<int32,uint8> & ChannelToValueMap)
```

AST · строки 846–892

```
848 Объявляет — using namespace UE::DMX;
849 Вызывает checkf(IsInGameThread(), TEXT("Only the game-thread can Send from a DMX Output Port."))
851 Если (IsLocalUniverseInPortRange(LocalUniverseID))
854   Объявляет — const bool bNeedsSendDMX = CommunicationDeterminator.NeedsSendDMX();
855   Объявляет — const bool bNeedsLoopbackToEngine = CommunicationDeterminator.NeedsLoopbackToEngine();
858   Если (bNeedsSendDMX || bNeedsLoopbackToEngine)
860     Объявляет — const int32 ExternUniverseID = ConvertLocalToExternUniverseID(LocalUniverseID);
862     Объявляет — const double SendTime = FPlatformTime::Seconds() + DelaySeconds;
865     Объявляет — const TSharedPtr<FDMXSignalFragment> Fragment = MakeShared<FDMXSignalFragment>(ExternUniverseID, ChannelToValueMap, SendTime);
866     Вызывает SignalFragments.Enqueue(Fragment)
869     Объявляет — const FDMXSignalSharedPtr& Signal = ExternUniverseToLatestSignalMap_GameThread.FindOrAdd(ExternUniverseID, MakeShared<FDMXSignal, ESPMode::ThreadSafe>());
871     Ветка препроцессора — #if WITH_EDITOR
873       Если (FDMXConflictMonitor* ConflictMonitor = FDMXConflictMonitor::Get())
875         Вызывает ConflictMonitor->MonitorOutboundDMX(SharedThis(this), LocalUniverseID, ChannelToValueMap)
879     Перебор — for (const TTuple<int32, uint8>& ChannelValueKvp : ChannelToValueMap)
881       Объявляет — int32 ChannelIndex = ChannelValueKvp.Key - 1;
884       Если (Signal->ChannelData.IsValidIndex(ChannelIndex))
886         Записывает в Signal->Timestamp значение SendTime
887         Записывает в Signal->ChannelData[ChannelIndex] значение ChannelValueKvp.Value
```

<a id="sym-873632"></a>

## FDMXOutputPort::SendDMXToRemoteUniverse

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 894 · function

```
void FDMXOutputPort::SendDMXToRemoteUniverse(const TMap<int32,uint8> & ChannelToValueMap,int32 RemoteUniverse)
```

AST · строки 894–932

```
897 Вызывает check(IsInGameThread())
899 Если (IsExternUniverseInPortRange(RemoteUniverse))
901   Объявляет — const bool bNeedsSendDMX = CommunicationDeterminator.NeedsSendDMX();
902   Объявляет — const bool bNeedsLoopbackToEngine = CommunicationDeterminator.NeedsLoopbackToEngine();
905   Если (bNeedsSendDMX || bNeedsLoopbackToEngine)
907     Объявляет — const double SendTime = FPlatformTime::Seconds() + DelaySeconds;
910     Объявляет — const TSharedPtr<FDMXSignalFragment> Fragment = MakeShared<FDMXSignalFragment>(RemoteUniverse, ChannelToValueMap, SendTime);
911     Вызывает SignalFragments.Enqueue(Fragment)
913     Если (bNeedsLoopbackToEngine)
916       Объявляет — const FDMXSignalSharedPtr& Signal = ExternUniverseToLatestSignalMap_GameThread.FindOrAdd(RemoteUniverse, MakeShared<FDMXSignal, ESPMode::ThreadSafe>());
918       Перебор — for (const TTuple<int32, uint8>& ChannelValueKvp : ChannelToValueMap)
920         Объявляет — int32 ChannelIndex = ChannelValueKvp.Key - 1;
923         Если (Signal->ChannelData.IsValidIndex(ChannelIndex))
925           Записывает в Signal->Timestamp значение SendTime
926           Записывает в Signal->ChannelData[ChannelIndex] значение ChannelValueKvp.Value
```

<a id="sym-873633"></a>

## FDMXOutputPort::Register

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 934 · function

```
bool FDMXOutputPort::Register()
```

AST · строки 934–957

```
936 Вызывает checkf(IsInGameThread(), TEXT("Only Game Thread can register output ports."))
938 Объявляет — const FScopeLock Lock(&SendDMXMutex);
940 Если (Protocol.IsValid() && IsValidPortSlow() && CommunicationDeterminator.IsSendDMXEnabled() && !FDMXPortManager::Get().AreProtocolsSuspended())
942   Записывает в DMXSenderArray значение Protocol->RegisterOutputPort(SharedThis(this))
944   Если (DMXSenderArray.Num() > 0)
946     Вызывает CommunicationDeterminator.SetHasValidSender(true)
947     Записывает в bRegistered значение true
949     Возвращает true
953 Вызывает CommunicationDeterminator.SetHasValidSender(false)
954 Записывает в bRegistered значение false
956 Возвращает false
```

<a id="sym-873634"></a>

## FDMXOutputPort::Unregister

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 959 · function

```
void FDMXOutputPort::Unregister()
```

AST · строки 959–977

```
961 Вызывает checkf(IsInGameThread(), TEXT("Only Game Thread can unregister output ports."))
963 Объявляет — const FScopeLock Lock(&SendDMXMutex);
965 Если (IsRegistered())
967   Если (Protocol.IsValid())
969     Вызывает Protocol->UnregisterOutputPort(SharedThis(this))
972   Вызывает DMXSenderArray.Reset()
975 Вызывает CommunicationDeterminator.SetHasValidSender(false)
976 Записывает в bRegistered значение false
```

<a id="sym-873635"></a>

## FDMXOutputPort::OnSendingRefreshRateChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 979 · function

```
void FDMXOutputPort::OnSendingRefreshRateChanged()
```

AST · строки 979–983

```
981 Объявляет — const UDMXProtocolSettings* ProtocolSettings = GetDefault< UDMXProtocolSettings>();
982 Записывает в SendRate значение ProtocolSettings->SendingRefreshRate
```

<a id="sym-873636"></a>

## FDMXOutputPort::OnSetSendDMXEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 985 · function

```
void FDMXOutputPort::OnSetSendDMXEnabled(bool bEnabled)
```

AST · строки 985–993

```
987 Вызывает checkf(IsInGameThread(), TEXT("Only the game thread can enable and disable send DMX."))
989 Вызывает CommunicationDeterminator.SetSendEnabled(bEnabled)
991 Объявляет — FDMXOutputPortConfig Config = MakeOutputPortConfig();
992 Вызывает UpdateFromConfig(Config)
```

<a id="sym-873637"></a>

## FDMXOutputPort::OnSetReceiveDMXEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 995 · function

```
void FDMXOutputPort::OnSetReceiveDMXEnabled(bool bEnabled)
```

AST · строки 995–1003

```
997 Вызывает checkf(IsInGameThread(), TEXT("Only the game thread can enable and disable send DMX."))
999 Вызывает CommunicationDeterminator.SetReceiveEnabled(bEnabled)
1001 Объявляет — FDMXOutputPortConfig Config = MakeOutputPortConfig();
1002 Вызывает UpdateFromConfig(Config)
```

<a id="sym-873638"></a>

## FDMXOutputPort::Init

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 1005 · function

```
bool FDMXOutputPort::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1005–1008

```
1007 Возвращает true
```

<a id="sym-873639"></a>

## FDMXOutputPort::Run

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 1010 · function

```
uint32 FDMXOutputPort::Run()
```

AST · строки 1010–1035

```
1012 Цикл с условием — while (!bStopping)
1014   Объявляет — const double StartTime = FPlatformTime::Seconds();
1015   Если (IsEngineExitRequested())
1018     Выходит из ближайшего цикла или switch — break;
1021   Вызывает ProcessSendDMX()
1023   Объявляет — const double Interval = 1.0 / SendRate;
1024   Объявляет — const double EndTime = FPlatformTime::Seconds();
1025   Объявляет — const double Elapsed = EndTime - StartTime;
1027   Если (Interval > Elapsed)
1029     Объявляет — const FTimespan WaitTimespan = FTimespan::FromSeconds(Interval - Elapsed);
1030     Вызывает SendDMXEvent->Wait(WaitTimespan)
1034 Возвращает 0
```

<a id="sym-873640"></a>

## FDMXOutputPort::Stop

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 1037 · function

```
void FDMXOutputPort::Stop()
```

AST · строки 1037–1046

```
1039 Записывает в bStopping значение true
1042 Если (SendDMXEvent)
1044   Вызывает SendDMXEvent->Trigger()
```

<a id="sym-873641"></a>

## FDMXOutputPort::Exit

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 1048 · function

```
void FDMXOutputPort::Exit()
```

AST · строки 1048–1050

```
1049 Пустое тело функции.
```

<a id="sym-873642"></a>

## FDMXOutputPort::Tick

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 1052 · function

```
void FDMXOutputPort::Tick()
```

Передаёт управление ProcessSendDMX без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1052–1055

```
1054 Вызывает ProcessSendDMX()
```

<a id="sym-873643"></a>

## FDMXOutputPort::GetSingleThreadInterface

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 1057 · function

```
FSingleThreadRunnable * FDMXOutputPort::GetSingleThreadInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1057–1060

```
1059 Возвращает this
```

<a id="sym-873644"></a>

## FDMXOutputPort::ProcessSendDMX

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPort.cpp, строка 1062 · function

```
void FDMXOutputPort::ProcessSendDMX()
```

AST · строки 1062–1134

```
1065 Объявляет — const double Now = FPlatformTime::Seconds();
1068 Объявляет — const FScopeLock Lock(&SendDMXMutex);
1071 Цикл — for (;;)
1073   Объявляет — TSharedPtr<FDMXSignalFragment, ESPMode::ThreadSafe> OldestFragment;
1074   Если (SignalFragments.Peek(OldestFragment))
1076     Если (OldestFragment->SendTime <= Now)
1078       Объявляет — const FDMXSignalSharedPtr& Signal = ExternUniverseToLatestSignalMap_PortThread.FindOrAdd(OldestFragment->ExternUniverseID, MakeShared<FDMXSignal, ESPMode::ThreadSafe>());
1081       Перебор — for (const TTuple<int32, uint8>& ChannelValueKvp : OldestFragment->ChannelToValueMap)
1083         Объявляет — int32 ChannelIndex = ChannelValueKvp.Key - 1;
1085         Если (Signal->ChannelData.IsValidIndex(ChannelIndex))
1087           Записывает в Signal->ChannelData[ChannelIndex] значение ChannelValueKvp.Value
1091       Записывает в Signal->ExternUniverseID значение OldestFragment->ExternUniverseID
1092       Записывает в Signal->Timestamp значение Now
1093       Записывает в Signal->Priority значение Priority
1096       Вызывает SignalFragments.Pop()
1098       Переходит к следующей итерации — continue;
1101     Выходит из ближайшего цикла или switch — break;
1104   Выходит из ближайшего цикла или switch — break;
1108 Объявляет — const bool bNeedsSendDMX = CommunicationDeterminator.NeedsSendDMX();
1110 Перебор — for (const TTuple<int32, FDMXSignalSharedPtr>& UniverseToSignalPair : ExternUniverseToLatestSignalMap_PortThread)
1112   Если (UniverseToSignalPair.Value->Timestamp <= Now)
1116     Записывает в UniverseToSignalPair.Value->Timestamp значение Now + 1.0
1119     Если (bNeedsSendDMX)
1121       Перебор — for (const TSharedPtr<IDMXSender>& DMXSender : DMXSenderArray)
1123         Вызывает DMXSender->SendDMXSignal(UniverseToSignalPair.Value.ToSharedRef())
1128     Перебор — for (const TSharedRef<FDMXRawListener>& RawListener : RawListeners)
1130       Вызывает RawListener->EnqueueSignal(this, UniverseToSignalPair.Value.ToSharedRef())
```

<a id="sym-873645"></a>

## FDMXOutputPortConfigParams::FDMXOutputPortConfigParams

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPortConfig.cpp, строка 13 · function

```
FDMXOutputPortConfigParams::FDMXOutputPortConfigParams(const FDMXOutputPortConfig & OutputPortConfig)
```

AST · строки 13–29

```
14 Инициализирует — : PortName(OutputPortConfig.GetPortName()) , ProtocolName(OutputPortConfig.GetProtocolName()) , CommunicationType(OutputPortConfig.GetCommunicationType()) , TimeToLive(OutputPortConfig.GetTimeToLive()) , bAutoCompleteDeviceAddressEnabled(OutputPortConfig.IsAutoCompleteDeviceAddressEnabled()) , AutoCompleteDeviceAddress(OutputPortConfig.GetAutoCompleteDeviceAddress()) , DeviceAddress(OutputPortConfig.GetDeviceAddress()) , DestinationAddresses(OutputPortConfig.GetDestinationAddresses()) , bLoopbackToEngine(OutputPortConfig.NeedsLoopbackToEngine()) , LocalUniverseStart(OutputPortConfig.GetLocalUniverseStart()) , NumUniverses(OutputPortConfig.GetNumUniverses()) , ExternUniverseStart(OutputPortConfig.GetExternUniverseStart()) , Priority(OutputPortConfig.GetPriority()) , Delay(OutputPortConfig.GetDelay()) , DelayFrameRate(OutputPortConfig.GetDelayFrameRate())
29 Пустое тело функции.
```

<a id="sym-873646"></a>

## FDMXOutputPortConfig::FDMXOutputPortConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPortConfig.cpp, строка 32 · function

```
FDMXOutputPortConfig::FDMXOutputPortConfig()
```

AST · строки 32–35

```
33 Инициализирует — : DelayFrameRate(FFrameRate(1.0, 1.0)) // Default delay frame rate to 1.0 (default to Seconds) , PortGuid(FGuid::NewGuid())
35 Пустое тело функции.
```

<a id="sym-873647"></a>

## FDMXOutputPortConfig::FDMXOutputPortConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPortConfig.cpp, строка 37 · function

```
FDMXOutputPortConfig::FDMXOutputPortConfig(const FGuid & InPortGuid)
```

AST · строки 37–46

```
38 Инициализирует — : DelayFrameRate(FFrameRate(1.0, 1.0)) // Default delay frame rate to 1.0 (default to Seconds) , PortGuid(InPortGuid)
42 Вызывает check(FModuleManager::Get().IsModuleLoaded("DMXProtocol"))
43 Вызывает check(PortGuid.IsValid())
45 Вызывает MakeValid()
```

<a id="sym-873648"></a>

## FDMXOutputPortConfig::FDMXOutputPortConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPortConfig.cpp, строка 48 · function

```
FDMXOutputPortConfig::FDMXOutputPortConfig(const FGuid & InPortGuid,const FDMXOutputPortConfigParams & InitializationData)
```

AST с фрагментами · строки 48–73

```
49 Инициализирует — : PortName(InitializationData.PortName) , ProtocolName(InitializationData.ProtocolName) , CommunicationType(InitializationData.CommunicationType) , TimeToLive(InitializationData.TimeToLive) , bAutoCompleteDeviceAddressEnabled(InitializationData.bAutoCompleteDeviceAddressEnabled) , AutoCompleteDeviceAddress(InitializationData.AutoCompleteDeviceAddress) , DeviceAddress(InitializationData.DeviceAddress) , DestinationAddresses(InitializationData.DestinationAddresses) , bLoopbackToEngine(InitializationData.bLoopbackToEngine) , LocalUniverseStart(InitializationData.LocalUniverseStart) , NumUniverses(InitializationData.NumUniverses) , ExternUniverseStart(InitializationData.ExternUniverseStart) , Priority(InitializationData.Priority) , Delay(InitializationData.Delay) , DelayFrameRate(InitializationData.DelayFrameRate) , PortGuid(InPortGuid)
67 Вызывает check(FModuleManager::Get().IsModuleLoaded("DMXProtocol"))
69 Вызывает check(PortGuid.IsValid())
70 Вызывает check(!ProtocolName.IsNone())
72 Вызывает MakeValid()
```

<a id="sym-873649"></a>

## FDMXOutputPortConfig::MakeValid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPortConfig.cpp, строка 75 · function

```
void FDMXOutputPortConfig::MakeValid()
```

AST · строки 75–147

```
77 Если (!ensureAlwaysMsgf(PortGuid.IsValid(), TEXT("Invalid GUID for Input Port %s. Generating a new one. Blueprint nodes referencing the port will no longer be functional."), *PortName))
79   Записывает в PortGuid значение FGuid::NewGuid()
83 Объявляет — IDMXProtocolPtr Protocol = IDMXProtocol::Get(ProtocolName);
84 Если (!Protocol.IsValid())
86   Объявляет — const TArray<FName> ProtocolNames = IDMXProtocol::GetProtocolNames();
87   Если (ProtocolNames.Num() > 0)
89     Записывает в ProtocolName значение ProtocolNames[0]
90     Записывает в Protocol значение IDMXProtocol::Get(ProtocolName)
93   Если (!Protocol.IsValid())
97     Вызывает UE_LOGF(LogDMXProtocol, Log, "No protocol specified for Output Port %ls. The Port can be used for internal loopback only.", *PortName)
98     Завершает вызов без значения
102 Если (Protocol.IsValid())
105   Записывает в ExternUniverseStart значение Protocol->MakeValidUniverseID(ExternUniverseStart)
108   Записывает в LocalUniverseStart значение LocalUniverseStart < 1 ? 1 : LocalUniverseStart
111   Объявляет — const int64 MaxNumUniverses = Protocol->GetMaxUniverseID() - Protocol->GetMinUniverseID() + 1;
112   Объявляет — const int64 DesiredNumUniverses = NumUniverses > MaxNumUniverses ? MaxNumUniverses : NumUniverses;
113   Объявляет — const int64 DesiredLocalUniverseEnd = static_cast<int64>(LocalUniverseStart) + DesiredNumUniverses - 1;
115   Если (DesiredLocalUniverseEnd > TNumericLimits<int32>::Max())
117     Записывает в NumUniverses значение TNumericLimits<int32>::Max() - DesiredLocalUniverseEnd
121   Объявляет — TArray<EDMXCommunicationType> CommunicationTypes = Protocol->GetOutputPortCommunicationTypes();
122   Если (!CommunicationTypes.Contains(CommunicationType))
124     Если (CommunicationTypes.Num() > 0)
126       Записывает в CommunicationType значение CommunicationTypes[0]
128     Иначе
131       Записывает в CommunicationType значение EDMXCommunicationType::InternalOnly
137 Если (Delay < 0.0)
139   Записывает в Delay значение 0.0
142 Если (PortName.IsEmpty())
144   Объявляет — UDMXProtocolSettings* ProtocolSettings = GetMutableDefault<UDMXProtocolSettings>();
145   Записывает в PortName значение ProtocolSettings->GetUniqueOutputPortName()
```

<a id="sym-873650"></a>

## FDMXOutputPortConfig::Upgrade

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPortConfig.cpp, строка 149 · function

```
void FDMXOutputPortConfig::Upgrade()
```

AST · строки 149–155

```
151 Ветка препроцессора — #if WITH_EDITOR
153   Записывает в bIsExternUnivereStartEditable значение ExternUniverseStart != LocalUniverseStart
```

<a id="sym-873651"></a>

## FDMXOutputPortConfig::GetDeviceAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXOutputPortConfig.cpp, строка 157 · function

```
FString FDMXOutputPortConfig::GetDeviceAddress() const
```

AST · строки 157–180

```
160 Объявляет — const FString DMXOutputPortCommandLine = FString::Printf(TEXT("dmxoutputportip=%s:"), *PortName);
161 Объявляет — FString OverrideIP;
162 Вызывает FParse::Value(FCommandLine::Get(), *DMXOutputPortCommandLine, OverrideIP)
163 Если (!OverrideIP.IsEmpty())
165   Возвращает OverrideIP
169 Если (bAutoCompleteDeviceAddressEnabled)
171   Объявляет — FString NetworkInterfaceCardIPAddress;
172   Если (FDMXProtocolUtils::FindLocalNetworkInterfaceCardIPAddress(AutoCompleteDeviceAddress, NetworkInterfaceCardIPAddress))
174     Возвращает NetworkInterfaceCardIPAddress
179 Возвращает DeviceAddress
```

<a id="sym-873652"></a>

## FDMXPort::IsLocalUniverseInPortRange

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPort.cpp, строка 15 · function

```
bool FDMXPort::IsLocalUniverseInPortRange(int32 LocalUniverse) const
```

AST · строки 15–24

```
17 Если (LocalUniverse >= LocalUniverseStart && LocalUniverse <= LocalUniverseStart + NumUniverses - 1)
20   Возвращает true
23 Возвращает false
```

<a id="sym-873653"></a>

## FDMXPort::IsExternUniverseInPortRange

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPort.cpp, строка 26 · function

```
bool FDMXPort::IsExternUniverseInPortRange(int32 ExternUniverse) const
```

AST · строки 26–35

```
28 Если (ExternUniverse >= ExternUniverseStart && ExternUniverse <= ExternUniverseStart + NumUniverses - 1)
31   Возвращает true
34 Возвращает false
```

<a id="sym-873654"></a>

## FDMXPort::GetExternUniverseOffset

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPort.cpp, строка 37 · function

```
int32 FDMXPort::GetExternUniverseOffset() const
```

AST · строки 37–40

```
39 Возвращает ExternUniverseStart - LocalUniverseStart
```

<a id="sym-873655"></a>

## FDMXPort::ConvertExternToLocalUniverseID

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPort.cpp, строка 42 · function

```
int32 FDMXPort::ConvertExternToLocalUniverseID(int32 ExternUniverseID) const
```

AST · строки 42–45

```
44 Возвращает ExternUniverseID - GetExternUniverseOffset()
```

<a id="sym-873656"></a>

## FDMXPort::ConvertLocalToExternUniverseID

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPort.cpp, строка 47 · function

```
int32 FDMXPort::ConvertLocalToExternUniverseID(int32 LocalUniverseID) const
```

AST · строки 47–50

```
49 Возвращает LocalUniverseID + GetExternUniverseOffset()
```

<a id="sym-873657"></a>

## FDMXPort::IsValidPortSlow

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPort.cpp, строка 52 · function

```
bool FDMXPort::IsValidPortSlow() const
```

AST · строки 52–71

```
54 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
55 Объявляет — TSharedPtr<FInternetAddr> IPInternetAddr = SocketSubsystem->CreateInternetAddr();
57 Если (ExternUniverseStart < Protocol->GetMinUniverseID())
59   Вызывает UE_LOGF(LogDMXProtocol, Warning, "Cannot create DMX Port: Resulting First Universe %i is smaller than Protocol Min %i.", ExternUniverseStart, Protocol->GetMinUniverseID())
60   Возвращает false
63 Объявляет — const int32 ExternUniverseEnd = ExternUniverseStart + NumUniverses - 1;
64 Если (ExternUniverseEnd > Protocol->GetMaxUniverseID())
66   Вызывает UE_LOGF(LogDMXProtocol, Warning, "Cannot create DMX Port: Resulting Last Universe %i is bigger than Protocol Max %i.", ExternUniverseEnd, Protocol->GetMinUniverseID())
67   Возвращает false
70 Возвращает true
```

<a id="sym-873658"></a>

## FDMXPortManager::~FDMXPortManager

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 17 · function

```
FDMXPortManager::~FDMXPortManager()
```

AST · строки 17–33

```
19 Вызывает checkf(!CurrentManager.IsValid(), TEXT("ShutdownManager was not called"))
24 Перебор — for (const FDMXInputPortSharedRef& InputPort : InputPorts)
26   Вызывает InputPort->Unregister()
29 Перебор — for (const FDMXOutputPortSharedRef& OutputPort : OutputPorts)
31   Вызывает OutputPort->Unregister()
```

<a id="sym-873659"></a>

## FDMXPortManager::Get

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 35 · function

```
FDMXPortManager & FDMXPortManager::Get()
```

Границы Ctags · строки 35–42

```
37 Ветка препроцессора — #if UE_BUILD_DEBUG
38   Вызывает check(CurrentManager.IsValid())
41 Возвращает *CurrentManager
```

<a id="sym-873660"></a>

## FDMXPortManager::ClearBuffers

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 44 · function

```
void FDMXPortManager::ClearBuffers()
```

AST · строки 44–57

```
46 Перебор — for (const FDMXInputPortSharedRef& InputPort : FDMXPortManager::Get().GetInputPorts())
48   Вызывает InputPort->ClearBuffers()
51 Перебор — for (const FDMXOutputPortSharedRef& OutputPort : FDMXPortManager::Get().GetOutputPorts())
53   Вызывает OutputPort->ClearBuffers()
56 Вызывает OnBuffersClearedDelegate.Broadcast()
```

<a id="sym-873661"></a>

## FDMXPortManager::GetInputPortFromConfigChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 59 · function

```
FDMXInputPortSharedRef FDMXPortManager::GetInputPortFromConfigChecked(const FDMXInputPortConfig & InputPortConfig)
```

AST · строки 59–65

```
62 Вызывает check(InputPortConfig.GetPortGuid().IsValid())
64 Возвращает FindInputPortByGuidChecked(InputPortConfig.GetPortGuid())
```

<a id="sym-873662"></a>

## FDMXPortManager::GetOutputPortFromConfigChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 67 · function

```
FDMXOutputPortSharedRef FDMXPortManager::GetOutputPortFromConfigChecked(const FDMXOutputPortConfig & OutputPortConfig)
```

AST · строки 67–73

```
70 Вызывает check(OutputPortConfig.GetPortGuid().IsValid())
72 Возвращает FindOutputPortByGuidChecked(OutputPortConfig.GetPortGuid())
```

<a id="sym-873663"></a>

## FDMXPortManager::FindPortByGuid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 75 · function

```
FDMXPortSharedPtr FDMXPortManager::FindPortByGuid(const FGuid & PortGuid) const
```

AST · строки 75–98

```
77 Объявляет — const FDMXInputPortSharedRef* InputPortPtr = InputPorts.FindByPredicate([&PortGuid](const FDMXInputPortSharedRef& InputPort) { return InputPort->GetPortGuid() == PortGuid; });
82 Если (InputPortPtr)
84   Возвращает (*InputPortPtr)
87 Объявляет — const FDMXOutputPortSharedRef* OutputPortPtr = OutputPorts.FindByPredicate([&PortGuid](const FDMXOutputPortSharedRef& OutputPort) { return OutputPort->GetPortGuid() == PortGuid; });
92 Если (OutputPortPtr)
94   Возвращает (*OutputPortPtr)
97 Возвращает nullptr
```

<a id="sym-873664"></a>

## FDMXPortManager::FindPortByGuid::__anone771d56a0102

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 78 · function

```
FDMXPortManager::FindPortByGuid::__anone771d56a0102(const FDMXInputPortSharedRef& InputPort)
```

Лямбда AST · строки 78–80

```
78 Захват лямбды — [&PortGuid]
79 Возвращает InputPort->GetPortGuid() == PortGuid
```

<a id="sym-873665"></a>

## FDMXPortManager::FindPortByGuid::__anone771d56a0202

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 88 · function

```
FDMXPortManager::FindPortByGuid::__anone771d56a0202(const FDMXOutputPortSharedRef& OutputPort)
```

Лямбда AST · строки 88–90

```
88 Захват лямбды — [&PortGuid]
89 Возвращает OutputPort->GetPortGuid() == PortGuid
```

<a id="sym-873666"></a>

## FDMXPortManager::FindPortByGuidChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 100 · function

```
FDMXPortSharedRef FDMXPortManager::FindPortByGuidChecked(const FGuid & PortGuid) const
```

AST · строки 100–126

```
102 Объявляет — const FDMXInputPortSharedRef* InputPortPtr = InputPorts.FindByPredicate([&PortGuid](const FDMXInputPortSharedRef& InputPort) { return InputPort->GetPortGuid() == PortGuid; });
107 Если (InputPortPtr)
109   Возвращает (*InputPortPtr)
112 Объявляет — const FDMXOutputPortSharedRef* OutputPortPtr = OutputPorts.FindByPredicate([&PortGuid](const FDMXOutputPortSharedRef& OutputPort) { return OutputPort->GetPortGuid() == PortGuid; });
117 Если (OutputPortPtr)
119   Возвращает (*OutputPortPtr)
123 Вызывает checkNoEntry()
124 Объявляет — FDMXPortSharedPtr InvalidPtr;
125 Возвращает InvalidPtr.ToSharedRef()
```

<a id="sym-873667"></a>

## FDMXPortManager::FindPortByGuidChecked::__anone771d56a0302

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 103 · function

```
FDMXPortManager::FindPortByGuidChecked::__anone771d56a0302(const FDMXInputPortSharedRef& InputPort)
```

Лямбда AST · строки 103–105

```
103 Захват лямбды — [&PortGuid]
104 Возвращает InputPort->GetPortGuid() == PortGuid
```

<a id="sym-873668"></a>

## FDMXPortManager::FindPortByGuidChecked::__anone771d56a0402

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 113 · function

```
FDMXPortManager::FindPortByGuidChecked::__anone771d56a0402(const FDMXOutputPortSharedRef& OutputPort)
```

Лямбда AST · строки 113–115

```
113 Захват лямбды — [&PortGuid]
114 Возвращает OutputPort->GetPortGuid() == PortGuid
```

<a id="sym-873669"></a>

## FDMXPortManager::FindInputPortByGuid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 128 · function

```
FDMXInputPortSharedPtr FDMXPortManager::FindInputPortByGuid(const FGuid & PortGuid) const
```

AST · строки 128–141

```
130 Объявляет — const FDMXInputPortSharedRef* InputPortPtr = InputPorts.FindByPredicate([&PortGuid](const FDMXInputPortSharedRef& InputPort) { return InputPort->GetPortGuid() == PortGuid; });
135 Если (InputPortPtr)
137   Возвращает (*InputPortPtr)
140 Возвращает nullptr
```

<a id="sym-873670"></a>

## FDMXPortManager::FindInputPortByGuid::__anone771d56a0502

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 131 · function

```
FDMXPortManager::FindInputPortByGuid::__anone771d56a0502(const FDMXInputPortSharedRef& InputPort)
```

Лямбда AST · строки 131–133

```
131 Захват лямбды — [&PortGuid]
132 Возвращает InputPort->GetPortGuid() == PortGuid
```

<a id="sym-873671"></a>

## FDMXPortManager::FindInputPortByGuidChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 143 · function

```
FDMXInputPortSharedRef FDMXPortManager::FindInputPortByGuidChecked(const FGuid & PortGuid) const
```

AST · строки 143–159

```
145 Объявляет — const FDMXInputPortSharedRef* InputPortPtr = InputPorts.FindByPredicate([&PortGuid](const FDMXInputPortSharedRef& InputPort) { return InputPort->GetPortGuid() == PortGuid; });
150 Если (InputPortPtr)
152   Возвращает (*InputPortPtr)
156 Вызывает checkNoEntry()
157 Объявляет — FDMXInputPortSharedPtr InvalidPtr;
158 Возвращает InvalidPtr.ToSharedRef()
```

<a id="sym-873672"></a>

## FDMXPortManager::FindInputPortByGuidChecked::__anone771d56a0602

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 146 · function

```
FDMXPortManager::FindInputPortByGuidChecked::__anone771d56a0602(const FDMXInputPortSharedRef& InputPort)
```

Лямбда AST · строки 146–148

```
146 Захват лямбды — [&PortGuid]
147 Возвращает InputPort->GetPortGuid() == PortGuid
```

<a id="sym-873673"></a>

## FDMXPortManager::FindOutputPortByGuid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 161 · function

```
FDMXOutputPortSharedPtr FDMXPortManager::FindOutputPortByGuid(const FGuid & PortGuid) const
```

AST · строки 161–174

```
163 Объявляет — const FDMXOutputPortSharedRef* OutputPortPtr = OutputPorts.FindByPredicate([&PortGuid](const FDMXOutputPortSharedRef& OutputPort) { return OutputPort->GetPortGuid() == PortGuid; });
168 Если (OutputPortPtr)
170   Возвращает (*OutputPortPtr)
173 Возвращает nullptr
```

<a id="sym-873674"></a>

## FDMXPortManager::FindOutputPortByGuid::__anone771d56a0702

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 164 · function

```
FDMXPortManager::FindOutputPortByGuid::__anone771d56a0702(const FDMXOutputPortSharedRef& OutputPort)
```

Лямбда AST · строки 164–166

```
164 Захват лямбды — [&PortGuid]
165 Возвращает OutputPort->GetPortGuid() == PortGuid
```

<a id="sym-873675"></a>

## FDMXPortManager::FindOutputPortByGuidChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 176 · function

```
FDMXOutputPortSharedRef FDMXPortManager::FindOutputPortByGuidChecked(const FGuid & PortGuid) const
```

AST · строки 176–192

```
178 Объявляет — const FDMXOutputPortSharedRef* OutputPortPtr = OutputPorts.FindByPredicate([&PortGuid](const FDMXOutputPortSharedRef& OutputPort) { return OutputPort->GetPortGuid() == PortGuid; });
183 Если (OutputPortPtr)
185   Возвращает (*OutputPortPtr)
189 Вызывает checkNoEntry()
190 Объявляет — FDMXOutputPortSharedPtr InvalidPtr;
191 Возвращает InvalidPtr.ToSharedRef()
```

<a id="sym-873676"></a>

## FDMXPortManager::FindOutputPortByGuidChecked::__anone771d56a0802

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 179 · function

```
FDMXPortManager::FindOutputPortByGuidChecked::__anone771d56a0802(const FDMXOutputPortSharedRef& OutputPort)
```

Лямбда AST · строки 179–181

```
179 Захват лямбды — [&PortGuid]
180 Возвращает OutputPort->GetPortGuid() == PortGuid
```

<a id="sym-873677"></a>

## FDMXPortManager::UpdateFromProtocolSettings

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 194 · function

```
void FDMXPortManager::UpdateFromProtocolSettings(bool bForceUpdateRegistrationWithProtocol)
```

AST · строки 194–271

```
196 Объявляет — UDMXProtocolSettings* ProtocolSettings = GetMutableDefault<UDMXProtocolSettings>();
199 Объявляет — TArray<FDMXInputPortSharedRef> CachedInputPorts = InputPorts;
200 Перебор — for (const FDMXInputPortSharedRef& InputPort : CachedInputPorts)
202   Объявляет — const FGuid& PortGuid = InputPort->GetPortGuid();
203   Объявляет — const FDMXInputPortConfig* ExistingInputPortConfig = ProtocolSettings->InputPortConfigs.FindByPredicate([PortGuid](const FDMXInputPortConfig& InputPortConfig) { return InputPortConfig.GetPortGuid() == PortGuid; });
207   Если (!ExistingInputPortConfig && PortGuidsFromProtocolSettings.Contains(PortGuid))
211     Вызывает InputPort->Unregister()
213     Вызывает InputPorts.Remove(InputPort)
214     Вызывает PortGuidsFromProtocolSettings.Remove(PortGuid)
218 Объявляет — TArray<FDMXOutputPortSharedRef> CachedOutputPorts = OutputPorts;
219 Перебор — for (const FDMXOutputPortSharedRef& OutputPort : CachedOutputPorts)
221   Объявляет — const FGuid& PortGuid = OutputPort->GetPortGuid();
222   Объявляет — const FDMXOutputPortConfig* ExistingOutputPortConfig = ProtocolSettings->OutputPortConfigs.FindByPredicate([PortGuid](const FDMXOutputPortConfig& OutputPortConfig) { return OutputPortConfig.GetPortGuid() == PortGuid; });
226   Если (!ExistingOutputPortConfig && PortGuidsFromProtocolSettings.Contains(PortGuid))
230     Вызывает OutputPort->Unregister()
232     Вызывает OutputPorts.Remove(OutputPort)
233     Вызывает PortGuidsFromProtocolSettings.Remove(PortGuid)
238 Перебор — for (FDMXInputPortConfig& InputPortConfig : ProtocolSettings->InputPortConfigs)
240   Если (InputPortConfig.GetPortGuid().IsValid())
242     Объявляет — FDMXInputPortSharedRef InputPort = GetOrCreateInputPortFromConfig(InputPortConfig);
244     Вызывает InputPort->UpdateFromConfig(InputPortConfig, bForceUpdateRegistrationWithProtocol)
246     Вызывает PortGuidsFromProtocolSettings.AddUnique(InputPort->GetPortGuid())
248   Иначе
250     Вызывает UE_LOGF(LogDMXProtocol, Error, "Input Port '%ls' has no valid PortGUID and can no longer be used. If you changed the DefaultEngine.ini directly, please undo your changes. Otherwise please report the issue.", *InputPortConfig.GetPortName())
254 Перебор — for (FDMXOutputPortConfig& OutputPortConfig : ProtocolSettings->OutputPortConfigs)
256   Если (OutputPortConfig.GetPortGuid().IsValid())
258     Объявляет — FDMXOutputPortSharedRef OutputPort = GetOrCreateOutputPortFromConfig(OutputPortConfig);
260     Вызывает OutputPort->UpdateFromConfig(OutputPortConfig, bForceUpdateRegistrationWithProtocol)
262     Вызывает PortGuidsFromProtocolSettings.AddUnique(OutputPort->GetPortGuid())
264   Иначе
266     Вызывает UE_LOGF(LogDMXProtocol, Error, "Output Port '%ls' has no valid GUID and can no longer be used. If you changed the DefaultEngine.ini directly, please undo your changes. Otherwise please report the issue.", *OutputPortConfig.GetPortName())
270 Вызывает OnPortsChanged.Broadcast()
```

<a id="sym-873678"></a>

## FDMXPortManager::UpdateFromProtocolSettings::__anone771d56a0902

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 203 · function

```
FDMXPortManager::UpdateFromProtocolSettings::__anone771d56a0902(const FDMXInputPortConfig& InputPortConfig)
```

Лямбда AST · строки 203–205

```
203 Захват лямбды — [PortGuid]
204 Возвращает InputPortConfig.GetPortGuid() == PortGuid
```

<a id="sym-873679"></a>

## FDMXPortManager::UpdateFromProtocolSettings::__anone771d56a0a02

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 222 · function

```
FDMXPortManager::UpdateFromProtocolSettings::__anone771d56a0a02(const FDMXOutputPortConfig& OutputPortConfig)
```

Лямбда AST · строки 222–224

```
222 Захват лямбды — [PortGuid]
223 Возвращает OutputPortConfig.GetPortGuid() == PortGuid
```

<a id="sym-873680"></a>

## FDMXPortManager::SuspendProtocols

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 273 · function

```
void FDMXPortManager::SuspendProtocols()
```

AST · строки 273–287

```
275 Перебор — for (const FDMXInputPortSharedRef& InputPort : InputPorts)
277   Вызывает InputPort->Unregister()
280 Перебор — for (const FDMXOutputPortSharedRef& OutputPort : OutputPorts)
282   Вызывает OutputPort->Unregister()
286 Записывает в bProtocolsSuspended значение true
```

<a id="sym-873681"></a>

## FDMXPortManager::GetOrCreateInputPortFromConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 289 · function

```
FDMXInputPortSharedRef FDMXPortManager::GetOrCreateInputPortFromConfig(FDMXInputPortConfig & InputPortConfig)
```

AST · строки 289–306

```
292 Вызывает check(InputPortConfig.GetPortGuid().IsValid())
294 Объявляет — FDMXInputPortSharedPtr ExistingPort = FindInputPortByGuid(InputPortConfig.GetPortGuid());
295 Если (ExistingPort.IsValid())
297   Возвращает ExistingPort.ToSharedRef()
300 Объявляет — FDMXInputPortSharedRef NewInputPort = FDMXInputPort::CreateFromConfig(InputPortConfig);
301 Вызывает InputPorts.Add(NewInputPort)
303 Вызывает OnPortsChanged.Broadcast()
305 Возвращает NewInputPort
```

<a id="sym-873682"></a>

## FDMXPortManager::RemoveInputPortChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 308 · function

```
void FDMXPortManager::RemoveInputPortChecked(const FGuid & PortGuid)
```

AST · строки 308–312

```
310 Объявляет — FDMXInputPortSharedRef InputPort = FindInputPortByGuidChecked(PortGuid);
311 Вызывает InputPorts.Remove(InputPort)
```

<a id="sym-873683"></a>

## FDMXPortManager::GetOrCreateOutputPortFromConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 314 · function

```
FDMXOutputPortSharedRef FDMXPortManager::GetOrCreateOutputPortFromConfig(FDMXOutputPortConfig & OutputPortConfig)
```

AST · строки 314–331

```
317 Вызывает check(OutputPortConfig.GetPortGuid().IsValid())
319 Объявляет — FDMXOutputPortSharedPtr ExistingPort = FindOutputPortByGuid(OutputPortConfig.GetPortGuid());
320 Если (ExistingPort.IsValid())
322   Возвращает ExistingPort.ToSharedRef()
325 Объявляет — FDMXOutputPortSharedRef NewOutputPort = FDMXOutputPort::CreateFromConfig(OutputPortConfig);
326 Вызывает OutputPorts.Add(NewOutputPort)
328 Вызывает OnPortsChanged.Broadcast()
330 Возвращает NewOutputPort
```

<a id="sym-873684"></a>

## FDMXPortManager::RemoveOutputPortChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 333 · function

```
void FDMXPortManager::RemoveOutputPortChecked(const FGuid & PortGuid)
```

AST · строки 333–337

```
335 Объявляет — FDMXOutputPortSharedRef OutputPort = FindOutputPortByGuidChecked(PortGuid);
336 Вызывает OutputPorts.Remove(OutputPort)
```

<a id="sym-873685"></a>

## FDMXPortManager::StartupManager

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 339 · function

```
void FDMXPortManager::StartupManager()
```

AST · строки 339–345

```
341 Вызывает UE_LOGF(LogDMXProtocol, Verbose, "Starting up DMXPortManager")
343 Вызывает check(!CurrentManager.IsValid())
344 Записывает в CurrentManager значение MakeUnique<FDMXPortManager>()
```

<a id="sym-873686"></a>

## FDMXPortManager::ShutdownManager

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXPortManager.cpp, строка 347 · function

```
void FDMXPortManager::ShutdownManager()
```

AST · строки 347–352

```
349 Вызывает UE_LOGF(LogDMXProtocol, Verbose, "Shutting down DMXPortManager")
351 Вызывает CurrentManager.Reset()
```

<a id="sym-873687"></a>

## FDMXRawListener::FDMXRawListener

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXRawListener.cpp, строка 10 · function

```
FDMXRawListener::FDMXRawListener(TSharedRef<FDMXPort,ESPMode::ThreadSafe> InOwnerPort)
```

AST · строки 10–18

```
11 Инициализирует — : OwnerPort(InOwnerPort) , ExternUniverseOffset(InOwnerPort->GetExternUniverseOffset()) , bStopped(true) #if UE_BUILD_DEBUG , ProducerObj(nullptr) , ConsumerObj(nullptr)
18 Пустое тело функции.
```

<a id="sym-873688"></a>

## FDMXRawListener::~FDMXRawListener

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXRawListener.cpp, строка 20 · function

```
FDMXRawListener::~FDMXRawListener()
```

AST · строки 20–29

```
23 Вызывает check(bStopped)
25 Если (TSharedPtr<FDMXPort, ESPMode::ThreadSafe> PinnedOwnerPort = OwnerPort.Pin())
27   Вызывает PinnedOwnerPort->OnPortUpdated.RemoveAll(this)
```

<a id="sym-873689"></a>

## FDMXRawListener::Start

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXRawListener.cpp, строка 31 · function

```
void FDMXRawListener::Start()
```

AST · строки 31–40

```
33 Если (TSharedPtr<FDMXPort, ESPMode::ThreadSafe> PinnedOwnerPort = OwnerPort.Pin())
35   Вызывает PinnedOwnerPort->OnPortUpdated.AddSP(this, &FDMXRawListener::OnPortUpdated)
36   Вызывает PinnedOwnerPort->AddRawListener(AsShared())
38   Записывает в bStopped значение false
```

<a id="sym-873690"></a>

## FDMXRawListener::Stop

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXRawListener.cpp, строка 42 · function

```
void FDMXRawListener::Stop()
```

AST · строки 42–55

```
49 Если (FDMXPortSharedPtr PinnedOwnerPort = OwnerPort.Pin())
51   Вызывает PinnedOwnerPort->RemoveRawListener(AsShared())
54 Записывает в bStopped значение true
```

<a id="sym-873691"></a>

## FDMXRawListener::EnqueueSignal

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXRawListener.cpp, строка 57 · function

```
void FDMXRawListener::EnqueueSignal(void * Producer,const FDMXSignalSharedRef & Signal)
```

AST · строки 57–70

```
59 Ветка препроцессора — #if UE_BUILD_DEBUG
61   Если (!ProducerObj)
63     Записывает в ProducerObj значение Producer
65   Объявляет — FDMXPortSharedPtr PinnedOwnerPort = OwnerPort.Pin();
66   Вызывает checkf(PinnedOwnerPort.IsValid() && ProducerObj == PinnedOwnerPort.Get(), TEXT("More than one producer detected in FDMXRawListener::DequeueSignal."))
69 Вызывает RawBuffer.Enqueue(Signal)
```

<a id="sym-873692"></a>

## FDMXRawListener::DequeueSignal

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXRawListener.cpp, строка 72 · function

```
bool FDMXRawListener::DequeueSignal(void * Consumer,FDMXSignalSharedPtr & OutSignal,int32 & OutLocalUniverseID)
```

AST · строки 72–95

```
74 Ветка препроцессора — #if UE_BUILD_DEBUG
76   Если (!ConsumerObj)
78     Записывает в ConsumerObj значение Consumer
80   Вызывает checkf(ConsumerObj == Consumer, TEXT("More than one consumer detected in FDMXRawListener::DequeueSignal."))
83 Если (RawBuffer.Dequeue(OutSignal))
85   Записывает в OutLocalUniverseID значение OutSignal->ExternUniverseID - ExternUniverseOffset
89   Возвращает true
92 Записывает в OutSignal значение nullptr
93 Записывает в OutLocalUniverseID значение -1
94 Возвращает false
```

<a id="sym-873693"></a>

## FDMXRawListener::ClearBuffer

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXRawListener.cpp, строка 97 · function

```
void FDMXRawListener::ClearBuffer()
```

AST · строки 97–116

```
99 Если (IsInGameThread())
101   Вызывает RawBuffer.Empty()
103 Иначе
106   Объявляет — TPromise<bool> Promise;
107   Вызывает AsyncTask(ENamedThreads::GameThread, [&Promise, this]() { RawBuffer.Empty(); Promise.SetValue(true); })
114   Вызывает Promise.GetFuture().Get()
```

<a id="sym-873694"></a>

## FDMXRawListener::ClearBuffer::__anon3cfdccba0102

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXRawListener.cpp, строка 108 · function

```
FDMXRawListener::ClearBuffer::__anon3cfdccba0102()
```

Лямбда AST · строки 108–111

```
107 Захват лямбды — [&Promise, this]
109 Вызывает RawBuffer.Empty()
110 Вызывает Promise.SetValue(true)
```

<a id="sym-873695"></a>

## FDMXRawListener::OnPortUpdated

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXRawListener.cpp, строка 118 · function

```
void FDMXRawListener::OnPortUpdated()
```

AST · строки 118–124

```
120 Если (TSharedPtr<FDMXPort, ESPMode::ThreadSafe> PinnedOwnerPort = OwnerPort.Pin())
122   Записывает в ExternUniverseOffset значение PinnedOwnerPort->GetExternUniverseOffset()
```

<a id="sym-873696"></a>

## UE::DMX::Private::Trace::FDMXScopedSendDMXTrace::FDMXScopedSendDMXTrace

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXTrace.cpp, строка 17 · function

```
UE::DMX::Private::Trace::FDMXScopedSendDMXTrace::FDMXScopedSendDMXTrace(const FName & InUser)
```

AST · строки 17–26

```
18 Инициализирует — : User(InUser)
20 Вызывает SCOPE_CYCLE_COUNTER(STAT_DMXTrace)
22 Если (FDMXConflictMonitor* ConflictMonitor = FDMXConflictMonitor::Get())
24   Вызывает ConflictMonitor->TraceUser(User)
```

<a id="sym-873697"></a>

## UE::DMX::Private::Trace::FDMXScopedSendDMXTrace::~FDMXScopedSendDMXTrace

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Private/IO/DMXTrace.cpp, строка 28 · function

```
UE::DMX::Private::Trace::FDMXScopedSendDMXTrace::~FDMXScopedSendDMXTrace()
```

AST · строки 28–34

```
30 Если (FDMXConflictMonitor* ConflictMonitor = FDMXConflictMonitor::Get())
32   Вызывает ConflictMonitor->PopTrace(User)
```

<a id="sym-873698"></a>

## FDMXAttribute::operator ==

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXAttribute.h, строка 35 · function

```
bool FDMXAttribute::operator ==(const FDMXAttribute & Other) const
```

AST · строки 35–38

```
37 Возвращает Name.IsEqual(Other.Name) && Keywords.Equals(Other.Keywords)
```

<a id="sym-873699"></a>

## FDMXAttribute::operator !=

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXAttribute.h, строка 39 · function

```
bool FDMXAttribute::operator !=(const FDMXAttribute & Other) const
```

AST · строки 39–39

```
39 Возвращает !(*this == Other)
```

<a id="sym-873700"></a>

## FDMXAttribute::GetKeywords

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXAttribute.h, строка 41 · prototype

```
TArray<FString> FDMXAttribute::GetKeywords() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873473)

<a id="sym-873701"></a>

## FDMXAttribute::CleanupKeywords

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXAttribute.h, строка 44 · prototype

```
void FDMXAttribute::CleanupKeywords()
```

[Разбор связанной реализации](symbols-0874.md#sym-873474)

Комментарий исходника

```
cleanup the list of keywords using commas and removing spaces/tabs
```

<a id="sym-873702"></a>

## GetTypeHash

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXAttribute.h, строка 48 · function

```
uint32 GetTypeHash(const FDMXAttribute & Attribute)
```

Возвращает результат GetTypeHash с аргументами Attribute.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает GetTypeHash(Attribute.Name)
```

<a id="sym-873703"></a>

## FDMXAttributeName::FDMXAttributeName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXAttribute.h, строка 61 · prototype

```
FDMXAttributeName::FDMXAttributeName()
```

[Разбор связанной реализации](symbols-0874.md#sym-873465)

<a id="sym-873704"></a>

## FDMXAttributeName::FDMXAttributeName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXAttribute.h, строка 64 · prototype

```
FDMXAttributeName::FDMXAttributeName(const FDMXAttribute & InAttribute)
```

[Разбор связанной реализации](symbols-0874.md#sym-873466)

Комментарий исходника

```
Construct from an Attribute
```

<a id="sym-873705"></a>

## FDMXAttributeName::FDMXAttributeName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXAttribute.h, строка 67 · prototype

```
FDMXAttributeName::FDMXAttributeName(const FName & NameAttribute)
```

[Разбор связанной реализации](symbols-0874.md#sym-873467)

Комментарий исходника

```
Construct from an Attribute name
```

<a id="sym-873706"></a>

## FDMXAttributeName::SetFromName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXAttribute.h, строка 70 · prototype

```
void FDMXAttributeName::SetFromName(const FName & InName)
```

[Разбор связанной реализации](symbols-0874.md#sym-873468)

Комментарий исходника

```
~ FDMXNameListItem interface
```

<a id="sym-873707"></a>

## FDMXAttributeName::IsValid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXAttribute.h, строка 73 · function

```
bool FDMXAttributeName::IsValid() const
```

AST · строки 73–73

```
73 Возвращает !Name.IsNone()
```

<a id="sym-873708"></a>

## FDMXAttributeName::GetPredefinedValues

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXAttribute.h, строка 80 · prototype

```
TArray<FName> FDMXAttributeName::GetPredefinedValues()
```

[Разбор связанной реализации](symbols-0874.md#sym-873469)

Комментарий исходника

```
Returns the predefined values
```

<a id="sym-873709"></a>

## FDMXAttributeName::Serialize

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXAttribute.h, строка 83 · prototype

```
bool FDMXAttributeName::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0874.md#sym-873470)

Комментарий исходника

```
Custom serializer to maintain the upgrade path
```

<a id="sym-873710"></a>

## GetTypeHash

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXAttribute.h, строка 96 · function

```
uint32 GetTypeHash(const FDMXAttributeName & DMXNameListItem)
```

AST · строки 96–101

```
98 Объявляет — FString NameStr = DMXNameListItem.Name.ToString();
100 Возвращает FCrc::MemCrc32(*NameStr, sizeof(TCHAR) * NameStr.Len())
```

<a id="sym-873711"></a>

## operator ==

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXAttribute.h, строка 103 · function

```
bool operator ==(const FDMXAttributeName & V1,const FDMXAttributeName & V2)
```

Возвращает результат V1.Name.IsEqual с аргументами V2.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает V1.Name.IsEqual(V2.Name)
```

<a id="sym-873712"></a>

## operator !=

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXAttribute.h, строка 108 · function

```
bool operator !=(const FDMXAttributeName & V1,const FDMXAttributeName & V2)
```

AST · строки 108–111

```
110 Возвращает !V1.Name.IsEqual(V2.Name)
```

<a id="sym-873713"></a>

## UDMXAttributeNameConversions::Conv_DMXAttributeToString

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXAttribute.h, строка 121 · prototype

```
FString UDMXAttributeNameConversions::Conv_DMXAttributeToString(const FDMXAttributeName & InAttribute)
```

[Разбор связанной реализации](symbols-0874.md#sym-873471)

<a id="sym-873714"></a>

## UDMXAttributeNameConversions::Conv_DMXAttributeToName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXAttribute.h, строка 124 · prototype

```
FName UDMXAttributeNameConversions::Conv_DMXAttributeToName(const FDMXAttributeName & InAttribute)
```

[Разбор связанной реализации](symbols-0874.md#sym-873472)

<a id="sym-873715"></a>

## FDMXConversions::UnsignedInt32ToByteArray

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXConversions.h, строка 24 · function

```
TArray<uint8> FDMXConversions::UnsignedInt32ToByteArray(T Value,EDMXFixtureSignalFormat SignalFormat,bool bLSBOrder)
```

AST · строки 24–42

```
26 Объявляет — const uint8 NumBytes = GetSizeOfSignalFormat(SignalFormat);
30 Объявляет — const uint8 ByteIndexStep = bLSBOrder ? 1 : -1;
31 Объявляет — uint8 OutByteIndex = bLSBOrder ? 0 : NumBytes - 1;
33 Объявляет — TArray<uint8> Bytes;
34 Вызывает Bytes.AddUninitialized(NumBytes)
35 Цикл — for (uint8 ValueByte = 0; ValueByte < NumBytes; ++ValueByte)
37   Записывает в Bytes[OutByteIndex] значение (Value >> 8 * ValueByte) & 0xFF
38   Обновляет OutByteIndex операцией += с ByteIndexStep
41 Возвращает Bytes
```

<a id="sym-873716"></a>

## FDMXConversions::NormalizedDMXValueToByteArray

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXConversions.h, строка 46 · function

```
TArray<uint8> FDMXConversions::NormalizedDMXValueToByteArray(T NormalizedValue,EDMXFixtureSignalFormat SignalFormat,bool bLSBOrder)
```

AST · строки 46–55

```
48 Записывает в NormalizedValue значение FMath::Clamp(NormalizedValue, 0.f, 1.f)
49 Объявляет — uint32 Value = FMath::Floor<uint32>(TNumericLimits<uint32>::Max() * static_cast<double>(NormalizedValue));
52 Записывает в Value значение Value >> ((3 - static_cast<uint8>(SignalFormat)) * 8)
54 Возвращает UnsignedInt32ToByteArray(Value, SignalFormat, bLSBOrder)
```

<a id="sym-873717"></a>

## FDMXConversions::GetSizeOfSignalFormat

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXConversions.h, строка 58 · prototype

```
uint8 FDMXConversions::GetSizeOfSignalFormat(EDMXFixtureSignalFormat SignalFormat)
```

[Разбор связанной реализации](symbols-0874.md#sym-873475)

Комментарий исходника

```
Returns the number of Bytes the Signal Format uses
```

<a id="sym-873718"></a>

## FDMXConversions::GetSignalFormatMaxValue

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXConversions.h, строка 66 · prototype

```
uint32 FDMXConversions::GetSignalFormatMaxValue(EDMXFixtureSignalFormat SignalFormat)
```

[Разбор связанной реализации](symbols-0874.md#sym-873476)

Комментарий исходника

```
Returns the Max Value the Data Type can take

@param DataType		The Signal Format in quesion.
@return				The Max Value of the Data Type, e.g. 255 for EDMXFixtureSignalFormat::E8Bit.
```

<a id="sym-873719"></a>

## FDMXConversions::ClampValueBySignalFormat

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXConversions.h, строка 69 · prototype

```
uint32 FDMXConversions::ClampValueBySignalFormat(uint32 Value,EDMXFixtureSignalFormat SignalFormat)
```

[Разбор связанной реализации](symbols-0874.md#sym-873477)

Комментарий исходника

```
Clamps the Value to be in value range of the Signal Format
```

<a id="sym-873720"></a>

## FDMXConversions::ClampValueBySignalFormat

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXConversions.h, строка 71 · prototype

```
uint32 FDMXConversions::ClampValueBySignalFormat(T Value,EDMXFixtureSignalFormat SignalFormat)
```

Явное объявление · строки 71–71

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-873721"></a>

## FDMXConversions::FDMXConversions

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXConversions.h, строка 74 · prototype

```
FDMXConversions::FDMXConversions()
```

Явное объявление · строки 74–74

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-873722"></a>

## FDMXNameListItem::~FDMXNameListItem

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXNameListItem.h, строка 93 · prototype

```
FDMXNameListItem::~FDMXNameListItem()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-873723"></a>

## FDMXNameListItem::GetName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXNameListItem.h, строка 100 · function

```
FName FDMXNameListItem::GetName() const
```

AST · строки 100–100

```
100 Возвращает Name
```

<a id="sym-873724"></a>

## FDMXNameListItem::SetFromName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXNameListItem.h, строка 103 · function

```
void FDMXNameListItem::SetFromName(const FName & InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–103

```
103 Записывает в Name значение InName
```

<a id="sym-873725"></a>

## FDMXNameListItem::IsNone

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXNameListItem.h, строка 106 · function

```
bool FDMXNameListItem::IsNone() const
```

Возвращает результат Name.IsNone без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает Name.IsNone()
```

<a id="sym-873726"></a>

## FDMXNameListItem::SetToNone

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXNameListItem.h, строка 109 · function

```
void FDMXNameListItem::SetToNone()
```

Выполняет присваивание Name из NAME_None. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–109

```
109 Записывает в Name значение NAME_None
```

<a id="sym-873727"></a>

## UDMXProtocolBlueprintLibrary::SetSendDMXEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolBlueprintLibrary.h, строка 26 · prototype

```
void UDMXProtocolBlueprintLibrary::SetSendDMXEnabled(bool bSendDMXEnabled=true,bool bAffectEditor=false)
```

[Разбор связанной реализации](symbols-0874.md#sym-873478)

Комментарий исходника

```
Sets if DMX is sent to the network
@param bSendDMXEnabled		If true, sends DMX packets to the output ports, else ignores all send calls globally.
@param bAffectEditor			If true, affects the editor.
```

<a id="sym-873728"></a>

## UDMXProtocolBlueprintLibrary::IsSendDMXEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolBlueprintLibrary.h, строка 33 · prototype

```
bool UDMXProtocolBlueprintLibrary::IsSendDMXEnabled()
```

[Разбор связанной реализации](symbols-0874.md#sym-873479)

Комментарий исходника

```
Returns whether send DMX to the network is enabled globally.
@return		If true, DMX is sent to the Network
```

<a id="sym-873729"></a>

## UDMXProtocolBlueprintLibrary::SetReceiveDMXEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolBlueprintLibrary.h, строка 41 · prototype

```
void UDMXProtocolBlueprintLibrary::SetReceiveDMXEnabled(bool bReceiveDMXEnabled=true,bool bAffectEditor=false)
```

[Разбор связанной реализации](symbols-0874.md#sym-873480)

Комментарий исходника

```
Sets if DMX is received from the network
@param bReceiveDMXEnabled	If true, receives inbound DMX packets on the input ports, else ignores them, globally.
@param bAffectEditor			If true, affects the editor.
```

<a id="sym-873730"></a>

## UDMXProtocolBlueprintLibrary::IsReceiveDMXEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolBlueprintLibrary.h, строка 48 · prototype

```
bool UDMXProtocolBlueprintLibrary::IsReceiveDMXEnabled()
```

[Разбор связанной реализации](symbols-0874.md#sym-873481)

Комментарий исходника

```
Returns whether Receive DMX from the network is enabled globally.
@return		If true, DMX is received from the Network
```

<a id="sym-873731"></a>

## UDMXProtocolBlueprintLibrary::GetLocalDMXNetworkInterfaceCardIPs

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolBlueprintLibrary.h, строка 55 · prototype

```
TArray<FString> UDMXProtocolBlueprintLibrary::GetLocalDMXNetworkInterfaceCardIPs()
```

[Разбор связанной реализации](symbols-0874.md#sym-873482)

Комментарий исходника

```
Returns the IP addresses of the network interface cards available to the system.
@return		The Network Interface Card IP Addresses
```

<a id="sym-873732"></a>

## UDMXProtocolBlueprintLibrary::SetDMXInputPortDeviceAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolBlueprintLibrary.h, строка 63 · prototype

```
void UDMXProtocolBlueprintLibrary::SetDMXInputPortDeviceAddress(FDMXInputPortReference InputPort,const FString & DeviceAddress)
```

[Разбор связанной реализации](symbols-0874.md#sym-873483)

Комментарий исходника

```
Sets the Device Address of the Output Port. For networking Protocols that's the IP Adress of the network interface card.
@param InputPort			The Input Port for which the Device Address should be set
@param DeviceAddress		The Device Address the Input Port should use
```

<a id="sym-873733"></a>

## UDMXProtocolBlueprintLibrary::SetDMXOutputPortDeviceAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolBlueprintLibrary.h, строка 71 · prototype

```
void UDMXProtocolBlueprintLibrary::SetDMXOutputPortDeviceAddress(FDMXOutputPortReference OutputPort,const FString & DeviceAddress)
```

[Разбор связанной реализации](symbols-0874.md#sym-873485)

Комментарий исходника

```
Sets the Device Address of the Output Port. For networking Protocols that's the IP Adress of the network interface card.
@param OutputPort		The Output Port for which the Device Address should be set
@param DeviceAddress		The Device Address the Output Port should use
```

<a id="sym-873734"></a>

## UDMXProtocolBlueprintLibrary::SetDMXOutputPortDestinationAddresses

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolBlueprintLibrary.h, строка 79 · prototype

```
void UDMXProtocolBlueprintLibrary::SetDMXOutputPortDestinationAddresses(FDMXOutputPortReference OutputPort,const TArray<FString> & DestinationAddresses)
```

[Разбор связанной реализации](symbols-0874.md#sym-873487)

Комментарий исходника

```
Sets the Destination Address Address of the Output Port. For networking Protocols that's the Unicast IP Adress. Not required for Multicast and Broadcast.
@param PortName				The Output Port for which the Unicast IP Address should be set
@param DestinationAddress	The Destination Address the Output Port should use
```

<a id="sym-873735"></a>

## UDMXProtocolBlueprintLibrary::SetDMXOutputPortDestinationAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolBlueprintLibrary.h, строка 88 · prototype

```
void UDMXProtocolBlueprintLibrary::SetDMXOutputPortDestinationAddress(FDMXOutputPortReference OutputPort,const FString & DestinationAddress)
```

[Разбор связанной реализации](symbols-0874.md#sym-873489)

Комментарий исходника

```
Sets the Destination Address Address of the Output Port. For networking Protocols that's the Unicast IP Adress. Not required for Multicast and Broadcast.
@param PortName				The Output Port for which the Unicast IP Address should be set
@param DestinationAddress	The Destination Address the Output Port should use
```

<a id="sym-873736"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(LogDMXProtocol,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-873737"></a>

## FDMXProtocolModule::DECLARE_EVENT_OneParam

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolModule.h, строка 42 · prototype

```
FDMXProtocolModule::DECLARE_EVENT_OneParam(FDMXProtocolModule,FDMXOnRequestProtocolRegistrationEvent,TArray<FDMXProtocolRegistrationParams> &)
```

Явное объявление · строки 42–42

```
Объявляет событие. Аргументы объявления — (FDMXProtocolModule,FDMXOnRequestProtocolRegistrationEvent,TArray<FDMXProtocolRegistrationParams> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-873738"></a>

## FDMXProtocolModule::GetOnRequestProtocolRegistration

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolModule.h, строка 43 · prototype

```
FDMXOnRequestProtocolRegistrationEvent & FDMXProtocolModule::GetOnRequestProtocolRegistration()
```

[Разбор связанной реализации](symbols-0874.md#sym-873492)

<a id="sym-873739"></a>

## FDMXProtocolModule::DECLARE_EVENT_OneParam

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolModule.h, строка 46 · prototype

```
FDMXProtocolModule::DECLARE_EVENT_OneParam(FDMXProtocolModule,FDMXOnRequestProtocolBlocklistEvent,TArray<FName> &)
```

Явное объявление · строки 46–46

```
Объявляет событие. Аргументы объявления — (FDMXProtocolModule,FDMXOnRequestProtocolBlocklistEvent,TArray<FName> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-873740"></a>

## FDMXProtocolModule::GetOnRequestProtocolBlocklist

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolModule.h, строка 47 · prototype

```
FDMXOnRequestProtocolBlocklistEvent & FDMXProtocolModule::GetOnRequestProtocolBlocklist()
```

[Разбор связанной реализации](symbols-0874.md#sym-873493)

<a id="sym-873741"></a>

## FDMXProtocolModule::RegisterProtocol

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolModule.h, строка 50 · prototype

```
void FDMXProtocolModule::RegisterProtocol(const FName & ProtocolName,IDMXProtocolFactory * Factory)
```

[Разбор связанной реализации](symbols-0874.md#sym-873494)

<a id="sym-873742"></a>

## FDMXProtocolModule::UnregisterProtocol

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolModule.h, строка 52 · prototype

```
void FDMXProtocolModule::UnregisterProtocol(const FName & ProtocolName)
```

[Разбор связанной реализации](symbols-0874.md#sym-873495)

<a id="sym-873743"></a>

## FDMXProtocolModule::Get

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolModule.h, строка 55 · prototype

```
FDMXProtocolModule & FDMXProtocolModule::Get()
```

[Разбор связанной реализации](symbols-0874.md#sym-873496)

Комментарий исходника

```
Get the instance of this module.
```

<a id="sym-873744"></a>

## FDMXProtocolModule::GetProtocol

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolModule.h, строка 62 · prototype

```
IDMXProtocolPtr FDMXProtocolModule::GetProtocol(const FName InProtocolName=NAME_None)
```

[Разбор связанной реализации](symbols-0874.md#sym-873497)

Комментарий исходника

```
If protocol exists return the pointer otherwise it create a new protocol first and then return the pointer.
@param  InProtocolName Name of the requested protocol
@return Return the pointer to protocol.
```

<a id="sym-873745"></a>

## FDMXProtocolModule::GetProtocolFactories

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolModule.h, строка 65 · prototype

```
const TMap<FName,IDMXProtocolFactory * > & FDMXProtocolModule::GetProtocolFactories() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873498)

Комментарий исходника

```
Get the reference to all protocol factories map
```

<a id="sym-873746"></a>

## FDMXProtocolModule::GetProtocols

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolModule.h, строка 68 · prototype

```
const TMap<FName,IDMXProtocolPtr> & FDMXProtocolModule::GetProtocols() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873499)

Комментарий исходника

```
Get the reference to all protocols map
```

<a id="sym-873747"></a>

## FDMXProtocolModule::StartupModule

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolModule.h, строка 71 · prototype

```
void FDMXProtocolModule::StartupModule()
```

[Разбор связанной реализации](symbols-0874.md#sym-873500)

Комментарий исходника

```
~ Begin IModuleInterface implementation
```

<a id="sym-873748"></a>

## FDMXProtocolModule::ShutdownModule

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolModule.h, строка 72 · prototype

```
void FDMXProtocolModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0874.md#sym-873501)

<a id="sym-873749"></a>

## FDMXProtocolModule::OnPluginLoadingPhaseComplete

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolModule.h, строка 80 · prototype

```
void FDMXProtocolModule::OnPluginLoadingPhaseComplete(ELoadingPhase::Type LoadingPhase,bool bPhaseSuccessful)
```

[Разбор связанной реализации](symbols-0874.md#sym-873502)

Комментарий исходника

```
Called after each loading phase during startup
```

<a id="sym-873750"></a>

## FDMXProtocolModule::ShutdownDMXProtocol

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolModule.h, строка 82 · prototype

```
void FDMXProtocolModule::ShutdownDMXProtocol(const FName & ProtocolName)
```

[Разбор связанной реализации](symbols-0874.md#sym-873504)

<a id="sym-873751"></a>

## FDMXProtocolModule::ShutdownAllDMXProtocols

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolModule.h, строка 83 · prototype

```
void FDMXProtocolModule::ShutdownAllDMXProtocols()
```

[Разбор связанной реализации](symbols-0874.md#sym-873505)

<a id="sym-873752"></a>

## FDMXProtocolObjectVersion::FDMXProtocolObjectVersion

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolObjectVersion.h, строка 30 · function

```
FDMXProtocolObjectVersion::FDMXProtocolObjectVersion()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-873753"></a>

## UDMXProtocolSettings::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolSettings.h, строка 25 · prototype

```
UDMXProtocolSettings::DECLARE_MULTICAST_DELEGATE_OneParam(FDMXOnSendDMXEnabled,bool)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FDMXOnSendDMXEnabled,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-873754"></a>

## UDMXProtocolSettings::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolSettings.h, строка 26 · prototype

```
UDMXProtocolSettings::DECLARE_MULTICAST_DELEGATE_OneParam(FDMXOnReceiveDMXEnabled,bool)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FDMXOnReceiveDMXEnabled,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-873755"></a>

## UDMXProtocolSettings::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolSettings.h, строка 27 · prototype

```
UDMXProtocolSettings::DECLARE_MULTICAST_DELEGATE_OneParam(FDMXOnAllFixturePatchesReceiveDMXInEditorEnabled,bool)
```

Явное объявление · строки 27–27

```
Объявляет многоадресный делегат. Аргументы объявления — (FDMXOnAllFixturePatchesReceiveDMXInEditorEnabled,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-873756"></a>

## UDMXProtocolSettings::UDMXProtocolSettings

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolSettings.h, строка 33 · prototype

```
UDMXProtocolSettings::UDMXProtocolSettings()
```

[Разбор связанной реализации](symbols-0874.md#sym-873506)

<a id="sym-873757"></a>

## UDMXProtocolSettings::PostInitProperties

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolSettings.h, строка 36 · prototype

```
void UDMXProtocolSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0874.md#sym-873507)

Комментарий исходника

```
~Begin UObject Interface
```

<a id="sym-873758"></a>

## UDMXProtocolSettings::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolSettings.h, строка 38 · prototype

```
void UDMXProtocolSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0874.md#sym-873508)

<a id="sym-873759"></a>

## UDMXProtocolSettings::PostEditChangeChainProperty

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolSettings.h, строка 39 · prototype

```
void UDMXProtocolSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

[Разбор связанной реализации](symbols-0874.md#sym-873509)

<a id="sym-873760"></a>

## UDMXProtocolSettings::FindInputPortConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolSettings.h, строка 45 · function

```
FDMXInputPortConfig * UDMXProtocolSettings::FindInputPortConfig(Predicate Pred)
```

Возвращает результат InputPortConfigs.FindByPredicate с аргументами Pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает InputPortConfigs.FindByPredicate(Pred)
```

<a id="sym-873761"></a>

## UDMXProtocolSettings::FindOutputPortConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolSettings.h, строка 52 · function

```
FDMXOutputPortConfig * UDMXProtocolSettings::FindOutputPortConfig(Predicate Pred)
```

Возвращает результат OutputPortConfigs.FindByPredicate с аргументами Pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает OutputPortConfigs.FindByPredicate(Pred)
```

<a id="sym-873762"></a>

## UDMXProtocolSettings::IsSendDMXEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolSettings.h, строка 82 · function

```
bool UDMXProtocolSettings::IsSendDMXEnabled() const
```

AST · строки 82–82

```
82 Возвращает bOverrideSendDMXEnabled
```

<a id="sym-873763"></a>

## UDMXProtocolSettings::OverrideSendDMXEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolSettings.h, строка 85 · prototype

```
void UDMXProtocolSettings::OverrideSendDMXEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0874.md#sym-873512)

Комментарий исходника

```
Overrides if send DMX is enabled at runtime
```

<a id="sym-873764"></a>

## UDMXProtocolSettings::IsReceiveDMXEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolSettings.h, строка 88 · function

```
bool UDMXProtocolSettings::IsReceiveDMXEnabled() const
```

AST · строки 88–88

```
88 Возвращает bOverrideReceiveDMXEnabled
```

<a id="sym-873765"></a>

## UDMXProtocolSettings::OverrideReceiveDMXEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolSettings.h, строка 91 · prototype

```
void UDMXProtocolSettings::OverrideReceiveDMXEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0874.md#sym-873513)

Комментарий исходника

```
Overrides if send DMX is enabled at runtime
```

<a id="sym-873766"></a>

## UDMXProtocolSettings::GetUniqueInputPortName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolSettings.h, строка 94 · prototype

```
FString UDMXProtocolSettings::GetUniqueInputPortName() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873514)

Комментарий исходника

```
Returns an automatic/unique name for an InputPort
```

<a id="sym-873767"></a>

## UDMXProtocolSettings::GetUniqueOutputPortName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolSettings.h, строка 97 · prototype

```
FString UDMXProtocolSettings::GetUniqueOutputPortName() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873515)

Комментарий исходника

```
Returns an automatic/unique name for an OutputPort
```

<a id="sym-873768"></a>

## UDMXProtocolSettings::GetOnSendingRefresRateChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolSettings.h, строка 100 · function

```
FSimpleMulticastDelegate & UDMXProtocolSettings::GetOnSendingRefresRateChanged()
```

Границы Ctags · строки 100–103

```
102 Возвращает OnSendingRefresRateChanged
```

<a id="sym-873769"></a>

## UDMXProtocolSettings::GetOnSetSendDMXEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolSettings.h, строка 106 · function

```
FDMXOnSendDMXEnabled & UDMXProtocolSettings::GetOnSetSendDMXEnabled()
```

Границы Ctags · строки 106–109

```
108 Возвращает OnSetSendDMXEnabledDelegate
```

<a id="sym-873770"></a>

## UDMXProtocolSettings::GetOnSetReceiveDMXEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolSettings.h, строка 112 · function

```
FDMXOnSendDMXEnabled & UDMXProtocolSettings::GetOnSetReceiveDMXEnabled()
```

Границы Ctags · строки 112–115

```
114 Возвращает OnSetReceiveDMXEnabledDelegate
```

<a id="sym-873771"></a>

## UDMXProtocolSettings::GetOnDefaultAttributesChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolSettings.h, строка 118 · function

```
FSimpleMulticastDelegate & UDMXProtocolSettings::GetOnDefaultAttributesChanged()
```

Границы Ctags · строки 118–121

```
120 Возвращает OnDefaultAttributesChanged
```

<a id="sym-873772"></a>

## UDMXProtocolSettings::GetOnDefaultFixtureCategoriesChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolSettings.h, строка 124 · function

```
FSimpleMulticastDelegate & UDMXProtocolSettings::GetOnDefaultFixtureCategoriesChanged()
```

Границы Ctags · строки 124–127

```
126 Возвращает OnDefaultFixtureCategoriesChanged
```

<a id="sym-873773"></a>

## UDMXProtocolSettings::ShouldAllFixturePatchesReceiveDMXInEditor

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolSettings.h, строка 131 · function

```
bool UDMXProtocolSettings::ShouldAllFixturePatchesReceiveDMXInEditor() const
```

AST · строки 131–131

```
131 Возвращает bAllFixturePatchesReceiveDMXInEditor
```

<a id="sym-873774"></a>

## UDMXProtocolSettings::GetOnAllFixturePatchesReceiveDMXInEditorEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolSettings.h, строка 134 · function

```
FDMXOnAllFixturePatchesReceiveDMXInEditorEnabled & UDMXProtocolSettings::GetOnAllFixturePatchesReceiveDMXInEditorEnabled()
```

Границы Ctags · строки 134–137

```
136 Возвращает OnAllFixturePatchesReceiveDMXInEditorEnabled
```

<a id="sym-873775"></a>

## UDMXProtocolSettings::GetDefaultSendDMXEnabledPropertyName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolSettings.h, строка 149 · function

```
FName UDMXProtocolSettings::GetDefaultSendDMXEnabledPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXProtocolSettings, bDefaultSendDMXEnabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает GET_MEMBER_NAME_CHECKED(UDMXProtocolSettings, bDefaultSendDMXEnabled)
```

<a id="sym-873776"></a>

## UDMXProtocolSettings::GetDefaultReceiveDMXEnabledPropertyName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolSettings.h, строка 152 · function

```
FName UDMXProtocolSettings::GetDefaultReceiveDMXEnabledPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXProtocolSettings, bDefaultReceiveDMXEnabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает GET_MEMBER_NAME_CHECKED(UDMXProtocolSettings, bDefaultReceiveDMXEnabled)
```

<a id="sym-873777"></a>

## UDMXProtocolSettings::GetAllFixturePatchesReceiveDMXInEditorPropertyName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolSettings.h, строка 156 · function

```
FName UDMXProtocolSettings::GetAllFixturePatchesReceiveDMXInEditorPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXProtocolSettings, bAllFixturePatchesReceiveDMXInEditor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает GET_MEMBER_NAME_CHECKED(UDMXProtocolSettings, bAllFixturePatchesReceiveDMXInEditor)
```

<a id="sym-873778"></a>

## FDMXSignal::FDMXSignal

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 34 · function

```
FDMXSignal::FDMXSignal()
```

AST · строки 34–41

```
35 Инициализирует — : Timestamp() , ExternUniverseID(0) , Priority(0) , ChannelData()
40 Вызывает ChannelData.AddZeroed(DMX_UNIVERSE_SIZE)
```

<a id="sym-873779"></a>

## FDMXSignal::FDMXSignal

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 43 · function

```
FDMXSignal::FDMXSignal(const double InTimestamp,const int32 InUniverseID,const int32 InPriority,const TArray<uint8> & InChannelData)
```

AST · строки 43–48

```
44 Инициализирует — : Timestamp(InTimestamp) , ExternUniverseID(InUniverseID) , Priority(InPriority) , ChannelData(InChannelData)
48 Пустое тело функции.
```

<a id="sym-873780"></a>

## FDMXSignal::FDMXSignal

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 50 · function

```
FDMXSignal::FDMXSignal(const double InTimestamp,const int32 InUniverseID,const int32 InPriority,TArray<uint8> && InChannelData)
```

AST · строки 50–54

```
51 Инициализирует — : Timestamp(InTimestamp) , ExternUniverseID(InUniverseID) , ChannelData(InChannelData)
54 Пустое тело функции.
```

<a id="sym-873781"></a>

## FDMXSignal::Serialize

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 56 · function

```
void FDMXSignal::Serialize(FArchive & Ar)
```

AST · строки 56–62

```
58 Операция — Ar << Timestamp
59 Операция — Ar << ExternUniverseID
60 Операция — Ar << Priority
61 Операция — Ar << ChannelData
```

<a id="sym-873782"></a>

## FDMXProtocolName::FDMXProtocolName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 105 · prototype

```
FDMXProtocolName::FDMXProtocolName()
```

[Разбор связанной реализации](symbols-0874.md#sym-873518)

<a id="sym-873783"></a>

## FDMXProtocolName::FDMXProtocolName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 108 · prototype

```
FDMXProtocolName::FDMXProtocolName(const FName & InName)
```

[Разбор связанной реализации](symbols-0874.md#sym-873517)

Комментарий исходника

```
Construct from a protocol name
```

<a id="sym-873784"></a>

## FDMXProtocolName::FDMXProtocolName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 111 · prototype

```
FDMXProtocolName::FDMXProtocolName(IDMXProtocolPtr InProtocol)
```

[Разбор связанной реализации](symbols-0874.md#sym-873516)

Комментарий исходника

```
Construct from a protocol
```

<a id="sym-873785"></a>

## FDMXProtocolName::GetProtocol

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 114 · prototype

```
IDMXProtocolPtr FDMXProtocolName::GetProtocol() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873519)

Комментарий исходника

```
Returns the Protocol this name represents
```

<a id="sym-873786"></a>

## FDMXProtocolName::IsValid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 117 · function

```
bool FDMXProtocolName::IsValid() const
```

AST · строки 117–117

```
117 Возвращает !Name.IsNone()
```

<a id="sym-873787"></a>

## FDMXProtocolName::operator FName&

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 120 · function

```
FDMXProtocolName::operator FName&()
```

Границы Ctags · строки 120–120

```
120 Возвращает Name
```

<a id="sym-873788"></a>

## FDMXProtocolName::operator const FName&

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 121 · function

```
FDMXProtocolName::operator const FName&() const
```

Границы Ctags · строки 121–121

```
121 Возвращает Name
```

<a id="sym-873789"></a>

## FDMXProtocolName::operator IDMXProtocolPtr

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 124 · function

```
FDMXProtocolName::operator IDMXProtocolPtr()
```

Возвращает результат GetProtocol без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 124–124

```
124 Возвращает GetProtocol()
```

<a id="sym-873790"></a>

## FDMXProtocolName::operator const IDMXProtocolPtr

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 125 · function

```
FDMXProtocolName::operator const IDMXProtocolPtr() const
```

Возвращает результат GetProtocol без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 125–125

```
125 Возвращает GetProtocol()
```

<a id="sym-873791"></a>

## FDMXProtocolName::operator bool

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 129 · function

```
FDMXProtocolName::operator bool() const
```

Границы Ctags · строки 129–129

```
129 Возвращает !Name.IsNone()
```

<a id="sym-873792"></a>

## FDMXProtocolName::operator ==

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 136 · function

```
bool FDMXProtocolName::operator ==(const FDMXProtocolName & Other) const
```

Результат определяет оператор == для левого операнда Name и правого операнда Other.Name.

AST · строки 136–136

```
136 Возвращает Name == Other.Name
```

<a id="sym-873793"></a>

## FDMXProtocolName::operator !=

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 137 · function

```
bool FDMXProtocolName::operator !=(const FDMXProtocolName & Other) const
```

AST · строки 137–137

```
137 Возвращает !Name.IsEqual(Other.Name)
```

<a id="sym-873794"></a>

## FDMXProtocolName::operator ==

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 138 · function

```
bool FDMXProtocolName::operator ==(const IDMXProtocolPtr & Other) const
```

AST · строки 138–138

```
138 Возвращает GetProtocol().Get() == Other.Get()
```

<a id="sym-873795"></a>

## FDMXProtocolName::operator !=

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 139 · function

```
bool FDMXProtocolName::operator !=(const IDMXProtocolPtr & Other) const
```

AST · строки 139–139

```
139 Возвращает GetProtocol().Get() != Other.Get()
```

<a id="sym-873796"></a>

## FDMXProtocolName::operator ==

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 140 · function

```
bool FDMXProtocolName::operator ==(const FName & Other) const
```

Результат определяет оператор == для левого операнда Name и правого операнда Other.

AST · строки 140–140

```
140 Возвращает Name == Other
```

<a id="sym-873797"></a>

## FDMXProtocolName::operator !=

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 141 · function

```
bool FDMXProtocolName::operator !=(const FName & Other) const
```

AST · строки 141–141

```
141 Возвращает !Name.IsEqual(Other)
```

<a id="sym-873798"></a>

## FDMXProtocolName::GetPossibleValues

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 146 · prototype

```
TArray<FName> FDMXProtocolName::GetPossibleValues()
```

[Разбор связанной реализации](symbols-0874.md#sym-873520)

Комментарий исходника

```

Deprecated members originating from deprecated FDMXNameListItem
```

<a id="sym-873799"></a>

## FDMXFixtureCategory::GetFirstValue

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 164 · prototype

```
FName FDMXFixtureCategory::GetFirstValue()
```

[Разбор связанной реализации](symbols-0874.md#sym-873521)

<a id="sym-873800"></a>

## FDMXFixtureCategory::FDMXFixtureCategory

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 166 · prototype

```
FDMXFixtureCategory::FDMXFixtureCategory()
```

[Разбор связанной реализации](symbols-0874.md#sym-873524)

<a id="sym-873801"></a>

## FDMXFixtureCategory::FDMXFixtureCategory

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 168 · prototype

```
FDMXFixtureCategory::FDMXFixtureCategory(const FName & InName)
```

[Разбор связанной реализации](symbols-0874.md#sym-873525)

<a id="sym-873802"></a>

## FDMXFixtureCategory::GetPredefinedValues

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 175 · prototype

```
TArray<FName> FDMXFixtureCategory::GetPredefinedValues()
```

[Разбор связанной реализации](symbols-0874.md#sym-873522)

Комментарий исходника

```
Returns the predefined values
```

<a id="sym-873803"></a>

## FDMXFixtureCategory::operator FName&

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 178 · function

```
FDMXFixtureCategory::operator FName&()
```

Границы Ctags · строки 178–178

```
178 Возвращает Name
```

<a id="sym-873804"></a>

## FDMXFixtureCategory::operator const FName&

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 179 · function

```
FDMXFixtureCategory::operator const FName&() const
```

Границы Ctags · строки 179–179

```
179 Возвращает Name
```

<a id="sym-873805"></a>

## FDMXFixtureCategory::operator bool

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 183 · function

```
FDMXFixtureCategory::operator bool() const
```

Границы Ctags · строки 183–183

```
183 Возвращает !Name.IsNone()
```

<a id="sym-873806"></a>

## FDMXFixtureCategory::operator ==

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 186 · function

```
bool FDMXFixtureCategory::operator ==(const FDMXFixtureCategory & Other) const
```

Результат определяет оператор == для левого операнда Name и правого операнда Other.Name.

AST · строки 186–186

```
186 Возвращает Name == Other.Name
```

<a id="sym-873807"></a>

## FDMXFixtureCategory::operator ==

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 187 · function

```
bool FDMXFixtureCategory::operator ==(const FName & Other) const
```

Результат определяет оператор == для левого операнда Name и правого операнда Other.

AST · строки 187–187

```
187 Возвращает Name == Other
```

<a id="sym-873808"></a>

## FDMXFixtureCategory::GetPossibleValues

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 192 · prototype

```
TArray<FName> FDMXFixtureCategory::GetPossibleValues()
```

[Разбор связанной реализации](symbols-0874.md#sym-873523)

Комментарий исходника

```

Deprecated members originating from deprecated FDMXNameListItem
```

<a id="sym-873809"></a>

## UDMXNameContainersConversions::Conv_DMXProtocolNameToString

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 211 · prototype

```
FString UDMXNameContainersConversions::Conv_DMXProtocolNameToString(const FDMXProtocolName & InProtocolName)
```

[Разбор связанной реализации](symbols-0874.md#sym-873526)

<a id="sym-873810"></a>

## UDMXNameContainersConversions::Conv_DMXProtocolNameToName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 214 · prototype

```
FName UDMXNameContainersConversions::Conv_DMXProtocolNameToName(const FDMXProtocolName & InProtocolName)
```

[Разбор связанной реализации](symbols-0874.md#sym-873527)

<a id="sym-873811"></a>

## UDMXNameContainersConversions::Conv_DMXFixtureCategoryToString

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 217 · prototype

```
FString UDMXNameContainersConversions::Conv_DMXFixtureCategoryToString(const FDMXFixtureCategory & InFixtureCategory)
```

[Разбор связанной реализации](symbols-0874.md#sym-873528)

<a id="sym-873812"></a>

## UDMXNameContainersConversions::Conv_DMXFixtureCategoryToName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolTypes.h, строка 220 · prototype

```
FName UDMXNameContainersConversions::Conv_DMXFixtureCategoryToName(const FDMXFixtureCategory & InFixtureCategory)
```

[Разбор связанной реализации](symbols-0874.md#sym-873529)

<a id="sym-873813"></a>

## FDMXProtocolUtils::GetLocalNetworkInterfaceCardIPs

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolUtils.h, строка 14 · prototype

```
TArray<TSharedPtr<FString>> FDMXProtocolUtils::GetLocalNetworkInterfaceCardIPs()
```

[Разбор связанной реализации](symbols-0874.md#sym-873530)

Комментарий исходника

```
Returns an array of local network interfaces
```

<a id="sym-873814"></a>

## FDMXProtocolUtils::CreateInternetAddr

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolUtils.h, строка 24 · prototype

```
TSharedPtr<FInternetAddr> FDMXProtocolUtils::CreateInternetAddr(const FString & IPAddress,int32 Port)
```

[Разбор связанной реализации](symbols-0874.md#sym-873531)

Комментарий исходника

```
Creates an Internet Address 

@param IPAddress	The IP Address to use
@param Port		The Port to use

@return			The Internet Address or nullptr if IPAddress and Port don't yield a valid Internet Address
```

<a id="sym-873815"></a>

## FDMXProtocolUtils::FindLocalNetworkInterfaceCardIPAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolUtils.h, строка 27 · prototype

```
bool FDMXProtocolUtils::FindLocalNetworkInterfaceCardIPAddress(const FString & InIPAddressWithWildcards,FString & OutLocalNetworkInterfaceCardIPAddress)
```

[Разбор связанной реализации](symbols-0874.md#sym-873532)

Комментарий исходника

```
Tries to find a local network interface card IP that matches an IP Address with wildcards
```

<a id="sym-873816"></a>

## FDMXProtocolUtils::GenerateUniqueNameFromExisting

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolUtils.h, строка 33 · prototype

```
FString FDMXProtocolUtils::GenerateUniqueNameFromExisting(const TSet<FString> & InExistingNames,const FString & InBaseName)
```

[Разбор связанной реализации](symbols-0874.md#sym-873533)

Комментарий исходника

```
Generates a unique name given a base one and a list of existing ones, by appending an index to
existing names. If InBaseName is an empty String, it returns "Default name".
```

<a id="sym-873817"></a>

## FDMXProtocolUtils::GetNameAndIndexFromString

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolUtils.h, строка 43 · prototype

```
bool FDMXProtocolUtils::GetNameAndIndexFromString(const FString & InString,FString & OutName,int32 & OutIndex)
```

[Разбор связанной реализации](symbols-0874.md#sym-873534)

Комментарий исходника

```
Utility to separate a name from an index at the end.
@param InString	The string to be separated.
@param OutName	The string without an index at the end. White spaces and '_' are also removed.
@param OutIndex	Index that was separated from the name. If there was none, it's zero.
				Check the return value to know if there was an index on InString.
@return True if there was an index on InString.
```

<a id="sym-873818"></a>

## FDMXProtocolUtils::FDMXProtocolUtils

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/DMXProtocolUtils.h, строка 46 · prototype

```
FDMXProtocolUtils::FDMXProtocolUtils()
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-873819"></a>

## FDMXInputPort::CreateFromConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPort.h, строка 41 · prototype

```
FDMXInputPortSharedRef FDMXInputPort::CreateFromConfig(FDMXInputPortConfig & InputPortConfig)
```

[Разбор связанной реализации](symbols-0874.md#sym-873565)

Комментарий исходника

```
Creates an output port tied to a specific config. Makes the config valid if it's invalid.
```

<a id="sym-873820"></a>

## FDMXInputPort::~FDMXInputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPort.h, строка 44 · prototype

```
FDMXInputPort::~FDMXInputPort()
```

[Разбор связанной реализации](symbols-0874.md#sym-873566)

<a id="sym-873821"></a>

## FDMXInputPort::MakeInputPortConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPort.h, строка 47 · prototype

```
FDMXInputPortConfig FDMXInputPort::MakeInputPortConfig() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873567)

Комментарий исходника

```
Creates a dmx input port config that corresponds to the port
```

<a id="sym-873822"></a>

## FDMXInputPort::UpdateFromConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPort.h, строка 55 · prototype

```
void FDMXInputPort::UpdateFromConfig(FDMXInputPortConfig & InOutInputPortConfig,bool bForceUpdateRegistrationWithProtocol=false)
```

[Разбор связанной реализации](symbols-0874.md#sym-873568)

Комментарий исходника

```
Updates the Port to use the config of the InputPortConfig. Makes the config valid if it's invalid. 

@param InOutInputPortConfig					The config that is applied. May be changed to a valid config.
@param bForceUpdateRegistrationWithProtocol	Optional: Forces the port to update its registration with the protocol (useful for runtime changes)
```

<a id="sym-873823"></a>

## FDMXInputPort::IsRegistered

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPort.h, строка 58 · prototype

```
bool FDMXInputPort::IsRegistered() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873572)

Комментарий исходника

```
~ Begin DMXPort Interface
```

<a id="sym-873824"></a>

## FDMXInputPort::GetPortGuid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPort.h, строка 59 · prototype

```
const FGuid & FDMXInputPort::GetPortGuid() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873573)

<a id="sym-873825"></a>

## FDMXInputPort::CheckPriority

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPort.h, строка 60 · prototype

```
bool FDMXInputPort::CheckPriority(const int32 InPriority)
```

[Разбор связанной реализации](symbols-0874.md#sym-873574)

<a id="sym-873826"></a>

## FDMXInputPort::AddRawListener

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPort.h, строка 62 · prototype

```
void FDMXInputPort::AddRawListener(TSharedRef<FDMXRawListener> InRawListener)
```

[Разбор связанной реализации](symbols-0874.md#sym-873575)

<a id="sym-873827"></a>

## FDMXInputPort::RemoveRawListener

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPort.h, строка 63 · prototype

```
void FDMXInputPort::RemoveRawListener(TSharedRef<FDMXRawListener> InRawListenerToRemove)
```

[Разбор связанной реализации](symbols-0874.md#sym-873576)

<a id="sym-873828"></a>

## FDMXInputPort::Register

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPort.h, строка 64 · prototype

```
bool FDMXInputPort::Register()
```

[Разбор связанной реализации](symbols-0874.md#sym-873577)

<a id="sym-873829"></a>

## FDMXInputPort::Unregister

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPort.h, строка 65 · prototype

```
void FDMXInputPort::Unregister()
```

[Разбор связанной реализации](symbols-0874.md#sym-873578)

<a id="sym-873830"></a>

## FDMXInputPort::Tick

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPort.h, строка 69 · prototype

```
void FDMXInputPort::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0874.md#sym-873579)

Комментарий исходника

```
~ Begin FTickableGameObject interface
```

<a id="sym-873831"></a>

## FDMXInputPort::IsTickableInEditor

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPort.h, строка 70 · function

```
bool FDMXInputPort::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–70

```
70 Возвращает true
```

<a id="sym-873832"></a>

## FDMXInputPort::GetTickableTickType

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPort.h, строка 71 · prototype

```
ETickableTickType FDMXInputPort::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873580)

<a id="sym-873833"></a>

## FDMXInputPort::GetStatId

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPort.h, строка 72 · prototype

```
TStatId FDMXInputPort::GetStatId() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873581)

<a id="sym-873834"></a>

## FDMXInputPort::ClearBuffers

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPort.h, строка 77 · prototype

```
void FDMXInputPort::ClearBuffers()
```

[Разбор связанной реализации](symbols-0874.md#sym-873582)

Комментарий исходника

```
Clears all buffers
```

<a id="sym-873835"></a>

## FDMXInputPort::InputDMXSignal

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPort.h, строка 80 · prototype

```
void FDMXInputPort::InputDMXSignal(const FDMXSignalSharedRef & DMXSignal)
```

[Разбор связанной реализации](symbols-0874.md#sym-873583)

Комментарий исходника

```
Thread-safe: Pushes a DMX Signal into the buffer
```

<a id="sym-873836"></a>

## FDMXInputPort::SingleProducerInputDMXSignal

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPort.h, строка 84 · prototype

```
void FDMXInputPort::SingleProducerInputDMXSignal(const FDMXSignalSharedRef & DMXSignal)
```

[Разбор связанной реализации](symbols-0874.md#sym-873584)

Комментарий исходника

```
Single Producer thread-safe: Pushes a DMX Signal into the buffer (For protocol only)
```

<a id="sym-873837"></a>

## FDMXInputPort::GameThreadGetDMXSignal

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPort.h, строка 87 · prototype

```
bool FDMXInputPort::GameThreadGetDMXSignal(int32 LocalUniverseID,FDMXSignalSharedPtr & OutDMXSignal)
```

[Разбор связанной реализации](symbols-0874.md#sym-873585)

Комментарий исходника

```
Gets the last signal received in specified local universe. Returns false if no signal was received. Game-Thread only
```

<a id="sym-873838"></a>

## FDMXInputPort::GameThreadGetAllDMXSignals

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPort.h, строка 90 · prototype

```
const TMap<int32,FDMXSignalSharedPtr> & FDMXInputPort::GameThreadGetAllDMXSignals() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873586)

Комментарий исходника

```
Gets all the last signal received. Game-Thread only
```

<a id="sym-873839"></a>

## FDMXInputPort::GameThreadGetDMXSignalFromRemoteUniverse

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPort.h, строка 94 · prototype

```
bool FDMXInputPort::GameThreadGetDMXSignalFromRemoteUniverse(FDMXSignalSharedPtr & OutDMXSignal,int32 RemoteUniverseID,bool bEvenIfNotLoopbackToEngine=false)
```

[Разбор связанной реализации](symbols-0874.md#sym-873587)

Комментарий исходника

```
DEPRECATED 4.27. Gets the DMX signal from an extern (remote) Universe ID.
```

<a id="sym-873840"></a>

## FDMXInputPort::IsReceiveDMXEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPort.h, строка 97 · function

```
bool FDMXInputPort::IsReceiveDMXEnabled() const
```

AST · строки 97–97

```
97 Возвращает bReceiveDMXEnabled
```

<a id="sym-873841"></a>

## FDMXInputPort::GameThreadInjectDMXSignal

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPort.h, строка 104 · prototype

```
void FDMXInputPort::GameThreadInjectDMXSignal(const FDMXSignalSharedRef & DMXSignal)
```

[Разбор связанной реализации](symbols-0874.md#sym-873588)

Комментарий исходника

```
Injects a dmx signal into the game thread. 
Note, only signals get from game thread are affected but not raw listeners. 
Useful for nDisplay replication.
```

<a id="sym-873842"></a>

## FDMXInputPort::SetUseDefaultQueue

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPort.h, строка 111 · prototype

```
void FDMXInputPort::SetUseDefaultQueue(bool bUse)
```

[Разбор связанной реализации](symbols-0874.md#sym-873589)

Комментарий исходника

```
Sets if the port should listen to its default queue. 
If false, another raw listener can create the default queue by adding a raw listener and inject its data via GameThreadInjectDMXSignal
Useful for nDisplay replication.
```

<a id="sym-873843"></a>

## FDMXInputPort::OnSetReceiveDMXEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPort.h, строка 115 · prototype

```
void FDMXInputPort::OnSetReceiveDMXEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0874.md#sym-873590)

Комментарий исходника

```
Called to set if receive DMX should be enabled
```

<a id="sym-873844"></a>

## FDMXInputPortConfigParams::FDMXInputPortConfigParams

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 43 · prototype

```
FDMXInputPortConfigParams::FDMXInputPortConfigParams()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-873845"></a>

## FDMXInputPortConfigParams::FDMXInputPortConfigParams

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 44 · prototype

```
FDMXInputPortConfigParams::FDMXInputPortConfigParams(const FDMXInputPortConfig & InputPortConfig)
```

[Разбор связанной реализации](symbols-0874.md#sym-873591)

<a id="sym-873846"></a>

## FDMXInputPortConfig::FDMXInputPortConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 71 · prototype

```
FDMXInputPortConfig::FDMXInputPortConfig()
```

[Разбор связанной реализации](symbols-0874.md#sym-873592)

Комментарий исходника

```
Default constructor, only for Default Objects
```

<a id="sym-873847"></a>

## FDMXInputPortConfig::FDMXInputPortConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 74 · prototype

```
FDMXInputPortConfig::FDMXInputPortConfig(const FGuid & InPortGuid)
```

[Разбор связанной реализации](symbols-0874.md#sym-873593)

Комментарий исходника

```
Constructs a config from the guid
```

<a id="sym-873848"></a>

## FDMXInputPortConfig::FDMXInputPortConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 77 · prototype

```
FDMXInputPortConfig::FDMXInputPortConfig(const FGuid & InPortGuid,const FDMXInputPortConfigParams & InitializationData)
```

[Разбор связанной реализации](symbols-0874.md#sym-873594)

Комментарий исходника

```
Constructs a config from the guid and given initialization data
```

<a id="sym-873849"></a>

## FDMXInputPortConfig::MakeValid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 80 · prototype

```
void FDMXInputPortConfig::MakeValid()
```

[Разбор связанной реализации](symbols-0874.md#sym-873595)

Комментарий исходника

```
Changes members to result in a valid config
```

<a id="sym-873850"></a>

## FDMXInputPortConfig::Upgrade

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 83 · prototype

```
void FDMXInputPortConfig::Upgrade()
```

[Разбор связанной реализации](symbols-0874.md#sym-873596)

Комментарий исходника

```
Upgrades this config to the latest engine version
```

<a id="sym-873851"></a>

## FDMXInputPortConfig::GetPortName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 85 · function

```
const FString & FDMXInputPortConfig::GetPortName() const
```

Границы Ctags · строки 85–85

```
85 Возвращает PortName
```

<a id="sym-873852"></a>

## FDMXInputPortConfig::GetProtocolName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 86 · function

```
const FName & FDMXInputPortConfig::GetProtocolName() const
```

Границы Ctags · строки 86–86

```
86 Возвращает ProtocolName
```

<a id="sym-873853"></a>

## FDMXInputPortConfig::GetCommunicationType

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 87 · function

```
EDMXCommunicationType FDMXInputPortConfig::GetCommunicationType() const
```

AST · строки 87–87

```
87 Возвращает CommunicationType
```

<a id="sym-873854"></a>

## FDMXInputPortConfig::IsAutoCompleteDeviceAddressEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 88 · function

```
bool FDMXInputPortConfig::IsAutoCompleteDeviceAddressEnabled() const
```

AST · строки 88–88

```
88 Возвращает bAutoCompleteDeviceAddressEnabled
```

<a id="sym-873855"></a>

## FDMXInputPortConfig::GetAutoCompleteDeviceAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 89 · function

```
FString FDMXInputPortConfig::GetAutoCompleteDeviceAddress() const
```

AST · строки 89–89

```
89 Возвращает AutoCompleteDeviceAddress
```

<a id="sym-873856"></a>

## FDMXInputPortConfig::GetDeviceAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 90 · prototype

```
FString FDMXInputPortConfig::GetDeviceAddress() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873597)

<a id="sym-873857"></a>

## FDMXInputPortConfig::GetLocalUniverseStart

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 91 · function

```
int32 FDMXInputPortConfig::GetLocalUniverseStart() const
```

AST · строки 91–91

```
91 Возвращает LocalUniverseStart
```

<a id="sym-873858"></a>

## FDMXInputPortConfig::GetNumUniverses

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 92 · function

```
int32 FDMXInputPortConfig::GetNumUniverses() const
```

AST · строки 92–92

```
92 Возвращает NumUniverses
```

<a id="sym-873859"></a>

## FDMXInputPortConfig::GetExternUniverseStart

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 93 · function

```
int32 FDMXInputPortConfig::GetExternUniverseStart() const
```

AST · строки 93–93

```
93 Возвращает ExternUniverseStart
```

<a id="sym-873860"></a>

## FDMXInputPortConfig::GetPortGuid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 94 · function

```
const FGuid & FDMXInputPortConfig::GetPortGuid() const
```

Границы Ctags · строки 94–94

```
94 Возвращает PortGuid
```

<a id="sym-873861"></a>

## FDMXInputPortConfig::GetPortPriorityStrategy

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 95 · function

```
const EDMXPortPriorityStrategy FDMXInputPortConfig::GetPortPriorityStrategy() const
```

AST · строки 95–95

```
95 Возвращает PriorityStrategy
```

<a id="sym-873862"></a>

## FDMXInputPortConfig::GetPriority

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 96 · function

```
const int32 FDMXInputPortConfig::GetPriority() const
```

AST · строки 96–96

```
96 Возвращает Priority
```

<a id="sym-873863"></a>

## FDMXInputPortConfig::GetPortNamePropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 99 · function

```
FName FDMXInputPortConfig::GetPortNamePropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXInputPortConfig, PortName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает GET_MEMBER_NAME_CHECKED(FDMXInputPortConfig, PortName)
```

<a id="sym-873864"></a>

## FDMXInputPortConfig::GetProtocolNamePropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 100 · function

```
FName FDMXInputPortConfig::GetProtocolNamePropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXInputPortConfig, ProtocolName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает GET_MEMBER_NAME_CHECKED(FDMXInputPortConfig, ProtocolName)
```

<a id="sym-873865"></a>

## FDMXInputPortConfig::GetCommunicationTypePropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 101 · function

```
FName FDMXInputPortConfig::GetCommunicationTypePropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXInputPortConfig, CommunicationType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает GET_MEMBER_NAME_CHECKED(FDMXInputPortConfig, CommunicationType)
```

<a id="sym-873866"></a>

## FDMXInputPortConfig::GetAutoCompleteDeviceAddressEnabledPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 102 · function

```
FName FDMXInputPortConfig::GetAutoCompleteDeviceAddressEnabledPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXInputPortConfig, bAutoCompleteDeviceAddressEnabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает GET_MEMBER_NAME_CHECKED(FDMXInputPortConfig, bAutoCompleteDeviceAddressEnabled)
```

<a id="sym-873867"></a>

## FDMXInputPortConfig::GetAutoCompleteDeviceAddressPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 103 · function

```
FName FDMXInputPortConfig::GetAutoCompleteDeviceAddressPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXInputPortConfig, AutoCompleteDeviceAddress. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает GET_MEMBER_NAME_CHECKED(FDMXInputPortConfig, AutoCompleteDeviceAddress)
```

<a id="sym-873868"></a>

## FDMXInputPortConfig::GetDeviceAddressPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 104 · function

```
FName FDMXInputPortConfig::GetDeviceAddressPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXInputPortConfig, DeviceAddress. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает GET_MEMBER_NAME_CHECKED(FDMXInputPortConfig, DeviceAddress)
```

<a id="sym-873869"></a>

## FDMXInputPortConfig::GetLocalUniverseStartPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 105 · function

```
FName FDMXInputPortConfig::GetLocalUniverseStartPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXInputPortConfig, LocalUniverseStart. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает GET_MEMBER_NAME_CHECKED(FDMXInputPortConfig, LocalUniverseStart)
```

<a id="sym-873870"></a>

## FDMXInputPortConfig::GetNumUniversesPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 106 · function

```
FName FDMXInputPortConfig::GetNumUniversesPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXInputPortConfig, NumUniverses. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает GET_MEMBER_NAME_CHECKED(FDMXInputPortConfig, NumUniverses)
```

<a id="sym-873871"></a>

## FDMXInputPortConfig::GetExternUniverseStartPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 107 · function

```
FName FDMXInputPortConfig::GetExternUniverseStartPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXInputPortConfig, ExternUniverseStart. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает GET_MEMBER_NAME_CHECKED(FDMXInputPortConfig, ExternUniverseStart)
```

<a id="sym-873872"></a>

## FDMXInputPortConfig::GetIsExternUnivereStartEditablePropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 108 · function

```
FName FDMXInputPortConfig::GetIsExternUnivereStartEditablePropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXInputPortConfig, bIsExternUnivereStartEditable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает GET_MEMBER_NAME_CHECKED(FDMXInputPortConfig, bIsExternUnivereStartEditable)
```

<a id="sym-873873"></a>

## FDMXInputPortConfig::GetPriorityStrategyPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 109 · function

```
FName FDMXInputPortConfig::GetPriorityStrategyPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXInputPortConfig, PriorityStrategy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает GET_MEMBER_NAME_CHECKED(FDMXInputPortConfig, PriorityStrategy)
```

<a id="sym-873874"></a>

## FDMXInputPortConfig::GetPriorityPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 110 · function

```
FName FDMXInputPortConfig::GetPriorityPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXInputPortConfig, Priority. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает GET_MEMBER_NAME_CHECKED(FDMXInputPortConfig, Priority)
```

<a id="sym-873875"></a>

## FDMXInputPortConfig::GetPortGuidPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortConfig.h, строка 111 · function

```
FName FDMXInputPortConfig::GetPortGuidPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXInputPortConfig, PortGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает GET_MEMBER_NAME_CHECKED(FDMXInputPortConfig, PortGuid)
```

<a id="sym-873876"></a>

## FDMXInputPortReference::FDMXInputPortReference

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortReference.h, строка 19 · function

```
FDMXInputPortReference::FDMXInputPortReference()
```

AST · строки 19–27

```
20 Инициализирует — : bEnabledFlag(true)
22 Объявляет — const UDMXProtocolSettings* ProtocolSettings = GetDefault<UDMXProtocolSettings>();
23 Если (ProtocolSettings && ProtocolSettings->InputPortConfigs.Num() > 0)
25   Записывает в PortGuid значение ProtocolSettings->InputPortConfigs[0].GetPortGuid()
```

<a id="sym-873877"></a>

## FDMXInputPortReference::FDMXInputPortReference

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortReference.h, строка 29 · function

```
FDMXInputPortReference::FDMXInputPortReference(const FGuid & InPortGuid,bool bIsEnabledFlag)
```

AST · строки 29–43

```
30 Инициализирует — : PortGuid(InPortGuid) , bEnabledFlag(bIsEnabledFlag)
33 Объявляет — const UDMXProtocolSettings* ProtocolSettings = GetDefault<UDMXProtocolSettings>();
34 Если (ProtocolSettings)
36   Объявляет — const FDMXInputPortConfig* ExistingInputPortConfigPtr = ProtocolSettings->InputPortConfigs.FindByPredicate([InPortGuid](const FDMXInputPortConfig& InputPortConfig) { return InputPortConfig.GetPortGuid() == InPortGuid; });
41   Вызывает UE_CLOGF(!ExistingInputPortConfigPtr, LogDMXProtocol, Warning, "Trying to construct input port refrence, but the referenced Port Guid doesn't exist.")
```

<a id="sym-873878"></a>

## FDMXInputPortReference::FDMXInputPortReference::__anone8137dd70102

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortReference.h, строка 37 · function

```
FDMXInputPortReference::FDMXInputPortReference::__anone8137dd70102(const FDMXInputPortConfig& InputPortConfig)
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — [InPortGuid]
38 Возвращает InputPortConfig.GetPortGuid() == InPortGuid
```

<a id="sym-873879"></a>

## FDMXInputPortReference::FDMXInputPortReference

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortReference.h, строка 45 · function

```
FDMXInputPortReference::FDMXInputPortReference(const FDMXInputPortReference & InInputPortReference,bool bIsEnabledFlag)
```

AST · строки 45–59

```
46 Инициализирует — : PortGuid(InInputPortReference.PortGuid) , bEnabledFlag(bIsEnabledFlag)
49 Объявляет — const UDMXProtocolSettings* ProtocolSettings = GetDefault<UDMXProtocolSettings>();
50 Если (ProtocolSettings)
52   Объявляет — const FDMXInputPortConfig* ExistingInputPortConfigPtr = ProtocolSettings->InputPortConfigs.FindByPredicate([InInputPortReference](const FDMXInputPortConfig& InputPortConfig) { return InputPortConfig.GetPortGuid() == InInputPortReference.GetPortGuid(); });
57   Вызывает UE_CLOGF(!ExistingInputPortConfigPtr, LogDMXProtocol, Warning, "Trying to construct input port refrence, but the referenced Port Guid doesn't exist.")
```

<a id="sym-873880"></a>

## FDMXInputPortReference::FDMXInputPortReference::__anone8137dd70202

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortReference.h, строка 53 · function

```
FDMXInputPortReference::FDMXInputPortReference::__anone8137dd70202(const FDMXInputPortConfig& InputPortConfig)
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — [InInputPortReference]
54 Возвращает InputPortConfig.GetPortGuid() == InInputPortReference.GetPortGuid()
```

<a id="sym-873881"></a>

## FDMXInputPortReference::IsEnabledFlagSet

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortReference.h, строка 62 · function

```
bool FDMXInputPortReference::IsEnabledFlagSet() const
```

AST · строки 62–62

```
62 Возвращает bEnabledFlag
```

<a id="sym-873882"></a>

## operator <<

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortReference.h, строка 64 · function

```
FArchive & operator <<(FArchive & Ar,FDMXInputPortReference & InputPortReference)
```

Границы Ctags · строки 64–69

```
66 Операция — Ar << InputPortReference.PortGuid
68 Возвращает Ar
```

<a id="sym-873883"></a>

## FDMXInputPortReference::operator ==

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortReference.h, строка 71 · function

```
bool FDMXInputPortReference::operator ==(const FDMXInputPortReference & Other) const
```

Результат определяет оператор == для левого операнда PortGuid и правого операнда Other.PortGuid.

AST · строки 71–74

```
73 Возвращает PortGuid == Other.PortGuid
```

<a id="sym-873884"></a>

## FDMXInputPortReference::operator !=

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortReference.h, строка 76 · function

```
bool FDMXInputPortReference::operator !=(const FDMXInputPortReference & Other) const
```

AST · строки 76–79

```
78 Возвращает !(*this == Other)
```

<a id="sym-873885"></a>

## GetTypeHash

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortReference.h, строка 81 · function

```
uint32 GetTypeHash(const FDMXInputPortReference & PortReference)
```

Возвращает результат GetTypeHash с аргументами PortReference.PortGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает GetTypeHash(PortReference.PortGuid)
```

<a id="sym-873886"></a>

## FDMXInputPortReference::GetPortGuid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortReference.h, строка 86 · function

```
const FGuid & FDMXInputPortReference::GetPortGuid() const
```

Границы Ctags · строки 86–86

```
86 Возвращает PortGuid
```

<a id="sym-873887"></a>

## FDMXInputPortReference::GetMutablePortGuid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortReference.h, строка 89 · function

```
FGuid & FDMXInputPortReference::GetMutablePortGuid()
```

Границы Ctags · строки 89–89

```
89 Возвращает PortGuid
```

<a id="sym-873888"></a>

## FDMXInputPortReference::GetPortGuidPropertyName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortReference.h, строка 91 · function

```
FName FDMXInputPortReference::GetPortGuidPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXInputPortReference, PortGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает GET_MEMBER_NAME_CHECKED(FDMXInputPortReference, PortGuid)
```

<a id="sym-873889"></a>

## FDMXInputPortReference::GetEnabledFlagPropertyName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXInputPortReference.h, строка 92 · function

```
FName FDMXInputPortReference::GetEnabledFlagPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXInputPortReference, bEnabledFlag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает GET_MEMBER_NAME_CHECKED(FDMXInputPortReference, bEnabledFlag)
```

<a id="sym-873890"></a>

## FDMXOutputPortCommunicationDeterminator::FDMXOutputPortCommunicationDeterminator

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 27 · function

```
FDMXOutputPortCommunicationDeterminator::FDMXOutputPortCommunicationDeterminator()
```

AST · строки 27–32

```
28 Инициализирует — : bLoopbackToEngine(false) , bReceiveEnabled(true) , bSendEnabled(true) , bHasValidSender(false)
32 Пустое тело функции.
```

<a id="sym-873891"></a>

## FDMXOutputPortCommunicationDeterminator::SetLoopbackToEngine

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 35 · function

```
void FDMXOutputPortCommunicationDeterminator::SetLoopbackToEngine(bool bInLoopbackToEngine)
```

Выполняет присваивание bLoopbackToEngine из bInLoopbackToEngine. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–35

```
35 Записывает в bLoopbackToEngine значение bInLoopbackToEngine
```

<a id="sym-873892"></a>

## FDMXOutputPortCommunicationDeterminator::SetReceiveEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 38 · function

```
void FDMXOutputPortCommunicationDeterminator::SetReceiveEnabled(bool bInReceiveEnabled)
```

Выполняет присваивание bReceiveEnabled из bInReceiveEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в bReceiveEnabled значение bInReceiveEnabled
```

<a id="sym-873893"></a>

## FDMXOutputPortCommunicationDeterminator::SetSendEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 41 · function

```
void FDMXOutputPortCommunicationDeterminator::SetSendEnabled(bool bInSendEnabled)
```

Выполняет присваивание bSendEnabled из bInSendEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–41

```
41 Записывает в bSendEnabled значение bInSendEnabled
```

<a id="sym-873894"></a>

## FDMXOutputPortCommunicationDeterminator::SetHasValidSender

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 44 · function

```
void FDMXOutputPortCommunicationDeterminator::SetHasValidSender(bool bInHasValidSender)
```

Выполняет присваивание bHasValidSender из bInHasValidSender. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в bHasValidSender значение bInHasValidSender
```

<a id="sym-873895"></a>

## FDMXOutputPortCommunicationDeterminator::NeedsLoopbackToEngine

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 47 · function

```
bool FDMXOutputPortCommunicationDeterminator::NeedsLoopbackToEngine() const
```

AST · строки 47–47

```
47 Возвращает bLoopbackToEngine || !bReceiveEnabled || !bSendEnabled
```

<a id="sym-873896"></a>

## FDMXOutputPortCommunicationDeterminator::NeedsSendDMX

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 50 · function

```
bool FDMXOutputPortCommunicationDeterminator::NeedsSendDMX() const
```

AST · строки 50–50

```
50 Возвращает bSendEnabled && bHasValidSender
```

<a id="sym-873897"></a>

## FDMXOutputPortCommunicationDeterminator::IsSendDMXEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 53 · function

```
bool FDMXOutputPortCommunicationDeterminator::IsSendDMXEnabled() const
```

AST · строки 53–53

```
53 Возвращает bSendEnabled
```

<a id="sym-873898"></a>

## FDMXOutputPortCommunicationDeterminator::IsLoopbackToEngineEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 56 · function

```
bool FDMXOutputPortCommunicationDeterminator::IsLoopbackToEngineEnabled() const
```

AST · строки 56–56

```
56 Возвращает bLoopbackToEngine
```

<a id="sym-873899"></a>

## FDMXSignalFragment::FDMXSignalFragment

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 70 · prototype

```
FDMXSignalFragment::FDMXSignalFragment()
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-873900"></a>

## FDMXSignalFragment::FDMXSignalFragment

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 72 · function

```
FDMXSignalFragment::FDMXSignalFragment(int32 InExternUniverseID,const TMap<int32,uint8> & InChannelToValueMap,double InSendTime)
```

AST · строки 72–76

```
73 Инициализирует — : ExternUniverseID(InExternUniverseID) , ChannelToValueMap(InChannelToValueMap) , SendTime(InSendTime)
76 Пустое тело функции.
```

<a id="sym-873901"></a>

## FDMXOutputPort::CreateFromConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 109 · prototype

```
FDMXOutputPortSharedRef FDMXOutputPort::CreateFromConfig(FDMXOutputPortConfig & OutputPortConfig)
```

[Разбор связанной реализации](symbols-0874.md#sym-873616)

Комментарий исходника

```
Creates an output port tied to a specific config. Hidden on purpose, use FDMXPortManager to create instances
```

<a id="sym-873902"></a>

## FDMXOutputPort::~FDMXOutputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 112 · prototype

```
FDMXOutputPort::~FDMXOutputPort()
```

[Разбор связанной реализации](symbols-0874.md#sym-873617)

<a id="sym-873903"></a>

## FDMXOutputPort::MakeOutputPortConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 115 · prototype

```
FDMXOutputPortConfig FDMXOutputPort::MakeOutputPortConfig() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873618)

Комментарий исходника

```
Creates a dmx output port config that corresponds to the port
```

<a id="sym-873904"></a>

## FDMXOutputPort::UpdateFromConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 123 · prototype

```
void FDMXOutputPort::UpdateFromConfig(FDMXOutputPortConfig & OutputPortConfig,bool bForceUpdateRegistrationWithProtocol=false)
```

[Разбор связанной реализации](symbols-0874.md#sym-873619)

Комментарий исходника

```
Updates the Port to use the config of the OutputPortConfig. Makes the config valid if it's invalid.

@param InOutInputPortConfig					The config that is applied. May be changed to a valid config.
@param bForceUpdateRegistrationWithProtocol	Optional: Forces the port to update its registration with the protocol (useful for runtime changes)
```

<a id="sym-873905"></a>

## FDMXOutputPort::SendDMX

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 126 · prototype

```
void FDMXOutputPort::SendDMX(int32 LocalUniverseID,const TMap<int32,uint8> & ChannelToValueMap)
```

[Разбор связанной реализации](symbols-0874.md#sym-873631)

Комментарий исходника

```
Sends DMX over the port
```

<a id="sym-873906"></a>

## FDMXOutputPort::SendDMXToRemoteUniverse

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 130 · prototype

```
void FDMXOutputPort::SendDMXToRemoteUniverse(const TMap<int32,uint8> & ChannelToValueMap,int32 RemoteUniverse)
```

[Разбор связанной реализации](symbols-0874.md#sym-873632)

Комментарий исходника

```
DEPRECATED 4.27. Sends DMX over the port with an extern (remote) Universe ID. Soly here to support legacy functions that would send to an extern universe
```

<a id="sym-873907"></a>

## FDMXOutputPort::ClearBuffers

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 133 · prototype

```
void FDMXOutputPort::ClearBuffers()
```

[Разбор связанной реализации](symbols-0874.md#sym-873624)

Комментарий исходника

```
Clears all buffers
```

<a id="sym-873908"></a>

## FDMXOutputPort::GameThreadGetDMXSignal

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 143 · prototype

```
bool FDMXOutputPort::GameThreadGetDMXSignal(int32 LocalUniverseID,FDMXSignalSharedPtr & OutDMXSignal,bool bEvenIfNotLoopbackToEngine)
```

[Разбор связанной реализации](symbols-0874.md#sym-873626)

Комментарий исходника

```
Game-Thread only: Gets the last signal received in specified local universe. 

@param LocalUniverseID				The local universe that should be retrieved
@param OutDMXSignal					The signal that is set if the opperation succeeds.
@param bEvenIfNotLoopbackToEngine	Defaults to false. If true, succeeds even if the signal should not be looped back to engine (useful for monitoring).
@return								True if the OutDMXSignal was set.
```

<a id="sym-873909"></a>

## FDMXOutputPort::GetDestinationAddresses

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 146 · prototype

```
TArray<FString> FDMXOutputPort::GetDestinationAddresses() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873625)

Комментарий исходника

```
Returns the Destination Addresses
```

<a id="sym-873910"></a>

## FDMXOutputPort::GameThreadGetDMXSignalFromRemoteUniverse

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 150 · prototype

```
bool FDMXOutputPort::GameThreadGetDMXSignalFromRemoteUniverse(FDMXSignalSharedPtr & OutDMXSignal,int32 RemoteUniverseID,bool bEvenIfNotLoopbackToEngine)
```

[Разбор связанной реализации](symbols-0874.md#sym-873627)

Комментарий исходника

```
DEPRECATED 4.27. Gets the DMX signal from an extern (remote) Universe ID.
```

<a id="sym-873911"></a>

## FDMXOutputPort::GetTimeToLive

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 153 · function

```
uint8 FDMXOutputPort::GetTimeToLive() const
```

AST · строки 153–153

```
153 Возвращает TimeToLive
```

<a id="sym-873912"></a>

## FDMXOutputPort::GetDelaySeconds

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 156 · function

```
double FDMXOutputPort::GetDelaySeconds() const
```

AST · строки 156–156

```
156 Возвращает DelaySeconds
```

<a id="sym-873913"></a>

## FDMXOutputPort::IsRegistered

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 160 · prototype

```
bool FDMXOutputPort::IsRegistered() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873628)

Комментарий исходника

```
~ Begin DMXPort Interface
```

<a id="sym-873914"></a>

## FDMXOutputPort::GetPortGuid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 161 · prototype

```
const FGuid & FDMXOutputPort::GetPortGuid() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873623)

<a id="sym-873915"></a>

## FDMXOutputPort::AddRawListener

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 164 · prototype

```
void FDMXOutputPort::AddRawListener(TSharedRef<FDMXRawListener> InRawListener)
```

[Разбор связанной реализации](symbols-0874.md#sym-873629)

<a id="sym-873916"></a>

## FDMXOutputPort::RemoveRawListener

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 165 · prototype

```
void FDMXOutputPort::RemoveRawListener(TSharedRef<FDMXRawListener> InRawListenerToRemove)
```

[Разбор связанной реализации](symbols-0874.md#sym-873630)

<a id="sym-873917"></a>

## FDMXOutputPort::Register

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 166 · prototype

```
bool FDMXOutputPort::Register()
```

[Разбор связанной реализации](symbols-0874.md#sym-873633)

<a id="sym-873918"></a>

## FDMXOutputPort::Unregister

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 167 · prototype

```
void FDMXOutputPort::Unregister()
```

[Разбор связанной реализации](symbols-0874.md#sym-873634)

<a id="sym-873919"></a>

## FDMXOutputPort::OnSendingRefreshRateChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 171 · prototype

```
void FDMXOutputPort::OnSendingRefreshRateChanged()
```

[Разбор связанной реализации](symbols-0874.md#sym-873635)

Комментарий исходника

```
Called when the DMX send rate changed
```

<a id="sym-873920"></a>

## FDMXOutputPort::OnSetSendDMXEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 174 · prototype

```
void FDMXOutputPort::OnSetSendDMXEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0874.md#sym-873636)

Комментарий исходника

```
Called to set if DMX should be enabled
```

<a id="sym-873921"></a>

## FDMXOutputPort::OnSetReceiveDMXEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 177 · prototype

```
void FDMXOutputPort::OnSetReceiveDMXEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0874.md#sym-873637)

Комментарий исходника

```
Called to set if DMX should be enabled
```

<a id="sym-873922"></a>

## FDMXOutputPort::Init

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 180 · prototype

```
bool FDMXOutputPort::Init()
```

[Разбор связанной реализации](symbols-0874.md#sym-873638)

Комментарий исходника

```
~ Begin FRunnable implementation
```

<a id="sym-873923"></a>

## FDMXOutputPort::Run

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 181 · prototype

```
uint32 FDMXOutputPort::Run()
```

[Разбор связанной реализации](symbols-0874.md#sym-873639)

<a id="sym-873924"></a>

## FDMXOutputPort::Stop

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 182 · prototype

```
void FDMXOutputPort::Stop()
```

[Разбор связанной реализации](symbols-0874.md#sym-873640)

<a id="sym-873925"></a>

## FDMXOutputPort::Exit

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 183 · prototype

```
void FDMXOutputPort::Exit()
```

[Разбор связанной реализации](symbols-0874.md#sym-873641)

<a id="sym-873926"></a>

## FDMXOutputPort::Tick

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 187 · prototype

```
void FDMXOutputPort::Tick()
```

[Разбор связанной реализации](symbols-0874.md#sym-873642)

Комментарий исходника

```
~ Begin FSingleThreadRunnable implementation
```

<a id="sym-873927"></a>

## FDMXOutputPort::GetSingleThreadInterface

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 188 · prototype

```
class:FSingleThreadRunnable * FDMXOutputPort::GetSingleThreadInterface()
```

[Разбор связанной реализации](symbols-0874.md#sym-873643)

<a id="sym-873928"></a>

## FDMXOutputPort::ProcessSendDMX

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPort.h, строка 192 · prototype

```
void FDMXOutputPort::ProcessSendDMX()
```

[Разбор связанной реализации](symbols-0874.md#sym-873644)

Комментарий исходника

```
Updates the thread, sending DMX
```

<a id="sym-873929"></a>

## FDMXOutputPortDestinationAddress::FDMXOutputPortDestinationAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 25 · prototype

```
FDMXOutputPortDestinationAddress::FDMXOutputPortDestinationAddress()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-873930"></a>

## FDMXOutputPortDestinationAddress::FDMXOutputPortDestinationAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 27 · function

```
FDMXOutputPortDestinationAddress::FDMXOutputPortDestinationAddress(const FString & DestinationAddress)
```

AST · строки 27–29

```
28 Инициализирует — : DestinationAddressString(DestinationAddress)
29 Пустое тело функции.
```

<a id="sym-873931"></a>

## FDMXOutputPortDestinationAddress::operator ==

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 35 · function

```
bool FDMXOutputPortDestinationAddress::operator ==(const FDMXOutputPortDestinationAddress & Other) const
```

Результат определяет оператор == для левого операнда DestinationAddressString и правого операнда Other.DestinationAddressString.

AST · строки 35–35

```
35 Возвращает DestinationAddressString == Other.DestinationAddressString
```

<a id="sym-873932"></a>

## FDMXOutputPortDestinationAddress::operator !=

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 36 · function

```
bool FDMXOutputPortDestinationAddress::operator !=(const FDMXOutputPortDestinationAddress & Other) const
```

AST · строки 36–36

```
36 Возвращает !operator==(Other)
```

<a id="sym-873933"></a>

## GetTypeHash

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 37 · function

```
uint32 GetTypeHash(const FDMXOutputPortDestinationAddress & Key)
```

Возвращает результат GetTypeHash с аргументами Key.DestinationAddressString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает GetTypeHash(Key.DestinationAddressString)
```

<a id="sym-873934"></a>

## FDMXOutputPortConfigParams::FDMXOutputPortConfigParams

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 43 · prototype

```
FDMXOutputPortConfigParams::FDMXOutputPortConfigParams()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-873935"></a>

## FDMXOutputPortConfigParams::FDMXOutputPortConfigParams

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 44 · prototype

```
FDMXOutputPortConfigParams::FDMXOutputPortConfigParams(const FDMXOutputPortConfig & OutputPortConfig)
```

[Разбор связанной реализации](symbols-0874.md#sym-873645)

<a id="sym-873936"></a>

## FDMXOutputPortConfig::FDMXOutputPortConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 78 · prototype

```
FDMXOutputPortConfig::FDMXOutputPortConfig()
```

[Разбор связанной реализации](symbols-0874.md#sym-873646)

Комментарий исходника

```
Default constructor, only for Default Objects
```

<a id="sym-873937"></a>

## FDMXOutputPortConfig::FDMXOutputPortConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 81 · prototype

```
FDMXOutputPortConfig::FDMXOutputPortConfig(const FGuid & InPortGuid)
```

[Разбор связанной реализации](symbols-0874.md#sym-873647)

Комментарий исходника

```
Constructs a config from the guid
```

<a id="sym-873938"></a>

## FDMXOutputPortConfig::FDMXOutputPortConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 84 · prototype

```
FDMXOutputPortConfig::FDMXOutputPortConfig(const FGuid & InPortGuid,const FDMXOutputPortConfigParams & InitializationData)
```

[Разбор связанной реализации](symbols-0874.md#sym-873648)

Комментарий исходника

```
Constructs a config from the guid and given initialization data
```

<a id="sym-873939"></a>

## FDMXOutputPortConfig::MakeValid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 87 · prototype

```
void FDMXOutputPortConfig::MakeValid()
```

[Разбор связанной реализации](symbols-0874.md#sym-873649)

Комментарий исходника

```
Changes members to result in a valid config
```

<a id="sym-873940"></a>

## FDMXOutputPortConfig::Upgrade

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 90 · prototype

```
void FDMXOutputPortConfig::Upgrade()
```

[Разбор связанной реализации](symbols-0874.md#sym-873650)

Комментарий исходника

```
Upgrades this config to the latest engine version
```

<a id="sym-873941"></a>

## FDMXOutputPortConfig::GetPortName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 92 · function

```
const FString & FDMXOutputPortConfig::GetPortName() const
```

Границы Ctags · строки 92–92

```
92 Возвращает PortName
```

<a id="sym-873942"></a>

## FDMXOutputPortConfig::GetProtocolName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 93 · function

```
const FName & FDMXOutputPortConfig::GetProtocolName() const
```

Границы Ctags · строки 93–93

```
93 Возвращает ProtocolName
```

<a id="sym-873943"></a>

## FDMXOutputPortConfig::GetCommunicationType

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 94 · function

```
EDMXCommunicationType FDMXOutputPortConfig::GetCommunicationType() const
```

AST · строки 94–94

```
94 Возвращает CommunicationType
```

<a id="sym-873944"></a>

## FDMXOutputPortConfig::GetTimeToLive

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 95 · function

```
uint8 FDMXOutputPortConfig::GetTimeToLive() const
```

AST · строки 95–95

```
95 Возвращает TimeToLive
```

<a id="sym-873945"></a>

## FDMXOutputPortConfig::IsAutoCompleteDeviceAddressEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 96 · function

```
bool FDMXOutputPortConfig::IsAutoCompleteDeviceAddressEnabled() const
```

AST · строки 96–96

```
96 Возвращает bAutoCompleteDeviceAddressEnabled
```

<a id="sym-873946"></a>

## FDMXOutputPortConfig::GetAutoCompleteDeviceAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 97 · function

```
FString FDMXOutputPortConfig::GetAutoCompleteDeviceAddress() const
```

AST · строки 97–97

```
97 Возвращает AutoCompleteDeviceAddress
```

<a id="sym-873947"></a>

## FDMXOutputPortConfig::GetDeviceAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 98 · prototype

```
FString FDMXOutputPortConfig::GetDeviceAddress() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873651)

<a id="sym-873948"></a>

## FDMXOutputPortConfig::GetDestinationAddresses

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 99 · function

```
const TArray<FDMXOutputPortDestinationAddress> & FDMXOutputPortConfig::GetDestinationAddresses() const
```

Границы Ctags · строки 99–99

```
99 Возвращает DestinationAddresses
```

<a id="sym-873949"></a>

## FDMXOutputPortConfig::NeedsLoopbackToEngine

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 100 · function

```
bool FDMXOutputPortConfig::NeedsLoopbackToEngine() const
```

AST · строки 100–100

```
100 Возвращает bLoopbackToEngine
```

<a id="sym-873950"></a>

## FDMXOutputPortConfig::GetLocalUniverseStart

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 101 · function

```
int32 FDMXOutputPortConfig::GetLocalUniverseStart() const
```

AST · строки 101–101

```
101 Возвращает LocalUniverseStart
```

<a id="sym-873951"></a>

## FDMXOutputPortConfig::GetNumUniverses

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 102 · function

```
int32 FDMXOutputPortConfig::GetNumUniverses() const
```

AST · строки 102–102

```
102 Возвращает NumUniverses
```

<a id="sym-873952"></a>

## FDMXOutputPortConfig::GetExternUniverseStart

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 103 · function

```
int32 FDMXOutputPortConfig::GetExternUniverseStart() const
```

AST · строки 103–103

```
103 Возвращает ExternUniverseStart
```

<a id="sym-873953"></a>

## FDMXOutputPortConfig::GetPriority

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 104 · function

```
int32 FDMXOutputPortConfig::GetPriority() const
```

AST · строки 104–104

```
104 Возвращает Priority
```

<a id="sym-873954"></a>

## FDMXOutputPortConfig::GetPortGuid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 105 · function

```
const FGuid & FDMXOutputPortConfig::GetPortGuid() const
```

Границы Ctags · строки 105–105

```
105 Возвращает PortGuid
```

<a id="sym-873955"></a>

## FDMXOutputPortConfig::GetDelay

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 106 · function

```
double FDMXOutputPortConfig::GetDelay() const
```

AST · строки 106–106

```
106 Возвращает Delay
```

<a id="sym-873956"></a>

## FDMXOutputPortConfig::GetDelayFrameRate

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 107 · function

```
const FFrameRate & FDMXOutputPortConfig::GetDelayFrameRate() const
```

Границы Ctags · строки 107–107

```
107 Возвращает DelayFrameRate
```

<a id="sym-873957"></a>

## FDMXOutputPortConfig::GetDestinationAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 110 · function

```
const FString & FDMXOutputPortConfig::GetDestinationAddress() const
```

Границы Ctags · строки 110–110

```
110 Возвращает DestinationAddress
```

<a id="sym-873958"></a>

## FDMXOutputPortConfig::GetPortNamePropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 113 · function

```
FName FDMXOutputPortConfig::GetPortNamePropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXOutputPortConfig, PortName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает GET_MEMBER_NAME_CHECKED(FDMXOutputPortConfig, PortName)
```

<a id="sym-873959"></a>

## FDMXOutputPortConfig::GetProtocolNamePropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 114 · function

```
FName FDMXOutputPortConfig::GetProtocolNamePropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXOutputPortConfig, ProtocolName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает GET_MEMBER_NAME_CHECKED(FDMXOutputPortConfig, ProtocolName)
```

<a id="sym-873960"></a>

## FDMXOutputPortConfig::GetCommunicationTypePropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 115 · function

```
FName FDMXOutputPortConfig::GetCommunicationTypePropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXOutputPortConfig, CommunicationType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает GET_MEMBER_NAME_CHECKED(FDMXOutputPortConfig, CommunicationType)
```

<a id="sym-873961"></a>

## FDMXOutputPortConfig::GetAutoCompleteDeviceAddressEnabledPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 116 · function

```
FName FDMXOutputPortConfig::GetAutoCompleteDeviceAddressEnabledPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXOutputPortConfig, bAutoCompleteDeviceAddressEnabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает GET_MEMBER_NAME_CHECKED(FDMXOutputPortConfig, bAutoCompleteDeviceAddressEnabled)
```

<a id="sym-873962"></a>

## FDMXOutputPortConfig::GetAutoCompleteDeviceAddressPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 117 · function

```
FName FDMXOutputPortConfig::GetAutoCompleteDeviceAddressPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXOutputPortConfig, AutoCompleteDeviceAddress. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает GET_MEMBER_NAME_CHECKED(FDMXOutputPortConfig, AutoCompleteDeviceAddress)
```

<a id="sym-873963"></a>

## FDMXOutputPortConfig::GetDeviceAddressPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 118 · function

```
FName FDMXOutputPortConfig::GetDeviceAddressPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXOutputPortConfig, DeviceAddress. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает GET_MEMBER_NAME_CHECKED(FDMXOutputPortConfig, DeviceAddress)
```

<a id="sym-873964"></a>

## FDMXOutputPortConfig::GetDestinationAddressesPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 119 · function

```
FName FDMXOutputPortConfig::GetDestinationAddressesPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXOutputPortConfig, DestinationAddresses. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает GET_MEMBER_NAME_CHECKED(FDMXOutputPortConfig, DestinationAddresses)
```

<a id="sym-873965"></a>

## FDMXOutputPortConfig::GetLocalUniverseStartPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 120 · function

```
FName FDMXOutputPortConfig::GetLocalUniverseStartPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXOutputPortConfig, LocalUniverseStart. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает GET_MEMBER_NAME_CHECKED(FDMXOutputPortConfig, LocalUniverseStart)
```

<a id="sym-873966"></a>

## FDMXOutputPortConfig::GetNumUniversesPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 121 · function

```
FName FDMXOutputPortConfig::GetNumUniversesPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXOutputPortConfig, NumUniverses. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает GET_MEMBER_NAME_CHECKED(FDMXOutputPortConfig, NumUniverses)
```

<a id="sym-873967"></a>

## FDMXOutputPortConfig::GetExternUniverseStartPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 122 · function

```
FName FDMXOutputPortConfig::GetExternUniverseStartPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXOutputPortConfig, ExternUniverseStart. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает GET_MEMBER_NAME_CHECKED(FDMXOutputPortConfig, ExternUniverseStart)
```

<a id="sym-873968"></a>

## FDMXOutputPortConfig::GetIsExternUnivereStartEditablePropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 123 · function

```
FName FDMXOutputPortConfig::GetIsExternUnivereStartEditablePropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXOutputPortConfig, bIsExternUnivereStartEditable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает GET_MEMBER_NAME_CHECKED(FDMXOutputPortConfig, bIsExternUnivereStartEditable)
```

<a id="sym-873969"></a>

## FDMXOutputPortConfig::GetPriorityPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 124 · function

```
FName FDMXOutputPortConfig::GetPriorityPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXOutputPortConfig, Priority. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает GET_MEMBER_NAME_CHECKED(FDMXOutputPortConfig, Priority)
```

<a id="sym-873970"></a>

## FDMXOutputPortConfig::GetDelayPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 125 · function

```
FName FDMXOutputPortConfig::GetDelayPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXOutputPortConfig, Delay. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает GET_MEMBER_NAME_CHECKED(FDMXOutputPortConfig, Delay)
```

<a id="sym-873971"></a>

## FDMXOutputPortConfig::GetDelayFrameRatePropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 126 · function

```
FName FDMXOutputPortConfig::GetDelayFrameRatePropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXOutputPortConfig, DelayFrameRate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает GET_MEMBER_NAME_CHECKED(FDMXOutputPortConfig, DelayFrameRate)
```

<a id="sym-873972"></a>

## FDMXOutputPortConfig::GetPortGuidPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 127 · function

```
FName FDMXOutputPortConfig::GetPortGuidPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXOutputPortConfig, PortGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает GET_MEMBER_NAME_CHECKED(FDMXOutputPortConfig, PortGuid)
```

<a id="sym-873973"></a>

## FDMXOutputPortConfig::GetDestinationAddressPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortConfig.h, строка 130 · function

```
FName FDMXOutputPortConfig::GetDestinationAddressPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXOutputPortConfig, DestinationAddress. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает GET_MEMBER_NAME_CHECKED(FDMXOutputPortConfig, DestinationAddress)
```

<a id="sym-873974"></a>

## FDMXOutputPortReference::FDMXOutputPortReference

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortReference.h, строка 19 · function

```
FDMXOutputPortReference::FDMXOutputPortReference()
```

AST · строки 19–27

```
20 Инициализирует — : bEnabledFlag(true)
22 Объявляет — const UDMXProtocolSettings* ProtocolSettings = GetDefault<UDMXProtocolSettings>();
23 Если (ProtocolSettings && ProtocolSettings->OutputPortConfigs.Num() > 0)
25   Записывает в PortGuid значение ProtocolSettings->OutputPortConfigs[0].GetPortGuid()
```

<a id="sym-873975"></a>

## FDMXOutputPortReference::FDMXOutputPortReference

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortReference.h, строка 29 · function

```
FDMXOutputPortReference::FDMXOutputPortReference(const FGuid & InPortGuid,bool bIsEnabledFlag)
```

AST · строки 29–43

```
30 Инициализирует — : PortGuid(InPortGuid) , bEnabledFlag(bIsEnabledFlag)
33 Объявляет — const UDMXProtocolSettings* ProtocolSettings = GetDefault<UDMXProtocolSettings>();
34 Если (ProtocolSettings)
36   Объявляет — const FDMXOutputPortConfig* ExistingOutputPortConfigPtr = ProtocolSettings->OutputPortConfigs.FindByPredicate([InPortGuid](const FDMXOutputPortConfig& OutputPortConfig) { return OutputPortConfig.GetPortGuid() == InPortGuid; });
41   Вызывает UE_CLOGF(!ExistingOutputPortConfigPtr, LogDMXProtocol, Warning, "Trying to construct output port refrence, but the referenced Port Guid doesn't exist.")
```

<a id="sym-873976"></a>

## FDMXOutputPortReference::FDMXOutputPortReference::__anon9714f9780102

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortReference.h, строка 37 · function

```
FDMXOutputPortReference::FDMXOutputPortReference::__anon9714f9780102(const FDMXOutputPortConfig& OutputPortConfig)
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — [InPortGuid]
38 Возвращает OutputPortConfig.GetPortGuid() == InPortGuid
```

<a id="sym-873977"></a>

## FDMXOutputPortReference::FDMXOutputPortReference

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortReference.h, строка 45 · function

```
FDMXOutputPortReference::FDMXOutputPortReference(const FDMXOutputPortReference & InOutputPortReference,bool bIsEnabledFlag)
```

AST · строки 45–59

```
46 Инициализирует — : PortGuid(InOutputPortReference.PortGuid) , bEnabledFlag(bIsEnabledFlag)
49 Объявляет — const UDMXProtocolSettings* ProtocolSettings = GetDefault<UDMXProtocolSettings>();
50 Если (ProtocolSettings)
52   Объявляет — const FDMXOutputPortConfig* ExistingOutputPortConfigPtr = ProtocolSettings->OutputPortConfigs.FindByPredicate([InOutputPortReference](const FDMXOutputPortConfig& OutputPortConfig) { return OutputPortConfig.GetPortGuid() == InOutputPortReference.GetPortGuid(); });
57   Вызывает UE_CLOGF(!ExistingOutputPortConfigPtr, LogDMXProtocol, Warning, "Trying to construct output port refrence, but the referenced Port Guid doesn't exist.")
```

<a id="sym-873978"></a>

## FDMXOutputPortReference::FDMXOutputPortReference::__anon9714f9780202

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortReference.h, строка 53 · function

```
FDMXOutputPortReference::FDMXOutputPortReference::__anon9714f9780202(const FDMXOutputPortConfig& OutputPortConfig)
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — [InOutputPortReference]
54 Возвращает OutputPortConfig.GetPortGuid() == InOutputPortReference.GetPortGuid()
```

<a id="sym-873979"></a>

## FDMXOutputPortReference::IsEnabledFlagSet

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortReference.h, строка 62 · function

```
bool FDMXOutputPortReference::IsEnabledFlagSet() const
```

AST · строки 62–62

```
62 Возвращает bEnabledFlag
```

<a id="sym-873980"></a>

## operator <<

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortReference.h, строка 64 · function

```
FArchive & operator <<(FArchive & Ar,FDMXOutputPortReference & OutputPortReference)
```

Границы Ctags · строки 64–69

```
66 Операция — Ar << OutputPortReference.PortGuid
68 Возвращает Ar
```

<a id="sym-873981"></a>

## FDMXOutputPortReference::operator ==

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortReference.h, строка 71 · function

```
bool FDMXOutputPortReference::operator ==(const FDMXOutputPortReference & Other) const
```

Результат определяет оператор == для левого операнда PortGuid и правого операнда Other.PortGuid.

AST · строки 71–74

```
73 Возвращает PortGuid == Other.PortGuid
```

<a id="sym-873982"></a>

## FDMXOutputPortReference::operator !=

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortReference.h, строка 76 · function

```
bool FDMXOutputPortReference::operator !=(const FDMXOutputPortReference & Other) const
```

AST · строки 76–79

```
78 Возвращает !(*this == Other)
```

<a id="sym-873983"></a>

## GetTypeHash

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortReference.h, строка 81 · function

```
uint32 GetTypeHash(const FDMXOutputPortReference & PortReference)
```

Возвращает результат GetTypeHash с аргументами PortReference.PortGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает GetTypeHash(PortReference.PortGuid)
```

<a id="sym-873984"></a>

## FDMXOutputPortReference::GetPortGuid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortReference.h, строка 86 · function

```
const FGuid & FDMXOutputPortReference::GetPortGuid() const
```

Границы Ctags · строки 86–86

```
86 Возвращает PortGuid
```

<a id="sym-873985"></a>

## FDMXOutputPortReference::GetPortGuidPropertyName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortReference.h, строка 88 · function

```
FName FDMXOutputPortReference::GetPortGuidPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXOutputPortReference, PortGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает GET_MEMBER_NAME_CHECKED(FDMXOutputPortReference, PortGuid)
```

<a id="sym-873986"></a>

## FDMXOutputPortReference::GetEnabledFlagPropertyName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXOutputPortReference.h, строка 89 · function

```
FName FDMXOutputPortReference::GetEnabledFlagPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDMXOutputPortReference, bEnabledFlag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает GET_MEMBER_NAME_CHECKED(FDMXOutputPortReference, bEnabledFlag)
```

<a id="sym-873987"></a>

## FDMXPort::FDMXPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPort.h, строка 30 · function

```
FDMXPort::FDMXPort()
```

AST · строки 30–31

```
31 Пустое тело функции.
```

<a id="sym-873988"></a>

## FDMXPort::IsRegistered

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPort.h, строка 37 · prototype

```
bool FDMXPort::IsRegistered() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-873989"></a>

## FDMXPort::GetPortGuid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPort.h, строка 40 · prototype

```
const FGuid & FDMXPort::GetPortGuid() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-873990"></a>

## FDMXPort::AddRawListener

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPort.h, строка 48 · prototype

```
void FDMXPort::AddRawListener(TSharedRef<FDMXRawListener> InRawListener)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-873991"></a>

## FDMXPort::RemoveRawListener

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPort.h, строка 51 · prototype

```
void FDMXPort::RemoveRawListener(TSharedRef<FDMXRawListener> InRawListener)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-873992"></a>

## FDMXPort::Register

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPort.h, строка 54 · prototype

```
bool FDMXPort::Register()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-873993"></a>

## FDMXPort::Unregister

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPort.h, строка 57 · prototype

```
void FDMXPort::Unregister()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-873994"></a>

## FDMXPort::~FDMXPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPort.h, строка 63 · function

```
FDMXPort::~FDMXPort()
```

AST · строки 63–64

```
64 Пустое тело функции.
```

<a id="sym-873995"></a>

## FDMXPort::IsLocalUniverseInPortRange

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPort.h, строка 67 · prototype

```
bool FDMXPort::IsLocalUniverseInPortRange(int32 Universe) const
```

[Разбор связанной реализации](symbols-0874.md#sym-873652)

Комментарий исходника

```
Returns true if the Intern Universe is in this Port's Universe range
```

<a id="sym-873996"></a>

## FDMXPort::IsExternUniverseInPortRange

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPort.h, строка 70 · prototype

```
bool FDMXPort::IsExternUniverseInPortRange(int32 Universe) const
```

[Разбор связанной реализации](symbols-0874.md#sym-873653)

Комментарий исходника

```
Returns true if the Extern Universe is in this Port's Universe range
```

<a id="sym-873997"></a>

## FDMXPort::GetExternUniverseOffset

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPort.h, строка 73 · prototype

```
int32 FDMXPort::GetExternUniverseOffset() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873654)

Комментарий исходника

```
Returns the offset of the extern universe. LocalUniverse == ExternUniverse - ExternUniverseOffset
```

<a id="sym-873998"></a>

## FDMXPort::ConvertExternToLocalUniverseID

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPort.h, строка 76 · prototype

```
int32 FDMXPort::ConvertExternToLocalUniverseID(int32 ExternUniverseID) const
```

[Разбор связанной реализации](symbols-0874.md#sym-873655)

Комментарий исходника

```
Converts an extern Universe ID to a local Universe ID
```

<a id="sym-873999"></a>

## FDMXPort::ConvertLocalToExternUniverseID

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPort.h, строка 79 · prototype

```
int32 FDMXPort::ConvertLocalToExternUniverseID(int32 LocalUniverseID) const
```

[Разбор связанной реализации](symbols-0874.md#sym-873656)

Комментарий исходника

```
Converts a local Universe ID to an extern Universe ID
```

<a id="sym-874000"></a>

## FDMXPort::GetPortName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPort.h, строка 81 · function

```
const FString & FDMXPort::GetPortName() const
```

Границы Ctags · строки 81–81

```
81 Возвращает PortName
```

