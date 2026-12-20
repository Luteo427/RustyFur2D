# Записи 882001–883000

[По модулям](README.md) · [Предыдущий том](symbols-0882.md) · [Следующий том](symbols-0884.md)

<a id="sym-882001"></a>

## UGeometryMaskCanvasResource::Update

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 298 · function

```
void UGeometryMaskCanvasResource::Update(const ULevel * InLevel,FSceneView & InView,int32 InViewIndex)
```

Передаёт управление Draw с аргументами InLevel, InView, InViewIndex. Сам вызов записан как отдельная инструкция.

AST · строки 298–301

```
300 Вызывает Draw(InLevel, InView, InViewIndex)
```

<a id="sym-882002"></a>

## UGeometryMaskCanvasResource::GetSampleCount

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 303 · function

```
ETextureRenderTargetSampleCount UGeometryMaskCanvasResource::GetSampleCount() const
```

AST · строки 303–307

```
306 Возвращает ETextureRenderTargetSampleCount::RTSC_1
```

<a id="sym-882003"></a>

## UGeometryMaskCanvasResource::Draw

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 309 · function

```
void UGeometryMaskCanvasResource::Draw(const ULevel * InLevel,FSceneView & InView,int32 InViewIndex)
```

AST · строки 309–409

```
311 Если (!InLevel || !InLevel->OwningWorld || !RenderTarget || RenderTargetSliceIndex == -1 || !RenderTarget->GameThread_GetRenderTargetResource())
313   Завершает вызов без значения
316 Объявляет — UGeometryMaskCanvas* const Owner = Cast<UGeometryMaskCanvas>(GetOuter());
317 Если (!Owner)
319   Завершает вызов без значения
322 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGeometryMaskCanvasResource::Draw)
324 Вызывает UE_LOGF(LogGeometryMask, VeryVerbose, "UGeometryMaskCanvasResource::Update Level: %ls", *InLevel->GetName())
327 Если (!Canvas.IsValid())
329   Записывает в Canvas значение MakeShared<FCanvas>( RenderTarget->GameThread_GetRenderTargetResource(), nullptr, InLevel->OwningWorld, InLevel->OwningWorld->GetFeatureLevel(), // Draw immediately so that interleaved SetVectorParameter (etc) function calls work as expected FCanvas::CDM_ImmediateDrawing)
339 Вызывает Canvas->SetSliceIndex(RenderTargetSliceIndex)
340 Вызывает Canvas->SetRenderTarget_GameThread(RenderTarget->GameThread_GetRenderTargetResource())
342 Объявляет — FGeometryMaskDrawingContext* const DrawingContext = GetDrawingContextForLevel(InLevel, InViewIndex);
343 Вызывает check(DrawingContext)
347 Объявляет — const FIntPoint ViewportSize = InView.UnconstrainedViewRect.Size();
348 Если (ViewportSize.SizeSquared() > 0 && DrawingContext->ViewportSize != ViewportSize)
350   Записывает в DrawingContext->ViewportSize значение ViewportSize
354 Если (UpdateViewportSize())
356   Вызывает Canvas->SetRenderTarget_GameThread(RenderTarget->GameThread_GetRenderTargetResource())
359 Объявляет — FMatrix ProjectionMatrix = InView.ViewMatrices.GetViewToClip();
360 Вызывает UE::GeometryMask::Private::OverscanProjectionMatrix(ProjectionMatrix, MaxViewportSize, /*Padding*/0)
362 Записывает в DrawingContext->ViewProjectionMatrix значение InView.ViewMatrices.GetWorldToView() * ProjectionMatrix
363 Записывает в DrawingContext->ViewProjectionMatrix.M[2][2] значение UE_KINDA_SMALL_NUMBER
365 Вызывает InLevel->OwningWorld->FlushDeferredParameterCollectionInstanceUpdates()
367 Вызывает Canvas->SetParentCanvasSize(FIntPoint(RenderTarget->SizeX, RenderTarget->SizeY))
368 Вызывает Canvas->Clear(RenderTarget->ClearColor)
369 Вызывает RenderTarget->UpdateResourceImmediate(/*Clear*/false)
375 Объявляет — const FMatrix CanvasMatrix = Canvas->GetBottomTransform();
378 Вызывает Canvas->SetBaseTransform(DrawingContext->ViewProjectionMatrix)
380 Вызывает Owner->OnDrawToCanvas(*DrawingContext, InView, Canvas.Get())
383 Вызывает Canvas->SetBaseTransform(CanvasMatrix)
390 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGeometryMaskCanvasResource::Draw::Flush)
391 Вызывает Canvas->Flush_GameThread()
395 Если (bApplyDF || bApplyBlur)
397   Объявляет — FRenderTarget* CanvasRenderTarget = Canvas->GetRenderTarget();
398   Если (bApplyDF)
400     Вызывает PostProcess_DistanceField->Execute(CanvasRenderTarget)
403   Если (bApplyBlur)
405     Вызывает PostProcess_Blur->Execute(CanvasRenderTarget)
```

<a id="sym-882004"></a>

## UGeometryMaskCanvasResource::GetDrawingContextForLevel

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 411 · function

```
FGeometryMaskDrawingContext * UGeometryMaskCanvasResource::GetDrawingContextForLevel(const ULevel * InLevel,uint8 InSceneViewIndex)
```

AST · строки 411–419

```
413 Если (!ensure(InLevel))
415   Возвращает nullptr
418 Возвращает &DrawingContextCache.FindOrAdd(FGeometryMaskDrawingContext(InLevel, InSceneViewIndex))
```

<a id="sym-882005"></a>

## UGeometryMaskCanvasResource::GetDrawingContextForCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 421 · function

```
FGeometryMaskDrawingContext * UGeometryMaskCanvasResource::GetDrawingContextForCanvas(const FGeometryMaskCanvasId & InCanvasId)
```

AST · строки 421–429

```
423 Если (InCanvasId.IsDefault())
425   Возвращает &DefaultDrawingContext
428 Возвращает GetDrawingContextForLevel(InCanvasId.Level.ResolveObjectPtr(), 0)
```

<a id="sym-882006"></a>

## UGeometryMaskCanvasResource::GetDrawingContextForChannel

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 431 · function

```
FGeometryMaskDrawingContext * UGeometryMaskCanvasResource::GetDrawingContextForChannel(EGeometryMaskColorChannel InColorChannel)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 431–434

```
433 Возвращает nullptr
```

<a id="sym-882007"></a>

## UGeometryMaskCanvasResource::RemoveInvalidDrawingContexts

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 436 · function

```
bool UGeometryMaskCanvasResource::RemoveInvalidDrawingContexts()
```

AST · строки 436–454

```
438 Объявляет — const int32 NumCurrentItems = DrawingContextCache.Num();
440 Объявляет — TSet<FGeometryMaskDrawingContext> ValidDrawingContexts;
441 Вызывает ValidDrawingContexts.Reserve(NumCurrentItems)
443 Перебор — for (FGeometryMaskDrawingContext& DrawingContext : DrawingContextCache)
445   Если (DrawingContext.IsValid())
447     Вызывает ValidDrawingContexts.Emplace(MoveTemp(DrawingContext))
451 Записывает в DrawingContextCache значение ValidDrawingContexts
453 Возвращает NumCurrentItems != DrawingContextCache.Num()
```

<a id="sym-882008"></a>

## UE::GeometryMask::UpdateRenderTarget

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasUtils.cpp, строка 10 · function

```
void UE::GeometryMask::UpdateRenderTarget(TNotNull<UTextureRenderTarget2DArray * > InRenderTarget)
```

AST · строки 10–21

```
12 Вызывает InRenderTarget->UpdateResource()
16 Вызывает ENQUEUE_RENDER_COMMAND(FlushRHIThreadToUpdateTextureRenderTargetReference)( [](FRHICommandListImmediate& RHICmdList) { RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread); })
```

<a id="sym-882009"></a>

## UE::GeometryMask::UpdateRenderTarget::__anon41272b810102

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasUtils.cpp, строка 18 · function

```
UE::GeometryMask::UpdateRenderTarget::__anon41272b810102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 18–20

```
17 Захват лямбды — []
19 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
```

<a id="sym-882010"></a>

## UE::GeometryMask::UpdateRenderTarget

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasUtils.h, строка 12 · prototype

```
void UE::GeometryMask::UpdateRenderTarget(TNotNull<UTextureRenderTarget2DArray * > InRenderTarget)
```

[Разбор связанной реализации](symbols-0883.md#sym-882008)

Комментарий исходника

```
Updates the resource for the render target
```

<a id="sym-882011"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskModule.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogGeometryMask)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-882012"></a>

## IGeometryMaskModule::Get

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskModule.cpp, строка 17 · function

```
IGeometryMaskModule & IGeometryMaskModule::Get()
```

Границы Ctags · строки 17–20

```
19 Возвращает FModuleManager::LoadModuleChecked<IGeometryMaskModule>(UE_MODULE_NAME)
```

<a id="sym-882013"></a>

## FGeometryMaskModule::StartupModule

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskModule.cpp, строка 22 · function

```
void FGeometryMaskModule::StartupModule()
```

AST · строки 22–31

```
24 Объявляет — const FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME)->GetBaseDir(), TEXT("Shaders"));
25 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/GeometryMask"), PluginShaderDir)
27 Если (GIsEditor && !IsRunningCommandlet())
29   Вызывает RegisterConsoleCommands()
```

<a id="sym-882014"></a>

## FGeometryMaskModule::ShutdownModule

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskModule.cpp, строка 33 · function

```
void FGeometryMaskModule::ShutdownModule()
```

Передаёт управление UnregisterConsoleCommands без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–37

```
36 Вызывает UnregisterConsoleCommands()
```

<a id="sym-882015"></a>

## FGeometryMaskModule::RegisterConsoleCommands

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskModule.cpp, строка 39 · function

```
void FGeometryMaskModule::RegisterConsoleCommands()
```

AST · строки 39–47

```
41 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("GeometryMask.DebugDF"), TEXT("0: Off, 1: Sobel, 2...StepN: Step0...StepN"), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FGeometryMaskModule::ExecuteDebugDF), ECVF_Default ))
```

<a id="sym-882016"></a>

## FGeometryMaskModule::UnregisterConsoleCommands

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskModule.cpp, строка 49 · function

```
void FGeometryMaskModule::UnregisterConsoleCommands()
```

AST · строки 49–57

```
51 Перебор — for (IConsoleObject* Cmd : ConsoleCommands)
53   Вызывает IConsoleManager::Get().UnregisterConsoleObject(Cmd)
56 Вызывает ConsoleCommands.Empty()
```

<a id="sym-882017"></a>

## FGeometryMaskModule::ExecuteDebugDF

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskModule.cpp, строка 59 · function

```
void FGeometryMaskModule::ExecuteDebugDF(const TArray<FString> & InArgs)
```

AST · строки 59–77

```
61 Ветка препроцессора — #if WITH_EDITORONLY_DATA
62   Объявляет — int32 Value = 0;
64   Объявляет — UGeometryMaskSettings* Settings = GetMutableDefault<UGeometryMaskSettings>();
65   Вызывает check(Settings)
67   Если (!InArgs.IsEmpty())
69     Если (InArgs[0].IsNumeric())
71       Записывает в Value значение FCString::Atoi(*InArgs[0])
75   Записывает в Settings->DebugDF значение Value
```

<a id="sym-882018"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskModule.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGeometryMask,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-882019"></a>

## FGeometryMaskModule::StartupModule

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskModule.h, строка 19 · prototype

```
void FGeometryMaskModule::StartupModule()
```

[Разбор связанной реализации](symbols-0883.md#sym-882013)

Комментарий исходника

```
~Begin IModuleInterface
```

<a id="sym-882020"></a>

## FGeometryMaskModule::ShutdownModule

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskModule.h, строка 20 · prototype

```
void FGeometryMaskModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0883.md#sym-882014)

<a id="sym-882021"></a>

## FGeometryMaskModule::RegisterConsoleCommands

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskModule.h, строка 25 · prototype

```
void FGeometryMaskModule::RegisterConsoleCommands()
```

[Разбор связанной реализации](symbols-0883.md#sym-882015)

Комментарий исходника

```
Called from StartupModule and sets up console commands for the plugin via IConsoleManager
```

<a id="sym-882022"></a>

## FGeometryMaskModule::UnregisterConsoleCommands

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskModule.h, строка 28 · prototype

```
void FGeometryMaskModule::UnregisterConsoleCommands()
```

[Разбор связанной реализации](symbols-0883.md#sym-882016)

Комментарий исходника

```
Called from ShutdownModule and clears out previously registered console commands
```

<a id="sym-882023"></a>

## FGeometryMaskModule::ExecuteDebugDF

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskModule.h, строка 30 · prototype

```
void FGeometryMaskModule::ExecuteDebugDF(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0883.md#sym-882017)

<a id="sym-882024"></a>

## UGeometryMaskReadComponent::SetParameters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskReadComponent.cpp, строка 8 · function

```
void UGeometryMaskReadComponent::SetParameters(FGeometryMaskReadParameters & InParameters)
```

AST · строки 8–12

```
10 Записывает в Parameters значение InParameters
11 Вызывает TryResolveCanvas()
```

<a id="sym-882025"></a>

## UGeometryMaskReadComponent::ForEachUsedCanvasName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskReadComponent.cpp, строка 14 · function

```
bool UGeometryMaskReadComponent::ForEachUsedCanvasName(TFunctionRef<bool (FName)> InFunc) const
```

Возвращает результат InFunc с аргументами Parameters.CanvasName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает InFunc(Parameters.CanvasName)
```

<a id="sym-882026"></a>

## UGeometryMaskReadComponent::TryResolveCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskReadComponent.cpp, строка 19 · function

```
bool UGeometryMaskReadComponent::TryResolveCanvas()
```

Возвращает результат TryResolveNamedCanvas с аргументами Parameters.CanvasName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает TryResolveNamedCanvas(Parameters.CanvasName)
```

<a id="sym-882027"></a>

## FGeometryMaskSceneViewExtension::FGeometryMaskSceneViewExtension

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskSVE.cpp, строка 12 · function

```
FGeometryMaskSceneViewExtension::FGeometryMaskSceneViewExtension(const FAutoRegister & AutoRegister,UWorld * InWorld)
```

AST · строки 12–20

```
15 Инициализирует — : FWorldSceneViewExtension(AutoRegister, InWorld)
17 Вызывает UE_LOGF(LogGeometryMask, VeryVerbose, "SVE registered for world: %ls", *InWorld->GetName())
19 Записывает в GeometryMaskSubsystemWeak значение GEngine->GetEngineSubsystem<UGeometryMaskSubsystem>()
```

<a id="sym-882028"></a>

## FGeometryMaskSceneViewExtension::BeginRenderViewFamily

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskSVE.cpp, строка 22 · function

```
void FGeometryMaskSceneViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 22–28

```
24 Если (UGeometryMaskSubsystem* Subsystem = GeometryMaskSubsystemWeak.Get())
26   Вызывает Subsystem->Update(GetWorld(), InViewFamily)
```

<a id="sym-882029"></a>

## FGeometryMaskSceneViewExtension::IsActiveThisFrame_Internal

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskSVE.cpp, строка 30 · function

```
bool FGeometryMaskSceneViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

AST · строки 30–61

```
32 Объявляет — bool bIsActive = FWorldSceneViewExtension::IsActiveThisFrame_Internal(Context);
33 Если (!bIsActive)
35   Возвращает false
38 Ветка препроцессора — #if WITH_EDITOR
39   Если (GEditor)
41     Если (const UWorld* const ContextWorld = Context.GetWorld())
43       Если (GEditor->IsSimulatingInEditor() && ContextWorld->WorldType == EWorldType::Editor)
45         Возвращает true
48       Если (GEditor->PlayWorld)
50         Записывает в bIsActive значение ContextWorld->WorldType == EWorldType::PIE || ContextWorld->WorldType == EWorldType::Game
52       Иначе
54         Записывает в bIsActive значение ContextWorld->WorldType == EWorldType::Editor || ContextWorld->WorldType == EWorldType::Game
60 Возвращает bIsActive
```

<a id="sym-882030"></a>

## FGeometryMaskSceneViewExtension::FGeometryMaskSceneViewExtension

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskSVE.h, строка 14 · prototype

```
FGeometryMaskSceneViewExtension::FGeometryMaskSceneViewExtension(const FAutoRegister & AutoRegister,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0883.md#sym-882027)

<a id="sym-882031"></a>

## FGeometryMaskSceneViewExtension::BeginRenderViewFamily

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskSVE.h, строка 17 · prototype

```
void FGeometryMaskSceneViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0883.md#sym-882028)

Комментарий исходника

```
~Begin ISceneViewExtension
```

<a id="sym-882032"></a>

## FGeometryMaskSceneViewExtension::IsActiveThisFrame_Internal

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskSVE.h, строка 18 · prototype

```
bool FGeometryMaskSceneViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882029)

<a id="sym-882033"></a>

## UGeometryMaskSettings::GetDefaultResolutionMultiplier

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskSettings.cpp, строка 5 · function

```
float UGeometryMaskSettings::GetDefaultResolutionMultiplier() const
```

Возвращает результат FMath::Clamp с аргументами DefaultResolutionMultiplier, 0.25, 16.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5–8

```
7 Возвращает FMath::Clamp(DefaultResolutionMultiplier, 0.25, 16.0)
```

<a id="sym-882034"></a>

## UGeometryMaskSettings::SetDefaultResolutionMultiplier

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskSettings.cpp, строка 10 · function

```
void UGeometryMaskSettings::SetDefaultResolutionMultiplier(const float InValue)
```

Выполняет присваивание DefaultResolutionMultiplier из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10–13

```
12 Записывает в DefaultResolutionMultiplier значение InValue
```

<a id="sym-882035"></a>

## UGeometryMaskSettings::GetContainerName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskSettings.h, строка 21 · function

```
FName UGeometryMaskSettings::GetContainerName() const
```

AST · строки 21–21

```
21 Возвращает FName(TEXT("Project"))
```

<a id="sym-882036"></a>

## UGeometryMaskSettings::GetCategoryName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskSettings.h, строка 22 · function

```
FName UGeometryMaskSettings::GetCategoryName() const
```

AST · строки 22–22

```
22 Возвращает FName(TEXT("Plugins"))
```

<a id="sym-882037"></a>

## UGeometryMaskSettings::GetSectionName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskSettings.h, строка 23 · function

```
FName UGeometryMaskSettings::GetSectionName() const
```

AST · строки 23–23

```
23 Возвращает FName(TEXT("Geometry Mask"))
```

<a id="sym-882038"></a>

## UGeometryMaskSettings::GetSectionText

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskSettings.h, строка 26 · function

```
FText UGeometryMaskSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "GeometryMaskSettings", "SectionText", "Geometry Mask". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает NSLOCTEXT("GeometryMaskSettings", "SectionText", "Geometry Mask")
```

<a id="sym-882039"></a>

## UGeometryMaskSettings::GetSectionDescription

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskSettings.h, строка 27 · function

```
FText UGeometryMaskSettings::GetSectionDescription() const
```

Возвращает результат NSLOCTEXT с аргументами "GeometryMaskSettings", "SectionDescription", "Manage Geometry Mask settings.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает NSLOCTEXT("GeometryMaskSettings", "SectionDescription", "Manage Geometry Mask settings.")
```

<a id="sym-882040"></a>

## UGeometryMaskSettings::GetDefaultResolutionMultiplier

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskSettings.h, строка 30 · prototype

```
float UGeometryMaskSettings::GetDefaultResolutionMultiplier() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882033)

<a id="sym-882041"></a>

## UGeometryMaskSettings::SetDefaultResolutionMultiplier

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskSettings.h, строка 31 · prototype

```
void UGeometryMaskSettings::SetDefaultResolutionMultiplier(const float InValue)
```

[Разбор связанной реализации](symbols-0883.md#sym-882034)

<a id="sym-882042"></a>

## UGeometryMaskSubsystem::GetDefaultCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskSubsystem.cpp, строка 18 · function

```
UGeometryMaskCanvas * UGeometryMaskSubsystem::GetDefaultCanvas()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 18–21

```
20 Возвращает nullptr
```

<a id="sym-882043"></a>

## UGeometryMaskSubsystem::GetNumCanvasResources

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskSubsystem.cpp, строка 23 · function

```
int32 UGeometryMaskSubsystem::GetNumCanvasResources() const
```

AST с фрагментами · строки 23–28

```
25 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return CanvasResources_DEPRECATED.Num();
27 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-882044"></a>

## UGeometryMaskSubsystem::GetCanvasResources

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskSubsystem.cpp, строка 30 · function

```
const TSet<TObjectPtr<UGeometryMaskCanvasResource>> & UGeometryMaskSubsystem::GetCanvasResources() const
```

Границы Ctags с фрагментами · строки 30–35

```
32 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return CanvasResources_DEPRECATED;
34 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-882045"></a>

## UGeometryMaskSubsystem::Update

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskSubsystem.cpp, строка 37 · function

```
void UGeometryMaskSubsystem::Update(UWorld * InWorld,FSceneViewFamily & InViewFamily)
```

AST · строки 37–55

```
39 Если (!bDoUpdates)
41   Завершает вызов без значения
44 Вызывает UE_LOGF(LogGeometryMask, VeryVerbose, "UGeometryMaskSubsystem::Update World: %ls, Num. Views: %u", *InWorld->GetName(), InViewFamily.Views.Num())
46 Если (UGeometryMaskWorldSubsystem* Subsystem = InWorld->GetSubsystem<UGeometryMaskWorldSubsystem>())
48   Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("UGeometryMaskSubsystem::Update"), STAT_GeometryMask_UpdateAll, STATGROUP_GeometryMask)
50   Перебор — for (const ULevel* Level : InWorld->GetLevels())
52     Вызывает UpdateLevel(Level, Subsystem, InViewFamily)
```

<a id="sym-882046"></a>

## UGeometryMaskSubsystem::ToggleUpdate

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskSubsystem.cpp, строка 57 · function

```
void UGeometryMaskSubsystem::ToggleUpdate(const TOptional<bool> & bInShouldUpdate)
```

AST · строки 57–65

```
60 Объявляет — bool bShouldUpdate = bInShouldUpdate.Get(!bDoUpdates);
61 Если (bDoUpdates != bShouldUpdate)
63   Записывает в bDoUpdates значение bShouldUpdate
```

<a id="sym-882047"></a>

## UGeometryMaskSubsystem::UpdateLevel

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskSubsystem.cpp, строка 67 · function

```
void UGeometryMaskSubsystem::UpdateLevel(const ULevel * InLevel,UGeometryMaskWorldSubsystem * InWorldSubsystem,FSceneViewFamily & InViewFamily)
```

AST · строки 67–105

```
69 Если (!IsValid(InLevel) || !InWorldSubsystem)
71   Завершает вызов без значения
74 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGeometryMaskSubsystem::UpdateLevel)
76 Объявляет — int32 ViewIndex = 0;
78 Перебор — for (const FSceneView*& View : InViewFamily.Views)
80   Объявляет — FSceneView* MutableSceneView = const_cast<FSceneView*>(View);
82   Объявляет — TArray<UGeometryMaskCanvasResource*, TInlineAllocator<4>> UsedResources;
84   Если (const FGeometryMaskLevelState* LevelState = InWorldSubsystem->FindLevelState(InLevel))
86     Перебор — for (const TPair<FName, TObjectPtr<UGeometryMaskCanvas>>& NamedCanvas : LevelState->NamedCanvases)
88       Вызывает NamedCanvas.Value->Update(InLevel, *MutableSceneView)
90       Если (UGeometryMaskCanvasResource* Resource = NamedCanvas.Value->GetResourceMutable())
92         Вызывает UsedResources.AddUnique(Resource)
98   Перебор — for (UGeometryMaskCanvasResource* Resource : UsedResources)
100     Вызывает Resource->Update(InLevel, *MutableSceneView, ViewIndex)
103   Операция — ++ViewIndex
```

<a id="sym-882048"></a>

## UGeometryMaskSubsystem::AssignResourceToCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskSubsystem.cpp, строка 107 · function

```
void UGeometryMaskSubsystem::AssignResourceToCanvas(UGeometryMaskCanvas * InCanvas)
```

AST · строки 107–109

```
108 Пустое тело функции.
```

<a id="sym-882049"></a>

## UGeometryMaskSubsystem::CompactResources

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskSubsystem.cpp, строка 111 · function

```
void UGeometryMaskSubsystem::CompactResources()
```

AST · строки 111–113

```
112 Пустое тело функции.
```

<a id="sym-882050"></a>

## UGeometryMaskSubsystem::OnWorldDestroyed

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskSubsystem.cpp, строка 115 · function

```
void UGeometryMaskSubsystem::OnWorldDestroyed(UWorld * InWorld)
```

AST · строки 115–117

```
116 Пустое тело функции.
```

<a id="sym-882051"></a>

## UE::GeometryMask::VectorToMaskChannel

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskTypes.cpp, строка 14 · function

```
EGeometryMaskColorChannel UE::GeometryMask::VectorToMaskChannel(const FLinearColor & InVector)
```

AST · строки 14–29

```
16 Объявляет — float CurrentMax = std::numeric_limits<float>::min();
17 Объявляет — int32 MaxIdx = 0;
18 Цикл — for (int32 ElementIdx = 0; ElementIdx < 4; ++ElementIdx)
20   Объявляет — const float CurrentValue = InVector.Component(ElementIdx);
21   Если (CurrentValue > CurrentMax)
23     Записывает в CurrentMax значение CurrentValue
24     Записывает в MaxIdx значение ElementIdx
28 Возвращает static_cast<EGeometryMaskColorChannel>(MaxIdx)
```

<a id="sym-882052"></a>

## UE::GeometryMask::GetValidMaskChannel

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskTypes.cpp, строка 31 · function

```
EGeometryMaskColorChannel UE::GeometryMask::GetValidMaskChannel(EGeometryMaskColorChannel InColorChannel,bool bInIncludeAlpha)
```

Возвращает результат FMath::Clamp с аргументами InColorChannel, EGeometryMaskColorChannel::Red, bInIncludeAlpha ? EGeometryMaskColorChannel::Alpha : EGeometryMaskColorChannel::Blue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–36

```
35 Возвращает FMath::Clamp(InColorChannel, EGeometryMaskColorChannel::Red, bInIncludeAlpha ? EGeometryMaskColorChannel::Alpha : EGeometryMaskColorChannel::Blue)
```

<a id="sym-882053"></a>

## UE::GeometryMask::ChannelToString

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskTypes.cpp, строка 38 · function

```
FStringView UE::GeometryMask::ChannelToString(EGeometryMaskColorChannel InColorChannel)
```

AST · строки 38–41

```
40 Возвращает MaskChannelEnumToString[FMath::Clamp(InColorChannel, EGeometryMaskColorChannel::Red, EGeometryMaskColorChannel::Num)]
```

<a id="sym-882054"></a>

## GetTypeHash

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskTypes.cpp, строка 44 · function

```
uint32 GetTypeHash(const FGeometryMaskCanvasId & InCanvasId)
```

AST · строки 44–51

```
46 Возвращает HashCombineFast( HashCombineFast( GetTypeHash(InCanvasId.Level), GetTypeHash(InCanvasId.Name)), InCanvasId.SceneViewIndex)
```

<a id="sym-882055"></a>

## GetTypeHash

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskTypes.cpp, строка 53 · function

```
uint32 GetTypeHash(const FGeometryMaskDrawingContext & InUpdateContext)
```

AST · строки 53–56

```
55 Возвращает HashCombineFast(GetTypeHash(InUpdateContext.Level), InUpdateContext.SceneViewIndex)
```

<a id="sym-882056"></a>

## FGeometryMaskCanvasId::FGeometryMaskCanvasId

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskTypes.cpp, строка 61 · function

```
FGeometryMaskCanvasId::FGeometryMaskCanvasId(const ULevel * InLevel,const FName InName)
```

AST · строки 61–65

```
62 Инициализирует — : Level(InLevel) , Name(InName)
64 Пустое тело функции.
```

<a id="sym-882057"></a>

## FGeometryMaskCanvasId::FGeometryMaskCanvasId

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskTypes.cpp, строка 67 · function

```
FGeometryMaskCanvasId::FGeometryMaskCanvasId(EForceInit)
```

Передаёт управление ResetToNone без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает ResetToNone()
```

<a id="sym-882058"></a>

## FGeometryMaskCanvasId::IsDefault

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskTypes.cpp, строка 72 · function

```
bool FGeometryMaskCanvasId::IsDefault() const
```

Возвращает результат Name.IsEqual с аргументами DefaultCanvasName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает Name.IsEqual(DefaultCanvasName)
```

<a id="sym-882059"></a>

## FGeometryMaskCanvasId::IsNone

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskTypes.cpp, строка 77 · function

```
bool FGeometryMaskCanvasId::IsNone() const
```

Возвращает результат Name.IsNone без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает Name.IsNone()
```

<a id="sym-882060"></a>

## FGeometryMaskCanvasId::ResetToNone

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskTypes.cpp, строка 82 · function

```
void FGeometryMaskCanvasId::ResetToNone()
```

AST · строки 82–87

```
84 Записывает в Level значение nullptr
85 Записывает в SceneViewIndex значение 0
86 Записывает в Name значение NAME_None
```

<a id="sym-882061"></a>

## FGeometryMaskCanvasId::ToString

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskTypes.cpp, строка 89 · function

```
FString FGeometryMaskCanvasId::ToString() const
```

AST · строки 89–105

```
91 Объявляет — FString LevelLabel = TEXT("(None)");
92 Объявляет — FString WorldLabel = TEXT("(Transient)");
93 Объявляет — FString WorldTypeLabel = TEXT("");
94 Если (const ULevel* ResolvedLevel = Level.ResolveObjectPtr())
96   Если (ResolvedLevel->OwningWorld)
98     Записывает в WorldLabel значение ResolvedLevel->OwningWorld->GetName()
99     Записывает в WorldTypeLabel значение LexToString(ResolvedLevel->OwningWorld->WorldType)
101   Записывает в LevelLabel значение ResolvedLevel->GetName()
104 Возвращает FString::Printf(TEXT("%s(%s - %s).%s"), *LevelLabel, *WorldLabel, *WorldTypeLabel, *Name.ToString())
```

<a id="sym-882062"></a>

## FGeometryMaskDrawingContext::FGeometryMaskDrawingContext

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskTypes.cpp, строка 107 · function

```
FGeometryMaskDrawingContext::FGeometryMaskDrawingContext(TObjectKey<ULevel> InLevel,const uint8 InSceneViewIndex)
```

AST · строки 107–113

```
108 Инициализирует — : Level(MoveTemp(InLevel)) , SceneViewIndex(InSceneViewIndex) , ViewportSize(ForceInit) , ViewProjectionMatrix(ForceInit)
112 Пустое тело функции.
```

<a id="sym-882063"></a>

## FGeometryMaskDrawingContext::FGeometryMaskDrawingContext

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskTypes.cpp, строка 115 · function

```
FGeometryMaskDrawingContext::FGeometryMaskDrawingContext(const ULevel * InLevel,const uint8 InSceneViewIndex)
```

AST · строки 115–121

```
116 Инициализирует — : Level(InLevel) , SceneViewIndex(InSceneViewIndex) , ViewportSize(ForceInit) , ViewProjectionMatrix(ForceInit)
120 Пустое тело функции.
```

<a id="sym-882064"></a>

## FGeometryMaskDrawingContext::FGeometryMaskDrawingContext

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskTypes.cpp, строка 123 · function

```
FGeometryMaskDrawingContext::FGeometryMaskDrawingContext(EForceInit)
```

AST · строки 123–128

```
124 Инициализирует — : Level(nullptr) , ViewportSize(ForceInit) , ViewProjectionMatrix(ForceInit)
127 Пустое тело функции.
```

<a id="sym-882065"></a>

## FGeometryMaskDrawingContext::IsValid

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskTypes.cpp, строка 130 · function

```
bool FGeometryMaskDrawingContext::IsValid() const
```

AST · строки 130–133

```
132 Возвращает Level.ResolveObjectPtr() != nullptr
```

<a id="sym-882066"></a>

## UGeometryMaskCanvasReferenceComponentBase::~UGeometryMaskCanvasReferenceComponentBase

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskTypes.cpp, строка 135 · function

```
UGeometryMaskCanvasReferenceComponentBase::~UGeometryMaskCanvasReferenceComponentBase()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает Cleanup()
```

<a id="sym-882067"></a>

## UGeometryMaskCanvasReferenceComponentBase::GetTexture

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskTypes.cpp, строка 140 · function

```
UCanvasRenderTarget2D * UGeometryMaskCanvasReferenceComponentBase::GetTexture() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 140–143

```
142 Возвращает nullptr
```

<a id="sym-882068"></a>

## UGeometryMaskCanvasReferenceComponentBase::GetRenderTarget

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskTypes.cpp, строка 145 · function

```
UTextureRenderTarget2DArray * UGeometryMaskCanvasReferenceComponentBase::GetRenderTarget() const
```

AST · строки 145–149

```
147 Объявляет — const UGeometryMaskCanvas* Canvas = CanvasWeak.Get();
148 Возвращает Canvas ? Canvas->GetRenderTarget() : nullptr
```

<a id="sym-882069"></a>

## UGeometryMaskCanvasReferenceComponentBase::BeginPlay

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskTypes.cpp, строка 151 · function

```
void UGeometryMaskCanvasReferenceComponentBase::BeginPlay()
```

AST · строки 151–156

```
153 Вызывает Super::BeginPlay()
155 Вызывает TryResolveCanvas()
```

<a id="sym-882070"></a>

## UGeometryMaskCanvasReferenceComponentBase::PostLoad

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskTypes.cpp, строка 158 · function

```
void UGeometryMaskCanvasReferenceComponentBase::PostLoad()
```

AST · строки 158–166

```
160 Вызывает Super::PostLoad()
162 Если (!IsTemplate())
164   Вызывает TryResolveCanvas()
```

<a id="sym-882071"></a>

## UGeometryMaskCanvasReferenceComponentBase::OnRegister

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskTypes.cpp, строка 168 · function

```
void UGeometryMaskCanvasReferenceComponentBase::OnRegister()
```

AST · строки 168–176

```
170 Вызывает Super::OnRegister()
172 Если (!IsTemplate())
174   Вызывает TryResolveCanvas()
```

<a id="sym-882072"></a>

## UGeometryMaskCanvasReferenceComponentBase::TryResolveNamedCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskTypes.cpp, строка 178 · function

```
bool UGeometryMaskCanvasReferenceComponentBase::TryResolveNamedCanvas(FName InCanvasName)
```

AST · строки 178–217

```
180 Объявляет — auto BroadcastSetCanvas = [this](const UGeometryMaskCanvas* InCanvas) { ReceiveSetCanvas(InCanvas); OnSetCanvasDelegate.Broadcast(InCanvas); };
187 Объявляет — UGeometryMaskCanvas* Canvas = CanvasWeak.Get();
189 Если (Canvas)
192   Если (Canvas->GetFName() == InCanvasName)
194     Возвращает true
198   Вызывает CanvasWeak.Reset()
201 Если (UGeometryMaskWorldSubsystem* Subsystem = GetWorld()->GetSubsystem<UGeometryMaskWorldSubsystem>())
203   Записывает в Canvas значение Subsystem->GetNamedCanvas(GetComponentLevel(), InCanvasName, this)
205   Записывает в CanvasWeak значение Canvas
207   Если (!FUObjectThreadContext::Get().IsRoutingPostLoad)
209     Если (Canvas)
211       Вызывает BroadcastSetCanvas(Canvas)
216 Возвращает CanvasWeak.IsValid()
```

<a id="sym-882073"></a>

## UGeometryMaskCanvasReferenceComponentBase::TryResolveNamedCanvas::__anon18bc62690102

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskTypes.cpp, строка 181 · function

```
UGeometryMaskCanvasReferenceComponentBase::TryResolveNamedCanvas::__anon18bc62690102(const UGeometryMaskCanvas* InCanvas)
```

Лямбда AST · строки 181–184

```
180 Захват лямбды — [this]
182 Вызывает ReceiveSetCanvas(InCanvas)
183 Вызывает OnSetCanvasDelegate.Broadcast(InCanvas)
```

<a id="sym-882074"></a>

## UGeometryMaskCanvasReferenceComponentBase::Cleanup

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskTypes.cpp, строка 219 · function

```
bool UGeometryMaskCanvasReferenceComponentBase::Cleanup()
```

AST · строки 219–227

```
221 Если (!GEngine)
223   Возвращает false
226 Возвращает true
```

<a id="sym-882075"></a>

## UGeometryMaskCanvasReferenceComponentBase::ForEachUsedCanvasName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskTypes.cpp, строка 229 · function

```
bool UGeometryMaskCanvasReferenceComponentBase::ForEachUsedCanvasName(TFunctionRef<bool (FName)> InFunc) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 229–232

```
231 Возвращает true
```

<a id="sym-882076"></a>

## UGeometryMaskWorldSubsystem::Initialize

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWorldSubsystem.cpp, строка 15 · function

```
void UGeometryMaskWorldSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 15–22

```
17 Вызывает Super::Initialize(Collection)
19 Объявляет — UWorld* World = GetWorld();
21 Записывает в GeometryMaskSceneViewExtension значение FSceneViewExtensions::NewExtension<FGeometryMaskSceneViewExtension>(World)
```

<a id="sym-882077"></a>

## UGeometryMaskWorldSubsystem::Deinitialize

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWorldSubsystem.cpp, строка 24 · function

```
void UGeometryMaskWorldSubsystem::Deinitialize()
```

AST · строки 24–41

```
26 Вызывает Super::Deinitialize()
28 Перебор — for (const TPair<TWeakObjectPtr<const ULevel>, FGeometryMaskLevelState>& LevelState : LevelStates)
30   Перебор — for (const TPair<FName, TObjectPtr<UGeometryMaskCanvas>>& NamedCanvas : LevelState.Value.NamedCanvases)
32     Если (NamedCanvas.Value)
34       Вызывает NamedCanvas.Value->Free()
35       Вызывает OnGeometryMaskCanvasDestroyedDelegate.Broadcast(NamedCanvas.Value->GetCanvasId())
40 Вызывает LevelStates.Empty()
```

<a id="sym-882078"></a>

## UGeometryMaskWorldSubsystem::FindLevelState

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWorldSubsystem.cpp, строка 43 · function

```
const FGeometryMaskLevelState * UGeometryMaskWorldSubsystem::FindLevelState(const ULevel * InLevel) const
```

AST · строки 43–46

```
45 Возвращает InLevel ? LevelStates.Find(InLevel) : nullptr
```

<a id="sym-882079"></a>

## UGeometryMaskWorldSubsystem::FindOrAddLevelState

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWorldSubsystem.cpp, строка 48 · function

```
FGeometryMaskLevelState & UGeometryMaskWorldSubsystem::FindOrAddLevelState(const ULevel * InLevel)
```

Границы Ctags · строки 48–69

```
50 Вызывает check(IsValid(InLevel))
52 Объявляет — FGeometryMaskLevelState* LevelState = LevelStates.Find(InLevel);
53 Если (!LevelState)
55   Записывает в LevelState значение &LevelStates.Add(InLevel)
57   Объявляет — const FName ObjectName = MakeUniqueObjectName(this, UTextureRenderTarget2DArray::StaticClass(), FName(FString::Printf(TEXT("GeometryMaskRenderTarget"))));
58   Записывает в LevelState->RenderTarget значение NewObject<UTextureRenderTarget2DArray>(this, ObjectName)
60   Записывает в LevelState->RenderTarget->ClearColor значение FLinearColor::Black
61   Записывает в LevelState->RenderTarget->bForceLinearGamma значение false
62   Записывает в LevelState->RenderTarget->bCanCreateUAV значение true
63   Записывает в LevelState->RenderTarget->bTargetArraySlicesIndependently значение true
65   Объявляет — constexpr int32 Slices = 1;
66   Вызывает LevelState->RenderTarget->Init(FMath::Max(1, SharedData->TextureSize.X), FMath::Max(1, SharedData->TextureSize.Y), Slices, PF_R16F)
68 Возвращает *LevelState
```

<a id="sym-882080"></a>

## FGeometryMaskLevelState::AcquireAvailableSliceIndex

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWorldSubsystem.cpp, строка 71 · function

```
int32 FGeometryMaskLevelState::AcquireAvailableSliceIndex()
```

AST · строки 71–119

```
73 Если (!RenderTarget)
75   Возвращает INDEX_NONE
78 Вызывает CleanupUnusedCanvases()
81 Объявляет — constexpr int32 MaxSlices = 128;
83 Цикл — for (int32 SliceIndex = 0; SliceIndex < MaxSlices; ++SliceIndex)
85   Объявляет — bool bSliceIndexAvailable = true;
87   Перебор — for (const TWeakInterfacePtr<const IGeometryMaskClient>& MaskClientWeak : MaskClients)
89     Если (const IGeometryMaskClient* MaskClient = MaskClientWeak.Get())
91       Вызывает MaskClient->ForEachUsedCanvasName( [This=this, SliceIndex, &bSliceIndexAvailable](FName InCanvasName) { const UGeometryMaskCanvas* const Canvas = This->NamedCanvases.FindRef(InCanvasName); if (Canvas && SliceIndex == Canvas->GetRenderTargetSliceIndex()) { bSliceIndexAvailable = false; return false; // break } return true; // continue })
105   Если (bSliceIndexAvailable)
108     Если (SliceIndex >= RenderTarget->Slices)
110       Записывает в RenderTarget->Slices значение SliceIndex + 1
111       Вызывает UE::GeometryMask::UpdateRenderTarget(RenderTarget)
113     Возвращает SliceIndex
117 Вызывает ensureMsgf(0, TEXT("Unexpectedly found no index available below %d"), MaxSlices)
118 Возвращает INDEX_NONE
```

<a id="sym-882081"></a>

## FGeometryMaskLevelState::AcquireAvailableSliceIndex::__anon349156ab0102

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWorldSubsystem.cpp, строка 93 · function

```
FGeometryMaskLevelState::AcquireAvailableSliceIndex::__anon349156ab0102(FName InCanvasName)
```

Лямбда AST · строки 93–101

```
92 Захват лямбды — [This=this, SliceIndex, &bSliceIndexAvailable]
94 Объявляет — const UGeometryMaskCanvas* const Canvas = This->NamedCanvases.FindRef(InCanvasName);
95 Если (Canvas && SliceIndex == Canvas->GetRenderTargetSliceIndex())
97   Записывает в bSliceIndexAvailable значение false
98   Возвращает false
100 Возвращает true
```

<a id="sym-882082"></a>

## FGeometryMaskLevelState::CleanupUnusedCanvases

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWorldSubsystem.cpp, строка 121 · function

```
void FGeometryMaskLevelState::CleanupUnusedCanvases()
```

AST · строки 121–148

```
123 Объявляет — TSet<FName> UsedCanvasNames;
124 Перебор — for (const TWeakInterfacePtr<const IGeometryMaskClient>& MaskClientWeak : MaskClients)
126   Если (const IGeometryMaskClient* MaskClient = MaskClientWeak.Get())
128     Вызывает MaskClient->ForEachUsedCanvasName( [&UsedCanvasNames](FName InCanvasName) { UsedCanvasNames.Add(InCanvasName); return true; // continue })
137 Цикл — for (TMap<FName, TObjectPtr<UGeometryMaskCanvas>>::TIterator Iter(NamedCanvases); Iter; ++Iter)
139   Если (!UsedCanvasNames.Contains(Iter->Key))
141     Если (Iter->Value)
143       Вызывает Iter->Value->Free()
145     Вызывает Iter.RemoveCurrent()
```

<a id="sym-882083"></a>

## FGeometryMaskLevelState::CleanupUnusedCanvases::__anon349156ab0202

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWorldSubsystem.cpp, строка 130 · function

```
FGeometryMaskLevelState::CleanupUnusedCanvases::__anon349156ab0202(FName InCanvasName)
```

Лямбда AST · строки 130–133

```
129 Захват лямбды — [&UsedCanvasNames]
131 Вызывает UsedCanvasNames.Add(InCanvasName)
132 Возвращает true
```

<a id="sym-882084"></a>

## UGeometryMaskWorldSubsystem::UGeometryMaskWorldSubsystem

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWorldSubsystem.cpp, строка 150 · function

```
UGeometryMaskWorldSubsystem::UGeometryMaskWorldSubsystem()
```

AST · строки 150–153

```
152 Записывает в SharedData значение MakeShared<FGeometryMaskCanvasSharedData>()
```

<a id="sym-882085"></a>

## UGeometryMaskWorldSubsystem::GetNamedCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWorldSubsystem.cpp, строка 155 · function

```
UGeometryMaskCanvas * UGeometryMaskWorldSubsystem::GetNamedCanvas(const ULevel * InLevel,FName InName)
```

Возвращает результат GetNamedCanvas с аргументами InLevel, InName, /*MaskClient*/nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает GetNamedCanvas(InLevel, InName, /*MaskClient*/nullptr)
```

<a id="sym-882086"></a>

## UGeometryMaskWorldSubsystem::GetNamedCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWorldSubsystem.cpp, строка 160 · function

```
UGeometryMaskCanvas * UGeometryMaskWorldSubsystem::GetNamedCanvas(const ULevel * InLevel,FName InName,const IGeometryMaskClient * InMaskClient)
```

AST · строки 160–204

```
162 Если (InName.IsNone() || !InLevel)
164   Возвращает nullptr
168 Объявляет — auto RegisterMaskClient = [InMaskClient](FGeometryMaskLevelState& InLevelState) { if (InMaskClient) { InLevelState.MaskClients.AddUnique(InMaskClient); InLevelState.CleanupUnusedCanvases(); } };
177 Если (FGeometryMaskLevelState* LevelState = LevelStates.Find(InLevel))
179   Если (UGeometryMaskCanvas* FoundCanvas = LevelState->NamedCanvases.FindRef(InName))
181     Вызывает RegisterMaskClient(*LevelState)
182     Возвращает FoundCanvas
186 Объявляет — const FName ObjectName = MakeUniqueObjectName(this, UGeometryMaskCanvas::StaticClass(), FName(FString::Printf(TEXT("GeometryMaskCanvas_%s_"), *InName.ToString())));
188 Объявляет — FGeometryMaskLevelState& LevelState = FindOrAddLevelState(InLevel);
189 Вызывает RegisterMaskClient(LevelState)
191 Объявляет — const TObjectPtr<UGeometryMaskCanvas>& NewCanvas = LevelState.NamedCanvases.Emplace(InName, NewObject<UGeometryMaskCanvas>(this, ObjectName));
193 Объявляет — UGeometryMaskCanvas::FInitParams InitParams;
194 Записывает в InitParams.Level значение InLevel
195 Записывает в InitParams.CanvasName значение InName
196 Записывает в InitParams.RenderTarget значение LevelState.RenderTarget
197 Записывает в InitParams.SliceIndex значение LevelState.AcquireAvailableSliceIndex()
198 Записывает в InitParams.SharedData значение SharedData
200 Вызывает NewCanvas->Initialize(InitParams)
201 Вызывает OnGeometryMaskCanvasCreatedDelegate.Broadcast(NewCanvas)
203 Возвращает NewCanvas
```

<a id="sym-882087"></a>

## UGeometryMaskWorldSubsystem::GetNamedCanvas::__anon349156ab0302

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWorldSubsystem.cpp, строка 169 · function

```
UGeometryMaskWorldSubsystem::GetNamedCanvas::__anon349156ab0302(FGeometryMaskLevelState& InLevelState)
```

Лямбда AST · строки 169–175

```
168 Захват лямбды — [InMaskClient]
170 Если (InMaskClient)
172   Вызывает InLevelState.MaskClients.AddUnique(InMaskClient)
173   Вызывает InLevelState.CleanupUnusedCanvases()
```

<a id="sym-882088"></a>

## UGeometryMaskWorldSubsystem::GetCanvasNames

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWorldSubsystem.cpp, строка 206 · function

```
TArray<FName> UGeometryMaskWorldSubsystem::GetCanvasNames(const ULevel * InLevel)
```

AST · строки 206–214

```
208 Объявляет — TArray<FName> CanvasNames;
209 Если (const FGeometryMaskLevelState* LevelState = FindLevelState(InLevel))
211   Вызывает LevelState->NamedCanvases.GenerateKeyArray(CanvasNames)
213 Возвращает CanvasNames
```

<a id="sym-882089"></a>

## UGeometryMaskWorldSubsystem::RemoveWithoutWriters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWorldSubsystem.cpp, строка 216 · function

```
int32 UGeometryMaskWorldSubsystem::RemoveWithoutWriters()
```

AST · строки 216–249

```
218 Объявляет — int32 NumRemoved = 0;
220 Объявляет — TMap<FName, TObjectPtr<UGeometryMaskCanvas>> UsedCanvases;
221 Вызывает UsedCanvases.Reserve(LevelStates.Num())
223 Цикл — for (decltype(LevelStates)::TIterator LevelStateIter(LevelStates); LevelStateIter; ++LevelStateIter)
225   Объявляет — FGeometryMaskLevelState& LevelState = LevelStateIter.Value();
227   Цикл — for (decltype(LevelState.NamedCanvases)::TIterator CanvasIter(LevelState.NamedCanvases); CanvasIter; ++CanvasIter)
229     Объявляет — TObjectPtr<UGeometryMaskCanvas> NamedCanvas = CanvasIter.Value();
230     Если (IsValid(NamedCanvas))
232       Если (NamedCanvas->GetWriters().IsEmpty())
234         Вызывает OnGeometryMaskCanvasDestroyedDelegate.Broadcast(NamedCanvas->GetCanvasId())
237       Вызывает CanvasIter.RemoveCurrent()
238       Операция — ++NumRemoved
242   Если (LevelState.NamedCanvases.IsEmpty())
244     Вызывает LevelStateIter.RemoveCurrent()
248 Возвращает NumRemoved
```

<a id="sym-882090"></a>

## UGeometryMaskWriteMeshComponent::UGeometryMaskWriteMeshComponent

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriteComponent.cpp, строка 16 · function

```
UGeometryMaskWriteMeshComponent::UGeometryMaskWriteMeshComponent()
```

AST · строки 16–19

```
18 Записывает в MaskWriter значение UE::GeometryMask::FMaskWriter::Create()
```

<a id="sym-882091"></a>

## UGeometryMaskWriteMeshComponent::IsMaskWriterEnabled

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriteComponent.cpp, строка 21 · function

```
bool UGeometryMaskWriteMeshComponent::IsMaskWriterEnabled() const
```

Возвращает результат IsRegistered без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает IsRegistered()
```

<a id="sym-882092"></a>

## UGeometryMaskWriteMeshComponent::SetParameters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriteComponent.cpp, строка 26 · function

```
void UGeometryMaskWriteMeshComponent::SetParameters(FGeometryMaskWriteParameters & InParameters)
```

AST · строки 26–44

```
28 Записывает в Parameters значение InParameters
30 Объявляет — UGeometryMaskCanvas* Canvas = CanvasWeak.Get();
33 Если (Canvas && Canvas->GetFName() != InParameters.CanvasName)
35   Вызывает Canvas->RemoveWriter(this)
36   Вызывает CanvasWeak.Reset()
40 Если (!CanvasWeak.IsValid())
42   Вызывает TryResolveCanvas()
```

<a id="sym-882093"></a>

## UGeometryMaskWriteMeshComponent::DrawToCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriteComponent.cpp, строка 46 · function

```
void UGeometryMaskWriteMeshComponent::DrawToCanvas(FCanvas * InCanvas)
```

AST · строки 46–55

```
48 Вызывает MaskWriter->DrawToCanvas(UE::GeometryMask::FMaskWriter::FDrawParams { .Canvas = InCanvas, .Actor = GetOwner(), .Parameters = &Parameters, .bWriteWhenHidden = bWriteWhenHidden, })
```

<a id="sym-882094"></a>

## UGeometryMaskWriteMeshComponent::GetMaskWriter

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriteComponent.cpp, строка 57 · function

```
UE::GeometryMask::FMaskWriter * UGeometryMaskWriteMeshComponent::GetMaskWriter()
```

Возвращает результат MaskWriter.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает MaskWriter.Get()
```

<a id="sym-882095"></a>

## UGeometryMaskWriteMeshComponent::OnComponentDestroyed

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriteComponent.cpp, строка 62 · function

```
void UGeometryMaskWriteMeshComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

AST · строки 62–67

```
64 Вызывает Super::OnComponentDestroyed(bDestroyingHierarchy)
66 Вызывает Cleanup()
```

<a id="sym-882096"></a>

## UGeometryMaskWriteMeshComponent::ForEachUsedCanvasName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriteComponent.cpp, строка 69 · function

```
bool UGeometryMaskWriteMeshComponent::ForEachUsedCanvasName(TFunctionRef<bool (FName)> InFunc) const
```

Возвращает результат InFunc с аргументами Parameters.CanvasName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает InFunc(Parameters.CanvasName)
```

<a id="sym-882097"></a>

## UGeometryMaskWriteMeshComponent::UpdateCachedData

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriteComponent.cpp, строка 74 · function

```
void UGeometryMaskWriteMeshComponent::UpdateCachedData()
```

AST · строки 74–76

```
75 Пустое тело функции.
```

<a id="sym-882098"></a>

## UGeometryMaskWriteMeshComponent::UpdateCachedStaticMeshData

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriteComponent.cpp, строка 78 · function

```
void UGeometryMaskWriteMeshComponent::UpdateCachedStaticMeshData(TConstArrayView<UPrimitiveComponent * > InPrimitiveComponents)
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-882099"></a>

## UGeometryMaskWriteMeshComponent::UpdateCachedDynamicMeshData

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriteComponent.cpp, строка 82 · function

```
void UGeometryMaskWriteMeshComponent::UpdateCachedDynamicMeshData(TConstArrayView<UPrimitiveComponent * > InPrimitiveComponents)
```

AST · строки 82–84

```
83 Пустое тело функции.
```

<a id="sym-882100"></a>

## UGeometryMaskWriteMeshComponent::OnStaticMeshChanged

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriteComponent.cpp, строка 87 · function

```
void UGeometryMaskWriteMeshComponent::OnStaticMeshChanged(UStaticMeshComponent * InStaticMeshComponent)
```

AST · строки 87–89

```
88 Пустое тело функции.
```

<a id="sym-882101"></a>

## UGeometryMaskWriteMeshComponent::OnDynamicMeshChanged

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriteComponent.cpp, строка 92 · function

```
void UGeometryMaskWriteMeshComponent::OnDynamicMeshChanged(UDynamicMeshComponent * InDynamicMeshComponent)
```

AST · строки 92–94

```
93 Пустое тело функции.
```

<a id="sym-882102"></a>

## UGeometryMaskWriteMeshComponent::TryResolveCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriteComponent.cpp, строка 96 · function

```
bool UGeometryMaskWriteMeshComponent::TryResolveCanvas()
```

AST · строки 96–109

```
98 Если (TryResolveNamedCanvas(Parameters.CanvasName))
100   Если (UGeometryMaskCanvas* Canvas = CanvasWeak.Get())
103     Вызывает Canvas->AddWriter(this)
104     Возвращает true
108 Возвращает false
```

<a id="sym-882103"></a>

## UGeometryMaskWriteMeshComponent::Cleanup

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriteComponent.cpp, строка 111 · function

```
bool UGeometryMaskWriteMeshComponent::Cleanup()
```

AST · строки 111–126

```
113 Если (!Super::Cleanup())
115   Возвращает false
118 Если (UGeometryMaskCanvas* Canvas = CanvasWeak.Get())
120   Вызывает Canvas->RemoveWriter(this)
121   Вызывает CanvasWeak.Reset()
122   Возвращает true
125 Возвращает false
```

<a id="sym-882104"></a>

## UGeometryMaskWriteMeshComponent::ResetCachedData

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriteComponent.cpp, строка 128 · function

```
void UGeometryMaskWriteMeshComponent::ResetCachedData()
```

AST · строки 128–130

```
129 Пустое тело функции.
```

<a id="sym-882105"></a>

## UE::GeometryMask::FMaskWriter::Create

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriter.cpp, строка 19 · function

```
TSharedRef<FMaskWriter> UE::GeometryMask::FMaskWriter::Create()
```

AST · строки 19–22

```
21 Возвращает MakeShared<FMaskWriter>()
```

<a id="sym-882106"></a>

## UE::GeometryMask::FMaskWriter::DrawToCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriter.cpp, строка 24 · function

```
void UE::GeometryMask::FMaskWriter::DrawToCanvas(const FDrawParams & InParams)
```

AST с фрагментами · строки 24–103

```
26 Если (!InParams.Canvas || (!InParams.bWriteWhenHidden && InParams.Actor && InParams.Actor->IsHidden()))
28   Завершает вызов без значения
31 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FGeometryMaskWriter::DrawToCanvas)
32 Вызывает UpdateCachedData(InParams.Actor)
34 Объявляет — const FLinearColor Color = InParams.Parameters->OperationType == EGeometryMaskCompositeOperation::Subtract ? FLinearColor::Black : FLinearColor::White;
38 Объявляет — constexpr ESimpleElementBlendMode ElementBlendMode = ESimpleElementBlendMode::SE_BLEND_Opaque;
39 Объявляет — const FHitProxyId CanvasHitProxyId = InParams.Canvas->GetHitProxyId();
41 Цикл — for (TMap<TObjectKey<UPrimitiveComponent>, FObjectKey>::TIterator Iter(CachedComponents); Iter; ++Iter)
43   Если (!CachedMeshData.Contains(Iter->Value))
45     Вызывает Iter.RemoveCurrent()
46     Переходит к следующей итерации — continue;
49   Объявляет — const UPrimitiveComponent* const Component = Iter->Key.ResolveObjectPtr();
50   Если (!Component)
52     Вызывает Iter.RemoveCurrent()
53     Переходит к следующей итерации — continue;
56   Объявляет — const FTransform& LocalToWorld = Component->GetComponentToWorld();
57   Объявляет — const FGeometryMaskBatchElementData& MeshBatchElementData = CachedMeshData[Iter->Value];
59   Вызывает InParams.Canvas->PushAbsoluteTransform(LocalToWorld.ToMatrixWithScale())
60   Операция — ON_SCOPE_EXIT { InParams.Canvas->PopTransform(); }
65   Объявляет — FBatchedElements* const CanvasTriangleBatchedElements = InParams.Canvas->GetBatchedElements(FCanvas::ET_Triangle);
66   Вызывает CanvasTriangleBatchedElements->AddReserveVertices(MeshBatchElementData.Vertices.Num())
67   Вызывает CanvasTriangleBatchedElements->AddReserveTriangles(MeshBatchElementData.NumTriangles, GWhiteTexture, ElementBlendMode)
69   Объявляет — auto AddVertex = [CanvasTriangleBatchedElements, &MeshBatchElementData, CanvasHitProxyId, &Color](int32 VertexIdx) -> int32 { return CanvasTriangleBatchedElements->AddVertexf( MeshBatchElementData.Vertices[VertexIdx], FVector2f::ZeroVector, Color, CanvasHitProxyId); };
80   Объявляет — int32 InitialIndex = 0;
82   Если (!MeshBatchElementData.Vertices.IsEmpty())
84     Записывает в InitialIndex значение AddVertex(0)
85     Цикл — for (int32 VertexIdx = 1; VertexIdx < MeshBatchElementData.Vertices.Num(); ++VertexIdx)
87       Вызывает AddVertex(VertexIdx)
91   Цикл — for (int32 VertexIdx = 0; VertexIdx <= MeshBatchElementData.Indices.Num() - 3; VertexIdx += 3)
96     Объявляет — const int32 V0 = InitialIndex + MeshBatchElementData.Indices[VertexIdx];
97     Объявляет — const int32 V1 = InitialIndex + MeshBatchElementData.Indices[VertexIdx + 1];
98     Объявляет — const int32 V2 = InitialIndex + MeshBatchElementData.Indices[VertexIdx + 2];
100     Вызывает CanvasTriangleBatchedElements->AddTriangle(V0, V1, V2, GWhiteTexture, ElementBlendMode)
```

<a id="sym-882107"></a>

## UE::GeometryMask::FMaskWriter::DrawToCanvas::__anonfde70b910102

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriter.cpp, строка 70 · function

```
int32 UE::GeometryMask::FMaskWriter::DrawToCanvas::__anonfde70b910102(int32 VertexIdx)
```

Лямбда AST · строки 70–76

```
69 Захват лямбды — [CanvasTriangleBatchedElements, &MeshBatchElementData, CanvasHitProxyId, &Color]
71 Возвращает CanvasTriangleBatchedElements->AddVertexf( MeshBatchElementData.Vertices[VertexIdx], FVector2f::ZeroVector, Color, CanvasHitProxyId)
```

<a id="sym-882108"></a>

## UE::GeometryMask::FMaskWriter::ForEachMaskPrimitive

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriter.cpp, строка 105 · function

```
void UE::GeometryMask::FMaskWriter::ForEachMaskPrimitive(TFunctionRef<void (TNotNull<const UPrimitiveComponent * >)> InFunc) const
```

AST · строки 105–114

```
107 Перебор — for (const TPair<TObjectKey<UPrimitiveComponent>, FObjectKey>& Pair : CachedComponents)
109   Если (UPrimitiveComponent* Component = Pair.Key.ResolveObjectPtr())
111     Вызывает InFunc(Component)
```

<a id="sym-882109"></a>

## UE::GeometryMask::FMaskWriter::ResetCachedData

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriter.cpp, строка 116 · function

```
void UE::GeometryMask::FMaskWriter::ResetCachedData()
```

AST · строки 116–121

```
118 Вызывает LastPrimitiveComponentCountMap.Reset()
119 Вызывает CachedComponents.Reset()
120 Вызывает CachedMeshData.Reset()
```

<a id="sym-882110"></a>

## UE::GeometryMask::FMaskWriter::UpdateCachedData

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriter.cpp, строка 123 · function

```
void UE::GeometryMask::FMaskWriter::UpdateCachedData(AActor * InActor)
```

AST · строки 123–141

```
125 Если (InActor)
127   Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
128   Вызывает InActor->GetComponents<UPrimitiveComponent>(PrimitiveComponents)
131   Объявляет — int32& LastPrimitiveComponentCount = LastPrimitiveComponentCountMap.FindOrAdd(InActor, 0);
132   Если (LastPrimitiveComponentCount == PrimitiveComponents.Num())
134     Завершает вызов без значения
137   Записывает в LastPrimitiveComponentCount значение PrimitiveComponents.Num()
138   Вызывает UpdateCachedStaticMeshData(PrimitiveComponents)
139   Вызывает UpdateCachedDynamicMeshData(PrimitiveComponents)
```

<a id="sym-882111"></a>

## UE::GeometryMask::FMaskWriter::UpdateCachedStaticMeshData

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriter.cpp, строка 143 · function

```
void UE::GeometryMask::FMaskWriter::UpdateCachedStaticMeshData(TConstArrayView<UPrimitiveComponent * > InPrimitiveComponents)
```

AST · строки 143–260

```
145 Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents;
146 Вызывает StaticMeshComponents.Reserve(InPrimitiveComponents.Num())
148 Вызывает Algo::TransformIf( InPrimitiveComponents, StaticMeshComponents, [](const UPrimitiveComponent* InComponent) { return InComponent->IsA<UStaticMeshComponent>(); }, [](UPrimitiveComponent* InComponent) { return Cast<UStaticMeshComponent>(InComponent); })
160 Если (StaticMeshComponents.IsEmpty())
162   Завершает вызов без значения
166 Вызывает StaticMeshComponents.SetNum(Algo::RemoveIf(StaticMeshComponents, [this](const UStaticMeshComponent* InStaticMeshComponent) { const UStaticMesh* StaticMesh = InStaticMeshComponent->GetStaticMesh(); if (!StaticMesh || !StaticMesh->HasValidRenderData()) { return true; } if (CachedComponents.Contains(InStaticMeshComponent) && CachedMeshData.Contains(StaticMesh)) { return true; } return false; }))
184 Ветка препроцессора — #if WITH_EDITOR
185   Перебор — for (UStaticMeshComponent* StaticMeshComponent : StaticMeshComponents)
187     Вызывает StaticMeshComponent->OnStaticMeshChanged().RemoveAll(this)
188     Вызывает StaticMeshComponent->OnStaticMeshChanged().AddSPLambda(this, [this](UStaticMeshComponent* InStaticMeshComponent) { OnStaticMeshChanged(InStaticMeshComponent); })
197 Объявляет — TArray<FObjectKey> StaticMeshObjects;
198 Вызывает StaticMeshObjects.Reserve(StaticMeshComponents.Num())
200 Объявляет — TArray<FStaticMeshLODResources*> StaticMeshResources;
201 Вызывает StaticMeshResources.Reserve(StaticMeshComponents.Num())
205 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGeometryMaskWriteMeshComponent::DrawToCanvas::CollectMeshResources)
206 Перебор — for (UStaticMeshComponent* StaticMeshComponent : StaticMeshComponents)
208   Если (UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh())
210     Если (!StaticMesh->HasValidRenderData())
212       Переходит к следующей итерации — continue;
215     Если (FStaticMeshRenderData* RenderData = StaticMesh->GetRenderData())
217       Если (RenderData->LODResources.IsEmpty())
219         Переходит к следующей итерации — continue;
222       Если (RenderData->LODResources[0].GetNumVertices() == 0)
224         Переходит к следующей итерации — continue;
227       Вызывает StaticMeshObjects.Add(StaticMesh)
228       Вызывает StaticMeshResources.Add(&RenderData->LODResources[0])
229       Вызывает CachedComponents.Add(StaticMeshComponent, StaticMesh)
236 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGeometryMaskWriteMeshComponent::DrawToCanvas::ConvertMeshResources)
238 Вызывает CachedMeshData.Reserve(CachedMeshData.Num() + StaticMeshObjects.Num())
240 Цикл — for (int32 MeshIdx = 0; MeshIdx < StaticMeshResources.Num(); ++MeshIdx)
242   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGeometryMaskWriteMeshComponent::DrawToCanvas::ConvertMeshResources::Task)
244   Объявляет — FStaticMeshLODResources* MeshResources = StaticMeshResources[MeshIdx];
245   Объявляет — const int32 NumVertices = MeshResources->GetNumVertices();
246   Объявляет — const int32 NumIndices = MeshResources->IndexBuffer.GetNumIndices();
247   Объявляет — const int32 NumTriangles = MeshResources->GetNumTriangles();
249   Объявляет — FGeometryMaskBatchElementData& MeshBatchElementData = CachedMeshData.Emplace(StaticMeshObjects[MeshIdx]);
250   Вызывает MeshBatchElementData.Reserve(NumVertices, NumIndices, NumTriangles)
251   Вызывает MeshResources->IndexBuffer.GetCopy(MeshBatchElementData.Indices)
253   Цикл — for (int32 VertexIdx = 0; VertexIdx < NumVertices; ++VertexIdx)
255     Вызывает MeshBatchElementData.Vertices.Add(FVector4f(MeshResources->VertexBuffers.PositionVertexBuffer.VertexPosition(VertexIdx)))
```

<a id="sym-882112"></a>

## UE::GeometryMask::FMaskWriter::UpdateCachedStaticMeshData::__anonfde70b910202

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriter.cpp, строка 152 · function

```
UE::GeometryMask::FMaskWriter::UpdateCachedStaticMeshData::__anonfde70b910202(const UPrimitiveComponent* InComponent)
```

Лямбда AST · строки 152–154

```
151 Захват лямбды — []
153 Возвращает InComponent->IsA<UStaticMeshComponent>()
```

<a id="sym-882113"></a>

## UE::GeometryMask::FMaskWriter::UpdateCachedStaticMeshData::__anonfde70b910302

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriter.cpp, строка 156 · function

```
UE::GeometryMask::FMaskWriter::UpdateCachedStaticMeshData::__anonfde70b910302(UPrimitiveComponent* InComponent)
```

Лямбда AST · строки 156–158

```
155 Захват лямбды — []
157 Возвращает Cast<UStaticMeshComponent>(InComponent)
```

<a id="sym-882114"></a>

## UE::GeometryMask::FMaskWriter::UpdateCachedStaticMeshData::__anonfde70b910402

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriter.cpp, строка 167 · function

```
UE::GeometryMask::FMaskWriter::UpdateCachedStaticMeshData::__anonfde70b910402(const UStaticMeshComponent* InStaticMeshComponent)
```

Лямбда AST · строки 167–181

```
166 Захват лямбды — [this]
168 Объявляет — const UStaticMesh* StaticMesh = InStaticMeshComponent->GetStaticMesh();
170 Если (!StaticMesh || !StaticMesh->HasValidRenderData())
172   Возвращает true
175 Если (CachedComponents.Contains(InStaticMeshComponent) && CachedMeshData.Contains(StaticMesh))
177   Возвращает true
180 Возвращает false
```

<a id="sym-882115"></a>

## UE::GeometryMask::FMaskWriter::UpdateCachedStaticMeshData::__anonfde70b910502

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriter.cpp, строка 190 · function

```
UE::GeometryMask::FMaskWriter::UpdateCachedStaticMeshData::__anonfde70b910502(UStaticMeshComponent* InStaticMeshComponent)
```

Лямбда AST · строки 190–192

```
189 Захват лямбды — [this]
191 Вызывает OnStaticMeshChanged(InStaticMeshComponent)
```

<a id="sym-882116"></a>

## UE::GeometryMask::FMaskWriter::UpdateCachedDynamicMeshData

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriter.cpp, строка 262 · function

```
void UE::GeometryMask::FMaskWriter::UpdateCachedDynamicMeshData(TConstArrayView<UPrimitiveComponent * > InPrimitiveComponents)
```

AST · строки 262–383

```
264 Объявляет — TArray<UDynamicMeshComponent*> DynamicMeshComponents;
265 Вызывает DynamicMeshComponents.Reserve(InPrimitiveComponents.Num())
267 Вызывает Algo::TransformIf( InPrimitiveComponents, DynamicMeshComponents, [](const UPrimitiveComponent* InComponent) { return InComponent->IsA<UDynamicMeshComponent>(); }, [](UPrimitiveComponent* InComponent) { return Cast<UDynamicMeshComponent>(InComponent); })
279 Если (DynamicMeshComponents.IsEmpty())
281   Завершает вызов без значения
285 Вызывает DynamicMeshComponents.SetNum(Algo::RemoveIf(DynamicMeshComponents, [this](UDynamicMeshComponent* InDynamicMeshComponent) { const UDynamicMesh* DynamicMesh = InDynamicMeshComponent->GetDynamicMesh(); if (!DynamicMesh || !DynamicMesh->GetMeshPtr()) { return true; } if (CachedComponents.Contains(InDynamicMeshComponent) && CachedMeshData.Contains(DynamicMesh)) { return true; } return false; }))
303 Перебор — for (UDynamicMeshComponent* DynamicMeshComponent : DynamicMeshComponents)
305   Если (FDynamicMesh3* DynamicMesh3 = DynamicMeshComponent->GetMesh())
307     Вызывает DynamicMesh3->SetShapeChangeStampEnabled(true)
310   Вызывает DynamicMeshComponent->OnMeshChanged.RemoveAll(this)
311   Вызывает DynamicMeshComponent->OnMeshChanged.AddSPLambda(this, [this, DynamicMeshComponent]() { OnDynamicMeshChanged(DynamicMeshComponent); })
319 Объявляет — TArray<FObjectKey> DynamicMeshObjects;
320 Вызывает DynamicMeshObjects.Reserve(DynamicMeshComponents.Num())
322 Объявляет — TArray<FDynamicMesh3*> DynamicMeshes;
323 Вызывает DynamicMeshes.Reserve(DynamicMeshComponents.Num())
327 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGeometryMaskWriteMeshComponent::DrawToCanvas::CollectMeshResources)
328 Перебор — for (UDynamicMeshComponent* DynamicMeshComponent : DynamicMeshComponents)
330   Если (UDynamicMesh* DynamicMeshObject = DynamicMeshComponent->GetDynamicMesh())
332     Если (FDynamicMesh3* DynamicMesh = DynamicMeshObject->GetMeshPtr())
334       Если (DynamicMesh->TriangleCount() == 0)
336         Переходит к следующей итерации — continue;
339       Вызывает DynamicMeshObjects.Add(DynamicMeshObject)
340       Вызывает DynamicMeshes.Add(DynamicMesh)
341       Вызывает CachedComponents.Add(DynamicMeshComponent, DynamicMeshObject)
349 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGeometryMaskWriteMeshComponent::DrawToCanvas::ConvertMeshResources)
351 Вызывает CachedMeshData.Reserve(CachedMeshData.Num() + DynamicMeshObjects.Num())
353 Цикл — for (int32 MeshIdx = 0; MeshIdx < DynamicMeshes.Num(); ++MeshIdx)
355   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGeometryMaskWriteMeshComponent::DrawToCanvas::ConvertMeshResources::Task)
357   Объявляет — FDynamicMesh3 CompactMesh;
358   Объявляет — const FDynamicMesh3* DynamicMesh = DynamicMeshes[MeshIdx];
359   Вызывает CompactMesh.CompactCopy(*DynamicMesh)
361   Объявляет — const int32 NumVertices = CompactMesh.VertexCount();
362   Объявляет — const int32 NumIndices = CompactMesh.TriangleCount() * 3;
363   Объявляет — const int32 NumTriangles = CompactMesh.TriangleCount();
365   Объявляет — FGeometryMaskBatchElementData& MeshBatchElementData = CachedMeshData.Emplace(DynamicMeshObjects[MeshIdx]);
366   Записывает в MeshBatchElementData.ChangeStamp значение DynamicMesh->GetChangeStamp()
367   Вызывает MeshBatchElementData.Reserve(NumVertices, NumIndices, NumTriangles)
369   Перебор — for (const int32 VertexIdx : CompactMesh.VertexIndicesItr())
371     Вызывает MeshBatchElementData.Vertices.Add(FVector4f(FVector3f(CompactMesh.GetVertex(VertexIdx))))
374   Перебор — for (const UE::Geometry::FIndex3i Triangle : CompactMesh.TrianglesItr())
376     Вызывает MeshBatchElementData.Indices.Append({ static_cast<uint32>(Triangle.A), static_cast<uint32>(Triangle.B), static_cast<uint32>(Triangle.C)})
```

<a id="sym-882117"></a>

## UE::GeometryMask::FMaskWriter::UpdateCachedDynamicMeshData::__anonfde70b910602

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriter.cpp, строка 271 · function

```
UE::GeometryMask::FMaskWriter::UpdateCachedDynamicMeshData::__anonfde70b910602(const UPrimitiveComponent* InComponent)
```

Лямбда AST · строки 271–273

```
270 Захват лямбды — []
272 Возвращает InComponent->IsA<UDynamicMeshComponent>()
```

<a id="sym-882118"></a>

## UE::GeometryMask::FMaskWriter::UpdateCachedDynamicMeshData::__anonfde70b910702

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriter.cpp, строка 275 · function

```
UE::GeometryMask::FMaskWriter::UpdateCachedDynamicMeshData::__anonfde70b910702(UPrimitiveComponent* InComponent)
```

Лямбда AST · строки 275–277

```
274 Захват лямбды — []
276 Возвращает Cast<UDynamicMeshComponent>(InComponent)
```

<a id="sym-882119"></a>

## UE::GeometryMask::FMaskWriter::UpdateCachedDynamicMeshData::__anonfde70b910802

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriter.cpp, строка 286 · function

```
UE::GeometryMask::FMaskWriter::UpdateCachedDynamicMeshData::__anonfde70b910802(UDynamicMeshComponent* InDynamicMeshComponent)
```

Лямбда AST · строки 286–300

```
285 Захват лямбды — [this]
287 Объявляет — const UDynamicMesh* DynamicMesh = InDynamicMeshComponent->GetDynamicMesh();
289 Если (!DynamicMesh || !DynamicMesh->GetMeshPtr())
291   Возвращает true
294 Если (CachedComponents.Contains(InDynamicMeshComponent) && CachedMeshData.Contains(DynamicMesh))
296   Возвращает true
299 Возвращает false
```

<a id="sym-882120"></a>

## UE::GeometryMask::FMaskWriter::UpdateCachedDynamicMeshData::__anonfde70b910902

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriter.cpp, строка 313 · function

```
UE::GeometryMask::FMaskWriter::UpdateCachedDynamicMeshData::__anonfde70b910902()
```

Лямбда AST · строки 313–315

```
312 Захват лямбды — [this, DynamicMeshComponent]
314 Вызывает OnDynamicMeshChanged(DynamicMeshComponent)
```

<a id="sym-882121"></a>

## UE::GeometryMask::FMaskWriter::OnStaticMeshChanged

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriter.cpp, строка 386 · function

```
void UE::GeometryMask::FMaskWriter::OnStaticMeshChanged(UStaticMeshComponent * InStaticMeshComponent)
```

Передаёт управление ResetCachedData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 386–390

```
389 Вызывает ResetCachedData()
```

<a id="sym-882122"></a>

## UE::GeometryMask::FMaskWriter::OnDynamicMeshChanged

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskWriter.cpp, строка 393 · function

```
void UE::GeometryMask::FMaskWriter::OnDynamicMeshChanged(UDynamicMeshComponent * InDynamicMeshComponent)
```

AST · строки 393–402

```
396 Если (FGeometryMaskBatchElementData* CachedData = CachedMeshData.Find(InDynamicMeshComponent->GetDynamicMesh()))
398   Записывает в CachedData->ChangeStamp значение INDEX_NONE
401 Вызывает ResetCachedData()
```

<a id="sym-882123"></a>

## IGeometryMaskPostProcess::~IGeometryMaskPostProcess

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess.h, строка 12 · prototype

```
IGeometryMaskPostProcess::~IGeometryMaskPostProcess()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-882124"></a>

## IGeometryMaskPostProcess::Execute

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess.h, строка 14 · prototype

```
void IGeometryMaskPostProcess::Execute(FRenderTarget * InTexture)
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-882125"></a>

## IGeometryMaskPostProcess::Execute_RenderThread

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess.h, строка 17 · prototype

```
void IGeometryMaskPostProcess::Execute_RenderThread(FRHICommandListImmediate & InRHICmdList,FRenderTarget * InTexture)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-882126"></a>

## TGeometryMaskPostProcess::TGeometryMaskPostProcess

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess.h, строка 25 · function

```
TGeometryMaskPostProcess::TGeometryMaskPostProcess(const InParametersType & InParameters)
```

AST · строки 25–26

```
26 Инициализирует — : Parameters(InParameters)
26 Пустое тело функции.
```

<a id="sym-882127"></a>

## TGeometryMaskPostProcess::GetParameters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess.h, строка 28 · function

```
const InParametersType & TGeometryMaskPostProcess::GetParameters() const
```

Границы Ctags · строки 28–31

```
30 Возвращает Parameters
```

<a id="sym-882128"></a>

## TGeometryMaskPostProcess::SetParameters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess.h, строка 33 · function

```
void TGeometryMaskPostProcess::SetParameters(const InParametersType & InParameters)
```

Выполняет присваивание Parameters из InParameters. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–36

```
35 Записывает в Parameters значение InParameters
```

<a id="sym-882129"></a>

## FGeometryMaskBlurCS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_Blur.cpp, строка 19 · prototype

```
FGeometryMaskBlurCS::DECLARE_GLOBAL_SHADER(FGeometryMaskBlurCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-882130"></a>

## FGeometryMaskBlurCS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_Blur.cpp, строка 20 · prototype

```
FGeometryMaskBlurCS::SHADER_USE_PARAMETER_STRUCT(FGeometryMaskBlurCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-882131"></a>

## FGeometryMaskBlurCS::ModifyCompilationEnvironment

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_Blur.cpp, строка 33 · function

```
void FGeometryMaskBlurCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 33–38

```
35 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
37 Вызывает OutEnvironment.SetDefine(TEXT("TILE_SIZE"), FComputeShaderUtils::kGolden2DGroupSize)
```

<a id="sym-882132"></a>

## UE::GeometryMask::Private::GetWeight

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_Blur.cpp, строка 47 · function

```
float UE::GeometryMask::Private::GetWeight(float InDistance,float InStrength)
```

AST · строки 47–57

```
49 Если (FMath::IsNearlyZero(InStrength))
51   Возвращает 0.0f
55 Объявляет — const float Strength2 = InStrength * InStrength;
56 Возвращает (1.0f / FMath::Sqrt(2 * PI * Strength2)) * FMath::Exp(-(InDistance * InDistance) / (2 * Strength2))
```

<a id="sym-882133"></a>

## UE::GeometryMask::Private::GetWeightAndOffset

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_Blur.cpp, строка 59 · function

```
FVector2f UE::GeometryMask::Private::GetWeightAndOffset(float InDistance,float InSigma)
```

AST · строки 59–76

```
61 Объявляет — const float Offset1 = InDistance;
62 Объявляет — const float Weight1 = GetWeight(Offset1, InSigma);
64 Объявляет — const float Offset2 = InDistance + 1;
65 Объявляет — const float Weight2 = GetWeight(Offset2, InSigma);
67 Объявляет — const float TotalWeight = Weight1 + Weight2;
69 Объявляет — float Offset = 0;
70 Если (TotalWeight > 0)
72   Записывает в Offset значение (Weight1*Offset1 + Weight2*Offset2) / TotalWeight
75 Возвращает FVector2f(TotalWeight, Offset)
```

<a id="sym-882134"></a>

## UE::GeometryMask::Private::ComputeWeights

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_Blur.cpp, строка 78 · function

```
int32 UE::GeometryMask::Private::ComputeWeights(int32 InKernelSize,float InSigma,TArray<FVector4f> & OutWeightsAndOffsets)
```

AST · строки 78–94

```
80 Объявляет — const int32 NumSamples = FMath::DivideAndRoundUp(InKernelSize, 2);
83 Вызывает OutWeightsAndOffsets.AddUninitialized(NumSamples % 2 == 0 ? NumSamples / 2 : NumSamples / 2 + 1)
85 Записывает в OutWeightsAndOffsets[0] значение FVector4f(FVector2f(GetWeight(0,InSigma), 0), GetWeightAndOffset(1, InSigma))
86 Объявляет — int32 SampleIndex = 1;
87 Цикл — for (int32 X = 3; X < InKernelSize; X += 4)
89   Записывает в OutWeightsAndOffsets[SampleIndex] значение FVector4f(GetWeightAndOffset((float)X, InSigma), GetWeightAndOffset((float)(X + 2), InSigma))
90   Операция — ++SampleIndex
93 Возвращает NumSamples
```

<a id="sym-882135"></a>

## UE::GeometryMask::Private::ComputeBlurWeights

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_Blur.cpp, строка 96 · function

```
int32 UE::GeometryMask::Private::ComputeBlurWeights(int32 InKernelSize,float InStdDev,TArray<FVector4f> & OutWeightsAndOffsets)
```

Возвращает результат ComputeWeights с аргументами InKernelSize, InStdDev, OutWeightsAndOffsets. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает ComputeWeights(InKernelSize, InStdDev, OutWeightsAndOffsets)
```

<a id="sym-882136"></a>

## UE::GeometryMask::Internal::ComputeEffectiveKernelSize

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_Blur.cpp, строка 105 · function

```
int32 UE::GeometryMask::Internal::ComputeEffectiveKernelSize(double InStrength)
```

AST · строки 105–120

```
109 Объявляет — int32 KernelSize = FMath::RoundToInt(InStrength * 4.0f);
111 Если (KernelSize % 2 == 0)
113   Операция — ++KernelSize
116 Объявляет — static constexpr int32 MaxKernelSize = 255;
117 Записывает в KernelSize значение FMath::Clamp(KernelSize, 3, MaxKernelSize)
119 Возвращает KernelSize
```

<a id="sym-882137"></a>

## UE::GeometryMask::Internal::ComputeEffectiveKernelSize2

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_Blur.cpp, строка 123 · function

```
int32 UE::GeometryMask::Internal::ComputeEffectiveKernelSize2(double InStrength)
```

AST · строки 123–139

```
127 Объявляет — int32 KernelSize = FMath::RoundToInt((InStrength * 2) + 1);
129 Если (KernelSize % 2 == 0)
131   Операция — ++KernelSize
134 Объявляет — static constexpr int32 MinKernelSize = 3;
135 Объявляет — static constexpr int32 MaxKernelSize = 255;
136 Записывает в KernelSize значение FMath::Clamp(KernelSize, MinKernelSize, MaxKernelSize)
138 Возвращает KernelSize
```

<a id="sym-882138"></a>

## FGeometryMaskPostProcess_Blur::FGeometryMaskPostProcess_Blur

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_Blur.cpp, строка 143 · function

```
FGeometryMaskPostProcess_Blur::FGeometryMaskPostProcess_Blur(const FGeometryMaskPostProcessParameters_Blur & InParameters)
```

AST · строки 143–146

```
144 Инициализирует — : Super(InParameters)
145 Пустое тело функции.
```

<a id="sym-882139"></a>

## FGeometryMaskPostProcess_Blur::Execute

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_Blur.cpp, строка 148 · function

```
void FGeometryMaskPostProcess_Blur::Execute(FRenderTarget * InTexture)
```

AST · строки 148–161

```
151 Если (!InTexture || !Parameters.bApplyBlur)
153   Завершает вызов без значения
156 Вызывает ENQUEUE_RENDER_COMMAND(CanvasRenderTargetMakeCurrentCommand)( [Self = AsShared(), InTexture](FRHICommandListImmediate& InRHICmdList) { Self->Execute_RenderThread(InRHICmdList, InTexture); })
```

<a id="sym-882140"></a>

## FGeometryMaskPostProcess_Blur::Execute::__anon3d4dc2c60102

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_Blur.cpp, строка 158 · function

```
FGeometryMaskPostProcess_Blur::Execute::__anon3d4dc2c60102(FRHICommandListImmediate& InRHICmdList)
```

Лямбда AST · строки 158–160

```
157 Захват лямбды — [Self = AsShared(), InTexture]
159 Вызывает Self->Execute_RenderThread(InRHICmdList, InTexture)
```

<a id="sym-882141"></a>

## FGeometryMaskPostProcess_Blur::Execute_RenderThread

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_Blur.cpp, строка 163 · function

```
void FGeometryMaskPostProcess_Blur::Execute_RenderThread(FRHICommandListImmediate & InRHICmdList,FRenderTarget * InTexture)
```

AST · строки 163–278

```
165 Вызывает ensure(IsInRenderingThread())
167 Объявляет — TArray<FVector4f> WeightsAndOffsets;
169 Объявляет — const int32 BlurKernelSize = UE::GeometryMask::Internal::ComputeEffectiveKernelSize(Parameters.BlurStrength);
170 Объявляет — const double BlurStrength = FMath::Max(0.5, Parameters.BlurStrength);
171 Объявляет — const int32 SampleCount = UE::GeometryMask::Private::ComputeBlurWeights(BlurKernelSize, BlurStrength, WeightsAndOffsets);
173 Объявляет — FRDGBuilder GraphBuilder(InRHICmdList);
175 Объявляет — FIntPoint InputSize = InTexture->GetSizeXY();
177 Объявляет — FRDGTextureRef InputTexture = InTexture->GetRenderTargetTexture(GraphBuilder);
178 Объявляет — FRDGTextureSRVRef InputTexture_SRV = GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForSlice(InputTexture, Parameters.SliceIndex));
180 Объявляет — FRDGTextureDesc IntermediateTextureDesc( FRDGTextureDesc::Create2D( InputTexture->Desc.Extent, InputTexture->Desc.Format, FClearValueBinding::None, TexCreate_ShaderResource | TexCreate_UAV));
187 Объявляет — FRDGTextureRef IntermediateTexture = GraphBuilder.CreateTexture(IntermediateTextureDesc, TEXT("GeometryMaskBlur.IntermediateTexture"));
188 Объявляет — FRDGTextureSRVRef IntermediateTexture_SRV = GraphBuilder.CreateSRV(FRDGTextureSRVDesc(IntermediateTexture));
189 Объявляет — FRDGTextureUAVRef IntermediateTexture_UAV = GraphBuilder.CreateUAV(FRDGTextureUAVDesc(IntermediateTexture));
191 Объявляет — FRDGTextureDesc OutputTextureDesc( FRDGTextureDesc::Create2D( InputTexture->Desc.Extent, InputTexture->Desc.Format, FClearValueBinding::None, TexCreate_ShaderResource | TexCreate_UAV));
198 Объявляет — FRDGTextureRef OutputTexture = GraphBuilder.CreateTexture(OutputTextureDesc, TEXT("GeometryMaskBlur.OutputTexture"));
199 Объявляет — FRDGTextureUAVRef OutputTexture_UAV = GraphBuilder.CreateUAV(FRDGTextureUAVDesc(OutputTexture));
201 Объявляет — TShaderMapRef<FGeometryMaskBlurCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
202 Объявляет — const FIntVector NumGroups = FComputeShaderUtils::GetGroupCount(InputSize.Size(), FIntPoint(8, 8));
206 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "GeometryMaskBlurH")
208 Объявляет — FGeometryMaskBlurCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FGeometryMaskBlurCS::FParameters>();
210 Объявляет — const int32 WeightsAndOffsetsNum = FMath::Min(WeightsAndOffsets.Num(), PassParameters->WeightsAndOffsets.Num());
211 Цикл — for (int32 Index = 0; Index < WeightsAndOffsetsNum; ++Index)
213   Записывает в PassParameters->WeightsAndOffsets[Index] значение WeightsAndOffsets[Index]
215 Записывает в PassParameters->BufferSizeAndDirection значение FVector4f(1.0f / InputSize.X, 1.0f / InputSize.Y, 1.0f, 0.0f)
216 Записывает в PassParameters->SampleCount значение SampleCount
217 Записывает в PassParameters->InputDimensions значение InputSize
218 Записывает в PassParameters->InputTexture значение InputTexture_SRV
219 Записывает в PassParameters->InputSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
220 Записывает в PassParameters->OutputTexture значение IntermediateTexture_UAV
223 Вызывает ClearUnusedGraphResources(ComputeShader, PassParameters)
225 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("BlurH"), ERDGPassFlags::Compute, ComputeShader, PassParameters, NumGroups)
236 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "GeometryMaskBlurV")
238 Объявляет — FGeometryMaskBlurCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FGeometryMaskBlurCS::FParameters>();
240 Объявляет — const int32 WeightsAndOffsetsNum = FMath::Min(WeightsAndOffsets.Num(), PassParameters->WeightsAndOffsets.Num());
241 Цикл — for (int32 Index = 0; Index < WeightsAndOffsetsNum; ++Index)
243   Записывает в PassParameters->WeightsAndOffsets[Index] значение WeightsAndOffsets[Index]
245 Записывает в PassParameters->BufferSizeAndDirection значение FVector4f(1.0f / InputSize.X, 1.0f / InputSize.Y, 0.0f, 1.0f)
246 Записывает в PassParameters->SampleCount значение SampleCount
247 Записывает в PassParameters->InputDimensions значение InputSize
248 Записывает в PassParameters->InputTexture значение IntermediateTexture_SRV
249 Записывает в PassParameters->InputSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
250 Записывает в PassParameters->OutputTexture значение OutputTexture_UAV
253 Вызывает ClearUnusedGraphResources(ComputeShader, PassParameters)
255 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("BlurV"), ERDGPassFlags::Compute, ComputeShader, PassParameters, NumGroups)
266 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "GeometryMaskBlurPostCopy")
268 Объявляет — FRHICopyTextureInfo CopyTextureInfo;
269 Записывает в CopyTextureInfo.SourceSliceIndex значение 0
270 Записывает в CopyTextureInfo.DestSliceIndex значение Parameters.SliceIndex
271 Записывает в CopyTextureInfo.NumSlices значение 1
273 Вызывает AddCopyTexturePass(GraphBuilder, OutputTexture, InputTexture, CopyTextureInfo)
277 Вызывает GraphBuilder.Execute()
```

<a id="sym-882142"></a>

## UE::GeometryMask::Internal::ComputeEffectiveKernelSize

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_Blur.h, строка 14 · prototype

```
int32 UE::GeometryMask::Internal::ComputeEffectiveKernelSize(double InStrength)
```

[Разбор связанной реализации](symbols-0883.md#sym-882136)

<a id="sym-882143"></a>

## FGeometryMaskPostProcess_Blur::FGeometryMaskPostProcess_Blur

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_Blur.h, строка 31 · prototype

```
FGeometryMaskPostProcess_Blur::FGeometryMaskPostProcess_Blur(const FGeometryMaskPostProcessParameters_Blur & InParameters)
```

[Разбор связанной реализации](symbols-0883.md#sym-882138)

<a id="sym-882144"></a>

## FGeometryMaskPostProcess_Blur::Execute

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_Blur.h, строка 33 · prototype

```
void FGeometryMaskPostProcess_Blur::Execute(FRenderTarget * InTexture)
```

[Разбор связанной реализации](symbols-0883.md#sym-882139)

<a id="sym-882145"></a>

## FGeometryMaskPostProcess_Blur::Execute_RenderThread

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_Blur.h, строка 36 · prototype

```
void FGeometryMaskPostProcess_Blur::Execute_RenderThread(FRHICommandListImmediate & InRHICmdList,FRenderTarget * InTexture)
```

[Разбор связанной реализации](symbols-0883.md#sym-882141)

<a id="sym-882146"></a>

## UE::GeometryMask::Private::CalculateStepCount

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_DistanceField.cpp, строка 21 · function

```
int32 UE::GeometryMask::Private::CalculateStepCount(double InRadiusSize)
```

AST · строки 21–24

```
23 Возвращает InRadiusSize == 0 ? 0 : FMath::CeilToInt32(FMath::Log2(InRadiusSize)) - 1
```

<a id="sym-882147"></a>

## UE::GeometryMask::Private::CalculateStepSize

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_DistanceField.cpp, строка 26 · function

```
uint32 UE::GeometryMask::Private::CalculateStepSize(int32 InStepIdx,int32 InMaxSteps)
```

AST · строки 26–31

```
28 Объявляет — int32 StepDelta = InMaxSteps - InStepIdx;
29 Записывает в StepDelta значение FMath::Min(InMaxSteps, StepDelta)
30 Возвращает 1 << StepDelta
```

<a id="sym-882148"></a>

## FGeometryMaskJFInitCSBase::DECLARE_INLINE_TYPE_LAYOUT

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_DistanceField.cpp, строка 36 · prototype

```
FGeometryMaskJFInitCSBase::DECLARE_INLINE_TYPE_LAYOUT(FGeometryMaskJFInitCSBase,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-322)

<a id="sym-882149"></a>

## FGeometryMaskJFInitCSBase::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_DistanceField.cpp, строка 37 · prototype

```
FGeometryMaskJFInitCSBase::SHADER_USE_PARAMETER_STRUCT(FGeometryMaskJFInitCSBase,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-882150"></a>

## FGeometryMaskJFInitCSBase::ModifyCompilationEnvironment

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_DistanceField.cpp, строка 49 · function

```
void FGeometryMaskJFInitCSBase::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 49–54

```
51 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
53 Вызывает OutEnvironment.SetDefine(TEXT("TILE_SIZE"), FComputeShaderUtils::kGolden2DGroupSize)
```

<a id="sym-882151"></a>

## TGeometryMaskJFInitCS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_DistanceField.cpp, строка 60 · prototype

```
TGeometryMaskJFInitCS::DECLARE_GLOBAL_SHADER(TGeometryMaskJFInitCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-882152"></a>

## TGeometryMaskJFInitCS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_DistanceField.cpp, строка 61 · prototype

```
TGeometryMaskJFInitCS::SHADER_USE_PARAMETER_STRUCT(TGeometryMaskJFInitCS,FGeometryMaskJFInitCSBase)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-882153"></a>

## TGeometryMaskJFInitCS::ModifyCompilationEnvironment

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_DistanceField.cpp, строка 64 · function

```
void TGeometryMaskJFInitCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 64–70

```
66 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
68 Вызывает OutEnvironment.SetDefine(TEXT("TILE_SIZE"), FComputeShaderUtils::kGolden2DGroupSize)
69 Вызывает OutEnvironment.SetDefine(TEXT("KERNEL_SIZE"), 3)
```

<a id="sym-882154"></a>

## FGeometryMaskJFStepCSBase::DECLARE_INLINE_TYPE_LAYOUT

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_DistanceField.cpp, строка 78 · prototype

```
FGeometryMaskJFStepCSBase::DECLARE_INLINE_TYPE_LAYOUT(FGeometryMaskJFStepCSBase,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-322)

<a id="sym-882155"></a>

## FGeometryMaskJFStepCSBase::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_DistanceField.cpp, строка 79 · prototype

```
FGeometryMaskJFStepCSBase::SHADER_USE_PARAMETER_STRUCT(FGeometryMaskJFStepCSBase,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-882156"></a>

## FGeometryMaskJFStepCSBase::ModifyCompilationEnvironment

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_DistanceField.cpp, строка 91 · function

```
void FGeometryMaskJFStepCSBase::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 91–98

```
93 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
95 Вызывает OutEnvironment.SetDefine(TEXT("TILE_SIZE"), FComputeShaderUtils::kGolden2DGroupSize)
96 Вызывает OutEnvironment.SetDefine(TEXT("MAX_STEPS"), UE::GeometryMask::Private::MaxSteps)
97 Вызывает OutEnvironment.SetDefine(TEXT("KERNEL_SIZE"), 3)
```

<a id="sym-882157"></a>

## TGeometryMaskJFStepCS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_DistanceField.cpp, строка 104 · prototype

```
TGeometryMaskJFStepCS::DECLARE_GLOBAL_SHADER(TGeometryMaskJFStepCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-882158"></a>

## TGeometryMaskJFStepCS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_DistanceField.cpp, строка 105 · prototype

```
TGeometryMaskJFStepCS::SHADER_USE_PARAMETER_STRUCT(TGeometryMaskJFStepCS,FGeometryMaskJFStepCSBase)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-882159"></a>

## TGeometryMaskJFStepCS::ModifyCompilationEnvironment

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_DistanceField.cpp, строка 108 · function

```
void TGeometryMaskJFStepCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление FGeometryMaskJFStepCSBase::ModifyCompilationEnvironment с аргументами InParameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает FGeometryMaskJFStepCSBase::ModifyCompilationEnvironment(InParameters, OutEnvironment)
```

<a id="sym-882160"></a>

## FGeometryMaskJFtoDFCSBase::DECLARE_INLINE_TYPE_LAYOUT

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_DistanceField.cpp, строка 119 · prototype

```
FGeometryMaskJFtoDFCSBase::DECLARE_INLINE_TYPE_LAYOUT(FGeometryMaskJFtoDFCSBase,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-322)

<a id="sym-882161"></a>

## FGeometryMaskJFtoDFCSBase::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_DistanceField.cpp, строка 120 · prototype

```
FGeometryMaskJFtoDFCSBase::SHADER_USE_PARAMETER_STRUCT(FGeometryMaskJFtoDFCSBase,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-882162"></a>

## FGeometryMaskJFtoDFCSBase::ModifyCompilationEnvironment

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_DistanceField.cpp, строка 134 · function

```
void FGeometryMaskJFtoDFCSBase::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 134–139

```
136 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
138 Вызывает OutEnvironment.SetDefine(TEXT("TILE_SIZE"), FComputeShaderUtils::kGolden2DGroupSize)
```

<a id="sym-882163"></a>

## TGeometryMaskJFtoDFCS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_DistanceField.cpp, строка 145 · prototype

```
TGeometryMaskJFtoDFCS::DECLARE_GLOBAL_SHADER(TGeometryMaskJFtoDFCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-882164"></a>

## TGeometryMaskJFtoDFCS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_DistanceField.cpp, строка 146 · prototype

```
TGeometryMaskJFtoDFCS::SHADER_USE_PARAMETER_STRUCT(TGeometryMaskJFtoDFCS,FGeometryMaskJFtoDFCSBase)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-882165"></a>

## TGeometryMaskJFtoDFCS::ModifyCompilationEnvironment

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_DistanceField.cpp, строка 149 · function

```
void TGeometryMaskJFtoDFCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 149–154

```
151 Вызывает FGeometryMaskJFtoDFCSBase::ModifyCompilationEnvironment(InParameters, OutEnvironment)
153 Вызывает OutEnvironment.SetDefine(TEXT("NUM_CHANNELS"), NumChannels)
```

<a id="sym-882166"></a>

## FGeometryMaskPostProcess_DistanceField::FGeometryMaskPostProcess_DistanceField

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_DistanceField.cpp, строка 160 · function

```
FGeometryMaskPostProcess_DistanceField::FGeometryMaskPostProcess_DistanceField(const FGeometryMaskPostProcessParameters_DistanceField & InParameters)
```

AST · строки 160–163

```
161 Инициализирует — : Super(InParameters)
162 Пустое тело функции.
```

<a id="sym-882167"></a>

## FGeometryMaskPostProcess_DistanceField::Execute

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_DistanceField.cpp, строка 165 · function

```
void FGeometryMaskPostProcess_DistanceField::Execute(FRenderTarget * InTexture)
```

AST · строки 165–184

```
167 Если (!InTexture)
169   Завершает вызов без значения
173 Если (!Parameters.bCalculateDF)
175   Вызывает LastInputSize.Reset()
176   Завершает вызов без значения
179 Вызывает ENQUEUE_RENDER_COMMAND(CanvasRenderTargetMakeCurrentCommand)( [Self = AsShared(), InTexture](FRHICommandListImmediate& InRHICmdList) { Self->Execute_RenderThread(InRHICmdList, InTexture); })
```

<a id="sym-882168"></a>

## FGeometryMaskPostProcess_DistanceField::Execute::__anonf22f75400102

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_DistanceField.cpp, строка 181 · function

```
FGeometryMaskPostProcess_DistanceField::Execute::__anonf22f75400102(FRHICommandListImmediate& InRHICmdList)
```

Лямбда AST · строки 181–183

```
180 Захват лямбды — [Self = AsShared(), InTexture]
182 Вызывает Self->Execute_RenderThread(InRHICmdList, InTexture)
```

<a id="sym-882169"></a>

## FGeometryMaskPostProcess_DistanceField::Execute_RenderThread

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_DistanceField.cpp, строка 186 · function

```
void FGeometryMaskPostProcess_DistanceField::Execute_RenderThread(FRHICommandListImmediate & InRHICmdList,FRenderTarget * InTexture)
```

AST с фрагментами · строки 186–427

```
190 Вызывает ensure(IsInRenderingThread())
192 Объявляет — uint8 DebugPass = 0;
194 Ветка препроцессора — #if WITH_EDITORONLY_DATA
195   Записывает в DebugPass значение GetDefault<UGeometryMaskSettings>()->DebugDF
198 Объявляет — FRDGBuilder GraphBuilder(InRHICmdList);
200 Объявляет — FIntPoint InputSize = InTexture->GetSizeXY();
201 Объявляет — FVector2f OneOverInputSize = FVector2f::One() / InputSize;
203 Объявляет — const bool bReallocBuffer = !LastInputSize.IsSet() || *LastInputSize != InputSize #if WITH_EDITOR || DebugPass > 0 #endif || !StoredInitOutputBuffer.IsValid();
210 Записывает в LastInputSize значение InputSize
213 Объявляет — FVector2f InputHeightOverWidth = FVector2f(1.0f, static_cast<float>(InputSize.Y) / static_cast<float>(InputSize.X));
215 Объявляет — FIntVector NumGroups = FComputeShaderUtils::GetGroupCount(InputSize, FIntPoint(8, 8));
217 Объявляет — const FIntPoint BufferSize = InputSize;
218 Объявляет — const uint32 BufferLength = BufferSize.X * BufferSize.Y;
220 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
222 Объявляет — TShaderRef<FGeometryMaskJFInitCSBase> InitComputeShader;
223 Объявляет — TShaderRef<FGeometryMaskJFStepCSBase> StepComputeShader;
224 Объявляет — TShaderRef<FGeometryMaskJFtoDFCSBase> OutputComputeShader;
227 Объявляет — TShaderMapRef<FGeometryMaskJFInitCS1> InitComputeShader1(GlobalShaderMap);
228 Объявляет — TShaderMapRef<FGeometryMaskJFStepCS1> StepComputeShader1(GlobalShaderMap);
229 Объявляет — TShaderMapRef<FGeometryMaskJFtoDFCS1> OutputComputeShader1(GlobalShaderMap);
231 Записывает в InitComputeShader значение InitComputeShader1
232 Записывает в StepComputeShader значение StepComputeShader1
233 Записывает в OutputComputeShader значение OutputComputeShader1
236 Объявляет — FRDGTextureRef InputTexture = InTexture->GetRenderTargetTexture(GraphBuilder);
237 Объявляет — FRDGTextureSRVRef InputTexture_SRV = GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForSlice(InputTexture, Parameters.SliceIndex));
238 Объявляет — FRDGTextureUAVRef InputTexture_UAV = GraphBuilder.CreateUAV(FRDGTextureUAVDesc(InputTexture, /*MipLevel*/0, /*Format*/InputTexture->Desc.Format, Parameters.SliceIndex, /*NumSlices*/1));
240 Объявляет — FVector4f* BufferData = nullptr;
241 Если (bReallocBuffer)
243   Записывает в BufferData значение GraphBuilder.AllocPODArray<FVector4f>(BufferLength)
246 Объявляет — FRDGBufferRef InitOutputBuffer = nullptr;
247 Если (bReallocBuffer)
249   Объявляет — FRDGBufferDesc InitOutputBufferDesc = FRDGBufferDesc::CreateBufferDesc( sizeof(FVector4f), BufferLength);
253   Записывает в InitOutputBufferDesc.Usage значение EBufferUsageFlags::UnorderedAccess
255   Записывает в InitOutputBuffer значение GraphBuilder.CreateBuffer(InitOutputBufferDesc, TEXT("GeometryMaskJFInit.OutputBuffer"))
256   Записывает в StoredInitOutputBuffer значение GraphBuilder.ConvertToExternalBuffer(InitOutputBuffer)
258   Вызывает GraphBuilder.QueueBufferUpload(InitOutputBuffer, BufferData, sizeof(FVector4f) * BufferLength, ERDGInitialDataFlags::NoCopy)
260 Иначе
262   Записывает в InitOutputBuffer значение GraphBuilder.RegisterExternalBuffer(StoredInitOutputBuffer, TEXT("GeometryMaskJFInit.OutputBuffer"))
265 Объявляет — const EPixelFormat BufferFormat = EPixelFormat::PF_FloatRGBA;
269 Объявляет — FRDGBufferUAVRef OutputBuffer_UAV = GraphBuilder.CreateUAV(InitOutputBuffer, BufferFormat);
272 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, GeometryMaskJFInit, "GeometryMaskJFInit")
274 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GeometryMaskJFInit)
275 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FGeometryMaskPostProcess_DistanceField::GeometryMaskJFInit"), STAT_GeometryMask_GeometryMaskJFInit, STATGROUP_GeometryMask)
277 Объявляет — FGeometryMaskJFInitCSBase::FParameters* PassParameters = GraphBuilder.AllocParameters<FGeometryMaskJFInitCSBase::FParameters>();
279 Записывает в PassParameters->InputDimensions значение InputSize
280 Записывает в PassParameters->OneOverInputDimensions значение OneOverInputSize
281 Записывает в PassParameters->UVRatioAdjustment значение InputHeightOverWidth
282 Записывает в PassParameters->InputTexture значение InputTexture_SRV
283 Записывает в PassParameters->InputSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
284 Записывает в PassParameters->OutputBuffer значение OutputBuffer_UAV
287 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("Init"), ERDGPassFlags::Compute, InitComputeShader, PassParameters, NumGroups)
297 Объявляет — FRDGBufferSRVRef StepOutputBuffer_SRV = nullptr;
299 Ветка препроцессора — #if WITH_EDITOR
301   Если (DebugPass == 1)
303     Записывает в StepOutputBuffer_SRV значение GraphBuilder.CreateSRV(InitOutputBuffer, BufferFormat)
305   Фрагмент с неоднозначным синтаксисом — else
309 Объявляет — FRDGBufferRef StepIntermediateBufferB = nullptr;
310 Если (bReallocBuffer)
312   Объявляет — FRDGBufferDesc StepIntermediateBufferDescB = FRDGBufferDesc::CreateBufferDesc( sizeof(FVector4f), BufferLength);
316   Записывает в StepIntermediateBufferDescB.Usage значение EBufferUsageFlags::UnorderedAccess
318   Записывает в StepIntermediateBufferB значение GraphBuilder.CreateBuffer(StepIntermediateBufferDescB, TEXT("GeometryMaskJFStep.IntermediateBufferB"))
319   Записывает в StoredStepIntermediateBufferB значение GraphBuilder.ConvertToExternalBuffer(StepIntermediateBufferB)
321   Вызывает GraphBuilder.QueueBufferUpload(StepIntermediateBufferB, BufferData, sizeof(FVector4f) * BufferLength, ERDGInitialDataFlags::NoCopy)
323 Иначе
325   Записывает в StepIntermediateBufferB значение GraphBuilder.RegisterExternalBuffer(StoredInitOutputBuffer, TEXT("GeometryMaskJFInit.IntermediateBufferB"))
328 Объявляет — FRDGBufferUAVRef StepIntermediateBufferA_UAV = GraphBuilder.CreateUAV(InitOutputBuffer, BufferFormat);
329 Объявляет — FRDGBufferUAVRef StepIntermediateBufferB_UAV = GraphBuilder.CreateUAV(StepIntermediateBufferB, BufferFormat);
331 Объявляет — FRDGBufferSRVRef StepIntermediateBufferA_SRV = GraphBuilder.CreateSRV(InitOutputBuffer, BufferFormat);
332 Объявляет — FRDGBufferSRVRef StepIntermediateBufferB_SRV = GraphBuilder.CreateSRV(StepIntermediateBufferB, BufferFormat);
334 Записывает в StepOutputBuffer_SRV значение StepIntermediateBufferA_SRV
337 Объявляет — int32 StepCount = UE::GeometryMask::Private::CalculateStepCount(Parameters.Radius);
338 Объявляет — int32 MaxStepCount = StepCount;
339 Объявляет — int32 BufferIdx = 0;
341 Ветка препроцессора — #if WITH_EDITOR
342   Если (MaxStepCount > UE::GeometryMask::Private::MaxSteps)
344     Вызывает UE_LOGF(LogGeometryMask, Warning, "JumpFlood requires too many steps (%u), maximum is %u.", MaxStepCount, UE::GeometryMask::Private::MaxSteps)
347   Если (DebugPass > 1)
349     Записывает в MaxStepCount значение FMath::Min(MaxStepCount, DebugPass - 1)
353 Цикл — for (int32 StepIdx = 0; StepIdx < MaxStepCount; ++StepIdx)
355   Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, GeometryMaskJFStep, "GeometryMaskJFStep")
357   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GeometryMaskJFStep)
358   Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FGeometryMaskPostProcess_DistanceField::GeometryMaskJFStep"), STAT_GeometryMask_GeometryMaskJFStep, STATGROUP_GeometryMask)
360   Объявляет — FGeometryMaskJFStepCSBase::FParameters* PassParameters = GraphBuilder.AllocParameters<FGeometryMaskJFStepCSBase::FParameters>();
362   Записывает в PassParameters->InputDimensions значение InputSize
363   Записывает в PassParameters->OneOverInputDimensions значение OneOverInputSize
364   Записывает в PassParameters->UVRatioAdjustment значение InputHeightOverWidth
366   Записывает в PassParameters->StepSize значение UE::GeometryMask::Private::CalculateStepSize(StepIdx, StepCount)
367   Записывает в PassParameters->InputBuffer значение BufferIdx > 0 ? StepIntermediateBufferB_SRV : StepIntermediateBufferA_SRV
371   Записывает в PassParameters->OutputBuffer значение BufferIdx > 0 ? StepIntermediateBufferA_UAV : StepIntermediateBufferB_UAV
376   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("Step"), ERDGPassFlags::Compute, StepComputeShader, PassParameters, NumGroups)
384   Записывает в BufferIdx значение (BufferIdx + 1) % 2
387 Записывает в StepOutputBuffer_SRV значение BufferIdx > 0 ? StepIntermediateBufferB_SRV : StepIntermediateBufferA_SRV
396 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, GeometryMaskJFtoDF, "GeometryMaskJFtoDF")
398 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GeometryMaskJFtoDF)
399 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FGeometryMaskPostProcess_DistanceField::GeometryMaskJFtoDF"), STAT_GeometryMask_GeometryMaskJFtoDF, STATGROUP_GeometryMask)
401 Объявляет — FGeometryMaskJFtoDFCSBase::FParameters* PassParameters = GraphBuilder.AllocParameters<FGeometryMaskJFtoDFCSBase::FParameters>();
403 Объявляет — const float StepDistanceMultiplier = static_cast<float>(InputSize.GetMax()) / FMath::Max(1, Parameters.Radius);
405 Записывает в PassParameters->InputDimensions значение InputSize
406 Записывает в PassParameters->OneOverInputDimensions значение OneOverInputSize
407 Записывает в PassParameters->UVRatioAdjustment значение InputHeightOverWidth
408 Записывает в PassParameters->StepDistanceMultiplier значение StepDistanceMultiplier
409 Записывает в PassParameters->OriginalInputTexture значение InputTexture_SRV
410 Записывает в PassParameters->OriginalInputSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
411 Записывает в PassParameters->InputBuffer значение StepOutputBuffer_SRV
412 Записывает в PassParameters->OutputTexture значение InputTexture_UAV
415 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("CopyToDF"), ERDGPassFlags::Compute, OutputComputeShader, PassParameters, NumGroups)
426 Вызывает GraphBuilder.Execute()
```

<a id="sym-882170"></a>

## FGeometryMaskPostProcess_DistanceField::FGeometryMaskPostProcess_DistanceField

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_DistanceField.h, строка 34 · prototype

```
FGeometryMaskPostProcess_DistanceField::FGeometryMaskPostProcess_DistanceField(const FGeometryMaskPostProcessParameters_DistanceField & InParameters)
```

[Разбор связанной реализации](symbols-0883.md#sym-882166)

<a id="sym-882171"></a>

## FGeometryMaskPostProcess_DistanceField::Execute

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_DistanceField.h, строка 36 · prototype

```
void FGeometryMaskPostProcess_DistanceField::Execute(FRenderTarget * InTexture)
```

[Разбор связанной реализации](symbols-0883.md#sym-882167)

<a id="sym-882172"></a>

## FGeometryMaskPostProcess_DistanceField::Execute_RenderThread

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/Shaders/GeometryMaskPostProcess_DistanceField.h, строка 39 · prototype

```
void FGeometryMaskPostProcess_DistanceField::Execute_RenderThread(FRHICommandListImmediate & InRHICmdList,FRenderTarget * InTexture)
```

[Разбор связанной реализации](symbols-0883.md#sym-882169)

<a id="sym-882173"></a>

## UGeometryMaskCanvas::PostEditChangeProperty

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 33 · prototype

```
UE_API void UGeometryMaskCanvas::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0882.md#sym-881920)

<a id="sym-882174"></a>

## UGeometryMaskCanvas::GetLevel

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 36 · prototype

```
UE_API ULevel * UGeometryMaskCanvas::GetLevel() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881921)

<a id="sym-882175"></a>

## UGeometryMaskCanvas::GetWriters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 39 · prototype

```
UE_API const TArray<TWeakInterfacePtr<IGeometryMaskWriteInterface>> & UGeometryMaskCanvas::GetWriters() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881922)

Комментарий исходника

```
Returns all writers.
```

<a id="sym-882176"></a>

## UGeometryMaskCanvas::AddWriter

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 42 · prototype

```
UE_API void UGeometryMaskCanvas::AddWriter(const TScriptInterface<IGeometryMaskWriteInterface> & InWriter)
```

[Разбор связанной реализации](symbols-0882.md#sym-881923)

Комментарий исходника

```
Adds a Mask Writer to the canvas.
```

<a id="sym-882177"></a>

## UGeometryMaskCanvas::AddWriters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 45 · prototype

```
UE_API void UGeometryMaskCanvas::AddWriters(const TArray<TScriptInterface<IGeometryMaskWriteInterface>> & InWriters)
```

[Разбор связанной реализации](symbols-0882.md#sym-881925)

Комментарий исходника

```
Appends multiple writers to the canvas.
```

<a id="sym-882178"></a>

## UGeometryMaskCanvas::RemoveWriter

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 48 · prototype

```
UE_API void UGeometryMaskCanvas::RemoveWriter(const TScriptInterface<IGeometryMaskWriteInterface> & InWriter)
```

[Разбор связанной реализации](symbols-0882.md#sym-881926)

Комментарий исходника

```
Remove a writer from this canvas.
```

<a id="sym-882179"></a>

## UGeometryMaskCanvas::GetNumWriters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 51 · prototype

```
UE_API int32 UGeometryMaskCanvas::GetNumWriters() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881928)

Комментарий исходника

```
Gets the number of writers for the canvas.
```

<a id="sym-882180"></a>

## UGeometryMaskCanvas::IsDefaultCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 54 · prototype

```
UE_API bool UGeometryMaskCanvas::IsDefaultCanvas() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881929)

Комментарий исходника

```
Returns true if this is the default/blank canvas.
```

<a id="sym-882181"></a>

## UGeometryMaskCanvas::Free

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 57 · prototype

```
UE_API void UGeometryMaskCanvas::Free()
```

[Разбор связанной реализации](symbols-0882.md#sym-881930)

Комментарий исходника

```
Forcibly free the canvas - removed all writers and frees the resource.
```

<a id="sym-882182"></a>

## UGeometryMaskCanvas::GetTexture

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 61 · prototype

```
UE_API UCanvasRenderTarget2D * UGeometryMaskCanvas::GetTexture() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881931)

<a id="sym-882183"></a>

## UGeometryMaskCanvas::GetRenderTarget

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 65 · prototype

```
UE_API UTextureRenderTarget2DArray * UGeometryMaskCanvas::GetRenderTarget() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881932)

Комментарий исходника

```
Returns the render target 2D array that the canvas draws to
```

<a id="sym-882184"></a>

## UGeometryMaskCanvas::GetRenderTargetSliceIndex

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 68 · prototype

```
UE_API int16 UGeometryMaskCanvas::GetRenderTargetSliceIndex() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881933)

Комментарий исходника

```
Get the index to the render target slice the canvas draws to
```

<a id="sym-882185"></a>

## UGeometryMaskCanvas::BP_GetRenderTargetSliceIndex

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 72 · prototype

```
UE_API int32 UGeometryMaskCanvas::BP_GetRenderTargetSliceIndex() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881934)

Комментарий исходника

```
Get the index to the render target slice the canvas draws to
```

<a id="sym-882186"></a>

## UGeometryMaskCanvas::GetCanvasId

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 75 · prototype

```
UE_API const FGeometryMaskCanvasId & UGeometryMaskCanvas::GetCanvasId() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881935)

Комментарий исходника

```
Get the unique canvas id based on the world and canvas name.
```

<a id="sym-882187"></a>

## UGeometryMaskCanvas::GetCanvasName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 78 · prototype

```
UE_API FName UGeometryMaskCanvas::GetCanvasName() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881936)

Комментарий исходника

```
Returns the canvas name
```

<a id="sym-882188"></a>

## UGeometryMaskCanvas::IsBlurApplied

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 81 · prototype

```
UE_API bool UGeometryMaskCanvas::IsBlurApplied() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881937)

Комментарий исходника

```
Whether blur is applied or not.
```

<a id="sym-882189"></a>

## UGeometryMaskCanvas::SetApplyBlur

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 84 · prototype

```
UE_API void UGeometryMaskCanvas::SetApplyBlur(const bool bInValue)
```

[Разбор связанной реализации](symbols-0882.md#sym-881938)

Комментарий исходника

```
Sets whether blur is applied or not.
```

<a id="sym-882190"></a>

## UGeometryMaskCanvas::GetBlurStrength

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 87 · prototype

```
UE_API double UGeometryMaskCanvas::GetBlurStrength() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881939)

Комментарий исходника

```
Gets the current blur strength, if applicable.
```

<a id="sym-882191"></a>

## UGeometryMaskCanvas::SetBlurStrength

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 90 · prototype

```
UE_API void UGeometryMaskCanvas::SetBlurStrength(const double InValue)
```

[Разбор связанной реализации](symbols-0882.md#sym-881940)

Комментарий исходника

```
Sets the blur strength. 0.0 will disable blur.
```

<a id="sym-882192"></a>

## UGeometryMaskCanvas::IsFeatherApplied

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 93 · prototype

```
UE_API bool UGeometryMaskCanvas::IsFeatherApplied() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881941)

Комментарий исходника

```
Whether feathering is applied or not.
```

<a id="sym-882193"></a>

## UGeometryMaskCanvas::SetApplyFeather

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 96 · prototype

```
UE_API void UGeometryMaskCanvas::SetApplyFeather(const bool bInValue)
```

[Разбор связанной реализации](symbols-0882.md#sym-881942)

Комментарий исходника

```
Sets whether feathering is applied or not.
```

<a id="sym-882194"></a>

## UGeometryMaskCanvas::GetOuterFeatherRadius

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 99 · prototype

```
UE_API int32 UGeometryMaskCanvas::GetOuterFeatherRadius() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881943)

Комментарий исходника

```
Gets the current outer feather radius, in pixels.
```

<a id="sym-882195"></a>

## UGeometryMaskCanvas::SetOuterFeatherRadius

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 102 · prototype

```
UE_API void UGeometryMaskCanvas::SetOuterFeatherRadius(const int32 InValue)
```

[Разбор связанной реализации](symbols-0882.md#sym-881944)

Комментарий исходника

```
Sets the outer feather radius, in pixels.
```

<a id="sym-882196"></a>

## UGeometryMaskCanvas::GetInnerFeatherRadius

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 105 · prototype

```
UE_API int32 UGeometryMaskCanvas::GetInnerFeatherRadius() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881945)

Комментарий исходника

```
Gets the current inner feather radius, in pixels.
```

<a id="sym-882197"></a>

## UGeometryMaskCanvas::SetInnerFeatherRadius

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 108 · prototype

```
UE_API void UGeometryMaskCanvas::SetInnerFeatherRadius(const int32 InValue)
```

[Разбор связанной реализации](symbols-0882.md#sym-881946)

Комментарий исходника

```
Sets the inner feather radius, in pixels.
```

<a id="sym-882198"></a>

## UGeometryMaskCanvas::GetColorChannel

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 112 · prototype

```
UE_API EGeometryMaskColorChannel UGeometryMaskCanvas::GetColorChannel() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881947)

<a id="sym-882199"></a>

## UGeometryMaskCanvas::OnActivated

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 115 · function

```
FOnGeometryMaskCanvasActivated & UGeometryMaskCanvas::OnActivated()
```

Границы Ctags · строки 115–118

```
117 Возвращает OnActivatedDelegate
```

<a id="sym-882200"></a>

## UGeometryMaskCanvas::OnDeactivated

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 121 · function

```
FOnGeometryMaskCanvasDeactivated & UGeometryMaskCanvas::OnDeactivated()
```

Границы Ctags · строки 121–124

```
123 Возвращает OnDeactivatedDelegate
```

<a id="sym-882201"></a>

## UGeometryMaskCanvas::Initialize

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 127 · prototype

```
UE_API void UGeometryMaskCanvas::Initialize(const ULevel * InLevel,FName InCanvasName)
```

[Разбор связанной реализации](symbols-0882.md#sym-881953)

<a id="sym-882202"></a>

## UGeometryMaskCanvas::Initialize

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 142 · prototype

```
void UGeometryMaskCanvas::Initialize(const FInitParams & InInitParams)
```

[Разбор связанной реализации](symbols-0882.md#sym-881954)

<a id="sym-882203"></a>

## UGeometryMaskCanvas::Update

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 145 · prototype

```
UE_API void UGeometryMaskCanvas::Update(const ULevel * InLevel,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0882.md#sym-881955)

Комментарий исходника

```
Updates the canvas, intended to be called every frame.
```

<a id="sym-882204"></a>

## UGeometryMaskCanvas::GetSharedData

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 148 · prototype

```
UE_API TSharedPtr<FGeometryMaskCanvasSharedData> UGeometryMaskCanvas::GetSharedData() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881956)

Комментарий исходника

```
Get the data shared among canvases using the same render target
```

<a id="sym-882205"></a>

## UGeometryMaskCanvas::GetResource

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 150 · function

```
const UGeometryMaskCanvasResource * UGeometryMaskCanvas::GetResource() const
```

AST · строки 150–153

```
152 Возвращает CanvasResource
```

<a id="sym-882206"></a>

## UGeometryMaskCanvas::GetResourceMutable

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 155 · function

```
UGeometryMaskCanvasResource * UGeometryMaskCanvas::GetResourceMutable()
```

AST · строки 155–158

```
157 Возвращает CanvasResource
```

<a id="sym-882207"></a>

## UGeometryMaskCanvas::AssignResource

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 161 · prototype

```
UE_API void UGeometryMaskCanvas::AssignResource(UGeometryMaskCanvasResource * InResource,EGeometryMaskColorChannel InColorChannel)
```

[Разбор связанной реализации](symbols-0882.md#sym-881957)

<a id="sym-882208"></a>

## UGeometryMaskCanvas::FreeResource

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 164 · prototype

```
UE_API void UGeometryMaskCanvas::FreeResource()
```

[Разбор связанной реализации](symbols-0882.md#sym-881958)

<a id="sym-882209"></a>

## UGeometryMaskCanvas::GetApplyBlurPropertyName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 167 · prototype

```
UE_API FName UGeometryMaskCanvas::GetApplyBlurPropertyName()
```

[Разбор связанной реализации](symbols-0882.md#sym-881959)

<a id="sym-882210"></a>

## UGeometryMaskCanvas::GetBlurStrengthPropertyName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 168 · prototype

```
UE_API FName UGeometryMaskCanvas::GetBlurStrengthPropertyName()
```

[Разбор связанной реализации](symbols-0882.md#sym-881960)

<a id="sym-882211"></a>

## UGeometryMaskCanvas::GetApplyFeatherPropertyName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 169 · prototype

```
UE_API FName UGeometryMaskCanvas::GetApplyFeatherPropertyName()
```

[Разбор связанной реализации](symbols-0882.md#sym-881961)

<a id="sym-882212"></a>

## UGeometryMaskCanvas::GetOuterFeatherRadiusPropertyName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 170 · prototype

```
UE_API FName UGeometryMaskCanvas::GetOuterFeatherRadiusPropertyName()
```

[Разбор связанной реализации](symbols-0882.md#sym-881962)

<a id="sym-882213"></a>

## UGeometryMaskCanvas::GetInnerFeatherRadiusPropertyName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 171 · prototype

```
UE_API FName UGeometryMaskCanvas::GetInnerFeatherRadiusPropertyName()
```

[Разбор связанной реализации](symbols-0882.md#sym-881963)

<a id="sym-882214"></a>

## UGeometryMaskCanvas::SortWriters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 184 · prototype

```
void UGeometryMaskCanvas::SortWriters()
```

[Разбор связанной реализации](symbols-0882.md#sym-881964)

Комментарий исходника

```
Sorts writers by various criteria for proper rendering order.
```

<a id="sym-882215"></a>

## UGeometryMaskCanvas::RemoveInvalidWriters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 187 · prototype

```
void UGeometryMaskCanvas::RemoveInvalidWriters()
```

[Разбор связанной реализации](symbols-0882.md#sym-881948)

Комментарий исходника

```
Remove all invalid/stale writers.
```

<a id="sym-882216"></a>

## UGeometryMaskCanvas::OnDrawToCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 190 · prototype

```
void UGeometryMaskCanvas::OnDrawToCanvas(const FGeometryMaskDrawingContext & InDrawingContext,FSceneView & InView,FCanvas * InCanvas)
```

[Разбор связанной реализации](symbols-0882.md#sym-881950)

Комментарий исходника

```
Draws all writers to the canvas.
```

<a id="sym-882217"></a>

## UGeometryMaskCanvas::UpdateRenderParameters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvas.h, строка 193 · prototype

```
void UGeometryMaskCanvas::UpdateRenderParameters()
```

[Разбор связанной реализации](symbols-0882.md#sym-881952)

Комментарий исходника

```
Updates relevant shader parameters for the given color channel.
```

<a id="sym-882218"></a>

## AGeometryMaskCanvasActor::AGeometryMaskCanvasActor

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasActor.h, строка 21 · prototype

```
AGeometryMaskCanvasActor::AGeometryMaskCanvasActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0882.md#sym-881966)

<a id="sym-882219"></a>

## AGeometryMaskCanvasActor::GetTexture

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasActor.h, строка 29 · prototype

```
UCanvasRenderTarget2D * AGeometryMaskCanvasActor::GetTexture() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881967)

<a id="sym-882220"></a>

## AGeometryMaskCanvasActor::GetRenderTarget

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasActor.h, строка 33 · prototype

```
UTextureRenderTarget2DArray * AGeometryMaskCanvasActor::GetRenderTarget() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881968)

Комментарий исходника

```
Returns the render target 2D array that the canvas draws to
```

<a id="sym-882221"></a>

## AGeometryMaskCanvasActor::BeginPlay

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasActor.h, строка 35 · prototype

```
void AGeometryMaskCanvasActor::BeginPlay()
```

[Разбор связанной реализации](symbols-0882.md#sym-881969)

<a id="sym-882222"></a>

## AGeometryMaskCanvasActor::PostLoad

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasActor.h, строка 37 · prototype

```
void AGeometryMaskCanvasActor::PostLoad()
```

[Разбор связанной реализации](symbols-0882.md#sym-881970)

<a id="sym-882223"></a>

## AGeometryMaskCanvasActor::RerunConstructionScripts

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasActor.h, строка 40 · prototype

```
void AGeometryMaskCanvasActor::RerunConstructionScripts()
```

[Разбор связанной реализации](symbols-0882.md#sym-881971)

<a id="sym-882224"></a>

## AGeometryMaskCanvasActor::TryResolveCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasActor.h, строка 45 · prototype

```
bool AGeometryMaskCanvasActor::TryResolveCanvas()
```

[Разбор связанной реализации](symbols-0882.md#sym-881972)

Комментарий исходника

```
Resolve/locate the canvas identified by CanvasName.
```

<a id="sym-882225"></a>

## AGeometryMaskCanvasActor::FindWriters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasActor.h, строка 48 · prototype

```
void AGeometryMaskCanvasActor::FindWriters()
```

[Разбор связанной реализации](symbols-0882.md#sym-881973)

Комментарий исходника

```
Find writers on child actors and add them to the referenced canvas.
```

<a id="sym-882226"></a>

## AGeometryMaskCanvasActor::ForEachUsedCanvasName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasActor.h, строка 51 · prototype

```
bool AGeometryMaskCanvasActor::ForEachUsedCanvasName(TFunctionRef<bool (FName)> InFunc) const
```

[Разбор связанной реализации](symbols-0882.md#sym-881974)

Комментарий исходника

```
~ Begin IGeometryMaskClient
```

<a id="sym-882227"></a>

## UGeometryMaskCanvasResource::UGeometryMaskCanvasResource

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 35 · prototype

```
UE_API UGeometryMaskCanvasResource::UGeometryMaskCanvasResource()
```

[Разбор связанной реализации](symbols-0882.md#sym-881976)

<a id="sym-882228"></a>

## UGeometryMaskCanvasResource::BeginDestroy

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 37 · prototype

```
UE_API void UGeometryMaskCanvasResource::BeginDestroy()
```

[Разбор связанной реализации](symbols-0882.md#sym-881977)

<a id="sym-882229"></a>

## UGeometryMaskCanvasResource::Initialize

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 39 · prototype

```
void UGeometryMaskCanvasResource::Initialize(UTextureRenderTarget2DArray * InRenderTarget,int32 InSliceIndex,const TSharedPtr<FGeometryMaskCanvasSharedData> & InSharedData)
```

[Разбор связанной реализации](symbols-0882.md#sym-881978)

<a id="sym-882230"></a>

## UGeometryMaskCanvasResource::GetNextAvailableColorChannel

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 43 · prototype

```
UE_API const EGeometryMaskColorChannel UGeometryMaskCanvasResource::GetNextAvailableColorChannel() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881979)

Комментарий исходника

```
Will return the first available color channel without a canvas assigned. EGeometryMaskColorChannel::None if not available.
```

<a id="sym-882231"></a>

## UGeometryMaskCanvasResource::Checkout

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 47 · prototype

```
UE_API bool UGeometryMaskCanvasResource::Checkout(const EGeometryMaskColorChannel InColorChannel,const FGeometryMaskCanvasId & InRequestingCanvasId)
```

[Разбор связанной реализации](symbols-0882.md#sym-881980)

Комментарий исходника

```
Requests usage of the given color channel for this resource. Will return true if successful.
```

<a id="sym-882232"></a>

## UGeometryMaskCanvasResource::Checkin

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 51 · prototype

```
UE_API bool UGeometryMaskCanvasResource::Checkin(const FGeometryMaskCanvasId & InRequestingCanvasId)
```

[Разбор связанной реализации](symbols-0882.md#sym-881981)

Комментарий исходника

```
Returns/frees the color channel associated with the given canvas name. Returns true if canvas name found.
```

<a id="sym-882233"></a>

## UGeometryMaskCanvasResource::Compact

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 55 · prototype

```
UE_API int32 UGeometryMaskCanvasResource::Compact()
```

[Разбор связанной реализации](symbols-0882.md#sym-881982)

Комментарий исходника

```
Re-arranges used channels such that they are used sequentially. Returns number of unused channels.
```

<a id="sym-882234"></a>

## UGeometryMaskCanvasResource::GetNumChannelsUsed

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 58 · prototype

```
UE_API int32 UGeometryMaskCanvasResource::GetNumChannelsUsed() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881983)

<a id="sym-882235"></a>

## UGeometryMaskCanvasResource::IsAnyChannelUsed

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 61 · prototype

```
UE_API bool UGeometryMaskCanvasResource::IsAnyChannelUsed() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881984)

<a id="sym-882236"></a>

## UGeometryMaskCanvasResource::GetDependentCanvasIds

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 65 · prototype

```
UE_API TArray<FGeometryMaskCanvasId> UGeometryMaskCanvasResource::GetDependentCanvasIds() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881985)

Комментарий исходника

```
Get the list of dependent canvases, for debug purposes.
```

<a id="sym-882237"></a>

## UGeometryMaskCanvasResource::GetSharedData

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 68 · prototype

```
UE_API const TSharedPtr<FGeometryMaskCanvasSharedData> & UGeometryMaskCanvasResource::GetSharedData() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881986)

Комментарий исходника

```
Gets the data shared between canvases using the same render target
```

<a id="sym-882238"></a>

## UGeometryMaskCanvasResource::UpdateViewportSize

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 74 · prototype

```
UE_API bool UGeometryMaskCanvasResource::UpdateViewportSize()
```

[Разбор связанной реализации](symbols-0882.md#sym-881987)

Комментарий исходника

```
Validates that the render target size is up-to-date with the viewport size and updating it if not
@return true if the render target size was updated
```

<a id="sym-882239"></a>

## UGeometryMaskCanvasResource::SetViewportSize

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 77 · prototype

```
UE_API void UGeometryMaskCanvasResource::SetViewportSize(FGeometryMaskDrawingContext & InDrawingContext,const FIntPoint & InViewportSize)
```

[Разбор связанной реализации](symbols-0882.md#sym-881992)

<a id="sym-882240"></a>

## UGeometryMaskCanvasResource::GetMaxViewportSize

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 80 · prototype

```
UE_API const FIntPoint & UGeometryMaskCanvasResource::GetMaxViewportSize() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881993)

Комментарий исходника

```
Returns the maximum size that would cover all requested viewports
```

<a id="sym-882241"></a>

## UGeometryMaskCanvasResource::GetViewportPadding

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 83 · prototype

```
UE_API int32 UGeometryMaskCanvasResource::GetViewportPadding(const FGeometryMaskDrawingContext & InDrawingContext) const
```

[Разбор связанной реализации](symbols-0882.md#sym-881994)

<a id="sym-882242"></a>

## UGeometryMaskCanvasResource::GetSharedViewportPadding

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 86 · prototype

```
UE_API int32 UGeometryMaskCanvasResource::GetSharedViewportPadding() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881995)

Комментарий исходника

```
Returns the current viewport padding
```

<a id="sym-882243"></a>

## UGeometryMaskCanvasResource::GetRequiredViewportPadding

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 89 · prototype

```
UE_API int32 UGeometryMaskCanvasResource::GetRequiredViewportPadding() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881996)

Комментарий исходника

```
Returns the minimum required viewport padding, in pixels - determined by certain effects.
```

<a id="sym-882244"></a>

## UGeometryMaskCanvasResource::GetRenderTargetTexture

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 92 · prototype

```
UE_API UCanvasRenderTarget2D * UGeometryMaskCanvasResource::GetRenderTargetTexture()
```

[Разбор связанной реализации](symbols-0882.md#sym-881997)

<a id="sym-882245"></a>

## UGeometryMaskCanvasResource::GetRenderTarget

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 95 · prototype

```
UE_API UTextureRenderTarget2DArray * UGeometryMaskCanvasResource::GetRenderTarget() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881998)

Комментарий исходника

```
Returns the render target the resource draws to
```

<a id="sym-882246"></a>

## UGeometryMaskCanvasResource::GetRenderTargetSliceIndex

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 98 · prototype

```
UE_API int16 UGeometryMaskCanvasResource::GetRenderTargetSliceIndex() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881999)

Комментарий исходника

```
Get the index to the render target slice the resource draws to
```

<a id="sym-882247"></a>

## UGeometryMaskCanvasResource::OnDrawToCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 101 · prototype

```
UE_API FOnGeometryMaskCanvasDraw & UGeometryMaskCanvasResource::OnDrawToCanvas()
```

[Разбор связанной реализации](symbols-0882.md#sym-882000)

<a id="sym-882248"></a>

## UGeometryMaskCanvasResource::UpdateRenderParameters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 104 · prototype

```
UE_API void UGeometryMaskCanvasResource::UpdateRenderParameters(EGeometryMaskColorChannel InColorChannel,bool bInApplyBlur,double InBlurStrength,bool bInApplyFeather,int32 InOuterFeatherRadius,int32 InInnerFeatherRadius)
```

[Разбор связанной реализации](symbols-0882.md#sym-881988)

<a id="sym-882249"></a>

## UGeometryMaskCanvasResource::UpdateRenderParameters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 106 · prototype

```
UE_API void UGeometryMaskCanvasResource::UpdateRenderParameters(bool bInApplyBlur,double InBlurStrength,bool bInApplyFeather,int32 InOuterFeatherRadius,int32 InInnerFeatherRadius)
```

[Разбор связанной реализации](symbols-0882.md#sym-881989)

<a id="sym-882250"></a>

## UGeometryMaskCanvasResource::ResetRenderParameters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 110 · prototype

```
UE_API void UGeometryMaskCanvasResource::ResetRenderParameters(EGeometryMaskColorChannel InColorChannel)
```

[Разбор связанной реализации](symbols-0882.md#sym-881990)

Комментарий исходника

```
Resets the render parameters for the given channel.
```

<a id="sym-882251"></a>

## UGeometryMaskCanvasResource::ResetRenderParameters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 113 · prototype

```
UE_API void UGeometryMaskCanvasResource::ResetRenderParameters()
```

[Разбор связанной реализации](symbols-0882.md#sym-881991)

Комментарий исходника

```
Resets the render parameters for the resource
```

<a id="sym-882252"></a>

## UGeometryMaskCanvasResource::Update

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 116 · prototype

```
UE_API void UGeometryMaskCanvasResource::Update(const ULevel * InLevel,FSceneView & InView,int32 InViewIndex=0)
```

[Разбор связанной реализации](symbols-0883.md#sym-882001)

Комментарий исходника

```
Updates the canvas, intended to be called every frame.
```

<a id="sym-882253"></a>

## UGeometryMaskCanvasResource::GetSampleCount

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 119 · prototype

```
ETextureRenderTargetSampleCount UGeometryMaskCanvasResource::GetSampleCount() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882002)

<a id="sym-882254"></a>

## UGeometryMaskCanvasResource::Draw

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 122 · prototype

```
void UGeometryMaskCanvasResource::Draw(const ULevel * InLevel,FSceneView & InView,int32 InViewIndex=0)
```

[Разбор связанной реализации](symbols-0883.md#sym-882003)

Комментарий исходника

```
Draws all writers to the canvas.
```

<a id="sym-882255"></a>

## UGeometryMaskCanvasResource::GetDrawingContextForLevel

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 124 · prototype

```
FGeometryMaskDrawingContext * UGeometryMaskCanvasResource::GetDrawingContextForLevel(const ULevel * InLevel,uint8 InSceneViewIndex)
```

[Разбор связанной реализации](symbols-0883.md#sym-882004)

<a id="sym-882256"></a>

## UGeometryMaskCanvasResource::GetDrawingContextForCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 125 · prototype

```
FGeometryMaskDrawingContext * UGeometryMaskCanvasResource::GetDrawingContextForCanvas(const FGeometryMaskCanvasId & InCanvasId)
```

[Разбор связанной реализации](symbols-0883.md#sym-882005)

<a id="sym-882257"></a>

## UGeometryMaskCanvasResource::GetDrawingContextForChannel

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 128 · prototype

```
FGeometryMaskDrawingContext * UGeometryMaskCanvasResource::GetDrawingContextForChannel(EGeometryMaskColorChannel InColorChannel)
```

[Разбор связанной реализации](symbols-0883.md#sym-882006)

<a id="sym-882258"></a>

## UGeometryMaskCanvasResource::RemoveInvalidDrawingContexts

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasResource.h, строка 130 · prototype

```
bool UGeometryMaskCanvasResource::RemoveInvalidDrawingContexts()
```

[Разбор связанной реализации](symbols-0883.md#sym-882007)

<a id="sym-882259"></a>

## FGeometryMaskCanvasSharedData::Reset

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskCanvasSharedData.h, строка 10 · function

```
void FGeometryMaskCanvasSharedData::Reset()
```

AST · строки 10–15

```
12 Записывает в ViewportSize значение FIntPoint(0, 0)
13 Записывает в TextureSize значение FIntPoint(0, 0)
14 Записывает в ViewportPadding значение 0
```

<a id="sym-882260"></a>

## UGeometryMaskReadComponent::SetParameters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskReadComponent.h, строка 23 · prototype

```
void UGeometryMaskReadComponent::SetParameters(FGeometryMaskReadParameters & InParameters)
```

[Разбор связанной реализации](symbols-0883.md#sym-882024)

Комментарий исходника

```
~ Begin IGeometryMaskReadInterface
```

<a id="sym-882261"></a>

## UGeometryMaskReadComponent::GetParameters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskReadComponent.h, строка 24 · function

```
const FGeometryMaskReadParameters & UGeometryMaskReadComponent::GetParameters() const
```

Границы Ctags · строки 24–27

```
26 Возвращает Parameters
```

<a id="sym-882262"></a>

## UGeometryMaskReadComponent::OnSetCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskReadComponent.h, строка 28 · function

```
FOnGeometryMaskSetCanvasNativeDelegate & UGeometryMaskReadComponent::OnSetCanvas()
```

Границы Ctags · строки 28–31

```
30 Возвращает OnSetCanvasDelegate
```

<a id="sym-882263"></a>

## UGeometryMaskReadComponent::ForEachUsedCanvasName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskReadComponent.h, строка 36 · prototype

```
bool UGeometryMaskReadComponent::ForEachUsedCanvasName(TFunctionRef<bool (FName)> InFunc) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882025)

Комментарий исходника

```
~ Begin IGeometryMaskClient
```

<a id="sym-882264"></a>

## UGeometryMaskReadComponent::TryResolveCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskReadComponent.h, строка 40 · prototype

```
bool UGeometryMaskReadComponent::TryResolveCanvas()
```

[Разбор связанной реализации](symbols-0883.md#sym-882026)

Комментарий исходника

```
~ Begin UGeometryMaskCanvasReferenceComponentBase
```

<a id="sym-882265"></a>

## UGeometryMaskSubsystem::GetDefaultCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskSubsystem.h, строка 30 · prototype

```
UE_API UGeometryMaskCanvas * UGeometryMaskSubsystem::GetDefaultCanvas()
```

[Разбор связанной реализации](symbols-0883.md#sym-882042)

<a id="sym-882266"></a>

## UGeometryMaskSubsystem::GetNumCanvasResources

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskSubsystem.h, строка 33 · prototype

```
UE_API int32 UGeometryMaskSubsystem::GetNumCanvasResources() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882043)

<a id="sym-882267"></a>

## UGeometryMaskSubsystem::GetCanvasResources

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskSubsystem.h, строка 36 · prototype

```
UE_API const TSet<TObjectPtr<UGeometryMaskCanvasResource>> & UGeometryMaskSubsystem::GetCanvasResources() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882044)

<a id="sym-882268"></a>

## UGeometryMaskSubsystem::Update

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskSubsystem.h, строка 38 · prototype

```
UE_API void UGeometryMaskSubsystem::Update(UWorld * InWorld,FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0883.md#sym-882045)

<a id="sym-882269"></a>

## UGeometryMaskSubsystem::ToggleUpdate

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskSubsystem.h, строка 41 · prototype

```
UE_API void UGeometryMaskSubsystem::ToggleUpdate(const TOptional<bool> & bInShouldUpdate={})
```

[Разбор связанной реализации](symbols-0883.md#sym-882046)

Комментарий исходника

```
Toggles if no arg given.
```

<a id="sym-882270"></a>

## UGeometryMaskSubsystem::OnGeometryMaskResourceCreated

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskSubsystem.h, строка 45 · function

```
FOnGeometryMaskResourceCreated & UGeometryMaskSubsystem::OnGeometryMaskResourceCreated()
```

Границы Ctags с фрагментами · строки 45–50

```
47 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return OnGeometryMaskResourceCreatedDelegate;
49 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-882271"></a>

## UGeometryMaskSubsystem::OnGeometryMaskResourceDestroyed

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskSubsystem.h, строка 54 · function

```
FOnGeometryMaskResourceDestroyed & UGeometryMaskSubsystem::OnGeometryMaskResourceDestroyed()
```

Границы Ctags с фрагментами · строки 54–59

```
56 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return OnGeometryMaskResourceDestroyedDelegate;
58 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-882272"></a>

## UGeometryMaskSubsystem::UpdateLevel

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskSubsystem.h, строка 62 · prototype

```
UE_API void UGeometryMaskSubsystem::UpdateLevel(const ULevel * InLevel,UGeometryMaskWorldSubsystem * InWorldSubsystem,FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0883.md#sym-882047)

<a id="sym-882273"></a>

## UGeometryMaskSubsystem::AssignResourceToCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskSubsystem.h, строка 66 · prototype

```
UE_API void UGeometryMaskSubsystem::AssignResourceToCanvas(UGeometryMaskCanvas * InCanvas)
```

[Разбор связанной реализации](symbols-0883.md#sym-882048)

Комментарий исходника

```
Find and assign the next available resource to the given canvas.
```

<a id="sym-882274"></a>

## UGeometryMaskSubsystem::CompactResources

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskSubsystem.h, строка 69 · prototype

```
UE_API void UGeometryMaskSubsystem::CompactResources()
```

[Разбор связанной реализации](symbols-0883.md#sym-882049)

<a id="sym-882275"></a>

## UGeometryMaskSubsystem::OnWorldDestroyed

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskSubsystem.h, строка 72 · prototype

```
UE_API void UGeometryMaskSubsystem::OnWorldDestroyed(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0883.md#sym-882050)

<a id="sym-882276"></a>

## UE::GeometryMask::VectorToMaskChannel

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 75 · prototype

```
EGeometryMaskColorChannel UE::GeometryMask::VectorToMaskChannel(const FLinearColor & InVector)
```

[Разбор связанной реализации](symbols-0883.md#sym-882051)

<a id="sym-882277"></a>

## UE::GeometryMask::GetValidMaskChannel

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 79 · prototype

```
EGeometryMaskColorChannel UE::GeometryMask::GetValidMaskChannel(EGeometryMaskColorChannel InColorChannel,bool bInIncludeAlpha=false)
```

[Разбор связанной реализации](symbols-0883.md#sym-882052)

Комментарий исходника

```
Returns a valid ColorChannel (R,G,B or A).
```

<a id="sym-882278"></a>

## UE::GeometryMask::ChannelToString

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 81 · prototype

```
FStringView UE::GeometryMask::ChannelToString(EGeometryMaskColorChannel InColorChannel)
```

[Разбор связанной реализации](symbols-0883.md#sym-882053)

<a id="sym-882279"></a>

## FGeometryMaskCanvasId::FGeometryMaskCanvasId

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 103 · prototype

```
FGeometryMaskCanvasId::FGeometryMaskCanvasId()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-882280"></a>

## FGeometryMaskCanvasId::FGeometryMaskCanvasId

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 104 · prototype

```
FGeometryMaskCanvasId::FGeometryMaskCanvasId(const ULevel * InLevel,const FName InName)
```

[Разбор связанной реализации](symbols-0883.md#sym-882056)

<a id="sym-882281"></a>

## FGeometryMaskCanvasId::FGeometryMaskCanvasId

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 105 · prototype

```
FGeometryMaskCanvasId::FGeometryMaskCanvasId(EForceInit)
```

[Разбор связанной реализации](symbols-0883.md#sym-882057)

<a id="sym-882282"></a>

## FGeometryMaskCanvasId::IsDefault

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 107 · prototype

```
bool FGeometryMaskCanvasId::IsDefault() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882058)

<a id="sym-882283"></a>

## FGeometryMaskCanvasId::IsNone

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 108 · prototype

```
bool FGeometryMaskCanvasId::IsNone() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882059)

<a id="sym-882284"></a>

## FGeometryMaskCanvasId::ResetToNone

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 109 · prototype

```
void FGeometryMaskCanvasId::ResetToNone()
```

[Разбор связанной реализации](symbols-0883.md#sym-882060)

<a id="sym-882285"></a>

## FGeometryMaskCanvasId::ToString

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 111 · prototype

```
FString FGeometryMaskCanvasId::ToString() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882061)

<a id="sym-882286"></a>

## FGeometryMaskCanvasId::operator ==

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 114 · function

```
bool FGeometryMaskCanvasId::operator ==(const FGeometryMaskCanvasId & InOther) const
```

AST · строки 114–117

```
116 Возвращает Level == InOther.Level && Name.IsEqual(InOther.Name) && SceneViewIndex == InOther.SceneViewIndex
```

<a id="sym-882287"></a>

## FGeometryMaskCanvasId::operator !=

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 119 · function

```
bool FGeometryMaskCanvasId::operator !=(const FGeometryMaskCanvasId & InOther) const
```

AST · строки 119–122

```
121 Возвращает !(*this == InOther)
```

<a id="sym-882288"></a>

## FGeometryMaskDrawingContext::FGeometryMaskDrawingContext

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 147 · prototype

```
FGeometryMaskDrawingContext::FGeometryMaskDrawingContext()
```

Явное объявление · строки 147–147

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-882289"></a>

## FGeometryMaskDrawingContext::FGeometryMaskDrawingContext

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 148 · prototype

```
FGeometryMaskDrawingContext::FGeometryMaskDrawingContext(TObjectKey<ULevel> InLevel,const uint8 InSceneViewIndex=0)
```

[Разбор связанной реализации](symbols-0883.md#sym-882062)

<a id="sym-882290"></a>

## FGeometryMaskDrawingContext::FGeometryMaskDrawingContext

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 149 · prototype

```
FGeometryMaskDrawingContext::FGeometryMaskDrawingContext(const ULevel * InLevel,const uint8 InSceneViewIndex=0)
```

[Разбор связанной реализации](symbols-0883.md#sym-882063)

<a id="sym-882291"></a>

## FGeometryMaskDrawingContext::FGeometryMaskDrawingContext

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 150 · prototype

```
FGeometryMaskDrawingContext::FGeometryMaskDrawingContext(EForceInit)
```

[Разбор связанной реализации](symbols-0883.md#sym-882064)

<a id="sym-882292"></a>

## FGeometryMaskDrawingContext::IsValid

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 152 · prototype

```
bool FGeometryMaskDrawingContext::IsValid() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882065)

<a id="sym-882293"></a>

## FGeometryMaskDrawingContext::operator ==

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 155 · function

```
bool FGeometryMaskDrawingContext::operator ==(const FGeometryMaskDrawingContext & InOther) const
```

AST · строки 155–158

```
157 Возвращает Level == InOther.Level && SceneViewIndex == InOther.SceneViewIndex
```

<a id="sym-882294"></a>

## FGeometryMaskDrawingContext::operator !=

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 160 · function

```
bool FGeometryMaskDrawingContext::operator !=(const FGeometryMaskDrawingContext & InOther) const
```

AST · строки 160–163

```
162 Возвращает !(*this == InOther)
```

<a id="sym-882295"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 179 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnGeometryMaskSetCanvasDelegate,const UGeometryMaskCanvas *,InCanvas)
```

Явное объявление · строки 179–179

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGeometryMaskSetCanvasDelegate,const UGeometryMaskCanvas *,InCanvas). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-882296"></a>

## FGeometryMaskWriteParameters::FGeometryMaskWriteParameters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 205 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FGeometryMaskWriteParameters::FGeometryMaskWriteParameters()
```

Явное объявление · строки 205–205

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-882297"></a>

## FGeometryMaskWriteParameters::FGeometryMaskWriteParameters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 206 · prototype

```
FGeometryMaskWriteParameters::FGeometryMaskWriteParameters(const FGeometryMaskWriteParameters &)
```

Явное объявление · строки 206–206

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-882298"></a>

## FGeometryMaskWriteParameters::FGeometryMaskWriteParameters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 207 · prototype

```
FGeometryMaskWriteParameters::FGeometryMaskWriteParameters(FGeometryMaskWriteParameters &&)
```

Явное объявление · строки 207–207

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-882299"></a>

## FGeometryMaskWriteParameters::operator =

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 208 · prototype

```
FGeometryMaskWriteParameters & FGeometryMaskWriteParameters::operator =(const FGeometryMaskWriteParameters &)
```

Явное объявление · строки 208–208

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-882300"></a>

## FGeometryMaskWriteParameters::operator =

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 209 · prototype

```
FGeometryMaskWriteParameters & FGeometryMaskWriteParameters::operator =(FGeometryMaskWriteParameters &&)
```

Явное объявление · строки 209–209

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-882301"></a>

## UGeometryMaskCanvasReferenceComponentBase::ReceiveSetCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 249 · prototype

```
void UGeometryMaskCanvasReferenceComponentBase::ReceiveSetCanvas(const UGeometryMaskCanvas * InCanvas)
```

Явное объявление · строки 249–249

```
249 Объявляет событие UGeometryMaskCanvasReferenceComponentBase::ReceiveSetCanvas для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-882302"></a>

## UGeometryMaskCanvasReferenceComponentBase::GetTexture

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 253 · prototype

```
UCanvasRenderTarget2D * UGeometryMaskCanvasReferenceComponentBase::GetTexture() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882067)

<a id="sym-882303"></a>

## UGeometryMaskCanvasReferenceComponentBase::GetRenderTarget

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 257 · prototype

```
UTextureRenderTarget2DArray * UGeometryMaskCanvasReferenceComponentBase::GetRenderTarget() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882068)

Комментарий исходника

```
Returns the render target 2D array that the canvas draws to
```

<a id="sym-882304"></a>

## UGeometryMaskCanvasReferenceComponentBase::BeginPlay

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 260 · prototype

```
void UGeometryMaskCanvasReferenceComponentBase::BeginPlay()
```

[Разбор связанной реализации](symbols-0883.md#sym-882069)

<a id="sym-882305"></a>

## UGeometryMaskCanvasReferenceComponentBase::PostLoad

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 261 · prototype

```
void UGeometryMaskCanvasReferenceComponentBase::PostLoad()
```

[Разбор связанной реализации](symbols-0883.md#sym-882070)

<a id="sym-882306"></a>

## UGeometryMaskCanvasReferenceComponentBase::OnRegister

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 262 · prototype

```
void UGeometryMaskCanvasReferenceComponentBase::OnRegister()
```

[Разбор связанной реализации](symbols-0883.md#sym-882071)

<a id="sym-882307"></a>

## UGeometryMaskCanvasReferenceComponentBase::TryResolveCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 265 · prototype

```
bool UGeometryMaskCanvasReferenceComponentBase::TryResolveCanvas()
```

Явное объявление · строки 265–265

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-882308"></a>

## UGeometryMaskCanvasReferenceComponentBase::Cleanup

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 269 · prototype

```
bool UGeometryMaskCanvasReferenceComponentBase::Cleanup()
```

[Разбор связанной реализации](symbols-0883.md#sym-882074)

<a id="sym-882309"></a>

## UGeometryMaskCanvasReferenceComponentBase::ForEachUsedCanvasName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 272 · prototype

```
bool UGeometryMaskCanvasReferenceComponentBase::ForEachUsedCanvasName(TFunctionRef<bool (FName)> InFunc) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882075)

Комментарий исходника

```
~ Begin IGeometryMaskClient
```

<a id="sym-882310"></a>

## FGeometryMaskBatchElementData::Reserve

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskTypes.h, строка 301 · function

```
void FGeometryMaskBatchElementData::Reserve(const int32 InNumVertices,const int32 InNumIndices,const int32 InNumTriangles)
```

AST · строки 301–309

```
306 Вызывает Vertices.Reserve(InNumVertices)
307 Вызывает Indices.Reserve(InNumIndices)
308 Записывает в NumTriangles значение InNumTriangles
```

<a id="sym-882311"></a>

## FGeometryMaskLevelState::AcquireAvailableSliceIndex

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWorldSubsystem.h, строка 38 · prototype

```
int32 FGeometryMaskLevelState::AcquireAvailableSliceIndex()
```

[Разбор связанной реализации](symbols-0883.md#sym-882080)

Комментарий исходника

```
Returns the index to the first available slice in the render target
```

<a id="sym-882312"></a>

## FGeometryMaskLevelState::CleanupUnusedCanvases

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWorldSubsystem.h, строка 41 · prototype

```
void FGeometryMaskLevelState::CleanupUnusedCanvases()
```

[Разбор связанной реализации](symbols-0883.md#sym-882082)

Комментарий исходника

```
Cleans up all canvases that were registered but are no longer being used by any of the registered mask clients
```

<a id="sym-882313"></a>

## UGeometryMaskWorldSubsystem::UGeometryMaskWorldSubsystem

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWorldSubsystem.h, строка 51 · prototype

```
UGeometryMaskWorldSubsystem::UGeometryMaskWorldSubsystem()
```

[Разбор связанной реализации](symbols-0883.md#sym-882084)

<a id="sym-882314"></a>

## UGeometryMaskWorldSubsystem::GetNamedCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWorldSubsystem.h, строка 54 · prototype

```
UE_API UGeometryMaskCanvas * UGeometryMaskWorldSubsystem::GetNamedCanvas(const ULevel * InLevel,FName InName)
```

[Разбор связанной реализации](symbols-0883.md#sym-882085)

Комментарий исходника

```
Retrieves a Canvas, uniquely identified by this world and the canvas name.
```

<a id="sym-882315"></a>

## UGeometryMaskWorldSubsystem::GetNamedCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWorldSubsystem.h, строка 62 · prototype

```
UE_API UGeometryMaskCanvas * UGeometryMaskWorldSubsystem::GetNamedCanvas(const ULevel * InLevel,FName InName,const IGeometryMaskClient * InMaskClient)
```

[Разбор связанной реализации](symbols-0883.md#sym-882086)

Комментарий исходника

```
Retrieves a Canvas, uniquely identified by this world and the canvas name.
@param InLevel the level that the canvas relates to
@param InName the name of the canvas
@param InMaskClient the user of the mask (if any)
```

<a id="sym-882316"></a>

## UGeometryMaskWorldSubsystem::GetCanvasNames

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWorldSubsystem.h, строка 65 · prototype

```
UE_API TArray<FName> UGeometryMaskWorldSubsystem::GetCanvasNames(const ULevel * InLevel)
```

[Разбор связанной реализации](symbols-0883.md#sym-882088)

Комментарий исходника

```
Returns all registered canvas names for this world.
```

<a id="sym-882317"></a>

## UGeometryMaskWorldSubsystem::RemoveWithoutWriters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWorldSubsystem.h, строка 68 · prototype

```
UE_API int32 UGeometryMaskWorldSubsystem::RemoveWithoutWriters()
```

[Разбор связанной реализации](symbols-0883.md#sym-882089)

Комментарий исходника

```
Remove all canvases without any Readers or Writers. Return the number of canvases removed.
```

<a id="sym-882318"></a>

## UGeometryMaskWorldSubsystem::OnGeometryMaskCanvasCreated

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWorldSubsystem.h, строка 71 · function

```
FOnGeometryMaskCanvasCreated & UGeometryMaskWorldSubsystem::OnGeometryMaskCanvasCreated()
```

Границы Ctags · строки 71–74

```
73 Возвращает OnGeometryMaskCanvasCreatedDelegate
```

<a id="sym-882319"></a>

## UGeometryMaskWorldSubsystem::OnGeometryMaskCanvasDestroyed

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWorldSubsystem.h, строка 77 · function

```
FOnGeometryMaskCanvasDestroyed & UGeometryMaskWorldSubsystem::OnGeometryMaskCanvasDestroyed()
```

Границы Ctags · строки 77–80

```
79 Возвращает OnGeometryMaskCanvasDestroyedDelegate
```

<a id="sym-882320"></a>

## UGeometryMaskWorldSubsystem::Initialize

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWorldSubsystem.h, строка 84 · prototype

```
UE_API void UGeometryMaskWorldSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0883.md#sym-882076)

Комментарий исходника

```
~Begin USubsystem
```

<a id="sym-882321"></a>

## UGeometryMaskWorldSubsystem::Deinitialize

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWorldSubsystem.h, строка 85 · prototype

```
UE_API void UGeometryMaskWorldSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0883.md#sym-882077)

<a id="sym-882322"></a>

## UGeometryMaskWorldSubsystem::FindLevelState

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWorldSubsystem.h, строка 89 · prototype

```
UE_API const FGeometryMaskLevelState * UGeometryMaskWorldSubsystem::FindLevelState(const ULevel * InLevel) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882078)

<a id="sym-882323"></a>

## UGeometryMaskWorldSubsystem::FindOrAddLevelState

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWorldSubsystem.h, строка 91 · prototype

```
UE_API FGeometryMaskLevelState & UGeometryMaskWorldSubsystem::FindOrAddLevelState(const ULevel * InLevel)
```

[Разбор связанной реализации](symbols-0883.md#sym-882079)

<a id="sym-882324"></a>

## UGeometryMaskWriteMeshComponent::UGeometryMaskWriteMeshComponent

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWriteComponent.h, строка 28 · prototype

```
UE_API UGeometryMaskWriteMeshComponent::UGeometryMaskWriteMeshComponent()
```

[Разбор связанной реализации](symbols-0883.md#sym-882090)

<a id="sym-882325"></a>

## UGeometryMaskWriteMeshComponent::IsMaskWriterEnabled

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWriteComponent.h, строка 31 · prototype

```
UE_API bool UGeometryMaskWriteMeshComponent::IsMaskWriterEnabled() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882091)

Комментарий исходника

```
~ Begin IGeometryMaskWriteInterface
```

<a id="sym-882326"></a>

## UGeometryMaskWriteMeshComponent::SetParameters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWriteComponent.h, строка 32 · prototype

```
UE_API void UGeometryMaskWriteMeshComponent::SetParameters(FGeometryMaskWriteParameters & InParameters)
```

[Разбор связанной реализации](symbols-0883.md#sym-882092)

<a id="sym-882327"></a>

## UGeometryMaskWriteMeshComponent::GetParameters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWriteComponent.h, строка 33 · function

```
const FGeometryMaskWriteParameters & UGeometryMaskWriteMeshComponent::GetParameters() const
```

Границы Ctags · строки 33–36

```
35 Возвращает Parameters
```

<a id="sym-882328"></a>

## UGeometryMaskWriteMeshComponent::DrawToCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWriteComponent.h, строка 37 · prototype

```
UE_API void UGeometryMaskWriteMeshComponent::DrawToCanvas(FCanvas * InCanvas)
```

[Разбор связанной реализации](symbols-0883.md#sym-882093)

<a id="sym-882329"></a>

## UGeometryMaskWriteMeshComponent::OnSetCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWriteComponent.h, строка 38 · function

```
FOnGeometryMaskSetCanvasNativeDelegate & UGeometryMaskWriteMeshComponent::OnSetCanvas()
```

Границы Ctags · строки 38–41

```
40 Возвращает OnSetCanvasDelegate
```

<a id="sym-882330"></a>

## UGeometryMaskWriteMeshComponent::GetMaskWriter

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWriteComponent.h, строка 42 · prototype

```
UE_API UE::GeometryMask::FMaskWriter * UGeometryMaskWriteMeshComponent::GetMaskWriter()
```

[Разбор связанной реализации](symbols-0883.md#sym-882094)

<a id="sym-882331"></a>

## UGeometryMaskWriteMeshComponent::OnComponentDestroyed

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWriteComponent.h, строка 47 · prototype

```
UE_API void UGeometryMaskWriteMeshComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-0883.md#sym-882095)

Комментарий исходника

```
~ Begin UActorComponent
```

<a id="sym-882332"></a>

## UGeometryMaskWriteMeshComponent::ForEachUsedCanvasName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWriteComponent.h, строка 51 · prototype

```
UE_API bool UGeometryMaskWriteMeshComponent::ForEachUsedCanvasName(TFunctionRef<bool (FName)> InFunc) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882096)

Комментарий исходника

```
~ Begin IGeometryMaskClient
```

<a id="sym-882333"></a>

## UGeometryMaskWriteMeshComponent::TryResolveCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWriteComponent.h, строка 55 · prototype

```
UE_API bool UGeometryMaskWriteMeshComponent::TryResolveCanvas()
```

[Разбор связанной реализации](symbols-0883.md#sym-882102)

Комментарий исходника

```
~ Begin UGeometryMaskCanvasReferenceComponentBase
```

<a id="sym-882334"></a>

## UGeometryMaskWriteMeshComponent::Cleanup

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWriteComponent.h, строка 56 · prototype

```
UE_API bool UGeometryMaskWriteMeshComponent::Cleanup()
```

[Разбор связанной реализации](symbols-0883.md#sym-882103)

<a id="sym-882335"></a>

## UGeometryMaskWriteMeshComponent::ResetCachedData

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWriteComponent.h, строка 61 · prototype

```
UE_API void UGeometryMaskWriteMeshComponent::ResetCachedData()
```

[Разбор связанной реализации](symbols-0883.md#sym-882104)

Комментарий исходника

```
Resets cached data, triggers rebuild
```

<a id="sym-882336"></a>

## UGeometryMaskWriteMeshComponent::UpdateCachedData

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWriteComponent.h, строка 64 · prototype

```
UE_API void UGeometryMaskWriteMeshComponent::UpdateCachedData()
```

[Разбор связанной реализации](symbols-0883.md#sym-882097)

<a id="sym-882337"></a>

## UGeometryMaskWriteMeshComponent::UpdateCachedStaticMeshData

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWriteComponent.h, строка 67 · prototype

```
UE_API void UGeometryMaskWriteMeshComponent::UpdateCachedStaticMeshData(TConstArrayView<UPrimitiveComponent * > InPrimitiveComponents)
```

[Разбор связанной реализации](symbols-0883.md#sym-882098)

<a id="sym-882338"></a>

## UGeometryMaskWriteMeshComponent::UpdateCachedDynamicMeshData

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWriteComponent.h, строка 70 · prototype

```
UE_API void UGeometryMaskWriteMeshComponent::UpdateCachedDynamicMeshData(TConstArrayView<UPrimitiveComponent * > InPrimitiveComponents)
```

[Разбор связанной реализации](symbols-0883.md#sym-882099)

<a id="sym-882339"></a>

## UGeometryMaskWriteMeshComponent::OnStaticMeshChanged

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWriteComponent.h, строка 74 · prototype

```
UE_API void UGeometryMaskWriteMeshComponent::OnStaticMeshChanged(UStaticMeshComponent * InStaticMeshComponent)
```

[Разбор связанной реализации](symbols-0883.md#sym-882100)

<a id="sym-882340"></a>

## UGeometryMaskWriteMeshComponent::OnDynamicMeshChanged

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWriteComponent.h, строка 77 · prototype

```
UE_API void UGeometryMaskWriteMeshComponent::OnDynamicMeshChanged(UDynamicMeshComponent * InDynamicMeshComponent)
```

[Разбор связанной реализации](symbols-0883.md#sym-882101)

<a id="sym-882341"></a>

## UE::GeometryMask::FMaskWriter::Create

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWriter.h, строка 23 · prototype

```
UE_API TSharedRef<FMaskWriter> UE::GeometryMask::FMaskWriter::Create()
```

[Разбор связанной реализации](symbols-0883.md#sym-882105)

<a id="sym-882342"></a>

## UE::GeometryMask::FMaskWriter::DrawToCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWriter.h, строка 36 · prototype

```
UE_API void UE::GeometryMask::FMaskWriter::DrawToCanvas(const FDrawParams & InParams)
```

[Разбор связанной реализации](symbols-0883.md#sym-882106)

<a id="sym-882343"></a>

## UE::GeometryMask::FMaskWriter::ForEachMaskPrimitive

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWriter.h, строка 39 · prototype

```
void UE::GeometryMask::FMaskWriter::ForEachMaskPrimitive(TFunctionRef<void (TNotNull<const UPrimitiveComponent * >)> InFunc) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882108)

Комментарий исходника

```
Iterates each primitive that is masked
```

<a id="sym-882344"></a>

## UE::GeometryMask::FMaskWriter::ResetCachedData

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWriter.h, строка 43 · prototype

```
void UE::GeometryMask::FMaskWriter::ResetCachedData()
```

[Разбор связанной реализации](symbols-0883.md#sym-882109)

Комментарий исходника

```
Resets cached data, triggers rebuild
```

<a id="sym-882345"></a>

## UE::GeometryMask::FMaskWriter::UpdateCachedData

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWriter.h, строка 44 · prototype

```
void UE::GeometryMask::FMaskWriter::UpdateCachedData(AActor * InActor)
```

[Разбор связанной реализации](symbols-0883.md#sym-882110)

<a id="sym-882346"></a>

## UE::GeometryMask::FMaskWriter::UpdateCachedStaticMeshData

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWriter.h, строка 45 · prototype

```
void UE::GeometryMask::FMaskWriter::UpdateCachedStaticMeshData(TConstArrayView<UPrimitiveComponent * > InPrimitiveComponents)
```

[Разбор связанной реализации](symbols-0883.md#sym-882111)

<a id="sym-882347"></a>

## UE::GeometryMask::FMaskWriter::UpdateCachedDynamicMeshData

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWriter.h, строка 46 · prototype

```
void UE::GeometryMask::FMaskWriter::UpdateCachedDynamicMeshData(TConstArrayView<UPrimitiveComponent * > InPrimitiveComponents)
```

[Разбор связанной реализации](symbols-0883.md#sym-882116)

<a id="sym-882348"></a>

## UE::GeometryMask::FMaskWriter::OnStaticMeshChanged

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWriter.h, строка 49 · prototype

```
void UE::GeometryMask::FMaskWriter::OnStaticMeshChanged(UStaticMeshComponent * InStaticMeshComponent)
```

[Разбор связанной реализации](symbols-0883.md#sym-882121)

<a id="sym-882349"></a>

## UE::GeometryMask::FMaskWriter::OnDynamicMeshChanged

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/GeometryMaskWriter.h, строка 51 · prototype

```
void UE::GeometryMask::FMaskWriter::OnDynamicMeshChanged(UDynamicMeshComponent * InDynamicMeshComponent)
```

[Разбор связанной реализации](symbols-0883.md#sym-882122)

<a id="sym-882350"></a>

## IGeometryMaskClient::ForEachUsedCanvasName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/IGeometryMaskClient.h, строка 23 · prototype

```
bool IGeometryMaskClient::ForEachUsedCanvasName(TFunctionRef<bool (FName)> InFunc) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-882351"></a>

## IGeometryMaskModule::Get

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/IGeometryMaskModule.h, строка 16 · prototype

```
IGeometryMaskModule & IGeometryMaskModule::Get()
```

[Разбор связанной реализации](symbols-0883.md#sym-882012)

Комментарий исходника

```
Singleton-like access to this module's interface.  This is just for convenience!
Beware of calling this during the shutdown phase, though.  Your module might have been unloaded already.

@return Returns singleton instance, loading the module on demand if needed
```

<a id="sym-882352"></a>

## IGeometryMaskReadInterface::GetParameters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/IGeometryMaskReadInterface.h, строка 24 · prototype

```
const FGeometryMaskReadParameters & IGeometryMaskReadInterface::GetParameters() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-882353"></a>

## IGeometryMaskReadInterface::SetParameters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/IGeometryMaskReadInterface.h, строка 25 · prototype

```
void IGeometryMaskReadInterface::SetParameters(FGeometryMaskReadParameters & InParameters)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-882354"></a>

## IGeometryMaskReadInterface::OnSetCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/IGeometryMaskReadInterface.h, строка 26 · prototype

```
FOnGeometryMaskSetCanvasNativeDelegate & IGeometryMaskReadInterface::OnSetCanvas()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-882355"></a>

## IGeometryMaskWriteInterface::IsMaskWriterEnabled

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/IGeometryMaskWriteInterface.h, строка 29 · function

```
bool IGeometryMaskWriteInterface::IsMaskWriterEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–32

```
31 Возвращает true
```

<a id="sym-882356"></a>

## IGeometryMaskWriteInterface::GetParameters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/IGeometryMaskWriteInterface.h, строка 33 · prototype

```
const FGeometryMaskWriteParameters & IGeometryMaskWriteInterface::GetParameters() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-882357"></a>

## IGeometryMaskWriteInterface::SetParameters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/IGeometryMaskWriteInterface.h, строка 34 · prototype

```
void IGeometryMaskWriteInterface::SetParameters(FGeometryMaskWriteParameters & InParameters)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-882358"></a>

## IGeometryMaskWriteInterface::DrawToCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/IGeometryMaskWriteInterface.h, строка 35 · prototype

```
void IGeometryMaskWriteInterface::DrawToCanvas(FCanvas * InCanvas)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-882359"></a>

## IGeometryMaskWriteInterface::OnSetCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/IGeometryMaskWriteInterface.h, строка 36 · prototype

```
FOnGeometryMaskSetCanvasNativeDelegate & IGeometryMaskWriteInterface::OnSetCanvas()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-882360"></a>

## IGeometryMaskWriteInterface::GetMaskWriter

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Public/IGeometryMaskWriteInterface.h, строка 39 · function

```
UE::GeometryMask::FMaskWriter * IGeometryMaskWriteInterface::GetMaskWriter()
```

AST · строки 39–43

```
41 Вызывает ensureMsgf(false, TEXT("5.8: Geometry Mask Write Interface does not implement 'GetMaskWriter'!"))
42 Возвращает nullptr
```

<a id="sym-882361"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/GeometryMaskEditorLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogGeometryMaskEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-882362"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/GeometryMaskEditorLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGeometryMaskEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-882363"></a>

## FGeometryMaskEditorModule::StartupModule

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/GeometryMaskEditorModule.cpp, строка 22 · function

```
void FGeometryMaskEditorModule::StartupModule()
```

AST · строки 22–55

```
24 Объявляет — const FText TabText = LOCTEXT("GeometryMaskVisualizerTabName", "Geometry Mask");
25 Объявляет — TSharedRef<FGlobalTabmanager> GlobalTabManager = FGlobalTabmanager::Get();
27 Вызывает GlobalTabManager->RegisterNomadTabSpawner( VisualizerTabId, FOnSpawnTab::CreateLambda( [this](const FSpawnTabArgs&) { TSharedRef<FGMECanvasListViewModel> CanvasListViewModel = FGMECanvasListViewModel::Create(); TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Content() [ SNew(SGMECanvasList, CanvasListViewModel) ]; return DockTab; } ) ) .SetDisplayNameAttribute(TabText) .SetDisplayName(TabText) .SetGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorCategory()) .SetIcon(FSlateIconFinder::FindIconForClass(UMaterial::StaticClass())) .SetAutoGenerateMenuEntry(false)
51 Если (GIsEditor && !IsRunningCommandlet())
53   Вызывает RegisterConsoleCommands()
```

<a id="sym-882364"></a>

## FGeometryMaskEditorModule::StartupModule::__anon2eaa53e80102

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/GeometryMaskEditorModule.cpp, строка 31 · function

```
FGeometryMaskEditorModule::StartupModule::__anon2eaa53e80102(const FSpawnTabArgs&)
```

Лямбда AST · строки 31–42

```
30 Захват лямбды — [this]
32 Объявляет — TSharedRef<FGMECanvasListViewModel> CanvasListViewModel = FGMECanvasListViewModel::Create();
33 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Content() [ SNew(SGMECanvasList, CanvasListViewModel) ];
41 Возвращает DockTab
```

<a id="sym-882365"></a>

## FGeometryMaskEditorModule::ShutdownModule

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/GeometryMaskEditorModule.cpp, строка 57 · function

```
void FGeometryMaskEditorModule::ShutdownModule()
```

AST · строки 57–65

```
59 Объявляет — const TSharedRef<FGlobalTabmanager> GlobalTabManager = FGlobalTabmanager::Get();
60 Вызывает GlobalTabManager->UnregisterNomadTabSpawner(VisualizerTabId)
61 Вызывает VisualizerTabWeak.Reset()
64 Вызывает UnregisterConsoleCommands()
```

<a id="sym-882366"></a>

## FGeometryMaskEditorModule::RegisterConsoleCommands

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/GeometryMaskEditorModule.cpp, строка 67 · function

```
void FGeometryMaskEditorModule::RegisterConsoleCommands()
```

AST · строки 67–89

```
69 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("GeometryMask.Visualize"), TEXT("Displays a window listing all active GeometryMaskCanvas objects"), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FGeometryMaskEditorModule::ExecuteShowVisualizer), ECVF_Default ))
76 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("GeometryMask.Pause"), TEXT("Disable ticking of GeometryMask objects"), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FGeometryMaskEditorModule::ExecutePause), ECVF_Default ))
83 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("GeometryMask.Flush"), TEXT("Flush unused canvas's"), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FGeometryMaskEditorModule::ExecuteFlush), ECVF_Default ))
```

<a id="sym-882367"></a>

## FGeometryMaskEditorModule::UnregisterConsoleCommands

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/GeometryMaskEditorModule.cpp, строка 91 · function

```
void FGeometryMaskEditorModule::UnregisterConsoleCommands()
```

AST · строки 91–99

```
93 Перебор — for (IConsoleObject* Cmd : ConsoleCommands)
95   Вызывает IConsoleManager::Get().UnregisterConsoleObject(Cmd)
98 Вызывает ConsoleCommands.Empty()
```

<a id="sym-882368"></a>

## FGeometryMaskEditorModule::ExecuteShowVisualizer

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/GeometryMaskEditorModule.cpp, строка 101 · function

```
void FGeometryMaskEditorModule::ExecuteShowVisualizer(const TArray<FString> & InArgs)
```

AST · строки 101–107

```
103 Если (!VisualizerTabWeak.IsValid())
105   Записывает в VisualizerTabWeak значение FGlobalTabmanager::Get()->TryInvokeTab(VisualizerTabId)
```

<a id="sym-882369"></a>

## FGeometryMaskEditorModule::ExecutePause

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/GeometryMaskEditorModule.cpp, строка 109 · function

```
void FGeometryMaskEditorModule::ExecutePause(const TArray<FString> & InArgs)
```

AST · строки 109–128

```
111 Если (UGeometryMaskSubsystem* GeometryMaskSubsystem = GEngine->GetEngineSubsystem<UGeometryMaskSubsystem>())
113   Объявляет — TOptional<bool> bShouldPauseUpdate;
114   Если (!InArgs.IsEmpty())
116     Объявляет — FString ArgStr = InArgs[0];
117     Если (ArgStr.IsNumeric())
120       Вызывает GeometryMaskSubsystem->ToggleUpdate(FCString::Atoi64(*ArgStr) == 0)
121       Завершает вызов без значения
126   Вызывает GeometryMaskSubsystem->ToggleUpdate()
```

<a id="sym-882370"></a>

## FGeometryMaskEditorModule::ExecuteFlush

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/GeometryMaskEditorModule.cpp, строка 130 · function

```
void FGeometryMaskEditorModule::ExecuteFlush(const TArray<FString> & InArgs)
```

AST · строки 130–149

```
132 Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
134   Если (const UWorld* World = WorldContext.World())
136     Если (UGeometryMaskWorldSubsystem* GeometryMaskSubsystem = World->GetSubsystem<UGeometryMaskWorldSubsystem>())
138       Объявляет — const int32 RemovedCanvasNum = GeometryMaskSubsystem->RemoveWithoutWriters();
140       Объявляет — int32 ActiveCanvasNum = 0;
141       Перебор — for (const ULevel* Level : World->GetLevels())
143         Обновляет ActiveCanvasNum операцией += с GeometryMaskSubsystem->GetCanvasNames(Level).Num()
145       Вызывает UE_LOGF(LogGeometryMaskEditor, Display, "%u canvas's removed because they had no writers - %u canvas's remaining.", RemovedCanvasNum, ActiveCanvasNum)
```

<a id="sym-882371"></a>

## FGeometryMaskEditorModule::StartupModule

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/GeometryMaskEditorModule.h, строка 19 · prototype

```
void FGeometryMaskEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0883.md#sym-882363)

Комментарий исходника

```
~Begin IModuleInterface
```

<a id="sym-882372"></a>

## FGeometryMaskEditorModule::ShutdownModule

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/GeometryMaskEditorModule.h, строка 20 · prototype

```
void FGeometryMaskEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0883.md#sym-882365)

<a id="sym-882373"></a>

## FGeometryMaskEditorModule::RegisterConsoleCommands

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/GeometryMaskEditorModule.h, строка 25 · prototype

```
void FGeometryMaskEditorModule::RegisterConsoleCommands()
```

[Разбор связанной реализации](symbols-0883.md#sym-882366)

Комментарий исходника

```
Called from StartupModule and sets up console commands for the plugin via IConsoleManager
```

<a id="sym-882374"></a>

## FGeometryMaskEditorModule::UnregisterConsoleCommands

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/GeometryMaskEditorModule.h, строка 28 · prototype

```
void FGeometryMaskEditorModule::UnregisterConsoleCommands()
```

[Разбор связанной реализации](symbols-0883.md#sym-882367)

Комментарий исходника

```
Called from ShutdownModule and clears out previously registered console commands
```

<a id="sym-882375"></a>

## FGeometryMaskEditorModule::ExecuteShowVisualizer

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/GeometryMaskEditorModule.h, строка 30 · prototype

```
void FGeometryMaskEditorModule::ExecuteShowVisualizer(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0883.md#sym-882368)

<a id="sym-882376"></a>

## FGeometryMaskEditorModule::ExecutePause

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/GeometryMaskEditorModule.h, строка 32 · prototype

```
void FGeometryMaskEditorModule::ExecutePause(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0883.md#sym-882369)

<a id="sym-882377"></a>

## FGeometryMaskEditorModule::ExecuteFlush

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/GeometryMaskEditorModule.h, строка 34 · prototype

```
void FGeometryMaskEditorModule::ExecuteFlush(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0883.md#sym-882370)

<a id="sym-882378"></a>

## FGMECanvasItemViewModel::Create

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasItemViewModel.cpp, строка 10 · function

```
TSharedRef<FGMECanvasItemViewModel> FGMECanvasItemViewModel::Create(const TWeakObjectPtr<const UGeometryMaskCanvas> & InCanvas)
```

AST · строки 10–15

```
12 Объявляет — TSharedRef<FGMECanvasItemViewModel> ViewModel = MakeShared<FGMECanvasItemViewModel>(FPrivateToken{}, InCanvas);
14 Возвращает ViewModel
```

<a id="sym-882379"></a>

## FGMECanvasItemViewModel::FGMECanvasItemViewModel

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasItemViewModel.cpp, строка 17 · function

```
FGMECanvasItemViewModel::FGMECanvasItemViewModel(FPrivateToken,const TWeakObjectPtr<const UGeometryMaskCanvas> & InCanvas)
```

AST · строки 17–32

```
20 Инициализирует — : CanvasWeak(InCanvas) , KnownReaderCount(0) , KnownWriterCount(0)
24 Если (const UGeometryMaskCanvas* Canvas = InCanvas.Get())
26   Записывает в CanvasId значение Canvas->GetCanvasId()
27   Записывает в CanvasTextureWeak значение Canvas->GetRenderTarget()
28   Записывает в KnownWriterCount значение Canvas->GetWriters().Num()
30   Вызывает UpdateInfoText()
```

<a id="sym-882380"></a>

## FGMECanvasItemViewModel::GetCanvasTexture

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasItemViewModel.cpp, строка 34 · function

```
const UTexture * FGMECanvasItemViewModel::GetCanvasTexture() const
```

AST · строки 34–42

```
36 Если (CanvasTextureWeak.IsValid())
38   Возвращает CanvasTextureWeak.Get()
41 Возвращает nullptr
```

<a id="sym-882381"></a>

## FGMECanvasItemViewModel::GetMemoryUsage

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasItemViewModel.cpp, строка 44 · function

```
float FGMECanvasItemViewModel::GetMemoryUsage()
```

AST · строки 44–52

```
46 Если (const UTexture* Texture = GetCanvasTexture())
48   Возвращает (static_cast<float>(Texture->CalcTextureMemorySizeEnum(TMC_ResidentMips)) / (1024.0f * 1024.0f))
51 Возвращает 0.0f
```

<a id="sym-882382"></a>

## FGMECanvasItemViewModel::UpdateInfoText

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasItemViewModel.cpp, строка 54 · function

```
void FGMECanvasItemViewModel::UpdateInfoText()
```

AST · строки 54–89

```
56 Если (const UGeometryMaskCanvas* Canvas = CanvasWeak.Get())
58   Объявляет — FGeometryMaskCanvasId Id = Canvas->GetCanvasId();
60   Объявляет — FString WorldTypeLabel = TEXT("");
61   Объявляет — FString WorldLabel = TEXT("(None)");
62   Объявляет — FString LevelLabel = TEXT("(None)");
63   Если (ULevel* CanvasLevel = Id.Level.ResolveObjectPtr())
65     Если (CanvasLevel->OwningWorld)
67       Записывает в WorldLabel значение CanvasLevel->OwningWorld->GetName()
68       Записывает в WorldTypeLabel значение LexToString(CanvasLevel->OwningWorld->WorldType)
70     Записывает в LevelLabel значение CanvasLevel->GetName()
73   Объявляет — static const FString DefaultCanvasLabel = FGeometryMaskCanvasId::DefaultCanvasName.ToString();
74   Объявляет — FString CanvasLabel = DefaultCanvasLabel;
75   Если (!Id.IsDefault())
77     Записывает в CanvasLabel значение Id.Name.ToString()
80   Записывает в InfoText значение FText::FromString( FString::Printf(TEXT("%-s\n%-12s: %s\n%-12s:  %s\n%-12s: %s\n%-12s: %s\n%-12s: %u"), *FString::Printf(TEXT("%s.%s"), *LevelLabel, *CanvasLabel), TEXT("World Type"), *WorldTypeLabel, TEXT("World"), *WorldLabel, TEXT("Level"), *LevelLabel, TEXT("Name"), *CanvasLabel, TEXT("Num. Writers"), Canvas->GetNumWriters()))
```

<a id="sym-882383"></a>

## FGMECanvasItemViewModel::Tick

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasItemViewModel.cpp, строка 91 · function

```
bool FGMECanvasItemViewModel::Tick(const float InDeltaSeconds)
```

AST · строки 91–95

```
93 Вызывает UpdateInfoText()
94 Возвращает true
```

<a id="sym-882384"></a>

## FGMECanvasItemViewModel::GetChildren

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasItemViewModel.cpp, строка 97 · function

```
bool FGMECanvasItemViewModel::GetChildren(TArray<TSharedPtr<IGMETreeNodeViewModel>> & OutChildren)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–100

```
99 Возвращает false
```

<a id="sym-882385"></a>

## FGMECanvasItemViewModel::GetCanvasId

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasItemViewModel.cpp, строка 102 · function

```
const FGeometryMaskCanvasId & FGMECanvasItemViewModel::GetCanvasId() const
```

Границы Ctags · строки 102–105

```
104 Возвращает CanvasId
```

<a id="sym-882386"></a>

## FGMECanvasItemViewModel::GetCanvasName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasItemViewModel.cpp, строка 107 · function

```
FName FGMECanvasItemViewModel::GetCanvasName() const
```

AST · строки 107–110

```
109 Возвращает CanvasId.Name
```

<a id="sym-882387"></a>

## FGMECanvasItemViewModel::GetCanvasInfo

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasItemViewModel.cpp, строка 112 · function

```
const FText & FGMECanvasItemViewModel::GetCanvasInfo() const
```

Границы Ctags · строки 112–115

```
114 Возвращает InfoText
```

<a id="sym-882388"></a>

## FGMECanvasItemViewModel::FPrivateToken::FPrivateToken

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasItemViewModel.h, строка 24 · prototype

```
FGMECanvasItemViewModel::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-882389"></a>

## FGMECanvasItemViewModel::Create

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasItemViewModel.h, строка 27 · prototype

```
TSharedRef<FGMECanvasItemViewModel> FGMECanvasItemViewModel::Create(const TWeakObjectPtr<const UGeometryMaskCanvas> & InCanvas)
```

[Разбор связанной реализации](symbols-0883.md#sym-882378)

<a id="sym-882390"></a>

## FGMECanvasItemViewModel::FGMECanvasItemViewModel

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasItemViewModel.h, строка 29 · prototype

```
FGMECanvasItemViewModel::FGMECanvasItemViewModel(FPrivateToken,const TWeakObjectPtr<const UGeometryMaskCanvas> & InCanvas)
```

[Разбор связанной реализации](symbols-0883.md#sym-882379)

<a id="sym-882391"></a>

## FGMECanvasItemViewModel::~FGMECanvasItemViewModel

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasItemViewModel.h, строка 30 · prototype

```
FGMECanvasItemViewModel::~FGMECanvasItemViewModel()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-882392"></a>

## FGMECanvasItemViewModel::Tick

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasItemViewModel.h, строка 32 · prototype

```
bool FGMECanvasItemViewModel::Tick(const float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0883.md#sym-882383)

<a id="sym-882393"></a>

## FGMECanvasItemViewModel::GetChildren

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasItemViewModel.h, строка 35 · prototype

```
bool FGMECanvasItemViewModel::GetChildren(TArray<TSharedPtr<IGMETreeNodeViewModel>> & OutChildren)
```

[Разбор связанной реализации](symbols-0883.md#sym-882384)

Комментарий исходника

```
~Begin IGMETreeNodeViewModel
```

<a id="sym-882394"></a>

## FGMECanvasItemViewModel::GetCanvasId

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasItemViewModel.h, строка 38 · prototype

```
const FGeometryMaskCanvasId & FGMECanvasItemViewModel::GetCanvasId() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882385)

<a id="sym-882395"></a>

## FGMECanvasItemViewModel::GetCanvasName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasItemViewModel.h, строка 39 · prototype

```
FName FGMECanvasItemViewModel::GetCanvasName() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882386)

<a id="sym-882396"></a>

## FGMECanvasItemViewModel::GetCanvasInfo

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasItemViewModel.h, строка 40 · prototype

```
const FText & FGMECanvasItemViewModel::GetCanvasInfo() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882387)

<a id="sym-882397"></a>

## FGMECanvasItemViewModel::GetCanvasTexture

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasItemViewModel.h, строка 41 · prototype

```
const UTexture * FGMECanvasItemViewModel::GetCanvasTexture() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882380)

<a id="sym-882398"></a>

## FGMECanvasItemViewModel::GetMemoryUsage

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasItemViewModel.h, строка 42 · prototype

```
float FGMECanvasItemViewModel::GetMemoryUsage()
```

[Разбор связанной реализации](symbols-0883.md#sym-882381)

<a id="sym-882399"></a>

## FGMECanvasItemViewModel::UpdateInfoText

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasItemViewModel.h, строка 45 · prototype

```
void FGMECanvasItemViewModel::UpdateInfoText()
```

[Разбор связанной реализации](symbols-0883.md#sym-882382)

<a id="sym-882400"></a>

## FGMECanvasListViewModel::Create

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasListViewModel.cpp, строка 10 · function

```
TSharedRef<FGMECanvasListViewModel> FGMECanvasListViewModel::Create()
```

AST · строки 10–16

```
12 Объявляет — TSharedRef<FGMECanvasListViewModel> ViewModel = MakeShared<FGMECanvasListViewModel>(FPrivateToken{});
13 Вызывает ViewModel->Initialize()
15 Возвращает ViewModel
```

<a id="sym-882401"></a>

## FGMECanvasListViewModel::~FGMECanvasListViewModel

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasListViewModel.cpp, строка 18 · function

```
FGMECanvasListViewModel::~FGMECanvasListViewModel()
```

AST · строки 18–48

```
20 Перебор — for (const TObjectKey<UWorld>& WorldKey : LoadedWorlds)
22   Если (UWorld* World = WorldKey.ResolveObjectPtr())
24     Если (UGeometryMaskWorldSubsystem* Subsystem = World->GetSubsystem<UGeometryMaskWorldSubsystem>())
26       Перебор — for (ULevel* Level : World->GetLevels())
28         Если (FDelegateHandle* DelegateHandle = OnCanvasCreatedHandles.Find(Level))
30           Вызывает Subsystem->OnGeometryMaskCanvasCreated().Remove(*DelegateHandle)
31           Вызывает DelegateHandle->Reset()
34         Если (FDelegateHandle* DelegateHandle = OnCanvasDestroyedHandles.Find(Level))
36           Вызывает Subsystem->OnGeometryMaskCanvasDestroyed().Remove(*DelegateHandle)
37           Вызывает DelegateHandle->Reset()
44 Вызывает OnCanvasCreatedHandles.Reset()
45 Вызывает OnCanvasDestroyedHandles.Reset()
47 Вызывает CanvasItems.Reset()
```

<a id="sym-882402"></a>

## FGMECanvasListViewModel::RefreshItems

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasListViewModel.cpp, строка 50 · function

```
bool FGMECanvasListViewModel::RefreshItems()
```

AST · строки 50–90

```
52 Объявляет — int32 NumCurrentCanvasItems = CanvasItems.Num();
56 Вызывает CanvasItems.Reset()
58 Перебор — for (const TObjectKey<UWorld>& WorldKey : LoadedWorlds)
60   Объявляет — UWorld* World = WorldKey.ResolveObjectPtr();
61   Если (!World)
63     Переходит к следующей итерации — continue;
66   Объявляет — UGeometryMaskWorldSubsystem* Subsystem = World->GetSubsystem<UGeometryMaskWorldSubsystem>();
67   Если (!Subsystem)
69     Переходит к следующей итерации — continue;
72   Перебор — for (const ULevel* Level : World->GetLevels())
74     Объявляет — TArray<FName> CanvasNames = Subsystem->GetCanvasNames(Level);
75     Перебор — for (const FName CanvasName : CanvasNames)
77       Если (UGeometryMaskCanvas* Canvas = Subsystem->GetNamedCanvas(Level, CanvasName))
79         Вызывает CanvasItems.Add(FGMECanvasItemViewModel::Create(Canvas))
83     Вызывает OnCanvasCreatedHandles.Emplace(Level, Subsystem->OnGeometryMaskCanvasCreated().AddSP(this, &FGMECanvasListViewModel::OnCanvasCreated))
84     Вызывает OnCanvasDestroyedHandles.Emplace(Level, Subsystem->OnGeometryMaskCanvasDestroyed().AddSP(this, &FGMECanvasListViewModel::OnCanvasDestroyed))
89 Возвращает NumCurrentCanvasItems != CanvasItems.Num()
```

<a id="sym-882403"></a>

## FGMECanvasListViewModel::OnPostWorldInit

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasListViewModel.cpp, строка 92 · function

```
void FGMECanvasListViewModel::OnPostWorldInit(UWorld * InWorld,const UWorld::InitializationValues InWorldValues)
```

AST · строки 92–113

```
94 Вызывает FGMEListViewModelBase::OnPostWorldInit(InWorld, InWorldValues)
98 Перебор — for (const TObjectKey<UWorld>& WorldKey : LoadedWorlds)
100   Если (UWorld* World = WorldKey.ResolveObjectPtr())
102     Если (UGeometryMaskWorldSubsystem* Subsystem = World->GetSubsystem<UGeometryMaskWorldSubsystem>())
104       Перебор — for (const ULevel* Level : World->GetLevels())
106         Вызывает OnCanvasCreatedHandles.Emplace(Level, Subsystem->OnGeometryMaskCanvasCreated().AddSP(this, &FGMECanvasListViewModel::OnCanvasCreated))
107         Вызывает OnCanvasDestroyedHandles.Emplace(Level, Subsystem->OnGeometryMaskCanvasDestroyed().AddSP(this, &FGMECanvasListViewModel::OnCanvasDestroyed))
```

<a id="sym-882404"></a>

## FGMECanvasListViewModel::OnPreWorldDestroyed

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasListViewModel.cpp, строка 115 · function

```
void FGMECanvasListViewModel::OnPreWorldDestroyed(UWorld * InWorld)
```

AST · строки 115–140

```
117 Вызывает FGMEListViewModelBase::OnPreWorldDestroyed(InWorld)
119 Перебор — for (const TObjectKey<UWorld>& WorldKey : LoadedWorlds)
121   Если (UWorld* World = WorldKey.ResolveObjectPtr())
123     Если (UGeometryMaskWorldSubsystem* Subsystem = World->GetSubsystem<UGeometryMaskWorldSubsystem>())
125       Перебор — for (const ULevel* Level : World->GetLevels())
127         Если (FDelegateHandle* DelegateHandle = OnCanvasCreatedHandles.Find(Level))
129           Вызывает Subsystem->OnGeometryMaskCanvasCreated().Remove(*DelegateHandle)
132         Если (FDelegateHandle* DelegateHandle = OnCanvasDestroyedHandles.Find(Level))
134           Вызывает Subsystem->OnGeometryMaskCanvasDestroyed().Remove(*DelegateHandle)
```

<a id="sym-882405"></a>

## FGMECanvasListViewModel::OnCanvasCreated

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasListViewModel.cpp, строка 142 · function

```
void FGMECanvasListViewModel::OnCanvasCreated(const UGeometryMaskCanvas * InGeometryMaskCanvas)
```

AST · строки 142–156

```
145 Если (CanvasItems.ContainsByPredicate([CanvasName = InGeometryMaskCanvas->GetCanvasName()](const TSharedPtr<FGMECanvasItemViewModel>& InItemViewModel) { return InItemViewModel->GetCanvasName() == CanvasName; }))
150   Завершает вызов без значения
153 Вызывает CanvasItems.Add(FGMECanvasItemViewModel::Create(InGeometryMaskCanvas))
155 Вызывает OnChanged().Broadcast()
```

<a id="sym-882406"></a>

## FGMECanvasListViewModel::OnCanvasCreated::__anon91987eae0102

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasListViewModel.cpp, строка 146 · function

```
FGMECanvasListViewModel::OnCanvasCreated::__anon91987eae0102(const TSharedPtr<FGMECanvasItemViewModel>& InItemViewModel)
```

Лямбда AST · строки 146–148

```
145 Захват лямбды — [CanvasName = InGeometryMaskCanvas->GetCanvasName()]
147 Возвращает InItemViewModel->GetCanvasName() == CanvasName
```

<a id="sym-882407"></a>

## FGMECanvasListViewModel::OnCanvasDestroyed

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasListViewModel.cpp, строка 158 · function

```
void FGMECanvasListViewModel::OnCanvasDestroyed(const FGeometryMaskCanvasId & InGeometryMaskCanvasId)
```

AST · строки 158–166

```
160 Вызывает CanvasItems.RemoveAll([&InGeometryMaskCanvasId](const TSharedPtr<FGMECanvasItemViewModel>& InItem) { return InItem->GetCanvasId() == InGeometryMaskCanvasId; })
165 Вызывает OnChanged().Broadcast()
```

<a id="sym-882408"></a>

## FGMECanvasListViewModel::OnCanvasDestroyed::__anon91987eae0202

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasListViewModel.cpp, строка 161 · function

```
FGMECanvasListViewModel::OnCanvasDestroyed::__anon91987eae0202(const TSharedPtr<FGMECanvasItemViewModel>& InItem)
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — [&InGeometryMaskCanvasId]
162 Возвращает InItem->GetCanvasId() == InGeometryMaskCanvasId
```

<a id="sym-882409"></a>

## FGMECanvasListViewModel::GetChildren

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasListViewModel.cpp, строка 168 · function

```
bool FGMECanvasListViewModel::GetChildren(TArray<TSharedPtr<IGMETreeNodeViewModel>> & OutChildren)
```

AST · строки 168–173

```
170 Объявляет — const TArray<TSharedPtr<FGMECanvasItemViewModel>> Children = CanvasItems;
171 Вызывает OutChildren.Append(Children)
172 Возвращает Children.Num() > 0
```

<a id="sym-882410"></a>

## FGMECanvasListViewModel::FPrivateToken::FPrivateToken

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasListViewModel.h, строка 21 · prototype

```
FGMECanvasListViewModel::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-882411"></a>

## FGMECanvasListViewModel::Create

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasListViewModel.h, строка 24 · prototype

```
TSharedRef<FGMECanvasListViewModel> FGMECanvasListViewModel::Create()
```

[Разбор связанной реализации](symbols-0883.md#sym-882400)

<a id="sym-882412"></a>

## FGMECanvasListViewModel::FGMECanvasListViewModel

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasListViewModel.h, строка 26 · function

```
FGMECanvasListViewModel::FGMECanvasListViewModel(FPrivateToken)
```

AST · строки 26–27

```
27 Инициализирует — : Super(Super::FPrivateToken{})
27 Пустое тело функции.
```

<a id="sym-882413"></a>

## FGMECanvasListViewModel::GetChildren

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasListViewModel.h, строка 31 · prototype

```
bool FGMECanvasListViewModel::GetChildren(TArray<TSharedPtr<IGMETreeNodeViewModel>> & OutChildren)
```

[Разбор связанной реализации](symbols-0883.md#sym-882409)

Комментарий исходника

```
~Begin IGMETreeNodeViewModel
```

<a id="sym-882414"></a>

## FGMECanvasListViewModel::RefreshItems

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasListViewModel.h, строка 35 · prototype

```
bool FGMECanvasListViewModel::RefreshItems()
```

[Разбор связанной реализации](symbols-0883.md#sym-882402)

<a id="sym-882415"></a>

## FGMECanvasListViewModel::OnPostWorldInit

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasListViewModel.h, строка 37 · prototype

```
void FGMECanvasListViewModel::OnPostWorldInit(UWorld * InWorld,const UWorld::InitializationValues InWorldValues)
```

[Разбор связанной реализации](symbols-0883.md#sym-882403)

<a id="sym-882416"></a>

## FGMECanvasListViewModel::OnPreWorldDestroyed

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasListViewModel.h, строка 38 · prototype

```
void FGMECanvasListViewModel::OnPreWorldDestroyed(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0883.md#sym-882404)

<a id="sym-882417"></a>

## FGMECanvasListViewModel::OnCanvasCreated

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasListViewModel.h, строка 40 · prototype

```
void FGMECanvasListViewModel::OnCanvasCreated(const UGeometryMaskCanvas * InGeometryMaskCanvas)
```

[Разбор связанной реализации](symbols-0883.md#sym-882405)

<a id="sym-882418"></a>

## FGMECanvasListViewModel::OnCanvasDestroyed

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMECanvasListViewModel.h, строка 41 · prototype

```
void FGMECanvasListViewModel::OnCanvasDestroyed(const FGeometryMaskCanvasId & InGeometryMaskCanvasId)
```

[Разбор связанной реализации](symbols-0883.md#sym-882407)

<a id="sym-882419"></a>

## FGMETickableViewModelBase::FGMETickableViewModelBase

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMEViewModelShared.cpp, строка 7 · function

```
FGMETickableViewModelBase::FGMETickableViewModelBase()
```

AST · строки 7–10

```
9 Записывает в UpdateCheckHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FGMETickableViewModelBase::Tick), UpdateCheckInterval)
```

<a id="sym-882420"></a>

## FGMETickableViewModelBase::~FGMETickableViewModelBase

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMEViewModelShared.cpp, строка 12 · function

```
FGMETickableViewModelBase::~FGMETickableViewModelBase()
```

Передаёт управление FTSTicker::RemoveTicker с аргументами UpdateCheckHandle. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает FTSTicker::RemoveTicker(UpdateCheckHandle)
```

<a id="sym-882421"></a>

## FGMEListViewModelBase::FGMEListViewModelBase

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMEViewModelShared.cpp, строка 17 · function

```
FGMEListViewModelBase::FGMEListViewModelBase(FPrivateToken)
```

AST · строки 17–21

```
19 Записывает в OnPostWorldInitDelegateHandle значение FWorldDelegates::OnPostWorldInitialization.AddRaw(this, &FGMEListViewModelBase::OnPostWorldInit)
20 Записывает в OnPreWorldDestroyedDelegateHandle значение FWorldDelegates::OnPreWorldFinishDestroy.AddRaw(this, &FGMEListViewModelBase::OnPreWorldDestroyed)
```

<a id="sym-882422"></a>

## FGMEListViewModelBase::~FGMEListViewModelBase

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMEViewModelShared.cpp, строка 23 · function

```
FGMEListViewModelBase::~FGMEListViewModelBase()
```

AST · строки 23–27

```
25 Вызывает FWorldDelegates::OnPostWorldInitialization.Remove(OnPostWorldInitDelegateHandle)
26 Вызывает FWorldDelegates::OnPreWorldFinishDestroy.Remove(OnPreWorldDestroyedDelegateHandle)
```

<a id="sym-882423"></a>

## FGMEListViewModelBase::Initialize

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMEViewModelShared.cpp, строка 29 · function

```
void FGMEListViewModelBase::Initialize()
```

AST · строки 29–40

```
31 Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
33   Если (UWorld* World = WorldContext.World())
35     Вызывает LoadedWorlds.Emplace(World)
39 Вызывает RefreshItems()
```

<a id="sym-882424"></a>

## FGMEListViewModelBase::Tick

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMEViewModelShared.cpp, строка 42 · function

```
bool FGMEListViewModelBase::Tick(const float InDeltaSeconds)
```

AST · строки 42–50

```
44 Если (RefreshItems())
46   Вызывает OnChanged().Broadcast()
49 Возвращает true
```

<a id="sym-882425"></a>

## FGMEListViewModelBase::OnPostWorldInit

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMEViewModelShared.cpp, строка 52 · function

```
void FGMEListViewModelBase::OnPostWorldInit(UWorld * InWorld,const UWorld::InitializationValues InWorldValues)
```

AST · строки 52–58

```
54 Если (LoadedWorlds.AddUnique(InWorld) == LoadedWorlds.Num() - 1)
56   Вызывает RefreshItems()
```

<a id="sym-882426"></a>

## FGMEListViewModelBase::OnPreWorldDestroyed

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMEViewModelShared.cpp, строка 60 · function

```
void FGMEListViewModelBase::OnPreWorldDestroyed(UWorld * InWorld)
```

AST · строки 60–66

```
62 Если (LoadedWorlds.Remove(InWorld) > 0)
64   Вызывает RefreshItems()
```

<a id="sym-882427"></a>

## IGMETreeNodeViewModel::~IGMETreeNodeViewModel

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMEViewModelShared.h, строка 15 · prototype

```
IGMETreeNodeViewModel::~IGMETreeNodeViewModel()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-882428"></a>

## IGMETreeNodeViewModel::GetChildren

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMEViewModelShared.h, строка 19 · prototype

```
bool IGMETreeNodeViewModel::GetChildren(TArray<TSharedPtr<IGMETreeNodeViewModel>> & OutChildren)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-882429"></a>

## FGMETickableViewModelBase::FGMETickableViewModelBase

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMEViewModelShared.h, строка 26 · prototype

```
FGMETickableViewModelBase::FGMETickableViewModelBase()
```

[Разбор связанной реализации](symbols-0883.md#sym-882419)

<a id="sym-882430"></a>

## FGMETickableViewModelBase::~FGMETickableViewModelBase

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMEViewModelShared.h, строка 27 · prototype

```
FGMETickableViewModelBase::~FGMETickableViewModelBase()
```

[Разбор связанной реализации](symbols-0883.md#sym-882420)

<a id="sym-882431"></a>

## FGMETickableViewModelBase::Tick

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMEViewModelShared.h, строка 30 · function

```
bool FGMETickableViewModelBase::Tick(const float InDeltaSeconds)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-882432"></a>

## FGMEListViewModelBase::FPrivateToken::FPrivateToken

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMEViewModelShared.h, строка 43 · prototype

```
FGMEListViewModelBase::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-882433"></a>

## FGMEListViewModelBase::FGMEListViewModelBase

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMEViewModelShared.h, строка 46 · prototype

```
FGMEListViewModelBase::FGMEListViewModelBase(FPrivateToken)
```

[Разбор связанной реализации](symbols-0883.md#sym-882421)

<a id="sym-882434"></a>

## FGMEListViewModelBase::OnChanged

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMEViewModelShared.h, строка 53 · function

```
FOnChanged & FGMEListViewModelBase::OnChanged()
```

Границы Ctags · строки 53–53

```
53 Возвращает OnChangedDelegate
```

<a id="sym-882435"></a>

## FGMEListViewModelBase::Initialize

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMEViewModelShared.h, строка 56 · prototype

```
void FGMEListViewModelBase::Initialize()
```

[Разбор связанной реализации](symbols-0883.md#sym-882423)

<a id="sym-882436"></a>

## FGMEListViewModelBase::RefreshItems

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMEViewModelShared.h, строка 57 · prototype

```
bool FGMEListViewModelBase::RefreshItems()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-882437"></a>

## FGMEListViewModelBase::Tick

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMEViewModelShared.h, строка 59 · prototype

```
bool FGMEListViewModelBase::Tick(const float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0883.md#sym-882424)

<a id="sym-882438"></a>

## FGMEListViewModelBase::OnPostWorldInit

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMEViewModelShared.h, строка 61 · prototype

```
void FGMEListViewModelBase::OnPostWorldInit(UWorld * InWorld,const UWorld::InitializationValues InWorldValues)
```

[Разбор связанной реализации](symbols-0883.md#sym-882425)

<a id="sym-882439"></a>

## FGMEListViewModelBase::OnPreWorldDestroyed

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/ViewModels/GMEViewModelShared.h, строка 62 · prototype

```
void FGMEListViewModelBase::OnPreWorldDestroyed(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0883.md#sym-882426)

<a id="sym-882440"></a>

## SGMECanvasItem::Construct

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGMECanvasItem.cpp, строка 12 · function

```
void SGMECanvasItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedRef<FGMECanvasItemViewModel> & InViewModel)
```

AST · строки 12–29

```
17 Записывает в ViewModel значение InViewModel
19 Записывает в ImageWidget значение SNew(SGeometryMaskCanvasPreview) .Invert(true) .SolidBackground(true) .CanvasId(ViewModel->GetCanvasId()) .Opacity(1.0f)
25 Вызывает SGMEImageItem::Construct( SGMEImageItem::FArguments() .Label(this, &SGMECanvasItem::GetLabel) , InOwnerTableView)
```

<a id="sym-882441"></a>

## SGMECanvasItem::GetLabel

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGMECanvasItem.cpp, строка 31 · function

```
FText SGMECanvasItem::GetLabel() const
```

AST · строки 31–39

```
33 Если (ViewModel.IsValid())
35   Возвращает ViewModel->GetCanvasInfo()
38 Возвращает FText::GetEmpty()
```

<a id="sym-882442"></a>

## SGMECanvasItem::GetAspectRatio

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGMECanvasItem.cpp, строка 41 · function

```
FOptionalSize SGMECanvasItem::GetAspectRatio()
```

AST · строки 41–50

```
43 Объявляет — float AspectRatio = 16.0f / 9.0f;
44 Если (const UTexture* CanvasTexture = ViewModel->GetCanvasTexture())
46   Записывает в AspectRatio значение CanvasTexture->GetSurfaceWidth() / CanvasTexture->GetSurfaceHeight()
49 Возвращает AspectRatio
```

<a id="sym-882443"></a>

## SGMECanvasItem::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGMECanvasItem.h, строка 17 · function

```
SGMECanvasItem::SLATE_BEGIN_ARGS(SGMECanvasItem)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-882444"></a>

## SGMECanvasItem::SLATE_END_ARGS

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGMECanvasItem.h, строка 18 · prototype

```
SGMECanvasItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-882445"></a>

## SGMECanvasItem::GetLabel

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGMECanvasItem.h, строка 24 · prototype

```
FText SGMECanvasItem::GetLabel() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882441)

<a id="sym-882446"></a>

## SGMECanvasItem::GetAspectRatio

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGMECanvasItem.h, строка 25 · prototype

```
FOptionalSize SGMECanvasItem::GetAspectRatio()
```

[Разбор связанной реализации](symbols-0883.md#sym-882442)

<a id="sym-882447"></a>

## SGMECanvasList::~SGMECanvasList

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGMECanvasList.cpp, строка 14 · function

```
SGMECanvasList::~SGMECanvasList()
```

AST · строки 14–20

```
16 Если (ViewModel.IsValid())
18   Вызывает ViewModel->OnChanged().RemoveAll(this)
```

<a id="sym-882448"></a>

## SGMECanvasList::Construct

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGMECanvasList.cpp, строка 22 · function

```
void SGMECanvasList::Construct(const FArguments & InArgs,TSharedRef<FGMECanvasListViewModel> InViewModel)
```

AST · строки 22–83

```
24 Объявляет — constexpr float Padding = 2.0f;
26 Записывает в ViewModel значение InViewModel
27 Вызывает ViewModel->OnChanged().AddLambda( [this]() { Refresh(); })
33 Вызывает SAssignNew(CanvasListWidget, SListView<TSharedPtr<IGMETreeNodeViewModel>>) .ListItemsSource(&CanvasItems) .OnGenerateRow(this, &SGMECanvasList::OnGenerateRow) .ScrollbarVisibility(EVisibility::Visible) .SelectionMode(ESelectionMode::None)
39 Вызывает Refresh()
41 Объявляет — TWeakPtr<SGMECanvasList> ThisWeak = SharedThis(this);
43 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("EditorViewportToolBar.Background")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(Padding) [ SNew(STextBlock) .Text(LOCTEXT("TotalCount", "Total:")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(Padding) [ SNew(STextBlock) .Text_Lambda([ThisWeak]() { if (ThisWeak.IsValid()) { return FText::AsNumber(ThisWeak.Pin()->CanvasItems.Num()); } return FText::AsNumber(0); }) ] ] ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(1, 1, 1, Padding) [ CanvasListWidget.ToSharedRef() ] ]
```

<a id="sym-882449"></a>

## SGMECanvasList::Construct::__anonbf62d20d0102

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGMECanvasList.cpp, строка 29 · function

```
SGMECanvasList::Construct::__anonbf62d20d0102()
```

Лямбда AST · строки 29–31

```
28 Захват лямбды — [this]
30 Вызывает Refresh()
```

<a id="sym-882450"></a>

## SGMECanvasList::Construct::__anonbf62d20d0202

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGMECanvasList.cpp, строка 66 · function

```
SGMECanvasList::Construct::__anonbf62d20d0202()
```

Лямбда AST · строки 66–72

```
65 Захват лямбды — [ThisWeak]
67 Если (ThisWeak.IsValid())
69   Возвращает FText::AsNumber(ThisWeak.Pin()->CanvasItems.Num())
71 Возвращает FText::AsNumber(0)
```

<a id="sym-882451"></a>

## SGMECanvasList::OnGenerateRow

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGMECanvasList.cpp, строка 85 · function

```
TSharedRef<ITableRow> SGMECanvasList::OnGenerateRow(TSharedPtr<IGMETreeNodeViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 85–92

```
89 Вызывает check(InViewModel.IsValid())
91 Возвращает SNew(SGMECanvasItem, InOwnerTable, StaticCastSharedPtr<FGMECanvasItemViewModel>(InViewModel).ToSharedRef())
```

<a id="sym-882452"></a>

## SGMECanvasList::Refresh

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGMECanvasList.cpp, строка 94 · function

```
void SGMECanvasList::Refresh()
```

AST · строки 94–100

```
96 Вызывает CanvasItems.Reset()
97 Вызывает ViewModel->GetChildren(CanvasItems)
99 Вызывает CanvasListWidget->RequestListRefresh()
```

<a id="sym-882453"></a>

## SGMECanvasList::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGMECanvasList.h, строка 17 · function

```
SGMECanvasList::SLATE_BEGIN_ARGS(SGMECanvasList)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-882454"></a>

## SGMECanvasList::~SGMECanvasList

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGMECanvasList.h, строка 21 · prototype

```
SLATE_END_ARGS () SGMECanvasList::~SGMECanvasList()
```

Реализация для этой записи пока не установлена.

<a id="sym-882455"></a>

## SGMECanvasList::Construct

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGMECanvasList.h, строка 24 · prototype

```
void SGMECanvasList::Construct(const FArguments & InArgs,TSharedRef<FGMECanvasListViewModel> InViewModel)
```

[Разбор связанной реализации](symbols-0883.md#sym-882448)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-882456"></a>

## SGMECanvasList::OnGenerateRow

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGMECanvasList.h, строка 27 · prototype

```
TSharedRef<ITableRow> SGMECanvasList::OnGenerateRow(TSharedPtr<IGMETreeNodeViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0883.md#sym-882451)

<a id="sym-882457"></a>

## SGMECanvasList::Refresh

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGMECanvasList.h, строка 29 · prototype

```
void SGMECanvasList::Refresh()
```

[Разбор связанной реализации](symbols-0883.md#sym-882452)

<a id="sym-882458"></a>

## SGMEImageItem::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGMEImageItem.h, строка 26 · function

```
SGMEImageItem::SLATE_BEGIN_ARGS(SGMEImageItem)
```

AST · строки 26–27

```
27 Пустое тело функции.
```

<a id="sym-882459"></a>

## SGMEImageItem::SLATE_ATTRIBUTE

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGMEImageItem.h, строка 28 · function

```
SGMEImageItem::SLATE_ATTRIBUTE(FText,Label)
```

Границы Ctags · строки 28–75

```
34 Объявляет — constexpr float Padding = 2.0f;
36 Объявляет — TAttribute<FOptionalSize> AspectRatioBinding;
37 Вызывает AspectRatioBinding.Bind(TAttribute<FOptionalSize>::FGetter::CreateSP(this, &SGMEImageItem::GetAspectRatio))
39 Объявляет — TAttribute<FOptionalSize> HeightBinding;
40 Вызывает HeightBinding.Bind(TAttribute<FOptionalSize>::FGetter::CreateSP(this, &SGMEImageItem::GetHeight))
42 Объявляет — FTableRowArgs Args = FTableRowArgs() .Padding(Padding) .ShowSelection(false) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) [ SAssignNew(ImageContainerWidget, SBox) .HeightOverride(HeightBinding) .MinAspectRatio(AspectRatioBinding) .MaxAspectRatio(AspectRatioBinding) [ ImageWidget.ToSharedRef() ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(1, 1, 1, Padding) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Mono", 9)) .Text(InArgs._Label) ] ] ];
74 Вызывает STableRow<TSharedPtr<InViewModelType>>::Construct(Args, InOwnerTableView)
```

<a id="sym-882460"></a>

## SGMEImageItem::GetAspectRatio

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGMEImageItem.h, строка 78 · prototype

```
FOptionalSize SGMEImageItem::GetAspectRatio()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-882461"></a>

## SGMEImageItem::GetHeight

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGMEImageItem.h, строка 81 · function

```
FOptionalSize SGMEImageItem::GetHeight()
```

AST · строки 81–92

```
83 Если (ImageContainerWidget.IsValid())
85   Объявляет — const FGeometry& WidgetGeometry = ImageContainerWidget->GetCachedGeometry();
86   Объявляет — const float AspectRatio = 1.0f / GetAspectRatio().Get();
87   Объявляет — const float Height = static_cast<int32>(WidgetGeometry.GetLocalSize().X) * AspectRatio;
88   Возвращает Height
91 Возвращает {}
```

<a id="sym-882462"></a>

## SGeometryMaskCanvasPreview::SGeometryMaskCanvasPreview

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGeometryMaskCanvasPreview.cpp, строка 37 · function

```
SGeometryMaskCanvasPreview::SGeometryMaskCanvasPreview()
```

AST · строки 37–41

```
38 Инициализирует — : PreviewMaterialPath(UE::GeometryMaskEditor::Private::PreviewMaterialPath) , DefaultTexturePath(UE::GeometryMaskEditor::Private::DefaultTexturePath)
40 Пустое тело функции.
```

<a id="sym-882463"></a>

## SGeometryMaskCanvasPreview::~SGeometryMaskCanvasPreview

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGeometryMaskCanvasPreview.cpp, строка 43 · function

```
SGeometryMaskCanvasPreview::~SGeometryMaskCanvasPreview()
```

AST · строки 43–49

```
45 Вызывает FEditorSupportDelegates::PrepareToCleanseEditorObject.RemoveAll(this)
47 Вызывает FWorldDelegates::OnWorldCleanup.Remove(OnWorldCleanupDelegateHandle)
48 Вызывает OnWorldCleanupDelegateHandle.Reset()
```

<a id="sym-882464"></a>

## SGeometryMaskCanvasPreview::Construct

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGeometryMaskCanvasPreview.cpp, строка 51 · function

```
void SGeometryMaskCanvasPreview::Construct(const FArguments & InArgs)
```

AST · строки 51–113

```
53 Записывает в OnWorldCleanupDelegateHandle значение FWorldDelegates::OnWorldCleanup.AddSP(this, &SGeometryMaskCanvasPreview::OnWorldCleanup)
55 Записывает в CanvasId значение InArgs._CanvasId
56 Записывает в bShowPaddingFrame значение InArgs._PaddingFrameVisibility
57 Записывает в Invert значение InArgs._Invert
58 Записывает в HasSolidBackground значение InArgs._SolidBackground
59 Записывает в OpacityMultiplier значение InArgs._Opacity
60 Записывает в AspectRatio значение 1920.0f / 1080.0f
64 Если (UMaterialInterface* PreviewMaterial = Cast<UMaterialInterface>(PreviewMaterialPath.TryLoad()))
66   Записывает в PreviewMID значение UMaterialInstanceDynamic::Create(PreviewMaterial, GetTransientPackage())
67   Вызывает PreviewMID->SetScalarParameterValue(UE::GeometryMaskEditor::Private::OpacityParameterName, OpacityMultiplier.Get(1.0f))
68   Записывает в PreviewBrush значение MakeShared<FSlateMaterialBrush>(*PreviewMID, FVector2D(1920.f, 1080.f))
70 Иначе
72   Вызывает UE_LOGF(LogGeometryMaskEditor, Warning, "PreviewMaterial could not be loaded from path: '%ls'", *PreviewMaterialPath.ToString())
78 Записывает в DefaultTexture значение Cast<UTextureRenderTarget2DArray>(DefaultTexturePath.TryLoad())
79 Если (!DefaultTexture)
81   Вызывает UE_LOGF(LogGeometryMaskEditor, Warning, "DefaultTexture could not be loaded from path: '%ls'", *DefaultTexturePath.ToString())
85 Вызывает UpdateBrush(nullptr)
86 Вызывает TryResolveCanvas()
88 Операция — ChildSlot [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFill) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Visibility_Lambda([this]() { return GetSolidBackground() ? EVisibility::Visible : EVisibility::Hidden; }) .Image(FAppStyle::GetBrush("WhiteTexture")) ] + SOverlay::Slot() [ SNew(SImage) .Image(PreviewBrush.IsValid() ? PreviewBrush.Get() : FAppStyle::GetBrush("WhiteTexture")) ] ] ]
```

<a id="sym-882465"></a>

## SGeometryMaskCanvasPreview::Construct::__anon519095520102

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGeometryMaskCanvasPreview.cpp, строка 98 · function

```
SGeometryMaskCanvasPreview::Construct::__anon519095520102()
```

Лямбда AST · строки 98–102

```
97 Захват лямбды — [this]
99 Возвращает GetSolidBackground() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-882466"></a>

## SGeometryMaskCanvasPreview::Tick

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGeometryMaskCanvasPreview.cpp, строка 115 · function

```
void SGeometryMaskCanvasPreview::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 115–119

```
117 Вызывает SCompoundWidget::Tick(InAllottedGeometry, InCurrentTime, InDeltaTime)
118 Вызывает UpdateBrush(CanvasWeak.Get())
```

<a id="sym-882467"></a>

## SGeometryMaskCanvasPreview::GetCanvasId

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGeometryMaskCanvasPreview.cpp, строка 121 · function

```
const FGeometryMaskCanvasId & SGeometryMaskCanvasPreview::GetCanvasId() const
```

Возвращает результат CanvasId.Get с аргументами FGeometryMaskCanvasId::None. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 121–124

```
123 Возвращает CanvasId.Get(FGeometryMaskCanvasId::None)
```

<a id="sym-882468"></a>

## SGeometryMaskCanvasPreview::SetCanvasId

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGeometryMaskCanvasPreview.cpp, строка 126 · function

```
void SGeometryMaskCanvasPreview::SetCanvasId(const FGeometryMaskCanvasId & InCanvasId)
```

AST · строки 126–133

```
128 Если (GetCanvasId() != InCanvasId)
130   Вызывает CanvasId.Set(InCanvasId)
131   Вызывает TryResolveCanvas()
```

<a id="sym-882469"></a>

## SGeometryMaskCanvasPreview::GetCanvasName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGeometryMaskCanvasPreview.cpp, строка 135 · function

```
const FName SGeometryMaskCanvasPreview::GetCanvasName() const
```

AST · строки 135–138

```
137 Возвращает GetCanvasId().Name
```

<a id="sym-882470"></a>

## SGeometryMaskCanvasPreview::GetColorChannel

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGeometryMaskCanvasPreview.cpp, строка 140 · function

```
const EGeometryMaskColorChannel SGeometryMaskCanvasPreview::GetColorChannel(const bool bOnlyValid) const
```

AST · строки 140–143

```
142 Возвращает EGeometryMaskColorChannel::Red
```

<a id="sym-882471"></a>

## SGeometryMaskCanvasPreview::SetColorChannel

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGeometryMaskCanvasPreview.cpp, строка 145 · function

```
void SGeometryMaskCanvasPreview::SetColorChannel(const EGeometryMaskColorChannel InColorChannel)
```

AST · строки 145–147

```
146 Пустое тело функции.
```

<a id="sym-882472"></a>

## SGeometryMaskCanvasPreview::IsPaddingFrameVisible

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGeometryMaskCanvasPreview.cpp, строка 149 · function

```
const bool SGeometryMaskCanvasPreview::IsPaddingFrameVisible() const
```

Возвращает результат bShowPaddingFrame.Get с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает bShowPaddingFrame.Get(true)
```

<a id="sym-882473"></a>

## SGeometryMaskCanvasPreview::SetPaddingFrameVisiblity

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGeometryMaskCanvasPreview.cpp, строка 154 · function

```
void SGeometryMaskCanvasPreview::SetPaddingFrameVisiblity(const bool bInInverted)
```

Передаёт управление bShowPaddingFrame.Set с аргументами bInInverted. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает bShowPaddingFrame.Set(bInInverted)
```

<a id="sym-882474"></a>

## SGeometryMaskCanvasPreview::IsInverted

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGeometryMaskCanvasPreview.cpp, строка 159 · function

```
const bool SGeometryMaskCanvasPreview::IsInverted() const
```

Возвращает результат Invert.Get с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает Invert.Get(false)
```

<a id="sym-882475"></a>

## SGeometryMaskCanvasPreview::SetInvert

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGeometryMaskCanvasPreview.cpp, строка 164 · function

```
void SGeometryMaskCanvasPreview::SetInvert(const bool bInInverted)
```

Передаёт управление Invert.Set с аргументами bInInverted. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает Invert.Set(bInInverted)
```

<a id="sym-882476"></a>

## SGeometryMaskCanvasPreview::GetSolidBackground

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGeometryMaskCanvasPreview.cpp, строка 169 · function

```
const bool SGeometryMaskCanvasPreview::GetSolidBackground() const
```

Возвращает результат HasSolidBackground.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает HasSolidBackground.Get()
```

<a id="sym-882477"></a>

## SGeometryMaskCanvasPreview::SetSolidBackground

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGeometryMaskCanvasPreview.cpp, строка 174 · function

```
void SGeometryMaskCanvasPreview::SetSolidBackground(const bool bInHasSolidBackground)
```

Передаёт управление HasSolidBackground.Set с аргументами bInHasSolidBackground. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает HasSolidBackground.Set(bInHasSolidBackground)
```

<a id="sym-882478"></a>

## SGeometryMaskCanvasPreview::GetOpacity

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGeometryMaskCanvasPreview.cpp, строка 179 · function

```
const float SGeometryMaskCanvasPreview::GetOpacity() const
```

Возвращает результат OpacityMultiplier.Get с аргументами 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает OpacityMultiplier.Get(1.0f)
```

<a id="sym-882479"></a>

## SGeometryMaskCanvasPreview::SetOpacity

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGeometryMaskCanvasPreview.cpp, строка 184 · function

```
void SGeometryMaskCanvasPreview::SetOpacity(const float InValue)
```

AST · строки 184–192

```
186 Вызывает OpacityMultiplier.Set(InValue)
188 Если (PreviewMID)
190   Вызывает PreviewMID->SetScalarParameterValue(UE::GeometryMaskEditor::Private::OpacityParameterName, InValue)
```

<a id="sym-882480"></a>

## SGeometryMaskCanvasPreview::GetCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGeometryMaskCanvasPreview.cpp, строка 194 · function

```
UGeometryMaskCanvas * SGeometryMaskCanvasPreview::GetCanvas() const
```

Возвращает результат CanvasWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает CanvasWeak.Get()
```

<a id="sym-882481"></a>

## SGeometryMaskCanvasPreview::GetAspectRatio

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGeometryMaskCanvasPreview.cpp, строка 199 · function

```
FOptionalSize SGeometryMaskCanvasPreview::GetAspectRatio()
```

AST · строки 199–217

```
201 Объявляет — float Width = 1920.0f;
202 Объявляет — float Height = 1080.0f;
204 Если (PreviewBrush.IsValid())
206   Записывает в Width значение PreviewBrush->ImageSize.X
207   Записывает в Height значение PreviewBrush->ImageSize.Y
210 Если (AspectRatio.IsSet())
212   Возвращает AspectRatio.Get()
215 Вызывает AspectRatio.Set(Width / Height)
216 Возвращает AspectRatio.Get()
```

<a id="sym-882482"></a>

## SGeometryMaskCanvasPreview::AddReferencedObjects

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGeometryMaskCanvasPreview.cpp, строка 219 · function

```
void SGeometryMaskCanvasPreview::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 219–223

```
221 Вызывает InCollector.AddReferencedObject(PreviewMID)
222 Вызывает InCollector.AddReferencedObject(DefaultTexture)
```

<a id="sym-882483"></a>

## SGeometryMaskCanvasPreview::GetReferencerName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGeometryMaskCanvasPreview.cpp, строка 225 · function

```
FString SGeometryMaskCanvasPreview::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SGeometryMaskCanvasPreview". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает TEXT("SGeometryMaskCanvasPreview")
```

<a id="sym-882484"></a>

## SGeometryMaskCanvasPreview::TryResolveCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGeometryMaskCanvasPreview.cpp, строка 230 · function

```
bool SGeometryMaskCanvasPreview::TryResolveCanvas()
```

AST · строки 230–251

```
232 Если (!CanvasId.IsSet())
234   Возвращает false
237 Если (ULevel* CanvasLevel = CanvasId.Get().Level.ResolveObjectPtr())
239   Если (CanvasLevel->OwningWorld)
241     Если (UGeometryMaskWorldSubsystem* Subsystem = CanvasLevel->OwningWorld->GetSubsystem<UGeometryMaskWorldSubsystem>())
243       Объявляет — UGeometryMaskCanvas* Canvas = Subsystem->GetNamedCanvas(CanvasLevel, GetCanvasName());
244       Записывает в CanvasWeak значение Canvas
245       Вызывает UpdateBrush(Canvas)
250 Возвращает CanvasWeak != nullptr
```

<a id="sym-882485"></a>

## SGeometryMaskCanvasPreview::UpdateBrush

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGeometryMaskCanvasPreview.cpp, строка 253 · function

```
void SGeometryMaskCanvasPreview::UpdateBrush(const UGeometryMaskCanvas * InCanvas)
```

AST · строки 253–306

```
255 Объявляет — UTextureRenderTarget2DArray* Texture = DefaultTexture;
256 Объявляет — FLinearColor MaskIndices = FLinearColor(-1, -1, -1, -1);
258 Объявляет — const bool bHasValidMID = PreviewMID != nullptr;
261 Если (InCanvas)
263   Если (UTextureRenderTarget2DArray* CanvasTexture = InCanvas->GetRenderTarget())
265     Записывает в Texture значение CanvasTexture
266     Записывает в MaskIndices.R значение static_cast<float>(InCanvas->GetRenderTargetSliceIndex())
269   Объявляет — FVector4f Padding(ForceInitToZero);
270   Если (const UGeometryMaskCanvasResource* CanvasResource = InCanvas->GetResource())
272     Объявляет — FIntPoint ViewportPadding(CanvasResource->GetSharedViewportPadding());
273     Объявляет — FVector2f ViewportPaddingF = FVector2f(ViewportPadding) / CanvasResource->GetMaxViewportSize();
274     Записывает в Padding.X значение ViewportPaddingF.X
275     Записывает в Padding.Y значение ViewportPaddingF.Y
278   Если (bHasValidMID)
280     Объявляет — const int32 MaxFeatherRadius = FMath::Max(InCanvas->GetOuterFeatherRadius(), InCanvas->GetInnerFeatherRadius());
281     Объявляет — const FVector4f Feather(InCanvas->IsFeatherApplied() ? 1 : 0, InCanvas->GetOuterFeatherRadius(), InCanvas->GetInnerFeatherRadius(), MaxFeatherRadius);
282     Вызывает PreviewMID->SetVectorParameterValue(UE::GeometryMaskEditor::Private::FeatherParameterName, Feather)
283     Вызывает PreviewMID->SetVectorParameterValue(UE::GeometryMaskEditor::Private::PaddingParameterName, Padding)
287 Если (bHasValidMID)
289   Вызывает PreviewMID->SetTextureParameterValue(UE::GeometryMaskEditor::Private::MaskTexturesParameterName, Texture)
290   Вызывает PreviewMID->SetVectorParameterValue(UE::GeometryMaskEditor::Private::MaskIndicesParameterName, MaskIndices)
291   Вызывает PreviewMID->SetScalarParameterValue(UE::GeometryMaskEditor::Private::InvertParameterName, IsInverted() ? 1.0f : 0.0f)
294 Если (PreviewBrush.IsValid())
296   Объявляет — FVector2D ImageSize(1920.f, 1080.f);
297   Если (Texture)
299     Записывает в ImageSize.X значение Texture->GetSurfaceWidth()
300     Записывает в ImageSize.Y значение Texture->GetSurfaceHeight()
303   Записывает в PreviewBrush->ImageSize значение ImageSize
304   Вызывает AspectRatio.Set(ImageSize.X / ImageSize.Y)
```

<a id="sym-882486"></a>

## SGeometryMaskCanvasPreview::OnWorldCleanup

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Private/Widgets/SGeometryMaskCanvasPreview.cpp, строка 308 · function

```
void SGeometryMaskCanvasPreview::OnWorldCleanup(UWorld * InWorld,bool bInSessionEnded,bool bInCleanupResources)
```

AST · строки 308–315

```
310 Объявляет — const ULevel* const CanvasLevel = CanvasId.Get().Level.ResolveObjectPtr();
311 Если (!CanvasLevel || CanvasLevel->GetWorld() == InWorld || CanvasLevel->GetOuter() == InWorld)
313   Вызывает UpdateBrush(/*Canvas*/nullptr)
```

<a id="sym-882487"></a>

## SGeometryMaskCanvasPreview::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Public/Widgets/SGeometryMaskCanvasPreview.h, строка 20 · function

```
SGeometryMaskCanvasPreview::SLATE_BEGIN_ARGS(SGeometryMaskCanvasPreview)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-882488"></a>

## SGeometryMaskCanvasPreview::SLATE_ATTRIBUTE

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Public/Widgets/SGeometryMaskCanvasPreview.h, строка 21 · prototype

```
SGeometryMaskCanvasPreview::SLATE_ATTRIBUTE(FGeometryMaskCanvasId,CanvasId)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-882489"></a>

## SGeometryMaskCanvasPreview::Construct

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Public/Widgets/SGeometryMaskCanvasPreview.h, строка 33 · prototype

```
void SGeometryMaskCanvasPreview::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0883.md#sym-882464)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-882490"></a>

## SGeometryMaskCanvasPreview::Tick

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Public/Widgets/SGeometryMaskCanvasPreview.h, строка 35 · prototype

```
void SGeometryMaskCanvasPreview::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0883.md#sym-882466)

<a id="sym-882491"></a>

## SGeometryMaskCanvasPreview::GetCanvasId

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Public/Widgets/SGeometryMaskCanvasPreview.h, строка 38 · prototype

```
const FGeometryMaskCanvasId & SGeometryMaskCanvasPreview::GetCanvasId() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882467)

Комментарий исходника

```
Get the id of the currently referenced canvas.
```

<a id="sym-882492"></a>

## SGeometryMaskCanvasPreview::SetCanvasId

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Public/Widgets/SGeometryMaskCanvasPreview.h, строка 41 · prototype

```
void SGeometryMaskCanvasPreview::SetCanvasId(const FGeometryMaskCanvasId & InCanvasId)
```

[Разбор связанной реализации](symbols-0883.md#sym-882468)

Комментарий исходника

```
Sets the id of the currently referenced canvas, and resolves the canvas itself.
```

<a id="sym-882493"></a>

## SGeometryMaskCanvasPreview::GetCanvasName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Public/Widgets/SGeometryMaskCanvasPreview.h, строка 44 · prototype

```
const FName SGeometryMaskCanvasPreview::GetCanvasName() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882469)

Комментарий исходника

```
Get the name of the currently referenced canvas.
```

<a id="sym-882494"></a>

## SGeometryMaskCanvasPreview::GetColorChannel

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Public/Widgets/SGeometryMaskCanvasPreview.h, строка 47 · prototype

```
const EGeometryMaskColorChannel SGeometryMaskCanvasPreview::GetColorChannel(const bool bOnlyValid=true) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882470)

<a id="sym-882495"></a>

## SGeometryMaskCanvasPreview::SetColorChannel

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Public/Widgets/SGeometryMaskCanvasPreview.h, строка 50 · prototype

```
void SGeometryMaskCanvasPreview::SetColorChannel(const EGeometryMaskColorChannel InColorChannel)
```

[Разбор связанной реализации](symbols-0883.md#sym-882471)

<a id="sym-882496"></a>

## SGeometryMaskCanvasPreview::IsPaddingFrameVisible

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Public/Widgets/SGeometryMaskCanvasPreview.h, строка 52 · prototype

```
const bool SGeometryMaskCanvasPreview::IsPaddingFrameVisible() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882472)

<a id="sym-882497"></a>

## SGeometryMaskCanvasPreview::SetPaddingFrameVisiblity

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Public/Widgets/SGeometryMaskCanvasPreview.h, строка 54 · prototype

```
void SGeometryMaskCanvasPreview::SetPaddingFrameVisiblity(const bool bInIsVisible)
```

[Разбор связанной реализации](symbols-0883.md#sym-882473)

<a id="sym-882498"></a>

## SGeometryMaskCanvasPreview::IsInverted

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Public/Widgets/SGeometryMaskCanvasPreview.h, строка 57 · prototype

```
const bool SGeometryMaskCanvasPreview::IsInverted() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882474)

Комментарий исходника

```
Get whether to invert the display of the canvas.
```

<a id="sym-882499"></a>

## SGeometryMaskCanvasPreview::SetInvert

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Public/Widgets/SGeometryMaskCanvasPreview.h, строка 60 · prototype

```
void SGeometryMaskCanvasPreview::SetInvert(const bool bInInverted)
```

[Разбор связанной реализации](symbols-0883.md#sym-882475)

Комментарий исходника

```
Set whether to invert the display of the canvas.
```

<a id="sym-882500"></a>

## SGeometryMaskCanvasPreview::GetSolidBackground

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Public/Widgets/SGeometryMaskCanvasPreview.h, строка 63 · prototype

```
const bool SGeometryMaskCanvasPreview::GetSolidBackground() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882476)

Комментарий исходника

```
Get whether a solid background is used or not (vs. compositing with alpha on widgets below).
```

<a id="sym-882501"></a>

## SGeometryMaskCanvasPreview::SetSolidBackground

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Public/Widgets/SGeometryMaskCanvasPreview.h, строка 66 · prototype

```
void SGeometryMaskCanvasPreview::SetSolidBackground(const bool bInHasSolidBackground)
```

[Разбор связанной реализации](symbols-0883.md#sym-882477)

Комментарий исходника

```
Set whether a solid background is used or not (vs. compositing with alpha on widgets below).
```

<a id="sym-882502"></a>

## SGeometryMaskCanvasPreview::GetOpacity

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Public/Widgets/SGeometryMaskCanvasPreview.h, строка 69 · prototype

```
const float SGeometryMaskCanvasPreview::GetOpacity() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882478)

Комментарий исходника

```
Get the overall opacity multiplier value.
```

<a id="sym-882503"></a>

## SGeometryMaskCanvasPreview::SetOpacity

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Public/Widgets/SGeometryMaskCanvasPreview.h, строка 72 · prototype

```
void SGeometryMaskCanvasPreview::SetOpacity(const float InValue)
```

[Разбор связанной реализации](symbols-0883.md#sym-882479)

Комментарий исходника

```
Set the overall opacity multiplier value.
```

<a id="sym-882504"></a>

## SGeometryMaskCanvasPreview::GetCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Public/Widgets/SGeometryMaskCanvasPreview.h, строка 75 · prototype

```
UGeometryMaskCanvas * SGeometryMaskCanvasPreview::GetCanvas() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882480)

Комментарий исходника

```
Get the currently referenced canvas.
```

<a id="sym-882505"></a>

## SGeometryMaskCanvasPreview::GetAspectRatio

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Public/Widgets/SGeometryMaskCanvasPreview.h, строка 78 · prototype

```
FOptionalSize SGeometryMaskCanvasPreview::GetAspectRatio()
```

[Разбор связанной реализации](symbols-0883.md#sym-882481)

Комментарий исходника

```
Get the aspect ratio of the referenced canvas.
```

<a id="sym-882506"></a>

## SGeometryMaskCanvasPreview::AddReferencedObjects

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Public/Widgets/SGeometryMaskCanvasPreview.h, строка 81 · prototype

```
void SGeometryMaskCanvasPreview::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0883.md#sym-882482)

Комментарий исходника

```
~Begin FGCObject Interface
```

<a id="sym-882507"></a>

## SGeometryMaskCanvasPreview::GetReferencerName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Public/Widgets/SGeometryMaskCanvasPreview.h, строка 82 · prototype

```
FString SGeometryMaskCanvasPreview::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882483)

<a id="sym-882508"></a>

## SGeometryMaskCanvasPreview::TryResolveCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Public/Widgets/SGeometryMaskCanvasPreview.h, строка 86 · prototype

```
bool SGeometryMaskCanvasPreview::TryResolveCanvas()
```

[Разбор связанной реализации](symbols-0883.md#sym-882484)

<a id="sym-882509"></a>

## SGeometryMaskCanvasPreview::UpdateBrush

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Public/Widgets/SGeometryMaskCanvasPreview.h, строка 88 · prototype

```
void SGeometryMaskCanvasPreview::UpdateBrush(const UGeometryMaskCanvas * InCanvas)
```

[Разбор связанной реализации](symbols-0883.md#sym-882485)

<a id="sym-882510"></a>

## SGeometryMaskCanvasPreview::OnWorldCleanup

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/Public/Widgets/SGeometryMaskCanvasPreview.h, строка 94 · prototype

```
void SGeometryMaskCanvasPreview::OnWorldCleanup(UWorld * InWorld,bool bInSessionEnded,bool bInCleanupResources)
```

[Разбор связанной реализации](symbols-0883.md#sym-882486)

Комментарий исходника

```
Called when the world is being cleaned up
Used to remove the mask texture reference from the preview MIDs if the textures belong to the world being cleaned up
```

<a id="sym-882511"></a>

## CSV_DEFINE_CATEGORY

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 26 · prototype

```
CSV_DEFINE_CATEGORY(ICVFXTest,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-882512"></a>

## FICVFXAutoTestState::Start

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 60 · function

```
void FICVFXAutoTestState::Start(const EICVFXAutoTestState PrevState)
```

AST · строки 60–64

```
62 Вызывает check(IsValid(Controller))
63 Записывает в TimeSinceStart значение 0.0
```

<a id="sym-882513"></a>

## FICVFXAutoTestState::Tick

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 66 · function

```
void FICVFXAutoTestState::Tick(const float TimeDelta)
```

AST · строки 66–69

```
68 Обновляет TimeSinceStart операцией += с TimeDelta
```

<a id="sym-882514"></a>

## FICVFXAutoTestState_InitialLoad::FICVFXAutoTestState_InitialLoad

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 75 · function

```
FICVFXAutoTestState_InitialLoad::FICVFXAutoTestState_InitialLoad(UICVFXTestControllerAutoTest * const TestController)
```

AST · строки 75–86

```
76 Инициализирует — : FICVFXAutoTestState(TestController)
78 Вызывает ENQUEUE_RENDER_COMMAND(SetInnerGPUIndex)( [TestController](FRHICommandListImmediate& RHICmdList) { #if WITH_MGPU TestController->SetInnerGPUIndex(RHICmdList.GetGPUMask().GetLastIndex()); #endif } )
```

<a id="sym-882515"></a>

## FICVFXAutoTestState_InitialLoad::FICVFXAutoTestState_InitialLoad::__anona364dee50102

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 80 · function

```
FICVFXAutoTestState_InitialLoad::FICVFXAutoTestState_InitialLoad::__anona364dee50102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 80–84

```
79 Захват лямбды — [TestController]
81 Ветка препроцессора — #if WITH_MGPU
82   Вызывает TestController->SetInnerGPUIndex(RHICmdList.GetGPUMask().GetLastIndex())
```

<a id="sym-882516"></a>

## FICVFXAutoTestState_InitialLoad::Start

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 88 · function

```
void FICVFXAutoTestState_InitialLoad::Start(const EICVFXAutoTestState PrevState)
```

AST · строки 88–91

```
89 Пустое тело функции.
```

<a id="sym-882517"></a>

## FICVFXAutoTestState_InitialLoad::Tick

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 93 · function

```
void FICVFXAutoTestState_InitialLoad::Tick(float TimeDelta)
```

AST · строки 93–102

```
95 Вызывает Super::Tick(TimeDelta)
97 Если (GetTestStateTime() >= MaxStateChangeWait)
99   Вызывает UE_LOGF(LogICVFXTest, Warning, "AutoTest InitialLoad %ls: waited for state change for %f seconds, bindings may be missing, validate current state.", ANSI_TO_TCHAR(__func__), MaxStateChangeWait)
100   Вызывает Controller->SetTestState(EICVFXAutoTestState::Soak)
```

<a id="sym-882518"></a>

## FICVFXAutoTestState_Soak::FICVFXAutoTestState_Soak

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 112 · function

```
FICVFXAutoTestState_Soak::FICVFXAutoTestState_Soak(UICVFXTestControllerAutoTest * const TestController)
```

AST · строки 112–112

```
112 Инициализирует — : FICVFXAutoTestState(TestController)
112 Пустое тело функции.
```

<a id="sym-882519"></a>

## FICVFXAutoTestState_Soak::Start

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 114 · function

```
void FICVFXAutoTestState_Soak::Start(const EICVFXAutoTestState PrevState)
```

AST · строки 114–150

```
116 Вызывает Super::Start(PrevState)
119 Если (PrevState == EICVFXAutoTestState::InitialLoad || PrevState == EICVFXAutoTestState::Finished)
121   Если (Controller->RequestsVideoCapture())
123     Вызывает Controller->TryStartingVideoCapture()
126   Если (Controller->RequestsFPSChart())
128     Вызывает Controller->ConsoleCommand(TEXT("StartFPSChart"))
132   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterStartScene().AddLambda([this]() { Controller->DisplayClusterActor = IDisplayCluster::Get().GetGameMgr()->GetRootActor(); Controller->UpdateInnerGPUIndex(); Controller->InitializeLiveLink(); Controller->UpdateTestLocations(); })
141 Объявляет — const float SoakTime = ICVFXTest::CVarSoakTime->GetFloat();
142 Если (SoakTime > 0.0f)
144   Вызывает UE_LOGF(LogICVFXTest, Display, "AutoTest Soak %ls: soak time started for %f seconds...", ANSI_TO_TCHAR(__func__), SoakTime)
146 Иначе
148   Вызывает UE_LOGF(LogICVFXTest, Display, "AutoTest Soak %ls: soaking indefinitely until soak time is set >0...", ANSI_TO_TCHAR(__func__))
```

<a id="sym-882520"></a>

## FICVFXAutoTestState_Soak::Start::__anona364dee50202

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 133 · function

```
FICVFXAutoTestState_Soak::Start::__anona364dee50202()
```

Лямбда AST · строки 133–138

```
132 Захват лямбды — [this]
134 Записывает в Controller->DisplayClusterActor значение IDisplayCluster::Get().GetGameMgr()->GetRootActor()
135 Вызывает Controller->UpdateInnerGPUIndex()
136 Вызывает Controller->InitializeLiveLink()
137 Вызывает Controller->UpdateTestLocations()
```

<a id="sym-882521"></a>

## FICVFXAutoTestState_Soak::Tick

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 152 · function

```
void FICVFXAutoTestState_Soak::Tick(float TimeDelta)
```

AST · строки 152–168

```
154 Вызывает Super::Tick(TimeDelta)
156 Объявляет — const float SoakTime = ICVFXTest::CVarSoakTime->GetFloat();
157 Если (SoakTime > 0.0f && GetTestStateTime() >= SoakTime)
159   Если (Controller->NumTestLocations())
161     Вызывает Controller->SetTestState(EICVFXAutoTestState::TraverseTestLocations)
163   Иначе
165     Вызывает Controller->SetTestState(EICVFXAutoTestState::Finished)
```

<a id="sym-882522"></a>

## FICVFXAutoTestState_TraverseTestLocations::FICVFXAutoTestState_TraverseTestLocations

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 175 · function

```
FICVFXAutoTestState_TraverseTestLocations::FICVFXAutoTestState_TraverseTestLocations(UICVFXTestControllerAutoTest * const TestController)
```

AST · строки 175–175

```
175 Инициализирует — : FICVFXAutoTestState(TestController)
175 Пустое тело функции.
```

<a id="sym-882523"></a>

## FICVFXAutoTestState_TraverseTestLocations::Start

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 177 · function

```
void FICVFXAutoTestState_TraverseTestLocations::Start(const EICVFXAutoTestState PrevState)
```

AST с фрагментами · строки 177–190

```
179 Вызывает Super::Start(PrevState)
181 Объявляет — const FString TraceFile = ICVFXTest::CVarTraceFileName.GetValueOnAnyThread();
182 Если (!TraceFile.IsEmpty())
184   Вызывает Controller->ConsoleCommand(*(FString(TEXT("trace.file ")) + ICVFXTest::CVarTraceFileName.GetValueOnAnyThread()))
187 Вызывает Controller->GoToTestLocation(0)
189 Вызывает UE_LOGF(LogICVFXTest, Display, "AutoTest TraverseTestLocations %ls: started for %f seconds...", ANSI_TO_TCHAR(__func__), Controller->TimePerTestLocation)
```

<a id="sym-882524"></a>

## FICVFXAutoTestState_TraverseTestLocations::Tick

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 192 · function

```
void FICVFXAutoTestState_TraverseTestLocations::Tick(float TimeDelta)
```

AST · строки 192–213

```
194 Вызывает Super::Tick(TimeDelta)
196 Обновляет Controller->TimeAtTestLocation операцией += с TimeDelta
198 Если (GetTestStateTime() >= Controller->TimePerTestLocation * Controller->NumTestLocations())
200   Вызывает Controller->SetTestState(EICVFXAutoTestState::Finished)
202 Иначе
202   Если (Controller->TimeAtTestLocation >= Controller->TimePerTestLocation)
204     Если (Controller->GetCurrentTestLocationIndex() == Controller->NumTestLocations() - 1)
206       Вызывает Controller->SetTestState(EICVFXAutoTestState::Finished)
208     Иначе
210       Вызывает Controller->GoToNextTestLocation()
```

<a id="sym-882525"></a>

## FICVFXAutoTestState_Finished::FICVFXAutoTestState_Finished

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 220 · function

```
FICVFXAutoTestState_Finished::FICVFXAutoTestState_Finished(UICVFXTestControllerAutoTest * const TestController)
```

AST · строки 220–220

```
220 Инициализирует — : FICVFXAutoTestState(TestController)
220 Пустое тело функции.
```

<a id="sym-882526"></a>

## FICVFXAutoTestState_Finished::Start

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 222 · function

```
void FICVFXAutoTestState_Finished::Start(const EICVFXAutoTestState PrevState)
```

AST · строки 222–283

```
224 Вызывает Super::Start(PrevState)
226 Если (!ICVFXTest::CVarTraceFileName.GetValueOnAnyThread().IsEmpty())
228   Вызывает Controller->ConsoleCommand(TEXT("trace.stop"))
231 Если (Controller->RequestsMemReport())
233   Вызывает Controller->ExecuteMemReport()
236 Вызывает Controller->MarkRunComplete()
240 Записывает в bWaitingOnFPSChart значение false
241 Записывает в bWaitingOnFinalizingVideo значение false
243 Ветка препроцессора — #if CSV_PROFILER_STATS
244   Если (FCsvProfiler* const CsvProfiler = FCsvProfiler::Get())
246     Записывает в CsvProfilerDelegateHandle значение CsvProfiler->OnCSVProfileFinished().AddLambda([this](const FString& Filename) { UE_LOGF(LogICVFXTest, Display, "AutoTest %ls: OnCSVProfileFinished: CsvProfiler finished...", ANSI_TO_TCHAR(__func__)); bWaitingOnFPSChart = false; })
252     Если (CsvProfiler->IsCapturing())
254       Записывает в bWaitingOnFPSChart значение true
255       Вызывает Controller->ConsoleCommand(TEXT("StopFPSChart"))
257     Иначе
259       Записывает в bWaitingOnFPSChart значение CsvProfiler->IsWritingFile()
265 Если (IVideoRecordingSystem* const VideoRecordingSystem = IPlatformFeaturesModule::Get().GetVideoRecordingSystem())
267   Записывает в VideoRecordingDelegateHandle значение VideoRecordingSystem->GetOnVideoRecordingFinalizedDelegate().AddLambda([this](bool bSucceeded, const FString& FilePath) { if (bSucceeded) { UE_LOGF(LogICVFXTest, Display, "AutoTest OnVideoRecordingFinalized: video recording successfully finalized at %ls.", *FilePath); } else { UE_LOGF(LogICVFXTest, Warning, "AutoTest OnVideoRecordingFinalized: video recording failed to finalize..."); } bWaitingOnFinalizingVideo = false; })
282 Записывает в bWaitingOnFinalizingVideo значение Controller->TryFinalizingVideoCapture(true)
```

<a id="sym-882527"></a>

## FICVFXAutoTestState_Finished::Start::__anona364dee50302

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 247 · function

```
FICVFXAutoTestState_Finished::Start::__anona364dee50302(const FString& Filename)
```

Лямбда AST · строки 247–250

```
246 Захват лямбды — [this]
248 Вызывает UE_LOGF(LogICVFXTest, Display, "AutoTest %ls: OnCSVProfileFinished: CsvProfiler finished...", ANSI_TO_TCHAR(__func__))
249 Записывает в bWaitingOnFPSChart значение false
```

<a id="sym-882528"></a>

## FICVFXAutoTestState_Finished::Start::__anona364dee50402

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 268 · function

```
FICVFXAutoTestState_Finished::Start::__anona364dee50402(bool bSucceeded, const FString& FilePath)
```

Лямбда AST · строки 268–279

```
267 Захват лямбды — [this]
269 Если (bSucceeded)
271   Вызывает UE_LOGF(LogICVFXTest, Display, "AutoTest OnVideoRecordingFinalized: video recording successfully finalized at %ls.", *FilePath)
273 Иначе
275   Вызывает UE_LOGF(LogICVFXTest, Warning, "AutoTest OnVideoRecordingFinalized: video recording failed to finalize...")
278 Записывает в bWaitingOnFinalizingVideo значение false
```

<a id="sym-882529"></a>

## FICVFXAutoTestState_Finished::Tick

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 285 · function

```
void FICVFXAutoTestState_Finished::Tick(const float TimeDelta)
```

AST · строки 285–306

```
287 Вызывает Super::Tick(TimeDelta)
290 Если (!bWaitingOnFPSChart && !bWaitingOnFinalizingVideo)
292   Если (Controller->GetRunsRemaining() > 0 && !ICVFXTest::CVarRequestShutdown->GetBool())
294     Объявляет — const UWorld* const World = Controller->GetWorld();
295     Если (AGameMode* const GameMode = World ? World->GetAuthGameMode<AGameMode>() : nullptr)
297       Вызывает GameMode->RestartGame()
300   Иначе
303     Вызывает Controller->SetTestState(EICVFXAutoTestState::Shutdown)
```

<a id="sym-882530"></a>

## FICVFXAutoTestState_Finished::End

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 308 · function

```
void FICVFXAutoTestState_Finished::End(const EICVFXAutoTestState NewState)
```

AST · строки 308–323

```
310 Ветка препроцессора — #if CSV_PROFILER_STATS
311   Если (FCsvProfiler* const CsvProfiler = FCsvProfiler::Get())
313     Вызывает CsvProfiler->OnCSVProfileFinished().Remove(CsvProfilerDelegateHandle)
317 Если (IVideoRecordingSystem* const VideoRecordingSystem = IPlatformFeaturesModule::Get().GetVideoRecordingSystem())
319   Вызывает VideoRecordingSystem->GetOnVideoRecordingFinalizedDelegate().Remove(VideoRecordingDelegateHandle)
322 Вызывает Super::End(NewState)
```

<a id="sym-882531"></a>

## FICVFXAutoTestState_Shutdown::FICVFXAutoTestState_Shutdown

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 337 · function

```
FICVFXAutoTestState_Shutdown::FICVFXAutoTestState_Shutdown(UICVFXTestControllerAutoTest * const TestController)
```

AST · строки 337–337

```
337 Инициализирует — : FICVFXAutoTestState(TestController)
337 Пустое тело функции.
```

<a id="sym-882532"></a>

## FICVFXAutoTestState_Shutdown::Start

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 339 · function

```
void FICVFXAutoTestState_Shutdown::Start(const EICVFXAutoTestState PrevState)
```

AST · строки 339–343

```
341 Вызывает Super::Start(PrevState)
342 Вызывает Controller->EndICVFXTest(TestExitCode)
```

<a id="sym-882533"></a>

## FICVFXAutoTestState_Shutdown::SetTestExitCode

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 345 · function

```
void FICVFXAutoTestState_Shutdown::SetTestExitCode(const int32 ExitCode)
```

Выполняет присваивание TestExitCode из ExitCode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 345–348

```
347 Записывает в TestExitCode значение ExitCode
```

<a id="sym-882534"></a>

## UICVFXTestControllerAutoTest::GetStateName

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 360 · function

```
FString UICVFXTestControllerAutoTest::GetStateName(const EICVFXAutoTestState State) const
```

AST · строки 360–363

```
362 Возвращает StaticEnum<EICVFXAutoTestState>()->GetValueAsString(State)
```

<a id="sym-882535"></a>

## UICVFXTestControllerAutoTest::GetTestState

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 365 · function

```
FICVFXAutoTestState & UICVFXTestControllerAutoTest::GetTestState() const
```

Границы Ctags · строки 365–371

```
367 Вызывает check(CurrentState != EICVFXAutoTestState::MAX)
368 Объявляет — FICVFXAutoTestState* State = States[(uint8)CurrentState];
369 Вызывает check(State)
370 Возвращает *State
```

<a id="sym-882536"></a>

## UICVFXTestControllerAutoTest::SetTestState

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 373 · function

```
FICVFXAutoTestState & UICVFXTestControllerAutoTest::SetTestState(const EICVFXAutoTestState NewState)
```

Границы Ctags · строки 373–398

```
375 Объявляет — const FString& EndingStateStr = GetStateName(CurrentState);
376 Объявляет — const FString& StartingStateStr = GetStateName(NewState);
378 Если (CurrentState == NewState)
380   Вызывает UE_LOGF(LogICVFXTest, Display, "AutoTest %ls: reloading %ls", ANSI_TO_TCHAR(__func__), *EndingStateStr)
382 Иначе
384   Вызывает UE_LOGF(LogICVFXTest, Display, "AutoTest %ls: %ls -> %ls", ANSI_TO_TCHAR(__func__), *EndingStateStr, *StartingStateStr)
388 Вызывает GetTestState().End(NewState)
391 Объявляет — const EICVFXAutoTestState PrevState = CurrentState;
392 Записывает в CurrentState значение NewState
393 Объявляет — FICVFXAutoTestState& CurrentTestState = GetTestState();
396 Вызывает CurrentTestState.Start(PrevState)
397 Возвращает CurrentTestState
```

<a id="sym-882537"></a>

## UICVFXTestControllerAutoTest::GoToTestLocation

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 400 · function

```
void UICVFXTestControllerAutoTest::GoToTestLocation(int32 Index)
```

AST · строки 400–410

```
402 Объявляет — FString TestLocationName = TestLocations[Index]->GetActorNameOrLabel();
404 Вызывает CSV_EVENT(ICVFXTest, TEXT("TestLocation %s"), *TestLocationName)
406 Записывает в TimeAtTestLocation значение 0.0
408 Вызывает UE_LOGF(LogICVFXTest, Display, "AutoTest TraverseTestLocations: Moving to test location: %ls", *TestLocations[Index]->GetActorNameOrLabel())
409 Вызывает DisplayClusterActor->SetActorTransform(TestLocations[Index]->GetActorTransform())
```

<a id="sym-882538"></a>

## UICVFXTestControllerAutoTest::SetTestLocations

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 412 · function

```
void UICVFXTestControllerAutoTest::SetTestLocations(const TArray<AActor * > InTestLocations)
```

AST · строки 412–416

```
414 Записывает в TestLocations значение InTestLocations
415 Записывает в StateTimeouts[(uint8)EICVFXAutoTestState::TraverseTestLocations] значение TestLocations.Num() * TimePerTestLocation
```

<a id="sym-882539"></a>

## UICVFXTestControllerAutoTest::InitializeLiveLink

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 418 · function

```
void UICVFXTestControllerAutoTest::InitializeLiveLink()
```

AST · строки 418–484

```
420 Если (!IsValid(DisplayClusterActor))
422   Завершает вызов без значения
426 Объявляет — ULiveLinkPreset* LLPreset = LoadObject<ULiveLinkPreset>(NULL, TEXT("/ICVFXTesting/AutomationPreset"));
427 Если (!IsValid(LLPreset))
429   Вызывает check(false)
430   Завершает вызов без значения
433 Объявляет — UDisplayClusterICVFXCameraComponent* const Component = DisplayClusterActor->FindComponentByClass<UDisplayClusterICVFXCameraComponent>();
434 Если (!IsValid(Component))
436   Завершает вызов без значения
439 Объявляет — const FDisplayClusterConfigurationICVFX_CameraSettings& CameraSettings = Component->GetCameraSettingsICVFX();
440 Объявляет — ACineCameraActor* const CameraActor = CameraSettings.ExternalCameraActor.Get();
441 Если (!IsValid(CameraActor))
443   Завершает вызов без значения
446 Объявляет — ULiveLinkComponentController* LiveLinkComponentController = NewObject<ULiveLinkComponentController>(CameraActor);
447 Записывает в LiveLinkComponentController->bUpdateInEditor значение true
448 Записывает в LiveLinkComponentController->bEvaluateLiveLink значение true
450 Вызывает CameraActor->AddInstanceComponent(LiveLinkComponentController)
451 Вызывает LiveLinkComponentController->RegisterComponentWithWorld(CameraActor->GetWorld())
453 Объявляет — FName LLVirtualSubjectName;
454 Если (LLPreset->GetSubjectPresets().Num())
456   Записывает в LLVirtualSubjectName значение LLPreset->GetSubjectPresets()[0].Key.SubjectName.Name
459 Вызывает LLPreset->ApplyToClientLatent([LiveLinkComponentController, LLVirtualSubjectName, CameraActor](bool bSuccess) { if (!IsValid(LiveLinkComponentController) || !IsValid(CameraActor)) { return; } if (bSuccess) { FLiveLinkSubjectRepresentation SubjectRepresentation; SubjectRepresentation.Role = ULiveLinkTransformRole::StaticClass(); SubjectRepresentation.Subject = LLVirtualSubjectName; LiveLinkComponentController->SetSubjectRepresentation(SubjectRepresentation); LiveLinkComponentController->SetControlledComponent(ULiveLinkTransformRole::StaticClass(), CameraActor->GetCineCameraComponent()); if (TObjectPtr<ULiveLinkControllerBase>* Controller = LiveLinkComponentController->ControllerMap.Find(ULiveLinkTransformRole::StaticClass())) { if (ULiveLinkTransformController* TransformController = Cast<ULiveLinkTransformController>(*Controller)) { TransformController->TransformData.bUseLocation = false; } } } })
```

<a id="sym-882540"></a>

## UICVFXTestControllerAutoTest::InitializeLiveLink::__anona364dee50502

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 460 · function

```
UICVFXTestControllerAutoTest::InitializeLiveLink::__anona364dee50502(bool bSuccess)
```

Лямбда AST · строки 460–483

```
459 Захват лямбды — [LiveLinkComponentController, LLVirtualSubjectName, CameraActor]
461 Если (!IsValid(LiveLinkComponentController) || !IsValid(CameraActor))
463   Завершает вызов без значения
466 Если (bSuccess)
468   Объявляет — FLiveLinkSubjectRepresentation SubjectRepresentation;
469   Записывает в SubjectRepresentation.Role значение ULiveLinkTransformRole::StaticClass()
470   Записывает в SubjectRepresentation.Subject значение LLVirtualSubjectName
472   Вызывает LiveLinkComponentController->SetSubjectRepresentation(SubjectRepresentation)
473   Вызывает LiveLinkComponentController->SetControlledComponent(ULiveLinkTransformRole::StaticClass(), CameraActor->GetCineCameraComponent())
475   Если (TObjectPtr<ULiveLinkControllerBase>* Controller = LiveLinkComponentController->ControllerMap.Find(ULiveLinkTransformRole::StaticClass()))
477     Если (ULiveLinkTransformController* TransformController = Cast<ULiveLinkTransformController>(*Controller))
479       Записывает в TransformController->TransformData.bUseLocation значение false
```

<a id="sym-882541"></a>

## UICVFXTestControllerAutoTest::UpdateInnerGPUIndex

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 486 · function

```
void UICVFXTestControllerAutoTest::UpdateInnerGPUIndex()
```

AST · строки 486–512

```
488 Объявляет — TArray<UDisplayClusterICVFXCameraComponent*> CameraComponents;
489 Объявляет — ADisplayClusterRootActor* RootActor = Cast<ADisplayClusterRootActor>(DisplayClusterActor);
490 Если (!IsValid(RootActor))
492   Завершает вызов без значения
495 Объявляет — constexpr bool bIncludeChildActors = false;
496 Вызывает RootActor->GetComponents<UDisplayClusterICVFXCameraComponent>(CameraComponents, bIncludeChildActors)
498 Объявляет — UWorld* CurrentWorld = RootActor->GetWorld();
500 Перебор — for (UDisplayClusterICVFXCameraComponent* CameraComponent : CameraComponents)
502   Записывает в CameraComponent->CameraSettings.RenderSettings.AdvancedRenderSettings.GPUIndex значение GetInnerGPUIndex()
505 Если (IDisplayClusterViewportManager* ViewportManager = RootActor->GetViewportManager())
507   Объявляет — const FString NodeId = IDisplayCluster::Get().GetClusterMgr()->GetNodeId();
508   Объявляет — const EDisplayClusterRenderFrameMode RenderMode = EDisplayClusterRenderFrameMode::Mono;
510   Вызывает ViewportManager->GetConfiguration().UpdateConfigurationForClusterNode(RenderMode, CurrentWorld, NodeId)
```

<a id="sym-882542"></a>

## UICVFXTestControllerAutoTest::UpdateTestLocations

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 514 · function

```
void UICVFXTestControllerAutoTest::UpdateTestLocations()
```

AST · строки 514–537

```
516 Объявляет — UClass* TestLocationClass = AICVFXTestLocation::StaticClass();
518 Вызывает TestLocations.Reset()
520 Цикл — for (TActorIterator<AActor> ItActor = TActorIterator<AActor>(GetWorld(), TestLocationClass); ItActor; ++ItActor)
522   Вызывает TestLocations.Add(*ItActor)
525 Если (TestLocations.Num())
527   Вызывает UE_LOGF(LogICVFXTest, Display, "Found %d test locations.", TestLocations.Num())
529 Иначе
531   Вызывает UE_LOGF(LogICVFXTest, Display, "Could not find test locations, defaulting to display cluster position.")
533   Вызывает TestLocations.Add(DisplayClusterActor)
536 Вызывает SetTestLocations(TestLocations)
```

<a id="sym-882543"></a>

## UICVFXTestControllerAutoTest::EndICVFXTest

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 539 · function

```
void UICVFXTestControllerAutoTest::EndICVFXTest(const int32 ExitCode)
```

AST · строки 539–549

```
541 Если (CurrentState != EICVFXAutoTestState::Shutdown)
543   Вызывает UE_LOGF(LogICVFXTest, Warning, "AutoTest %ls: called outside Shutdown test state, something went wrong.", ANSI_TO_TCHAR(__func__))
544   Вызывает static_cast<FICVFXAutoTestState_Shutdown&>(SetTestState(EICVFXAutoTestState::Shutdown)).SetTestExitCode(ExitCode)
545   Завершает вызов без значения
548 Вызывает Super::EndICVFXTest(ExitCode)
```

<a id="sym-882544"></a>

## UICVFXTestControllerAutoTest::UnbindAllDelegates

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 551 · function

```
void UICVFXTestControllerAutoTest::UnbindAllDelegates()
```

AST · строки 551–562

```
553 Если (UWorld* const World = GetWorld())
555   Вызывает World->OnWorldBeginPlay.RemoveAll(this)
556   Вызывает World->GameStateSetEvent.RemoveAll(this)
559 Вызывает IConsoleManager::Get().UnregisterConsoleVariableSink_Handle(SoakTimeSink)
561 Вызывает Super::UnbindAllDelegates()
```

<a id="sym-882545"></a>

## UICVFXTestControllerAutoTest::OnInit

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 564 · function

```
void UICVFXTestControllerAutoTest::OnInit()
```

AST · строки 564–593

```
566 Вызывает Super::OnInit()
569 Записывает в States[(uint8)EICVFXAutoTestState::InitialLoad] значение new FICVFXAutoTestState_InitialLoad(this)
570 Записывает в States[(uint8)EICVFXAutoTestState::Soak] значение new FICVFXAutoTestState_Soak(this)
571 Записывает в States[(uint8)EICVFXAutoTestState::TraverseTestLocations] значение new FICVFXAutoTestState_TraverseTestLocations(this)
572 Записывает в States[(uint8)EICVFXAutoTestState::Finished] значение new FICVFXAutoTestState_Finished(this)
573 Записывает в States[(uint8)EICVFXAutoTestState::Shutdown] значение new FICVFXAutoTestState_Shutdown(this)
575 Записывает в StateTimeouts[(uint8)EICVFXAutoTestState::InitialLoad] значение 60.f
576 Записывает в StateTimeouts[(uint8)EICVFXAutoTestState::Soak] значение ICVFXTest::CVarSoakTime->GetFloat()
577 Записывает в StateTimeouts[(uint8)EICVFXAutoTestState::TraverseTestLocations] значение 60.0f
578 Записывает в StateTimeouts[(uint8)EICVFXAutoTestState::Finished] значение 300.f
579 Записывает в StateTimeouts[(uint8)EICVFXAutoTestState::Shutdown] значение 30.f
581 Цикл — for (int32 StateIdx = 0; StateIdx < (uint8)EICVFXAutoTestState::MAX; ++StateIdx)
583   Вызывает checkf(States[StateIdx] != nullptr, TEXT("Missing state object for state %s"), *GetStateName((EICVFXAutoTestState)StateIdx))
586 Объявляет — const FConsoleCommandDelegate SoakTimeDelegate = FConsoleCommandDelegate::CreateUObject(this, &ThisClass::OnSoakTimeChanged);
587 Записывает в SoakTimeSink значение IConsoleManager::Get().RegisterConsoleVariableSink_Handle(SoakTimeDelegate)
590 Вызывает UE_LOGF(LogICVFXTest, Display, "AutoTest %ls: setting test state to InitialLoad", ANSI_TO_TCHAR(__func__))
591 Записывает в CurrentState значение EICVFXAutoTestState::InitialLoad
592 Вызывает GetTestState().Start(EICVFXAutoTestState::MAX)
```

<a id="sym-882546"></a>

## UICVFXTestControllerAutoTest::OnPreMapChange

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 595 · function

```
void UICVFXTestControllerAutoTest::OnPreMapChange()
```

AST · строки 595–604

```
597 Вызывает Super::OnPreMapChange()
599 Если (CurrentState != EICVFXAutoTestState::InitialLoad)
601   Вызывает UE_LOGF(LogICVFXTest, Display, "AutoTest %ls: setting test state to InitialLoad", ANSI_TO_TCHAR(__func__))
602   Вызывает SetTestState(EICVFXAutoTestState::InitialLoad)
```

<a id="sym-882547"></a>

## UICVFXTestControllerAutoTest::OnTick

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 606 · function

```
void UICVFXTestControllerAutoTest::OnTick(float TimeDelta)
```

AST · строки 606–628

```
608 Вызывает Super::OnTick(TimeDelta)
610 Вызывает GetTestState().Tick(TimeDelta)
611 Вызывает MarkHeartbeatActive()
613 Если (GetTestState().GetTestStateTime() > StateTimeouts[(uint8)CurrentState])
615   Если (CurrentState == EICVFXAutoTestState::Finished || CurrentState == EICVFXAutoTestState::Shutdown)
618     Вызывает UE_LOGF(LogICVFXTest, Warning, "AutoTest %ls: '%ls' test state timed out after %f seconds", ANSI_TO_TCHAR(__func__), *GetStateName(CurrentState), StateTimeouts[(uint8)CurrentState])
619     Вызывает EndICVFXTest()
621   Иначе
624     Вызывает UE_LOGF(LogICVFXTest, Error, "AutoTest %ls: '%ls' test state timed out after %f seconds", ANSI_TO_TCHAR(__func__), *GetStateName(CurrentState), StateTimeouts[(uint8)CurrentState])
625     Вызывает EndICVFXTest(1)
```

<a id="sym-882548"></a>

## UICVFXTestControllerAutoTest::BeginDestroy

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 630 · function

```
void UICVFXTestControllerAutoTest::BeginDestroy()
```

AST · строки 630–641

```
632 Вызывает UnbindAllDelegates()
634 Цикл — for (int32 StateIdx = 0; StateIdx < (uint8)EICVFXAutoTestState::MAX; ++StateIdx)
636   Операция — delete States[StateIdx]
637   Записывает в States[StateIdx] значение nullptr
640 Вызывает Super::BeginDestroy()
```

<a id="sym-882549"></a>

## UICVFXTestControllerAutoTest::OnPreWorldInitialize

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 643 · function

```
void UICVFXTestControllerAutoTest::OnPreWorldInitialize(UWorld * const World)
```

AST · строки 643–648

```
645 Вызывает check(World)
646 Вызывает World->GameStateSetEvent.AddUObject(this, &ThisClass::OnGameStateSet)
647 Вызывает World->OnWorldBeginPlay.AddUObject(this, &ThisClass::OnWorldBeginPlay)
```

<a id="sym-882550"></a>

## UICVFXTestControllerAutoTest::OnGameStateSet

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 650 · function

```
void UICVFXTestControllerAutoTest::OnGameStateSet(AGameStateBase * const GameStateBase)
```

AST · строки 650–656

```
652 Если (UWorld* const World = GetWorld())
654   Вызывает World->GameStateSetEvent.RemoveAll(this)
```

<a id="sym-882551"></a>

## UICVFXTestControllerAutoTest::OnWorldBeginPlay

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 658 · function

```
void UICVFXTestControllerAutoTest::OnWorldBeginPlay()
```

AST · строки 658–667

```
660 Вызывает SetTestState(EICVFXAutoTestState::Soak)
662 Если (RequestsMemReport())
664   Вызывает ExecuteMemReport()
665   Вызывает SetMemReportTimer()
```

<a id="sym-882552"></a>

## UICVFXTestControllerAutoTest::OnSoakTimeChanged

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerAutoTest.cpp, строка 669 · function

```
void UICVFXTestControllerAutoTest::OnSoakTimeChanged()
```

AST · строки 669–678

```
671 Объявляет — const float SoakTime = ICVFXTest::CVarSoakTime->GetFloat();
672 Записывает в StateTimeouts[(uint8)EICVFXAutoTestState::Soak] значение SoakTime > 0.0f ? SoakTime + 15.0f : TNumericLimits<float>::Max()
674 Если (CurrentState == EICVFXAutoTestState::Soak)
676   Вызывает UE_LOGF(LogICVFXTest, Display, "AutoTest Soak %ls: soak time changed to %f seconds...", ANSI_TO_TCHAR(__func__), ICVFXTest::CVarSoakTime->GetFloat())
```

<a id="sym-882553"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerBase.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogICVFXTest)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-882554"></a>

## UICVFXTestControllerBase::UICVFXTestControllerBase

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerBase.cpp, строка 40 · function

```
UICVFXTestControllerBase::UICVFXTestControllerBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 40–49

```
41 Инициализирует — : Super(ObjectInitializer) , WarnStuckTime(10 * 60) , NextWarnStuckTime(0) , RunCount(0) , bRequestsFPSChart(false) , bRequestsMemReport(false) , bRequestsVideoCapture(false)
48 Пустое тело функции.
```

<a id="sym-882555"></a>

## UICVFXTestControllerBase::OnInit

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerBase.cpp, строка 52 · function

```
void UICVFXTestControllerBase::OnInit()
```

AST · строки 52–77

```
54 Вызывает Super::OnInit()
56 Объявляет — int32 MaxRunCount;
57 Если (FParse::Value(FCommandLine::Get(), TEXT("ICVFXTest.MaxRunCount"), MaxRunCount))
59   Вызывает ICVFXTest::CVarMaxRunCount->Set(MaxRunCount)
62 Записывает в bRequestsFPSChart значение FParse::Param(FCommandLine::Get(), TEXT("ICVFXTest.FPSChart"))
63 Записывает в bRequestsMemReport значение FParse::Param(FCommandLine::Get(), TEXT("ICVFXTest.MemReport"))
64 Записывает в bRequestsVideoCapture значение FParse::Param(FCommandLine::Get(), TEXT("ICVFXTest.VideoCapture"))
66 Вызывает FParse::Value(FCommandLine::Get(), TEXT("ICVFXTest.DisplayClusterUAssetPath"), DisplayClusterUObjectPath)
68 Вызывает DisplayClusterUObjectPath.RightChopInline(1)
69 Вызывает UE_LOGF(LogTemp, Error, "Test jere-1: %ls", *DisplayClusterUObjectPath)
71 Вызывает MemReportTimerDelegate.BindUObject(this, &ThisClass::OnMemReportTimerExpired)
73 Объявляет — const FConsoleCommandDelegate MemReportIntervalDelegate = FConsoleCommandDelegate::CreateUObject(this, &ThisClass::OnMemReportIntervalChanged);
74 Записывает в MemReportIntervalSink значение IConsoleManager::Get().RegisterConsoleVariableSink_Handle(MemReportIntervalDelegate)
76 Вызывает FWorldDelegates::OnPreWorldInitialization.AddUObject(this, &ThisClass::OnPreWorldInitializeInternal)
```

<a id="sym-882556"></a>

## UICVFXTestControllerBase::OnTick

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerBase.cpp, строка 79 · function

```
void UICVFXTestControllerBase::OnTick(float TimeDelta)
```

AST · строки 79–86

```
81 Если ((NextWarnStuckTime > 0) && (GetTimeInCurrentState() >= NextWarnStuckTime))
83   Вызывает UE_LOGF(LogICVFXTest, Display, "Have been in same state for %.02f mins", GetTimeInCurrentState() / 60.0f)
84   Обновляет NextWarnStuckTime операцией += с WarnStuckTime
```

<a id="sym-882557"></a>

## UICVFXTestControllerBase::OnStateChange

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerBase.cpp, строка 88 · function

```
void UICVFXTestControllerBase::OnStateChange(FName OldState,FName NewState)
```

AST · строки 88–94

```
90 Если ((NewState != GetCurrentState()) && (NewState != FGauntletStates::Initialized))
92   Записывает в NextWarnStuckTime значение WarnStuckTime
```

<a id="sym-882558"></a>

## UICVFXTestControllerBase::BeginDestroy

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerBase.cpp, строка 96 · function

```
void UICVFXTestControllerBase::BeginDestroy()
```

AST · строки 96–100

```
98 Вызывает UnbindAllDelegates()
99 Вызывает Super::BeginDestroy()
```

<a id="sym-882559"></a>

## UICVFXTestControllerBase::EndICVFXTest

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerBase.cpp, строка 102 · function

```
void UICVFXTestControllerBase::EndICVFXTest(const int32 ExitCode)
```

AST · строки 102–108

```
104 Вызывает UnbindAllDelegates()
106 Вызывает UE_LOGF(LogICVFXTest, Display, "%ls: test completed, requesting exit...", ANSI_TO_TCHAR(__func__))
107 Вызывает EndTest(ExitCode)
```

<a id="sym-882560"></a>

## UICVFXTestControllerBase::UnbindAllDelegates

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerBase.cpp, строка 110 · function

```
void UICVFXTestControllerBase::UnbindAllDelegates()
```

AST · строки 110–116

```
112 Вызывает ClearMemReportTimer()
113 Вызывает MemReportTimerDelegate.Unbind()
114 Вызывает IConsoleManager::Get().UnregisterConsoleVariableSink_Handle(MemReportIntervalSink)
115 Вызывает FWorldDelegates::OnPreWorldInitialization.RemoveAll(this)
```

<a id="sym-882561"></a>

## UICVFXTestControllerBase::GetRunCount

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerBase.cpp, строка 118 · function

```
uint32 UICVFXTestControllerBase::GetRunCount() const
```

AST · строки 118–121

```
120 Возвращает RunCount
```

<a id="sym-882562"></a>

## UICVFXTestControllerBase::GetMaxRunCount

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerBase.cpp, строка 123 · function

```
uint32 UICVFXTestControllerBase::GetMaxRunCount() const
```

AST · строки 123–127

```
125 Объявляет — const int32 MaxRunCount = ICVFXTest::CVarMaxRunCount->GetInt();
126 Возвращает MaxRunCount > 0 ? MaxRunCount : TNumericLimits<uint32>::Max()
```

<a id="sym-882563"></a>

## UICVFXTestControllerBase::GetRunsRemaining

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerBase.cpp, строка 129 · function

```
uint32 UICVFXTestControllerBase::GetRunsRemaining() const
```

AST · строки 129–132

```
131 Возвращает GetMaxRunCount() - GetRunCount()
```

<a id="sym-882564"></a>

## UICVFXTestControllerBase::MarkRunComplete

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerBase.cpp, строка 134 · function

```
uint32 UICVFXTestControllerBase::MarkRunComplete()
```

AST · строки 134–139

```
136 Операция — ++RunCount
137 Вызывает UE_LOGF(LogICVFXTest, Display, "%ls: run complete (%u/%u)...", ANSI_TO_TCHAR(__func__), GetRunCount(), GetMaxRunCount())
138 Возвращает RunCount
```

<a id="sym-882565"></a>

## UICVFXTestControllerBase::RequestsFPSChart

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerBase.cpp, строка 141 · function

```
bool UICVFXTestControllerBase::RequestsFPSChart()
```

AST · строки 141–144

```
143 Возвращает bRequestsFPSChart
```

<a id="sym-882566"></a>

## UICVFXTestControllerBase::RequestsMemReport

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerBase.cpp, строка 146 · function

```
bool UICVFXTestControllerBase::RequestsMemReport()
```

AST · строки 146–149

```
148 Возвращает bRequestsMemReport
```

<a id="sym-882567"></a>

## UICVFXTestControllerBase::RequestsVideoCapture

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerBase.cpp, строка 151 · function

```
bool UICVFXTestControllerBase::RequestsVideoCapture()
```

AST · строки 151–154

```
153 Возвращает bRequestsVideoCapture
```

<a id="sym-882568"></a>

## UICVFXTestControllerBase::ConsoleCommand

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerBase.cpp, строка 156 · function

```
void UICVFXTestControllerBase::ConsoleCommand(const TCHAR * Cmd)
```

AST · строки 156–163

```
158 Если (APlayerController* Controller = GetFirstPlayerController())
160   Вызывает Controller->ConsoleCommand(Cmd)
161   Вызывает UE_LOGF(LogICVFXTest, Display, "Issued console command: '%ls'", Cmd)
```

<a id="sym-882569"></a>

## UICVFXTestControllerBase::ExecuteMemReport

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerBase.cpp, строка 165 · function

```
void UICVFXTestControllerBase::ExecuteMemReport(const TOptional<FString> Args)
```

AST · строки 165–168

```
167 Вызывает ConsoleCommand(*FString(TEXT("MemReport ") + (Args.IsSet() ? Args.GetValue() : ICVFXTest::CVarMemReportArgs->GetString())))
```

<a id="sym-882570"></a>

## UICVFXTestControllerBase::SetMemReportTimer

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerBase.cpp, строка 170 · function

```
void UICVFXTestControllerBase::SetMemReportTimer(const TOptional<float> Interval)
```

AST · строки 170–192

```
172 Если (UWorld* const World = GetWorld())
174   Объявляет — FTimerManager& TimerManager = World->GetTimerManager();
176   Объявляет — const float AdjustedInterval = Interval.IsSet() ? Interval.GetValue() : ICVFXTest::CVarMemReportInterval->GetFloat();
177   Если (AdjustedInterval > 0.0f)
179     Вызывает UE_LOGF(LogICVFXTest, Display, "%ls: interval is set to %f seconds...", ANSI_TO_TCHAR(__func__), AdjustedInterval)
180     Вызывает TimerManager.SetTimer(MemReportTimerHandle, MemReportTimerDelegate, AdjustedInterval, true)
182   Иначе
182     Если (MemReportTimerHandle.IsValid())
184       Вызывает UE_LOGF(LogICVFXTest, Display, "%ls: interval is set to 0, pausing timer...", ANSI_TO_TCHAR(__func__))
185       Вызывает TimerManager.PauseTimer(MemReportTimerHandle)
187     Иначе
189       Вызывает UE_LOGF(LogICVFXTest, Warning, "%ls: interval is set to 0 and no timer is set, skipping...", ANSI_TO_TCHAR(__func__))
```

<a id="sym-882571"></a>

## UICVFXTestControllerBase::ClearMemReportTimer

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerBase.cpp, строка 194 · function

```
void UICVFXTestControllerBase::ClearMemReportTimer()
```

AST · строки 194–204

```
196 Если (UWorld* const World = GetWorld())
198   Если (MemReportTimerHandle.IsValid())
200     Вызывает World->GetTimerManager().ClearTimer(MemReportTimerHandle)
201     Вызывает UE_LOGF(LogICVFXTest, Display, "%ls: cleared...", ANSI_TO_TCHAR(__func__))
```

<a id="sym-882572"></a>

## UICVFXTestControllerBase::TryStartingVideoCapture

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerBase.cpp, строка 206 · function

```
bool UICVFXTestControllerBase::TryStartingVideoCapture()
```

AST · строки 206–253

```
208 Если (IVideoRecordingSystem* const VideoRecordingSystem = IPlatformFeaturesModule::Get().GetVideoRecordingSystem())
210   Объявляет — const EVideoRecordingState RecordingState = VideoRecordingSystem->GetRecordingState();
212   Если (RecordingState == EVideoRecordingState::None)
214     Вызывает VideoRecordingSystem->EnableRecording(true)
216     Объявляет — const FString Suffix = FString::Printf(TEXT("_%s"), *FDateTime::Now().ToString(TEXT("%H-%M-%S")));
217     Объявляет — const FString VideoFilename = FString::Printf(TEXT("AutoTest_CL-%d%s"), FEngineVersion::Current().GetChangelist(), *Suffix);
218     Записывает в VideoRecordingTitle значение FText::FromString(VideoFilename)
219     Объявляет — constexpr bool bInAutoStart = true;
220     Объявляет — constexpr bool bInAutoContinue = false;
221     Объявляет — constexpr bool bInExportToLibrary = false;
222     Объявляет — FVideoRecordingParameters VideoRecordingParameters(VideoRecordingSystem->GetMaximumRecordingSeconds(), bInAutoStart, bInAutoContinue, bInExportToLibrary, FPlatformMisc::GetPlatformUserForUserIndex(0));
223     Вызывает VideoRecordingSystem->NewRecording(*VideoFilename, VideoRecordingParameters)
225     Если (VideoRecordingSystem->IsEnabled())
227       Если (RecordingState == EVideoRecordingState::Starting || RecordingState == EVideoRecordingState::Recording)
229         Вызывает UE_LOGF(LogICVFXTest, Log, "AutoTest %ls: starting video recording %ls...", ANSI_TO_TCHAR(__func__), *VideoFilename)
230         Возвращает true
232       Иначе
234         Вызывает UE_LOGF(LogICVFXTest, Warning, "AutoTest %ls: failed to start video recording %ls.", ANSI_TO_TCHAR(__func__), *VideoFilename)
237     Иначе
239       Вызывает UE_LOGF(LogICVFXTest, Warning, "AutoTest %ls: video recording could not be enabled.", ANSI_TO_TCHAR(__func__))
242   Иначе
244     Вызывает UE_LOGF(LogICVFXTest, Warning, "AutoTest %ls: could not start a new recording, may be already recording.", ANSI_TO_TCHAR(__func__))
247 Иначе
249   Вызывает UE_LOGF(LogICVFXTest, Warning, "AutoTest %ls: video recording system is null.", ANSI_TO_TCHAR(__func__))
252 Возвращает false
```

<a id="sym-882573"></a>

## UICVFXTestControllerBase::TryFinalizingVideoCapture

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerBase.cpp, строка 255 · function

```
bool UICVFXTestControllerBase::TryFinalizingVideoCapture(const bool bStopAutoContinue)
```

AST · строки 255–276

```
257 Если (IVideoRecordingSystem* const VideoRecordingSystem = IPlatformFeaturesModule::Get().GetVideoRecordingSystem())
259   Если (VideoRecordingSystem->GetRecordingState() != EVideoRecordingState::None)
261     Вызывает VideoRecordingSystem->FinalizeRecording(true, VideoRecordingTitle, FText::GetEmpty(), bStopAutoContinue)
263     Если (VideoRecordingSystem->GetRecordingState() == EVideoRecordingState::Finalizing)
265       Вызывает UE_LOGF(LogICVFXTest, Log, "AutoTest %ls: finalizing recording...", ANSI_TO_TCHAR(__func__))
266       Возвращает true
270 Иначе
272   Вызывает UE_LOGF(LogICVFXTest, Warning, "AutoTest %ls: video recording system is null.", ANSI_TO_TCHAR(__func__))
275 Возвращает false
```

<a id="sym-882574"></a>

## UICVFXTestControllerBase::OnPreWorldInitializeInternal

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerBase.cpp, строка 278 · function

```
void UICVFXTestControllerBase::OnPreWorldInitializeInternal(UWorld * World,const UWorld::InitializationValues IVS)
```

AST · строки 278–282

```
280 Вызывает TryEarlyExec(World)
281 Вызывает OnPreWorldInitialize(World)
```

<a id="sym-882575"></a>

## UICVFXTestControllerBase::TryEarlyExec

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerBase.cpp, строка 284 · function

```
void UICVFXTestControllerBase::TryEarlyExec(UWorld * const World)
```

AST · строки 284–312

```
286 Вызывает check(World)
288 Если (GEngine)
291   Объявляет — const TArray<FString>& DeferredCmds = GEngine->DeferredCommands;
292   Объявляет — TArray<int32> ExecutedIndices;
293   Цикл — for (int32 DeferredCmdIndex = 0; DeferredCmdIndex < DeferredCmds.Num(); ++DeferredCmdIndex)
296     Объявляет — const FString& DeferredCmd = DeferredCmds[DeferredCmdIndex];
297     Если (CmdsToExecEarly.ContainsByPredicate([&DeferredCmd](const FString& CmdToFind) { return DeferredCmd.StartsWith(CmdToFind); }))
299       Вызывает UE_LOGF(LogICVFXTest, Display, "%ls: executing '%ls' early.", ANSI_TO_TCHAR(__func__), *DeferredCmd)
300       Вызывает GEngine->Exec(World, *DeferredCmd)
301       Вызывает ExecutedIndices.Push(DeferredCmdIndex)
307   Цикл с условием — while (!ExecutedIndices.IsEmpty())
309     Вызывает GEngine->DeferredCommands.RemoveAt(ExecutedIndices.Pop())
```

<a id="sym-882576"></a>

## UICVFXTestControllerBase::TryEarlyExec::__anon70d970470102

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerBase.cpp, строка 297 · function

```
UICVFXTestControllerBase::TryEarlyExec::__anon70d970470102(const FString& CmdToFind)
```

Лямбда AST · строки 297–297

```
297 Захват лямбды — [&DeferredCmd]
297 Возвращает DeferredCmd.StartsWith(CmdToFind)
```

<a id="sym-882577"></a>

## UICVFXTestControllerBase::OnMemReportTimerExpired

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerBase.cpp, строка 314 · function

```
void UICVFXTestControllerBase::OnMemReportTimerExpired()
```

Передаёт управление ExecuteMemReport без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 314–317

```
316 Вызывает ExecuteMemReport()
```

<a id="sym-882578"></a>

## UICVFXTestControllerBase::OnMemReportIntervalChanged

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestControllerBase.cpp, строка 319 · function

```
void UICVFXTestControllerBase::OnMemReportIntervalChanged()
```

AST · строки 319–331

```
321 Если (MemReportTimerHandle.IsValid())
323   Если (UWorld* const World = GetWorld())
325     Если (World->GetTimerManager().GetTimerRate(MemReportTimerHandle) != ICVFXTest::CVarMemReportInterval->GetFloat())
327       Вызывает SetMemReportTimer()
```

<a id="sym-882579"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Private/ICVFXTestingModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,ICVFXTesting)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-882580"></a>

## FICVFXAutoTestState::FICVFXAutoTestState

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 42 · prototype

```
FICVFXAutoTestState::FICVFXAutoTestState()
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-882581"></a>

## FICVFXAutoTestState::FICVFXAutoTestState

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 43 · function

```
FICVFXAutoTestState::FICVFXAutoTestState(class UICVFXTestControllerAutoTest * const TestController)
```

AST · строки 43–43

```
43 Инициализирует — : Controller(TestController)
43 Пустое тело функции.
```

<a id="sym-882582"></a>

## FICVFXAutoTestState::~FICVFXAutoTestState

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 44 · function

```
FICVFXAutoTestState::~FICVFXAutoTestState()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-882583"></a>

## FICVFXAutoTestState::Start

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 46 · prototype

```
void FICVFXAutoTestState::Start(const EICVFXAutoTestState PrevState)
```

[Разбор связанной реализации](symbols-0883.md#sym-882512)

<a id="sym-882584"></a>

## FICVFXAutoTestState::End

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 47 · function

```
void FICVFXAutoTestState::End(const EICVFXAutoTestState NewState)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-882585"></a>

## FICVFXAutoTestState::Tick

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 48 · prototype

```
void FICVFXAutoTestState::Tick(const float TimeDelta)
```

[Разбор связанной реализации](symbols-0883.md#sym-882513)

<a id="sym-882586"></a>

## FICVFXAutoTestState::GetTestStateTime

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 50 · function

```
double FICVFXAutoTestState::GetTestStateTime() const
```

AST · строки 50–53

```
52 Возвращает TimeSinceStart
```

<a id="sym-882587"></a>

## UICVFXTestControllerAutoTest::GetStateName

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 68 · prototype

```
FString UICVFXTestControllerAutoTest::GetStateName(const EICVFXAutoTestState State) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882534)

<a id="sym-882588"></a>

## UICVFXTestControllerAutoTest::GetTestState

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 69 · prototype

```
FICVFXAutoTestState & UICVFXTestControllerAutoTest::GetTestState() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882535)

<a id="sym-882589"></a>

## UICVFXTestControllerAutoTest::SetTestState

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 70 · prototype

```
FICVFXAutoTestState & UICVFXTestControllerAutoTest::SetTestState(const EICVFXAutoTestState NewState)
```

[Разбор связанной реализации](symbols-0883.md#sym-882536)

<a id="sym-882590"></a>

## UICVFXTestControllerAutoTest::SetTestLocations

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 71 · prototype

```
void UICVFXTestControllerAutoTest::SetTestLocations(const TArray<AActor * > TestLocations)
```

[Разбор связанной реализации](symbols-0883.md#sym-882538)

<a id="sym-882591"></a>

## UICVFXTestControllerAutoTest::EndICVFXTest

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 72 · prototype

```
void UICVFXTestControllerAutoTest::EndICVFXTest(const int32 ExitCode=0)
```

[Разбор связанной реализации](symbols-0883.md#sym-882543)

<a id="sym-882592"></a>

## UICVFXTestControllerAutoTest::GetCurrentStateTime

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 74 · function

```
double UICVFXTestControllerAutoTest::GetCurrentStateTime() const
```

Возвращает результат GetTimeInCurrentState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает GetTimeInCurrentState()
```

<a id="sym-882593"></a>

## UICVFXTestControllerAutoTest::GetCurrentTestLocationIndex

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 79 · function

```
int32 UICVFXTestControllerAutoTest::GetCurrentTestLocationIndex() const
```

AST · строки 79–82

```
81 Возвращает CurrentTestLocationIndex
```

<a id="sym-882594"></a>

## UICVFXTestControllerAutoTest::GoToTestLocation

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 84 · prototype

```
void UICVFXTestControllerAutoTest::GoToTestLocation(int32 Index)
```

[Разбор связанной реализации](symbols-0883.md#sym-882537)

<a id="sym-882595"></a>

## UICVFXTestControllerAutoTest::GoToNextTestLocation

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 86 · function

```
void UICVFXTestControllerAutoTest::GoToNextTestLocation()
```

AST · строки 86–90

```
88 Операция — CurrentTestLocationIndex++
89 Вызывает GoToTestLocation(CurrentTestLocationIndex)
```

<a id="sym-882596"></a>

## UICVFXTestControllerAutoTest::NumTestLocations

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 92 · function

```
int32 UICVFXTestControllerAutoTest::NumTestLocations() const
```

Возвращает результат TestLocations.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает TestLocations.Num()
```

<a id="sym-882597"></a>

## UICVFXTestControllerAutoTest::SetInnerGPUIndex

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 97 · function

```
void UICVFXTestControllerAutoTest::SetInnerGPUIndex(int32 InGPUIndex)
```

Выполняет присваивание InnerGPUIndex из InGPUIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–100

```
99 Записывает в InnerGPUIndex значение InGPUIndex
```

<a id="sym-882598"></a>

## UICVFXTestControllerAutoTest::GetInnerGPUIndex

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 102 · function

```
int32 UICVFXTestControllerAutoTest::GetInnerGPUIndex() const
```

Возвращает результат InnerGPUIndex.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает InnerGPUIndex.load()
```

<a id="sym-882599"></a>

## UICVFXTestControllerAutoTest::InitializeLiveLink

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 107 · prototype

```
void UICVFXTestControllerAutoTest::InitializeLiveLink()
```

[Разбор связанной реализации](symbols-0883.md#sym-882539)

<a id="sym-882600"></a>

## UICVFXTestControllerAutoTest::UpdateInnerGPUIndex

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 108 · prototype

```
void UICVFXTestControllerAutoTest::UpdateInnerGPUIndex()
```

[Разбор связанной реализации](symbols-0883.md#sym-882541)

<a id="sym-882601"></a>

## UICVFXTestControllerAutoTest::UpdateTestLocations

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 109 · prototype

```
void UICVFXTestControllerAutoTest::UpdateTestLocations()
```

[Разбор связанной реализации](symbols-0883.md#sym-882542)

<a id="sym-882602"></a>

## UICVFXTestControllerAutoTest::OnInit

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 112 · prototype

```
void UICVFXTestControllerAutoTest::OnInit()
```

[Разбор связанной реализации](symbols-0883.md#sym-882545)

<a id="sym-882603"></a>

## UICVFXTestControllerAutoTest::OnPreMapChange

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 113 · prototype

```
void UICVFXTestControllerAutoTest::OnPreMapChange()
```

[Разбор связанной реализации](symbols-0883.md#sym-882546)

<a id="sym-882604"></a>

## UICVFXTestControllerAutoTest::OnTick

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 114 · prototype

```
void UICVFXTestControllerAutoTest::OnTick(float TimeDelta)
```

[Разбор связанной реализации](symbols-0883.md#sym-882547)

<a id="sym-882605"></a>

## UICVFXTestControllerAutoTest::BeginDestroy

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 115 · prototype

```
void UICVFXTestControllerAutoTest::BeginDestroy()
```

[Разбор связанной реализации](symbols-0883.md#sym-882548)

<a id="sym-882606"></a>

## UICVFXTestControllerAutoTest::UnbindAllDelegates

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 123 · prototype

```
void UICVFXTestControllerAutoTest::UnbindAllDelegates()
```

[Разбор связанной реализации](symbols-0883.md#sym-882544)

<a id="sym-882607"></a>

## UICVFXTestControllerAutoTest::OnPreWorldInitialize

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 129 · prototype

```
void UICVFXTestControllerAutoTest::OnPreWorldInitialize(UWorld * World)
```

Реализация для этой записи пока не установлена.

<a id="sym-882608"></a>

## UICVFXTestControllerAutoTest::OnWorldBeginPlay

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 132 · prototype

```
void UICVFXTestControllerAutoTest::OnWorldBeginPlay()
```

[Разбор связанной реализации](symbols-0883.md#sym-882551)

<a id="sym-882609"></a>

## UICVFXTestControllerAutoTest::OnGameStateSet

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 135 · prototype

```
void UICVFXTestControllerAutoTest::OnGameStateSet(AGameStateBase * const GameStateBase)
```

[Разбор связанной реализации](symbols-0883.md#sym-882550)

<a id="sym-882610"></a>

## UICVFXTestControllerAutoTest::OnSoakTimeChanged

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerAutoTest.h, строка 140 · prototype

```
void UICVFXTestControllerAutoTest::OnSoakTimeChanged()
```

[Разбор связанной реализации](symbols-0883.md#sym-882552)

<a id="sym-882611"></a>

## UICVFXTestControllerBase::UICVFXTestControllerBase

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerBase.h, строка 27 · prototype

```
UICVFXTestControllerBase::UICVFXTestControllerBase(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0883.md#sym-882554)

<a id="sym-882612"></a>

## UICVFXTestControllerBase::OnInit

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerBase.h, строка 31 · prototype

```
void UICVFXTestControllerBase::OnInit()
```

[Разбор связанной реализации](symbols-0883.md#sym-882555)

Комментарий исходника

```
~Begin UGauntletTestController Interface
```

<a id="sym-882613"></a>

## UICVFXTestControllerBase::OnTick

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerBase.h, строка 32 · prototype

```
void UICVFXTestControllerBase::OnTick(float TimeDelta)
```

[Разбор связанной реализации](symbols-0883.md#sym-882556)

<a id="sym-882614"></a>

## UICVFXTestControllerBase::OnStateChange

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerBase.h, строка 33 · prototype

```
void UICVFXTestControllerBase::OnStateChange(FName OldState,FName NewState)
```

[Разбор связанной реализации](symbols-0883.md#sym-882557)

<a id="sym-882615"></a>

## UICVFXTestControllerBase::BeginDestroy

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerBase.h, строка 34 · prototype

```
void UICVFXTestControllerBase::BeginDestroy()
```

[Разбор связанной реализации](symbols-0883.md#sym-882558)

<a id="sym-882616"></a>

## UICVFXTestControllerBase::EndICVFXTest

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerBase.h, строка 37 · prototype

```
void UICVFXTestControllerBase::EndICVFXTest(const int32 ExitCode=0)
```

[Разбор связанной реализации](symbols-0883.md#sym-882559)

<a id="sym-882617"></a>

## UICVFXTestControllerBase::UnbindAllDelegates

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerBase.h, строка 38 · prototype

```
void UICVFXTestControllerBase::UnbindAllDelegates()
```

[Разбор связанной реализации](symbols-0883.md#sym-882560)

<a id="sym-882618"></a>

## UICVFXTestControllerBase::GetRunCount

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerBase.h, строка 41 · prototype

```
uint32 UICVFXTestControllerBase::GetRunCount() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882561)

<a id="sym-882619"></a>

## UICVFXTestControllerBase::GetMaxRunCount

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerBase.h, строка 42 · prototype

```
uint32 UICVFXTestControllerBase::GetMaxRunCount() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882562)

<a id="sym-882620"></a>

## UICVFXTestControllerBase::GetRunsRemaining

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerBase.h, строка 43 · prototype

```
uint32 UICVFXTestControllerBase::GetRunsRemaining() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882563)

<a id="sym-882621"></a>

## UICVFXTestControllerBase::MarkRunComplete

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerBase.h, строка 44 · prototype

```
uint32 UICVFXTestControllerBase::MarkRunComplete()
```

[Разбор связанной реализации](symbols-0883.md#sym-882564)

<a id="sym-882622"></a>

## UICVFXTestControllerBase::RequestsFPSChart

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerBase.h, строка 46 · prototype

```
bool UICVFXTestControllerBase::RequestsFPSChart()
```

[Разбор связанной реализации](symbols-0883.md#sym-882565)

<a id="sym-882623"></a>

## UICVFXTestControllerBase::RequestsMemReport

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerBase.h, строка 47 · prototype

```
bool UICVFXTestControllerBase::RequestsMemReport()
```

[Разбор связанной реализации](symbols-0883.md#sym-882566)

<a id="sym-882624"></a>

## UICVFXTestControllerBase::RequestsVideoCapture

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerBase.h, строка 48 · prototype

```
bool UICVFXTestControllerBase::RequestsVideoCapture()
```

[Разбор связанной реализации](symbols-0883.md#sym-882567)

<a id="sym-882625"></a>

## UICVFXTestControllerBase::ConsoleCommand

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerBase.h, строка 50 · prototype

```
void UICVFXTestControllerBase::ConsoleCommand(const TCHAR * Cmd)
```

[Разбор связанной реализации](symbols-0883.md#sym-882568)

<a id="sym-882626"></a>

## UICVFXTestControllerBase::ExecuteMemReport

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerBase.h, строка 52 · prototype

```
void UICVFXTestControllerBase::ExecuteMemReport(const TOptional<FString> Args=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-0883.md#sym-882569)

<a id="sym-882627"></a>

## UICVFXTestControllerBase::SetMemReportTimer

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerBase.h, строка 53 · prototype

```
void UICVFXTestControllerBase::SetMemReportTimer(const TOptional<float> Interval=TOptional<float> ())
```

[Разбор связанной реализации](symbols-0883.md#sym-882570)

<a id="sym-882628"></a>

## UICVFXTestControllerBase::ClearMemReportTimer

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerBase.h, строка 54 · prototype

```
void UICVFXTestControllerBase::ClearMemReportTimer()
```

[Разбор связанной реализации](symbols-0883.md#sym-882571)

<a id="sym-882629"></a>

## UICVFXTestControllerBase::TryStartingVideoCapture

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerBase.h, строка 56 · prototype

```
bool UICVFXTestControllerBase::TryStartingVideoCapture()
```

[Разбор связанной реализации](symbols-0883.md#sym-882572)

<a id="sym-882630"></a>

## UICVFXTestControllerBase::TryFinalizingVideoCapture

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerBase.h, строка 57 · prototype

```
bool UICVFXTestControllerBase::TryFinalizingVideoCapture(const bool bStopAutoContinue=false)
```

[Разбор связанной реализации](symbols-0883.md#sym-882573)

<a id="sym-882631"></a>

## UICVFXTestControllerBase::OnPreWorldInitializeInternal

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerBase.h, строка 66 · prototype

```
void UICVFXTestControllerBase::OnPreWorldInitializeInternal(UWorld * World,const UWorld::InitializationValues IVS)
```

[Разбор связанной реализации](symbols-0883.md#sym-882574)

<a id="sym-882632"></a>

## UICVFXTestControllerBase::OnPreWorldInitialize

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerBase.h, строка 67 · function

```
void UICVFXTestControllerBase::OnPreWorldInitialize(UWorld * World)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-882633"></a>

## UICVFXTestControllerBase::TryEarlyExec

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerBase.h, строка 70 · prototype

```
void UICVFXTestControllerBase::TryEarlyExec(UWorld * const World)
```

[Разбор связанной реализации](symbols-0883.md#sym-882575)

<a id="sym-882634"></a>

## UICVFXTestControllerBase::OnMemReportTimerExpired

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerBase.h, строка 96 · prototype

```
void UICVFXTestControllerBase::OnMemReportTimerExpired()
```

[Разбор связанной реализации](symbols-0883.md#sym-882577)

<a id="sym-882635"></a>

## UICVFXTestControllerBase::OnMemReportIntervalChanged

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/Public/ICVFXTestControllerBase.h, строка 99 · prototype

```
void UICVFXTestControllerBase::OnMemReportIntervalChanged()
```

[Разбор связанной реализации](symbols-0883.md#sym-882578)

<a id="sym-882636"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLensComponent,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-882637"></a>

## ULensComponent::ULensComponent

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 24 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS ULensComponent::ULensComponent()
```

AST · строки 24–32

```
26 Записывает в PrimaryComponentTick.bCanEverTick значение true
27 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение true
30 Записывает в PrimaryComponentTick.TickGroup значение ETickingGroup::TG_DuringPhysics
31 Записывает в bTickInEditor значение true
```

<a id="sym-882638"></a>

## ULensComponent::OnRegister

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 35 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void ULensComponent::OnRegister()
```

AST · строки 35–69

```
37 Вызывает Super::OnRegister()
39 Вызывает InitDefaultCamera()
43 Вызывает CreateDistortionHandler()
47 Объявляет — ILiveLinkComponentsModule& LiveLinkComponentsModule = FModuleManager::GetModuleChecked<ILiveLinkComponentsModule>(TEXT("LiveLinkComponents"));
48 Если (!LiveLinkComponentsModule.OnLiveLinkComponentRegistered().IsBoundToObject(this))
50   Вызывает LiveLinkComponentsModule.OnLiveLinkComponentRegistered().AddUObject(this, &ULensComponent::OnLiveLinkComponentRegistered)
54 Объявляет — TInlineComponentArray<ULiveLinkComponentController*> LiveLinkComponents;
55 Если (AActor* Owner = GetOwner())
57   Вызывает Owner->GetComponents(LiveLinkComponents)
60 Перебор — for (ULiveLinkComponentController* LiveLinkComponent : LiveLinkComponents)
62   Вызывает AddTickPrerequisiteComponent(LiveLinkComponent)
64   Если (!LiveLinkComponent->OnLiveLinkControllersTicked().IsBoundToObject(this))
66     Вызывает LiveLinkComponent->OnLiveLinkControllersTicked().AddUObject(this, &ULensComponent::ProcessLiveLinkData)
```

<a id="sym-882639"></a>

## ULensComponent::OnUnregister

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 71 · function

```
void ULensComponent::OnUnregister()
```

AST · строки 71–88

```
73 Вызывает Super::OnUnregister()
75 Объявляет — ILiveLinkComponentsModule& LiveLinkComponentsModule = FModuleManager::GetModuleChecked<ILiveLinkComponentsModule>(TEXT("LiveLinkComponents"));
76 Вызывает LiveLinkComponentsModule.OnLiveLinkComponentRegistered().RemoveAll(this)
78 Объявляет — TInlineComponentArray<ULiveLinkComponentController*> LiveLinkComponents;
79 Если (AActor* Owner = GetOwner())
81   Вызывает Owner->GetComponents(LiveLinkComponents)
84 Перебор — for (ULiveLinkComponentController* LiveLinkComponent : LiveLinkComponents)
86   Вызывает LiveLinkComponent->OnLiveLinkControllersTicked().RemoveAll(this)
```

<a id="sym-882640"></a>

## ULensComponent::TickComponent

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 90 · function

```
void ULensComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 90–267

```
92 Если (UCineCameraComponent* const CineCameraComponent = Cast<UCineCameraComponent>(TargetCameraComponent.GetComponent(GetOwner())))
95   Если (CineCameraComponent->CurrentFocalLength != LastFocalLength)
98     Если (EvaluationMode != EFIZEvaluationMode::UseRecordedValues)
100       Записывает в OriginalFocalLength значение CineCameraComponent->CurrentFocalLength
105   Вызывает UpdateLensFileEvaluationInputs(CineCameraComponent)
108   Если (bApplyNodalOffsetOnTick)
110     Вызывает ApplyNodalOffset()
113   Объявляет — ULensFile* LensFile = LensFilePicker.GetLensFile();
115   Вызывает UpdateCameraFilmback(CineCameraComponent)
117   Вызывает EvaluateFocalLength(CineCameraComponent)
120   Записывает в bWasDistortionEvaluated значение false
121   Объявляет — TObjectPtr<ULensDistortionModelHandlerBase> LensDistortionHandler = LensDistortionHandlerMap.FindRef(LensModel);
123   Объявляет — FDisplacementMapBlendingParams BlendState;
125   Если (LensDistortionHandler)
127     Выбор ветви — switch (DistortionStateSource)
129       Ветка EDistortionSource::LensFile
131         Если (!LensFile || !EvalInputs.bIsValid)
133           Выходит из ближайшего цикла или switch — break;
136         Вызывает LensFile->EvaluateDistortionData(EvalInputs.Focus, EvalInputs.Zoom, FVector2D(EvalInputs.Filmback.SensorWidth, EvalInputs.Filmback.SensorHeight), LensDistortionHandler)
138         Записывает в DistortionState значение LensDistortionHandler->GetCurrentDistortionState()
140         Вызывает LensFile->GetBlendState(EvalInputs.Focus, EvalInputs.Zoom, FVector2D(EvalInputs.Filmback.SensorWidth, EvalInputs.Filmback.SensorHeight), BlendState)
143         Если (bScaleOverscan)
145           Объявляет — const float ScaledOverscanFactor = ((LensDistortionHandler->GetOverscanFactor() - 1.0f) * OverscanMultiplier) + 1.0f;
146           Вызывает LensDistortionHandler->SetOverscanFactor(ScaledOverscanFactor)
149         Записывает в bWasDistortionEvaluated значение true
150         Выходит из ближайшего цикла или switch — break;
152       Ветка EDistortionSource::LiveLinkLensSubject
157       Ветка EDistortionSource::Manual
159         Вызывает LensDistortionHandler->SetDistortionState(DistortionState)
160         Вызывает LensDistortionHandler->SetCameraFilmback(CineCameraComponent->Filmback)
162         Записывает в BlendState.States[0] значение DistortionState
163         Записывает в BlendState.BlendType значение EDisplacementMapBlendType::OneFocusOneZoom
166         Объявляет — float OverscanFactor = LensDistortionHandler->ComputeOverscanFactor();
168         Если (bScaleOverscan)
170           Записывает в OverscanFactor значение ((OverscanFactor - 1.0f) * OverscanMultiplier) + 1.0f
172         Вызывает LensDistortionHandler->SetOverscanFactor(OverscanFactor)
175         Вызывает LensDistortionHandler->ProcessCurrentDistortion()
177         Записывает в bWasDistortionEvaluated значение true
178         Выходит из ближайшего цикла или switch — break;
180       Ветка default
182         Вызывает ensureMsgf(false, TEXT("Unhandled EDistortionSource type. Update this switch statement."))
183         Выходит из ближайшего цикла или switch — break;
188   Если (bApplyDistortion)
190     Если (LensDistortionHandler && bWasDistortionEvaluated)
192       Объявляет — const EDistortionRenderingMode ResolvedRenderingMode = GetDistortionRenderingMode();
195       Если (bIsDistortionSetup && ResolvedRenderingMode != LastAppliedRenderingMode)
198         Вызывает CleanupDistortion(CineCameraComponent)
201       Если (ResolvedRenderingMode == EDistortionRenderingMode::PostProcessMaterial)
204         Объявляет — UMaterialInstanceDynamic* NewDistortionMID = LensDistortionHandler->GetDistortionMID();
207         Если (LastDistortionMID != NewDistortionMID)
209           Вызывает CineCameraComponent->RemoveBlendable(LastDistortionMID)
210           Вызывает CineCameraComponent->AddOrUpdateBlendable(NewDistortionMID)
214         Записывает в LastDistortionMID значение NewDistortionMID
216         Записывает в bIsDistortionSetup значение true
217         Записывает в LastAppliedRenderingMode значение ResolvedRenderingMode
219       Иначе
219         Если (ResolvedRenderingMode == EDistortionRenderingMode::TemporalSuperResolution || ResolvedRenderingMode == EDistortionRenderingMode::PassAfterTonemap)
221           Если (UCameraCalibrationSubsystem* SubSystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>())
223             Если (ACameraActor* CameraActor = Cast<ACameraActor>(GetOwner()))
225               Вызывает SubSystem->SetLensDistortionSVEState(CameraActor, BlendState, LensDistortionHandler, ResolvedRenderingMode)
229           Записывает в bIsDistortionSetup значение true
230           Записывает в LastAppliedRenderingMode значение ResolvedRenderingMode
234       Если (bOverrideCameraOverscan)
236         Объявляет — const float DesiredOverscan = FMath::Clamp(LensDistortionHandler->GetOverscanFactor() - 1.0f, 0.0f, 1.0f);
237         Записывает в CineCameraComponent->Overscan значение DesiredOverscan
240         Вызывает LensDistortionHandler->SetOverscanFactor(CineCameraComponent->Overscan + 1.0f)
242         Записывает в CineCameraComponent->bCropOverscan значение (ResolvedRenderingMode == EDistortionRenderingMode::TemporalSuperResolution)
245     Иначе
247       Вызывает CleanupDistortion(CineCameraComponent)
250   Иначе
253     Если (EvaluationMode == EFIZEvaluationMode::UseRecordedValues)
255       Записывает в CineCameraComponent->CurrentFocalLength значение OriginalFocalLength
258     Вызывает CleanupDistortion(CineCameraComponent)
261   Записывает в LastFocalLength значение CineCameraComponent->CurrentFocalLength
264 Записывает в bWasLiveLinkFIZUpdated значение false
266 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
```

<a id="sym-882641"></a>

## ULensComponent::DestroyComponent

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 269 · function

```
void ULensComponent::DestroyComponent(bool bPromoteChildren)
```

AST · строки 269–277

```
271 Вызывает Super::DestroyComponent(bPromoteChildren)
273 Если (UCineCameraComponent* const CineCameraComponent = Cast<UCineCameraComponent>(TargetCameraComponent.GetComponent(GetOwner())))
275   Вызывает CleanupDistortion(CineCameraComponent)
```

<a id="sym-882642"></a>

## ULensComponent::PostDuplicate

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 279 · function

```
void ULensComponent::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 279–284

```
281 Вызывает Super::PostDuplicate(bDuplicateForPIE)
283 Вызывает InitDefaultCamera()
```

<a id="sym-882643"></a>

## ULensComponent::PostEditImport

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 286 · function

```
void ULensComponent::PostEditImport()
```

AST · строки 286–291

```
288 Вызывает Super::PostEditImport()
290 Вызывает InitDefaultCamera()
```

<a id="sym-882644"></a>

## ULensComponent::PostLoad

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 293 · function

```
void ULensComponent::PostLoad()
```

AST с фрагментами · строки 293–337

```
295 Вызывает Super::PostLoad()
298 Вызывает CreateDistortionHandler()
300 Если (bIsDistortionSetup)
302   Если (UCineCameraComponent* const CineCameraComponent = Cast<UCineCameraComponent>(TargetCameraComponent.GetComponent(GetOwner())))
304     Вызывает CleanupDistortion(CineCameraComponent)
306   Записывает в bIsDistortionSetup значение false
310 Записывает в WeakCachedLensFile значение LensFilePicker.GetLensFile()
312 Если (ULensFile* const LensFile = WeakCachedLensFile.Get())
314   Если (!LensFile->OnLensFileModelChanged().IsBoundToObject(this))
316     Вызывает LensFile->OnLensFileModelChanged().AddUObject(this, &ULensComponent::OnLensFileModelChanged)
320 Ветка препроцессора — #if WITH_EDITOR
321   Объявляет — const int32 UE5MainVersion = GetLinkerCustomVersion(FUE5MainStreamObjectVersion::GUID);
322   Если (UE5MainVersion < FUE5MainStreamObjectVersion::LensComponentNodalOffset)
325     Если (UCineCameraComponent* const CineCameraComponent = Cast<UCineCameraComponent>(TargetCameraComponent.GetComponent(GetOwner())))
327       Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
333       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-882645"></a>

## ULensComponent::Serialize

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 339 · function

```
void ULensComponent::Serialize(FArchive & Ar)
```

AST · строки 339–356

```
341 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
343 Ветка препроцессора — #if WITH_EDITOR
344   Если (Ar.IsLoading())
347     Если ((Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::LensComponentDefaultToDistortionSVE) && !GetArchetype()->IsInBlueprint())
350       Записывает в DistortionRenderingMode значение EDistortionRenderingMode::PostProcessMaterial
355 Вызывает Super::Serialize(Ar)
```

<a id="sym-882646"></a>

## ULensComponent::PostEditChangeProperty

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 359 · function

```
void ULensComponent::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 359–402

```
361 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != NULL) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
363 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ULensComponent, bApplyDistortion))
365   Вызывает SetApplyDistortion(bApplyDistortion)
367 Иначе
367   Если (PropertyName == GET_MEMBER_NAME_CHECKED(ULensComponent, DistortionRenderingMode))
369     Если (UCineCameraComponent* const CineCameraComponent = Cast<UCineCameraComponent>(TargetCameraComponent.GetComponent(GetOwner())))
371       Вызывает CleanupDistortion(CineCameraComponent)
374   Иначе
374     Если (PropertyName == GET_MEMBER_NAME_CHECKED(ULensComponent, TargetCameraComponent))
377       Если (LastCameraComponent)
379         Вызывает CleanupDistortion(LastCameraComponent)
382       Записывает в LastCameraComponent значение Cast<UCineCameraComponent>(TargetCameraComponent.GetComponent(GetOwner()))
384     Иначе
384       Если (PropertyName == GET_MEMBER_NAME_CHECKED(FLensFilePicker, LensFile))
386         Вызывает SetLensFilePicker(LensFilePicker)
388       Иначе
388         Если (PropertyName == GET_MEMBER_NAME_CHECKED(ULensComponent, LensModel))
390           Вызывает SetLensModel(LensModel)
392         Иначе
392           Если (PropertyName == GET_MEMBER_NAME_CHECKED(ULensComponent, DistortionStateSource))
394             Вызывает SetDistortionSource(DistortionStateSource)
396           Иначе
396             Если (PropertyName == GET_MEMBER_NAME_CHECKED(ULensComponent, bOverrideCameraOverscan))
398               Вызывает SetOverrideCameraOverscan(bOverrideCameraOverscan)
401 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-882647"></a>

## ULensComponent::ReapplyNodalOffset

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 405 · function

```
void ULensComponent::ReapplyNodalOffset()
```

AST · строки 405–431

```
408 Объявляет — TInlineComponentArray<USceneComponent*> SceneComponents;
409 Если (AActor* Owner = GetOwner())
411   Вызывает Owner->GetComponents(SceneComponents)
414 Перебор — for (USceneComponent* SceneComponent : SceneComponents)
416   Если (SceneComponent->GetName() == TrackedComponentName)
418     Записывает в TrackedComponent значение SceneComponent
419     Выходит из ближайшего цикла или switch — break;
423 Если (TrackedComponent.IsValid())
426   Вызывает TrackedComponent->SetRelativeTransform(GetOriginalTrackedComponentTransform())
429   Вызывает ApplyNodalOffset()
```

<a id="sym-882648"></a>

## ULensComponent::ApplyNodalOffset

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 433 · function

```
void ULensComponent::ApplyNodalOffset()
```

AST · строки 433–467

```
436 Если (!TrackedComponent.IsValid())
438   Завершает вызов без значения
442 Если ((EvaluationMode == EFIZEvaluationMode::DoNotEvaluate) || !EvalInputs.bIsValid)
444   Завершает вызов без значения
448 Объявляет — ULensFile* LensFile = LensFilePicker.GetLensFile();
449 Если (!LensFile)
451   Завершает вызов без значения
454 Объявляет — FNodalPointOffset Offset;
455 Вызывает LensFile->EvaluateNodalPointOffset(EvalInputs.Focus, EvalInputs.Zoom, Offset)
458 Вызывает SetOriginalTrackedComponentTransform(TrackedComponent.Get()->GetRelativeTransform())
460 Вызывает TrackedComponent.Get()->AddLocalOffset(Offset.LocationOffset)
461 Вызывает TrackedComponent.Get()->AddLocalRotation(Offset.RotationOffset)
463 Записывает в bWasNodalOffsetAppliedThisTick значение true
466 Вызывает TrackedComponent.Reset()
```

<a id="sym-882649"></a>

## ULensComponent::ApplyNodalOffset

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 469 · function

```
void ULensComponent::ApplyNodalOffset(USceneComponent * ComponentToOffset,bool bUseManualInputs,float ManualFocusInput,float ManualZoomInput)
```

AST · строки 469–506

```
471 Записывает в bApplyNodalOffsetOnTick значение false
474 Если (!ComponentToOffset)
476   Завершает вызов без значения
480 Объявляет — ULensFile* LensFile = LensFilePicker.GetLensFile();
481 Если (!LensFile)
483   Завершает вызов без значения
486 Объявляет — FNodalPointOffset Offset;
487 Если (bUseManualInputs)
489   Вызывает LensFile->EvaluateNodalPointOffset(ManualFocusInput, ManualZoomInput, Offset)
491 Иначе
493   Если (!EvalInputs.bIsValid)
495     Завершает вызов без значения
498   Вызывает LensFile->EvaluateNodalPointOffset(EvalInputs.Focus, EvalInputs.Zoom, Offset)
502 Вызывает SetOriginalTrackedComponentTransform(ComponentToOffset->GetRelativeTransform())
504 Вызывает ComponentToOffset->AddLocalOffset(Offset.LocationOffset)
505 Вызывает ComponentToOffset->AddLocalRotation(Offset.RotationOffset)
```

<a id="sym-882650"></a>

## ULensComponent::GetOriginalTrackedComponentTransform

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 508 · function

```
FTransform ULensComponent::GetOriginalTrackedComponentTransform()
```

AST · строки 508–519

```
510 Вызывает OriginalTrackedComponentTransform.SetLocation(OriginalTrackedComponentLocation)
512 Объявляет — FRotator TrackedRotator;
513 Записывает в TrackedRotator.Pitch значение OriginalTrackedComponentRotation.Y
514 Записывает в TrackedRotator.Yaw значение OriginalTrackedComponentRotation.Z
515 Записывает в TrackedRotator.Roll значение OriginalTrackedComponentRotation.X
517 Вызывает OriginalTrackedComponentTransform.SetRotation(TrackedRotator.Quaternion())
518 Возвращает OriginalTrackedComponentTransform
```

<a id="sym-882651"></a>

## ULensComponent::SetOriginalTrackedComponentTransform

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 521 · function

```
void ULensComponent::SetOriginalTrackedComponentTransform(const FTransform & NewTransform)
```

AST · строки 521–530

```
523 Записывает в OriginalTrackedComponentTransform значение NewTransform
524 Записывает в OriginalTrackedComponentLocation значение NewTransform.GetLocation()
526 Объявляет — FRotator NewRotator = NewTransform.GetRotation().Rotator();
527 Записывает в OriginalTrackedComponentRotation.X значение NewRotator.Roll
528 Записывает в OriginalTrackedComponentRotation.Y значение NewRotator.Pitch
529 Записывает в OriginalTrackedComponentRotation.Z значение NewRotator.Yaw
```

<a id="sym-882652"></a>

## ULensComponent::RestoreCameraOverscanDefaults

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 532 · function

```
void ULensComponent::RestoreCameraOverscanDefaults()
```

AST · строки 532–543

```
534 Объявляет — const UCineCameraComponent* CDO = UCineCameraComponent::StaticClass()->GetDefaultObject<UCineCameraComponent>();
535 Объявляет — UCineCameraComponent* CineCameraComponent = Cast<UCineCameraComponent>(TargetCameraComponent.GetComponent(GetOwner()));
537 Если (IsValid(CineCameraComponent))
539   Вызывает CineCameraComponent->Modify()
540   Записывает в CineCameraComponent->Overscan значение CDO->Overscan
541   Записывает в CineCameraComponent->bCropOverscan значение CDO->bCropOverscan
```

<a id="sym-882653"></a>

## ULensComponent::EvaluateFocalLength

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 545 · function

```
void ULensComponent::EvaluateFocalLength(UCineCameraComponent * CineCameraComponent)
```

AST · строки 545–579

```
547 Объявляет — FFocalLengthInfo FocalLengthInfo;
548 Объявляет — ULensFile* LensFile = LensFilePicker.GetLensFile();
549 Если (LensFile && EvalInputs.bIsValid && LensFile->EvaluateFocalLength(EvalInputs.Focus, EvalInputs.Zoom, FocalLengthInfo))
552   Объявляет — const FVector2D FxFyScale = FVector2D(LensFile->LensInfo.SensorDimensions.X / EvalInputs.Filmback.SensorWidth, LensFile->LensInfo.SensorDimensions.Y / EvalInputs.Filmback.SensorHeight);
553   Записывает в FocalLengthInfo.FxFy значение FocalLengthInfo.FxFy * FxFyScale
555   Если ((FocalLengthInfo.FxFy.X > UE_KINDA_SMALL_NUMBER) && (FocalLengthInfo.FxFy.Y > UE_KINDA_SMALL_NUMBER))
566     Объявляет — const float NewFocalLength = FocalLengthInfo.FxFy.X * EvalInputs.Filmback.SensorWidth * LensFile->LensInfo.SqueezeFactor;
571     Записывает в CineCameraComponent->LensSettings.MinFocalLength значение FMath::Max(FMath::Min(CineCameraComponent->LensSettings.MinFocalLength, NewFocalLength), 0.01)
572     Записывает в CineCameraComponent->LensSettings.MaxFocalLength значение FMath::Max(FMath::Max(CineCameraComponent->LensSettings.MaxFocalLength, NewFocalLength), 0.01)
574     Вызывает CineCameraComponent->SetCurrentFocalLength(NewFocalLength)
576     Записывает в OriginalFocalLength значение NewFocalLength
```

<a id="sym-882654"></a>

## ULensComponent::GetLensFilePicker

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 581 · function

```
FLensFilePicker ULensComponent::GetLensFilePicker() const
```

AST · строки 581–584

```
583 Возвращает LensFilePicker
```

<a id="sym-882655"></a>

## ULensComponent::GetLensFile

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 586 · function

```
ULensFile * ULensComponent::GetLensFile() const
```

Возвращает результат LensFilePicker.GetLensFile без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 586–589

```
588 Возвращает LensFilePicker.GetLensFile()
```

<a id="sym-882656"></a>

## ULensComponent::SetLensFilePicker

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 591 · function

```
void ULensComponent::SetLensFilePicker(FLensFilePicker LensFile)
```

AST · строки 591–620

```
593 Записывает в LensFilePicker значение LensFile
595 Если (ULensFile* const CachedLensFile = WeakCachedLensFile.Get())
597   Вызывает CachedLensFile->OnLensFileModelChanged().RemoveAll(this)
600 Записывает в WeakCachedLensFile значение LensFilePicker.GetLensFile()
601 Если (ULensFile* const NewLensFile = WeakCachedLensFile.Get())
603   Если (!NewLensFile->OnLensFileModelChanged().IsBoundToObject(this))
605     Вызывает NewLensFile->OnLensFileModelChanged().AddUObject(this, &ULensComponent::OnLensFileModelChanged)
609 Если (DistortionStateSource == EDistortionSource::LensFile)
611   Если (ULensFile* const NewLensFile = LensFilePicker.GetLensFile())
613     Вызывает SetLensModel(NewLensFile->LensInfo.LensModel)
615   Иначе
617     Вызывает ClearDistortionState()
```

<a id="sym-882657"></a>

## ULensComponent::SetLensFile

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 622 · function

```
void ULensComponent::SetLensFile(ULensFile * Lens)
```

AST · строки 622–630

```
625 Объявляет — FLensFilePicker NewLensFilePicker;
626 Записывает в NewLensFilePicker.bUseDefaultLensFile значение false
627 Записывает в NewLensFilePicker.LensFile значение Lens
629 Вызывает SetLensFilePicker(NewLensFilePicker)
```

<a id="sym-882658"></a>

## ULensComponent::GetFIZEvaluationMode

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 632 · function

```
EFIZEvaluationMode ULensComponent::GetFIZEvaluationMode() const
```

AST · строки 632–635

```
634 Возвращает EvaluationMode
```

<a id="sym-882659"></a>

## ULensComponent::SetFIZEvaluationMode

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 637 · function

```
void ULensComponent::SetFIZEvaluationMode(EFIZEvaluationMode Mode)
```

Выполняет присваивание EvaluationMode из Mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 637–640

```
639 Записывает в EvaluationMode значение Mode
```

<a id="sym-882660"></a>

## ULensComponent::GetOverscanMultiplier

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 642 · function

```
float ULensComponent::GetOverscanMultiplier() const
```

AST · строки 642–649

```
644 Если (bScaleOverscan)
646   Возвращает OverscanMultiplier
648 Возвращает 1.0f
```

<a id="sym-882661"></a>

## ULensComponent::SetOverscanMultiplier

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 651 · function

```
void ULensComponent::SetOverscanMultiplier(float Multiplier)
```

AST · строки 651–655

```
653 Записывает в bScaleOverscan значение true
654 Записывает в OverscanMultiplier значение Multiplier
```

<a id="sym-882662"></a>

## ULensComponent::GetFilmbackOverrideSetting

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 657 · function

```
EFilmbackOverrideSource ULensComponent::GetFilmbackOverrideSetting() const
```

AST · строки 657–660

```
659 Возвращает FilmbackOverride
```

<a id="sym-882663"></a>

## ULensComponent::SetFilmbackOverrideSetting

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 662 · function

```
void ULensComponent::SetFilmbackOverrideSetting(EFilmbackOverrideSource Setting)
```

Выполняет присваивание FilmbackOverride из Setting. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 662–665

```
664 Записывает в FilmbackOverride значение Setting
```

<a id="sym-882664"></a>

## ULensComponent::GetCroppedFilmback

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 667 · function

```
FCameraFilmbackSettings ULensComponent::GetCroppedFilmback() const
```

AST · строки 667–670

```
669 Возвращает CroppedFilmback
```

<a id="sym-882665"></a>

## ULensComponent::SetCroppedFilmback

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 672 · function

```
void ULensComponent::SetCroppedFilmback(FCameraFilmbackSettings Filmback)
```

Выполняет присваивание CroppedFilmback из Filmback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 672–675

```
674 Записывает в CroppedFilmback значение Filmback
```

<a id="sym-882666"></a>

## ULensComponent::GetLensFileEvaluationInputs

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 677 · function

```
const FLensFileEvaluationInputs & ULensComponent::GetLensFileEvaluationInputs() const
```

Границы Ctags · строки 677–680

```
679 Возвращает EvalInputs
```

<a id="sym-882667"></a>

## ULensComponent::SetLensFileEvaluationInputs

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 682 · function

```
void ULensComponent::SetLensFileEvaluationInputs(float InFocus,float InZoom)
```

AST · строки 682–687

```
684 Записывает в EvalInputs.Focus значение InFocus
685 Записывает в EvalInputs.Zoom значение InZoom
686 Записывает в EvalInputs.bIsValid значение true
```

<a id="sym-882668"></a>

## ULensComponent::ShouldApplyNodalOffsetOnTick

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 689 · function

```
bool ULensComponent::ShouldApplyNodalOffsetOnTick() const
```

AST · строки 689–692

```
691 Возвращает bApplyNodalOffsetOnTick
```

<a id="sym-882669"></a>

## ULensComponent::SetApplyNodalOffsetOnTick

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 694 · function

```
void ULensComponent::SetApplyNodalOffsetOnTick(bool bApplyNodalOffset)
```

Выполняет присваивание bApplyNodalOffsetOnTick из bApplyNodalOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 694–697

```
696 Записывает в bApplyNodalOffsetOnTick значение bApplyNodalOffset
```

<a id="sym-882670"></a>

## ULensComponent::WasNodalOffsetAppliedThisTick

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 699 · function

```
bool ULensComponent::WasNodalOffsetAppliedThisTick() const
```

AST · строки 699–702

```
701 Возвращает bWasNodalOffsetAppliedThisTick
```

<a id="sym-882671"></a>

## ULensComponent::WasDistortionEvaluated

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 704 · function

```
bool ULensComponent::WasDistortionEvaluated() const
```

AST · строки 704–707

```
706 Возвращает bWasDistortionEvaluated
```

<a id="sym-882672"></a>

## ULensComponent::GetOriginalFocalLength

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 709 · function

```
float ULensComponent::GetOriginalFocalLength() const
```

AST · строки 709–712

```
711 Возвращает OriginalFocalLength
```

<a id="sym-882673"></a>

## ULensComponent::GetLensModel

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 714 · function

```
TSubclassOf<ULensModel> ULensComponent::GetLensModel() const
```

AST · строки 714–717

```
716 Возвращает LensModel
```

<a id="sym-882674"></a>

## ULensComponent::SetLensModel

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 719 · function

```
void ULensComponent::SetLensModel(TSubclassOf<ULensModel> Model)
```

AST · строки 719–735

```
721 Записывает в LensModel значение Model
723 Если (LensModel)
725   Вызывает LensModel->GetDefaultObject<ULensModel>()->GetDefaultParameterArray(DistortionState.DistortionInfo.Parameters)
727   Вызывает CreateDistortionHandler()
729 Иначе
731   Вызывает DistortionState.DistortionInfo.Parameters.Empty()
734 Вызывает OnLensComponentModelChangedDelegate.Broadcast(LensModel)
```

<a id="sym-882675"></a>

## ULensComponent::OnLensFileModelChanged

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 737 · function

```
void ULensComponent::OnLensFileModelChanged(const TSubclassOf<ULensModel> & Model)
```

AST · строки 737–743

```
739 Если (DistortionStateSource == EDistortionSource::LensFile)
741   Вызывает SetLensModel(Model)
```

<a id="sym-882676"></a>

## ULensComponent::GetDistortionState

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 745 · function

```
FLensDistortionState ULensComponent::GetDistortionState() const
```

AST · строки 745–748

```
747 Возвращает DistortionState
```

<a id="sym-882677"></a>

## ULensComponent::SetDistortionState

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 750 · function

```
void ULensComponent::SetDistortionState(FLensDistortionState State)
```

Выполняет присваивание DistortionState из State. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 750–753

```
752 Записывает в DistortionState значение State
```

<a id="sym-882678"></a>

## ULensComponent::GetDistortionSource

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 755 · function

```
EDistortionSource ULensComponent::GetDistortionSource() const
```

AST · строки 755–758

```
757 Возвращает DistortionStateSource
```

<a id="sym-882679"></a>

## ULensComponent::SetDistortionSource

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 760 · function

```
void ULensComponent::SetDistortionSource(EDistortionSource Source)
```

AST · строки 760–774

```
762 Записывает в DistortionStateSource значение Source
765 Если (DistortionStateSource == EDistortionSource::LensFile)
767   Если (ULensFile* LensFile = LensFilePicker.GetLensFile())
769     Вызывает SetLensModel(LensFile->LensInfo.LensModel)
773 Вызывает ClearDistortionState()
```

<a id="sym-882680"></a>

## ULensComponent::ShouldApplyDistortion

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 776 · function

```
bool ULensComponent::ShouldApplyDistortion() const
```

AST · строки 776–779

```
778 Возвращает bApplyDistortion
```

<a id="sym-882681"></a>

## ULensComponent::SetApplyDistortion

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 781 · function

```
void ULensComponent::SetApplyDistortion(bool bApply)
```

AST · строки 781–794

```
783 Записывает в bApplyDistortion значение bApply
785 Если (bApplyDistortion == false)
787   Если (UCineCameraComponent* const CineCameraComponent = Cast<UCineCameraComponent>(TargetCameraComponent.GetComponent(GetOwner())))
789     Вызывает CleanupDistortion(CineCameraComponent)
792   Вызывает RestoreCameraOverscanDefaults()
```

<a id="sym-882682"></a>

## ULensComponent::GetOverrideCameraOverscan

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 796 · function

```
bool ULensComponent::GetOverrideCameraOverscan() const
```

AST · строки 796–799

```
798 Возвращает bOverrideCameraOverscan
```

<a id="sym-882683"></a>

## ULensComponent::SetOverrideCameraOverscan

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 801 · function

```
void ULensComponent::SetOverrideCameraOverscan(bool bOverride)
```

AST · строки 801–809

```
803 Записывает в bOverrideCameraOverscan значение bOverride
805 Если (bOverrideCameraOverscan == false)
807   Вызывает RestoreCameraOverscanDefaults()
```

<a id="sym-882684"></a>

## ULensComponent::GetLensDistortionHandler

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 811 · function

```
ULensDistortionModelHandlerBase * ULensComponent::GetLensDistortionHandler() const
```

Возвращает результат LensDistortionHandlerMap.FindRef с аргументами LensModel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 811–814

```
813 Возвращает LensDistortionHandlerMap.FindRef(LensModel)
```

<a id="sym-882685"></a>

## ULensComponent::GetDistortionRenderingMode

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 816 · function

```
EDistortionRenderingMode ULensComponent::GetDistortionRenderingMode() const
```

AST · строки 816–845

```
819 Если (DistortionRenderingMode != EDistortionRenderingMode::Preferred)
821   Возвращает DistortionRenderingMode
825 Объявляет — const ULensDistortionModelHandlerBase* LensDistortionHandler = LensDistortionHandlerMap.FindRef(LensModel);
826 Если (LensDistortionHandler)
829   Объявляет — const EDistortionRenderingMode PreferredMode = LensDistortionHandler->GetPreferredRenderingMode();
832   Если (PreferredMode == EDistortionRenderingMode::Preferred)
835     Возвращает LensDistortionHandler->IsForwardDistorting() ? EDistortionRenderingMode::TemporalSuperResolution : EDistortionRenderingMode::PassAfterTonemap
840   Возвращает PreferredMode
844 Возвращает EDistortionRenderingMode::PassAfterTonemap
```

<a id="sym-882686"></a>

## ULensComponent::GetDistortionHandlerPicker

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 848 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FDistortionHandlerPicker ULensComponent::GetDistortionHandlerPicker() const
```

AST · строки 848–855

```
850 Ветка препроцессора — #if WITH_EDITOR
851   Возвращает DistortionSource_DEPRECATED
852   Ветка препроцессора — #else
853     Возвращает FDistortionHandlerPicker()
```

<a id="sym-882687"></a>

## ULensComponent::InitDefaultCamera

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 858 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void ULensComponent::InitDefaultCamera()
```

AST · строки 858–876

```
860 Объявляет — UCineCameraComponent* TargetCamera = Cast<UCineCameraComponent>(TargetCameraComponent.GetComponent(GetOwner()));
861 Если (!TargetCamera)
864   Объявляет — TInlineComponentArray<UCineCameraComponent*> CineCameraComponents;
865   Если (AActor* Owner = GetOwner())
867     Вызывает Owner->GetComponents(CineCameraComponents)
870   Если (CineCameraComponents.Num() > 0)
872     Записывает в TargetCameraComponent.ComponentProperty значение CineCameraComponents[0]->GetFName()
873     Записывает в LastCameraComponent значение CineCameraComponents[0]
```

<a id="sym-882688"></a>

## ULensComponent::GetDesqueezedSensorWidth

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 878 · function

```
float ULensComponent::GetDesqueezedSensorWidth(UCineCameraComponent * const CineCameraComponent) const
```

AST · строки 878–886

```
880 Если (CineCameraComponent)
882   Возвращает CineCameraComponent->Filmback.SensorWidth * CineCameraComponent->LensSettings.SqueezeFactor
885 Возвращает 1.0f
```

<a id="sym-882689"></a>

## ULensComponent::CleanupDistortion

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 888 · function

```
void ULensComponent::CleanupDistortion(UCineCameraComponent * const CineCameraComponent)
```

AST · строки 888–915

```
890 Если (bIsDistortionSetup && ensure(CineCameraComponent))
892   Ветка препроцессора — #if WITH_EDITOR
894     Вызывает CineCameraComponent->Modify()
898   Если (LastDistortionMID)
900     Вызывает CineCameraComponent->RemoveBlendable(LastDistortionMID)
901     Записывает в LastDistortionMID значение nullptr
904   Если (UCameraCalibrationSubsystem* SubSystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>())
906     Если (ACameraActor* CameraActor = Cast<ACameraActor>(GetOwner()))
908       Вызывает SubSystem->ClearLensDistortionSVEState(CameraActor)
913 Записывает в bIsDistortionSetup значение false
914 Записывает в LastAppliedRenderingMode значение EDistortionRenderingMode::Preferred
```

<a id="sym-882690"></a>

## ULensComponent::ClearDistortionState

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 917 · function

```
void ULensComponent::ClearDistortionState()
```

AST · строки 917–925

```
919 Объявляет — FLensDistortionState ZeroDistortionState;
920 Если (LensModel)
922   Вызывает LensModel->GetDefaultObject<ULensModel>()->GetDefaultParameterArray(ZeroDistortionState.DistortionInfo.Parameters)
924 Записывает в DistortionState значение ZeroDistortionState
```

<a id="sym-882691"></a>

## ULensComponent::CreateDistortionHandler

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 927 · function

```
void ULensComponent::CreateDistortionHandler()
```

AST · строки 927–940

```
929 Если (LensModel)
931   Объявляет — TObjectPtr<ULensDistortionModelHandlerBase>& Handler = LensDistortionHandlerMap.FindOrAdd(LensModel);
932   Если (!Handler)
934     Если (const TSubclassOf<ULensDistortionModelHandlerBase> HandlerClass = ULensModel::GetHandlerClass(LensModel))
936       Записывает в Handler значение NewObject<ULensDistortionModelHandlerBase>(this, HandlerClass)
```

<a id="sym-882692"></a>

## ULensComponent::OnLiveLinkComponentRegistered

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 942 · function

```
void ULensComponent::OnLiveLinkComponentRegistered(ULiveLinkComponentController * LiveLinkComponent)
```

AST · строки 942–954

```
945 Если (LiveLinkComponent->GetOwner() == GetOwner())
947   Вызывает AddTickPrerequisiteComponent(LiveLinkComponent)
949   Если (!LiveLinkComponent->OnLiveLinkControllersTicked().IsBoundToObject(this))
951     Вызывает LiveLinkComponent->OnLiveLinkControllersTicked().AddUObject(this, &ULensComponent::ProcessLiveLinkData)
```

<a id="sym-882693"></a>

## ULensComponent::ProcessLiveLinkData

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 956 · function

```
void ULensComponent::ProcessLiveLinkData(const ULiveLinkComponentController * const LiveLinkComponent,const FLiveLinkSubjectFrameData & SubjectData)
```

AST · строки 956–969

```
958 Объявляет — TSubclassOf<ULiveLinkRole> LiveLinkRole = LiveLinkComponent->GetSubjectRepresentation().Role;
960 Если (LiveLinkRole.Get()->IsChildOf(ULiveLinkCameraRole::StaticClass()))
962   Вызывает UpdateLiveLinkFIZ(LiveLinkComponent, SubjectData)
965 Если (LiveLinkRole.Get()->IsChildOf(ULiveLinkTransformRole::StaticClass()))
967   Вызывает UpdateTrackedComponent(LiveLinkComponent, SubjectData)
```

<a id="sym-882694"></a>

## ULensComponent::UpdateTrackedComponent

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 971 · function

```
void ULensComponent::UpdateTrackedComponent(const ULiveLinkComponentController * const LiveLinkComponent,const FLiveLinkSubjectFrameData & SubjectData)
```

AST · строки 971–1001

```
973 Объявляет — const FLiveLinkTransformStaticData* StaticData = SubjectData.StaticData.Cast<FLiveLinkTransformStaticData>();
974 Объявляет — const FLiveLinkTransformFrameData* FrameData = SubjectData.FrameData.Cast<FLiveLinkTransformFrameData>();
976 Вызывает check(StaticData && FrameData)
979 Если (const TObjectPtr<ULiveLinkControllerBase>* TransformControllerPtr = LiveLinkComponent->ControllerMap.Find(ULiveLinkTransformRole::StaticClass()))
981   Если (ULiveLinkTransformController* TransformController = Cast<ULiveLinkTransformController>(*TransformControllerPtr))
984     Объявляет — bool bIsLocationRotationSupported = (StaticData->bIsLocationSupported && StaticData->bIsRotationSupported);
987     Записывает в bIsLocationRotationSupported значение bIsLocationRotationSupported && (TransformController->TransformData.bUseLocation && TransformController->TransformData.bUseRotation)
989     Если (bIsLocationRotationSupported)
991       Записывает в TrackedComponent значение Cast<USceneComponent>(TransformController->GetAttachedComponent())
992       Если (TrackedComponent.IsValid())
994         Записывает в TrackedComponentName значение TrackedComponent.Get()->GetName()
997       Записывает в bWasNodalOffsetAppliedThisTick значение false
```

<a id="sym-882695"></a>

## ULensComponent::UpdateLiveLinkFIZ

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 1003 · function

```
void ULensComponent::UpdateLiveLinkFIZ(const ULiveLinkComponentController * const LiveLinkComponent,const FLiveLinkSubjectFrameData & SubjectData)
```

AST · строки 1003–1031

```
1005 Объявляет — const FLiveLinkCameraStaticData* StaticData = SubjectData.StaticData.Cast<FLiveLinkCameraStaticData>();
1006 Объявляет — const FLiveLinkCameraFrameData* FrameData = SubjectData.FrameData.Cast<FLiveLinkCameraFrameData>();
1008 Вызывает check(StaticData && FrameData)
1011 Если (const TObjectPtr<ULiveLinkControllerBase>* CameraControllerPtr = LiveLinkComponent->ControllerMap.Find(ULiveLinkCameraRole::StaticClass()))
1013   Если (ULiveLinkControllerBase* CameraController = *CameraControllerPtr)
1015     Если (CameraController->GetAttachedComponent() != TargetCameraComponent.GetComponent(GetOwner()))
1017       Завершает вызов без значения
1022 Если (StaticData->bIsFocusDistanceSupported && StaticData->bIsFocalLengthSupported)
1024   Записывает в LiveLinkFocus значение FrameData->FocusDistance
1025   Записывает в LiveLinkZoom значение FrameData->FocalLength
1027   Записывает в LiveLinkIris значение FrameData->Aperture
1029   Записывает в bWasLiveLinkFIZUpdated значение true
```

<a id="sym-882696"></a>

## ULensComponent::UpdateLensFileEvaluationInputs

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 1033 · function

```
void ULensComponent::UpdateLensFileEvaluationInputs(UCineCameraComponent * CineCameraComponent)
```

AST · строки 1033–1061

```
1035 Записывает в EvalInputs.bIsValid значение false
1038 Если (EvaluationMode == EFIZEvaluationMode::UseLiveLink)
1040   Если (bWasLiveLinkFIZUpdated)
1042     Записывает в EvalInputs.Focus значение LiveLinkFocus
1043     Записывает в EvalInputs.Iris значение LiveLinkIris
1044     Записывает в EvalInputs.Zoom значение LiveLinkZoom
1045     Записывает в EvalInputs.bIsValid значение true
1048 Иначе
1048   Если (EvaluationMode == EFIZEvaluationMode::UseCameraSettings)
1050     Записывает в EvalInputs.Focus значение CineCameraComponent->CurrentFocusDistance
1051     Записывает в EvalInputs.Iris значение CineCameraComponent->CurrentAperture
1053     Записывает в EvalInputs.Zoom значение OriginalFocalLength
1054     Записывает в EvalInputs.bIsValid значение true
1056   Иначе
1056     Если ((EvaluationMode == EFIZEvaluationMode::UseRecordedValues) || (EvaluationMode == EFIZEvaluationMode::Manual))
1059       Записывает в EvalInputs.bIsValid значение true
```

<a id="sym-882697"></a>

## ULensComponent::UpdateCameraFilmback

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponent.cpp, строка 1063 · function

```
void ULensComponent::UpdateCameraFilmback(UCineCameraComponent * CineCameraComponent)
```

AST · строки 1063–1099

```
1065 Выбор ветви — switch (FilmbackOverride)
1067   Ветка EFilmbackOverrideSource::LensFile
1069     Если (ULensFile* LensFile = LensFilePicker.GetLensFile())
1071       Записывает в CineCameraComponent->Filmback.SensorWidth значение LensFile->LensInfo.SensorDimensions.X
1072       Записывает в CineCameraComponent->Filmback.SensorHeight значение LensFile->LensInfo.SensorDimensions.Y
1073       Записывает в CineCameraComponent->LensSettings.SqueezeFactor значение LensFile->LensInfo.SqueezeFactor
1075     Выходит из ближайшего цикла или switch — break;
1077   Ветка EFilmbackOverrideSource::CroppedFilmbackSetting
1079     Записывает в CineCameraComponent->Filmback значение CroppedFilmback
1081     Если (ULensFile* LensFile = LensFilePicker.GetLensFile())
1083       Записывает в CineCameraComponent->LensSettings.SqueezeFactor значение LensFile->LensInfo.SqueezeFactor
1085     Выходит из ближайшего цикла или switch — break;
1087   Ветка EFilmbackOverrideSource::DoNotOverride
1089     Выходит из ближайшего цикла или switch — break;
1091   Ветка default
1093     Вызывает ensureMsgf(false, TEXT("Unhandled EFilmbackOverrideSource type. Update this switch statement."))
1094     Выходит из ближайшего цикла или switch — break;
1098 Записывает в EvalInputs.Filmback значение CineCameraComponent->Filmback
```

<a id="sym-882698"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Private/LensComponentModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,LensComponent)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-882699"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 20 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnLensComponentModelChanged,const TSubclassOf<ULensModel> &)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLensComponentModelChanged,const TSubclassOf<ULensModel> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-882700"></a>

## ULensComponent::ULensComponent

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 72 · prototype

```
UE_API ULensComponent::ULensComponent()
```

[Разбор связанной реализации](symbols-0883.md#sym-882637)

<a id="sym-882701"></a>

## ULensComponent::OnRegister

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 75 · prototype

```
UE_API void ULensComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0883.md#sym-882638)

Комментарий исходника

```
~ Begin UActorComponent interface
```

<a id="sym-882702"></a>

## ULensComponent::OnUnregister

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 76 · prototype

```
UE_API void ULensComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0883.md#sym-882639)

<a id="sym-882703"></a>

## ULensComponent::TickComponent

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 77 · prototype

```
UE_API void ULensComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0883.md#sym-882640)

<a id="sym-882704"></a>

## ULensComponent::DestroyComponent

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 78 · prototype

```
UE_API void ULensComponent::DestroyComponent(bool bPromoteChildren=false)
```

[Разбор связанной реализации](symbols-0883.md#sym-882641)

<a id="sym-882705"></a>

## ULensComponent::PostDuplicate

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 82 · prototype

```
UE_API void ULensComponent::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0883.md#sym-882642)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-882706"></a>

## ULensComponent::PostEditImport

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 83 · prototype

```
UE_API void ULensComponent::PostEditImport()
```

[Разбор связанной реализации](symbols-0883.md#sym-882643)

<a id="sym-882707"></a>

## ULensComponent::PostLoad

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 84 · prototype

```
UE_API void ULensComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0883.md#sym-882644)

<a id="sym-882708"></a>

## ULensComponent::Serialize

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 86 · prototype

```
UE_API void ULensComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0883.md#sym-882645)

<a id="sym-882709"></a>

## ULensComponent::PostEditChangeProperty

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 89 · prototype

```
UE_API void ULensComponent::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0883.md#sym-882646)

<a id="sym-882710"></a>

## ULensComponent::OnLensComponentModelChanged

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 94 · function

```
FOnLensComponentModelChanged & ULensComponent::OnLensComponentModelChanged()
```

Границы Ctags · строки 94–97

```
96 Возвращает OnLensComponentModelChangedDelegate
```

<a id="sym-882711"></a>

## ULensComponent::GetLensFilePicker

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 101 · prototype

```
UE_API FLensFilePicker ULensComponent::GetLensFilePicker() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882654)

Комментарий исходника

```
Get the LensFile picker used by this component
```

<a id="sym-882712"></a>

## ULensComponent::GetLensFile

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 105 · prototype

```
UE_API ULensFile * ULensComponent::GetLensFile() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882655)

Комментарий исходника

```
Get the LensFile used by this component
```

<a id="sym-882713"></a>

## ULensComponent::SetLensFilePicker

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 109 · prototype

```
UE_API void ULensComponent::SetLensFilePicker(FLensFilePicker LensFile)
```

[Разбор связанной реализации](symbols-0883.md#sym-882656)

Комментарий исходника

```
Set the LensFile picker used by this component
```

<a id="sym-882714"></a>

## ULensComponent::SetLensFile

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 113 · prototype

```
UE_API void ULensComponent::SetLensFile(ULensFile * LensFile)
```

[Разбор связанной реализации](symbols-0883.md#sym-882657)

Комментарий исходника

```
Set the LensFile used by this component
```

<a id="sym-882715"></a>

## ULensComponent::GetFIZEvaluationMode

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 117 · prototype

```
UE_API EFIZEvaluationMode ULensComponent::GetFIZEvaluationMode() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882658)

Комментарий исходника

```
Get the evaluation mode used to evaluate the LensFile
```

<a id="sym-882716"></a>

## ULensComponent::SetFIZEvaluationMode

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 121 · prototype

```
UE_API void ULensComponent::SetFIZEvaluationMode(EFIZEvaluationMode Mode)
```

[Разбор связанной реализации](symbols-0883.md#sym-882659)

Комментарий исходника

```
Set the evaluation mode used to evaluate the LensFile
```

<a id="sym-882717"></a>

## ULensComponent::GetOverscanMultiplier

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 125 · prototype

```
UE_API float ULensComponent::GetOverscanMultiplier() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882660)

Комментарий исходника

```
Get the evaluation mode used to evaluate the LensFile
```

<a id="sym-882718"></a>

## ULensComponent::SetOverscanMultiplier

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 129 · prototype

```
UE_API void ULensComponent::SetOverscanMultiplier(float Multiplier)
```

[Разбор связанной реализации](symbols-0883.md#sym-882661)

Комментарий исходника

```
Set the LensFile used by this component
```

<a id="sym-882719"></a>

## ULensComponent::GetFilmbackOverrideSetting

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 133 · prototype

```
UE_API EFilmbackOverrideSource ULensComponent::GetFilmbackOverrideSetting() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882662)

Комментарий исходника

```
Get the filmback override setting
```

<a id="sym-882720"></a>

## ULensComponent::SetFilmbackOverrideSetting

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 137 · prototype

```
UE_API void ULensComponent::SetFilmbackOverrideSetting(EFilmbackOverrideSource Setting)
```

[Разбор связанной реализации](symbols-0883.md#sym-882663)

Комментарий исходника

```
Set the filmback override setting
```

<a id="sym-882721"></a>

## ULensComponent::GetCroppedFilmback

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 141 · prototype

```
UE_API FCameraFilmbackSettings ULensComponent::GetCroppedFilmback() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882664)

Комментарий исходника

```
Get the cropped filmback (only relevant if the filmback override setting is set to use the CroppedFilmback
```

<a id="sym-882722"></a>

## ULensComponent::SetCroppedFilmback

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 145 · prototype

```
UE_API void ULensComponent::SetCroppedFilmback(FCameraFilmbackSettings Filmback)
```

[Разбор связанной реализации](symbols-0883.md#sym-882665)

Комментарий исходника

```
Set the cropped filmback (only relevant if the filmback override setting is set to use the CroppedFilmback
```

<a id="sym-882723"></a>

## ULensComponent::ShouldApplyNodalOffsetOnTick

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 149 · prototype

```
UE_API bool ULensComponent::ShouldApplyNodalOffsetOnTick() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882668)

Комментарий исходника

```
Returns true if nodal offset will be automatically applied during this component's tick, false otherwise
```

<a id="sym-882724"></a>

## ULensComponent::SetApplyNodalOffsetOnTick

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 153 · prototype

```
UE_API void ULensComponent::SetApplyNodalOffsetOnTick(bool bApplyNodalOffset)
```

[Разбор связанной реализации](symbols-0883.md#sym-882669)

Комментарий исходника

```
Set whether nodal offset should be automatically applied during this component's tick
```

<a id="sym-882725"></a>

## ULensComponent::GetDistortionSource

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 157 · prototype

```
UE_API EDistortionSource ULensComponent::GetDistortionSource() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882678)

Комментарий исходника

```
Get the distortion source setting
```

<a id="sym-882726"></a>

## ULensComponent::SetDistortionSource

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 161 · prototype

```
UE_API void ULensComponent::SetDistortionSource(EDistortionSource Source)
```

[Разбор связанной реализации](symbols-0883.md#sym-882679)

Комментарий исходника

```
Set the distortion source setting
```

<a id="sym-882727"></a>

## ULensComponent::ShouldApplyDistortion

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 165 · prototype

```
UE_API bool ULensComponent::ShouldApplyDistortion() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882680)

Комментарий исходника

```
Whether distortion should be applied to the target camera
```

<a id="sym-882728"></a>

## ULensComponent::SetApplyDistortion

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 169 · prototype

```
UE_API void ULensComponent::SetApplyDistortion(bool bApply)
```

[Разбор связанной реализации](symbols-0883.md#sym-882681)

Комментарий исходника

```
Set whether distortion should be applied to the target camera
```

<a id="sym-882729"></a>

## ULensComponent::GetOverrideCameraOverscan

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 173 · prototype

```
UE_API bool ULensComponent::GetOverrideCameraOverscan() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882682)

Комментарий исходника

```
Get whether the camera overscan is overriden.
```

<a id="sym-882730"></a>

## ULensComponent::SetOverrideCameraOverscan

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 177 · prototype

```
UE_API void ULensComponent::SetOverrideCameraOverscan(bool bOverride)
```

[Разбор связанной реализации](symbols-0883.md#sym-882683)

Комментарий исходника

```
Set whether the camera overscan should be overriden.
```

<a id="sym-882731"></a>

## ULensComponent::GetLensModel

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 181 · prototype

```
UE_API TSubclassOf<ULensModel> ULensComponent::GetLensModel() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882673)

Комментарий исходника

```
Get the current lens model
```

<a id="sym-882732"></a>

## ULensComponent::SetLensModel

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 185 · prototype

```
UE_API void ULensComponent::SetLensModel(TSubclassOf<ULensModel> Model)
```

[Разбор связанной реализации](symbols-0883.md#sym-882674)

Комментарий исходника

```
Set the current lens model
```

<a id="sym-882733"></a>

## ULensComponent::GetDistortionState

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 189 · prototype

```
UE_API FLensDistortionState ULensComponent::GetDistortionState() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882676)

Комментарий исходника

```
Get the current distortion state
```

<a id="sym-882734"></a>

## ULensComponent::SetDistortionState

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 193 · prototype

```
UE_API void ULensComponent::SetDistortionState(FLensDistortionState State)
```

[Разбор связанной реализации](symbols-0883.md#sym-882677)

Комментарий исходника

```
Set the current distortion state
```

<a id="sym-882735"></a>

## ULensComponent::ClearDistortionState

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 197 · prototype

```
UE_API void ULensComponent::ClearDistortionState()
```

[Разбор связанной реализации](symbols-0883.md#sym-882690)

Комментарий исходника

```
Reset the distortion state to defaults to represent "no distortion"
```

<a id="sym-882736"></a>

## ULensComponent::GetOriginalFocalLength

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 201 · prototype

```
UE_API float ULensComponent::GetOriginalFocalLength() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882672)

Комментарий исходника

```
Get the original (not adjusted for overscan) focal length of the camera
```

<a id="sym-882737"></a>

## ULensComponent::GetLensFileEvaluationInputs

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 205 · prototype

```
UE_API const FLensFileEvaluationInputs & ULensComponent::GetLensFileEvaluationInputs() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882666)

Комментарий исходника

```
Get the data used by this component to evaluate the LensFile
```

<a id="sym-882738"></a>

## ULensComponent::SetLensFileEvaluationInputs

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 209 · prototype

```
UE_API void ULensComponent::SetLensFileEvaluationInputs(float InFocus,float InZoom)
```

[Разбор связанной реализации](symbols-0883.md#sym-882667)

Комментарий исходника

```
Set the data used by this component to evaluate the LensFile
```

<a id="sym-882739"></a>

## ULensComponent::WasNodalOffsetAppliedThisTick

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 213 · prototype

```
UE_API bool ULensComponent::WasNodalOffsetAppliedThisTick() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882670)

Комментарий исходника

```
Returns true if nodal offset was applied during the current tick, false otherwise
```

<a id="sym-882740"></a>

## ULensComponent::WasDistortionEvaluated

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 217 · prototype

```
UE_API bool ULensComponent::WasDistortionEvaluated() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882671)

Комментарий исходника

```
Returns true if distortion was evaluated this tick
```

<a id="sym-882741"></a>

## ULensComponent::ApplyNodalOffset

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 225 · prototype

```
UE_API void ULensComponent::ApplyNodalOffset(USceneComponent * ComponentToOffset,bool bUseManualInputs=false,float ManualFocusInput=0.0f,float ManualZoomInput=0.0f)
```

[Разбор связанной реализации](symbols-0883.md#sym-882649)

Комментарий исходника

```
Manually apply nodal offset to the specified component. 
If bUseManualInputs is true, the input Focus and Zoom values will be used to evaluate the LensFile .
If bUseManualInputs is false, the LensFile be will evaluated based on the Lens Component's evaluation mode.
```

<a id="sym-882742"></a>

## ULensComponent::GetLensDistortionHandler

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 230 · prototype

```
UE_API ULensDistortionModelHandlerBase * ULensComponent::GetLensDistortionHandler() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882684)

Комментарий исходника

```
Returns the LensDistortionHandler in use for the current LensModel
```

<a id="sym-882743"></a>

## ULensComponent::ReapplyNodalOffset

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 233 · prototype

```
UE_API void ULensComponent::ReapplyNodalOffset()
```

[Разбор связанной реализации](symbols-0883.md#sym-882647)

Комментарий исходника

```
Reset the tracked component back to its original tracked pose and reapply nodal offset to it by re-evaluating the LensFile
```

<a id="sym-882744"></a>

## ULensComponent::GetDistortionHandlerPicker

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 237 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API FDistortionHandlerPicker ULensComponent::GetDistortionHandlerPicker() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882686)

<a id="sym-882745"></a>

## ULensComponent::ApplyNodalOffset

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 242 · prototype

```
void ULensComponent::ApplyNodalOffset()
```

[Разбор связанной реализации](symbols-0883.md#sym-882648)

Комментарий исходника

```
Evaluate the LensFile for nodal offset (using the current evaluation mode) and apply it to the latest component to offset
```

<a id="sym-882746"></a>

## ULensComponent::EvaluateFocalLength

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 245 · prototype

```
UE_API void ULensComponent::EvaluateFocalLength(UCineCameraComponent * CineCameraComponent)
```

[Разбор связанной реализации](symbols-0883.md#sym-882653)

Комментарий исходника

```
Evaluate the focal length from the LensFile and applies the calibrated value to the camera
```

<a id="sym-882747"></a>

## ULensComponent::InitDefaultCamera

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 248 · prototype

```
UE_API void ULensComponent::InitDefaultCamera()
```

[Разбор связанной реализации](symbols-0883.md#sym-882687)

Комментарий исходника

```
If TargetCameraComponent is not set, initialize it to the first CineCameraComponent on the same actor as this component
```

<a id="sym-882748"></a>

## ULensComponent::CleanupDistortion

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 251 · prototype

```
UE_API void ULensComponent::CleanupDistortion(UCineCameraComponent * CineCameraComponent)
```

Комментарий исходника

```
Remove the last distortion MID applied to the input CineCameraComponent and reset its FOV to use no overscan
```

<a id="sym-882749"></a>

## ULensComponent::CreateDistortionHandler

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 254 · prototype

```
UE_API void ULensComponent::CreateDistortionHandler()
```

[Разбор связанной реализации](symbols-0883.md#sym-882691)

Комментарий исходника

```
Register a new lens distortion handler with the camera calibration subsystem using the selected lens file
```

<a id="sym-882750"></a>

## ULensComponent::OnLiveLinkComponentRegistered

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 257 · prototype

```
UE_API void ULensComponent::OnLiveLinkComponentRegistered(ULiveLinkComponentController * LiveLinkComponent)
```

[Разбор связанной реализации](symbols-0883.md#sym-882692)

Комментарий исходника

```
Register to the new LiveLink component's callback to be notified when its controller map changes
```

<a id="sym-882751"></a>

## ULensComponent::OnLensFileModelChanged

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 260 · prototype

```
UE_API void ULensComponent::OnLensFileModelChanged(const TSubclassOf<ULensModel> & Model)
```

[Разбор связанной реализации](symbols-0883.md#sym-882675)

Комментарий исходника

```
Triggered when the LensFile model changes
```

<a id="sym-882752"></a>

## ULensComponent::ProcessLiveLinkData

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 263 · prototype

```
UE_API void ULensComponent::ProcessLiveLinkData(const ULiveLinkComponentController * const LiveLinkComponent,const FLiveLinkSubjectFrameData & SubjectData)
```

[Разбор связанной реализации](symbols-0883.md#sym-882693)

Комментарий исходника

```
Callback executed when a LiveLink component on the same actor ticks
```

<a id="sym-882753"></a>

## ULensComponent::UpdateTrackedComponent

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 266 · prototype

```
UE_API void ULensComponent::UpdateTrackedComponent(const ULiveLinkComponentController * const LiveLinkComponent,const FLiveLinkSubjectFrameData & SubjectData)
```

[Разбор связанной реализации](symbols-0883.md#sym-882694)

Комментарий исходника

```
Inspects the subject data and LiveLink transform controller to determine which component (if any) had tracking data applied to it
```

<a id="sym-882754"></a>

## ULensComponent::UpdateLiveLinkFIZ

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 269 · prototype

```
UE_API void ULensComponent::UpdateLiveLinkFIZ(const ULiveLinkComponentController * const LiveLinkComponent,const FLiveLinkSubjectFrameData & SubjectData)
```

[Разбор связанной реализации](symbols-0883.md#sym-882695)

Комментарий исходника

```
Inspects the subject data and LiveLink camera controller cache the FIZ that was input for the target camera
```

<a id="sym-882755"></a>

## ULensComponent::UpdateLensFileEvaluationInputs

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 272 · prototype

```
UE_API void ULensComponent::UpdateLensFileEvaluationInputs(UCineCameraComponent * CineCameraComponent)
```

[Разбор связанной реализации](symbols-0883.md#sym-882696)

Комментарий исходника

```
Updates the focus and zoom inputs that will be used to evaluate the LensFile based on the evaluation mode
```

<a id="sym-882756"></a>

## ULensComponent::UpdateCameraFilmback

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 275 · prototype

```
UE_API void ULensComponent::UpdateCameraFilmback(UCineCameraComponent * CineCameraComponent)
```

[Разбор связанной реализации](symbols-0883.md#sym-882697)

Комментарий исходника

```
Updates the camera's filmback based on the filmback override settings
```

<a id="sym-882757"></a>

## ULensComponent::GetDesqueezedSensorWidth

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 278 · prototype

```
UE_API float ULensComponent::GetDesqueezedSensorWidth(UCineCameraComponent * const CineCameraComponent) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882688)

Комментарий исходника

```
Returns the sensor width of the input CineCamera, factoring in its squeeze factor
```

<a id="sym-882758"></a>

## ULensComponent::GetOriginalTrackedComponentTransform

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 281 · prototype

```
UE_API FTransform ULensComponent::GetOriginalTrackedComponentTransform()
```

[Разбор связанной реализации](symbols-0883.md#sym-882650)

Комментарий исходника

```
Get the original transform of the tracked component (rebuilt from the location and rotation vectors)
```

<a id="sym-882759"></a>

## ULensComponent::SetOriginalTrackedComponentTransform

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 284 · prototype

```
UE_API void ULensComponent::SetOriginalTrackedComponentTransform(const FTransform & NewTransform)
```

[Разбор связанной реализации](symbols-0883.md#sym-882651)

Комментарий исходника

```
Set the original transform of the tracked component (and also the location and rotation vectors)
```

<a id="sym-882760"></a>

## ULensComponent::RestoreCameraOverscanDefaults

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 287 · prototype

```
void ULensComponent::RestoreCameraOverscanDefaults()
```

[Разбор связанной реализации](symbols-0883.md#sym-882652)

Комментарий исходника

```
Convenience function to restore the camera overscan defaults.
```

<a id="sym-882761"></a>

## ULensComponent::GetDistortionRenderingMode

Plugins/VirtualProduction/LensComponent/Source/LensComponent/Public/LensComponent.h, строка 445 · prototype

```
EDistortionRenderingMode ULensComponent::GetDistortionRenderingMode() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882685)

Комментарий исходника

```
Resolves the distortion rendering mode to the actual mode that will be used (resolving Preferred if necessary)
```

<a id="sym-882762"></a>

## FLensComponentDetailCustomization::~FLensComponentDetailCustomization

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/LensComponentDetailCustomization.cpp, строка 8 · function

```
FLensComponentDetailCustomization::~FLensComponentDetailCustomization()
```

AST · строки 8–14

```
10 Если (ULensComponent* LensComponent = WeakLensComponent.Get())
12   Вызывает LensComponent->OnLensComponentModelChanged().RemoveAll(this)
```

<a id="sym-882763"></a>

## FLensComponentDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/LensComponentDetailCustomization.cpp, строка 16 · function

```
void FLensComponentDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 16–49

```
18 Записывает в DetailLayout значение &DetailBuilder
20 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects = DetailBuilder.GetSelectedObjects();
22 Если (SelectedObjects.Num() != 1)
24   Завершает вызов без значения
27 Если (ULensComponent* CustomizedLensComponent = Cast<ULensComponent>(SelectedObjects[0].Get()))
29   Записывает в WeakLensComponent значение CustomizedLensComponent
31   Если (!CustomizedLensComponent->OnLensComponentModelChanged().IsBoundToObject(this))
33     Вызывает CustomizedLensComponent->OnLensComponentModelChanged().AddSP(this, &FLensComponentDetailCustomization::OnLensModelChanged)
36   Объявляет — TSharedRef<IPropertyHandle> LensModelPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULensComponent, LensModel));
37   Вызывает LensModelPropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FLensComponentDetailCustomization::OnLensModelChanged))
39   Объявляет — const TSubclassOf<ULensModel> LensModel = CustomizedLensComponent->GetLensModel();
41   Объявляет — FOnGetPropertyTypeCustomizationInstance DistortionStateCustomizationDelegate = FOnGetPropertyTypeCustomizationInstance::CreateLambda( [LensModel] { return MakeShared<FLensDistortionStateDetailCustomization>(LensModel); });
47   Вызывает DetailBuilder.RegisterInstancedCustomPropertyTypeLayout(FLensDistortionState::StaticStruct()->GetFName(), DistortionStateCustomizationDelegate)
```

<a id="sym-882764"></a>

## FLensComponentDetailCustomization::CustomizeDetails::__anon351933ee0102

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/LensComponentDetailCustomization.cpp, строка 43 · function

```
FLensComponentDetailCustomization::CustomizeDetails::__anon351933ee0102
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — [LensModel]
44 Возвращает MakeShared<FLensDistortionStateDetailCustomization>(LensModel)
```

<a id="sym-882765"></a>

## FLensComponentDetailCustomization::OnLensModelChanged

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/LensComponentDetailCustomization.cpp, строка 51 · function

```
void FLensComponentDetailCustomization::OnLensModelChanged()
```

Передаёт управление DetailLayout->ForceRefreshDetails без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает DetailLayout->ForceRefreshDetails()
```

<a id="sym-882766"></a>

## FLensComponentDetailCustomization::OnLensModelChanged

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/LensComponentDetailCustomization.cpp, строка 56 · function

```
void FLensComponentDetailCustomization::OnLensModelChanged(const TSubclassOf<ULensModel> & LensModel)
```

Передаёт управление DetailLayout->ForceRefreshDetails без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает DetailLayout->ForceRefreshDetails()
```

<a id="sym-882767"></a>

## FLensComponentDetailCustomization::MakeInstance

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/LensComponentDetailCustomization.h, строка 16 · function

```
TSharedRef<IDetailCustomization> FLensComponentDetailCustomization::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShared<FLensComponentDetailCustomization>()
```

<a id="sym-882768"></a>

## FLensComponentDetailCustomization::~FLensComponentDetailCustomization

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/LensComponentDetailCustomization.h, строка 21 · prototype

```
FLensComponentDetailCustomization::~FLensComponentDetailCustomization()
```

[Разбор связанной реализации](symbols-0883.md#sym-882762)

<a id="sym-882769"></a>

## FLensComponentDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/LensComponentDetailCustomization.h, строка 24 · prototype

```
void FLensComponentDetailCustomization::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0883.md#sym-882763)

Комментарий исходника

```
~ Begin IDetailCustomization interface
```

<a id="sym-882770"></a>

## FLensComponentDetailCustomization::OnLensModelChanged

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/LensComponentDetailCustomization.h, строка 29 · prototype

```
void FLensComponentDetailCustomization::OnLensModelChanged()
```

[Разбор связанной реализации](symbols-0883.md#sym-882765)

Комментарий исходника

```
Forces the details panel to refresh when the lens model changes
```

<a id="sym-882771"></a>

## FLensComponentDetailCustomization::OnLensModelChanged

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/LensComponentDetailCustomization.h, строка 32 · prototype

```
void FLensComponentDetailCustomization::OnLensModelChanged(const TSubclassOf<ULensModel> & LensModel)
```

[Разбор связанной реализации](symbols-0883.md#sym-882766)

Комментарий исходника

```
Forces the details panel to refresh when the lens model changes
```

<a id="sym-882772"></a>

## FLensComponentEditorModule::StartupModule

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/LensComponentEditorModule.cpp, строка 21 · function

```
void FLensComponentEditorModule::StartupModule()
```

AST · строки 21–36

```
23 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
25 Вызывает PropertyEditorModule.RegisterCustomClassLayout( ULensComponent::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FLensComponentDetailCustomization::MakeInstance) )
31 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
32 Записывает в CreateLensComponentTrackEditorHandle значение SequencerModule.RegisterTrackEditor(FOnCreateTrackEditor::CreateStatic(&FLensComponentTrackEditor::CreateTrackEditor))
35 Вызывает IModularFeatures::Get().RegisterModularFeature(MovieSceneTrackRecorderFactoryName, &LensComponentTrackRecorderFactory)
```

<a id="sym-882773"></a>

## FLensComponentEditorModule::ShutdownModule

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/LensComponentEditorModule.cpp, строка 38 · function

```
void FLensComponentEditorModule::ShutdownModule()
```

AST · строки 38–45

```
40 Если (!IsEngineExitRequested() && GEditor && UObjectInitialized())
42   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
43   Вызывает PropertyModule.UnregisterCustomClassLayout(ULensComponent::StaticClass()->GetFName())
```

<a id="sym-882774"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/LensComponentEditorModule.cpp, строка 54 · prototype

```
IMPLEMENT_MODULE(FLensComponentEditorModule,LensComponentEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-882775"></a>

## FLensComponentTrackEditor::CreateTrackEditor

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/LensComponentTrackEditor.cpp, строка 9 · function

```
TSharedRef<ISequencerTrackEditor> FLensComponentTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 9–12

```
11 Возвращает MakeShared<FLensComponentTrackEditor>(InSequencer)
```

<a id="sym-882776"></a>

## FLensComponentTrackEditor::GetDisplayName

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/LensComponentTrackEditor.cpp, строка 14 · function

```
FText FLensComponentTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "LensComponentTrackEditor_DisplayName", "Lens". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает LOCTEXT("LensComponentTrackEditor_DisplayName", "Lens")
```

<a id="sym-882777"></a>

## FLensComponentTrackEditor::SupportsSequence

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/LensComponentTrackEditor.cpp, строка 19 · function

```
bool FLensComponentTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 19–27

```
21 Если (!InSequence || InSequence->IsTrackSupported(UMovieSceneLensComponentTrack::StaticClass()) == ETrackSupport::NotSupported)
23   Возвращает false
26 Возвращает InSequence->IsA(ULevelSequence::StaticClass())
```

<a id="sym-882778"></a>

## FLensComponentTrackEditor::SupportsType

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/LensComponentTrackEditor.cpp, строка 29 · function

```
bool FLensComponentTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 29–32

```
31 Возвращает (Type == UMovieSceneLensComponentTrack::StaticClass())
```

<a id="sym-882779"></a>

## FLensComponentTrackEditor::FLensComponentTrackEditor

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/LensComponentTrackEditor.h, строка 13 · function

```
FLensComponentTrackEditor::FLensComponentTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 13–15

```
13 Инициализирует — : FKeyframeTrackEditor<UMovieSceneLensComponentTrack>(InSequencer)
14 Пустое тело функции.
```

<a id="sym-882780"></a>

## FLensComponentTrackEditor::CreateTrackEditor

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/LensComponentTrackEditor.h, строка 23 · prototype

```
TSharedRef<ISequencerTrackEditor> FLensComponentTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-0883.md#sym-882775)

Комментарий исходника

```
Creates an instance of this class.  Called by a sequencer

@param OwningSequencer The sequencer instance to be used by this tool
@return The new instance of this class
```

<a id="sym-882781"></a>

## FLensComponentTrackEditor::GetDisplayName

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/LensComponentTrackEditor.h, строка 27 · prototype

```
FText FLensComponentTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882776)

Комментарий исходника

```
~ Begin ISequencerTrackEditor interface
```

<a id="sym-882782"></a>

## FLensComponentTrackEditor::SupportsSequence

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/LensComponentTrackEditor.h, строка 28 · prototype

```
bool FLensComponentTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882777)

<a id="sym-882783"></a>

## FLensComponentTrackEditor::SupportsType

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/LensComponentTrackEditor.h, строка 29 · prototype

```
bool FLensComponentTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882778)

<a id="sym-882784"></a>

## FPreAnimatedLensFileTokenProducer::CacheExistingState

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentSection.cpp, строка 18 · function

```
IMovieScenePreAnimatedTokenPtr FPreAnimatedLensFileTokenProducer::CacheExistingState(UObject & Object) const
```

AST · строки 18–47

```
20 Операция — struct FLensFileToken : IMovieScenePreAnimatedToken { FLensFileToken(ULensComponent* LensComponent) { // Save the original values of these settings FLensFilePicker LensFilePicker = LensComponent->GetLensFilePicker(); bOriginalUseDefaultLensFile = LensFilePicker.bUseDefaultLensFile; OriginalLensFile = LensFilePicker.GetLensFile(); OriginalEvalMode = LensComponent->GetFIZEvaluationMode(); } virtual void RestoreState(UObject& Object, const UE::MovieScene::FRestoreStateParams& Params) { if (ULensComponent* LensComponent = CastChecked<ULensComponent>(&Object)) { // Restore the original values of these settings LensComponent->SetLensFilePicker({ bOriginalUseDefaultLensFile, OriginalLensFile.Get() }); LensComponent->SetFIZEvaluationMode(OriginalEvalMode); } } bool bOriginalUseDefaultLensFile = false; TWeakObjectPtr<ULensFile> OriginalLensFile; EFIZEvaluationMode OriginalEvalMode = EFIZEvaluationMode::UseRecordedValues; }
46 Возвращает FLensFileToken(CastChecked<ULensComponent>(&Object))
```

<a id="sym-882785"></a>

## FPreAnimatedLensFileTokenProducer::CacheExistingState::FLensFileToken::FLensFileToken

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentSection.cpp, строка 22 · function

```
FPreAnimatedLensFileTokenProducer::CacheExistingState::FLensFileToken::FLensFileToken(ULensComponent * LensComponent)
```

AST · строки 22–29

```
25 Объявляет — FLensFilePicker LensFilePicker = LensComponent->GetLensFilePicker();
26 Записывает в bOriginalUseDefaultLensFile значение LensFilePicker.bUseDefaultLensFile
27 Записывает в OriginalLensFile значение LensFilePicker.GetLensFile()
28 Записывает в OriginalEvalMode значение LensComponent->GetFIZEvaluationMode()
```

<a id="sym-882786"></a>

## FPreAnimatedLensFileTokenProducer::CacheExistingState::FLensFileToken::RestoreState

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentSection.cpp, строка 31 · function

```
void FPreAnimatedLensFileTokenProducer::CacheExistingState::FLensFileToken::RestoreState(UObject & Object,const UE::MovieScene::FRestoreStateParams & Params)
```

AST · строки 31–39

```
33 Если (ULensComponent* LensComponent = CastChecked<ULensComponent>(&Object))
36   Вызывает LensComponent->SetLensFilePicker({ bOriginalUseDefaultLensFile, OriginalLensFile.Get() })
37   Вызывает LensComponent->SetFIZEvaluationMode(OriginalEvalMode)
```

<a id="sym-882787"></a>

## FPreAnimatedLensFileTokenProducer::GetAnimTypeID

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentSection.cpp, строка 48 · function

```
FMovieSceneAnimTypeID FPreAnimatedLensFileTokenProducer::GetAnimTypeID()
```

AST · строки 48–51

```
50 Возвращает TMovieSceneAnimTypeID<FPreAnimatedLensFileTokenProducer>()
```

<a id="sym-882788"></a>

## UMovieSceneLensComponentSection::Initialize

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentSection.cpp, строка 54 · function

```
void UMovieSceneLensComponentSection::Initialize(ULensComponent * Component)
```

AST · строки 54–71

```
57 Записывает в RecordedComponent значение Component
60 Записывает в LensModelClass значение RecordedComponent->GetLensModel()
63 Если (ULensFile* LensFile = Component->GetLensFile())
65   Объявляет — const FName DuplicateName = FName(*FString::Format(TEXT("{0}_Cached"), { LensFile->GetFName().ToString() }));
66   Записывает в CachedLensFile значение Cast<ULensFile>(StaticDuplicateObject(LensFile, this, DuplicateName, RF_AllFlags & ~RF_Transient))
70 Вызывает CreateChannelProxy()
```

<a id="sym-882789"></a>

## UMovieSceneLensComponentSection::PostEditImport

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentSection.cpp, строка 73 · function

```
void UMovieSceneLensComponentSection::PostEditImport()
```

AST · строки 73–78

```
75 Вызывает Super::PostEditImport()
77 Вызывает UpdateChannelProxy()
```

<a id="sym-882790"></a>

## UMovieSceneLensComponentSection::PostLoad

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentSection.cpp, строка 80 · function

```
void UMovieSceneLensComponentSection::PostLoad()
```

AST · строки 80–85

```
82 Вызывает Super::PostLoad()
84 Вызывает UpdateChannelProxy()
```

<a id="sym-882791"></a>

## UMovieSceneLensComponentSection::AddChannelWithEditor

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentSection.cpp, строка 88 · function

```
void UMovieSceneLensComponentSection::AddChannelWithEditor(FMovieSceneChannelProxyData & ChannelProxyData,FMovieSceneFloatChannel & Channel,FText GroupName,FText ChannelName,int32 SortOrder)
```

AST · строки 88–95

```
90 Объявляет — FMovieSceneChannelMetaData ChannelEditorData(FName(*(ChannelName.ToString())), ChannelName, GroupName);
91 Записывает в ChannelEditorData.SortOrder значение SortOrder
92 Записывает в ChannelEditorData.bCanCollapseToTrack значение false
94 Вызывает ChannelProxyData.Add(Channel, ChannelEditorData, TMovieSceneExternalValue<float>())
```

<a id="sym-882792"></a>

## UMovieSceneLensComponentSection::CreateChannelProxy

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentSection.cpp, строка 98 · function

```
void UMovieSceneLensComponentSection::CreateChannelProxy()
```

AST · строки 98–117

```
101 Если (LensModelClass)
103   Если (const ULensModel* const LensModel = LensModelClass->GetDefaultObject<ULensModel>())
105     Объявляет — const int32 ParameterCount = LensModel->GetNumParameters();
106     Вызывает DistortionParameterChannels.SetNum(ParameterCount)
111 Вызывает FxFyChannels.SetNum(2)
114 Вызывает ImageCenterChannels.SetNum(2)
116 Вызывает UpdateChannelProxy()
```

<a id="sym-882793"></a>

## UMovieSceneLensComponentSection::UpdateChannelProxy

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentSection.cpp, строка 119 · function

```
void UMovieSceneLensComponentSection::UpdateChannelProxy()
```

AST · строки 119–177

```
121 Объявляет — FMovieSceneChannelProxyData Channels;
124 Если (LensModelClass)
126   Если (const ULensModel* const LensModel = LensModelClass->GetDefaultObject<ULensModel>())
128     Объявляет — const int32 ParameterCount = LensModel->GetNumParameters();
129     Если (ParameterCount == DistortionParameterChannels.Num())
131       Ветка препроцессора — #if WITH_EDITOR
132         Объявляет — TArray<FText> ParameterDisplayNames = LensModel->GetParameterDisplayNames();
133         Объявляет — const FText ParameterGroupName = LOCTEXT("ParameterGroupName", "Distortion Parameters");
136       Цикл — for (int32 Index = 0; Index < ParameterCount; ++Index)
138         Ветка препроцессора — #if WITH_EDITOR
139           Вызывает AddChannelWithEditor(Channels, DistortionParameterChannels[Index], ParameterGroupName, ParameterDisplayNames[Index], Index)
140           Ветка препроцессора — #else
141             Вызывает Channels.Add(DistortionParameterChannels[Index])
149 Если (FxFyChannels.Num() == 2)
151   Ветка препроцессора — #if WITH_EDITOR
152     Объявляет — const FText FxFyGroupName = LOCTEXT("FxFyGroupName", "FxFy");
153     Объявляет — constexpr int32 FxFySortOrder = 1000;
154     Вызывает AddChannelWithEditor(Channels, FxFyChannels[0], FxFyGroupName, LOCTEXT("FxChannelName", "Fx"), FxFySortOrder + 0)
155     Вызывает AddChannelWithEditor(Channels, FxFyChannels[1], FxFyGroupName, LOCTEXT("FyChannelName", "Fy"), FxFySortOrder + 1)
156     Ветка препроцессора — #else
157       Вызывает Channels.Add(FxFyChannels[0])
158       Вызывает Channels.Add(FxFyChannels[1])
163 Если (ImageCenterChannels.Num() == 2)
165   Ветка препроцессора — #if WITH_EDITOR
166     Объявляет — const FText ImageCenterGroupName = LOCTEXT("CxCyGroupName", "Image Center");
167     Объявляет — constexpr int32 ImageCenterSortOrder = 2000;
168     Вызывает AddChannelWithEditor(Channels, ImageCenterChannels[0], ImageCenterGroupName, LOCTEXT("CxChannelName", "Cx"), ImageCenterSortOrder + 0)
169     Вызывает AddChannelWithEditor(Channels, ImageCenterChannels[1], ImageCenterGroupName, LOCTEXT("CyChannelName", "Cy"), ImageCenterSortOrder + 1)
170     Ветка препроцессора — #else
171       Вызывает Channels.Add(ImageCenterChannels[0])
172       Вызывает Channels.Add(ImageCenterChannels[1])
176 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(Channels))
```

<a id="sym-882794"></a>

## UMovieSceneLensComponentSection::RecordFrame

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentSection.cpp, строка 179 · function

```
void UMovieSceneLensComponentSection::RecordFrame(FFrameNumber FrameNumber)
```

AST · строки 179–201

```
181 Если (const ULensComponent* const LensComponent = RecordedComponent.Get())
184   Объявляет — const FLensDistortionState CurrentState = LensComponent->GetDistortionState();
185   Объявляет — const int32 ParameterCount = CurrentState.DistortionInfo.Parameters.Num();
188   Цикл — for (int32 Index = 0; Index < ParameterCount; ++Index)
190     Вызывает DistortionParameterChannels[Index].GetData().AddKey(FrameNumber, FMovieSceneFloatValue(CurrentState.DistortionInfo.Parameters[Index]))
194   Вызывает FxFyChannels[0].GetData().AddKey(FrameNumber, FMovieSceneFloatValue(CurrentState.FocalLengthInfo.FxFy[0]))
195   Вызывает FxFyChannels[1].GetData().AddKey(FrameNumber, FMovieSceneFloatValue(CurrentState.FocalLengthInfo.FxFy[1]))
198   Вызывает ImageCenterChannels[0].GetData().AddKey(FrameNumber, FMovieSceneFloatValue(CurrentState.ImageCenter.PrincipalPoint[0]))
199   Вызывает ImageCenterChannels[1].GetData().AddKey(FrameNumber, FMovieSceneFloatValue(CurrentState.ImageCenter.PrincipalPoint[1]))
```

<a id="sym-882795"></a>

## UMovieSceneLensComponentSection::Finalize

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentSection.cpp, строка 203 · function

```
void UMovieSceneLensComponentSection::Finalize()
```

AST · строки 203–218

```
206 Объявляет — FKeyDataOptimizationParams Params;
208 Объявляет — const int32 ParameterCount = DistortionParameterChannels.Num();
209 Цикл — for (int32 Index = 0; Index < ParameterCount; ++Index)
211   Вызывает UE::MovieScene::Optimize(&DistortionParameterChannels[Index], Params)
214 Вызывает UE::MovieScene::Optimize(&FxFyChannels[0], Params)
215 Вызывает UE::MovieScene::Optimize(&FxFyChannels[1], Params)
216 Вызывает UE::MovieScene::Optimize(&ImageCenterChannels[0], Params)
217 Вызывает UE::MovieScene::Optimize(&ImageCenterChannels[1], Params)
```

<a id="sym-882796"></a>

## UMovieSceneLensComponentSection::Begin

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentSection.cpp, строка 220 · function

```
void UMovieSceneLensComponentSection::Begin(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

AST · строки 220–238

```
222 Объявляет — FScopedPreAnimatedCaptureSource CaptureSource(SharedPlaybackState, this, Params.SequenceID, EvalOptions.CompletionMode == EMovieSceneCompletionMode::RestoreState);
224 Объявляет — FMovieSceneInstancePreAnimatedState& PreAnimatedState = SharedPlaybackState->GetPreAnimatedState();
225 Объявляет — TArrayView<TWeakObjectPtr<>> BoundObjects = SharedPlaybackState->FindBoundObjects(Params.ObjectBindingID, Params.SequenceID);
226 Перебор — for (TWeakObjectPtr<> BoundObject : BoundObjects)
228   Если (ULensComponent* LensComponent = Cast<ULensComponent>(BoundObject.Get()))
230     Вызывает PreAnimatedState.SavePreAnimatedState(*LensComponent, FPreAnimatedLensFileTokenProducer::GetAnimTypeID(), FPreAnimatedLensFileTokenProducer())
233     Вызывает LensComponent->SetFIZEvaluationMode(EFIZEvaluationMode::UseRecordedValues)
```

<a id="sym-882797"></a>

## UMovieSceneLensComponentSection::Update

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentSection.cpp, строка 240 · function

```
void UMovieSceneLensComponentSection::Update(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

AST · строки 240–313

```
242 Объявляет — TArrayView<TWeakObjectPtr<>> BoundObjects = SharedPlaybackState->FindBoundObjects(Params.ObjectBindingID, Params.SequenceID);
243 Перебор — for (TWeakObjectPtr<> BoundObject : BoundObjects)
245   Если (ULensComponent* LensComponent = Cast<ULensComponent>(BoundObject.Get()))
248     Если (OverrideLensFile)
250       Вызывает LensComponent->SetLensFilePicker({ false, OverrideLensFile })
252     Иначе
254       Вызывает LensComponent->SetLensFilePicker({ false, CachedLensFile })
259     Если (bReapplyNodalOffset)
261       Вызывает LensComponent->ReapplyNodalOffset()
265     Объявляет — const TRange<FFrameNumber> PlaybackRange = Params.Context.GetFrameNumberRange();
266     Объявляет — const FFrameNumber ExclusiveEndFrame = UE::MovieScene::DiscreteExclusiveUpper(PlaybackRange);
269     Объявляет — FLensDistortionState NewState = LensComponent->GetDistortionState();
272     Объявляет — const int32 ParameterCount = DistortionParameterChannels.Num();
273     Вызывает NewState.DistortionInfo.Parameters.SetNum(ParameterCount)
275     Цикл — for (int32 Index = 0; Index < ParameterCount; ++Index)
277       Объявляет — float NewValue = 0.0f;
278       Если (DistortionParameterChannels[Index].Evaluate(ExclusiveEndFrame, NewValue))
280         Записывает в NewState.DistortionInfo.Parameters[Index] значение NewValue
285     Объявляет — float NewValueFx = 0.0f;
286     Если (FxFyChannels[0].Evaluate(ExclusiveEndFrame, NewValueFx))
288       Записывает в NewState.FocalLengthInfo.FxFy[0] значение NewValueFx
291     Объявляет — float NewValueFy = 0.0f;
292     Если (FxFyChannels[1].Evaluate(ExclusiveEndFrame, NewValueFy))
294       Записывает в NewState.FocalLengthInfo.FxFy[1] значение NewValueFy
298     Объявляет — float NewValueCx = 0.0f;
299     Если (ImageCenterChannels[0].Evaluate(ExclusiveEndFrame, NewValueCx))
301       Записывает в NewState.ImageCenter.PrincipalPoint[0] значение NewValueCx
304     Объявляет — float NewValueCy = 0.0f;
305     Если (ImageCenterChannels[1].Evaluate(ExclusiveEndFrame, NewValueCy))
307       Записывает в NewState.ImageCenter.PrincipalPoint[1] значение NewValueCy
310     Вызывает LensComponent->SetDistortionState(NewState)
```

<a id="sym-882798"></a>

## UMovieSceneLensComponentSection::End

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentSection.cpp, строка 315 · function

```
void UMovieSceneLensComponentSection::End(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

AST · строки 315–319

```
317 Вызывает SharedPlaybackState->GetPreAnimatedState().RestorePreAnimatedState()
318 Вызывает SharedPlaybackState->ClearObjectCaches()
```

<a id="sym-882799"></a>

## UMovieSceneLensComponentTrack::SupportsType

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentTrack.cpp, строка 11 · function

```
bool UMovieSceneLensComponentTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 11–14

```
13 Возвращает SectionClass == UMovieSceneLensComponentSection::StaticClass()
```

<a id="sym-882800"></a>

## UMovieSceneLensComponentTrack::CreateNewSection

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentTrack.cpp, строка 16 · function

```
UMovieSceneSection * UMovieSceneLensComponentTrack::CreateNewSection()
```

AST · строки 16–19

```
18 Возвращает NewObject<UMovieSceneSection>(this, UMovieSceneLensComponentSection::StaticClass(), MakeUniqueObjectName(this, UMovieSceneLensComponentSection::StaticClass(), TEXT("LensComponentSection")), RF_Transactional)
```

<a id="sym-882801"></a>

## UMovieSceneLensComponentTrack::GetDisplayName

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentTrack.cpp, строка 22 · function

```
FText UMovieSceneLensComponentTrack::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "LensComponentTrackDisplayName", "Lens Component". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает LOCTEXT("LensComponentTrackDisplayName", "Lens Component")
```

<a id="sym-882802"></a>

## UMovieSceneLensComponentTrack::AddSection

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentTrack.cpp, строка 28 · function

```
void UMovieSceneLensComponentTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Add с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает Sections.Add(&Section)
```

<a id="sym-882803"></a>

## UMovieSceneLensComponentTrack::GetAllSections

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentTrack.cpp, строка 33 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneLensComponentTrack::GetAllSections() const
```

Границы Ctags · строки 33–36

```
35 Возвращает Sections
```

<a id="sym-882804"></a>

## UMovieSceneLensComponentTrack::HasSection

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentTrack.cpp, строка 38 · function

```
bool UMovieSceneLensComponentTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат Sections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает Sections.Contains(&Section)
```

<a id="sym-882805"></a>

## UMovieSceneLensComponentTrack::IsEmpty

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentTrack.cpp, строка 43 · function

```
bool UMovieSceneLensComponentTrack::IsEmpty() const
```

Возвращает результат Sections.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает Sections.IsEmpty()
```

<a id="sym-882806"></a>

## UMovieSceneLensComponentTrack::RemoveAllAnimationData

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentTrack.cpp, строка 48 · function

```
void UMovieSceneLensComponentTrack::RemoveAllAnimationData()
```

Передаёт управление Sections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает Sections.Empty()
```

<a id="sym-882807"></a>

## UMovieSceneLensComponentTrack::RemoveSection

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentTrack.cpp, строка 53 · function

```
void UMovieSceneLensComponentTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает Sections.Remove(&Section)
```

<a id="sym-882808"></a>

## UMovieSceneLensComponentTrack::RemoveSectionAt

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentTrack.cpp, строка 58 · function

```
void UMovieSceneLensComponentTrack::RemoveSectionAt(int32 SectionIndex)
```

AST · строки 58–64

```
60 Если (Sections.IsValidIndex(SectionIndex))
62   Вызывает Sections.RemoveAt(SectionIndex)
```

<a id="sym-882809"></a>

## FMovieSceneLensComponentTrackRecorderFactory::CanRecordObject

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentTrackRecorder.cpp, строка 12 · function

```
bool FMovieSceneLensComponentTrackRecorderFactory::CanRecordObject(class UObject * InObjectToRecord) const
```

AST · строки 12–15

```
14 Возвращает (InObjectToRecord->GetClass() == ULensComponent::StaticClass())
```

<a id="sym-882810"></a>

## FMovieSceneLensComponentTrackRecorderFactory::CanRecordProperty

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentTrackRecorder.cpp, строка 17 · function

```
bool FMovieSceneLensComponentTrackRecorderFactory::CanRecordProperty(class UObject * InObjectToRecord,class FProperty * InPropertyToRecord) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–20

```
19 Возвращает false
```

<a id="sym-882811"></a>

## FMovieSceneLensComponentTrackRecorderFactory::CreateTrackRecorderForObject

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentTrackRecorder.cpp, строка 22 · function

```
UMovieSceneTrackRecorder * FMovieSceneLensComponentTrackRecorderFactory::CreateTrackRecorderForObject() const
```

AST · строки 22–25

```
24 Возвращает NewObject<UMovieSceneLensComponentTrackRecorder>()
```

<a id="sym-882812"></a>

## FMovieSceneLensComponentTrackRecorderFactory::CreateTrackRecorderForProperty

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentTrackRecorder.cpp, строка 27 · function

```
UMovieSceneTrackRecorder * FMovieSceneLensComponentTrackRecorderFactory::CreateTrackRecorderForProperty(UObject * InObjectToRecord,const FName & InPropertyToRecord) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 27–30

```
29 Возвращает nullptr
```

<a id="sym-882813"></a>

## FMovieSceneLensComponentTrackRecorderFactory::GetDisplayName

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentTrackRecorder.cpp, строка 32 · function

```
FText FMovieSceneLensComponentTrackRecorderFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "LensComponentTrackRecorderDisplayName", "Lens Component". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает LOCTEXT("LensComponentTrackRecorderDisplayName", "Lens Component")
```

<a id="sym-882814"></a>

## UMovieSceneLensComponentTrackRecorder::CreateTrackImpl

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentTrackRecorder.cpp, строка 37 · function

```
void UMovieSceneLensComponentTrackRecorder::CreateTrackImpl()
```

AST · строки 37–63

```
40 Объявляет — UMovieSceneLensComponentTrack* LensComponentTrack = MovieScene->FindTrack<UMovieSceneLensComponentTrack>(ObjectGuid);
41 Если (!LensComponentTrack)
43   Записывает в LensComponentTrack значение MovieScene->AddTrack<UMovieSceneLensComponentTrack>(ObjectGuid)
45 Иначе
47   Вызывает LensComponentTrack->RemoveAllAnimationData()
51 Если (LensComponentTrack)
53   Записывает в LensComponentSection значение Cast<UMovieSceneLensComponentSection>(LensComponentTrack->CreateNewSection())
55   Если (UMovieSceneLensComponentSection* Section = LensComponentSection.Get())
57     Вызывает LensComponentTrack->AddSection(*Section)
59     Объявляет — ULensComponent* LensComponent = Cast<ULensComponent>(ObjectToRecord.Get());
60     Вызывает Section->Initialize(LensComponent)
```

<a id="sym-882815"></a>

## UMovieSceneLensComponentTrackRecorder::RecordSampleImpl

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentTrackRecorder.cpp, строка 65 · function

```
void UMovieSceneLensComponentTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentTime)
```

AST · строки 65–74

```
67 Если (UMovieSceneLensComponentSection* Section = LensComponentSection.Get())
69   Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
70   Объявляет — FFrameNumber CurrentFrame = CurrentTime.ConvertTo(TickResolution).FloorToFrame();
71   Вызывает Section->RecordFrame(CurrentFrame)
72   Вызывает Section->SetEndFrame(CurrentFrame)
```

<a id="sym-882816"></a>

## UMovieSceneLensComponentTrackRecorder::FinalizeTrackImpl

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentTrackRecorder.cpp, строка 76 · function

```
void UMovieSceneLensComponentTrackRecorder::FinalizeTrackImpl()
```

AST · строки 76–82

```
78 Если (UMovieSceneLensComponentSection* Section = LensComponentSection.Get())
80   Вызывает Section->Finalize()
```

<a id="sym-882817"></a>

## FMovieSceneLensComponentTrackRecorderFactory::CanRecordObject

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentTrackRecorder.h, строка 17 · prototype

```
bool FMovieSceneLensComponentTrackRecorderFactory::CanRecordObject(class UObject * InObjectToRecord) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882809)

Комментарий исходника

```
~ Begin IMovieSceneTrackRecorderFactory interface
```

<a id="sym-882818"></a>

## FMovieSceneLensComponentTrackRecorderFactory::CanRecordProperty

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentTrackRecorder.h, строка 18 · prototype

```
bool FMovieSceneLensComponentTrackRecorderFactory::CanRecordProperty(class UObject * InObjectToRecord,class FProperty * InPropertyToRecord) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882810)

<a id="sym-882819"></a>

## FMovieSceneLensComponentTrackRecorderFactory::CreateTrackRecorderForObject

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentTrackRecorder.h, строка 20 · prototype

```
UMovieSceneTrackRecorder * FMovieSceneLensComponentTrackRecorderFactory::CreateTrackRecorderForObject() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882811)

<a id="sym-882820"></a>

## FMovieSceneLensComponentTrackRecorderFactory::CreateTrackRecorderForProperty

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentTrackRecorder.h, строка 21 · prototype

```
UMovieSceneTrackRecorder * FMovieSceneLensComponentTrackRecorderFactory::CreateTrackRecorderForProperty(UObject * InObjectToRecord,const FName & InPropertyToRecord) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882812)

<a id="sym-882821"></a>

## FMovieSceneLensComponentTrackRecorderFactory::GetDisplayName

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentTrackRecorder.h, строка 23 · prototype

```
FText FMovieSceneLensComponentTrackRecorderFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882813)

<a id="sym-882822"></a>

## UMovieSceneLensComponentTrackRecorder::CreateTrackImpl

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentTrackRecorder.h, строка 34 · prototype

```
void UMovieSceneLensComponentTrackRecorder::CreateTrackImpl()
```

[Разбор связанной реализации](symbols-0883.md#sym-882814)

Комментарий исходника

```
~ Begin UMovieSceneTrackRecorder Interface
```

<a id="sym-882823"></a>

## UMovieSceneLensComponentTrackRecorder::RecordSampleImpl

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentTrackRecorder.h, строка 35 · prototype

```
void UMovieSceneLensComponentTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentTime)
```

[Разбор связанной реализации](symbols-0883.md#sym-882815)

<a id="sym-882824"></a>

## UMovieSceneLensComponentTrackRecorder::FinalizeTrackImpl

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentTrackRecorder.h, строка 36 · prototype

```
void UMovieSceneLensComponentTrackRecorder::FinalizeTrackImpl()
```

[Разбор связанной реализации](symbols-0883.md#sym-882816)

<a id="sym-882825"></a>

## UMovieSceneLensComponentTrackRecorder::GetMovieSceneSection

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Private/MovieScene/MovieSceneLensComponentTrackRecorder.h, строка 37 · function

```
UMovieSceneSection * UMovieSceneLensComponentTrackRecorder::GetMovieSceneSection() const
```

Возвращает результат LensComponentSection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает LensComponentSection.Get()
```

<a id="sym-882826"></a>

## UMovieSceneLensComponentSection::UMovieSceneLensComponentSection

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Public/MovieScene/MovieSceneLensComponentSection.h, строка 25 · function

```
UMovieSceneLensComponentSection::UMovieSceneLensComponentSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–29

```
26 Инициализирует — : UMovieSceneHookSection(ObjectInitializer)
28 Записывает в bRequiresRangedHook значение true
```

<a id="sym-882827"></a>

## UMovieSceneLensComponentSection::Begin

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Public/MovieScene/MovieSceneLensComponentSection.h, строка 32 · prototype

```
UE_API void UMovieSceneLensComponentSection::Begin(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882796)

Комментарий исходника

```
~ Begin UMovieSceneHookSection interface
```

<a id="sym-882828"></a>

## UMovieSceneLensComponentSection::Update

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Public/MovieScene/MovieSceneLensComponentSection.h, строка 33 · prototype

```
UE_API void UMovieSceneLensComponentSection::Update(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882797)

<a id="sym-882829"></a>

## UMovieSceneLensComponentSection::End

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Public/MovieScene/MovieSceneLensComponentSection.h, строка 34 · prototype

```
UE_API void UMovieSceneLensComponentSection::End(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882798)

<a id="sym-882830"></a>

## UMovieSceneLensComponentSection::Initialize

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Public/MovieScene/MovieSceneLensComponentSection.h, строка 38 · prototype

```
UE_API void UMovieSceneLensComponentSection::Initialize(ULensComponent * Component)
```

[Разбор связанной реализации](symbols-0883.md#sym-882788)

Комментарий исходника

```
Initialize the section with the Lens Component whose properties it will record
```

<a id="sym-882831"></a>

## UMovieSceneLensComponentSection::Finalize

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Public/MovieScene/MovieSceneLensComponentSection.h, строка 41 · prototype

```
UE_API void UMovieSceneLensComponentSection::Finalize()
```

[Разбор связанной реализации](symbols-0883.md#sym-882795)

Комментарий исходника

```
Reduce keys in each of the recorded channels
```

<a id="sym-882832"></a>

## UMovieSceneLensComponentSection::RecordFrame

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Public/MovieScene/MovieSceneLensComponentSection.h, строка 44 · prototype

```
UE_API void UMovieSceneLensComponentSection::RecordFrame(FFrameNumber FrameNumber)
```

[Разбор связанной реализации](symbols-0883.md#sym-882794)

Комментарий исходника

```
Record the current value of each distortion state property to its appropriate track
```

<a id="sym-882833"></a>

## UMovieSceneLensComponentSection::PostEditImport

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Public/MovieScene/MovieSceneLensComponentSection.h, строка 47 · prototype

```
UE_API void UMovieSceneLensComponentSection::PostEditImport()
```

[Разбор связанной реализации](symbols-0883.md#sym-882789)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-882834"></a>

## UMovieSceneLensComponentSection::PostLoad

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Public/MovieScene/MovieSceneLensComponentSection.h, строка 48 · prototype

```
UE_API void UMovieSceneLensComponentSection::PostLoad()
```

[Разбор связанной реализации](symbols-0883.md#sym-882790)

<a id="sym-882835"></a>

## UMovieSceneLensComponentSection::CreateChannelProxy

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Public/MovieScene/MovieSceneLensComponentSection.h, строка 53 · prototype

```
UE_API void UMovieSceneLensComponentSection::CreateChannelProxy()
```

[Разбор связанной реализации](symbols-0883.md#sym-882792)

Комментарий исходника

```
Create the channels in which distortion state values will be recorded
```

<a id="sym-882836"></a>

## UMovieSceneLensComponentSection::UpdateChannelProxy

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Public/MovieScene/MovieSceneLensComponentSection.h, строка 56 · prototype

```
UE_API void UMovieSceneLensComponentSection::UpdateChannelProxy()
```

[Разбор связанной реализации](symbols-0883.md#sym-882793)

Комментарий исходника

```
Add the distortion state channels to the channel proxy
```

<a id="sym-882837"></a>

## UMovieSceneLensComponentSection::AddChannelWithEditor

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Public/MovieScene/MovieSceneLensComponentSection.h, строка 59 · prototype

```
UE_API void UMovieSceneLensComponentSection::AddChannelWithEditor(FMovieSceneChannelProxyData & ChannelProxyData,FMovieSceneFloatChannel & Channel,FText GroupName,FText ChannelName,int32 SortOrder)
```

[Разбор связанной реализации](symbols-0883.md#sym-882791)

<a id="sym-882838"></a>

## UMovieSceneLensComponentTrack::AddSection

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Public/MovieScene/MovieSceneLensComponentTrack.h, строка 19 · prototype

```
UE_API void UMovieSceneLensComponentTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0883.md#sym-882802)

Комментарий исходника

```
~ Begin UMovieSceneTrack interface
```

<a id="sym-882839"></a>

## UMovieSceneLensComponentTrack::GetAllSections

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Public/MovieScene/MovieSceneLensComponentTrack.h, строка 20 · prototype

```
UE_API const TArray<UMovieSceneSection * > & UMovieSceneLensComponentTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882803)

<a id="sym-882840"></a>

## UMovieSceneLensComponentTrack::HasSection

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Public/MovieScene/MovieSceneLensComponentTrack.h, строка 21 · prototype

```
UE_API bool UMovieSceneLensComponentTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882804)

<a id="sym-882841"></a>

## UMovieSceneLensComponentTrack::IsEmpty

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Public/MovieScene/MovieSceneLensComponentTrack.h, строка 22 · prototype

```
UE_API bool UMovieSceneLensComponentTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882805)

<a id="sym-882842"></a>

## UMovieSceneLensComponentTrack::RemoveAllAnimationData

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Public/MovieScene/MovieSceneLensComponentTrack.h, строка 23 · prototype

```
UE_API void UMovieSceneLensComponentTrack::RemoveAllAnimationData()
```

[Разбор связанной реализации](symbols-0883.md#sym-882806)

<a id="sym-882843"></a>

## UMovieSceneLensComponentTrack::RemoveSection

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Public/MovieScene/MovieSceneLensComponentTrack.h, строка 24 · prototype

```
UE_API void UMovieSceneLensComponentTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0883.md#sym-882807)

<a id="sym-882844"></a>

## UMovieSceneLensComponentTrack::RemoveSectionAt

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Public/MovieScene/MovieSceneLensComponentTrack.h, строка 25 · prototype

```
UE_API void UMovieSceneLensComponentTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0883.md#sym-882808)

<a id="sym-882845"></a>

## UMovieSceneLensComponentTrack::SupportsType

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Public/MovieScene/MovieSceneLensComponentTrack.h, строка 27 · prototype

```
UE_API bool UMovieSceneLensComponentTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882799)

<a id="sym-882846"></a>

## UMovieSceneLensComponentTrack::CreateNewSection

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Public/MovieScene/MovieSceneLensComponentTrack.h, строка 28 · prototype

```
UE_API UMovieSceneSection * UMovieSceneLensComponentTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0883.md#sym-882800)

<a id="sym-882847"></a>

## UMovieSceneLensComponentTrack::GetDisplayName

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/Public/MovieScene/MovieSceneLensComponentTrack.h, строка 31 · prototype

```
UE_API FText UMovieSceneLensComponentTrack::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882801)

<a id="sym-882848"></a>

## UE::LevelSnapshots::Foliage::Private::FindOrAddFoliageInfo

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Apply/ApplyDataUtils.cpp, строка 13 · function

```
FFoliageInfo * UE::LevelSnapshots::Foliage::Private::FindOrAddFoliageInfo(UFoliageType * FoliageType,AInstancedFoliageActor * FoliageActor)
```

AST · строки 13–23

```
15 Объявляет — FFoliageInfo* FoliageInfo = FoliageActor->FindInfo(FoliageType);
16 Если (!FoliageInfo)
18   Записывает в FoliageInfo значение &FoliageActor->AddFoliageInfo(FoliageType).Get()
21 Вызывает UE_CLOGF(FoliageInfo == nullptr, LogLevelSnapshots, Warning, "Failed to create foliage info for foliage type %ls", *FoliageType->GetPathName())
22 Возвращает FoliageInfo
```

<a id="sym-882849"></a>

## UE::LevelSnapshots::Foliage::Private::HandleExistingFoliageUsingRequiredComponent

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Apply/ApplyDataUtils.cpp, строка 25 · function

```
void UE::LevelSnapshots::Foliage::Private::HandleExistingFoliageUsingRequiredComponent(AInstancedFoliageActor * FoliageActor,FName RequiredComponentName,const TMap<FName,UFoliageType * > & PreexistingComponentToFoliageType,UFoliageType * AllowedFoliageType)
```

AST · строки 25–41

```
36 Если (UFoliageType* const* FoliageType = PreexistingComponentToFoliageType.Find(RequiredComponentName); FoliageType && *FoliageType != AllowedFoliageType)
38   Объявляет — TUniqueObj<FFoliageInfo> FoliageInfo;
39   Вызывает FoliageActor->RemoveFoliageInfoAndCopyValue(*FoliageType, FoliageInfo)
```

<a id="sym-882850"></a>

## UE::LevelSnapshots::Foliage::Private::RemoveComponentAutoRecreatedByLevelSnapshots

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Apply/ApplyDataUtils.cpp, строка 43 · function

```
void UE::LevelSnapshots::Foliage::Private::RemoveComponentAutoRecreatedByLevelSnapshots(AInstancedFoliageActor * FoliageActor,TOptional<FName> RecreatedComponentName)
```

AST · строки 43–56

```
45 Если (ensure(RecreatedComponentName))
47   Перебор — for (UHierarchicalInstancedStaticMeshComponent* Component : TInlineComponentArray<UHierarchicalInstancedStaticMeshComponent*>(FoliageActor))
49     Если (Component->GetFName() == *RecreatedComponentName)
51       Вызывает Component->DestroyComponent()
52       Завершает вызов без значения
```

<a id="sym-882851"></a>

## UE::LevelSnapshots::Foliage::Private::BuildComponentToFoliageType

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Apply/ApplyDataUtils.cpp, строка 58 · function

```
TMap<FName,UFoliageType * > UE::LevelSnapshots::Foliage::Private::BuildComponentToFoliageType(AInstancedFoliageActor * FoliageActor)
```

AST · строки 58–69

```
60 Объявляет — TMap<FName, UFoliageType*> Result;
61 Цикл — for (auto It = FoliageActor->GetFoliageInfos().CreateConstIterator(); It; ++It)
63   Если (UHierarchicalInstancedStaticMeshComponent* Component = It->Value->GetComponent())
65     Вызывает Result.Add(Component->GetFName(), It->Key)
68 Возвращает Result
```

<a id="sym-882852"></a>

## UE::LevelSnapshots::Foliage::Private::FindOrAddFoliageInfo

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Apply/ApplyDataUtils.h, строка 16 · prototype

```
FFoliageInfo * UE::LevelSnapshots::Foliage::Private::FindOrAddFoliageInfo(UFoliageType * FoliageType,AInstancedFoliageActor * FoliageActor)
```

[Разбор связанной реализации](symbols-0883.md#sym-882848)

Комментарий исходника

```
Adds the foliage type to the instanced actor or returns the associated FFoliageInfo if already present.
```

<a id="sym-882853"></a>

## UE::LevelSnapshots::Foliage::Private::HandleExistingFoliageUsingRequiredComponent

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Apply/ApplyDataUtils.h, строка 31 · prototype

```
void UE::LevelSnapshots::Foliage::Private::HandleExistingFoliageUsingRequiredComponent(AInstancedFoliageActor * FoliageActor,FName RequiredComponentName,const TMap<FName,UFoliageType * > & PreexistingComponentToFoliageType,UFoliageType * AllowedFoliageType)
```

[Разбор связанной реализации](symbols-0883.md#sym-882849)

Комментарий исходника

```
Handles name clashes with pre-existing instanced components.

This handles in particular this case
1. Add (static mesh) foliage type FoliageA. Let's suppose the component that is added is called Component01.
2. Take snapshot
3. Reload map without saving
4. Add foliage type FoliageB. This creates a new component that is also called Component01.
5. Restore snapshot

Both FoliageA and FoliageB would use Component01 to add instances.
We remove the foliage type under the "interpretation" that Component01 is "restored" to reuse the previous foliage type
```

<a id="sym-882854"></a>

## UE::LevelSnapshots::Foliage::Private::RemoveComponentAutoRecreatedByLevelSnapshots

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Apply/ApplyDataUtils.h, строка 34 · prototype

```
void UE::LevelSnapshots::Foliage::Private::RemoveComponentAutoRecreatedByLevelSnapshots(AInstancedFoliageActor * FoliageActor,TOptional<FName> RecreatedComponentName)
```

[Разбор связанной реализации](symbols-0883.md#sym-882850)

Комментарий исходника

```
Default LS restoration will recreate all components. However, if the user said to skip restoring some of the components, we'll remove the wrongly added components again.
```

<a id="sym-882855"></a>

## UE::LevelSnapshots::Foliage::Private::BuildComponentToFoliageType

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Apply/ApplyDataUtils.h, строка 37 · prototype

```
TMap<FName,UFoliageType * > UE::LevelSnapshots::Foliage::Private::BuildComponentToFoliageType(AInstancedFoliageActor * FoliageActor)
```

[Разбор связанной реализации](symbols-0883.md#sym-882851)

Комментарий исходника

```
Returns an inverse map binding hierarchical mesh component names to the foliage type they represent.
```

<a id="sym-882856"></a>

## UE::LevelSnapshots::Foliage::Private::ApplyAssets_5dot2

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Apply/ApplyData_5dot2.cpp, строка 18 · function

```
void UE::LevelSnapshots::Foliage::Private::ApplyAssets_5dot2(FArchive & Archive,AInstancedFoliageActor * FoliageActor,const FFoliageRestorationInfo & RestorationInfo,const TMap<TSoftObjectPtr<UFoliageType>,FFoliageInfoData> & FoliageAssets,const TMap<FName,UFoliageType * > PreexistingComponentToFoliageType)
```

AST · строки 18–58

```
25 Цикл — for (auto AssetIt = FoliageAssets.CreateConstIterator(); AssetIt; ++AssetIt)
27   Объявляет — const FFoliageInfoData& FoliageInfoData = AssetIt->Value;
28   Объявляет — UFoliageType* FoliageType = AssetIt->Key.LoadSynchronous();
29   Если (!FoliageType)
31     Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Foliage type %ls is missing. Component %ls will not be restored.", *AssetIt->Key.ToString(), *FoliageInfoData.GetComponentName().Get(NAME_None).ToString())
32     Переходит к следующей итерации — continue;
35   Если (RestorationInfo.ShouldSkipFoliageType(FoliageInfoData) || !RestorationInfo.ShouldSerializeFoliageType(FoliageInfoData))
37     Переходит к следующей итерации — continue;
40   Объявляет — FFoliageInfo* FoliageInfo = FindOrAddFoliageInfo(FoliageType, FoliageActor);
41   Если (FoliageInfo)
44     Объявляет — const bool bHadAtLeastOneInstanceWhenSaved = FoliageInfoData.GetComponentName().IsSet();
45     Если (bHadAtLeastOneInstanceWhenSaved)
47       Вызывает HandleExistingFoliageUsingRequiredComponent(FoliageActor, *FoliageInfoData.GetComponentName(), PreexistingComponentToFoliageType, FoliageType)
50     Вызывает FoliageInfoData.ApplyTo(Archive, *FoliageInfo)
52   Иначе
55     Вызывает RemoveComponentAutoRecreatedByLevelSnapshots(FoliageActor, FoliageInfoData.GetComponentName())
```

<a id="sym-882857"></a>

## UE::LevelSnapshots::Foliage::Private::ApplySubobjects_5dot2

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Apply/ApplyData_5dot2.cpp, строка 60 · function

```
void UE::LevelSnapshots::Foliage::Private::ApplySubobjects_5dot2(FArchive & Archive,AInstancedFoliageActor * FoliageActor,const FFoliageRestorationInfo & RestorationInfo,const TArray<FSubobjectFoliageInfoData> & SubobjectData,const TMap<FName,UFoliageType * > PreexistingComponentToFoliageType)
```

AST с фрагментами · строки 60–106

```
67 Перебор — for (const FSubobjectFoliageInfoData& InstanceData : SubobjectData)
69   Если (RestorationInfo.ShouldSkipFoliageType(InstanceData) || !RestorationInfo.ShouldSerializeFoliageType(InstanceData))
71     Переходит к следующей итерации — continue;
74   Объявляет — UFoliageType* FoliageType = InstanceData.FindOrRecreateSubobject(FoliageActor);
75   Если (!FoliageType)
77     Вызывает UE_LOGF(LogLevelSnapshots, Error, "Failed to recreate foliage type. Skipping...")
78     Переходит к следующей итерации — continue;
81   Объявляет — bool bWasRestored = false;
82   Операция — ON_SCOPE_EXIT { if (!bWasRestored) { // Standard component restoration has already recreated the component. Remove it again. RemoveComponentAutoRecreatedByLevelSnapshots(FoliageActor, InstanceData.GetComponentName()); } }
91   Если (!InstanceData.ApplyToFoliageType(Archive, FoliageType))
93     Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Skipping restoration of foliage item due to errors.")
94     Переходит к следующей итерации — continue;
97   Объявляет — FFoliageInfo* FoliageInfo = FindOrAddFoliageInfo(FoliageType, FoliageActor);
98   Если (FoliageInfo && ensureAlwaysMsgf(InstanceData.GetComponentName(), TEXT("ComponentName is supposed to have been saved. Investigate. Maybe you used an unsupported foliage type (only EFoliageImplType::StaticMesh is supported)?")))
101     Вызывает HandleExistingFoliageUsingRequiredComponent(FoliageActor, *InstanceData.GetComponentName(), PreexistingComponentToFoliageType, FoliageType)
102     Вызывает InstanceData.ApplyToFoliageInfo(Archive, *FoliageInfo)
103     Записывает в bWasRestored значение true
```

<a id="sym-882858"></a>

## UE::LevelSnapshots::Foliage::Private::FInstancedFoliageActorData::ApplyTo_5dot2

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Apply/ApplyData_5dot2.cpp, строка 108 · function

```
void UE::LevelSnapshots::Foliage::Private::FInstancedFoliageActorData::ApplyTo_5dot2(FArchive & Archive,AInstancedFoliageActor * FoliageActor,const FPropertySelectionMap & SelectedProperties,bool bWasRecreated) const
```

AST · строки 108–116

```
110 Вызывает check(Archive.CustomVer(FSnapshotCustomVersion::GUID) >= FSnapshotCustomVersion::FoliageTypesUnreadable)
112 Объявляет — const FFoliageRestorationInfo RestorationInfo = FFoliageRestorationInfo::From(FoliageActor, SelectedProperties, bWasRecreated);
113 Объявляет — const TMap<FName, UFoliageType*> PreexistingComponentToFoliageType = BuildComponentToFoliageType(FoliageActor);
114 Вызывает ApplyAssets_5dot2(Archive, FoliageActor, RestorationInfo, FoliageAssets, PreexistingComponentToFoliageType)
115 Вызывает ApplySubobjects_5dot2(Archive, FoliageActor, RestorationInfo, SubobjectData, PreexistingComponentToFoliageType)
```

<a id="sym-882859"></a>

## UE::LevelSnapshots::Foliage::Private::ApplyAssets_Pre5dot2

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Apply/ApplyData_Pre5dot1.cpp, строка 18 · function

```
void UE::LevelSnapshots::Foliage::Private::ApplyAssets_Pre5dot2(FArchive & Archive,AInstancedFoliageActor * FoliageActor,const FFoliageRestorationInfo & RestorationInfo,const TMap<TSoftObjectPtr<UFoliageType>,FFoliageInfoData> & FoliageAssets,const TMap<FName,UFoliageType * > PreexistingComponentToFoliageType)
```

AST · строки 18–67

```
26 Объявляет — int64 DataToSkip = 0;
28 Цикл — for (auto AssetIt = FoliageAssets.CreateConstIterator(); AssetIt; ++AssetIt)
30   Объявляет — const FFoliageInfoData& FoliageInfoData = AssetIt->Value;
32   Объявляет — UFoliageType* FoliageType = AssetIt->Key.LoadSynchronous();
33   Если (!FoliageType)
35     Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Foliage type %ls is missing. Component %ls will not be restored.", *AssetIt->Key.ToString(), *FoliageInfoData.GetComponentName().Get(NAME_None).ToString())
36     Переходит к следующей итерации — continue;
39   Если (RestorationInfo.ShouldSkipFoliageType(FoliageInfoData) || !RestorationInfo.ShouldSerializeFoliageType(FoliageInfoData))
41     Переходит к следующей итерации — continue;
44   Объявляет — FFoliageInfo* FoliageInfo = FindOrAddFoliageInfo(FoliageType, FoliageActor);
45   Если (FoliageInfo)
48     Объявляет — const bool bHadAtLeastOneInstanceWhenSaved = FoliageInfoData.GetComponentName().IsSet();
49     Если (bHadAtLeastOneInstanceWhenSaved)
51       Вызывает HandleExistingFoliageUsingRequiredComponent(FoliageActor, *FoliageInfoData.GetComponentName(), PreexistingComponentToFoliageType, FoliageType)
55     Вызывает Archive.Seek(Archive.Tell() + DataToSkip)
56     Записывает в DataToSkip значение 0
58     Вызывает FoliageInfoData.ApplyTo(Archive, *FoliageInfo)
60   Иначе
63     Вызывает RemoveComponentAutoRecreatedByLevelSnapshots(FoliageActor, FoliageInfoData.GetComponentName())
64     Обновляет DataToSkip операцией += с FoliageInfoData.GetFoliageInfoArchiveSize()
```

<a id="sym-882860"></a>

## UE::LevelSnapshots::Foliage::Private::ApplySubobjects_Pre5dot2

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Apply/ApplyData_Pre5dot1.cpp, строка 69 · function

```
void UE::LevelSnapshots::Foliage::Private::ApplySubobjects_Pre5dot2(FArchive & Archive,AInstancedFoliageActor * FoliageActor,const FFoliageRestorationInfo & RestorationInfo,const TArray<FSubobjectFoliageInfoData> & SubobjectData,const TMap<FName,UFoliageType * > PreexistingComponentToFoliageType)
```

AST с фрагментами · строки 69–126

```
77 Объявляет — int64 DataToSkip = 0;
79 Перебор — for (const FSubobjectFoliageInfoData& InstanceData : SubobjectData)
81   Если (RestorationInfo.ShouldSkipFoliageType(InstanceData) || !RestorationInfo.ShouldSerializeFoliageType(InstanceData))
83     Переходит к следующей итерации — continue;
86   Объявляет — UFoliageType* FoliageType = InstanceData.FindOrRecreateSubobject(FoliageActor);
87   Если (!FoliageType)
89     Вызывает UE_LOGF(LogLevelSnapshots, Error, "Failed to recreate foliage type. Skipping...")
90     Переходит к следующей итерации — continue;
94   Вызывает Archive.Seek(Archive.Tell() + DataToSkip)
95   Записывает в DataToSkip значение 0
97   Объявляет — bool bWasRestored = false;
98   Объявляет — bool bWasPartiallyRestored = false;
99   Операция — ON_SCOPE_EXIT { if (!bWasRestored) { // Standard component restoration has already recreated the component. Remove it again. RemoveComponentAutoRecreatedByLevelSnapshots(FoliageActor, InstanceData.GetComponentName()); DataToSkip += static_cast<uint64>(bWasPartiallyRestored) * InstanceData.GetFoliageTypeArchiveSize() + InstanceData.GetFoliageInfoArchiveSize(); // Technically we have to remove the foliage info from FoliageActor ... it was already serialized into FoliageInfos } }
110   Записывает в bWasPartiallyRestored значение true
111   Если (!InstanceData.ApplyToFoliageType(Archive, FoliageType))
113     Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Skipping restoration of foliage item due to errors.")
114     Переходит к следующей итерации — continue;
117   Объявляет — FFoliageInfo* FoliageInfo = FindOrAddFoliageInfo(FoliageType, FoliageActor);
118   Если (FoliageInfo && ensureAlwaysMsgf(InstanceData.GetComponentName(), TEXT("ComponentName is supposed to have been saved. Investigate. Maybe you used an unsupported foliage type (only EFoliageImplType::StaticMesh is supported)?")))
121     Вызывает HandleExistingFoliageUsingRequiredComponent(FoliageActor, *InstanceData.GetComponentName(), PreexistingComponentToFoliageType, FoliageType)
122     Вызывает InstanceData.ApplyToFoliageInfo(Archive, *FoliageInfo)
123     Записывает в bWasRestored значение true
```

<a id="sym-882861"></a>

## UE::LevelSnapshots::Foliage::Private::FInstancedFoliageActorData::ApplyData_Pre5dot2

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Apply/ApplyData_Pre5dot1.cpp, строка 128 · function

```
void UE::LevelSnapshots::Foliage::Private::FInstancedFoliageActorData::ApplyData_Pre5dot2(FArchive & Archive,AInstancedFoliageActor * FoliageActor,const FPropertySelectionMap & SelectedProperties,bool bWasRecreated) const
```

AST · строки 128–171

```
130 Вызывает check(Archive.CustomVer(FSnapshotCustomVersion::GUID) < FSnapshotCustomVersion::FoliageTypesUnreadable)
157 Объявляет — const bool bIsSafeData = Archive.CustomVer(FSnapshotCustomVersion::GUID) < FSnapshotCustomVersion::CustomSubobjectSoftObjectPathRefactor;
158 Если (bIsSafeData || ensureMsgf(CVarAllowFoliageDataPre5dot1.GetValueOnGameThread(), TEXT("This check was already supposed to have happened in FFoliageSupport's IActorSnapshotFilter implementation")))
160   Вызывает UE_CLOGF(!bIsSafeData, LogLevelSnapshots, Warning, "Data saved before 5.1 may crash the editor (unlikely).")
162   Объявляет — const FFoliageRestorationInfo RestorationInfo = FFoliageRestorationInfo::From(FoliageActor, SelectedProperties, bWasRecreated);
163   Объявляет — const TMap<FName, UFoliageType*> PreexistingComponentToFoliageType = BuildComponentToFoliageType(FoliageActor);
164   Вызывает ApplyAssets_Pre5dot2(Archive, FoliageActor, RestorationInfo, FoliageAssets, PreexistingComponentToFoliageType)
165   Вызывает ApplySubobjects_Pre5dot2(Archive, FoliageActor, RestorationInfo, SubobjectData, PreexistingComponentToFoliageType)
167 Иначе
169   Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Use \"LevelSnapshots.DangerousAllowFoliageDataPre5dot1 true\" to enable restoring foliage data from before 5.2 (may crash).")
```

<a id="sym-882862"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageRestorationInfo::From

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Apply/FoliageRestorationInfo.cpp, строка 13 · function

```
UE::LevelSnapshots::Foliage::Private::FFoliageRestorationInfo UE::LevelSnapshots::Foliage::Private::FFoliageRestorationInfo::From(AInstancedFoliageActor * Object,const FPropertySelectionMap & SelectionMap,bool bWasRecreated)
```

Границы Ctags · строки 13–34

```
15 Объявляет — FFoliageRestorationInfo Result;
16 Записывает в Result.bWasRecreated значение bWasRecreated
18 Объявляет — const FRestorableObjectSelection ObjectSelection = SelectionMap.GetObjectSelection(Object);
19 Если (const FAddedAndRemovedComponentInfo* ComponentInfo = ObjectSelection.GetComponentSelection())
21   Записывает в Result.EditorWorldComponentsToRemove значение ComponentInfo->EditorWorldComponentsToRemove.Array()
22   Записывает в Result.SnapshotComponentsToAdd значение ComponentInfo->SnapshotComponentsToAdd.Array()
25 Перебор — for (UHierarchicalInstancedStaticMeshComponent* FoliageComp : TInlineComponentArray<UHierarchicalInstancedStaticMeshComponent*>(Object))
27   Если (SelectionMap.HasChanges(FoliageComp))
29     Вызывает Result.ModifiedComponents.Add(FoliageComp)
33 Возвращает Result
```

<a id="sym-882863"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageRestorationInfo::ShouldSkipFoliageType

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Apply/FoliageRestorationInfo.cpp, строка 36 · function

```
bool UE::LevelSnapshots::Foliage::Private::FFoliageRestorationInfo::ShouldSkipFoliageType(const FFoliageInfoData & SavedData) const
```

Границы Ctags · строки 36–39

```
38 Возвращает SavedData.GetImplType() != EFoliageImplType::StaticMesh
```

<a id="sym-882864"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageRestorationInfo::ShouldSerializeFoliageType

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Apply/FoliageRestorationInfo.cpp, строка 41 · function

```
bool UE::LevelSnapshots::Foliage::Private::FFoliageRestorationInfo::ShouldSerializeFoliageType(const FFoliageInfoData & SavedData) const
```

Границы Ctags · строки 41–67

```
43 Если (bWasRecreated)
45   Возвращает true
48 Если (TOptional<FName> CompName = SavedData.GetComponentName(); CompName && SavedData.GetImplType() == EFoliageImplType::StaticMesh)
50   Объявляет — const bool bIsAddedComponent = SnapshotComponentsToAdd.ContainsByPredicate( [CompName](const TWeakObjectPtr<UActorComponent>& Component) { return Component.IsValid() && Component->GetFName().IsEqual(*CompName); });
55   Объявляет — const bool bIsModifiedComponent = ModifiedComponents.ContainsByPredicate( [CompName](const UActorComponent* Component) { return Component->GetFName().IsEqual(*CompName); });
61   Возвращает bIsAddedComponent || bIsModifiedComponent
65 Вызывает UE_CLOGF(SavedData.GetImplType() != EFoliageImplType::StaticMesh, LogLevelSnapshots, Warning, "Only static mesh foliage is supported")
66 Возвращает false
```

<a id="sym-882865"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageRestorationInfo::ShouldSerializeFoliageType::__anona7455eb00102

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Apply/FoliageRestorationInfo.cpp, строка 52 · function

```
UE::LevelSnapshots::Foliage::Private::FFoliageRestorationInfo::ShouldSerializeFoliageType::__anona7455eb00102(const TWeakObjectPtr<UActorComponent>& Component)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — [CompName]
53 Возвращает Component.IsValid() && Component->GetFName().IsEqual(*CompName)
```

<a id="sym-882866"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageRestorationInfo::ShouldSerializeFoliageType::__anona7455eb00202

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Apply/FoliageRestorationInfo.cpp, строка 57 · function

```
UE::LevelSnapshots::Foliage::Private::FFoliageRestorationInfo::ShouldSerializeFoliageType::__anona7455eb00202(const UActorComponent* Component)
```

Лямбда AST · строки 57–59

```
56 Захват лямбды — [CompName]
58 Возвращает Component->GetFName().IsEqual(*CompName)
```

<a id="sym-882867"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageRestorationInfo::From

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Apply/FoliageRestorationInfo.h, строка 25 · prototype

```
FFoliageRestorationInfo UE::LevelSnapshots::Foliage::Private::FFoliageRestorationInfo::From(AInstancedFoliageActor * Object,const FPropertySelectionMap & SelectionMap,bool bWasRecreated)
```

[Разбор связанной реализации](symbols-0883.md#sym-882862)

<a id="sym-882868"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageRestorationInfo::ShouldSkipFoliageType

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Apply/FoliageRestorationInfo.h, строка 27 · prototype

```
bool UE::LevelSnapshots::Foliage::Private::FFoliageRestorationInfo::ShouldSkipFoliageType(const FFoliageInfoData & SavedData) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882863)

<a id="sym-882869"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageRestorationInfo::ShouldSerializeFoliageType

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Apply/FoliageRestorationInfo.h, строка 28 · prototype

```
bool UE::LevelSnapshots::Foliage::Private::FFoliageRestorationInfo::ShouldSerializeFoliageType(const FFoliageInfoData & SavedData) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882864)

<a id="sym-882870"></a>

## UE::LevelSnapshots::Foliage::Private::AsName

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/FoliageInfoData.cpp, строка 15 · function

```
FString UE::LevelSnapshots::Foliage::Private::AsName(EFoliageImplType ImplType)
```

AST · строки 15–32

```
17 Выбор ветви — switch(ImplType)
19   Ветка EFoliageImplType::StaticMesh
20     Возвращает FString("StaticMesh")
21   Ветка EFoliageImplType::Actor
22     Возвращает FString("Actor")
23   Ветка EFoliageImplType::ISMActor
24     Возвращает FString("ISMActor")
26   Ветка EFoliageImplType::Unknown
27     Возвращает FString("Unknown")
28   Ветка default
29     Вызывает ensureMsgf(false, TEXT("Update this switch case."))
30     Возвращает FString("NewType (Update FoliageInfoData.cpp)")
```

<a id="sym-882871"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageInfoData::SerializeInternal

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/FoliageInfoData.cpp, строка 35 · function

```
FArchive & UE::LevelSnapshots::Foliage::Private::FFoliageInfoData::SerializeInternal(FArchive & Ar)
```

Границы Ctags · строки 35–50

```
37 Операция — Ar << ImplType
38 Операция — Ar << ComponentName
39 Если (Ar.CustomVer(FSnapshotCustomVersion::GUID) < FSnapshotCustomVersion::CustomSubobjectSoftObjectPathRefactor)
41   Операция — Ar << SerializedData_DEPRECATED
43 Иначе
45   Вызывает check(Ar.CustomVer(FSnapshotCustomVersion::GUID) >= FSnapshotCustomVersion::FoliageTypesUnreadable)
46   Операция — Ar << FoliageInfoArchiveSize
47   Операция — Ar << ArchiveTellBeforeSerialization
49 Возвращает Ar
```

<a id="sym-882872"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageInfoData::FillDataMembersAndWriteFoliageInfoIntoArchive

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/FoliageInfoData.cpp, строка 52 · function

```
void UE::LevelSnapshots::Foliage::Private::FFoliageInfoData::FillDataMembersAndWriteFoliageInfoIntoArchive(FArchive & Archive,FFoliageInfo & DataToReadFrom)
```

Границы Ctags · строки 52–64

```
54 Записывает в ArchiveTellBeforeSerialization значение Archive.Tell()
55 Записывает в ImplType значение DataToReadFrom.Type
57 Объявляет — const bool bIsComponentValid = DataToReadFrom.GetComponent() != nullptr;
58 Записывает в ComponentName значение bIsComponentValid ? DataToReadFrom.GetComponent()->GetFName() : FName(NAME_None)
59 Вызывает UE_CLOGF(!bIsComponentValid, LogLevelSnapshots, Warning, "Could not save component for ImplType %ls", *AsName(ImplType))
61 Объявляет — int64 ArchivePos = Archive.Tell();
62 Операция — Archive << DataToReadFrom
63 Записывает в FoliageInfoArchiveSize значение Archive.Tell() - ArchivePos
```

<a id="sym-882873"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageInfoData::ApplyTo

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/FoliageInfoData.cpp, строка 66 · function

```
void UE::LevelSnapshots::Foliage::Private::FFoliageInfoData::ApplyTo(FArchive & Archive,FFoliageInfo & DataToWriteInto) const
```

Границы Ctags · строки 66–85

```
69 Вызывает DataToWriteInto.Implementation.Reset()
71 Если (Archive.CustomVer(FSnapshotCustomVersion::GUID) >= FSnapshotCustomVersion::CustomSubobjectSoftObjectPathRefactor)
73   Вызывает Archive.Seek(ArchiveTellBeforeSerialization)
74   Операция — Archive << DataToWriteInto
76 Иначе
78   Объявляет — FMemoryReader MemoryReader(SerializedData_DEPRECATED, true);
79   Объявляет — FObjectAndNameAsStringProxyArchive RootArchive(MemoryReader, false);
80   Вызывает RootArchive.SetCustomVersions(Archive.GetCustomVersions())
81   Операция — RootArchive << DataToWriteInto
84 Вызывает DataToWriteInto.RecomputeHash()
```

<a id="sym-882874"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageInfoData::SerializeInternal

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/FoliageInfoData.h, строка 27 · prototype

```
FArchive & UE::LevelSnapshots::Foliage::Private::FFoliageInfoData::SerializeInternal(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0883.md#sym-882871)

<a id="sym-882875"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageInfoData::FillDataMembersAndWriteFoliageInfoIntoArchive

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/FoliageInfoData.h, строка 32 · prototype

```
void UE::LevelSnapshots::Foliage::Private::FFoliageInfoData::FillDataMembersAndWriteFoliageInfoIntoArchive(FArchive & Archive,FFoliageInfo & DataToReadFrom)
```

[Разбор связанной реализации](symbols-0883.md#sym-882872)

Комментарий исходника

```
Saves FFoliageInfo into the archive and updates our data members. The our data members are NOT saved into the archive at this point.
```

<a id="sym-882876"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageInfoData::ApplyTo

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/FoliageInfoData.h, строка 37 · prototype

```
void UE::LevelSnapshots::Foliage::Private::FFoliageInfoData::ApplyTo(FArchive & Archive,FFoliageInfo & DataToWriteInto) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882873)

Комментарий исходника

```
Given an archive containing data written by FillDataMembersAndWriteFoliageInfoIntoArchive previously and applies that data to the FFoliageInfo.
5.0 and before still uses SerializedData_DEPRECATED for this while 5.2 and beyond seeks to ArchiveTellBeforeSerialization and then reads.
```

<a id="sym-882877"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageInfoData::GetImplType

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/FoliageInfoData.h, строка 39 · function

```
EFoliageImplType UE::LevelSnapshots::Foliage::Private::FFoliageInfoData::GetImplType() const
```

AST · строки 39–39

```
39 Возвращает ImplType
```

<a id="sym-882878"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageInfoData::GetComponentName

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/FoliageInfoData.h, строка 40 · function

```
TOptional<FName> UE::LevelSnapshots::Foliage::Private::FFoliageInfoData::GetComponentName() const
```

AST · строки 40–40

```
40 Возвращает ImplType == EFoliageImplType::StaticMesh && !ComponentName.IsNone() ? TOptional<FName>(ComponentName) : TOptional<FName>()
```

<a id="sym-882879"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageInfoData::GetFoliageInfoArchiveSize

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/FoliageInfoData.h, строка 42 · function

```
int64 UE::LevelSnapshots::Foliage::Private::FFoliageInfoData::GetFoliageInfoArchiveSize() const
```

AST · строки 42–42

```
42 Возвращает FoliageInfoArchiveSize
```

<a id="sym-882880"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageInfoData::GetArchiveTellBeforeSerialization

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/FoliageInfoData.h, строка 43 · function

```
int64 UE::LevelSnapshots::Foliage::Private::FFoliageInfoData::GetArchiveTellBeforeSerialization() const
```

AST · строки 43–43

```
43 Возвращает ArchiveTellBeforeSerialization
```

<a id="sym-882881"></a>

## UE::LevelSnapshots::Foliage::Private::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/FoliageInfoData.h, строка 45 · function

```
FArchive & UE::LevelSnapshots::Foliage::Private::operator <<(FArchive & Ar,FFoliageInfoData & MeshInfo)
```

Возвращает результат MeshInfo.SerializeInternal с аргументами Ar. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 45–48

```
47 Возвращает MeshInfo.SerializeInternal(Ar)
```

<a id="sym-882882"></a>

## UE::LevelSnapshots::Foliage::Private::SaveAsset

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/InstancedFoliageActorData.cpp, строка 14 · function

```
void UE::LevelSnapshots::Foliage::Private::SaveAsset(FArchive & Archive,UFoliageType * FoliageType,FFoliageInfo & FoliageInfo,TMap<TSoftObjectPtr<UFoliageType>,FFoliageInfoData> & FoliageAssets)
```

AST · строки 14–18

```
16 Объявляет — FFoliageInfoData& InfoData = FoliageAssets.Add(FoliageType);
17 Вызывает InfoData.FillDataMembersAndWriteFoliageInfoIntoArchive(Archive, FoliageInfo)
```

<a id="sym-882883"></a>

## UE::LevelSnapshots::Foliage::Private::SaveSubobject

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/InstancedFoliageActorData.cpp, строка 20 · function

```
void UE::LevelSnapshots::Foliage::Private::SaveSubobject(FArchive & Archive,UFoliageType * FoliageType,FFoliageInfo & FoliageInfo,TArray<FSubobjectFoliageInfoData> & SubobjectData)
```

AST · строки 20–25

```
22 Объявляет — FSubobjectFoliageInfoData Data;
23 Вызывает Data.FillDataMembersAndSerializeFoliageTypeAndInfoIntoArchive(Archive, FoliageType, FoliageInfo)
24 Вызывает SubobjectData.Emplace(Data)
```

<a id="sym-882884"></a>

## UE::LevelSnapshots::Foliage::Private::FInstancedFoliageActorData::CaptureData

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/InstancedFoliageActorData.cpp, строка 27 · function

```
void UE::LevelSnapshots::Foliage::Private::FInstancedFoliageActorData::CaptureData(FArchive & Archive,AInstancedFoliageActor * FoliageActor)
```

AST · строки 27–67

```
29 Объявляет — FInstancedFoliageActorData Data;
32 Объявляет — const int64 LocBeforeWrite = Archive.Tell();
33 Объявляет — int64 Offset = 0;
34 Операция — Archive << Offset
37 Вызывает FoliageActor->ForEachFoliageInfo([&Archive, FoliageActor, &Data](UFoliageType* FoliageType, FFoliageInfo& FoliageInfo) { FFoliageImpl* Impl = FoliageInfo.Implementation.Get(); if (!FoliageType || !Impl) { return true; } const bool bIsSubobject = FoliageType->IsIn(FoliageActor); if (bIsSubobject) { SaveSubobject(Archive, FoliageType, FoliageInfo, Data.SubobjectData); } else { SaveAsset(Archive, FoliageType, FoliageInfo, Data.FoliageAssets); } return true; })
59 Записывает в Offset значение Archive.Tell() - LocBeforeWrite
60 Вызывает Archive.Seek(LocBeforeWrite)
61 Операция — Archive << Offset
63 Вызывает Archive.Seek(LocBeforeWrite + Offset)
66 Операция — Archive << Data
```

<a id="sym-882885"></a>

## UE::LevelSnapshots::Foliage::Private::FInstancedFoliageActorData::CaptureData::__anon4bdef1aa0102

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/InstancedFoliageActorData.cpp, строка 38 · function

```
UE::LevelSnapshots::Foliage::Private::FInstancedFoliageActorData::CaptureData::__anon4bdef1aa0102(UFoliageType* FoliageType, FFoliageInfo& FoliageInfo)
```

Лямбда AST · строки 38–56

```
37 Захват лямбды — [&Archive, FoliageActor, &Data]
39 Объявляет — FFoliageImpl* Impl = FoliageInfo.Implementation.Get();
40 Если (!FoliageType || !Impl)
42   Возвращает true
45 Объявляет — const bool bIsSubobject = FoliageType->IsIn(FoliageActor);
46 Если (bIsSubobject)
48   Вызывает SaveSubobject(Archive, FoliageType, FoliageInfo, Data.SubobjectData)
50 Иначе
52   Вызывает SaveAsset(Archive, FoliageType, FoliageInfo, Data.FoliageAssets)
55 Возвращает true
```

<a id="sym-882886"></a>

## UE::LevelSnapshots::Foliage::Private::FInstancedFoliageActorData::LoadAndApplyTo

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/InstancedFoliageActorData.cpp, строка 69 · function

```
void UE::LevelSnapshots::Foliage::Private::FInstancedFoliageActorData::LoadAndApplyTo(FArchive & Archive,AInstancedFoliageActor * FoliageActor,const FPropertySelectionMap & SelectedProperties,bool bWasRecreated)
```

AST · строки 69–97

```
71 Объявляет — FInstancedFoliageActorData CurrentFoliageData;
72 Если (Archive.CustomVer(FSnapshotCustomVersion::GUID) < FSnapshotCustomVersion::CustomSubobjectSoftObjectPathRefactor)
75   Объявляет — FInstancedFoliageActorData Data;
76   Операция — Archive << Data
77   Вызывает Data.ApplyData_Pre5dot2(Archive, FoliageActor, SelectedProperties, bWasRecreated)
79 Иначе
82   Вызывает checkf(Archive.CustomVer(FSnapshotCustomVersion::GUID) >= FSnapshotCustomVersion::FoliageTypesUnreadable, TEXT("Data from CustomSubobjectSoftObjectPathRefactor <= x < FoliageTypesUnreadable should have been discarded by the IActorSnapshotFilter implementation!") )
87   Объявляет — int64 Offset = 0;
88   Операция — Archive << Offset
91   Вызывает Archive.Seek(Offset)
92   Объявляет — FInstancedFoliageActorData Data;
93   Операция — Archive << Data
95   Вызывает Data.ApplyTo_5dot2(Archive, FoliageActor, SelectedProperties, bWasRecreated)
```

<a id="sym-882887"></a>

## UE::LevelSnapshots::Foliage::Private::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/InstancedFoliageActorData.cpp, строка 99 · function

```
FArchive & UE::LevelSnapshots::Foliage::Private::operator <<(FArchive & Archive,FInstancedFoliageActorData & Data)
```

Границы Ctags · строки 99–104

```
101 Операция — Archive << Data.FoliageAssets
102 Операция — Archive << Data.SubobjectData
103 Возвращает Archive
```

<a id="sym-882888"></a>

## UE::LevelSnapshots::Foliage::Private::FInstancedFoliageActorData::ApplyData_Pre5dot2

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/InstancedFoliageActorData.h, строка 33 · prototype

```
void UE::LevelSnapshots::Foliage::Private::FInstancedFoliageActorData::ApplyData_Pre5dot2(FArchive & Archive,AInstancedFoliageActor * FoliageActor,const FPropertySelectionMap & SelectedProperties,bool bWasRecreated) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882861)

Комментарий исходника

```
Serialization version pre 5.1. Data saved in 5.1 is discarded. Looks up saved foliage types and restores the passed in foliage actor.
```

<a id="sym-882889"></a>

## UE::LevelSnapshots::Foliage::Private::FInstancedFoliageActorData::ApplyTo_5dot2

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/InstancedFoliageActorData.h, строка 36 · prototype

```
void UE::LevelSnapshots::Foliage::Private::FInstancedFoliageActorData::ApplyTo_5dot2(FArchive & Archive,AInstancedFoliageActor * FoliageActor,const FPropertySelectionMap & SelectedProperties,bool bWasRecreated) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882858)

Комментарий исходника

```
Serialization version starting 5.2. Data saved in 5.1 is discarded.
```

<a id="sym-882890"></a>

## UE::LevelSnapshots::Foliage::Private::FInstancedFoliageActorData::CaptureData

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/InstancedFoliageActorData.h, строка 43 · prototype

```
void UE::LevelSnapshots::Foliage::Private::FInstancedFoliageActorData::CaptureData(FArchive & Archive,AInstancedFoliageActor * FoliageActor)
```

[Разбор связанной реализации](symbols-0883.md#sym-882884)

Комментарий исходника

```
Saves foliage actor into this object
```

<a id="sym-882891"></a>

## UE::LevelSnapshots::Foliage::Private::FInstancedFoliageActorData::LoadAndApplyTo

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/InstancedFoliageActorData.h, строка 46 · prototype

```
void UE::LevelSnapshots::Foliage::Private::FInstancedFoliageActorData::LoadAndApplyTo(FArchive & Archive,AInstancedFoliageActor * FoliageActor,const FPropertySelectionMap & SelectedProperties,bool bWasRecreated)
```

[Разбор связанной реализации](symbols-0883.md#sym-882886)

Комментарий исходника

```
Loads the saved foliage data and applies it to FoliageActor respecting the selection in SelectedProperties.
```

<a id="sym-882892"></a>

## UE::LevelSnapshots::Foliage::Private::FSubobjectFoliageInfoData::SerializeInternal

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/SubobjectFoliageInfoData.cpp, строка 15 · function

```
FArchive & UE::LevelSnapshots::Foliage::Private::FSubobjectFoliageInfoData::SerializeInternal(FArchive & Ar)
```

Границы Ctags · строки 15–29

```
17 Операция — Ar << static_cast<FFoliageInfoData&>(*this)
18 Операция — Ar << Class
19 Операция — Ar << SubobjectName
20 Если (Ar.CustomVer(FSnapshotCustomVersion::GUID) < FSnapshotCustomVersion::CustomSubobjectSoftObjectPathRefactor)
22   Операция — Ar << SerializedSubobjectData_DEPRECATED
24 Иначе
26   Операция — Ar << FoliageTypeArchiveSize
28 Возвращает Ar
```

<a id="sym-882893"></a>

## UE::LevelSnapshots::Foliage::Private::FSubobjectFoliageInfoData::FillDataMembersAndSerializeFoliageTypeAndInfoIntoArchive

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/SubobjectFoliageInfoData.cpp, строка 31 · function

```
void UE::LevelSnapshots::Foliage::Private::FSubobjectFoliageInfoData::FillDataMembersAndSerializeFoliageTypeAndInfoIntoArchive(FArchive & Archive,UFoliageType * FoliageSubobject,FFoliageInfo & FoliageInfo)
```

Границы Ctags · строки 31–41

```
33 Вызывает FFoliageInfoData::FillDataMembersAndWriteFoliageInfoIntoArchive(Archive, FoliageInfo)
35 Записывает в Class значение FoliageSubobject->GetClass()
36 Записывает в SubobjectName значение FoliageSubobject->GetFName()
38 Объявляет — const int64 ArchivePos = Archive.Tell();
39 Вызывает FoliageSubobject->Serialize(Archive)
40 Обновляет FoliageTypeArchiveSize операцией += с Archive.Tell() - ArchivePos
```

<a id="sym-882894"></a>

## UE::LevelSnapshots::Foliage::Private::FSubobjectFoliageInfoData::FindOrRecreateSubobject

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/SubobjectFoliageInfoData.cpp, строка 43 · function

```
UFoliageType * UE::LevelSnapshots::Foliage::Private::FSubobjectFoliageInfoData::FindOrRecreateSubobject(AInstancedFoliageActor * Outer) const
```

Границы Ctags · строки 43–52

```
45 Если (UObject* FoundObject = StaticFindObjectFast(nullptr, Outer, SubobjectName))
47   Вызывает UE_CLOGF(FoundObject->GetClass() != Class, LogLevelSnapshots, Warning, "Name collision for foliage type %ls", *FoundObject->GetPathName())
48   Возвращает Cast<UFoliageType>(FoundObject)
51 Возвращает NewObject<UFoliageType>(Outer, Class, SubobjectName, RF_Transactional)
```

<a id="sym-882895"></a>

## UE::LevelSnapshots::Foliage::Private::FSubobjectFoliageInfoData::ApplyToFoliageType

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/SubobjectFoliageInfoData.cpp, строка 54 · function

```
bool UE::LevelSnapshots::Foliage::Private::FSubobjectFoliageInfoData::ApplyToFoliageType(FArchive & Archive,UFoliageType * FoliageSubobject) const
```

Границы Ctags · строки 54–78

```
56 Если (Archive.CustomVer(FSnapshotCustomVersion::GUID) >= FSnapshotCustomVersion::CustomSubobjectSoftObjectPathRefactor)
58   Вызывает Archive.Seek(GetArchiveTellBeforeSerialization() + GetFoliageInfoArchiveSize())
59   Вызывает FoliageSubobject->Serialize(Archive)
61 Иначе
63   Объявляет — FMemoryReader MemoryReader(SerializedSubobjectData_DEPRECATED, true);
64   Объявляет — constexpr bool bLoadIfFindFails = true;
65   Объявляет — FObjectAndNameAsStringProxyArchive RootArchive(MemoryReader, bLoadIfFindFails);
66   Вызывает FoliageSubobject->Serialize(RootArchive)
69 Если (UFoliageType_InstancedStaticMesh* MeshFoliageType = Cast<UFoliageType_InstancedStaticMesh>(FoliageSubobject) ; ensureMsgf(MeshFoliageType, TEXT("Only static mesh foliage is supported right now")))
73   Вызывает UE_CLOGF(!MeshFoliageType->Mesh, LogLevelSnapshots, Error, "Reference to foliage mesh was corrupted.")
74   Возвращает MeshFoliageType->Mesh != nullptr
77 Возвращает true
```

<a id="sym-882896"></a>

## UE::LevelSnapshots::Foliage::Private::FSubobjectFoliageInfoData::ApplyToFoliageInfo

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/SubobjectFoliageInfoData.cpp, строка 80 · function

```
void UE::LevelSnapshots::Foliage::Private::FSubobjectFoliageInfoData::ApplyToFoliageInfo(FArchive & Archive,FFoliageInfo & DataToWriteInto) const
```

Передаёт управление FFoliageInfoData::ApplyTo с аргументами Archive, DataToWriteInto. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 80–83

```
82 Вызывает FFoliageInfoData::ApplyTo(Archive, DataToWriteInto)
```

<a id="sym-882897"></a>

## UE::LevelSnapshots::Foliage::Private::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/SubobjectFoliageInfoData.h, строка 16 · prototype

```
FArchive & UE::LevelSnapshots::Foliage::Private::operator <<(FArchive & Ar,FSubobjectFoliageInfoData & Data)
```

[Разбор связанной реализации](symbols-0883.md#sym-882904)

<a id="sym-882898"></a>

## UE::LevelSnapshots::Foliage::Private::FSubobjectFoliageInfoData::SerializeInternal

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/SubobjectFoliageInfoData.h, строка 28 · prototype

```
FArchive & UE::LevelSnapshots::Foliage::Private::FSubobjectFoliageInfoData::SerializeInternal(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0883.md#sym-882892)

<a id="sym-882899"></a>

## UE::LevelSnapshots::Foliage::Private::FSubobjectFoliageInfoData::FillDataMembersAndSerializeFoliageTypeAndInfoIntoArchive

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/SubobjectFoliageInfoData.h, строка 32 · prototype

```
void UE::LevelSnapshots::Foliage::Private::FSubobjectFoliageInfoData::FillDataMembersAndSerializeFoliageTypeAndInfoIntoArchive(FArchive & Archive,UFoliageType * FoliageSubobject,FFoliageInfo & FoliageInfo)
```

[Разбор связанной реализации](symbols-0883.md#sym-882893)

<a id="sym-882900"></a>

## UE::LevelSnapshots::Foliage::Private::FSubobjectFoliageInfoData::FindOrRecreateSubobject

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/SubobjectFoliageInfoData.h, строка 34 · prototype

```
UFoliageType * UE::LevelSnapshots::Foliage::Private::FSubobjectFoliageInfoData::FindOrRecreateSubobject(AInstancedFoliageActor * Outer) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882894)

<a id="sym-882901"></a>

## UE::LevelSnapshots::Foliage::Private::FSubobjectFoliageInfoData::ApplyToFoliageType

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/SubobjectFoliageInfoData.h, строка 35 · prototype

```
bool UE::LevelSnapshots::Foliage::Private::FSubobjectFoliageInfoData::ApplyToFoliageType(FArchive & Archive,UFoliageType * FoliageSubobject) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882895)

<a id="sym-882902"></a>

## UE::LevelSnapshots::Foliage::Private::FSubobjectFoliageInfoData::ApplyToFoliageInfo

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/SubobjectFoliageInfoData.h, строка 36 · prototype

```
void UE::LevelSnapshots::Foliage::Private::FSubobjectFoliageInfoData::ApplyToFoliageInfo(FArchive & Archive,FFoliageInfo & DataToWriteInto) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882896)

<a id="sym-882903"></a>

## UE::LevelSnapshots::Foliage::Private::FSubobjectFoliageInfoData::GetFoliageTypeArchiveSize

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/SubobjectFoliageInfoData.h, строка 38 · function

```
int64 UE::LevelSnapshots::Foliage::Private::FSubobjectFoliageInfoData::GetFoliageTypeArchiveSize() const
```

AST · строки 38–38

```
38 Возвращает FoliageTypeArchiveSize
```

<a id="sym-882904"></a>

## UE::LevelSnapshots::Foliage::Private::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/Data/SubobjectFoliageInfoData.h, строка 40 · function

```
FArchive & UE::LevelSnapshots::Foliage::Private::operator <<(FArchive & Ar,FSubobjectFoliageInfoData & Data)
```

Возвращает результат Data.SerializeInternal с аргументами Ar. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 40–43

```
42 Возвращает Data.SerializeInternal(Ar)
```

<a id="sym-882905"></a>

## UE::LevelSnapshots::Foliage::Private::EnableRequiredFoliageProperties

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.cpp, строка 28 · function

```
void UE::LevelSnapshots::Foliage::Private::EnableRequiredFoliageProperties(ILevelSnapshotsModule & Module)
```

AST · строки 28–62

```
30 Объявляет — FProperty* InstanceReorderTable = UInstancedStaticMeshComponent::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UInstancedStaticMeshComponent, InstanceReorderTable));
32 Объявляет — UClass* HierarchicalClass = UHierarchicalInstancedStaticMeshComponent::StaticClass();
33 Объявляет — FProperty* SortedInstances = HierarchicalClass->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UHierarchicalInstancedStaticMeshComponent, SortedInstances));
34 Объявляет — FProperty* NumBuiltInstances = HierarchicalClass->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UHierarchicalInstancedStaticMeshComponent, NumBuiltInstances));
35 Объявляет — FProperty* NumBuiltRenderInstances = HierarchicalClass->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UHierarchicalInstancedStaticMeshComponent, NumBuiltRenderInstances));
36 Объявляет — FProperty* BuiltInstanceBounds = HierarchicalClass->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UHierarchicalInstancedStaticMeshComponent, BuiltInstanceBounds));
37 Объявляет — FProperty* UnbuiltInstanceBounds = HierarchicalClass->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UHierarchicalInstancedStaticMeshComponent, UnbuiltInstanceBounds));
38 Объявляет — FProperty* UnbuiltInstanceBoundsList = HierarchicalClass->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UHierarchicalInstancedStaticMeshComponent, UnbuiltInstanceBoundsList));
39 Объявляет — FProperty* bEnableDensityScaling = HierarchicalClass->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UHierarchicalInstancedStaticMeshComponent, bEnableDensityScaling));
40 Объявляет — FProperty* OcclusionLayerNumNodes = HierarchicalClass->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UHierarchicalInstancedStaticMeshComponent, OcclusionLayerNumNodes));
41 Объявляет — FProperty* CacheMeshExtendedBounds = HierarchicalClass->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UHierarchicalInstancedStaticMeshComponent, CacheMeshExtendedBounds));
42 Объявляет — FProperty* bDisableCollision = HierarchicalClass->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UHierarchicalInstancedStaticMeshComponent, bDisableCollision));
43 Объявляет — FProperty* InstanceCountToRender = HierarchicalClass->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UHierarchicalInstancedStaticMeshComponent, InstanceCountToRender));
45 Если (ensure(InstanceReorderTable))
47   Вызывает Module.AddExplicitilySupportedProperties({ InstanceReorderTable, SortedInstances, NumBuiltInstances, NumBuiltRenderInstances, BuiltInstanceBounds, UnbuiltInstanceBounds, UnbuiltInstanceBoundsList, bEnableDensityScaling, OcclusionLayerNumNodes, CacheMeshExtendedBounds, bDisableCollision, InstanceCountToRender })
```

<a id="sym-882906"></a>

## UE::LevelSnapshots::Foliage::Private::FindFoliageInfoFor

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.cpp, строка 64 · function

```
UFoliageType * UE::LevelSnapshots::Foliage::Private::FindFoliageInfoFor(UHierarchicalInstancedStaticMeshComponent * Component)
```

AST · строки 64–81

```
66 Объявляет — AInstancedFoliageActor* Foliage = Cast<AInstancedFoliageActor>(Component->GetOwner());
67 Если (!LIKELY(Foliage))
69   Возвращает nullptr
72 Цикл — for (auto FoliageIt = Foliage->GetFoliageInfos().CreateConstIterator(); FoliageIt; ++FoliageIt)
74   Если (FoliageIt->Value->Implementation->IsOwnedComponent(Component))
76     Возвращает FoliageIt->Key
80 Возвращает nullptr
```

<a id="sym-882907"></a>

## UE::LevelSnapshots::Foliage::Private::FindFoliageInfoFor

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.cpp, строка 83 · function

```
UFoliageType * UE::LevelSnapshots::Foliage::Private::FindFoliageInfoFor(UActorComponent * Component)
```

AST · строки 83–90

```
85 Если (UHierarchicalInstancedStaticMeshComponent* Comp = Cast<UHierarchicalInstancedStaticMeshComponent>(Component))
87   Возвращает FindFoliageInfoFor(Comp)
89 Возвращает nullptr
```

<a id="sym-882908"></a>

## UE::LevelSnapshots::Foliage::Private::RebuildChangedFoliageComponents

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.cpp, строка 92 · function

```
void UE::LevelSnapshots::Foliage::Private::RebuildChangedFoliageComponents(AInstancedFoliageActor * FoliageActor,const FPropertySelectionMap & SelectionMap,bool bWasRecreated)
```

AST · строки 92–123

```
94 Объявляет — const FRestorableObjectSelection FoliageSelection = SelectionMap.GetObjectSelection(FoliageActor);
95 Объявляет — const FAddedAndRemovedComponentInfo* RecreatedComponentInfo = FoliageSelection.GetComponentSelection();
97 Объявляет — TInlineComponentArray<UHierarchicalInstancedStaticMeshComponent*> Components(FoliageActor);
98 Перебор — for (UHierarchicalInstancedStaticMeshComponent* Comp : Components)
100   Объявляет — const FRestorableObjectSelection ObjectSelection = SelectionMap.GetObjectSelection(Comp);
102   Объявляет — const FPropertySelection* CompPropertySelection = ObjectSelection.GetPropertySelection();
103   Объявляет — const bool bHasChangedProperties = CompPropertySelection && !CompPropertySelection->IsEmpty();
104   Объявляет — const bool bComponentWasRecreated = RecreatedComponentInfo && Algo::FindByPredicate(RecreatedComponentInfo->SnapshotComponentsToAdd, [Comp](TWeakObjectPtr<UActorComponent> SnapshotComp) { return SnapshotComp->GetFName().IsEqual(Comp->GetFName()); }) != nullptr;
109   Если (bWasRecreated || bHasChangedProperties || bComponentWasRecreated)
113     Объявляет — TArray<FTransform> InstanceTransforms;
114     Вызывает InstanceTransforms.SetNumUninitialized(Comp->GetInstanceCount())
115     Цикл — for (int32 i = 0; i < Comp->GetInstanceCount(); ++i)
117       Вызывает Comp->GetInstanceTransform(i, InstanceTransforms[i])
119     Вызывает Comp->ClearInstances()
120     Вызывает Comp->AddInstances(InstanceTransforms, false)
```

<a id="sym-882909"></a>

## UE::LevelSnapshots::Foliage::Private::RebuildChangedFoliageComponents::__anon8972c5920102

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.cpp, строка 105 · function

```
UE::LevelSnapshots::Foliage::Private::RebuildChangedFoliageComponents::__anon8972c5920102(TWeakObjectPtr<UActorComponent> SnapshotComp)
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — [Comp]
106 Возвращает SnapshotComp->GetFName().IsEqual(Comp->GetFName())
```

<a id="sym-882910"></a>

## UE::LevelSnapshots::Foliage::Private::UpdateFoliageUI

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.cpp, строка 125 · function

```
void UE::LevelSnapshots::Foliage::Private::UpdateFoliageUI()
```

AST · строки 125–131

```
127 Ветка препроцессора — #if WITH_EDITOR
128   Объявляет — IFoliageEditModule& FoliageEditModule = FModuleManager::Get().GetModuleChecked<IFoliageEditModule>("FoliageEdit");
129   Вызывает FoliageEditModule.UpdateMeshList()
```

<a id="sym-882911"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::Register

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.cpp, строка 133 · function

```
void UE::LevelSnapshots::Foliage::Private::FFoliageSupport::Register(ILevelSnapshotsModule & Module)
```

AST · строки 133–142

```
135 Вызывает EnableRequiredFoliageProperties(Module)
137 Объявляет — const TSharedRef<FFoliageSupport> FoliageSupport = MakeShared<FFoliageSupport>();
138 Вызывает Module.RegisterRestorabilityOverrider(FoliageSupport)
139 Вызывает Module.RegisterRestorationListener(FoliageSupport)
140 Вызывает Module.RegisterCustomObjectSerializer(AInstancedFoliageActor::StaticClass(), FoliageSupport)
141 Вызывает Module.RegisterGlobalActorFilter(FoliageSupport)
```

<a id="sym-882912"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::IsActorDesirableForCapture

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.cpp, строка 144 · function

```
ISnapshotRestorabilityOverrider::ERestorabilityOverride UE::LevelSnapshots::Foliage::Private::FFoliageSupport::IsActorDesirableForCapture(const AActor * Actor)
```

AST · строки 144–149

```
147 Возвращает Actor->GetClass() == AInstancedFoliageActor::StaticClass() || FFoliageHelper::IsOwnedByFoliage(Actor) ? ERestorabilityOverride::Allow : ERestorabilityOverride::DoNotCare
```

<a id="sym-882913"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::OnTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.cpp, строка 151 · function

```
void UE::LevelSnapshots::Foliage::Private::FFoliageSupport::OnTakeSnapshot(UObject * EditorObject,ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 151–161

```
153 Объявляет — AInstancedFoliageActor* FoliageActor = Cast<AInstancedFoliageActor>(EditorObject);
154 Вызывает check(FoliageActor)
156 Вызывает DataStorage.WriteObjectAnnotation(FObjectAnnotator::CreateLambda([FoliageActor](FArchive& Archive) { FInstancedFoliageActorData FoliageData; FoliageData.CaptureData(Archive, FoliageActor); }))
```

<a id="sym-882914"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::OnTakeSnapshot::__anon8972c5920202

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.cpp, строка 157 · function

```
UE::LevelSnapshots::Foliage::Private::FFoliageSupport::OnTakeSnapshot::__anon8972c5920202(FArchive& Archive)
```

Лямбда AST · строки 157–160

```
156 Захват лямбды — [FoliageActor]
158 Объявляет — FInstancedFoliageActorData FoliageData;
159 Вызывает FoliageData.CaptureData(Archive, FoliageActor)
```

<a id="sym-882915"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PostApplyToEditorObject

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.cpp, строка 163 · function

```
void UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PostApplyToEditorObject(UObject * Object,const ICustomSnapshotSerializationData & DataStorage,const FPropertySelectionMap & SelectionMap)
```

AST · строки 163–191

```
165 Объявляет — AInstancedFoliageActor* FoliageActor = Cast<AInstancedFoliageActor>(Object);
166 Вызывает check(FoliageActor)
169 Записывает в CurrentFoliageActor значение FoliageActor
170 Вызывает DataStorage.ReadObjectAnnotation(FObjectAnnotator::CreateLambda([this, &SelectionMap, FoliageActor](FArchive& Archive) { #if WITH_EDITOR // Actor might not have been modified because none of its uproperties were changed FoliageActor->Modify(); // Prevents: 1. Paint 1 instance 2. Take snapshot 3. Paint many instances 4. Select all 5. Apply snapshot > Crash due to selection index out of bounds FoliageActor->ForEachFoliageInfo([](UFoliageType*, FFoliageInfo& Info) { Info.ClearSelection(); return true; }); #endif const bool bWasRecreated = SelectionMap.GetDeletedActorsToRespawn().Contains(FoliageActor); FInstancedFoliageActorData::LoadAndApplyTo(Archive, FoliageActor, SelectionMap, bWasRecreated); ActorsNeedingRefresh.Add(FoliageActor); RebuildChangedFoliageComponents(FoliageActor, SelectionMap, bWasRecreated); UpdateFoliageUI(); }))
```

<a id="sym-882916"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PostApplyToEditorObject::__anon8972c5920302

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.cpp, строка 171 · function

```
UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PostApplyToEditorObject::__anon8972c5920302(FArchive& Archive)
```

Лямбда AST · строки 171–188

```
170 Захват лямбды — [this, &SelectionMap, FoliageActor]
172 Ветка препроцессора — #if WITH_EDITOR
174   Вызывает FoliageActor->Modify()
176   Вызывает FoliageActor->ForEachFoliageInfo([](UFoliageType*, FFoliageInfo& Info) { Info.ClearSelection(); return true; })
182 Объявляет — const bool bWasRecreated = SelectionMap.GetDeletedActorsToRespawn().Contains(FoliageActor);
183 Вызывает FInstancedFoliageActorData::LoadAndApplyTo(Archive, FoliageActor, SelectionMap, bWasRecreated)
185 Вызывает ActorsNeedingRefresh.Add(FoliageActor)
186 Вызывает RebuildChangedFoliageComponents(FoliageActor, SelectionMap, bWasRecreated)
187 Вызывает UpdateFoliageUI()
```

<a id="sym-882917"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PostApplyToEditorObject::__anon8972c5920302::__anon8972c5920402

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.cpp, строка 177 · function

```
UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PostApplyToEditorObject::__anon8972c5920302::__anon8972c5920402(UFoliageType*, FFoliageInfo& Info)
```

Лямбда AST · строки 177–180

```
176 Захват лямбды — []
178 Вызывает Info.ClearSelection()
179 Возвращает true
```

<a id="sym-882918"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PostApplySnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.cpp, строка 193 · function

```
void UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PostApplySnapshot(const FPostApplySnapshotParams & Params)
```

AST · строки 193–213

```
197 Перебор — for (TWeakObjectPtr<AInstancedFoliageActor> FoliageActor : ActorsNeedingRefresh)
199   Если (!FoliageActor.IsValid())
201     Завершает вызов без значения
204   Вызывает FoliageActor->ForEachFoliageInfo([](UFoliageType*, FFoliageInfo& Info) { constexpr bool bAsync = true; constexpr bool bForce = true; // Must always run Info.Refresh(bAsync, bForce); return true; })
212 Вызывает ActorsNeedingRefresh.Empty()
```

<a id="sym-882919"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PostApplySnapshot::__anon8972c5920502

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.cpp, строка 205 · function

```
UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PostApplySnapshot::__anon8972c5920502(UFoliageType*, FFoliageInfo& Info)
```

Лямбда AST · строки 205–210

```
204 Захват лямбды — []
206 Объявляет — constexpr bool bAsync = true;
207 Объявляет — constexpr bool bForce = true;
208 Вызывает Info.Refresh(bAsync, bForce)
209 Возвращает true
```

<a id="sym-882920"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PostApplySnapshotToActor

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.cpp, строка 215 · function

```
void UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PostApplySnapshotToActor(const FApplySnapshotToActorParams & Params)
```

AST · строки 215–229

```
224 Если (AInstancedFoliageActor* FoliageActor = Cast<AInstancedFoliageActor>(Params.Actor))
226   Вызывает checkf(FoliageActor == CurrentFoliageActor.Get(), TEXT("PostApplySnapshotToActor was not directly followed by PostApplySnapshotProperties. Investigate."))
227   Вызывает CurrentFoliageActor.Reset()
```

<a id="sym-882921"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PreApplySnapshotProperties

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.cpp, строка 231 · function

```
void UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PreApplySnapshotProperties(const FApplySnapshotPropertiesParams & Params)
```

AST · строки 231–239

```
235 Если (UHierarchicalInstancedStaticMeshComponent* Comp = Cast<UHierarchicalInstancedStaticMeshComponent>(Params.Object); Comp && CurrentFoliageActor.IsValid() && Comp->IsIn(CurrentFoliageActor.Get()))
237   Вызывает Comp->SetFlags(RF_Transactional)
```

<a id="sym-882922"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PostApplySnapshotProperties

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.cpp, строка 241 · function

```
void UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PostApplySnapshotProperties(const FApplySnapshotPropertiesParams & Params)
```

AST · строки 241–247

```
243 Если (UHierarchicalInstancedStaticMeshComponent* Comp = Cast<UHierarchicalInstancedStaticMeshComponent>(Params.Object); Comp && CurrentFoliageActor.IsValid() && Comp->IsIn(CurrentFoliageActor.Get()))
245   Вызывает Comp->ClearFlags(RF_Transactional)
```

<a id="sym-882923"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PreRecreateActor

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.cpp, строка 249 · function

```
void UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PreRecreateActor(UWorld * World,TSubclassOf<AActor> ActorClass,FActorSpawnParameters & InOutSpawnParameters)
```

AST · строки 249–262

```
251 Если (ActorClass->IsChildOf(AInstancedFoliageActor::StaticClass()))
253   Записывает в InOutSpawnParameters.bCreateActorPackage значение true
256   Объявляет — ULevel* CurrentLevel = World->GetCurrentLevel();
257   Если (CurrentLevel && !CurrentLevel->GetWorld()->GetSubsystem<UActorPartitionSubsystem>()->IsLevelPartition())
259     Обновляет InOutSpawnParameters.ObjectFlags операцией |= с RF_Transient
```

<a id="sym-882924"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PostRecreateActor

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.cpp, строка 264 · function

```
void UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PostRecreateActor(AActor * RecreatedActor)
```

AST · строки 264–270

```
266 Если (AInstancedFoliageActor* FoliageActor = Cast<AInstancedFoliageActor>(RecreatedActor))
268   Записывает в RecreatedActor->GetLevel()->InstancedFoliageActor значение FoliageActor
```

<a id="sym-882925"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PreRemoveActor

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.cpp, строка 272 · function

```
void UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PreRemoveActor(const FPreRemoveActorParams & Params)
```

AST · строки 272–278

```
274 Если (AInstancedFoliageActor* FoliageActor = Cast<AInstancedFoliageActor>(Params.ActorToRemove))
276   Вызывает FoliageActor->GetLevel()->InstancedFoliageActor.Reset()
```

<a id="sym-882926"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PreRemoveComponent

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.cpp, строка 280 · function

```
void UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PreRemoveComponent(UActorComponent * ComponentToRemove)
```

AST · строки 280–287

```
282 Если (UFoliageType* FoliagType = FindFoliageInfoFor(ComponentToRemove))
284   Объявляет — AInstancedFoliageActor* FoliageActor = Cast<AInstancedFoliageActor>(ComponentToRemove->GetOwner());
285   Вызывает FoliageActor->RemoveFoliageType(&FoliagType, 1)
```

<a id="sym-882927"></a>

## UE::LevelSnapshots::Foliage::Private::EvaluateSavedData

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.cpp, строка 289 · function

```
IActorSnapshotFilter::FFilterResultData UE::LevelSnapshots::Foliage::Private::EvaluateSavedData(const FWorldSnapshotData & WorldData)
```

AST · строки 289–312

```
291 Объявляет — const int32 SavedVersion = WorldData.SnapshotVersionInfo.GetSnapshotCustomVersion();
292 Объявляет — const bool bHasDataFromBefore5dot2 = SavedVersion < FSnapshotCustomVersion::FoliageTypesUnreadable;
293 Объявляет — const bool bHasBrokenData = bHasDataFromBefore5dot2 && FSnapshotCustomVersion::CustomSubobjectSoftObjectPathRefactor <= SavedVersion;
295 Если (bHasBrokenData)
297   Возвращает IActorSnapshotFilter::FFilterResultData{ IActorSnapshotFilter::EFilterResult::Disallow, LOCTEXT("CannotModify.5dot1", "Snapshot was captured in 5.1. This data is unusable.") }
303 Если (bHasDataFromBefore5dot2 && !CVarAllowFoliageDataPre5dot1.GetValueOnGameThread())
305   Возвращает IActorSnapshotFilter::FFilterResultData{ IActorSnapshotFilter::EFilterResult::Disallow, LOCTEXT("CannotModify.UseConsoleVariable", "Use \"LevelSnapshots.AllowFoliageDataBefore5dot1 true\" to enable restoring foliage data from before 5.1 (may crash).") }
311 Возвращает IActorSnapshotFilter::FFilterResultData{ IActorSnapshotFilter::EFilterResult::Allow }
```

<a id="sym-882928"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::CanModifyMatchedActor

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.cpp, строка 314 · function

```
IActorSnapshotFilter::FFilterResultData UE::LevelSnapshots::Foliage::Private::FFoliageSupport::CanModifyMatchedActor(const FCanModifyMatchedActorParams & Params)
```

AST · строки 314–319

```
316 Возвращает Params.MatchedEditorWorldActor.IsA<AInstancedFoliageActor>() ? EvaluateSavedData(Params.WorldData) : EFilterResult::DoNotCare
```

<a id="sym-882929"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::CanRecreateMissingActor

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.cpp, строка 321 · function

```
IActorSnapshotFilter::FFilterResultData UE::LevelSnapshots::Foliage::Private::FFoliageSupport::CanRecreateMissingActor(const FCanRecreateActorParams & Params)
```

AST · строки 321–326

```
323 Возвращает Params.Class && Params.Class->IsChildOf(AInstancedFoliageActor::StaticClass()) ? EvaluateSavedData(Params.WorldData) : EFilterResult::DoNotCare
```

<a id="sym-882930"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::Register

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.h, строка 34 · prototype

```
void UE::LevelSnapshots::Foliage::Private::FFoliageSupport::Register(ILevelSnapshotsModule & Module)
```

[Разбор связанной реализации](symbols-0883.md#sym-882911)

<a id="sym-882931"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::IsActorDesirableForCapture

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.h, строка 37 · prototype

```
ERestorabilityOverride UE::LevelSnapshots::Foliage::Private::FFoliageSupport::IsActorDesirableForCapture(const AActor * Actor)
```

[Разбор связанной реализации](symbols-0883.md#sym-882912)

Комментарий исходника

```
~ Begin ISnapshotRestorabilityOverrider Interface
```

<a id="sym-882932"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::OnTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.h, строка 41 · prototype

```
void UE::LevelSnapshots::Foliage::Private::FFoliageSupport::OnTakeSnapshot(UObject * EditorObject,ICustomSnapshotSerializationData & DataStorage)
```

[Разбор связанной реализации](symbols-0883.md#sym-882913)

Комментарий исходника

```
~ Begin ICustomObjectSnapshotSerializer Interface
```

<a id="sym-882933"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::FindOrRecreateSubobjectInSnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.h, строка 42 · function

```
UObject * UE::LevelSnapshots::Foliage::Private::FFoliageSupport::FindOrRecreateSubobjectInSnapshotWorld(UObject * SnapshotObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 42–42

```
42 Вызывает checkNoEntry()
42 Возвращает nullptr
```

<a id="sym-882934"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::FindOrRecreateSubobjectInEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.h, строка 43 · function

```
UObject * UE::LevelSnapshots::Foliage::Private::FFoliageSupport::FindOrRecreateSubobjectInEditorWorld(UObject * EditorObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 43–43

```
43 Вызывает checkNoEntry()
43 Возвращает nullptr
```

<a id="sym-882935"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::FindSubobjectInEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.h, строка 44 · function

```
UObject * UE::LevelSnapshots::Foliage::Private::FFoliageSupport::FindSubobjectInEditorWorld(UObject * EditorObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 44–44

```
44 Вызывает checkNoEntry()
44 Возвращает nullptr
```

<a id="sym-882936"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PostApplyToEditorObject

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.h, строка 45 · prototype

```
void UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PostApplyToEditorObject(UObject * Object,const ICustomSnapshotSerializationData & DataStorage,const FPropertySelectionMap & SelectionMap)
```

[Разбор связанной реализации](symbols-0883.md#sym-882915)

<a id="sym-882937"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PostApplySnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.h, строка 49 · prototype

```
void UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PostApplySnapshot(const FPostApplySnapshotParams & Params)
```

[Разбор связанной реализации](symbols-0883.md#sym-882918)

Комментарий исходника

```
~ Begin IRestorationListener Interface
```

<a id="sym-882938"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PostApplySnapshotToActor

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.h, строка 50 · prototype

```
void UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PostApplySnapshotToActor(const FApplySnapshotToActorParams & Params)
```

[Разбор связанной реализации](symbols-0883.md#sym-882920)

<a id="sym-882939"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PreApplySnapshotProperties

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.h, строка 51 · prototype

```
void UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PreApplySnapshotProperties(const FApplySnapshotPropertiesParams & Params)
```

[Разбор связанной реализации](symbols-0883.md#sym-882921)

<a id="sym-882940"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PostApplySnapshotProperties

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.h, строка 52 · prototype

```
void UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PostApplySnapshotProperties(const FApplySnapshotPropertiesParams & Params)
```

[Разбор связанной реализации](symbols-0883.md#sym-882922)

<a id="sym-882941"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PreRecreateActor

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.h, строка 53 · prototype

```
void UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PreRecreateActor(UWorld * World,TSubclassOf<AActor> ActorClass,FActorSpawnParameters & InOutSpawnParameters)
```

[Разбор связанной реализации](symbols-0883.md#sym-882923)

<a id="sym-882942"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PostRecreateActor

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.h, строка 54 · prototype

```
void UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PostRecreateActor(AActor * RecreatedActor)
```

[Разбор связанной реализации](symbols-0883.md#sym-882924)

<a id="sym-882943"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PreRemoveActor

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.h, строка 55 · prototype

```
void UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PreRemoveActor(const FPreRemoveActorParams & Params)
```

[Разбор связанной реализации](symbols-0883.md#sym-882925)

<a id="sym-882944"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PreRemoveComponent

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.h, строка 56 · prototype

```
void UE::LevelSnapshots::Foliage::Private::FFoliageSupport::PreRemoveComponent(UActorComponent * ComponentToRemove)
```

[Разбор связанной реализации](symbols-0883.md#sym-882926)

<a id="sym-882945"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::CanModifyMatchedActor

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.h, строка 60 · prototype

```
FFilterResultData UE::LevelSnapshots::Foliage::Private::FFoliageSupport::CanModifyMatchedActor(const FCanModifyMatchedActorParams & Params)
```

[Разбор связанной реализации](symbols-0883.md#sym-882928)

Комментарий исходника

```
~ Begin IActorSnapshotFilter Interface
```

<a id="sym-882946"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupport::CanRecreateMissingActor

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupport/FoliageSupport.h, строка 61 · prototype

```
FFilterResultData UE::LevelSnapshots::Foliage::Private::FFoliageSupport::CanRecreateMissingActor(const FCanRecreateActorParams & Params)
```

[Разбор связанной реализации](symbols-0883.md#sym-882929)

<a id="sym-882947"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupportModule::StartupModule

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupportModule.cpp, строка 9 · function

```
void UE::LevelSnapshots::Foliage::Private::FFoliageSupportModule::StartupModule()
```

Границы Ctags · строки 9–13

```
11 Объявляет — ILevelSnapshotsModule& Module = ILevelSnapshotsModule::Get();
12 Вызывает UE::LevelSnapshots::Foliage::Private::FFoliageSupport::Register(Module)
```

<a id="sym-882948"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupportModule::ShutdownModule

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupportModule.cpp, строка 15 · function

```
void UE::LevelSnapshots::Foliage::Private::FFoliageSupportModule::ShutdownModule()
```

Границы Ctags · строки 15–16

```
16 Пустое тело функции.
```

<a id="sym-882949"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupportModule::StartupModule

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupportModule.h, строка 15 · prototype

```
void UE::LevelSnapshots::Foliage::Private::FFoliageSupportModule::StartupModule()
```

[Разбор связанной реализации](symbols-0883.md#sym-882947)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-882950"></a>

## UE::LevelSnapshots::Foliage::Private::FFoliageSupportModule::ShutdownModule

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/Private/FoliageSupportModule.h, строка 16 · prototype

```
void UE::LevelSnapshots::Foliage::Private::FFoliageSupportModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0883.md#sym-882948)

<a id="sym-882951"></a>

## UActorChangedTransformFilter::IsActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/ActorChangedTransformFilter.cpp, строка 7 · function

```
EFilterResult::Type UActorChangedTransformFilter::IsActorValid(const FIsActorValidParams & Params) const
```

AST · строки 7–20

```
9 Объявляет — const FTransform& WorldActorTransform = Params.LevelActor->GetTransform();
10 Объявляет — const FTransform& SnapshotActorTransform = Params.SnapshotActor->GetTransform();
12 Объявляет — const bool bIsLocationEqual = bIgnoreLocation || WorldActorTransform.GetLocation().Equals(SnapshotActorTransform.GetLocation());
13 Объявляет — const bool bIsRotationEqual = bIgnoreRotation || WorldActorTransform.GetRotation().Equals(SnapshotActorTransform.GetRotation());
14 Объявляет — const bool bIsScaleEqual = bIgnoreScale || WorldActorTransform.GetScale3D().Equals(SnapshotActorTransform.GetScale3D());
16 Объявляет — const bool bAreTransformsEqual = bIsLocationEqual && bIsRotationEqual && bIsScaleEqual;
17 Объявляет — const bool bWantsEqualTransforms = TransformCheckRule == ETransformReturnType::IsValidWhenTransformStayedSame;
18 Возвращает (bAreTransformsEqual && bWantsEqualTransforms) || (!bAreTransformsEqual && !bWantsEqualTransforms) ? EFilterResult::Include : EFilterResult::Exclude
```

<a id="sym-882952"></a>

## UActorDependentPropertyFilter::IsActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/ActorDependentPropertyFilter.cpp, строка 5 · function

```
EFilterResult::Type UActorDependentPropertyFilter::IsActorValid(const FIsActorValidParams & Params) const
```

AST · строки 5–8

```
7 Возвращает ActorFilter ? ActorFilter->IsActorValid(Params) : Super::IsActorValid(Params)
```

<a id="sym-882953"></a>

## UActorDependentPropertyFilter::IsPropertyValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/ActorDependentPropertyFilter.cpp, строка 10 · function

```
EFilterResult::Type UActorDependentPropertyFilter::IsPropertyValid(const FIsPropertyValidParams & Params) const
```

AST · строки 10–40

```
12 Объявляет — const EFilterResult::Type ActorValidResult = IsActorValid(FIsActorValidParams{Params.SnapshotActor, Params.LevelActor});
13 Выбор ветви — switch (ActorValidResult)
15   Ветка EFilterResult::Include
16     Возвращает IncludePropertyFilter ? IncludePropertyFilter->IsPropertyValid(Params) : Super::IsPropertyValid(Params)
18   Ветка EFilterResult::Exclude
19     Возвращает ExcludePropertyFilter ? ExcludePropertyFilter->IsPropertyValid(Params) : Super::IsPropertyValid(Params)
21   Ветка EFilterResult::DoNotCare
23     Выбор ветви — switch(DoNotCareHandling)
25       Ветка EDoNotCareHandling::UseIncludeFilter
26         Возвращает IncludePropertyFilter ? IncludePropertyFilter->IsPropertyValid(Params) : Super::IsPropertyValid(Params)
27       Ветка EDoNotCareHandling::UseExcludeFilter
28         Возвращает ExcludePropertyFilter ? ExcludePropertyFilter->IsPropertyValid(Params) : Super::IsPropertyValid(Params)
29       Ветка EDoNotCareHandling::UseDoNotCareFilter
30         Возвращает DoNotCarePropertyFilter ? DoNotCarePropertyFilter->IsPropertyValid(Params) : Super::IsPropertyValid(Params)
31       Ветка default
32         Вызывает checkNoEntry()
33         Возвращает Super::IsPropertyValid(Params)
36   Ветка default
37     Вызывает checkNoEntry()
38     Возвращает Super::IsPropertyValid(Params)
```

<a id="sym-882954"></a>

## UActorHasTagFilter::IsActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/ActorHasTagFilter.cpp, строка 7 · function

```
EFilterResult::Type UActorHasTagFilter::IsActorValid(const FIsActorValidParams & Params) const
```

AST · строки 7–52

```
9 Объявляет — const TFunction<bool(const FName)> CheckActorTags = [this, &Params]() -> TFunction<bool(const FName)> { const auto WorldActorHasTag = [&Params](const FName TagToCheck) { return Params.LevelActor->ActorHasTag(TagToCheck); }; const auto SnapshotActorHasTag = [&Params](const FName TagToCheck) { return Params.SnapshotActor->ActorHasTag(TagToCheck); }; const auto BothActorsHaveTag = [&Params](const FName TagToCheck) { return Params.LevelActor->ActorHasTag(TagToCheck) && Params.SnapshotActor->ActorHasTag(TagToCheck); }; switch(ActorToCheck) { case EActorToCheck::WorldActor: return WorldActorHasTag; case EActorToCheck::SnapshotActor: return SnapshotActorHasTag; case EActorToCheck::Both: return BothActorsHaveTag; default: return [](const FName){ ensure(false); return false; }; } }();
41 Объявляет — const bool bCheckAllTags = TagCheckingBehavior == ETagCheckingBehavior::HasAllTags;
42 Перебор — for (const FName TagToCheck : AllowedTags)
44   Объявляет — const bool bHasTag = CheckActorTags(TagToCheck);
45   Если ((bCheckAllTags && !bHasTag) || (!bCheckAllTags && bHasTag))
47     Возвращает !bCheckAllTags ? EFilterResult::Include : EFilterResult::Exclude
51 Возвращает bCheckAllTags ? EFilterResult::Include : EFilterResult::Exclude
```

<a id="sym-882955"></a>

## UActorHasTagFilter::IsActorValid::__anonbc225e3f0102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/ActorHasTagFilter.cpp, строка 10 · function

```
TFunction<bool (const FName)> UActorHasTagFilter::IsActorValid::__anonbc225e3f0102()
```

Лямбда AST · строки 10–39

```
9 Захват лямбды — [this, &Params]
11 Объявляет — const auto WorldActorHasTag = [&Params](const FName TagToCheck) { return Params.LevelActor->ActorHasTag(TagToCheck); };
15 Объявляет — const auto SnapshotActorHasTag = [&Params](const FName TagToCheck) { return Params.SnapshotActor->ActorHasTag(TagToCheck); };
19 Объявляет — const auto BothActorsHaveTag = [&Params](const FName TagToCheck) { return Params.LevelActor->ActorHasTag(TagToCheck) && Params.SnapshotActor->ActorHasTag(TagToCheck); };
24 Выбор ветви — switch(ActorToCheck)
26   Ветка EActorToCheck::WorldActor
27     Возвращает WorldActorHasTag
29   Ветка EActorToCheck::SnapshotActor
30     Возвращает SnapshotActorHasTag
32   Ветка EActorToCheck::Both
33     Возвращает BothActorsHaveTag
35   Ветка default
36     Возвращает [](const FName){ ensure(false); return false; }
```

<a id="sym-882956"></a>

## UActorHasTagFilter::IsActorValid::__anonbc225e3f0102::__anonbc225e3f0202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/ActorHasTagFilter.cpp, строка 12 · function

```
UActorHasTagFilter::IsActorValid::__anonbc225e3f0102::__anonbc225e3f0202(const FName TagToCheck)
```

Лямбда AST · строки 12–14

```
11 Захват лямбды — [&Params]
13 Возвращает Params.LevelActor->ActorHasTag(TagToCheck)
```

<a id="sym-882957"></a>

## UActorHasTagFilter::IsActorValid::__anonbc225e3f0102::__anonbc225e3f0302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/ActorHasTagFilter.cpp, строка 16 · function

```
UActorHasTagFilter::IsActorValid::__anonbc225e3f0102::__anonbc225e3f0302(const FName TagToCheck)
```

Лямбда AST · строки 16–18

```
15 Захват лямбды — [&Params]
17 Возвращает Params.SnapshotActor->ActorHasTag(TagToCheck)
```

<a id="sym-882958"></a>

## UActorHasTagFilter::IsActorValid::__anonbc225e3f0102::__anonbc225e3f0402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/ActorHasTagFilter.cpp, строка 20 · function

```
UActorHasTagFilter::IsActorValid::__anonbc225e3f0102::__anonbc225e3f0402(const FName TagToCheck)
```

Лямбда AST · строки 20–22

```
19 Захват лямбды — [&Params]
21 Возвращает Params.LevelActor->ActorHasTag(TagToCheck) && Params.SnapshotActor->ActorHasTag(TagToCheck)
```

<a id="sym-882959"></a>

## UActorHasTagFilter::IsActorValid::__anonbc225e3f0102::__anonbc225e3f0502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/ActorHasTagFilter.cpp, строка 36 · function

```
UActorHasTagFilter::IsActorValid::__anonbc225e3f0102::__anonbc225e3f0502(const FName)
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — []
36 Вызывает ensure(false)
36 Возвращает false
```

<a id="sym-882960"></a>

## UE::LevelSnapshotsFilters::Private::IsActorInMap

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/ActorInMapFilter.cpp, строка 11 · function

```
bool UE::LevelSnapshotsFilters::Private::IsActorInMap(const FSoftObjectPath & Actor,const FSoftObjectPath & MapNameToCheck)
```

AST · строки 11–14

```
13 Возвращает Actor.GetAssetPath() == MapNameToCheck.GetAssetPath()
```

<a id="sym-882961"></a>

## UE::LevelSnapshotsFilters::Private::IsActorAllowed

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/ActorInMapFilter.cpp, строка 16 · function

```
EFilterResult::Type UE::LevelSnapshotsFilters::Private::IsActorAllowed(const FSoftObjectPath & Actor,const TArray<TSoftObjectPtr<UWorld>> & AllowedLevels)
```

AST · строки 16–27

```
18 Перебор — for (const TSoftObjectPtr<UWorld>& AllowedLevel : AllowedLevels)
20   Если (IsActorInMap(Actor, AllowedLevel.ToSoftObjectPath()))
22     Возвращает EFilterResult::Include
26 Возвращает EFilterResult::Exclude
```

<a id="sym-882962"></a>

## UActorInMapFilter::IsActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/ActorInMapFilter.cpp, строка 30 · function

```
EFilterResult::Type UActorInMapFilter::IsActorValid(const FIsActorValidParams & Params) const
```

Возвращает результат UE::LevelSnapshotsFilters::Private::IsActorAllowed с аргументами Params.LevelActor, AllowedLevels. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает UE::LevelSnapshotsFilters::Private::IsActorAllowed(Params.LevelActor, AllowedLevels)
```

<a id="sym-882963"></a>

## UActorInMapFilter::IsAddedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/ActorInMapFilter.cpp, строка 35 · function

```
EFilterResult::Type UActorInMapFilter::IsAddedActorValid(const FIsAddedActorValidParams & Params) const
```

Возвращает результат UE::LevelSnapshotsFilters::Private::IsActorAllowed с аргументами Params.NewActor, AllowedLevels. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает UE::LevelSnapshotsFilters::Private::IsActorAllowed(Params.NewActor, AllowedLevels)
```

<a id="sym-882964"></a>

## UActorInMapFilter::IsDeletedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/ActorInMapFilter.cpp, строка 40 · function

```
EFilterResult::Type UActorInMapFilter::IsDeletedActorValid(const FIsDeletedActorValidParams & Params) const
```

Возвращает результат UE::LevelSnapshotsFilters::Private::IsActorAllowed с аргументами Params.SavedActorPath, AllowedLevels. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает UE::LevelSnapshotsFilters::Private::IsActorAllowed(Params.SavedActorPath, AllowedLevels)
```

<a id="sym-882965"></a>

## UActorSelectorFilter::IsPropertyValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/ActorSelector/ActorSelectorFilter.cpp, строка 5 · function

```
EFilterResult::Type UActorSelectorFilter::IsPropertyValid(const FIsPropertyValidParams & Params) const
```

AST · строки 5–8

```
7 Возвращает DefaultResult
```

<a id="sym-882966"></a>

## UActorSelectorFilter::IsDeletedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/ActorSelector/ActorSelectorFilter.cpp, строка 10 · function

```
EFilterResult::Type UActorSelectorFilter::IsDeletedActorValid(const FIsDeletedActorValidParams & Params) const
```

AST · строки 10–13

```
12 Возвращает DefaultResult
```

<a id="sym-882967"></a>

## UActorSelectorFilter::IsAddedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/ActorSelector/ActorSelectorFilter.cpp, строка 15 · function

```
EFilterResult::Type UActorSelectorFilter::IsAddedActorValid(const FIsAddedActorValidParams & Params) const
```

AST · строки 15–18

```
17 Возвращает DefaultResult
```

<a id="sym-882968"></a>

## UAndFilter::IsActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/AndFilter.cpp, строка 5 · function

```
EFilterResult::Type UAndFilter::IsActorValid(const FIsActorValidParams & Params) const
```

AST · строки 5–11

```
7 Возвращает EvaluateAndChain([&Params](ULevelSnapshotFilter* Child) { return Child->IsActorValid(Params); })
```

<a id="sym-882969"></a>

## UAndFilter::IsActorValid::__anon378859470102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/AndFilter.cpp, строка 8 · function

```
UAndFilter::IsActorValid::__anon378859470102(ULevelSnapshotFilter* Child)
```

Лямбда AST · строки 8–10

```
7 Захват лямбды — [&Params]
9 Возвращает Child->IsActorValid(Params)
```

<a id="sym-882970"></a>

## UAndFilter::IsPropertyValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/AndFilter.cpp, строка 13 · function

```
EFilterResult::Type UAndFilter::IsPropertyValid(const FIsPropertyValidParams & Params) const
```

AST · строки 13–19

```
15 Возвращает EvaluateAndChain([&Params](ULevelSnapshotFilter* Child) { return Child->IsPropertyValid(Params); })
```

<a id="sym-882971"></a>

## UAndFilter::IsPropertyValid::__anon378859470202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/AndFilter.cpp, строка 16 · function

```
UAndFilter::IsPropertyValid::__anon378859470202(ULevelSnapshotFilter* Child)
```

Лямбда AST · строки 16–18

```
15 Захват лямбды — [&Params]
17 Возвращает Child->IsPropertyValid(Params)
```

<a id="sym-882972"></a>

## UAndFilter::IsDeletedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/AndFilter.cpp, строка 21 · function

```
EFilterResult::Type UAndFilter::IsDeletedActorValid(const FIsDeletedActorValidParams & Params) const
```

AST · строки 21–27

```
23 Возвращает EvaluateAndChain([&Params](ULevelSnapshotFilter* Child) { return Child->IsDeletedActorValid(Params); })
```

<a id="sym-882973"></a>

## UAndFilter::IsDeletedActorValid::__anon378859470302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/AndFilter.cpp, строка 24 · function

```
UAndFilter::IsDeletedActorValid::__anon378859470302(ULevelSnapshotFilter* Child)
```

Лямбда AST · строки 24–26

```
23 Захват лямбды — [&Params]
25 Возвращает Child->IsDeletedActorValid(Params)
```

<a id="sym-882974"></a>

## UAndFilter::IsAddedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/AndFilter.cpp, строка 29 · function

```
EFilterResult::Type UAndFilter::IsAddedActorValid(const FIsAddedActorValidParams & Params) const
```

AST · строки 29–35

```
31 Возвращает EvaluateAndChain([&Params](ULevelSnapshotFilter* Child) { return Child->IsAddedActorValid(Params); })
```

<a id="sym-882975"></a>

## UAndFilter::IsAddedActorValid::__anon378859470402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/AndFilter.cpp, строка 32 · function

```
UAndFilter::IsAddedActorValid::__anon378859470402(ULevelSnapshotFilter* Child)
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — [&Params]
33 Возвращает Child->IsAddedActorValid(Params)
```

<a id="sym-882976"></a>

## UAndFilter::EvaluateAndChain

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/AndFilter.cpp, строка 37 · function

```
EFilterResult::Type UAndFilter::EvaluateAndChain(TFunction<EFilterResult::Type (ULevelSnapshotFilter *)> EvaluateFilterCallback) const
```

AST · строки 37–60

```
39 Объявляет — bool bAtLeastOneFilterSaidExclude = false;
40 Объявляет — bool bAtLeastOneFilterSaidInclude = false;
42 Вызывает ForEachChild([&bAtLeastOneFilterSaidExclude, &bAtLeastOneFilterSaidInclude, &EvaluateFilterCallback](ULevelSnapshotFilter* Child) { const EFilterResult::Type FilterResult = EvaluateFilterCallback(Child); bAtLeastOneFilterSaidExclude |= FilterResult == EFilterResult::Exclude; if (bAtLeastOneFilterSaidExclude) { return EShouldBreak::Break; } bAtLeastOneFilterSaidInclude |= FilterResult == EFilterResult::Include; return EShouldBreak::Continue; })
56 Возвращает bAtLeastOneFilterSaidExclude ? EFilterResult::Exclude : bAtLeastOneFilterSaidInclude ? EFilterResult::Include : EFilterResult::DoNotCare
```

<a id="sym-882977"></a>

## UAndFilter::EvaluateAndChain::__anon378859470502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/AndFilter.cpp, строка 43 · function

```
UAndFilter::EvaluateAndChain::__anon378859470502(ULevelSnapshotFilter* Child)
```

Лямбда AST · строки 43–54

```
42 Захват лямбды — [&bAtLeastOneFilterSaidExclude, &bAtLeastOneFilterSaidInclude, &EvaluateFilterCallback]
44 Объявляет — const EFilterResult::Type FilterResult = EvaluateFilterCallback(Child);
46 Обновляет bAtLeastOneFilterSaidExclude операцией |= с FilterResult == EFilterResult::Exclude
47 Если (bAtLeastOneFilterSaidExclude)
49   Возвращает EShouldBreak::Break
52 Обновляет bAtLeastOneFilterSaidInclude операцией |= с FilterResult == EFilterResult::Include
53 Возвращает EShouldBreak::Continue
```

<a id="sym-882978"></a>

## UNegationFilter::CreateChild

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/NegationFilter.cpp, строка 5 · function

```
ULevelSnapshotFilter * UNegationFilter::CreateChild(const TSubclassOf<ULevelSnapshotFilter> & ChildClass)
```

AST · строки 5–9

```
7 Записывает в InstancedChild значение NewObject<ULevelSnapshotFilter>(this, ChildClass.Get())
8 Возвращает InstancedChild
```

<a id="sym-882979"></a>

## UNegationFilter::SetExternalChild

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/NegationFilter.cpp, строка 11 · function

```
void UNegationFilter::SetExternalChild(ULevelSnapshotFilter * NewChild)
```

AST · строки 11–21

```
13 Если (NewChild && NewChild->IsIn(this))
15   Записывает в InstancedChild значение NewChild
17 Иначе
19   Записывает в Child значение NewChild
```

<a id="sym-882980"></a>

## UNegationFilter::GetChild

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/NegationFilter.cpp, строка 23 · function

```
ULevelSnapshotFilter * UNegationFilter::GetChild() const
```

Выбирает возвращаемое выражение по условию Child. При истинном условии вычисляется Child, при ложном — InstancedChild.

AST · строки 23–26

```
25 Возвращает Child ? Child : InstancedChild
```

<a id="sym-882981"></a>

## UNegationFilter::IsActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/NegationFilter.cpp, строка 28 · function

```
EFilterResult::Type UNegationFilter::IsActorValid(const FIsActorValidParams & Params) const
```

AST · строки 28–37

```
30 Если (!GetChild())
32   Возвращает Super::IsActorValid(Params)
35 Объявляет — const EFilterResult::Type Result = GetChild()->IsActorValid(Params);
36 Возвращает bShouldNegate ? EFilterResult::Negate(Result) : Result
```

<a id="sym-882982"></a>

## UNegationFilter::IsPropertyValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/NegationFilter.cpp, строка 39 · function

```
EFilterResult::Type UNegationFilter::IsPropertyValid(const FIsPropertyValidParams & Params) const
```

AST · строки 39–48

```
41 Если (!GetChild())
43   Возвращает Super::IsPropertyValid(Params)
46 Объявляет — const EFilterResult::Type Result = GetChild()->IsPropertyValid(Params);
47 Возвращает bShouldNegate ? EFilterResult::Negate(Result) : Result
```

<a id="sym-882983"></a>

## UNegationFilter::IsDeletedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/NegationFilter.cpp, строка 50 · function

```
EFilterResult::Type UNegationFilter::IsDeletedActorValid(const FIsDeletedActorValidParams & Params) const
```

AST · строки 50–59

```
52 Если (!GetChild())
54   Возвращает Super::IsDeletedActorValid(Params)
57 Объявляет — const EFilterResult::Type Result = GetChild()->IsDeletedActorValid(Params);
58 Возвращает bShouldNegate ? EFilterResult::Negate(Result) : Result
```

<a id="sym-882984"></a>

## UNegationFilter::IsAddedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/NegationFilter.cpp, строка 61 · function

```
EFilterResult::Type UNegationFilter::IsAddedActorValid(const FIsAddedActorValidParams & Params) const
```

AST · строки 61–70

```
63 Если (!GetChild())
65   Возвращает Super::IsAddedActorValid(Params)
68 Объявляет — const EFilterResult::Type Result = GetChild()->IsAddedActorValid(Params);
69 Возвращает bShouldNegate ? EFilterResult::Negate(Result) : Result
```

<a id="sym-882985"></a>

## UOrFilter::IsActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/OrFilter.cpp, строка 5 · function

```
EFilterResult::Type UOrFilter::IsActorValid(const FIsActorValidParams & Params) const
```

AST · строки 5–11

```
7 Возвращает EvaluateOrChain([&Params](ULevelSnapshotFilter* Child) { return Child->IsActorValid(Params); })
```

<a id="sym-882986"></a>

## UOrFilter::IsActorValid::__anon1bce56b50102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/OrFilter.cpp, строка 8 · function

```
UOrFilter::IsActorValid::__anon1bce56b50102(ULevelSnapshotFilter* Child)
```

Лямбда AST · строки 8–10

```
7 Захват лямбды — [&Params]
9 Возвращает Child->IsActorValid(Params)
```

<a id="sym-882987"></a>

## UOrFilter::IsPropertyValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/OrFilter.cpp, строка 13 · function

```
EFilterResult::Type UOrFilter::IsPropertyValid(const FIsPropertyValidParams & Params) const
```

AST · строки 13–19

```
15 Возвращает EvaluateOrChain([&Params](ULevelSnapshotFilter* Child) { return Child->IsPropertyValid(Params); })
```

<a id="sym-882988"></a>

## UOrFilter::IsPropertyValid::__anon1bce56b50202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/OrFilter.cpp, строка 16 · function

```
UOrFilter::IsPropertyValid::__anon1bce56b50202(ULevelSnapshotFilter* Child)
```

Лямбда AST · строки 16–18

```
15 Захват лямбды — [&Params]
17 Возвращает Child->IsPropertyValid(Params)
```

<a id="sym-882989"></a>

## UOrFilter::IsDeletedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/OrFilter.cpp, строка 21 · function

```
EFilterResult::Type UOrFilter::IsDeletedActorValid(const FIsDeletedActorValidParams & Params) const
```

AST · строки 21–27

```
23 Возвращает EvaluateOrChain([&Params](ULevelSnapshotFilter* Child) { return Child->IsDeletedActorValid(Params); })
```

<a id="sym-882990"></a>

## UOrFilter::IsDeletedActorValid::__anon1bce56b50302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/OrFilter.cpp, строка 24 · function

```
UOrFilter::IsDeletedActorValid::__anon1bce56b50302(ULevelSnapshotFilter* Child)
```

Лямбда AST · строки 24–26

```
23 Захват лямбды — [&Params]
25 Возвращает Child->IsDeletedActorValid(Params)
```

<a id="sym-882991"></a>

## UOrFilter::IsAddedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/OrFilter.cpp, строка 29 · function

```
EFilterResult::Type UOrFilter::IsAddedActorValid(const FIsAddedActorValidParams & Params) const
```

AST · строки 29–35

```
31 Возвращает EvaluateOrChain([&Params](ULevelSnapshotFilter* Child) { return Child->IsAddedActorValid(Params); })
```

<a id="sym-882992"></a>

## UOrFilter::IsAddedActorValid::__anon1bce56b50402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/OrFilter.cpp, строка 32 · function

```
UOrFilter::IsAddedActorValid::__anon1bce56b50402(ULevelSnapshotFilter* Child)
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — [&Params]
33 Возвращает Child->IsAddedActorValid(Params)
```

<a id="sym-882993"></a>

## UOrFilter::EvaluateOrChain

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/OrFilter.cpp, строка 37 · function

```
EFilterResult::Type UOrFilter::EvaluateOrChain(TFunction<EFilterResult::Type (ULevelSnapshotFilter *)> EvaluateFilterCallback) const
```

AST · строки 37–60

```
39 Объявляет — bool bAtLeastOneFilterSaidExclude = false;
40 Объявляет — bool bAtLeastOneFilterSaidInclude = false;
42 Вызывает ForEachChild([&bAtLeastOneFilterSaidExclude, &bAtLeastOneFilterSaidInclude, &EvaluateFilterCallback](ULevelSnapshotFilter* Child) { const EFilterResult::Type FilterResult = EvaluateFilterCallback(Child); bAtLeastOneFilterSaidInclude |= FilterResult == EFilterResult::Include; if (bAtLeastOneFilterSaidInclude) { return EShouldBreak::Break; } bAtLeastOneFilterSaidExclude |= FilterResult == EFilterResult::Exclude; return EShouldBreak::Continue; })
56 Возвращает bAtLeastOneFilterSaidInclude ? EFilterResult::Include : bAtLeastOneFilterSaidExclude ? EFilterResult::Exclude : EFilterResult::DoNotCare
```

<a id="sym-882994"></a>

## UOrFilter::EvaluateOrChain::__anon1bce56b50502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/OrFilter.cpp, строка 43 · function

```
UOrFilter::EvaluateOrChain::__anon1bce56b50502(ULevelSnapshotFilter* Child)
```

Лямбда AST · строки 43–54

```
42 Захват лямбды — [&bAtLeastOneFilterSaidExclude, &bAtLeastOneFilterSaidInclude, &EvaluateFilterCallback]
44 Объявляет — const EFilterResult::Type FilterResult = EvaluateFilterCallback(Child);
46 Обновляет bAtLeastOneFilterSaidInclude операцией |= с FilterResult == EFilterResult::Include
47 Если (bAtLeastOneFilterSaidInclude)
49   Возвращает EShouldBreak::Break
52 Обновляет bAtLeastOneFilterSaidExclude операцией |= с FilterResult == EFilterResult::Exclude
53 Возвращает EShouldBreak::Continue
```

<a id="sym-882995"></a>

## UParentFilter::AddChild

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/ParentFilter.cpp, строка 5 · function

```
void UParentFilter::AddChild(ULevelSnapshotFilter * Filter)
```

AST · строки 5–20

```
7 Если (!Filter)
9   Завершает вызов без значения
12 Если (Filter->IsIn(this))
14   Вызывает InstancedChildren.AddUnique(Filter)
16 Иначе
18   Вызывает Children.Add(Filter)
```

<a id="sym-882996"></a>

## UParentFilter::RemovedChild

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/ParentFilter.cpp, строка 22 · function

```
bool UParentFilter::RemovedChild(ULevelSnapshotFilter * Filter)
```

AST · строки 22–39

```
24 Объявляет — const int32 ChildrenIndex = Children.Find(Filter);
25 Если (ChildrenIndex != INDEX_NONE)
27   Вызывает Children.RemoveAt(ChildrenIndex)
28   Возвращает true
31 Объявляет — const int32 InstancedChildrenIndex = InstancedChildren.Find(Filter);
32 Если (ChildrenIndex != INDEX_NONE)
34   Вызывает InstancedChildren.RemoveAt(InstancedChildrenIndex)
35   Возвращает true
38 Возвращает false
```

<a id="sym-882997"></a>

## UParentFilter::CreateChild

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/ParentFilter.cpp, строка 41 · function

```
ULevelSnapshotFilter * UParentFilter::CreateChild(const TSubclassOf<ULevelSnapshotFilter> & Class)
```

AST · строки 41–46

```
43 Объявляет — ULevelSnapshotFilter* InstancedChild = NewObject<ULevelSnapshotFilter>(this, Class.Get());
44 Вызывает InstancedChildren.Add(InstancedChild)
45 Возвращает InstancedChild
```

<a id="sym-882998"></a>

## UParentFilter::GetChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/ParentFilter.cpp, строка 48 · function

```
TArray<ULevelSnapshotFilter * > UParentFilter::GetChildren() const
```

AST · строки 48–54

```
50 Объявляет — TArray<ULevelSnapshotFilter*> Result;
51 Вызывает Result.Append(Children)
52 Вызывает Result.Append(InstancedChildren)
53 Возвращает Result
```

<a id="sym-882999"></a>

## UParentFilter::ForEachChild

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/BlueprintOnly/ParentFilter.cpp, строка 56 · function

```
void UParentFilter::ForEachChild(TFunction<EShouldBreak (ULevelSnapshotFilter * Child)> Callback) const
```

AST · строки 56–83

```
58 Перебор — for (ULevelSnapshotFilter* Child : Children)
60   Если (!Child)
62     Переходит к следующей итерации — continue;
65   Если (Callback(Child) == EShouldBreak::Break)
67     Завершает вызов без значения
71 Перебор — for (ULevelSnapshotFilter* Child : InstancedChildren)
73   Если (!Child)
75     Переходит к следующей итерации — continue;
78   Если (Callback(Child) == EShouldBreak::Break)
80     Завершает вызов без значения
```

<a id="sym-883000"></a>

## UPropertyHasNameFilter::IsPropertyValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/PropertyHasNameFilter.cpp, строка 5 · function

```
EFilterResult::Type UPropertyHasNameFilter::IsPropertyValid(const FIsPropertyValidParams & Params) const
```

AST · строки 5–13

```
7 Если (GetPropertyMatchResult(Params.Property->GetName()) == EFilterResult::Include)
9   Возвращает EFilterResult::Include
11 Возвращает bIncludeStructSubproperties && DoesAnyOwningPropertyMatch(Params) ? EFilterResult::Include : EFilterResult::Exclude
```

